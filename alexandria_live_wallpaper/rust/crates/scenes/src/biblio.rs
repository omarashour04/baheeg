//! Bibliotheca Alexandrina close view.
use crate::canvas::*;
use crate::kit::*;
use std::f32::consts::PI;

const TAU: f32 = std::f32::consts::TAU;
const HOR: f32 = 560.0;
const CX: f32 = 1130.0;
const RX: f32 = 560.0;
const PLAZA: f32 = 782.0;
const POOL0: f32 = 800.0;
const POOL1: f32 = 896.0;
const GR: f32 = GROUND;
const WALLH: f32 = 262.0;

#[derive(Clone, Copy)]
struct Ell { cx: f32, cy: f32, rx: f32, ry: f32, a: f32 }
const RIM: Ell = Ell { cx: CX, cy: 500.0, rx: RX, ry: 92.0, a: 0.06 };
const ROOF: Ell = Ell { cx: CX, cy: 462.0, rx: RX + 6.0, ry: 118.0, a: 0.14 };

fn ep(e: Ell, th: f32) -> (f32, f32) {
    (e.cx + e.rx * th.cos() * e.a.cos() - e.ry * th.sin() * e.a.sin(),
     e.cy + e.rx * th.cos() * e.a.sin() + e.ry * th.sin() * e.a.cos())
}
fn front(e: Ell) -> Vec<(f32, f32)> { (0..=60).map(|i| ep(e, PI * i as f32 / 60.0)).collect() }

struct Walker { x: f32, sp: f32, h: f32, ph: f32, c: &'static str }
struct B { x: f32, y: f32, d: f32, sp: f32, s: f32 }

pub struct Biblio {
    sea: Layer, b: Layer,
    lit: Vec<[f32; 5]>,
    lamps: Vec<(f32, f32)>,
    walkers: Vec<Walker>,
    ship_x: f32,
    boats: Vec<B>,
}
fn empty() -> Layer { Layer { pm: None, ox: 0, oy: 0 } }

impl Biblio {
    pub fn new() -> Biblio {
        let cols = ["#3b3f4a", "#5a4a3c", "#2f4a5a", "#6a3f3f", "#4b4b55"];
        let mut r = Rnd::new(8);
        let mut walkers = vec![];
        for i in 0..7 {
            let x = r.f() * W;
            let a = 8.0 + r.f() * 10.0;
            let sp = a * if r.f() < 0.5 { -1.0 } else { 1.0 };
            let h = 34.0 + r.f() * 10.0;
            let ph = r.f() * 6.0;
            walkers.push(Walker { x, sp, h, ph, c: cols[i % 5] });
        }
        Biblio {
            sea: empty(), b: empty(), lit: vec![], lamps: vec![], walkers, ship_x: 200.0,
            boats: vec![B { x: 330.0, y: 690.0, d: 1.0, sp: 5.0, s: 0.7 }, B { x: 1700.0, y: 640.0, d: -1.0, sp: 4.0, s: 0.5 }],
        }
    }
}

fn poly(c: &mut Canvas, pts: &[(f32, f32)], dy: f32) {
    for (i, p) in pts.iter().enumerate() { if i == 0 { c.mt(p.0, p.1 + dy) } else { c.lt(p.0, p.1 + dy) } }
}

impl Scene for Biblio {
    fn build(&mut self, cx: &Ctx) {
        let mut ax = cx.layer();
        let mut bx = cx.layer();
        self.lit.clear(); self.lamps.clear();
        let mut r = Rnd::new(77);
        ax.fs(lg(0.0, HOR, 0.0, PLAZA + 10.0, &[(0.0, "#9bd6f0"), (0.2, "#5ab4e2"), (0.6, "#2f88c8"), (1.0, "#1f6aa8")]));
        ax.fr(0.0, HOR, W, PLAZA + 10.0 - HOR);
        ax.fs(lg(0.0, HOR, 0.0, HOR + 30.0, &[(0.0, "rgba(255,255,255,.55)"), (1.0, "rgba(255,255,255,0)")]));
        ax.fr(0.0, HOR, W, 30.0);
        let mut x = 1500.0f32;
        while x < W {
            let h = 14.0 + r.f() * 40.0;
            ax.fs(rgba(190.0, 205.0, 216.0, 0.55 + r.f() * 0.2));
            ax.fr(x, HOR - h, 22.0 + r.f() * 16.0, h + 2.0);
            x += 26.0 + r.f() * 30.0;
        }
        ax.fs("rgba(205,220,232,.7)"); ax.fr(1480.0, HOR - 3.0, W - 1480.0, 5.0);
        // plaza
        bx.fs(lg(0.0, PLAZA, 0.0, GR, &[(0.0, "#e9e1cc"), (1.0, "#d6cbb0")])); bx.fr(0.0, PLAZA, W, GR - PLAZA);
        bx.fs("#b8ad90"); bx.fr(0.0, PLAZA - 2.0, W, 6.0);
        bx.fs(lg(0.0, PLAZA - 30.0, 0.0, PLAZA, &[(0.0, "#cfc4a6"), (1.0, "#a79b7c")])); bx.fr(0.0, PLAZA - 30.0, W, 30.0);
        bx.fs("#efe6cc"); bx.fr(0.0, PLAZA - 34.0, W, 6.0);
        let rim_f = front(RIM);
        let roof_f = front(ROOF);
        // wall body
        bx.begin(); poly(&mut bx, &rim_f, 0.0);
        for i in (0..=60).rev() { let p = rim_f[i]; bx.lt(p.0, p.1 + WALLH); }
        bx.close();
        bx.fs(lg(CX - RX, 0.0, CX + RX, 0.0, &[(0.0, "#cfc8b6"), (0.22, "#b4ad9a"), (0.55, "#8f8878"), (0.85, "#6c675b"), (1.0, "#58544a")]));
        bx.fill();
        // carved letters
        bx.save();
        bx.begin(); poly(&mut bx, &rim_f, 0.0);
        for i in (0..=60).rev() { let p = rim_f[i]; bx.lt(p.0, p.1 + WALLH); }
        bx.close(); bx.clip();
        let mut rg_ = Rnd::new(311);
        for row in 0..8 {
            for i in 1..86 {
                let th = PI * i as f32 / 86.0;
                let pt = ep(RIM, th);
                let fs = th.sin();
                if rg_.f() < 0.18 { continue; }
                let (gx, gy, gw, gh) = (pt.0, pt.1 + 22.0 + row as f32 * 30.0, 11.0 * fs + 1.5, 15.0f32);
                for (off, col) in [(1.4f32, "rgba(255,255,240,.28)"), (0.0, "rgba(38,34,26,.55)")] {
                    bx.ss(col); bx.lw(1.8 * (0.4 + fs * 0.6)); bx.cap(Cap::Round); bx.begin();
                    let k = (rg_.f() * 6.0) as i32;
                    let (x0, y0) = (gx - gw / 2.0 + off, gy + off);
                    match k {
                        0 => { bx.mt(x0, y0); bx.lt(x0 + gw, y0 + gh); bx.mt(x0 + gw, y0); bx.lt(x0, y0 + gh); }
                        1 => { bx.ell(x0 + gw / 2.0, y0 + gh / 2.0, gw / 2.0, gh / 2.0, 0.0, 0.0, TAU); }
                        2 => { bx.mt(x0, y0); bx.lt(x0 + gw, y0); bx.lt(x0 + gw / 2.0, y0 + gh); bx.close(); }
                        3 => { bx.mt(x0 + gw / 2.0, y0); bx.lt(x0 + gw / 2.0, y0 + gh); bx.mt(x0, y0 + gh * 0.4); bx.lt(x0 + gw, y0 + gh * 0.4); }
                        4 => { bx.mt(x0, y0 + gh); bx.qt(x0 + gw / 2.0, y0 - gh * 0.3, x0 + gw, y0 + gh); }
                        _ => { bx.mt(x0, y0); bx.lt(x0 + gw, y0 + gh * 0.35); bx.lt(x0, y0 + gh * 0.7); bx.lt(x0 + gw, y0 + gh); }
                    }
                    bx.stroke();
                }
            }
        }
        bx.ss("rgba(30,26,20,.18)"); bx.lw(2.0);
        for row in 0..9 {
            bx.begin();
            for (i, p) in rim_f.iter().enumerate() { let y = p.1 + 8.0 + row as f32 * 30.0; if i > 0 { bx.lt(p.0, y) } else { bx.mt(p.0, y) } }
            bx.stroke();
        }
        bx.restore();
        // base shadow
        bx.fs(lg(0.0, PLAZA - 40.0, 0.0, PLAZA + 4.0, &[(0.0, "rgba(20,16,10,0)"), (1.0, "rgba(20,16,10,.38)")]));
        bx.begin(); poly(&mut bx, &rim_f, WALLH);
        for i in (0..=60).rev() { bx.lt(rim_f[i].0, rim_f[i].1 + WALLH - 40.0); }
        bx.close(); bx.fill();
        // glass band
        bx.begin(); poly(&mut bx, &roof_f, 0.0);
        for i in (0..=60).rev() { bx.lt(rim_f[i].0, rim_f[i].1); }
        bx.close();
        bx.fs(lg(0.0, 330.0, 0.0, 540.0, &[(0.0, "#cfe6f0"), (1.0, "#6f9fb8")])); bx.fill();
        bx.save(); bx.clip();
        bx.ss("rgba(255,255,255,.45)"); bx.lw(2.0);
        let mut x = CX - RX; while x < CX + RX { bx.begin(); bx.mt(x, 300.0); bx.lt(x, 560.0); bx.stroke(); x += 14.0; }
        bx.restore();
        let mut x = CX - RX + 30.0;
        while x < CX + RX * 0.5 {
            let th = ((x - CX) / RX).acos();
            let p0 = ep(ROOF, th); let p1 = ep(RIM, th);
            if p1.1 - p0.1 > 14.0 { let rv = r.f(); self.lit.push([x, p0.1 + 4.0, 14.0, p1.1 - p0.1 - 8.0, rv]); }
            x += 22.0;
        }
        // roof disc
        bx.begin();
        for i in 0..=90 { let pt = ep(ROOF, TAU * i as f32 / 90.0); if i > 0 { bx.lt(pt.0, pt.1) } else { bx.mt(pt.0, pt.1) } }
        bx.close();
        bx.fs(lg(CX - RX, 330.0, CX + RX, 560.0, &[(0.0, "#f2f5f7"), (0.5, "#c6ced6"), (1.0, "#8f9aa6")])); bx.fill();
        bx.ss("rgba(70,80,92,.65)"); bx.lw(4.0); bx.stroke();
        bx.save(); bx.clip();
        bx.fs(lg(0.0, 330.0, 0.0, 480.0, &[(0.0, "rgba(120,175,205,.75)"), (1.0, "rgba(170,205,225,.25)")]));
        bx.begin(); bx.ell(CX - 70.0, ROOF.cy - 24.0, RX * 0.8, ROOF.ry * 0.56, 0.1, PI, TAU); bx.fill();
        bx.ss("rgba(60,75,90,.35)"); bx.lw(1.6);
        for k in -14..=14 {
            bx.begin(); bx.mt(CX + k as f32 * 8.0, ROOF.cy - ROOF.ry); bx.lt(CX + k as f32 * 50.0, ROOF.cy + ROOF.ry + 30.0); bx.stroke();
        }
        let mut s = 0.2f32;
        while s < 1.0 {
            bx.begin();
            for i in 0..=60 {
                let e = Ell { rx: ROOF.rx * s, ry: ROOF.ry * s, ..ROOF };
                let pt = ep(e, TAU * i as f32 / 60.0);
                if i > 0 { bx.lt(pt.0, pt.1) } else { bx.mt(pt.0, pt.1) }
            }
            bx.stroke();
            s += 0.2;
        }
        bx.fs(lg(0.0, ROOF.cy, 0.0, ROOF.cy + ROOF.ry, &[(0.0, "rgba(0,0,0,0)"), (1.0, "rgba(40,50,70,.28)")]));
        bx.fr(0.0, ROOF.cy, W, ROOF.ry + 30.0);
        bx.restore();
        // entrance
        bx.fs("#8f8878"); bx.rr(CX - 30.0, PLAZA - 96.0, 60.0, 96.0, 4.0); bx.fill();
        bx.fs("#1c1812"); bx.rr(CX - 20.0, PLAZA - 76.0, 40.0, 76.0, 3.0); bx.fill();
        bx.fs("rgba(120,170,200,.35)"); bx.fr(CX - 20.0, PLAZA - 76.0, 40.0, 40.0);
        // planetarium
        let (sx, sy, sr) = (690.0f32, PLAZA - 6.0, 86.0f32);
        bx.fs(lg(0.0, sy - 8.0, 0.0, sy + 14.0, &[(0.0, "#bdb39a"), (1.0, "#8f866f")]));
        bx.begin(); bx.ell(sx, sy + 2.0, 150.0, 22.0, 0.0, 0.0, TAU); bx.fill();
        bx.fs("#e4dcc6"); bx.begin(); bx.ell(sx, sy - 2.0, 140.0, 16.0, 0.0, 0.0, TAU); bx.fill();
        bx.fs(rg(sx - 28.0, sy - sr - 24.0, 6.0, sr + 26.0, &[(0.0, "#f4f7f9"), (0.5, "#aeb8c2"), (1.0, "#586270")]));
        bx.begin(); bx.arc(sx, sy - sr + 4.0, sr, 0.0, TAU); bx.fill();
        bx.ss("rgba(60,72,86,.45)"); bx.lw(2.0);
        for i in -3..=3 {
            bx.begin(); bx.ell(sx, sy - sr + 4.0, sr * (i as f32 * 0.4).cos().abs(), sr, 0.0, PI * 0.5, PI * 1.5); bx.stroke();
        }
        for i in 1..6 {
            let d = (i - 3) as f32 * 22.0;
            bx.begin(); bx.ell(sx, sy - sr + 4.0 + d, (sr * sr - d * d).max(0.0).sqrt(), 7.0, 0.0, 0.0, TAU); bx.stroke();
        }
        bx.fs("#585f6c"); bx.fr(sx - 30.0, sy - 18.0, 60.0, 18.0);
        // pool
        bx.fs("#bfb59a"); bx.fr(0.0, POOL0 - 8.0, W, POOL1 - POOL0 + 16.0);
        bx.save();
        bx.begin(); bx.rect(0.0, POOL0, W, POOL1 - POOL0); bx.clip();
        bx.fs(lg(0.0, POOL0, 0.0, POOL1, &[(0.0, "#3d7fa8"), (1.0, "#68a9cc")])); bx.fr(0.0, POOL0, W, POOL1 - POOL0);
        let snap = bx.snapshot();
        bx.alpha(0.4); bx.save(); bx.translate(0.0, 2.0 * PLAZA + 8.0); bx.scale(1.0, -1.0); bx.layer(&snap); bx.restore(); bx.alpha(1.0);
        bx.fs(lg(0.0, POOL0, 0.0, POOL1, &[(0.0, "rgba(40,100,150,.25)"), (1.0, "rgba(70,140,190,.55)")])); bx.fr(0.0, POOL0, W, POOL1 - POOL0);
        bx.restore();
        bx.fs("#efe6cc"); bx.fr(0.0, POOL1, W, 6.0);
        bx.fs("rgba(60,45,25,.3)"); bx.fr(0.0, POOL1 + 6.0, W, 3.0);
        promenade(&mut bx, GR, "#dcd3b8", "#cdc2a4", 9);
        for lx in [470.0f32, 1250.0, 1780.0] { self.lamps.push(lamp(&mut bx, lx, GR, 792.0, if lx < 1000.0 { 1.0 } else { -1.0 })); }
        self.sea = ax.into_layer(); self.b = bx.into_layer();
    }

    fn draw(&mut self, c: &mut Canvas, env: &Env) {
        let (t, dt, wd) = (env.t, env.dt, env.st.wd);
        c.layer(&self.sea);
        waves(c, t, env, HOR + 12.0, PLAZA - 30.0, &WaveOpts { lines: 12, amp: 0.9, ..Default::default() });
        self.ship_x += 2.2 * dt; if self.ship_x > W + 80.0 { self.ship_x = -80.0; }
        let sx = self.ship_x;
        c.fs("#6d7a88"); c.fr(sx - 34.0, HOR - 12.0, 68.0, 10.0); c.fr(sx - 6.0, HOR - 24.0, 22.0, 12.0);
        c.fs("#b64a3a"); c.fr(sx + 4.0, HOR - 30.0, 6.0, 6.0);
        for b in self.boats.iter_mut() {
            b.x += b.d * b.sp * dt * 3.0; if b.x > W + 120.0 { b.x = -120.0 } if b.x < -120.0 { b.x = W + 120.0 }
            boat(c, b.x, b.y, b.d, b.s, t, "#c0563a");
        }
        c.layer(&self.b);
        c.save(); c.begin(); c.rect(0.0, POOL0, W, POOL1 - POOL0); c.clip();
        let amp = 1.0 + wd / 20.0;
        for k in 0..9 {
            let kf = k as f32;
            let y = POOL0 + 6.0 + kf * 10.5;
            c.begin();
            let mut x = 0.0f32;
            while x <= W { let yy = y + (x * 0.03 + t * (1.2 + kf * 0.1) + kf).sin() * 1.3 * amp; if x > 0.0 { c.lt(x, yy) } else { c.mt(x, yy) } x += 30.0; }
            c.ss(&format!("rgba(255,255,255,{})", 0.12 + 0.02 * kf)); c.lw(1.8); c.stroke();
            c.begin();
            let mut x = 0.0f32;
            while x <= W { let yy = y + 4.0 + (x * 0.025 - t * (1.0 + kf * 0.08) + kf * 2.0).sin() * 1.2 * amp; if x > 0.0 { c.lt(x, yy) } else { c.mt(x, yy) } x += 30.0; }
            c.ss("rgba(15,60,110,.12)"); c.stroke();
        }
        c.restore();
        for w in self.walkers.iter_mut() {
            w.x += w.sp * dt; if w.x > W + 30.0 { w.x = -30.0 } if w.x < -30.0 { w.x = W + 30.0 }
            person(c, w.x, POOL1 - 2.0 + (w.ph * 7.0).rem_euclid(1.0) * 10.0, w.h, t, w.ph, w.c, if w.sp > 0.0 { 1.0 } else { -1.0 });
        }
        palm(c, 1870.0, GR + 4.0, 300.0, -50.0, t, wd, 9, 1.0);
        palm(c, 1590.0, POOL0, 170.0, 20.0, t, wd, 5, 0.75);
        palm(c, 410.0, POOL0, 160.0, -20.0, t, wd, 3, 0.7);
    }

    fn lights(&mut self, c: &mut Canvas, env: &Env) {
        let (n, t, p) = (env.n, env.t, env.p);
        c.alpha((n * (1.0 - p * 0.3)).min(1.0));
        lit_windows(c, &self.lit, n, "#ffe6a0");
        c.comp(Comp::Lighter);
        let mut x = CX - RX + 60.0;
        while x < CX + RX - 40.0 {
            c.save(); c.translate(x, PLAZA - 10.0); c.scale(0.55, 1.5); glow(c, 0.0, -40.0, 110.0, "255,214,140", 0.38); c.restore();
            x += 95.0;
        }
        glow(c, CX - 90.0, ROOF.cy - 30.0, 420.0, "255,235,170", 0.28);
        glow(c, CX, PLAZA - 40.0, 150.0, "255,225,150", 0.5);
        glow(c, 690.0, PLAZA - 80.0, 170.0, "200,220,255", 0.35);
        for l in &self.lamps {
            glow(c, l.0, l.1, 200.0, "255,225,140", 0.7);
            c.save(); c.translate(l.0, POOL0 + 40.0); c.scale(1.0, 0.18); glow(c, 0.0, 0.0, 160.0, "255,225,150", 0.9); c.restore();
        }
        c.fs(lg(0.0, POOL0, 0.0, POOL1, &[(0.0, "rgba(255,214,140,.25)"), (1.0, "rgba(255,214,140,0)")]));
        c.fr(CX - RX * 0.9, POOL0, RX * 1.8, POOL1 - POOL0);
        for i in 0..14 {
            let x = CX - RX * 0.8 + i as f32 * (RX * 1.6 / 13.0) + (t * 1.5 + i as f32).sin() * 4.0;
            c.fs("rgba(255,230,170,.18)"); c.fr(x, POOL0 + 4.0 + ((i * 13) % 60) as f32, 26.0, 2.0);
        }
    }
}
