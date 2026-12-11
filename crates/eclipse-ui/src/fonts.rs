//! The typefaces the shell and its programs draw with: IBM Plex, smooth and proportional, never the old bitmap font. Which size is used follows the screen: a phone gets
//! the smaller faces, a tablet or monitor the next size up.
use crate::metrics::Metrics;
use metallium_gfx::typeface::{self, Face};
use metallium_gfx::{Canvas, Rect};

#[derive(Clone, Copy)]
pub struct Fonts {
    /// Small labels (small tiles, captions): 18 px line on a phone.
    pub small: &'static Face,
    /// Body text and tile names: 22 px.
    pub body: &'static Face,
    /// Headings and big key labels: 27 px.
    pub title: &'static Face,
    /// The terminal.
    pub mono: &'static Face,
}

/// The proportional faces from smallest to largest; a size is a step along it.
const LADDER: [&Face; 5] = [&typeface::CAPTION, &typeface::BODY, &typeface::TITLE, &typeface::LARGE, &typeface::DISPLAY];

impl Fonts {
    pub fn for_metrics(m: &Metrics) -> Fonts {
        Fonts::sized(m, 0)
    }

    /// The faces for the screen, `step` sizes larger (the user's text size, `eclipse_proto::setting::TEXT_SIZE`: 0 normal, 1 large, 2 larger). The terminal's face
    /// is drawn through [`mono_label`] at [`mono_scale`] instead (it exists at one size only).
    pub fn sized(m: &Metrics, step: u32) -> Fonts {
        let base = if m.w.min(m.h) >= 700 { 1 } else { 0 };
        let at = |i: usize| LADDER[(base + i + step.min(2) as usize).min(LADDER.len() - 1)];
        Fonts { small: at(0), body: at(1), title: at(2), mono: &typeface::MONO }
    }
}

/// The terminal's size in percent of the monospace face's own size, at text size `step` (0 normal, 1 large, 2 larger). The face is small (an 8 px cell), so even
/// "normal" is drawn larger than it was rasterised; a tablet or monitor gets a little more still.
pub fn mono_scale(m: &Metrics, step: u32) -> i32 {
    let base = if m.w.min(m.h) >= 700 { 150 } else { 125 };
    base + [0, 40, 80][step.min(2) as usize]
}

/// The cell of the monospace face at `scale` percent: its width and its line height.
pub fn mono_cell(scale: i32) -> (i32, i32) {
    let adv = typeface::MONO.glyph('M').map_or(134, |g| g.adv as i32);
    (((adv * scale / 100 + 8) >> 4).max(1), (typeface::MONO.line_height() * scale / 100).max(1))
}

/// Draw `s` in the monospace face at `scale` percent with the top left of its first cell at `(x, y)`: every glyph is enlarged smoothly (bilinear on its
/// coverage) and the pen moves by exactly one cell of [`mono_cell`], so a line stays on the grid (the cursor and the columns line up). Returns the width drawn.
pub fn mono_label(c: &mut Canvas, x: i32, y: i32, scale: i32, colour: u32, s: &str) -> i32 {
    let face = &typeface::MONO;
    let sc = scale.clamp(100, 400);
    let cell = mono_cell(sc).0;
    let mut pen = x * 16;
    let cov = |g: &typeface::Glyph, sx: i32, sy: i32| -> i32 {
        if sx < 0 || sy < 0 || sx >= g.w as i32 || sy >= g.h as i32 {
            return 0;
        }
        let i = (sy * g.w as i32 + sx) as usize;
        let byte = face.data[g.off as usize + i / 2];
        (if i % 2 == 0 { byte & 15 } else { byte >> 4 }) as i32 * 17
    };
    for ch in s.chars() {
        let Some(g) = face.glyph(ch).or_else(|| face.glyph('?')) else { continue };
        if g.w > 0 && g.h > 0 {
            let gx = ((pen + 8) >> 4) + (g.bx as i32 * sc).div_euclid(100);
            let gy = y + (g.by as i32 * sc).div_euclid(100);
            let (dw, dh) = ((g.w as i32 * sc + 99) / 100, (g.h as i32 * sc + 99) / 100);
            for dy in -1..=dh {
                // the source row under this row's middle, in 1/256 pixels
                let fy = ((2 * dy + 1) * 100 * 128) / sc - 128;
                let (y0, ty) = (fy >> 8, fy & 255);
                for dx in -1..=dw {
                    let fx = ((2 * dx + 1) * 100 * 128) / sc - 128;
                    let (x0, tx) = (fx >> 8, fx & 255);
                    let top = cov(g, x0, y0) * (256 - tx) + cov(g, x0 + 1, y0) * tx;
                    let bottom = cov(g, x0, y0 + 1) * (256 - tx) + cov(g, x0 + 1, y0 + 1) * tx;
                    let a = ((top * (256 - ty) + bottom * ty) >> 16) as u32;
                    if a != 0 {
                        c.fill_blend(Rect::new(gx + dx, gy + dy, 1, 1), colour, a.min(255));
                    }
                }
            }
        }
        pen += cell * 16;
    }
    ((pen + 8) >> 4) - x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn larger_text_is_never_smaller() {
        for (w, h) in [(360, 640), (1024, 768), (1920, 1080)] {
            let m = Metrics::for_screen(w, h);
            let lh = |f: Fonts| [f.small.line_height(), f.body.line_height(), f.title.line_height()];
            let (a, b, c) = (lh(Fonts::sized(&m, 0)), lh(Fonts::sized(&m, 1)), lh(Fonts::sized(&m, 2)));
            assert_eq!(a, lh(Fonts::for_metrics(&m)));
            for i in 0..3 {
                assert!(a[i] < b[i] && b[i] <= c[i], "{w}x{h} face {i}: {a:?} {b:?} {c:?}");
            }
            assert_eq!(lh(Fonts::sized(&m, 9)), c, "a size past the largest is the largest");
        }
    }

    #[test]
    fn the_terminal_grows_with_the_text_size_and_draws_inside_its_cells() {
        for (w, h) in [(360, 640), (1024, 768)] {
            let m = Metrics::for_screen(w, h);
            let sizes: alloc::vec::Vec<_> = (0..3).map(|k| mono_cell(mono_scale(&m, k))).collect();
            assert!(sizes[0].0 > 8 && sizes[0].1 > 19, "{w}x{h}: bigger than the face's own size");
            assert!(sizes[1].0 > sizes[0].0 && sizes[2].0 > sizes[1].0 && sizes[2].1 > sizes[0].1, "{w}x{h}: {sizes:?}");
        }
        let (cw, ch) = mono_cell(200);
        let mut px = alloc::vec![0u32; 200 * 80];
        let mut c = Canvas::new(&mut px, 200, 80, 200);
        let w = mono_label(&mut c, 10, 10, 200, 0xFFFFFF, "Mg|");
        assert_eq!(w, 3 * cw);
        let lit = px.iter().filter(|&&p| p != 0).count();
        assert!(lit > 100, "something was drawn: {lit}");
        for y in 0..80 {
            for x in 0..200 {
                if px[y * 200 + x] != 0 {
                    assert!(x >= 8 && x < 10 + 3 * cw as usize + 3 && y >= 8 && y < 10 + ch as usize + 6, "({x},{y}) outside the cells");
                }
            }
        }
    }
}

/// `s` in `face`, its line box centred on `cy` and starting at `x`. Returns the width.
pub fn text_at(c: &mut Canvas, x: i32, cy: i32, face: &Face, colour: u32, s: &str) -> i32 {
    c.label(x, cy - face.line_height() / 2, face, colour, 255, s)
}

/// [`text_at`] recorded into a command list (see `metallium-draw`).
pub fn record_text_at(l: &mut metallium_draw::CommandList, x: i32, cy: i32, face: &Face, colour: u32, s: &str) -> Result<(), metallium_draw::Full> {
    l.label(x, cy - face.line_height() / 2, crate::metro::face_of(face), colour, 255, s)
}

/// `s` centred in `r`.
pub fn text_centered(c: &mut Canvas, r: Rect, face: &Face, colour: u32, s: &str) {
    c.label_centered(r, face, colour, 255, s)
}
