//! Thin, exception-safe raw JNI layer for Madify (over jni-sys).
//! Uses the `*A` (jvalue array) method variants so Rust never touches C varargs.

#![allow(clippy::missing_safety_doc)]

use jni_sys::*;
use std::ffi::{c_char, CStr, CString};

pub type Env = *mut JNIEnv;

/// A JNI reference safe to keep in our static App (main-thread only).
#[derive(Clone, Copy)]
pub struct G(pub jobject);
unsafe impl Send for G {}

// ---------------------------------------------------------------------------
// logging
// ---------------------------------------------------------------------------

unsafe extern "C" {
    fn __android_log_write(prio: i32, tag: *const c_char, text: *const c_char) -> i32;
}

pub fn log(msg: &str) {
    let tag = b"Madify\0";
    let mut body = msg.as_bytes().to_vec();
    body.push(0);
    unsafe {
        __android_log_write(4, tag.as_ptr() as *const c_char, body.as_ptr() as *const c_char);
    }
}

// ---------------------------------------------------------------------------
// vtable plumbing
// ---------------------------------------------------------------------------

#[inline]
pub unsafe fn vf(env: Env) -> &'static JNINativeInterface_ {
    &**env
}

#[inline]
fn cs(s: &str) -> CString {
    CString::new(s).unwrap_or_default()
}

// ---------------------------------------------------------------------------
// jvalue builders
// ---------------------------------------------------------------------------

#[inline]
pub fn jv_l(p: jobject) -> jvalue {
    jvalue { l: p }
}

#[inline]
pub fn jv_null() -> jvalue {
    unsafe { std::mem::MaybeUninit::zeroed().assume_init() }
}

#[inline]
pub fn jv_i(v: i32) -> jvalue {
    jvalue { i: v }
}

#[inline]
pub fn jv_z(v: bool) -> jvalue {
    jvalue { z: v as u8 }
}

#[inline]
pub fn jv_f(v: f32) -> jvalue {
    jvalue { f: v }
}

#[inline]
pub fn jv_j(v: i64) -> jvalue {
    jvalue { j: v }
}

// ---------------------------------------------------------------------------
// exception handling
// ---------------------------------------------------------------------------

pub fn check_ex(env: Env, where_: &str) {
    unsafe {
        if (vf(env).ExceptionCheck.unwrap())(env) != 0 {
            log(&format!("Java exception at {}", where_));
            (vf(env).ExceptionClear.unwrap())(env);
        }
    }
}

// ---------------------------------------------------------------------------
// classes, objects, methods
// ---------------------------------------------------------------------------

pub unsafe fn find_class(env: Env, name: &str) -> jobject {
    let r = (vf(env).FindClass.unwrap())(env, cs(name).as_ptr()) as jobject;
    if r.is_null() {
        check_ex(env, name);
    }
    r
}

pub unsafe fn new_obj(env: Env, class: &str, sig: &str, args: &[jvalue]) -> jobject {
    let cls = find_class(env, class);
    if cls.is_null() {
        return std::ptr::null_mut();
    }
    let mid = (vf(env).GetMethodID.unwrap())(
        env,
        cls as jclass,
        b"<init>\0".as_ptr() as *const c_char,
        cs(sig).as_ptr(),
    );
    if mid.is_null() {
        check_ex(env, class);
        return std::ptr::null_mut();
    }
    let r = (vf(env).NewObjectA.unwrap())(env, cls as jclass, mid, args.as_ptr()) as jobject;
    check_ex(env, class);
    r
}

/// Call an instance method returning an object.
pub unsafe fn call_obj(env: Env, obj: jobject, name: &str, sig: &str, args: &[jvalue]) -> jobject {
    if obj.is_null() {
        return std::ptr::null_mut();
    }
    let cls = (vf(env).GetObjectClass.unwrap())(env, obj as jclass);
    let mid = (vf(env).GetMethodID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if mid.is_null() {
        check_ex(env, name);
        return std::ptr::null_mut();
    }
    let r = (vf(env).CallObjectMethodA.unwrap())(env, obj as jclass, mid, args.as_ptr()) as jobject;
    check_ex(env, name);
    r
}

pub unsafe fn call_void(env: Env, obj: jobject, name: &str, sig: &str, args: &[jvalue]) {
    if obj.is_null() {
        return;
    }
    let cls = (vf(env).GetObjectClass.unwrap())(env, obj as jclass);
    let mid = (vf(env).GetMethodID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if mid.is_null() {
        check_ex(env, name);
        return;
    }
    (vf(env).CallVoidMethodA.unwrap())(env, obj as jclass, mid, args.as_ptr());
    check_ex(env, name);
}

pub unsafe fn call_bool(env: Env, obj: jobject, name: &str, sig: &str, args: &[jvalue]) -> bool {
    if obj.is_null() {
        return false;
    }
    let cls = (vf(env).GetObjectClass.unwrap())(env, obj as jclass);
    let mid = (vf(env).GetMethodID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if mid.is_null() {
        check_ex(env, name);
        return false;
    }
    let r = (vf(env).CallBooleanMethodA.unwrap())(env, obj as jclass, mid, args.as_ptr());
    check_ex(env, name);
    r != 0
}

#[allow(dead_code)]
pub unsafe fn call_i32(env: Env, obj: jobject, name: &str, sig: &str, args: &[jvalue]) -> i32 {
    if obj.is_null() {
        return 0;
    }
    let cls = (vf(env).GetObjectClass.unwrap())(env, obj as jclass);
    let mid = (vf(env).GetMethodID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if mid.is_null() {
        check_ex(env, name);
        return 0;
    }
    let r = (vf(env).CallIntMethodA.unwrap())(env, obj as jclass, mid, args.as_ptr());
    check_ex(env, name);
    r
}

pub unsafe fn call_static_obj(env: Env, class: &str, name: &str, sig: &str, args: &[jvalue]) -> jobject {
    let cls = find_class(env, class);
    if cls.is_null() {
        return std::ptr::null_mut();
    }
    let mid = (vf(env).GetStaticMethodID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if mid.is_null() {
        check_ex(env, name);
        return std::ptr::null_mut();
    }
    let r = (vf(env).CallStaticObjectMethodA.unwrap())(env, cls, mid, args.as_ptr()) as jobject;
    check_ex(env, name);
    r
}

pub unsafe fn call_static_bool(env: Env, class: &str, name: &str, sig: &str, args: &[jvalue]) -> bool {
    let cls = find_class(env, class);
    if cls.is_null() {
        return false;
    }
    let mid = (vf(env).GetStaticMethodID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if mid.is_null() {
        check_ex(env, name);
        return false;
    }
    let r = (vf(env).CallStaticBooleanMethodA.unwrap())(env, cls, mid, args.as_ptr());
    check_ex(env, name);
    r != 0
}

pub unsafe fn call_static_void(env: Env, class: &str, name: &str, sig: &str, args: &[jvalue]) {
    let cls = find_class(env, class);
    if cls.is_null() {
        return;
    }
    let mid = (vf(env).GetStaticMethodID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if mid.is_null() {
        check_ex(env, name);
        return;
    }
    (vf(env).CallStaticVoidMethodA.unwrap())(env, cls, mid, args.as_ptr());
    check_ex(env, name);
}

pub unsafe fn get_static_i32(env: Env, class: &str, name: &str) -> i32 {
    let cls = find_class(env, class);
    if cls.is_null() {
        return 0;
    }
    let fid = (vf(env).GetStaticFieldID.unwrap())(env, cls, cs(name).as_ptr(), b"I\0".as_ptr() as *const c_char);
    if fid.is_null() {
        check_ex(env, name);
        return 0;
    }
    let r = (vf(env).GetStaticIntField.unwrap())(env, cls, fid);
    check_ex(env, name);
    r
}

// ---------------------------------------------------------------------------
// fields
// ---------------------------------------------------------------------------

pub unsafe fn get_i32_field(env: Env, obj: jobject, name: &str, sig: &str) -> i32 {
    let cls = (vf(env).GetObjectClass.unwrap())(env, obj as jclass);
    let fid = (vf(env).GetFieldID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if fid.is_null() {
        check_ex(env, name);
        return 0;
    }
    let r = (vf(env).GetIntField.unwrap())(env, obj as jclass, fid);
    check_ex(env, name);
    r
}

pub unsafe fn get_f32_field(env: Env, obj: jobject, name: &str, sig: &str) -> f32 {
    let cls = (vf(env).GetObjectClass.unwrap())(env, obj as jclass);
    let fid = (vf(env).GetFieldID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if fid.is_null() {
        check_ex(env, name);
        return 0.0;
    }
    let r = (vf(env).GetFloatField.unwrap())(env, obj as jclass, fid);
    check_ex(env, name);
    r
}

pub unsafe fn set_i32_field(env: Env, obj: jobject, name: &str, sig: &str, value: i32) {
    let cls = (vf(env).GetObjectClass.unwrap())(env, obj as jclass);
    let fid = (vf(env).GetFieldID.unwrap())(env, cls, cs(name).as_ptr(), cs(sig).as_ptr());
    if fid.is_null() {
        check_ex(env, name);
        return;
    }
    (vf(env).SetIntField.unwrap())(env, obj as jclass, fid, value);
    check_ex(env, name);
}

// ---------------------------------------------------------------------------
// strings
// ---------------------------------------------------------------------------

pub unsafe fn to_rust(env: Env, s: jobject) -> Option<String> {
    if s.is_null() {
        return None;
    }
    let p = (vf(env).GetStringUTFChars.unwrap())(env, s as jstring, std::ptr::null_mut());
    if p.is_null() {
        return None;
    }
    let out = CStr::from_ptr(p).to_string_lossy().into_owned();
    (vf(env).ReleaseStringUTFChars.unwrap())(env, s as jstring, p);
    Some(out)
}

pub unsafe fn to_java(env: Env, s: &str) -> jobject {
    let r = (vf(env).NewStringUTF.unwrap())(env, cs(s).as_ptr()) as jobject;
    check_ex(env, "NewStringUTF");
    r
}

pub unsafe fn str_of(env: Env, obj: jobject, name: &str, sig: &str, args: &[jvalue]) -> Option<String> {
    to_rust(env, call_obj(env, obj, name, sig, args))
}

/// Helper for &[jvalue] argument lists that mix strings and objects.
pub fn str_arg(env: Env, s: &str) -> jvalue {
    unsafe { jv_l(to_java(env, s)) }
}

// ---------------------------------------------------------------------------
// arrays
// ---------------------------------------------------------------------------

pub unsafe fn array_len(env: Env, arr: jobject) -> i32 {
    if arr.is_null() {
        return 0;
    }
    (vf(env).GetArrayLength.unwrap())(env, arr as jobjectArray)
}

pub unsafe fn array_get(env: Env, arr: jobject, idx: i32) -> jobject {
    if arr.is_null() {
        return std::ptr::null_mut();
    }
    (vf(env).GetObjectArrayElement.unwrap())(env, arr as jobjectArray, idx)
}

pub unsafe fn global_ref(env: Env, obj: jobject) -> G {
    let r = if obj.is_null() {
        std::ptr::null_mut()
    } else {
        (vf(env).NewGlobalRef.unwrap())(env, obj as jclass) as jobject
    };
    G(r)
}

/// Release a global reference (for pooled / destroyed WebViews).
pub unsafe fn del_global(env: Env, g: &G) {
    if !g.0.is_null() {
        (vf(env).DeleteGlobalRef.unwrap())(env, g.0 as jclass);
    }
}

/// Evaluate JavaScript in a WebView (fire and forget).
pub unsafe fn eval_js(env: Env, webview: jobject, js: &str) {
    let script = to_java(env, js);
    call_void(
        env,
        webview,
        "evaluateJavascript",
        "(Ljava/lang/String;Landroid/webkit/ValueCallback;)V",
        &[jv_l(script), jv_null()],
    );
}

/// JSON-escape a string for embedding in JavaScript.
pub fn jesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\'' => out.push_str("\\'"),
            '<' => out.push_str("\\u003c"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Percent-encode a URL component.
pub fn pct(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
