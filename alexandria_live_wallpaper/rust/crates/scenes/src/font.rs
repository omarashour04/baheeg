//! Bold sans-serif outlines for the few text labels (RAML STATION, tram sign, stop sign, HUD).
//! Read from the system Arial Bold at first use; when it is missing, labels are simply left out.
use std::sync::OnceLock;
use tiny_skia as sk;

pub struct Font {
    data: Vec<u8>,
}
static FONT: OnceLock<Option<Font>> = OnceLock::new();

pub fn get() -> Option<&'static Font> {
    FONT.get_or_init(|| {
        for p in ["C:\\Windows\\Fonts\\arialbd.ttf", "C:\\Windows\\Fonts\\segoeuib.ttf", "C:\\Windows\\Fonts\\arial.ttf",
                  "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"] {
            if let Ok(d) = std::fs::read(p) {
                if ttf_parser::Face::parse(&d, 0).is_ok() { return Some(Font { data: d }); }
            }
        }
        None
    }).as_ref()
}

struct Pen { pb: sk::PathBuilder, s: f32, x: f32, y: f32 }
impl ttf_parser::OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) { self.pb.move_to(self.x + x * self.s, self.y - y * self.s) }
    fn line_to(&mut self, x: f32, y: f32) { self.pb.line_to(self.x + x * self.s, self.y - y * self.s) }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) { self.pb.quad_to(self.x + a * self.s, self.y - b * self.s, self.x + x * self.s, self.y - y * self.s) }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.pb.cubic_to(self.x + a * self.s, self.y - b * self.s, self.x + c * self.s, self.y - d * self.s, self.x + x * self.s, self.y - y * self.s)
    }
    fn close(&mut self) { self.pb.close() }
}

impl Font {
    fn face(&self) -> ttf_parser::Face<'_> { ttf_parser::Face::parse(&self.data, 0).unwrap() }
    /// advance width in em units
    pub fn advance(&self, ch: char) -> f32 {
        let f = self.face();
        let upem = f.units_per_em() as f32;
        f.glyph_index(ch).and_then(|g| f.glyph_hor_advance(g)).map(|a| a as f32 / upem).unwrap_or(0.5)
    }
    pub fn glyph_path(&self, ch: char, px: f32, x: f32, y: f32) -> Option<sk::Path> {
        let f = self.face();
        let g = f.glyph_index(ch)?;
        let mut pen = Pen { pb: sk::PathBuilder::new(), s: px / f.units_per_em() as f32, x, y };
        f.outline_glyph(g, &mut pen)?;
        pen.pb.finish()
    }
}
