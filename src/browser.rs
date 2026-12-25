//! The Madify browser core: builds the UI (two WebViews in a vertical
//! LinearLayout), drives them from Rust over JNI, and talks to the embedded
//! HTML chrome through a cookie command channel + a 250 ms control tick.
//!
//! All of this runs on the Android main thread (activity lifecycle, Handler
//! ticks and listener proxies arrive there), so every JNI call is on the
//! WebView's own UI thread — thread-check safe by construction.

use crate::adblock;
use crate::jnihelp::*;
use crate::state;
use jni_sys::*;
use std::sync::Mutex;

const HOME_ORIGIN: &str = "https://home.madify.app/";
const BG_COLOR: i32 = 0xFF0B0D10u32 as i32;
const TICK_MS: i64 = 250;
const DESKTOP_UA: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

const CHROME_HTML: &str = include_str!("../assets/chrome.html");
const HOME_HTML: &str = include_str!("../assets/home.html");

struct App {
    activity: G,
    handler: G,
    runner: G,
    chrome: G,
    content: G,
    files_dir: String,
    density: f32,
    screen_h: i32,
    last_url: String,
    last_nonce: String,
}

static APP: Mutex<Option<App>> = Mutex::new(None);

fn with_app<R>(env: Env, f: impl FnOnce(&mut App, Env) -> R) -> Option<R> {
    let mut slot = APP.lock().ok()?;
    let app = slot.as_mut()?;
    Some(f(app, env))
}

// ---------------------------------------------------------------------------
// Boot
// ---------------------------------------------------------------------------

pub fn on_create(env: Env, activity: jobject) {
    unsafe {
        log("native init: building UI");
        check_ex(env, "on_create");

        let g_activity = global_ref(env, activity);

        // Files dir for state persistence
        let files = call_obj(env, activity, "getFilesDir", "()Ljava/io/File;", &[]);
        let files_dir = if !files.is_null() {
            str_of(env, files, "getAbsolutePath", "()Ljava/lang/String;", &[]).unwrap_or_default()
        } else {
            String::new()
        };

        // Display metrics for px conversion
        let metrics = {
            let res = call_obj(env, activity, "getResources", "()Landroid/content/res/Resources;", &[]);
            if res.is_null() {
                std::ptr::null_mut()
            } else {
                call_obj(env, res, "getDisplayMetrics", "()Landroid/util/DisplayMetrics;", &[])
            }
        };
        let density = if metrics.is_null() { 2.0 } else { get_f32_field(env, metrics, "density", "F") };
        let screen_h = if metrics.is_null() { 2000 } else { get_i32_field(env, metrics, "heightPixels", "I") };
        let bar_px = (56.0 * density) as i32;

        // Two WebViews: chrome bar on top, content below — built from pure Rust.
        let chrome = new_obj(env, "android/webkit/WebView", "(Landroid/content/Context;)V", &[jv_l(activity)]);
        let content = new_obj(env, "android/webkit/WebView", "(Landroid/content/Context;)V", &[jv_l(activity)]);
        if chrome.is_null() || content.is_null() {
            log("FATAL: could not create WebView");
            return;
        }

        configure(env, chrome, true);
        configure(env, content, false);
        call_void(env, content, "setBackgroundColor", "(I)V", &[jv_i(BG_COLOR)]);

        // WebViewClient (ads + URL handling) — the generated native subclass.
        let client = new_obj(env, "io/github/madriztra/madify/MadifyWebViewClient", "()V", &[]);
        if !client.is_null() {
            call_void(env, content, "setWebViewClient", "(Landroid/webkit/WebViewClient;)V", &[jv_l(client)]);
        }
        // DownloadListener via Proxy over the generated InvocationHandler.
        let dl = make_proxy(env, activity, "android/webkit/DownloadListener");
        if !dl.is_null() {
            call_void(env, content, "setDownloadListener", "(Landroid/webkit/DownloadListener;)V", &[jv_l(dl)]);
        }

        // LinearLayout: chrome bar (56dp) + content (weight 1)
        let ll = new_obj(env, "android/widget/LinearLayout", "(Landroid/content/Context;)V", &[jv_l(activity)]);
        if ll.is_null() {
            return;
        }
        call_void(env, ll, "setOrientation", "(I)V", &[jv_i(1)]);
        call_void(env, ll, "setBackgroundColor", "(I)V", &[jv_i(BG_COLOR)]);

        let lp_bar = new_obj(env, "android/widget/LinearLayout$LayoutParams", "(II)V", &[jv_i(-1), jv_i(bar_px)]);
        call_void(
            env,
            ll,
            "addView",
            "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
            &[jv_l(chrome), jv_l(lp_bar)],
        );
        let lp_main = new_obj(
            env,
            "android/widget/LinearLayout$LayoutParams",
            "(IIF)V",
            &[jv_i(-1), jv_i(0), jv_f(1.0)],
        );
        call_void(
            env,
            ll,
            "addView",
            "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
            &[jv_l(content), jv_l(lp_main)],
        );
        call_void(env, activity, "setContentView", "(Landroid/view/View;)V", &[jv_l(ll)]);

        // Load pages: chrome bar + home (same origin -> shared localStorage/cookies)
        load_data(env, chrome, CHROME_HTML);
        load_home_page(env, content);

        // Session restore
        if let Some(url) = state::load(&files_dir) {
            if !url.starts_with(HOME_ORIGIN) && url != "about:blank" {
                log(&format!("restoring session: {}", url));
                navigate(env, content, &url);
            }
        }

        // Control tick: a Runnable proxy posted by a Handler on the main loop.
        let looper = call_static_obj(env, "android/os/Looper", "getMainLooper", "()Landroid/os/Looper;", &[]);
        let handler = if !looper.is_null() {
            new_obj(env, "android/os/Handler", "(Landroid/os/Looper;)V", &[jv_l(looper)])
        } else {
            std::ptr::null_mut()
        };
        let runner = make_proxy(env, activity, "java/lang/Runnable");
        if !handler.is_null() && !runner.is_null() {
            schedule_tick(env, handler, runner);
        }

        let g_handler = global_ref(env, handler);
        let g_runner = global_ref(env, runner);
        let g_chrome = global_ref(env, chrome);
        let g_content = global_ref(env, content);

        if let Ok(mut slot) = APP.lock() {
            *slot = Some(App {
                activity: g_activity,
                handler: g_handler,
                runner: g_runner,
                chrome: g_chrome,
                content: g_content,
                files_dir,
                density,
                screen_h,
                last_url: String::new(),
                last_nonce: String::new(),
            });
        }
        log("native init: done");
    }
}

unsafe fn configure(env: Env, wv: jobject, is_chrome: bool) {
    let ws = call_obj(env, wv, "getSettings", "()Landroid/webkit/WebSettings;", &[]);
    if !ws.is_null() {
        call_void(env, ws, "setJavaScriptEnabled", "(Z)V", &[jv_z(true)]);
        call_void(env, ws, "setDomStorageEnabled", "(Z)V", &[jv_z(true)]);
        call_void(env, ws, "setAllowFileAccess", "(Z)V", &[jv_z(false)]);
        call_void(env, ws, "setAllowContentAccess", "(Z)V", &[jv_z(false)]);
        call_void(env, ws, "setUseWideViewPort", "(Z)V", &[jv_z(true)]);
        call_void(env, ws, "setLoadWithOverviewMode", "(Z)V", &[jv_z(true)]);
        call_void(env, ws, "setTextZoom", "(I)V", &[jv_i(100)]);
    }
    if is_chrome {
        call_void(env, wv, "setBackgroundColor", "(I)V", &[jv_i(0x00000000)]);
        call_void(env, wv, "setVerticalScrollBarEnabled", "(Z)V", &[jv_z(false)]);
    }
    call_void(env, wv, "setOverScrollMode", "(I)V", &[jv_i(2)]);
}

unsafe fn make_proxy(env: Env, activity: jobject, iface: &str) -> jobject {
    let hook = new_obj(env, "io/github/madriztra/madify/MadifyHook", "()V", &[]);
    if hook.is_null() {
        return std::ptr::null_mut();
    }
    let cls = call_obj(env, activity, "getClass", "()Ljava/lang/Class;", &[]);
    let loader = call_obj(env, cls, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]);
    let iface_cls = find_class(env, iface);
    let cls_cls = find_class(env, "java/lang/Class");
    if cls.is_null() || loader.is_null() || iface_cls.is_null() {
        return std::ptr::null_mut();
    }
    let arr = (vf(env).NewObjectArray.unwrap())(env, 1, cls_cls as jclass, iface_cls as jclass) as jobject;
    call_static_obj(
        env,
        "java/lang/reflect/Proxy",
        "newProxyInstance",
        "(Ljava/lang/ClassLoader;[Ljava/lang/Class;Ljava/lang/reflect/InvocationHandler;)Ljava/lang/Object;",
        &[jv_l(loader), jv_l(arr), jv_l(hook)],
    )
}

// ---------------------------------------------------------------------------
// Page loading
// ---------------------------------------------------------------------------

unsafe fn load_data(env: Env, wv: jobject, html: &str) {
    call_void(
        env,
        wv,
        "loadDataWithBaseURL",
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
        &[str_arg(env, HOME_ORIGIN), str_arg(env, html), str_arg(env, "text/html"), str_arg(env, "utf-8"), jv_null()],
    );
}

unsafe fn load_home_page(env: Env, wv: jobject) {
    load_data(env, wv, HOME_HTML);
}

unsafe fn navigate(env: Env, wv: jobject, url: &str) {
    let url = normalize(url);
    call_void(env, wv, "loadUrl", "(Ljava/lang/String;)V", &[str_arg(env, &url)]);
}

fn normalize(url: &str) -> String {
    let u = url.trim();
    if u.is_empty() {
        return HOME_ORIGIN.to_string();
    }
    if u.contains("://") || u.starts_with("about:") || u.starts_with("data:") || u.starts_with("javascript:") {
        u.to_string()
    } else {
        format!("https://{}", u)
    }
}

// ---------------------------------------------------------------------------
// Control tick
// ---------------------------------------------------------------------------

unsafe fn schedule_tick(env: Env, handler: jobject, runner: jobject) {
    call_bool(env, handler, "postDelayed", "(Ljava/lang/Runnable;J)Z", &[jv_l(runner), jv_j(TICK_MS)]);
}

pub fn on_invoke(env: Env, _proxy: jobject, method: jobject, args: jobject) {
    unsafe {
        let name = str_of(env, method, "getName", "()Ljava/lang/String;", &[]).unwrap_or_default();
        match name.as_str() {
            "run" => tick(env),
            "onDownloadStart" => {
                // args: url, useragent, contentDisposition, mimetype, contentLength
                let len = array_len(env, args);
                let url = if len > 0 {
                    to_rust(env, array_get(env, args, 0))
                } else {
                    None
                };
                if let Some(u) = url {
                    start_download(env, &u);
                }
            }
            _ => {}
        }
    }
}

unsafe fn tick(env: Env) {
    with_app(env, |app, env| unsafe {
        // keep the loop alive
        schedule_tick(env, app.handler.0, app.runner.0);

        let chrome = app.chrome.0;
        let content = app.content.0;

        // 1) Sync the current URL to the chrome bar
        if let Some(u) = str_of(env, content, "getUrl", "()Ljava/lang/String;", &[]) {
            if u != app.last_url {
                app.last_url = u.clone();
                eval_js(env, chrome, &format!("window.Madify&&Madify.setUrl({})", jesc(&u)));
                let back = call_bool(env, content, "canGoBack", "()Z", &[]);
                eval_js(env, chrome, &format!("window.Madify&&Madify.setCanBack({})", back));
                state::save(&app.files_dir, &u);
            }
        }

        // 2) Read commands from the chrome UI (cookie channel)
        let cm = call_static_obj(env, "android/webkit/CookieManager", "getInstance", "()Landroid/webkit/CookieManager;", &[]);
        if !cm.is_null() {
            if let Some(cookie) = str_of(
                env,
                cm,
                "getCookie",
                "(Ljava/lang/String;)Ljava/lang/String;",
                &[str_arg(env, HOME_ORIGIN)],
            ) {
                if let Some((nonce, action, payload)) = parse_cmd(&cookie) {
                    if nonce != app.last_nonce {
                        app.last_nonce = nonce.clone();
                        handle_cmd(env, app, &action, &payload);
                    }
                }
            }
        }
    });
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz"), 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_cmd(cookie: &str) -> Option<(String, String, String)> {
    let start = cookie.find("mcmd=")? + 5;
    let rest = &cookie[start..];
    let end = rest.find(';').unwrap_or(rest.len());
    let v = &rest[..end];
    let mut it = v.splitn(3, ':');
    let nonce = it.next()?.to_string();
    let action = it.next()?.to_string();
    let payload = pct_decode(it.next().unwrap_or(""));
    Some((nonce, action, payload))
}

unsafe fn handle_cmd(env: Env, app: &mut App, action: &str, payload: &str) {
    log(&format!("cmd: {} {}", action, payload));
    let content = app.content.0;
    let chrome = app.chrome.0;
    let activity = app.activity.0;

    match action {
        "navigate" => navigate(env, content, payload),
        "newtab" => {
            load_home_page(env, content);
            eval_js(env, chrome, "window.Madify&&Madify.setUrl('')");
        }
        "back" => {
            if call_bool(env, content, "canGoBack", "()Z", &[]) {
                call_void(env, content, "goBack", "()V", &[]);
            }
        }
        "forward" => {
            if call_bool(env, content, "canGoForward", "()Z", &[]) {
                call_void(env, content, "goForward", "()V", &[]);
            }
        }
        "reload" => call_void(env, content, "reload", "()V", &[]),
        "translate" => {
            let tl = if payload.is_empty() { "en" } else { payload };
            if !app.last_url.starts_with(HOME_ORIGIN) && !app.last_url.starts_with("about:") {
                let url = format!(
                    "https://translate.google.com/translate?sl=auto&tl={}&u={}",
                    pct(tl),
                    pct(&app.last_url)
                );
                navigate(env, content, &url);
            }
        }
        "ember_close" => {
            // Burn everything: cookies, storage, history — then reload home.
            let cm = call_static_obj(env, "android/webkit/CookieManager", "getInstance", "()Landroid/webkit/CookieManager;", &[]);
            if !cm.is_null() {
                let cb = make_proxy(env, activity, "android/webkit/ValueCallback");
                call_void(env, cm, "removeAllCookies", "(Landroid/webkit/ValueCallback;)V", &[jv_l(cb)]);
            }
            let ws = call_static_obj(env, "android/webkit/WebStorage", "getInstance", "()Landroid/webkit/WebStorage;", &[]);
            if !ws.is_null() {
                call_void(env, ws, "deleteAllData", "()V", &[]);
            }
            call_void(env, content, "clearHistory", "()V", &[]);
            call_void(env, content, "clearCache", "(Z)V", &[jv_z(true)]);
            load_home_page(env, content);
            call_void(env, chrome, "reload", "()V", &[]);
        }
        "downloads" => {
            let action = to_java(env, "android.app.DownloadManager.ACTION_VIEW_DOWNLOADS");
            let intent = new_obj(env, "android/content/Intent", "(Ljava/lang/String;)V", &[jv_l(action)]);
            if !intent.is_null() {
                call_void(env, activity, "startActivity", "(Landroid/content/Intent;)V", &[jv_l(intent)]);
            }
        }
        "height" => {
            let px = match payload {
                "bar" => (56.0 * app.density) as i32,
                "menu" => (app.screen_h as f32 * 0.45) as i32,
                "settings" => (app.screen_h as f32 * 0.72) as i32,
                _ => return,
            };
            let lp = call_obj(env, chrome, "getLayoutParams", "()Landroid/view/ViewGroup$LayoutParams;", &[]);
            if !lp.is_null() {
                set_i32_field(env, lp, "height", "I", px);
                call_void(env, chrome, "setLayoutParams", "(Landroid/view/ViewGroup$LayoutParams;)V", &[jv_l(lp)]);
            }
        }
        "theme" => {
            if payload.len() == 6 {
                if let Ok(c) = i64::from_str_radix(payload, 16) {
                    let color = (0xFF000000u64 | c as u64) as i32;
                    let win = call_obj(env, activity, "getWindow", "()Landroid/view/Window;", &[]);
                    if !win.is_null() {
                        call_void(env, win, "setStatusBarColor", "(I)V", &[jv_i(color)]);
                        call_void(env, win, "setNavigationBarColor", "(I)V", &[jv_i(color)]);
                    }
                }
            }
        }
        "ua" => {
            let ws = call_obj(env, content, "getSettings", "()Landroid/webkit/WebSettings;", &[]);
            if !ws.is_null() {
                if payload == "1" {
                    call_void(env, ws, "setUserAgentString", "(Ljava/lang/String;)V", &[str_arg(env, DESKTOP_UA)]);
                } else {
                    call_void(env, ws, "setUserAgentString", "(Ljava/lang/String;)V", &[jv_null()]);
                }
                call_void(env, content, "reload", "()V", &[]);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Downloads (Android DownloadManager — Madify-style queue, zero Rust deps)
// ---------------------------------------------------------------------------

unsafe fn start_download(env: Env, url: &str) {
    log(&format!("download: {}", url));
    with_app(env, |app, env| unsafe {
        let activity = app.activity.0;
        let svc = to_java(env, "download");
        let dm = call_obj(env, activity, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[jv_l(svc)]);
        if dm.is_null() {
            return;
        }
        let uri = call_static_obj(env, "android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[str_arg(env, url)]);
        if uri.is_null() {
            return;
        }
        let req = new_obj(env, "android/app/DownloadManager$Request", "(Landroid/net/Uri;)V", &[jv_l(uri)]);
        if req.is_null() {
            return;
        }
        call_void(env, req, "setNotificationVisibility", "(I)V", &[jv_i(1)]);
        let name = url.trim_end_matches('/').rsplit('/').next().unwrap_or("file").to_string();
        let name = if name.is_empty() { "file".to_string() } else { name };
        let jn = to_java(env, &name);
        let dir = to_java(env, "Download");
        call_void(env, req, "setDestinationInExternalPublicDir", "(Ljava/lang/String;Ljava/lang/String;)V", &[jv_l(dir), jv_l(jn)]);
        call_void(env, req, "setTitle", "(Ljava/lang/String;)V", &[jv_l(jn)]);
        let cls = (vf(env).GetObjectClass.unwrap())(env, dm as jclass);
        let mid = (vf(env).GetMethodID.unwrap())(
            env,
            cls,
            b"enqueue\0".as_ptr() as *const std::ffi::c_char,
            b"(Landroid/app/DownloadManager$Request;)J\0".as_ptr() as *const std::ffi::c_char,
        );
        if !mid.is_null() {
            let args = [jv_l(req)];
            let _ = (vf(env).CallLongMethodA.unwrap())(env, dm as jclass, mid, args.as_ptr());
            check_ex(env, "enqueue");
            toast(env, activity, "Downloading");
        }
    });
}

unsafe fn toast(env: Env, ctx: jobject, msg: &str) {
    let text = to_java(env, msg);
    let t = call_static_obj(
        env,
        "android/widget/Toast",
        "makeText",
        "(Landroid/content/Context;Ljava/lang/String;I)Landroid/widget/Toast;",
        &[jv_l(ctx), jv_l(text), jv_i(1)],
    );
    if !t.is_null() {
        call_void(env, t, "show", "()V", &[]);
    }
}

// ---------------------------------------------------------------------------
// WebViewClient natives
// ---------------------------------------------------------------------------

pub fn should_override_url(env: Env, url: &str) -> bool {
    const EXTERNAL: &[&str] = &[
        "mailto:", "tel:", "sms:", "geo:", "market:", "intent:", "whatsapp:", "tg:", "bitcoin:", "magnet:",
    ];
    if EXTERNAL.iter().any(|p| url.starts_with(p)) {
        with_app(env, |app, env| unsafe {
            let activity = app.activity.0;
            let uri = call_static_obj(env, "android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[str_arg(env, url)]);
            if !uri.is_null() {
                let action = to_java(env, "android.intent.action.VIEW");
                let intent = new_obj(env, "android/content/Intent", "(Ljava/lang/String;Landroid/net/Uri;)V", &[jv_l(action), jv_l(uri)]);
                if !intent.is_null() {
                    call_void(env, activity, "startActivity", "(Landroid/content/Intent;)V", &[jv_l(intent)]);
                }
            }
        });
        return true;
    }
    false
}

pub fn should_intercept(env: Env, request: jobject) -> jobject {
    unsafe {
        let uri = call_obj(env, request, "getUrl", "()Landroid/net/Uri;", &[]);
        if uri.is_null() {
            return std::ptr::null_mut();
        }
        let host = str_of(env, uri, "getHost", "()Ljava/lang/String;", &[]).unwrap_or_default();
        if !adblock::blocked(&host) {
            return std::ptr::null_mut();
        }
        // Empty 200 response = blocked request, no network touch.
        let empty = (vf(env).NewByteArray.unwrap())(env, 0) as jobject;
        let stream = new_obj(env, "java/io/ByteArrayInputStream", "([B)V", &[jv_l(empty)]);
        if stream.is_null() {
            return std::ptr::null_mut();
        }
        let resp = new_obj(
            env,
            "android/webkit/WebResourceResponse",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/io/InputStream;)V",
            &[str_arg(env, "text/plain"), str_arg(env, "utf-8"), jv_l(stream)],
        );
        check_ex(env, "shouldInterceptRequest");
        resp
    }
}

pub fn on_page_started(env: Env, url: &str) {
    with_app(env, |app, env| unsafe {
        let chrome = app.chrome.0;
        eval_js(env, chrome, &format!("window.Madify&&Madify.setUrl({})", jesc(url)));
        eval_js(env, chrome, "window.Madify&&Madify.setLoading(true)");
    });
}

pub fn on_page_finished(env: Env) {
    with_app(env, |app, env| unsafe {
        let chrome = app.chrome.0;
        eval_js(env, chrome, "window.Madify&&Madify.setLoading(false)");
    });
}

// ---------------------------------------------------------------------------
// Lifecycle
// ---------------------------------------------------------------------------

pub fn on_resume(env: Env) {
    with_app(env, |_app, _env| {});
}

pub fn on_pause(env: Env) {
    with_app(env, |app, _env| {
        state::save(&app.files_dir, &app.last_url);
    });
}

pub fn on_destroy(env: Env) {
    with_app(env, |app, _env| {
        state::save(&app.files_dir, &app.last_url);
    });
}

/// BACK key: go back in web history; otherwise let Android exit the app.
pub fn on_key(env: Env, key_code: i32) -> bool {
    if key_code == 4 {
        with_app(env, |app, env| unsafe {
            let content = app.content.0;
            if call_bool(env, content, "canGoBack", "()Z", &[]) {
                call_void(env, content, "goBack", "()V", &[]);
                true
            } else {
                false
            }
        })
        .unwrap_or(false)
    } else {
        false
    }
}
