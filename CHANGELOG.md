# Ciphermath Changelog

The web and native apps have independent versions. Each date records when the version was prepared. Check `/downloads` for available installers.

## Web

### 2.2.0 — 2026-12-29

- Removed the Axum backend. The Bun site server now handles health checks.
- Removed the public HTTP catalog. The tool directory continues to run locally.
- Removed the private Compose network that reserved a fixed subnet for the former API service.
- Renamed the Compose site service from frontend to web.
- Renamed the site listen-port setting from FRONTEND_PORT to PORT.

### 2.1.0 — 2026-12-28

- Added a Contact page for bug reports, private vulnerability disclosures, and volunteer inquiries.
- Improved the home page artwork and social preview, with a dedicated portrait image for mobile screens.
- Removed the mobile redirect to the tool directory and centered the Explore Tools button.
- Added footer links to Kyber and Ramiro Zein.

### 2.0.0 — 2026-12-25

- Migrated the site to Astro 7.5, React, and Bun. The build generates static files in `public/`.
- All 16 tools now process data locally using Rust and WebAssembly.
- Added a read-only Axum service for the tool catalog, service status, and health checks.
- Added a downloads page with versioned installers and SHA-256 and SHA-512 checksums.

## Mobile / Desktop

### 2.0.0 — 2026-12-25

- Built an adaptive interface with Kotlin Multiplatform and Compose for Android, iOS, Windows, macOS, and Linux.
- Connected all 16 tools to the shared Rust core for local processing.
- Built DEB and RPM installers for Linux and a debug APK for Android.
