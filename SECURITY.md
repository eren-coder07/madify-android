# Security policy

## Supported versions

The latest release and the `main` branch receive security fixes.

## Reporting a vulnerability

Please open a [security advisory](https://github.com/eren-coder07/madify-android/security/advisories/new) instead of a public issue. You will get an answer as soon as possible.

Please do not report through public GitHub issues, chat, or social media.

## Scope

- This app renders pages with the Android System WebView. Vulnerabilities in the WebView engine itself belong to the Chromium project and Google.
- The ad blocklist is a convenience, not a security boundary.
- Downloads are saved with the name the server suggests, sanitized to a safe file name, and stored via the system's MediaStore.
