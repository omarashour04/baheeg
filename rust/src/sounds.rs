//! Tiny 8-bit sound effects synthesised at start-up (same recipes as the Python buddy). Played from memory.
use std::collections::HashMap;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

const RATE: u32 = 22050;

fn seg(f0: f32, f1: f32, dur: f32, vol: f32, duty: f32, noise: bool) -> Vec<f32> {
    let n = (RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / (n.max(2) - 1) as f32;
        let f = f0 + (f1 - f0) * t;
        phase = (phase + f / RATE as f32) % 1.0;
        let env = 1.0 - 0.6 * t;
        let s = if noise { fastrand::f32() * 2.0 - 1.0 } else if phase < duty { 1.0 } else { -1.0 };
        out.push(s * vol * env);
    }
    out
}
fn s(f0: f32, f1: f32, dur: f32, vol: f32) -> Vec<f32> {
    seg(f0, f1, dur, vol, 0.5, false)
}
fn rest(d: f32) -> Vec<f32> {
    vec![0.0; (RATE as f32 * d) as usize]
}
fn notes(seq: &[f32], dur: f32, vol: f32, duty: f32) -> Vec<f32> {
    let mut o = vec![];
    for &f in seq {
        if f == 0.0 { o.extend(rest(0.012)) } else { o.extend(seg(f, f, dur, vol, duty, false)) }
    }
    o
}
fn cat(parts: Vec<Vec<f32>>) -> Vec<f32> {
    parts.into_iter().flatten().collect()
}

fn wav(samples: &[f32]) -> Vec<u8> {
    let data: Vec<u8> = samples.iter().map(|x| (128.0 + 127.0 * x).clamp(0.0, 255.0) as u8).collect();
    let mut w = Vec::with_capacity(44 + data.len());
    w.extend(b"RIFF");
    w.extend((36 + data.len() as u32).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(RATE.to_le_bytes());
    w.extend(RATE.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(8u16.to_le_bytes());
    w.extend(b"data");
    w.extend((data.len() as u32).to_le_bytes());
    w.extend(data);
    w
}

pub struct Player {
    pub enabled: bool,
    wavs: HashMap<&'static str, Vec<u8>>,
}

impl Player {
    pub fn new(enabled: bool) -> Self {
        let (c5, e5, g5, a5, b5, c6, e6) = (523.0, 659.0, 784.0, 880.0, 988.0, 1047.0, 1319.0);
        let mut m: HashMap<&'static str, Vec<f32>> = HashMap::new();
        m.insert("click", cat(vec![s(660.0, 880.0, 0.05, 0.45), s(880.0, 880.0, 0.05, 0.45)]));
        m.insert("pop", s(500.0, 1100.0, 0.06, 0.35));
        m.insert("jump", seg(280.0, 900.0, 0.16, 0.4, 0.25, false));
        m.insert("land", cat(vec![s(180.0, 60.0, 0.07, 0.5), seg(0.0, 0.0, 0.05, 0.3, 0.5, true)]));
        m.insert("bounce", seg(420.0, 200.0, 0.08, 0.4, 0.25, false));
        m.insert("grab", cat(vec![s(700.0, 500.0, 0.06, 0.35), s(500.0, 700.0, 0.06, 0.35)]));
        m.insert("coin", cat(vec![s(b5, b5, 0.07, 0.4), s(e6, e6, 0.28, 0.4)]));
        m.insert("cheer", cat(vec![notes(&[c5, e5, g5, c6, 0.0, g5, c6], 0.09, 0.4, 0.5), s(e6, e6, 0.3, 0.4)]));
        let beep = cat(vec![s(a5, a5, 0.1, 0.4), rest(0.06), s(a5, a5, 0.1, 0.4), rest(0.25)]);
        m.insert("alarm", cat(vec![beep.clone(), beep.clone(), beep]));
        m.insert("dizzy", cat((0..5).map(|i| seg(300.0 + 40.0 * i as f32, 340.0 + 40.0 * i as f32, 0.07, 0.3, 0.25, false)).collect()));
        m.insert("yawn", seg(500.0, 250.0, 0.5, 0.25, 0.25, false));
        m.insert("zzz", seg(330.0, 280.0, 0.2, 0.18, 0.25, false));
        m.insert("guitar", notes(&[330.0, 392.0, 440.0, 392.0, 330.0, 294.0, 330.0], 0.11, 0.3, 0.125));
        m.insert("kick", cat(vec![s(200.0, 80.0, 0.06, 0.5), seg(900.0, 300.0, 0.12, 0.3, 0.25, false)]));
        m.insert("hello", notes(&[g5, c6, e6], 0.08, 0.35, 0.5));
        m.insert("bye", notes(&[e6, c6, g5, c5], 0.09, 0.35, 0.5));
        Self { enabled, wavs: m.into_iter().map(|(k, v)| (k, wav(&v))).collect() }
    }

    pub fn play(&self, name: &str) {
        if !self.enabled {
            return;
        }
        if let Some(w) = self.wavs.get(name) {
            unsafe {
                let _ = PlaySoundW(windows::core::PCWSTR(w.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
            }
        }
    }
}
