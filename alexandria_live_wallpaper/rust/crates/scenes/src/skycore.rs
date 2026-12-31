//! The core of a frame: sky, stars, sun/moon, clouds, weather, tint, rain, fog, lightning, view changes.
//! Port of the render() part of the original index.html.
use crate::canvas::*;
use crate::harbour::{self, Harbour, TramSched, TS_P};
use crate::kit::*;
use crate::{Inputs, LiveWx, TestClock, TramInfo, View, Weather};
use tiny_skia as sk;

const HOR: f32 = 552.0;
const LAT: f64 = 31.2001;
const LON: f64 = 29.9187;

fn hex3(s: &str) -> [f32; 3] {
    let c = parse_color(s);
    [c.0, c.1, c.2]
}
fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }
fn mix4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t] }
fn rgb_s(a: [f32; 3]) -> String { format!("rgb({},{},{})", a[0] as i32, a[1] as i32, a[2] as i32) }
fn rgba_s(a: [f32; 3], al: f32) -> String { format!("rgba({},{},{},{})", a[0] as i32, a[1] as i32, a[2] as i32, al) }

fn ramp_sky(e: f32) -> [[f32; 3]; 5] {
    let t: [(f32, [&str; 5]); 5] = [
        (-0.45, ["#03040e", "#070a22", "#0e143a", "#172050", "#222c68"]),
        (-0.12, ["#14123e", "#2a2068", "#5a2f86", "#a8457f", "#e8607a"]),
        (0.02, ["#2c2a78", "#6a4a9a", "#c85a86", "#ff8a5a", "#ffc27a"]),
        (0.25, ["#3a68c8", "#6a9ae0", "#a8c4ea", "#ffd9a0", "#ffe6b0"]),
        (0.7, ["#3f8fe0", "#62b0f0", "#9bd2fa", "#c4e6ff", "#d8f0ff"]),
    ];
    let col = |k: usize| -> [[f32; 3]; 5] { let a = t[k].1; [hex3(a[0]), hex3(a[1]), hex3(a[2]), hex3(a[3]), hex3(a[4])] };
    if e <= t[0].0 { return col(0); }
    for i in 0..4 {
        if e <= t[i + 1].0 {
            let f = (e - t[i].0) / (t[i + 1].0 - t[i].0);
            let (a, b) = (col(i), col(i + 1));
            let mut o = a;
            for k in 0..5 { o[k] = mix3(a[k], b[k], f); }
            return o;
        }
    }
    col(4)
}
fn ramp_tint(e: f32) -> [f32; 4] {
    let t: [(f32, [f32; 4]); 5] = [
        (-0.45, [6.0, 10.0, 48.0, 0.62]), (-0.12, [40.0, 30.0, 110.0, 0.38]), (0.02, [255.0, 100.0, 80.0, 0.2]),
        (0.25, [255.0, 170.0, 90.0, 0.12]), (0.7, [255.0, 255.0, 255.0, 0.0]),
    ];
    if e <= t[0].0 { return t[0].1; }
    for i in 0..4 { if e <= t[i + 1].0 { return mix4(t[i].1, t[i + 1].1, (e - t[i].0) / (t[i + 1].0 - t[i].0)); } }
    t[4].1
}
fn ramp_cloud(e: f32) -> [f32; 3] {
    let t: [(f32, [f32; 3]); 5] = [
        (-0.45, [50.0, 56.0, 100.0]), (-0.12, [120.0, 90.0, 150.0]), (0.02, [255.0, 160.0, 150.0]),
        (0.25, [255.0, 228.0, 205.0]), (0.7, [255.0, 255.0, 255.0]),
    ];
    if e <= t[0].0 { return t[0].1; }
    for i in 0..4 { if e <= t[i + 1].0 { return mix3(t[i].1, t[i + 1].1, (e - t[i].0) / (t[i + 1].0 - t[i].0)); } }
    t[4].1
}

#[derive(Clone, Copy, Default)]
struct Wd { code: u16, cover: f32, wind: f32, precip: f32 }
struct Derived { cover: f32, rain: f32, snow: f32, fog: f32, storm: bool, wind: f32 }

fn cover_for_code(c: u16) -> f32 {
    match c {
        0 => 5.0, 1 => 25.0, 2 => 55.0, 3 => 100.0, 45 | 48 => 80.0,
        51..=57 => 85.0, 61..=67 => 90.0, 71..=77 => 90.0, 80..=82 => 90.0, 85 | 86 => 90.0, 95..=99 => 100.0, _ => 40.0,
    }
}
fn weather_data(inp: &Inputs) -> Wd {
    match inp.weather {
        Weather::Clear => Wd { code: 0, cover: 5.0, wind: 10.0, precip: 0.0 },
        Weather::Partly => Wd { code: 2, cover: 55.0, wind: 15.0, precip: 0.0 },
        Weather::Overcast => Wd { code: 3, cover: 100.0, wind: 20.0, precip: 0.0 },
        Weather::Rain => Wd { code: 63, cover: 90.0, wind: 25.0, precip: 2.0 },
        Weather::Storm => Wd { code: 95, cover: 100.0, wind: 40.0, precip: 5.0 },
        Weather::Fog => Wd { code: 45, cover: 80.0, wind: 3.0, precip: 0.0 },
        Weather::Live => match inp.live_wx {
            Some(LiveWx { wmo_code, wind_kmh, .. }) => Wd { code: wmo_code, cover: cover_for_code(wmo_code), wind: wind_kmh, precip: 0.0 },
            None => Wd { code: 0, cover: 10.0, wind: 12.0, precip: 0.0 },
        },
    }
}
fn derive(w: Wd) -> Derived {
    let c = w.code;
    let (mut rain, mut snow, mut fog, mut storm) = (0.0f32, 0.0f32, 0.0f32, false);
    if (51..=57).contains(&c) { rain = 0.3 }
    else if (61..=67).contains(&c) { rain = if c == 61 { 0.5 } else if c == 63 { 0.75 } else { 1.0 } }
    else if (80..=82).contains(&c) { rain = if c == 80 { 0.5 } else if c == 81 { 0.75 } else { 1.0 } }
    else if c >= 95 { rain = 1.0; storm = true }
    else if (71..=77).contains(&c) || c == 85 || c == 86 { snow = 0.7 }
    if c == 45 || c == 48 { fog = 1.0 }
    if w.precip > 0.0 && rain == 0.0 && snow == 0.0 { rain = (0.3 + w.precip / 4.0).min(1.0) }
    Derived { cover: w.cover, rain, snow, fog, storm, wind: w.wind }
}

/// sun elevation (-1..1) from minutes of the day
fn elev(t: f32, sr: f32, ss: f32) -> f32 {
    if t >= sr && t <= ss { return (PI * (t - sr) / (ss - sr)).sin(); }
    let nl = 1440.0 - (ss - sr);
    let u = if t > ss { t - ss } else { t + 1440.0 - ss };
    -(PI * u / nl).sin()
}
fn body_pos(t: f32, sr: f32, ss: f32) -> Body {
    if t >= sr && t <= ss {
        let f = (t - sr) / (ss - sr);
        return Body { sun: true, x: 130.0 + f * (W - 260.0), y: HOR + 40.0 - 470.0 * (PI * f).sin() };
    }
    let nl = 1440.0 - (ss - sr);
    let u = (if t > ss { t - ss } else { t + 1440.0 - ss }) / nl;
    Body { sun: false, x: 130.0 + u * (W - 260.0), y: HOR + 40.0 - 500.0 * (PI * u).sin() }
}
/// NOAA approximation of sunrise and sunset in local minutes of the day.
fn sun_times(unix: f64, tz_min: f32) -> (f32, f32) {
    let doy = day_of_year(unix);
    let g = 2.0 * std::f64::consts::PI / 365.0 * doy;
    let eq = 229.18 * (0.000075 + 0.001868 * g.cos() - 0.032077 * g.sin() - 0.014615 * (2.0 * g).cos() - 0.040849 * (2.0 * g).sin());
    let decl = 0.006918 - 0.399912 * g.cos() + 0.070257 * g.sin() - 0.006758 * (2.0 * g).cos() + 0.000907 * (2.0 * g).sin()
        - 0.002697 * (3.0 * g).cos() + 0.00148 * (3.0 * g).sin();
    let lat = LAT.to_radians();
    let ha = ((90.833f64.to_radians().cos() / (lat.cos() * decl.cos())) - lat.tan() * decl.tan()).clamp(-1.0, 1.0).acos().to_degrees();
    let sr = 720.0 - 4.0 * (LON + ha) - eq + tz_min as f64;
    let ss = 720.0 - 4.0 * (LON - ha) - eq + tz_min as f64;
    (sr.rem_euclid(1440.0) as f32, ss.rem_euclid(1440.0) as f32)
}
/// 0-based day of the (UTC) year
fn day_of_year(unix: f64) -> f64 {
    let mut d = (unix / 86400.0).floor() as i64;
    let mut y = 1970;
    loop {
        let len = if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 366 } else { 365 };
        if d >= len { d -= len; y += 1; } else if d < 0 { y -= 1; d += if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 366 } else { 365 }; } else { break; }
    }
    d as f64
}

struct Cloud { x: f32, y: f32, w: f32, sp: f32 }
struct Star { x: f32, y: f32, ph: f32, s: f32, warm: bool }
struct Gull { x: f32, y: f32, sp: f32, ph: f32 }
struct Drop { x: f32, y: f32, vy: f32, ly: f32, r: f32 }
struct Splash { x: f32, y: f32, a: f32 }

pub struct Core {
    w: u32, h: u32, max_q: f32,
    iw: u32, ih: u32, q: f32,
    ctx: Ctx,
    out: Canvas,
    skyc: Canvas,
    sky_key: Option<[i32; 8]>,
    sc: Canvas,
    scene: Box<dyn Scene>,
    cur: View,
    last_t: Option<f64>,
    t0: f64,
    st: Wx,
    st_init: bool,
    cloud_spr: Vec<Option<(String, sk::Pixmap)>>, splash_spr: Vec<Option<sk::Pixmap>>,
    clouds: Vec<Cloud>, stars: Vec<Star>, gulls: Vec<Gull>, drops: Vec<Drop>, splashes: Vec<Splash>,
    flash: f32, bolt: Vec<(f32, f32)>, next_bolt: f64,
    vsince: f64, vfade: f32, vtgt: Option<View>, vdir: f32,
    tc: TestClock,
    tram: TramInfo,
    rng: u64,
    scale_s: f32,
    last_hud: String,
}

fn make_scene(v: View) -> Box<dyn Scene> {
    match v {
        View::Biblio => Box::new(crate::biblio::Biblio::new()),
        View::Aerial => Box::new(crate::aerial::Aerial::new()),
        View::Qaitbay => Box::new(crate::qaitbay::Qaitbay::new()),
        View::Stanley => Box::new(crate::stanley::Stanley::new()),
        View::Montaza => Box::new(crate::montaza::Montaza::new()),
        View::Raml => Box::new(crate::raml::Raml::new()),
        _ => Box::new(Harbour::new()),
    }
}
const ORDER: [View; 7] = [View::Harbour, View::Biblio, View::Aerial, View::Qaitbay, View::Stanley, View::Montaza, View::Raml];

impl Core {
    pub fn new(w: u32, h: u32) -> Core {
        let (iw, ih, q, base) = Self::geometry(w, h, 1.0);
        let ctx = Ctx { w: iw, h: ih, base };
        let mut r = Rnd::new(11);
        let clouds = (0..14).map(|_| { let x = r.f() * W; let y = 36.0 + r.f() * 330.0; let w = 170.0 + r.f() * 280.0; let sp = 0.5 + r.f() * 1.2; Cloud { x, y, w, sp } }).collect();
        let mut r = Rnd::new(7);
        let stars = (0..300).map(|_| {
            let x = r.f() * W; let y = r.f() * (HOR - 30.0); let ph = r.f() * 6.28;
            let s = 0.7 + r.f() * r.f() * 2.2; let warm = r.f() < 0.15;
            Star { x, y, ph, s, warm }
        }).collect();
        let mut r = Rnd::new(5);
        let drops = (0..700).map(|_| {
            let x = r.f() * (W + 300.0) - 150.0; let y = r.f() * H; let vy = 34.0 + r.f() * 20.0; let ly = 600.0 + r.f() * 470.0; let rr = r.f();
            Drop { x, y, vy, ly, r: rr }
        }).collect();
        let gulls = vec![Gull { x: 180.0, y: 170.0, sp: 60.0, ph: 0.0 }, Gull { x: 900.0, y: 260.0, sp: 50.0, ph: 1.0 }, Gull { x: 1560.0, y: 130.0, sp: 40.0, ph: 2.0 }];
        let mut core = Core {
            w, h, max_q: 1.0, iw, ih, q, ctx,
            out: Canvas::new(iw, ih, base), skyc: Canvas::new(iw, ih, base), sky_key: None, sc: Canvas::new(iw, ih, base),
            scene: Box::new(Harbour::new()), cur: View::Harbour,
            last_t: None, t0: 0.0, st: Wx { wd: 12.0, cv: 10.0, ..Default::default() }, st_init: false,
            cloud_spr: (0..14).map(|_| None).collect(), splash_spr: (0..10).map(|_| None).collect(),
            clouds, stars, gulls, drops, splashes: vec![], flash: 0.0, bolt: vec![], next_bolt: 0.0,
            vsince: 0.0, vfade: 0.0, vtgt: None, vdir: 0.0,
            tc: TestClock::default(), tram: TramInfo::default(), rng: 0x9E3779B97F4A7C15, scale_s: 1.0, last_hud: String::new(),
        };
        core.scene.build(&core.ctx);
        core
    }
    fn geometry(w: u32, h: u32, max_q: f32) -> (u32, u32, f32, sk::Transform) {
        let s = (w as f32 / W).max(h as f32 / H);
        let q = s.min(max_q).max(0.3);
        let (iw, ih) = if (q - s).abs() < 1e-4 { (w, h) } else { (((w as f32 * q / s).round() as u32).max(2), ((h as f32 * q / s).round() as u32).max(2)) };
        let (dw, dh) = (W * q, H * q);
        let base = sk::Transform::from_row(q, 0.0, 0.0, q, (iw as f32 - dw) / 2.0, ih as f32 - dh);
        (iw, ih, q, base)
    }
    pub fn size(&self) -> (u32, u32) { (self.w, self.h) }
    pub fn resize(&mut self, w: u32, h: u32) { self.w = w; self.h = h; self.rebuild(); }
    pub fn set_max_scale(&mut self, q: f32) { self.max_q = q.clamp(0.3, 2.0); self.rebuild(); }
    pub fn set_test_clock(&mut self, c: TestClock) { self.tc = c; }
    fn rebuild(&mut self) {
        let (iw, ih, q, base) = Self::geometry(self.w, self.h, self.max_q);
        self.iw = iw; self.ih = ih; self.q = q;
        crate::canvas::set_loose(q < 0.999);
        self.ctx = Ctx { w: iw, h: ih, base };
        self.out = Canvas::new(iw, ih, base);
        self.skyc = Canvas::new(iw, ih, base);
        self.sky_key = None;
        for c in self.cloud_spr.iter_mut() { *c = None; }
        for c in self.splash_spr.iter_mut() { *c = None; }
        self.sc = Canvas::new(iw, ih, base);
        self.scene = make_scene(self.cur);
        self.scene.build(&self.ctx);
    }
    fn switch_to(&mut self, v: View) {
        self.cur = v;
        self.scene = make_scene(v);
        self.scene.build(&self.ctx);
    }

    pub fn tram(&self) -> TramInfo { self.tram.clone() }

    pub fn frame_bytes(&self) -> (&[u8], u32, u32) { (self.out.pm.data(), self.iw, self.ih) }
    pub fn render(&mut self, t_in: f64, inp: &Inputs, buf: Option<&mut [u32]>) -> bool {
        crate::canvas::set_loose(self.q < 0.999);
        // ---------- time
        if self.last_t.is_none() { self.t0 = t_in; }
        let first = self.last_t.is_none();
        let dt = match self.last_t { Some(l) => ((t_in - l) as f32).clamp(0.001, 0.1), None => 1.0 / 60.0 };
        self.last_t = Some(t_in);
        let k = dt * 30.0;
        let tw = (t_in.rem_euclid(62831.85)) as f32; // animation phase kept small for f32 precision
        let now_unix = self.tc.unix_secs.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0));
        let freeze = self.tc.freeze;
        let local = inp.local_secs_of_day.rem_euclid(86400.0);
        let utc_s = now_unix.rem_euclid(86400.0) as f32;
        let mut off = (local - utc_s) / 900.0;
        off = off.round() * 15.0; // minutes
        if off > 840.0 { off -= 1440.0 }
        if off < -720.0 { off += 1440.0 }
        let (sr, ss) = self.tc.sunrise_sunset_min.unwrap_or_else(|| sun_times(now_unix, off));
        let mins = local / 60.0;

        // ---------- view changes
        let want = inp.view;
        if first {
            let v = if want != View::Auto { want } else { View::Harbour };
            if v != self.cur { self.cur = v; self.scene = make_scene(v); self.scene.build(&self.ctx); }
            self.vsince = t_in;
        }
        if self.vtgt.is_none() {
            let mut tgt = None;
            if want != View::Auto {
                if self.cur != want { tgt = Some(want) } else { self.vsince = t_in }
            } else if inp.rotate_s > 0 && t_in - self.vsince > inp.rotate_s as f64 {
                let i = ORDER.iter().position(|v| *v == self.cur).unwrap_or(0);
                tgt = Some(ORDER[(i + 1) % ORDER.len()]);
            }
            if let Some(v) = tgt { self.vtgt = Some(v); self.vdir = 1.0; }
        }
        if let Some(v) = self.vtgt {
            self.vfade += dt / 0.6 * self.vdir;
            if self.vdir > 0.0 && self.vfade >= 1.0 {
                self.vfade = 1.0;
                self.switch_to(v);
                self.vsince = t_in;
                self.vdir = -1.0;
            } else if self.vdir < 0.0 && self.vfade <= 0.0 {
                self.vfade = 0.0; self.vtgt = None; self.vdir = 0.0;
            }
        }

        // ---------- weather state (smoothed)
        let wd = weather_data(inp);
        let d = derive(wd);
        if !self.st_init || freeze {
            self.st = Wx { rn: d.rain, sn: d.snow, fg: d.fog, wd: d.wind, storm: d.storm, cv: d.cover };
            self.st_init = true;
        } else {
            let kk = 1.0 - (1.0f32 - 0.03).powf(dt * 60.0);
            self.st.cv += (d.cover - self.st.cv) * kk;
            self.st.rn += (d.rain - self.st.rn) * kk;
            self.st.sn += (d.snow - self.st.sn) * kk;
            self.st.fg += (d.fog - self.st.fg) * kk;
            self.st.wd += (d.wind - self.st.wd) * kk;
            self.st.storm = d.storm;
        }
        let st = self.st;
        let e = elev(mins, sr, ss);
        let n = clamp01((-e + 0.06) / 0.24);
        let p = st.cv / 100.0;
        let body = body_pos(mins, sr, ss);
        let env = Env { body, t: tw, dt, n, p, e, st };
        self.scene.set_clock(now_unix, freeze);

        let prof = std::env::var_os("ALX_PROF").is_some();
        let mut tp = std::time::Instant::now();
        let mut lap = |name: &str| { if prof { let n = std::time::Instant::now(); eprintln!("  {:>10} {:6.2} ms", name, (n - tp).as_secs_f64() * 1000.0); tp = n; } };
        // ---------- sky
        let key = [(e * 400.0).round() as i32, (p * 60.0).round() as i32, (st.rn * 30.0).round() as i32, body.sun as i32,
            (body.x / 2.0).round() as i32, (body.y / 2.0).round() as i32, (now_unix / 3600.0) as i32, self.iw as i32];
        if self.sky_key != Some(key) {
            self.sky_key = Some(key);
        let sky = &mut self.skyc;
        sky.reset();
        sky.clear();
        let sk_cols = ramp_sky(e);
        let mut cols = [[0f32; 3]; 5];
        let gk = clamp01(p * 0.85 + st.rn * 0.1);
        for i in 0..5 {
            let s = sk_cols[i];
            let l = 0.3 * s[0] + 0.59 * s[1] + 0.11 * s[2];
            let g = [l * 0.92 + 10.0, l * 0.97 + 14.0, l * 1.05 + 20.0];
            cols[i] = mix3(s, g, gk);
        }
        let stops = [(0.0, rgb_s(cols[0])), (0.28, rgb_s(cols[1])), (0.56, rgb_s(cols[2])), (0.8, rgb_s(cols[3])), (1.0, rgb_s(cols[4]))];
        sky.fs(lg_s(0.0, 0.0, 0.0, HOR + 20.0, &stops));
        sky.fr(0.0, 0.0, W, H);
        let vis = 1.0 - p * 0.9;
        if vis > 0.05 {
            if body.sun {
                let low = clamp01(1.0 - e * 3.0);
                let sc = mix3([255.0, 248.0, 205.0], [255.0, 150.0, 70.0], low);
                sky.alpha(vis);
                sky.fs(rg_s(body.x, body.y, 10.0, 520.0, &[(0.0, rgba_s(sc, 0.6)), (0.35, rgba_s(sc, 0.18)), (1.0, rgba_s(sc, 0.0))]));
                sky.fr(body.x - 525.0, body.y - 525.0, 1050.0, 1050.0);
                sky.fs(rg_s(body.x, body.y, 0.0, 56.0, &[(0.0, "#ffffff".to_string()), (0.7, rgb_s(mix3(sc, [255.0, 255.0, 255.0], 0.4))), (1.0, rgb_s(sc))]));
                sky.begin(); sky.circle(body.x, body.y, 52.0); sky.fill();
                sky.alpha(1.0);
            } else {
                let jd = now_unix / 86400.0 + 2440587.5 - 2451550.26;
                let age = ((jd % 29.53059) + 29.53059) % 29.53059;
                let age = age as f32;
                let ph = TAU * age / 29.53059;
                sky.alpha(vis);
                sky.fs(rg(body.x, body.y, 10.0, 300.0, &[(0.0, "rgba(190,205,255,.35)"), (1.0, "rgba(190,205,255,0)")]));
                sky.fr(body.x - 305.0, body.y - 305.0, 610.0, 610.0);
                let (cx, cy, rad) = (body.x, body.y, 40.0);
                sky.fs("rgba(30,40,90,.8)");
                sky.begin(); sky.circle(cx, cy, rad); sky.fill();
                sky.save();
                if age > 14.77 { sky.translate(cx * 2.0, 0.0); sky.scale(-1.0, 1.0); }
                sky.begin();
                sky.arc(cx, cy, rad, -PI / 2.0, PI / 2.0);
                let cp = ph.cos();
                sky.ell_ccw(cx, cy, (rad * cp.abs()).max(0.01), rad, 0.0, PI / 2.0, -PI / 2.0, cp > 0.0);
                sky.close();
                sky.fs(rg(cx - 10.0, cy - 10.0, 4.0, rad + 6.0, &[(0.0, "#fffde8"), (1.0, "#e2dcb8")]));
                sky.fill();
                sky.clip();
                sky.fs("rgba(120,115,95,.28)");
                for (dx, dy, r) in [(-12.0, -8.0, 9.0), (10.0, 6.0, 12.0), (-4.0, 18.0, 6.0), (14.0, -16.0, 5.0)] {
                    sky.begin(); sky.circle(cx + dx, cy + dy, r); sky.fill();
                }
                sky.restore();
                sky.alpha(1.0);
            }
        }
        }
        self.out.copy_from(&self.skyc);
        let sky = &mut self.out;
        sky.reset();
        let sa = clamp01((-e - 0.06) / 0.3) * (1.0 - p * 0.95);
        if sa > 0.02 {
            for s in &self.stars {
                if !body.sun && (s.x - body.x).powi(2) + (s.y - body.y).powi(2) < 2500.0 { continue; }
                let a = sa * (0.5 + 0.5 * (tw * 1.7 + s.ph).sin()) * (1.0 - s.y / HOR * 0.55);
                sky.alpha(a);
                sky.fs(if s.warm { "#ffe9a8" } else { "#ffffff" });
                sky.begin(); sky.circle(s.x, s.y, s.s); sky.fill();
                if s.s > 2.0 { sky.alpha(a * 0.35); sky.begin(); sky.circle(s.x, s.y, s.s * 3.0); sky.fill(); }
            }
            sky.alpha(1.0);
        }
        self.scene.sky_extra(sky, &env);
        // clouds
        let n_c = (p * 14.0).round() as usize;
        let cl = ramp_cloud(e);
        let dark = [110.0, 118.0, 132.0].map(|v| v * clamp01(0.25 + e + 0.6));
        let grey = mix3(cl, dark, clamp01(p * 0.6 + st.rn * 0.3 + if st.storm { 0.2 } else { 0.0 }));
        let cl_l = rgb_s(grey);
        let cl_s = rgb_s([grey[0] * 0.78, grey[1] * 0.78, grey[2] * 0.78 + 10.0]);
        for (i, c) in self.clouds.iter_mut().enumerate() {
            if !freeze { c.x += c.sp * (0.4 + st.wd / 18.0) * 0.42 * k; }
            if c.x > W + 40.0 { c.x = -c.w - 40.0; }
            if i < n_c {
                let key = format!("{cl_l}{cl_s}");
                let base = sky.base();
                let ok = matches!(&self.cloud_spr[i], Some((k, _)) if *k == key);
                if !ok {
                    let pad = 4.0f32;
                    let (cw, ch) = ((c.w * base.sx).ceil() + 2.0 * pad, (c.w * 0.75 * base.sy).ceil() + 2.0 * pad);
                    let mut cv = Canvas::new(cw as u32, ch as u32, sk::Transform::from_row(base.sx, 0.0, 0.0, base.sy, pad, pad + c.w * 0.13 * base.sy));
                    draw_cloud(&mut cv, 0.0, 0.0, c.w, &cl_l, &cl_s);
                    self.cloud_spr[i] = Some((key, cv.pm));
                }
                if let Some((_, pm)) = &self.cloud_spr[i] {
                    sky.blit_px(pm, (c.x * base.sx + base.tx).round() as i32 - 4, (c.y * base.sy + base.ty - c.w * 0.13 * base.sy).round() as i32 - 4);
                }
            }
        }
        if p > 0.6 {
            sky.fs(lg_s(0.0, 0.0, 0.0, HOR, &[(0.0, rgba_s(grey, 0.55 * (p - 0.6) / 0.4)), (1.0, rgba_s(grey, 0.0))]));
            sky.fr(0.0, 0.0, W, HOR);
        }
        if e > -0.1 && st.rn < 0.4 && st.fg < 0.5 {
            for g in self.gulls.iter_mut() {
                if !freeze { g.x += g.sp * 0.07 * k; }
                if g.x > W + 30.0 { g.x = -30.0; }
                harbour::gull(sky, g.x, g.y + (tw * 0.9 + g.ph).sin() * 14.0, (tw * 6.0 + g.ph * 2.0).sin());
            }
        }

        lap("sky");
        // ---------- scene
        let sc = &mut self.sc;
        sc.reset();
        sc.clear();
        self.scene.draw(sc, &env);
        self.tram = Self::tram_info(self.scene.tram_sched(), self.q, self.iw, self.ih, self.w, self.h);
        lap("scene");
        // tint
        let tn = ramp_tint(e);
        let oc = [100.0, 110.0, 125.0, 0.42 * p + 0.1 * st.rn + if st.storm { 0.1 } else { 0.0 }];
        sc.comp(Comp::Atop);
        for c in [tn, oc] {
            if c[3] > 0.01 {
                sc.fs(rgba(c[0], c[1], c[2], c[3]));
                sc.fr(0.0, 0.0, W, H);
            }
        }
        if st.rn > 0.1 {
            sc.fs(rgba(30.0, 40.0, 70.0, st.rn * 0.3));
            sc.fr(0.0, GROUND, W, H - GROUND);
            sc.fs(lg_s(0.0, GROUND, 0.0, H, &[(0.0, format!("rgba(200,220,255,{})", 0.16 * st.rn)), (1.0, "rgba(200,220,255,0)".to_string())]));
            sc.fr(0.0, GROUND, W, H - GROUND);
        }
        sc.comp(Comp::Over);
        lap("tint");
        self.scene.post_tint(sc, &env);
        lap("lights");

        // ---------- compose
        let out = &mut self.out;
        out.reset();
        out.blit_canvas(sc);
        out.fs(lg(0.0, HOR - 60.0, 0.0, HOR + 50.0, &[(0.0, "rgba(235,242,250,0)"), (0.55, "rgba(235,242,250,.14)"), (1.0, "rgba(235,242,250,0)")]));
        out.fr(0.0, HOR - 60.0, W, 110.0);
        if st.fg > 0.02 {
            let a = st.fg * if e < 0.0 { 0.55 } else { 0.8 };
            let c = if e < 0.0 { [120.0, 130.0, 150.0] } else { [225.0, 230.0, 236.0] };
            out.fs(lg_s(0.0, 0.0, 0.0, H, &[(0.0, rgba_s(c, a * 0.7)), (0.5, rgba_s(c, a)), (1.0, rgba_s(c, a * 0.8))]));
            out.fr(0.0, 0.0, W, H);
        }
        // rain / snow
        let nd = (st.rn.max(st.sn) * self.drops.len() as f32).round() as usize;
        if st.sn > st.rn {
            out.fs("rgba(255,255,255,.85)");
            for i in 0..nd {
                let d = &mut self.drops[i];
                d.y += (3.0 + d.r * 3.6) * k;
                d.x += (tw * 2.0 + i as f32).sin() * 1.2 * k;
                if d.y > d.ly + 200.0 { d.y = -8.0; }
                out.begin(); out.circle(d.x, d.y, 2.0 + d.r * 2.2); out.fill();
            }
        } else if nd > 0 {
            out.cap(Cap::Round);
            out.lw(1.8);
            let sl = -0.22 - st.wd / 110.0;
            let mv = if freeze { 0.0 } else { k };
            let mut bins: [Vec<usize>; 3] = [vec![], vec![], vec![]];
            for i in 0..nd {
                let (hit, jx) = {
                    let d = &mut self.drops[i];
                    d.y += d.vy * mv;
                    d.x += d.vy * sl * mv;
                    (d.y >= d.ly, d.r)
                };
                if hit {
                    let (x, y) = (self.drops[i].x, self.drops[i].ly);
                    if self.splashes.len() < 260 { self.splashes.push(Splash { x, y, a: 0.0 }); }
                    let r1 = xrand(&mut self.rng);
                    let r2 = xrand(&mut self.rng);
                    let d = &mut self.drops[i];
                    d.y = -30.0 - jx * 160.0;
                    d.x = jx * (W + 300.0) - 150.0 + (r1 * 120.0 - 60.0);
                    d.ly = 600.0 + r2 * 470.0;
                } else {
                    let r = self.drops[i].r;
                    bins[if r < 0.34 { 0 } else if r < 0.67 { 1 } else { 2 }].push(i);
                }
            }
            for b in 0..3 {
                out.ss(rgba(210.0, 228.0, 255.0, 0.28 + 0.3 * (b as f32 * 0.33 + 0.17)));
                let mut segs = Vec::with_capacity(bins[b].len());
                for &i in &bins[b] {
                    let d = &self.drops[i];
                    segs.push((d.x, d.y, d.x - d.vy * sl * 0.9, d.y - d.vy * 0.9));
                }
                out.stroke_steep(&segs);
            }
            out.lw(1.6);
            let mut i = self.splashes.len();
            while i > 0 {
                i -= 1;
                self.splashes[i].a += mv;
                let s = &self.splashes[i];
                if s.a > 9.0 { self.splashes.swap_remove(i); continue; }
                let b = (s.a.round() as usize).min(9);
                let (sx_, sy_, sa_) = (s.x, s.y, s.a);
                let _ = sa_;
                let base = out.base();
                if self.splash_spr[b].is_none() {
                    let (rx, ry) = (4.0 + b as f32 * 2.4, 1.6 + b as f32 * 0.7);
                    let (w, h) = ((rx * 2.0 * base.sx).ceil() + 8.0, (ry * 2.0 * base.sy).ceil() + 8.0);
                    let mut cv = Canvas::new(w as u32, h as u32, sk::Transform::from_row(base.sx, 0.0, 0.0, base.sy, w / 2.0, h / 2.0));
                    cv.ss(rgba(225.0, 238.0, 255.0, 0.55 * (1.0 - b as f32 / 9.0))); cv.lw(1.6);
                    cv.begin(); cv.ell(0.0, 0.0, rx, ry, 0.0, 0.0, TAU); cv.stroke();
                    self.splash_spr[b] = Some(cv.pm);
                }
                if let Some(pm) = &self.splash_spr[b] {
                    out.blit_px(pm, (sx_ * base.sx + base.tx - pm.width() as f32 / 2.0).round() as i32, (sy_ * base.sy + base.ty - pm.height() as f32 / 2.0).round() as i32);
                }
            }
        }
        if st.storm {
            let now = t_in;
            if now > self.next_bolt {
                self.flash = 5.0;
                self.bolt.clear();
                let mut bx = 240.0 + xrand(&mut self.rng) * 1440.0;
                let mut by = 0.0;
                while by < 540.0 {
                    self.bolt.push((bx, by));
                    bx += xrand(&mut self.rng) * 60.0 - 30.0;
                    by += 26.0 + xrand(&mut self.rng) * 30.0;
                }
                self.next_bolt = now + 3.0 + (xrand(&mut self.rng) * 7.0) as f64;
            }
        }
        if self.flash > 0.0 {
            out.fs(rgba(255.0, 255.0, 255.0, self.flash / 5.0 * 0.42));
            out.fr(0.0, 0.0, W, H);
            if self.flash >= 3.0 && !self.bolt.is_empty() {
                out.save();
                out.round_join(true);
                for (w, col) in [(14.0, "rgba(188,212,255,.18)"), (8.0, "rgba(188,212,255,.35)"), (5.0, "#ffffff")] {
                    out.ss(col); out.lw(w);
                    out.begin();
                    for (i, b) in self.bolt.iter().enumerate() { if i > 0 { out.lt(b.0, b.1) } else { out.mt(b.0, b.1) } }
                    out.stroke();
                }
                out.restore();
            }
            self.flash -= k;
        }
        if self.vfade > 0.0 {
            out.fs(rgba(0.0, 0.0, 0.0, self.vfade.min(1.0)));
            out.fr(0.0, 0.0, W, H);
        }
        if inp.hud {
            let names = |c: u16| match c { 0 => "Clear", 1 => "Mostly clear", 2 => "Partly cloudy", 3 => "Overcast", 45 | 48 => "Fog", 51 | 53 | 55 => "Drizzle",
                61 | 63 => "Rain", 65 => "Heavy rain", 80 | 81 => "Showers", 82 => "Heavy showers", 95 | 96 | 99 => "Thunderstorm", _ => "Weather" };
            let hh = (mins / 60.0).floor() as i32;
            let mm = (mins % 60.0).floor() as i32;
            let temp = if let (Weather::Live, Some(l)) = (inp.weather, inp.live_wx) { format!("{}°C  ", l.temp_c.round() as i32) } else { String::new() };
            let l1 = format!("Alexandria  {}{}  wind {} km/h", temp, names(wd.code), wd.wind.round() as i32);
            let l2 = format!("{:02}:{:02}  {}", hh, mm, if inp.weather == Weather::Live { "live" } else { "test" });
            out.fs("rgba(0,0,0,.55)");
            out.fr(W - 560.0, 8.0, 548.0, 52.0);
            out.fs("#ffffff");
            out.font(16.0);
            out.fill_text(&l1, W - 548.0, 28.0);
            out.fill_text(&l2, W - 548.0, 48.0);
        }
        self.last_hud.clear();
        self.scale_s = 1.0;
        let _ = (TS_P, first);

        lap("compose");
        // ---------- to the caller's buffer
        if let Some(b) = buf { self.present(b); }
        lap("present");
        if prof { PROF.with(|p| { let mut p = p.borrow_mut(); for i in 0..8 { if p[i].1 > 0 { eprintln!("    op {:>18}: {:7.2} ms  x{}", P_NAMES[i], p[i].0 as f64 / 1e6, p[i].1); } p[i] = (0, 0); } }); }
        true
    }

    fn tram_info(s: Option<TramSched>, q: f32, iw: u32, ih: u32, w: u32, h: u32) -> TramInfo {
        let Some(s) = s else { return TramInfo::default() };
        // design -> screen pixels of the monitor
        let sx = w as f32 / iw as f32;
        let sy = h as f32 / ih as f32;
        let (dw, dh) = (W * q, H * q);
        let ox = (iw as f32 - dw) / 2.0;
        let oy = ih as f32 - dh;
        let sp = |x: f32, y: f32| ((ox + x * q) * sx, (oy + y * q) * sy);
        let scale = q * sx;
        let nk = s.next_kind;
        let mut o = TramInfo { visible: false, phase: "idle".into(), next_tram_in_s: s.next_in, next_line: if nk == 1 { "yellow".into() } else { "blue".into() }, cycle_s: harbour::TS_P, ..Default::default() };
        let stop = sp(900.0, 880.0);
        o.stop_x_px = stop.0;
        o.floor_y_px = stop.1;
        if let Some(tr) = s.now {
            o.visible = true;
            o.phase = ["approaching", "stopping", "doors_open", "doors_closing", "departing"][tr.phase as usize].into();
            o.line = if tr.kind == 1 { "yellow".into() } else { "blue".into() };
            o.direction = if tr.dir > 0.0 { 1 } else { -1 };
            o.door_open = tr.door > 0.5;
            let dx = tr.x + harbour::tr_door_off(tr.kind, tr.dir);
            o.door_x_px = sp(dx, 880.0).0;
            o.left_px = sp(tr.x, 880.0).0;
            o.right_px = sp(tr.x + tr.l, 880.0).0;
            o.speed_px_s = tr.spd * scale;
        }
        o
    }

    /// convert the internal canvas to 0x00RRGGBB, stretching when the internal size is smaller than the screen
    fn present(&mut self, buf: &mut [u32]) {
        let (iw, ih, w, h) = (self.iw as usize, self.ih as usize, self.w as usize, self.h as usize);
        let src = self.out.pm.data();
        if buf.len() < w * h { return; }
        if iw == w && ih == h {
            for (d, s) in buf.iter_mut().zip(src.chunks_exact(4)) {
                *d = ((s[0] as u32) << 16) | ((s[1] as u32) << 8) | s[2] as u32;
            }
            return;
        }
        // bilinear stretch, 16.16 fixed point, per-column table, two channels per u32 lane
        let fx = ((iw as u64) << 16) / w as u64;
        let fy = ((ih as u64) << 16) / h as u64;
        let xt: Vec<(u32, u32, u32)> = (0..w).map(|x| {
            let sx = (x as u64 * fx + (fx >> 1)).saturating_sub(1 << 15);
            let x0 = ((sx >> 16) as usize).min(iw - 1);
            let x1 = (x0 + 1).min(iw - 1);
            (x0 as u32, x1 as u32, ((sx & 0xFFFF) >> 8) as u32)
        }).collect();
        let px = |row: &[u8], x: u32| -> u32 { let o = x as usize * 4; u32::from_le_bytes([row[o], row[o + 1], row[o + 2], 0]) };
        for y in 0..h {
            let sy = (y as u64 * fy + (fy >> 1)).saturating_sub(1 << 15);
            let y0 = ((sy >> 16) as usize).min(ih - 1);
            let y1 = (y0 + 1).min(ih - 1);
            let wy = ((sy & 0xFFFF) >> 8) as u32;
            let r0 = &src[y0 * iw * 4..(y0 + 1) * iw * 4];
            let r1 = &src[y1 * iw * 4..(y1 + 1) * iw * 4];
            let dst = &mut buf[y * w..(y + 1) * w];
            for (d, &(x0, x1, wx)) in dst.iter_mut().zip(xt.iter()) {
                // lanes: R,B in 0x00FF00FF (bytes are r,g,b so r=bits0..7 b=bits16..23), G in 0x0000FF00
                let lerp = |a: u32, b: u32, wt: u32| -> u32 {
                    let rb = (((a & 0x00FF00FF) * (256 - wt) + (b & 0x00FF00FF) * wt) >> 8) & 0x00FF00FF;
                    let g = ((((a >> 8) & 0xFF) * (256 - wt) + ((b >> 8) & 0xFF) * wt) >> 8) & 0xFF;
                    rb | (g << 8)
                };
                let top = lerp(px(r0, x0), px(r0, x1), wx);
                let bot = lerp(px(r1, x0), px(r1, x1), wx);
                let v = lerp(top, bot, wy);
                // v is r | g<<8 | b<<16 -> 0x00RRGGBB
                *d = ((v & 0xFF) << 16) | (v & 0xFF00) | ((v >> 16) & 0xFF);
            }
        }
    }
}

fn xrand(r: &mut u64) -> f32 {
    *r ^= *r << 13; *r ^= *r >> 7; *r ^= *r << 17;
    ((*r >> 40) as f32) / 16777216.0
}
fn cloud_shape(c: &mut Canvas, x: f32, y: f32, w: f32) {
    let h = w * 0.4;
    let b = [(0.18, 0.66, 0.2), (0.4, 0.4, 0.27), (0.64, 0.5, 0.24), (0.84, 0.7, 0.16), (0.5, 0.72, 0.25)];
    c.begin();
    for q in b {
        c.mt(x + q.0 * w + q.2 * w, y + q.1 * h);
        c.arc(x + q.0 * w, y + q.1 * h, q.2 * w, 0.0, TAU);
    }
}
fn draw_cloud(c: &mut Canvas, x: f32, y: f32, w: f32, l: &str, s: &str) {
    c.save();
    let h = w * 0.4;
    c.fs(s);
    c.save();
    c.translate(0.0, h * 0.1);
    cloud_shape(c, x, y, w);
    c.fill();
    c.restore();
    c.fs(lg(0.0, y, 0.0, y + h * 0.95, &[(0.0, l), (1.0, s)]));
    cloud_shape(c, x, y, w);
    c.fill();
    c.restore();
}
