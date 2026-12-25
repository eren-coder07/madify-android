# Contributing to Madify for Android

Thank you for helping port Madify to Android.

## Before you start

- This is a port of [Madify](https://github.com/madriztra/Madify) for Windows. Read its README to understand what the original does and how it speaks: short sentences, plain words, no hype.
- The stack is Kotlin 2.0, Jetpack Compose (Material 3), DataStore, and the Android System WebView. No new heavyweight frameworks without a discussion first.

## How to contribute

1. [Open an issue](https://github.com/eren-coder07/madify-android/issues/new) for bugs and ideas. For a bug, include your Android version, the steps to reproduce, and what you expected.
2. Fork the repo, create a branch from `main`, and keep one branch per change.
3. Build with `./gradlew assembleDebug` (JDK 17) and make sure it passes.
4. Keep user-visible text in `app/src/main/res/values/strings.xml`, and translate it into the other five languages (`values-in`, `values-es`, `values-zh`, `values-ar`, `values-vi`) when you add a string.
5. Open a pull request with a short description of what changed and why.

## Code style

- Kotlin official style, four-space indent.
- New browser features should mirror the original Windows app's behavior where the platform allows, and say so honestly in the README when they cannot.

## Reporting a security problem

See [SECURITY.md](SECURITY.md).
