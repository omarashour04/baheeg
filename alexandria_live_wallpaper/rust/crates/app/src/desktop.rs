//! Desktop attach (WorkerW), per-monitor DIB surfaces, blit. Core thread only.
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub static QUIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Ask a running core to quit (used by --stop / --replace). Returns true if one was found.
pub fn close_running() -> bool {
    unsafe {
        let h = FindWindowW(wide("AlexandriaWpCore").as_ptr(), null());
        if h.is_null() { return false; }
        PostMessageW(h, WM_CLOSE, 0, 0);
        true
    }
}

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

pub fn vscreen() -> (i32, i32, i32, i32) {
    unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN),
              GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN)) }
}

/// [x, y, w, h] per monitor, relative to the virtual screen origin.
pub fn monitors() -> Vec<[i32; 4]> {
    unsafe extern "system" fn cb(_: HMONITOR, _: HDC, r: *mut RECT, l: LPARAM) -> BOOL {
        let v = &mut *(l as *mut Vec<[i32; 4]>);
        let r = &*r;
        v.push([r.left, r.top, r.right - r.left, r.bottom - r.top]);
        1
    }
    let mut v: Vec<[i32; 4]> = Vec::new();
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(cb), &mut v as *mut _ as LPARAM) };
    let (vx, vy, _, _) = vscreen();
    for m in &mut v { m[0] -= vx; m[1] -= vy; }
    v
}

pub fn find_workerw() -> HWND {
    unsafe {
        let progman = FindWindowW(wide("Progman").as_ptr(), null());
        if progman.is_null() { return null_mut(); }
        let mut res = 0usize;
        for (wp, lp) in [(0xDusize, 1isize), (0, 0)] {
            SendMessageTimeoutW(progman, 0x052C, wp, lp, 0, 1000, &mut res);
        }
        unsafe extern "system" fn cb(h: HWND, l: LPARAM) -> BOOL {
            let found = &mut *(l as *mut HWND);
            let dv = wide("SHELLDLL_DefView");
            if !FindWindowExW(h, null_mut(), dv.as_ptr(), null()).is_null() {
                let w = FindWindowExW(null_mut(), h, wide("WorkerW").as_ptr(), null()); // Win10 / older Win11
                if !w.is_null() { *found = w; }
            }
            1
        }
        let mut found: HWND = null_mut();
        EnumWindows(Some(cb), &mut found as *mut _ as LPARAM);
        if !found.is_null() { return found; }
        let w = FindWindowExW(progman, null_mut(), wide("WorkerW").as_ptr(), null());
        if !w.is_null() { w } else { progman } // 24H2: child of Progman
    }
}

struct Surface { dc: HDC, bmp: HBITMAP, bits: *mut u32, rect: [i32; 4] }
thread_local! { static SURF: RefCell<Vec<Surface>> = RefCell::new(Vec::new()); }

pub struct Desktop { pub hwnd: HWND, pub parent: HWND, gpu: Option<crate::gpu::Gpu>, children: Vec<HWND>, last_layout: (i32, i32, i32, i32, Vec<[i32; 4]>) }

unsafe extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(h, &mut ps);
            EndPaint(h, &ps);
            0
        }
        WM_CLOSE => { QUIT.store(true, std::sync::atomic::Ordering::Relaxed); 0 }
        WM_NCHITTEST => HTTRANSPARENT as LRESULT,
        _ => DefWindowProcW(h, m, w, l),
    }
}

impl Desktop {
    pub fn create() -> Option<Desktop> {
        unsafe {
            let inst = GetModuleHandleW(null());
            let cls = wide("AlexandriaWpCore");
            let mut wc: WNDCLASSW = std::mem::zeroed();
            wc.lpfnWndProc = Some(wndproc); wc.hInstance = inst; wc.lpszClassName = cls.as_ptr();
            RegisterClassW(&wc);
            let (_, _, sw, sh) = vscreen();
            let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, cls.as_ptr(),
                wide("Alexandria Pixel Wallpaper (rs)").as_ptr(), WS_POPUP | WS_CLIPCHILDREN, -32000, -32000, sw, sh,
                null_mut(), null_mut(), inst, null());
            if hwnd.is_null() { return None; }
            let mut d = Desktop { hwnd, parent: null_mut(), gpu: None, children: vec![], last_layout: (0, 0, 0, 0, vec![]) };
            d.attach();
            Some(d)
        }
    }

    /// (Re)parent behind the desktop icons and size to the virtual screen. Safe to call repeatedly.
    pub fn attach(&mut self) {
        unsafe {
            if std::env::var_os("ALEXANDRIA_HIDDEN").is_some() { // diagnostic: stay a top-level window far off screen (never shown behind the icons)
                let (_, _, sw, sh) = vscreen();
                SetWindowPos(self.hwnd, null_mut(), -32000, -32000, sw, sh, SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW);
                return;
            }
            let wk = find_workerw();
            if wk.is_null() { return; }
            let (_, _, sw, sh) = vscreen();
            let sp = SetParent(self.hwnd, wk); let sp_err = windows_sys::Win32::Foundation::GetLastError();
            let st = GetWindowLongPtrW(self.hwnd, GWL_STYLE) as u32;
            let st = (st & !(WS_POPUP | WS_CAPTION | WS_THICKFRAME | WS_SYSMENU)) | WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN;
            SetWindowLongPtrW(self.hwnd, GWL_STYLE, st as isize);
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32;
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ((ex & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize);
            SetWindowPos(self.hwnd, null_mut(), 0, 0, sw, sh, SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW | SWP_NOACTIVATE);
            self.parent = wk;
            let mut cls = [0u16; 64]; let n = GetClassNameW(wk, cls.as_mut_ptr(), 64) as usize;
            let mut rc: RECT = std::mem::zeroed(); GetWindowRect(self.hwnd, &mut rc);
            let mut prc: RECT = std::mem::zeroed(); GetWindowRect(wk, &mut prc);
            crate::log(&format!("attach setparent_ret={:?} err={} actual_parent={:?} hwnd={:?} parent={:?} class={} visible={} rect=({},{},{},{}) parentrect=({},{},{},{}) screen={}x{}",
                sp, sp_err, GetParent(self.hwnd), self.hwnd, wk, String::from_utf16_lossy(&cls[..n]), IsWindowVisible(self.hwnd), rc.left, rc.top, rc.right, rc.bottom,
                prc.left, prc.top, prc.right, prc.bottom, sw, sh));
        }
    }

    /// True when Explorer restarted (parent changed) or the display layout changed; re-attaches and returns it.
    pub fn check_attached(&mut self) -> bool {
        unsafe {
            let (vx, vy, sw, sh) = vscreen();
            let layout = (vx, vy, sw, sh, monitors());
            let wk = find_workerw();
            let changed = layout != self.last_layout;
            if changed || (!wk.is_null() && GetParent(self.hwnd) != wk) || IsWindow(self.hwnd) == 0 {
                self.attach();
                self.last_layout = layout;
                return changed;
            }
            false
        }
    }

    /// Make one top-down 32bpp DIB per monitor; returns writable pixel slices for the renderers.
    pub fn rebuild_surfaces(&mut self, mons: &[[i32; 4]]) {
        self.gpu = None; // drop the old swapchain; the caller picks scene-GPU or core presenting afterwards
        SURF.with(|s| {
            let mut s = s.borrow_mut();
            unsafe { for x in s.drain(..) { DeleteObject(x.bmp); DeleteDC(x.dc); } }
            for m in mons {
                unsafe {
                    let wdc = GetDC(self.hwnd);
                    let dc = CreateCompatibleDC(wdc);
                    ReleaseDC(self.hwnd, wdc);
                    let mut bi: BITMAPINFO = std::mem::zeroed();
                    bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                    bi.bmiHeader.biWidth = m[2]; bi.bmiHeader.biHeight = -m[3];
                    bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32; bi.bmiHeader.biCompression = BI_RGB;
                    let mut bits: *mut core::ffi::c_void = null_mut();
                    let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                    SelectObject(dc, bmp);
                    s.push(Surface { dc, bmp, bits: bits as *mut u32, rect: *m });
                }
            }
        });
    }

    /// Core presents the CPU buffers through its own swapchain on the wallpaper window (fallback route).
    pub fn enable_present_gpu(&mut self) {
        if std::env::var_os("ALEXANDRIA_GDI").is_some() { return; }
        let (_, _, sw, sh) = vscreen();
        self.gpu = crate::gpu::Gpu::new(self.hwnd, sw as u32, sh as u32);
        crate::log(&match &self.gpu { Some(g) => format!("core presents CPU frames via GPU on {} ({}x{})", g.name, sw, sh), None => "core GPU present unavailable, using GDI (invisible on this Windows build)".into() });
    }

    /// One child window per monitor for the scenes crate to put its own swapchain on.
    pub fn make_children(&mut self, mons: &[[i32; 4]]) -> Vec<HWND> {
        self.drop_children();
        unsafe {
            let inst = GetModuleHandleW(null());
            let cls = wide("AlexandriaWpCore");
            for m in mons {
                let h = CreateWindowExW(WS_EX_NOACTIVATE, cls.as_ptr(), null(), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
                    m[0], m[1], m[2], m[3], self.hwnd, null_mut(), inst, null());
                if h.is_null() { self.drop_children(); return vec![]; }
                self.children.push(h);
            }
        }
        self.children.clone()
    }
    pub fn drop_children(&mut self) { unsafe { for h in self.children.drain(..) { DestroyWindow(h); } } }
    /// Free the CPU-side DIBs when the scenes crate presents by itself.
    pub fn free_dibs(&mut self) { SURF.with(|s| unsafe { for x in s.borrow_mut().drain(..) { DeleteObject(x.bmp); DeleteDC(x.dc); } }); }

    pub fn with_buf<R>(&self, i: usize, f: impl FnOnce(&mut [u32]) -> R) -> Option<R> {
        SURF.with(|s| {
            let s = s.borrow();
            let sf = s.get(i)?;
            if sf.bits.is_null() { return None; }
            let n = (sf.rect[2] * sf.rect[3]) as usize;
            Some(f(unsafe { std::slice::from_raw_parts_mut(sf.bits, n) }))
        })
    }

    /// Flip the swapchain after all monitors were uploaded (no-op for the GDI fallback).
    pub fn flip(&self) { if let Some(g) = &self.gpu { g.flip(); } }

    pub fn present(&self, i: usize) {
        SURF.with(|s| {
            let s = s.borrow();
            if let Some(sf) = s.get(i) {
                if let Some(g) = &self.gpu { g.upload(sf.rect[0], sf.rect[1], sf.rect[2], sf.rect[3], sf.bits); return; }
                unsafe {
                    let dc = GetDC(self.hwnd);
                    let ok = BitBlt(dc, sf.rect[0], sf.rect[1], sf.rect[2], sf.rect[3], sf.dc, 0, 0, SRCCOPY);
                    let err = windows_sys::Win32::Foundation::GetLastError();
                    thread_local! { static N: std::cell::Cell<u32> = std::cell::Cell::new(0); }
                    N.with(|n| { if n.get() < 2 { n.set(n.get() + 1); crate::log(&format!("present: dc={:?} bitblt={} err={} vis={} iconic={}", dc, ok, err, IsWindowVisible(self.hwnd), IsIconic(self.hwnd))); } });
                    ReleaseDC(self.hwnd, dc);
                }
            }
        });
    }
}







