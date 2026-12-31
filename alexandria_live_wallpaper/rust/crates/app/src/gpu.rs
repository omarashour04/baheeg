//! GPU presentation: a D3D11 flip-model swapchain on the wallpaper window. The CPU buffers are uploaded to the
//! back buffer. Needed because GDI drawing into a child of the wallpaper WorkerW is not composited on this Windows
//! build (verified: BitBlt succeeds, nothing shows), while a DXGI swapchain in the same window is.
use windows::core::Interface;
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

pub struct Gpu { ctx: ID3D11DeviceContext, sc: IDXGISwapChain1, pub name: String }

impl Gpu {
    pub fn new(hwnd: *mut core::ffi::c_void, w: u32, h: u32) -> Option<Gpu> {
        unsafe {
            let mut dev: Option<ID3D11Device> = None;
            let mut ctx: Option<ID3D11DeviceContext> = None;
            D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None,
                D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).ok()?;
            let (dev, ctx) = (dev?, ctx?);
            let dxgi: IDXGIDevice = dev.cast().ok()?;
            let adapter = dxgi.GetAdapter().ok()?;
            let name = String::from_utf16_lossy(&adapter.GetDesc().ok()?.Description).trim_end_matches('\0').to_string();
            let factory: IDXGIFactory2 = adapter.GetParent().ok()?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: w, Height: h, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 2, SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE, ..Default::default()
            };
            let sc = factory.CreateSwapChainForHwnd(&dev, HWND(hwnd), &desc, None, None).ok()?;
            Some(Gpu { ctx, sc, name })
        }
    }

    /// Copy a w*h BGRA block (rows `pitch` bytes apart) to the back buffer at (x, y).
    pub fn upload(&self, x: i32, y: i32, w: i32, h: i32, bits: *const u32) {
        unsafe {
            let b = D3D11_BOX { left: x as u32, top: y as u32, front: 0, right: (x + w) as u32, bottom: (y + h) as u32, back: 1 };
            let Ok(back) = self.sc.GetBuffer::<ID3D11Texture2D>(0) else { return };
            self.ctx.UpdateSubresource(&back, 0, Some(&b), bits as *const _, (w * 4) as u32, 0);
        }
    }

    pub fn flip(&self) { unsafe { let _ = self.sc.Present(0, DXGI_PRESENT(0)); } }
}

