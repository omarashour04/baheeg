//! baheeg (Rust): the desktop buddy, light version. Uses the same sprite art as the Python buddy.
#![windows_subsystem = "windows"]

mod ctrl;
mod music;
mod tram;
mod weather;

use std::sync::OnceLock;

static DATA: OnceLock<serde_json::Value> = OnceLock::new();
fn data() -> &'static serde_json::Value {
    DATA.get_or_init(|| serde_json::from_str(include_str!("data.json")).unwrap_or_default())
}
mod phrases;
mod sounds;

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{SetProcessDpiAwareness, PROCESS_PER_MONITOR_DPI_AWARE};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::*;

const FRAME_MS: u32 = 33; // ~30 fps
const BUBBLE_H: i32 = 150; // room above the sprite for the speech bubble
const BUBBLE_PAD_W: i32 = 220;

const MUSIC_LINES: &[&str] = &[
    "Allah! el mazika di 7elwa",
    "Dayyen el sound shwaya!",
    "Eh el 7elawa de!",
    "Yalla ne2ls 3ala el rhythm!",
    "Ana ba7eb el aghnia di",
    "Mazika! Hayegeni rakse",
];
const DANCES: &[&str] = &["dance", "dance_disco", "dance_bounce", "dance_sway", "dance_kick"];

// ------------------------------------------------------------------ art
struct Anim {
    ms: Vec<u32>,
    rects: Vec<[i32; 6]>,
    gpos: Vec<[i32; 2]>,
    group: String,
}

struct Sheet {
    w: usize,
    px: Vec<u8>, // premultiplied BGRA
}

struct Art {
    dir: PathBuf,
    slug: String,
    frame_w: i32,
    frame_h: i32,
    ground: i32,
    body_w: i32,
    anims: HashMap<String, Anim>,
    sheets: HashMap<String, Sheet>,
}

fn load_png(path: &Path) -> Option<Sheet> {
    let file = std::fs::File::open(path).ok()?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(file));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut rd = dec.read_info().ok()?;
    let mut buf = vec![0u8; rd.output_buffer_size()?];
    let info = rd.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let ch = info.color_type.samples();
    let mut px = vec![0u8; w * h * 4];
    for i in 0..w * h {
        let s = &buf[i * ch..i * ch + ch];
        let (r, g, b, a) = match ch {
            4 => (s[0] as u32, s[1] as u32, s[2] as u32, s[3] as u32),
            3 => (s[0] as u32, s[1] as u32, s[2] as u32, 255),
            2 => (s[0] as u32, s[0] as u32, s[0] as u32, s[1] as u32),
            _ => (s[0] as u32, s[0] as u32, s[0] as u32, 255),
        };
        px[i * 4] = (b * a / 255) as u8;
        px[i * 4 + 1] = (g * a / 255) as u8;
        px[i * 4 + 2] = (r * a / 255) as u8;
        px[i * 4 + 3] = a as u8;
    }
    Some(Sheet { w, px })
}

fn as_i(v: &serde_json::Value) -> i32 {
    v.as_i64().unwrap_or(0) as i32
}

impl Art {
    fn load(art_dir: &Path, outfit: &str) -> Option<Art> {
        let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(art_dir.join("meta.json")).ok()?).ok()?;
        let mut anims = HashMap::new();
        for (name, a) in meta["anims"].as_object()? {
            let ms = a["ms"].as_array()?.iter().map(|v| as_i(v) as u32).collect();
            let rects = a["rects"].as_array()?.iter().map(|r| {
                let r = r.as_array().unwrap();
                [as_i(&r[0]), as_i(&r[1]), as_i(&r[2]), as_i(&r[3]), as_i(&r[4]), as_i(&r[5])]
            }).collect();
            let gpos = meta["gpos"][name].as_array()?.iter().map(|p| [as_i(&p[0]), as_i(&p[1])]).collect();
            let group = meta["agroup"][name].as_str()?.to_string();
            anims.insert(name.clone(), Anim { ms, rects, gpos, group });
        }
        let slug = outfit.to_lowercase().replace(' ', "_");
        Some(Art {
            dir: art_dir.to_path_buf(),
            slug,
            frame_w: as_i(&meta["frame_w"]),
            frame_h: as_i(&meta["frame_h"]),
            ground: as_i(&meta["ground"]),
            body_w: as_i(&meta["body_w"]),
            anims,
            sheets: HashMap::new(),
        })
    }

    /// Sheets are decoded the first time an animation of that group is needed (keeps memory low).
    fn ensure(&mut self, group: &str) {
        if !self.sheets.contains_key(group) {
            let p = self.dir.join(format!("{}@{}.png", self.slug, group));
            if let Some(s) = load_png(&p) {
                self.sheets.insert(group.to_string(), s);
            }
        }
    }
}

fn find_art() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("BAHEEG_ART") {
        return Some(PathBuf::from(p));
    }
    let mut starts: Vec<PathBuf> = vec![];
    if let Ok(e) = std::env::current_exe() {
        starts.push(e);
    }
    if let Ok(c) = std::env::current_dir() {
        starts.push(c);
    }
    for s in starts {
        let mut d = s.parent().map(|p| p.to_path_buf());
        if d.is_none() {
            continue;
        }
        for _ in 0..5 {
            let cur = d.clone()?;
            let c = cur.join("art").join("Small");
            if c.join("meta.json").exists() {
                return Some(c);
            }
            d = cur.parent().map(|p| p.to_path_buf());
            if d.is_none() {
                break;
            }
        }
    }
    None
}

fn settings_path() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("OmarBuddy").join("settings.json")
}

fn read_settings() -> serde_json::Value {
    std::fs::read(settings_path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(serde_json::json!({}))
}

fn save_setting(key: &str, val: serde_json::Value) {
    let mut s = read_settings();
    s[key] = val;
    if let Ok(t) = serde_json::to_string_pretty(&s) {
        let _ = std::fs::write(settings_path(), t);
    }
}

// ------------------------------------------------------------------ buddy
#[derive(Clone)]
struct Win {
    hwnd: isize,
    l: f64,
    t: f64,
    r: f64,
    segs: Vec<(f64, f64)>,
}

struct Timer {
    end: f64,
    label: String,
    paused: Option<f64>,
}

struct Pomo {
    work: f64,
    brk: f64,
    work_phase: bool,
    end: f64,
    n: u32,
    paused: Option<f64>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Idle,
    Walk,
    Pause,
    Sit,
    SitDown,
    TeaSip,
    TeaRest,
    SitUp,
    Dance,
    Wave,
    Air,
    Land,
    Drag,
    Script,
    Climb,
    Peek,
    Tram,
}

#[derive(Clone)]
enum Step {
    Say(String, f64, bool),   // text, seconds, pop sound
    Play(&'static str, f64, bool), // animation, seconds, loop
    Wait(f64),
    Sound(&'static str),
    Sleep(f64),              // wait until woken or time is up
    Swap(String),            // change outfit behind a puff of smoke
    DoSwap,
    Sleep2(f64),
}

struct App {
    hwnd: HWND,
    art: Art,
    bw: i32,
    bh: i32,
    dc: HDC,
    bits: *mut u8,
    t0: Instant,
    last: f64,
    now: f64,
    dt: f64,
    k: f64,
    // work area
    wa: RECT,
    // physics/pose
    px: f64,
    py: f64,
    vx: f64,
    vy: f64,
    facing: i32,
    bounces: u32,
    // anim
    anim: String,
    fi: usize,
    ft: f64,
    lp: bool,
    fixed: Option<usize>,
    rate: f64,
    done: bool,
    // behaviour
    mode: Mode,
    until: f64,
    tx: f64,
    wsp: f64,
    walk_t0: f64,
    walk_end: f64,
    last_tea: f64,
    next_say: f64,
    dance_music: bool,
    move_end: f64,
    ph: phrases::Phrases,
    snd: sounds::Player,
    script: Vec<Step>,
    si: usize,
    swait: f64,
    sleeping_until: f64,
    wake: bool,
    clicks: Vec<f64>,
    last_interact: f64,
    mood_stage: u8,
    next_talk: f64,
    next_second: f64,
    next_water: f64,
    next_break: f64,
    talk_on: bool,
    sound_on: bool,
    remind_on: bool,
    outfits: Vec<String>,
    outfit: String,
    pending_outfit: Option<String>,
    rx: std::sync::mpsc::Receiver<ctrl::Msg>,
    msg_tx: std::sync::mpsc::Sender<ctrl::Msg>,
    shared: Arc<ctrl::Shared>,
    wx: Option<weather::Wx>,
    wx_forced: Option<bool>,
    rain_mode: bool,
    umb_held: bool,
    rain_outfit: String,
    city: String,
    base_outfit: String,
    swap_nosave: bool,
    home: (f64, f64),
    next_wx: f64,
    next_temp_say: f64,
    hidden: bool,
    autostart: bool,
    fs_paused: bool,
    ph_step: u8,
    feed: Arc<tram::Feed>,
    tram_on: bool,
    next_tram: f64,
    tram_forced: bool,
    tram_lost: f64,
    tram_t0: f64,
    tram_deadline: f64,
    tram_board: i64,
    tram_moved: bool,
    last_stop_x: Option<f64>,
    ground_wall: bool,
    cl_ty: f64,
    cl_left: bool,
    pk_hidden: f64,
    pk_shown: f64,
    wins: Vec<Win>,
    surface: Option<isize>,
    surf_l: f64,
    windows_on: bool,
    follow_on: bool,
    next_win: f64,
    walk_after: u8, // 0 nothing, 1 jump to window, 2 walk off the edge
    jump_to: (f64, f64, isize),
    timer: Option<Timer>,
    pomo: Option<Pomo>,
    status_text: String,
    queue: Vec<Box<dyn FnOnce(&mut App)>>,
    fg_exe: String,
    fg_since: f64,
    react_block_until: f64,
    next_app_react: f64,
    app_seen: HashMap<String, f64>,
    app_react_on: bool,
    next_joke: f64,
    // music
    music_on_cfg: bool,
    music: Arc<music::Shared>,
    music_was: bool,
    next_groove: f64,
    bob: f64,
    // bubble
    bubble: Option<(String, f64)>,
    dirty: bool,
    // mouse
    press: Option<(i32, i32, f64, f64, bool)>, // x, y, offset x, offset y, moved
    samples: Vec<(f64, f64, f64)>,
    hidden_pos: (i32, i32),
}

impl App {
    fn hw(&self) -> f64 {
        self.art.frame_w as f64 / 2.0
    }
    fn foot(&self) -> f64 {
        self.art.ground as f64
    }
    fn floor(&self) -> f64 {
        if self.ground_wall {
            let sh = unsafe { GetSystemMetrics(SM_CYSCREEN) } as f64;
            return (self.wa.bottom as f64).min(sh * 0.865);
        }
        self.wa.bottom as f64
    }
    fn ground_y(&self) -> f64 {
        if let Some(h) = self.surface {
            if let Some(w) = self.wins.iter().find(|w| w.hwnd == h) {
                return w.t;
            }
        }
        self.floor()
    }
    fn xrange(&self) -> (f64, f64) {
        let half = self.art.body_w as f64 / 2.0;
        (self.wa.left as f64 + half - self.hw(), self.wa.right as f64 - half - self.hw())
    }
    fn bounds(&self) -> (f64, f64) {
        if let Some(h) = self.surface {
            if let Some(w) = self.wins.iter().find(|w| w.hwnd == h) {
                if let Some(&(a, b)) = w.segs.iter().max_by(|x, y| (x.1 - x.0).partial_cmp(&(y.1 - y.0)).unwrap()) {
                    let e = self.art.body_w as f64 * 0.3 - self.hw();
                    return (a + e, b - self.art.body_w as f64 * 0.3 - self.hw());
                }
            }
        }
        let (lo, hi) = self.xrange();
        let b = self.art.body_w as f64 * 0.2;
        (lo + b, hi - b)
    }

    fn set_anim(&mut self, name: &str, loop_: bool, fixed: Option<usize>) {
        let mapped;
        let name = if self.umb_held {
            mapped = match name {
                "idle" | "look" | "talk" | "love" | "yawn" => "umb_idle",
                "walk" => "umb_walk",
                "sit" => "umb_sit",
                "sit_down" => "umb_sit_down",
                "sit_up" => "umb_sit_up",
                "sit_tea" => "umb_sit_tea",
                n => n,
            };
            mapped
        } else {
            name
        };
        if self.anim == name && self.lp == loop_ && self.fixed == fixed && !self.done {
            return;
        }
        if !self.art.anims.contains_key(name) {
            return;
        }
        if self.anim != name {
            self.rate = 1.0;
        }
        self.anim = name.to_string();
        self.lp = loop_;
        self.fixed = fixed;
        self.fi = fixed.unwrap_or(0);
        self.ft = 0.0;
        self.done = false;
        self.dirty = true;
        let g = self.art.anims[name].group.clone();
        self.art.ensure(&g);
    }

    fn advance(&mut self) {
        let a = &self.art.anims[&self.anim];
        let n = a.ms.len();
        if let Some(f) = self.fixed {
            self.fi = f.min(n - 1);
            return;
        }
        self.ft += self.dt * 1000.0 * self.rate;
        let mut guard = 0;
        while self.ft >= a.ms[self.fi] as f64 && guard < 8 {
            guard += 1;
            self.ft -= a.ms[self.fi] as f64;
            if self.fi + 1 >= n {
                if self.lp {
                    self.fi = 0;
                } else {
                    self.done = true;
                    self.ft = 0.0;
                    break;
                }
            } else {
                self.fi += 1;
            }
            self.dirty = true;
        }
    }

    fn say(&mut self, text: &str, secs: f64) {
        self.bubble = Some((text.to_string(), self.now + secs));
        self.dirty = true;
    }

    fn music_on(&self) -> bool {
        self.music_on_cfg && self.music.playing.load(Ordering::Relaxed)
    }

    // ---- behaviours
    fn go(&mut self, m: Mode, secs: f64) {
        self.mode = m;
        self.until = self.now + secs;
    }

    fn start_walk(&mut self) {
        self.mode = Mode::Walk;
        self.walk_end = self.now + 20.0 + fastrand::f64() * 25.0;
        self.pick_target();
    }

    fn pick_target(&mut self) {
        let (lo, hi) = self.bounds();
        let mut tx = lo + fastrand::f64() * (hi - lo);
        if (tx - self.px).abs() < self.art.frame_h as f64 * 0.8 {
            tx = if self.px > (lo + hi) / 2.0 { lo } else { hi };
        }
        self.tx = tx;
        self.wsp = (55.0 + fastrand::f64() * 40.0) * self.k;
        self.walk_t0 = self.now;
        self.set_anim("walk", true, None);
    }

    fn start_tea(&mut self) {
        self.last_tea = self.now;
        self.set_anim("sit_down", false, None);
        self.go(Mode::SitDown, 0.48);
    }

    fn pick(&mut self) {
        if self.now - self.last_tea > 180.0 && self.surface.is_none() {
            return self.start_tea();
        }
        if self.tram_on && self.surface.is_none() && !self.focus_mode() && self.now >= self.next_tram && !self.umb_held {
            if let Some(t) = self.tram_state() {
                if ["approaching", "stopped", "doors_open"].contains(&t.phase.as_str()) {
                    return self.start_tram(false);
                }
            }
        }
        let groove = self.music_on() && self.now >= self.next_groove;
        let h = local_hour();
        let night = h >= 23 || h < 5;
        let focus = self.focus_mode();
        let opts: [(f64, u8); 19] = [
            (3.0, 0),
            (4.0, 1),
            (1.6, 2),
            (0.7, 3),
            (0.6, 4),
            (if groove { 7.0 } else { 0.0 }, 5),
            (0.8, 6),
            (0.7, 7),
            (0.7, 8),
            (0.9, 9),
            (0.5, 10),
            (if night { 1.5 } else { 0.0 }, 11),
            (0.7, 12),
            (0.5, 13),
            (if h < 5 { 3.0 } else { 0.0 }, 14),
            (if self.windows_on && !self.wins.is_empty() { 1.6 } else { 0.0 }, 15),
            (if self.surface.is_some() { 1.2 } else { 0.0 }, 16),
            (0.0, 17) /* climbing off: taskbar only */,
            (0.0, 18) /* peeking off: stays on screen */,
        ];
        let opts = if focus { [(5.0, 0), (3.0, 2), (1.0, 1), (0.0, 3), (0.0, 4), (0.0, 5), (0.0, 6), (0.0, 7), (0.0, 8), (0.0, 9), (0.0, 10), (0.0, 11), (0.0, 12), (0.0, 13), (0.0, 14), (0.0, 15), (0.0, 16), (0.0, 17), (0.0, 18)] } else { opts };
        let total: f64 = opts.iter().map(|o| o.0).sum();
        let mut r = fastrand::f64() * total;
        let mut choice = 0;
        for (w, c) in opts {
            r -= w;
            if r <= 0.0 {
                choice = c;
                break;
            }
        }
        match choice {
            1 => self.start_walk(),
            2 => {
                self.set_anim("sit", true, None);
                self.go(Mode::Sit, 4.0 + fastrand::f64() * 6.0);
                if fastrand::f64() < 0.4 {
                    let t = self.line("idle");
                    self.say(&t, 3.5);
                }
            }
            3 => self.start_dance(3.5 + fastrand::f64()),
            4 => {
                self.set_anim("wave", true, None);
                self.go(Mode::Wave, 2.4);
            }
            5 => {
                let l = MUSIC_LINES[fastrand::usize(..MUSIC_LINES.len())];
                self.say(l, 3.2);
                self.start_dance(9.0 + fastrand::f64() * 7.0);
                self.dance_music = true;
                self.next_groove = self.now + (self.until - self.now) + 8.0 + fastrand::f64() * 12.0;
            }
            6 => self.b_guitar(),
            7 => self.b_pushup(),
            8 => self.b_kick(),
            9 => self.b_phone(),
            10 => self.b_coffee(),
            11 => self.b_yawn(),
            12 => self.b_mood("happy", 2.6, None),
            13 => self.b_mood("laugh", 2.4, None),
            14 => {
                let secs = 120.0 + fastrand::f64() * 180.0;
                self.b_sleep(secs);
            }
            15 => {
                if !self.start_leap() {
                    self.start_walk();
                }
            }
            16 => self.start_walk_off(),
            17 => self.start_climb(),
            18 => self.start_peek(),
            _ => {
                self.set_anim(if fastrand::bool() { "idle" } else { "look" }, true, None);
                self.go(Mode::Idle, 2.0 + fastrand::f64() * 3.0);
            }
        }
    }

    // ---- scripted behaviours (lists of steps)
    fn run_script(&mut self, steps: Vec<Step>) {
        self.script = steps;
        self.si = 0;
        self.swait = self.now;
        self.mode = Mode::Script;
    }

    fn line(&mut self, cat: &str) -> String {
        self.ph.pick(cat, self.now)
    }

    fn step_script(&mut self) {
        while self.now >= self.swait {
            if self.si >= self.script.len() {
                self.set_anim("idle", true, None);
                self.go(Mode::Idle, 0.4 + fastrand::f64() * 1.4);
                return;
            }
            let st = self.script[self.si].clone();
            self.si += 1;
            match st {
                Step::Say(t, secs, pop) => {
                    self.say(&t, secs);
                    if pop {
                        self.snd.play("pop");
                    }
                }
                Step::Play(a, secs, lp) => {
                    self.set_anim(a, lp, None);
                    self.swait = self.now + secs;
                }
                Step::Wait(secs) => self.swait = self.now + secs,
                Step::Sound(n) => self.snd.play(n),
                Step::Sleep(secs) => {
                    self.wake = false;
                    self.set_anim("sleep", true, None);
                    self.sleeping_until = self.now + secs;
                    self.si -= 1;
                    self.script[self.si] = Step::Wait(0.0);
                    // stay on the sleep animation until time is up or he is woken
                    self.mode = Mode::Script;
                    self.swait = self.now;
                    let end = self.sleeping_until;
                    self.script.insert(self.si, Step::Wait(0.0));
                    self.script[self.si] = Step::Sleep2(end);
                    return self.step_script();
                }
                Step::Swap(name) => {
                    self.set_anim("poof_in", false, None);
                    self.swait = self.now + 0.33;
                    self.pending_outfit = Some(name);
                    self.script.insert(self.si, Step::DoSwap);
                }
                Step::DoSwap => {
                    if let Some(n) = self.pending_outfit.take() {
                        self.change_outfit(&n);
                        self.swap_nosave = false;
                    }
                    self.set_anim("poof_out", false, None);
                    self.swait = self.now + 0.45;
                }
                Step::Sleep2(end) => {
                    if self.now < end && !self.wake {
                        self.si -= 1;
                        return;
                    }
                }
            }
        }
    }

    fn change_outfit(&mut self, name: &str) {
        let dir = self.art.dir.clone();
        if let Some(mut a) = Art::load(&dir, name) {
            a.ensure("core");
            self.art = a;
            self.outfit = name.to_string();
            let anim = self.anim.clone();
            let (lp, fx) = (self.lp, self.fixed);
            self.anim.clear();
            self.set_anim(&anim, lp, fx);
            if !self.swap_nosave {
                save_setting("outfit", serde_json::Value::String(name.to_string()));
                self.base_outfit = name.to_string();
            }
            self.dirty = true;
        }
    }

    fn greet(&mut self) {
        let h = local_hour();
        let n = self.ph.name.clone();
        let msg = if (5..12).contains(&h) {
            format!("{} {}! {}", self.line("greet_morning"), n, self.line("morning_extra"))
        } else if (12..17).contains(&h) {
            format!("{} {}! Gahez!", self.line("greet_noon"), n)
        } else if (17..22).contains(&h) {
            format!("{} {}! {}", self.line("greet_evening"), n, self.line("evening_extra"))
        } else {
            self.line("greet_night")
        };
        self.snd.play("hello");
        self.say(&msg, 5.0);
    }

    fn b_guitar(&mut self) {
        let mut v = vec![Step::Say(self.line("guitar"), 2.5, true)];
        for _ in 0..3 {
            v.push(Step::Sound("guitar"));
            v.push(Step::Play("guitar", 0.95, true));
        }
        v.push(Step::Say(self.line("pushup"), 2.5, true));
        v.push(Step::Play("wave", 1.5, true));
        self.run_script(v);
    }

    fn b_pushup(&mut self) {
        let mut v = vec![Step::Play("pushup", 0.0, true)];
        for i in 1..=6 {
            v.push(Step::Say(i.to_string(), 0.8, false));
            v.push(Step::Sound("click"));
            v.push(Step::Wait(0.85));
        }
        v.push(Step::Say(self.line("pushup_end"), 2.2, true));
        v.push(Step::Play("cheer", 1.6, true));
        self.run_script(v);
    }

    fn b_kick(&mut self) {
        let v = vec![
            Step::Play("kick", 0.32, false),
            Step::Sound("kick"),
            Step::Wait(1.0),
            Step::Say(self.line("kick"), 2.8, true),
            Step::Sound("cheer"),
            Step::Play("cheer", 2.2, true),
        ];
        self.run_script(v);
    }

    fn b_phone(&mut self) {
        let v = vec![
            Step::Say(self.line("phone"), 2.8, true),
            Step::Play("phone", 6.5, true),
            Step::Say("...e7na kam sa3a bn-scroll?".into(), 3.0, true),
            Step::Play("surprised", 2.5, true),
        ];
        self.run_script(v);
    }

    fn b_coffee(&mut self) {
        let v = vec![Step::Say(self.line("coffee"), 2.5, true), Step::Play("coffee", 7.0, true)];
        self.run_script(v);
    }

    fn b_yawn_steps(&mut self) -> Vec<Step> {
        vec![Step::Sound("yawn"), Step::Play("yawn", 2.0, true)]
    }

    fn b_yawn(&mut self) {
        let v = self.b_yawn_steps();
        self.run_script(v);
    }

    fn b_cheer(&mut self, text: Option<String>) {
        let t = text.unwrap_or_else(|| self.line("cheer"));
        let v = vec![Step::Say(t, 3.5, true), Step::Sound("cheer"), Step::Play("cheer", 3.2, true)];
        self.run_script(v);
    }

    fn b_love(&mut self) {
        let v = vec![Step::Say(self.line("love"), 2.5, true), Step::Play("love", 2.4, true)];
        self.run_script(v);
    }

    fn b_mood(&mut self, kind: &'static str, secs: f64, text: Option<String>) {
        let t = text.unwrap_or_else(|| self.line(kind));
        let v = vec![Step::Say(t, secs.max(2.5), true), Step::Play(kind, secs, true)];
        self.run_script(v);
    }

    fn b_reminder(&mut self, text: String, anim: &'static str, sound: &'static str) {
        let v = vec![Step::Sound(sound), Step::Say(text, 7.0, false), Step::Play(anim, 6.5, true)];
        self.run_script(v);
    }

    fn b_say(&mut self, text: Option<String>) {
        let t = text.unwrap_or_else(|| self.line("idle"));
        let wait = (t.len() as f64 * 0.055 + 1.8).max(3.0);
        let v = vec![Step::Play("talk", 0.0, true), Step::Say(t, wait, true), Step::Wait((wait - 0.8).max(2.0)), Step::Play("idle", 0.5, true)];
        self.run_script(v);
    }

    fn b_sleep(&mut self, secs: f64) {
        let mut v = vec![Step::Say(self.line("sleep"), 3.0, true)];
        v.extend(self.b_yawn_steps());
        v.push(Step::Play("sit", 0.8, true));
        v.push(Step::Sleep(secs));
        v.push(Step::Sound("pop"));
        v.push(Step::Say(self.line("wake"), 3.0, false));
        v.push(Step::Play("sleepy", 2.0, true));
        self.run_script(v);
    }

    fn b_annoyed(&mut self) {
        let v = vec![Step::Say(self.line("annoyed"), 2.8, true), Step::Sound("dizzy"), Step::Play("angry", 2.4, true)];
        self.run_script(v);
    }

    fn b_outfit(&mut self, name: String) {
        let v = vec![Step::Sound("hello"), Step::Swap(name), Step::Say(self.line("outfit"), 3.0, true), Step::Play("happy", 1.3, true)];
        self.run_script(v);
    }

    fn queue_do(&mut self, f: impl FnOnce(&mut App) + 'static) {
        self.queue.push(Box::new(f));
    }

    fn focus_mode(&self) -> bool {
        self.pomo.as_ref().map(|p| p.work_phase).unwrap_or(false)
    }

    fn start_timer(&mut self, mins: f64, label: &str) {
        self.pomo = None;
        self.timer = Some(Timer { end: self.now + mins * 60.0, label: label.to_string(), paused: None });
        let t = self.line("timer_start");
        let m = mins.round() as i64;
        let txt = if label.is_empty() { format!("{} {} de2ee2a.", t, m) } else { format!("{} ({}, {} de2ee2a)", t, label, m) };
        self.say(&txt, 3.5);
    }

    fn start_pomodoro(&mut self, work: f64, brk: f64) {
        self.timer = None;
        self.pomo = Some(Pomo { work: work * 60.0, brk: brk * 60.0, work_phase: true, end: self.now + work * 60.0, n: 1, paused: None });
        self.snd.play("coin");
        let t = self.ph.pick_fmt("pomo_start", self.now, &format!("{}", work as i64));
        self.queue_do(move |a| a.b_reminder(t, "wave", "coin"));
    }

    fn cancel_timers(&mut self) {
        let had = self.timer.is_some() || self.pomo.is_some();
        self.timer = None;
        self.pomo = None;
        self.status_text.clear();
        self.dirty = true;
        if had {
            let t = self.line("timer_cancel");
            self.say(&t, 2.5);
        }
    }

    fn toggle_pause(&mut self, want: Option<bool>) {
        let now = self.now;
        let (end, paused): (&mut f64, &mut Option<f64>) = if let Some(t) = self.timer.as_mut() {
            (&mut t.end, &mut t.paused)
        } else if let Some(p) = self.pomo.as_mut() {
            (&mut p.end, &mut p.paused)
        } else {
            return;
        };
        if paused.is_none() && want != Some(false) {
            *paused = Some((*end - now).max(1.0));
            let t = self.line("timer_pause");
            self.say(&t, 2.2);
        } else if let Some(left) = *paused {
            if want != Some(true) {
                *end = now + left;
                *paused = None;
                let t = self.line("timer_resume");
                self.say(&t, 2.2);
            }
        }
    }

    fn update_timers(&mut self) {
        let now = self.now;
        if let Some(t) = self.timer.as_mut() {
            if let Some(p) = t.paused {
                t.end = now + p;
            }
        }
        if let Some(p) = self.pomo.as_mut() {
            if let Some(l) = p.paused {
                p.end = now + l;
            }
        }
        let mut txt = String::new();
        if self.pomo.is_some() {
            let (left, work_phase, n, brk, paused) = {
                let p = self.pomo.as_ref().unwrap();
                ((p.end - now) as i64, p.work_phase, p.n, p.brk, p.paused.is_some())
            };
            let mut left = left;
            if left <= 0 {
                if work_phase {
                    let t = self.ph.pick_fmt("pomo_work_end", now, &format!("{}", n));
                    let t = t.replacen("%d", &format!("{}", (brk / 60.0) as i64), 1);
                    let p = self.pomo.as_mut().unwrap();
                    p.work_phase = false;
                    p.end = now + brk;
                    self.queue_do(move |a| a.b_mood("excited", 3.2, Some(t)));
                } else {
                    let p = self.pomo.as_mut().unwrap();
                    p.work_phase = true;
                    p.end = now + p.work;
                    p.n += 1;
                    let nn = p.n;
                    let t = self.ph.pick_fmt("pomo_break_end", now, &format!("{}", nn));
                    self.queue_do(move |a| a.b_reminder(t, "wave", "alarm"));
                }
                left = (self.pomo.as_ref().unwrap().end - now) as i64;
            }
            let wp = self.pomo.as_ref().unwrap().work_phase;
            txt = format!("{} {:02}:{:02}", if wp { "FOCUS" } else { "BREAK" }, left / 60, left % 60);
            if paused {
                txt = format!("PAUSED {}", txt);
            }
        } else if self.timer.is_some() {
            let (left, lab, paused) = {
                let t = self.timer.as_ref().unwrap();
                ((t.end - now) as i64, t.label.clone(), t.paused.is_some())
            };
            if left <= 0 {
                self.timer = None;
                let t = self.line("timer_done");
                let t = if lab.is_empty() { t } else { format!("{} ({})", t, lab) };
                self.queue_do(move |a| a.b_reminder(t, "cheer", "alarm"));
            } else {
                let l: String = if lab.is_empty() { "TIMER".into() } else { lab.to_uppercase().chars().take(14).collect() };
                txt = format!("{} {:02}:{:02}", l, left / 60, left % 60);
                if paused {
                    txt = format!("PAUSED {}", txt);
                }
            }
        }
        if txt != self.status_text {
            self.status_text = txt;
            self.dirty = true;
        }
    }

    fn b_joke(&mut self) {
        let jokes = data()["nokat"].as_array().cloned().unwrap_or_default();
        if jokes.is_empty() {
            return;
        }
        let j = &jokes[fastrand::usize(..jokes.len())];
        let (setup, punch) = (j[0].as_str().unwrap_or("").to_string(), j[1].as_str().unwrap_or("").to_string());
        self.next_joke = self.now + 1200.0 + fastrand::f64() * 1200.0;
        let w = (1.6 + 0.07 * setup.len() as f64).max(4.0);
        let v = vec![
            Step::Play("talk", 0.0, true),
            Step::Say(setup, 12.0, true),
            Step::Wait(w),
            Step::Play("idle", 1.4, true),
            Step::Say(punch, 6.0, false),
            Step::Sound("hello"),
            Step::Wait(1.6),
            Step::Play("laugh", 3.0, true),
        ];
        self.run_script(v);
    }

    /// Now and then comment on the program in front. Reads only the process name (never window titles).
    fn check_app_awareness(&mut self) {
        if !self.app_react_on {
            return;
        }
        let Some((exe, path, full)) = foreground_info() else { return };
        if exe != self.fg_exe {
            self.fg_exe = exe;
            self.fg_since = self.now;
            return;
        }
        let d = data();
        let games = d["games"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).any(|h| path.contains(h) || exe.contains(h))).unwrap_or(false);
        if full || games {
            self.react_block_until = self.now + 600.0;
            return;
        }
        if self.now - self.fg_since < 25.0 || self.now < self.react_block_until || self.now < self.next_app_react {
            return;
        }
        if !matches!(self.mode, Mode::Idle | Mode::Walk | Mode::Pause | Mode::Sit) || self.focus_mode()
            || self.bubble.is_some() || self.now - self.last_interact < 20.0 || !self.queue.is_empty()
        {
            return;
        }
        if self.now < *self.app_seen.get(&exe).unwrap_or(&0.0) {
            return;
        }
        let never = d["never"].as_array().map(|a| a.iter().any(|x| x.as_str() == Some(exe.as_str()))).unwrap_or(false);
        if never {
            return;
        }
        let key = format!("app_{}", exe);
        let text = if let Some(ls) = d["lines"][&exe].as_array() {
            let i = fastrand::usize(..ls.len());
            ls[i].as_str().unwrap_or("").to_string()
        } else if fastrand::f64() < 0.15 {
            self.line("app_generic")
        } else {
            String::new()
        };
        let _ = key;
        if text.is_empty() {
            return;
        }
        self.app_seen.insert(exe.clone(), self.now + 3600.0);
        self.next_app_react = self.now + 900.0 + fastrand::f64() * 600.0;
        self.queue_do(move |a| a.b_say(Some(text)));
    }

    fn refresh_windows(&mut self) {
        struct Ctx {
            out: Vec<(isize, RECT)>,
            own: u32,
        }
        unsafe extern "system" fn cb(h: HWND, lp: LPARAM) -> BOOL {
            use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
            let ctx = &mut *(lp.0 as *mut Ctx);
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
                return BOOL(1);
            }
            let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
            if ex & WS_EX_TOOLWINDOW.0 != 0 || ex & WS_EX_NOACTIVATE.0 != 0 || ex & WS_EX_TRANSPARENT.0 != 0 {
                return BOOL(1);
            }
            let mut cls = [0u16; 64];
            let n = GetClassNameW(h, &mut cls) as usize;
            let c = String::from_utf16_lossy(&cls[..n]);
            if matches!(c.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "SHELLDLL_DefView" | "BaheegRustBuddy") {
                return BOOL(1);
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if pid == ctx.own {
                return BOOL(1);
            }
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut c_void, 4);
            if cloaked != 0 {
                return BOOL(1);
            }
            let mut r = RECT::default();
            if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut c_void, std::mem::size_of::<RECT>() as u32).is_err() {
                let _ = GetWindowRect(h, &mut r);
            }
            ctx.out.push((h.0 as isize, r));
            BOOL(1)
        }
        let mut ctx = Ctx { out: vec![], own: std::process::id() };
        unsafe {
            let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut _ as isize));
        }
        // top-to-bottom order: a window's top edge is visible only where no window above covers it
        let wa = self.wa;
        let sw = self.art.frame_h as f64;
        let mut wins: Vec<Win> = vec![];
        let mut above: Vec<RECT> = vec![];
        for (h, r) in ctx.out {
            let (w, hgt) = ((r.right - r.left) as f64, (r.bottom - r.top) as f64);
            if w >= 150.0 && hgt >= 60.0 {
                let ty = r.top as f64;
                if ty > wa.top as f64 + 30.0 && ty < wa.bottom as f64 - 40.0 && (r.right as f64) > wa.left as f64 && (r.left as f64) < wa.right as f64 {
                    let mut segs = vec![((r.left as f64).max(wa.left as f64), (r.right as f64).min(wa.right as f64))];
                    for o in &above {
                        if (o.top as f64) <= ty && ty <= o.bottom as f64 {
                            let mut next = vec![];
                            for (a, b) in segs {
                                let (oa, ob) = (o.left as f64, o.right as f64);
                                if ob <= a || oa >= b {
                                    next.push((a, b));
                                } else {
                                    if oa > a {
                                        next.push((a, oa));
                                    }
                                    if ob < b {
                                        next.push((ob, b));
                                    }
                                }
                            }
                            segs = next;
                        }
                    }
                    segs.retain(|(a, b)| b - a >= sw * 0.5);
                    if !segs.is_empty() {
                        wins.push(Win { hwnd: h, l: r.left as f64, t: ty, r: r.right as f64, segs });
                    }
                }
            }
            above.push(r);
        }
        self.wins = wins;
    }

    fn follow_surface(&mut self) {
        let Some(h) = self.surface else { return };
        let cx = self.px + self.hw();
        let found = self.wins.iter().find(|w| w.hwnd == h).cloned();
        match found {
            Some(w) if w.segs.iter().any(|&(a, b)| a <= cx && cx <= b) => {
                self.px += w.l - self.surf_l;
                self.surf_l = w.l;
                self.py = w.t - self.foot();
            }
            _ => {
                self.surface = None;
                self.mode = Mode::Air;
                self.vy = 0.0;
                self.set_anim("fall", true, None);
            }
        }
    }

    fn start_leap(&mut self) -> bool {
        let gy = self.ground_y();
        let fh = self.art.frame_h as f64;
        let mut best: Option<(f64, f64, isize)> = None;
        let mut cands = vec![];
        for w in &self.wins {
            let hh = gy - w.t;
            if hh > 30.0 && hh < 150.0 * self.k + 100.0 && Some(w.hwnd) != self.surface {
                for &(a, b) in &w.segs {
                    cands.push((w.hwnd, w.t, a, b));
                }
            }
        }
        if cands.is_empty() {
            return false;
        }
        let (h, ty, a, b) = cands[fastrand::usize(..cands.len())];
        let tx = (a + fh * 0.3) + fastrand::f64() * ((b - a) - fh * 0.6).max(1.0);
        best = Some((tx, ty, h));
        let (tx, ty, h) = best.unwrap();
        self.jump_to = (tx, ty, h);
        // walk to a take-off point ~110px beside the target, then jump
        let side = if self.px + self.hw() < tx { -1.0 } else { 1.0 };
        let (lo, hi) = self.bounds();
        self.tx = (tx - self.hw() + side * 110.0 * self.k).clamp(lo, hi);
        self.mode = Mode::Walk;
        self.walk_after = 1;
        self.walk_end = self.now + 60.0;
        self.wsp = 85.0 * self.k;
        self.walk_t0 = self.now;
        self.set_anim("walk", true, None);
        true
    }

    fn do_jump(&mut self) {
        let (tx, ty, _h) = self.jump_to;
        let g = 2400.0 * self.k;
        let rise = (self.py + self.foot() - ty).max(0.0) + 30.0 * self.k;
        let vy0 = -(2.0 * g * rise).sqrt().min(1500.0 * self.k);
        let h_need = self.py + self.foot() - ty;
        let disc = (vy0 * vy0 - 2.0 * g * h_need).max(0.0);
        let t = ((-vy0) + disc.sqrt()) / g;
        let cx = self.px + self.hw();
        self.vx = ((tx - cx) / t.max(0.2)).clamp(-420.0 * self.k, 420.0 * self.k);
        self.vy = vy0;
        self.facing = if self.vx >= 0.0 { 1 } else { -1 };
        self.snd.play("jump");
        self.surface = None;
        self.bounces = 0;
        self.mode = Mode::Air;
        self.set_anim("jump", true, Some(1));
    }

    fn start_walk_off(&mut self) {
        let (lo, hi) = self.bounds();
        let right = fastrand::bool();
        self.tx = if right { hi } else { lo };
        self.facing = if right { 1 } else { -1 };
        self.mode = Mode::Walk;
        self.walk_after = 2;
        self.walk_end = self.now + 60.0;
        self.wsp = 70.0 * self.k;
        self.walk_t0 = self.now;
        self.set_anim("walk", true, None);
    }

    fn follow_cursor(&mut self) {
        let (cx, _) = cursor();
        let target = cx as f64 - self.hw();
        let (lo, hi) = self.bounds();
        let t = target.clamp(lo, hi);
        if (t - self.px).abs() > 90.0 * self.k {
            self.tx = t;
            self.wsp = 120.0 * self.k;
            self.walk_after = 0;
            self.walk_end = self.now + 5.0;
            if self.mode != Mode::Walk {
                self.mode = Mode::Walk;
                self.walk_t0 = self.now;
                self.set_anim("walk", true, None);
            }
        }
    }

    fn start_climb(&mut self) {
        let wa = self.wa;
        self.cl_left = (self.px + self.hw()) < (wa.left + wa.right) as f64 / 2.0;
        let body = self.art.body_w as f64;
        self.tx = if self.cl_left { wa.left as f64 + body * 0.42 - self.hw() } else { wa.right as f64 - body * 0.42 - self.hw() };
        self.mode = Mode::Walk;
        self.walk_after = 3;
        self.walk_end = self.now + 60.0;
        self.wsp = 80.0 * self.k;
        self.walk_t0 = self.now;
        self.set_anim("walk", true, None);
    }

    fn begin_climb(&mut self) {
        self.facing = if self.cl_left { 1 } else { -1 };
        let floor_top = self.floor() - self.foot();
        let top_limit = self.wa.top as f64 + 10.0;
        self.cl_ty = floor_top - (0.35 + fastrand::f64() * 0.5) * (floor_top - top_limit).max(10.0);
        self.mode = Mode::Climb;
        self.ph_step = 0;
        self.set_anim("climb", true, None);
        let t = self.line("climb");
        self.say(&t, 2.2);
    }

    fn tick_climb(&mut self) {
        let floor_top = self.floor() - self.foot();
        match self.ph_step {
            0 => {
                self.py -= 62.0 * self.k * self.dt;
                if self.py <= self.cl_ty {
                    self.set_anim("hang", true, None);
                    let t = self.line("climb");
                    self.say(&t, 3.0);
                    self.until = self.now + 2.5 + fastrand::f64() * 1.5;
                    self.ph_step = 1;
                }
            }
            1 => {
                if self.now >= self.until {
                    if fastrand::bool() {
                        self.set_anim("climb", true, None);
                        self.ph_step = 2;
                    } else {
                        self.say("Yaaaay!", 2.0);
                        self.mode = Mode::Air;
                        self.vy = 0.0;
                        self.vx = if self.cl_left { 1.0 } else { -1.0 } * 60.0 * self.k;
                        self.bounces = 0;
                    }
                }
            }
            _ => {
                self.py += 62.0 * self.k * self.dt;
                if self.py >= floor_top {
                    self.py = floor_top;
                    self.set_anim("idle", true, None);
                    self.go(Mode::Idle, 0.5);
                }
            }
        }
    }

    fn start_peek(&mut self) {
        let wa = self.wa;
        let left = fastrand::bool();
        let b = self.art.body_w as f64;
        self.pk_hidden = if left { wa.left as f64 - self.hw() + b * 0.1 } else { wa.right as f64 - self.hw() - b * 0.1 };
        self.pk_shown = if left { wa.left as f64 - self.hw() + b * 0.5 } else { wa.right as f64 - self.hw() - b * 0.5 };
        self.facing = if left { 1 } else { -1 };
        self.surface = None;
        self.px = self.pk_hidden;
        self.mode = Mode::Peek;
        self.ph_step = 0;
        self.set_anim("peek", true, None);
    }

    fn tick_peek(&mut self) {
        let sp = (self.pk_shown - self.pk_hidden).abs() / 0.9;
        match self.ph_step {
            0 => {
                let d = if self.pk_shown > self.px { 1.0 } else { -1.0 };
                self.px += d * sp * self.dt;
                if (self.px - self.pk_shown).abs() <= sp * self.dt * 1.5 {
                    self.px = self.pk_shown;
                    self.until = self.now + 2.5;
                    self.ph_step = 1;
                }
            }
            1 => {
                if self.now >= self.until {
                    let t = self.line("peek");
                    self.say(&t, 2.5);
                    self.until = self.now + 3.0;
                    self.ph_step = 2;
                }
            }
            2 => {
                if self.now >= self.until {
                    self.ph_step = 3;
                }
            }
            3 => {
                let d = if self.pk_hidden > self.px { 1.0 } else { -1.0 };
                self.px += d * sp * self.dt * 1.4;
                if (self.px - self.pk_hidden).abs() <= sp * self.dt * 2.0 {
                    self.px = self.pk_hidden;
                    self.until = self.now + 1.0;
                    self.ph_step = 4;
                }
            }
            _ => {
                if self.now >= self.until {
                    let (lo, hi) = self.xrange();
                    self.px = self.px.clamp(lo, hi);
                    self.start_walk();
                }
            }
        }
    }

    fn tram_state(&self) -> Option<tram::Tram> {
        self.feed.state.lock().unwrap().clone()
    }

    /// Move px toward target at speed; true when arrived.
    fn move_to(&mut self, tx: f64, sp: f64) -> bool {
        let (lo, hi) = self.xrange();
        let tx = tx.clamp(lo, hi);
        let dx = tx - self.px;
        if dx.abs() <= sp * self.k * self.dt * 1.5 + 1.0 {
            self.px = tx;
            return true;
        }
        self.facing = if dx > 0.0 { 1 } else { -1 };
        self.px += self.facing as f64 * sp * self.k * self.dt;
        self.set_anim("walk", true, None);
        false
    }

    fn start_tram(&mut self, forced: bool) {
        self.tram_forced = forced;
        self.tram_t0 = self.now;
        self.ph_step = 0;
        self.surface = None;
        self.mode = Mode::Tram;
        self.feed.fast.store(true, Ordering::Relaxed);
        self.set_anim("idle", true, None);
    }

    fn end_tram(&mut self) {
        self.feed.fast.store(false, Ordering::Relaxed);
        self.next_tram = self.now + 600.0 + fastrand::f64() * 600.0;
        self.set_anim("idle", true, None);
        self.go(Mode::Idle, 0.5);
    }

    fn tick_tram(&mut self) {
        let st = self.tram_state();
        let active = |t: &tram::Tram| ["approaching", "stopped", "doors_open", "doors_closing"].contains(&t.phase.as_str());
        match self.ph_step {
            0 => {
                // wait for a tram (as long as it takes, within limits)
                match st {
                    Some(ref t) if active(t) => {
                        self.last_stop_x = Some(t.stop_x);
                        self.set_anim("look", true, None);
                        let l = self.line("tram_look");
                        self.say(&l, 2.5);
                        self.tram_deadline = self.now + 90.0;
                        self.ph_step = 1;
                    }
                    _ => {
                        if self.now - self.tram_t0 > if self.tram_forced { 240.0 } else { 90.0 } {
                            let l = self.line("tram_none");
                            self.say(&l, 3.0);
                            self.set_anim("look", true, None);
                            self.ph_step = 9;
                            self.until = self.now + 1.5;
                        } else if self.now - self.tram_t0 < 0.3 {
                            self.say("Mafeesh tram delwa2ty, hastanna 3and el mo2af.", 4.0);
                        } else if let Some(x) = self.last_stop_x {
                            if (x - self.hw() - self.px).abs() > 6.0 {
                                self.move_to(x - self.hw(), 200.0);
                            } else {
                                self.set_anim("idle", true, None);
                            }
                        }
                    }
                }
            }
            1 => {
                // go to the stop and wait for the doors
                let Some(t) = st else {
                    if self.tram_lost == 0.0 {
                        self.tram_lost = self.now;
                    }
                    if self.now - self.tram_lost > 4.0 {
                        return self.end_tram();
                    }
                    return;
                };
                self.tram_lost = 0.0;
                if self.now > self.tram_deadline {
                    return self.end_tram();
                }
                self.last_stop_x = Some(t.stop_x);
                if t.phase == "doors_open" && t.door_open > 0.5 {
                    self.ph_step = 2;
                } else if !self.move_to(t.stop_x - self.hw(), 220.0) {
                } else {
                    self.facing = if t.x > self.px + self.hw() { 1 } else { -1 };
                    self.set_anim("idle", true, None);
                }
            }
            2 => {
                let Some(t) = st else {
                    if self.tram_lost == 0.0 {
                        self.tram_lost = self.now;
                    }
                    if self.now - self.tram_lost > 4.0 {
                        return self.end_tram();
                    }
                    return;
                };
                self.tram_lost = 0.0;
                if t.phase != "doors_open" {
                    return self.end_tram();
                }
                if self.move_to(t.door_x - self.hw(), 220.0) {
                    self.tram_board = t.stop_id;
                    self.snd.play("hello");
                    self.set_anim("sit", true, None);
                    let l = self.line("tram_board");
                    self.say(&l, 3.0);
                    self.tram_deadline = self.now + 120.0;
                    self.tram_moved = false;
                    self.ph_step = 3;
                }
            }
            3 => {
                // ride: stay glued to the door while the tram moves
                let Some(t) = st else { return self.hop_off() };
                let (lo, hi) = self.xrange();
                self.px = (t.door_x - self.hw()).clamp(lo, hi);
                if let Some(fy) = t.floor_y {
                    self.py = fy - self.foot();
                }
                if t.phase == "departing" || t.vx.abs() > 15.0 {
                    self.tram_moved = true;
                }
                let new_stop = t.stop_id != self.tram_board;
                let near_edge = self.px <= lo + 4.0 || self.px >= hi - 4.0;
                if new_stop || (self.tram_moved && near_edge) || self.now > self.tram_deadline {
                    self.hop_off();
                }
            }
            _ => {
                if self.now >= self.until {
                    self.end_tram();
                }
            }
        }
    }

    fn hop_off(&mut self) {
        if fastrand::bool() {
            self.facing = -self.facing;
        }
        self.vx = self.facing as f64 * 140.0 * self.k;
        self.vy = -420.0 * self.k;
        self.bounces = 0;
        self.surface = None;
        self.mode = Mode::Air;
        self.set_anim("jump", true, Some(1));
        let l = self.line("tram_off");
        self.say(&l, 3.0);
        self.feed.fast.store(false, Ordering::Relaxed);
        self.next_tram = self.now + 600.0 + fastrand::f64() * 600.0;
    }

    fn apply_wx(&mut self, w: weather::Wx) {
        let rain = self.wx_forced.unwrap_or(w.rain);
        let json = serde_json::json!({
            "ok": true, "time": w.time, "city": self.city, "lat": self.home.0, "lon": self.home.1,
            "weather_code": w.code, "desc": weather::desc(w.code), "temp_c": w.temp, "precipitation": w.precip,
            "rain": w.rain, "wind_kmh": w.wind, "gust_kmh": w.gust, "wind_dir": w.dir, "source": "open-meteo"
        });
        *self.shared.weather.lock().unwrap() = json.to_string();
        self.wx = Some(w.clone());
        if rain && !self.rain_mode {
            self.rain_mode = true;
            self.umb_held = true;
            let ro = self.rain_outfit.clone();
            if self.outfits.contains(&ro) && ro != self.outfit {
                self.swap_nosave = true;
                self.b_outfit_quiet(ro);
            }
            let t = self.line("rain_start");
            self.say(&t, 5.0);
        } else if !rain && self.rain_mode {
            self.rain_mode = false;
            self.umb_held = false;
            let base = self.base_outfit.clone();
            if base != self.outfit {
                self.swap_nosave = true;
                self.b_outfit_quiet(base);
            }
            let t = self.line("rain_end");
            self.say(&t, 4.0);
        } else if self.now >= self.next_temp_say && !self.rain_mode {
            let cat = if w.temp >= 33.0 { Some("hot") } else if w.temp <= 14.0 { Some("cold") } else if fastrand::f64() < 0.3 { Some("weather_ok") } else { None };
            if let Some(c) = cat {
                self.next_temp_say = self.now + 1800.0;
                let t = self.line(c);
                self.say(&t, 4.0);
            }
        }
    }

    fn b_outfit_quiet(&mut self, name: String) {
        let v = vec![Step::Sound("hello"), Step::Swap(name), Step::Play("happy", 1.0, true)];
        self.run_script(v);
    }

    fn publish_status(&mut self) {
        let acts: Vec<String> = ACTIONS.iter().map(|a| a.0.to_string()).collect();
        *self.shared.actions.lock().unwrap() = acts.clone();
        let st = serde_json::json!({
            "ok": true, "app": "OmarBuddy", "pid": std::process::id(), "port": ctrl::port(), "visible": !self.hidden,
            "outfit": self.outfit, "outfits": self.outfits, "size": "Small", "muted": !self.sound_on,
            "rain_mode": self.rain_mode, "umbrella": self.umb_held, "wind_kmh": self.wx.as_ref().map(|w| w.wind.round()).unwrap_or(0.0),
            "anim": self.anim, "pomodoro": self.pomo.as_ref().map(|p| serde_json::json!({"phase": if p.work_phase {"work"} else {"break"}, "left_s": (p.end - self.now).max(0.0) as i64, "n": p.n})), "timer_left_s": self.timer.as_ref().map(|t| (t.end - self.now).max(0.0) as i64), "timer_label": self.timer.as_ref().map(|t| t.label.clone()), "timer_paused": self.timer.as_ref().map(|t| t.paused.is_some()).unwrap_or(false) || self.pomo.as_ref().map(|p| p.paused.is_some()).unwrap_or(false),
            "follow": self.follow_on, "windows": self.windows_on, "talk": self.talk_on, "reminders": self.remind_on, "music": self.music_on_cfg,
            "music_playing": self.music.playing.load(Ordering::Relaxed), "ground": if self.ground_wall { "wallpaper" } else { "taskbar" }, "wallpaper_auto": false,
            "autostart": self.autostart, "actions": acts, "engine": "rust", "mode": format!("{:?}", self.mode), "px": self.px.round(), "py": self.py.round(), "step": self.ph_step, "facing": self.facing, "surface": self.surface.is_some(), "windows_found": self.wins.len()
        });
        *self.shared.status.lock().unwrap() = st.to_string();
    }

    fn run_cmd(&mut self, d: serde_json::Value) {
        let c = d["cmd"].as_str().unwrap_or("");
        let v = &d["value"];
        let truthy = |cur: bool| match v {
            serde_json::Value::Bool(b) => *b,
            serde_json::Value::String(s) if s != "toggle" => matches!(s.to_lowercase().as_str(), "1" | "true" | "on" | "yes"),
            _ => !cur,
        };
        match c {
            "show" | "start" => self.set_hidden(false),
            "hide" => self.set_hidden(true),
            "toggle" => self.set_hidden(!self.hidden),
            "quit" => unsafe {
                let _ = std::fs::write(user_dir().join("quit.flag"), "1");
                let _ = DestroyWindow(self.hwnd);
            },
            "outfit" => {
                let mut n = v.as_str().unwrap_or("").to_string();
                if n == "next" || n == "prev" {
                    let i = self.outfits.iter().position(|o| *o == self.outfit).unwrap_or(0) as i32;
                    let l = self.outfits.len() as i32;
                    n = self.outfits[((i + if n == "next" { 1 } else { -1 } + l) % l) as usize].clone();
                }
                if self.outfits.contains(&n) {
                    self.b_outfit(n);
                }
            }
            "mute" => {
                self.sound_on = !truthy(!self.sound_on);
                self.snd.enabled = self.sound_on;
                save_setting("sound", serde_json::Value::Bool(self.sound_on));
            }
            "say" => {
                let t: String = v.as_str().unwrap_or("").chars().take(170).collect();
                self.say(&t, 6.0);
            }
            "do" => {
                if !matches!(self.mode, Mode::Air | Mode::Drag) {
                    self.wake = true;
                    do_action(self, v.as_str().unwrap_or(""));
                }
            }
            "talk" => {
                self.talk_on = truthy(self.talk_on);
                save_setting("talk", serde_json::Value::Bool(self.talk_on));
            }
            "reminders" => {
                self.remind_on = truthy(self.remind_on);
                save_setting("reminders", serde_json::Value::Bool(self.remind_on));
            }
            "music" => {
                self.music_on_cfg = truthy(self.music_on_cfg);
                save_setting("music", serde_json::Value::Bool(self.music_on_cfg));
            }
            "weather" => {
                self.wx_forced = match v.as_str() {
                    Some("rain") => Some(true),
                    Some("clear") | Some("sun") => Some(false),
                    _ => None,
                };
                self.next_wx = 0.0;
                if let Some(w) = self.wx.clone() {
                    self.apply_wx(w);
                }
            }
            "pomodoro" => match v {
                serde_json::Value::String(t) if t == "stop" => self.cancel_timers(),
                serde_json::Value::String(t) if t == "pause" || t == "resume" => self.toggle_pause(Some(t == "pause")),
                serde_json::Value::Object(o) => {
                    let w = o.get("work").and_then(|x| x.as_f64()).unwrap_or(25.0);
                    let b = o.get("break").and_then(|x| x.as_f64()).unwrap_or(5.0);
                    self.start_pomodoro(w, b);
                }
                serde_json::Value::String(t) => {
                    if let Some((w, b)) = t.split_once('/') {
                        if let (Ok(w), Ok(b)) = (w.parse::<f64>(), b.parse::<f64>()) {
                            self.start_pomodoro(w, b);
                        }
                    }
                }
                _ => {}
            },
            "timer" => match v {
                serde_json::Value::String(t) if t == "stop" || t == "cancel" => self.cancel_timers(),
                serde_json::Value::String(t) if t == "pause" || t == "resume" => self.toggle_pause(Some(t == "pause")),
                serde_json::Value::Object(o) => {
                    let m = o.get("minutes").and_then(|x| x.as_f64()).unwrap_or(0.0);
                    let l = o.get("label").and_then(|x| x.as_str()).unwrap_or("");
                    if m > 0.0 { self.start_timer(m, &l.chars().take(40).collect::<String>()) } else { self.cancel_timers() }
                }
                other => {
                    let m = other.as_f64().or_else(|| other.as_str().and_then(|s| s.parse().ok())).unwrap_or(0.0);
                    if m > 0.0 { self.start_timer(m, "") } else { self.cancel_timers() }
                }
            },
            "follow" => {
                self.follow_on = truthy(self.follow_on);
                if !self.follow_on {
                    self.mode = Mode::Idle;
                    self.until = self.now;
                }
            }
            "windows" => {
                self.windows_on = false; // taskbar only
                save_setting("windows", serde_json::Value::Bool(self.windows_on));
                if !self.windows_on {
                    self.wins.clear();
                }
            }
            "autostart" => {
                let on = truthy(autostart_status());
                if on { install_autostart() } else { uninstall_autostart() }
            }
            "ground" => {
                let wall = false; // taskbar only
                self.ground_wall = wall;
                save_setting("ground", serde_json::Value::String(if wall { "wallpaper" } else { "taskbar" }.into()));
                if !matches!(self.mode, Mode::Drag) {
                    self.vy = 0.0;
                    self.mode = Mode::Air; // drop or lift to the new floor
                    self.set_anim("fall", true, None);
                }
            }
            "tram_ride" => {
                self.tram_on = truthy(self.tram_on);
                save_setting("tram_ride", serde_json::Value::Bool(self.tram_on));
            }
            "throw" => {
                // test aid: launch him sideways like a drag-and-release (value = vx in px/s)
                self.surface = None;
                self.vx = v.as_f64().unwrap_or(900.0);
                self.vy = -500.0;
                self.bounces = 0;
                self.mode = Mode::Air;
                self.set_anim("fall", true, None);
            }
            "dump" => {
                // test aid: save the buddy's own drawn frame (sprite only, over grey) to a PNG path
                if let Some(path) = v.as_str() {
                    let (bw, bh) = (self.bw as usize, self.bh as usize);
                    let buf = unsafe { std::slice::from_raw_parts(self.bits, bw * bh * 4) };
                    let mut rgb = Vec::with_capacity(bw * bh * 3);
                    for c in buf.chunks(4) {
                        let inv = 255 - c[3] as u32;
                        for i in [2usize, 1, 0] {
                            rgb.push((c[i] as u32 + 90 * inv / 255).min(255) as u8);
                        }
                    }
                    if let Ok(f) = std::fs::File::create(path) {
                        let mut e = png::Encoder::new(std::io::BufWriter::new(f), bw as u32, bh as u32);
                        e.set_color(png::ColorType::Rgb);
                        e.set_depth(png::BitDepth::Eight);
                        if let Ok(mut w) = e.write_header() {
                            let _ = w.write_image_data(&rgb);
                        }
                    }
                }
            }
            "recenter" => {
                self.px = (self.wa.left + self.wa.right) as f64 / 2.0 - self.hw();
            }
            _ => {}
        }
    }

    fn set_hidden(&mut self, h: bool) {
        self.hidden = h;
        unsafe {
            let _ = ShowWindow(self.hwnd, if h { SW_HIDE } else { SW_SHOWNOACTIVATE });
        }
        if !h {
            self.dirty = true;
            self.say("Rege3t!", 2.5);
        }
    }

    fn per_second(&mut self) {
        let now = self.now;
        let idle_ok = matches!(self.mode, Mode::Idle | Mode::Walk | Mode::Pause | Mode::Sit);
        self.update_timers();
        self.check_app_awareness();
        let fs = fullscreen_in_front();
        if fs != self.fs_paused {
            self.fs_paused = fs;
            unsafe {
                // a game or full-screen video is in front: wake up only once a second, draw nothing
                SetTimer(Some(self.hwnd), 1, if fs { 1000 } else { FRAME_MS }, None);
                if fs {
                    let _ = ShowWindow(self.hwnd, SW_HIDE);
                } else if !self.hidden {
                    let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                    self.dirty = true;
                }
            }
        }
        if self.now % 300.0 < 1.0 {
            self.autostart = autostart_status();
        }
        if self.remind_on {
            if now >= self.next_water {
                self.next_water = now + 45.0 * 60.0;
                if !self.focus_mode() {
                    let t = self.line("water");
                    self.queue_do(move |a| a.b_reminder(t, "wave", "coin"));
                }
            }
            if now >= self.next_break {
                self.next_break = now + 60.0 * 60.0;
                let t = self.line("break");
                self.queue_do(move |a| a.b_reminder(t, "yawn", "coin"));
            }
        }
        // ignored for a while: bored, then sad, then crying a little
        let ign = now - self.last_interact;
        if idle_ok {
            if ign > 420.0 && self.mood_stage < 1 {
                self.mood_stage = 1;
                self.b_mood("bored", 4.0, None);
            } else if ign > 1200.0 && self.mood_stage < 2 {
                self.mood_stage = 2;
                self.b_mood("sad", 4.5, None);
            } else if ign > 2400.0 && self.mood_stage < 3 {
                self.mood_stage = 3;
                self.b_mood("cry", 4.5, None);
            }
        }
        if self.talk_on && now >= self.next_joke && matches!(self.mode, Mode::Idle | Mode::Pause) && !self.focus_mode() && !self.umb_held {
            self.b_joke();
            return;
        }
        if self.talk_on && now >= self.next_talk && matches!(self.mode, Mode::Idle | Mode::Pause) {
            self.next_talk = now + 45.0 + fastrand::f64() * 65.0;
            self.b_say(None);
        }
    }

    fn start_dance(&mut self, secs: f64) {
        self.dance_music = false;
        self.set_anim("dance", true, None);
        self.move_end = self.now + 2.6 + fastrand::f64() * 1.9;
        self.go(Mode::Dance, secs);
    }

    fn tick(&mut self) {
        let t = self.t0.elapsed().as_secs_f64();
        self.dt = (t - self.last).clamp(0.001, 0.1);
        self.last = t;
        self.now = t;

        // work area (taskbar can move)
        let mut r = RECT::default();
        unsafe {
            let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as *mut c_void), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
        }
        self.wa = r;

        // music: hop on beats, dance when it starts
        let on = self.music_on();
        if on && self.music.beat.swap(false, Ordering::Relaxed) && self.mode != Mode::Air && self.mode != Mode::Drag {
            self.bob = 1.0;
        } else {
            self.bob = (self.bob - self.dt * 6.5).max(0.0);
        }
        if on && !self.music_was
            && matches!(self.mode, Mode::Idle | Mode::Walk | Mode::Pause | Mode::Sit | Mode::Wave)
        {
            let l = MUSIC_LINES[fastrand::usize(..MUSIC_LINES.len())];
            self.say(l, 3.2);
            self.start_dance(9.0 + fastrand::f64() * 7.0);
            self.dance_music = true;
            self.next_groove = self.now + (self.until - self.now) + 8.0 + fastrand::f64() * 12.0;
        }
        else if on && self.now >= self.next_groove && matches!(self.mode, Mode::Idle | Mode::Walk | Mode::Sit | Mode::Pause) {
            self.start_dance(9.0 + fastrand::f64() * 7.0);
            self.dance_music = true;
            self.next_groove = self.now + (self.until - self.now) + 8.0 + fastrand::f64() * 12.0;
        }
        self.music_was = on;
        if !on {
            self.music.beat.store(false, Ordering::Relaxed);
        }

        if self.windows_on && self.now >= self.next_win {
            self.next_win = self.now + 0.5;
            self.refresh_windows();
        }
        if !matches!(self.mode, Mode::Air | Mode::Drag) {
            self.follow_surface();
        }
        if self.follow_on && matches!(self.mode, Mode::Idle | Mode::Pause | Mode::Wave | Mode::Walk) {
            self.follow_cursor();
        }
        if !self.queue.is_empty() && matches!(self.mode, Mode::Idle | Mode::Walk | Mode::Pause | Mode::Sit | Mode::Wave) {
            let f = self.queue.remove(0);
            f(self);
        }
        match self.mode {
            Mode::Air => self.physics(),
            Mode::Drag => self.set_anim("drag", true, None),
            Mode::Walk => {
                let dx = self.tx - self.px;
                let run_in = (0.3 + (self.now - self.walk_t0) / 0.5).min(1.0);
                let run_out = (0.3 + dx.abs() / (self.wsp * 0.55 + 1.0)).min(1.0);
                let v = self.wsp * run_in.min(run_out);
                if dx.abs() <= v * self.dt * 1.5 + 1.0 {
                    self.px = self.tx;
                    if self.walk_after == 3 {
                        self.walk_after = 0;
                        self.begin_climb();
                    } else if self.walk_after == 1 {
                        self.walk_after = 0;
                        self.do_jump();
                    } else if self.walk_after == 2 {
                        self.walk_after = 0;
                        // step off the edge: the surface check below makes him fall
                        self.surface = None;
                        self.mode = Mode::Air;
                        self.vy = 0.0;
                        self.vx = self.facing as f64 * 30.0 * self.k;
                        self.set_anim("fall", true, None);
                    } else if self.now >= self.walk_end {
                        self.set_anim("idle", true, None);
                        self.go(Mode::Idle, 0.4 + fastrand::f64() * 1.4);
                    } else if fastrand::f64() < 0.35 {
                        self.set_anim(if fastrand::bool() { "look" } else { "idle" }, true, None);
                        self.go(Mode::Pause, 0.8 + fastrand::f64() * 1.6);
                    } else {
                        self.pick_target();
                    }
                } else {
                    self.facing = if dx > 0.0 { 1 } else { -1 };
                    self.px += self.facing as f64 * v * self.dt;
                    self.rate = (v / self.k / 75.0).clamp(0.6, 1.5);
                }
            }
            Mode::Pause => {
                if self.now >= self.until {
                    self.pick_target();
                    self.mode = Mode::Walk;
                }
            }
            Mode::SitDown => {
                if self.now >= self.until {
                    let l = "a777...elshay da mazag";
                    self.say(l, 4.2);
                    self.set_anim("sit_tea", true, None);
                    self.go(Mode::TeaSip, 4.2);
                }
            }
            Mode::TeaSip => {
                if self.now >= self.until {
                    self.set_anim("sit", true, None);
                    self.go(Mode::TeaRest, 55.8);
                }
            }
            Mode::TeaRest => {
                if self.now >= self.until {
                    self.set_anim("sit_up", false, None);
                    self.go(Mode::SitUp, 0.48);
                }
            }
            Mode::Dance => {
                if self.now >= self.move_end {
                    let cur = self.anim.clone();
                    let opts: Vec<&str> = DANCES.iter().copied().filter(|d| *d != cur).collect();
                    let m = opts[fastrand::usize(..opts.len())];
                    self.set_anim(m, true, None);
                    self.move_end = self.now + 2.6 + fastrand::f64() * 1.9;
                }
                if self.now >= self.until || (self.dance_music && !self.music_on()) {
                    self.set_anim("idle", true, None);
                    self.go(Mode::Idle, 0.3);
                }
            }
            Mode::Land => {
                if self.now >= self.until {
                    self.set_anim("idle", true, None);
                    self.go(Mode::Idle, 0.4 + fastrand::f64() * 1.2);
                }
            }
            Mode::Script => self.step_script(),
            Mode::Climb => self.tick_climb(),
            Mode::Peek => self.tick_peek(),
            Mode::Tram => self.tick_tram(),
            Mode::Idle | Mode::Sit | Mode::Wave | Mode::SitUp => {
                if self.now >= self.until {
                    self.pick();
                }
            }
        }
        while let Ok(m) = self.rx.try_recv() {
            match m {
                ctrl::Msg::Cmd(d) => self.run_cmd(d),
                ctrl::Msg::Wx(w) => self.apply_wx(w),
            }
        }
        if self.now >= self.next_wx || self.shared.refresh_wx.swap(false, Ordering::Relaxed) {
            self.next_wx = self.now + 600.0;
            let (lat, lon) = self.home;
            let tx = self.msg_tx.clone();
            std::thread::spawn(move || {
                if let Some(w) = weather::fetch(lat, lon) {
                    let _ = tx.send(ctrl::Msg::Wx(w));
                }
            });
        }
        if self.now >= self.next_second {
            self.next_second = self.now + 1.0;
            self.per_second();
            self.publish_status();
        }
        // keep the figure on screen
        let (lo, hi) = self.xrange();
        if !matches!(self.mode, Mode::Drag | Mode::Air | Mode::Peek) {
            self.px = self.px.clamp(lo, hi);
        }
        if let Some((_, until)) = &self.bubble {
            if self.now >= *until {
                self.bubble = None;
                self.dirty = true;
            }
        }
        self.advance();
        if self.hidden || self.fs_paused {
            return;
        }
        if self.bob > 0.0 || self.dirty || self.mode == Mode::Air || self.mode == Mode::Drag || self.moved() {
            self.render();
        }
    }

    fn moved(&self) -> bool {
        let n = (self.px.round() as i32, self.py.round() as i32);
        n != self.hidden_pos
    }

    fn physics(&mut self) {
        let g = 2400.0 * self.k;
        let old_foot = self.py + self.foot();
        self.vy += g * self.dt;
        self.px += self.vx * self.dt;
        self.py += self.vy * self.dt;
        let new_foot = self.py + self.foot();
        let cx = self.px + self.hw();
        let (xlo, xhi) = self.xrange(); // whole body stays on screen
        if self.px < xlo {
            self.px = xlo;
            self.vx = self.vx.abs() * 0.5;
        } else if self.px > xhi {
            self.px = xhi;
            self.vx = -self.vx.abs() * 0.5;
        }
        let top = self.wa.top as f64 - self.art.frame_h as f64;
        if self.py < top {
            self.py = top;
            self.vy = self.vy.abs() * 0.3;
        }
        let mut land_y = None;
        let mut land_win = None;
        if self.vy > 0.0 {
            if new_foot >= self.floor() {
                land_y = Some(self.floor());
            }
            if self.windows_on {
                for w in &self.wins {
                    let y = w.t;
                    let s = self.art.frame_h as f64;
                    if old_foot <= y + 3.0 && new_foot >= y && land_y.map(|ly| y < ly).unwrap_or(true)
                        && w.segs.iter().any(|&(a, b)| a + s * 0.2 <= cx && cx <= b - s * 0.2)
                    {
                        land_y = Some(y);
                        land_win = Some((w.hwnd, w.l));
                    }
                }
            }
        }
        if let Some(gy) = land_y {
            self.py = gy - self.foot();
            let impact = self.vy;
            if impact > 520.0 * self.k && self.bounces < 2 {
                self.vy = -impact * 0.38;
                self.vx *= 0.7;
                self.bounces += 1;
            } else {
                self.vx = 0.0;
                self.vy = 0.0;
                self.bounces = 0;
                match land_win {
                    Some((h, l)) => {
                        self.surface = Some(h);
                        self.surf_l = l;
                    }
                    None => self.surface = None,
                }
                self.snd.play("land");
                self.set_anim("land", false, None);
                self.go(Mode::Land, 0.35);
            }
        } else if self.vy > 0.0 {
            self.set_anim("fall", true, None);
        } else {
            self.set_anim("jump", true, Some(1));
        }
    }

    fn settle_on_floor(&mut self) {
        if !matches!(self.mode, Mode::Air | Mode::Drag | Mode::Climb | Mode::Tram) {
            self.py = self.ground_y() - self.foot();
        }
    }

    // ---- drawing
    fn render(&mut self) {
        self.settle_on_floor();
        self.dirty = false;
        let (bw, bh) = (self.bw as usize, self.bh as usize);
        let buf = unsafe { std::slice::from_raw_parts_mut(self.bits, bw * bh * 4) };
        buf.fill(0);

        let fw = self.art.frame_w;
        let sx = (self.bw - fw) / 2;
        if let Some(a) = self.art.anims.get(&self.anim) {
            if let Some(sh) = self.art.sheets.get(&a.group) {
                let i = self.fi.min(a.rects.len() - 1);
                let [_, _, w, h, ox, oy] = a.rects[i];
                let [gx, gy] = a.gpos[i];
                let mirror = self.facing < 0;
                let dx0 = if mirror { sx + fw - ox - w } else { sx + ox };
                let dy0 = BUBBLE_H + oy;
                for row in 0..h {
                    let dy = dy0 + row;
                    if dy < 0 || dy >= self.bh {
                        continue;
                    }
                    let src = ((gy + row) as usize * sh.w + gx as usize) * 4;
                    for col in 0..w {
                        let dx = dx0 + col;
                        if dx < 0 || dx >= self.bw {
                            continue;
                        }
                        let sc = if mirror { w - 1 - col } else { col };
                        let s = src + sc as usize * 4;
                        let d = (dy as usize * bw + dx as usize) * 4;
                        buf[d..d + 4].copy_from_slice(&sh.px[s..s + 4]);
                    }
                }
            }
        }
        if !self.status_text.is_empty() {
            let t = self.status_text.clone();
            self.draw_box(&t, 6, 13, false);
        }
        if let Some((text, _)) = self.bubble.clone() {
            self.draw_bubble(&text);
        }

        let bob = (self.bob * 7.0 * self.k) as i32;
        let x = self.px.round() as i32 - sx;
        let y = self.py.round() as i32 - BUBBLE_H - bob;
        self.hidden_pos = (self.px.round() as i32, self.py.round() as i32);
        let nz = buf.chunks(4).filter(|c| c[3] != 0).count();
        unsafe {
            let screen = GetDC(None);
            let pt = POINT { x, y };
            let size = SIZE { cx: self.bw, cy: self.bh };
            let src = POINT { x: 0, y: 0 };
            let bf = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
            let r = UpdateLayeredWindow(self.hwnd, Some(screen), Some(&pt), Some(&size), Some(self.dc), Some(&src), COLORREF(0), Some(&bf), ULW_ALPHA);
            if self.now < 3.0 || r.is_err() {
                dbg(&format!("ulw {:?} at {},{} size {}x{} anim {} fi {} sheets {} nz {}", r, x, y, self.bw, self.bh, self.anim, self.fi, self.art.sheets.len(), nz));
            }
            ReleaseDC(None, screen);
        }
    }

    /// Speech bubble: drawn with GDI on a magenta key background, then copied in with full alpha.
    fn draw_bubble(&mut self, text: &str) {
        let lift = if self.status_text.is_empty() { 0 } else { 30 };
        self.draw_box(text, 14 + lift, 16, true);
    }

    fn draw_box(&mut self, text: &str, bottom: i32, fh: i32, tail_on: bool) {
        unsafe {
            let screen = GetDC(None);
            let mdc = CreateCompatibleDC(Some(screen));
            let (bw, bh) = (self.bw, BUBBLE_H);
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: bw,
                    biHeight: -bh,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: 0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut p: *mut c_void = std::ptr::null_mut();
            let Ok(bmp) = CreateDIBSection(Some(mdc), &bi, DIB_RGB_COLORS, &mut p, None, 0) else {
                let _ = DeleteDC(mdc);
                ReleaseDC(None, screen);
                return;
            };
            let old = SelectObject(mdc, bmp.into());
            let key = COLORREF(0x00FF00FF);
            let kb = CreateSolidBrush(key);
            FillRect(mdc, &RECT { left: 0, top: 0, right: bw, bottom: bh }, kb);
            let _ = DeleteObject(kb.into());

            let font = CreateFontW(-fh, 0, 0, 0, 500, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0, w!("Segoe UI"));
            let of = SelectObject(mdc, font.into());
            let mut wt: Vec<u16> = text.encode_utf16().collect();
            let mut tr = RECT { left: 0, top: 0, right: bw - 50, bottom: 0 };
            DrawTextW(mdc, &mut wt, &mut tr, DT_CALCRECT | DT_WORDBREAK | DT_CENTER);
            let (tw, th) = (tr.right - tr.left, tr.bottom - tr.top);
            let pad = 9;
            let bx0 = (bw - tw) / 2 - pad;
            let by1 = bh - bottom;
            let by0 = by1 - th - 2 * pad;
            let white = CreateSolidBrush(COLORREF(0x00141010)); // near-black fill
            let pen = CreatePen(PS_SOLID, 2, COLORREF(0x00D2C8C8)); // light edge so it shows on dark backgrounds
            let ob = SelectObject(mdc, white.into());
            let op = SelectObject(mdc, pen.into());
            let _ = RoundRect(mdc, bx0, by0, bx0 + tw + 2 * pad, by1, 14, 14);
            let tail = [POINT { x: bw / 2 - 6, y: by1 - 1 }, POINT { x: bw / 2 + 6, y: by1 - 1 }, POINT { x: bw / 2, y: bh - 3 }];
            if tail_on {
                let _ = Polygon(mdc, &tail);
            }
            SelectObject(mdc, ob);
            SelectObject(mdc, op);
            SetBkMode(mdc, TRANSPARENT);
            SetTextColor(mdc, COLORREF(0x00F5F5F5));
            let mut r = RECT { left: bx0 + pad, top: by0 + pad, right: bx0 + pad + tw, bottom: by0 + pad + th };
            DrawTextW(mdc, &mut wt, &mut r, DT_WORDBREAK | DT_CENTER);

            let src = std::slice::from_raw_parts(p as *const u8, (bw * bh * 4) as usize);
            let dst = std::slice::from_raw_parts_mut(self.bits, (self.bw * self.bh * 4) as usize);
            for i in 0..(bw * bh) as usize {
                let (b, g, r) = (src[i * 4], src[i * 4 + 1], src[i * 4 + 2]);
                if !(r == 255 && g == 0 && b == 255) {
                    // only draw where the sprite has not already painted
                    if dst[i * 4 + 3] == 0 {
                        dst[i * 4] = b;
                        dst[i * 4 + 1] = g;
                        dst[i * 4 + 2] = r;
                        dst[i * 4 + 3] = 255;
                    }
                }
            }
            SelectObject(mdc, of);
            let _ = DeleteObject(font.into());
            let _ = DeleteObject(white.into());
            let _ = DeleteObject(pen.into());
            SelectObject(mdc, old);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mdc);
            ReleaseDC(None, screen);
        }
    }

    // ---- mouse
    fn on_down(&mut self, sx: i32, sy: i32) {
        self.press = Some((sx, sy, sx as f64 - self.px, sy as f64 - self.py, false));
        self.samples.clear();
    }

    fn on_move(&mut self, sx: i32, sy: i32) {
        let Some(mut p) = self.press else { return };
        if !p.4 {
            if (sx - p.0).abs() + (sy - p.1).abs() < 7 {
                return;
            }
            p.4 = true;
            self.mode = Mode::Drag;
            self.bubble = None;
            self.snd.play("grab");
            self.last_interact = self.now;
            self.mood_stage = 0;
            self.set_anim("drag", true, None);
        }
        self.press = Some(p);
        self.px = sx as f64 - p.2;
        self.py = sy as f64 - p.3;
        self.samples.push((self.now, self.px, self.py));
        self.samples.retain(|s| self.now - s.0 < 0.25);
        self.render();
    }

    fn on_up(&mut self) {
        let Some(p) = self.press.take() else { return };
        if p.4 {
            let recent: Vec<_> = self.samples.iter().filter(|s| self.now - s.0 < 0.12).collect();
            let (mut vx, mut vy) = (0.0, 0.0);
            if recent.len() >= 2 {
                let (a, b) = (recent[0], recent[recent.len() - 1]);
                let dt = (b.0 - a.0).max(0.02);
                vx = (b.1 - a.1) / dt;
                vy = (b.2 - a.2) / dt;
            }
            let cap = 1700.0 * self.k;
            self.vx = vx.clamp(-cap, cap);
            self.vy = vy.clamp(-cap, cap);
            self.bounces = 0;
            self.surface = None;
            self.mode = Mode::Air;
            self.set_anim("fall", true, None);
        } else {
            self.last_interact = self.now;
            self.mood_stage = 0;
            self.snd.play("click");
            if self.mode == Mode::Script && self.anim == "sleep" {
                self.wake = true;
                return;
            }
            let now = self.now;
            self.clicks.retain(|t| now - t < 2.5);
            self.clicks.push(now);
            if self.clicks.len() >= 5 {
                self.clicks.clear();
                return self.b_annoyed();
            }
            let l = self.line("click");
            self.say(&l, 2.5);
            self.set_anim("wave", true, None);
            self.go(Mode::Wave, 2.4);
        }
    }
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

fn cursor() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

const ID_MUSIC: usize = 4;
const ID_QUIT: usize = 5;
const ID_TALK: usize = 6;
const ID_SOUND: usize = 7;
const ID_REMIND: usize = 8;
const ID_APPR: usize = 9;
const ID_FOLLOW: usize = 11;
const ID_WINS: usize = 12;
const ID_AUTO: usize = 13;
const ACTIONS: &[(&str, &str)] = &[
    ("dance", "Dance"), ("tea", "Sit and drink tea"), ("wave", "Wave"), ("guitar", "Play guitar"), ("pushup", "Push-ups"),
    ("kick", "Kick the ball"), ("phone", "Scroll phone"), ("coffee", "Coffee break"), ("yawn", "Yawn"), ("sleep", "Take a nap"),
    ("love", "Show love"), ("cheer", "Cheer"), ("tram", "Ride the tram"), ("climb", "Climb the wall"), ("peek", "Peek-a-boo"), ("leap", "Hop on window"),
    ("jump", "Jump"), ("joke", "Tell a joke"), ("say", "Say something"), ("happy", "Happy"), ("excited", "Excited"), ("sad", "Sad"),
    ("cry", "Cry"), ("angry", "Angry"), ("bored", "Bored"), ("laugh", "Laugh"), ("sleepy", "Sleepy"),
];

fn do_action(a: &mut App, name: &str) {
    match name {
        "dance" => a.start_dance(4.4 + fastrand::f64()),
        "tea" => a.start_tea(),
        "wave" => {
            a.set_anim("wave", true, None);
            a.go(Mode::Wave, 2.4);
        }
        "guitar" => a.b_guitar(),
        "pushup" => a.b_pushup(),
        "kick" => a.b_kick(),
        "phone" => a.b_phone(),
        "coffee" => a.b_coffee(),
        "yawn" => a.b_yawn(),
        "sleep" => a.b_sleep(90.0 + fastrand::f64() * 90.0),
        "love" => a.b_love(),
        "cheer" => a.b_cheer(None),
        "tram" => a.start_tram(true),
        "climb" => a.start_climb(),
        "peek" => a.start_peek(),
        "leap" => {
            if !a.start_leap() {
                a.b_say(Some("Mafeesh window a-leap 3aleiha".into()));
            }
        }
        "jump" => {
            a.vy = -820.0 * a.k;
            a.vx = [-1.0, 0.0, 1.0][fastrand::usize(..3)] * 90.0 * a.k;
            a.surface = None;
            a.bounces = 0;
            a.mode = Mode::Air;
            a.snd.play("jump");
            a.set_anim("jump", true, Some(1));
        }
        "joke" => a.b_joke(),
        "say" => a.b_say(None),
        "happy" => a.b_mood("happy", 3.0, None),
        "excited" => a.b_mood("excited", 3.0, None),
        "sad" => a.b_mood("sad", 3.5, None),
        "cry" => a.b_mood("cry", 3.5, None),
        "angry" => a.b_mood("angry", 3.0, None),
        "bored" => a.b_mood("bored", 3.5, None),
        "sleepy" => a.b_mood("sleepy", 3.0, None),
        "laugh" => a.b_mood("laugh", 3.0, None),
        _ => {}
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn show_menu(hwnd: HWND) {
    let Some((music, talk, snd, rem, outfits, cur, running, paused, appr, foll, winsl, autos)) = with_app(|a| {
        (a.music_on_cfg, a.talk_on, a.sound_on, a.remind_on, a.outfits.clone(), a.outfit.clone(),
         a.timer.is_some() || a.pomo.is_some(),
         a.timer.as_ref().map(|t| t.paused.is_some()).unwrap_or(false) || a.pomo.as_ref().map(|p| p.paused.is_some()).unwrap_or(false),
         a.app_react_on, a.follow_on, a.windows_on, a.autostart)
    })
    else {
        return;
    };
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let Ok(make) = CreatePopupMenu() else { return };
        let Ok(oms) = CreatePopupMenu() else { return };
        if let Some(name) = with_app(|a| a.ph.name.clone()) {
            let w = wide(&name);
            let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, PCWSTR(w.as_ptr()));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        }
        for (i, (_, label)) in ACTIONS.iter().enumerate() {
            let w = wide(label);
            let _ = AppendMenuW(make, MF_STRING, 100 + i, PCWSTR(w.as_ptr()));
        }
        for (i, o) in outfits.iter().enumerate() {
            let w = wide(o);
            let f = if *o == cur { MF_STRING | MF_CHECKED } else { MF_STRING };
            let _ = AppendMenuW(oms, f, 200 + i, PCWSTR(w.as_ptr()));
        }
        let _ = AppendMenuW(menu, MF_POPUP, make.0 as usize, w!("Make him..."));
        let _ = AppendMenuW(menu, MF_POPUP, oms.0 as usize, w!("Outfit"));
        let Ok(tm) = CreatePopupMenu() else { return };
        for (i, m) in [5, 10, 15, 25, 45, 60].iter().enumerate() {
            let w = wide(&format!("{} minutes", m));
            let _ = AppendMenuW(tm, MF_STRING, 300 + i, PCWSTR(w.as_ptr()));
        }
        let _ = AppendMenuW(tm, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(tm, MF_STRING, 310, w!("Pomodoro 25 / 5"));
        let _ = AppendMenuW(tm, MF_STRING, 311, w!("Pomodoro 50 / 10"));
        if running {
            let _ = AppendMenuW(tm, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(tm, MF_STRING, 320, if paused { w!("Resume") } else { w!("Pause") });
            let _ = AppendMenuW(tm, MF_STRING, 321, w!("Stop"));
        }
        let _ = AppendMenuW(menu, MF_POPUP, tm.0 as usize, w!("Timer and Pomodoro"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let chk = |b: bool| if b { MF_STRING | MF_CHECKED } else { MF_STRING };
        let _ = AppendMenuW(menu, chk(music), ID_MUSIC, w!("Dance to music"));
        let _ = AppendMenuW(menu, chk(talk), ID_TALK, w!("Random speech bubbles"));
        let _ = AppendMenuW(menu, chk(snd), ID_SOUND, w!("Sound effects"));
        let _ = AppendMenuW(menu, chk(rem), ID_REMIND, w!("Water / break reminders"));
        let _ = AppendMenuW(menu, chk(appr), ID_APPR, w!("App reactions"));
        let _ = AppendMenuW(menu, chk(foll), ID_FOLLOW, w!("Follow my cursor"));
        let _ = AppendMenuW(menu, chk(winsl), ID_WINS, w!("Sit on windows"));
        let _ = AppendMenuW(menu, chk(autos), ID_AUTO, w!("Start with Windows"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, ID_QUIT, w!("Quit"));
        let (x, y) = cursor();
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_BOTTOMALIGN, x, y, Some(0), hwnd, None);
        let _ = DestroyMenu(menu);
        let c = cmd.0 as usize;
        match c {
            ID_AUTO => {
                with_app(|a| a.run_cmd(serde_json::json!({"cmd": "autostart"})));
            }
            ID_FOLLOW => {
                with_app(|a| a.run_cmd(serde_json::json!({"cmd": "follow"})));
            }
            ID_WINS => {
                with_app(|a| a.run_cmd(serde_json::json!({"cmd": "windows"})));
            }
            ID_APPR => {
                with_app(|a| {
                    a.app_react_on = !a.app_react_on;
                    save_setting("app_react", serde_json::Value::Bool(a.app_react_on));
                });
            }
            300..=305 => {
                with_app(|a| a.start_timer([5.0, 10.0, 15.0, 25.0, 45.0, 60.0][c - 300], ""));
            }
            310 => {
                with_app(|a| a.start_pomodoro(25.0, 5.0));
            }
            311 => {
                with_app(|a| a.start_pomodoro(50.0, 10.0));
            }
            320 => {
                with_app(|a| a.toggle_pause(None));
            }
            321 => {
                with_app(|a| a.cancel_timers());
            }
            ID_MUSIC | ID_TALK | ID_SOUND | ID_REMIND => {
                with_app(|a| {
                    let (key, v) = match c {
                        ID_MUSIC => ("music", &mut a.music_on_cfg),
                        ID_TALK => ("talk", &mut a.talk_on),
                        ID_SOUND => ("sound", &mut a.sound_on),
                        _ => ("reminders", &mut a.remind_on),
                    };
                    *v = !*v;
                    let nv = *v;
                    save_setting(key, serde_json::Value::Bool(nv));
                    a.snd.enabled = a.sound_on;
                });
            }
            ID_QUIT => {
                let _ = std::fs::create_dir_all(user_dir());
                let _ = std::fs::write(user_dir().join("quit.flag"), "1");
                let _ = DestroyWindow(hwnd);
            }
            100..=199 => {
                with_app(|a| do_action(a, ACTIONS[c - 100].0));
            }
            200..=299 => {
                with_app(|a| {
                    if let Some(n) = a.outfits.get(c - 200).cloned() {
                        a.b_outfit(n);
                    }
                });
            }
            _ => {}
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            with_app(|a| a.tick());
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let (x, y) = cursor();
            with_app(|a| a.on_down(x, y));
            unsafe {
                SetCapture(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if wp.0 & 1 != 0 {
                let (x, y) = cursor();
                with_app(|a| a.on_move(x, y));
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            unsafe {
                let _ = ReleaseCapture();
            }
            with_app(|a| a.on_up());
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            show_menu(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

fn foreground_info() -> Option<(String, String, bool)> {
    use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION};
    unsafe {
        let h = GetForegroundWindow();
        if h.0.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == std::process::id() {
            return None;
        }
        let ph = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut n = 1024u32;
        let ok = QueryFullProcessImageNameW(ph, PROCESS_NAME_FORMAT(0), windows::core::PWSTR(buf.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(ph);
        if !ok {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..n as usize]).to_lowercase();
        let exe = Path::new(&path).file_stem()?.to_string_lossy().to_string();
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        let full = r.left <= 0 && r.top <= 0 && r.right >= GetSystemMetrics(SM_CXSCREEN) && r.bottom >= GetSystemMetrics(SM_CYSCREEN);
        Some((exe, path, full))
    }
}

fn local_hour() -> u32 {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    unsafe { GetLocalTime().wHour as u32 }
}

fn char_json(art_dir: &Path) -> serde_json::Value {
    let user = PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("OmarBuddy").join("character.json");
    for p in [user, art_dir.join("..").join("..").join("character.json")] {
        if let Some(v) = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) {
            return v;
        }
    }
    serde_json::json!({})
}

fn outfit_names(art_dir: &Path) -> Vec<String> {
    char_json(art_dir)["outfits"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default()
}

fn user_dir() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("OmarBuddy")
}

fn hidden(cmd: &mut std::process::Command) -> Option<std::process::Output> {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000).output().ok()
}

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const TASK: &str = "OmarBuddyWatchdog";

/// Start with Windows: a login entry plus a 5-minute watchdog (`--ensure`), like the Python supervisor did.
fn install_autostart() {
    let exe = std::env::current_exe().unwrap_or_default();
    let exe = exe.to_string_lossy().to_string();
    let _ = std::fs::create_dir_all(user_dir());
    let _ = std::fs::remove_file(user_dir().join("quit.flag"));
    let _ = std::fs::remove_file(user_dir().join("autostart_off"));
    hidden(std::process::Command::new("reg").args(["add", RUN_KEY, "/v", "OmarBuddy", "/t", "REG_SZ", "/d", &format!("\"{}\"", exe), "/f"]));
    hidden(std::process::Command::new("schtasks").args(["/Create", "/F", "/SC", "MINUTE", "/MO", "5", "/TN", TASK, "/TR", &format!("\"{}\" --ensure", exe)]));
}

fn uninstall_autostart() {
    let _ = std::fs::create_dir_all(user_dir());
    let _ = std::fs::write(user_dir().join("autostart_off"), "1");
    hidden(std::process::Command::new("reg").args(["delete", RUN_KEY, "/v", "OmarBuddy", "/f"]));
    hidden(std::process::Command::new("schtasks").args(["/Delete", "/F", "/TN", TASK]));
}

fn autostart_status() -> bool {
    hidden(std::process::Command::new("reg").args(["query", RUN_KEY, "/v", "OmarBuddy"])).map(|o| o.status.success()).unwrap_or(false)
}

/// Ask a running buddy to quit through the control API.
fn stop_running() {
    use std::io::Write;
    if let Ok(mut c) = std::net::TcpStream::connect(("127.0.0.1", ctrl::port())) {
        let body = r#"{"cmd":"quit"}"#;
        let _ = write!(c, "POST /cmd HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
        let _ = c.flush();
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}

fn fullscreen_in_front() -> bool {
    foreground_info().map(|(e, _, f)| f && e != "explorer" && e != "searchhost" && e != "shellexperiencehost").unwrap_or(false)
}

fn dbg(m: &str) {
    if std::env::var("BAHEEG_LOG").is_ok() {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::var("BAHEEG_LOG").unwrap()) {
            let _ = writeln!(f, "{}", m);
        }
    }
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwareness(PROCESS_PER_MONITOR_DPI_AWARE);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--install-autostart") => return install_autostart(),
        Some("--uninstall-autostart") => return uninstall_autostart(),
        Some("--stop") => {
            let _ = std::fs::create_dir_all(user_dir());
            let _ = std::fs::write(user_dir().join("quit.flag"), "1");
            return stop_running();
        }
        Some("--ensure") => {
            if user_dir().join("quit.flag").exists() || user_dir().join("autostart_off").exists() {
                return;
            }
        }
        _ => {
            let _ = std::fs::remove_file(user_dir().join("quit.flag")); // a normal start clears "stay quit"
        }
    }
    // one buddy at a time; taken after the commands above, so --stop and the autostart switches work while he runs
    let test = std::env::var("BAHEEG_TEST").is_ok(); // headless test run: no window shown, no single-instance lock
    let _lock = match std::net::TcpListener::bind(if test { "127.0.0.1:0" } else { "127.0.0.1:47831" }) {
        Ok(l) => l,
        Err(_) => std::process::exit(2),
    };
    dbg("start");
    let settings = read_settings();
    let Some(art_dir) = find_art() else { std::process::exit(3) };
    // the outfit last picked, else character.json's default, else the first one: any of them may have been removed
    let names = outfit_names(&art_dir);
    let cj0 = char_json(&art_dir);
    let outfit = [settings["outfit"].as_str(), cj0["default_outfit"].as_str()].into_iter().flatten()
        .find(|o| names.iter().any(|n| n == o)).map(str::to_string)
        .or_else(|| names.first().cloned()).unwrap_or_else(|| "Blue Shirt".into());
    let char_name = char_json(&art_dir)["name"].as_str().unwrap_or("Buddy").to_string();
    let Some(mut art) = Art::load(&art_dir, &outfit) else { std::process::exit(4) };
    dbg("art loaded");
    art.ensure("core");
    dbg("core ensured");
    let (fw, fh) = (art.frame_w, art.frame_h);
    let bw = fw + BUBBLE_PAD_W;
    let bh = BUBBLE_H + fh;

    unsafe {
        let hinst = GetModuleHandleW(None).unwrap();
        let class = w!("BaheegRustBuddy");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        dbg("pre-register");
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("Buddy"),
            WS_POPUP,
            0,
            0,
            bw,
            bh,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .unwrap();

        dbg("window created");
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: bw,
                biHeight: -bh,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: 0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
        SelectObject(dc, bmp.into());
        ReleaseDC(None, screen);

        let mut wa = RECT::default();
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut wa as *mut _ as *mut c_void), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));

        let music_cfg = settings["music"].as_bool().unwrap_or(true);
        let shared = music::start();
        let k = fh as f64 / 142.0;
        let (tx, rx) = std::sync::mpsc::channel::<ctrl::Msg>();
        let shared_ctrl = Arc::new(ctrl::Shared::default());
        let cj = char_json(&art_dir);
        ctrl::start(shared_ctrl.clone(), tx.clone());
        let mut app = App {
            hwnd,
            art,
            bw,
            bh,
            dc,
            bits: bits as *mut u8,
            t0: Instant::now(),
            last: 0.0,
            now: 0.0,
            dt: 0.03,
            k,
            wa,
            px: wa.left as f64 + 100.0 + fastrand::f64() * (wa.right - wa.left - 400).max(1) as f64,
            py: wa.bottom as f64 - 400.0,
            vx: 0.0,
            vy: 0.0,
            facing: 1,
            bounces: 0,
            anim: String::new(),
            fi: 0,
            ft: 0.0,
            lp: true,
            fixed: None,
            rate: 1.0,
            done: false,
            mode: Mode::Air,
            until: 0.0,
            tx: 0.0,
            wsp: 70.0 * k,
            walk_t0: 0.0,
            walk_end: 0.0,
            last_tea: 0.0,
            next_say: 0.0,
            dance_music: false,
            move_end: 0.0,
            ph: phrases::Phrases::new(&char_name, &[art_dir.join("..").join("..").join("phrases.txt"), user_dir().join("my_phrases.txt")]),
            snd: sounds::Player::new(settings["sound"].as_bool().unwrap_or(true)),
            script: vec![],
            si: 0,
            swait: 0.0,
            sleeping_until: 0.0,
            wake: false,
            clicks: vec![],
            last_interact: 0.0,
            mood_stage: 0,
            next_talk: 40.0 + fastrand::f64() * 50.0,
            next_second: 1.0,
            next_water: settings["water_min"].as_f64().unwrap_or(45.0) * 60.0,
            next_break: settings["break_min"].as_f64().unwrap_or(60.0) * 60.0,
            talk_on: settings["talk"].as_bool().unwrap_or(true),
            sound_on: settings["sound"].as_bool().unwrap_or(true),
            remind_on: settings["reminders"].as_bool().unwrap_or(true),
            outfits: outfit_names(&art_dir),
            outfit: outfit.clone(),
            pending_outfit: None,
            rx,
            msg_tx: tx.clone(),
            shared: shared_ctrl.clone(),
            wx: None,
            wx_forced: None,
            rain_mode: false,
            umb_held: false,
            rain_outfit: cj["rain_outfit"].as_str().unwrap_or("Ferrari Jacket").to_string(),
            city: cj["city"]["name"].as_str().unwrap_or("Alexandria").to_string(),
            base_outfit: outfit.clone(),
            swap_nosave: false,
            home: (cj["city"]["lat"].as_f64().unwrap_or(31.2001), cj["city"]["lon"].as_f64().unwrap_or(29.9187)),
            next_wx: 5.0,
            next_temp_say: 0.0,
            hidden: false,
            autostart: false,
            fs_paused: false,
            ph_step: 0,
            feed: tram::start(),
            tram_on: settings["tram_ride"].as_bool().unwrap_or(true),
            next_tram: 120.0,
            tram_forced: false,
            tram_lost: 0.0,
            tram_t0: 0.0,
            tram_deadline: 0.0,
            tram_board: 0,
            tram_moved: false,
            last_stop_x: None,
            ground_wall: false,
            cl_ty: 0.0,
            cl_left: true,
            pk_hidden: 0.0,
            pk_shown: 0.0,
            wins: vec![],
            surface: None,
            surf_l: 0.0,
            windows_on: false, // taskbar only: never sits on windows
            follow_on: false,
            next_win: 0.0,
            walk_after: 0,
            jump_to: (0.0, 0.0, 0),
            timer: None,
            pomo: None,
            status_text: String::new(),
            queue: vec![],
            fg_exe: String::new(),
            fg_since: 0.0,
            react_block_until: 0.0,
            next_app_react: 0.0,
            app_seen: HashMap::new(),
            app_react_on: settings["app_react"].as_bool().unwrap_or(true),
            next_joke: 600.0 + fastrand::f64() * 600.0,
            music_on_cfg: music_cfg,
            music: shared,
            music_was: false,
            next_groove: 0.0,
            bob: 0.0,
            bubble: None,
            dirty: true,
            press: None,
            samples: vec![],
            hidden_pos: (i32::MIN, 0),
        };
        app.set_anim("fall", true, None);
        app.greet();
        if !test {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        } else {
            app.hidden = true;
        }
        APP.with(|a| *a.borrow_mut() = Some(app));
        SetTimer(Some(hwnd), 1, FRAME_MS, None);

        dbg("loop");
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
