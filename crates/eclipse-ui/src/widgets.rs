//! Widgets: the pieces of a page that hold state. They are plain logic plus a `draw`, so they are tested on the host.
use crate::theme;
use alloc::string::String;
use metallium_gfx::typeface::Face;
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
}

impl TextField {
    pub fn new(max: usize) -> TextField {
        TextField { text: String::new(), cursor: 0, focused: false, max }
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
        for i in 0..=self.text.chars().count() {
            let d = (face.width(&prefix) - x).abs();
            if d < best.0 {
                best = (d, i);
            }
            if let Some(c) = self.text.chars().nth(i) {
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
        let pad = r.h / 4;
        c.fill(r, if self.focused { pal.panel_active } else { pal.panel });
        if self.focused {
            c.fill(Rect::new(r.x, r.bottom() - 3, r.w, 3), accent);
        }
        let y = r.y + (r.h - face.line_height()) / 2;
        let x = r.x + pad;
        let room = r.w - 2 * pad;
        // keep the cursor in view: when the text is wider than the field, show its end (up to the cursor)
        let before: String = self.text.chars().take(self.cursor).collect();
        let shift = (face.width(&before) - room + 4).max(0);
        let inner = c.set_clip(Rect::new(x, r.y, room, r.h).intersect(&c.clip()));
        if self.text.is_empty() {
            c.label(x, y, face, pal.subtle, 255, hint);
        } else {
            c.label(x - shift, y, face, pal.foreground, 255, &self.text);
        }
        if self.focused {
            let cx = x - shift + face.width(&before);
            c.fill(Rect::new(cx, y, 2, face.line_height()), pal.foreground);
        }
        c.set_clip(inner);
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
}
