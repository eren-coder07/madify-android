<p align="center"><img src="images/icon.png" width="110" alt="Madify icon"></p>

<h1 align="center">Madify for Android</h1>

<p align="center"><b>A Brave-style browser in pure Rust — 1.66 MB, zero Kotlin.</b></p>

<p align="center">
  <a href="https://github.com/eren-coder07/madify-android/releases/latest"><img src="https://img.shields.io/github/v/release/eren-coder07/madify-android?color=e02a55&label=version" alt="Latest version"></a>
  <img src="https://img.shields.io/badge/APK-1.66%20MB%20universal-ffa63a" alt="APK size: 1.66 MB universal">
  <img src="https://img.shields.io/badge/ABIs-32%20%2B%2064%20bit-4d9fff" alt="32-bit and 64-bit">
  <img src="https://img.shields.io/badge/Rust-100%25-e02a55?logo=rust" alt="Written in Rust">
  <img src="https://img.shields.io/badge/Kotlin-0%20lines-8b92a3" alt="Zero Kotlin">
  <img src="https://img.shields.io/badge/Gradle-none-8b92a3" alt="No Gradle">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-4d9fff" alt="MIT license"></a>
</p>

<p align="center">
  <a href="https://github.com/eren-coder07/madify-android/releases/latest"><b>Download APK</b></a>
  &nbsp;·&nbsp; <a href="#features">Features</a>
  &nbsp;·&nbsp; <a href="#build-from-source">Build from source</a>
  &nbsp;·&nbsp; <a href="#how-is-this-pure-rust">How is this pure Rust?</a>
  &nbsp;·&nbsp; <a href="https://github.com/madriztra/Madify">Windows original</a>
</p>

<p align="center">
  <table>
    <tr>
      <td><img src="images/home.png" alt="Home with the Living Crater and shield stats" width="180"></td>
      <td><img src="images/menu.png" alt="Hamburger menu panel" width="180"></td>
      <td><img src="images/shields.png" alt="Shields panel with blocked counters" width="180"></td>
      <td><img src="images/settings.png" alt="Settings with 12 themes" width="180"></td>
      <td><img src="images/extensions.png" alt="Extensions manager" width="180"></td>
    </tr>
  </table>
</p>

**Madify is a free, lightweight web browser for Android** — a port of [Madify for Windows](https://github.com/madriztra/Madify) by madriztra. Version 3 turns it into a Brave-class privacy browser: an ultra-aggressive shield with live counters, Chrome-style userscript extensions, real multi-profiles, nine wallpapers, a sexy bundled font — and it all still fits in a **1.66 MB universal APK** (733 KB for arm64 alone). Smaller than the icon of most other browsers.

## Features

| | |
| --- | --- |
| **Shield — ultra aggressive** | Hundreds of ad/tracker hosts, URL patterns (`/pagead/`, popunders, prebid…), first-label rules (`ads.*`, `analytics.*`, `tracker.*`) and cosmetic element-hiding. Blocked requests **never touch the network**. One switch to turn it down if a site breaks. |
| **Blocked, counted, on your face** | Every blocked ad/tracker increments a live counter — **on the home page**, in the Shields panel (total / today / this site) and as a chip in the URL bar. |
| **Chrome extensions** | A userscript engine in the **Tampermonkey format**: `==UserScript==` headers, `@match`/`@run-at`, a `GM_*` compatibility API. Install from a URL (Greasyfork, raw.githubusercontent…) or paste code. Three built-ins ship in the binary: *Video Speed Control*, *Expand All*, *Dark Web*. |
| **Profiles** | Switch identities like Brave. On WebView 130+ each profile has **its own cookies and site data** (`androidx.webkit` ProfileStore); everywhere it has its own history, bookmarks, theme, wallpaper and settings. |
| **Real backgrounds** | Nine wallpapers — the battery-reactive *Living Crater*, plus Aurora, Dunes, Ocean, Nebula, Neon City, Forest, Silk and Monsoon — razor-sharp vector art baked into the binary. |
| **Sexy font** | Bundled variable **Inter** + **Space Grotesk**, served by the Rust core itself, for the whole UI. |
| **Ember tab** | The signature Madify tab that burns itself after 5/15/30/60 minutes — cookies, storage and history. |
| **Private tab** | A throwaway session on its own ephemeral profile, destroyed when you leave it. |
| **Brave-grade privacy kit** | HTTPS upgrades, tracking-parameter stripping (`utm_*`, `fbclid`, `gclid`…), canvas/WebGL fingerprint noise, Do-Not-Track, per-site script blocking, Safe Browsing, night mode, shred-on-exit. |
| **Everything else** | Bookmarks, find-in-page, share/copy/open-in-browser, downloads, page translation, tab drawer, six languages (incl. RTL Arabic), text zoom, 12 themes, Private DNS guide, desktop-site toggle. |

**No telemetry. Ever.** Madify has no server, contacts nothing for updates, and asks for exactly one permission: `INTERNET`.

## Everything else

- **Downloads** with notifications, powered by Android's DownloadManager
- **Page translation** via Google Translate, in place
- **Six languages:** English, Indonesia, Español, 中文, العربية (right-to-left), Tiếng Việt
- **Encrypted DNS** for every app via Android Private DNS (one-line guide built into Settings)
- **Tab drawer with session restore** — your tabs come back when the process dies
- **12 themes** that recolor the whole browser, including the system bars and their icons
- **Desktop site** toggle, real back-button behavior, external links (mailto, tel, market…) handed to the right apps

## How is this pure Rust?

Android requires a Java entry point — so Madify keeps it to the absolute minimum, and even that is not hand-written:

```
madify-android/
├── src/             ← the whole browser, 100% Rust
│   ├── browser.rs   ← UI, tabs, profiles, shields panel, injection, fonts
│   ├── adblock.rs   ← the ultra-aggressive shield + block counters
│   ├── ext.rs       ← userscript (Tampermonkey-format) extension engine
│   ├── jnihelp.rs   ← a tiny raw-JNI layer (uses jvalue*A variants)
│   └── state.rs     ← key-value persistence, no serde, no JSON
├── build.rs         ← Rust that GENERATES the ~40-line Java shim at compile time
├── assets/          ← the HTML chrome + bundled fonts, embedded in the binary
├── libs/            ← androidx.webkit classes.jar (dexed once, for profiles)
└── apk.sh           ← cargo + aapt2 + javac/d8 + zipalign + apksigner — no Gradle
```

- **Zero committed `.java` / `.kt` files.** The only Java in the app — a 40-line shim that forwards the activity lifecycle into Rust — is synthesized by `build.rs` into `OUT_DIR` when you compile.
- **The browser shell is embedded in the Rust binary.** Home page, toolbar, menu, shields panel, settings, profiles, extensions manager and all six languages are compiled into `libmadify.so` via `include_str!`.
- **Rust drives Android over raw JNI.** WebViews are created, resized and navigated from Rust; a 250 ms control tick plus a **synchronous `madify://` command channel** (URL interception — zero latency for panel resizing) connect Rust to the chrome.
- **`java.lang.reflect.Proxy` + a generated `InvocationHandler`** let Rust implement Java interfaces (Runnable, DownloadListener, FindListener, ValueCallback) without a single hand-written listener class.

The universal APK carries three stripped native cores (arm64 515 KB, armv7 411 KB, x86_64 555 KB), a 118 KB dex (generated glue + `androidx.webkit` for profiles) and 70 KB of bundled fonts — nothing else.

## Build from source

Requirements: Rust with the Android targets, JDK 17+, Android platform + build-tools + NDK.

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

export ANDROID_JAR=$SDK/platforms/android-34/android.jar
export BT_DIR=$SDK/build-tools/34.0.0
export NDK_DIR=$SDK/ndk/27.2.12479018
export JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64

./apk.sh universal   # or: arm64 | armv7
```

The APK lands in `dist/`. No Gradle. No Kotlin compiler. No manifest merging.

## Install

1. Grab `Madify-v3.0.0-universal.apk` from [Releases](https://github.com/eren-coder07/madify-android/releases/latest) (or the arm64/armv7 APK for your phone)
2. Allow "install unknown apps" for your file manager
3. Install — it runs on Android 7.0+ and needs no other permissions

## Credits

- [Madify for Windows](https://github.com/madriztra/Madify) by **madriztra** — the original
- Fonts: [Inter](https://rsms.me/inter/) by Rasmus Andersson, [Space Grotesk](https://floriankarsten.github.io/space-grotesk/) by Florian Karsten (both OFL)
- Multi-profile support via [androidx.webkit](https://developer.android.com/reference/androidx/webkit/package-summary) ProfileStore (Apache 2.0)

## License

[MIT](LICENSE) — with love, for a smaller and calmer web.
