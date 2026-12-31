//! Render one frame to a PNG without opening any window:
//!   render out.png [view=harbour|biblio|aerial|qaitbay|stanley|montaza|raml] [hour=14.5] [weather=clear|partly|overcast|rain|storm|fog]
//!                   [t=10] [w=1920] [h=1080] [unix=1766966400] [sun=360,1080] [frames=1] [bench=1] [hud=1] [q=1.0]
use scenes::*;
fn main() {
    let mut a = std::env::args().skip(1);
    let out = a.next().unwrap_or("frame.png".into());
    let mut kv = std::collections::HashMap::new();
    for s in a { if let Some((k, v)) = s.split_once('=') { kv.insert(k.to_string(), v.to_string()); } }
    let g = |k: &str, d: &str| kv.get(k).cloned().unwrap_or(d.to_string());
    let (w, h): (u32, u32) = (g("w", "1920").parse().unwrap(), g("h", "1080").parse().unwrap());
    let view = match g("view", "harbour").as_str() {
        "biblio" => View::Biblio, "aerial" => View::Aerial, "qaitbay" => View::Qaitbay, "stanley" => View::Stanley,
        "montaza" => View::Montaza, "raml" => View::Raml, _ => View::Harbour };
    let weather = match g("weather", "clear").as_str() {
        "partly" => Weather::Partly, "overcast" => Weather::Overcast, "rain" => Weather::Rain, "storm" => Weather::Storm, "fog" => Weather::Fog, _ => Weather::Clear };
    let hour: f32 = g("hour", "14").parse().unwrap();
    let t: f64 = g("t", "10").parse().unwrap();
    let frames: usize = g("frames", "1").parse().unwrap();
    let mut r = Renderer::new(w, h);
    r.set_max_scale(g("q", "1.0").parse().unwrap());
    let sun = g("sun", "360,1080");
    let sv: Vec<f32> = sun.split(',').map(|v| v.parse().unwrap()).collect();
    r.set_test_clock(TestClock { unix_secs: Some(g("unix", "1766966400").parse().unwrap()), sunrise_sunset_min: Some((sv[0], sv[1])), freeze: g("freeze", "1") == "1" });
    let inp = Inputs { view, rotate_s: 0, weather, live_wx: None, hud: g("hud", "0") == "1", local_secs_of_day: hour * 3600.0 };
    let mut buf = vec![0u32; (w * h) as usize];
    let t0 = std::time::Instant::now();
    for i in 0..frames {
        r.render(t + i as f64 / 30.0 * if frames > 1 { 1.0 } else { 0.0 }, &inp, &mut buf);
    }
    if frames > 1 { println!("{} frames, {:.2} ms/frame", frames, t0.elapsed().as_secs_f64() * 1000.0 / frames as f64); }
    let mut rgb = Vec::with_capacity(buf.len() * 3);
    for p in &buf { rgb.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]); }
    let f = std::fs::File::create(&out).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgb).unwrap();
}
