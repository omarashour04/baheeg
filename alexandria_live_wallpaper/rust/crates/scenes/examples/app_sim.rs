use scenes::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = |k: &str, d: &str| a.iter().find_map(|x| x.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
    let view = match g("view", "auto").as_str() { "harbour" => View::Harbour, "raml" => View::Raml, "biblio" => View::Biblio, "aerial" => View::Aerial, "qaitbay" => View::Qaitbay, "stanley" => View::Stanley, "montaza" => View::Montaza, _ => View::Auto };
    let weather = match g("weather", "live").as_str() { "clear" => Weather::Clear, "rain" => Weather::Rain, _ => Weather::Live };
    let hour: f32 = g("hour", "7.08").parse().unwrap();
    let live = g("wx", "none") == "some";
    let (w, h) = (1920u32, 1080u32);
    let mut r = Renderer::new(w, h);
    let mut buf = vec![0u32; (w * h) as usize];
    let start = std::time::Instant::now();
    let mut worst = 0f64; let mut tot = 0f64; let n: usize = g("frames", "120").parse().unwrap();
    let mut ms = vec![];
    for i in 0..n {
        let t = i as f64 / 45.0;
        let lw = if live { Some(LiveWx { temp_c: 14.0, wmo_code: 61, wind_kmh: 18.0 }) } else { None };
        let inp = Inputs { view, rotate_s: 1200, weather, live_wx: lw, hud: false, local_secs_of_day: hour * 3600.0 + t as f32 };
        let t0 = std::time::Instant::now();
        r.render(t, &inp, &mut buf);
        let d = t0.elapsed().as_secs_f64() * 1000.0;
        ms.push(d); tot += d; if d > worst { worst = d; }
    }
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{} frames avg {:.1} ms median {:.1} p99 {:.1} worst {:.1} (wall {:.1}s)", n, tot / n as f64, ms[n / 2], ms[(n * 99 / 100).min(n - 1)], worst, start.elapsed().as_secs_f64());
}
