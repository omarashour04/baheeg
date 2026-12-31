//! State shared between threads. Owned by the core thread; other threads may ADD fields at the end
//! (keep it lock-light: atomics or short Mutex sections).
use scenes::{LiveWx, TramInfo};
use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::Mutex;
use std::time::Instant;

/// Mirrors %APPDATA%\AlexandriaWallpaper\settings.json (same keys as the Python version).
#[derive(Clone, Debug)]
pub struct Config {
    pub weather: Option<String>, // null = live, else clear|partly|overcast|rain|storm|fog
    pub pause_maximized: bool,
    pub hud: bool,
    pub view: String, // auto | harbour | biblio | aerial | qaitbay | stanley | montaza | raml
    pub rotate_min: u32,
}
impl Default for Config {
    fn default() -> Self {
        Config { weather: None, pause_maximized: false, hud: false, view: "auto".into(), rotate_min: 10 }
    }
}

pub struct Shared {
    pub cfg: Mutex<Config>,                       // settings thread writes, core reads
    pub user_paused: AtomicBool,                  // tray toggles
    pub auto_reason: Mutex<&'static str>,         // core writes: "", "locked", "app", "battery saver"
    pub quit: AtomicBool,                         // anyone sets; core exits its loop
    pub fps_cap: AtomicU32,                       // core writes: 60 AC, 30 battery, 15 battery saver
    pub live_wx: Mutex<Option<(LiveWx, Instant)>>, // contracts thread writes (Open-Meteo / buddy /weather)
    pub tram: Mutex<(TramInfo, Instant)>,         // core writes every frame; contracts serves :47833/tram
    pub monitors: Mutex<Vec<[i32; 4]>>,           // core writes [x,y,w,h] relative to virtual screen origin
}
impl Shared {
    pub fn new() -> Self {
        Shared {
            cfg: Mutex::new(Config::default()),
            user_paused: AtomicBool::new(false),
            auto_reason: Mutex::new(""),
            quit: AtomicBool::new(false),
            fps_cap: AtomicU32::new(60),
            live_wx: Mutex::new(None),
            tram: Mutex::new((TramInfo::default(), Instant::now())),
            monitors: Mutex::new(vec![]),
        }
    }
    pub fn paused(&self) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        self.user_paused.load(Relaxed) || !self.auto_reason.lock().unwrap().is_empty()
    }
}
