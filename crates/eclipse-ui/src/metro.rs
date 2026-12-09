//! The Metro look, shared by the shell, its panels and every program, so they read as one system: a page starts with a small uppercase line naming the program
//! and a large, light, lowercase title under it; everything is flat and square (no rounded corners, no shadows, no arrows on rows); controls are drawn in the
//! accent colour on the page's own background.
use crate::fonts::Fonts;
use crate::metrics::Metrics;
use crate::theme::Palette;
use alloc::string::String;
use metallium_gfx::typeface::{self, Face};
use metallium_gfx::{Canvas, Rect};

/// The face of a page title `title` that fits `w` pixels: the display face where it fits, else the next smaller one.
pub fn title_face(title: &str, w: i32) -> &'static Face {
    [&typeface::DISPLAY, &typeface::LARGE, &typeface::TITLE].into_iter().find(|f| f.width(title) <= w).unwrap_or(&typeface::TITLE)
}

/// The face of the program's name over the title (and of the action center's links).
pub fn caps_face(f: &Fonts) -> &'static Face {
    f.small
}

/// A page's header as it is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// The program's name line (a tap there goes back, where a page has somewhere to go back to).
    pub caps: Option<Rect>,
    /// Where the content starts, below the header.
    pub bottom: i32,
}

/// The height and parts of a header at `y`: `program` is the small line over the title (none on a program's first page if it would only repeat the title).
pub fn header(m: &Metrics, f: &Fonts, y: i32, program: Option<&str>, title: &str) -> Header {
    let mut at = y;
    let caps = program.map(|p| {
        let face = caps_face(f);
        let r = Rect::new(m.margin, at, face.width(&upper(p)) + 8, face.line_height() + 6);
        at += r.h;
        r
    });
    let face = title_face(&lower(title), m.w - 2 * m.margin);
    Header { caps, bottom: at + face.line_height() + m.margin / 2 }
}

/// Draw a header laid out by [`header`] (`h`) at the same `y`.
pub fn draw_header(c: &mut Canvas, m: &Metrics, f: &Fonts, pal: &Palette, h: &Header, y: i32, program: Option<&str>, title: &str) {
    let mut at = y;
    if let (Some(p), Some(r)) = (program, h.caps) {
        c.label(m.margin, at, caps_face(f), pal.foreground, 255, &upper(p));
        at += r.h;
    }
    let t = lower(title);
    // (the display face sits a few pixels in from its left edge: pull it back so it lines up with the text under it)
    c.label(m.margin - 2, at, title_face(&t, m.w - 2 * m.margin), pal.foreground, 255, &t);
}

/// `s` in capitals (ASCII).
pub fn upper(s: &str) -> String {
    s.chars().map(|c| c.to_ascii_uppercase()).collect()
}

/// `s` in small letters (ASCII), as Metro page titles are.
pub fn lower(s: &str) -> String {
    s.chars().map(|c| c.to_ascii_lowercase()).collect()
}

/// A Metro toggle in `r`: a square-cornered track with a square thumb. On: the track filled with `accent`, the thumb at the right. Off: an outline, the thumb at
/// the left. `enabled` false draws it in the dimmed colour.
pub fn draw_toggle(c: &mut Canvas, r: Rect, on: bool, enabled: bool, accent: u32, pal: &Palette) {
    let ink = if enabled { pal.foreground } else { pal.disabled };
    let t = 2;
    for b in [Rect::new(r.x, r.y, r.w, t), Rect::new(r.x, r.bottom() - t, r.w, t), Rect::new(r.x, r.y, t, r.h), Rect::new(r.right() - t, r.y, t, r.h)] {
        c.fill(b, ink);
    }
    let inner = Rect::new(r.x + 2 * t + 1, r.y + 2 * t + 1, r.w - 4 * t - 2, r.h - 4 * t - 2);
    if on {
        c.fill(inner, if enabled { accent } else { pal.disabled });
    }
    let k = r.h / 2;
    let kx = if on { r.right() - k } else { r.x };
    c.fill(Rect::new(kx, r.y, k, r.h), ink);
}

/// A Metro slider along `track` at `value` (0..=100): a thin bar, filled in the accent up to the value, and a narrow upright thumb.
pub fn draw_slider(c: &mut Canvas, track: Rect, value: u32, enabled: bool, accent: u32, pal: &Palette) {
    let mid = track.y + track.h / 2;
    let at = track.x + track.w * value.min(100) as i32 / 100;
    let bar = 6;
    c.fill(Rect::new(track.x, mid - bar / 2, track.w, bar), pal.panel_active);
    c.fill(Rect::new(track.x, mid - bar / 2, at - track.x, bar), if enabled { accent } else { pal.disabled });
    let (kw, kh) = (10, track.h * 2 / 3);
    c.fill(Rect::new(at - kw / 2, mid - kh / 2, kw, kh), if enabled { pal.foreground } else { pal.disabled });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_that_does_not_fit_steps_down_and_the_header_grows_with_the_program_line() {
        let m = Metrics::for_screen(360, 640);
        let f = Fonts::for_metrics(&m);
        let short = header(&m, &f, 10, None, "Display");
        let with = header(&m, &f, 10, Some("Settings"), "Display");
        assert!(short.caps.is_none() && with.caps.is_some());
        assert!(with.bottom > short.bottom);
        let long = "security and accounts and more";
        assert!(title_face(long, 300).line_height() < typeface::DISPLAY.line_height());
        assert!(title_face(long, 300).width(long) <= 300 || core::ptr::eq(title_face(long, 300), &typeface::TITLE));
        assert_eq!(lower("Network & Internet"), "network & internet");
        assert_eq!(upper("Settings"), "SETTINGS");
    }

    #[test]
    fn controls_stay_inside_their_rectangles() {
        let pal = Palette::DARK;
        let (w, h) = (200, 80);
        for on in [false, true] {
            let mut px = alloc::vec![0u32; (w * h) as usize];
            let mut c = Canvas::new(&mut px, w, h, w);
            draw_toggle(&mut c, Rect::new(10, 10, 60, 30), on, true, 0x0078D7, &pal);
            draw_slider(&mut c, Rect::new(10, 45, 150, 30), 50, true, 0x0078D7, &pal);
            for y in 0..h {
                for x in 0..w {
                    let inside = Rect::new(10, 10, 60, 30).contains(x, y) || Rect::new(0, 45, 170, 30).contains(x, y);
                    assert!(inside || px[(y * w + x) as usize] == 0, "({x},{y}) drawn outside");
                }
            }
        }
    }
}
