#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod gpu; mod autostart; mod contracts; mod desktop; mod pause; mod settings; mod shared; mod tray;

use scenes::{Inputs, LiveWx, Renderer, View, Weather};
use shared::Shared;
use std::ptr::null;
use std::sync::{atomic::Ordering::Relaxed, Arc};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn log(s: &str) {
    use std::io::Write;
    let p = std::env::temp_dir().join("alexandria_wp_rs.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { let _ = writeln!(f, "{}", s); }
}

fn parse_view(s: &str) -> View {
    match s { "harbour" => View::Harbour, "biblio" => View::Biblio, "aerial" => View::Aerial, "qaitbay" => View::Qaitbay,
              "stanley" => View::Stanley, "montaza" => View::Montaza, "raml" => View::Raml, _ => View::Auto }
}
fn parse_weather(s: &Option<String>) -> Weather {
    match s.as_deref() { Some("clear") => Weather::Clear, Some("partly") => Weather::Partly, Some("overcast") => Weather::Overcast,
        Some("rain") => Weather::Rain, Some("storm") => Weather::Storm, Some("fog") => Weather::Fog, _ => Weather::Live }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(code) = autostart::handle_cli(&args) { std::process::exit(code); }
    if args.iter().any(|a| a == "--stop") { desktop::close_running(); return; }
    if args.iter().any(|a| a == "--replace") && desktop::close_running() { std::thread::sleep(Duration::from_millis(1200)); }
    unsafe {
        if std::env::var_os("ALEXANDRIA_NODPI").is_none() { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
    }
    // single instance; a previous copy that is still shutting down gets up to 4 s to release the mutex
    let name: Vec<u16> = "Local\\AlexandriaWallpaperRs".encode_utf16().chain(Some(0)).collect();
    let mut got = false;
    for _ in 0..20 {
        unsafe {
            let m = CreateMutexW(null(), 0, name.as_ptr());
            if !m.is_null() && windows_sys::Win32::Foundation::GetLastError() != 183 { got = true; break; }
            if !m.is_null() { windows_sys::Win32::Foundation::CloseHandle(m); }
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    if !got { log("another copy is running, exiting"); return; }
    let no_pause = args.iter().any(|a| a == "--no-pause"); // test aid: ignore fullscreen/maximized auto-pause
    let dump: Option<String> = args.iter().position(|a| a == "--dump").and_then(|i| args.get(i + 1).cloned());
    let shared = Arc::new(Shared::new());
    *shared.cfg.lock().unwrap() = settings::load();
    let bench: Option<u32> = args.iter().position(|a| a == "--bench").and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok());
    let mut bench_rec: Vec<(Instant, u64)> = Vec::new();
    if bench.is_none() && !args.iter().any(|a| a == "--no-aux") { // --no-aux: diagnostic, run without the tray and contracts threads
        tray::spawn(shared.clone());
        contracts::spawn(shared.clone());
    }

    let mut desk = None;
    for _ in 0..10 { desk = desktop::Desktop::create(); if desk.is_some() { break; } std::thread::sleep(Duration::from_millis(500)); }
    let Some(mut desk) = desk else { log("could not create/attach the desktop window"); return };
    pause::install_hooks();

    // Windows treats a hidden wallpaper process as background work (EcoQoS), which made frames 2-4x slower and cost
    // more CPU per second, on battery too. Always opt out; the fps cap is what saves power. --throttle-on is for tests.
    { let on = args.iter().any(|a| a == "--throttle-on"); set_throttling(!on, on); }
    if std::env::var_os("ALEXANDRIA_NOTIMER").is_none() { unsafe { windows_sys::Win32::Media::timeBeginPeriod(1); } } // 1 ms timer so 60 fps pacing is steady
    { let c = shared.cfg.lock().unwrap().clone(); log(&format!("settings: view={} weather={:?}", c.view, c.weather)); }
    log(&format!("start: alexandria-core {} build, release={}, args={:?}", env!("CARGO_PKG_VERSION"), !cfg!(debug_assertions), args));
    let start = Instant::now();
    let mut mons: Vec<[i32; 4]> = vec![];
    let mut rends: Vec<Renderer> = vec![];
    let mut next_frame = Instant::now();
    let mut next_slow = Instant::now();
    let mut batt = "";
    let mut frames = 0u32;
    let mut only_render = Duration::ZERO;
    let mut warmup_until = Instant::now();
    let mut quality_floor = 0usize;
    let flat_out = args.iter().any(|a| a == "--flatout"); // diagnostic: no pacing, render back to back
    let mut gpu_mode = false;
    let vecbuf = std::env::var_os("ALEXANDRIA_VECBUF").is_some(); // diagnostic: render into a plain Vec instead of the DIB section
    let mut scratch: Vec<u32> = Vec::new();
    let (mut rsum, mut psum) = (Duration::ZERO, Duration::ZERO);
    let mut win_t0 = Instant::now();
    // Quality governor (core decides): steps resolution first, then fps, when frames cost too much; climbs back when idle.
    const LEVELS: [(f32, u32); 7] = [(1.0, 45), (0.85, 45), (0.7, 45), (0.7, 30), (0.55, 30), (0.4, 30), (0.4, 20)];
    let mut level = 0usize;
    let (mut fps_t0, mut fps_frames) = (Instant::now(), 0u32);
    let mut applied = usize::MAX;
    let (mut work_sum, mut work_n) = (Duration::ZERO, 0u32);
    let mut bad_windows = 0u32;
    let mut last_change = Instant::now();
    let mut up_wait = Duration::from_secs(20);

    while !shared.quit.load(Relaxed) && !desktop::QUIT.load(Relaxed) {
        // 1. messages
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg); DispatchMessageW(&msg);
            }
        }
        let now = Instant::now();
        let pause_max = shared.cfg.lock().unwrap().pause_maximized;

        // 2. slow checks every 400 ms (battery, display layout, explorer restart), plus on window events
        if now >= next_slow || pause::DIRTY.swap(false, Relaxed) {
            if now >= next_slow {
                next_slow = now + Duration::from_millis(400);
                let (b, fps) = pause::power();
                batt = b;
                shared.fps_cap.store(fps, Relaxed);
                let changed = desk.check_attached();
                let cur = desktop::monitors();
                if changed || cur != mons || rends.is_empty() {
                    mons = cur;
                    for r in rends.iter_mut() { r.detach_gpu(); }
                    desk.rebuild_surfaces(&mons);
                    rends = mons.iter().map(|m| Renderer::new(m[2] as u32, m[3] as u32)).collect();
                    gpu_mode = false;
                    if std::env::var_os("ALEXANDRIA_NOGPU").is_none() && bench.is_none() {
                        let kids = desk.make_children(&mons);
                        gpu_mode = !kids.is_empty() && rends.iter_mut().zip(kids.iter()).zip(mons.iter()).all(|((r, &k), m)| r.attach_gpu(k as *mut _, m[2] as u32, m[3] as u32));
                        if !gpu_mode { for r in rends.iter_mut() { r.detach_gpu(); } desk.drop_children(); }
                    }
                    if gpu_mode { desk.free_dibs(); log(&format!("scene GPU presenting on {}", rends[0].gpu_name().unwrap_or_default())); } else { desk.enable_present_gpu(); }
                    applied = usize::MAX;
                    *shared.monitors.lock().unwrap() = mons.clone();
                    next_frame = now;
                }
            }
            let rs = if no_pause { "" } else { pause::reason(batt, pause_max) };
            { let mut g = shared.auto_reason.lock().unwrap(); if *g != rs { log(&format!("auto_reason: {:?} -> {:?}", *g, rs)); } *g = rs; }
        }

        // 3. draw (or idle cheaply when paused)
        if shared.paused() {
            fps_t0 = Instant::now(); fps_frames = 0; // paused time must not count against the fps figure
            wait(250);
            continue;
        }
        if let Some(bf) = bench {
            // pacing test: cheap moving-stripe frame, no scene. Records when each frame was presented and the display refresh counter.
            if now >= next_frame {
                let tt = start.elapsed().as_secs_f32();
                if let Some(w) = mons.first().map(|m| m[2] as usize) {
                    desk.with_buf(0, |b| { let x0 = ((tt * 600.0) as usize) % w; for (i, p) in b.iter_mut().enumerate() { *p = if (i % w).wrapping_sub(x0) < 40 { 0xFFFFFF } else { 0x203050 }; } });
                    desk.present(0); desk.flip();
                }
                bench_rec.push((Instant::now(), dwm_refresh()));
                let step = Duration::from_micros(1_000_000 / bf.max(1) as u64);
                next_frame += step;
                if next_frame + step < Instant::now() { next_frame = Instant::now() + step; }
                if bench_rec.len() as u32 >= bf * 10 { bench_report(bf, &bench_rec); break; }
            }
            let ms = next_frame.saturating_duration_since(Instant::now()).as_millis().min(400) as u32;
            wait(ms);
            continue;
        }
        if now >= next_frame {
            let cfg = shared.cfg.lock().unwrap().clone();
            let live_wx = shared.live_wx.lock().unwrap().as_ref().map(|(w, _): &(LiveWx, Instant)| *w);
            let st = unsafe { let mut t = std::mem::zeroed(); GetLocalTime(&mut t); t };
            let (cv, cw) = (arg_val(&args, "--view").unwrap_or(cfg.view.clone()), arg_val(&args, "--weather").map(Some).unwrap_or(cfg.weather.clone())); // test overrides
            let inp = Inputs {
                view: parse_view(&cv), rotate_s: if cv == "auto" { cfg.rotate_min * 60 } else { 0 }, weather: parse_weather(&cw),
                live_wx, hud: cfg.hud,
                local_secs_of_day: arg_val(&args, "--hour").and_then(|h| h.parse::<f32>().ok()).map(|h| h * 3600.0).unwrap_or(st.wHour as f32 * 3600.0 + st.wMinute as f32 * 60.0 + st.wSecond as f32),
            };
            // quality floor: ~70% at night or in rain/fog, ~85% by day (full resolution leaves no room for 45 fps); the governor only goes lower from here
            let floor = start_level(&inp);
            if frames == 0 || level < floor { level = level.max(floor); }
            quality_floor = floor;
            let t = start.elapsed().as_secs_f64();
            let cap = shared.fps_cap.load(Relaxed).max(1);
            if applied != level { for r in rends.iter_mut() { r.set_max_scale(LEVELS[level].0); } applied = level; warmup_until = Instant::now() + Duration::from_millis(2500); work_sum = Duration::ZERO; work_n = 0; win_t0 = Instant::now(); log(&format!("quality level {} scale {} fps {}", level, LEVELS[level].0, LEVELS[level].1)); }
            let work_start = Instant::now();
            let mut want = cap.min(LEVELS[level].1); // 60 on AC, 30 on battery, 15 in battery saver. The renderer no longer lowers it: Omar wants 60.
            let mut any = false;
            if gpu_mode {
                let mut ok = true;
                for (i, r) in rends.iter_mut().enumerate() {
                    let tr0 = Instant::now();
                    if !r.render_gpu(t, &inp) { ok = false; break; }
                    only_render += tr0.elapsed();
                    if i == 0 { *shared.tram.lock().unwrap() = (r.tram(), Instant::now()); }
                }
                if !ok {
                    log("scene GPU route lost, falling back to CPU frames");
                    for r in rends.iter_mut() { r.detach_gpu(); }
                    desk.drop_children(); desk.rebuild_surfaces(&mons); desk.enable_present_gpu();
                    gpu_mode = false; applied = usize::MAX; next_frame = Instant::now();
                    continue;
                }
            } else {
            for (i, r) in rends.iter_mut().enumerate() {
                let changed = if vecbuf { let n = (mons[i][2] * mons[i][3]) as usize; if scratch.len() != n { scratch = vec![0u32; n]; } r.render(t, &inp, &mut scratch) } else { desk.with_buf(i, |b| r.render(t, &inp, b)).unwrap_or(false) };
                if changed { any = true; }
                if frames < 3 { log(&format!("frame {} monitor {} changed={} px0={:#x}", frames, i, changed, desk.with_buf(i, |b| b[b.len()/2]).unwrap_or(0))); }

                if i == 0 { *shared.tram.lock().unwrap() = (r.tram(), Instant::now()); }
            }
            }
            let t_render = work_start.elapsed();
            if any { for i in 0..rends.len() { desk.present(i); } desk.flip(); } // flip-discard: re-upload every monitor each flip
            let t_present = work_start.elapsed() - t_render;
            rsum += t_render; psum += t_present;
            if frames < 6 { log(&format!("frame {} render {:.1} ms present {:.1} ms any={}", frames, t_render.as_secs_f64() * 1000.0, t_present.as_secs_f64() * 1000.0, any)); }
            frames += 1;
            if Instant::now() >= warmup_until { work_sum += work_start.elapsed(); work_n += 1; } // a level change rebuilds the renderer caches: those slow frames must not trigger another step down
            fps_frames += 1;
            if fps_t0.elapsed() >= Duration::from_secs(10) {
                let secs = fps_t0.elapsed().as_secs_f32();
                log(&format!("fps {:.1} target {} scale {} | avg render {:.1} ms (render_gpu call alone {:.1} ms) present {:.1} ms", fps_frames as f32 / secs, want, LEVELS[level].0, rsum.as_secs_f64() * 1000.0 / fps_frames.max(1) as f64, only_render.as_secs_f64() * 1000.0 / fps_frames.max(1) as f64, psum.as_secs_f64() * 1000.0 / fps_frames.max(1) as f64));
                rsum = Duration::ZERO; psum = Duration::ZERO; only_render = Duration::ZERO;
                fps_t0 = Instant::now(); fps_frames = 0;
            }
            if args.iter().any(|a| a == "--no-governor") { work_sum = Duration::ZERO; work_n = 0; }
            if work_n >= 60 || (work_n >= 2 && win_t0.elapsed() >= Duration::from_millis(1500)) { // by frames OR elapsed time, so slow frames react in ~3 s
                let avg = work_sum / work_n; work_sum = Duration::ZERO; work_n = 0; win_t0 = Instant::now();
                let budget = Duration::from_micros(1_000_000 / want as u64);
                if avg > budget.mul_f32(0.85) {
                    bad_windows += 1;
                    if bad_windows >= 2 && level + 1 < LEVELS.len() {
                        level += 1; bad_windows = 0;
                        if last_change.elapsed() < Duration::from_secs(60) { up_wait = (up_wait * 2).min(Duration::from_secs(300)); }
                        last_change = Instant::now();
                    }
                } else {
                    bad_windows = 0;
                    // climb only if the next level up would still fit with room to spare (cost scales ~ scale^2)
                    if level > quality_floor && last_change.elapsed() > up_wait {
                        let (s_now, _) = LEVELS[level]; let (s_up, f_up) = LEVELS[level - 1];
                        let est = avg.mul_f32((s_up / s_now).powi(2));
                        if est < Duration::from_micros(1_000_000 / f_up.min(cap) as u64).mul_f32(0.6) { level -= 1; last_change = Instant::now(); }
                    }
                }
            }
            if let (Some(p), 20) = (&dump, frames) {
                if let Some(b) = desk.with_buf(0, |b| b.to_vec()) { write_bmp(p, mons[0][2] as u32, mons[0][3] as u32, &b); }
            }
            // fixed-step deadlines: no drift; if we fell more than 2 frames behind, resync instead of bursting
            let step = if flat_out { Duration::ZERO } else { Duration::from_micros(1_000_000 / want as u64) };
            next_frame += step;
            if next_frame + step < Instant::now() { next_frame = Instant::now() + step; }
        }
        let ms = next_frame.saturating_duration_since(Instant::now()).as_millis().min(400) as u32;
        wait(ms);
    }
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(0x0014, 0, std::ptr::null_mut(), 3); }
}

/// Sleep until the timeout or a window message arrives (keeps CPU at ~0 between frames).
fn wait(ms: u32) {
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::MsgWaitForMultipleObjects(0, null(), 0, ms, QS_ALLINPUT); }
}





fn write_bmp(path: &str, w: u32, h: u32, px: &[u32]) {
    use std::io::Write;
    let mut f = match std::fs::File::create(path) { Ok(f) => std::io::BufWriter::new(f), Err(_) => return };
    let size = 54 + w * h * 4;
    let _ = f.write_all(b"BM");
    for v in [size, 0, 54, 40] { let _ = f.write_all(&v.to_le_bytes()); }
    let _ = f.write_all(&(w as i32).to_le_bytes()); let _ = f.write_all(&(-(h as i32)).to_le_bytes());
    let _ = f.write_all(&1u16.to_le_bytes()); let _ = f.write_all(&32u16.to_le_bytes());
    for v in [0u32, w * h * 4, 0, 0, 0, 0] { let _ = f.write_all(&v.to_le_bytes()); }
    for p in px { let _ = f.write_all(&p.to_le_bytes()); }
}







fn dwm_refresh() -> u64 {
    use windows_sys::Win32::Graphics::Dwm::{DwmGetCompositionTimingInfo, DWM_TIMING_INFO};
    unsafe {
        let mut i: DWM_TIMING_INFO = std::mem::zeroed();
        i.cbSize = std::mem::size_of::<DWM_TIMING_INFO>() as u32;
        if DwmGetCompositionTimingInfo(std::ptr::null_mut(), &mut i) == 0 { i.cRefresh } else { 0 }
    }
}

/// Logs how evenly frames were produced (ms between frames) and how they landed on display refreshes (gap in refreshes).
fn bench_report(target: u32, rec: &[(Instant, u64)]) {
    let iv: Vec<f64> = rec.windows(2).map(|w| (w[1].0 - w[0].0).as_secs_f64() * 1000.0).collect();
    let mean = iv.iter().sum::<f64>() / iv.len() as f64;
    let sd = (iv.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / iv.len() as f64).sqrt();
    let mut s = iv.clone(); s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (p99, max) = (s[(s.len() as f64 * 0.99) as usize], s[s.len() - 1]);
    let mut hist = [0u32; 5];
    for w in rec.windows(2) { let g = w[1].1.saturating_sub(w[0].1).min(4) as usize; hist[g] += 1; }
    log(&format!("bench target {} fps: frame interval mean {:.2} ms sd {:.2} p99 {:.2} max {:.2} | refresh gaps 0:{} 1:{} 2:{} 3:{} 4+:{} | refresh/s {:.1}",
        target, mean, sd, p99, max, hist[0], hist[1], hist[2], hist[3], hist[4],
        (rec[rec.len() - 1].1 - rec[0].1) as f64 / (rec[rec.len() - 1].0 - rec[0].0).as_secs_f64()));
}








fn arg_val(args: &[String], k: &str) -> Option<String> { args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned()) }



/// EcoQoS / power throttling: log the current state; `off` forces it off (full speed), `on` forces it on (efficiency mode).
fn set_throttling(off: bool, on: bool) {
    use windows_sys::Win32::System::Threading::*;
    unsafe {
        let h = GetCurrentProcess();
        let mut st: PROCESS_POWER_THROTTLING_STATE = std::mem::zeroed();
        st.Version = PROCESS_POWER_THROTTLING_CURRENT_VERSION;
        let sz = std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32;
        GetProcessInformation(h, ProcessPowerThrottling, &mut st as *mut _ as *mut _, sz);
        log(&format!("power throttling before: control={} state={} priority_class={:#x}", st.ControlMask, st.StateMask, GetPriorityClass(h)));
        if off || on {
            let mut s: PROCESS_POWER_THROTTLING_STATE = std::mem::zeroed();
            s.Version = PROCESS_POWER_THROTTLING_CURRENT_VERSION;
            s.ControlMask = PROCESS_POWER_THROTTLING_EXECUTION_SPEED;
            s.StateMask = if on { PROCESS_POWER_THROTTLING_EXECUTION_SPEED } else { 0 };
            let ok = SetProcessInformation(h, ProcessPowerThrottling, &s as *const _ as *const _, sz);
            log(&format!("power throttling set {} -> ok={}", if on { "ON" } else { "OFF" }, ok));
        }
    }
}







/// First quality level to use: 2 = 70% (night, rain, fog), 1 = 85% (day). See LEVELS in main().
fn start_level(inp: &Inputs) -> usize {
    let h = inp.local_secs_of_day / 3600.0;
    let night = h < 6.0 || h >= 18.5;
    let wet = match inp.weather {
        Weather::Rain | Weather::Storm | Weather::Fog => true,
        Weather::Live => inp.live_wx.map(|w| w.wmo_code >= 45).unwrap_or(false),
        _ => false,
    };
    if night || wet { 2 } else { 1 }
}






