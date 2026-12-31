//! Native scene renderer for the Alexandria wallpaper: sky, sun/moon, clouds, weather, all seven views.
//! No browser: scenes are drawn by tiny-skia on the CPU; the graphics chip only scales and presents (see gpu.rs). See ../../../INTERFACE.md for the contract with the window code.
mod canvas;
mod fast;
mod font;
#[cfg(windows)]
mod gpu;
mod harbour;
mod kit;
mod skycore;

mod aerial;
mod biblio;
mod montaza;
mod qaitbay;
mod raml;
mod stanley;

pub use canvas::{Canvas, Layer};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View { Auto, Harbour, Biblio, Aerial, Qaitbay, Stanley, Montaza, Raml }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weather { Live, Clear, Partly, Overcast, Rain, Storm, Fog }

/// Tram state the renderer reports back every frame (feeds the buddy at :47833/tram).
#[derive(Clone, Debug, Default)]
pub struct TramInfo {
    pub visible: bool,
    pub phase: String,        // approaching | stopping | doors_open | doors_closing | departing | idle
    pub left_px: f32, pub right_px: f32, pub door_x_px: f32, pub stop_x_px: f32,
    pub floor_y_px: f32, pub speed_px_s: f32, pub door_open: bool,
    pub direction: i8, pub line: String,
    pub next_tram_in_s: f32, pub next_line: String, pub cycle_s: f32,
}

#[derive(Clone, Debug)]
pub struct Inputs {
    pub view: View,
    pub rotate_s: u32,           // auto-rotate period
    pub weather: Weather,        // Live => use `live_wx`
    pub live_wx: Option<LiveWx>, // from Open-Meteo / the buddy
    pub hud: bool,               // draw weather text
    pub local_secs_of_day: f32,  // for day/night
}
#[derive(Clone, Copy, Debug)]
pub struct LiveWx { pub temp_c: f32, pub wmo_code: u16, pub wind_kmh: f32 }

/// Fixed clock values for tests and comparison images.
#[derive(Clone, Copy, Debug, Default)]
pub struct TestClock {
    pub unix_secs: Option<f64>,
    pub sunrise_sunset_min: Option<(f32, f32)>,
    pub freeze: bool,
}

pub struct Renderer { core: skycore::Core, #[cfg(windows)] gpu: Option<gpu::GpuOut> }

impl Renderer {
    /// One monitor's size in physical pixels.
    pub fn new(w: u32, h: u32) -> Self { Self { core: skycore::Core::new(w, h), #[cfg(windows)] gpu: None } }
    pub fn size(&self) -> (u32, u32) { self.core.size() }
    pub fn resize(&mut self, w: u32, h: u32) { self.core.resize(w, h) }
    /// Cap on the internal drawing scale (1.0 = at most 1920x1080 pixels are drawn, larger screens are
    /// smoothly stretched). Lower is lighter on the CPU. Default 1.0.
    pub fn set_max_scale(&mut self, q: f32) { self.core.set_max_scale(q) }
    pub fn set_test_clock(&mut self, c: TestClock) { self.core.set_test_clock(c) }
    /// Draw frame at animation time `t` seconds into `buf` (w*h pixels, 0x00RRGGBB, row-major, top-down).
    /// Returns true if anything changed (so the caller can skip the blit when false).
    pub fn render(&mut self, t: f64, inp: &Inputs, buf: &mut [u32]) -> bool { self.core.render(t, inp, Some(buf)) }
    /// Hand the renderer a window (`hwnd`, `w` x `h` physical px) to present on through the graphics chip.
    /// Returns false when there is no usable hardware GPU (or the software driver would be used); the caller
    /// then keeps using `render(buf)`. After a true, call `render_gpu` instead of `render` and do not touch the window.
    pub fn attach_gpu(&mut self, hwnd: *mut core::ffi::c_void, w: u32, h: u32) -> bool {
        #[cfg(windows)]
        { self.gpu = gpu::GpuOut::new(hwnd, w, h); return self.gpu.is_some(); }
        #[cfg(not(windows))]
        { let _ = (hwnd, w, h); false }
    }
    pub fn gpu_name(&self) -> Option<String> {
        #[cfg(windows)]
        { return self.gpu.as_ref().map(|g| g.name.clone()); }
        #[cfg(not(windows))]
        { None }
    }
    /// Draw frame `t` and present it on the attached window. False if no GPU is attached or it failed
    /// (device lost): the GPU route is then dropped and the caller falls back to `render(buf)`.
    pub fn render_gpu(&mut self, t: f64, inp: &Inputs) -> bool {
        #[cfg(windows)]
        {
            if self.gpu.is_none() { return false; }
            self.core.render(t, inp, None);
            let (data, iw, ih) = self.core.frame_bytes();
            let ok = self.gpu.as_mut().map(|g| g.present(data, iw, ih)).unwrap_or(false);
            if !ok { self.gpu = None; }
            return ok;
        }
        #[cfg(not(windows))]
        { let _ = (t, inp); false }
    }
    pub fn detach_gpu(&mut self) { #[cfg(windows)] { self.gpu = None; } }
    pub fn tram(&self) -> TramInfo { self.core.tram() }
    /// Frames per second the current scene wants at most (static scenes can ask for less).
    pub fn wanted_fps(&self) -> u32 { 15 }
}

/// Drawing primitives, exposed for benchmarks and tools only.
#[doc(hidden)]
pub mod internals {
    pub use crate::canvas::*;
    pub use crate::kit::glow;
    pub use tiny_skia as sk;
}
