# Changelog

## 2.0.0 (2026-12-25)

**The pure-Rust rewrite.** Madify for Android is rebuilt from the ground up:
the entire browser is now native Rust compiled with the NDK — no Kotlin, no
Jetpack Compose, no Gradle.

**New**

- **Pure Rust core** (`src/`): window, tabs, settings, downloads, ad blocking
  and session restore are all Rust over raw JNI (~1,100 lines).
- **Generated shim**: the only Java (a 40-line lifecycle forwarder) is
  synthesized by `build.rs` at compile time — zero committed `.java`/`.kt` files.
- **APK size: 389 KB** — down from 18.8 MB in 1.0.0 (48x smaller).
- **Living Crater home page** with battery-reactive lava, time-of-day sky and
  rising embers, in light and dark palettes.
- **Ember tab**: burn cookies, site data and history after 5/15/30/60 minutes.
- **12 themes** recoloring the whole browser including the system bars.
- **Ad & tracker shield**: 150+ host denylist enforced in Rust via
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
