//! Shared drawing kit for the scene modules (port of scenes/_common.js).
//! Design space is 1920x1080.
use crate::canvas::*;
use tiny_skia as sk;

pub const W: f32 = 1920.0;
pub const H: f32 = 1080.0;
pub const GROUND: f32 = 912.0;

/// The same tiny LCG the original used, so seeded art comes out identical.
#[derive(Clone)]
pub struct Rnd(pub u32);
impl Rnd {
    pub fn new(seed: u32) -> Rnd { Rnd(seed) }
    #[inline]
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 as f64 / 4294967296.0) as f32
    }
}
#[inline]
pub fn clamp01(v: f32) -> f32 { v.clamp(0.0, 1.0) }

/// Weather state seen by the scenes (smoothed).
#[derive(Clone, Copy, Debug, Default)]
pub struct Wx { pub rn: f32, pub sn: f32, pub fg: f32, pub wd: f32, pub storm: bool, pub cv: f32 }

/// Sun or moon position in the 1920x1080 design space.
#[derive(Clone, Copy, Debug, Default)]
pub struct Body { pub sun: bool, pub x: f32, pub y: f32 }

/// Per-frame environment for the scenes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Env {
    pub body: Body,
    pub t: f32,   // animation seconds
    pub dt: f32,  // seconds since the previous frame
    pub n: f32,   // night amount 0..1
    pub p: f32,   // cloud cover 0..1
    pub e: f32,   // sun elevation -1..1
    pub st: Wx,
}

/// Where layers get created: same device size and base transform as the frame.
#[derive(Clone, Copy)]
pub struct Ctx { pub w: u32, pub h: u32, pub base: sk::Transform }
impl Ctx {
    pub fn layer(&self) -> Canvas { Canvas::new(self.w, self.h, self.base) }
}

pub trait Scene {
    fn build(&mut self, cx: &Ctx);
    fn draw(&mut self, c: &mut Canvas, env: &Env);
    fn lights(&mut self, _c: &mut Canvas, _env: &Env) {}
    /// extra drawing into the sky canvas (the harbour's lighthouse beam)
    fn sky_extra(&mut self, _sky: &mut Canvas, _env: &Env) {}
    /// after the tint pass; the default runs `lights` at night
    fn post_tint(&mut self, c: &mut Canvas, env: &Env) {
        if env.n > 0.02 {
            c.save();
            self.lights(c, env);
            c.restore();
        }
    }
    fn tram_sched(&self) -> Option<crate::harbour::TramSched> { None }
    fn set_clock(&mut self, _unix: f64, _freeze: bool) {}
}

/// animated sea: horizontal wave lines between y0 and y1
pub struct WaveOpts { pub lines: i32, pub x0: f32, pub x1: f32, pub amp: f32, pub hi: f32 }
impl Default for WaveOpts {
    fn default() -> Self { WaveOpts { lines: 14, x0: -40.0, x1: W + 40.0, amp: 1.0, hi: 1.0 } }
}
pub fn waves(c: &mut Canvas, t: f32, env: &Env, y0: f32, y1: f32, o: &WaveOpts) {
    let wd = env.st.wd;
    let amp = clamp01(wd / 40.0 + if env.st.storm { 0.4 } else { 0.0 } + env.st.rn * 0.1);
    let sp = 0.7 + wd / 22.0;
    let n = o.lines;
    c.save();
    c.round_join(false);
    for k in 0..n {
        let tk = k as f32 / (n - 1) as f32;
        let yy = y0 + (y1 - y0) * tk.powf(1.25);
        let a = (o.amp * (2.0 + 12.0 * tk)) * (0.55 + amp);
        let lw = 80.0 + 300.0 * tk;
        for pass in 0..2 {
            let mut pts: Vec<(f32, f32)> = Vec::with_capacity(80);
            let mut xx = o.x0;
            while xx <= o.x1 {
                let y = yy + pass as f32 * 4.0 * (0.4 + tk)
                    + a * (xx / lw * TAU + t * sp * (0.6 + tk) + k as f32 * 1.7).sin()
                    + a * 0.45 * (xx / (lw * 0.43) * TAU - t * sp * 0.7 + k as f32).sin();
                pts.push((xx, y));
                xx += 26.0;
            }
            if pass == 1 { c.ss(rgba(10.0, 70.0, 130.0, 0.1 + 0.08 * tk)) } else { c.ss(rgba(255.0, 255.0, 255.0, o.hi * (0.1 + 0.2 * tk))) }
            c.lw(1.4 + 3.6 * tk);
            c.stroke_wave(&pts);
        }
    }
    c.restore();
}

/// palm tree (sways with wind)
pub fn palm(c: &mut Canvas, bx: f32, by: f32, hh: f32, lean: f32, t: f32, wind: f32, seed: u32, sc: f32) {
    let mut r = Rnd::new(seed);
    let sway = (t * 1.1 + seed as f32).sin() * (2.0 + wind / 6.0);
    let p = |u: f32| -> (f32, f32) { (bx + lean * u * u + sway * u * u * 0.6, by - hh * u) };
    c.fs(lg(bx - 12.0, 0.0, bx + 12.0, 0.0, &[(0.0, "#a9774a"), (1.0, "#6b4423")]));
    c.begin();
    for i in 0..=20 {
        let u = i as f32 / 20.0;
        let q = p(u);
        c.lt(q.0 - 9.0 * sc + u * 4.0 * sc, q.1);
    }
    for i in (0..=20).rev() {
        let u = i as f32 / 20.0;
        let q = p(u);
        c.lt(q.0 + 9.0 * sc - u * 4.0 * sc, q.1);
    }
    c.fill();
    c.ss("rgba(50,30,10,.35)");
    c.lw(2.0);
    for i in 1..20 {
        let u = i as f32 / 20.0;
        let q = p(u);
        c.begin();
        c.mt(q.0 - 8.0 * sc + u * 4.0 * sc, q.1);
        c.qt(q.0, q.1 + 4.0, q.0 + 8.0 * sc - u * 4.0 * sc, q.1);
        c.stroke();
    }
    let tp = p(1.0);
    c.fs("#5a3a1a");
    for i in 0..4 {
        c.begin();
        c.circle(tp.0 - 6.0 + i as f32 * 4.0, tp.1 + 8.0, 6.0 * sc);
        c.fill();
    }
    for &a in &[-175.0f32, -148.0, -120.0, -92.0, -62.0, -34.0, -8.0, 18.0, 162.0] {
        let ang = a * PI / 180.0;
        let l = (130.0 + r.f() * 50.0) * sc;
        let ex = tp.0 + ang.cos() * l + sway * 3.0;
        let ey = tp.1 + ang.sin() * l * 0.45 + l * 0.42;
        let cx = tp.0 + ang.cos() * l * 0.5;
        let cy = tp.1 + ang.sin() * l * 0.7 - 34.0 * sc + sway;
        c.ss("#27702f");
        c.lw(5.0 * sc);
        c.cap(Cap::Round);
        c.begin();
        c.mt(tp.0, tp.1);
        c.qt(cx, cy, ex, ey);
        c.stroke();
        let mut leaf = [Path::new(), Path::new()];
        let mut u = 0.12f32;
        while u <= 1.0 {
            let px = (1.0 - u) * (1.0 - u) * tp.0 + 2.0 * u * (1.0 - u) * cx + u * u * ex;
            let py = (1.0 - u) * (1.0 - u) * tp.1 + 2.0 * u * (1.0 - u) * cy + u * u * ey;
            let tx = 2.0 * (1.0 - u) * (cx - tp.0) + 2.0 * u * (ex - cx);
            let ty = 2.0 * (1.0 - u) * (cy - tp.1) + 2.0 * u * (ey - cy);
            let mut tl = (tx * tx + ty * ty).sqrt();
            if tl == 0.0 { tl = 1.0 }
            let (nx, ny) = (-ty / tl, tx / tl);
            let len = (34.0 - u * 20.0) * sc * (0.8 + 0.2 * (t * 2.0 + u * 9.0 + a).sin());
            let pi = if ((u * 16.0) as i32) % 2 != 0 { 0 } else { 1 };
            for s in [1.0f32, -1.0] {
                leaf[pi].move_to(px, py);
                leaf[pi].line_to(px + nx * s * len + tx / tl * 14.0 * sc, py + ny * s * len * 0.9 + 18.0 * sc * (1.0 - u * 0.4));
            }
            u += 0.06;
        }
        c.lw(3.6 * sc); c.cap(Cap::Butt);
        c.ss("#3aa044"); c.stroke_path(&leaf[0]);
        c.ss("#2b8a38"); c.stroke_path(&leaf[1]);
    }
}

/// fishing/sail boat, d=+1/-1 facing, s=scale
pub fn boat(c: &mut Canvas, x: f32, y: f32, d: f32, s: f32, t: f32, col: &str) { boat2(c, x, y, d, s, t, col, "#5a2418") }
pub fn boat2(c: &mut Canvas, x: f32, y: f32, d: f32, s: f32, t: f32, col: &str, col2: &str) {
    let bob = (t * 1.3 + y).sin() * 3.0 * s;
    let roll = (t * 1.1 + y).sin() * 0.03;
    c.save();
    c.translate(x, y + bob);
    c.rotate(roll);
    c.scale(d, 1.0);
    c.fs("rgba(10,50,90,.25)");
    c.begin(); c.ell(0.0, 16.0 * s, 60.0 * s, 5.0 * s, 0.0, 0.0, TAU); c.fill();
    c.fs(lg(0.0, 0.0, 0.0, 20.0 * s, &[(0.0, col), (1.0, col2)]));
    c.begin();
    c.mt(-56.0 * s, 0.0);
    c.qt(0.0, 8.0 * s, 58.0 * s, -6.0 * s);
    c.qt(44.0 * s, 18.0 * s, 0.0, 20.0 * s);
    c.qt(-40.0 * s, 18.0 * s, -56.0 * s, 0.0);
    c.fill();
    c.fs("#f4e8c8");
    c.fr(-48.0 * s, 2.0 * s, 100.0 * s, 3.0 * s);
    c.ss("#4a3420");
    c.lw(3.0 * s);
    c.begin(); c.mt(0.0, 0.0); c.lt(2.0 * s, -92.0 * s); c.stroke();
    c.fs(lg(0.0, -90.0 * s, 60.0 * s, 0.0, &[(0.0, "#ffffff"), (1.0, "#e4dcc4")]));
    c.begin(); c.mt(6.0 * s, -90.0 * s); c.qt(46.0 * s, -44.0 * s, 52.0 * s, -6.0 * s); c.lt(6.0 * s, -6.0 * s); c.fill();
    c.fs("#f0e6cc");
    c.begin(); c.mt(-4.0 * s, -84.0 * s); c.qt(-30.0 * s, -44.0 * s, -44.0 * s, -8.0 * s); c.lt(-4.0 * s, -8.0 * s); c.fill();
    c.restore();
}

/// tiny walking person silhouette. feet at (x,y), height h
pub fn person(c: &mut Canvas, x: f32, y: f32, h: f32, t: f32, ph: f32, col: &str, dir: f32) {
    let sw = (t * 5.0 + ph).sin() * h * 0.12;
    c.save();
    c.translate(x, y);
    c.scale(dir, 1.0);
    c.ss(col);
    c.fs(col);
    c.cap(Cap::Round);
    c.lw(h * 0.1);
    c.begin(); c.mt(0.0, -h * 0.5); c.lt(sw, 0.0); c.mt(0.0, -h * 0.5); c.lt(-sw, 0.0); c.stroke();
    c.rr(-h * 0.14, -h * 0.85, h * 0.28, h * 0.4, h * 0.08);
    c.fill();
    c.begin(); c.mt(0.0, -h * 0.75); c.lt(-sw * 0.8, -h * 0.5); c.mt(0.0, -h * 0.75); c.lt(sw * 0.8, -h * 0.5);
    c.lw(h * 0.07);
    c.stroke();
    c.begin(); c.circle(0.0, -h * 0.93, h * 0.1); c.fill();
    c.restore();
}

/// street lamp (static art). returns the lamp-head light position
pub fn lamp(c: &mut Canvas, lx: f32, base: f32, top: f32, dir: f32) -> (f32, f32) {
    c.fs(lg(lx - 8.0, 0.0, lx + 8.0, 0.0, &[(0.0, "#4a5260"), (1.0, "#20242c")]));
    c.begin();
    c.mt(lx - 9.0, base); c.lt(lx - 5.0, base - 18.0); c.lt(lx - 4.0, top); c.lt(lx + 4.0, top); c.lt(lx + 5.0, base - 18.0); c.lt(lx + 9.0, base);
    c.fill();
    c.fs("#2c3038");
    c.fr(lx - 14.0, base - 24.0, 28.0, 10.0);
    c.ss("#2c3038");
    c.lw(5.0);
    c.begin(); c.mt(lx, top + 2.0); c.qt(lx, top - 30.0, lx + 18.0 * dir, top - 30.0); c.stroke();
    c.fs("#2c3038");
    c.begin(); c.mt(lx + 2.0 * dir, top - 42.0); c.lt(lx + 40.0 * dir, top - 42.0); c.lt(lx + 34.0 * dir, top - 30.0); c.lt(lx + 8.0 * dir, top - 30.0); c.fill();
    c.fs(lg(0.0, top - 30.0, 0.0, top - 8.0, &[(0.0, "#fff6c8"), (1.0, "#ffd884")]));
    c.rr(if dir > 0.0 { lx + 10.0 } else { lx - 32.0 }, top - 30.0, 22.0, 24.0, 6.0);
    c.fill();
    (lx + 21.0 * dir, top - 18.0)
}

/// additive soft glow (night lights). `col` is "r,g,b".
pub fn glow(c: &mut Canvas, x: f32, y: f32, r: f32, col: &str, a: f32) {
    let mut it = col.split(',').map(|v| v.trim().parse::<f32>().unwrap_or(0.0));
    let (cr, cg, cb) = (it.next().unwrap_or(0.0), it.next().unwrap_or(0.0), it.next().unwrap_or(0.0));
    if c.glow_fast(x, y, r, (cr, cg, cb), a) { return; }
    let g = Grad {
        kind: GradKind::Radial(x, y, 1.0, x, y, r),
        stops: vec![(0.0, Rgba(cr, cg, cb, a)), (0.35, Rgba(cr, cg, cb, a * 0.3)), (1.0, Rgba(cr, cg, cb, 0.0))],
    };
    c.fs(g);
    c.fr(x - r, y - r, r * 2.0, r * 2.0);
}

/// the shared flat promenade (top edge at GROUND) across the full width, with perspective tiles
pub fn promenade(x: &mut Canvas, top: f32, c1: &str, c2: &str, seed: u32) {
    let mut r = Rnd::new(seed);
    x.fs(lg(0.0, top, 0.0, H, &[(0.0, c1), (1.0, c2)]));
    x.fr(0.0, top, W, H - top);
    x.fs("#f0e8d0");
    x.fr(0.0, top - 5.0, W, 5.0);
    x.fs("rgba(60,45,25,.25)");
    x.fr(0.0, top, W, 2.0);
    x.ss("rgba(120,100,60,.12)");
    x.lw(2.0);
    for yy in [top + 30.0, top + 72.0, top + 126.0] {
        x.begin(); x.mt(0.0, yy); x.lt(W, yy); x.stroke();
    }
    let mut b = -1200.0f32;
    while b <= 3200.0 {
        x.begin(); x.mt(960.0 + (b - 960.0) * 0.18, top); x.lt(b, H); x.stroke();
        b += 190.0;
    }
    for _ in 0..220 {
        x.fs(if r.f() < 0.5 { "rgba(255,255,255,.14)" } else { "rgba(120,100,60,.10)" });
        x.begin();
        let (a, b2, c3, d) = (r.f(), r.f(), r.f(), r.f());
        x.ell(a * W, top + 6.0 + b2 * (H - top - 8.0), 6.0 + c3 * 14.0, 2.0 + d * 3.0, 0.0, 0.0, TAU);
        x.fill();
    }
}

/// lit windows list helper: win=[x,y,w,h,rand]; draws those whose rand<thresh
pub fn lit_windows(c: &mut Canvas, list: &[[f32; 5]], n: f32, col: &str) {
    c.save();
    c.fs(col);
    for w in list {
        if w[4] < 0.4 * n { c.fr(w[0], w[1], w[2], w[3]); }
    }
    c.restore();
}

/// catmull-rom spline helpers etc. live in the scenes that need them.
pub fn hypot(a: f32, b: f32) -> f32 { (a * a + b * b).sqrt() }
