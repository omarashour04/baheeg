use scenes::internals::*;
use std::time::Instant;
fn main() {
    let base = sk::Transform::identity();
    let mut c = Canvas::new(1920, 1080, base);
    c.fs("#456"); c.fr(0.0, 0.0, 1920.0, 1080.0);
    let snap = c.snapshot();
    let mut t = |name: &str, f: &mut dyn FnMut(&mut Canvas)| {
        let mut best = f64::MAX;
        for _ in 0..30 { let t0 = Instant::now(); f(&mut c); best = best.min(t0.elapsed().as_secs_f64() * 1000.0); }
        println!("{:>24} {:7.2} ms (best of 30)", name, best);
    };
    t("fr solid opaque", &mut |c| { c.fs("#336699"); c.fr(0.0, 0.0, 1920.0, 1080.0); });
    t("fr solid alpha", &mut |c| { c.fs("rgba(10,20,30,.5)"); c.fr(0.0, 0.0, 1920.0, 1080.0); });
    t("fr linear grad", &mut |c| { c.fs(lg(0.0, 0.0, 0.0, 1080.0, &[(0.0, "#fff"), (1.0, "#000")])); c.fr(0.0, 0.0, 1920.0, 1080.0); });
    t("fr radial grad", &mut |c| { c.fs(rg(900.0, 500.0, 10.0, 520.0, &[(0.0, "rgba(255,255,255,.6)"), (1.0, "rgba(255,255,255,0)")])); c.fr(380.0, 0.0, 1050.0, 1050.0); });
    t("layer blit full", &mut |c| { c.layer(&snap); });
    t("atop alpha fill", &mut |c| { c.comp(Comp::Atop); c.fs("rgba(10,20,30,.3)"); c.fr(0.0, 0.0, 1920.0, 1080.0); c.comp(Comp::Over); });
    t("lighter glow", &mut |c| { c.comp(Comp::Lighter); glow(c, 900.0, 500.0, 200.0, "255,225,150", 0.7); c.comp(Comp::Over); });
    t("circle fill x100", &mut |c| { c.fs("#fff"); for i in 0..100 { c.begin(); c.circle(i as f32 * 10.0, 300.0, 20.0); c.fill(); } });
    t("stroke path x100", &mut |c| { c.ss("#fff"); c.lw(2.0); for i in 0..100 { c.begin(); c.mt(i as f32 * 10.0, 100.0); c.lt(i as f32 * 10.0 + 50.0, 200.0); c.stroke(); } });
}
