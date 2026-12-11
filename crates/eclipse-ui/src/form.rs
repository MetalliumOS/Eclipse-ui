//! Forms: a page of setting rows, each a label with one control (a switch, a choice of a few options, a slider, a stepper, a value, a link to another page, a
//! button) and an optional note under it. A form lays itself out from the fonts and a width, draws itself, and says what a tap at a point meant, so the program
//! only keeps the values. Plain logic plus `draw`, tested on the host.
use crate::fonts::Fonts;
use crate::metro::{dr, face_of, run};
use crate::theme::{Palette, ON_ACCENT};
use alloc::vec::Vec;
use metallium_draw::{CommandList, Full};
use metallium_gfx::typeface::Face;
use metallium_gfx::{Canvas, Rect};

/// What a row shows beside or under its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control<'a> {
    /// Only the label (and the note).
    Text,
    /// A heading over the rows that follow: small, in the accent colour.
    Heading,
    /// Opens another page: an arrow at the right.
    Link,
    /// On or off.
    Switch(bool),
    /// One of a few options, side by side (they wrap onto more lines when they do not fit).
    Choice { options: &'a [&'a str], selected: usize },
    /// 0..=100.
    Slider(u32),
    /// A value with buttons to make it smaller and larger.
    Stepper(&'a str),
    /// A value under the label that cannot be changed here.
    Value(&'a str),
    /// The label is a button.
    Button,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row<'a> {
    pub label: &'a str,
    pub control: Control<'a>,
    /// A line (or a few: it wraps) under the row in the secondary colour.
    pub note: Option<&'a str>,
    /// A row that is not enabled is drawn dimmed and takes no taps.
    pub enabled: bool,
}

impl<'a> Row<'a> {
    pub fn new(label: &'a str, control: Control<'a>) -> Row<'a> {
        Row { label, control, note: None, enabled: true }
    }
    pub fn heading(label: &'a str) -> Row<'a> {
        Row::new(label, Control::Heading)
    }
    pub fn note(mut self, note: &'a str) -> Row<'a> {
        self.note = Some(note);
        self
    }
    /// A setting that does nothing yet: dimmed, untouchable, with `note` under it.
    pub fn unavailable(mut self, note: &'a str) -> Row<'a> {
        self.enabled = false;
        self.note = Some(note);
        self
    }
}

/// What a tap on a row asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// The row itself (a link, a button, a text row).
    Row,
    /// Flip the switch.
    Toggle,
    /// Option `n` of a choice.
    Choose(usize),
    /// A slider set to this value (0..=100).
    Slide(u32),
    /// A stepper's minus (-1) or plus (+1).
    Step(i32),
}

/// The pieces of one laid-out row, in page coordinates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub whole: Rect,
    pub switch: Option<Rect>,
    pub segments: Vec<Rect>,
    pub track: Option<Rect>,
    /// A stepper: minus, the value between, plus.
    pub stepper: Option<(Rect, Rect, Rect)>,
}

/// A column of rows `w` pixels wide starting at `x`.
#[derive(Clone, Copy)]
pub struct Form {
    pub x: i32,
    pub w: i32,
    pub fonts: Fonts,
    pub pal: Palette,
    pub accent: u32,
}

const PAD: i32 = 10;
const GAP: i32 = 6;

/// `text` broken into lines no wider than `w` (at spaces where it can, mid-word where a word alone is too wide).
pub fn wrap<'t>(face: &Face, text: &'t str, w: i32) -> Vec<&'t str> {
    let mut lines = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let n = face.fit(rest, w.max(1)).max(1);
        let cut = rest.char_indices().nth(n).map_or(rest.len(), |(i, _)| i);
        if cut == rest.len() {
            lines.push(rest);
            break;
        }
        let at = rest[..cut + 1].rfind(' ').filter(|&i| i > 0).unwrap_or(cut);
        lines.push(rest[..at].trim_end());
        rest = rest[at..].trim_start();
    }
    lines
}

impl Form {
    fn line(&self) -> i32 {
        self.fonts.body.line_height()
    }

    /// The height of a control's box (a segment, a stepper button).
    fn box_h(&self) -> i32 {
        self.line() + 16
    }

    /// How many segments of a choice sit on one line.
    fn per_line(&self, options: &[&str]) -> usize {
        let widest = options.iter().map(|o| self.fonts.body.width(o)).max().unwrap_or(0);
        let n = options.len().max(1);
        (1..=n).rev().find(|&k| (self.w - (k as i32 - 1) * GAP) / k as i32 >= widest + 16).unwrap_or(1)
    }

    fn note_lines<'t>(&self, row: &Row<'t>) -> Vec<&'t str> {
        row.note.map(|n| wrap(self.fonts.small, n, self.w)).unwrap_or_default()
    }

    /// Lays out `row` with its top at `y`.
    pub fn parts(&self, row: &Row<'_>, y: i32) -> Parts {
        let line = self.line();
        let mut p = Parts::default();
        let mut bottom = y + PAD;
        match row.control {
            Control::Heading => {
                bottom += 8 + self.fonts.small.line_height();
            }
            Control::Switch(_) => {
                let (sw, sh) = (line * 2 + 8, line + 6);
                p.switch = Some(Rect::new(self.x + self.w - sw, y + PAD + (line - sh) / 2, sw, sh));
                bottom += line;
            }
            Control::Choice { options, .. } => {
                bottom += line + GAP;
                let k = self.per_line(options);
                let sw = (self.w - (k as i32 - 1) * GAP) / k as i32;
                for i in 0..options.len() {
                    let (col, r) = ((i % k) as i32, (i / k) as i32);
                    p.segments.push(Rect::new(self.x + col * (sw + GAP), bottom + r * (self.box_h() + GAP), sw, self.box_h()));
                }
                let lines = options.len().div_ceil(k) as i32;
                bottom += lines * (self.box_h() + GAP) - GAP;
            }
            Control::Slider(_) => {
                bottom += line + GAP;
                let hit = self.box_h();
                p.track = Some(Rect::new(self.x + hit / 2, bottom, self.w - hit, hit));
                bottom += hit;
            }
            Control::Stepper(text) => {
                bottom += line + GAP;
                let b = self.box_h();
                let mid = (self.fonts.body.width(text) + 32).max(b * 3);
                let minus = Rect::new(self.x, bottom, b, b);
                let value = Rect::new(minus.right(), bottom, mid, b);
                let plus = Rect::new(value.right(), bottom, b, b);
                p.stepper = Some((minus, value, plus));
                bottom += b;
            }
            Control::Value(_) => {
                bottom += line + 2 + self.fonts.small.line_height();
            }
            Control::Text | Control::Link | Control::Button => {
                bottom += line;
            }
        }
        let notes = self.note_lines(row).len() as i32;
        if notes > 0 {
            bottom += 4 + notes * self.fonts.small.line_height();
        }
        bottom += PAD;
        p.whole = Rect::new(self.x, y, self.w, bottom - y);
        p
    }

    pub fn height(&self, row: &Row<'_>) -> i32 {
        self.parts(row, 0).whole.h
    }

    /// The height of all the rows.
    pub fn total(&self, rows: &[Row<'_>]) -> i32 {
        rows.iter().map(|r| self.height(r)).sum()
    }

    /// The top of row `i` when the form starts at `top`.
    pub fn row_y(&self, rows: &[Row<'_>], top: i32, i: usize) -> i32 {
        top + rows[..i.min(rows.len())].iter().map(|r| self.height(r)).sum::<i32>()
    }

    /// What a tap at (`x`, `y`) means, when the form starts at `top`: the row's index and what was hit. `None` for a gap, a heading, a value or a dimmed row.
    pub fn hit(&self, rows: &[Row<'_>], top: i32, x: i32, y: i32) -> Option<(usize, Hit)> {
        let mut ry = top;
        for (i, row) in rows.iter().enumerate() {
            let p = self.parts(row, ry);
            ry = p.whole.bottom();
            if !p.whole.contains(x, y) {
                continue;
            }
            if !row.enabled {
                return None;
            }
            return match row.control {
                Control::Heading | Control::Value(_) => None,
                Control::Text | Control::Link | Control::Button => Some((i, Hit::Row)),
                Control::Switch(_) => Some((i, Hit::Toggle)), // the whole row flips it: an easier target than the switch alone
                Control::Choice { .. } => p.segments.iter().position(|s| s.contains(x, y)).map(|n| (i, Hit::Choose(n))),
                Control::Slider(_) => {
                    let t = p.track?;
                    t.inflate(t.h / 2).contains(x, y).then(|| (i, Hit::Slide(self.slider_value(&t, x))))
                }
                Control::Stepper(_) => {
                    let (minus, _, plus) = p.stepper?;
                    if minus.contains(x, y) {
                        Some((i, Hit::Step(-1)))
                    } else if plus.contains(x, y) {
                        Some((i, Hit::Step(1)))
                    } else {
                        None
                    }
                }
            };
        }
        None
    }

    /// The value (0..=100) of a slider whose track is `t` at pointer `x` (for a drag along it).
    pub fn slider_value(&self, t: &Rect, x: i32) -> u32 {
        ((x - t.x).clamp(0, t.w.max(1)) * 100 / t.w.max(1)) as u32
    }

    /// Draws `rows` from `top` down, skipping those outside the canvas's clip.
    pub fn draw(&self, c: &mut Canvas, rows: &[Row<'_>], top: i32) {
        let mut l = CommandList::new();
        let _ = self.record(&mut l, rows, top, c.clip());
        run(&l, c);
    }

    /// Records `rows` from `top` down into a command list (see `metallium-draw`), leaving out those outside `visible`. Fails only when the list is full (what
    /// was recorded up to then stays).
    pub fn record(&self, l: &mut CommandList, rows: &[Row<'_>], top: i32, visible: Rect) -> Result<(), Full> {
        let clip = visible;
        let mut y = top;
        for row in rows {
            let p = self.parts(row, y);
            y = p.whole.bottom();
            if p.whole.bottom() < clip.y || p.whole.y > clip.bottom() {
                continue;
            }
            self.record_row(l, row, &p)?;
        }
        Ok(())
    }

    fn record_row(&self, l: &mut CommandList, row: &Row<'_>, p: &Parts) -> Result<(), Full> {
        let (f, pal) = (&self.fonts, &self.pal);
        let on = row.enabled;
        let fg = if on { pal.foreground } else { pal.disabled };
        let mark = if on { self.accent } else { pal.disabled };
        let ly = p.whole.y + PAD;
        let mut below = ly + self.line();
        match row.control {
            Control::Heading => {
                l.label(self.x, ly + 8, face_of(f.small), self.accent, 255, row.label)?;
                below = ly + 8 + f.small.line_height();
            }
            Control::Link => {
                // (Metro rows have no arrows: the name is the target)
                l.label(self.x, ly, face_of(f.body), fg, 255, row.label)?;
            }
            Control::Button => {
                l.label(self.x, ly, face_of(f.body), if on { self.accent } else { pal.disabled }, 255, row.label)?;
            }
            Control::Text => {
                l.label(self.x, ly, face_of(f.body), fg, 255, row.label)?;
            }
            Control::Switch(state) => {
                l.label(self.x, ly, face_of(f.body), fg, 255, row.label)?;
                if let Some(s) = p.switch {
                    crate::metro::record_toggle(l, s, state, on, self.accent, pal)?;
                }
            }
            Control::Choice { options, selected } => {
                l.label(self.x, ly, face_of(f.body), fg, 255, row.label)?;
                for (i, (s, o)) in p.segments.iter().zip(options.iter()).enumerate() {
                    let chosen = i == selected;
                    l.fill(dr(*s), if chosen { mark } else { pal.panel })?;
                    centered(l, *s, f.body, if chosen { ON_ACCENT } else { fg }, o)?;
                }
                below = p.segments.last().map_or(below, |s| s.bottom());
            }
            Control::Slider(v) => {
                l.label(self.x, ly, face_of(f.body), fg, 255, row.label)?;
                if let Some(t) = p.track {
                    crate::metro::record_slider(l, t, v, on, self.accent, pal)?;
                    below = t.bottom();
                }
            }
            Control::Stepper(text) => {
                l.label(self.x, ly, face_of(f.body), fg, 255, row.label)?;
                if let Some((minus, value, plus)) = p.stepper {
                    for (r, s) in [(minus, "-"), (plus, "+")] {
                        l.fill(dr(r), pal.panel)?;
                        centered(l, r, f.title, fg, s)?;
                    }
                    centered(l, value, f.body, fg, text)?;
                    below = plus.bottom();
                }
            }
            Control::Value(v) => {
                l.label(self.x, ly, face_of(f.body), fg, 255, row.label)?;
                l.label(self.x, ly + self.line() + 2, face_of(f.small), if on { pal.subtle } else { pal.disabled }, 255, v)?;
                below = ly + self.line() + 2 + f.small.line_height();
            }
        }
        let mut ny = below + 4;
        for line in self.note_lines(row) {
            l.label(self.x, ny, face_of(f.small), pal.subtle, 255, line)?;
            ny += f.small.line_height();
        }
        Ok(())
    }
}

/// `s` centred in `r` (as `Canvas::label_centered` does).
fn centered(l: &mut CommandList, r: Rect, face: &Face, color: u32, s: &str) -> Result<(), Full> {
    l.label(r.x + (r.w - face.width(s)) / 2, r.y + (r.h - face.line_height()) / 2, face_of(face), color, 255, s)
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::Metrics;
    use alloc::vec;

    fn form(w: i32) -> Form {
        let m = Metrics::for_screen(540, 1170);
        Form { x: 20, w, fonts: Fonts::for_metrics(&m), pal: Palette::DARK, accent: 0x0078D7 }
    }

    const SIX: [&str; 6] = ["30 s", "1 min", "2 min", "5 min", "10 min", "Never"];

    #[test]
    fn rows_stack_and_a_tap_finds_its_row_and_part() {
        let f = form(500);
        let rows = vec![
            Row::heading("Display"),
            Row::new("Dark", Control::Switch(true)),
            Row::new("Timeout", Control::Choice { options: &SIX, selected: 2 }),
            Row::new("Zone", Control::Stepper("UTC+01:00")),
            Row::new("More", Control::Link),
        ];
        let top = 100;
        let ys: Vec<i32> = (0..rows.len()).map(|i| f.row_y(&rows, top, i)).collect();
        assert!(ys.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(f.total(&rows), f.row_y(&rows, top, rows.len()) - top);
        // the heading takes no taps; the switch row flips anywhere on it
        assert_eq!(f.hit(&rows, top, 30, ys[0] + 5), None);
        assert_eq!(f.hit(&rows, top, 30, ys[1] + 15), Some((1, Hit::Toggle)));
        // each segment of the choice
        let p = f.parts(&rows[2], ys[2]);
        assert_eq!(p.segments.len(), 6);
        for (n, s) in p.segments.iter().enumerate() {
            assert_eq!(f.hit(&rows, top, s.x + s.w / 2, s.y + s.h / 2), Some((2, Hit::Choose(n))));
            assert!(p.whole.contains_rect(s));
        }
        let (minus, value, plus) = f.parts(&rows[3], ys[3]).stepper.unwrap();
        assert_eq!(f.hit(&rows, top, minus.x + 2, minus.y + 2), Some((3, Hit::Step(-1))));
        assert_eq!(f.hit(&rows, top, plus.x + 2, plus.y + 2), Some((3, Hit::Step(1))));
        assert_eq!(f.hit(&rows, top, value.x + 2, value.y + 2), None);
        assert_eq!(f.hit(&rows, top, 30, ys[4] + 10), Some((4, Hit::Row)));
        assert_eq!(f.hit(&rows, top, 30, top - 5), None, "above the form");
    }

    #[test]
    fn a_choice_wraps_when_its_options_do_not_fit() {
        let wide = form(1000);
        let narrow = form(200);
        let row = Row::new("Timeout", Control::Choice { options: &SIX, selected: 0 });
        let one = wide.parts(&row, 0);
        assert!(one.segments.iter().all(|s| s.y == one.segments[0].y), "all on one line");
        let many = narrow.parts(&row, 0);
        assert!(many.segments.iter().any(|s| s.y > many.segments[0].y), "wrapped");
        for s in &many.segments {
            assert!(s.right() <= narrow.x + narrow.w);
            assert!(narrow.fonts.body.width("10 min") + 16 <= s.w);
        }
        assert!(narrow.height(&row) > wide.height(&row));
    }

    #[test]
    fn a_dimmed_row_takes_no_taps_and_its_note_makes_it_taller() {
        let f = form(300);
        let plain = Row::new("Wi-Fi", Control::Switch(false));
        let off = plain.unavailable("Not implemented yet: there is no Wi-Fi driver for this device.");
        assert!(f.height(&off) > f.height(&plain));
        assert_eq!(f.hit(&[off], 0, 30, 15), None);
        assert_eq!(f.hit(&[plain], 0, 30, 15), Some((0, Hit::Toggle)));
    }

    #[test]
    fn a_slider_maps_the_pointer_to_0_to_100() {
        let f = form(400);
        let rows = [Row::new("Volume", Control::Slider(50))];
        let t = f.parts(&rows[0], 0).track.unwrap();
        let mid = t.y + t.h / 2;
        assert_eq!(f.hit(&rows, 0, t.x, mid), Some((0, Hit::Slide(0))));
        assert_eq!(f.hit(&rows, 0, t.right(), mid), Some((0, Hit::Slide(100))));
        assert_eq!(f.hit(&rows, 0, t.x + t.w / 2, mid), Some((0, Hit::Slide(50))));
        assert_eq!(f.slider_value(&t, t.x - 50), 0);
    }

    #[test]
    fn wrapping_breaks_at_spaces_and_keeps_every_word() {
        let f = form(200);
        let face = f.fonts.small;
        let text = "Not implemented yet: this device has no driver for it.";
        let lines = wrap(face, text, 120);
        assert!(lines.len() > 1);
        for l in &lines {
            assert!(face.width(l) <= 120, "{l:?}");
            assert_eq!(*l, l.trim());
        }
        let joined: Vec<&str> = lines.iter().flat_map(|l| l.split(' ')).collect();
        assert_eq!(joined, text.split(' ').collect::<Vec<_>>());
        assert_eq!(wrap(face, "", 100), Vec::<&str>::new());
        assert!(!wrap(face, "Supercalifragilistic", 20).is_empty(), "a word wider than the line is cut, not lost");
    }

    /// Every control kind, enabled and not, drawn on a canvas, and the same with a clip: a hash of the pixels, taken from the code that drew straight on the
    /// canvas before rows were recorded into command lists. A change that moves one pixel changes it.
    fn page_hash(w: i32, clip: Option<Rect>) -> u64 {
        let f = form(w);
        let rows = vec![
            Row::heading("Display"),
            Row::new("Dark theme", Control::Switch(true)).note("Applies to every program."),
            Row::new("Dark theme", Control::Switch(false)).unavailable("Not implemented yet."),
            Row::new("Timeout", Control::Choice { options: &SIX, selected: 2 }),
            Row::new("Volume", Control::Slider(35)),
            Row::new("Volume", Control::Slider(80)).unavailable("Not implemented yet: there is no audio driver."),
            Row::new("Zone", Control::Stepper("UTC+01:00")),
            Row::new("Version", Control::Value("Metallium 0.1")),
            Row::new("More", Control::Link),
            Row::new("Restart", Control::Button),
            Row::new("Just text", Control::Text).note("A note that is long enough that it has to wrap onto a second and maybe a third line."),
        ];
        let (cw, ch) = (540, f.total(&rows) + 40);
        let mut px = vec![0x202020u32; (cw * ch) as usize];
        let mut c = Canvas::new(&mut px, cw, ch, cw);
        if let Some(r) = clip {
            c.set_clip(r);
        }
        f.draw(&mut c, &rows, 20);
        px.iter().fold(0xcbf29ce484222325u64, |h, &p| (h ^ p as u64).wrapping_mul(0x100000001b3))
    }

    #[test]
    fn drawing_a_page_is_pixel_for_pixel_what_it_was() {
        assert_eq!((page_hash(500, None), page_hash(200, None), page_hash(500, Some(Rect::new(30, 150, 300, 200)))), (12255422298732599945, 4532427708192879853, 11614515832275056568));
    }
}
