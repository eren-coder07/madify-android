//! Madify for Android — build script.
//!
//! The Android platform requires a Java entry point. Madify keeps **zero**
//! committed Kotlin/Java sources: `build.rs` synthesizes a ~40-line JNI shim
//! into `OUT_DIR` at build time, and `apk.sh` compiles it with javac + d8.
//! Every piece of browser logic lives in Rust (`src/`).

use std::env;
use std::fs;
use std::path::Path;

const HEADER: &str = "package io.github.madriztra.madify;\n\n";

const ACTIVITY: &str = r#"/**
 * GENERATED at build time by build.rs — do not edit by hand.
 * The only Java in Madify: forwards the Android lifecycle to Rust.
 */
public class MadifyActivity extends android.app.Activity {
    static { System.loadLibrary("madify"); }

    public native void nativeOnCreate();
    public native void nativeOnResume();
    public native void nativeOnPause();
    public native void nativeOnDestroy();
    public native boolean nativeOnKey(int keyCode);

    @Override protected void onCreate(android.os.Bundle b) {
        super.onCreate(b);
        nativeOnCreate();
    }
    @Override protected void onResume() { super.onResume(); nativeOnResume(); }
    @Override protected void onPause() { nativeOnPause(); super.onPause(); }
    @Override protected void onDestroy() { nativeOnDestroy(); super.onDestroy(); }
    @Override public boolean onKeyDown(int keyCode, android.view.KeyEvent e) {
        return nativeOnKey(keyCode) || super.onKeyDown(keyCode, e);
    }
}
"#;

const HOOK: &str = r#"/**
 * GENERATED at build time by build.rs — do not edit by hand.
 * A universal InvocationHandler: lets Rust implement any Java interface
 * (Runnable, DownloadListener, ValueCallback, ...) via java.lang.reflect.Proxy.
 */
public class MadifyHook implements java.lang.reflect.InvocationHandler {
    public MadifyHook() {}

    @Override public Object invoke(Object proxy, java.lang.reflect.Method m, Object[] args) throws Throwable {
        return nativeInvoke(proxy, m, args);
    }

    public native Object nativeInvoke(Object proxy, java.lang.reflect.Method m, Object[] args);
}
"#;

const CLIENT: &str = r#"/**
 * GENERATED at build time by build.rs — do not edit by hand.
 * WebViewClient with native hooks: ad/tracker blocking and URL handling.
 */
public class MadifyWebViewClient extends android.webkit.WebViewClient {
    public MadifyWebViewClient() {}

    @Override public native boolean shouldOverrideUrlLoading(android.webkit.WebView v, String url);
    @Override public native android.webkit.WebResourceResponse shouldInterceptRequest(android.webkit.WebView v, android.webkit.WebResourceRequest r);
    @Override public native void onPageStarted(android.webkit.WebView v, String url, android.graphics.Bitmap favicon);
    @Override public native void onPageFinished(android.webkit.WebView v, String url);
}
"#;

fn main() {
    // liblog for Android logcat logging from Rust
    println!("cargo:rustc-link-lib=log");
    println!("cargo:rerun-if-changed=build.rs");

    let out = env::var("OUT_DIR").expect("OUT_DIR");
    let pkg_dir = Path::new(&out).join("shim").join("io").join("github").join("madriztra").join("madify");
    fs::create_dir_all(&pkg_dir).expect("create shim dir");

    fs::write(pkg_dir.join("MadifyActivity.java"), format!("{}{}", HEADER, ACTIVITY)).expect("write MadifyActivity.java");
    fs::write(pkg_dir.join("MadifyHook.java"), format!("{}{}", HEADER, HOOK)).expect("write MadifyHook.java");
    fs::write(pkg_dir.join("MadifyWebViewClient.java"), format!("{}{}", HEADER, CLIENT)).expect("write MadifyWebViewClient.java");
}
