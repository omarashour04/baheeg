//! Music awareness. Reads ONE number: the loudness meter of the default speakers (what the
//! Windows volume mixer draws). No audio is captured, recorded, stored or sent anywhere.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};

#[derive(Default)]
pub struct Shared {
    pub playing: AtomicBool,
    pub beat: AtomicBool,
    pub level_milli: AtomicU32,
}

/// Turns loudness samples into "music is on" and beats. Same logic as the Python version.
pub struct BeatTracker {
    avg: f32,
    fast: f32,
    pub level: f32,
    on_since: Option<f64>,
    off_since: Option<f64>,
    pub playing: bool,
    last_beat: f64,
}

impl BeatTracker {
    pub fn new() -> Self {
        Self { avg: 0.0, fast: 0.0, level: 0.0, on_since: None, off_since: None, playing: false, last_beat: 0.0 }
    }

    pub fn feed(&mut self, peak: f32, t: f64) -> bool {
        self.level += (peak - self.level) * 0.35;
        self.fast += (peak - self.fast) * 0.6;
        self.avg += (peak - self.avg) * 0.03;
        let loud = self.avg > 0.004 || peak > 0.01;
        if loud {
            self.off_since = None;
            let on = *self.on_since.get_or_insert(t);
            if !self.playing && t - on > 1.5 {
                self.playing = true;
            }
        } else {
            self.on_since = None;
            let off = *self.off_since.get_or_insert(t);
            if self.playing && t - off > 6.0 {
                self.playing = false;
            }
        }
        if self.playing && peak > self.avg * 1.25 + 0.006 && self.fast > self.avg * 1.15 && t - self.last_beat > 0.28 {
            self.last_beat = t;
            return true;
        }
        false
    }
}

fn open_meter() -> windows::core::Result<IAudioMeterInformation> {
    unsafe {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        dev.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None)
    }
}

pub fn start() -> Arc<Shared> {
    let shared = Arc::new(Shared::default());
    let s = shared.clone();
    std::thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let t0 = Instant::now();
        let mut tr = BeatTracker::new();
        let mut meter: Option<IAudioMeterInformation> = None;
        let mut opened = Instant::now();
        let mut fails = 0u64;
        loop {
            if meter.is_none() || opened.elapsed() > Duration::from_secs(15) {
                meter = open_meter().ok(); // follows a changed default output device
                opened = Instant::now();
            }
            match meter.as_ref().map(|m| unsafe { m.GetPeakValue() }) {
                Some(Ok(p)) => {
                    fails = 0;
                    let t = t0.elapsed().as_secs_f64();
                    if tr.feed(p, t) {
                        s.beat.store(true, Ordering::Relaxed);
                    }
                    s.playing.store(tr.playing, Ordering::Relaxed);
                    s.level_milli.store((tr.level * 1000.0) as u32, Ordering::Relaxed);
                    std::thread::sleep(Duration::from_millis(33));
                }
                _ => {
                    meter = None;
                    fails += 1;
                    std::thread::sleep(Duration::from_secs(fails.min(10)));
                }
            }
        }
    });
    shared
}
