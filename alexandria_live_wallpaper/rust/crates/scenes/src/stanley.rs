//! Stanley Bridge seen from a high terrace.
use crate::canvas::*;
use crate::kit::*;

const TAU: f32 = std::f32::consts::TAU;
const GR: f32 = GROUND;
const HOR: f32 = 318.0;
const MAPB: f32 = 872.0;
const F: (f32, f32) = (640.0, 430.0);
const N: (f32, f32) = (1700.0, 820.0);
const CR: (f32, f32) = (250.0, 30.0);
const TH: f32 = 34.0;
const PIER: f32 = 190.0;
const UMAX: f32 = 1.22;
const TS: f32 = 1.3;

fn s_of(u: f32) -> f32 { 0.22 + 0.78 * u }
fn pt(u: f32, v: f32, h: f32) -> (f32, f32) {
    let s = s_of(u);
    (F.0 + (N.0 - F.0) * u + CR.0 * s * v, F.1 + (N.1 - F.1) * u + CR.1 * s * v - h * s)
}
fn ang() -> f32 { (N.1 - F.1).atan2(N.0 - F.0) }
fn u_at(j: f32, n: f32, pw: f32) -> f32 { (j / n).powf(pw) * UMAX - 0.02 }

struct Car { u: f32, v: f32, dir: f32, sp: f32, c: &'static str, bus: bool }

pub struct Stanley {
    sea: Layer, back: Layer, front: Layer, fore: Layer,
    lit: Vec<[f32; 5]>, lamps: Vec<[f32; 3]>, tops: Vec<[f32; 4]>, footings: Vec<[f32; 3]>,
    cars: Vec<Car>,
}
fn empty() -> Layer { Layer { pm: None, ox: 0, oy: 0 } }

fn ptarch(x: &mut Canvas, cx: f32, y: f32, w: f32, h: f32, fill: &str, rim: Option<&str>) {
    x.fs(fill);
    x.begin(); x.mt(cx - w / 2.0, y + h); x.lt(cx - w / 2.0, y + h * 0.45); x.qt(cx - w / 2.0, y + h * 0.12, cx, y); x.qt(cx + w / 2.0, y + h * 0.12, cx + w / 2.0, y + h * 0.45); x.lt(cx + w / 2.0, y + h); x.fill();
    if let Some(rim) = rim {
        x.ss(rim); x.lw((w * 0.1).max(1.5));
        x.begin(); x.mt(cx - w / 2.0, y + h * 0.45); x.qt(cx - w / 2.0, y + h * 0.12, cx, y); x.qt(cx + w / 2.0, y + h * 0.12, cx + w / 2.0, y + h * 0.45); x.stroke();
    }
}
fn face(x: &mut Canvas, l: f32, t: f32, w: f32, h: f32, d: f32, front: Style, side: &str, topc: Option<&str>) {
    x.fs(front); x.fr(l, t, w, h);
    x.fs(side); x.begin(); x.mt(l + w, t); x.lt(l + w + d, t - d * 0.34); x.lt(l + w + d, t + h - d * 0.34); x.lt(l + w, t + h); x.close(); x.fill();
    if let Some(tc) = topc {
        x.fs(tc); x.begin(); x.mt(l, t); x.lt(l + d, t - d * 0.34); x.lt(l + w + d, t - d * 0.34); x.lt(l + w, t); x.close(); x.fill();
    }
}
fn stone_rows(x: &mut Canvas, l: f32, t: f32, w: f32, h: f32, d: f32, gap: f32, sc: f32) {
    x.fs("rgba(50,36,16,.22)");
    let mut yy = t + gap;
    while yy < t + h {
        x.fr(l, yy, w, 1.6 * sc);
        x.begin(); x.mt(l + w, yy); x.lt(l + w + d, yy - d * 0.34); x.lt(l + w + d, yy - d * 0.34 + 1.6 * sc); x.lt(l + w, yy + 1.6 * sc); x.fill();
        yy += gap;
    }
}

fn tower(x: &mut Canvas, tops: &mut Vec<[f32; 4]>, bx: f32, by: f32, s: f32) {
    let sc = s * TS;
    let (bw, bd, bh) = (190.0 * sc, 76.0 * sc, (TH + PIER) * s);
    let bl = bx - bw / 2.0;
    face(x, bl, by, bw, bh, bd, lg(bl, 0.0, bl + bw, 0.0, &[(0.0, "#dbc088"), (1.0, "#b99b60")]).into(), "#8f774a", None);
    stone_rows(x, bl, by, bw, bh, bd, 17.0 * sc, sc);
    x.fs("#c7ab70"); x.fr(bl - 6.0 * sc, by + bh - 24.0 * sc, bw + 12.0 * sc, 24.0 * sc);
    x.fs("rgba(50,36,16,.3)"); x.fr(bl - 6.0 * sc, by + bh - 4.0 * sc, bw + 12.0 * sc, 4.0 * sc);
    face(x, bl - 6.0 * sc, by - 14.0 * sc, bw + 12.0 * sc, 16.0 * sc, bd + 6.0 * sc, "#dcc58f".into(), "#a98c55", Some("#ecd9a6"));
    x.fs("#dcc58f");
    for i in 0..9 { x.fr(bl - 6.0 * sc + i as f32 * (bw + 12.0 * sc) / 9.0, by - 26.0 * sc, (bw + 12.0 * sc) / 9.0 - 7.0 * sc, 12.0 * sc); }
    // shaft
    let (sw, sh) = (118.0 * sc, 270.0 * sc);
    let sd = sw * 0.46;
    let sl = bx - sw / 2.0; let st = by - 14.0 * sc - sh;
    face(x, sl, st, sw, sh, sd, lg(sl, 0.0, sl + sw, 0.0, &[(0.0, "#e6cd94"), (0.7, "#d1b073"), (1.0, "#b8985a")]).into(), "#9a7d46", None);
    stone_rows(x, sl, st, sw, sh, sd, 16.0 * sc, sc);
    x.fs("rgba(255,255,255,.18)"); x.fr(sl, st, 5.0 * sc, sh);
    ptarch(x, bx - 27.0 * sc, by - 14.0 * sc - 122.0 * sc, 40.0 * sc, 122.0 * sc, "#46341d", Some("#ecd9a2"));
    ptarch(x, bx + 27.0 * sc, by - 14.0 * sc - 122.0 * sc, 40.0 * sc, 122.0 * sc, "#46341d", Some("#ecd9a2"));
    ptarch(x, bx - 27.0 * sc, by - 14.0 * sc - 232.0 * sc, 26.0 * sc, 64.0 * sc, "#506b73", Some("#ecd9a2"));
    ptarch(x, bx + 27.0 * sc, by - 14.0 * sc - 232.0 * sc, 26.0 * sc, 64.0 * sc, "#506b73", Some("#ecd9a2"));
    x.save(); x.translate(sl + sw, 0.0); x.transform(1.0, -0.34, 0.0, 1.0, 0.0, 0.0);
    ptarch(x, sd * 0.5, by - 14.0 * sc - 122.0 * sc + (sd * 0.5) * 0.34, 26.0 * sc, 110.0 * sc, "#2f2212", None);
    x.restore();
    tops.push([bx - 27.0 * sc - 13.0 * sc, by - 14.0 * sc - 224.0 * sc, 26.0 * sc, 56.0 * sc]);
    tops.push([bx + 27.0 * sc - 13.0 * sc, by - 14.0 * sc - 224.0 * sc, 26.0 * sc, 56.0 * sc]);
    // balcony slab
    let bt0 = st - 2.0 * sc;
    face(x, sl - 14.0 * sc, bt0 - 16.0 * sc, sw + 28.0 * sc, 16.0 * sc, sd + 14.0 * sc, "#dcc58f".into(), "#a68a52", Some("#ecd9a6"));
    x.fs("#b4975a");
    for i in 0..7 { x.fr(sl - 10.0 * sc + i as f32 * (sw + 20.0 * sc) / 7.0, bt0, 8.0 * sc, 10.0 * sc); }
    // belvedere
    let (vw, vh) = (sw + 4.0 * sc, 96.0 * sc);
    let vl = bx - vw / 2.0; let vt = bt0 - 16.0 * sc - vh; let vd = vw * 0.46;
    x.fs("rgba(28,20,8,.8)"); x.fr(vl, vt, vw, vh);
    x.fs("rgba(28,20,8,.6)"); x.begin(); x.mt(vl + vw, vt); x.lt(vl + vw + vd, vt - vd * 0.34); x.lt(vl + vw + vd, vt + vh - vd * 0.34); x.lt(vl + vw, vt + vh); x.fill();
    tops.push([vl + 8.0 * sc, vt + 8.0 * sc, vw - 16.0 * sc, vh - 12.0 * sc]);
    for i in 0..6 {
        let cx = vl + i as f32 * (vw - 9.0 * sc) / 5.0;
        x.fs(lg(cx, 0.0, cx + 9.0 * sc, 0.0, &[(0.0, "#f4e5b4"), (1.0, "#b79a60")])); x.fr(cx, vt, 9.0 * sc, vh);
    }
    for i in 1..3 {
        let f = i as f32 / 3.0;
        let (px, py) = (vl + vw + vd * f, vt - vd * f * 0.34);
        x.fs("#c3a56a"); x.fr(px - 3.0 * sc, py, 6.0 * sc, vh);
    }
    x.fs("#e8d6a0"); x.fr(vl - 2.0 * sc, vt + vh * 0.58, vw + 4.0 * sc, 5.0 * sc);
    // roof
    let ov = 20.0 * sc;
    let (rl, rw, rb) = (vl - ov, vw + ov * 2.0, vt + 2.0 * sc);
    let rd = rw * 0.46; let rh = 82.0 * sc;
    let apx = rl + rw / 2.0 + rd / 2.0; let apy = rb - rh - rd * 0.17;
    x.fs("#9a4426"); x.fr(rl, rb - 6.0 * sc, rw, 8.0 * sc);
    x.fs(lg(rl, 0.0, rl + rw, 0.0, &[(0.0, "#dd6f40"), (0.6, "#b5532f"), (1.0, "#98421f")]));
    x.begin(); x.mt(rl, rb - 6.0 * sc); x.lt(rl + rw, rb - 6.0 * sc); x.lt(apx, apy); x.close(); x.fill();
    x.fs("#8a3a1c"); x.begin(); x.mt(rl + rw, rb - 6.0 * sc); x.lt(rl + rw + rd, rb - 6.0 * sc - rd * 0.34); x.lt(apx, apy); x.close(); x.fill();
    x.ss("rgba(60,20,8,.35)"); x.lw(1.3 * sc);
    for i in 1..9 {
        let t = i as f32 / 9.0;
        x.begin(); x.mt(rl + rw * t, rb - 6.0 * sc); x.lt(apx + (rl + rw * t - apx) * 0.05, apy); x.stroke();
    }
    x.fs("#d9c08a"); x.fr(apx - 2.2 * sc, apy - 44.0 * sc, 4.4 * sc, 46.0 * sc);
    x.begin(); x.arc(apx, apy - 46.0 * sc, 6.0 * sc, 0.0, TAU); x.fill();
}

const STEP: f64 = 0.01;
const U0: f64 = -0.05;
fn edge(tg: &mut Canvas, v: f32, h: f32) {
    let mut u = U0; let mut first = true;
    while u <= UMAX as f64 { let p = pt(u as f32, v, h); if first { tg.mt(p.0, p.1); first = false } else { tg.lt(p.0, p.1) } u += STEP; }
}
fn edge_r(tg: &mut Canvas, v: f32, h: f32) {
    let mut u = UMAX as f64;
    while u >= U0 { let p = pt(u as f32, v, h); tg.lt(p.0, p.1); u -= STEP; }
}

fn baluster(tg: &mut Canvas, v: f32) {
    let hb = 28.0f32;
    tg.begin(); edge(tg, v, hb); edge_r(tg, v, hb - 5.0); tg.close(); tg.fs("#ecdfb2"); tg.fill();
    tg.begin(); edge(tg, v, 0.0); edge_r(tg, v, 5.0); tg.close(); tg.fs("#d4c48c"); tg.fill();
    tg.ss("rgba(120,100,60,.55)"); tg.lw(1.6);
    for hh in [11.0f32, 19.0] { tg.begin(); edge(tg, v, hh); tg.stroke(); }
    for j in 0..60 {
        let u = u_at(j as f32, 60.0, 1.7);
        if u < -0.04 { continue; }
        let s = s_of(u); let p = pt(u, v, 0.0); let w = 7.0 * s;
        tg.fs(lg(p.0 - w / 2.0, 0.0, p.0 + w / 2.0, 0.0, &[(0.0, "#f6ecc4"), (1.0, "#b9a672")]));
        tg.fr(p.0 - w / 2.0, p.1 - (hb + 7.0) * s, w, (hb + 9.0) * s);
        tg.fs("#e0d1a0"); tg.fr(p.0 - w * 0.7, p.1 - (hb + 9.0) * s, w * 1.4, 3.0 * s);
    }
}
fn lamp_posts(tg: &mut Canvas, v: f32, out: &mut Vec<[f32; 3]>) {
    for j in 1..24 {
        let u = u_at(j as f32, 24.0, 1.5);
        if u < 0.0 { continue; }
        let s = s_of(u); let p = pt(u, v, 0.0); let hh = 118.0 * s;
        tg.fs("#3a3d44"); tg.fr(p.0 - 2.4 * s, p.1 - hh, 4.8 * s, hh); tg.fr(p.0 - 5.0 * s, p.1 - 8.0 * s, 10.0 * s, 8.0 * s);
        tg.ss("#3a3d44"); tg.lw(2.6 * s);
        tg.begin(); tg.mt(p.0, p.1 - hh + 4.0 * s); tg.lt(p.0 - 16.0 * s, p.1 - hh - 6.0 * s); tg.mt(p.0, p.1 - hh + 4.0 * s); tg.lt(p.0 + 16.0 * s, p.1 - hh - 6.0 * s); tg.stroke();
        tg.fs("#fff3c4");
        tg.begin(); tg.ell(p.0 - 17.0 * s, p.1 - hh - 4.0 * s, 5.0 * s, 3.4 * s, 0.0, 0.0, TAU); tg.fill();
        tg.begin(); tg.ell(p.0 + 17.0 * s, p.1 - hh - 4.0 * s, 5.0 * s, 3.4 * s, 0.0, 0.0, TAU); tg.fill();
        out.push([p.0 - 17.0 * s, p.1 - hh - 4.0 * s, s]); out.push([p.0 + 17.0 * s, p.1 - hh - 4.0 * s, s]);
    }
}

impl Stanley {
    pub fn new() -> Stanley {
        let cl = ["#c0392b", "#e8e8ec", "#2e4f8f", "#f2c14e", "#222831", "#d9d9de", "#3c8f5a", "#e07a2e"];
        let mut r = Rnd::new(14);
        let mut cars = vec![];
        for i in 0..26 {
            let dir = if i % 2 == 1 { 1.0 } else { -1.0 };
            let lane = [0.2f32, 0.5, 0.8][i % 3];
            let u = r.f() * 1.2 - 0.05;
            let sp = 0.05 + r.f() * 0.03;
            let c = cl[((r.f() * 8.0) as usize).min(7)];
            let bus = r.f() < 0.1;
            cars.push(Car { u, v: dir * lane * -1.0, dir, sp, c, bus });
        }
        Stanley { sea: empty(), back: empty(), front: empty(), fore: empty(), lit: vec![], lamps: vec![], tops: vec![], footings: vec![], cars }
    }
}

fn car(c: &mut Canvas, v: &Car) {
    let u = v.u; let s = s_of(u); let p = pt(u, v.v, 0.0);
    c.save(); c.translate(p.0, p.1); c.rotate(ang() * 0.6); c.scale(v.dir * s * 1.05, s * 1.05);
    let (w, h) = if v.bus { (96.0f32, 42.0f32) } else { (62.0, 24.0) };
    c.fs("rgba(0,0,0,.3)"); c.fr(-w / 2.0, -2.0, w + 6.0, 5.0);
    c.fs(v.c); c.rr(-w / 2.0, -h, w, h - 5.0, 5.0); c.fill();
    if !v.bus {
        c.begin(); c.mt(-w * 0.28, -h); c.qt(-w * 0.18, -h - 14.0, -w * 0.04, -h - 14.0); c.lt(w * 0.18, -h - 14.0); c.qt(w * 0.3, -h - 10.0, w * 0.34, -h); c.fill();
        c.fs("rgba(30,45,60,.78)"); c.fr(-w * 0.2, -h - 11.0, w * 0.5, 11.0);
    } else {
        c.fs("rgba(30,45,60,.82)");
        let mut i = -w / 2.0 + 6.0; while i < w / 2.0 - 14.0 { c.fr(i, -h + 6.0, 13.0, 14.0); i += 18.0; }
    }
    c.fs("#14161a");
    for wx in [-w * 0.28, w * 0.28] { c.begin(); c.arc(wx, -2.0, 5.5, 0.0, TAU); c.fill(); }
    c.fs("#fff3c0"); c.fr(w / 2.0 - 3.0, -h * 0.5, 4.0, 4.0);
    c.fs("#e03a30"); c.fr(-w / 2.0 - 1.0, -h * 0.5, 3.0, 4.0);
    c.restore();
}

impl Scene for Stanley {
    fn build(&mut self, cx: &Ctx) {
        let mut ax = cx.layer(); let mut bx = cx.layer(); let mut fx = cx.layer(); let mut kx = cx.layer();
        let mut r = Rnd::new(12);
        self.lit.clear(); self.lamps.clear(); self.tops.clear(); self.footings.clear();
        // water
        ax.fs(lg(0.0, HOR, 0.0, MAPB, &[(0.0, "#2d7aa0"), (0.18, "#143c60"), (1.0, "#1b5a6e")])); ax.fr(0.0, HOR, W, MAPB - HOR);
        ax.fs(lg(0.0, 0.0, W, 0.0, &[(0.0, "rgba(24,60,90,0)"), (0.5, "rgba(24,60,90,0)"), (1.0, "rgba(10,36,66,.55)")])); ax.fr(0.0, HOR, W, MAPB - HOR);
        for (x, y, rx, ry, col) in [(760.0f32, 700.0f32, 900.0f32, 520.0f32, "rgba(60,190,168,.95)"), (1180.0, 820.0, 700.0, 300.0, "rgba(46,160,130,.85)"), (380.0, 600.0, 420.0, 200.0, "rgba(80,205,185,.8)")] {
            ax.save(); ax.translate(x, y); ax.scale(1.0, ry / rx);
            ax.fs(rg(0.0, 0.0, 10.0, rx, &[(0.0, col), (1.0, "rgba(40,160,150,0)")])); ax.fr(-rx, -rx, rx * 2.0, rx * 2.0); ax.restore();
        }
        ax.fs(lg(0.0, HOR, 0.0, HOR + 40.0, &[(0.0, "rgba(210,228,240,.85)"), (1.0, "rgba(210,228,240,0)")])); ax.fr(0.0, HOR, W, 40.0);
        ax.fs("rgba(168,186,200,.7)"); ax.fr(560.0, HOR - 2.0, 520.0, 5.0);
        let mut x = 700.0f32;
        while x < 1000.0 { let h = 4.0 + r.f() * 10.0; ax.fr(x, HOR - h, 10.0, h + 2.0); x += 14.0 + r.f() * 10.0; }
        let cream = ["#e9dec0", "#e0d2ae", "#efe6cd", "#d8c8a2"];
        let lit = &mut self.lit;
        let mut block = |ax: &mut Canvas, r: &mut Rnd, x: f32, w: f32, top: f32, bot: f32, col: &str, wins: bool| {
            ax.fs(lg(x, 0.0, x + w, 0.0, &[(0.0, col), (1.0, "#c9b98f")])); ax.fr(x, top, w, bot - top);
            ax.fs("rgba(60,45,25,.18)"); ax.fr(x + w - 5.0, top, 5.0, bot - top);
            ax.fs("rgba(60,45,25,.16)");
            let mut yy = top + 16.0; while yy < bot - 4.0 { ax.fr(x, yy, w, 2.0); yy += 16.0; }
            if wins {
                let mut yy = top + 8.0;
                while yy < bot - 14.0 {
                    let mut xx = x + 7.0;
                    while xx < x + w - 8.0 {
                        ax.fs("rgba(60,80,95,.55)"); ax.fr(xx, yy, 7.0, 8.0);
                        lit.push([xx, yy, 7.0, 8.0, r.f()]);
                        xx += 13.0;
                    }
                    yy += 16.0;
                }
            }
        };
        block(&mut ax, &mut r, 40.0, 290.0, 64.0, 456.0, "#e8dcb8", true);
        ax.fs("#d2c196"); ax.fr(34.0, 58.0, 302.0, 10.0);
        block(&mut ax, &mut r, 0.0, 60.0, 200.0, 470.0, "#e0d2ae", true);
        block(&mut ax, &mut r, 330.0, 70.0, 230.0, 458.0, "#eadfc2", true);
        block(&mut ax, &mut r, 398.0, 52.0, 296.0, 452.0, "#d9c9a2", true);
        block(&mut ax, &mut r, 452.0, 64.0, 330.0, 452.0, "#efe6cd", true);
        block(&mut ax, &mut r, 520.0, 46.0, 372.0, 450.0, "#e3d6b4", true);
        block(&mut ax, &mut r, 570.0, 70.0, 392.0, 446.0, "#f0e6cb", true);
        block(&mut ax, &mut r, 646.0, 56.0, 356.0, 450.0, "#dccda6", false);
        for (x, w, t) in [(700.0f32, 60.0f32, 396.0f32), (764.0, 70.0, 408.0), (838.0, 60.0, 416.0), (904.0, 52.0, 424.0), (960.0, 70.0, 430.0)] {
            let col = cream[((r.f() * 4.0) as usize).min(3)];
            block(&mut ax, &mut r, x, w, t, 456.0, col, false);
        }
        ax.fs("#b5603a");
        for (x, w, t) in [(570.0f32, 70.0f32, 392.0f32), (700.0, 60.0, 396.0), (764.0, 70.0, 408.0)] { ax.fr(x - 3.0, t - 8.0, w + 6.0, 9.0); }
        ax.fs("#2f6f8f"); ax.fr(412.0, 318.0, 94.0, 50.0);
        ax.fs("#f4f1e6"); ax.fr(418.0, 324.0, 60.0, 5.0); ax.fr(418.0, 334.0, 44.0, 4.0);
        ax.fs(lg(0.0, 450.0, 0.0, 470.0, &[(0.0, "#e6d8ae"), (1.0, "#a99870")])); ax.fr(330.0, 448.0, 720.0, 14.0);
        // cove
        ax.fs(lg(0.0, 470.0, 0.0, 620.0, &[(0.0, "#e9d9a8"), (1.0, "#cdbb84")]));
        ax.begin(); ax.mt(0.0, 470.0); ax.lt(330.0, 470.0); ax.qt(300.0, 530.0, 160.0, 566.0); ax.qt(70.0, 590.0, 0.0, 604.0); ax.close(); ax.fill();
        ax.ss("rgba(255,255,255,.65)"); ax.lw(5.0);
        ax.begin(); ax.mt(330.0, 476.0); ax.qt(300.0, 536.0, 160.0, 572.0); ax.qt(70.0, 596.0, 0.0, 610.0); ax.stroke();
        ax.save();
        ax.begin(); ax.mt(0.0, 396.0); ax.qt(250.0, 396.0, 360.0, 470.0); ax.lt(330.0, 486.0); ax.qt(230.0, 432.0, 0.0, 438.0); ax.close();
        ax.fs(lg(0.0, 396.0, 0.0, 490.0, &[(0.0, "#f0e3b8"), (1.0, "#d6c590")])); ax.fill(); ax.clip();
        for i in 0..5 { ax.fs(if i % 2 == 1 { "rgba(120,95,40,.45)" } else { "rgba(255,255,255,.4)" }); ax.fr(0.0, 396.0 + i as f32 * 13.0, 400.0, 5.0); }
        ax.restore();
        let pier = [(250.0f32, 560.0f32), (640.0, 520.0)];
        ax.fs("rgba(30,25,15,.28)"); ax.begin(); ax.mt(pier[0].0, pier[0].1 + 6.0); ax.lt(pier[1].0, pier[1].1 + 6.0); ax.lt(pier[1].0, pier[1].1 + 13.0); ax.lt(pier[0].0, pier[0].1 + 13.0); ax.fill();
        ax.fs("#8f6e46"); ax.begin(); ax.mt(pier[0].0, pier[0].1 - 2.0); ax.lt(pier[1].0, pier[1].1 - 4.0); ax.lt(pier[1].0, pier[1].1 + 4.0); ax.lt(pier[0].0, pier[0].1 + 6.0); ax.fill();
        ax.ss("#4a3622"); ax.lw(2.0);
        for i in 0..=26 {
            let t = i as f32 / 26.0;
            let (px, py) = (pier[0].0 + (pier[1].0 - pier[0].0) * t, pier[0].1 + (pier[1].1 - pier[0].1) * t);
            ax.begin(); ax.mt(px, py + 5.0); ax.lt(px, py + 16.0); ax.stroke();
        }
        ax.fs("#e9dcb8"); ax.fr(612.0, 486.0, 34.0, 28.0);
        ax.fs("#b5532f"); ax.begin(); ax.mt(606.0, 488.0); ax.lt(629.0, 470.0); ax.lt(652.0, 488.0); ax.fill();
        // breakwater
        for i in 0..150 {
            let t = i as f32 / 149.0;
            let x = 1010.0 + t * 420.0; let y = 452.0 + t.powf(1.4) * 44.0;
            let rad = (7.0 + t * 7.0) + r.f() * 8.0;
            ax.fs("rgba(20,40,60,.25)"); ax.begin(); ax.ell(x + 3.0, y + rad * 0.6, rad * 1.2, rad * 0.45, 0.0, 0.0, TAU); ax.fill();
            ax.fs(if r.f() < 0.5 { "#6f737b" } else { "#8c9097" });
            let (a, b, c2) = (r.f(), r.f(), r.f());
            ax.begin(); ax.ell(x + (a - 0.5) * 22.0, y + (b - 0.5) * 10.0, rad, rad * 0.62, c2 * 0.6, 0.0, TAU); ax.fill();
            ax.fs("rgba(255,255,255,.25)"); ax.begin(); ax.ell(x - 2.0, y - rad * 0.25, rad * 0.5, rad * 0.2, 0.0, 0.0, TAU); ax.fill();
        }
        ax.fs(lg(0.0, 0.0, 420.0, 0.0, &[(0.0, "rgba(212,226,238,.28)"), (1.0, "rgba(212,226,238,0)")])); ax.fr(0.0, 0.0, 420.0, MAPB);
        // bridge back layer
        let ut = [0.05f32, 0.78];
        for u in ut { let p = pt(u, 1.16, 0.0); tower(&mut bx, &mut self.tops, p.0, p.1, s_of(u)); }
        for u in [0.09f32, 0.22, 0.38, 0.58, 0.74] {
            let s = s_of(u); let p = pt(u, -0.9, -TH); let w = 54.0 * s;
            bx.fs(lg(p.0 - w / 2.0, 0.0, p.0 + w / 2.0, 0.0, &[(0.0, "#d8cfb8"), (1.0, "#9d957f")])); bx.fr(p.0 - w / 2.0, p.1, w, PIER * s);
            bx.fs("rgba(255,255,255,.25)"); bx.fr(p.0 - w / 2.0, p.1, 7.0 * s, PIER * s);
            bx.fs("#b9b09a"); bx.fr(p.0 - w * 0.75, p.1 + PIER * s - 14.0 * s, w * 1.5, 18.0 * s);
            self.footings.push([p.0, p.1 + PIER * s + 2.0 * s, s]);
        }
        bx.begin(); edge(&mut bx, -1.0, 0.0); edge_r(&mut bx, -1.0, -TH); bx.close();
        bx.fs(lg(0.0, 300.0, 0.0, 900.0, &[(0.0, "#cfc3a0"), (1.0, "#a79a76")])); bx.fill();
        bx.ss("rgba(60,45,25,.3)"); bx.lw(1.5); bx.begin(); edge(&mut bx, -1.0, -TH * 0.7); bx.stroke();
        bx.begin(); edge(&mut bx, -1.0, 0.0); edge_r(&mut bx, 1.0, 0.0); bx.close();
        bx.fs(lg(0.0, 420.0, 0.0, 860.0, &[(0.0, "#575b66"), (1.0, "#454952")])); bx.fill();
        for (v0, v1) in [(-1.0f32, -0.9f32), (0.9, 1.0)] {
            for j in 0..90 {
                let ua = u_at(j as f32, 90.0, 1.6); let ub = u_at(j as f32 + 1.0, 90.0, 1.6);
                if (ub as f64) < U0 { continue; }
                let a = pt(ua, v0, 0.0); let b2 = pt(ub, v0, 0.0); let c2 = pt(ub, v1, 0.0); let d = pt(ua, v1, 0.0);
                bx.fs(if j % 2 == 1 { "#f2f0ea" } else { "#c8402f" });
                bx.begin(); bx.mt(a.0, a.1); bx.lt(b2.0, b2.1); bx.lt(c2.0, c2.1); bx.lt(d.0, d.1); bx.fill();
            }
        }
        bx.cap(Cap::Butt);
        for (v, dash) in [(-0.55f32, true), (-0.2, true), (0.0, false), (0.2, true), (0.55, true)] {
            for j in 0..120 {
                if dash && j % 2 == 1 { continue; }
                let ua = u_at(j as f32, 120.0, 1.5);
                let ub = u_at(j as f32 + if dash { 0.5 } else { 1.0 }, 120.0, 1.5);
                if (ub as f64) < U0 { continue; }
                let a = pt(ua, v, 0.0); let b2 = pt(ub, v, 0.0);
                bx.ss(if v == 0.0 { "#e8c84a" } else { "rgba(255,255,255,.8)" });
                bx.lw((2.4 * s_of(ua)).max(1.0));
                bx.begin(); bx.mt(a.0, a.1); bx.lt(b2.0, b2.1); bx.stroke();
            }
        }
        baluster(&mut bx, 1.0); baluster(&mut fx, -1.0);
        lamp_posts(&mut bx, 1.0, &mut self.lamps);
        lamp_posts(&mut fx, -1.0, &mut self.lamps);
        for u in ut { let p = pt(u, -1.16, 0.0); tower(&mut fx, &mut self.tops, p.0, p.1, s_of(u)); }
        // terrace
        promenade(&mut kx, GR, "#d9cfb2", "#c8bd9e", 3);
        kx.fs(lg(0.0, GR - 64.0, 0.0, GR - 54.0, &[(0.0, "#f4ecd2"), (1.0, "#d6caa8")])); kx.fr(0.0, GR - 64.0, W, 10.0);
        kx.fs("rgba(60,45,25,.3)"); kx.fr(0.0, GR - 54.0, W, 4.0);
        let mut x = 0.0f32;
        while x < W {
            kx.fs(lg(x, 0.0, x + 10.0, 0.0, &[(0.0, "#efe5c6"), (1.0, "#b9ad8a")]));
            kx.begin(); kx.mt(x + 3.0, GR - 50.0); kx.qt(x + 9.0, GR - 30.0, x + 3.0, GR - 22.0); kx.lt(x + 12.0, GR - 22.0); kx.qt(x + 6.0, GR - 30.0, x + 12.0, GR - 50.0); kx.fill();
            kx.fr(x + 1.0, GR - 22.0, 13.0, 22.0);
            x += 34.0;
        }
        kx.fs("#e8dec0"); kx.fr(0.0, GR - 8.0, W, 8.0);
        self.sea = ax.into_layer(); self.back = bx.into_layer(); self.front = fx.into_layer(); self.fore = kx.into_layer();
    }

    fn draw(&mut self, c: &mut Canvas, env: &Env) {
        let (t, dt) = (env.t, env.dt);
        c.layer(&self.sea);
        waves(c, t, env, HOR + 18.0, MAPB - 10.0, &WaveOpts { lines: 12, amp: 0.8, hi: 0.55, ..Default::default() });
        c.layer(&self.back);
        c.save(); c.lw(2.4);
        for f in &self.footings {
            for k in 0..2 {
                let ph = (t * 0.45 + k as f32 * 0.5 + f[0] * 0.003).rem_euclid(1.0);
                c.ss(format!("rgba(255,255,255,{})", 0.6 * (1.0 - ph)).as_str());
                c.begin(); c.ell(f[0], f[1], (40.0 + ph * 46.0) * f[2] * 1.3, (10.0 + ph * 14.0) * f[2], 0.0, 0.0, TAU); c.stroke();
            }
        }
        c.restore();
        c.save(); c.dash(&[16.0, 20.0]); c.dash_off(-t * 9.0); c.ss("rgba(255,255,255,.6)"); c.lw(4.0);
        c.begin(); c.mt(1020.0, 474.0); c.qt(1200.0, 486.0, 1420.0, 512.0); c.stroke(); c.restore();
        for v in self.cars.iter_mut() {
            v.u += v.dir * v.sp * dt * (0.12 + s_of(v.u) * 0.55) * 0.5;
            if v.u > 1.18 { v.u = -0.04; }
            if v.u < -0.05 { v.u = 1.16; }
        }
        let mut idx: Vec<usize> = (0..self.cars.len()).collect();
        idx.sort_by(|a, b| self.cars[*a].u.partial_cmp(&self.cars[*b].u).unwrap());
        for i in idx { car(c, &self.cars[i]); }
        c.layer(&self.front);
        c.layer(&self.fore);
    }

    fn lights(&mut self, c: &mut Canvas, env: &Env) {
        let (n, t, p) = (env.n, env.t, env.p);
        c.save(); c.begin(); c.rect(0.0, 0.0, W, MAPB); c.clip(); c.alpha((n * (1.0 - p * 0.3)).min(1.0));
        c.fs("#ffd878");
        for w in &self.lit { if w[4] < 0.3 { c.fr(w[0], w[1], w[2], w[3]); } }
        c.save(); c.alpha(c.get_alpha() * 0.5);
        for w in &self.tops { c.fr(w[0], w[1], w[2], w[3]); }
        c.restore();
        c.comp(Comp::Lighter);
        for l in &self.lamps { glow(c, l[0], l[1], 26.0 * l[2] + 12.0, "255,226,150", 0.7); }
        let mut u = 0.0f64;
        while u < 1.1 {
            let uf = u as f32;
            let q = pt(uf, -1.0, 0.0); let s = s_of(uf);
            c.fs("rgba(255,215,140,.16)");
            c.fr(q.0 - 8.0 * s + (t * 1.3 + uf * 9.0).sin() * 3.0, q.1 + TH * s + PIER * s * 0.9 + ((uf * 37.0).rem_euclid(1.0)) * 50.0 * s, 14.0 * s, 2.5);
            u += 0.06;
        }
        for v in &self.cars {
            let q = pt(v.u, v.v, 0.0); let s = s_of(v.u);
            glow(c, q.0 + v.dir * 30.0 * s, q.1 - 12.0 * s, 32.0 * s + 8.0, if v.dir > 0.0 { "255,246,206" } else { "255,90,70" }, if v.dir > 0.0 { 0.8 } else { 0.5 });
        }
        for u in [0.05f32, 0.78] {
            for sg in [-1.0f32, 1.0] {
                let q = pt(u, sg * 1.16, 0.0); let s = s_of(u);
                c.fs(lg(0.0, q.1, 0.0, q.1 - 520.0 * s, &[(0.0, "rgba(255,200,110,.45)"), (1.0, "rgba(255,200,110,0)")]));
                c.begin(); c.mt(q.0 - 90.0 * s, q.1); c.lt(q.0 + 90.0 * s, q.1); c.lt(q.0 + 120.0 * s, q.1 - 520.0 * s); c.lt(q.0 - 120.0 * s, q.1 - 520.0 * s); c.fill();
            }
        }
        c.restore();
        c.alpha(n.min(1.0)); c.comp(Comp::Lighter);
        for x in [240.0f32, 820.0, 1400.0, 1880.0] { glow(c, x, GR - 30.0, 150.0, "255,225,150", 0.35); }
    }
}
