<p align="center"><img src="images/icon.png" width="110" alt="Madify icon"></p>

<h1 align="center">Madify for Android</h1>

<p align="center"><b>A lightweight web browser for Android, written in pure Rust.</b></p>

<p align="center">
  <a href="https://github.com/eren-coder07/madify-android/releases/latest"><img src="https://img.shields.io/github/v/release/eren-coder07/madify-android?color=e02a55&label=version" alt="Latest version"></a>
  <img src="https://img.shields.io/badge/APK-389%20KB-ffa63a" alt="APK size 389 KB">
  <img src="https://img.shields.io/badge/Rust-100%25-e02a55?logo=rust" alt="Written in Rust">
  <img src="https://img.shields.io/badge/Kotlin-0%20lines-8b92a3" alt="Zero Kotlin">
  <img src="https://img.shields.io/badge/Gradle-none-8b92a3" alt="No Gradle">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-4d9fff" alt="MIT license"></a>
</p>

<p align="center">
  <a href="https://github.com/eren-coder07/madify-android/releases/latest"><b>Download APK</b></a>
  &nbsp;·&nbsp; <a href="#build-from-source">Build from source</a>
  &nbsp;·&nbsp; <a href="#how-is-this-pure-rust">How is this pure Rust?</a>
  &nbsp;·&nbsp; <a href="https://github.com/madriztra/Madify">Windows original</a>
</p>

<p align="center">
  <table>
    <tr>
      <td><img src="images/home.png" alt="Madify home page with the Living Crater" width="200"></td>
      <td><img src="images/menu.png" alt="Tabs, Ember tab and actions" width="200"></td>
      <td><img src="images/settings.png" alt="Settings with 12 themes" width="200"></td>
      <td><img src="images/home-light.png" alt="Soft Light theme" width="200"></td>
    </tr>
  </table>
</p>

**Madify is a free, lightweight web browser for Android** — a port of [Madify for Windows](https://github.com/madriztra/Madify) by madriztra. It has 12 color themes, ad and tracker blocking, an Ember tab that burns itself, a download queue, page translation, and six languages — all inside a **389 KB APK**. That is smaller than the icon of most other browsers.

## Why Madify

The entire browser core — window, tabs, settings, downloads, ad blocking — is native Rust, about 330 KB compiled. Web pages are rendered by Android's System WebView (Chromium), which every Android device already includes, so sites work the way you expect. No Kotlin, no Jetpack Compose, no Gradle, no bundled browser engine — nothing you don't need.

| | |
| --- | --- |
| **Living Crater** | A volcano on your home page. Its lava glow follows your battery, its sky follows the time of day, and embers rise from the crater. |
| **Ember tab** | A tab that burns itself after 5, 15, 30 or 60 minutes — wiping cookies, site data and history. Your normal tabs stay signed in. |
| **12 themes** | Midnight, AMOLED black, Graphite, Ember, Forest, Ocean, Plum, Rose, Coffee, Soft Light, Paper and Mint — they recolor the whole browser, including the system bars. |
| **Shield** | Hosts-based ad and tracker blocking for 150+ networks (DoubleClick, Criteo, Taboola, Outbrain, ScoreCard, Hotjar and friends), enforced in Rust before requests reach the network. |

## Everything else

- **Downloads** with notifications, resume and a folder of your choice, powered by Android's DownloadManager
- **Page translation** via Google Translate, in place
- **Six languages:** English, Indonesia, Español, 中文, العربية (right-to-left), Tiếng Việt
- **Encrypted DNS** for every app via Android Private DNS (one-line guide built into Settings)
- **Tab switcher with session restore** — your tabs come back when the process dies
- **Desktop site** toggle per session, real back-button behavior, external links (mailto, tel, market…) handed to the right apps
- **No telemetry. Ever.** Madify has no server, contacts nothing for updates, and asks for exactly one permission: `INTERNET`

## How is this pure Rust?

Android requires a Java entry point — so Madify keeps it to the absolute minimum, and even that is not hand-written:

```
madify-android/
├── src/            ← the whole browser, 100% Rust (~1,100 lines)
│   ├── browser.rs  ← UI construction, control tick, downloads, themes
│   ├── adblock.rs  ← the 150+ host shield
│   ├── jnihelp.rs  ← a tiny raw-JNI layer (uses jvalue*A variants)
│   └── state.rs    ← session persistence, no serde, no JSON
├── build.rs        ← Rust that GENERATES the ~40-line Java shim at compile time
├── assets/         ← the HTML chrome, embedded into the Rust binary
└── apk.sh          ← cargo + aapt2 + javac/d8 + zipalign + apksigner — no Gradle
```

- **Zero committed `.java` / `.kt` files.** The only Java in the app — a 40-line shim that forwards the activity lifecycle into Rust — is synthesized by `build.rs` into `OUT_DIR` when you compile.
- **The browser shell is embedded in the Rust binary.** The home page, toolbar, tab drawer, settings panel, 12 themes and all six languages are compiled into `libmadify.so` via `include_str!`.
- **Rust drives Android over raw JNI.** Two WebViews (toolbar + content) are created, resized and navigated from Rust; a 250 ms control tick reads the chrome UI through a cookie command channel and acts on it.
- **`java.lang.reflect.Proxy` + a generated `InvocationHandler`** let Rust implement Java interfaces (Runnable, DownloadListener, ValueCallback) without a single hand-written listener class.

The result: **14 files in the APK, 330 KB of which is the Rust core.**

## Install

1. Download **Madify-v2.0.0-arm64.apk** from the [latest release](https://github.com/eren-coder07/madify-android/releases/latest) (arm64-v8a — every modern Android phone).
2. Open it and install. Play Protect may ask for confirmation on sideloaded apps.
3. Compare the SHA-256 on the release page if you want to be sure.

**Requirements:** Android 7.0+ (arm64). x86_64 emulators can build from source.

## Build from source

You need Rust (`rustup target add aarch64-linux-android`), JDK 17+, Android build-tools 34, platform android-34 and NDK r27 — then:

```bash
./apk.sh          # → out/Madify-v2.0.0-arm64.apk (~390 KB)
./apk.sh universal  # arm64 + armv7 + x86_64 in one APK
```

No Gradle. No wrapper downloads. A GitHub Actions workflow (`.github/workflows/release.yml`) builds the APK on every push and attaches it to releases automatically.

## Differences from the Windows version

| Windows Madify | Android port |
| --- | --- |
| WebView2 (Chromium, ~bundled) | System WebView (Chromium, already on your device) |
| Encrypted DNS built in | Android **Private DNS** (system-wide, guide in Settings) |
| Extensions (.crx) | Not yet — on the roadmap |
| Real memory fire meter | Crater follows **battery** instead (Android gives Rust no memory API) |
| Media downloads / HLS | Direct file downloads via DownloadManager |

## FAQ

**Is it really pure Rust?** Every line of committed code is Rust except the manifest and two XML resource files. The Java shim is generated at build time by Rust, and the browser UI is HTML embedded in the Rust binary. `git grep -il kotlin` finds nothing.

**How can a browser be 389 KB?** It doesn't carry an engine. Chromium already lives in your phone as the System WebView; Madify is a 330 KB Rust control plane for it. That's the same trick the Windows original plays with WebView2.

**Does the shield break sites?** The list is deliberately conservative — ad and analytics networks only. Sites that misbehave can be loaded with the shield... well, watch the roadmap.

**Why does the crater care about my battery?** The Windows crater follows RAM; Android only exposes memory to Java. Battery is the honest substitute — and the Battery API is read by the home page itself, not by us.

## Roadmap

- [ ] Per-site shield toggle and custom filter lists
- [ ] In-app download manager UI (progress, speed, pause)
- [ ] Search suggestions
- [ ] Full-profile private browsing (isolated WebView profile)
- [ ] Bookmarks manager with folders and import/export
- [ ] x86_64 and armv7 release APKs

## Credits

Madify for Android is a port of **[Madify](https://github.com/madriztra/Madify)** by **madriztra** — a Rust browser for Windows 10/11. The launcher icon and the Living Crater concept belong to the original project. Both projects are MIT licensed; see [LICENSE](LICENSE).

*Madify for Android is an independent port and is not affiliated with or endorsed by the original author — but it is built with the same love for tiny software.*
