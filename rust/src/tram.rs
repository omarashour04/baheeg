//! Live tram feed from the wallpaper (local endpoint 127.0.0.1:47833/tram), same contract as the Python buddy.
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Tram {
    pub phase: String,
    pub x: f64,
    pub door_x: f64,
    pub stop_x: f64,
    pub vx: f64,
    pub stop_id: i64,
    pub door_open: f64,
    pub floor_y: Option<f64>,
}

#[derive(Default)]
pub struct Feed {
    pub state: Mutex<Option<Tram>>,
    pub fast: AtomicBool,
    pub enabled: AtomicBool,
}

fn num(d: &serde_json::Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|k| d[*k].as_f64().or_else(|| d[*k].as_str().and_then(|s| s.parse().ok())))
}

fn normalise(d: &serde_json::Value) -> Option<Tram> {
    if !d["present"].as_bool().unwrap_or(false) {
        return None;
    }
    let ph = d["phase"].as_str().unwrap_or("").to_lowercase();
    let ph = match ph.as_str() {
        "stopping" => "stopped",
        "arriving" => "approaching",
        "leaving" => "departing",
        p => p,
    }
    .to_string();
    if !["approaching", "stopped", "doors_open", "doors_closing", "departing"].contains(&ph.as_str()) {
        return None;
    }
    let x = num(d, &["x", "door_x", "stop_x"])?;
    let door = num(d, &["door_x", "x", "stop_x"])?;
    let stop = num(d, &["stop_x", "door_x", "x"])?;
    Some(Tram {
        door_open: num(d, &["door_open"]).unwrap_or(if ph == "doors_open" { 1.0 } else { 0.0 }),
        phase: ph,
        x,
        door_x: door,
        stop_x: stop,
        vx: num(d, &["vx"]).unwrap_or(0.0),
        stop_id: d["stop_id"].as_i64().unwrap_or(0),
        floor_y: num(d, &["floor_y"]),
    })
}

fn fetch() -> Option<Tram> {
    let port = std::env::var("BAHEEG_TRAM_PORT").ok().and_then(|p| p.parse::<u16>().ok()).unwrap_or(47833);
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().ok()?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(400)).ok()?;
    s.set_read_timeout(Some(Duration::from_millis(600))).ok()?;
    s.write_all(b"GET /tram HTTP/1.0\r\nHost: x\r\n\r\n").ok()?;
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).ok()?;
    let p = buf.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    normalise(&serde_json::from_slice(&buf[p..]).ok()?)
}

pub fn start() -> Arc<Feed> {
    let f = Arc::new(Feed::default());
    f.enabled.store(true, Ordering::Relaxed);
    let g = f.clone();
    std::thread::spawn(move || loop {
        if g.enabled.load(Ordering::Relaxed) {
            *g.state.lock().unwrap() = fetch();
        } else {
            *g.state.lock().unwrap() = None;
        }
        std::thread::sleep(Duration::from_millis(if g.fast.load(Ordering::Relaxed) { 120 } else { 2000 }));
    });
    f
}
