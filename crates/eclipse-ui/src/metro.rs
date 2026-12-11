//! The Metro look, shared by the shell, its panels and every program, so they read as one system: a page starts with a small uppercase line naming the program
//! and a large, light, lowercase title under it; everything is flat and square (no rounded corners, no shadows, no arrows on rows); controls are drawn in the
//! accent colour on the page's own background.
use crate::fonts::Fonts;
use crate::metrics::Metrics;
use crate::theme::Palette;
use alloc::string::String;
use metallium_gfx::typeface::{self, Face};
use metallium_draw::{CommandList, FaceId, Full, NoImages};
use metallium_draw_soft::{face_id, render};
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
    let mut l = CommandList::new();
    let _ = record_header(&mut l, m, f, pal, h, y, program, title);
    run(&l, c);
}

/// Record a header laid out by [`header`] into a command list (see `metallium-draw`). Fails only when the list is full.
pub fn record_header(l: &mut CommandList, m: &Metrics, f: &Fonts, pal: &Palette, h: &Header, y: i32, program: Option<&str>, title: &str) -> Result<(), Full> {
    let mut at = y;
    if let (Some(p), Some(r)) = (program, h.caps) {
        l.label(m.margin, at, face_of(caps_face(f)), pal.foreground, 255, &upper(p))?;
        at += r.h;
    }
    let t = lower(title);
    // (the display face sits a few pixels in from its left edge: pull it back so it lines up with the text under it)
    l.label(m.margin - 2, at, face_of(title_face(&t, m.w - 2 * m.margin)), pal.foreground, 255, &t)
}

/// The name of one of the toolkit's faces (they are all the built-in ones), for recording text into a command list.
pub fn face_of(f: &Face) -> FaceId {
    face_id(f).unwrap_or(FaceId::Body)
}

/// Execute a list on a canvas (no images: the toolkit's controls draw none).
pub(crate) fn run(l: &CommandList, c: &mut Canvas) {
    render(l, &NoImages, c);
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
    let mut l = CommandList::new();
    let _ = record_toggle(&mut l, r, on, enabled, accent, pal);
    run(&l, c);
}

/// [`draw_toggle`] recorded into a command list.
pub fn record_toggle(l: &mut CommandList, r: Rect, on: bool, enabled: bool, accent: u32, pal: &Palette) -> Result<(), Full> {
    let ink = if enabled { pal.foreground } else { pal.disabled };
    let t = 2;
    for b in [Rect::new(r.x, r.y, r.w, t), Rect::new(r.x, r.bottom() - t, r.w, t), Rect::new(r.x, r.y, t, r.h), Rect::new(r.right() - t, r.y, t, r.h)] {
        l.fill(dr(b), ink)?;
    }
    let inner = Rect::new(r.x + 2 * t + 1, r.y + 2 * t + 1, r.w - 4 * t - 2, r.h - 4 * t - 2);
    if on {
        l.fill(dr(inner), if enabled { accent } else { pal.disabled })?;
    }
    let k = r.h / 2;
    let kx = if on { r.right() - k } else { r.x };
    l.fill(dr(Rect::new(kx, r.y, k, r.h)), ink)
}

/// A Metro slider along `track` at `value` (0..=100): a thin bar, filled in the accent up to the value, and a narrow upright thumb.
pub fn draw_slider(c: &mut Canvas, track: Rect, value: u32, enabled: bool, accent: u32, pal: &Palette) {
    let mut l = CommandList::new();
    let _ = record_slider(&mut l, track, value, enabled, accent, pal);
    run(&l, c);
}

/// [`draw_slider`] recorded into a command list.
pub fn record_slider(l: &mut CommandList, track: Rect, value: u32, enabled: bool, accent: u32, pal: &Palette) -> Result<(), Full> {
    let mid = track.y + track.h / 2;
    let at = track.x + track.w * value.min(100) as i32 / 100;
    let bar = 6;
    l.fill(dr(Rect::new(track.x, mid - bar / 2, track.w, bar)), pal.panel_active)?;
    l.fill(dr(Rect::new(track.x, mid - bar / 2, at - track.x, bar)), if enabled { accent } else { pal.disabled })?;
    let (kw, kh) = (10, track.h * 2 / 3);
    l.fill(dr(Rect::new(at - kw / 2, mid - kh / 2, kw, kh)), if enabled { pal.foreground } else { pal.disabled })
}

pub(crate) fn dr(r: Rect) -> metallium_draw::Rect {
    metallium_draw::Rect::new(r.x, r.y, r.w, r.h)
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

    /// The controls were once drawn straight on the canvas; this is that code, kept as the reference the recorded versions must equal.
    #[test]
    fn recorded_controls_draw_what_the_direct_calls_drew() {
        let pal = Palette::DARK;
        let (w, h) = (360, 200);
        let m = Metrics::for_screen(w, 640);
        let f = Fonts::for_metrics(&m);
        for (on, enabled) in [(false, true), (true, true), (true, false), (false, false)] {
            for value in [0u32, 37, 100, 250] {
                let (tr, tk) = (Rect::new(10, 10, 60, 30), Rect::new(10, 60, 250, 30));
                let mut a = alloc::vec![0x101010u32; (w * h) as usize];
                let mut b = a.clone();
                {
                    let mut c = Canvas::new(&mut a, w, h, w);
                    let ink = if enabled {
                        pal.foreground
                    } else {
                        pal.disabled
                    };
                    let t = 2;
                    for r in [
                        Rect::new(tr.x, tr.y, tr.w, t),
                        Rect::new(tr.x, tr.bottom() - t, tr.w, t),
                        Rect::new(tr.x, tr.y, t, tr.h),
                        Rect::new(tr.right() - t, tr.y, t, tr.h),
                    ] {
                        c.fill(r, ink);
                    }
                    if on {
                        c.fill(
                            Rect::new(
                                tr.x + 2 * t + 1,
                                tr.y + 2 * t + 1,
                                tr.w - 4 * t - 2,
                                tr.h - 4 * t - 2,
                            ),
                            if enabled { 0x0078D7 } else { pal.disabled },
                        );
                    }
                    let k = tr.h / 2;
                    c.fill(
                        Rect::new(if on { tr.right() - k } else { tr.x }, tr.y, k, tr.h),
                        ink,
                    );
                    let mid = tk.y + tk.h / 2;
                    let at = tk.x + tk.w * value.min(100) as i32 / 100;
                    c.fill(Rect::new(tk.x, mid - 3, tk.w, 6), pal.panel_active);
                    c.fill(
                        Rect::new(tk.x, mid - 3, at - tk.x, 6),
                        if enabled { 0x0078D7 } else { pal.disabled },
                    );
                    let kh = tk.h * 2 / 3;
                    c.fill(
                        Rect::new(at - 5, mid - kh / 2, 10, kh),
                        if enabled {
                            pal.foreground
                        } else {
                            pal.disabled
                        },
                    );
                }
                {
                    let mut c = Canvas::new(&mut b, w, h, w);
                    draw_toggle(&mut c, tr, on, enabled, 0x0078D7, &pal);
                    draw_slider(&mut c, tk, value, enabled, 0x0078D7, &pal);
                }
                assert_eq!(a, b, "toggle on={on} enabled={enabled}, slider {value}");
            }
        }
        // the header: the direct calls it replaced
        let hd = header(&m, &f, 10, Some("Settings"), "Display");
        let mut a = alloc::vec![0u32; (w * h) as usize];
        let mut b = a.clone();
        {
            let mut c = Canvas::new(&mut a, w, h, w);
            let mut at = 10;
            c.label(
                m.margin,
                at,
                caps_face(&f),
                pal.foreground,
                255,
                &upper("Settings"),
            );
            at += hd.caps.unwrap().h;
            let t = lower("Display");
            c.label(
                m.margin - 2,
                at,
                title_face(&t, m.w - 2 * m.margin),
                pal.foreground,
                255,
                &t,
            );
        }
        draw_header(
            &mut Canvas::new(&mut b, w, h, w),
            &m,
            &f,
            &pal,
            &hd,
            10,
            Some("Settings"),
            "Display",
        );
        assert_eq!(a, b);
        assert!(a.iter().any(|&p| p != 0));
    }
}
