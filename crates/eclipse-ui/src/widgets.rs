//! Widgets: the pieces of a page that hold state. They are plain logic plus a `draw`, so they are tested on the host.
use crate::theme;
use alloc::string::String;
use metallium_gfx::typeface::Face;
use crate::metro::{dr, face_of, run};
use metallium_draw::{CommandList, Full};
use metallium_gfx::{Canvas, Rect};

/// evdev key numbers the field reacts to (the numbering of Metallium-OS's input driver).
pub mod keys {
    pub const BACKSPACE: u32 = 14;
    pub const ENTER: u32 = 28;
    pub const LEFT: u32 = 105;
    pub const RIGHT: u32 = 106;
    pub const DELETE: u32 = 111;
}

/// What a key did to a text field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The key meant nothing to the field.
    Ignored,
    /// The text or the cursor changed: draw it again.
    Changed,
    /// Enter: the user is done with the text.
    Submit,
}

/// A single line of editable text. The cursor is a position in characters.
#[derive(Clone, Debug, Default)]
pub struct TextField {
    text: String,
    cursor: usize,
    pub focused: bool,
    /// The longest text it takes, in characters.
    pub max: usize,
    /// Show a dot for each character instead of the character (a passphrase).
    pub masked: bool,
}

impl TextField {
    pub fn new(max: usize) -> TextField {
        TextField { text: String::new(), cursor: 0, focused: false, max, masked: false }
    }

    /// A field for a secret: it shows dots, not the text.
    pub fn secret(max: usize) -> TextField {
        TextField { masked: true, ..TextField::new(max) }
    }

    /// The text as the field shows it (dots for a secret).
    fn shown(&self, face: &Face) -> String {
        if !self.masked {
            return self.text.clone();
        }
        let dot = if face.glyph('\u{2022}').is_some() { '\u{2022}' } else { '*' };
        self.text.chars().map(|_| dot).collect()
    }

    /// Forget the text: a secret that has been used. The characters are first replaced by NULs of the same length, so the bytes are written over in place (best effort: the
    /// allocator may have kept an older copy from when the string grew).
    pub fn clear(&mut self) {
        let n = self.text.len();
        self.text.replace_range(.., &"\0".repeat(n));
        self.text.clear();
        self.cursor = 0;
    }

    pub fn with_text(max: usize, text: &str) -> TextField {
        let mut f = TextField::new(max);
        f.set_text(text);
        f
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.chars().take(self.max).collect();
        self.cursor = self.text.chars().count();
    }

    fn byte_at(&self, chars: usize) -> usize {
        self.text.char_indices().nth(chars).map_or(self.text.len(), |(i, _)| i)
    }

    /// A key reached the field: `code` is the evdev number, `ch` the character it made (0: none). Only key presses (and repeats) are passed in.
    pub fn key(&mut self, code: u32, ch: u32) -> Outcome {
        match code {
            keys::ENTER => Outcome::Submit,
            keys::BACKSPACE => {
                if self.cursor == 0 {
                    return Outcome::Ignored;
                }
                let at = self.byte_at(self.cursor - 1);
                self.text.remove(at);
                self.cursor -= 1;
                Outcome::Changed
            }
            keys::DELETE => {
                if self.cursor >= self.text.chars().count() {
                    return Outcome::Ignored;
                }
                let at = self.byte_at(self.cursor);
                self.text.remove(at);
                Outcome::Changed
            }
            keys::LEFT if self.cursor > 0 => {
                self.cursor -= 1;
                Outcome::Changed
            }
            keys::RIGHT if self.cursor < self.text.chars().count() => {
                self.cursor += 1;
                Outcome::Changed
            }
            _ => match char::from_u32(ch).filter(|c| ch != 0 && !c.is_control()) {
                Some(c) if self.text.chars().count() < self.max => {
                    let at = self.byte_at(self.cursor);
                    self.text.insert(at, c);
                    self.cursor += 1;
                    Outcome::Changed
                }
                _ => Outcome::Ignored,
            },
        }
    }

    /// Put the cursor after `chars` characters (past the end: at the end).
    pub fn set_cursor(&mut self, chars: usize) {
        self.cursor = chars.min(self.text.chars().count());
    }

    /// Put the cursor where a tap at `x` (relative to the text's left edge) lands, between the two characters it is nearest.
    pub fn tap(&mut self, face: &Face, x: i32) {
        let mut best = (i32::MAX, 0);
        let mut prefix = String::new();
        let shown = self.shown(face);
        for i in 0..=self.text.chars().count() {
            let d = (face.width(&prefix) - x).abs();
            if d < best.0 {
                best = (d, i);
            }
            if let Some(c) = shown.chars().nth(i) {
                prefix.push(c);
            }
        }
        self.cursor = best.1;
    }

    /// Draw the field in `r`: the text on a flat panel, a line under it in the accent colour while it has the keyboard, and the cursor. `hint` shows (dimmed) while it is empty.
    pub fn draw(&self, c: &mut Canvas, r: Rect, face: &Face, accent: u32, hint: &str) {
        self.draw_in(c, r, face, accent, hint, &theme::Palette::DARK)
    }

    /// [`draw`](Self::draw) in the colours of `pal`.
    pub fn draw_in(&self, c: &mut Canvas, r: Rect, face: &Face, accent: u32, hint: &str, pal: &theme::Palette) {
        let mut l = CommandList::new();
        let _ = self.record_in(&mut l, r, face, accent, hint, pal);
        run(&l, c);
    }

    /// [`draw_in`](Self::draw_in) recorded into a command list (see `metallium-draw`). The text is clipped to the field by a clip of its own, inside whatever clip the list
    /// is drawn under.
    pub fn record_in(&self, l: &mut CommandList, r: Rect, face: &Face, accent: u32, hint: &str, pal: &theme::Palette) -> Result<(), Full> {
        let pad = r.h / 4;
        l.fill(dr(r), if self.focused { pal.panel_active } else { pal.panel })?;
        if self.focused {
            l.fill(dr(Rect::new(r.x, r.bottom() - 3, r.w, 3)), accent)?;
        }
        let y = r.y + (r.h - face.line_height()) / 2;
        let x = r.x + pad;
        let room = r.w - 2 * pad;
        // keep the cursor in view: when the text is wider than the field, show its end (up to the cursor)
        let shown = self.shown(face);
        let before: String = shown.chars().take(self.cursor).collect();
        let shift = (face.width(&before) - room + 4).max(0);
        l.push_clip(dr(Rect::new(x, r.y, room, r.h)))?;
        if self.text.is_empty() {
            l.label(x, y, face_of(face), pal.subtle, 255, hint)?;
        } else {
            l.label(x - shift, y, face_of(face), pal.foreground, 255, &shown)?;
        }
        if self.focused {
            let cx = x - shift + face.width(&before);
            l.fill(dr(Rect::new(cx, y, 2, face.line_height())), pal.foreground)?;
        }
        l.pop_clip()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use metallium_gfx::typeface::BODY;

    fn typed(f: &mut TextField, s: &str) {
        for c in s.chars() {
            f.key(0, c as u32);
        }
    }

    #[test]
    fn typing_inserts_at_the_cursor_and_moves_it() {
        let mut f = TextField::new(20);
        typed(&mut f, "helo");
        assert_eq!((f.text(), f.cursor()), ("helo", 4));
        f.key(keys::LEFT, 0);
        f.key(0, 'l' as u32);
        assert_eq!((f.text(), f.cursor()), ("hello", 4));
    }

    #[test]
    fn backspace_and_delete_remove_on_either_side() {
        let mut f = TextField::with_text(20, "abc");
        assert_eq!(f.key(keys::BACKSPACE, 0), Outcome::Changed);
        assert_eq!(f.text(), "ab");
        f.key(keys::LEFT, 0);
        assert_eq!(f.key(keys::DELETE, 0), Outcome::Changed);
        assert_eq!((f.text(), f.cursor()), ("a", 1));
        let mut empty = TextField::new(5);
        assert_eq!(empty.key(keys::BACKSPACE, 0), Outcome::Ignored);
        assert_eq!(empty.key(keys::DELETE, 0), Outcome::Ignored);
    }

    #[test]
    fn it_takes_no_more_than_its_maximum_and_ignores_control_characters() {
        let mut f = TextField::new(3);
        typed(&mut f, "abcdef");
        assert_eq!(f.text(), "abc");
        assert_eq!(f.key(0, 9), Outcome::Ignored, "tab");
        assert_eq!(f.key(0, 0), Outcome::Ignored, "a key with no character");
    }

    #[test]
    fn enter_submits_and_leaves_the_text_alone() {
        let mut f = TextField::with_text(10, "name");
        assert_eq!(f.key(keys::ENTER, 0), Outcome::Submit);
        assert_eq!(f.text(), "name");
    }

    #[test]
    fn characters_beyond_ascii_count_as_one_each() {
        let mut f = TextField::new(10);
        f.set_text("héé");
        assert_eq!(f.cursor(), 3);
        f.key(keys::BACKSPACE, 0);
        assert_eq!(f.text(), "hé");
    }

    #[test]
    fn a_tap_puts_the_cursor_between_the_nearest_characters() {
        let mut f = TextField::with_text(10, "abcd");
        let w = |s: &str| BODY.width(s);
        f.tap(&BODY, w("ab") + 1);
        assert_eq!(f.cursor(), 2);
        f.tap(&BODY, -50);
        assert_eq!(f.cursor(), 0);
        f.tap(&BODY, 5000);
        assert_eq!(f.cursor(), 4);
    }

    #[test]
    fn the_cursor_can_be_set_and_stays_inside_the_text() {
        let mut f = TextField::with_text(10, "abc");
        f.set_cursor(1);
        assert_eq!(f.cursor(), 1);
        f.set_cursor(99);
        assert_eq!(f.cursor(), 3);
    }

    #[test]
    fn drawing_shows_the_cursor_only_while_focused() {
        let (w, h) = (200, 48);
        let mut px = std::vec![0u32; (w * h) as usize];
        let mut f = TextField::with_text(10, "hi");
        {
            let mut c = Canvas::new(&mut px, w, h, w);
            f.draw(&mut c, Rect::new(0, 0, w, h), &BODY, 0x0078D7, "name");
        }
        assert!(!px.contains(&0x0078D7), "no accent line without focus");
        f.focused = true;
        px.fill(0);
        let mut c = Canvas::new(&mut px, w, h, w);
        f.draw(&mut c, Rect::new(0, 0, w, h), &BODY, 0x0078D7, "name");
        assert!(px.contains(&0x0078D7), "the accent line shows with focus");
    }

    /// A field in every state drawn on a canvas, hashed: taken from the code that drew straight on the canvas, before fields were recorded into command lists.
    #[test]
    fn drawing_a_field_is_pixel_for_pixel_what_it_was() {
        let (w, h) = (160, 40);
        let mut all = alloc::vec::Vec::new();
        let mut cases: alloc::vec::Vec<TextField> = alloc::vec::Vec::new();
        cases.push(TextField::new(40));
        let mut f = TextField::with_text(40, "short");
        cases.push(f.clone());
        f.focused = true;
        cases.push(f.clone());
        let mut long = TextField::with_text(80, "a text that is much wider than this field is");
        long.focused = true;
        cases.push(long.clone());
        long.key(keys::LEFT, 0);
        cases.push(long);
        for field in &cases {
            let mut px = alloc::vec![0x303030u32; (w * h) as usize];
            let mut c = Canvas::new(&mut px, w, h, w);
            field.draw_in(&mut c, Rect::new(10, 5, 140, 30), &BODY, 0x0078D7, "Name", &theme::Palette::DARK);
            all.extend(px);
            let mut px = alloc::vec![0x303030u32; (w * h) as usize];
            let mut c = Canvas::new(&mut px, w, h, w);
            c.set_clip(Rect::new(20, 0, 60, 40)); // a clip of the caller's: the field's own clip must stay inside it
            field.draw_in(&mut c, Rect::new(10, 5, 140, 30), &BODY, 0x0078D7, "Name", &theme::Palette::LIGHT);
            assert_eq!(c.clip(), Rect::new(20, 0, 60, 40), "the caller's clip is back");
            all.extend(px);
        }
        assert_eq!(all.iter().fold(0xcbf29ce484222325u64, |h, &p| (h ^ p as u64).wrapping_mul(0x100000001b3)), 11407829682968732834);
    }
}
