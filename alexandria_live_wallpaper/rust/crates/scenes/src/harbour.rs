//! The Corniche harbour view (the original built-in scene of index.html): shore buildings, sea, Qaitbay citadel,
//! sea wall, road with the tram, palms. Everything is drawn natively.
use crate::canvas::*;
use crate::kit::*;

const HOR: f32 = 552.0;
const WALL: f32 = 780.0;
const ROAD0: f32 = 846.0;
const ROAD1: f32 = 906.0;
const LAMPS: [f32; 3] = [588.0, 1176.0, 1740.0];
const TRL: [f32; 2] = [780.0, 700.0];
const STOPX: f32 = 900.0;

pub fn merlons(x: &mut Canvas, px: f32, py: f32, w: f32, mw: f32, mh: f32, gap: f32, col: &str) {
    x.fs(col);
    let mut i = 0.0;
    while i + mw <= w {
        x.fr(px + i, py - mh, mw, mh + 1.0);
        i += mw + gap;
    }
}

struct Boat { x: f32, y: f32, d: f32, sp: f32, s: f32 }

#[derive(Clone, Copy, Default, Debug)]
pub struct TramNow {
    pub x: f32, pub dir: f32, pub kind: usize, pub l: f32, pub phase: u8, pub door: f32, pub spd: f32, pub eta: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct TramSched { pub now: Option<TramNow>, pub next_in: f32, pub next_kind: usize }

const TS_APP: f32 = 16.0;
const TS_OPEN: f32 = 1.4;
const TS_DWELL: f32 = 7.0;
const TS_CLOSE: f32 = 1.4;
const TS_DEP: f32 = 16.0;
pub const TS_P: f32 = 75.0;
fn ease3o(f: f32) -> f32 { 1.0 - (1.0 - f).powi(3) }
fn ease3i(f: f32) -> f32 { f * f * f }
fn smooth01(f: f32) -> f32 { f * f * (3.0 - 2.0 * f) }
fn tr_kind_dir(cyc: i64) -> (usize, f32) { (if cyc.rem_euclid(3) == 2 { 1 } else { 0 }, if cyc.rem_euclid(2) != 0 { -1.0 } else { 1.0 }) }
pub fn tr_door_off(k: usize, dir: f32) -> f32 {
    let l = TRL[k];
    let c = if k == 0 { 390.0 } else { 473.2 };
    if dir > 0.0 { c } else { l - c }
}
fn tr_pos(kind: usize, dir: f32, u: f32) -> f32 {
    let l = TRL[kind];
    let xs = STOPX - tr_door_off(kind, dir);
    let x0 = if dir > 0.0 { -l - 70.0 } else { W + 70.0 };
    let x1 = if dir > 0.0 { W + 70.0 } else { -l - 70.0 };
    let t1 = TS_APP;
    let t4 = TS_APP + TS_OPEN + TS_DWELL + TS_CLOSE;
    if u < t1 { return x0 + (xs - x0) * ease3o(u / t1); }
    if u < t4 { return xs; }
    xs + (x1 - xs) * ease3i(((u - t4) / TS_DEP).min(1.0))
}
pub fn tram_state(t: f64) -> TramSched {
    let cyc = (t / TS_P as f64).floor() as i64;
    let u = (t - cyc as f64 * TS_P as f64) as f32;
    let (kind, dir) = tr_kind_dir(cyc);
    let l = TRL[kind];
    let t1 = TS_APP;
    let t2 = t1 + TS_OPEN;
    let t3 = t2 + TS_DWELL;
    let t4 = t3 + TS_CLOSE;
    let t5 = t4 + TS_DEP;
    if u >= t5 {
        let n = tr_kind_dir(cyc + 1);
        return TramSched { now: None, next_in: TS_P - u, next_kind: n.0 };
    }
    let x = tr_pos(kind, dir, u);
    let spd = (tr_pos(kind, dir, u + 0.05) - tr_pos(kind, dir, (u - 0.05).max(0.0))) / 0.1;
    let (phase, mut door) = (0u8, 0.0);
    let mut phase = phase;
    if u < t1 { phase = if t1 - u < 3.5 { 1 } else { 0 }; }
    else if u < t2 { phase = 2; door = smooth01((u - t1) / TS_OPEN); }
    else if u < t3 { phase = 2; door = 1.0; }
    else if u < t4 { phase = 3; door = 1.0 - smooth01((u - t3) / TS_CLOSE); }
    else { phase = 4; }
    TramSched {
        now: Some(TramNow { x, dir, kind, l, phase, door, spd, eta: if u < t1 { t1 - u } else { 0.0 } }),
        next_in: 0.0,
        next_kind: kind,
    }
}

fn tr_layout(k: usize, x: f32) -> Vec<(f32, f32, bool)> {
    if k == 0 {
        let mut a = vec![];
        let g = 15.0;
        let mut xx = x;
        for i in 0..3 { a.push((xx, 250.0, i == 2)); xx += 250.0 + g; }
        a
    } else {
        vec![(x, 300.0, false), (x + 322.0, 378.0, true)]
    }
}
/// windows and door x of a car
fn tr_wins(k: usize, cr: (f32, f32, bool), y: f32) -> (Vec<[f32; 4]>, Vec<f32>) {
    let (cx, cw, front) = cr;
    let mut r = vec![];
    let mut doors = vec![];
    if k == 0 {
        let end = if front { cx + cw - 76.0 } else { cx + cw - 14.0 };
        let dx = cx + cw * 0.42;
        doors.push(dx);
        let mut x = cx + 14.0;
        while x + 36.0 <= end {
            if !(x + 36.0 > dx - 4.0 && x < dx + 44.0) { r.push([x, y + 12.0, 36.0, 28.0]); }
            x += 44.0;
        }
    } else {
        let end = if front { cx + cw - 70.0 } else { cx + cw - 12.0 };
        let dx = cx + cw * (if front { 0.40 } else { 0.5 }) - 22.0;
        doors.push(dx);
        let mut x = cx + 12.0;
        while x + 64.0 <= end {
            if !(x + 64.0 > dx - 4.0 && x < dx + 48.0) { r.push([x, y + 16.0, 64.0, 28.0]); }
            x += 72.0;
        }
    }
    (r, doors)
}
fn draw_door(c: &mut Canvas, k: usize, dx: f32, o: f32, y: f32, lit: bool) {
    let dw = if k == 0 { 40.0 } else { 44.0 };
    let hw = dw / 2.0;
    if lit {
        c.fs("#ffd980");
        c.alpha(0.35 + 0.65 * o);
        c.rr(dx, y + 9.0, dw, 75.0, 2.0);
        c.fill();
        c.alpha(1.0);
        return;
    }
    if k == 0 {
        c.fs("#f0e4b4");
        c.rr(dx - 3.0, y + 6.0, dw + 6.0, 78.0, 3.0);
        c.fill();
    }
    c.fs(if k == 0 { "#262d36" } else { "#1a2028" });
    c.rr(dx, y + if k == 0 { 9.0 } else { 11.0 }, dw, if k == 0 { 75.0 } else { 73.0 }, 2.0);
    c.fill();
    let lw = hw * (1.0 - o);
    let (ty, th) = (y + if k == 0 { 9.0 } else { 11.0 }, if k == 0 { 75.0 } else { 73.0 });
    if lw > 0.5 {
        c.fs(if k == 0 { "#c9d0d8" } else { "#d9a21a" });
        c.fr(dx, ty, lw, th);
        c.fr(dx + dw - lw, ty, lw, th);
        c.fs("#34424f");
        c.fr(dx + 2.0, y + 16.0, (lw - 4.0).max(0.0), 22.0);
        c.fr(dx + dw - lw + 2.0, y + 16.0, (lw - 4.0).max(0.0), 22.0);
    }
    if o < 0.05 {
        c.fs("rgba(30,40,50,.5)");
        c.fr(dx + hw - 1.0, y + if k == 0 { 12.0 } else { 14.0 }, 2.0, 68.0);
    }
}

pub fn draw_tram(c: &mut Canvas, x0: f32, dir: f32, k: usize, door: f32, lit: bool) {
    let (xx, y) = (x0, 796.0);
    let l = TRL[k];
    let cars = tr_layout(k, xx);
    let o = door;
    c.save();
    if dir < 0.0 {
        c.translate(xx + l / 2.0, 0.0);
        c.scale(-1.0, 1.0);
        c.translate(-(xx + l / 2.0), 0.0);
    }
    if !lit {
        c.fs("rgba(0,0,0,.28)");
        c.begin(); c.ell(xx + l / 2.0, ROAD1 - 14.0, l / 2.0, 8.0, 0.0, 0.0, TAU); c.fill();
        let fc = cars[cars.len() - 1];
        let px = fc.0 + fc.1 * (if k == 1 { 0.45 } else { 0.3 });
        c.ss("rgba(30,30,36,.85)");
        c.lw(2.0);
        c.begin(); c.mt(px, y - 4.0); c.lt(px - 24.0, y - 28.0); c.lt(px + 14.0, y - 28.0); c.lt(px, y - 4.0); c.stroke();
        c.ss("#222");
        c.lw(4.0);
        c.begin(); c.mt(px - 32.0, y - 29.0); c.lt(px + 22.0, y - 29.0); c.stroke();
        for (i, cr) in cars.iter().enumerate() {
            let cr = *cr;
            let (cx, bw) = (cr.0, cr.1);
            let (wr, doors) = tr_wins(k, cr, y);
            c.fs("#262a32");
            for bx in [cx + 22.0, cx + bw - 92.0] {
                c.rr(bx, y + 76.0, 70.0, 12.0, 5.0);
                c.fill();
                c.fs("#14161a");
                for wx in [bx + 12.0, bx + 58.0] {
                    c.begin(); c.circle(wx, y + 88.0, 9.0); c.fill();
                }
                c.fs("#262a32");
            }
            if k == 0 {
                c.fs(lg(0.0, y + 44.0, 0.0, y + 84.0, &[(0.0, "#3a6fc4"), (1.0, "#234d99")]));
                c.rr(cx, y + 44.0, bw, 40.0, 6.0); c.fill();
                c.fs(lg(0.0, y, 0.0, y + 52.0, &[(0.0, "#f8efc8"), (1.0, "#e8dba5")]));
                c.rr(cx, y, bw, 52.0, 12.0); c.fill();
                c.fs("#2b5cb0");
                c.rr(cx, y - 5.0, bw, 13.0, 7.0); c.fill();
                c.fs("#1c2430");
                c.fr(cx + 10.0, y + 84.0, bw - 20.0, 5.0);
                for q in &wr {
                    c.fs("#e6d8a2");
                    c.rr(q[0] - 2.0, q[1] - 2.0, q[2] + 4.0, q[3] + 4.0, 3.0); c.fill();
                    c.fs("#34424f");
                    c.rr(q[0], q[1], q[2], q[3], 2.0); c.fill();
                    c.fs("#e0cf93");
                    c.fr(q[0], q[1], q[2], 10.0);
                    c.fs("rgba(120,100,50,.5)");
                    let mut s = 3.0;
                    while s < 10.0 { c.fr(q[0], q[1] + s, q[2], 1.0); s += 3.0; }
                    c.fs("rgba(255,255,255,.18)");
                    c.begin(); c.mt(q[0] + 6.0, q[1] + q[3]); c.lt(q[0] + 16.0, q[1] + 10.0); c.lt(q[0] + 22.0, q[1] + 10.0); c.lt(q[0] + 12.0, q[1] + q[3]); c.fill();
                }
                for dx in &doors { draw_door(c, 0, *dx, o, y, false); }
                c.fs("#e8eef7");
                c.begin(); c.circle(cx + bw * 0.78, y + 64.0, 6.0); c.fill();
                c.ss("#2b5cb0"); c.lw(2.0); c.stroke();
                if cr.2 {
                    c.fs(lg(0.0, y + 8.0, 0.0, y + 44.0, &[(0.0, "#7fa4bf"), (1.0, "#34424f")]));
                    c.rr(cx + bw - 68.0, y + 8.0, 58.0, 38.0, 7.0); c.fill();
                    c.fs("rgba(255,255,255,.3)");
                    c.begin(); c.mt(cx + bw - 60.0, y + 44.0); c.lt(cx + bw - 44.0, y + 10.0); c.lt(cx + bw - 36.0, y + 10.0); c.lt(cx + bw - 52.0, y + 44.0); c.fill();
                    c.fs("#fff6c8");
                    c.begin(); c.circle(cx + bw - 9.0, y + 66.0, 5.0); c.fill();
                    c.fs("#f3f3ee");
                    c.rr(cx + bw - 62.0, y + 60.0, 24.0, 10.0, 2.0); c.fill();
                }
            } else {
                c.fs(lg(0.0, y, 0.0, y + 84.0, &[(0.0, "#f8c43a"), (1.0, "#e19f12")]));
                c.rr(cx, y, bw, 84.0, 12.0); c.fill();
                c.fs("#d9960f");
                c.rr(cx + 4.0, y - 4.0, bw - 8.0, 9.0, 4.0); c.fill();
                c.fs("#c98a10");
                c.fr(cx + 10.0, y + 84.0, bw - 20.0, 5.0);
                c.fs("#32363a");
                c.rr(cx + 8.0, y + 11.0, bw - (if cr.2 { 62.0 } else { 16.0 }), 38.0, 8.0); c.fill();
                for q in &wr {
                    c.fs(lg(0.0, q[1], 0.0, q[1] + q[3], &[(0.0, "#33485a"), (1.0, "#1b2630")]));
                    c.rr(q[0], q[1], q[2], q[3], 3.0); c.fill();
                    c.fs("rgba(255,255,255,.16)");
                    c.begin(); c.mt(q[0] + 8.0, q[1] + q[3]); c.lt(q[0] + 22.0, q[1]); c.lt(q[0] + 32.0, q[1]); c.lt(q[0] + 18.0, q[1] + q[3]); c.fill();
                }
                for dx in &doors { draw_door(c, 1, *dx, o, y, false); }
                if cr.2 {
                    c.fs("#26292d");
                    c.begin(); c.mt(cx + bw - 62.0, y + 10.0); c.qt(cx + bw - 16.0, y + 6.0, cx + bw - 9.0, y + 34.0); c.lt(cx + bw - 10.0, y + 64.0); c.lt(cx + bw - 56.0, y + 64.0); c.close(); c.fill();
                    c.fs(lg(0.0, y + 14.0, 0.0, y + 58.0, &[(0.0, "#4a6075"), (1.0, "#222c35")]));
                    c.begin(); c.mt(cx + bw - 54.0, y + 16.0); c.qt(cx + bw - 20.0, y + 13.0, cx + bw - 15.0, y + 34.0); c.lt(cx + bw - 16.0, y + 56.0); c.lt(cx + bw - 50.0, y + 56.0); c.close(); c.fill();
                    c.fs("#fff6c8");
                    c.begin(); c.circle(cx + bw - 12.0, y + 70.0, 4.0); c.fill();
                } else {
                    c.fs("#3a3d41");
                    c.font(13.0);
                    c.align(Align::Center);
                    let (lx, ly) = (cx + bw * 0.78, y + 66.0);
                    if dir < 0.0 {
                        c.save(); c.translate(lx, ly); c.scale(-1.0, 1.0); c.fill_text("Alexandria", 0.0, 0.0); c.restore();
                    } else {
                        c.fill_text("Alexandria", lx, ly);
                    }
                    c.align(Align::Left);
                }
            }
            if i > 0 {
                let (gx, gw) = (cars[i - 1].0 + cars[i - 1].1, cr.0 - (cars[i - 1].0 + cars[i - 1].1));
                c.fs("#2b2e33");
                c.rr(gx - 1.0, y + 6.0, gw + 2.0, 76.0, 3.0); c.fill();
                if k == 1 {
                    c.fs("#454a51");
                    let mut s = 3.0;
                    while s < gw - 2.0 { c.fr(gx + s, y + 8.0, 2.0, 72.0); s += 5.0; }
                }
            }
        }
    } else {
        for cr in &cars {
            let (wr, doors) = tr_wins(k, *cr, y);
            c.fs("#ffe69a");
            for q in &wr { c.rr(q[0], q[1], q[2], q[3], 3.0); c.fill(); }
            for dx in &doors { draw_door(c, k, *dx, o, y, true); }
        }
        c.fs("#fff8d8");
        c.begin(); c.ell(xx + l - 6.0, y + 66.0, 6.0, 8.0, 0.0, 0.0, TAU); c.fill();
        c.comp(Comp::Lighter);
        c.fs(lg(xx + l, 0.0, xx + l + 300.0, 0.0, &[(0.0, "rgba(255,240,170,.35)"), (1.0, "rgba(255,240,170,0)")]));
        c.begin(); c.mt(xx + l, y + 60.0); c.lt(xx + l + 300.0, y + 30.0); c.lt(xx + l + 300.0, y + 100.0); c.fill();
        c.comp(Comp::Over);
    }
    c.restore();
}

fn draw_stop(c: &mut Canvas) {
    let (px, top, base) = (STOPX + 170.0, 902.0, 992.0);
    c.fs("rgba(0,0,0,.18)");
    c.begin(); c.ell(px + 10.0, base + 4.0, 26.0, 6.0, 0.0, 0.0, TAU); c.fill();
    c.fs("#3c4452");
    c.fr(px - 3.0, top + 36.0, 6.0, base - top - 36.0);
    c.fs("#2f80ed");
    c.rr(px - 30.0, top, 60.0, 44.0, 7.0); c.fill();
    c.ss("#f2c14e"); c.lw(3.0);
    c.rr(px - 30.0, top, 60.0, 44.0, 7.0); c.stroke();
    c.fs("#ffffff");
    c.font(26.0);
    c.align(Align::Center);
    c.fill_text("T", px, top + 23.0);
    c.align(Align::Left);
    c.fs("#f2c14e");
    c.fr(px - 20.0, top + 36.0, 40.0, 3.0);
}

pub fn draw_gull(c: &mut Canvas, x: f32, y: f32, f: f32) {
    c.ss("#fff"); c.lw(3.5); c.cap(Cap::Round);
    c.begin();
    c.mt(x - 16.0, y + f * -2.0);
    c.qt(x - 8.0, y - 9.0 * f - 4.0, x, y);
    c.qt(x + 8.0, y - 9.0 * f - 4.0, x + 16.0, y + f * -2.0);
    c.stroke();
}
pub use draw_gull as gull;

pub struct Harbour {
    sh: Layer, sea: Layer, cit: Layer, gnd: Layer, wave_c: TimedLayer, palm_c: TimedLayer,
    shore_win: Vec<[f32; 5]>,
    boats: Vec<Boat>,
    pub tram: TramSched,
    pub unix: f64,
    pub freeze: bool,
}

impl Harbour {
    pub fn new() -> Harbour {
        let e = || Layer { pm: None, ox: 0, oy: 0 };
        Harbour {
            sh: e(), sea: e(), cit: e(), gnd: e(), wave_c: TimedLayer::new(), palm_c: TimedLayer::new().with_phase(0.5), shore_win: vec![],
            boats: vec![
                Boat { x: 260.0, y: 612.0, d: 1.0, sp: 5.0, s: 0.8 },
                Boat { x: 1200.0, y: 690.0, d: -1.0, sp: 7.0, s: 1.05 },
                Boat { x: 760.0, y: 748.0, d: 1.0, sp: 10.0, s: 1.3 },
            ],
            tram: TramSched { now: None, next_in: 0.0, next_kind: 0 },
            unix: 0.0,
            freeze: false,
        }
    }

    fn draw_shore(&mut self, x: &mut Canvas) {
        let mut r = Rnd::new(21);
        self.shore_win.clear();
        let pal = [("#f2e6c2", "#d8c796"), ("#e8d8aa", "#cdbb8a"), ("#f6ecce", "#dccd9c"), ("#e0cba0", "#c2ad7c"), ("#ece0c2", "#cfc09a")];
        let mut cx = -10.0f32;
        while cx < 1380.0 {
            let w = 44.0 + (r.f() * 58.0).floor();
            if cx > 700.0 && cx < 960.0 { cx += w; continue; }
            let hh = if cx < 380.0 { 30.0 + r.f() * 34.0 } else { 46.0 + r.f() * 92.0 };
            let p = pal[(r.f() * pal.len() as f32) as usize];
            let top = HOR - hh;
            x.fs(lg(cx, 0.0, cx + w, 0.0, &[(0.0, p.0), (1.0, p.1)]));
            x.fr(cx, top, w, hh + 4.0);
            x.fs("rgba(120,100,60,.35)"); x.fr(cx, top, w, 4.0);
            x.fs("rgba(255,255,255,.35)"); x.fr(cx, top + 4.0, w, 2.0);
            x.fs("rgba(90,70,40,.18)"); x.fr(cx + w - 5.0, top, 5.0, hh + 4.0);
            if r.f() < 0.3 { x.fs("#cdb98a"); x.fr(cx + w * 0.2, top - 12.0, w * 0.6, 12.0); }
            let mut wy = top + 22.0;
            while wy < HOR - 14.0 {
                let mut wx = cx + 10.0;
                while wx + 10.0 < cx + w - 6.0 {
                    x.fs(if r.f() < 0.2 { "#5f8a78" } else { "#8f7c50" });
                    x.fr(wx, wy, 10.0, 15.0);
                    x.fs("rgba(255,255,255,.25)");
                    x.fr(wx, wy + 15.0, 10.0, 2.0);
                    self.shore_win.push([wx, wy, 10.0, 15.0, r.f()]);
                    if r.f() < 0.12 {
                        x.fs("rgba(120,90,50,.5)");
                        x.fr(wx - 3.0, wy + 17.0, 16.0, 3.0);
                    }
                    wx += 20.0;
                }
                wy += 26.0;
            }
            cx += w + if r.f() < 0.35 { 4.0 } else { 0.0 };
        }
        // mosque dome + minaret
        x.fs(lg(0.0, HOR - 80.0, 0.0, HOR, &[(0.0, "#d9e8e2"), (1.0, "#b6cdc4")])); x.fr(1010.0, HOR - 52.0, 88.0, 52.0);
        x.fs(lg(1010.0, 0.0, 1098.0, 0.0, &[(0.0, "#7fc2b4"), (1.0, "#4f9488")]));
        x.begin(); x.arc(1054.0, HOR - 52.0, 40.0, PI, 0.0); x.fill();
        x.fs("#e9d8a0"); x.fr(1052.0, HOR - 102.0, 3.0, 14.0);
        x.begin(); x.circle(1053.5, HOR - 106.0, 6.0); x.fill();
        x.fs(lg(1160.0, 0.0, 1196.0, 0.0, &[(0.0, "#f2e6c2"), (1.0, "#c8b684")]));
        x.begin(); x.mt(1166.0, HOR); x.lt(1172.0, HOR - 132.0); x.lt(1186.0, HOR - 132.0); x.lt(1192.0, HOR); x.fill();
        x.fs("#b8a56e"); x.fr(1164.0, HOR - 96.0, 30.0, 6.0); x.fr(1167.0, HOR - 132.0, 24.0, 6.0);
        x.fs("#4f9488");
        x.begin(); x.mt(1170.0, HOR - 132.0); x.lt(1179.0, HOR - 168.0); x.lt(1188.0, HOR - 132.0); x.fill();
        // Bibliotheca Alexandrina: glass cylinder + tilted disc roof
        x.fs(lg(0.0, HOR - 96.0, 0.0, HOR, &[(0.0, "#a9cfe0"), (1.0, "#6a9bb4")])); x.fr(742.0, HOR - 84.0, 212.0, 84.0);
        x.ss("rgba(255,255,255,.4)"); x.lw(2.0);
        let mut i = 750.0;
        while i < 954.0 { x.begin(); x.mt(i, HOR - 84.0); x.lt(i, HOR); x.stroke(); i += 12.0; }
        x.fs("rgba(40,70,90,.25)"); x.fr(742.0, HOR - 24.0, 212.0, 24.0);
        x.save(); x.translate(848.0, HOR - 86.0); x.rotate(-0.2);
        x.fs(lg(0.0, -26.0, 0.0, 26.0, &[(0.0, "#e3e7ea"), (1.0, "#a2abb3")]));
        x.begin(); x.ell(0.0, 0.0, 118.0, 26.0, 0.0, 0.0, TAU); x.fill();
        x.ss("rgba(60,70,80,.5)"); x.lw(3.0);
        x.begin(); x.ell(0.0, 0.0, 118.0, 26.0, 0.0, 0.0, TAU); x.stroke();
        x.fs("rgba(255,255,255,.45)");
        x.begin(); x.ell(-18.0, -7.0, 66.0, 8.0, 0.0, 0.0, TAU); x.fill();
        x.restore();
        // hazy depth
        x.fs(lg(0.0, HOR - 190.0, 0.0, HOR, &[(0.0, "rgba(222,236,246,0)"), (1.0, "rgba(222,236,246,.42)")]));
        x.fr(0.0, HOR - 190.0, 1380.0, 190.0);
        x.fs("#cdbf98"); x.fr(0.0, HOR, 1330.0, 3.0);
    }

    fn draw_sea_base(x: &mut Canvas) {
        x.fs(lg(0.0, HOR, 0.0, WALL + 30.0, &[(0.0, "#8fd2ee"), (0.18, "#58b0e0"), (0.5, "#2f88c8"), (1.0, "#1d5c98")]));
        x.fr(0.0, HOR, W, WALL + 30.0 - HOR);
        x.fs(lg(0.0, HOR, 0.0, HOR + 26.0, &[(0.0, "rgba(255,255,255,.55)"), (1.0, "rgba(255,255,255,0)")]));
        x.fr(0.0, HOR, W, 26.0);
    }

    fn draw_citadel(x: &mut Canvas) {
        let mut r = Rnd::new(33);
        // sandy spit
        x.begin();
        x.mt(1300.0, HOR + 8.0); x.bt(1400.0, HOR - 30.0, 1700.0, HOR - 34.0, 1920.0, HOR - 20.0); x.lt(1920.0, HOR + 130.0);
        x.bt(1700.0, HOR + 140.0, 1500.0, HOR + 120.0, 1420.0, HOR + 78.0); x.bt(1360.0, HOR + 48.0, 1320.0, HOR + 30.0, 1300.0, HOR + 8.0); x.close();
        x.fs(lg(0.0, HOR - 20.0, 0.0, HOR + 130.0, &[(0.0, "#e2d1a0"), (1.0, "#a58f62")]));
        x.fill();
        for _ in 0..110 {
            let px = 1340.0 + r.f() * 580.0;
            let py = HOR + 10.0 + r.f() * 110.0;
            x.fs(if r.f() < 0.5 { "rgba(110,90,55,.35)" } else { "rgba(255,240,200,.35)" });
            x.begin();
            let (a, b, c) = (r.f(), r.f(), r.f());
            x.ell(px, py, 5.0 + a * 11.0, 3.0 + b * 5.0, c * 3.0, 0.0, TAU);
            x.fill();
        }
        // outer wall
        let (wl, ww, wt, wh) = (1440.0, 480.0, HOR - 108.0, 124.0);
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
        // gate arch
        x.fs("#3d2e20");
        x.begin(); x.mt(1590.0, HOR + 16.0); x.lt(1590.0, HOR - 34.0); x.arc(1612.0, HOR - 34.0, 22.0, PI, 0.0); x.lt(1634.0, HOR + 16.0); x.fill();
        x.ss("#bda878"); x.lw(5.0);
        x.begin(); x.arc(1612.0, HOR - 34.0, 26.0, PI, 0.0); x.stroke();
        // arrow slits
        x.fs("#4a3a2a");
        for sx in [1480.0, 1530.0, 1700.0, 1760.0, 1830.0, 1880.0] { x.fr(sx, wt + 40.0, 5.0, 26.0); }
        // keep
        let (kx, kw, kt, kb) = (1572.0, 180.0, HOR - 300.0, HOR - 90.0);
        x.fs(lg(kx, 0.0, kx + kw, 0.0, &[(0.0, "#f0e0b2"), (0.62, "#e2cf9e"), (0.63, "#c9b484"), (1.0, "#b09a6c")]));
        x.fr(kx, kt, kw, kb - kt);
        x.fs("rgba(90,70,40,.16)");
        let mut yy = kt + 14.0;
        while yy < kb { x.fr(kx, yy, kw, 1.5); yy += 18.0; }
        merlons(x, kx, kt, kw, 16.0, 16.0, 10.0, "#e8d8aa");
        // corner towers
        for tx in [1544.0, 1730.0] {
            x.fs(lg(tx, 0.0, tx + 46.0, 0.0, &[(0.0, "#ecdcae"), (0.7, "#d5c190"), (1.0, "#b09a6c")]));
            x.fr(tx, kt - 26.0, 46.0, kb - kt + 26.0);
            merlons(x, tx, kt - 26.0, 46.0, 10.0, 14.0, 6.0, "#e8d8aa");
            x.fs("#4a3a2a"); x.fr(tx + 20.0, kt + 8.0, 6.0, 24.0);
        }
        // keep windows (arched)
        for (wx, wy) in [(1600.0, kt + 44.0), (1648.0, kt + 44.0), (1696.0, kt + 44.0), (1622.0, kt + 104.0), (1672.0, kt + 104.0)] {
            x.fs("#46361f");
            x.begin(); x.mt(wx, wy + 30.0); x.lt(wx, wy + 10.0); x.arc(wx + 9.0, wy + 10.0, 9.0, PI, 0.0); x.lt(wx + 18.0, wy + 30.0); x.fill();
            x.ss("#bda878"); x.lw(3.0);
            x.begin(); x.arc(wx + 9.0, wy + 10.0, 12.0, PI, 0.0); x.stroke();
        }
        // lighthouse tower + lantern + dome
        let (tx0, tw, tt) = (1628.0, 60.0, kt - 110.0);
        x.fs(lg(tx0, 0.0, tx0 + tw, 0.0, &[(0.0, "#efe0b4"), (0.65, "#dcc99a"), (1.0, "#b09a6c")]));
        x.fr(tx0, tt, tw, kt - tt + 4.0);
        x.fs("#c9b484"); x.fr(tx0 - 6.0, tt + 30.0, tw + 12.0, 8.0); x.fr(tx0 - 6.0, tt - 6.0, tw + 12.0, 8.0);
        x.fs("#46361f");
        x.begin(); x.mt(tx0 + 20.0, tt + 26.0); x.lt(tx0 + 20.0, tt + 8.0); x.arc(tx0 + 30.0, tt + 8.0, 10.0, PI, 0.0); x.lt(tx0 + 40.0, tt + 26.0); x.fill();
        x.fs(lg(tx0, 0.0, tx0 + tw, 0.0, &[(0.0, "#8fc9bc"), (1.0, "#4f9488")]));
        x.begin(); x.arc(tx0 + 30.0, tt - 6.0, 34.0, PI, 0.0); x.fill();
        x.fs("#d9c88a"); x.fr(tx0 + 29.0, tt - 72.0, 3.0, 14.0);
    }

    fn draw_ground(x: &mut Canvas) {
        let mut r = Rnd::new(55);
        // tetrapods (seaward of the wall)
        let mut px = -20.0f32;
        while px < W + 40.0 {
            let py = 730.0 + r.f() * 34.0;
            let s = 20.0 + r.f() * 12.0;
            x.save(); x.translate(px, py); x.rotate(r.f() * 3.0);
            x.cap(Cap::Round);
            for a in [0.0f32, 2.1, 4.2] {
                x.ss(if r.f() < 0.5 { "#8a929c" } else { "#9aa2ac" });
                x.lw(s * 0.85);
                x.begin(); x.mt(0.0, 0.0); x.lt(a.cos() * s * 1.05, a.sin() * s * 1.05); x.stroke();
            }
            x.ss("rgba(255,255,255,.35)"); x.lw(2.0);
            x.begin(); x.mt(-s * 0.4, -s * 0.4); x.lt(s * 0.8, -s * 0.7); x.stroke();
            x.restore();
            px += 70.0 + r.f() * 50.0;
        }
        // sea wall
        x.fs(lg(0.0, WALL, 0.0, ROAD0, &[(0.0, "#d9ccaa"), (1.0, "#a99a78")]));
        x.fr(0.0, WALL + 14.0, W, ROAD0 - WALL - 14.0);
        let mut row = 0;
        let mut yy = WALL + 14.0;
        while yy < ROAD0 {
            x.fs("rgba(60,45,25,.16)");
            x.fr(0.0, yy, W, 1.5);
            let mut bx = (row % 2) as f32 * 54.0;
            while bx < W { x.fr(bx, yy, 1.5, 22.0); bx += 108.0; }
            x.fs("rgba(255,255,255,.07)");
            x.fr(0.0, yy + 1.5, W, 3.0);
            row += 1;
            yy += 22.0;
        }
        x.fs(lg(0.0, WALL, 0.0, WALL + 16.0, &[(0.0, "#f7edcf"), (1.0, "#e1d4b0")])); x.fr(0.0, WALL, W, 16.0);
        x.fs("rgba(60,45,25,.35)"); x.fr(0.0, WALL + 16.0, W, 3.0);
        // road
        x.fs(lg(0.0, ROAD0, 0.0, ROAD1, &[(0.0, "#5b606e"), (1.0, "#454a58")])); x.fr(0.0, ROAD0, W, ROAD1 - ROAD0);
        for _ in 0..500 {
            x.fs(if r.f() < 0.5 { "rgba(255,255,255,.05)" } else { "rgba(0,0,0,.08)" });
            let (a, b, c) = (r.f(), r.f(), r.f());
            x.fr(a * W, ROAD0 + b * 60.0, 2.0 + c * 4.0, 1.5);
        }
        for ry in [884.0, 896.0] {
            x.fs("#aab0be"); x.fr(0.0, ry, W, 3.0);
            x.fs("rgba(0,0,0,.35)"); x.fr(0.0, ry + 3.0, W, 2.0);
        }
        let mut sx = 0.0;
        while sx < W { x.fs("rgba(30,25,20,.35)"); x.fr(sx, 890.0, 9.0, 12.0); sx += 26.0; }
        // kerb
        x.fs("#b9ae92"); x.fr(0.0, ROAD1, W, 6.0); x.fs("#f0e8d0"); x.fr(0.0, GROUND, W, 5.0);
        // promenade
        x.fs(lg(0.0, GROUND, 0.0, H, &[(0.0, "#dcd3b8"), (1.0, "#cdc2a4")])); x.fr(0.0, GROUND + 5.0, W, H - GROUND - 5.0);
        x.ss("rgba(120,100,60,.12)"); x.lw(2.0);
        for yy in [940.0, 980.0, 1034.0] { x.begin(); x.mt(0.0, yy); x.lt(W, yy); x.stroke(); }
        let mut b = -1200.0f32;
        while b <= 3200.0 { x.begin(); x.mt(960.0 + (b - 960.0) * 0.18, GROUND + 5.0); x.lt(b, H); x.stroke(); b += 190.0; }
        for _ in 0..260 {
            x.fs(if r.f() < 0.5 { "rgba(255,255,255,.14)" } else { "rgba(120,100,60,.10)" });
            x.begin();
            let (a, b2, c, d) = (r.f(), r.f(), r.f(), r.f());
            x.ell(a * W, GROUND + 10.0 + b2 * 150.0, 6.0 + c * 14.0, 2.0 + d * 3.0, 0.0, 0.0, TAU);
            x.fill();
        }
        // lamp posts
        for lx in LAMPS {
            x.fs(lg(lx - 8.0, 0.0, lx + 8.0, 0.0, &[(0.0, "#4a5260"), (1.0, "#20242c")]));
            x.begin(); x.mt(lx - 9.0, GROUND); x.lt(lx - 5.0, GROUND - 18.0); x.lt(lx - 4.0, 770.0); x.lt(lx + 4.0, 770.0); x.lt(lx + 5.0, GROUND - 18.0); x.lt(lx + 9.0, GROUND); x.fill();
            x.fs("#2c3038"); x.fr(lx - 14.0, GROUND - 24.0, 28.0, 10.0); x.fr(lx - 9.0, GROUND - 34.0, 18.0, 12.0);
            x.ss("#2c3038"); x.lw(5.0);
            x.begin(); x.mt(lx, 772.0); x.qt(lx, 742.0, lx + 18.0, 742.0); x.stroke();
            x.fs("#2c3038");
            x.begin(); x.mt(lx + 2.0, 730.0); x.lt(lx + 40.0, 730.0); x.lt(lx + 34.0, 742.0); x.lt(lx + 8.0, 742.0); x.fill();
            x.fs(lg(0.0, 742.0, 0.0, 764.0, &[(0.0, "#fff6c8"), (1.0, "#ffd884")]));
            x.rr(lx + 10.0, 742.0, 22.0, 24.0, 6.0); x.fill();
            x.fs("rgba(255,255,255,.6)"); x.fr(lx + 14.0, 746.0, 5.0, 12.0);
        }
    }
}

impl Scene for Harbour {
    fn build(&mut self, cx: &Ctx) {
        self.wave_c.invalidate(); self.palm_c.invalidate();
        let mut a = cx.layer();
        self.draw_shore(&mut a);
        self.sh = a.into_layer();
        let mut b = cx.layer();
        Self::draw_sea_base(&mut b);
        self.sea = b.into_layer();
        let mut c = cx.layer();
        Self::draw_citadel(&mut c);
        self.cit = c.into_layer();
        let mut d = cx.layer();
        Self::draw_ground(&mut d);
        self.gnd = d.into_layer();
    }

    fn draw(&mut self, c: &mut Canvas, env: &Env) {
        let t = env.t;
        let wd = env.st.wd;
        c.layer(&self.sh);
        c.layer(&self.sea);
        self.wave_c.draw_rows(c, t, 1.0 / 20.0, Some((HOR - 20.0, WALL + 40.0)), |c| {
        let amp = clamp01(wd / 40.0 + if env.st.storm { 0.4 } else { 0.0 } + env.st.rn * 0.1);
        let sp = 0.7 + wd / 22.0;
        for k in 0..16 {
            let tk = k as f32 / 15.0;
            let y0 = HOR + 14.0 + (WALL - HOR - 6.0) * tk.powf(1.3);
            let a = (3.0 + 16.0 * tk) * (0.55 + amp);
            let lw = 90.0 + 360.0 * tk;
            for pass in 0..2 {
                let mut pts: Vec<(f32, f32)> = Vec::with_capacity(80);
                let mut xx = -40.0f32;
                while xx <= W + 40.0 {
                    let y = y0 + pass as f32 * 5.0 * (0.4 + tk)
                        + a * (xx / lw * TAU + t * sp * (0.6 + tk) + k as f32 * 1.7).sin()
                        + a * 0.45 * (xx / (lw * 0.43) * TAU - t * sp * 0.7 + k as f32).sin();
                    pts.push((xx, y));
                    xx += 28.0;
                }
                c.ss(if pass == 1 { rgba(10.0, 70.0, 130.0, 0.1 + 0.08 * tk) } else { rgba(255.0, 255.0, 255.0, 0.12 + 0.2 * tk) });
                c.lw(1.5 + 4.0 * tk);
                c.stroke_wave(&pts);
            }
            if amp > 0.35 {
                c.ss(rgba(255.0, 255.0, 255.0, 0.25 + 0.4 * tk));
                c.lw(2.0 + 3.0 * tk);
                let mut xx = 0.0f32;
                while xx < W {
                    let ph = (xx / lw * TAU + t * sp * (0.6 + tk) + k as f32 * 1.7).sin();
                    if ph > 1.0 - amp * 0.6 {
                        let y = y0 + a * ph + a * 0.45 * (xx / (lw * 0.43) * TAU - t * sp * 0.7 + k as f32).sin();
                        c.begin(); c.mt(xx - 12.0, y + 2.0); c.qt(xx, y - 5.0, xx + 16.0, y + 2.0); c.stroke();
                    }
                    xx += 54.0;
                }
            }
        }
        });
        c.layer(&self.cit);
        // foam along the spit edge
        c.save();
        c.ss("rgba(255,255,255,.6)"); c.lw(4.0); c.dash(&[22.0, 16.0]); c.dash_off(-t * 10.0);
        c.begin();
        c.mt(1900.0, HOR + 128.0); c.bt(1700.0, HOR + 138.0, 1500.0, HOR + 118.0, 1420.0, HOR + 76.0); c.bt(1360.0, HOR + 46.0, 1320.0, HOR + 30.0, 1300.0, HOR + 8.0);
        c.stroke();
        c.restore();
        // flag
        c.fs("#d9433b");
        c.begin();
        let (fx, fy) = (1658.0, HOR - 392.0);
        c.mt(fx, fy);
        let mut i = 0;
        while i <= 30 { c.lt(fx + i as f32 * 1.6, fy + (t * 4.0 + i as f32 * 0.3).sin() * 3.0); i += 5; }
        let mut i = 30;
        while i >= 0 { c.lt(fx + i as f32 * 1.6, fy + 20.0 + (t * 4.0 + i as f32 * 0.3).sin() * 3.0); i -= 5; }
        c.fill();
        c.ss("#3c3f4a"); c.lw(3.0);
        c.begin(); c.mt(fx, fy - 4.0); c.lt(fx, fy + 34.0); c.stroke();
        for b in self.boats.iter_mut() {
            if !self.freeze {
                b.x += b.d * b.sp * 0.07 * (env.dt * 30.0) * 4.0;
            }
            if b.x > W + 120.0 { b.x = -120.0 }
            if b.x < -120.0 { b.x = W + 120.0 }
            boat2(c, b.x, b.y, b.d, b.s, t, "#b04a34", "#6a2a1c");
        }
        c.layer(&self.gnd);
        self.tram = tram_state(self.unix);
        c.ss("rgba(30,30,36,.55)"); c.lw(2.0);
        c.begin(); c.mt(0.0, 768.0); c.lt(W, 768.0); c.stroke();
        if let Some(tr) = self.tram.now { draw_tram(c, tr.x, tr.dir, tr.kind, tr.door, false); }
        draw_stop(c);
        self.palm_c.draw_rows(c, t, 1.0 / 20.0, Some((380.0, 1080.0)), |c| {
            palm_h(c, 560.0, 962.0, 250.0, -30.0, t, wd, 3);
            palm_h(c, 1860.0, 968.0, 300.0, -50.0, t, wd, 9);
            palm_h(c, 1330.0, 962.0, 220.0, 26.0, t, wd, 5);
        });
    }

    fn sky_extra(&mut self, sky: &mut Canvas, env: &Env) { sky_beam(sky, env, env.t) }
    fn tram_sched(&self) -> Option<TramSched> { Some(self.tram) }
    fn set_clock(&mut self, unix: f64, freeze: bool) { self.unix = unix; self.freeze = freeze; }
    fn post_tint(&mut self, c: &mut Canvas, env: &Env) {
        glitter(c, env, env.body.sun, env.body.x, env.body.y, env.t);
        if env.n > 0.05 { self.lights(c, env); }
    }

    fn lights(&mut self, c: &mut Canvas, env: &Env) {
        // night lights for the harbour (after the tint pass)
        let (n, p) = (env.n, env.p);
        c.save();
        c.alpha(n * (1.0 - p * 0.35));
        c.fs("#ffd878");
        for w in &self.shore_win { if w[4] < 0.36 * n { c.fr(w[0], w[1], w[2], w[3]); } }
        c.fs("#ffd878");
        for (wx, wy) in [(1600.0, HOR - 256.0), (1648.0, HOR - 256.0), (1696.0, HOR - 256.0), (1622.0, HOR - 196.0), (1672.0, HOR - 196.0)] {
            c.rr(wx + 2.0, wy + 8.0, 14.0, 24.0, 6.0);
            c.fill();
        }
        c.comp(Comp::Lighter);
        c.fs(rg(1658.0, HOR - 418.0, 4.0, 170.0, &[(0.0, "rgba(255,230,140,.9)"), (1.0, "rgba(255,230,140,0)")]));
        c.fr(1400.0, HOR - 600.0, 520.0, 420.0);
        for lx in LAMPS {
            c.fs(rg(lx + 21.0, 754.0, 2.0, 190.0, &[(0.0, "rgba(255,225,140,.75)"), (0.3, "rgba(255,215,120,.25)"), (1.0, "rgba(255,215,120,0)")]));
            c.fr(lx - 180.0, 570.0, 420.0, 400.0);
            c.fs(rg(lx + 21.0, GROUND + 36.0, 2.0, 170.0, &[(0.0, "rgba(255,225,150,.35)"), (1.0, "rgba(255,225,150,0)")]));
            c.save();
            c.translate(lx + 21.0, GROUND + 36.0);
            c.scale(1.0, 0.28);
            c.translate(-(lx + 21.0), -(GROUND + 36.0));
            c.fr(lx - 160.0, GROUND - 140.0, 360.0, 360.0);
            c.restore();
        }
        c.restore();
        if let Some(tr) = self.tram.now {
            c.save();
            c.alpha(n);
            draw_tram(c, tr.x, tr.dir, tr.kind, tr.door, true);
            c.restore();
        }
    }
}

/// glitter and the sky lighthouse beam are core-level extras of this view
pub fn glitter(c: &mut Canvas, env: &Env, body_sun: bool, bx: f32, by: f32, t: f32) {
    let p = env.p;
    if by < HOR - 20.0 && p < 0.85 {
        let vs = (1.0 - p) * if body_sun { 1.0 } else { 0.65 };
        c.save();
        c.comp(Comp::Lighter);
        let col = if body_sun { "255,230,160" } else { "200,215,255" };
        c.fs(lg(0.0, HOR, 0.0, WALL, &[(0.0, &format!("rgba({},{})", col, 0.35 * vs)), (1.0, "rgba(0,0,0,0)")]));
        c.begin();
        c.mt(bx - 30.0, HOR); c.lt(bx + 30.0, HOR); c.lt(bx + 190.0, WALL); c.lt(bx - 190.0, WALL); c.fill();
        let mut r = Rnd::new((t * 6.0).floor() as u32 + 1);
        c.fs(if body_sun { "#fff0b0" } else { "#e8f0ff" });
        for _ in 0..150 {
            let f = r.f().powf(1.4);
            let y = HOR + 8.0 + f * (WALL - HOR - 20.0);
            let hw = 26.0 + f * 170.0;
            let xx = bx + (r.f() - 0.5) * 2.0 * hw;
            c.alpha(vs * (0.35 + r.f() * 0.65) * (1.0 - (xx - bx).abs() / hw * 0.7));
            c.begin();
            c.ell(xx, y, 8.0 + f * 34.0, 1.5 + f * 3.0, 0.0, 0.0, TAU);
            c.fill();
        }
        c.restore();
    }
}

pub fn sky_beam(sky: &mut Canvas, env: &Env, t: f32) {
    let (n, p) = (env.n, env.p);
    if n > 0.3 {
        sky.save();
        sky.comp(Comp::Lighter);
        let a = (t * 0.6).sin() * 1.1;
        let (bx, by) = (1656.0, HOR - 410.0);
        sky.fs(lg(bx, by, bx + a.cos() * 700.0, by - 60.0, &[(0.0, "rgba(255,240,170,.45)"), (1.0, "rgba(255,240,170,0)")]));
        sky.alpha(n * (1.0 - p * 0.5));
        sky.begin();
        sky.mt(bx, by);
        let dir = if a.cos() >= 0.0 { 1.0 } else { -1.0 };
        let len = 700.0 * a.cos().abs();
        sky.lt(bx + dir * (300.0 + len * 0.6), by - 50.0);
        sky.lt(bx + dir * (300.0 + len * 0.6), by + 30.0);
        sky.fill();
        sky.restore();
    }
}

/// the harbour's own palm (slightly different constants than the shared one)
fn palm_h(c: &mut Canvas, bx: f32, by: f32, hh: f32, lean: f32, t: f32, wind: f32, seed: u32) {
    let mut r = Rnd::new(seed);
    let sway = (t * 1.1 + seed as f32).sin() * (2.0 + wind / 6.0);
    let p = |u: f32| -> (f32, f32) { (bx + lean * u * u + sway * u * u * 0.6, by - hh * u) };
    c.fs(lg(bx - 12.0, 0.0, bx + 12.0, 0.0, &[(0.0, "#a9774a"), (1.0, "#6b4423")]));
    c.begin();
    for i in 0..=24 { let u = i as f32 / 24.0; let q = p(u); c.lt(q.0 - 9.0 + u * 4.0, q.1); }
    for i in (0..=24).rev() { let u = i as f32 / 24.0; let q = p(u); c.lt(q.0 + 9.0 - u * 4.0, q.1); }
    c.fill();
    c.ss("rgba(50,30,10,.35)"); c.lw(2.0);
    for i in 1..24 { let u = i as f32 / 24.0; let q = p(u); c.begin(); c.mt(q.0 - 8.0 + u * 4.0, q.1); c.qt(q.0, q.1 + 4.0, q.0 + 8.0 - u * 4.0, q.1); c.stroke(); }
    let tp = p(1.0);
    c.fs("#5a3a1a");
    for i in 0..4 { c.begin(); c.circle(tp.0 - 6.0 + i as f32 * 4.0, tp.1 + 8.0, 6.0); c.fill(); }
    for &a in &[-175.0f32, -148.0, -120.0, -92.0, -62.0, -34.0, -8.0, 18.0, 162.0] {
        let ang = a * PI / 180.0;
        let l = 130.0 + r.f() * 50.0;
        let ex = tp.0 + ang.cos() * l + sway * 3.0;
        let ey = tp.1 + ang.sin() * l * 0.45 + l * 0.42;
        let cx = tp.0 + ang.cos() * l * 0.5;
        let cy = tp.1 + ang.sin() * l * 0.7 - 34.0 + sway;
        c.ss("#27702f"); c.lw(5.0); c.cap(Cap::Round);
        c.begin(); c.mt(tp.0, tp.1); c.qt(cx, cy, ex, ey); c.stroke();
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
            let len = (34.0 - u * 20.0) * (0.8 + 0.2 * (t * 2.0 + u * 9.0 + a).sin());
            let pi = if ((u * 22.0) as i32) % 2 != 0 { 0 } else { 1 };
            for sgn in [1.0f32, -1.0] {
                leaf[pi].move_to(px, py);
                leaf[pi].line_to(px + nx * sgn * len + tx / tl * 14.0, py + ny * sgn * len * 0.9 + 18.0 * (1.0 - u * 0.4));
            }
            u += 0.045;
        }
        c.lw(3.6); c.cap(Cap::Butt);
        c.ss("#3aa044"); c.stroke_path(&leaf[0]);
        c.ss("#2b8a38"); c.stroke_path(&leaf[1]);
    }
}
