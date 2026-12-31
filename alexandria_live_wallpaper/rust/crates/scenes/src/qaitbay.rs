//! Qaitbay Citadel close-up: the fort and lighthouse tower on its spit, breakwater tetrapods with spray,
//! fishing boats, and anglers on the stone quay.
use crate::canvas::*;
use crate::harbour::merlons;
use crate::kit::*;

const HOR: f32 = 500.0;
const FS: f32 = 1.45;
const FX: f32 = 640.0;
const FY: f32 = 690.0;
const OX: f32 = 1440.0;
const GR: f32 = GROUND;
fn fp(x: f32, y: f32) -> (f32, f32) { (FX + (x - OX) * FS, FY + y * FS) }

struct Boat { x: f32, y: f32, d: f32, sp: f32, s: f32, c: &'static str }
struct Angler { x: f32, ph: f32, h: f32, c: &'static str, rod: f32, bob: f32 }
struct Spray { x: f32, y: f32, a: f32, s: f32 }

pub struct Qaitbay {
    sea: Layer, fort: Layer, fore: Layer,
    lit: Vec<[f32; 4]>,
    tetra: Vec<[f32; 4]>,
    lamps: Vec<(f32, f32)>,
    boats: Vec<Boat>,
    anglers: Vec<Angler>,
    spray: Vec<Spray>,
    rng: u64,
}
fn empty() -> Layer { Layer { pm: None, ox: 0, oy: 0 } }

impl Qaitbay {
    pub fn new() -> Qaitbay {
        let mut r = Rnd::new(33);
        let cols = ["#3b3f4a", "#6a3f3f", "#2f4a5a", "#5a4a3c"];
        let anglers = (0..6).map(|i| {
            let x = 360.0 + i as f32 * 250.0 + r.f() * 90.0;
            let ph = r.f() * 6.0;
            let h = 46.0 + r.f() * 6.0;
            let bob = r.f() * 6.0;
            Angler { x, ph, h, c: cols[i % 4], rod: if i % 2 == 1 { -1.0 } else { 1.0 }, bob }
        }).collect();
        Qaitbay {
            sea: empty(), fort: empty(), fore: empty(), lit: vec![], tetra: vec![], lamps: vec![],
            boats: vec![
                Boat { x: 300.0, y: 610.0, d: 1.0, sp: 4.0, s: 0.8, c: "#c0563a" },
                Boat { x: 1620.0, y: 640.0, d: -1.0, sp: 5.0, s: 1.0, c: "#2f7fb0" },
                Boat { x: 900.0, y: 572.0, d: 1.0, sp: 6.0, s: 0.6, c: "#d6a022" },
            ],
            anglers, spray: vec![], rng: 0x2545F4914F6CDD1D,
        }
    }
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 7; self.rng ^= self.rng << 17;
        ((self.rng >> 40) as f32) / 16777216.0
    }

    fn draw_fort(&mut self, x: &mut Canvas) {
        let mut r = Rnd::new(33);
        x.save();
        x.translate(FX - OX * FS, FY);
        x.scale(FS, FS);
        // sandy spit
        x.begin();
        x.mt(1300.0, 8.0); x.bt(1400.0, -30.0, 1700.0, -34.0, 1920.0, -20.0); x.bt(1985.0, -10.0, 1985.0, 100.0, 1900.0, 130.0);
        x.bt(1700.0, 140.0, 1500.0, 120.0, 1420.0, 78.0); x.bt(1360.0, 48.0, 1320.0, 30.0, 1300.0, 8.0); x.close();
        x.fs(lg(0.0, -20.0, 0.0, 130.0, &[(0.0, "#e2d1a0"), (1.0, "#a58f62")]));
        x.fill();
        for _ in 0..110 {
            let px = 1340.0 + r.f() * 580.0;
            let py = 10.0 + r.f() * 110.0;
            x.fs(if r.f() < 0.5 { "rgba(110,90,55,.35)" } else { "rgba(255,240,200,.35)" });
            x.begin();
            let (a, b, c) = (r.f(), r.f(), r.f());
            x.ell(px, py, 5.0 + a * 11.0, 3.0 + b * 5.0, c * 3.0, 0.0, TAU);
            x.fill();
        }
        let (wl, ww, wt, wh) = (1440.0, 480.0, -108.0, 124.0);
        x.fs(lg(wl, 0.0, wl + ww, 0.0, &[(0.0, "#ecdcae"), (0.6, "#dcc99a"), (1.0, "#bda878")]));
        x.fr(wl, wt, ww, wh);
        x.fs("rgba(90,70,40,.20)");
        let mut yy = wt + 16.0;
        while yy < wt + wh { x.fr(wl, yy, ww, 1.5); yy += 18.0; }
        for _ in 0..60 {
            let a = r.f();
            let b = (r.f() * 7.0).floor();
            x.fr(wl + a * ww, wt + b * 18.0 + 4.0, 1.5, 14.0);
        }
        x.fs(lg(0.0, wt + wh - 30.0, 0.0, wt + wh, &[(0.0, "rgba(60,40,20,0)"), (1.0, "rgba(60,40,20,.35)")]));
        x.fr(wl, wt + wh - 30.0, ww, 30.0);
        merlons(x, wl, wt, ww, 16.0, 16.0, 10.0, "#e4d3a4");
        x.fs("rgba(90,70,40,.25)"); x.fr(wl, wt, ww, 3.0);
        x.fs("#3d2e20");
        x.begin(); x.mt(1590.0, 16.0); x.lt(1590.0, -34.0); x.arc(1612.0, -34.0, 22.0, PI, 0.0); x.lt(1634.0, 16.0); x.fill();
        x.ss("#bda878"); x.lw(5.0);
        x.begin(); x.arc(1612.0, -34.0, 26.0, PI, 0.0); x.stroke();
        x.fs("#4a3a2a");
        for sx in [1480.0, 1530.0, 1700.0, 1760.0, 1830.0, 1880.0] { x.fr(sx, wt + 40.0, 5.0, 26.0); }
        let (kx, kw, kt, kb) = (1572.0, 180.0, -300.0, -90.0);
        x.fs(lg(kx, 0.0, kx + kw, 0.0, &[(0.0, "#f0e0b2"), (0.62, "#e2cf9e"), (0.63, "#c9b484"), (1.0, "#b09a6c")]));
        x.fr(kx, kt, kw, kb - kt);
        x.fs("rgba(90,70,40,.16)");
        let mut yy = kt + 14.0;
        while yy < kb { x.fr(kx, yy, kw, 1.5); yy += 18.0; }
        merlons(x, kx, kt, kw, 16.0, 16.0, 10.0, "#e8d8aa");
        for tx in [1544.0, 1730.0] {
            x.fs(lg(tx, 0.0, tx + 46.0, 0.0, &[(0.0, "#ecdcae"), (0.7, "#d5c190"), (1.0, "#b09a6c")]));
            x.fr(tx, kt - 26.0, 46.0, kb - kt + 26.0);
            merlons(x, tx, kt - 26.0, 46.0, 10.0, 14.0, 6.0, "#e8d8aa");
            x.fs("#4a3a2a"); x.fr(tx + 20.0, kt + 8.0, 6.0, 24.0);
        }
        for (wx, wy) in [(1600.0, kt + 44.0), (1648.0, kt + 44.0), (1696.0, kt + 44.0), (1622.0, kt + 104.0), (1672.0, kt + 104.0)] {
            x.fs("#46361f");
            x.begin(); x.mt(wx, wy + 30.0); x.lt(wx, wy + 10.0); x.arc(wx + 9.0, wy + 10.0, 9.0, PI, 0.0); x.lt(wx + 18.0, wy + 30.0); x.fill();
            x.ss("#bda878"); x.lw(3.0);
            x.begin(); x.arc(wx + 9.0, wy + 10.0, 12.0, PI, 0.0); x.stroke();
        }
        let (tx0, tw, tt) = (1628.0, 60.0, kt - 110.0);
        x.fs(lg(tx0, 0.0, tx0 + tw, 0.0, &[(0.0, "#efe0b4"), (0.65, "#dcc99a"), (1.0, "#b09a6c")]));
        x.fr(tx0, tt, tw, kt - tt + 4.0);
        x.fs("#c9b484"); x.fr(tx0 - 6.0, tt + 30.0, tw + 12.0, 8.0); x.fr(tx0 - 6.0, tt - 6.0, tw + 12.0, 8.0);
        x.fs("#46361f");
        x.begin(); x.mt(tx0 + 20.0, tt + 26.0); x.lt(tx0 + 20.0, tt + 8.0); x.arc(tx0 + 30.0, tt + 8.0, 10.0, PI, 0.0); x.lt(tx0 + 40.0, tt + 26.0); x.fill();
        x.fs(lg(tx0, 0.0, tx0 + tw, 0.0, &[(0.0, "#8fc9bc"), (1.0, "#4f9488")]));
        x.begin(); x.arc(tx0 + 30.0, tt - 6.0, 34.0, PI, 0.0); x.fill();
        x.fs("#d9c88a"); x.fr(tx0 + 29.0, tt - 72.0, 3.0, 14.0);
        x.restore();
        self.lit.clear();
        for (wx, wy) in [(1600.0, -256.0), (1648.0, -256.0), (1696.0, -256.0), (1622.0, -196.0), (1672.0, -196.0)] {
            let p = fp(wx + 2.0, wy + 8.0);
            self.lit.push([p.0, p.1, 14.0 * FS, 24.0 * FS]);
        }
    }
}

impl Scene for Qaitbay {
    fn build(&mut self, cx: &Ctx) {
        let mut ax = cx.layer();
        let mut bx = cx.layer();
        let mut fx = cx.layer();
        let mut r = Rnd::new(4);
        ax.fs(lg(0.0, HOR, 0.0, GR, &[(0.0, "#9bd6f0"), (0.2, "#58b0e0"), (0.6, "#2f88c8"), (1.0, "#1d5c98")]));
        ax.fr(0.0, HOR, W, GR - HOR);
        ax.fs(lg(0.0, HOR, 0.0, HOR + 30.0, &[(0.0, "rgba(255,255,255,.55)"), (1.0, "rgba(255,255,255,0)")]));
        ax.fr(0.0, HOR, W, 30.0);
        let mut x = 0.0f32;
        while x < 560.0 {
            let h = 16.0 + r.f() * 44.0;
            ax.fs(rgba(196.0, 210.0, 222.0, 0.45 + r.f() * 0.2));
            ax.fr(x, HOR - h, 20.0 + r.f() * 16.0, h + 2.0);
            x += 22.0 + r.f() * 28.0;
        }
        ax.fs("rgba(205,220,232,.7)"); ax.fr(0.0, HOR - 3.0, 560.0, 5.0);
        self.draw_fort(&mut bx);
        // foreground
        self.tetra.clear();
        let mut px = -30.0f32;
        while px < W + 60.0 {
            let py = 800.0 + r.f() * 40.0;
            let s = 24.0 + r.f() * 14.0;
            let rot = r.f() * 3.0;
            self.tetra.push([px, py, s, rot]);
            px += 58.0 + r.f() * 30.0;
        }
        self.tetra.sort_by(|a, b| a[1].partial_cmp(&b[1]).unwrap());
        fx.fs(lg(0.0, 770.0, 0.0, GR - 10.0, &[(0.0, "#7a8088"), (1.0, "#5c6168")]));
        fx.fr(0.0, 832.0, W, 50.0);
        for t in &self.tetra {
            let [px, py, s, rot] = *t;
            fx.save(); fx.translate(px, py); fx.rotate(rot); fx.cap(Cap::Round);
            for an in [0.0f32, 2.1, 4.2] {
                fx.ss(if r.f() < 0.5 { "#8a929c" } else { "#9aa2ac" });
                fx.lw(s * 0.85);
                fx.begin(); fx.mt(0.0, 0.0); fx.lt(an.cos() * s * 1.05, an.sin() * s * 1.05); fx.stroke();
            }
            fx.ss("rgba(255,255,255,.35)"); fx.lw(2.0);
            fx.begin(); fx.mt(-s * 0.4, -s * 0.4); fx.lt(s * 0.8, -s * 0.7); fx.stroke();
            fx.restore();
        }
        fx.fs(lg(0.0, 876.0, 0.0, GR, &[(0.0, "#d9ccaa"), (1.0, "#a99a78")]));
        fx.fr(0.0, 876.0, W, GR - 876.0);
        let mut row = 0;
        let mut yy = 880.0;
        while yy < GR {
            fx.fs("rgba(60,45,25,.16)");
            fx.fr(0.0, yy, W, 1.5);
            let mut b2 = (row % 2) as f32 * 54.0;
            while b2 < W { fx.fr(b2, yy, 1.5, 14.0); b2 += 108.0; }
            row += 1;
            yy += 14.0;
        }
        fx.fs(lg(0.0, 868.0, 0.0, 882.0, &[(0.0, "#f7edcf"), (1.0, "#e1d4b0")]));
        fx.fr(0.0, 868.0, W, 14.0);
        promenade(&mut fx, GR, "#dcd3b8", "#cdc2a4", 11);
        let mut x = 140.0f32;
        while x < W {
            fx.fs("#3a3f48"); fx.rr(x, GR - 22.0, 14.0, 22.0, 4.0); fx.fill();
            fx.fs("#575d68"); fx.fr(x - 3.0, GR - 24.0, 20.0, 5.0);
            x += 260.0;
        }
        self.lamps.clear();
        for lx in [560.0, 1260.0, 1800.0] { self.lamps.push(lamp(&mut fx, lx, GR, 770.0, if lx < 1000.0 { 1.0 } else { -1.0 })); }
        self.sea = ax.into_layer();
        self.fort = bx.into_layer();
        self.fore = fx.into_layer();
    }

    fn draw(&mut self, c: &mut Canvas, env: &Env) {
        let (t, dt, wd) = (env.t, env.dt, env.st.wd);
        c.layer(&self.sea);
        waves(c, t, env, HOR + 14.0, 830.0, &WaveOpts { lines: 15, amp: 1.0, ..Default::default() });
        c.layer(&self.fort);
        // foam around the spit
        c.save();
        c.ss("rgba(255,255,255,.65)"); c.lw(4.0); c.dash(&[22.0, 16.0]); c.dash_off(-t * 10.0);
        c.begin();
        let (a1, a2, a3, a4, a5, a6) = (fp(1700.0, 138.0), fp(1500.0, 118.0), fp(1420.0, 76.0), fp(1360.0, 46.0), fp(1320.0, 30.0), fp(1300.0, 8.0));
        c.mt(FX + (1900.0 - OX) * FS, FY + 128.0 * FS);
        c.bt(a1.0, a1.1, a2.0, a2.1, a3.0, a3.1);
        c.bt(a4.0, a4.1, a5.0, a5.1, a6.0, a6.1);
        c.stroke();
        c.restore();
        // flag
        let fl = fp(1658.0, -392.0);
        c.fs("#d9433b");
        c.begin(); c.mt(fl.0, fl.1);
        let mut i = 0;
        while i <= 30 { c.lt(fl.0 + i as f32 * 1.6 * FS, fl.1 + (t * 4.0 + i as f32 * 0.3).sin() * 3.0); i += 5; }
        let mut i = 30;
        while i >= 0 { c.lt(fl.0 + i as f32 * 1.6 * FS, fl.1 + 20.0 * FS + (t * 4.0 + i as f32 * 0.3).sin() * 3.0); i -= 5; }
        c.fill();
        c.ss("#3c3f4a"); c.lw(3.0);
        c.begin(); c.mt(fl.0, fl.1 - 4.0); c.lt(fl.0, fl.1 + 36.0 * FS); c.stroke();
        for b in self.boats.iter_mut() {
            b.x += b.d * b.sp * dt * 3.0;
            if b.x > W + 120.0 { b.x = -120.0 }
            if b.x < -120.0 { b.x = W + 120.0 }
            boat(c, b.x, b.y, b.d, b.s, t, b.c);
        }
        c.layer(&self.fore);
        // spray bursting on the tetrapods (more with wind/storm)
        let rate = (0.5 + wd / 12.0 + if env.st.storm { 3.0 } else { 0.0 } + env.st.rn) * dt;
        if self.rand() < rate * 1.4 && !self.tetra.is_empty() {
            let k = ((self.rand() * self.tetra.len() as f32) as usize).min(self.tetra.len() - 1);
            let tp = self.tetra[k];
            let x = tp[0] + (self.rand() - 0.5) * 30.0;
            let s = 0.6 + self.rand() * (0.8 + wd / 30.0);
            self.spray.push(Spray { x, y: tp[1] - 8.0, a: 0.0, s });
        }
        let mut i = self.spray.len();
        while i > 0 {
            i -= 1;
            self.spray[i].a += dt * 1.4;
            let s = &self.spray[i];
            if s.a > 1.0 { self.spray.remove(i); continue; }
            c.fs(rgba(255.0, 255.0, 255.0, 0.7 * (1.0 - s.a)));
            for k in 0..6 {
                let an = -PI / 2.0 + (k as f32 - 2.5) * 0.38;
                let d = s.a * 46.0 * s.s;
                c.begin();
                c.circle(s.x + an.cos() * d, s.y + an.sin() * d + s.a * s.a * 30.0, (5.0 - s.a * 3.0) * s.s);
                c.fill();
            }
        }
        // anglers on the quay
        for g in &self.anglers {
            let (x, y) = (g.x, GR + 4.0);
            c.save(); c.translate(x, y); c.scale(g.rod, 1.0);
            c.fs(g.c); c.ss(g.c); c.cap(Cap::Round); c.lw(g.h * 0.1);
            c.begin(); c.mt(-3.0, -g.h * 0.5); c.lt(-5.0, 0.0); c.mt(3.0, -g.h * 0.5); c.lt(6.0, 0.0); c.stroke();
            c.rr(-g.h * 0.14, -g.h * 0.86, g.h * 0.28, g.h * 0.4, 5.0); c.fill();
            c.begin(); c.circle(0.0, -g.h * 0.95, g.h * 0.1); c.fill();
            let rx = g.h * 1.3;
            let ry = -g.h * 1.3 + (t * 1.7 + g.ph).sin() * 2.0;
            c.ss("#3c2a1c"); c.lw(2.0);
            c.begin(); c.mt(4.0, -g.h * 0.7); c.lt(rx, ry); c.stroke();
            c.ss("rgba(240,240,240,.7)"); c.lw(1.0);
            c.begin(); c.mt(rx, ry); c.qt(rx + 14.0, -20.0, rx + 10.0, -GR + GR - 10.0 + (t * 2.0 + g.bob).sin() * 2.0); c.stroke();
            c.restore();
        }
    }

    fn lights(&mut self, c: &mut Canvas, env: &Env) {
        let (n, t, p) = (env.n, env.t, env.p);
        c.alpha((n * (1.0 - p * 0.3)).min(1.0));
        c.fs("#ffd878");
        for w in &self.lit { c.rr(w[0], w[1], w[2], w[3], 6.0); c.fill(); }
        c.comp(Comp::Lighter);
        let lan = fp(1658.0, -418.0);
        glow(c, lan.0, lan.1, 220.0, "255,230,140", 0.9);
        let a = (t * 0.6).sin() * 1.1;
        c.save();
        c.translate(lan.0, lan.1);
        let dir = if a.cos() >= 0.0 { 1.0 } else { -1.0 };
        let len = 900.0 * a.cos().abs() + 200.0;
        c.fs(lg(0.0, 0.0, dir * len, 0.0, &[(0.0, "rgba(255,240,170,.5)"), (1.0, "rgba(255,240,170,0)")]));
        c.begin(); c.mt(0.0, 0.0); c.lt(dir * len, -50.0); c.lt(dir * len, 70.0); c.fill();
        c.restore();
        for l in &self.lamps {
            glow(c, l.0, l.1, 200.0, "255,225,140", 0.7);
            c.save(); c.translate(l.0, GR + 36.0); c.scale(1.0, 0.28); glow(c, 0.0, 0.0, 170.0, "255,225,150", 0.5); c.restore();
        }
        c.fs(lg(0.0, FY - 80.0, 0.0, FY + 30.0, &[(0.0, "rgba(255,215,140,0)"), (1.0, "rgba(255,215,140,.25)")]));
        c.fr(FX, FY - 100.0, 480.0 * FS, 130.0);
        c.fs(lg(0.0, FY + 30.0, 0.0, FY + 200.0, &[(0.0, "rgba(255,215,140,.18)"), (1.0, "rgba(255,215,140,0)")]));
        c.fr(FX + 120.0, FY + 30.0, 500.0, 170.0);
        for i in 0..10 {
            c.fs("rgba(255,230,170,.2)");
            c.fr(FX + 200.0 + i as f32 * 50.0 + (t * 1.4 + i as f32).sin() * 5.0, FY + 120.0 + i as f32 * 6.0, 24.0, 2.0);
        }
    }
}
