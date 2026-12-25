//! Madify for Android — the tiny pure-Rust browser core.
//!
//! No Kotlin. No hand-written Java. The only Java is a ~40-line JNI shim that
//! build.rs generates at compile time; every feature below is Rust.

mod adblock;
mod browser;
mod ext;
mod jnihelp;
mod state;

use jni_sys::*;

// ---------------------------------------------------------------------------
// MadifyActivity natives
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyActivity_nativeOnCreate(env: *mut JNIEnv, thiz: jobject) {
    browser::on_create(env, thiz);
}

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyActivity_nativeOnResume(env: *mut JNIEnv, _thiz: jobject) {
    browser::on_resume(env);
}

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyActivity_nativeOnPause(env: *mut JNIEnv, _thiz: jobject) {
    browser::on_pause(env);
}

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyActivity_nativeOnDestroy(env: *mut JNIEnv, _thiz: jobject) {
    browser::on_destroy(env);
}

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyActivity_nativeOnKey(
    env: *mut JNIEnv,
    _thiz: jobject,
    key_code: i32,
) -> u8 {
    if browser::on_key(env, key_code) {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// MadifyHook natives (universal InvocationHandler)
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyHook_nativeInvoke(
    env: *mut JNIEnv,
    _thiz: jobject,
    proxy: jobject,
    method: jobject,
    args: jobject,
) -> jobject {
    browser::on_invoke(env, proxy, method, args);
    std::ptr::null_mut()
}

// ---------------------------------------------------------------------------
// MadifyWebViewClient natives
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyWebViewClient_shouldOverrideUrlLoading(
    env: *mut JNIEnv,
    _thiz: jobject,
    _webview: jobject,
    url: jobject,
) -> u8 {
    let url = unsafe { jnihelp::to_rust(env, url).unwrap_or_default() };
    if browser::should_override_url(env, &url) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyWebViewClient_shouldInterceptRequest(
    env: *mut JNIEnv,
    _thiz: jobject,
    _webview: jobject,
    request: jobject,
) -> jobject {
    browser::should_intercept(env, request)
}

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyWebViewClient_onPageStarted(
    env: *mut JNIEnv,
    _thiz: jobject,
    _webview: jobject,
    url: jobject,
    _favicon: jobject,
) {
    let url = unsafe { jnihelp::to_rust(env, url).unwrap_or_default() };
    browser::on_page_started(env, &url);
}

#[no_mangle]
pub extern "system" fn Java_io_github_madriztra_madify_MadifyWebViewClient_onPageFinished(
    env: *mut JNIEnv,
    _thiz: jobject,
    _webview: jobject,
    url: jobject,
) {
    let url = unsafe { jnihelp::to_rust(env, url).unwrap_or_default() };
    browser::on_page_finished(env, &url);
}
