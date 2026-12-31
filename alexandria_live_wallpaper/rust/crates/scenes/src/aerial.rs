//! Aerial view of Alexandria from a high terrace.
use crate::canvas::*;
use crate::kit::*;

const TAU: f32 = std::f32::consts::TAU;
const GR: f32 = GROUND;
const MAPB: f32 = 872.0;
type P = (f32, f32);

const COAST: [P; 18] = [(-40.0, 650.0), (160.0, 636.0), (360.0, 622.0), (500.0, 606.0), (540.0, 520.0), (580.0, 420.0), (640.0, 330.0), (722.0, 292.0), (800.0, 330.0), (850.0, 420.0), (890.0, 520.0), (990.0, 600.0), (1160.0, 642.0), (1340.0, 636.0), (1500.0, 596.0), (1660.0, 540.0), (1800.0, 486.0), (1960.0, 440.0)];
const ROADC: [P; 12] = [(-60.0, 716.0), (160.0, 706.0), (360.0, 696.0), (560.0, 684.0), (760.0, 670.0), (960.0, 676.0), (1160.0, 694.0), (1340.0, 708.0), (1500.0, 790.0), (1660.0, 716.0), (1800.0, 648.0), (1980.0, 596.0)];
const BREAK: [P; 6] = [(772.0, 300.0), (900.0, 286.0), (1060.0, 306.0), (1220.0, 356.0), (1360.0, 430.0), (1470.0, 520.0)];

fn catmull(p: &[P], seg: i32) -> Vec<P> {
    let mut o = vec![];
    let n = p.len();
    for i in 0..n - 1 {
        let p0 = p[i.saturating_sub(1)]; let p1 = p[i]; let p2 = p[i + 1]; let p3 = p[(i + 2).min(n - 1)];
        for s in 0..seg {
            let t = s as f32 / seg as f32; let t2 = t * t; let t3 = t2 * t;
            o.push((
                0.5 * ((2.0 * p1.0) + (-p0.0 + p2.0) * t + (2.0 * p0.0 - 5.0 * p1.0 + 4.0 * p2.0 - p3.0) * t2 + (-p0.0 + 3.0 * p1.0 - 3.0 * p2.0 + p3.0) * t3),
                0.5 * ((2.0 * p1.1) + (-p0.1 + p2.1) * t + (2.0 * p0.1 - 5.0 * p1.1 + 4.0 * p2.1 - p3.1) * t2 + (-p0.1 + 3.0 * p1.1 - 3.0 * p2.1 + p3.1) * t3),
            ));
        }
    }
    o.push(p[n - 1]);
    o
}
fn offset(pts: &[P], d: f32) -> Vec<P> {
    let n = pts.len();
    pts.iter().enumerate().map(|(i, p)| {
        let a = pts[i.saturating_sub(1)]; let b = pts[(i + 1).min(n - 1)];
        let mut tx = b.0 - a.0; let mut ty = b.1 - a.1;
        let l = hypot(tx, ty); let l = if l == 0.0 { 1.0 } else { l };
        tx /= l; ty /= l;
        (p.0 - ty * d, p.1 + tx * d)
    }).collect()
}
fn stroke_pts(x: &mut Canvas, pts: &[P]) {
    x.begin();
    for (i, p) in pts.iter().enumerate() { if i > 0 { x.lt(p.0, p.1) } else { x.mt(p.0, p.1) } }
    x.stroke();
}
fn path_len(pts: &[P]) -> Vec<f32> {
    let mut c = vec![0.0f32];
    for i in 1..pts.len() { let v = c[i - 1] + hypot(pts[i].0 - pts[i - 1].0, pts[i].1 - pts[i - 1].1); c.push(v); }
    c
}
fn at_len(pts: &[P], cum: &[f32], s: f32) -> (f32, f32, f32) {
    let s = s.max(0.0).min(cum[cum.len() - 1] - 0.001);
    let (mut lo, mut hi) = (0usize, cum.len() - 1);
    while hi - lo > 1 { let m = (lo + hi) >> 1; if cum[m] <= s { lo = m } else { hi = m } }
    let d = cum[hi] - cum[lo]; let d = if d == 0.0 { 1.0 } else { d };
    let f = (s - cum[lo]) / d;
    let a = pts[lo]; let b = pts[hi];
    (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f, (b.1 - a.1).atan2(b.0 - a.0))
}
fn to_path(pts: &[P]) -> Path {
    let mut p = Path::new();
    for (i, q) in pts.iter().enumerate() { if i > 0 { p.line_to(q.0, q.1) } else { p.move_to(q.0, q.1) } }
    p
}

struct Car { s: f32, sp: f32, lane: bool, c: &'static str }
struct Tram { s: f32, dir: f32, col: &'static str }
struct Bt { u: f32, sp: f32, rx: f32, ry: f32, cx: f32, cy: f32, s: f32 }
struct Sh { x: f32, y: f32, r: f32, sp: f32 }

pub struct Aerial {
    sea: Layer, land: Layer, fore: Layer,
    coast: Vec<P>, brk10: Vec<P>,
    road: Vec<P>, track: Vec<P>, road_cum: Vec<f32>, track_cum: Vec<f32>,
    lamp_pts: Vec<P>, blocks: Vec<[f32; 4]>,
    city_clip: Path,
    qx: f32, qy: f32,
    cars: Vec<Car>, trams: Vec<Tram>, boats: Vec<Bt>, ship_x: f32, shadows: Vec<Sh>,
}
fn empty() -> Layer { Layer { pm: None, ox: 0, oy: 0 } }

impl Aerial {
    pub fn new() -> Aerial {
        let ccols = ["#c0392b", "#e8e8ec", "#2e4f8f", "#f2c14e", "#222831", "#d9d9de", "#3c8f5a", "#d0d0d0"];
        let mut r = Rnd::new(19);
        let mut cars = vec![];
        for i in 0..46 {
            let s = r.f();
            let sp = (0.012 + r.f() * 0.012) * if i % 2 == 1 { 1.0 } else { -1.0 };
            let c = ccols[((r.f() * 8.0) as usize).min(7)];
            cars.push(Car { s, sp, lane: i % 2 == 1, c });
        }
        let mut r = Rnd::new(61);
        let mut boats = vec![];
        for i in 0..5 {
            let u = r.f();
            let sp = (0.004 + r.f() * 0.006) * if i % 2 == 1 { 1.0 } else { -1.0 };
            let rx = 150.0 + r.f() * 180.0;
            let ry = 50.0 + r.f() * 60.0;
            let cx = 1100.0 + (r.f() - 0.5) * 140.0;
            let cy = 470.0 + r.f() * 20.0;
            let s = 0.7 + r.f() * 0.5;
            boats.push(Bt { u, sp, rx, ry, cx, cy, s });
        }
        let mut r = Rnd::new(81);
        let mut shadows = vec![];
        for _ in 0..7 { let x = r.f() * W; let y = r.f() * MAPB; let rr_ = 120.0 + r.f() * 160.0; let sp = 6.0 + r.f() * 8.0; shadows.push(Sh { x, y, r: rr_, sp }); }
        Aerial {
            sea: empty(), land: empty(), fore: empty(), coast: vec![], brk10: catmull(&BREAK, 10),
            road: vec![], track: vec![], road_cum: vec![], track_cum: vec![], lamp_pts: vec![], blocks: vec![],
            city_clip: Path::new(), qx: 722.0, qy: 316.0,
            cars, trams: vec![Tram { s: 0.0, dir: 1.0, col: "#3a6fc4" }, Tram { s: 0.6, dir: -1.0, col: "#f2b82e" }],
            boats, ship_x: 200.0, shadows,
        }
    }
}

impl Scene for Aerial {
    fn build(&mut self, cx: &Ctx) {
        let mut ax = cx.layer();
        let mut bx = cx.layer();
        let mut fx = cx.layer();
        let mut r = Rnd::new(5);
        self.blocks.clear();
        let coast = catmull(&COAST, 18);
        // water
        ax.fs(lg(0.0, 0.0, 0.0, MAPB, &[(0.0, "#1b5f9c"), (0.45, "#2a82c0"), (1.0, "#47b0d8")]));
        ax.fr(0.0, 0.0, W, H);
        ax.save(); ax.alpha(0.8);
        ax.fs(rg(1090.0, 470.0, 20.0, 520.0, &[(0.0, "#6fd0d8"), (0.55, "#4cb4d6"), (1.0, "rgba(60,150,200,0)")]));
        ax.fr(0.0, 0.0, W, MAPB); ax.restore();
        ax.cap(Cap::Round); ax.round_join(true);
        for (w, al, col) in [(90.0f32, 0.16f32, "200,245,240"), (54.0, 0.2, "210,248,242"), (26.0, 0.28, "230,252,246")] {
            ax.ss(format!("rgba({},{})", col, al).as_str()); ax.lw(w); stroke_pts(&mut ax, &coast);
        }
        for _ in 0..60 {
            let p = coast[((r.f() * coast.len() as f32) as usize).min(coast.len() - 1)];
            ax.fs("rgba(235,230,190,.25)");
            let (a, b, c2, d, e) = (r.f(), r.f(), r.f(), r.f(), r.f());
            ax.begin(); ax.ell(p.0 + (a - 0.5) * 40.0, p.1 - 8.0 - b * 28.0, 8.0 + c2 * 16.0, 3.0 + d * 5.0, e, 0.0, TAU); ax.fill();
        }
        let brk = catmull(&BREAK, 16);
        ax.ss("rgba(30,70,100,.3)"); ax.lw(26.0); stroke_pts(&mut ax, &brk);
        ax.ss("#a9a396"); ax.lw(18.0); stroke_pts(&mut ax, &brk);
        ax.ss("#cfc8b6"); ax.lw(7.0); stroke_pts(&mut ax, &brk);
        ax.fs("#8c8678");
        for p in &brk { for _ in 0..3 {
            let (a, b, c2) = (r.f(), r.f(), r.f());
            ax.begin(); ax.arc(p.0 + (a - 0.5) * 18.0, p.1 + (b - 0.5) * 18.0, 3.0 + c2 * 3.0, 0.0, TAU); ax.fill();
        } }
        // land
        let mut land = Path::new();
        for (i, p) in coast.iter().enumerate() { if i > 0 { land.line_to(p.0, p.1) } else { land.move_to(p.0, p.1) } }
        land.line_to(W + 40.0, H); land.line_to(-40.0, H); land.close();
        bx.save(); bx.clip_path(&land, false);
        bx.fs(lg(0.0, 300.0, 0.0, MAPB, &[(0.0, "#d8cfae"), (1.0, "#cbbf98")])); bx.fr(0.0, 0.0, W, H);
        bx.save(); bx.translate(900.0, 800.0); bx.rotate(-0.2);
        let road_w = 14.0f32;
        let roofs = ["#efe6cf", "#e4d4b0", "#f2dcc0", "#dcc6a0", "#e9ddc6", "#ccb892", "#d9e4de"];
        let mut gy = -900.0f32;
        while gy < 700.0 {
            let mut gx = -1500.0f32;
            while gx < 1700.0 {
                let w = 80.0 - r.f() * 10.0; let h = 64.0 - r.f() * 8.0;
                if r.f() < 0.07 {
                    bx.fs("#8fb872"); bx.fr(gx, gy, w, h);
                    for _ in 0..26 {
                        bx.fs(if r.f() < 0.5 { "#4f9a54" } else { "#68ae5e" });
                        let (a, b, c2) = (r.f(), r.f(), r.f());
                        bx.begin(); bx.arc(gx + a * w, gy + b * h, 4.0 + c2 * 4.0, 0.0, TAU); bx.fill();
                    }
                    gx += 80.0 + road_w; continue;
                }
                let nb = 1 + (r.f() * 3.0) as i32;
                for k in 0..nb {
                    let bw = (w - 6.0) / nb as f32;
                    let bh = h - 6.0 - r.f() * 14.0;
                    let bxx = gx + 3.0 + k as f32 * bw;
                    let byy = gy + 3.0 + r.f() * 6.0;
                    bx.fs("rgba(60,45,30,.28)"); bx.fr(bxx + 6.0, byy + 7.0, bw - 2.0, bh);
                    bx.fs(roofs[((r.f() * 7.0) as usize).min(6)]); bx.fr(bxx, byy, bw - 2.0, bh);
                    bx.fs("rgba(255,255,255,.35)"); bx.fr(bxx, byy, bw - 2.0, 2.0);
                    bx.fs("rgba(90,70,40,.22)"); bx.fr(bxx + bw * 0.15, byy + bh * 0.2, bw * 0.4, bh * 0.3);
                }
                self.blocks.push([gx, gy, w, h]);
                gx += 80.0 + road_w;
            }
            gy += 64.0 + road_w;
        }
        bx.restore(); bx.restore();
        let road = catmull(&ROADC, 16);
        let prom = offset(&coast, 13.0);
        let track = offset(&road, 40.0);
        let mut strip = Path::new();
        for (i, p) in coast.iter().enumerate() { if i > 0 { strip.line_to(p.0, p.1) } else { strip.move_to(p.0, p.1) } }
        for i in (0..road.len()).rev() { strip.line_to(road[i].0, road[i].1 - 30.0); }
        strip.close();
        bx.save(); bx.clip_path(&strip, false);
        bx.fs(lg(0.0, 300.0, 0.0, 760.0, &[(0.0, "#dccf9e"), (1.0, "#c9cf92")])); bx.fr(0.0, 0.0, W, H);
        for _ in 0..420 {
            let x = r.f() * W; let y = 250.0 + r.f() * 520.0;
            bx.fs(if r.f() < 0.5 { "rgba(80,140,70,.45)" } else { "rgba(240,225,170,.5)" });
            let (a, b, c2) = (r.f(), r.f(), r.f());
            bx.begin(); bx.ell(x, y, 6.0 + a * 20.0, 3.0 + b * 8.0, c2, 0.0, TAU); bx.fill();
        }
        bx.restore();
        bx.cap(Cap::Butt); bx.round_join(true);
        bx.ss("#efe4c2"); bx.lw(8.0); stroke_pts(&mut bx, &coast);
        bx.ss("#d6c9a2"); bx.lw(18.0); stroke_pts(&mut bx, &prom);
        bx.ss("#c0b690"); bx.dash(&[3.0, 14.0]); bx.lw(2.0); stroke_pts(&mut bx, &prom); bx.dash(&[]);
        bx.ss("#8d8f98"); bx.lw(28.0); bx.begin(); bx.mt(722.0, 676.0); bx.lt(722.0, 350.0); bx.stroke();
        bx.ss("#585d68"); bx.lw(22.0); bx.stroke();
        bx.ss("rgba(255,255,255,.5)"); bx.lw(1.6); bx.dash(&[12.0, 12.0]); bx.stroke(); bx.dash(&[]);
        bx.ss("#8d8f98"); bx.lw(58.0); stroke_pts(&mut bx, &road);
        bx.ss("#50555f"); bx.lw(48.0); stroke_pts(&mut bx, &road);
        bx.ss("rgba(255,255,255,.55)"); bx.lw(2.0); bx.dash(&[16.0, 14.0]); stroke_pts(&mut bx, &road); bx.dash(&[]);
        bx.ss("#6a6458"); bx.lw(20.0); stroke_pts(&mut bx, &track);
        bx.ss("#8a8478"); bx.lw(14.0); stroke_pts(&mut bx, &track);
        bx.ss("#4a4640"); bx.lw(2.0);
        stroke_pts(&mut bx, &offset(&track, -3.5)); stroke_pts(&mut bx, &offset(&track, 3.5));
        self.road_cum = path_len(&road); self.track_cum = path_len(&track);
        let mut i = 4;
        while i < prom.len() - 4 {
            let p = prom[i];
            bx.fs("rgba(30,50,20,.3)"); bx.begin(); bx.arc(p.0 + 3.0, p.1 + 4.0, 7.0, 0.0, TAU); bx.fill();
            bx.fs("#2f8a3a"); bx.begin(); bx.arc(p.0, p.1, 6.0, 0.0, TAU); bx.fill();
            bx.fs("#43a64d"); bx.begin(); bx.arc(p.0 - 1.5, p.1 - 1.5, 3.2, 0.0, TAU); bx.fill();
            i += 14;
        }
        self.lamp_pts.clear();
        let mut i = 2;
        while i < road.len() - 2 { let o = offset(&[road[i - 1], road[i], road[i + 1]], -26.0)[1]; self.lamp_pts.push(o); i += 12; }
        self.city_clip = Path::new(); self.city_clip.add_path(&land); self.city_clip.add_path(&strip);
        for p in &self.lamp_pts { bx.fs("#e7dfa8"); bx.begin(); bx.arc(p.0, p.1, 2.0, 0.0, TAU); bx.fill(); }
        // Qaitbay
        let (qx, qy) = (722.0f32, 316.0f32);
        bx.fs("rgba(60,45,30,.3)"); bx.fr(qx - 34.0 + 7.0, qy - 30.0 + 8.0, 78.0, 64.0);
        bx.fs(lg(qx - 38.0, qy - 34.0, qx + 40.0, qy + 34.0, &[(0.0, "#f0e3b8"), (1.0, "#d6c598")])); bx.fr(qx - 38.0, qy - 34.0, 78.0, 66.0);
        bx.ss("#bba97a"); bx.lw(3.0); bx.stroke_rect(qx - 38.0, qy - 34.0, 78.0, 66.0);
        for (dx, dy) in [(-38.0f32, -34.0f32), (40.0, -34.0), (-38.0, 32.0), (40.0, 32.0)] {
            bx.fs("#e6d6a6"); bx.begin(); bx.arc(qx + dx, qy + dy, 11.0, 0.0, TAU); bx.fill();
            bx.ss("#bba97a"); bx.lw(2.0); bx.stroke();
        }
        bx.fs("#e8d9ac"); bx.fr(qx - 18.0, qy - 14.0, 38.0, 30.0); bx.ss("#bba97a"); bx.stroke_rect(qx - 18.0, qy - 14.0, 38.0, 30.0);
        bx.fs("#f4ebc8"); bx.begin(); bx.arc(qx + 1.0, qy + 1.0, 11.0, 0.0, TAU); bx.fill();
        bx.fs("#4f9488"); bx.begin(); bx.arc(qx + 1.0, qy + 1.0, 6.0, 0.0, TAU); bx.fill();
        self.qx = qx; self.qy = qy;
        // Bibliotheca disc
        let (bxx, byy) = (1500.0f32, 676.0f32);
        bx.fs("#e6ddc4"); bx.begin(); bx.ell(bxx, byy + 4.0, 112.0, 66.0, 0.0, 0.0, TAU); bx.fill();
        bx.fs("#5aa8cf"); bx.begin(); bx.ell(bxx - 6.0, byy + 36.0, 90.0, 20.0, 0.0, 0.0, TAU); bx.fill();
        bx.fs("rgba(60,45,30,.3)"); bx.begin(); bx.ell(bxx + 14.0, byy + 8.0, 80.0, 54.0, 0.0, 0.0, TAU); bx.fill();
        bx.fs("#9aa6b2"); bx.begin(); bx.ell(bxx, byy - 2.0, 78.0, 54.0, 0.0, 0.0, TAU); bx.fill();
        bx.fs(lg(bxx - 80.0, byy - 60.0, bxx + 80.0, byy + 50.0, &[(0.0, "#f4f7f9"), (1.0, "#8c98a4")]));
        bx.begin(); bx.ell(bxx, byy - 8.0, 72.0, 50.0, 0.0, 0.0, TAU); bx.fill();
        bx.ss("rgba(60,75,90,.4)"); bx.lw(1.4);
        for i in 0..20 {
            let an = i as f32 / 20.0 * TAU;
            bx.begin(); bx.mt(bxx, byy - 8.0); bx.lt(bxx + an.cos() * 72.0, byy - 8.0 + an.sin() * 50.0); bx.stroke();
        }
        let mut s = 0.3f32;
        while s < 1.0 { bx.begin(); bx.ell(bxx, byy - 8.0, 72.0 * s, 50.0 * s, 0.0, 0.0, TAU); bx.stroke(); s += 0.28; }
        bx.fs("rgba(110,170,205,.55)"); bx.begin(); bx.ell(bxx - 14.0, byy - 26.0, 48.0, 16.0, -0.1, 0.0, TAU); bx.fill();
        bx.fs("#c4cbd2"); bx.begin(); bx.arc(bxx - 130.0, byy + 22.0, 20.0, 0.0, TAU); bx.fill();
        bx.fs("#e8edf0"); bx.begin(); bx.arc(bxx - 133.0, byy + 19.0, 13.0, 0.0, TAU); bx.fill();
        bx.fs(lg(0.0, 0.0, 420.0, 0.0, &[(0.0, "rgba(170,205,225,.5)"), (1.0, "rgba(170,205,225,0)")])); bx.fr(0.0, 0.0, 420.0, MAPB);
        // foreground terrace
        promenade(&mut fx, GR, "#d9cfb2", "#c8bd9e", 3);
        fx.fs(lg(0.0, GR - 64.0, 0.0, GR - 54.0, &[(0.0, "#f4ecd2"), (1.0, "#d6caa8")])); fx.fr(0.0, GR - 64.0, W, 10.0);
        fx.fs("rgba(60,45,25,.3)"); fx.fr(0.0, GR - 54.0, W, 4.0);
        let mut x = 0.0f32;
        while x < W {
            fx.fs(lg(x, 0.0, x + 10.0, 0.0, &[(0.0, "#efe5c6"), (1.0, "#b9ad8a")]));
            fx.begin(); fx.mt(x + 3.0, GR - 50.0); fx.qt(x + 9.0, GR - 30.0, x + 3.0, GR - 22.0); fx.lt(x + 12.0, GR - 22.0); fx.qt(x + 6.0, GR - 30.0, x + 12.0, GR - 50.0); fx.fill();
            fx.fr(x + 1.0, GR - 22.0, 13.0, 22.0);
            x += 34.0;
        }
        fx.fs("#e8dec0"); fx.fr(0.0, GR - 8.0, W, 8.0);
        self.coast = coast; self.road = road; self.track = track;
        self.sea = ax.into_layer(); self.land = bx.into_layer(); self.fore = fx.into_layer();
    }

    fn draw(&mut self, c: &mut Canvas, env: &Env) {
        let (t, dt, wd) = (env.t, env.dt, env.st.wd);
        c.layer(&self.sea);
        c.save(); c.begin(); c.rect(0.0, 0.0, W, MAPB); c.clip(); c.cap(Cap::Round);
        let mut r = Rnd::new((t * 4.0).floor() as u32 + 3);
        let sp = 0.6 + wd / 25.0;
        for i in 0..150 {
            let a = r.f(); let b = r.f();
            let x = (a * (W + 200.0) + t * sp * 14.0 * (0.5 + b)).rem_euclid(W + 200.0) - 100.0;
            let y = r.f() * MAPB; let len = 6.0 + r.f() * 16.0;
            c.ss(format!("rgba(255,255,255,{})", 0.1 + r.f() * 0.22).as_str());
            c.lw(1.5 + r.f() * 1.5);
            c.begin(); c.mt(x, y); c.lt(x + len, y + (t * 2.0 + i as f32).sin() * 1.5); c.stroke();
        }
        c.restore();
        c.save(); c.cap(Cap::Round); c.dash(&[14.0, 18.0]); c.dash_off(-t * 8.0); c.ss("rgba(255,255,255,.5)"); c.lw(3.0);
        c.begin();
        for (i, p) in self.coast.iter().enumerate() { if i > 0 { c.lt(p.0, p.1 - 3.0) } else { c.mt(p.0, p.1 - 3.0) } }
        c.stroke();
        c.dash_off(t * 6.0); c.ss("rgba(255,255,255,.55)"); c.lw(2.5);
        c.begin();
        for (i, p) in self.brk10.iter().enumerate() { if i > 0 { c.lt(p.0 - 2.0, p.1 - 14.0) } else { c.mt(p.0 - 2.0, p.1 - 14.0) } }
        c.stroke(); c.restore();
        for b in self.boats.iter_mut() {
            b.u += b.sp * dt * 0.12;
            let a = b.u * TAU;
            let (x, y) = (b.cx + a.cos() * b.rx, b.cy + a.sin() * b.ry);
            let sg = b.sp.signum();
            let (dx, dy) = (-a.sin() * sg * b.rx, a.cos() * sg * b.ry);
            let ang = dy.atan2(dx);
            c.save(); c.translate(x, y); c.rotate(ang); c.scale(b.s, b.s);
            c.fs("rgba(255,255,255,.35)"); c.begin(); c.mt(-8.0, 0.0); c.lt(-60.0, -12.0); c.lt(-60.0, 12.0); c.fill();
            c.fs("rgba(10,40,80,.3)"); c.begin(); c.ell(3.0, 4.0, 22.0, 8.0, 0.0, 0.0, TAU); c.fill();
            c.fs("#c0563a"); c.begin(); c.mt(-18.0, -6.0); c.qt(10.0, -10.0, 24.0, 0.0); c.qt(10.0, 10.0, -18.0, 6.0); c.close(); c.fill();
            c.fs("#f4e8c8"); c.fr(-6.0, -4.0, 12.0, 8.0); c.restore();
        }
        self.ship_x += 7.0 * dt; if self.ship_x > W + 120.0 { self.ship_x = -120.0; }
        c.save(); c.translate(self.ship_x, 140.0);
        c.fs("rgba(255,255,255,.3)"); c.begin(); c.mt(-50.0, 0.0); c.lt(-250.0, -18.0); c.lt(-250.0, 18.0); c.fill();
        c.fs("rgba(0,20,50,.3)"); c.fr(-48.0, -8.0, 112.0, 22.0);
        c.fs("#53606e"); c.fr(-52.0, -12.0, 112.0, 22.0);
        c.fs("#b9c2cc"); c.fr(-10.0, -9.0, 34.0, 16.0);
        c.fs("#b64a3a"); c.fr(36.0, -9.0, 18.0, 16.0); c.restore();
        c.layer(&self.land);
        c.fs("#d9433b"); c.save(); c.translate(self.qx + 1.0, self.qy + 1.0); c.rotate((t * 3.0).sin() * 0.2); c.fr(0.0, -1.0, 10.0, 5.0); c.restore();
        let tot = self.road_cum[self.road_cum.len() - 1];
        for v in self.cars.iter_mut() {
            v.s = (v.s + v.sp * dt * 0.1 + 1.0) % 1.0;
            let p = at_len(&self.road, &self.road_cum, v.s * tot);
            let o = if v.lane { -9.0 } else { 9.0 };
            c.save(); c.translate(p.0 - p.2.sin() * o, p.1 + p.2.cos() * o); c.rotate(p.2 + if v.sp < 0.0 { std::f32::consts::PI } else { 0.0 });
            c.fs("rgba(0,0,0,.28)"); c.fr(-6.0, -2.5, 13.0, 7.0);
            c.fs(v.c); c.rr(-6.0, -3.5, 12.0, 7.0, 2.0); c.fill();
            c.fs("rgba(20,30,40,.7)"); c.fr(-1.0, -2.5, 5.0, 5.0); c.restore();
        }
        let tot = self.track_cum[self.track_cum.len() - 1];
        for tm in self.trams.iter_mut() {
            tm.s = (tm.s + tm.dir * dt * 0.012 + 1.0) % 1.0;
            for k in 0..3 {
                let p = at_len(&self.track, &self.track_cum, ((tm.s * tot - k as f32 * 27.0 * tm.dir) + tot) % tot);
                c.save(); c.translate(p.0, p.1); c.rotate(p.2);
                c.fs("rgba(0,0,0,.3)"); c.rr(-12.0, -5.0, 26.0, 13.0, 3.0); c.fill();
                c.fs(tm.col); c.rr(-13.0, -6.0, 26.0, 12.0, 3.0); c.fill();
                c.fs("#f6efd0"); c.fr(-9.0, -4.0, 18.0, 8.0);
                c.fs("rgba(60,80,100,.55)");
                let mut w = -8.0f32; while w < 8.0 { c.fr(w, -3.0, 3.4, 6.0); w += 5.0; }
                c.restore();
            }
        }
        let sh = env.p * 0.16 + env.st.rn * 0.06;
        if sh > 0.01 {
            c.save(); c.begin(); c.rect(0.0, 0.0, W, MAPB); c.clip();
            for s in self.shadows.iter_mut() {
                s.x += s.sp * dt * (1.0 + wd / 20.0);
                if s.x > W + s.r * 1.4 { s.x = -s.r * 1.4; }
                let a0 = format!("rgba(20,30,50,{})", sh * 1.3);
                c.fs(rg(s.x, s.y, s.r * 0.2, s.r, &[(0.0, a0.as_str()), (1.0, "rgba(20,30,50,0)")]));
                c.fr(s.x - s.r, s.y - s.r * 0.7, s.r * 2.0, s.r * 1.4);
            }
            c.restore();
        }
        c.layer(&self.fore);
    }

    fn lights(&mut self, c: &mut Canvas, env: &Env) {
        let (n, t, p) = (env.n, env.t, env.p);
        c.save(); c.begin(); c.rect(0.0, 0.0, W, MAPB); c.clip(); c.alpha((n * (1.0 - p * 0.3)).min(1.0)); c.comp(Comp::Lighter);
        c.fs(lg(0.0, 300.0, 0.0, MAPB, &[(0.0, "rgba(255,190,100,0)"), (1.0, "rgba(255,190,100,.2)")])); c.fr(0.0, 300.0, W, MAPB - 300.0);
        let mut r = Rnd::new(42);
        c.save(); c.clip_path(&self.city_clip, true); c.translate(900.0, 800.0); c.rotate(-0.2);
        for b in &self.blocks {
            if r.f() < 0.5 {
                c.fs("rgba(255,205,120,.55)");
                let (a, b2, w) = (r.f(), r.f(), r.f());
                c.fr(b[0] + 8.0 + a * 30.0, b[1] + 8.0 + b2 * 20.0, 6.0 + w * 16.0, 5.0);
            }
            c.fs("rgba(255,200,110,.10)"); c.fr(b[0] + b[2], b[1] - 6.0, 12.0, b[3] + 12.0);
        }
        c.restore();
        for q in &self.lamp_pts { glow(c, q.0, q.1, 22.0, "255,225,150", 0.8); }
        let tot = self.road_cum[self.road_cum.len() - 1];
        for v in &self.cars {
            let q = at_len(&self.road, &self.road_cum, v.s * tot);
            let o = if v.lane { -9.0 } else { 9.0 };
            let dir = q.2 + if v.sp < 0.0 { std::f32::consts::PI } else { 0.0 };
            glow(c, q.0 - q.2.sin() * o + dir.cos() * 8.0, q.1 + q.2.cos() * o + dir.sin() * 8.0, 16.0, "255,245,200", 0.8);
        }
        c.save(); c.translate(self.qx + 1.0, self.qy + 1.0); c.rotate(t * 0.7);
        c.fs(lg(0.0, 0.0, 420.0, 0.0, &[(0.0, "rgba(255,240,170,.55)"), (1.0, "rgba(255,240,170,0)")]));
        c.begin(); c.mt(0.0, 0.0); c.lt(420.0, -46.0); c.lt(420.0, 46.0); c.fill(); c.restore();
        glow(c, self.qx + 1.0, self.qy + 1.0, 60.0, "255,235,150", 0.9);
        glow(c, 1500.0, 676.0, 130.0, "255,225,170", 0.38);
        c.restore();
        c.alpha(n.min(1.0)); c.comp(Comp::Lighter);
        for x in [240.0f32, 820.0, 1400.0, 1880.0] { glow(c, x, GR - 30.0, 150.0, "255,225,150", 0.35); }
    }
}
