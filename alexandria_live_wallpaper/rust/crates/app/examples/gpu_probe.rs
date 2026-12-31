//! GPU surface probe: does a D3D11 flip-model swapchain show up in a child window behind the desktop icons?
//! Usage: gpu_probe [seconds] [--bitblt-fallback]   (solid magenta; prints present results; exits by itself)
use std::time::{Duration, Instant};
use windows::core::{w, Interface, BOOL};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

unsafe extern "system" fn wp(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, w, l) }

fn find_workerw() -> HWND {
    unsafe {
        let progman = FindWindowW(w!("Progman"), None).unwrap_or_default();
        let mut res = 0usize;
        for (a, b) in [(0xDusize, 1isize), (0, 0)] {
            SendMessageTimeoutW(progman, 0x052C, WPARAM(a), LPARAM(b), SMTO_NORMAL, 1000, Some(&mut res));
        }
        static mut FOUND: HWND = HWND(std::ptr::null_mut());
        unsafe extern "system" fn cb(h: HWND, _: LPARAM) -> BOOL {
            if FindWindowExW(Some(h), None, w!("SHELLDLL_DefView"), None).is_ok() {
                if let Ok(x) = FindWindowExW(None, Some(h), w!("WorkerW"), None) { FOUND = x; }
            }
            TRUE
        }
        FOUND = HWND::default();
        let _ = EnumWindows(Some(cb), LPARAM(0));
        if !FOUND.0.is_null() { return FOUND; }
        FindWindowExW(Some(progman), None, w!("WorkerW"), None).unwrap_or(progman)
    }
}

fn main() -> windows::core::Result<()> {
    let secs: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(8);
    unsafe {
        let inst = GetModuleHandleW(None)?;
        let wc = WNDCLASSW { lpfnWndProc: Some(wp), hInstance: inst.into(), lpszClassName: w!("GpuProbe"), ..Default::default() };
        RegisterClassW(&wc);
        let sw = GetSystemMetrics(SM_CXVIRTUALSCREEN); let sh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("GpuProbe"), w!("gpu probe"), WS_POPUP, -32000, -32000, sw, sh, None, None, Some(inst.into()), None)?;
        let wk = find_workerw();
        SetParent(hwnd, Some(wk))?;
        let st = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        SetWindowLongPtrW(hwnd, GWL_STYLE, ((st & !WS_POPUP.0) | WS_CHILD.0 | WS_VISIBLE.0) as isize);
        SetWindowPos(hwnd, None, 0, 0, sw, sh, SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW | SWP_NOACTIVATE)?;
        println!("window {:?} parent {:?} {}x{}", hwnd.0, wk.0, sw, sh);

        let mut dev: Option<ID3D11Device> = None; let mut ctx: Option<ID3D11DeviceContext> = None;
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx))?;
        let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
        let dxgi: IDXGIDevice = dev.cast()?;
        let adapter = dxgi.GetAdapter()?;
        println!("adapter: {}", String::from_utf16_lossy(&adapter.GetDesc()?.Description).trim_end_matches('\0'));
        let factory: IDXGIFactory2 = adapter.GetParent()?;
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: sw as u32, Height: sh as u32, Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2, SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD, AlphaMode: DXGI_ALPHA_MODE_IGNORE, ..Default::default()
        };
        let sc = factory.CreateSwapChainForHwnd(&dev, hwnd, &desc, None, None)?;
        println!("swapchain created (flip-discard) on child of WorkerW");
        let t0 = Instant::now(); let mut n = 0u32; let mut occluded = 0u32; let mut last_hr = S_OK;
        while t0.elapsed() < Duration::from_secs(secs) {
            let bb: ID3D11Texture2D = sc.GetBuffer(0)?;
            let mut rtv: Option<ID3D11RenderTargetView> = None;
            dev.CreateRenderTargetView(&bb, None, Some(&mut rtv))?;
            ctx.ClearRenderTargetView(rtv.as_ref().unwrap(), &[1.0, 0.0, 1.0, 1.0]); // magenta
            let hr = sc.Present(1, DXGI_PRESENT(0));
            if hr == DXGI_STATUS_OCCLUDED { occluded += 1; }
            last_hr = hr; n += 1;
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() { let _ = TranslateMessage(&msg); DispatchMessageW(&msg); }
        }
        println!("presented {} frames in {} s, occluded results: {}, last hr {:#x}", n, secs, occluded, last_hr.0);
        let _ = DestroyWindow(hwnd);
    }
    Ok(())
}

