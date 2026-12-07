use std::path::Path;
use std::sync::Arc;

use clap::Parser;
use tokio::sync::RwLock;
use tracing::info;

use echoip::cache::Cache;
use echoip::config::Config;
use echoip::db_updater::{self, DbUpdater, MaxmindAuth};
use echoip::geo::SwappableGeoProvider;
use echoip::server::{AppState, build_router};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = Config::parse();
    let maxmind_auth = MaxmindAuth::from_env();

    // Auto-download databases on startup
    let download_result = if !config.no_auto_download {
        if maxmind_auth.is_some() {
            info!("Auto-downloading GeoIP databases to {}", config.data_dir);
        } else {
            info!(
                "Auto-downloading free GeoIP databases to {}",
                config.data_dir
            );
        }
        let updater = DbUpdater::new(config.data_dir.clone().into(), maxmind_auth.clone());
        Some(updater.download_all().await)
    } else {
        None
    };

    // Resolve effective paths: CLI flags > auto-downloaded > none
    let country_path = db_updater::resolve_paths(
        &config.country_db,
        &download_result
            .as_ref()
            .and_then(|r| r.country_path.clone()),
    );
    let city_path = db_updater::resolve_paths(
        &config.city_db,
        &download_result.as_ref().and_then(|r| r.city_path.clone()),
    );
    let asn_path = db_updater::resolve_paths(
        &config.asn_db,
        &download_result.as_ref().and_then(|r| r.asn_path.clone()),
    );
    let dbip_city_path = download_result
        .as_ref()
        .and_then(|r| r.dbip_city_path.clone())
        .map(|p| p.to_string_lossy().to_string());
    let ip66_path = db_updater::resolve_paths(
        config.ip66_db.as_deref().unwrap_or(""),
        &download_result.as_ref().and_then(|r| r.ip66_path.clone()),
    );

    let provider = db_updater::build_provider(
        country_path.as_deref(),
        city_path.as_deref(),
        asn_path.as_deref(),
        dbip_city_path.as_deref(),
        ip66_path.as_deref(),
    );

    let geo = Arc::new(SwappableGeoProvider::new(provider));
    let cache = Arc::new(RwLock::new(Cache::new(config.cache_size)));

    // Load templates
    let tera = if Path::new(&config.template).exists() {
        let glob = format!("{}/*", config.template);
        let mut t = tera::Tera::new();
        match t.load_from_glob(&glob) {
            Ok(()) => {
                info!("Loaded templates from {}", config.template);
                Some(Arc::new(t))
            }
            Err(e) => {
                tracing::warn!("Failed to load templates: {e}");
                None
            }
        }
    } else {
        tracing::warn!(
            "Not configuring default handler: Template not found: {}",
            config.template
        );
        None
    };

    if config.reverse_lookup {
        info!("Enabling reverse lookup");
    }
    if config.port_lookup {
        info!("Enabling port lookup");
    }
    if config.sponsor {
        info!("Enabling sponsor logo");
    }
    if config.no_custom_ip {
        info!("Disabling custom IP lookup");
    }
    if !config.trusted_headers.is_empty() {
        info!(
            "Trusting remote IP from header(s): {}",
            config.trusted_headers.join(", ")
        );
        if config.trusted_proxies.is_empty() {
            tracing::warn!(
                "--trusted-header is ignored until --trusted-proxy names the proxies allowed to set it"
            );
        }
    }
    if config.cache_size > 0 {
        info!("Cache capacity set to {}", config.cache_size);
    }
    if config.profile {
        info!("Enabling profiling handlers");
    }

    let state = AppState {
        config: Arc::new(config.clone()),
        geo: geo.clone(),
        cache: cache.clone(),
        tera,
    };

    // Spawn periodic updater
    if config.update_interval > 0 {
        let interval_hours = config.update_interval;
        let data_dir = config.data_dir.clone();
        let geo_for_updater = geo.clone();
        let cache_for_updater = cache.clone();
        let config_for_updater = config.clone();

        info!("Periodic database update every {interval_hours}h");
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(interval_hours * 3600)).await;
                info!("Starting periodic database update...");

                let updater = DbUpdater::new(data_dir.clone().into(), maxmind_auth.clone());
                let result = updater.download_all().await;

                let cp =
                    db_updater::resolve_paths(&config_for_updater.country_db, &result.country_path);
                let cip = db_updater::resolve_paths(&config_for_updater.city_db, &result.city_path);
                let ap = db_updater::resolve_paths(&config_for_updater.asn_db, &result.asn_path);
                let dbip = result
                    .dbip_city_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_string());
                let ip = db_updater::resolve_paths(
                    config_for_updater.ip66_db.as_deref().unwrap_or(""),
                    &result.ip66_path,
                );

                let new_provider = db_updater::build_provider(
                    cp.as_deref(),
                    cip.as_deref(),
                    ap.as_deref(),
                    dbip.as_deref(),
                    ip.as_deref(),
                );

                geo_for_updater.swap(new_provider);
                info!("Geo provider hot-reloaded");

                // Clear cache to avoid serving stale geo data
                {
                    let mut c = cache_for_updater.write().await;
                    c.clear();
                }
                info!("Cache cleared after database update");
            }
        });
    }

    let app = build_router(state);

    let listen_addr = config.listen_addr();
    info!("Listening on http://{listen_addr}");

    let listener = tokio::net::TcpListener::bind(&listen_addr)
        .await
        .expect("failed to bind");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("server error");

    info!("Server shut down gracefully");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => { info!("Received Ctrl+C, shutting down..."); }
        () = terminate => { info!("Received SIGTERM, shutting down..."); }
    }
}
