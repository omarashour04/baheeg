//! Raml Station: the downtown tram hub. Colonial balcony facades, the station hall with its clock,
//! blue-and-cream classic trams and yellow articulated trams, black-and-yellow taxis, shoppers on the pavement.
use crate::canvas::*;
use crate::kit::*;

const ST: f32 = 846.0;
const ROAD1: f32 = 906.0;
const GR: f32 = GROUND;
const TRL: [f32; 2] = [780.0, 700.0];

struct Taxi { x: f32, sp: f32, v: i32 }
struct Walker { x: f32, sp: f32, h: f32, ph: f32, c: &'static str }
struct Pigeon { x: f32, y: f32, ph: f32 }
fn empty() -> Layer { Layer { pm: None, ox: 0, oy: 0 } }

pub struct Raml {
    st: Layer, walk: Layer,
    lit: Vec<[f32; 5]>, shops: Vec<[f32; 5]>, lamps: Vec<(f32, f32)>,
    clock: (f32, f32), sign: [f32; 4],
    taxis: Vec<Taxi>, walkers: Vec<Walker>, pigeons: Vec<Pigeon>,
    unix: f64,
    cur_tram: Option<(f32, f32, usize)>,
}

fn tr_layout(k: usize, x: f32) -> Vec<(f32, f32, bool)> {
    if k == 0 {
        let mut a = vec![];
        let mut xx = x;
        for i in 0..3 { a.push((xx, 250.0, i == 2)); xx += 250.0 + 15.0; }
        a
    } else {
        vec![(x, 300.0, false), (x + 322.0, 378.0, true)]
    }
}
fn tr_wins(k: usize, cr: (f32, f32, bool), y: f32) -> (Vec<[f32; 4]>, Option<f32>) {
    let (cx, cw, front) = cr;
    let mut r = vec![];
    let mut door = None;
    if k == 0 {
        let end = if front { cx + cw - 76.0 } else { cx + cw - 14.0 };
        let dx = cx + cw * 0.42;
        door = Some(dx);
        let mut x = cx + 14.0;
        while x + 36.0 <= end {
            if !(x + 36.0 > dx - 4.0 && x < dx + 44.0) { r.push([x, y + 12.0, 36.0, 28.0]); }
            x += 44.0;
        }
    } else {
        let end = if front { cx + cw - 70.0 } else { cx + cw - 12.0 };
        let mut x = cx + 12.0;
        while x + 64.0 <= end { r.push([x, y + 16.0, 64.0, 28.0]); x += 72.0; }
    }
    (r, door)
}

fn draw_tram(c: &mut Canvas, x0: f32, dir: f32, k: usize, lit: bool) {
    let (xx, y) = (x0, 796.0);
    let ln = TRL[k];
    let cars = tr_layout(k, xx);
    c.save();
    if dir < 0.0 {
        c.translate(xx + ln / 2.0, 0.0); c.scale(-1.0, 1.0); c.translate(-(xx + ln / 2.0), 0.0);
    }
    if !lit {
        c.fs("rgba(0,0,0,.28)");
        c.begin(); c.ell(xx + ln / 2.0, ROAD1 - 14.0, ln / 2.0, 8.0, 0.0, 0.0, TAU); c.fill();
        let fc = cars[cars.len() - 1];
        let px = fc.0 + fc.1 * (if k == 1 { 0.45 } else { 0.3 });
        c.ss("rgba(30,30,36,.85)"); c.lw(2.0);
        c.begin(); c.mt(px, y - 4.0); c.lt(px - 24.0, y - 28.0); c.lt(px + 14.0, y - 28.0); c.lt(px, y - 4.0); c.stroke();
        c.ss("#222"); c.lw(4.0);
        c.begin(); c.mt(px - 32.0, y - 29.0); c.lt(px + 22.0, y - 29.0); c.stroke();
        for (i, cr) in cars.iter().enumerate() {
            let cr = *cr;
            let (cx, bw) = (cr.0, cr.1);
            let (wr, door) = tr_wins(k, cr, y);
            c.fs("#262a32");
            for bx in [cx + 22.0, cx + bw - 92.0] {
                c.rr(bx, y + 76.0, 70.0, 12.0, 5.0); c.fill();
                c.fs("#14161a");
                for wx in [bx + 12.0, bx + 58.0] { c.begin(); c.circle(wx, y + 88.0, 9.0); c.fill(); }
                c.fs("#262a32");
            }
            if k == 0 {
                c.fs(lg(0.0, y + 44.0, 0.0, y + 84.0, &[(0.0, "#3a6fc4"), (1.0, "#234d99")])); c.rr(cx, y + 44.0, bw, 40.0, 6.0); c.fill();
                c.fs(lg(0.0, y, 0.0, y + 52.0, &[(0.0, "#f8efc8"), (1.0, "#e8dba5")])); c.rr(cx, y, bw, 52.0, 12.0); c.fill();
                c.fs("#2b5cb0"); c.rr(cx, y - 5.0, bw, 13.0, 7.0); c.fill();
                c.fs("#1c2430"); c.fr(cx + 10.0, y + 84.0, bw - 20.0, 5.0);
                for q in &wr {
                    c.fs("#e6d8a2"); c.rr(q[0] - 2.0, q[1] - 2.0, q[2] + 4.0, q[3] + 4.0, 3.0); c.fill();
                    c.fs("#34424f"); c.rr(q[0], q[1], q[2], q[3], 2.0); c.fill();
                    c.fs("#e0cf93"); c.fr(q[0], q[1], q[2], 10.0);
                    c.fs("rgba(120,100,50,.5)");
                    let mut s = 3.0; while s < 10.0 { c.fr(q[0], q[1] + s, q[2], 1.0); s += 3.0; }
                    c.fs("rgba(255,255,255,.18)");
                    c.begin(); c.mt(q[0] + 6.0, q[1] + q[3]); c.lt(q[0] + 16.0, q[1] + 10.0); c.lt(q[0] + 22.0, q[1] + 10.0); c.lt(q[0] + 12.0, q[1] + q[3]); c.fill();
                }
                let d = door.unwrap();
                c.fs("#f0e4b4"); c.rr(d - 3.0, y + 6.0, 46.0, 78.0, 3.0); c.fill();
                c.fs("#262d36"); c.rr(d, y + 9.0, 40.0, 75.0, 2.0); c.fill();
                c.fs("#8fa0ae"); c.fr(d + 19.0, y + 12.0, 2.0, 70.0);
                c.fs("#e8eef7"); c.begin(); c.circle(cx + bw * 0.78, y + 64.0, 6.0); c.fill();
                c.ss("#2b5cb0"); c.lw(2.0); c.stroke();
                if cr.2 {
                    c.fs(lg(0.0, y + 8.0, 0.0, y + 44.0, &[(0.0, "#7fa4bf"), (1.0, "#34424f")])); c.rr(cx + bw - 68.0, y + 8.0, 58.0, 38.0, 7.0); c.fill();
                    c.fs("rgba(255,255,255,.3)");
                    c.begin(); c.mt(cx + bw - 60.0, y + 44.0); c.lt(cx + bw - 44.0, y + 10.0); c.lt(cx + bw - 36.0, y + 10.0); c.lt(cx + bw - 52.0, y + 44.0); c.fill();
                    c.fs("#fff6c8"); c.begin(); c.circle(cx + bw - 9.0, y + 66.0, 5.0); c.fill();
                    c.fs("#f3f3ee"); c.rr(cx + bw - 62.0, y + 60.0, 24.0, 10.0, 2.0); c.fill();
                }
            } else {
                c.fs(lg(0.0, y, 0.0, y + 84.0, &[(0.0, "#f8c43a"), (1.0, "#e19f12")])); c.rr(cx, y, bw, 84.0, 12.0); c.fill();
                c.fs("#d9960f"); c.rr(cx + 4.0, y - 4.0, bw - 8.0, 9.0, 4.0); c.fill();
                c.fs("#c98a10"); c.fr(cx + 10.0, y + 84.0, bw - 20.0, 5.0);
                c.fs("#32363a"); c.rr(cx + 8.0, y + 11.0, bw - (if cr.2 { 62.0 } else { 16.0 }), 38.0, 8.0); c.fill();
                for q in &wr {
                    c.fs(lg(0.0, q[1], 0.0, q[1] + q[3], &[(0.0, "#33485a"), (1.0, "#1b2630")])); c.rr(q[0], q[1], q[2], q[3], 3.0); c.fill();
                    c.fs("rgba(255,255,255,.16)");
                    c.begin(); c.mt(q[0] + 8.0, q[1] + q[3]); c.lt(q[0] + 22.0, q[1]); c.lt(q[0] + 32.0, q[1]); c.lt(q[0] + 18.0, q[1] + q[3]); c.fill();
                }
                if cr.2 {
                    c.fs("#26292d");
                    c.begin(); c.mt(cx + bw - 62.0, y + 10.0); c.qt(cx + bw - 16.0, y + 6.0, cx + bw - 9.0, y + 34.0); c.lt(cx + bw - 10.0, y + 64.0); c.lt(cx + bw - 56.0, y + 64.0); c.close(); c.fill();
                    c.fs(lg(0.0, y + 14.0, 0.0, y + 58.0, &[(0.0, "#4a6075"), (1.0, "#222c35")]));
                    c.begin(); c.mt(cx + bw - 54.0, y + 16.0); c.qt(cx + bw - 20.0, y + 13.0, cx + bw - 15.0, y + 34.0); c.lt(cx + bw - 16.0, y + 56.0); c.lt(cx + bw - 50.0, y + 56.0); c.close(); c.fill();
                    c.fs("#fff6c8"); c.begin(); c.circle(cx + bw - 12.0, y + 70.0, 4.0); c.fill();
                } else {
                    c.fs("#3a3d41"); c.font(13.0); c.align(Align::Center);
                    let (lx, ly) = (cx + bw * 0.5, y + 66.0);
                    if dir < 0.0 { c.save(); c.translate(lx, ly); c.scale(-1.0, 1.0); c.fill_text("Alexandria", 0.0, 0.0); c.restore(); } else { c.fill_text("Alexandria", lx, ly); }
                    c.align(Align::Left);
                }
            }
            if i > 0 {
                let gx = cars[i - 1].0 + cars[i - 1].1;
                let gw = cr.0 - gx;
                c.fs("#2b2e33"); c.rr(gx - 1.0, y + 6.0, gw + 2.0, 76.0, 3.0); c.fill();
                if k == 1 {
                    c.fs("#454a51");
                    let mut s = 3.0; while s < gw - 2.0 { c.fr(gx + s, y + 8.0, 2.0, 72.0); s += 5.0; }
                }
            }
        }
    } else {
        for cr in &cars {
            let (wr, door) = tr_wins(k, *cr, y);
            c.fs("#ffe69a");
            for q in &wr { c.rr(q[0], q[1], q[2], q[3], 3.0); c.fill(); }
            if k == 0 { c.fs("#ffd980"); c.rr(door.unwrap(), y + 9.0, 40.0, 75.0, 2.0); c.fill(); }
        }
        c.fs("#fff8d8");
        c.begin(); c.ell(xx + ln - 6.0, y + 66.0, 6.0, 8.0, 0.0, 0.0, TAU); c.fill();
        c.comp(Comp::Lighter);
        c.fs(lg(xx + ln, 0.0, xx + ln + 300.0, 0.0, &[(0.0, "rgba(255,240,170,.35)"), (1.0, "rgba(255,240,170,0)")]));
        c.begin(); c.mt(xx + ln, y + 60.0); c.lt(xx + ln + 300.0, y + 30.0); c.lt(xx + ln + 300.0, y + 100.0); c.fill();
        c.comp(Comp::Over);
    }
    c.restore();
}

fn tram_state(t: f64) -> Option<(f32, f32, usize)> {
    let p = 45.0f64;
    let cyc = (t / p).floor() as i64;
    let ph = ((t - cyc as f64 * p) / p) as f32;
    if ph > 0.7 { return None; }
    let kind = if cyc.rem_euclid(3) == 2 { 1 } else { 0 };
    let ln = TRL[kind];
    let dir = if cyc.rem_euclid(2) != 0 { -1.0 } else { 1.0 };
    let f = ph / 0.7;
    let tot = W + ln + 140.0;
    let x = if dir > 0.0 { -ln - 70.0 + f * tot } else { W + 70.0 - f * tot };
    Some((x, dir, kind))
}

fn facade(x: &mut Canvas, xx: f32, w: f32, top: f32, pal: [&str; 4], r: &mut Rnd, lit: &mut Vec<[f32; 5]>, shops: &mut Vec<[f32; 5]>) {
    x.fs("rgba(40,30,20,.22)"); x.fr(xx + w - 2.0, top, 6.0, ST - top);
    x.fs(lg(xx, 0.0, xx + w, 0.0, &[(0.0, pal[0]), (1.0, pal[1])])); x.fr(xx, top, w, ST - top);
    x.fs(pal[2]); x.fr(xx - 4.0, top - 10.0, w + 8.0, 12.0);
    x.fs("rgba(255,255,255,.35)"); x.fr(xx - 4.0, top - 10.0, w + 8.0, 3.0);
    x.fs("rgba(60,40,20,.3)"); x.fr(xx - 4.0, top + 2.0, w + 8.0, 3.0);
    let floors = ((ST - top - 96.0) / 78.0).floor() as i32;
    for f in 0..floors {
        let fy = top + 14.0 + f as f32 * 78.0;
        x.fs("rgba(60,45,25,.2)"); x.fr(xx, fy + 70.0, w, 3.0);
        let mut wx = xx + 16.0;
        while wx + 36.0 <= xx + w - 8.0 {
            let dark = r.f() < 0.18;
            x.fs(pal[2]); x.fr(wx - 5.0, fy + 4.0, 46.0, 56.0);
            x.fs(if dark { "#3f5a4a" } else { "#33485a" });
            x.begin(); x.mt(wx, fy + 58.0); x.lt(wx, fy + 20.0); x.arc(wx + 18.0, fy + 20.0, 18.0, PI, 0.0); x.lt(wx + 36.0, fy + 58.0); x.fill();
            x.fs("rgba(255,255,255,.2)"); x.fr(wx + 4.0, fy + 24.0, 6.0, 32.0);
            if r.f() < 0.6 {
                x.fs(pal[3]); x.fr(wx - 9.0, fy + 12.0, 8.0, 48.0); x.fr(wx + 37.0, fy + 12.0, 8.0, 48.0);
                x.fs("rgba(0,0,0,.2)");
                let mut s = 16.0; while s < 58.0 { x.fr(wx - 9.0, fy + s, 8.0, 1.0); x.fr(wx + 37.0, fy + s, 8.0, 1.0); s += 5.0; }
            }
            x.fs("#2b2f36"); x.fr(wx - 8.0, fy + 58.0, 52.0, 3.0);
            x.ss("#2b2f36"); x.lw(2.0);
            let mut b = wx - 6.0; while b < wx + 44.0 { x.begin(); x.mt(b, fy + 58.0); x.lt(b, fy + 70.0); x.stroke(); b += 7.0; }
            x.fr(wx - 8.0, fy + 69.0, 52.0, 3.0);
            lit.push([wx, fy + 22.0, 36.0, 36.0, r.f()]);
            if r.f() < 0.12 {
                x.fs("#d8d8d4"); x.fr(wx + 10.0, fy + 66.0, 26.0, 16.0);
                x.fs("#8a8a86"); x.fr(wx + 13.0, fy + 70.0, 20.0, 2.0);
            }
            wx += 58.0;
        }
    }
    let aw = ["#e5533d", "#2f7fb0", "#4aa56b", "#d9a022", "#8a4fa8", "#e07a2e"];
    let mut sx = xx + 8.0;
    while sx + 78.0 <= xx + w - 4.0 {
        let ac = aw[(r.f() * aw.len() as f32) as usize];
        x.fs("#2a2f38"); x.fr(sx, ST - 84.0, 78.0, 84.0);
        x.fs(lg(0.0, ST - 80.0, 0.0, ST - 4.0, &[(0.0, "#52606c"), (1.0, "#27323c")])); x.fr(sx + 4.0, ST - 76.0, 70.0, 70.0);
        shops.push([sx + 4.0, ST - 76.0, 70.0, 70.0, r.f()]);
        x.fs(ac);
        x.begin(); x.mt(sx - 6.0, ST - 84.0); x.lt(sx + 84.0, ST - 84.0); x.lt(sx + 76.0, ST - 60.0); x.lt(sx - 2.0, ST - 60.0); x.fill();
        let mut s = 0.0; while s < 84.0 { x.fs("rgba(255,255,255,.35)"); x.fr(sx - 6.0 + s, ST - 84.0, 7.0, 24.0); s += 14.0; }
        x.fs("#f4efe0"); x.fr(sx + 10.0, ST - 98.0, 58.0, 12.0);
        x.fs("#35302a"); x.fr(sx + 14.0, ST - 95.0, 50.0, 2.0); x.fr(sx + 14.0, ST - 90.0, 34.0, 2.0);
        sx += 94.0;
    }
    x.fs("rgba(60,45,25,.3)"); x.fr(xx, ST - 3.0, w, 3.0);
}

impl Raml {
    pub fn new() -> Raml {
        let mut r = Rnd::new(31);
        let taxis = (0..5).map(|i| { let x = r.f() * W; let sp = (60.0 + r.f() * 40.0) * if i % 2 == 1 { -1.0 } else { 1.0 }; let ph = r.f(); let _ = ph; Taxi { x, sp, v: (i % 3) as i32 } }).collect();
        let mut r = Rnd::new(15);
        let wc = ["#3b3f4a", "#5a4a3c", "#2f4a5a", "#6a3f3f", "#4b4b55", "#7a5a6a"];
        let walkers = (0..9).map(|i| {
            let x = r.f() * W;
            let sp = (9.0 + r.f() * 11.0) * if r.f() < 0.5 { -1.0 } else { 1.0 };
            let h = 38.0 + r.f() * 10.0;
            let ph = r.f() * 6.0;
            Walker { x, sp, h, ph, c: wc[i % 6] }
        }).collect();
        let mut r = Rnd::new(9);
        let pigeons = (0..7).map(|_| { let x = 300.0 + r.f() * 1300.0; let y = GR + 30.0 + r.f() * 60.0; let ph = r.f() * 6.0; Pigeon { x, y, ph } }).collect();
        Raml { st: empty(), walk: empty(), lit: vec![], shops: vec![], lamps: vec![], clock: (0.0, 0.0), sign: [0.0; 4], taxis, walkers, pigeons, unix: 0.0, cur_tram: None }
    }
}

impl Scene for Raml {
    fn set_clock(&mut self, unix: f64, _f: bool) { self.unix = unix; }
    fn build(&mut self, cx: &Ctx) {
        let mut bx = cx.layer();
        let mut wx = cx.layer();
        let mut r = Rnd::new(88);
        self.lit.clear(); self.shops.clear(); self.lamps.clear();
        let pals: [[&str; 4]; 5] = [
            ["#efdfb4", "#dccb98", "#cdb985", "#6f9a8a"], ["#f1d3b5", "#dcb792", "#c9a07a", "#4f7f95"], ["#e8e2cd", "#d4cdb2", "#bfb797", "#7a8f6a"],
            ["#f2e6bd", "#dfce96", "#d0bc7e", "#a05a3c"], ["#e3d0c4", "#cdb3a4", "#bb9d8c", "#4a6f8a"],
        ];
        let mut x = -10.0f32;
        let mut i = 0;
        while x < W {
            let w = if i % 4 == 1 { 250.0 } else { 210.0 + (r.f() * 70.0).floor() };
            let skip = x > 760.0 && x < 1380.0;
            if !skip {
                let top = if x < 420.0 { ST - 340.0 + (r.f() * 40.0).floor() } else { ST - 420.0 - (r.f() * 120.0).floor() };
                let pal = pals[(r.f() * pals.len() as f32) as usize];
                facade(&mut bx, x, w, top, pal, &mut r, &mut self.lit, &mut self.shops);
            }
            x += w + if r.f() < 0.3 { 6.0 } else { 0.0 };
            i += 1;
        }
        // station hall
        let (hx, hw, ht) = (760.0, 620.0, ST - 360.0);
        bx.fs("rgba(40,30,20,.22)"); bx.fr(hx + hw - 2.0, ht - 60.0, 8.0, ST - ht + 60.0);
        bx.fs(lg(hx, 0.0, hx + hw, 0.0, &[(0.0, "#f4ead0"), (1.0, "#e2d3a8")])); bx.fr(hx, ht, hw, ST - ht);
        bx.fs("#d2c08a"); bx.fr(hx - 10.0, ht - 16.0, hw + 20.0, 18.0);
        bx.fs("rgba(255,255,255,.4)"); bx.fr(hx - 10.0, ht - 16.0, hw + 20.0, 3.0);
        bx.fs("#ecdfba");
        bx.begin(); bx.mt(hx + 190.0, ht - 16.0); bx.lt(hx + 310.0, ht - 120.0); bx.lt(hx + 430.0, ht - 16.0); bx.fill();
        bx.fs("#fff"); bx.begin(); bx.circle(hx + 310.0, ht - 64.0, 30.0); bx.fill();
        bx.ss("#3a3228"); bx.lw(4.0); bx.stroke();
        bx.lw(2.0);
        for h in 0..12 {
            let an = h as f32 / 12.0 * TAU;
            bx.begin(); bx.mt(hx + 310.0 + an.cos() * 24.0, ht - 64.0 + an.sin() * 24.0); bx.lt(hx + 310.0 + an.cos() * 28.0, ht - 64.0 + an.sin() * 28.0); bx.stroke();
        }
        self.clock = (hx + 310.0, ht - 64.0);
        for i2 in 0..6 {
            let cxx = hx + 70.0 + i2 as f32 * 96.0;
            bx.fs(lg(cxx - 12.0, 0.0, cxx + 12.0, 0.0, &[(0.0, "#fbf5e2"), (1.0, "#c9b98c")])); bx.fr(cxx - 12.0, ht + 40.0, 24.0, ST - ht - 40.0);
            bx.fs("#d2c08a"); bx.fr(cxx - 16.0, ht + 34.0, 32.0, 10.0);
        }
        for i2 in 0..5 {
            let cxx = hx + 118.0 + i2 as f32 * 96.0;
            bx.fs("#2a2f38");
            bx.begin(); bx.mt(cxx - 30.0, ST); bx.lt(cxx - 30.0, ht + 150.0); bx.arc(cxx, ht + 150.0, 30.0, PI, 0.0); bx.lt(cxx + 30.0, ST); bx.fill();
            bx.fs(lg(0.0, ht + 130.0, 0.0, ST, &[(0.0, "#6a7a86"), (1.0, "#2a343e")]));
            bx.begin(); bx.mt(cxx - 24.0, ST); bx.lt(cxx - 24.0, ht + 150.0); bx.arc(cxx, ht + 150.0, 24.0, PI, 0.0); bx.lt(cxx + 24.0, ST); bx.fill();
            self.shops.push([cxx - 22.0, ht + 160.0, 44.0, ST - ht - 160.0, 0.2 + i2 as f32 * 0.1]);
            bx.fs("#d2c08a");
            bx.begin(); bx.arc(cxx, ht + 150.0, 36.0, PI, 0.0); bx.lt(cxx + 30.0, ht + 150.0); bx.arc_ccw(cxx, ht + 150.0, 30.0, 0.0, PI); bx.fill();
            bx.fs("#33485a");
            bx.begin(); bx.mt(cxx - 16.0, ht + 110.0); bx.lt(cxx - 16.0, ht + 60.0); bx.arc(cxx, ht + 60.0, 16.0, PI, 0.0); bx.lt(cxx + 16.0, ht + 110.0); bx.fill();
            self.lit.push([cxx - 14.0, ht + 56.0, 28.0, 52.0, 0.15 + i2 as f32 * 0.14]);
        }
        bx.fs("#1f3b5c"); bx.rr(hx + 60.0, ht + 8.0, hw - 120.0, 28.0, 4.0); bx.fill();
        bx.fs("#f4ead0"); bx.font(20.0); bx.align(Align::Center);
        bx.fill_text("RAML STATION", hx + hw / 2.0, ht + 23.0);
        self.sign = [hx + 60.0, ht + 8.0, hw - 120.0, 28.0];
        bx.fs(lg(0.0, 0.0, 420.0, 0.0, &[(0.0, "rgba(222,232,242,.5)"), (1.0, "rgba(222,232,242,0)")]));
        bx.fr(0.0, 0.0, 420.0, ST);
        // street
        bx.fs(lg(0.0, ST, 0.0, ROAD1, &[(0.0, "#5b606e"), (1.0, "#454a58")])); bx.fr(0.0, ST, W, ROAD1 - ST);
        for _ in 0..500 {
            bx.fs(if r.f() < 0.5 { "rgba(255,255,255,.05)" } else { "rgba(0,0,0,.08)" });
            let (a, b, c) = (r.f(), r.f(), r.f());
            bx.fr(a * W, ST + b * 60.0, 2.0 + c * 4.0, 1.5);
        }
        bx.fs("#b9ae92"); bx.fr(0.0, ST - 4.0, W, 6.0);
        for ry in [884.0, 896.0] { bx.fs("#aab0be"); bx.fr(0.0, ry, W, 3.0); bx.fs("rgba(0,0,0,.35)"); bx.fr(0.0, ry + 3.0, W, 2.0); }
        let mut sx = 0.0; while sx < W { bx.fs("rgba(30,25,20,.35)"); bx.fr(sx, 890.0, 9.0, 12.0); sx += 26.0; }
        bx.fs("#b9ae92"); bx.fr(0.0, ROAD1, W, 6.0);
        let mut x = 300.0; while x < W { bx.fs("#3a3f48"); bx.fr(x - 3.0, 560.0, 6.0, ST - 560.0 + 30.0); bx.fr(x - 3.0, 560.0, 60.0, 5.0); x += 520.0; }
        // pavement
        promenade(&mut wx, GR, "#d9cfb2", "#c8bd9e", 2);
        wx.fs("#f0e8d0"); wx.fr(0.0, ROAD1 + 6.0, W, 6.0);
        for lx in [200.0, 980.0, 1700.0] { self.lamps.push(lamp(&mut wx, lx, GR, 730.0, if lx < 1000.0 { 1.0 } else { -1.0 })); }
        wx.fs("#2f7fb0"); wx.fr(1010.0, GR - 130.0, 5.0, 130.0); wx.rr(992.0, GR - 170.0, 42.0, 40.0, 5.0); wx.fill();
        wx.fs("#fff"); wx.font(22.0); wx.align(Align::Center); wx.fill_text("T", 1013.0, GR - 148.0);
        self.st = bx.into_layer();
        self.walk = wx.into_layer();
    }

    fn draw(&mut self, c: &mut Canvas, env: &Env) {
        let (t, dt) = (env.t, env.dt);
        c.layer(&self.st);
        for v in self.taxis.iter_mut() {
            v.x += v.sp * dt;
            if v.x > W + 160.0 { v.x = -160.0 }
            if v.x < -160.0 { v.x = W + 160.0 }
            taxi(c, v, v.x, ST + 36.0 + if v.sp > 0.0 { 0.0 } else { 8.0 });
        }
        // pennants strung between the left buildings
        c.ss("rgba(50,40,30,.7)"); c.lw(1.5);
        c.begin(); c.mt(60.0, 520.0); c.qt(220.0, 560.0 + (t * 1.2).sin() * 4.0, 380.0, 516.0); c.stroke();
        let cols = ["#e5533d", "#f2c14e", "#2f7fb0", "#4aa56b"];
        for i in 1..10 {
            let u = i as f32 / 10.0;
            let x = 60.0 + u * 320.0;
            let y = 520.0 + 4.0 * (PI * u).sin() * 20.0 + (t * 1.5 + i as f32).sin() * 2.0 + (u * (1.0 - u)) * 160.0 * 0.9;
            c.fs(cols[i % 4]);
            c.begin(); c.mt(x - 6.0, y); c.lt(x + 6.0, y); c.lt(x + (t * 2.2 + i as f32).sin() * 2.0, y + 14.0); c.fill();
        }
        self.cur_tram = tram_state(self.unix);
        if let Some((x, dir, kind)) = self.cur_tram {
            c.ss("rgba(30,30,36,.55)"); c.lw(2.0);
            c.begin(); c.mt(0.0, 768.0); c.lt(W, 768.0); c.stroke();
            draw_tram(c, x, dir, kind, false);
        }
        c.layer(&self.walk);
        for p in &self.pigeons {
            let peck = (t * 3.0 + p.ph * 9.0).sin().max(0.0);
            c.fs("#8a8f99");
            c.begin(); c.ell(p.x, p.y - 6.0 + peck * 2.0, 7.0, 5.0, 0.0, 0.0, TAU); c.fill();
            c.begin(); c.circle(p.x + 5.0, p.y - 10.0 + peck * 5.0, 3.0); c.fill();
            c.fs("#d8c070"); c.fr(p.x + 7.0, p.y - 10.0 + peck * 5.0, 3.0, 1.5);
            c.ss("#8a5a4a"); c.lw(1.0);
            c.begin(); c.mt(p.x, p.y - 2.0); c.lt(p.x, p.y + 3.0); c.stroke();
        }
        for w in self.walkers.iter_mut() {
            w.x += w.sp * dt;
            if w.x > W + 30.0 { w.x = -30.0 }
            if w.x < -30.0 { w.x = W + 30.0 }
            person(c, w.x, GR + 16.0 + ((w.ph * 5.0) % 1.0) * 30.0, w.h, t, w.ph, w.c, if w.sp > 0.0 { 1.0 } else { -1.0 });
        }
        palm(c, 1870.0, GR + 6.0, 280.0, -40.0, t, env.st.wd, 9, 0.9);
    }

    fn lights(&mut self, c: &mut Canvas, env: &Env) {
        let (n, p) = (env.n, env.p);
        c.alpha((n * (1.0 - p * 0.3)).min(1.0));
        c.fs("#ffd878");
        c.alpha(c.get_alpha() * 0.85);
        for w in &self.lit { if w[4] < 0.26 { c.fr(w[0], w[1], w[2], w[3]); } }
        c.fs("#ffd890");
        for s in &self.shops { if s[4] < 0.6 { c.fr(s[0], s[1], s[2], s[3]); } }
        let sb = self.sign;
        c.fs("rgba(255,240,190,.9)"); c.font(20.0); c.align(Align::Center);
        c.fill_text("RAML STATION", sb[0] + sb[2] / 2.0, sb[1] + 15.0);
        c.fs("rgba(255,246,200,.55)");
        c.begin(); c.circle(self.clock.0, self.clock.1, 27.0); c.fill();
        c.comp(Comp::Lighter);
        c.fs(lg(0.0, ST - 220.0, 0.0, ST, &[(0.0, "rgba(255,200,120,0)"), (1.0, "rgba(255,200,120,.22)")]));
        c.fr(0.0, ST - 220.0, W, 220.0);
        for s in &self.shops { if s[4] < 0.6 { glow(c, s[0] + s[2] / 2.0, ST + 4.0, 60.0, "255,215,140", 0.35); } }
        for l in &self.lamps {
            glow(c, l.0, l.1, 200.0, "255,225,140", 0.7);
            c.save(); c.translate(l.0, GR + 36.0); c.scale(1.0, 0.28); glow(c, 0.0, 0.0, 170.0, "255,225,150", 0.5); c.restore();
        }
        if let Some((x, dir, kind)) = self.cur_tram {
            c.comp(Comp::Over);
            draw_tram(c, x, dir, kind, true);
        }
    }
}

fn taxi(c: &mut Canvas, v: &Taxi, x: f32, y: f32) {
    let dir = if v.sp > 0.0 { 1.0 } else { -1.0 };
    c.save(); c.translate(x, y); c.scale(dir, 1.0);
    c.fs("rgba(0,0,0,.28)"); c.begin(); c.ell(0.0, 0.0, 56.0, 5.0, 0.0, 0.0, TAU); c.fill();
    if v.v == 2 {
        c.fs("#f0f0ec"); c.rr(-60.0, -52.0, 120.0, 46.0, 8.0); c.fill();
        c.fs("#2f7fb0"); c.fr(-60.0, -30.0, 120.0, 5.0);
        c.fs("rgba(30,45,60,.8)");
        let mut i = -52.0; while i < 40.0 { c.fr(i, -46.0, 17.0, 16.0); i += 22.0; }
        c.fs("rgba(30,45,60,.85)"); c.fr(42.0, -46.0, 16.0, 18.0);
    } else {
        c.fs("#16181c"); c.rr(-56.0, -30.0, 112.0, 26.0, 7.0); c.fill();
        c.fs("#f2c14e");
        c.begin(); c.mt(-32.0, -30.0); c.qt(-24.0, -52.0, -6.0, -52.0); c.lt(22.0, -52.0); c.qt(36.0, -50.0, 42.0, -30.0); c.fill();
        c.fs("rgba(30,45,60,.85)"); c.fr(-18.0, -48.0, 14.0, 16.0); c.fr(2.0, -48.0, 22.0, 16.0);
        c.fs("#f2c14e"); c.fr(-56.0, -22.0, 112.0, 6.0);
    }
    c.fs("#0f1114");
    for wx in [-34.0, 34.0] {
        c.begin(); c.circle(wx, -4.0, 10.0); c.fill();
        c.fs("#8a8f98"); c.begin(); c.circle(wx, -4.0, 4.0); c.fill();
        c.fs("#0f1114");
    }
    c.fs("#fff3c0"); c.fr(52.0, -20.0, 5.0, 5.0);
    c.restore();
}
