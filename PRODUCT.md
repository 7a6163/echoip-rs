# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Two audiences share the same page:

- **Everyday visitors** who open the site in a browser to find out "what is my IP and where does it say I am". They want the answer immediately, without reading anything else.
- **Developers and operators** who use echoip from the terminal or from scripts. They visit the page to copy a `curl` command, check endpoint names, or see the JSON shape before they integrate.

The page serves the visitor first, then the developer further down.

## Product Purpose

echoip returns the caller's public IP address together with geolocation and network data: country, city, region, coordinates, time zone, ASN and organization, and optionally the reverse hostname and port reachability. It answers in plain text to CLI clients, in JSON to API clients, and as an HTML page to browsers. It is a Rust port of mpolden/echoip.

Success means a visitor reads their IP at a glance, and a developer leaves with the right command.

## Positioning

The project is self-hostable and runs as a single binary or Docker image. It downloads free geolocation databases (DB-IP Lite and ip66.dev) automatically, so it works without any API key. MaxMind GeoLite2 is optional. Every operator who deploys echoip serves this same page.

## Operating Context

- The HTML page is the **default page for every self-hosted deployment**. It must stay neutral: no project-owner branding, and no hard-coded domain. The host name comes from the request (`{{ Host }}`).
- The same URL answers `curl` with plain text, so the page is a companion to a terminal workflow.
- `?ip=ADDRESS` looks up any address (an explicit lookup); without it the page shows the caller's own address.
- The page is rendered server-side by Tera from `html/index.html`, which includes `html/styles.html`. The context keys are PascalCase (`IP`, `IPDecimal`, `Country`, `CountryISO`, `CountryEU`, `RegionName`, `RegionCode`, `MetroCode`, `PostalCode`, `City`, `Latitude`, `Longitude`, `Timezone`, `ASN`, `ASNOrg`, `Hostname`, `Host`, `BoxLat*`/`BoxLon*`, `JSON`, `Port`, `Sponsor`, `ExplicitLookup`).

## Capabilities and Constraints

- **Fields can be absent.** Any geo field may be empty depending on which databases are loaded; with no database the page has only the IP. Port lookup (`Port`) and hostname are optional features.
- **No JavaScript.** The page ships no script, so that a strict Content-Security-Policy is possible.
- **No external fonts or CDNs.** Every asset is served by echoip itself, which matters for self-hosters and privacy.
- **OpenStreetMap stays.** The location map is the OSM embed iframe. It is the only third-party request.
- **Dark mode** follows `prefers-color-scheme`.
- **Escaping.** Every value is autoescaped; `| safe` must not be used on response data (see GHSA-qjcp-cwpc-78vw).
- **Tests.** The integration tests assert that the page contains the IP and the country name.

## Brand Commitments

- The name is **echoip**, with the link to the source at github.com/7a6163/echoip-rs and the credit to mpolden/echoip.
- The license is BSD 3-Clause.
- **DB-IP attribution is required** by the DB-IP Lite license and must remain visible on the page.

## Evidence on Hand

- The real response data is shown live on each request; there are no screenshots, testimonials, or usage numbers.
- None of these may be fabricated: users, deployments, uptime, or performance claims.

## Product Principles

1. **The answer comes first.** The visitor's IP is the page's headline. Everything else is supporting detail.
2. **Honest about uncertainty.** Geolocation is approximate and fields can be missing; the page says so instead of padding.
3. **Terminal parity.** Everything visible in the browser has an equivalent command, and the page teaches it.
4. **Neutral and self-contained.** The page looks right on anyone's deployment and pulls nothing from third parties except the map.
5. **Safe by construction.** No script, escaped output, and a minimal third-party surface.
