//! A small HTML-canvas-2D-like drawing API on top of tiny-skia, so the scene art can be ported
//! almost line by line from the original JavaScript. CPU only, no windows, no browser.
use std::rc::Rc;
use tiny_skia as sk;
use crate::fast;

thread_local! { pub static PROF: std::cell::RefCell<[(u64, u64); 8]> = const { std::cell::RefCell::new([(0, 0); 8]) }; }
pub const P_NAMES: [&str; 8] = ["fill path", "stroke path", "fill rect (skia)", "fast rect", "layer fast", "layer skia", "text", "clip"];
thread_local! { pub static LOOSE: std::cell::Cell<bool> = std::cell::Cell::new(false); }
/// Below full internal resolution, rectangle edges may snap to whole pixels (sub-pixel edge error only).
pub fn set_loose(v: bool) { LOOSE.with(|l| l.set(v)); }
pub fn prof_add(i: usize, t0: std::time::Instant) { PROF.with(|p| { let mut p = p.borrow_mut(); p[i].0 += t0.elapsed().as_nanos() as u64; p[i].1 += 1; }); }

pub const TAU: f32 = std::f32::consts::TAU;
pub const PI: f32 = std::f32::consts::PI;

// ---------------------------------------------------------------- colours / styles
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub f32, pub f32, pub f32, pub f32); // 0..255, 0..255, 0..255, 0..1

pub fn parse_color(s: &str) -> Rgba {
    let s = s.trim();
    if let Some(h) = s.strip_prefix('#') {
        let v = |i: usize, n: usize| u8::from_str_radix(&h[i..i + n], 16).unwrap_or(0) as f32;
        return match h.len() {
            3 => Rgba(v(0, 1) * 17.0, v(1, 1) * 17.0, v(2, 1) * 17.0, 1.0),
            6 => Rgba(v(0, 2), v(2, 2), v(4, 2), 1.0),
            8 => Rgba(v(0, 2), v(2, 2), v(4, 2), v(6, 2) / 255.0),
            _ => Rgba(255.0, 0.0, 255.0, 1.0),
        };
    }
    if let (Some(a), Some(b)) = (s.find('('), s.rfind(')')) {
        let nums: Vec<f32> = s[a + 1..b].split(',').map(|p| p.trim().parse::<f32>().unwrap_or(0.0)).collect();
        if nums.len() >= 3 {
            return Rgba(nums[0], nums[1], nums[2], if nums.len() > 3 { nums[3] } else { 1.0 });
        }
    }
    match s {
        "white" => Rgba(255.0, 255.0, 255.0, 1.0),
        "black" => Rgba(0.0, 0.0, 0.0, 1.0),
        "transparent" => Rgba(0.0, 0.0, 0.0, 0.0),
        _ => Rgba(255.0, 0.0, 255.0, 1.0),
    }
}

#[derive(Clone, Debug)]
pub enum GradKind {
    Linear(f32, f32, f32, f32),
    Radial(f32, f32, f32, f32, f32, f32), // x0,y0,r0, x1,y1,r1
}
#[derive(Clone, Debug)]
pub struct Grad {
    pub kind: GradKind,
    pub stops: Vec<(f32, Rgba)>,
}

#[derive(Clone, Debug)]
pub enum Style {
    Color(Rgba),
    Grad(Rc<Grad>),
}
impl From<&str> for Style {
    fn from(s: &str) -> Self { Style::Color(parse_color(s)) }
}
impl From<&String> for Style {
    fn from(s: &String) -> Self { Style::Color(parse_color(s)) }
}
impl From<String> for Style {
    fn from(s: String) -> Self { Style::Color(parse_color(&s)) }
}
impl From<Rgba> for Style {
    fn from(c: Rgba) -> Self { Style::Color(c) }
}
impl From<Grad> for Style {
    fn from(g: Grad) -> Self { Style::Grad(Rc::new(g)) }
}
impl From<&Grad> for Style {
    fn from(g: &Grad) -> Self { Style::Grad(Rc::new(g.clone())) }
}

pub fn lg(x0: f32, y0: f32, x1: f32, y1: f32, stops: &[(f32, &str)]) -> Grad {
    Grad { kind: GradKind::Linear(x0, y0, x1, y1), stops: stops.iter().map(|s| (s.0, parse_color(s.1))).collect() }
}
/// Radial gradient with the same centre (like the JS `RG` helper).
pub fn rg(x: f32, y: f32, r0: f32, r1: f32, stops: &[(f32, &str)]) -> Grad {
    Grad { kind: GradKind::Radial(x, y, r0, x, y, r1), stops: stops.iter().map(|s| (s.0, parse_color(s.1))).collect() }
}
pub fn lg_s(x0: f32, y0: f32, x1: f32, y1: f32, stops: &[(f32, String)]) -> Grad {
    Grad { kind: GradKind::Linear(x0, y0, x1, y1), stops: stops.iter().map(|s| (s.0, parse_color(&s.1))).collect() }
}
pub fn rg_s(x: f32, y: f32, r0: f32, r1: f32, stops: &[(f32, String)]) -> Grad {
    Grad { kind: GradKind::Radial(x, y, r0, x, y, r1), stops: stops.iter().map(|s| (s.0, parse_color(&s.1))).collect() }
}
pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> String { format!("rgba({},{},{},{})", r as i32, g as i32, b as i32, a) }

// ---------------------------------------------------------------- path
#[derive(Clone, Copy, Debug)]
pub enum Seg {
    M(f32, f32),
    L(f32, f32),
    Q(f32, f32, f32, f32),
    C(f32, f32, f32, f32, f32, f32),
    Z,
}

#[derive(Clone, Default, Debug)]
pub struct Path {
    pub segs: Vec<Seg>,
    cur: (f32, f32),
    start: (f32, f32),
    open: bool,      // a subpath is active (a point has been placed since the last close)
    after_close: bool,
}

impl Path {
    pub fn new() -> Path { Path::default() }
    pub fn clear(&mut self) { *self = Path::default(); }
    pub fn is_empty(&self) -> bool { self.segs.is_empty() }
    fn ensure(&mut self, x: f32, y: f32) {
        if self.after_close {
            self.segs.push(Seg::M(self.start.0, self.start.1));
            self.after_close = false;
            self.open = true;
        } else if !self.open {
            self.segs.push(Seg::M(x, y));
            self.cur = (x, y);
            self.start = (x, y);
            self.open = true;
        }
    }
    pub fn move_to(&mut self, x: f32, y: f32) {
        self.segs.push(Seg::M(x, y));
        self.cur = (x, y);
        self.start = (x, y);
        self.open = true;
        self.after_close = false;
    }
    pub fn line_to(&mut self, x: f32, y: f32) {
        if !self.open && !self.after_close { self.move_to(x, y); return; }
        self.ensure(x, y);
        self.segs.push(Seg::L(x, y));
        self.cur = (x, y);
    }
    pub fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        if !self.open && !self.after_close { self.move_to(cx, cy); }
        self.ensure(cx, cy);
        self.segs.push(Seg::Q(cx, cy, x, y));
        self.cur = (x, y);
    }
    pub fn bezier_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) {
        if !self.open && !self.after_close { self.move_to(c1x, c1y); }
        self.ensure(c1x, c1y);
        self.segs.push(Seg::C(c1x, c1y, c2x, c2y, x, y));
        self.cur = (x, y);
    }
    pub fn close(&mut self) {
        if self.open {
            self.segs.push(Seg::Z);
            self.cur = self.start;
            self.open = false;
            self.after_close = true;
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.move_to(x, y);
        self.line_to(x + w, y);
        self.line_to(x + w, y + h);
        self.line_to(x, y + h);
        self.close();
        // after rect() the current point is (x,y) in a fresh subpath
        self.after_close = false;
        self.open = false;
        self.cur = (x, y);
    }
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, a0: f32, a1: f32, ccw: bool) {
        let mut d = a1 - a0;
        if !ccw {
            if d >= TAU { d = TAU } else { d = d.rem_euclid(TAU); if d == 0.0 && a1 != a0 { d = 0.0 } }
        } else if d <= -TAU {
            d = -TAU
        } else {
            d = -((-d).rem_euclid(TAU));
        }
        let (sr, cr) = rot.sin_cos();
        let pt = |th: f32| -> (f32, f32) {
            let (s, c) = th.sin_cos();
            (cx + rx * c * cr - ry * s * sr, cy + rx * c * sr + ry * s * cr)
        };
        let dv = |th: f32| -> (f32, f32) {
            let (s, c) = th.sin_cos();
            (-rx * s * cr - ry * c * sr, -rx * s * sr + ry * c * cr)
        };
        let p = pt(a0);
        if self.open || self.after_close { self.line_to(p.0, p.1); } else { self.move_to(p.0, p.1); }
        let n = ((d.abs() / (PI / 2.0)).ceil() as i32).max(1);
        let dl = d / n as f32;
        let k = 4.0 / 3.0 * (dl / 4.0).tan();
        for i in 0..n {
            let t0 = a0 + dl * i as f32;
            let t1 = t0 + dl;
            let (p0, p1, d0, d1) = (pt(t0), pt(t1), dv(t0), dv(t1));
            self.segs.push(Seg::C(p0.0 + k * d0.0, p0.1 + k * d0.1, p1.0 - k * d1.0, p1.1 - k * d1.1, p1.0, p1.1));
            self.cur = p1;
        }
    }
    pub fn arc(&mut self, x: f32, y: f32, r: f32, a0: f32, a1: f32, ccw: bool) { self.ellipse(x, y, r, r, 0.0, a0, a1, ccw) }
    pub fn arc_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, r: f32) {
        if !self.open && !self.after_close { self.move_to(x1, y1); }
        self.ensure(x1, y1);
        let (x0, y0) = self.cur;
        let (v0x, v0y) = (x0 - x1, y0 - y1);
        let (v1x, v1y) = (x2 - x1, y2 - y1);
        let l0 = (v0x * v0x + v0y * v0y).sqrt();
        let l1 = (v1x * v1x + v1y * v1y).sqrt();
        if l0 < 1e-6 || l1 < 1e-6 || r == 0.0 { self.line_to(x1, y1); return; }
        let (ux, uy, vx, vy) = (v0x / l0, v0y / l0, v1x / l1, v1y / l1);
        let cross = ux * vy - uy * vx;
        let dot = ux * vx + uy * vy;
        if cross.abs() < 1e-6 { self.line_to(x1, y1); return; }
        let ang = dot.clamp(-1.0, 1.0).acos(); // angle between the two rays
        let dist = r / (ang / 2.0).tan();
        let t0 = (x1 + ux * dist, y1 + uy * dist);
        let t1 = (x1 + vx * dist, y1 + vy * dist);
        let (bx, by) = (ux + vx, uy + vy);
        let bl = (bx * bx + by * by).sqrt();
        let cd = r / (ang / 2.0).sin();
        let c = (x1 + bx / bl * cd, y1 + by / bl * cd);
        self.line_to(t0.0, t0.1);
        let a0 = (t0.1 - c.1).atan2(t0.0 - c.0);
        let a1 = (t1.1 - c.1).atan2(t1.0 - c.0);
        let mut d = a1 - a0;
        while d > PI { d -= TAU }
        while d < -PI { d += TAU }
        self.ellipse(c.0, c.1, r, r, 0.0, a0, a0 + d, d < 0.0);
        self.line_to(t1.0, t1.1);
    }
    pub fn add_path(&mut self, o: &Path) {
        self.segs.extend_from_slice(&o.segs);
        self.cur = o.cur;
        self.start = o.start;
        self.open = o.open;
        self.after_close = o.after_close;
    }
    fn to_sk(&self) -> Option<sk::Path> {
        let mut pb = sk::PathBuilder::new();
        for s in &self.segs {
            match *s {
                Seg::M(x, y) => pb.move_to(x, y),
                Seg::L(x, y) => pb.line_to(x, y),
                Seg::Q(a, b, x, y) => pb.quad_to(a, b, x, y),
                Seg::C(a, b, c, d, x, y) => pb.cubic_to(a, b, c, d, x, y),
                Seg::Z => pb.close(),
            }
        }
        pb.finish()
    }
}

// ---------------------------------------------------------------- canvas
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Comp { Over, Lighter, Atop }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cap { Butt, Round }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align { Left, Center }

#[derive(Clone)]
struct State {
    tf: sk::Transform,
    fill: Style,
    stroke: Style,
    alpha: f32,
    comp: Comp,
    lw: f32,
    cap: Cap,
    round_join: bool,
    dash: Vec<f32>,
    dash_off: f32,
    clip: Option<Rc<sk::Mask>>,
    font_px: f32,
    align: Align,
}

pub struct Canvas {
    pub pm: sk::Pixmap,
    base: sk::Transform,
    base_inv: sk::Transform,
    st: State,
    stack: Vec<State>,
    p: Path,
}

/// A finished static picture: only the non-transparent box is kept.
pub struct Layer {
    pub pm: Option<sk::Pixmap>,
    pub ox: i32,
    pub oy: i32,
}

fn sk_color(c: Rgba, a: f32) -> sk::Color {
    sk::Color::from_rgba(
        (c.0 / 255.0).clamp(0.0, 1.0),
        (c.1 / 255.0).clamp(0.0, 1.0),
        (c.2 / 255.0).clamp(0.0, 1.0),
        (c.3 * a).clamp(0.0, 1.0),
    )
    .unwrap_or(sk::Color::TRANSPARENT)
}

fn blend(c: Comp) -> sk::BlendMode {
    match c {
        Comp::Over => sk::BlendMode::SourceOver,
        Comp::Lighter => sk::BlendMode::Plus,
        Comp::Atop => sk::BlendMode::SourceAtop,
    }
}

impl Canvas {
    pub fn new(w: u32, h: u32, base: sk::Transform) -> Canvas {
        let pm = sk::Pixmap::new(w.max(1), h.max(1)).unwrap();
        let st = State {
            tf: base,
            fill: Style::Color(Rgba(0.0, 0.0, 0.0, 1.0)),
            stroke: Style::Color(Rgba(0.0, 0.0, 0.0, 1.0)),
            alpha: 1.0,
            comp: Comp::Over,
            lw: 1.0,
            cap: Cap::Butt,
            round_join: false,
            dash: vec![],
            dash_off: 0.0,
            clip: None,
            font_px: 10.0,
            align: Align::Left,
        };
        Canvas { pm, base, base_inv: base.invert().unwrap_or(sk::Transform::identity()), st, stack: vec![], p: Path::new() }
    }
    pub fn blit_px(&mut self, pm: &sk::Pixmap, x: i32, y: i32) { Self::blit_fast(&mut self.pm, pm, x, y, 256); }
    pub fn copy_from(&mut self, o: &Canvas) { self.pm.data_mut().copy_from_slice(o.pm.data()); }
    pub fn size(&self) -> (u32, u32) { (self.pm.width(), self.pm.height()) }
    pub fn clear(&mut self) { self.pm.fill(sk::Color::TRANSPARENT); }
    /// Reset transform/state to the start-of-frame state (like `setTransform(q,0,0,q,0,0)` + defaults).
    pub fn reset(&mut self) {
        let (w, h) = self.size();
        let n = Canvas::new(w, h, self.base);
        self.st = n.st;
        self.stack.clear();
        self.p.clear();
    }
    pub fn base(&self) -> sk::Transform { self.base }

    // ---- state
    pub fn save(&mut self) { self.stack.push(self.st.clone()); }
    pub fn restore(&mut self) { if let Some(s) = self.stack.pop() { self.st = s; } }
    pub fn translate(&mut self, x: f32, y: f32) { self.st.tf = self.st.tf.pre_translate(x, y); }
    pub fn scale(&mut self, x: f32, y: f32) { self.st.tf = self.st.tf.pre_scale(x, y); }
    pub fn rotate(&mut self, a: f32) {
        let (s, c) = a.sin_cos();
        self.st.tf = self.st.tf.pre_concat(sk::Transform::from_row(c, s, -s, c, 0.0, 0.0));
    }
    pub fn transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.st.tf = self.st.tf.pre_concat(sk::Transform::from_row(a, b, c, d, e, f));
    }
    pub fn fs<S: Into<Style>>(&mut self, s: S) { self.st.fill = s.into(); }
    pub fn ss<S: Into<Style>>(&mut self, s: S) { self.st.stroke = s.into(); }
    pub fn alpha(&mut self, a: f32) { self.st.alpha = a; }
    pub fn get_alpha(&self) -> f32 { self.st.alpha }
    pub fn comp(&mut self, c: Comp) { self.st.comp = c; }
    pub fn lw(&mut self, w: f32) { self.st.lw = w; }
    pub fn cap(&mut self, c: Cap) { self.st.cap = c; }
    pub fn round_join(&mut self, r: bool) { self.st.round_join = r; }
    pub fn dash(&mut self, d: &[f32]) { self.st.dash = d.to_vec(); }
    pub fn dash_off(&mut self, o: f32) { self.st.dash_off = o; }
    pub fn font(&mut self, px: f32) { self.st.font_px = px; }
    pub fn align(&mut self, a: Align) { self.st.align = a; }

    // ---- path
    pub fn begin(&mut self) { self.p.clear(); }
    pub fn mt(&mut self, x: f32, y: f32) { self.p.move_to(x, y) }
    pub fn lt(&mut self, x: f32, y: f32) { self.p.line_to(x, y) }
    pub fn qt(&mut self, cx: f32, cy: f32, x: f32, y: f32) { self.p.quad_to(cx, cy, x, y) }
    pub fn bt(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) { self.p.bezier_to(a, b, c, d, x, y) }
    pub fn arc(&mut self, x: f32, y: f32, r: f32, a0: f32, a1: f32) { self.p.arc(x, y, r, a0, a1, false) }
    pub fn arc_ccw(&mut self, x: f32, y: f32, r: f32, a0: f32, a1: f32) { self.p.arc(x, y, r, a0, a1, true) }
    pub fn arc_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, r: f32) { self.p.arc_to(x1, y1, x2, y2, r) }
    pub fn ell(&mut self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, a0: f32, a1: f32) { self.p.ellipse(x, y, rx, ry, rot, a0, a1, false) }
    pub fn ell_ccw(&mut self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, a0: f32, a1: f32, ccw: bool) { self.p.ellipse(x, y, rx, ry, rot, a0, a1, ccw) }
    /// full ellipse
    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, rot: f32) { self.p.ellipse(x, y, rx, ry, rot, 0.0, TAU, false) }
    pub fn circle(&mut self, x: f32, y: f32, r: f32) { self.p.arc(x, y, r, 0.0, TAU, false) }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) { self.p.rect(x, y, w, h) }
    pub fn close(&mut self) { self.p.close() }
    /// the JS `rr()` helper: rounded rect path (begins a new path)
    pub fn rr(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        self.begin();
        self.mt(x + r, y);
        self.arc_to(x + w, y, x + w, y + h, r);
        self.arc_to(x + w, y + h, x, y + h, r);
        self.arc_to(x, y + h, x, y, r);
        self.arc_to(x, y, x + w, y, r);
        self.close();
    }
    pub fn path_ref(&self) -> &Path { &self.p }

    // ---- painting
    fn paint(&self, style: &Style) -> Option<sk::Paint<'static>> {
        let mut p = sk::Paint::default();
        p.anti_alias = true;
        p.blend_mode = blend(self.st.comp);
        let a = self.st.alpha;
        match style {
            Style::Color(c) => p.set_color(sk_color(*c, a)),
            Style::Grad(g) => {
                let stops: Vec<sk::GradientStop> = g.stops.iter().map(|(o, c)| sk::GradientStop::new(o.clamp(0.0, 1.0), sk_color(*c, a))).collect();
                let sh = match g.kind {
                    GradKind::Linear(x0, y0, x1, y1) => sk::LinearGradient::new(
                        sk::Point::from_xy(x0, y0), sk::Point::from_xy(x1, y1), stops, sk::SpreadMode::Pad, sk::Transform::identity()),
                    GradKind::Radial(x0, y0, r0, x1, y1, r1) => sk::RadialGradient::new(
                        sk::Point::from_xy(x0, y0), r0, sk::Point::from_xy(x1, y1), r1, stops, sk::SpreadMode::Pad, sk::Transform::identity()),
                };
                p.shader = sh?;
            }
        }
        Some(p)
    }
    fn mask(&self) -> Option<&sk::Mask> { self.st.clip.as_deref() }

    fn fill_sk(&mut self, path: &sk::Path, rule: sk::FillRule) {
        let style = self.st.fill.clone();
        if let Some(p) = self.paint(&style) {
            let tf = self.st.tf;
            let m = self.st.clip.clone();
            let t0 = std::time::Instant::now();
            self.pm.fill_path(path, &p, rule, tf, m.as_deref());
            prof_add(0, t0);
        }
    }
    pub fn fill(&mut self) {
        if let Some(path) = self.p.to_sk() { self.fill_sk(&path, sk::FillRule::Winding); }
    }
    pub fn fill_path(&mut self, p: &Path) {
        if let Some(path) = p.to_sk() { self.fill_sk(&path, sk::FillRule::Winding); }
    }
    fn stroke_def(&self) -> sk::Stroke {
        let mut s = sk::Stroke::default();
        s.width = self.st.lw;
        s.line_cap = match self.st.cap { Cap::Butt => sk::LineCap::Butt, Cap::Round => sk::LineCap::Round };
        s.line_join = if self.st.round_join { sk::LineJoin::Round } else { sk::LineJoin::Miter };
        s.miter_limit = 10.0;
        if self.st.dash.len() >= 2 {
            let mut d = self.st.dash.clone();
            if d.len() % 2 == 1 { let c = d.clone(); d.extend(c); }
            let tot: f32 = d.iter().sum();
            if tot > 0.0 && d.iter().all(|v| *v >= 0.0) {
                let off = self.st.dash_off.rem_euclid(tot);
                s.dash = sk::StrokeDash::new(d, off);
            }
        }
        s
    }
    fn stroke_sk(&mut self, path: &sk::Path) {
        let style = self.st.stroke.clone();
        if let Some(p) = self.paint(&style) {
            let st = self.stroke_def();
            let tf = self.st.tf;
            let m = self.st.clip.clone();
            let t0 = std::time::Instant::now();
            self.pm.stroke_path(path, &p, &st, tf, m.as_deref());
            prof_add(1, t0);
            if std::env::var_os("ALX_PROF2").is_some() { let us = t0.elapsed().as_micros(); if us > 400 { eprintln!("slow stroke {}us lw={} dash={} segs={} cap={:?}", us, st.width, self.st.dash.len(), path.len(), self.st.cap); } }
        }
    }
    pub fn stroke(&mut self) {
        if let Some(path) = self.p.to_sk() { self.stroke_sk(&path); }
    }
    pub fn stroke_path(&mut self, p: &Path) {
        if let Some(path) = p.to_sk() { self.stroke_sk(&path); }
    }
    /// Fast path for axis-aligned, pixel-aligned rectangles with a flat colour or vertical gradient.
    fn fast_rect(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        if self.st.clip.is_some() { return false; }
        let tf = self.st.tf;
        if tf.kx != 0.0 || tf.ky != 0.0 || tf.sx <= 0.0 || tf.sy <= 0.0 { return false; }
        let (dx0, dy0, dx1, dy1) = (x * tf.sx + tf.tx, y * tf.sy + tf.ty, (x + w) * tf.sx + tf.tx, (y + h) * tf.sy + tf.ty);
        let tol = if LOOSE.with(|l| l.get()) { 0.5 } else { 0.02 };
        let near = |v: f32| (v - v.round()).abs() < tol;
        if !(near(dx0) && near(dy0) && near(dx1) && near(dy1)) { return false; }
        let (pw, ph) = (self.pm.width() as i32, self.pm.height() as i32);
        let (x0, x1) = ((dx0.round() as i32).max(0), (dx1.round() as i32).min(pw));
        let (y0, y1) = ((dy0.round() as i32).max(0), (dy1.round() as i32).min(ph));
        if x0 >= x1 || y0 >= y1 { return true; }
        let comp = self.st.comp;
        let alpha = self.st.alpha;
        if let Style::Grad(g) = &self.st.fill {
            if let GradKind::Radial(gx0, gy0, r0, gx1, gy1, r1) = g.kind {
                if comp == Comp::Lighter && gx0 == gx1 && gy0 == gy1 && r1 > 4.0 {
                    let g = g.clone();
                    return self.radial_add(&g, (gx0, gy0, r0, r1), (x0, y0, x1, y1));
                }
                return false;
            }
        }
        let stride = pw as usize * 4;
        let (c0, c1) = (x0 as usize * 4, x1 as usize * 4);
        let data = self.pm.data_mut();
        match &self.st.fill {
            Style::Color(c) => {
                let col = fast::premul_u8(*c, alpha);
                for yy in y0..y1 { let o = yy as usize * stride; fast::span_const(&mut data[o + c0..o + c1], col, comp); }
                true
            }
            Style::Grad(g) => {
                if matches!(g.kind, GradKind::Radial(..)) { return false; }
                let Some((gy0, gy1)) = fast::vertical(g) else { return false };
                for yy in y0..y1 {
                    let uy = ((yy as f32 + 0.5) - tf.ty) / tf.sy;
                    let t = ((uy - gy0) / (gy1 - gy0)).clamp(0.0, 1.0);
                    let col = fast::premul_u8(fast::eval_stops(&g.stops, t), alpha);
                    let o = yy as usize * stride;
                    fast::span_const(&mut data[o + c0..o + c1], col, comp);
                }
                true
            }
        }
    }
    pub fn fr(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let t0 = std::time::Instant::now();
        if self.fast_rect(x, y, w, h) { prof_add(3, t0); return; }
        if let Some(r) = sk::Rect::from_xywh(x, y, w, h) {
            let style = self.st.fill.clone();
            if let Some(p) = self.paint(&style) {
                let tf = self.st.tf;
                let m = self.st.clip.clone();
                let t0 = std::time::Instant::now();
                self.pm.fill_rect(r, &p, tf, m.as_deref());
                prof_add(2, t0);
            }
        }
    }
    /// Stroke a nearly horizontal polyline (sea waves). Thickness is taken vertically, which is
    /// indistinguishable for the gentle slopes used here, and is much cheaper than a general stroke.
    pub fn stroke_wave(&mut self, pts: &[(f32, f32)]) {
        let tf = self.st.tf;
        let ok = self.st.clip.is_none() && self.st.comp == Comp::Over && self.st.dash.is_empty()
            && tf.kx == 0.0 && tf.ky == 0.0 && tf.sx > 0.0 && tf.sy > 0.0 && pts.len() >= 2;
        let Style::Color(col) = self.st.stroke.clone() else { return self.stroke_wave_slow(pts) };
        if !ok { return self.stroke_wave_slow(pts); }
        let t0 = std::time::Instant::now();
        let (pw, ph) = (self.pm.width() as i32, self.pm.height() as i32);
        let half0 = self.st.lw * tf.sy * 0.5;
        let c = fast::premul_u8(col, self.st.alpha);
        let dev: Vec<(f32, f32)> = pts.iter().map(|p| (p.0 * tf.sx + tf.tx, p.1 * tf.sy + tf.ty)).collect();
        let data = self.pm.data_mut();
        let mut seg = 0usize;
        let xa = dev[0].0.max(0.0).ceil() as i32;
        let xb = (dev[dev.len() - 1].0.min(pw as f32 - 0.001)).floor() as i32;
        #[inline(always)]
        fn blend(px: &mut [u8], c: &[u8; 4], cv: u32) {
            // premultiplied source-over with coverage cv in 0..=256
            let sa = (c[3] as u32 * cv) >> 8;
            let ia = 255 - sa;
            if px[3] == 0 {
                px[0] = ((c[0] as u32 * cv) >> 8) as u8; px[1] = ((c[1] as u32 * cv) >> 8) as u8;
                px[2] = ((c[2] as u32 * cv) >> 8) as u8; px[3] = sa as u8;
                return;
            }
            let m = |d: u8| (((d as u32 * ia + 128) * 257) >> 16) as u32;
            px[0] = (((c[0] as u32 * cv) >> 8) + m(px[0])).min(255) as u8;
            px[1] = (((c[1] as u32 * cv) >> 8) + m(px[1])).min(255) as u8;
            px[2] = (((c[2] as u32 * cv) >> 8) + m(px[2])).min(255) as u8;
            px[3] = (sa + m(px[3])).min(255) as u8;
        }
        let stride = pw as usize * 4;
        let mut slope = 0.0f32; let mut half = half0; let mut seg_set = usize::MAX;
        for x in xa..=xb {
            let fx = x as f32 + 0.5;
            while seg + 2 < dev.len() && dev[seg + 1].0 < fx { seg += 1; }
            let (p0, p1) = (dev[seg], dev[seg + 1]);
            if seg_set != seg {
                let dx = p1.0 - p0.0;
                slope = if dx.abs() < 1e-6 { 0.0 } else { (p1.1 - p0.1) / dx };
                half = half0 * (1.0 + slope * slope).sqrt();
                seg_set = seg;
            }
            let y = p0.1 + slope * (fx - p0.0);
            let (top, bot) = (y - half, y + half);
            let r0 = (top.floor() as i32).max(0);
            let r1 = (bot.ceil() as i32).min(ph);
            let mut o = r0.max(0) as usize * stride + x as usize * 4;
            for r in r0..r1 {
                let cov = ((r as f32 + 1.0).min(bot) - (r as f32).max(top)).clamp(0.0, 1.0);
                if cov > 0.0 { blend(&mut data[o..o + 4], &c, (cov * 256.0) as u32); }
                o += stride;
            }
        }
        prof_add(6, t0);
    }
    /// Thin, steep line segments (rain streaks), one flat colour, drawn with simple column coverage.
    pub fn stroke_steep(&mut self, segs: &[(f32, f32, f32, f32)]) {
        let tf = self.st.tf;
        let ok = self.st.clip.is_none() && self.st.comp == Comp::Over && self.st.dash.is_empty()
            && tf.kx == 0.0 && tf.ky == 0.0 && tf.sx > 0.0 && tf.sy > 0.0;
        let Style::Color(col) = self.st.stroke.clone() else { return };
        if !ok {
            let mut p = Path::new();
            for s in segs { p.move_to(s.0, s.1); p.line_to(s.2, s.3); }
            return self.stroke_path(&p);
        }
        let t0 = std::time::Instant::now();
        let (pw, ph) = (self.pm.width() as i32, self.pm.height() as i32);
        let half0 = self.st.lw * tf.sx * 0.5;
        let c = fast::premul_u8(col, self.st.alpha);
        let data = self.pm.data_mut();
        for s in segs {
            let (mut x0, mut y0, mut x1, mut y1) = (s.0 * tf.sx + tf.tx, s.1 * tf.sy + tf.ty, s.2 * tf.sx + tf.tx, s.3 * tf.sy + tf.ty);
            if y0 > y1 { std::mem::swap(&mut x0, &mut x1); std::mem::swap(&mut y0, &mut y1); }
            let dy = y1 - y0;
            if dy < 0.5 { continue; }
            let sl = (x1 - x0) / dy;
            let half = half0 * (1.0 + sl * sl).sqrt();
            let ra = (y0.floor() as i32).max(0);
            let rb = (y1.ceil() as i32).min(ph);
            for r in ra..rb {
                let rc = r as f32 + 0.5;
                if rc < y0 || rc > y1 { continue; }
                let xc = x0 + sl * (rc - y0);
                let (l, rr) = (xc - half, xc + half);
                let xa = (l.floor() as i32).max(0);
                let xb = (rr.ceil() as i32).min(pw);
                for x in xa..xb {
                    let cov = ((x as f32 + 1.0).min(rr) - (x as f32).max(l)).clamp(0.0, 1.0);
                    if cov <= 0.0 { continue; }
                    let o = (r as usize * pw as usize + x as usize) * 4;
                    let cv = (cov * 256.0) as u32;
                    let sa = (c[3] as u32 * cv) >> 8;
                    let ia = 255 - sa;
                    let px = &mut data[o..o + 4];
                    px[0] = (((c[0] as u32 * cv) >> 8) + ((px[0] as u32 * ia + 127) / 255)).min(255) as u8;
                    px[1] = (((c[1] as u32 * cv) >> 8) + ((px[1] as u32 * ia + 127) / 255)).min(255) as u8;
                    px[2] = (((c[2] as u32 * cv) >> 8) + ((px[2] as u32 * ia + 127) / 255)).min(255) as u8;
                    px[3] = (sa + ((px[3] as u32 * ia + 127) / 255)).min(255) as u8;
                }
            }
        }
        prof_add(6, t0);
    }
    fn stroke_wave_slow(&mut self, pts: &[(f32, f32)]) {
        let mut p = Path::new();
        for (i, q) in pts.iter().enumerate() { if i == 0 { p.move_to(q.0, q.1) } else { p.line_to(q.0, q.1) } }
        self.stroke_path(&p);
    }
    fn radial_add(&mut self, g: &Grad, (gx, gy, r0, r1): (f32, f32, f32, f32), (rx0, ry0, rx1, ry1): (i32, i32, i32, i32)) -> bool {
        let tf = self.st.tf;
        let (rxd, ryd) = ((r1 * tf.sx).ceil() as i32, (r1 * tf.sy).ceil() as i32);
        if rxd < 2 || ryd < 1 || rxd > 1400 || ryd > 1400 { return false; }
        let mut h: u64 = 1469598103934665603;
        let mut mix = |v: u32| { h ^= v as u64; h = h.wrapping_mul(1099511628211); };
        for (o, c) in &g.stops { mix(o.to_bits()); mix(c.0.to_bits()); mix(c.1.to_bits()); mix(c.2.to_bits()); mix(c.3.to_bits()); }
        mix(r0.to_bits()); mix(r1.to_bits()); mix(tf.sx.to_bits()); mix(tf.sy.to_bits());
        thread_local! { static SPR: std::cell::RefCell<std::collections::HashMap<u64, Rc<sk::Pixmap>>> = Default::default(); }
        let spr = SPR.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() > 300 { m.clear(); }
            m.entry(h).or_insert_with(|| {
                let mut cv = Canvas::new(rxd as u32 * 2, ryd as u32 * 2, sk::Transform::from_row(tf.sx, 0.0, 0.0, tf.sy, rxd as f32, ryd as f32));
                cv.fs(Grad { kind: GradKind::Radial(0.0, 0.0, r0, 0.0, 0.0, r1), stops: g.stops.clone() });
                cv.fr(-r1 - 1.0, -r1 - 1.0, r1 * 2.0 + 2.0, r1 * 2.0 + 2.0);
                Rc::new(cv.pm)
            }).clone()
        });
        let (cx, cy) = ((gx * tf.sx + tf.tx).round() as i32, (gy * tf.sy + tf.ty).round() as i32);
        let o = (self.st.alpha.clamp(0.0, 1.0) * 256.0 + 0.5) as u32;
        let (dw, dh) = (self.pm.width() as i32, self.pm.height() as i32);
        let (ox, oy) = (cx - rxd, cy - ryd);
        let (sw, sh) = (spr.width() as i32, spr.height() as i32);
        let (x0, x1) = (ox.max(0).max(rx0), (ox + sw).min(dw).min(rx1));
        let (y0, y1) = (oy.max(0).max(ry0), (oy + sh).min(dh).min(ry1));
        if x0 < x1 && y0 < y1 {
            let (ds, ss) = (dw as usize * 4, sw as usize * 4);
            let n = (x1 - x0) as usize * 4;
            let sdata = spr.data();
            let ddata = self.pm.data_mut();
            for yy in y0..y1 {
                let d = yy as usize * ds + x0 as usize * 4;
                let s = (yy - oy) as usize * ss + (x0 - ox) as usize * 4;
                fast::span_add(&mut ddata[d..d + n], &sdata[s..s + n], o);
            }
        }
        true
    }
    /// Additive radial glow drawn from a cached sprite. Returns false when the fast path does not apply.
    pub fn glow_fast(&mut self, x: f32, y: f32, r: f32, col: (f32, f32, f32), a: f32) -> bool {
        let tf = self.st.tf;
        if self.st.comp != Comp::Lighter || self.st.clip.is_some() || tf.kx != 0.0 || tf.ky != 0.0 || (tf.sx - tf.sy).abs() > 1e-4 || tf.sx <= 0.0 { return false; }
        let dr = (r * tf.sx).round() as i32;
        if dr < 2 || dr > 1200 { return false; }
        let key = (dr, col.0 as u8, col.1 as u8, col.2 as u8, (a * 100.0).round() as i32);
        thread_local! { static SPR: std::cell::RefCell<std::collections::HashMap<(i32, u8, u8, u8, i32), Rc<sk::Pixmap>>> = Default::default(); }
        let spr = SPR.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() > 400 { m.clear(); }
            m.entry(key).or_insert_with(|| {
                let d = (dr * 2) as u32;
                let mut cv = Canvas::new(d, d, sk::Transform::identity());
                let aa = key.4 as f32 / 100.0;
                let (cr, cg, cb) = (col.0, col.1, col.2);
                cv.fs(Grad { kind: GradKind::Radial(dr as f32, dr as f32, 1.0, dr as f32, dr as f32, dr as f32),
                    stops: vec![(0.0, Rgba(cr, cg, cb, aa)), (0.35, Rgba(cr, cg, cb, aa * 0.3)), (1.0, Rgba(cr, cg, cb, 0.0))] });
                cv.fr(0.0, 0.0, d as f32, d as f32);
                Rc::new(cv.pm)
            }).clone()
        });
        let (cx, cy) = ((x * tf.sx + tf.tx).round() as i32, (y * tf.sy + tf.ty).round() as i32);
        let o = (self.st.alpha.clamp(0.0, 1.0) * 256.0 + 0.5) as u32;
        let t0 = std::time::Instant::now();
        let (dw, dh) = (self.pm.width() as i32, self.pm.height() as i32);
        let (ox, oy) = (cx - dr, cy - dr);
        let sw = spr.width() as i32;
        let (x0, x1) = (ox.max(0), (ox + sw).min(dw));
        let (y0, y1) = (oy.max(0), (oy + sw).min(dh));
        if x0 < x1 && y0 < y1 {
            let (ds, ss) = (dw as usize * 4, sw as usize * 4);
            let n = (x1 - x0) as usize * 4;
            let sdata = spr.data();
            let ddata = self.pm.data_mut();
            for yy in y0..y1 {
                let d = yy as usize * ds + x0 as usize * 4;
                let s = (yy - oy) as usize * ss + (x0 - ox) as usize * 4;
                fast::span_add(&mut ddata[d..d + n], &sdata[s..s + n], o);
            }
        }
        prof_add(7, t0);
        true
    }
    pub fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let mut p = Path::new();
        p.rect(x, y, w, h);
        self.stroke_path(&p);
    }
    pub fn clip(&mut self) { let p = self.p.clone(); self.clip_path(&p, false); }
    pub fn clip_path(&mut self, p: &Path, evenodd: bool) {
        let rule = if evenodd { sk::FillRule::EvenOdd } else { sk::FillRule::Winding };
        let Some(path) = p.to_sk() else {
            // an empty clip region clips everything
            let (w, h) = self.size();
            self.st.clip = sk::Mask::new(w, h).map(Rc::new);
            return;
        };
        let tf = self.st.tf;
        match self.st.clip.take() {
            Some(mut m) => {
                Rc::make_mut(&mut m).intersect_path(&path, rule, true, tf);
                self.st.clip = Some(m);
            }
            None => {
                let (w, h) = self.size();
                if let Some(mut m) = sk::Mask::new(w, h) {
                    m.fill_path(&path, rule, true, tf);
                    self.st.clip = Some(Rc::new(m));
                }
            }
        }
    }

    // ---- images
    pub fn snapshot(&self) -> Layer { Layer { pm: Some(self.pm.clone()), ox: 0, oy: 0 } }
    /// Draw a finished layer, mapped like `drawImage(layer,0,0,W,H)` under the current transform.
    pub fn layer(&mut self, l: &Layer) {
        let Some(pm) = &l.pm else { return };
        if self.st.comp == Comp::Over && self.st.clip.is_none() && self.st.tf == self.base {
            let o = (self.st.alpha.clamp(0.0, 1.0) * 256.0 + 0.5) as u32;
            let t0 = std::time::Instant::now();
            Self::blit_fast(&mut self.pm, pm, l.ox, l.oy, o);
            prof_add(4, t0);
            return;
        }
        let mut pp = sk::PixmapPaint::default();
        pp.opacity = self.st.alpha;
        pp.blend_mode = blend(self.st.comp);
        let tf = if self.st.tf == self.base { sk::Transform::identity() } else {
            pp.quality = sk::FilterQuality::Bilinear;
            self.st.tf.pre_concat(self.base_inv)
        };
        let m = self.st.clip.clone();
        let t0 = std::time::Instant::now();
        self.pm.draw_pixmap(l.ox, l.oy, pm.as_ref(), &pp, tf, m.as_deref());
        prof_add(5, t0);
    }
    /// Cropped copy of the non-transparent box, leaving the canvas intact.
    pub fn snapshot_crop(&self) -> Layer { self.crop() }
    pub fn into_layer(self) -> Layer { self.crop() }
    fn crop(&self) -> Layer { self.crop_rows(0, self.pm.height() as usize) }
    /// Like `crop`, scanning only rows r0..r1.
    fn crop_rows(&self, r0: usize, r1: usize) -> Layer {
        let (w, h) = (self.pm.width() as usize, self.pm.height() as usize);
        let d = self.pm.data();
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0usize, 0usize);
        for y in r0..r1.min(h) {
            let row = &d[y * w * 4..(y + 1) * w * 4];
            let mut first = None;
            let mut last = 0;
            for x in 0..w {
                if row[x * 4 + 3] != 0 { if first.is_none() { first = Some(x); } last = x; }
            }
            if let Some(f) = first {
                if y < y0 { y0 = y; }
                y1 = y;
                if f < x0 { x0 = f; }
                if last > x1 { x1 = last; }
            }
        }
        if x0 > x1 || y0 > y1 { return Layer { pm: None, ox: 0, oy: 0 }; }
        let r = sk::IntRect::from_xywh(x0 as i32, y0 as i32, (x1 - x0 + 1) as u32, (y1 - y0 + 1) as u32).unwrap();
        Layer { pm: self.pm.clone_rect(r), ox: x0 as i32, oy: y0 as i32 }
    }
    /// Copy another canvas's pixels on top (same size, identity), used to composite the scene canvas.
    pub fn blit_canvas(&mut self, o: &Canvas) {
        Self::blit_fast(&mut self.pm, &o.pm, 0, 0, 256);
    }
    fn blit_fast(dst: &mut sk::Pixmap, src: &sk::Pixmap, ox: i32, oy: i32, opacity: u32) {
        let (dw, dh) = (dst.width() as i32, dst.height() as i32);
        let (sw, sh) = (src.width() as i32, src.height() as i32);
        let (x0, x1) = (ox.max(0), (ox + sw).min(dw));
        let (y0, y1) = (oy.max(0), (oy + sh).min(dh));
        if x0 >= x1 || y0 >= y1 { return; }
        let (ds, ss) = (dw as usize * 4, sw as usize * 4);
        let n = (x1 - x0) as usize * 4;
        let sdata = src.data();
        let ddata = dst.data_mut();
        for y in y0..y1 {
            let d = y as usize * ds + x0 as usize * 4;
            let s = (y - oy) as usize * ss + (x0 - ox) as usize * 4;
            fast::span_over(&mut ddata[d..d + n], &sdata[s..s + n], opacity);
        }
    }

    // ---- text (outline glyphs, system sans bold)
    pub fn fill_text(&mut self, s: &str, x: f32, y: f32) {
        let Some(f) = crate::font::get() else { return };
        let px = self.st.font_px;
        let mut w = 0.0;
        for ch in s.chars() { w += f.advance(ch) * px; }
        let mut cx = match self.st.align { Align::Left => x, Align::Center => x - w / 2.0 };
        // baseline 'middle': shift so the em box is centred (approx.)
        let by = y + px * 0.35;
        let style = self.st.fill.clone();
        let Some(p) = self.paint(&style) else { return };
        for ch in s.chars() {
            if let Some(path) = f.glyph_path(ch, px, cx, by) {
                let tf = self.st.tf;
                let m = self.st.clip.clone();
                self.pm.fill_path(&path, &p, sk::FillRule::Winding, tf, m.as_deref());
            }
            cx += f.advance(ch) * px;
        }
    }
}

/// Slowly moving content that is redrawn only every `period` seconds into a cropped layer and
/// blitted in between (waves, palm sway). Keeps motion smooth while cutting the drawing work.
pub struct TimedLayer { cv: Option<Canvas>, layer: Layer, last: f32, phase: f32 }
impl TimedLayer {
    pub fn new() -> TimedLayer { TimedLayer { cv: None, layer: Layer { pm: None, ox: 0, oy: 0 }, last: -1e9, phase: 0.0 } }
    pub fn invalidate(&mut self) { self.last = -1e9; self.cv = None; }
    /// Shift the refresh phase so two caches do not refresh on the same frame.
    pub fn with_phase(mut self, ph: f32) -> TimedLayer { self.phase = ph; self }
    pub fn draw(&mut self, c: &mut Canvas, t: f32, period: f32, f: impl FnOnce(&mut Canvas)) { self.draw_rows(c, t, period, None, f) }
    /// `rows`: design-space y range that contains everything `f` draws; only those pixel rows are scanned and cleared.
    pub fn draw_rows(&mut self, c: &mut Canvas, t: f32, period: f32, rows: Option<(f32, f32)>, f: impl FnOnce(&mut Canvas)) {
        let size = c.size();
        if self.cv.as_ref().map(|v| v.size() != size || v.base() != c.base()).unwrap_or(true) { self.cv = Some(Canvas::new(size.0, size.1, c.base())); self.last = -1e9; }
        let first = self.last < -1e8;
        if first || ((t - self.phase * period).div_euclid(period) != (self.last - self.phase * period).div_euclid(period)) {
            let mut cv = self.cv.take().unwrap();
            cv.reset();
            f(&mut cv);
            let (w, h) = cv.size();
            match rows {
                Some((y0, y1)) => {
                    let b = cv.base();
                    let r0 = ((y0 * b.sy + b.ty).floor().max(0.0) as usize).min(h as usize);
                    let r1 = ((y1 * b.sy + b.ty).ceil().max(0.0) as usize).min(h as usize);
                    self.layer = cv.crop_rows(r0, r1);
                    cv.pm.data_mut()[r0 * w as usize * 4..r1 * w as usize * 4].fill(0);
                }
                None => { self.layer = cv.snapshot_crop(); cv.clear(); }
            }
            self.cv = Some(cv);
            self.last = t;
        }
        c.layer(&self.layer);
    }
}
