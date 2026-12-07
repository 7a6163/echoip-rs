use std::io::Read as _;
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use tracing::{error, info};

#[derive(Debug, thiserror::Error)]
pub enum DbUpdateError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("No .mmdb file found in archive for {0}")]
    MmdbNotFound(String),
    #[error("Downloaded file is not a valid MMDB: {0}")]
    Validation(String),
}

/// MaxMind authentication method.
#[derive(Debug, Clone)]
pub enum MaxmindAuth {
    /// Legacy API: license key as query parameter
    /// Env: `GEOIP_LICENSE_KEY`
    LegacyKey(String),
    /// New API: HTTP Basic Auth with account ID + license key
    /// Env: `MAXMIND_ACCOUNT_ID` + `MAXMIND_LICENSE_KEY`
    BasicAuth {
        account_id: String,
        license_key: String,
    },
}

impl MaxmindAuth {
    /// Detect authentication from environment variables.
    /// Prefers new API (MAXMIND_ACCOUNT_ID + MAXMIND_LICENSE_KEY) over legacy (GEOIP_LICENSE_KEY).
    pub fn from_env() -> Option<Self> {
        let account_id = std::env::var("MAXMIND_ACCOUNT_ID")
            .ok()
            .filter(|s| !s.is_empty());
        let new_key = std::env::var("MAXMIND_LICENSE_KEY")
            .ok()
            .filter(|s| !s.is_empty());
        let legacy_key = std::env::var("GEOIP_LICENSE_KEY")
            .ok()
            .filter(|s| !s.is_empty());

        if let (Some(id), Some(key)) = (account_id, new_key) {
            Some(MaxmindAuth::BasicAuth {
                account_id: id,
                license_key: key,
            })
        } else {
            legacy_key.map(MaxmindAuth::LegacyKey)
        }
    }
}

#[derive(Debug, Default)]
pub struct DownloadResult {
    pub country_path: Option<PathBuf>,
    pub city_path: Option<PathBuf>,
    pub asn_path: Option<PathBuf>,
    pub dbip_city_path: Option<PathBuf>,
    pub ip66_path: Option<PathBuf>,
}

pub struct DbUpdater {
    data_dir: PathBuf,
    auth: Option<MaxmindAuth>,
    client: reqwest::Client,
}

impl DbUpdater {
    pub fn new(data_dir: PathBuf, auth: Option<MaxmindAuth>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .expect("failed to build HTTP client");

        Self {
            data_dir,
            auth,
            client,
        }
    }

    pub async fn download_all(&self) -> DownloadResult {
        std::fs::create_dir_all(&self.data_dir).ok();

        let mut result = DownloadResult::default();

        // MaxMind databases (requires authentication)
        if self.auth.is_some() {
            result.country_path = self.or_installed(
                self.download_maxmind("GeoLite2-Country").await,
                "GeoLite2-Country.mmdb",
            );
            result.city_path = self.or_installed(
                self.download_maxmind("GeoLite2-City").await,
                "GeoLite2-City.mmdb",
            );
            result.asn_path = self.or_installed(
                self.download_maxmind("GeoLite2-ASN").await,
                "GeoLite2-ASN.mmdb",
            );
        }

        // DB-IP Lite City (free, no key needed, has city + coordinates)
        result.dbip_city_path =
            self.or_installed(self.download_dbip().await, "dbip-city-lite.mmdb");

        // ip66.dev database (free fallback, country + ASN only)
        result.ip66_path = self.or_installed(self.download_ip66().await, "ip66.mmdb");

        result
    }

    /// A failed or rejected update keeps serving the last validated copy in data_dir
    /// (files only reach their final name via validate_mmdb + rename).
    fn or_installed(
        &self,
        downloaded: Result<PathBuf, DbUpdateError>,
        filename: &str,
    ) -> Option<PathBuf> {
        match downloaded {
            Ok(path) => Some(path),
            Err(e) => {
                error!("Failed to download {filename}: {e}; keeping installed copy if present");
                let installed = self.data_dir.join(filename);
                installed.is_file().then_some(installed)
            }
        }
    }

    async fn download_maxmind(&self, edition_id: &str) -> Result<PathBuf, DbUpdateError> {
        let auth = self.auth.as_ref().ok_or_else(|| {
            DbUpdateError::Validation("No MaxMind credentials configured".to_string())
        })?;

        info!("Downloading {edition_id}...");

        let req = match auth {
            MaxmindAuth::BasicAuth {
                account_id,
                license_key,
            } => {
                // New API: Basic Auth + new endpoint
                let url = format!(
                    "https://download.maxmind.com/geoip/databases/{edition_id}/download?suffix=tar.gz"
                );
                self.client
                    .get(&url)
                    .basic_auth(account_id, Some(license_key))
            }
            MaxmindAuth::LegacyKey(key) => {
                // Legacy API: license key in query parameter
                let url = format!(
                    "https://download.maxmind.com/app/geoip_download?edition_id={edition_id}&license_key={key}&suffix=tar.gz"
                );
                self.client.get(&url)
            }
        };

        let resp = req.send().await.map_err(|e| {
            // Strip URL to avoid leaking license key in logs
            DbUpdateError::Validation(format!(
                "HTTP request failed for {edition_id}: {}",
                e.without_url()
            ))
        })?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(DbUpdateError::Validation(format!(
                "MaxMind returned {status} for {edition_id}: {body}"
            )));
        }

        let bytes = resp.bytes().await?;
        self.extract_mmdb(edition_id, &bytes)
    }

    fn extract_mmdb(
        &self,
        edition_id: &str,
        tar_gz_bytes: &[u8],
    ) -> Result<PathBuf, DbUpdateError> {
        let decoder = GzDecoder::new(tar_gz_bytes);
        let mut archive = tar::Archive::new(decoder);

        let target_name = format!("{edition_id}.mmdb");
        let final_path = self.data_dir.join(&target_name);
        let tmp_path = self.data_dir.join(format!("{target_name}.tmp"));

        let mut found = false;
        for entry in archive.entries()? {
            let mut entry = entry?;
            let path = entry.path()?;
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n == target_name)
            {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf)?;
                std::fs::write(&tmp_path, &buf)?;
                found = true;
                break;
            }
        }

        if !found {
            return Err(DbUpdateError::MmdbNotFound(edition_id.to_string()));
        }

        validate_mmdb(&tmp_path)?;
        std::fs::rename(&tmp_path, &final_path)?;
        info!("Downloaded {edition_id} -> {}", final_path.display());

        Ok(final_path)
    }

    async fn download_dbip(&self) -> Result<PathBuf, DbUpdateError> {
        let url = "https://cdn.jsdelivr.net/npm/dbip-city-lite/dbip-city-lite.mmdb.gz";
        info!("Downloading DB-IP Lite City...");
        self.download_gz_mmdb(url, "dbip-city-lite.mmdb").await
    }

    async fn download_ip66(&self) -> Result<PathBuf, DbUpdateError> {
        let url = "https://downloads.ip66.dev/db/ip66.mmdb";
        info!("Downloading ip66.mmdb...");
        self.download_raw_mmdb(url, "ip66.mmdb").await
    }

    /// Download a gzip-compressed MMDB file (e.g. DB-IP).
    async fn download_gz_mmdb(&self, url: &str, filename: &str) -> Result<PathBuf, DbUpdateError> {
        let resp = self.client.get(url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            return Err(DbUpdateError::Validation(format!(
                "HTTP {status} downloading {filename}"
            )));
        }

        let gz_bytes = resp.bytes().await?;
        let mut decoder = GzDecoder::new(&gz_bytes[..]);
        let mut buf = Vec::new();
        decoder.read_to_end(&mut buf)?;

        let final_path = self.data_dir.join(filename);
        let tmp_path = self.data_dir.join(format!("{filename}.tmp"));

        std::fs::write(&tmp_path, &buf)?;
        validate_mmdb(&tmp_path)?;
        std::fs::rename(&tmp_path, &final_path)?;
        info!("Downloaded {filename} -> {}", final_path.display());

        Ok(final_path)
    }

    /// Download a raw (uncompressed) MMDB file (e.g. ip66).
    async fn download_raw_mmdb(&self, url: &str, filename: &str) -> Result<PathBuf, DbUpdateError> {
        let resp = self.client.get(url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            return Err(DbUpdateError::Validation(format!(
                "HTTP {status} downloading {filename}"
            )));
        }

        let bytes = resp.bytes().await?;

        let final_path = self.data_dir.join(filename);
        let tmp_path = self.data_dir.join(format!("{filename}.tmp"));

        std::fs::write(&tmp_path, &bytes)?;
        validate_mmdb(&tmp_path)?;
        std::fs::rename(&tmp_path, &final_path)?;
        info!("Downloaded {filename} -> {}", final_path.display());

        Ok(final_path)
    }
}

fn validate_mmdb(path: &Path) -> Result<(), DbUpdateError> {
    maxminddb::Reader::open_readfile(path).map_err(|e| {
        std::fs::remove_file(path).ok();
        DbUpdateError::Validation(format!("{}: {e}", path.display()))
    })?;
    Ok(())
}

/// Build a geo provider from available database paths.
///
/// Priority: MaxMind > DB-IP > ip66 (composite fallback chain).
/// DB-IP Lite City is MaxMind-compatible MMDB with country + city + coordinates.
pub fn build_provider(
    country_path: Option<&str>,
    city_path: Option<&str>,
    asn_path: Option<&str>,
    dbip_city_path: Option<&str>,
    ip66_path: Option<&str>,
) -> Box<dyn crate::geo::GeoProvider> {
    use crate::geo::GeoProvider;
    use crate::geo::composite::CompositeProvider;
    use crate::geo::ip66::Ip66Provider;
    use crate::geo::maxmind::MaxmindProvider;

    let mut providers: Vec<Box<dyn GeoProvider>> = Vec::new();

    // 1. MaxMind (highest priority, requires API key)
    let has_maxmind = [country_path, city_path, asn_path]
        .iter()
        .any(|p| p.is_some_and(|s| !s.is_empty()));

    if has_maxmind {
        let c = country_path.filter(|s| !s.is_empty());
        let ci = city_path.filter(|s| !s.is_empty());
        let a = asn_path.filter(|s| !s.is_empty());
        match MaxmindProvider::open(c, ci, a) {
            Ok(p) => {
                info!("Loaded MaxMind GeoIP databases");
                providers.push(Box::new(p));
            }
            Err(e) => error!("Failed to open MaxMind databases: {e}"),
        }
    }

    // 2. DB-IP Lite City (free, country + city + coordinates)
    if let Some(path) = dbip_city_path.filter(|s| !s.is_empty()) {
        // DB-IP uses MaxMind-compatible MMDB; load as city DB (includes country data)
        match MaxmindProvider::open(Some(path), Some(path), None) {
            Ok(p) => {
                if !p.is_empty() {
                    info!("Loaded DB-IP Lite City database");
                    providers.push(Box::new(p));
                }
            }
            Err(e) => error!("Failed to open DB-IP database: {e}"),
        }
    }

    // 3. ip66.dev (free fallback, country + ASN only)
    if let Some(path) = ip66_path.filter(|s| !s.is_empty()) {
        match Ip66Provider::open(path) {
            Ok(p) => {
                info!("Loaded ip66.dev database");
                providers.push(Box::new(p));
            }
            Err(e) => error!("Failed to open ip66 database: {e}"),
        }
    }

    if providers.is_empty() {
        Box::new(MaxmindProvider::open(None, None, None).unwrap())
    } else if providers.len() == 1 {
        providers.into_iter().next().unwrap()
    } else {
        Box::new(CompositeProvider::new(providers))
    }
}

/// Resolve effective DB paths: CLI flags take priority over auto-downloaded paths.
#[must_use]
pub fn resolve_paths(cli_path: &str, downloaded: &Option<PathBuf>) -> Option<String> {
    if !cli_path.is_empty() {
        return Some(cli_path.to_string());
    }
    downloaded.as_ref().map(|p| p.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_paths_cli_takes_priority() {
        let downloaded = Some(PathBuf::from("/downloaded/db.mmdb"));
        let result = resolve_paths("/cli/db.mmdb", &downloaded);
        assert_eq!(result, Some("/cli/db.mmdb".to_string()));
    }

    #[test]
    fn test_resolve_paths_uses_downloaded_when_cli_empty() {
        let downloaded = Some(PathBuf::from("/downloaded/db.mmdb"));
        let result = resolve_paths("", &downloaded);
        assert_eq!(result, Some("/downloaded/db.mmdb".to_string()));
    }

    #[test]
    fn test_resolve_paths_none_when_both_empty() {
        let result = resolve_paths("", &None);
        assert!(result.is_none());
    }

    #[test]
    fn test_build_provider_no_databases() {
        let provider = build_provider(None, None, None, None, None);
        assert!(provider.is_empty());
    }

    #[test]
    fn test_build_provider_empty_strings() {
        let provider = build_provider(Some(""), Some(""), Some(""), None, Some(""));
        assert!(provider.is_empty());
    }

    #[test]
    fn test_build_provider_with_maxmind() {
        let fixtures = format!("{}/tests/fixtures", env!("CARGO_MANIFEST_DIR"));
        let country = format!("{fixtures}/GeoIP2-Country-Test.mmdb");
        let city = format!("{fixtures}/GeoIP2-City-Test.mmdb");
        let asn = format!("{fixtures}/GeoLite2-ASN-Test.mmdb");
        let provider = build_provider(Some(&country), Some(&city), Some(&asn), None, None);
        assert!(!provider.is_empty());
    }

    #[test]
    fn test_build_provider_nonexistent_ip66() {
        // Non-existent ip66 path should gracefully fall back
        let provider = build_provider(None, None, None, None, Some("/nonexistent/ip66.mmdb"));
        assert!(provider.is_empty());
    }

    #[test]
    fn test_validate_mmdb_valid() {
        let path = format!(
            "{}/tests/fixtures/GeoIP2-Country-Test.mmdb",
            env!("CARGO_MANIFEST_DIR")
        );
        assert!(validate_mmdb(Path::new(&path)).is_ok());
    }

    #[test]
    fn test_or_installed_keeps_last_good_db() {
        let dir = std::env::temp_dir().join("echoip_test_or_installed");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ip66.mmdb"), b"installed").unwrap();
        let updater = DbUpdater::new(dir.clone(), None);
        let failed = || Err(DbUpdateError::Validation("upstream down".into()));

        assert_eq!(
            updater.or_installed(failed(), "ip66.mmdb"),
            Some(dir.join("ip66.mmdb"))
        );
        assert_eq!(updater.or_installed(failed(), "dbip-city-lite.mmdb"), None);
        let fresh = dir.join("fresh.mmdb");
        assert_eq!(
            updater.or_installed(Ok(fresh.clone()), "ip66.mmdb"),
            Some(fresh)
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_validate_mmdb_invalid() {
        let tmp_dir = std::env::temp_dir();
        let tmp_file = tmp_dir.join("invalid_test.mmdb");
        std::fs::write(&tmp_file, b"not a valid mmdb").unwrap();
        let result = validate_mmdb(&tmp_file);
        assert!(result.is_err());
        // validate_mmdb should clean up the invalid file
        assert!(!tmp_file.exists());
    }

    #[test]
    fn test_maxmind_auth_construction() {
        let legacy = MaxmindAuth::LegacyKey("test-key".to_string());
        match legacy {
            MaxmindAuth::LegacyKey(k) => assert_eq!(k, "test-key"),
            _ => panic!("expected LegacyKey"),
        }

        let basic = MaxmindAuth::BasicAuth {
            account_id: "123".to_string(),
            license_key: "abc".to_string(),
        };
        match basic {
            MaxmindAuth::BasicAuth {
                account_id,
                license_key,
            } => {
                assert_eq!(account_id, "123");
                assert_eq!(license_key, "abc");
            }
            _ => panic!("expected BasicAuth"),
        }
    }

    #[test]
    fn test_db_updater_new() {
        let updater = DbUpdater::new(PathBuf::from("/tmp/test"), None);
        assert_eq!(updater.data_dir, PathBuf::from("/tmp/test"));
        assert!(updater.auth.is_none());
    }

    #[test]
    fn test_download_result_default() {
        let result = DownloadResult::default();
        assert!(result.country_path.is_none());
        assert!(result.city_path.is_none());
        assert!(result.asn_path.is_none());
        assert!(result.dbip_city_path.is_none());
        assert!(result.ip66_path.is_none());
    }

    #[test]
    fn test_extract_mmdb_from_tar_gz() {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        // Create a tar.gz with a test .mmdb file inside
        let mmdb_path = format!(
            "{}/tests/fixtures/GeoIP2-Country-Test.mmdb",
            env!("CARGO_MANIFEST_DIR")
        );
        let mmdb_data = std::fs::read(&mmdb_path).unwrap();

        let mut tar_gz_buf = Vec::new();
        {
            let enc = GzEncoder::new(&mut tar_gz_buf, Compression::fast());
            let mut tar_builder = tar::Builder::new(enc);

            let mut header = tar::Header::new_gnu();
            header.set_size(mmdb_data.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();

            tar_builder
                .append_data(
                    &mut header,
                    "GeoLite2-Country_20210101/GeoLite2-Country.mmdb",
                    mmdb_data.as_slice(),
                )
                .unwrap();

            tar_builder.finish().unwrap();
        }

        let tmp_dir = std::env::temp_dir().join("echoip_test_extract");
        std::fs::create_dir_all(&tmp_dir).ok();

        let updater = DbUpdater::new(tmp_dir.clone(), None);
        let result = updater.extract_mmdb("GeoLite2-Country", &tar_gz_buf);
        assert!(result.is_ok());
        let path = result.unwrap();
        assert!(path.exists());
        assert_eq!(path.file_name().unwrap(), "GeoLite2-Country.mmdb");

        // Cleanup
        std::fs::remove_dir_all(&tmp_dir).ok();
    }

    #[test]
    fn test_build_provider_with_dbip() {
        let path = format!(
            "{}/tests/fixtures/GeoIP2-City-Test.mmdb",
            env!("CARGO_MANIFEST_DIR")
        );
        // DB-IP uses MaxMind-compatible MMDB format
        let provider = build_provider(None, None, None, Some(&path), None);
        assert!(!provider.is_empty());
    }

    #[test]
    fn test_build_provider_dbip_plus_ip66_composite() {
        let fixtures = format!("{}/tests/fixtures", env!("CARGO_MANIFEST_DIR"));
        let city = format!("{fixtures}/GeoIP2-City-Test.mmdb");
        let country = format!("{fixtures}/GeoIP2-Country-Test.mmdb");
        // Both DB-IP and ip66 → composite provider
        let provider = build_provider(None, None, None, Some(&city), Some(&country));
        assert!(!provider.is_empty());
    }

    #[test]
    fn test_build_provider_with_ip66() {
        let path = format!(
            "{}/tests/fixtures/GeoIP2-Country-Test.mmdb",
            env!("CARGO_MANIFEST_DIR")
        );
        // ip66 can open any valid MMDB
        let provider = build_provider(None, None, None, None, Some(&path));
        assert!(!provider.is_empty());
    }

    #[test]
    fn test_build_provider_composite() {
        let fixtures = format!("{}/tests/fixtures", env!("CARGO_MANIFEST_DIR"));
        let country = format!("{fixtures}/GeoIP2-Country-Test.mmdb");
        // Use country DB as ip66 to create composite (maxmind + ip66)
        let provider = build_provider(Some(&country), None, None, None, Some(&country));
        assert!(!provider.is_empty());
    }

    #[test]
    fn test_build_provider_maxmind_invalid_file() {
        let tmp = std::env::temp_dir().join("invalid_maxmind_test.mmdb");
        std::fs::write(&tmp, b"invalid mmdb data").unwrap();
        // Should log error and fall back to empty
        let provider = build_provider(Some(tmp.to_str().unwrap()), None, None, None, None);
        // MaxMind open fails, falls back to empty provider
        assert!(provider.is_empty());
        std::fs::remove_file(&tmp).ok();
    }

    /// Updater whose requests all fail offline: traffic goes to a closed local proxy port.
    fn offline_updater(data_dir: PathBuf, auth: Option<MaxmindAuth>) -> DbUpdater {
        let closed = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let client = reqwest::Client::builder()
            .proxy(reqwest::Proxy::all(format!("http://{closed}")).unwrap())
            .build()
            .unwrap();
        DbUpdater {
            data_dir,
            auth,
            client,
        }
    }

    #[tokio::test]
    async fn test_download_all_no_auth() {
        let tmp_dir = std::env::temp_dir().join("echoip_test_download_no_auth");
        let result = offline_updater(tmp_dir.clone(), None).download_all().await;
        // Without auth, MaxMind databases should not be downloaded
        assert!(result.country_path.is_none());
        assert!(result.city_path.is_none());
        assert!(result.asn_path.is_none());
        std::fs::remove_dir_all(&tmp_dir).ok();
    }

    #[tokio::test]
    async fn test_download_all_failure_keeps_installed_dbs() {
        let dir = std::env::temp_dir().join("echoip_test_download_all_keep");
        std::fs::create_dir_all(&dir).unwrap();
        for name in [
            "GeoLite2-Country.mmdb",
            "GeoLite2-ASN.mmdb",
            "dbip-city-lite.mmdb",
        ] {
            std::fs::write(dir.join(name), b"installed").unwrap();
        }
        let auth = MaxmindAuth::LegacyKey("dummy".into());
        let result = offline_updater(dir.clone(), Some(auth))
            .download_all()
            .await;

        assert_eq!(result.country_path, Some(dir.join("GeoLite2-Country.mmdb")));
        assert_eq!(result.city_path, None);
        assert_eq!(result.asn_path, Some(dir.join("GeoLite2-ASN.mmdb")));
        assert_eq!(result.dbip_city_path, Some(dir.join("dbip-city-lite.mmdb")));
        assert_eq!(result.ip66_path, None);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_extract_mmdb_not_found_in_archive() {
        use flate2::Compression;
        use flate2::write::GzEncoder;

        // Create a tar.gz without any .mmdb file
        let mut tar_gz_buf = Vec::new();
        {
            let enc = GzEncoder::new(&mut tar_gz_buf, Compression::fast());
            let mut tar_builder = tar::Builder::new(enc);

            let mut header = tar::Header::new_gnu();
            header.set_size(4);
            header.set_mode(0o644);
            header.set_cksum();

            tar_builder
                .append_data(&mut header, "some/other/file.txt", &b"test"[..])
                .unwrap();

            tar_builder.finish().unwrap();
        }

        let tmp_dir = std::env::temp_dir().join("echoip_test_extract_missing");
        std::fs::create_dir_all(&tmp_dir).ok();

        let updater = DbUpdater::new(tmp_dir.clone(), None);
        let result = updater.extract_mmdb("GeoLite2-Country", &tar_gz_buf);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            DbUpdateError::MmdbNotFound(_)
        ));

        std::fs::remove_dir_all(&tmp_dir).ok();
    }
}
