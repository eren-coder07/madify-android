//! Tiny on-disk key/value store (no serde, no JSON — Madify stays small).
//! One file in the app's private data dir: `madify.kv`, lines of `key=value`.

use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

static DIR: OnceLock<PathBuf> = OnceLock::new();
const FILE: &str = "madify.kv";

/// Point the store at the app's private files dir (called once at boot).
pub fn init(files_dir: &str) {
    let _ = DIR.set(PathBuf::from(files_dir).join(FILE));
}

fn path() -> PathBuf {
    DIR.get().cloned().unwrap_or_else(|| PathBuf::from("/data/local/tmp/madify.kv"))
}

/// Read a key, if present.
pub fn get(key: &str) -> Option<String> {
    let data = fs::read_to_string(path()).ok()?;
    for line in data.lines() {
        let mut it = line.splitn(2, '=');
        if it.next()? == key {
            return it.next().map(|s| s.to_string());
        }
    }
    None
}

/// Write a key (read-modify-write with an atomic rename).
pub fn set(key: &str, val: &str) {
    let p = path();
    let mut out = String::new();
    if let Ok(data) = fs::read_to_string(&p) {
        for line in data.lines() {
            if line.is_empty() {
                continue;
            }
            let k = line.split('=').next().unwrap_or("");
            if k != key {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out.push_str(key);
    out.push('=');
    out.push_str(val);
    out.push('\n');
    let tmp = p.with_extension("tmp");
    if fs::write(&tmp, out.as_bytes()).is_ok() {
        let _ = fs::rename(&tmp, &p);
    }
}

pub fn get_i64(key: &str) -> i64 {
    get(key).and_then(|s| s.parse().ok()).unwrap_or(0)
}

pub fn set_i64(key: &str, v: i64) {
    set(key, &v.to_string());
}

pub fn flag(key: &str, default: bool) -> bool {
    match get(key) {
        Some(v) => v == "1",
        None => default,
    }
}

pub fn set_flag(key: &str, on: bool) {
    set(key, if on { "1" } else { "0" });
}
