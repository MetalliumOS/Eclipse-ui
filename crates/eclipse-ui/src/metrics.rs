//! Sizes that follow the screen: how many unit columns the tile grid has, how big a unit is, the margins, the text scale. One function decides them all, so a shell
//! or an app looks right on a phone held upright, a phone on its side, a tablet and a desktop monitor.
//!
//! The rules: a *portrait* screen (taller than wide) is a phone: four unit columns, so a wide tile spans the screen and two medium tiles sit side by side. Any other
//! screen gets as many columns (an even number, at most 24) as keep a unit near 150 pixels. The start screen always scrolls down.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metrics {
    pub w: i32,
    pub h: i32,
    /// Unit columns across the tile grid (even, 4..=24).
    pub cols: i32,
    /// Pixels of a small tile's side.
    pub unit: i32,
    pub gutter: i32,
    /// Space left and right of a page (and above the title).
    pub margin: i32,
    /// Where the tile grid starts, below the page title.
    pub top: i32,
    /// Space kept below the content for the page dots and a status line.
    pub bottom: i32,
    /// Scale of the bitmap font for page titles.
    pub title_scale: i32,
    /// Scale of the text on tiles and in lists: 1 is the proportional typeface, 2 and up the bitmap font.
    pub text_scale: i32,
    /// Height of a row in the app list.
    pub row: i32,
}

/// The font's cell is 9 pixels tall.
const GLYPH_H: i32 = 9;

impl Metrics {
    pub fn for_screen(w: i32, h: i32) -> Metrics {
        let (w, h) = (w.max(120), h.max(120));
        let short = w.min(h);
        let margin = (w / 20).clamp(8, 48);
        let gutter = (short / 100).clamp(3, 10);
        let cols = if h > w { 4 } else { ((w / 150).clamp(4, 24)) & !1 };
        let unit = ((w - 2 * margin - (cols - 1) * gutter) / cols).max(16);
        let title_scale = (short / 140).clamp(2, 6);
        let text_scale = if short >= 700 { 2 } else { 1 };
        let top = margin + title_scale * GLYPH_H + margin;
        let bottom = (short / 18).clamp(16, 48) + margin / 2;
        let row = (unit * 2 / 3).max(text_scale * GLYPH_H * 2 + 16);
        Metrics { w, h, cols, unit, gutter, margin, top, bottom, title_scale, text_scale, row }
    }

    /// The width of the tile grid in pixels.
    pub fn grid_w(&self) -> i32 {
        self.cols * (self.unit + self.gutter) - self.gutter
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREENS: &[(i32, i32, &str)] = &[
        (320, 480, "small phone"),
        (360, 640, "phone"),
        (720, 1280, "phone hd"),
        (1080, 2340, "phone fhd+"),
        (2340, 1080, "phone on its side"),
        (800, 600, "old monitor"),
        (1024, 768, "tablet / qemu"),
        (1280, 720, "720p"),
        (1920, 1080, "1080p"),
        (3840, 2160, "4k"),
    ];

    #[test]
    fn the_grid_always_fits_the_screen_width() {
        for &(w, h, name) in SCREENS {
            let m = Metrics::for_screen(w, h);
            assert!(m.margin * 2 + m.grid_w() <= w, "{name}: grid {} + margins {} > {w}", m.grid_w(), 2 * m.margin);
            assert!(m.unit >= 16 && m.cols >= 4 && m.cols % 2 == 0 && m.cols <= 24, "{name}: {m:?}");
        }
    }

    #[test]
    fn a_phone_held_upright_has_four_columns_so_a_wide_tile_spans_it() {
        for &(w, h, name) in SCREENS.iter().filter(|s| s.1 > s.0) {
            let m = Metrics::for_screen(w, h);
            assert_eq!(m.cols, 4, "{name}");
            // the wide tile (4 units) fills the width inside the margins, to within the rounding of the division
            assert!(w - 2 * m.margin - m.grid_w() < m.cols, "{name}: {} left over", w - 2 * m.margin - m.grid_w());
        }
    }

    #[test]
    fn a_tile_is_big_enough_to_touch_and_not_absurd() {
        for &(w, h, name) in SCREENS {
            let m = Metrics::for_screen(w, h);
            assert!(m.unit >= 60 || w < 400, "{name}: unit {}", m.unit);
            assert!(m.unit <= 260, "{name}: unit {}", m.unit);
        }
    }

    #[test]
    fn the_header_and_footer_leave_room_for_tiles() {
        for &(w, h, name) in SCREENS {
            let m = Metrics::for_screen(w, h);
            assert!(m.top + m.bottom + 2 * (m.unit + m.gutter) < h, "{name}: top {} bottom {}", m.top, m.bottom);
        }
    }

    #[test]
    fn wider_screens_get_more_columns() {
        let a = Metrics::for_screen(1024, 768).cols;
        let b = Metrics::for_screen(1920, 1080).cols;
        let c = Metrics::for_screen(3840, 2160).cols;
        assert!(a < b && b <= c && c <= 24, "{a} {b} {c}");
    }
}
