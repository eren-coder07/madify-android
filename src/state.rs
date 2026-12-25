//! Simple on-disk state (no serde, no JSON — Madify stays tiny).
//! One file in the app's private data dir: `madify.state`.

use std::fs;
use std::path::Path;

const FILE: &str = "madify.state";

/// Persist the last browsed URL so the session survives process death.
pub fn save(files_dir: &str, url: &str) {
    if url.is_empty() || url == "about:blank" || url.starts_with("about:") {
        return;
    }
    let path = Path::new(files_dir).join(FILE);
    if fs::write(&path, url).is_err() {
        // Non-fatal: session restore simply won't be available.
    }
}

/// Load the last browsed URL, if any.
pub fn load(files_dir: &str) -> Option<String> {
    let path = Path::new(files_dir).join(FILE);
    fs::read_to_string(&path).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}
