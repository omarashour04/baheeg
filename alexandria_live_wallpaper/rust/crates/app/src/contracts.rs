//! Local contracts with the rest of the desktop.
//!
//!  * serves the tram feed the buddy rides:   GET http://127.0.0.1:47833/tram   (also "/")
//!  * calls the buddy's control API:          http://127.0.0.1:47832  (/status, /weather, POST /cmd) - the wallpaper only calls it
//!  * keeps `Shared::live_wx` fresh: the buddy's /weather if it is up, otherwise Open-Meteo through WinHTTP
//!
//! No async runtime, no HTTP crate: plain std sockets for the local bits, WinHTTP (part of Windows) for the internet bit.
//! Idle cost: one thread parked in accept(), one thread asleep between 15-minute weather checks.
#[path = "json.rs"]
pub mod json; // lives in src/json.rs; declared here so main.rs needs no extra line
use json::J;
use crate::shared::Shared;
use scenes::{LiveWx, TramInfo};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const TRAM_PORT: u16 = 47833;
pub const BUDDY_ADDR: &str = "127.0.0.1:47832";
const LAT: &str = "31.2001";
const LON: &str = "29.9187";

/// Starts the tram feed server and the weather refresher. Call once, after settings are loaded.
pub fn spawn(sh: Arc<Shared>) {
    let s = sh.clone();
    let _ = std::thread::Builder::new().name("tram-feed".into()).stack_size(128 * 1024).spawn(move || {
        if let Ok(l) = TcpListener::bind(("127.0.0.1", TRAM_PORT)) {
            tram_server(s, l)
        } // port busy: another copy already serves it
    });
    let _ = std::thread::Builder::new().name("weather".into()).stack_size(256 * 1024).spawn(move || weather_loop(sh));
}

// ------------------------------------------------------------------ tiny HTTP client (loopback)

/// One request, whole answer body back. None when the other side is down, slow or answers with an error.
pub fn http(addr: &str, method: &str, path: &str, body: Option<&str>, timeout_ms: u64) -> Option<String> {
    let sa: SocketAddr = addr.parse().ok()?;
    let t = Duration::from_millis(timeout_ms);
    let mut s = TcpStream::connect_timeout(&sa, t).ok()?;
    s.set_read_timeout(Some(t)).ok()?;
    s.set_write_timeout(Some(t)).ok()?;
    let b = body.unwrap_or("");
    let req = if body.is_some() {
        format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{b}", b.len())
    } else {
        format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n")
    };
    s.write_all(req.as_bytes()).ok()?;
    let mut raw = Vec::new();
    let _ = s.take(1 << 20).read_to_end(&mut raw); // a timeout after the body is fine; we keep what we got
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, rest) = text.split_once("\r\n\r\n")?;
    if !head.starts_with("HTTP/1.") || !head.split(' ').nth(1)?.starts_with('2') {
        return None;
    }
    if head.to_ascii_lowercase().contains("transfer-encoding: chunked") {
        return Some(dechunk(rest));
    }
    Some(rest.to_string())
}

fn dechunk(s: &str) -> String {
    let (mut out, mut rest) = (String::new(), s);
    while let Some((len, tail)) = rest.split_once("\r\n") {
        let n = usize::from_str_radix(len.trim(), 16).unwrap_or(0);
        if n == 0 || tail.len() < n {
            break;
        }
        out.push_str(&tail[..n]);
        rest = tail[n..].trim_start_matches("\r\n");
    }
    out
}

// ------------------------------------------------------------------ buddy control API

#[derive(Clone, Debug, Default)]
pub struct Buddy {
    pub visible: bool,
    pub outfit: String,
    pub outfits: Vec<String>,
    pub muted: bool,
    pub timer_left_s: f64,
    pub timer_label: String,
    pub timer_paused: bool,
    pub pomodoro: Option<String>, // Some(text) while a pomodoro runs
    pub follow: bool,
    pub windows: bool,
    pub talk: bool,
    pub reminders: bool,
    pub ground: String,
}

/// The buddy's state, or None when it is not running. Loopback, so a dead buddy answers "refused" at once.
pub fn buddy_status() -> Option<Buddy> {
    let j = json::parse(&http(BUDDY_ADDR, "GET", "/status", None, 400)?)?;
    let pom = match j.get("pomodoro") {
        Some(J::Str(s)) if !matches!(s.to_lowercase().as_str(), "off" | "stop" | "stopped" | "none" | "false" | "0" | "" | "{}") => Some(s.clone()),
        Some(J::Obj(o)) if !o.is_empty() => Some(String::new()),
        Some(J::Bool(true)) => Some(String::new()),
        _ => None,
    };
    Some(Buddy {
        visible: j.get("visible").and_then(J::bool).unwrap_or(true),
        outfit: j.gs("outfit").unwrap_or_default(),
        outfits: j.get("outfits").map(|a| a.arr().iter().filter_map(|x| x.str().map(str::to_string)).collect()).unwrap_or_default(),
        muted: j.gb("muted"),
        timer_left_s: j.gf("timer_left_s").unwrap_or(0.0),
        timer_label: j.gs("timer_label").unwrap_or_default(),
        timer_paused: j.gb("timer_paused"),
        pomodoro: pom,
        follow: j.gb("follow"),
        windows: j.gb("windows"),
        talk: j.gb("talk"),
        reminders: j.gb("reminders"),
        ground: j.gs("ground").unwrap_or_default(),
    })
}

/// `value` is a ready JSON fragment (`"\"next\""`, `true`, `25`) or None.
pub fn buddy_cmd(cmd: &str, value: Option<&str>) {
    let body = match value {
        Some(v) => format!("{{\"cmd\": {}, \"value\": {}}}", json::quote(cmd), v),
        None => format!("{{\"cmd\": {}}}", json::quote(cmd)),
    };
    http(BUDDY_ADDR, "POST", "/cmd", Some(&body), 2000);
}

/// Starts the buddy: the Rust one if it is built, otherwise the Python supervisor.
pub fn buddy_start() {
    use std::os::windows::process::CommandExt;
    let root = std::env::current_exe().ok().and_then(|p| {
        // <...>\alexandria_live_wallpaper\rust\target\release\alexandria.exe  ->  <...>
        p.ancestors().find(|a| a.join("baheeg").is_dir() || a.join("OmarBuddy").is_dir()).map(|a| a.to_path_buf())
    });
    let root = root.or_else(|| {
        let mut p = std::env::current_dir().ok()?;
        loop {
            if p.join("baheeg").is_dir() || p.join("OmarBuddy").is_dir() {
                return Some(p);
            }
            if !p.pop() {
                return None;
            }
        }
    });
    let Some(root) = root else { return };
    // the buddy folder was renamed to "baheeg" (OmarBuddy is kept as a link to it); look for the new name first
    let dir = if root.join("baheeg").is_dir() { root.join("baheeg") } else { root.join("OmarBuddy") };
    let mut cmd = std::process::Command::new(dir.join("rust").join("target").join("release").join("baheeg.exe"));
    let _ = cmd
        .current_dir(&dir)
        .creation_flags(0x0800_0000)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

// ------------------------------------------------------------------ tram feed for the buddy

#[derive(Default)]
struct StopCounter {
    id: i64,
    vis: bool,
    phase: String,
}

fn tram_server(sh: Arc<Shared>, l: TcpListener) {
    let mut cnt = StopCounter::default();
    for conn in l.incoming() {
        let Ok(mut s) = conn else { continue };
        let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
        let _ = s.set_write_timeout(Some(Duration::from_millis(500)));
        let mut buf = [0u8; 1024];
        let n = s.read(&mut buf).unwrap_or(0);
        let head = String::from_utf8_lossy(&buf[..n]);
        let path = head.split(' ').nth(1).unwrap_or("").split('?').next().unwrap_or("").to_string();
        let (status, body) = if head.starts_with("GET ") && (path == "/tram" || path == "/") {
            ("200 OK", tram_feed(&sh, &mut cnt))
        } else {
            ("404 Not Found", "{}".to_string())
        };
        let resp = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = s.write_all(resp.as_bytes());
    }
}

/// Compact feed, same fields as the Python runner: x values are screen pixels of the primary monitor.
fn tram_feed(sh: &Shared, cnt: &mut StopCounter) -> String {
    let (t, at): (TramInfo, Instant) = { let g = sh.tram.lock().unwrap(); (g.0.clone(), g.1) };
    let fresh = at.elapsed() < Duration::from_secs(2);
    let paused = sh.paused();
    // stop_id goes up whenever a new tram starts its approach
    if fresh && !paused {
        if t.visible && (!cnt.vis || (cnt.phase == "departing" && t.phase == "approaching")) {
            cnt.id += 1;
        }
        cnt.vis = t.visible;
        cnt.phase = t.phase.clone();
    } else {
        cnt.vis = false;
    }
    if !fresh || paused || !t.visible {
        return format!(
            "{{\"present\": false, \"phase\": \"idle\", \"x\": null, \"door_x\": null, \"stop_x\": null, \"vx\": 0, \"stop_id\": {}}}",
            cnt.id
        );
    }
    let phase = if t.phase == "stopping" { "stopped" } else { t.phase.as_str() };
    let f = |v: f32| json::num(v as f64);
    format!(
        "{{\"present\": true, \"phase\": {}, \"x\": {}, \"door_x\": {}, \"stop_x\": {}, \"vx\": {}, \"stop_id\": {}, \"door_open\": {}, \"direction\": {}, \"line\": {}, \"tram_left\": {}, \"tram_right\": {}, \"floor_y\": {}, \"rect\": null}}",
        json::quote(phase),
        f((t.left_px + t.right_px) / 2.0),
        f(t.door_x_px),
        f(t.stop_x_px),
        f(t.speed_px_s),
        cnt.id,
        if t.door_open { 1 } else { 0 },
        json::quote(if t.direction >= 0 { "right" } else { "left" }),
        json::quote(&t.line),
        f(t.left_px),
        f(t.right_px),
        f(t.floor_y_px)
    )
}

// ------------------------------------------------------------------ live weather

fn weather_loop(sh: Arc<Shared>) {
    loop {
        let ok = match fetch_weather() {
            Some(w) => {
                *sh.live_wx.lock().unwrap() = Some((w, Instant::now()));
                true
            }
            None => false,
        };
        // 15 minutes, or a retry in 1 minute when the network is not up yet (e.g. just after login)
        std::thread::sleep(Duration::from_secs(if ok { 900 } else { 60 }));
        if sh.quit.load(Relaxed) {
            return;
        }
    }
}

fn fetch_weather() -> Option<LiveWx> {
    // the buddy already pulls the same numbers: reuse them when fresh
    if let Some(j) = http(BUDDY_ADDR, "GET", "/weather", None, 400).and_then(|t| json::parse(&t)) {
        if j.gb("ok") && j.gf("age_s").unwrap_or(0.0) < 1800.0 {
            if let (Some(t), Some(c), Some(w)) = (j.gf("temp_c"), j.gf("weather_code"), j.gf("wind_kmh")) {
                return Some(LiveWx { temp_c: t as f32, wmo_code: c as u16, wind_kmh: w as f32 });
            }
        }
    }
    let path = format!("/v1/forecast?latitude={LAT}&longitude={LON}&current=temperature_2m,weather_code,wind_speed_10m&timezone=Africa%2FCairo");
    let j = json::parse(&winhttp_get("api.open-meteo.com", &path)?)?;
    let c = j.get("current")?;
    Some(LiveWx { temp_c: c.gf("temperature_2m")? as f32, wmo_code: c.gf("weather_code")? as u16, wind_kmh: c.gf("wind_speed_10m")? as f32 })
}

fn winhttp_get(host: &str, path: &str) -> Option<String> {
    use crate::autostart::w;
    use windows_sys::Win32::Networking::WinHttp::*;
    use std::ptr::null_mut;
    unsafe {
        let ses = WinHttpOpen(w("Alexandria").as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null_mut(), null_mut(), 0);
        if ses.is_null() {
            return None;
        }
        let mut out: Option<String> = None;
        WinHttpSetTimeouts(ses, 5000, 5000, 8000, 8000);
        let con = WinHttpConnect(ses, w(host).as_ptr(), INTERNET_DEFAULT_HTTPS_PORT as u16, 0);
        if !con.is_null() {
            let req = WinHttpOpenRequest(con, w("GET").as_ptr(), w(path).as_ptr(), null_mut(), null_mut(), null_mut(), WINHTTP_FLAG_SECURE);
            if !req.is_null() {
                if WinHttpSendRequest(req, null_mut(), 0, null_mut(), 0, 0, 0) != 0 && WinHttpReceiveResponse(req, null_mut()) != 0 {
                    let mut data = Vec::new();
                    let mut chunk = [0u8; 4096];
                    loop {
                        let mut got = 0u32;
                        if WinHttpReadData(req, chunk.as_mut_ptr().cast(), chunk.len() as u32, &mut got) == 0 || got == 0 {
                            break;
                        }
                        data.extend_from_slice(&chunk[..got as usize]);
                        if data.len() > 1 << 20 {
                            break;
                        }
                    }
                    out = String::from_utf8(data).ok();
                }
                WinHttpCloseHandle(req);
            }
            WinHttpCloseHandle(con);
        }
        WinHttpCloseHandle(ses);
        out
    }
}

pub fn wmo_name(code: u16) -> &'static str {
    match code {
        0 => "Clear",
        1 => "Mostly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51 | 53 | 55 => "Drizzle",
        56 | 57 => "Freezing drizzle",
        61 => "Light rain",
        63 => "Rain",
        65 => "Heavy rain",
        66 | 67 => "Freezing rain",
        71 => "Light snow",
        73 => "Snow",
        75 => "Heavy snow",
        77 => "Snow grains",
        80 | 81 => "Showers",
        82 => "Heavy showers",
        85 | 86 => "Snow showers",
        95 | 96 | 99 => "Thunderstorm",
        _ => "",
    }
}

/// "14°C · Overcast · Wind 9 km/h" for the menu header, or "Live weather" before the first reading.
pub fn weather_text(sh: &Shared) -> String {
    match &*sh.live_wx.lock().unwrap() {
        Some((w, at)) if at.elapsed() < Duration::from_secs(3 * 3600) => {
            let mut p = vec![format!("{:.0}°C", w.temp_c)];
            let n = wmo_name(w.wmo_code);
            if !n.is_empty() {
                p.push(n.into());
            }
            p.push(format!("Wind {:.0} km/h", w.wind_kmh));
            p.join(" · ")
        }
        _ => "Live weather".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip() {
        let j = json::parse(r#"{"a": [1, 2.5, "x\u00e9\n"], "b": {"c": null, "d": true}}"#).unwrap();
        assert_eq!(j.get("a").unwrap().arr().len(), 3);
        assert_eq!(j.get("a").unwrap().arr()[2].str(), Some("xé\n"));
        assert!(j.get("b").unwrap().gb("d"));
        assert_eq!(json::quote("a\"b\\"), r#""a\"b\\""#);
        assert_eq!(json::num(3.0), "3");
    }

    #[test]
    fn feed_absent_when_no_tram() {
        let sh = Shared::new();
        let mut c = StopCounter::default();
        let f = json::parse(&tram_feed(&sh, &mut c)).unwrap();
        assert_eq!(f.get("present").and_then(J::bool), Some(false));
    }

    #[test]
    fn feed_counts_stops_and_maps_phase() {
        let sh = Shared::new();
        let mut c = StopCounter::default();
        let mut t = TramInfo { visible: true, phase: "approaching".into(), left_px: 100.0, right_px: 300.0, door_x_px: 150.0, stop_x_px: 200.0, floor_y_px: 900.0, door_open: false, direction: 1, line: "1".into(), ..Default::default() };
        *sh.tram.lock().unwrap() = (t.clone(), Instant::now());
        let f = json::parse(&tram_feed(&sh, &mut c)).unwrap();
        assert_eq!(f.gf("stop_id"), Some(1.0));
        assert_eq!(f.gf("x"), Some(200.0));
        t.phase = "stopping".into();
        t.door_open = true;
        *sh.tram.lock().unwrap() = (t.clone(), Instant::now());
        let f = json::parse(&tram_feed(&sh, &mut c)).unwrap();
        assert_eq!(f.gf("stop_id"), Some(1.0));
        assert_eq!(f.gs("phase").as_deref(), Some("stopped"));
        assert_eq!(f.gf("door_open"), Some(1.0));
        t.phase = "departing".into();
        *sh.tram.lock().unwrap() = (t.clone(), Instant::now());
        tram_feed(&sh, &mut c);
        t.phase = "approaching".into();
        *sh.tram.lock().unwrap() = (t, Instant::now());
        let f = json::parse(&tram_feed(&sh, &mut c)).unwrap();
        assert_eq!(f.gf("stop_id"), Some(2.0));
    }

    #[test]
    fn feed_over_http() {
        let sh = Arc::new(Shared::new());
        *sh.tram.lock().unwrap() = (TramInfo { visible: true, phase: "doors_open".into(), left_px: 10.0, right_px: 50.0, door_x_px: 30.0, stop_x_px: 30.0, door_open: true, direction: -1, line: "blue".into(), ..Default::default() }, Instant::now());
        let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = l.local_addr().unwrap().to_string();
        let s2 = sh.clone();
        std::thread::spawn(move || tram_server(s2, l));
        let body = http(&addr, "GET", "/tram", None, 1000).expect("answer");
        let j = json::parse(&body).unwrap();
        assert_eq!(j.gs("phase").as_deref(), Some("doors_open"));
        assert_eq!(j.gs("direction").as_deref(), Some("left"));
        assert_eq!(j.gf("door_x"), Some(30.0));
        assert!(http(&addr, "GET", "/nope", None, 1000).is_none());
    }

    #[test]
    #[ignore] // needs the buddy running
    fn real_buddy() {
        let b = buddy_status().expect("buddy up");
        println!("{b:?}");
        assert!(!b.outfits.is_empty());
    }

    #[test]
    #[ignore] // needs internet
    fn real_weather() {
        let w = fetch_weather().expect("weather");
        println!("{w:?}");
    }
}

#[cfg(test)]
mod tests2 {
    #[test]
    #[ignore]
    fn winhttp_direct() {
        let t = super::winhttp_get("api.open-meteo.com", "/v1/forecast?latitude=31.2001&longitude=29.9187&current=temperature_2m,weather_code,wind_speed_10m").expect("winhttp");
        println!("{t}");
        assert!(t.contains("temperature_2m"));
    }
    #[test]
    fn real_settings() {
        let c = crate::settings::load();
        println!("{c:?}");
        assert_eq!(c.view, "auto");
        assert!(c.pause_maximized);
        assert_eq!(c.rotate_min, 5);
    }
}
