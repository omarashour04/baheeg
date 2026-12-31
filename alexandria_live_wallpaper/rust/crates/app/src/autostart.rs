//! Start with Windows, the 5-minute watchdog and the command line switches (single instance is checked in main.rs).
//!
//! Same behaviour as the Python runner:
//!   --install    Run key + watchdog task, then the caller starts normally
//!   --uninstall  remove both
//!   --stop       ask the running copy to quit (it restores the desktop) and keep the watchdog quiet
//!   --status     print "running: .. | autostart: .."
//!   --ensure     what the watchdog runs: start only if not running and not quit on purpose
//! `handle_cli()` returns Some(exit code) when the process should exit right away, None when it should go on and run.
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::ptr::null_mut;
use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::OpenMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "AlexandriaLiveWallpaper";
const TASK: &str = "AlexandriaLiveWallpaperWatchdog";
const MUTEX: &str = "Local\\AlexandriaWallpaperRs";
pub const TRAY_CLASS: &str = "AlexandriaWpRsTray";
const NO_WINDOW: u32 = 0x0800_0000;
const SYNCHRONIZE: u32 = 0x0010_0000;

pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn paused_flag() -> PathBuf {
    std::env::temp_dir().join("alexandria_rs.paused")
}

/// Call when the user quits on purpose: the watchdog must not bring it back until it is started again by hand.
pub fn mark_quit_on_purpose() {
    let _ = std::fs::write(paused_flag(), "1");
}

fn exe_cmd() -> String {
    format!("\"{}\"", std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default())
}

pub fn is_enabled() -> bool {
    let (k, n) = (w(RUN_KEY), w(RUN_NAME));
    let mut size = 0u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), &mut size) == 0 }
}

/// True only when the Run entry starts THIS exe (the old Python entry has the same name but a different command).
pub fn is_enabled_for_this_exe() -> bool {
    let me = std::env::current_exe().map(|p| p.display().to_string().to_lowercase()).unwrap_or_default();
    registered_command().map(|c| c.to_lowercase().contains(&me)).unwrap_or(false)
}

/// Registered command, if any (used to spot a stale entry).
pub fn registered_command() -> Option<String> {
    let (k, n) = (w(RUN_KEY), w(RUN_NAME));
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut size) };
    if r != 0 {
        return None;
    }
    let len = (size as usize / 2).saturating_sub(1).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

pub fn set(on: bool) -> bool {
    let (k, n) = (w(RUN_KEY), w(RUN_NAME));
    let ok;
    if on {
        let cmd = w(&exe_cmd());
        ok = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), REG_SZ, cmd.as_ptr().cast(), (cmd.len() * 2) as u32) == 0 };
        // Watchdog: every 5 minutes run `--ensure`, which exits at once when nothing needs doing.
        let tr = format!("{} --ensure", exe_cmd());
        let _ = std::process::Command::new("schtasks")
            .args(["/Create", "/F", "/SC", "MINUTE", "/MO", "5", "/TN", TASK, "/TR", &tr])
            .creation_flags(NO_WINDOW)
            .output();
    } else {
        let r = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr()) };
        ok = r == 0 || r == 2; // 2 = was not there
        let _ = std::process::Command::new("schtasks").args(["/Delete", "/F", "/TN", TASK]).creation_flags(NO_WINDOW).output();
    }
    ok
}

pub fn running() -> bool {
    let n = w(MUTEX);
    unsafe {
        let h = OpenMutexW(SYNCHRONIZE, 0, n.as_ptr());
        if h.is_null() {
            false
        } else {
            windows_sys::Win32::Foundation::CloseHandle(h);
            true
        }
    }
}

/// Command line switches. See the module doc.
pub fn handle_cli(args: &[String]) -> Option<i32> {
    let a = args.first().map(String::as_str).unwrap_or("");
    let say = |s: String| {
        // Started from a terminal? print there (the exe has no console of its own).
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
        println!("{s}");
    };
    match a {
        "--stop" => {
            mark_quit_on_purpose();
            let c = w(TRAY_CLASS);
            let h = unsafe { FindWindowW(c.as_ptr(), null_mut()) };
            if !h.is_null() {
                unsafe { PostMessageW(h, WM_CLOSE, 0, 0) };
            }
            say("Stopped; desktop restored.".into());
            Some(0)
        }
        "--install" => {
            let ok = set(true);
            say(format!("Autostart ON: {} ({})", exe_cmd(), if ok { "ok" } else { "failed" }));
            let _ = std::fs::remove_file(paused_flag());
            None // go on and start now, like install_autostart.bat did
        }
        "--uninstall" => {
            set(false);
            say("Autostart OFF".into());
            Some(0)
        }
        "--status" => {
            say(format!("running: {} | autostart: {:?}", running(), registered_command()));
            Some(0)
        }
        "--ensure" => {
            if paused_flag().exists() || running() {
                Some(0)
            } else {
                None
            }
        }
        _ => {
            let _ = std::fs::remove_file(paused_flag()); // started by hand: the watchdog may look after it again
            None
        }
    }
}
