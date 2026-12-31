# scenes crate: contract with the window code

Crate `scenes` (rust/crates/scenes) draws the whole wallpaper frame on the CPU (tiny-skia), no browser, no GPU.

```rust
let mut r = scenes::Renderer::new(w, h);           // output size in pixels
r.render(t_seconds, &Inputs{..}, &mut buf);        // buf: &mut [u32], 0x00RRGGBB, len w*h
r.resize(w, h); r.size(); r.tram() -> TramInfo; r.wanted_fps() // 15
r.set_max_scale(q)       // internal render scale cap (default 1.0); output is stretched to w*h
r.set_test_clock(TestClock{unix_secs, sunrise_sunset_min, freeze}) // for repeatable PNGs
```
- `Inputs{view, rotate_s, weather, live_wx, hud, local_secs_of_day}`; View::Auto rotates every `rotate_s` with a 0.6 s black fade.
- Sky, sun/moon, clouds, weather, tram and all 7 views are inside; the caller only presents the buffer.
- Tram phases keep the Python names: approaching, stopping, doors_open, doors_closing, departing, idle.
- Text (HUD, signs) uses C:\Windows\Fonts\arialbd.ttf if present, else text is skipped.
- Cost at 1080p on a busy i7: day 20-32 ms/frame, night or rain 45-55 ms (glows and rain cover the whole screen); `set_max_scale(0.75)` or lower fps cuts it. Interface unchanged.
- Tools: `examples/render.rs` (PNG of any view/hour/weather), `examples/compare.rs` (diff sheet), `compare/` has reference-vs-Rust sheets (left Chrome original, right Rust, bottom-left diff x4).

## GPU output (added, the CPU `render(buf)` route is unchanged and stays the fallback)
- `Renderer::attach_gpu(hwnd: *mut c_void, w: u32, h: u32) -> bool` — give the renderer the window (physical px size). It creates a D3D11 flip-model swapchain on it plus a Direct2D context. Returns false when there is no usable hardware GPU, or when Windows would use its software driver (WARP / "Microsoft Basic Render Driver"). Then keep using `render(buf)`.
- `Renderer::render_gpu(t: f64, &Inputs) -> bool` — draws the frame (same scene code, same picture) and presents it on the attached window: the internal frame (BGRA, at `set_max_scale` size) is uploaded and scaled to the window by the graphics chip (bilinear). Returns false when no GPU is attached or the device was lost; the GPU route is then dropped and the caller must fall back to `render(buf)` (and may call `attach_gpu` again later). The caller does not touch the window while attached.
- `Renderer::gpu_name() -> Option<String>`, `Renderer::detach_gpu()`.
- Today only the last step (upload, scaling, present) is on the GPU; scene drawing is still on the CPU. Moving the full-screen passes (sky copy, tint, compose) onto the GPU is the next step and will not change this interface.
- `tram()`, `set_max_scale()` and `wanted_fps()` mean the same on both routes. `wanted_fps()` is 15 only for scenes asking for less; core decides the real rate (45 fps target).
