# Security Policy

## Reporting a vulnerability

Please open a GitHub issue describing the problem and how to reproduce it.
For anything sensitive, mark the issue title with `[security]` and keep
exploit details minimal until a fix lands.

## What Madify collects

Nothing. Madify has no server, no analytics, no update checks and no crash
reporting. The APK requests exactly one Android permission: `INTERNET`.
Network traffic happens inside the System WebView, under the same privacy
rules as any browser on your device.

## Build provenance

Release APKs are built in public by GitHub Actions from the source in this
repository. The workflow file is `.github/workflows/release.yml`. Verify your
download against the SHA-256 published on the release page.

## Scope notes

- Ad/tracker blocking is a hosts-based denylist in `src/adblock.rs`; it is a
  convenience feature, not a security boundary.
- The Ember tab wipes WebView cookies, site storage and history, but the
  underlying Chromium cache may retain some data until the system reclaims it.
