# Changelog

## 3.0.0 — "Brave-class" (2026-12-26)

- **Fixed:** the hamburger menu no longer opens in a weird position/clipped —
  panels now drop down right below the bar via a synchronous `madify://`
  command channel (zero latency) with measured, screen-stable heights and a
  slide-in animation.
- **New:** ultra-aggressive shield — expanded host list, URL patterns,
  first-label rules, cosmetic element hiding, per-site shields toggle.
- **New:** blocked ads/trackers counter — live on the home page, in the
  Shields panel (total/today/this site) and as a chip in the URL bar.
- **New:** Chrome-style userscript extensions (Tampermonkey format) with
  `GM_*` compatibility API; install from URL or pasted code; three built-ins.
- **New:** profiles with real cookie/storage isolation on WebView 130+
  (androidx.webkit ProfileStore), per-profile history/bookmarks/theme.
- **New:** private tab on an ephemeral profile, shredded on exit.
- **New:** nine real wallpapers + wallpaper picker.
- **New:** bundled Inter + Space Grotesk variable fonts.
- **New Brave-grade privacy kit:** HTTPS upgrades, tracker-parameter stripping,
  canvas/WebGL fingerprint noise, Do-Not-Track, per-site script blocking,
  Safe Browsing, night mode, shred-on-exit, text zoom.
- **New:** bookmarks, find-in-page, share/copy/open-in-browser, Brave Search
  + Ecosia engines, clear-data granular buttons.
- Size: universal APK 1.66 MB (was 1.04 MB — still under the 2 MB budget).

## 2.0.0 — pure-Rust rewrite (2025-12-25)

- Full rewrite: zero Kotlin, zero committed Java — the JNI shim is generated
  by build.rs. 389–1,086 KB APKs, 12 themes, Ember tab, ad blocking, six
  languages, downloads, translation, session restore.

## 1.0.0 — initial port

- First Android port of madriztra/Madify.
