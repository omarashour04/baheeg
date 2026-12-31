//! Auto-pause (fullscreen app / locked / battery saver) and power-based fps cap. Core thread only.
use crate::desktop::wide;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::System::StationsAndDesktops::{CloseDesktop, OpenInputDesktop};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Set by window events (foreground change, minimize/restore, move); core loop re-checks right away.
pub static DIRTY: AtomicBool = AtomicBool::new(true);

unsafe extern "system" fn on_event(_: HWINEVENTHOOK, ev: u32, hwnd: HWND, id_obj: i32, _: i32, _: u32, _: u32) {
    // LOCATIONCHANGE fires constantly for the cursor and children; only care about top-level window moves
    if ev == 0x800B && (id_obj != 0 || hwnd != GetForegroundWindow()) { return; }
    DIRTY.store(true, Relaxed);
}

pub fn install_hooks() {
    unsafe {
        // FOREGROUND, MINIMIZESTART..END, LOCATIONCHANGE; OUTOFCONTEXT(0) | SKIPOWNPROCESS(2)
        for (lo, hi) in [(0x3u32, 0x3u32), (0x16, 0x17), (0x800B, 0x800B)] {
            SetWinEventHook(lo, hi, null_mut(), Some(on_event), 0, 0, 2);
        }
    }
}

const SHELL: [&str; 5] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "SHELLDLL_DefView"];

fn foreground_blocks(pause_maximized: bool) -> bool {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_null() || IsIconic(h) != 0 { return false; }
        let mut cls = [0u16; 128];
        let n = GetClassNameW(h, cls.as_mut_ptr(), 128) as usize;
        let cls = String::from_utf16_lossy(&cls[..n]);
        if SHELL.contains(&cls.as_str()) { return false; }
        let mut rc: RECT = std::mem::zeroed();
        GetWindowRect(h, &mut rc);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(h, 2), &mut mi) == 0 { return false; }
        let m = mi.rcMonitor;
        if rc.left <= m.left && rc.top <= m.top && rc.right >= m.right && rc.bottom >= m.bottom { return true; }
        pause_maximized && IsZoomed(h) != 0
    }
}

fn session_locked() -> bool {
    unsafe {
        let h = OpenInputDesktop(0, 0, 0x0100);
        if h.is_null() { return true; }
        CloseDesktop(h);
        false
    }
}

/// (battery-saver reason, fps cap: 45 mains / 30 battery / 15 battery saver). On battery: 30 fps; battery saver: 15 fps and paused.
pub fn power() -> (&'static str, u32) {
    unsafe {
        let mut ps: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if GetSystemPowerStatus(&mut ps) != 0 {
            if ps.SystemStatusFlag & 1 != 0 { return ("battery saver", 15); }
            if ps.ACLineStatus == 0 { return ("", 30); }
        }
        ("", 45) // Python version really reaches ~45 on mains; Omar asked for "as smooth as the Python one"
    }
}

/// Full decision: battery saver > locked > fullscreen (or maximized) app.
pub fn reason(batt: &'static str, pause_maximized: bool) -> &'static str {
    if !batt.is_empty() { return batt; }
    if session_locked() { return "locked"; }
    if foreground_blocks(pause_maximized) { return "app"; }
    ""
}

#[allow(dead_code)]
pub fn _unused() { let _ = wide("x"); }

