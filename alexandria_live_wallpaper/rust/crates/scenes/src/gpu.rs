//! GPU output stage: the CPU-drawn internal frame is uploaded to the graphics chip, scaled to the window
//! there and presented through a flip-model swapchain on the wallpaper window. Refuses the Windows software
//! driver (WARP / "Microsoft Basic Render Driver"), because that would be the CPU pretending to be a GPU.
use std::ffi::c_void;
use windows::core::Interface;
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

pub struct GpuOut {
    _dev: ID3D11Device,
    sc: IDXGISwapChain1,
    dc: ID2D1DeviceContext,
    src: Option<(ID2D1Bitmap1, u32, u32)>,
    w: u32,
    h: u32,
    pub name: String,
    frames: u32,
}

impl GpuOut {
    pub fn new(hwnd: *mut c_void, w: u32, h: u32) -> Option<GpuOut> {
        unsafe {
            let mut dev: Option<ID3D11Device> = None;
            let force_warp = std::env::var_os("ALX_FORCE_WARP").is_some(); // test hook: proves the software driver is refused
            D3D11CreateDevice(None, if force_warp { D3D_DRIVER_TYPE_WARP } else { D3D_DRIVER_TYPE_HARDWARE }, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None,
                D3D11_SDK_VERSION, Some(&mut dev), None, None).ok()?;
            let dev = dev?;
            let dxgi: IDXGIDevice = dev.cast().ok()?;
            let adapter = dxgi.GetAdapter().ok()?;
            let name = String::from_utf16_lossy(&adapter.GetDesc().ok()?.Description).trim_end_matches('\0').to_string();
            let low = name.to_lowercase();
            if low.contains("basic render") || low.contains("warp") || low.contains("software") { return None; }
            let factory: IDXGIFactory2 = adapter.GetParent().ok()?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: w, Height: h, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 2, SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE, ..Default::default()
            };
            let sc = factory.CreateSwapChainForHwnd(&dev, HWND(hwnd), &desc, None, None).ok()?;
            let fac: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).ok()?;
            let d2 = fac.CreateDevice(&dxgi).ok()?;
            let dc = d2.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE).ok()?;
            Some(GpuOut { _dev: dev, sc, dc, src: None, w, h, name, frames: 0 })
        }
    }

    /// Upload the internal frame (premultiplied BGRA8, `iw` x `ih`), scale it to the window, present.
    pub fn present(&mut self, data: &[u8], iw: u32, ih: u32) -> bool {
        unsafe {
            if data.len() < (iw * ih * 4) as usize { return false; }
            let need = !matches!(&self.src, Some((_, w, h)) if *w == iw && *h == ih);
            if need {
                let p = D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R8G8B8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE }, // tiny-skia byte order is R,G,B,A
                    dpiX: 96.0, dpiY: 96.0, bitmapOptions: D2D1_BITMAP_OPTIONS_NONE, colorContext: std::mem::ManuallyDrop::new(None),
                };
                let Ok(b) = self.dc.CreateBitmap(D2D_SIZE_U { width: iw, height: ih }, None, 0, &p) else { return false };
                self.src = Some((b, iw, ih));
            }
            let Some((src, _, _)) = &self.src else { return false };
            if src.CopyFromMemory(None, data.as_ptr() as *const c_void, iw * 4).is_err() { return false; }
            let Ok(back) = self.sc.GetBuffer::<IDXGISurface>(0) else { return false };
            let tp = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
                dpiX: 96.0, dpiY: 96.0, bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                colorContext: std::mem::ManuallyDrop::new(None),
            };
            let Ok(tb) = self.dc.CreateBitmapFromDxgiSurface(&back, Some(&tp)) else { return false };
            self.dc.SetTarget(&tb);
            self.dc.BeginDraw();
            let dest = D2D_RECT_F { left: 0.0, top: 0.0, right: self.w as f32, bottom: self.h as f32 };
            let mode = if iw == self.w && ih == self.h { D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR } else { D2D1_INTERPOLATION_MODE_LINEAR };
            self.dc.DrawBitmap(src, Some(&dest), 1.0, mode, None, None);
            let ok = self.dc.EndDraw(None, None).is_ok();
            self.dc.SetTarget(None);
            if !ok { return false; }
            self.frames += 1;
            if let Some(p) = std::env::var_os("ALX_GPU_DUMP") {
                if self.frames == 20 { self.dump(&back, std::path::Path::new(&p)); }
            }
            self.sc.Present(0, DXGI_PRESENT(0)).is_ok()
        }
    }

    /// Test hook: write the finished back buffer as raw BGRA (w*h*4 bytes) to `path`.
    fn dump(&self, back: &IDXGISurface, path: &std::path::Path) {
        unsafe {
            let Ok(tex) = back.cast::<ID3D11Texture2D>() else { return };
            let mut d = D3D11_TEXTURE2D_DESC::default();
            tex.GetDesc(&mut d);
            d.Usage = D3D11_USAGE_STAGING; d.BindFlags = 0; d.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32; d.MiscFlags = 0;
            let mut st: Option<ID3D11Texture2D> = None;
            if self._dev.CreateTexture2D(&d, None, Some(&mut st)).is_err() { return; }
            let Some(st) = st else { return };
            let Ok(ctx) = self._dev.GetImmediateContext() else { return };
            ctx.CopyResource(&st, &tex);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            if ctx.Map(&st, 0, D3D11_MAP_READ, 0, Some(&mut m)).is_err() { return; }
            let mut out = Vec::with_capacity((d.Width * d.Height * 4) as usize);
            for y in 0..d.Height as usize {
                let row = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), d.Width as usize * 4);
                out.extend_from_slice(row);
            }
            ctx.Unmap(&st, 0);
            let _ = std::fs::write(path, out);
        }
    }
}
