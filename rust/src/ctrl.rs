//! Local control API on 127.0.0.1:47832 (same contract as the Python buddy):
//!   GET /status   GET /weather[?refresh=1]   POST /cmd {"cmd": ..., "value": ...}
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub fn port() -> u16 {
    std::env::var("BAHEEG_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(47832)
}
pub const COMMANDS: &[&str] = &[
    "show", "hide", "toggle", "quit", "start", "outfit", "mute", "pomodoro", "timer", "say", "do", "follow", "windows", "talk",
    "reminders", "music", "tram_ride", "dump", "throw", "ground", "wallpaper", "wallpaper_auto", "weather", "recenter", "autostart",
];

pub enum Msg {
    Cmd(serde_json::Value),
    Wx(crate::weather::Wx),
}

#[derive(Default)]
pub struct Shared {
    pub status: Mutex<String>,
    pub weather: Mutex<String>,
    pub refresh_wx: AtomicBool,
    pub actions: Mutex<Vec<String>>,
    pub outfits: Mutex<Vec<String>>,
}

fn reply(s: &mut TcpStream, code: u16, body: &str) {
    let text = if code == 200 { "OK" } else { "Error" };
    let r = format!(
        "HTTP/1.1 {code} {text}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = s.write_all(r.as_bytes());
}

fn handle(mut s: TcpStream, shared: &Shared, tx: &Sender<Msg>) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(3)));
    let mut buf = Vec::new();
    let mut tmp = [0u8; 2048];
    let (head_end, clen) = loop {
        let Ok(n) = s.read(&mut tmp) else { return };
        if n == 0 {
            return;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..p]).to_lowercase();
            let cl = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
            break (p + 4, cl);
        }
        if buf.len() > 65536 {
            return;
        }
    };
    while buf.len() < head_end + clen {
        let Ok(n) = s.read(&mut tmp) else { return };
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
    }
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let first = head.lines().next().unwrap_or("");
    let mut it = first.split_whitespace();
    let (method, full) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
    let path = full.split('?').next().unwrap_or("").trim_end_matches('/');
    match (method, path) {
        ("GET", "" | "/status") => reply(&mut s, 200, &shared.status.lock().unwrap().clone()),
        ("GET", "/weather") => {
            if full.contains("refresh=1") {
                shared.refresh_wx.store(true, Ordering::Relaxed);
            }
            let w = shared.weather.lock().unwrap().clone();
            reply(&mut s, 200, if w.is_empty() { r#"{"ok":false,"error":"no weather yet"}"# } else { &w });
        }
        ("POST", "/cmd") => {
            let body = &buf[head_end..(head_end + clen).min(buf.len())];
            let Ok(d) = serde_json::from_slice::<serde_json::Value>(body) else {
                return reply(&mut s, 400, r#"{"ok":false,"error":"bad JSON"}"#);
            };
            let Some(c) = d["cmd"].as_str() else {
                return reply(&mut s, 400, r#"{"ok":false,"error":"missing cmd"}"#);
            };
            if !COMMANDS.contains(&c) {
                let e = serde_json::json!({"ok": false, "error": format!("unknown cmd {:?} (known: {})", c, COMMANDS.join(", "))});
                return reply(&mut s, 400, &e.to_string());
            }
            if c == "do" {
                let ok = d["value"].as_str().map(|v| shared.actions.lock().unwrap().iter().any(|a| a == v)).unwrap_or(false);
                if !ok {
                    let e = serde_json::json!({"ok": false, "error": format!("do value must be one of {:?}", shared.actions.lock().unwrap().clone())});
                    return reply(&mut s, 400, &e.to_string());
                }
            }
            if c == "say" && d["value"].as_str().map(|v| v.trim().is_empty()).unwrap_or(true) {
                return reply(&mut s, 400, r#"{"ok":false,"error":"say needs a text value"}"#);
            }
            let _ = tx.send(Msg::Cmd(d.clone()));
            reply(&mut s, 200, &serde_json::json!({"ok": true, "cmd": c}).to_string());
        }
        _ => reply(&mut s, 404, r#"{"ok":false,"error":"GET /status, GET /weather[?refresh=1], POST /cmd"}"#),
    }
}

pub fn start(shared: Arc<Shared>, tx: Sender<Msg>) {
    let Ok(l) = TcpListener::bind(("127.0.0.1", port())) else { return };
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            handle(c, &shared, &tx);
        }
    });
}
