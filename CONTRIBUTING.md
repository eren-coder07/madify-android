# Contributing to Madify for Android

Thanks for helping keep Madify tiny.

## Ground rules

1. **No Kotlin, no hand-written Java.** If the app needs a new Java hook,
   extend the shim generated in `build.rs` — it stays under ~40 lines and
   stays generated.
2. **No new heavy dependencies.** Madify currently depends on `jni-sys` and
   nothing else. If a feature needs a crate, it needs a good size excuse.
3. **The APK stays under 2 MB.** Prefer `include_str!` over assets, `opt-level = "z"`
   over features.
4. **No telemetry, no new permissions.** `INTERNET` is the whole list.

## Development loop

```bash
# Android SDK layout (adjust paths to yours):
export ANDROID_JAR=$SDK/platforms/android-34/android.jar
export BT_DIR=$SDK/build-tools/34.0.0
export NDK_DIR=$SDK/ndk/27.2.12479018

cargo check --target aarch64-linux-android   # fast Rust iteration
./apk.sh                                      # full APK build

# Preview the embedded UI without a device:
python3 -m http.server 8777
# open http://localhost:8777/scripts/preview.html
```

## Pull requests

- One feature per PR, with a line in `CHANGELOG.md` under **Unreleased**.
- Screenshots for UI changes (the `scripts/preview.html` harness makes them easy).
