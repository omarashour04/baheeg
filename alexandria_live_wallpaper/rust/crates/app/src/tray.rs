//! Tray icon and its menu (plain Win32 popup menu: nothing to load, follows the system dark mode).
//!
//! `tray::spawn(shared)` starts a thread with a hidden window + notify icon + message pump and returns its handle.
//! The menu changes `Shared` (pause, settings) and talks to the buddy; Quit sets `shared.quit`.
//! The core calls `tray::shutdown()` when it has finished (removes the icon, ends the pump).
use crate::autostart::{self, w, TRAY_CLASS};
use crate::contracts::{self, Buddy};
use crate::settings::{self, VIEWS};
use crate::shared::Shared;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, Ordering::*};
use std::sync::{Arc, OnceLock};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WM_TRAY: u32 = WM_APP + 1;
const ICON_PNG: &[u8] = include_bytes!("../assets/alexandria.ico");

static SHARED: OnceLock<Arc<Shared>> = OnceLock::new();
static HWND_TRAY: AtomicIsize = AtomicIsize::new(0);
static CREATED_MSG: AtomicIsize = AtomicIsize::new(0);
static ICON: AtomicIsize = AtomicIsize::new(0);

pub fn spawn(sh: Arc<Shared>) -> std::thread::JoinHandle<()> {
    let _ = SHARED.set(sh);
    std::thread::Builder::new().name("tray".into()).stack_size(512 * 1024).spawn(pump).expect("tray thread")
}

/// Removes the icon and ends the tray thread; returns once the icon is gone (at most ~0.5 s). Safe to call from any
/// thread, more than once. The core calls this after its loop ends.
pub fn shutdown() {
    let h = HWND_TRAY.load(Acquire) as HWND;
    if h.is_null() {
        return;
    }
    unsafe { PostMessageW(h, WM_CLOSE, 0, 0) };
    for _ in 0..50 {
        if HWND_TRAY.load(Acquire) == 0 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

fn sh() -> &'static Arc<Shared> {
    SHARED.get().expect("tray::run first")
}

fn pump() {
    unsafe {
        dark_menus();
        let inst = GetModuleHandleW(null());
        let class = w(TRAY_CLASS);
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = inst;
        wc.lpszClassName = class.as_ptr();
        let atom = RegisterClassW(&wc);
        let h = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), inst, null());
        if h.is_null() {
            let _ = std::fs::write(std::env::temp_dir().join("alexandria_rs_tray_error.txt"), format!("tray window failed: atom {atom}, error {}", windows_sys::Win32::Foundation::GetLastError()));
            return;
        }
        HWND_TRAY.store(h as isize, Release);
        CREATED_MSG.store(RegisterWindowMessageW(w("TaskbarCreated").as_ptr()) as isize, Relaxed);
        ICON.store(make_icon() as isize, Relaxed);
        notify(NIM_ADD);
        let mut m: MSG = zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TRAY if lp as u32 == WM_RBUTTONUP || lp as u32 == WM_LBUTTONUP => {
            show_menu(h);
            0
        }
        WM_CLOSE => {
            // `--stop` or the core ending: take the icon away and finish
            sh().quit.store(true, Relaxed);
            notify(NIM_DELETE);
            HWND_TRAY.store(0, Release);
            DestroyWindow(h);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        m if m != 0 && m as isize == CREATED_MSG.load(Relaxed) => {
            notify(NIM_ADD); // Explorer restarted: put the icon back
            0
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

unsafe fn notify(op: u32) {
    let h = HWND_TRAY.load(Acquire) as HWND;
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = h;
    nid.uID = 1;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = ICON.load(Relaxed) as HICON;
    for (i, c) in "Alexandria live wallpaper".encode_utf16().enumerate() {
        nid.szTip[i] = c;
    }
    Shell_NotifyIconW(op, &nid);
}

/// Icon from the .ico bundled in the exe (a PNG image inside), scaled by Windows to the small-icon size.
unsafe fn make_icon() -> HICON {
    let d = ICON_PNG;
    if d.len() > 22 {
        let size = u32::from_le_bytes([d[14], d[15], d[16], d[17]]) as usize;
        let off = u32::from_le_bytes([d[18], d[19], d[20], d[21]]) as usize;
        if off + size <= d.len() {
            let n = GetSystemMetrics(SM_CXSMICON);
            let ic = CreateIconFromResourceEx(d[off..].as_ptr(), size as u32, 1, 0x0003_0000, n, n, LR_DEFAULTCOLOR);
            if !ic.is_null() {
                return ic;
            }
        }
    }
    LoadIconW(null_mut(), IDI_APPLICATION)
}

/// Makes the popup menu follow Windows dark mode (undocumented uxtheme entry points, harmless if missing).
unsafe fn dark_menus() {
    let ux = LoadLibraryW(w("uxtheme.dll").as_ptr());
    if ux.is_null() {
        return;
    }
    if let Some(f) = GetProcAddress(ux, 135 as *const u8) {
        let f: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
        f(1); // AllowDark
    }
    if let Some(f) = GetProcAddress(ux, 136 as *const u8) {
        let f: unsafe extern "system" fn() = std::mem::transmute(f);
        f(); // FlushMenuThemes
    }
}

// ------------------------------------------------------------------ the menu

enum Act {
    TogglePause,
    TogglePauseMax,
    ToggleHud,
    ToggleAutostart,
    View(String),
    Rotate(u32),
    Buddy(&'static str, Option<String>),
    BuddyStr(String, Option<String>), // command name built at run time
    BuddyStart,
    Quit,
}

struct Menu {
    acts: Vec<Act>,
}

impl Menu {
    /// `text` item; flags add MF_CHECKED / MF_GRAYED. Returns nothing: the id is the action's index + 1000.
    unsafe fn item(&mut self, m: HMENU, text: &str, act: Option<Act>, checked: bool) {
        let mut f = MF_STRING;
        if checked {
            f |= MF_CHECKED;
        }
        let id = match act {
            Some(a) => {
                self.acts.push(a);
                1000 + self.acts.len() - 1
            }
            None => {
                f |= MF_GRAYED;
                0
            }
        };
        AppendMenuW(m, f, id, w(text).as_ptr());
    }
    unsafe fn sep(&mut self, m: HMENU) {
        AppendMenuW(m, MF_SEPARATOR, 0, null());
    }
    unsafe fn sub(&mut self, m: HMENU, text: &str) -> HMENU {
        let s = CreatePopupMenu();
        AppendMenuW(m, MF_POPUP | MF_STRING, s as usize, w(text).as_ptr());
        s
    }
}

fn fmt_left(sec: f64) -> String {
    let s = sec.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

const BUDDY_DO: [&str; 12] = ["wave", "jump", "dance", "guitar", "pushup", "kick", "phone", "coffee", "yawn", "sleep", "love", "cheer"];

unsafe fn show_menu(h: HWND) {
    let s = sh();
    let (paused_user, auto) = (s.user_paused.load(Relaxed), *s.auto_reason.lock().unwrap());
    let cfg = s.cfg.lock().unwrap().clone();
    let buddy = contracts::buddy_status();
    let mut mn = Menu { acts: vec![] };
    let root = CreatePopupMenu();

    // header: state + weather
    let state = if paused_user { "Paused".to_string() } else if !auto.is_empty() { format!("Auto-paused ({auto})") } else { "Live".into() };
    mn.item(root, &format!("Alexandria · {state}"), None, false);
    mn.item(root, &contracts::weather_text(s), None, false);
    mn.sep(root);

    // View
    let v = mn.sub(root, "View");
    mn.item(v, "Auto-rotate", Some(Act::View("auto".into())), cfg.view == "auto");
    mn.sep(v);
    for (k, label) in VIEWS {
        mn.item(v, label, Some(Act::View(k.into())), cfg.view == k);
    }
    mn.sep(v);
    mn.item(v, "Rotate every", None, false);
    for m in [5u32, 10, 30, 60] {
        mn.item(v, &format!("   {m} min"), Some(Act::Rotate(m)), cfg.rotate_min == m);
    }

    mn.item(root, if paused_user { "Resume wallpaper" } else { "Pause wallpaper" }, Some(Act::TogglePause), false);
    mn.item(root, "Pause on maximized windows", Some(Act::TogglePauseMax), cfg.pause_maximized);
    mn.item(root, "Show weather text", Some(Act::ToggleHud), cfg.hud);
    mn.item(root, "Start with Windows", Some(Act::ToggleAutostart), autostart::is_enabled_for_this_exe());
    mn.sep(root);

    // Buddy
    match &buddy {
        None => mn.item(root, "Start buddy (not running)", Some(Act::BuddyStart), false),
        Some(b) => buddy_menu(&mut mn, root, b),
    }
    mn.sep(root);
    mn.item(root, "Quit wallpaper", Some(Act::Quit), false);

    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    SetForegroundWindow(h);
    let cmd = TrackPopupMenu(root, TPM_RETURNCMD | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON, pt.x, pt.y, 0, h, null()) as usize;
    PostMessageW(h, WM_NULL, 0, 0);
    DestroyMenu(root); // also destroys the submenus
    if cmd >= 1000 && cmd - 1000 < mn.acts.len() {
        let a = mn.acts.swap_remove(cmd - 1000);
        run(a);
    }
}

unsafe fn buddy_menu(mn: &mut Menu, root: HMENU, b: &Buddy) {
    mn.item(root, "Buddy", None, false);
    mn.item(root, if b.visible { "Hide buddy" } else { "Show buddy" }, Some(Act::Buddy(if b.visible { "hide" } else { "show" }, None)), false);

    let o = mn.sub(root, "Outfit");
    mn.item(o, "Next outfit", Some(Act::Buddy("outfit", Some("\"next\"".into()))), false);
    mn.item(o, "Previous outfit", Some(Act::Buddy("outfit", Some("\"prev\"".into()))), false);
    mn.sep(o);
    for name in &b.outfits {
        mn.item(o, name, Some(Act::Buddy("outfit", Some(crate::contracts::json::quote(name)))), *name == b.outfit);
    }

    mn.item(root, "Mute", Some(Act::Buddy("mute", Some("\"toggle\"".into()))), b.muted);

    // timers
    let t = mn.sub(root, "Pomodoro and timer");
    if b.timer_left_s > 0.0 {
        mn.item(t, "Running timer", None, false);
        let lab = if b.timer_label.trim().is_empty() { String::new() } else { format!(" - {}", b.timer_label.trim()) };
        let st = if b.timer_paused { "  (paused)" } else { "" };
        mn.item(t, &format!("{} left{lab}{st}", fmt_left(b.timer_left_s)), None, false);
        mn.item(t, if b.timer_paused { "Resume timer" } else { "Pause timer" }, Some(Act::Buddy("timer", Some(if b.timer_paused { "\"resume\"" } else { "\"pause\"" }.into()))), false);
        mn.item(t, "Cancel timer", Some(Act::Buddy("timer", Some("0".into()))), false);
        mn.sep(t);
    }
    if let Some(p) = &b.pomodoro {
        mn.item(t, &format!("Pomodoro running {p}").trim_end().to_string(), None, false);
        mn.item(t, "Pause Pomodoro", Some(Act::Buddy("pomodoro", Some("\"pause\"".into()))), false);
        mn.item(t, "Resume Pomodoro", Some(Act::Buddy("pomodoro", Some("\"resume\"".into()))), false);
        mn.item(t, "Stop Pomodoro", Some(Act::Buddy("pomodoro", Some("\"stop\"".into()))), false);
        mn.sep(t);
    }
    mn.item(t, "Start a timer", None, false);
    for m in [5, 10, 15, 25, 45, 60] {
        mn.item(t, &format!("   {m} min"), Some(Act::Buddy("timer", Some(m.to_string()))), false);
    }
    mn.sep(t);
    mn.item(t, "Pomodoro 25 / 5", Some(Act::Buddy("pomodoro", Some("\"25/5\"".into()))), false);
    mn.item(t, "Pomodoro 50 / 10", Some(Act::Buddy("pomodoro", Some("\"50/10\"".into()))), false);

    let d = mn.sub(root, "Make him...");
    for a in BUDDY_DO {
        let mut cap = a.to_string();
        cap[..1].make_ascii_uppercase();
        mn.item(d, &cap, Some(Act::BuddyStr("do".into(), Some(crate::contracts::json::quote(a)))), false);
    }
    mn.item(root, "Say hi", Some(Act::Buddy("say", Some("\"Hi Omar!\"".into()))), false);

    let bh = mn.sub(root, "Behaviour");
    for (key, label, on) in [("follow", "Follow the cursor", b.follow), ("windows", "Walk on windows", b.windows), ("talk", "Talk", b.talk), ("reminders", "Reminders", b.reminders)] {
        mn.item(bh, label, Some(Act::Buddy(key, Some((!on).to_string()))), on);
    }
    mn.sep(bh);
    mn.item(bh, "Ground: taskbar", Some(Act::Buddy("ground", Some("\"taskbar\"".into()))), b.ground == "taskbar");
    mn.item(bh, "Ground: wallpaper strip", Some(Act::Buddy("ground", Some("\"wallpaper\"".into()))), b.ground == "wallpaper");
    mn.item(root, "Quit buddy", Some(Act::Buddy("quit", None)), false);
}

fn run(a: Act) {
    let s = sh();
    match a {
        Act::TogglePause => {
            s.user_paused.fetch_xor(true, Relaxed);
        }
        Act::TogglePauseMax => {
            { let mut c = s.cfg.lock().unwrap(); c.pause_maximized = !c.pause_maximized; }
            settings::save(s);
        }
        Act::ToggleHud => {
            { let mut c = s.cfg.lock().unwrap(); c.hud = !c.hud; }
            settings::save(s);
        }
        Act::ToggleAutostart => {
            let on = !autostart::is_enabled_for_this_exe();
            std::thread::spawn(move || {
                autostart::set(on);
            });
        }
        Act::View(v) => {
            s.cfg.lock().unwrap().view = v;
            settings::save(s);
        }
        Act::Rotate(m) => {
            s.cfg.lock().unwrap().rotate_min = m;
            settings::save(s);
        }
        Act::Buddy(cmd, val) => {
            std::thread::spawn(move || contracts::buddy_cmd(cmd, val.as_deref()));
        }
        Act::BuddyStr(cmd, val) => {
            std::thread::spawn(move || contracts::buddy_cmd(&cmd, val.as_deref()));
        }
        Act::BuddyStart => {
            std::thread::spawn(contracts::buddy_start);
        }
        Act::Quit => {
            autostart::mark_quit_on_purpose(); // deliberate quit: the watchdog stays quiet until started by hand
            s.quit.store(true, Relaxed);
            shutdown();
        }
    }
}
