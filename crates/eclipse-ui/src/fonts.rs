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
    /// does not change (its grid is sized in characters).
    pub fn sized(m: &Metrics, step: u32) -> Fonts {
        let base = if m.w.min(m.h) >= 700 { 1 } else { 0 };
        let at = |i: usize| LADDER[(base + i + step.min(2) as usize).min(LADDER.len() - 1)];
        Fonts { small: at(0), body: at(1), title: at(2), mono: &typeface::MONO }
    }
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
}

/// `s` in `face`, its line box centred on `cy` and starting at `x`. Returns the width.
pub fn text_at(c: &mut Canvas, x: i32, cy: i32, face: &Face, colour: u32, s: &str) -> i32 {
    c.label(x, cy - face.line_height() / 2, face, colour, 255, s)
}

/// `s` centred in `r`.
pub fn text_centered(c: &mut Canvas, r: Rect, face: &Face, colour: u32, s: &str) {
    c.label_centered(r, face, colour, 255, s)
}
