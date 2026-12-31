//! Settings file, shared with the Python version: %APPDATA%\AlexandriaWallpaper\settings.json
//! Same keys: weather (null | clear|partly|overcast|rain|storm|fog), pause_maximized, hud, view, rotate_min.
use crate::contracts::json::{self, J};
use crate::shared::{Config, Shared};
use std::path::PathBuf;

pub const VIEWS: [(&str, &str); 7] = [
    ("harbour", "Corniche harbour"),
    ("biblio", "Bibliotheca Alexandrina"),
    ("aerial", "Alexandria from above"),
    ("qaitbay", "Qaitbay Citadel"),
    ("stanley", "Stanley Bridge"),
    ("montaza", "Montaza Palace"),
    ("raml", "Raml Station"),
];
const WEATHERS: [&str; 6] = ["clear", "partly", "overcast", "rain", "storm", "fog"];

pub fn path() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("AlexandriaWallpaper").join("settings.json")
}

/// Reads the file. Missing or broken file gives the defaults; bad values are ignored one by one.
pub fn load() -> Config {
    let mut c = Config::default();
    if let Ok(text) = std::fs::read_to_string(path()) {
        if let Some(j) = json::parse(text.trim_start_matches('\u{feff}')) {
            apply(&mut c, &j);
        }
    }
    c
}

fn apply(c: &mut Config, j: &J) {
    match j.get("weather") {
        Some(J::Null) => c.weather = None,
        Some(J::Str(s)) if WEATHERS.contains(&s.as_str()) => c.weather = Some(s.clone()),
        _ => {}
    }
    if let Some(b) = j.get("pause_maximized").and_then(J::bool) {
        c.pause_maximized = b;
    }
    if let Some(b) = j.get("hud").and_then(J::bool) {
        c.hud = b;
    }
    if let Some(v) = j.gs("view") {
        if v == "auto" || VIEWS.iter().any(|(k, _)| *k == v) {
            c.view = v;
        }
    }
    if let Some(n) = j.gf("rotate_min") {
        if (1.0..=1440.0).contains(&n) {
            c.rotate_min = n as u32;
        }
    }
}

/// Writes `sh.cfg` (write to a temp file, then rename, so a crash never leaves half a file).
pub fn save(sh: &Shared) {
    let c = sh.cfg.lock().unwrap().clone();
    let text = format!(
        "{{\"weather\": {}, \"pause_maximized\": {}, \"hud\": {}, \"view\": {}, \"rotate_min\": {}}}",
        c.weather.as_deref().map(json::quote).unwrap_or_else(|| "null".into()),
        c.pause_maximized,
        c.hud,
        json::quote(&c.view),
        c.rotate_min
    );
    let p = path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = p.with_extension("json.tmp");
    if std::fs::write(&tmp, text).is_ok() && std::fs::rename(&tmp, &p).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}
