//! The Madify browser core: builds the UI (two WebViews in a vertical
//! LinearLayout), drives them from Rust over JNI, and talks to the embedded
//! HTML chrome through a fast `madify://` URL channel (synchronous, zero
//! latency) plus a cookie channel for large payloads.
//!
//! All of this runs on the Android main thread (activity lifecycle, Handler
//! ticks and listener proxies arrive there), so every JNI call is on the
//! WebView's own UI thread — thread-check safe by construction.

use crate::adblock;
use crate::ext;
use crate::jnihelp::*;
use crate::state;
use jni_sys::*;
use std::sync::Mutex;

const HOME_ORIGIN: &str = "https://home.madify.app/";
const BG_COLOR: i32 = 0xFF0B0D10u32 as i32;
const TICK_MS: i64 = 250;
const CMD_PREFIX: &str = "madify://c/";
const DESKTOP_UA: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

const CHROME_HTML: &str = include_str!("../assets/chrome.html");
const HOME_HTML: &str = include_str!("../assets/home.html");

struct App {
    activity: G,
    handler: G,
    runner: G,
    chrome: G,
    ll: G,
    assets: G,
    client: G,
    /// profile_id -> WebView (recency-ordered, capped)
    pool: Vec<(i32, G)>,
    /// the content WebView currently attached
    cur: G,
    #[allow(dead_code)]
    files_dir: String,
    density: f32,
    screen_h: i32,
    last_url: String,
    last_nonce: String,
    host: String,
    profiles: Vec<(i32, String)>,
    active: i32,
    webkit_profiles: bool,
    algo_dark: bool,
    priv_mode: bool,
    priv_wv: Option<G>,
    pushed_blocked: u64,
    last_flush: u64,
    needs_push: bool,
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

        // Private storage for state, profiles, extensions
        let files = call_obj(env, activity, "getFilesDir", "()Ljava/io/File;", &[]);
        let files_dir = if !files.is_null() {
            str_of(env, files, "getAbsolutePath", "()Ljava/lang/String;", &[]).unwrap_or_default()
        } else {
            String::new()
        };

        state::init(&files_dir);
        state::set("_v", "3");
        adblock::init_counters();
        ext::init(&files_dir);
        ext::load_all();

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

        // WebView feature support (checked once, cached)
        let webkit_profiles = call_static_bool(
            env,
            "androidx/webkit/WebViewFeature",
            "isFeatureSupported",
            "(Ljava/lang/String;)Z",
            &[str_arg(env, "MULTI_PROFILE")],
        );
        let algo_dark = call_static_bool(
            env,
            "androidx/webkit/WebViewFeature",
            "isFeatureSupported",
            "(Ljava/lang/String;)Z",
            &[str_arg(env, "ALGORITHMIC_DARKENING")],
        );
        log(&format!("webkit profiles: {} darkening: {}", webkit_profiles, algo_dark));

        // Chrome bar WebView (the HTML shell: bar + dropdown panels)
        let chrome = new_obj(env, "android/webkit/WebView", "(Landroid/content/Context;)V", &[jv_l(activity)]);
        if chrome.is_null() {
            log("FATAL: could not create WebView");
            return;
        }
        configure(env, chrome, true);

        // WebViewClient — one instance, attached to both WebViews.
        let client = new_obj(env, "io/github/madriztra/madify/MadifyWebViewClient", "()V", &[]);
        if !client.is_null() {
            call_void(env, chrome, "setWebViewClient", "(Landroid/webkit/WebViewClient;)V", &[jv_l(client)]);
        }
        load_data(env, chrome, CHROME_HTML);

        // Profiles: load list + active
        let profiles = load_profiles();
        let active = {
            let a = state::get_i64("active_profile") as i32;
            if profiles.iter().any(|(id, _)| *id == a) {
                a
            } else {
                0
            }
        };

        // Content WebView for the active profile
        let cur = make_content(env, activity, client, active, webkit_profiles, false, density);
        if cur.0.is_null() {
            log("FATAL: content webview failed");
            return;
        }
        call_void(env, cur.0, "setBackgroundColor", "(I)V", &[jv_i(BG_COLOR)]);

        // LinearLayout: chrome bar (56dp, grows for panels) + content (weight 1)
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
            &[jv_l(cur.0), jv_l(lp_main)],
        );
        call_void(env, activity, "setContentView", "(Landroid/view/View;)V", &[jv_l(ll)]);

        // Load home into content, restore this profile's session
        load_home_page(env, cur.0);
        let saved = state::get(&format!("sess{}", active)).unwrap_or_default();
        if !saved.starts_with(HOME_ORIGIN) && !saved.is_empty() && saved != "about:blank" {
            log(&format!("restoring session: {}", saved));
            navigate_url(env, cur.0, &saved, density);
        }

        // Assets (fonts) + system services
        let assets = call_obj(env, activity, "getAssets", "()Landroid/content/res/AssetManager;", &[]);

        // Control tick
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

        let now = now_secs();
        if let Ok(mut slot) = APP.lock() {
            *slot = Some(App {
                activity: g_activity,
                handler: global_ref(env, handler),
                runner: global_ref(env, runner),
                chrome: global_ref(env, chrome),
                ll: global_ref(env, ll),
                assets: global_ref(env, assets),
                client: global_ref(env, client),
                pool: vec![(active, cur)],
                cur: G(std::ptr::null_mut()), // set below
                files_dir,
                density,
                screen_h,
                last_url: String::new(),
                last_nonce: String::new(),
                host: String::new(),
                profiles,
                active,
                webkit_profiles,
                algo_dark,
                priv_mode: false,
                priv_wv: None,
                pushed_blocked: u64::MAX, // force a count push on the first tick
                last_flush: now,
                needs_push: true,
            });
            if let Some(a) = slot.as_mut() {
                a.cur = pool_get(a, env, active);
            }
        }
        log("native init: done");
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// WebView construction
// ---------------------------------------------------------------------------

/// Create a content WebView, optionally bound to a named profile or the
/// private profile. Returns a global ref.
unsafe fn make_content(
    env: Env,
    activity: jobject,
    client: jobject,
    profile_id: i32,
    webkit_profiles: bool,
    private: bool,
    _density: f32,
) -> G {
    let wv = new_obj(env, "android/webkit/WebView", "(Landroid/content/Context;)V", &[jv_l(activity)]);
    if wv.is_null() {
        return G(std::ptr::null_mut());
    }
    configure(env, wv, false);
    apply_shield_settings(env, wv);
    // per-profile text zoom
    if !private {
        if let Some(tz) = state::get(&format!("tz{}", profile_id)) {
            if let Ok(z) = tz.parse::<i32>() {
                let ws = call_obj(env, wv, "getSettings", "()Landroid/webkit/WebSettings;", &[]);
                if !ws.is_null() {
                    call_void(env, ws, "setTextZoom", "(I)V", &[jv_i(z)]);
                }
            }
        }
    }
    if !client.is_null() {
        call_void(env, wv, "setWebViewClient", "(Landroid/webkit/WebViewClient;)V", &[jv_l(client)]);
    }
    // DownloadListener
    let dl = make_proxy(env, activity, "android/webkit/DownloadListener");
    if !dl.is_null() {
        call_void(env, wv, "setDownloadListener", "(Landroid/webkit/DownloadListener;)V", &[jv_l(dl)]);
    }
    // FindListener (find-in-page results)
    let fl = make_proxy(env, activity, "android/webkit/WebView$FindListener");
    if !fl.is_null() {
        call_void(
            env,
            wv,
            "setFindListener",
            "(Landroid/webkit/WebView$FindListener;)V",
            &[jv_l(fl)],
        );
    }
    // Profile binding
    let name = if private {
        Some("madify_private".to_string())
    } else if profile_id > 0 && webkit_profiles {
        Some(format!("madify_p{}", profile_id))
    } else {
        None
    };
    if let Some(pname) = name {
        let store = call_static_obj(env, "androidx/webkit/ProfileStore", "getInstance", "()Landroidx/webkit/ProfileStore;", &[]);
        if !store.is_null() {
            let _profile = call_obj(env, store, "getOrCreateProfile", "(Ljava/lang/String;)Landroidx/webkit/Profile;", &[str_arg(env, &pname)]);
            call_static_void(
                env,
                "androidx/webkit/WebViewCompat",
                "setProfile",
                "(Landroid/webkit/WebView;Ljava/lang/String;)V",
                &[jv_l(wv), str_arg(env, &pname)],
            );
        }
    }
    global_ref(env, wv)
}

/// Apply shield-related WebView settings that never change per page.
unsafe fn apply_shield_settings(env: Env, wv: jobject) {
    let ws = call_obj(env, wv, "getSettings", "()Landroid/webkit/WebSettings;", &[]);
    if ws.is_null() {
        return;
    }
    call_void(env, ws, "setMediaPlaybackRequiresUserGesture", "(Z)V", &[jv_z(true)]);
    let sdk = get_static_i32(env, "android/os/Build$VERSION", "SDK_INT");
    if sdk >= 26 {
        call_void(env, ws, "setSafeBrowsingEnabled", "(Z)V", &[jv_z(state::flag("safe", true))]);
    }
    // Night mode: prefer algorithmic darkening; fall back to force-dark (API 29+)
    if state::flag("night", false) {
        apply_night(env, wv, ws);
    }
}

unsafe fn apply_night(env: Env, wv: jobject, ws: jobject) {
    let ok = with_app(env, |app, _| app.algo_dark).unwrap_or(false);
    if ok {
        call_static_void(
            env,
            "androidx/webkit/WebSettingsCompat",
            "setAlgorithmicDarkeningAllowed",
            "(Landroid/webkit/WebSettings;Z)V",
            &[jv_l(ws), jv_z(true)],
        );
    } else {
        let sdk = get_static_i32(env, "android/os/Build$VERSION", "SDK_INT");
        if sdk >= 29 {
            let on = get_static_i32(env, "android/webkit/WebSettings", "FORCE_DARK_ON");
            call_void(env, ws, "setForceDark", "(I)V", &[jv_i(on)]);
        }
        let _ = wv;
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
// Pool of profile WebViews
// ---------------------------------------------------------------------------

const POOL_MAX: usize = 4;

/// Fetch (or create) the WebView for `id`, moving it to the end of the pool.
unsafe fn pool_get(app: &mut App, env: Env, id: i32) -> G {
    if let Some(pos) = app.pool.iter().position(|(pid, _)| *pid == id) {
        let g = app.pool.remove(pos);
        app.pool.push(g);
        app.pool.last().unwrap().1
    } else {
        let act = app.activity.0;
        let cli = app.client.0;
        let wp = app.webkit_profiles;
        let dens = app.density;
        let g = make_content(env, act, cli, id, wp, false, dens);
        app.pool.push((id, g));
        // Cap the pool: destroy the least recently used (never the active one)
        while app.pool.len() > POOL_MAX {
            let victim = app.pool.first().unwrap().1;
            if victim.0 == app.cur.0 {
                break;
            }
            let (vid, vg) = app.pool.remove(0);
            call_void(env, vg.0, "destroy", "()V", &[]);
            del_global(env, &vg);
            log(&format!("destroyed pooled webview for profile {}", vid));
        }
        g
    }
}

unsafe fn swap_content(env: Env, app: &mut App, wv: jobject) {
    let ll = app.ll.0;
    let old = app.cur.0;
    if !old.is_null() {
        call_void(env, ll, "removeView", "(Landroid/view/View;)V", &[jv_l(old)]);
    }
    let lp_main = new_obj(env, "android/widget/LinearLayout$LayoutParams", "(IIF)V", &[jv_i(-1), jv_i(0), jv_f(1.0)]);
    call_void(env, ll, "addView", "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V", &[jv_l(wv), jv_l(lp_main)]);
    app.cur = G(wv);
    app.last_url = String::new();
    app.host.clear();
    adblock::set_site("");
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

/// Full navigation: HTTPS upgrade + tracker-parameter cleaning + per-site JS.
unsafe fn navigate_url(env: Env, wv: jobject, url: &str, _density: f32) {
    let mut u = normalize(url);
    if state::flag("https", true) {
        if let Some(up) = upgrade_https(&u) {
            u = up;
        }
    }
    if state::flag("cleanurl", true) {
        u = strip_trackers(&u);
    }
    let host = host_of(&u);
    let nojs = state::flag(&format!("nojs:{}", host), false);
    let ws = call_obj(env, wv, "getSettings", "()Landroid/webkit/WebSettings;", &[]);
    if !ws.is_null() {
        call_void(env, ws, "setJavaScriptEnabled", "(Z)V", &[jv_z(!nojs)]);
    }
    call_void(env, wv, "loadUrl", "(Ljava/lang/String;)V", &[str_arg(env, &u)]);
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

fn host_of(url: &str) -> String {
    let after_scheme = match url.find("://") {
        Some(i) => &url[i + 3..],
        None => url,
    };
    let end = after_scheme.find('/').unwrap_or(after_scheme.len());
    let hostport = &after_scheme[..end];
    let host = hostport.rsplit('@').next().unwrap_or(hostport);
    let host = if host.starts_with('[') {
        // IPv6 literal
        match host.find(']') {
            Some(i) => &host[1..i],
            None => host,
        }
    } else {
        match host.rfind(':') {
            Some(i) if host[i + 1..].chars().all(|c| c.is_ascii_digit()) => &host[..i],
            _ => host,
        }
    };
    host.to_ascii_lowercase()
}
/// Upgrade http:// to https:// (skip localhost / LAN / raw IPs).
fn upgrade_https(url: &str) -> Option<String> {
    let rest = url.strip_prefix("http://")?;
    let host = rest.split('/').next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = match host.rfind(':') {
        Some(i) if host[i + 1..].chars().all(|c| c.is_ascii_digit()) => &host[..i],
        _ => host,
    };
    let h = host.to_ascii_lowercase();
    if h.is_empty()
        || h == "localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
        || h.ends_with(".test")
        || h.ends_with(".invalid")
        || h.ends_with(".lan")
        || h == "[::1]"
        || h.starts_with("127.")
        || h.starts_with("10.")
        || h.starts_with("192.168.")
        || h.starts_with("172.")
        || (h.chars().all(|c| c.is_ascii_digit() || c == '.'))
    {
        return None;
    }
    Some(format!("https://{}", rest))
}

/// Tracking parameters stripped from navigated URLs (Brave-style).
const STRIP_PARAMS: &[&str] = &[
    "fbclid", "gclid", "gclsrc", "dclid", "msclkid", "yclid", "mc_eid", "twclid", "ttclid", "ltclid",
    "_ga", "_gl", "igshid", "si", "ref_src", "ref_url", "mkt_tok", "vero_id", "wickedid", "mbid",
    "spm", "scm", "__twitter_impression", "epik", "gbraid", "wbraid", "s_kwcid", "elqtrackid",
    "trk_contact", "trk_msg", "trk_module", "trksid", "irclickid", "ireid", "ranmid", "ranmv",
    "mtm_campaign", "mtm_source", "matomo_campaign", "pk_campaign", "pk_source",
];

fn strip_trackers(url: &str) -> String {
    let (mut base, mut frag) = (url, "");
    if let Some(i) = url.find('#') {
        base = &url[..i];
        frag = &url[i..];
    }
    let qi = match base.find('?') {
        Some(i) => i,
        None => return url.to_string(),
    };
    let (prefix, query) = (&base[..qi], &base[qi + 1..]);
    let mut kept: Vec<&str> = Vec::new();
    'outer: for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let key = pair.split('=').next().unwrap_or("").to_ascii_lowercase();
        if key.starts_with("utm_") {
            continue;
        }
        for k in STRIP_PARAMS {
            if key == *k {
                continue 'outer;
            }
        }
        kept.push(pair);
    }
    let mut out = String::with_capacity(url.len());
    out.push_str(prefix);
    if !kept.is_empty() {
        out.push('?');
        out.push_str(&kept.join("&"));
    }
    out.push_str(frag);
    out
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
                let len = array_len(env, args);
                let url = if len > 0 { to_rust(env, array_get(env, args, 0)) } else { None };
                if let Some(u) = url {
                    start_download(env, &u);
                }
            }
            "onFindResultReceived" => {
                // (int activeMatchOrdinal, int numberOfMatches, boolean isFinishedCounting)
                let unbox_i32 = |i: i32| -> i32 {
                    let o = array_get(env, args, i);
                    if o.is_null() {
                        return 0;
                    }
                    call_i32(env, o, "intValue", "()I", &[])
                };
                let ord = unbox_i32(0);
                let tot = unbox_i32(1);
                with_app(env, |app, env| {
                    eval_js(
                        env,
                        app.chrome.0,
                        &format!("window.Madify&&Madify.setFind({},{})", ord, tot),
                    );
                });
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
        let content = app.cur.0;

        // 1) Sync the current URL to the chrome bar
        if let Some(u) = str_of(env, content, "getUrl", "()Ljava/lang/String;", &[]) {
            if u != app.last_url {
                app.last_url = u.clone();
                app.host = host_of(&u);
                adblock::set_site(&app.host);
                eval_js(env, chrome, &format!("window.Madify&&Madify.setUrl({})", jesc(&u)));
                let back = call_bool(env, content, "canGoBack", "()Z", &[]);
                eval_js(env, chrome, &format!("window.Madify&&Madify.setCanBack({})", back));
                if !app.priv_mode {
                    state::set(&format!("sess{}", app.active), &u);
                }
            }
        }

        // 2) Blocked counters -> UI + throttled persistence
        let (total, today, site) = adblock::stats();
        if total != app.pushed_blocked {
            app.pushed_blocked = total;
            let js = format!("window.Madify&&Madify.setBlocked({},{},{})", total, today, site);
            eval_js(env, chrome, &js);
            if app.last_url.starts_with(HOME_ORIGIN) {
                eval_js(env, content, &js);
            }
        }
        let now = now_secs();
        if now.saturating_sub(app.last_flush) >= 5 {
            app.last_flush = now;
            adblock::flush();
        }

        // 3) Push full state when the chrome (re)booted or asked for it
        if app.needs_push {
            app.needs_push = false;
            push_state(env, app);
        }

        // 4) Large-payload cookie channel (extension installs)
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
                        if action == "ext_data" {
                            handle_ext_data(env, app, cm, &cookie, &payload);
                        }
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

fn cookie_val(cookie: &str, name: &str) -> Option<String> {
    let pat = format!("{}=", name);
    for part in cookie.split(';') {
        let p = part.trim();
        if p.starts_with(&pat) {
            return Some(p[pat.len()..].to_string());
        }
    }
    None
}

/// Assemble a userscript uploaded in cookie chunks: payload = "<name>:<chunks>".
unsafe fn handle_ext_data(env: Env, app: &mut App, cm: jobject, cookie: &str, payload: &str) {
    let mut it = payload.splitn(2, ':');
    let name = it.next().unwrap_or("");
    let chunks: usize = it.next().and_then(|c| c.parse().ok()).unwrap_or(0);
    if name.is_empty() || chunks == 0 || chunks > 40 {
        return;
    }
    let mut code = String::new();
    for i in 0..chunks {
        match cookie_val(cookie, &format!("mc{}", i)) {
            Some(c) => code.push_str(&pct_decode(&c)),
            None => return, // incomplete upload — wait for next write
        }
    }
    match ext::install(&code) {
        Ok(n) => {
            log(&format!("extension installed: {}", n));
            toast(env, app.activity.0, &format!("Installed: {}", n));
        }
        Err(e) => {
            log(&format!("extension install failed: {}", e));
            toast(env, app.activity.0, &format!("Install failed: {}", e));
        }
    }
    // expire the chunk cookies
    for i in 0..chunks {
        let v = format!("mc{}=;Max-Age=0;Path=/", i);
        call_void(
            env,
            cm,
            "setCookie",
            "(Ljava/lang/String;Ljava/lang/String;)Z",
            &[str_arg(env, HOME_ORIGIN), str_arg(env, &v)],
        );
    }
    let v = "mcmd=;Max-Age=0;Path=/";
    call_void(
        env,
        cm,
        "setCookie",
        "(Ljava/lang/String;Ljava/lang/String;)Z",
        &[str_arg(env, HOME_ORIGIN), str_arg(env, v)],
    );
    app.needs_push = true;
}

// ---------------------------------------------------------------------------
// State push (Rust -> chrome/home UI)
// ---------------------------------------------------------------------------

unsafe fn push_state(env: Env, app: &mut App) {
    let chrome = app.chrome.0;
    let content = app.cur.0;

    let plist: Vec<String> = app
        .profiles
        .iter()
        .map(|(id, name)| format!("{{\"id\":{},\"n\":{}}}", id, jesc(name)))
        .collect();
    let pj = format!("[{}]", plist.join(","));
    eval_js(env, chrome, &format!("window.Madify&&Madify.setProfiles({},{});", pj, app.active));
    eval_js(env, chrome, &format!("window.Madify&&Madify.setExt({});", ext::list_json()));
    eval_js(env, chrome, &format!("window.Madify&&Madify.setPrivate({});", app.priv_mode));

    let (t, td, site) = adblock::stats();
    eval_js(env, chrome, &format!("window.Madify&&Madify.setBlocked({},{},{});", t, td, site));

    let flags = format!(
        "{{\"aggr\":{},\"fp\":{},\"night\":{},\"https\":{},\"clean\":{},\"cookies\":{},\"safe\":{},\"shred\":{},\"dnt\":{},\"siteOn\":{},\"siteJs\":{}}}",
        state::flag("aggr", true),
        state::flag("fp", true),
        state::flag("night", false),
        state::flag("https", true),
        state::flag("cleanurl", true),
        state::flag("cookies", true),
        state::flag("safe", true),
        state::flag("shred", false),
        state::flag("dnt", true),
        !state::flag(&format!("shx:{}", app.host), false),
        !state::flag(&format!("nojs:{}", app.host), false),
    );
    eval_js(env, chrome, &format!("window.Madify&&Madify.setShieldState({});", flags));

    // The home page also wants stats + profile identity
    if app.last_url.starts_with(HOME_ORIGIN) || app.last_url.is_empty() {
        eval_js(env, content, &format!("window.Madify&&Madify.setProfiles({},{});", pj, app.active));
        eval_js(env, content, &format!("window.Madify&&Madify.setBlocked({},{},{});", t, td, site));
        eval_js(env, content, &format!("window.Madify&&Madify.setPrivate({});", app.priv_mode));
    }
}

// ---------------------------------------------------------------------------
// Command handling (fast madify:// URL channel)
// ---------------------------------------------------------------------------

pub fn should_override_url(env: Env, url: &str) -> bool {
    // Fast command channel — synchronous, no tick delay.
    if let Some(rest) = url.strip_prefix(CMD_PREFIX) {
        // format: <nonce>?<cmd>:<payload>
        let rest = match rest.find('?') {
            Some(i) => &rest[i + 1..],
            None => rest,
        };
        let (cmd, payload) = match rest.find(':') {
            Some(i) => (rest[..i].to_string(), pct_decode(&rest[i + 1..])),
            None => (rest.to_string(), String::new()),
        };
        with_app(env, |app, env| unsafe { handle_cmd(env, app, &cmd, &payload) });
        return true;
    }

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

unsafe fn handle_cmd(env: Env, app: &mut App, action: &str, payload: &str) {
    log(&format!("cmd: {} {}", action, payload));
    let content = app.cur.0;
    let chrome = app.chrome.0;
    let activity = app.activity.0;

    match action {
        "navigate" => navigate_url(env, content, payload, app.density),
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
        "top" => eval_js(env, content, "window.scrollTo(0,0)"),
        "translate" => {
            let tl = if payload.is_empty() { "en" } else { payload };
            if !app.last_url.starts_with(HOME_ORIGIN) && !app.last_url.starts_with("about:") {
                let url = format!(
                    "https://translate.google.com/translate?sl=auto&tl={}&u={}",
                    pct(tl),
                    pct(&app.last_url)
                );
                navigate_url(env, content, &url, app.density);
            }
        }
        // --- panel heights (instant, driven by the URL channel) ---
        "h" => {
            let bar_px = (56.0 * app.density) as i32;
            let px = if payload.is_empty() || payload == "0" {
                bar_px
            } else {
                let css: f32 = payload.parse().unwrap_or(0.0);
                let want = (css * app.density) as i32;
                let cap = (app.screen_h as f32 * 0.78) as i32;
                want.max(bar_px).min(cap)
            };
            let lp = call_obj(env, chrome, "getLayoutParams", "()Landroid/view/ViewGroup$LayoutParams;", &[]);
            if !lp.is_null() {
                set_i32_field(env, lp, "height", "I", px);
                call_void(env, chrome, "setLayoutParams", "(Landroid/view/ViewGroup$LayoutParams;)V", &[jv_l(lp)]);
            }
        }
        // --- theme: "<hex>:<is-light>" -> system bars + icon appearance ---
        "theme" => {
            let mut parts = payload.split(':');
            let hex = parts.next().unwrap_or("");
            let light = parts.next() == Some("1");
            if hex.len() == 6 {
                if let Ok(c) = i64::from_str_radix(hex, 16) {
                    let color = (0xFF000000u64 | c as u64) as i32;
                    let win = call_obj(env, activity, "getWindow", "()Landroid/view/Window;", &[]);
                    if !win.is_null() {
                        call_void(env, win, "setStatusBarColor", "(I)V", &[jv_i(color)]);
                        call_void(env, win, "setNavigationBarColor", "(I)V", &[jv_i(color)]);
                        let sdk = get_static_i32(env, "android/os/Build$VERSION", "SDK_INT");
                        if sdk >= 30 {
                            let ctrl = call_obj(env, win, "getInsetsController", "()Landroid/view/WindowInsetsController;", &[]);
                            if !ctrl.is_null() {
                                let set: i32 = if light { 0x18 } else { 0x00 }; // LIGHT_STATUS|LIGHT_NAV
                                call_void(env, ctrl, "setSystemBarsAppearance", "(II)V", &[jv_i(set), jv_i(0x18)]);
                            }
                        } else if sdk >= 23 {
                            let decor = call_obj(env, win, "getDecorView", "()Landroid/view/View;", &[]);
                            if !decor.is_null() {
                                let vis: i32 = if light { 0x2000 | 0x8000 } else { 0x0000 }; // LIGHT_STATUS_BAR | LIGHT_NAVIGATION_BAR
                                call_void(env, decor, "setSystemUiVisibility", "(I)V", &[jv_i(vis)]);
                            }
                        }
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
        // --- actions ---
        "downloads" => {
            let act = to_java(env, "android.app.DownloadManager.ACTION_VIEW_DOWNLOADS");
            let intent = new_obj(env, "android/content/Intent", "(Ljava/lang/String;)V", &[jv_l(act)]);
            if !intent.is_null() {
                call_void(env, activity, "startActivity", "(Landroid/content/Intent;)V", &[jv_l(intent)]);
            }
        }
        "share" => {
            let u = if payload.is_empty() { app.last_url.clone() } else { payload.to_string() };
            let intent = new_obj(env, "android/content/Intent", "(Ljava/lang/String;)V", &[jv_null()]);
            if !intent.is_null() {
                let action = to_java(env, "android.intent.action.SEND");
                call_void(env, intent, "setAction", "(Ljava/lang/String;)V", &[jv_l(action)]);
                call_void(env, intent, "setType", "(Ljava/lang/String;)V", &[str_arg(env, "text/plain")]);
                call_void(
                    env,
                    intent,
                    "putExtra",
                    "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
                    &[str_arg(env, "android.intent.extra.TEXT"), str_arg(env, &u)],
                );
                let chooser = call_static_obj(
                    env,
                    "android/content/Intent",
                    "createChooser",
                    "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
                    &[jv_l(intent), str_arg(env, "Share")],
                );
                if !chooser.is_null() {
                    call_void(env, activity, "startActivity", "(Landroid/content/Intent;)V", &[jv_l(chooser)]);
                }
            }
        }
        "copy" => {
            let u = if payload.is_empty() { app.last_url.clone() } else { payload.to_string() };
            let clip = call_static_obj(
                env,
                "android/content/ClipData",
                "newPlainText",
                "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                &[str_arg(env, "Madify"), str_arg(env, &u)],
            );
            let svc = to_java(env, "clipboard");
            let cm = call_obj(env, activity, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[jv_l(svc)]);
            if !clip.is_null() && !cm.is_null() {
                call_void(env, cm, "setPrimaryClip", "(Landroid/content/ClipData;)V", &[jv_l(clip)]);
                toast(env, activity, "Link copied");
            }
        }
        "openext" => {
            let u = if payload.is_empty() { app.last_url.clone() } else { payload.to_string() };
            let action = to_java(env, "android.intent.action.VIEW");
            let uri = call_static_obj(env, "android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[str_arg(env, &u)]);
            if !uri.is_null() {
                let intent = new_obj(env, "android/content/Intent", "(Ljava/lang/String;Landroid/net/Uri;)V", &[jv_l(action), jv_l(uri)]);
                if !intent.is_null() {
                    call_void(env, activity, "startActivity", "(Landroid/content/Intent;)V", &[jv_l(intent)]);
                }
            }
        }
        // --- find in page ---
        "find" => {
            if payload.is_empty() {
                call_void(env, content, "clearMatches", "()V", &[]);
            } else {
                call_void(env, content, "findAllAsync", "(Ljava/lang/String;)V", &[str_arg(env, payload)]);
            }
        }
        "findn" => call_void(env, content, "findNext", "(Z)V", &[jv_z(payload != "0")]),
        "findclose" => {
            call_void(env, content, "clearMatches", "()V", &[]);
        }
        // --- ember (burn everything) ---
        "ember_close" => burn_all(env, app),
        // --- clear data (granular) ---
        "clear" => match payload {
            "cache" => {
                call_void(env, content, "clearCache", "(Z)V", &[jv_z(true)]);
                toast(env, activity, "Cache cleared");
            }
            "history" => {
                call_void(env, content, "clearHistory", "()V", &[]);
                toast(env, activity, "History cleared");
            }
            "cookies" => {
                clear_cookies(env, app);
                toast(env, activity, "Cookies cleared");
            }
            "all" => {
                call_void(env, content, "clearCache", "(Z)V", &[jv_z(true)]);
                call_void(env, content, "clearHistory", "()V", &[]);
                clear_cookies(env, app);
                let ws = call_static_obj(env, "android/webkit/WebStorage", "getInstance", "()Landroid/webkit/WebStorage;", &[]);
                if !ws.is_null() {
                    call_void(env, ws, "deleteAllData", "()V", &[]);
                }
                toast(env, activity, "Browsing data cleared");
            }
            _ => {}
        },
        // --- shield toggles ---
        "site_on" => {
            let key = format!("shx:{}", app.host);
            state::set_flag(&key, payload == "0");
            call_void(env, content, "reload", "()V", &[]);
            app.needs_push = true;
        }
        "site_js" => {
            let key = format!("nojs:{}", app.host);
            state::set_flag(&key, payload == "1");
            call_void(env, content, "reload", "()V", &[]);
            app.needs_push = true;
        }
        "flag" => {
            // flag:<name>:<0|1> — global toggles from the panels
            let mut it = payload.splitn(2, ':');
            let name = it.next().unwrap_or("");
            let on = it.next() == Some("1");
            match name {
                "aggr" | "fp" | "night" | "https" | "cleanurl" | "cookies" | "safe" | "shred" | "dnt" => {
                    state::set_flag(name, on);
                    match name {
                        "cookies" => {
                            let cm = call_static_obj(env, "android/webkit/CookieManager", "getInstance", "()Landroid/webkit/CookieManager;", &[]);
                            if !cm.is_null() {
                                call_void(env, cm, "setAcceptCookie", "(Z)V", &[jv_z(on)]);
                            }
                        }
                        "safe" => {
                            let ws = call_obj(env, content, "getSettings", "()Landroid/webkit/WebSettings;", &[]);
                            let sdk = get_static_i32(env, "android/os/Build$VERSION", "SDK_INT");
                            if !ws.is_null() && sdk >= 26 {
                                call_void(env, ws, "setSafeBrowsingEnabled", "(Z)V", &[jv_z(on)]);
                            }
                        }
                        "night" => {
                            let ws = call_obj(env, content, "getSettings", "()Landroid/webkit/WebSettings;", &[]);
                            if !ws.is_null() {
                                if on {
                                    apply_night(env, content, ws);
                                } else {
                                    let ok = app.algo_dark;
                                    if ok {
                                        call_static_void(
                                            env,
                                            "androidx/webkit/WebSettingsCompat",
                                            "setAlgorithmicDarkeningAllowed",
                                            "(Landroid/webkit/WebSettings;Z)V",
                                            &[jv_l(ws), jv_z(false)],
                                        );
                                    } else {
                                        let sdk = get_static_i32(env, "android/os/Build$VERSION", "SDK_INT");
                                        if sdk >= 29 {
                                            let off = get_static_i32(env, "android/webkit/WebSettings", "FORCE_DARK_OFF");
                                            call_void(env, ws, "setForceDark", "(I)V", &[jv_i(off)]);
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                    app.needs_push = true;
                }
                _ => {}
            }
        }
        "tz" => {
            let z: i32 = payload.parse().unwrap_or(100);
            let ws = call_obj(env, content, "getSettings", "()Landroid/webkit/WebSettings;", &[]);
            if !ws.is_null() {
                call_void(env, ws, "setTextZoom", "(I)V", &[jv_i(z)]);
            }
            state::set(&format!("tz{}", app.active), &z.to_string());
        }
        // --- profiles ---
        "hello" => app.needs_push = true,
        "ui" => {
            // open a chrome panel from the home page: ui:<panel>
            let which = match payload {
                "settings" => "Madify.openPanel('settings')",
                "shields" => "Madify.openPanel('shields')",
                "profiles" => "Madify.openPanel('profiles')",
                "menu" => "Madify.openPanel('menu')",
                _ => "",
            };
            if !which.is_empty() {
                eval_js(env, chrome, &format!("window.Madify&&{}", which));
            }
        }
        "pswitch" => {
            let id: i32 = payload.parse().unwrap_or(-1);
            if id >= 0 && app.profiles.iter().any(|(pid, _)| *pid == id) {
                switch_profile(env, app, id);
            }
        }
        "padd" => {
            let name = sanitize_name(payload);
            let max = app.profiles.iter().map(|(id, _)| *id).max().unwrap_or(0);
            let id = max + 1;
            app.profiles.push((id, name.clone()));
            save_profiles(app);
            state::set(&format!("sess{}", id), "");
            switch_profile(env, app, id);
            toast(env, activity, &format!("Profile added: {}", name));
        }
        "prename" => {
            let mut it = payload.splitn(2, ':');
            let id: i32 = it.next().and_then(|s| s.parse().ok()).unwrap_or(-1);
            let name = sanitize_name(it.next().unwrap_or(""));
            if id >= 0 {
                if let Some(e) = app.profiles.iter_mut().find(|(pid, _)| *pid == id) {
                    if !name.is_empty() {
                        e.1 = name;
                    }
                }
                save_profiles(app);
                app.needs_push = true;
            }
        }
        "pdel" => {
            let id: i32 = payload.parse().unwrap_or(-1);
            delete_profile(env, app, id);
        }
        // --- private tab ---
        "private" => {
            if payload == "1" && !app.priv_mode {
                enter_private(env, app);
            } else if payload == "0" && app.priv_mode {
                exit_private(env, app);
            }
        }
        // --- extensions ---
        "exton" => {
            let mut it = payload.rsplitn(2, ':');
            let on = it.next() == Some("1");
            let id = it.next().unwrap_or("");
            ext::set_enabled(id, on);
            app.needs_push = true;
        }
        "extrm" => {
            ext::remove(payload);
            app.needs_push = true;
        }
        "extbi" => {
            state::set_flag(&format!("extbi:{}", payload), true);
            ext::load_all();
            app.needs_push = true;
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Shields data / clear helpers
// ---------------------------------------------------------------------------

unsafe fn clear_cookies(env: Env, app: &mut App) {
    // Per-profile cookie manager when webkit profiles are available
    if app.webkit_profiles && app.active > 0 && !app.priv_mode {
        let store = call_static_obj(env, "androidx/webkit/ProfileStore", "getInstance", "()Landroidx/webkit/ProfileStore;", &[]);
        if !store.is_null() {
            let pname = format!("madify_p{}", app.active);
            let profile = call_obj(env, store, "getProfile", "(Ljava/lang/String;)Landroidx/webkit/Profile;", &[str_arg(env, &pname)]);
            if !profile.is_null() {
                let pcm = call_obj(env, profile, "getCookieManager", "()Landroid/webkit/CookieManager;", &[]);
                if !pcm.is_null() {
                    let cb = make_proxy(env, app.activity.0, "android/webkit/ValueCallback");
                    call_void(env, pcm, "removeAllCookies", "(Landroid/webkit/ValueCallback;)V", &[jv_l(cb)]);
                    return;
                }
            }
        }
    }
    let cm = call_static_obj(env, "android/webkit/CookieManager", "getInstance", "()Landroid/webkit/CookieManager;", &[]);
    if !cm.is_null() {
        let cb = make_proxy(env, app.activity.0, "android/webkit/ValueCallback");
        call_void(env, cm, "removeAllCookies", "(Landroid/webkit/ValueCallback;)V", &[jv_l(cb)]);
    }
}

unsafe fn burn_all(env: Env, app: &mut App) {
    clear_cookies(env, app);
    let ws = call_static_obj(env, "android/webkit/WebStorage", "getInstance", "()Landroid/webkit/WebStorage;", &[]);
    if !ws.is_null() {
        call_void(env, ws, "deleteAllData", "()V", &[]);
    }
    call_void(env, app.cur.0, "clearHistory", "()V", &[]);
    call_void(env, app.cur.0, "clearCache", "(Z)V", &[jv_z(true)]);
    load_home_page(env, app.cur.0);
    call_void(env, app.chrome.0, "reload", "()V", &[]);
    app.needs_push = true;
}

// ---------------------------------------------------------------------------
// Profiles
// ---------------------------------------------------------------------------

fn sanitize_name(s: &str) -> String {
    let mut out: String = s
        .chars()
        .filter(|c| !matches!(c, '=' | '|' | '\n' | '\r' | ';'))
        .take(24)
        .collect();
    out = out.trim().to_string();
    if out.is_empty() {
        out.push('P');
    }
    out
}

fn load_profiles() -> Vec<(i32, String)> {
    let raw = state::get("profiles").unwrap_or_default();
    let mut out: Vec<(i32, String)> = Vec::new();
    for part in raw.split('|') {
        let mut it = part.splitn(2, '=');
        if let (Some(id), Some(name)) = (it.next(), it.next()) {
            if let Ok(id) = id.parse::<i32>() {
                out.push((id, name.to_string()));
            }
        }
    }
    if out.is_empty() {
        out.push((0, "Default".to_string()));
    }
    out
}

fn save_profiles(app: &App) {
    let raw: Vec<String> = app.profiles.iter().map(|(id, n)| format!("{}={}", id, n)).collect();
    state::set("profiles", &raw.join("|"));
}

unsafe fn switch_profile(env: Env, app: &mut App, id: i32) {
    if id == app.active && !app.priv_mode {
        return;
    }
    // save current session
    if !app.priv_mode {
        state::set(&format!("sess{}", app.active), &app.last_url);
    }
    app.active = id;
    state::set_i64("active_profile", id as i64);
    let wv = pool_get(app, env, id);
    swap_content(env, app, wv.0);
    let saved = state::get(&format!("sess{}", id)).unwrap_or_default();
    if !saved.is_empty() && !saved.starts_with(HOME_ORIGIN) && saved != "about:blank" {
        navigate_url(env, app.cur.0, &saved, app.density);
    } else {
        load_home_page(env, app.cur.0);
    }
    call_void(env, app.chrome.0, "reload", "()V", &[]); // re-apply per-profile chrome prefs
    app.needs_push = true;
}

unsafe fn delete_profile(env: Env, app: &mut App, id: i32) {
    if id <= 0 || !app.profiles.iter().any(|(pid, _)| *pid == id) {
        return;
    }
    if id == app.active {
        // switch away first
        switch_profile(env, app, 0);
    }
    // destroy its pooled webview
    if let Some(pos) = app.pool.iter().position(|(pid, _)| *pid == id) {
        let (_, g) = app.pool.remove(pos);
        call_void(env, g.0, "destroy", "()V", &[]);
        del_global(env, &g);
    }
    if app.webkit_profiles {
        let store = call_static_obj(env, "androidx/webkit/ProfileStore", "getInstance", "()Landroidx/webkit/ProfileStore;", &[]);
        if !store.is_null() {
            let pname = format!("madify_p{}", id);
            call_bool(env, store, "deleteProfile", "(Ljava/lang/String;)Z", &[str_arg(env, &pname)]);
        }
    }
    app.profiles.retain(|(pid, _)| *pid != id);
    save_profiles(app);
    app.needs_push = true;
    toast(env, app.activity.0, "Profile deleted");
}

// ---------------------------------------------------------------------------
// Private tab
// ---------------------------------------------------------------------------

unsafe fn enter_private(env: Env, app: &mut App) {
    log("private: enter");
    // destroy stale private profile data, then create a fresh one
    if app.webkit_profiles {
        let store = call_static_obj(env, "androidx/webkit/ProfileStore", "getInstance", "()Landroidx/webkit/ProfileStore;", &[]);
        if !store.is_null() {
            call_bool(env, store, "deleteProfile", "(Ljava/lang/String;)Z", &[str_arg(env, "madify_private")]);
        }
    }
    let act = app.activity.0;
    let cli = app.client.0;
    let wp = app.webkit_profiles;
    let dens = app.density;
    let wv = make_content(env, act, cli, 0, wp, true, dens);
    call_void(env, wv.0, "setBackgroundColor", "(I)V", &[jv_i(BG_COLOR)]);
    let saved = G(wv.0);
    swap_content(env, app, wv.0);
    load_home_page(env, app.cur.0);
    app.priv_mode = true;
    app.priv_wv = Some(saved);
    app.needs_push = true;
    call_void(env, app.chrome.0, "reload", "()V", &[]);
}

unsafe fn exit_private(env: Env, app: &mut App) {
    log("private: exit");
    if let Some(g) = app.priv_wv.take() {
        // detach from layout, destroy, drop the profile's data
        if g.0 == app.cur.0 {
            call_void(env, app.ll.0, "removeView", "(Landroid/view/View;)V", &[jv_l(g.0)]);
        }
        call_void(env, g.0, "destroy", "()V", &[]);
        del_global(env, &g);
    }
    if app.webkit_profiles {
        let store = call_static_obj(env, "androidx/webkit/ProfileStore", "getInstance", "()Landroidx/webkit/ProfileStore;", &[]);
        if !store.is_null() {
            call_bool(env, store, "deleteProfile", "(Ljava/lang/String;)Z", &[str_arg(env, "madify_private")]);
        }
    }
    app.priv_mode = false;
    let wv = pool_get(app, env, app.active);
    swap_content(env, app, wv.0);
    let saved = state::get(&format!("sess{}", app.active)).unwrap_or_default();
    if !saved.is_empty() && !saved.starts_with(HOME_ORIGIN) && saved != "about:blank" {
        navigate_url(env, app.cur.0, &saved, app.density);
    } else {
        load_home_page(env, app.cur.0);
    }
    app.needs_push = true;
    call_void(env, app.chrome.0, "reload", "()V", &[]);
}

// ---------------------------------------------------------------------------
// Downloads (Android DownloadManager — zero Rust deps)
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
// WebViewClient natives — request interception
// ---------------------------------------------------------------------------

/// Serve embedded fonts from the APK assets for the chrome/home origin.
unsafe fn serve_font(env: Env, app: &App, path: &str) -> jobject {
    let name = path.trim_start_matches("/fonts/");
    if name.is_empty() || name.contains("..") || name.contains('/') || !name.ends_with(".woff2") {
        return std::ptr::null_mut();
    }
    let am = app.assets.0;
    if am.is_null() {
        return std::ptr::null_mut();
    }
    let stream = call_obj(
        env,
        am,
        "open",
        "(Ljava/lang/String;)Ljava/io/InputStream;",
        &[str_arg(env, &format!("fonts/{}", name))],
    );
    if stream.is_null() {
        return std::ptr::null_mut();
    }
    new_obj(
        env,
        "android/webkit/WebResourceResponse",
        "(Ljava/lang/String;Ljava/lang/String;Ljava/io/InputStream;)V",
        &[str_arg(env, "font/woff2"), jv_null(), jv_l(stream)],
    )
}

pub fn should_intercept(env: Env, request: jobject) -> jobject {
    unsafe {
        let uri = call_obj(env, request, "getUrl", "()Landroid/net/Uri;", &[]);
        if uri.is_null() {
            return std::ptr::null_mut();
        }
        let host = str_of(env, uri, "getHost", "()Ljava/lang/String;", &[]).unwrap_or_default();
        let path = str_of(env, uri, "getPath", "()Ljava/lang/String;", &[]).unwrap_or_default();

        // 1) Bundled fonts for the chrome/home origin (served from APK assets)
        if host == "home.madify.app" && path.starts_with("/fonts/") {
            if let Some(resp) = with_app(env, |app, env| serve_font(env, app, &path)) {
                if !resp.is_null() {
                    return resp;
                }
            }
        }

        // 2) The shield — check every non-main-frame request
        let main_frame = call_bool(env, request, "isMainFrame", "()Z", &[]);
        let url = str_of(env, uri, "toString", "()Ljava/lang/String;", &[]).unwrap_or_default();
        let aggressive = state::flag("aggr", true);
        let site_on = !state::flag(&format!("shx:{}", host_of(&url)), false);
        if site_on && adblock::check(&host, &url, main_frame, aggressive) {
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
            return resp;
        }
        std::ptr::null_mut()
    }
}

// ---------------------------------------------------------------------------
// WebViewClient natives — page lifecycle + injections
// ---------------------------------------------------------------------------

const FP_JS: &str = r#"(function(){if(window.__madify_fp)return;window.__madify_fp=1;
try{var g=CanvasRenderingContext2D.prototype.getImageData;CanvasRenderingContext2D.prototype.getImageData=function(){var d=g.apply(this,arguments);for(var i=0;i<d.data.length;i+=973){d.data[i]=(d.data[i]^1)&255;}return d;};}catch(e){}
try{var t=HTMLCanvasElement.prototype.toDataURL;HTMLCanvasElement.prototype.toDataURL=function(){try{var c=this.getContext('2d');if(c&&this.width&&this.height){var d=c.getImageData(0,0,this.width,this.height);c.putImageData(d,0,0);}}catch(e){}return t.apply(this,arguments);};}catch(e){}
try{var gp=WebGLRenderingContext.prototype.getParameter;WebGLRenderingContext.prototype.getParameter=function(p){if(p===37445)return'Generic Vendor';if(p===37446)return'Generic Renderer';return gp.call(this,p);};}catch(e){}
try{var gp2=WebGL2RenderingContext.prototype.getParameter;WebGL2RenderingContext.prototype.getParameter=function(p){if(p===37445)return'Generic Vendor';if(p===37446)return'Generic Renderer';return gp2.call(this,p);};}catch(e){}
try{Object.defineProperty(navigator,'webdriver',{get:function(){return false;}});}catch(e){}
try{Object.defineProperty(screen,'colorDepth',{get:function(){return 24;}});}catch(e){}
})();"#;

const DNT_JS: &str = "(function(){try{Object.defineProperty(navigator,'doNotTrack',{get:function(){return '1';}});}catch(e){}})();";

const NIGHT_CSS: &str = "html{-webkit-filter:invert(1) hue-rotate(180deg) contrast(.92)!important;background:#fff!important}\
img,video,picture,canvas,svg,iframe,embed,object,[style*='background-image']{-webkit-filter:invert(1) hue-rotate(180deg)!important}";

pub fn on_page_started(env: Env, url: &str) {
    with_app(env, |app, env| unsafe {
        app.host = host_of(url);
        adblock::set_site(&app.host);
        let chrome = app.chrome.0;
        eval_js(env, chrome, &format!("window.Madify&&Madify.setUrl({})", jesc(url)));
        eval_js(env, chrome, "window.Madify&&Madify.setLoading(true)");

        // Injections for real web pages (skip Madify's own home page)
        if url.starts_with(HOME_ORIGIN) || url.starts_with("about:") || url.is_empty() {
            return;
        }
        let content = app.cur.0;
        let host = app.host.clone();

        // 1) Shields for this site on? hide ad containers.
        if !state::flag(&format!("shx:{}", host), false) {
            let css_js = format!(
                "(function(){{var s=document.createElement('style');s.setAttribute('data-madify','shield');s.textContent={};(document.head||document.documentElement).appendChild(s);}})();",
                jesc(adblock::COSMETIC_CSS)
            );
            eval_js(env, content, &css_js);
        }
        // 2) Fingerprint guard
        if state::flag("fp", true) {
            eval_js(env, content, FP_JS);
        }
        // 3) Do-Not-Track signal
        if state::flag("dnt", true) {
            eval_js(env, content, DNT_JS);
        }
        // 4) Night mode (only when algorithmic darkening is unavailable)
        if state::flag("night", false) && !app.algo_dark {
            let css_js = format!(
                "(function(){{var s=document.createElement('style');s.setAttribute('data-madify','night');s.textContent={};(document.head||document.documentElement).appendChild(s);}})();",
                jesc(NIGHT_CSS)
            );
            eval_js(env, content, &css_js);
        }
        // 5) Userscripts at document-start
        let agg = state::flag("aggr", true);
        let _ = agg;
        for code in ext::code_for_page(url, true) {
            let js = format!("{}{}", ext::GM_PRELUDE, code);
            eval_js(env, content, &js);
        }
    });
}

pub fn on_page_finished(env: Env, url: &str) {
    with_app(env, |app, env| unsafe {
        let chrome = app.chrome.0;
        eval_js(env, chrome, "window.Madify&&Madify.setLoading(false)");

        if !url.starts_with(HOME_ORIGIN) && !url.is_empty() {
            let content = app.cur.0;
            for code in ext::code_for_page(url, false) {
                let js = format!("{}{}", ext::GM_PRELUDE, code);
                eval_js(env, content, &js);
            }
        } else {
            // Home is up: push identity + stats
            push_state(env, app);
        }
        adblock::flush();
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
        if !app.priv_mode {
            state::set(&format!("sess{}", app.active), &app.last_url);
        }
        adblock::flush();
    });
}

pub fn on_destroy(env: Env) {
    with_app(env, |app, _env| {
        if !app.priv_mode {
            state::set(&format!("sess{}", app.active), &app.last_url);
        }
        adblock::flush();
        // "Shred on exit": wipe cookies + web storage + history when leaving.
        if state::flag("shred", false) {
            unsafe {
                let env = _env;
                let activity = app.activity.0;
                clear_cookies(env, app);
                let ws = call_static_obj(env, "android/webkit/WebStorage", "getInstance", "()Landroid/webkit/WebStorage;", &[]);
                if !ws.is_null() {
                    call_void(env, ws, "deleteAllData", "()V", &[]);
                }
                call_void(env, app.cur.0, "clearHistory", "()V", &[]);
                let _ = activity;
            }
        }
    });
}

/// BACK key: close an open panel first, else go back in web history.
pub fn on_key(env: Env, key_code: i32) -> bool {
    if key_code == 4 {
        with_app(env, |app, env| unsafe {
            // is a panel open? (chrome sets a tiny cookie flag)
            let cm = call_static_obj(env, "android/webkit/CookieManager", "getInstance", "()Landroid/webkit/CookieManager;", &[]);
            if !cm.is_null() {
                if let Some(cookie) = str_of(
                    env,
                    cm,
                    "getCookie",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                    &[str_arg(env, HOME_ORIGIN)],
                ) {
                    if cookie_val(&cookie, "mpanel") == Some("1".to_string()) {
                        eval_js(env, app.chrome.0, "window.Madify&&Madify.closePanel&&Madify.closePanel(true)");
                        return true;
                    }
                }
            }
            let content = app.cur.0;
            if call_bool(env, content, "canGoBack", "()Z", &[]) {
                call_void(env, content, "goBack", "()V", &[]);
                return true;
            }
            false
        })
        .unwrap_or(false)
    } else {
        false
    }
}

