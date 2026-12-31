//! Montaza Palace and gardens.
use crate::canvas::*;
use crate::kit::*;
use std::f32::consts::PI;

const HOR: f32 = 500.0;
const PB: f32 = 668.0;
const FX: f32 = 1250.0;
const FY: f32 = 826.0;
const GR: f32 = GROUND;
const TAU: f32 = std::f32::consts::TAU;
const CYP: [(f32, f32); 7] = [(780.0, 150.0), (1100.0, 160.0), (1400.0, 150.0), (1700.0, 170.0), (560.0, 120.0), (460.0, 96.0), (1560.0, 140.0)];

struct Walker { x: f32, sp: f32, h: f32, ph: f32, c: &'static str }
struct Drop { a: f32, v: f32, ph: f32 }

pub struct Montaza {
    sea: Layer, pal: Layer, garden: Layer,
    lit: Vec<[f32; 5]>,
    lamps: Vec<(f32, f32)>,
    flag: (f32, f32),
    walkers: Vec<Walker>, drops: Vec<Drop>,
    boat_x: f32,
}
fn empty() -> Layer { Layer { pm: None, ox: 0, oy: 0 } }

fn arch(x: &mut Canvas, cx: f32, y: f32, w: f32, h: f32, fill: &str, rim: Option<&str>) {
    x.fs(fill);
    x.begin(); x.mt(cx - w / 2.0, y + h); x.lt(cx - w / 2.0, y + w / 2.0); x.arc(cx, y + w / 2.0, w / 2.0, PI, 0.0); x.lt(cx + w / 2.0, y + h); x.fill();
    if let Some(rim) = rim {
        x.ss(rim); x.lw(2.5);
        x.begin(); x.arc(cx, y + w / 2.0, w / 2.0 + 3.0, PI, 0.0); x.stroke();
    }
}

impl Montaza {
    pub fn new() -> Montaza {
        let cols = ["#3b3f4a", "#5a4a3c", "#2f4a5a", "#6a3f3f", "#4b4b55"];
        let mut r = Rnd::new(5);
        let mut walkers = vec![];
        for i in 0..5 {
            let x = r.f() * W;
            let a = 8.0 + r.f() * 9.0;
            let sp = a * if r.f() < 0.5 { -1.0 } else { 1.0 };
            let h = 36.0 + r.f() * 8.0;
            let ph = r.f() * 6.0;
            walkers.push(Walker { x, sp, h, ph, c: cols[i % 5] });
        }
        let mut r = Rnd::new(7);
        let mut drops = vec![];
        for _ in 0..70 { let a = r.f() * 6.28; let v = 0.7 + r.f() * 0.5; let ph = r.f(); drops.push(Drop { a, v, ph }); }
        Montaza { sea: empty(), pal: empty(), garden: empty(), lit: vec![], lamps: vec![], flag: (0.0, 0.0), walkers, drops, boat_x: 200.0 }
    }
}

impl Scene for Montaza {
    fn build(&mut self, cx: &Ctx) {
        let mut ax = cx.layer();
        let mut bx = cx.layer();
        let mut gx = cx.layer();
        let mut r = Rnd::new(21);
        self.lit.clear(); self.lamps.clear();
        // sea
        ax.fs(lg(0.0, HOR, 0.0, 720.0, &[(0.0, "#9bd6f0"), (0.2, "#5ab4e2"), (0.7, "#2f88c8"), (1.0, "#1f6aa8")]));
        ax.fr(0.0, HOR, W, 720.0 - HOR);
        ax.fs(lg(0.0, HOR, 0.0, HOR + 30.0, &[(0.0, "rgba(255,255,255,.55)"), (1.0, "rgba(255,255,255,0)")]));
        ax.fr(0.0, HOR, W, 30.0);
        ax.fs("rgba(190,205,216,.6)");
        ax.begin(); ax.mt(0.0, HOR); ax.qt(160.0, HOR - 24.0, 330.0, HOR); ax.fill();
        // bluff
        bx.fs(lg(0.0, PB - 20.0, 0.0, PB + 60.0, &[(0.0, "#8f8a6a"), (1.0, "#6f6a50")]));
        bx.begin(); bx.mt(560.0, PB + 40.0); bx.qt(700.0, PB - 6.0, 860.0, PB - 14.0); bx.lt(W, PB - 14.0); bx.lt(W, PB + 120.0); bx.lt(560.0, PB + 120.0); bx.close(); bx.fill();
        for _ in 0..60 {
            bx.fs(if r.f() < 0.5 { "rgba(255,240,200,.14)" } else { "rgba(40,30,15,.18)" });
            let (a, b, c2, d, e) = (r.f(), r.f(), r.f(), r.f(), r.f());
            bx.begin(); bx.ell(700.0 + a * 1220.0, PB + b * 100.0, 6.0 + c2 * 18.0, 3.0 + d * 7.0, e, 0.0, TAU); bx.fill();
        }
        let mut x = 640.0f32;
        while x < 860.0 {
            let hh = 40.0 + r.f() * 50.0;
            bx.fs("#2f6a3c");
            bx.begin(); bx.mt(x, PB + 10.0); bx.lt(x + 13.0, PB - hh); bx.lt(x + 26.0, PB + 10.0); bx.fill();
            x += 26.0;
        }
        // palace
        let (px, pw, top) = (860.0f32, 780.0f32, PB - 262.0);
        let wall = lg(0.0, top, 0.0, PB, &[(0.0, "#f0dfa8"), (1.0, "#e3cc8c")]);
        bx.fs("rgba(50,40,20,.22)"); bx.fr(px + 10.0, top + 14.0, pw, 262.0);
        bx.fs(wall); bx.fr(px, top, pw, 262.0);
        bx.fs("#c9b274"); bx.fr(px - 8.0, top - 14.0, pw + 16.0, 14.0);
        bx.fs("#b5503a"); bx.fr(px - 8.0, top - 26.0, pw + 16.0, 12.0);
        let mut x = px - 8.0;
        while x < px + pw + 8.0 { bx.fs("rgba(60,20,10,.25)"); bx.fr(x, top - 26.0, 1.5, 12.0); x += 10.0; }
        bx.fs("rgba(120,95,40,.35)"); bx.fr(px, top + 94.0, pw, 4.0); bx.fr(px, top + 180.0, pw, 4.0);
        for i in 0..14 {
            let cxx = px + 34.0 + i as f32 * 55.5;
            if cxx > 1160.0 && cxx < 1340.0 { continue; }
            arch(&mut bx, cxx, top + 196.0, 34.0, 60.0, "#5a4630", Some("#d2bd82"));
        }
        for i in 0..14 {
            let cxx = px + 34.0 + i as f32 * 55.5;
            if cxx > 1160.0 && cxx < 1340.0 { continue; }
            arch(&mut bx, cxx, top + 108.0, 26.0, 58.0, "#4b6a74", Some("#d2bd82"));
            bx.fs("rgba(255,255,255,.25)"); bx.fr(cxx - 10.0, top + 124.0, 6.0, 36.0);
            bx.fs("#8a6a3a"); bx.fr(cxx - 16.0, top + 160.0, 32.0, 5.0);
            self.lit.push([cxx - 13.0, top + 128.0, 26.0, 34.0, r.f()]);
            arch(&mut bx, cxx, top + 22.0, 22.0, 52.0, "#4b6a74", Some("#d2bd82"));
            self.lit.push([cxx - 11.0, top + 34.0, 22.0, 38.0, r.f()]);
        }
        bx.fs("#f6ead0"); bx.fr(1156.0, top - 6.0, 188.0, 268.0);
        bx.fs("rgba(120,95,40,.25)"); bx.fr(1156.0, top - 6.0, 6.0, 268.0);
        for i in 0..3 { arch(&mut bx, 1188.0 + i as f32 * 62.0, top + 196.0, 44.0, 68.0, "#3d2f22", Some("#c9b274")); }
        for i in 0..3 {
            let ax2 = 1188.0 + i as f32 * 62.0;
            arch(&mut bx, ax2, top + 98.0, 40.0, 70.0, "#4b6a74", Some("#c9b274"));
            self.lit.push([ax2 - 17.0, top + 120.0, 34.0, 52.0, r.f()]);
        }
        bx.fs("#b5503a"); bx.begin(); bx.mt(1148.0, top - 6.0); bx.lt(1250.0, top - 58.0); bx.lt(1352.0, top - 6.0); bx.fill();
        bx.fs("#e8d6a0"); bx.begin(); bx.mt(1170.0, top - 6.0); bx.lt(1250.0, top - 44.0); bx.lt(1330.0, top - 6.0); bx.fill();
        for dx in [900.0f32, 1600.0] {
            bx.fs("#e8d6a0"); bx.fr(dx - 34.0, top - 60.0, 68.0, 34.0);
            bx.fs(lg(dx - 34.0, 0.0, dx + 34.0, 0.0, &[(0.0, "#6fb0a2"), (1.0, "#3d7f74")]));
            bx.begin(); bx.arc(dx, top - 60.0, 36.0, PI, 0.0); bx.fill();
            bx.fs("#d9c88a"); bx.fr(dx - 1.5, top - 110.0, 3.0, 16.0);
        }
        // tower
        let (tx, tw, tt) = (1440.0f32, 96.0f32, top - 175.0);
        bx.fs("rgba(50,40,20,.22)"); bx.fr(tx + 8.0, tt + 10.0, tw, PB - tt - 10.0);
        bx.fs(lg(tx, 0.0, tx + tw, 0.0, &[(0.0, "#f2e2ae"), (0.7, "#e2cc8c"), (1.0, "#b8a366")]));
        bx.fr(tx, tt, tw, PB - tt);
        bx.fs("rgba(120,95,40,.3)");
        let mut yy = tt + 60.0; while yy < PB - 20.0 { bx.fr(tx, yy, tw, 3.0); yy += 64.0; }
        let mut yy = tt + 86.0;
        while yy < PB - 90.0 {
            arch(&mut bx, tx + tw / 2.0, yy, 18.0, 34.0, "#4b6a74", Some("#c9b274"));
            self.lit.push([tx + tw / 2.0 - 8.0, yy + 10.0, 16.0, 24.0, r.f()]);
            yy += 64.0;
        }
        bx.fs("#d2bd82"); bx.fr(tx - 10.0, tt - 6.0, tw + 20.0, 12.0);
        bx.fs("#f4e8c2"); bx.fr(tx - 4.0, tt - 52.0, tw + 8.0, 48.0);
        for i in 0..4 {
            arch(&mut bx, tx + 8.0 + i as f32 * 27.0, tt - 48.0, 20.0, 44.0, "#3d2f22", None);
            self.lit.push([tx - 2.0 + i as f32 * 27.0, tt - 40.0, 20.0, 34.0, 0.1 + i as f32 * 0.1]);
        }
        bx.fs("#d2bd82"); bx.fr(tx - 10.0, tt - 58.0, tw + 20.0, 10.0);
        bx.fs(lg(tx - 10.0, 0.0, tx + tw + 10.0, 0.0, &[(0.0, "#d4623f"), (1.0, "#8f3a28")]));
        bx.begin(); bx.mt(tx - 12.0, tt - 58.0); bx.lt(tx + tw / 2.0, tt - 150.0); bx.lt(tx + tw + 12.0, tt - 58.0); bx.fill();
        bx.fs("#e8c860"); bx.fr(tx + tw / 2.0 - 1.5, tt - 178.0, 3.0, 32.0);
        bx.begin(); bx.arc(tx + tw / 2.0, tt - 150.0, 5.0, 0.0, TAU); bx.fill();
        self.flag = (tx + tw / 2.0 + 1.0, tt - 178.0);
        // gardens
        gx.fs(lg(0.0, PB + 8.0, 0.0, GR, &[(0.0, "#5fa24a"), (0.5, "#4f9140"), (1.0, "#3f8338")]));
        gx.fr(0.0, PB + 8.0, W, GR - PB - 8.0);
        for (y, hh) in [(724.0f32, 18.0f32), (792.0, 20.0), (868.0, 24.0)] {
            gx.fs(lg(0.0, y, 0.0, y + hh, &[(0.0, "#eadcb0"), (1.0, "#b8a674")])); gx.fr(0.0, y, W, hh);
            gx.fs("rgba(60,45,25,.3)"); gx.fr(0.0, y + hh, W, 3.0);
            gx.fs("rgba(255,255,255,.35)"); gx.fr(0.0, y, W, 3.0);
        }
        for i in 0..40 {
            gx.fs(if i % 2 == 1 { "rgba(255,255,255,.04)" } else { "rgba(0,40,0,.05)" });
            gx.fr(i as f32 * 50.0, PB + 8.0, 50.0, GR - PB - 8.0);
        }
        let bed = ["#e5533d", "#f2c14e", "#e873a8", "#f5f1e0", "#b06ad8"];
        for y in [702.0f32, 768.0, 838.0] {
            let mut x = 0.0f32;
            while x < W {
                if !(x > 1170.0 && x < 1330.0) {
                    let col = bed[((x / 14.0) as usize) % 5];
                    gx.fs("#2f6a38"); gx.fr(x, y - 4.0, 14.0, 10.0);
                    gx.fs(col); gx.begin(); gx.arc(x + 7.0, y, 4.4, 0.0, TAU); gx.fill();
                }
                x += 14.0;
            }
        }
        gx.fs("#e9dfc2");
        gx.begin(); gx.mt(1190.0, PB + 8.0); gx.lt(1310.0, PB + 8.0); gx.lt(1340.0, GR); gx.lt(1160.0, GR); gx.fill();
        gx.ss("rgba(100,80,40,.35)"); gx.lw(2.0);
        let mut y = PB + 20.0;
        while y < GR { let f = (y - PB) / (GR - PB); gx.begin(); gx.mt(1190.0 - 30.0 * f, y); gx.lt(1310.0 + 30.0 * f, y); gx.stroke(); y += 16.0; }
        gx.fs("#efe6cc"); gx.begin(); gx.ell(FX, FY + 8.0, 132.0, 34.0, 0.0, 0.0, TAU); gx.fill();
        gx.fs("#bdb292"); gx.begin(); gx.ell(FX, FY + 10.0, 120.0, 28.0, 0.0, 0.0, TAU); gx.fill();
        gx.fs(lg(0.0, FY - 10.0, 0.0, FY + 36.0, &[(0.0, "#5fb2d6"), (1.0, "#3d8fbb")]));
        gx.begin(); gx.ell(FX, FY + 8.0, 112.0, 24.0, 0.0, 0.0, TAU); gx.fill();
        gx.fs("#d9ceae"); gx.rr(FX - 10.0, FY - 30.0, 20.0, 36.0, 4.0); gx.fill();
        gx.begin(); gx.ell(FX, FY - 30.0, 24.0, 6.0, 0.0, 0.0, TAU); gx.fill();
        for (x, hh) in CYP {
            gx.fs("rgba(20,40,20,.3)"); gx.begin(); gx.ell(x + 14.0, PB + hh * 0.2 + 30.0, 18.0, 6.0, 0.0, 0.0, TAU); gx.fill();
        }
        promenade(&mut gx, GR, "#e0d6b8", "#cfc4a4", 6);
        gx.fs("#efe5c6"); gx.fr(0.0, GR - 12.0, W, 8.0);
        let mut x = 0.0f32;
        while x < W {
            gx.fs("#e8dec0"); gx.fr(x + 4.0, GR - 32.0, 10.0, 20.0);
            gx.fs("#d2c7a4"); gx.fr(x + 2.0, GR - 34.0, 14.0, 4.0);
            x += 44.0;
        }
        gx.fs("#efe5c6"); gx.fr(0.0, GR - 40.0, W, 6.0);
        for lx in [300.0f32, 900.0, 1620.0] { self.lamps.push(lamp(&mut gx, lx, GR, 782.0, if lx < 1000.0 { 1.0 } else { -1.0 })); }
        self.sea = ax.into_layer(); self.pal = bx.into_layer(); self.garden = gx.into_layer();
    }

    fn draw(&mut self, c: &mut Canvas, env: &Env) {
        let (t, dt, wd) = (env.t, env.dt, env.st.wd);
        c.layer(&self.sea);
        waves(c, t, env, HOR + 14.0, PB + 30.0, &WaveOpts { lines: 12, amp: 0.9, x1: 900.0, ..Default::default() });
        self.boat_x += 5.0 * dt * 3.0; if self.boat_x > 900.0 { self.boat_x = -120.0; }
        boat(c, self.boat_x, 600.0, 1.0, 0.8, t, "#c0563a");
        c.layer(&self.pal);
        let f = self.flag;
        c.fs("#d9433b");
        c.begin(); c.mt(f.0, f.1);
        let mut i = 0; while i <= 30 { c.lt(f.0 + i as f32 * 1.6, f.1 + (t * 4.0 + i as f32 * 0.3).sin() * 3.0); i += 5; }
        let mut i = 30; while i >= 0 { c.lt(f.0 + i as f32 * 1.6, f.1 + 18.0 + (t * 4.0 + i as f32 * 0.3).sin() * 3.0); i -= 5; }
        c.fill();
        c.ss("#3c3f4a"); c.lw(2.5);
        c.begin(); c.mt(f.0, f.1 - 4.0); c.lt(f.0, f.1 + 30.0); c.stroke();
        c.layer(&self.garden);
        for (i, p) in CYP.iter().enumerate() { cypress(c, p.0 + 14.0, PB + p.1 * 0.2 + 30.0, p.1, t, wd, i as f32); }
        // fountain
        c.fs("rgba(235,248,255,.9)");
        for d in &self.drops {
            let u = (t * d.v * 0.55 + d.ph).rem_euclid(1.0);
            let h = 130.0 * (1.0 - (2.0 * u - 1.0).powi(2));
            let sx = d.a.cos() * (0.35 + 0.65 * d.ph) * 70.0 * u;
            let sy = -(h * (0.55 + 0.45 * d.ph)) - 30.0;
            c.alpha(0.85 * (1.0 - u * 0.5));
            c.begin(); c.circle(FX + sx + (t * 3.0 + d.a).sin() * wd * 0.05 * u, FY + sy, 2.2); c.fill();
        }
        c.alpha(1.0);
        c.ss("rgba(235,248,255,.7)"); c.lw(3.0);
        c.begin(); c.mt(FX, FY - 30.0); c.qt(FX + (t * 2.0).sin() * 3.0, FY - 70.0, FX, FY - 110.0 - (t * 5.0).sin() * 3.0); c.stroke();
        c.ss("rgba(255,255,255,.5)"); c.lw(1.6);
        for k in 0..4 {
            let rr_ = (t * 0.5 + k as f32 * 0.25).rem_euclid(1.0);
            c.begin(); c.ell(FX, FY + 8.0, 20.0 + rr_ * 88.0, 5.0 + rr_ * 18.0, 0.0, 0.0, TAU);
            c.alpha(0.6 * (1.0 - rr_)); c.stroke();
        }
        c.alpha(1.0);
        for w in self.walkers.iter_mut() {
            w.x += w.sp * dt; if w.x > W + 30.0 { w.x = -30.0 } if w.x < -30.0 { w.x = W + 30.0 }
            person(c, w.x, GR + 14.0 + ((w.ph * 5.0).rem_euclid(1.0)) * 24.0, w.h, t, w.ph, w.c, if w.sp > 0.0 { 1.0 } else { -1.0 });
        }
        palm(c, 1850.0, GR - 10.0, 300.0, -50.0, t, wd, 9, 1.0);
        palm(c, 740.0, PB + 36.0, 160.0, 22.0, t, wd, 5, 0.55);
        palm(c, 640.0, PB + 34.0, 170.0, -16.0, t, wd, 3, 0.62);
    }

    fn lights(&mut self, c: &mut Canvas, env: &Env) {
        let (n, t, p) = (env.n, env.t, env.p);
        c.alpha((n * (1.0 - p * 0.3)).min(1.0));
        c.fs("#ffd878");
        for w in &self.lit { if w[4] < 0.55 { c.fr(w[0], w[1], w[2], w[3]); } }
        c.comp(Comp::Lighter);
        c.fs(lg(0.0, PB - 300.0, 0.0, PB, &[(0.0, "rgba(255,215,140,0)"), (1.0, "rgba(255,215,140,.28)")]));
        c.fr(860.0, PB - 300.0, 780.0, 300.0);
        glow(c, 1488.0, PB - 380.0, 260.0, "255,225,160", 0.35);
        glow(c, self.flag.0, self.flag.1 + 70.0, 40.0, "255,235,170", 0.5);
        let hue = ((t * 0.4).sin() + 1.0) / 2.0;
        let col = format!("{},{},255", (80.0 + hue * 150.0) as i32, (170.0 + hue * 50.0) as i32);
        glow(c, FX, FY + 4.0, 190.0, &col, 0.5);
        for l in &self.lamps {
            glow(c, l.0, l.1, 200.0, "255,225,140", 0.7);
            c.save(); c.translate(l.0, GR + 36.0); c.scale(1.0, 0.28); glow(c, 0.0, 0.0, 170.0, "255,225,150", 0.5); c.restore();
        }
        let mut x = 60.0f32; while x < W { glow(c, x, GR - 34.0, 28.0, "255,230,170", 0.5); x += 120.0; }
    }
}

fn cypress(c: &mut Canvas, x: f32, base: f32, h: f32, t: f32, wd: f32, ph: f32) {
    let sw = (t * 1.2 + ph).sin() * (1.2 + wd / 14.0);
    c.fs("#1f5a30");
    c.begin(); c.mt(x - 16.0, base); c.qt(x - 20.0 + sw * 0.4, base - h * 0.5, x + sw, base - h); c.qt(x + 20.0 + sw * 0.4, base - h * 0.5, x + 16.0, base); c.fill();
    c.fs("#2f7a40");
    c.begin(); c.mt(x - 6.0, base); c.qt(x - 10.0 + sw * 0.4, base - h * 0.5, x + sw, base - h + 10.0); c.qt(x + 6.0 + sw * 0.4, base - h * 0.5, x + 4.0, base); c.fill();
}
