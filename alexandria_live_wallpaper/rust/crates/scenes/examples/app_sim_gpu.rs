use scenes::*;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = |k: &str, d: &str| a.iter().find_map(|x| x.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
    let (w, h) = (1920u32, 1080u32);
    let view = match g("view", "harbour").as_str() { "raml" => View::Raml, "auto" => View::Auto, _ => View::Harbour };
    let weather = match g("weather", "rain").as_str() { "clear" => Weather::Clear, "rain" => Weather::Rain, _ => Weather::Live };
    let hour: f32 = g("hour", "22").parse().unwrap();
    let q: f32 = g("q", "1.0").parse().unwrap();
    let n: usize = g("frames", "200").parse().unwrap();
    let gpu = g("gpu", "1") == "1";
    unsafe {
        let hi = GetModuleHandleW(None).unwrap();
        let cls = w!("STATIC");
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), cls, w!("t"), WS_POPUP, -4000, -4000, w as i32, h as i32, None, None, Some(hi.into()), None).unwrap();
        let mut r = Renderer::new(w, h);
        r.set_max_scale(q);
        let attached = gpu && r.attach_gpu(hwnd.0, w, h);
        println!("gpu attached: {} ({:?})", attached, r.gpu_name());
        let mut buf = vec![0u32; (w * h) as usize];
        let mut ms = vec![];
        for i in 0..n {
            let t = i as f64 / 45.0;
            let inp = Inputs { view, rotate_s: 0, weather, live_wx: None, hud: false, local_secs_of_day: hour * 3600.0 + t as f32 };
            let t0 = std::time::Instant::now();
            if attached { r.render_gpu(t, &inp); } else { r.render(t, &inp, &mut buf); }
            ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        let first = ms[..5].to_vec();
        let mut s = ms[10..].to_vec(); s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let m = s.len();
        println!("first frames {:?}", first.iter().map(|v| (v * 10.0).round() / 10.0).collect::<Vec<_>>());
        println!("avg {:.1} median {:.1} p99 {:.1} worst {:.1} ms", s.iter().sum::<f64>() / m as f64, s[m / 2], s[m * 99 / 100], s[m - 1]);
    }
}
