//! compare ref.png mine.png out.png : crops both to 1920x1080 (top-left), prints the difference and writes
//! a 2x2 sheet (reference | ours / difference x4 | blank) at half size.
fn load(p: &str) -> (Vec<u8>, usize, usize) {
    let d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(p).unwrap()));
    let mut r = d.read_info().unwrap();
    let mut b = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut b).unwrap();
    let ch = i.color_type.samples();
    let (w, h) = (i.width as usize, i.height as usize);
    let mut rgb = vec![0u8; 1920 * 1080 * 3];
    for y in 0..1080.min(h) { for x in 0..1920.min(w) { for c in 0..3 { rgb[(y * 1920 + x) * 3 + c] = b[(y * w + x) * ch + c]; } } }
    (rgb, w, h)
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (r, _, _) = load(&a[0]);
    let (m, _, _) = load(&a[1]);
    let n = 1920 * 1080;
    let mut sum = 0u64; let mut big = 0usize; let mut diff = vec![0u8; n * 3];
    for i in 0..n {
        let mut mx = 0;
        for c in 0..3 { let d = (r[i * 3 + c] as i32 - m[i * 3 + c] as i32).abs(); sum += d as u64; mx = mx.max(d); diff[i * 3 + c] = (d * 4).min(255) as u8; }
        if mx > 24 { big += 1; }
    }
    println!("mean abs diff {:.3} / 255, {:.3}% of pixels differ by >24", sum as f64 / (n * 3) as f64, big as f64 * 100.0 / n as f64);
    let mut sheet = vec![30u8; 1920 * 1080 * 3];
    let put = |sheet: &mut Vec<u8>, src: &Vec<u8>, ox: usize, oy: usize| {
        for y in 0..540 { for x in 0..960 { for c in 0..3 {
            let mut s = 0u32;
            for (dy, dx) in [(0, 0), (0, 1), (1, 0), (1, 1)] { s += src[((y * 2 + dy) * 1920 + x * 2 + dx) * 3 + c] as u32; }
            sheet[((oy + y) * 1920 + ox + x) * 3 + c] = (s / 4) as u8;
        } } }
    };
    put(&mut sheet, &r, 0, 0); put(&mut sheet, &m, 960, 0); put(&mut sheet, &diff, 0, 540);
    let f = std::fs::File::create(&a[2]).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), 1920, 1080);
    e.set_color(png::ColorType::Rgb); e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&sheet).unwrap();
}
