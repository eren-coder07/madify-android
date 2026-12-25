//! Madify Extensions — a userscript engine for the Chrome/Tampermonkey format.
//!
//! Scripts carry a `==UserScript==` metadata header (@name, @match, @run-at,
//! ...) exactly like Chrome userscript extensions. Madify parses the header,
//! matches pages, and injects the code with a small GM_* compatibility
//! prelude. Scripts are stored as files in the app's private dir; a few
//! built-ins ship inside the binary.

use crate::state;
use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

#[derive(Clone)]
pub struct Script {
    pub id: String,      // stable id: name+namespace hash
    pub name: String,
    #[allow(dead_code)]
    pub ns: String,
    pub ver: String,
    pub desc: String,
    pub matches: Vec<String>,
    pub start: bool,     // @run-at document-start
    pub code: String,
    pub enabled: bool,
    pub builtin: bool,
}

static SCRIPTS: Mutex<Vec<Script>> = Mutex::new(Vec::new());
static DIR: OnceLock<String> = OnceLock::new();

/// Remember the private files dir (called once at boot).
pub fn init(files_dir: &str) {
    let _ = DIR.set(files_dir.to_string());
}

// ---------------------------------------------------------------------------
// Built-in scripts (ship inside libmadify.so)
// ---------------------------------------------------------------------------

const BI_SPEED: &str = r#"// ==UserScript==
// @name Video Speed Control
// @description Press S/D to slow down or speed up any video, R to reset.
// @match *://*/*
// @grant none
// ==/UserScript==
(function(){
  var rate=1;
  function show(r){var t=document.createElement('div');t.textContent=r+'x';
    t.style.cssText='position:fixed;z-index:2147483647;top:14px;left:14px;background:rgba(0,0,0,.75);color:#fff;font:600 16px sans-serif;padding:6px 12px;border-radius:8px;pointer-events:none;transition:opacity .3s';
    document.body.appendChild(t);setTimeout(function(){t.style.opacity='0';setTimeout(function(){t.remove()},350)},700);}
  addEventListener('keydown',function(e){if(/INPUT|TEXTAREA/.test(document.activeElement&&document.activeElement.tagName||''))return;
    var k=e.key.toLowerCase();
    if(k==='s'){rate=Math.max(.25,rate-.25);}else if(k==='d'){rate=Math.min(4,rate+.25);}else if(k==='r'){rate=1;}else return;
    document.querySelectorAll('video,audio').forEach(function(v){v.playbackRate=rate;});show(rate);},true);
  addEventListener('play',function(e){e.target.playbackRate=rate;},true);
})();
"#;

const BI_EXPAND: &str = r#"// ==UserScript==
// @name Expand All
// @description Clicks every "read more" / "show more" button and expands truncated articles.
// @match *://*/*
// @grant none
// ==/UserScript==
(function(){
  function go(){
    document.querySelectorAll('button,a,[role="button"]').forEach(function(el){
      var t=(el.textContent||'').toLowerCase();
      if(t.length<30&&/(read more|show more|more|expand|continue reading|ver más|mehr|ещё|展开|続きを読む)/i.test(t)){try{el.click();}catch(e){}}
    });
    document.querySelectorAll('[class*="truncat"],[class*="clamp"]').forEach(function(el){el.style.maxHeight='none';el.style.overflow='visible';el.style.webkitLineClamp='unset';});
  }
  setTimeout(go,1200);setTimeout(go,4000);
})();
"#;

const BI_DARK: &str = r#"// ==UserScript==
// @name Dark Web
// @description Force a clean dark palette on any site (toggle off to disable).
// @match *://*/*
// @grant GM_addStyle
// ==/UserScript==
GM_addStyle('html{-webkit-filter:invert(1) hue-rotate(180deg) contrast(.92) !important;background:#fff !important}\
img,video,picture,canvas,svg,iframe,[style*="background-image"]{-webkit-filter:invert(1) hue-rotate(180deg) !important}\
input,textarea,select{background:#111 !important;color:#eee !important}');
"#;

const BUILTINS: &[(&str, &str)] = &[("Video Speed Control", BI_SPEED), ("Expand All", BI_EXPAND), ("Dark Web", BI_DARK)];

// ---------------------------------------------------------------------------
// Header parsing / matching
// ---------------------------------------------------------------------------

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Extract `// @key value` metadata from a userscript header.
fn parse_header(code: &str) -> Option<(String, Vec<(String, String)>)> {
    let mut in_block = false;
    let mut meta: Vec<(String, String)> = Vec::new();
    let mut name = String::new();
    for line in code.lines() {
        let t = line.trim();
        if t.contains("==UserScript==") {
            in_block = true;
            continue;
        }
        if t.contains("==/UserScript==") {
            break;
        }
        if in_block && t.starts_with("//") {
            let rest = t[2..].trim();
            if let Some(stripped) = rest.strip_prefix('@') {
                let mut it = stripped.splitn(2, char::is_whitespace);
                let k = (it.next().unwrap_or("").to_lowercase(), it.next().unwrap_or("").trim().to_string());
                if k.0 == "name" {
                    name = k.1.clone();
                }
                meta.push(k);
            }
        }
    }
    if name.is_empty() {
        return None;
    }
    Some((name, meta))
}

/// Wildcard matcher for `@match` patterns (`*` = any run, no `/` restriction
/// inside the path part; scheme may be `*`).
pub fn glob_match(pat: &str, text: &str) -> bool {
    let p: Vec<char> = pat.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    fn go(p: &[char], t: &[char]) -> bool {
        if p.is_empty() {
            return t.is_empty();
        }
        if p[0] == '*' {
            // collapse consecutive stars
            let np = &p[1..];
            if np.is_empty() {
                return true;
            }
            for i in 0..=t.len() {
                if go(np, &t[i..]) {
                    return true;
                }
            }
            return false;
        }
        if t.is_empty() {
            return false;
        }
        if p[0] == '?' || p[0] == t[0] {
            go(&p[1..], &t[1..])
        } else {
            false
        }
    }
    go(&p, &t)
}

/// Does this script apply to `url`? Handles `@match` (with optional `@include` fallback).
pub fn matches_url(script: &Script, url: &str) -> bool {
    let u = url.to_lowercase();
    for m in &script.matches {
        let pat = m.to_lowercase();
        if pat == "<all_urls>" || pat == "*://*/*" || pat == "*" {
            return true;
        }
        // Expand shorthand: scheme part may be '*'
        let ok = glob_match(&pat, &u) || {
            // also try matching host+path when scheme differs
            if let Some(scheme_end) = u.find("://") {
                if let Some(pat_scheme_end) = pat.find("://") {
                    glob_match(&pat[pat_scheme_end + 3..], &u[scheme_end + 3..])
                } else {
                    false
                }
            } else {
                false
            }
        };
        if ok {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Storage / lifecycle
// ---------------------------------------------------------------------------

fn files_dir() -> String {
    DIR.get().cloned().unwrap_or_default()
}

fn script_path(id: &str) -> String {
    let d = files_dir();
    if d.is_empty() {
        return format!("/data/local/tmp/madify_ext_{id}.js");
    }
    format!("{d}/ext/{id}.js")
}

/// Load scripts from disk + apply built-ins. Called once at boot.
pub fn load_all() {
    init_dirs();
    let mut out: Vec<Script> = Vec::new();
    let dir = format!("{}/ext", files_dir());
    if let Ok(rd) = fs::read_dir(&dir) {
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            if p.extension().and_then(|e| e.to_str()) != Some("js") {
                continue;
            }
            if let Ok(code) = fs::read_to_string(&p) {
                if let Some(s) = script_from_code(&code, false) {
                    let mut s = s;
                    s.enabled = state::flag(&format!("exton:{}", s.id), true);
                    out.push(s);
                }
            }
        }
    }
    for (idx, (_bname, bcode)) in BUILTINS.iter().enumerate() {
        let id = format!("bi-{}", idx);
        let on = state::flag(&format!("extbi:{id}"), false);
        if !on {
            continue;
        }
        if let Some(mut s) = script_from_code(bcode, true) {
            s.id = id;
            s.enabled = true;
            out.push(s);
        }
    }
    if let Ok(mut g) = SCRIPTS.lock() {
        *g = out;
    }
}

fn init_dirs() {
    let dir = format!("{}/ext", files_dir());
    if !dir.is_empty() {
        let _ = fs::create_dir_all(&dir);
    }
}

fn script_from_code(code: &str, builtin: bool) -> Option<Script> {
    let (name, meta) = parse_header(code)?;
    let mut matches = Vec::new();
    let mut ns = String::new();
    let mut ver = String::new();
    let mut desc = String::new();
    let mut start = false;
    for (k, v) in &meta {
        match k.as_str() {
            "match" | "include" => matches.push(v.clone()),
            "namespace" => ns = v.clone(),
            "version" => ver = v.clone(),
            "description" => desc = v.clone(),
            "run-at" => start = v.contains("start"),
            _ => {}
        }
    }
    if matches.is_empty() {
        matches.push("*://*/*".into());
    }
    let id = format!("{:x}", fnv1a(&format!("{}|{}", name, ns)));
    Some(Script { id, name, ns, ver, desc, matches, start, code: code.to_string(), enabled: true, builtin })
}

/// Save a userscript (from paste or URL import). Validates the header.
pub fn install(code: &str) -> Result<String, &'static str> {
    let s = script_from_code(code, false).ok_or("no ==UserScript== header / @name")?;
    if s.code.len() > 400_000 {
        return Err("script too large");
    }
    let dir = format!("{}/ext", files_dir());
    let _ = fs::create_dir_all(&dir);
    fs::write(Path::new(&script_path(&s.id)), s.code.as_bytes()).map_err(|_| "write failed")?;
    if let Ok(mut g) = SCRIPTS.lock() {
        g.retain(|x| x.id != s.id);
        let mut s2 = s.clone();
        s2.enabled = state::flag(&format!("exton:{}", s.id), true);
        g.push(s2);
    }
    Ok(s.name)
}

pub fn remove(id: &str) {
    if id.starts_with("bi-") {
        state::set_flag(&format!("extbi:{id}"), false);
    } else {
        let _ = fs::remove_file(Path::new(&script_path(id)));
    }
    if let Ok(mut g) = SCRIPTS.lock() {
        g.retain(|x| x.id != id);
    }
}

pub fn set_enabled(id: &str, on: bool) {
    state::set_flag(&format!("exton:{id}"), on);
    if let Ok(mut g) = SCRIPTS.lock() {
        for s in g.iter_mut() {
            if s.id == id {
                s.enabled = on;
            }
        }
    }
}

/// JSON summary for the settings UI.
pub fn list_json() -> String {
    let g = SCRIPTS.lock().ok();
    let list = match &g {
        Some(l) => l,
        None => return "[]".into(),
    };
    let mut out = String::from("[");
    for (i, s) in list.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"i\":\"{}\",\"n\":{},\"v\":{},\"d\":{},\"on\":{},\"bi\":{}}}",
            s.id,
            jstr(&s.name),
            jstr(&s.ver),
            jstr(&s.desc),
            s.enabled,
            s.builtin
        ));
    }
    out.push(']');
    out
}

fn jstr(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' | '\r' => o.push(' '),
            '<' => o.push_str("\\u003c"),
            _ => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Collect code for every enabled script that matches `url` at the given stage.
pub fn code_for_page(url: &str, at_start: bool) -> Vec<String> {
    let g = SCRIPTS.lock().ok();
    let list = match &g {
        Some(l) => l,
        None => return Vec::new(),
    };
    list.iter()
        .filter(|s| s.enabled && s.start == at_start && matches_url(s, url))
        .map(|s| s.code.clone())
        .collect()
}

/// The GM_* compatibility prelude, prepended to every injected script.
pub const GM_PRELUDE: &str = r#"(function(){var MAD={};
window.unsafeWindow=window;
window.GM_info={script:{}};})();
if(typeof GM_addStyle==='undefined'){window.GM_addStyle=function(css){var s=document.createElement('style');s.textContent=css;(document.head||document.documentElement).appendChild(s);return s;};}
if(typeof GM_setValue==='undefined'){window.GM_setValue=function(k,v){try{localStorage.setItem('madify_gm_'+location.hostname+'_'+k,JSON.stringify(v))}catch(e){}};window.GM_getValue=function(k,d){try{var v=localStorage.getItem('madify_gm_'+location.hostname+'_'+k);return v===null?d:JSON.parse(v)}catch(e){return d}};window.GM_deleteValue=function(k){try{localStorage.removeItem('madify_gm_'+location.hostname+'_'+k)}catch(e){}};window.GM_listValues=function(){var o=[];try{for(var i=0;i<localStorage.length;i++){var k=localStorage.key(i);if(k&&k.indexOf('madify_gm_')===0)o.push(k.slice(11+k.indexOf('_')));}}catch(e){}return o;};}
if(typeof GM_xmlhttpRequest==='undefined'){window.GM_xmlhttpRequest=function(o){try{fetch(o.url,{method:o.method||'GET',headers:o.headers||{}}).then(function(r){return r.text().then(function(t){o.onload&&o.onload({status:r.status,responseText:t,response:t});});}).catch(function(e){o.onerror&&o.onerror(e);});}catch(e){o.onerror&&o.onerror(e);}};}
if(typeof GM_openInTab==='undefined'){window.GM_openInTab=function(u){window.open(u,'_blank');};}
if(typeof GM_notification==='undefined'){window.GM_notification=function(t){};}
if(typeof GM_download==='undefined'){window.GM_download=function(u,n){var a=document.createElement('a');a.href=u;a.download=n||'';document.body.appendChild(a);a.click();a.remove();};}
"#;
