//! Hand-written pixel loops for the cases that dominate a frame: axis-aligned rectangles filled with a
//! flat colour or a vertical gradient, and 1:1 blits of finished layers. tiny-skia handles everything else.
//! All buffers are premultiplied RGBA8, processed one pixel per u32 with 16-bit lane tricks so the
//! compiler can vectorise (AVX2 is picked at run time).
use crate::canvas::{Comp, Grad, GradKind, Rgba};

#[inline(always)]
fn swar_mul(d: u32, ia: u32) -> u32 {
    let rb = (d & 0x00FF_00FF) * ia + 0x0080_0080;
    let rb = ((rb + ((rb >> 8) & 0x00FF_00FF)) >> 8) & 0x00FF_00FF;
    let ag = ((d >> 8) & 0x00FF_00FF) * ia + 0x0080_0080;
    let ag = ((ag + ((ag >> 8) & 0x00FF_00FF)) >> 8) & 0x00FF_00FF;
    rb | (ag << 8)
}
#[inline(always)]
fn sat_add(a: u32, b: u32) -> u32 {
    let lo = (a & 0x00FF_00FF) + (b & 0x00FF_00FF);
    let hi = ((a >> 8) & 0x00FF_00FF) + ((b >> 8) & 0x00FF_00FF);
    let lo = (lo | (((lo >> 8) & 0x0001_0001) * 255)) & 0x00FF_00FF;
    let hi = (hi | (((hi >> 8) & 0x0001_0001) * 255)) & 0x00FF_00FF;
    lo | (hi << 8)
}
#[inline(always)]
fn rd(p: &[u8]) -> u32 { u32::from_le_bytes([p[0], p[1], p[2], p[3]]) }
#[inline(always)]
fn wr(p: &mut [u8], v: u32) { p.copy_from_slice(&v.to_le_bytes()); }

#[inline(always)]
fn words_mut(row: &mut [u8]) -> Option<&mut [u32]> {
    if row.as_ptr() as usize % 4 != 0 || row.len() % 4 != 0 { return None; }
    // SAFETY: pointer is 4-aligned, length is a multiple of 4, u32 has no invalid bit patterns.
    Some(unsafe { std::slice::from_raw_parts_mut(row.as_mut_ptr() as *mut u32, row.len() / 4) })
}
#[inline(always)]
fn words(row: &[u8]) -> Option<&[u32]> {
    if row.as_ptr() as usize % 4 != 0 || row.len() % 4 != 0 { return None; }
    Some(unsafe { std::slice::from_raw_parts(row.as_ptr() as *const u32, row.len() / 4) })
}

#[inline(always)]
fn map_px(row: &mut [u8], f: impl Fn(u32) -> u32) {
    if let Some(w) = words_mut(row) { for p in w.iter_mut() { *p = f(*p); } }
    else { for px in row.chunks_exact_mut(4) { let v = rd(px); wr(px, f(v)); } }
}

#[inline(always)]
fn span_const_impl(row: &mut [u8], c: [u8; 4], comp: Comp) {
    let cs = u32::from_le_bytes(c);
    match comp {
        Comp::Over => {
            if c[3] == 255 { map_px(row, |_| cs); }
            else if c[3] != 0 { let ia = 255 - c[3] as u32; map_px(row, |d| sat_add(swar_mul(d, ia), cs)); }
        }
        Comp::Lighter => { if cs != 0 { map_px(row, |d| sat_add(d, cs)); } }
        Comp::Atop => {
            let ia = 255 - c[3] as u32;
            map_px(row, |d| {
                let da = d >> 24;
                let a = swar_mul(cs & 0x00FF_FFFF, da);
                let b = swar_mul(d & 0x00FF_FFFF, ia);
                (sat_add(a, b) & 0x00FF_FFFF) | (d & 0xFF00_0000)
            });
        }
    }
}

#[inline(always)]
fn span_over_impl(dst: &mut [u8], src: &[u8], opacity: u32) {
    let (Some(d), Some(s)) = (words_mut(dst), words(src)) else {
        for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
            let sv = if opacity >= 256 { rd(s) } else { swar_mul(rd(s), opacity.min(255)) };
            let dv = rd(d);
            wr(d, sat_add(swar_mul(dv, 255 - (sv >> 24)), sv));
        }
        return;
    };
    if opacity >= 256 {
        for (d, &sv) in d.iter_mut().zip(s.iter()) {
            *d = sat_add(swar_mul(*d, 255 - (sv >> 24)), sv);
        }
    } else {
        let o = opacity.min(255);
        for (d, &sv) in d.iter_mut().zip(s.iter()) {
            let sv = swar_mul(sv, o);
            *d = sat_add(swar_mul(*d, 255 - (sv >> 24)), sv);
        }
    }
}

pub fn premul_u8(c: Rgba, alpha: f32) -> [u8; 4] {
    let a = (c.3 * alpha).clamp(0.0, 1.0);
    [((c.0.clamp(0.0, 255.0) * a) + 0.5) as u8, ((c.1.clamp(0.0, 255.0) * a) + 0.5) as u8, ((c.2.clamp(0.0, 255.0) * a) + 0.5) as u8, (a * 255.0 + 0.5) as u8]
}

/// Evaluate a gradient colour at parameter t (stops sorted, Pad spread), non-premultiplied.
pub fn eval_stops(stops: &[(f32, Rgba)], t: f32) -> Rgba {
    let first = stops[0]; let last = stops[stops.len() - 1];
    if t <= first.0 { return first.1; }
    if t >= last.0 { return last.1; }
    for w in stops.windows(2) {
        let (a, b) = (w[0], w[1]);
        if t <= b.0 {
            let d = b.0 - a.0;
            let f = if d <= 0.0 { 1.0 } else { (t - a.0) / d };
            return Rgba(a.1.0 + (b.1.0 - a.1.0) * f, a.1.1 + (b.1.1 - a.1.1) * f, a.1.2 + (b.1.2 - a.1.2) * f, a.1.3 + (b.1.3 - a.1.3) * f);
        }
    }
    last.1
}

/// For a vertical linear gradient, returns a function of the user-space y.
pub fn vertical(g: &Grad) -> Option<(f32, f32)> {
    match g.kind {
        GradKind::Linear(x0, y0, x1, y1) if (x0 - x1).abs() < 1e-4 && (y1 - y0).abs() > 1e-4 && !g.stops.is_empty() => Some((y0, y1)),
        _ => None,
    }
}

#[inline(always)]
fn span_add_impl(dst: &mut [u8], src: &[u8], opacity: u32) {
    if let (Some(d), Some(s)) = (words_mut(dst), words(src)) {
        let o = opacity.min(255);
        if opacity >= 256 { for (d, &sv) in d.iter_mut().zip(s.iter()) { *d = sat_add(*d, sv); } }
        else { for (d, &sv) in d.iter_mut().zip(s.iter()) { *d = sat_add(*d, swar_mul(sv, o)); } }
    }
}
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn span_add_avx2(dst: &mut [u8], src: &[u8], opacity: u32) { span_add_impl(dst, src, opacity) }
/// Additive blend (canvas "lighter") of a premultiplied source row.
pub fn span_add(dst: &mut [u8], src: &[u8], opacity: u32) {
    #[cfg(target_arch = "x86_64")]
    { if std::is_x86_feature_detected!("avx2") { unsafe { return span_add_avx2(dst, src, opacity) } } }
    span_add_impl(dst, src, opacity)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn span_const_avx2(row: &mut [u8], c: [u8; 4], comp: Comp) { span_const_impl(row, c, comp) }
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn span_over_avx2(dst: &mut [u8], src: &[u8], opacity: u32) { span_over_impl(dst, src, opacity) }

/// Blend one constant premultiplied colour over a run of pixels.
pub fn span_const(row: &mut [u8], c: [u8; 4], comp: Comp) {
    #[cfg(target_arch = "x86_64")]
    { if std::is_x86_feature_detected!("avx2") { unsafe { return span_const_avx2(row, c, comp) } } }
    span_const_impl(row, c, comp)
}
/// Blend a source row over a destination row, scaled by `opacity` (0..=256 fixed point).
pub fn span_over(dst: &mut [u8], src: &[u8], opacity: u32) {
    #[cfg(target_arch = "x86_64")]
    { if std::is_x86_feature_detected!("avx2") { unsafe { return span_over_avx2(dst, src, opacity) } } }
    span_over_impl(dst, src, opacity)
}
