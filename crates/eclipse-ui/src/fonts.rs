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

impl Fonts {
    pub fn for_metrics(m: &Metrics) -> Fonts {
        if m.w.min(m.h) >= 700 {
            Fonts { small: &typeface::BODY, body: &typeface::TITLE, title: &typeface::LARGE, mono: &typeface::MONO }
        } else {
            Fonts { small: &typeface::CAPTION, body: &typeface::BODY, title: &typeface::TITLE, mono: &typeface::MONO }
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
