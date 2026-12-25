# Changelog

## 2.0.0 (2026-12-25)

**The pure-Rust rewrite.** Madify for Android is rebuilt from the ground up:
the entire browser is now native Rust compiled with the NDK — no Kotlin, no
Jetpack Compose, no Gradle.

**New**

- **Universal release APK** — armeabi-v7a (32-bit) + arm64-v8a + x86_64 in one
  1.04 MB download, so 32-bit phones are first-class citizens again.
  Per-ABI APKs are published alongside it (armv7 337 KB, arm64 413 KB).
- **Real Madify branding across the UI**: the launcher icon and the in-app
  logo/headers use the upstream Madify flame icon, and every toolbar, menu,
  home-tile and status icon is a crisp inline SVG — the emoji glyph set is gone.
- **Pure Rust core** (`src/`): window, tabs, settings, downloads, ad blocking
  and session restore are all Rust over raw JNI (~1,250 lines).
- **Generated shim**: the only Java (a 40-line lifecycle forwarder) is
  synthesized by `build.rs` at compile time — zero committed `.java`/`.kt` files.
- **APK size: 1.04 MB universal / 337 KB armv7** — the Rust core itself is
  277–386 KB per ABI.
- **Living Crater home page** with battery-reactive lava, time-of-day sky and
  rising embers, in light and dark palettes (now correctly scaled on
  high-DPI screens).
- **Ember tab**: burn cookies, site data and history after 5/15/30/60 minutes.
- **12 themes** recoloring the whole browser including the system bars.
- **Ad & tracker shield**: 100+ host denylist enforced in Rust via
  `shouldInterceptRequest`.
- **Downloads** via Android DownloadManager with notifications.
- **Page translation**, **desktop-site toggle**, **external-link handoff**
  (mailto/tel/market/intent), **back-button** web history handling.
- **Six languages**: English, Indonesia, Español, 中文, العربية (RTL), Tiếng Việt.
- **Session restore** across process death.
- **No Gradle**: `apk.sh` builds with cargo + aapt2 + javac/d8 + apksigner.

**Removed**

- The Kotlin/Jetpack Compose implementation of 1.0.0.

## 1.0.0 (2026-12-25)

- Initial Kotlin + Jetpack Compose port of Madify (superseded by 2.0.0).
