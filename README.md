<p align="center">
  <img src="docs/icon.png" width="128" alt="Madify for Android icon">
</p>

<h1 align="center">Madify for Android</h1>

<p align="center"><b>A lightweight web browser for Android — the Madify browser, ported from Rust on Windows to Kotlin on Android.</b></p>

<p align="center">
  <a href="https://github.com/eren-coder07/madify-android/actions/workflows/android.yml"><img src="https://img.shields.io/github/actions/workflow/status/eren-coder07/madify-android/android.yml?branch=main&color=e02a55&label=build" alt="Build status"></a>
  <img src="https://img.shields.io/badge/Android-8.0%2B-ff7a2f" alt="Android 8.0 and up">
  <img src="https://img.shields.io/badge/Kotlin-2.0-ffa63a" alt="Kotlin 2.0">
  <img src="https://img.shields.io/badge/UI-Jetpack%20Compose-e02a55" alt="Jetpack Compose">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2fa463" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#install"><b>Install</b></a>
  &nbsp;·&nbsp; <a href="#signature-features">Features</a>
  &nbsp;·&nbsp; <a href="#feature-parity">Parity</a>
  &nbsp;·&nbsp; <a href="#build-from-source">Build</a>
  &nbsp;·&nbsp; <a href="#faq">FAQ</a>
</p>

![Madify for Android banner with the Living Crater volcano](docs/banner.png)

**Madify for Android is a port of [Madify](https://github.com/madriztra/Madify)**, the free, lightweight web browser for Windows 10 and 11 written in Rust. This project carries the same ideas to Android: it has 12 color themes, encrypted DNS, ad and tracker blocking, a download manager, and private tabs that close themselves — plus the same Living Crater, Ember tabs, fire meter, and memory limit.

Web pages are rendered by the **Android System WebView (Chromium)**, which every Android device already includes, so sites work the way you expect. The whole interface — tabs, toolbar, settings, home page — is native Kotlin with Jetpack Compose.

## Signature features

| | |
| --- | --- |
| **Living Crater** | A volcano on your home page, drawn live on a Compose canvas. Its lava grows as memory use rises, its sky follows the time of day, and embers rise from the crater. |
| **Ember tab** | A private tab that burns itself, its history, and its cookies after 5 to 60 minutes. Your normal tabs stay signed in. |
| **Fire meter** | Live memory use in the toolbar, turning green, orange, and red. One tap puts every other tab to sleep without closing it. |
| **Memory limit** | Choose a ceiling. Past it, tabs you are not looking at go to sleep right away. |

## Everything else

- **12 themes** that recolor the whole app — Fire, Purple, Ocean, Forest, Gold, Rose, Ice, Neon, Sunset, Matcha, Coffee, Graphite — with dark mode, AMOLED black, and a soft light mode
- **6 built-in wallpapers** (Crater, Ember, Aurora, Batik, Moon, Smoke), or your own image
- **Downloads** with real speed, pause, resume, and a folder of your choice (`Downloads/Madify`)
- **Encrypted DNS**: Google, Cloudflare, Quad9, AdGuard, OpenDNS, CleanBrowsing, or your own server
- **Ad and tracker blocking** for common ad networks and trackers, plus YouTube and Spotify ads
- **Page translation** right in place, in 22 languages
- **Bookmarks, history, and session restore**, all stored on your device
- **Find in page**, per-site zoom, an option to darken sites without a dark mode, and stop autoplay
- **Five search engines**: Google, DuckDuckGo, Bing, Brave, and Startpage
- **Six languages:** English, Indonesia, Español, 中文, العربية (right-to-left layout), Tiếng Việt — the same six as the original
- Sites that never sleep, for music, chat, and long-running pages
- Update notices inside the browser, checked against the GitHub Releases of this repo

## Feature parity

| Feature | Windows (original) | Android (this port) |
| --- | --- | --- |
| Living Crater home page | ✅ | ✅ Live canvas, same idea |
| Ember tabs | ✅ | ✅ Cookies of visited domains are burned on close |
| Fire meter and memory limit | ✅ | ✅ |
| 12 themes, dark / light / AMOLED | ✅ | ✅ Same 12 theme names |
| 6 wallpapers + custom image | ✅ | ✅ Same 6 wallpaper names |
| Downloads with speed, pause, resume | ✅ | ✅ Saves to `Downloads/Madify` |
| Encrypted DNS (6 providers + custom) | ✅ | ✅ For Madify's own traffic; pages use system Private DNS |
| Ad, tracker, YouTube, Spotify blocking | ✅ | ✅ |
| Page translation (22 languages) | ✅ | ✅ |
| Bookmarks, history, session restore | ✅ | ✅ |
| Find in page, per-site zoom, darken sites | ✅ | ✅ |
| 6 interface languages | ✅ | ✅ |
| Chrome extensions | ✅ WebView2 supports them | ❌ Not possible on Android WebView — see roadmap |
| Profiles, tab groups, pinned tabs | ✅ | 🕐 Planned |
| Reader mode, media downloads (HLS) | ✅ | 🕐 Planned |
| Password import from CSV | ✅ | ❌ Android apps use the system autofill instead |
| Media downloads for direct video/audio | ✅ | 🕐 Planned |
| Engine | Rust + Win32 + WebView2 | Kotlin + Jetpack Compose + System WebView |

## Install

### Download the APK

1. Go to [Releases](https://github.com/eren-coder07/madify-android/releases/latest).
2. Download **Madify-vX.X.X.apk**.
3. Open it and allow installing from this source. No special permissions are needed to start.

APKs are built in public by GitHub Actions, so the file comes straight from this source code. They are debug-signed for convenience — check the Actions run for your tag if you want to confirm.

### Requirements

- Android 8.0 (API 26) or newer
- The Android System WebView, which every Android 8+ device updates through Play

## Build from source

```bash
git clone https://github.com/eren-coder07/madify-android.git
cd madify-android
./gradlew assembleDebug
# APK at app/build/outputs/apk/debug/app-debug.apk
```

Or open the folder in **Android Studio** (Ladybug or newer) and press Run. Requires JDK 17.

## Gestures

| Action | Result |
| --- | --- |
| Address bar + **Go** | Search, or open an address |
| Star in the address bar | Bookmark this page |
| Tap the **fire meter** | Put every other tab to sleep |
| Flame **+** in the tab bar | New Ember tab |
| Wallpaper button on the home page | Cycle through the 6 built-in wallpapers |
| System back | Previous page, then close find bar, then leave the app |

## Privacy

Bookmarks, history, and settings stay on your device. Madify for Android has no server of its own and collects no usage data. It contacts GitHub to look for new versions of itself, and you can turn that off in **Settings → General**. When you translate a page, that text is sent to Google Translate. Pages are rendered by the Android System WebView, which follows Android's own privacy terms.

## FAQ

**Is Madify for Android free?**
Yes. It has no ads of its own or paid features, and you do not need an account.

**Is it a Chromium browser?**
Web pages are rendered by the Android System WebView, which is based on Chromium. The tabs, toolbar, menus, settings, and home page are Madify's own Kotlin code.

**How is this related to the original Madify?**
It is an independent port of the same idea to a different platform, with permission granted by the MIT license. The original lives at [madriztra/Madify](https://github.com/madriztra/Madify) (source at [madriztra/Madify-Source](https://github.com/madriztra/Madify-Source)). This repo is not the official Madify app for Windows.

**Does it block ads?**
It blocks common ad networks and trackers, and hides YouTube and Spotify ads. Spotify audio ads mixed into the music stream cannot be removed.

**Can I change the DNS server?**
Yes, in **Settings → Encrypted DNS**. Madify's own downloads, media, and update checks use the provider you pick. Web pages follow your system-wide **Private DNS** — turn it on in Android Settings → Network → Private DNS, and the app links you there.

**Why can't I install Chrome extensions?**
Android's WebView cannot load extensions. It is a platform limit, not a missing feature of this port.

**How much memory does it use?**
Before you open a website, only the home page is running. The fire meter shows the current total, and the memory limit puts idle tabs to sleep.

## Roadmap

- Tab groups and pinned tabs
- Reader mode and media downloads for direct video and audio files
- Bookmark folders and import from other browsers
- Per-profile cookie isolation for Ember tabs using AndroidX WebKit profiles

## Feedback

If Madify for Android is useful to you, **a star helps other people find it**.

Found a problem or have an idea? [Open an issue](https://github.com/eren-coder07/madify-android/issues). Want to help with the code? Pull requests are welcome — see [how to contribute](CONTRIBUTING.md).

## Credits

- [Madify](https://github.com/madriztra/Madify) and its author **madriztra** — for the original browser, its features, its themes and wallpaper names, and the MIT license that makes this port possible.
- The Madify flame logo belongs to the original project and is used here with attribution under the MIT license.

---

© 2026 Madify for Android contributors. Released under the [MIT license](LICENSE); derived from Madify © 2026 madriztra, also MIT.
