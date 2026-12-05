//! The on-screen keyboard's look and layout, shared by everything that shows one (the shell's pages and the greeter): four rows of flat squares on a black panel, three layers
//! (letters, symbols, more symbols: together every printable ASCII character), the pressed key and an active Shift in the user's accent colour. What a key *sends* is the user's
//! business (the shell turns it into key events, the greeter into its own keys); this module only says where keys are, which key a point is on, and how they look.
use crate::fonts::{text_centered, Fonts};
use alloc::vec::Vec;
use metallium_gfx::{Canvas, Rect};

const PANEL: u32 = 0x000000;
const KEY: u32 = 0x333333;
const KEY_SPECIAL: u32 = 0x1F1F1F;
const INK: u32 = 0xE6E6E6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Ch(char),
    Space,
    Shift,
    Back,
    Enter,
    /// Switch between letters and symbols.
    Layer,
    /// Switch between the two symbol layers.
    More,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct State {
    pub symbols: bool,
    pub shift: bool,
    /// With `symbols`: the second symbol layer.
    pub more: bool,
}

impl State {
    /// What pressing `k` does to the panel (Shift is one-shot: a character lets go of it). Returns nothing; the caller decides what a key sends.
    pub fn press(&mut self, k: Key) {
        match k {
            Key::Shift => self.shift = !self.shift,
            Key::Layer => *self = State { symbols: !self.symbols, ..State::default() },
            Key::More => {
                self.more = !self.more;
                self.shift = false;
            }
            Key::Ch(_) => self.shift = false,
            Key::Space | Key::Back | Key::Enter => {}
        }
    }
}

const LETTERS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
const SYMBOLS: [&str; 3] = ["1234567890", "@#$%&-+()", "!?\":;_/"];
const MORE: [&str; 3] = ["[]{}<>^~|\\", "`'*=+-_/:", "$%&@#!?"];

/// The height of the panel for a screen (four rows of keys and the gaps between them).
pub fn height(screen_w: i32, screen_h: i32) -> i32 {
    let row = row_height(screen_w, screen_h);
    4 * row + 5 * gap(row)
}

fn row_height(w: i32, h: i32) -> i32 {
    (w.min(h) / 8).clamp(44, 80)
}

fn gap(row: i32) -> i32 {
    (row / 16).max(2)
}

/// Every key of the panel `area` shows in this state, with its rectangle. Rows are laid out in half-key units: twenty across.
pub fn layout(area: Rect, st: State) -> Vec<(Rect, Key)> {
    let row = (area.h - 5 * gap(area.h / 4)) / 4;
    let g = gap(row);
    let unit = (area.w - 2 * g) as i64;
    let mut out = Vec::new();
    // a key spanning `from..from + span` half units of row `r`
    let mut put = |r: i32, from: i32, span: i32, k: Key| {
        let x0 = area.x + g + (unit * from as i64 / 20) as i32;
        let x1 = area.x + g + (unit * (from + span) as i64 / 20) as i32;
        out.push((Rect::new(x0 + g / 2, area.y + g + r * (row + g), x1 - x0 - g, row), k));
    };
    let rows = match (st.symbols, st.more) {
        (false, _) => LETTERS,
        (true, false) => SYMBOLS,
        (true, true) => MORE,
    };
    let upper = |c: char| if st.shift && !st.symbols { c.to_ascii_uppercase() } else { c };
    for (i, c) in rows[0].chars().enumerate() {
        put(0, i as i32 * 2, 2, Key::Ch(upper(c)));
    }
    for (i, c) in rows[1].chars().enumerate() {
        put(1, 1 + i as i32 * 2, 2, Key::Ch(upper(c)));
    }
    // (the third row: Shift, or on the symbol layers the key to the other symbol layer, then seven or eight keys, then Backspace)
    if st.symbols {
        put(2, 0, 3, Key::More);
    } else {
        put(2, 0, 3, Key::Shift);
    }
    for (i, c) in rows[2].chars().enumerate() {
        put(2, 3 + i as i32 * 2, 2, Key::Ch(upper(c)));
    }
    put(2, 17, 3, Key::Back);
    put(3, 0, 3, Key::Layer);
    put(3, 3, 2, Key::Ch(','));
    put(3, 5, 9, Key::Space);
    put(3, 14, 2, Key::Ch('.'));
    put(3, 16, 4, Key::Enter);
    out
}

/// The key under a point.
pub fn hit(area: Rect, st: State, x: i32, y: i32) -> Option<(Rect, Key)> {
    layout(area, st).into_iter().find(|(r, _)| r.contains(x, y))
}

fn p(x: i32, y: i32) -> (i32, i32) {
    (x * 16, y * 16)
}

/// Draw the panel. A pressed key and an active Shift take the user's accent colour, as a tile would. `enter` is the label of the Enter key.
pub fn draw(c: &mut Canvas, area: Rect, st: State, down: Option<Key>, f: &Fonts, accent: u32, enter: &str) {
    c.fill(area, PANEL);
    for (r, k) in layout(area, st) {
        let special = matches!(k, Key::Shift | Key::Back | Key::Enter | Key::Layer | Key::More);
        let colour = if Some(k) == down || (k == Key::Shift && st.shift) { accent } else if special { KEY_SPECIAL } else { KEY };
        c.fill(r, colour); // flat squares, as tiles are
        let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
        let arm = r.h / 5;
        match k {
            Key::Ch(ch) => {
                let mut b = [0u8; 4];
                text_centered(c, r, f.title, INK, ch.encode_utf8(&mut b));
            }
            Key::Space => {}
            Key::Layer => text_centered(c, r, f.body, INK, if st.symbols { "abc" } else { "123" }),
            Key::More => text_centered(c, r, f.body, INK, if st.more { "123" } else { "=\\<" }),
            Key::Enter => text_centered(c, r, f.body, INK, enter),
            Key::Back => {
                // a left arrow
                c.line(p(cx - arm, cy), p(cx + arm, cy), 3 * 16, INK, 255);
                c.line(p(cx - arm, cy), p(cx - arm / 2, cy - arm / 2), 3 * 16, INK, 255);
                c.line(p(cx - arm, cy), p(cx - arm / 2, cy + arm / 2), 3 * 16, INK, 255);
            }
            Key::Shift => {
                // an up arrow
                c.line(p(cx, cy + arm), p(cx, cy - arm), 3 * 16, INK, 255);
                c.line(p(cx, cy - arm), p(cx - arm / 2, cy - arm / 2), 3 * 16, INK, 255);
                c.line(p(cx, cy - arm), p(cx + arm / 2, cy - arm / 2), 3 * 16, INK, 255);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_printable_character_can_be_typed() {
        let mut seen = [false; 128];
        for (symbols, more) in [(false, false), (true, false), (true, true)] {
            for shift in [false, true] {
                for (_, k) in layout(Rect::new(0, 0, 1000, height(1000, 700)), State { symbols, shift, more }) {
                    match k {
                        Key::Ch(c) => seen[c as usize] = true,
                        Key::Space => seen[b' ' as usize] = true,
                        _ => {}
                    }
                }
            }
        }
        let missing: Vec<char> = (0x20u8..0x7f).filter(|&c| !seen[c as usize]).map(|c| c as char).collect();
        assert!(missing.is_empty(), "cannot type {missing:?}");
    }

    #[test]
    fn keys_fit_the_panel_and_do_not_overlap_on_every_layer() {
        for (w, h) in [(360, 640), (1024, 768), (1080, 2400), (1920, 1080)] {
            let area = Rect::new(0, 100, w, height(w, h));
            for st in [State::default(), State { shift: true, ..State::default() }, State { symbols: true, ..State::default() }, State { symbols: true, more: true, shift: false }] {
                let keys = layout(area, st);
                for (i, (a, ka)) in keys.iter().enumerate() {
                    assert!(a.x >= 0 && a.right() <= w && a.y >= area.y && a.bottom() <= area.bottom(), "{w}x{h} {ka:?}");
                    for (b, kb) in &keys[i + 1..] {
                        assert!(a.right() <= b.x || b.right() <= a.x || a.bottom() <= b.y || b.bottom() <= a.y, "{ka:?} overlaps {kb:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_state_follows_shift_the_layers_and_characters() {
        let mut s = State::default();
        s.press(Key::Shift);
        assert!(s.shift);
        s.press(Key::Ch('a'));
        assert!(!s.shift, "shift is one-shot");
        s.press(Key::Layer);
        s.press(Key::More);
        assert_eq!(s, State { symbols: true, more: true, shift: false });
        s.press(Key::Layer);
        assert_eq!(s, State::default(), "back to the letters, the symbol layer forgotten");
    }
}
