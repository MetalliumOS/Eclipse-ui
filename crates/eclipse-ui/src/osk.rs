//! The on-screen keyboard's look and layout, shared by everything that shows one (the shell's pages and the greeter): four rows of flat squares on a panel in the theme's colours, three layers
//! (letters, symbols, more symbols: together every printable ASCII character), the pressed key and an active Shift in the user's accent colour. What a key *sends* is the user's
//! business (the shell turns it into key events, the greeter into its own keys); this module only says where keys are, which key a point is on, and how they look.
use crate::fonts::{record_text_centered, Fonts};
use crate::metro::dr;
use metallium_draw::{CommandList, Full};
use crate::theme::Palette;
use alloc::vec::Vec;
use metallium_gfx::{Canvas, Rect};

/// The keyboard's colours for a theme: the panel the keys sit on (it shows in the gaps), a letter key, a special key (Shift, Back, Enter, the layer keys) and the ink.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Colours {
    pub panel: u32,
    pub key: u32,
    pub special: u32,
    pub ink: u32,
}

impl Colours {
    /// Black panel, dark keys.
    pub const DARK: Colours = Colours { panel: 0x000000, key: 0x333333, special: 0x1F1F1F, ink: 0xE6E6E6 };

    /// For a palette: the dark theme keeps its own fixed colours; a light theme takes the palette's (the panel is its rule colour, so high contrast gives black gaps between white keys).
    pub fn of(pal: &Palette) -> Colours {
        if pal.background & 0xFF > 0x80 {
            Colours { panel: pal.line, key: pal.background, special: pal.panel_active, ink: pal.foreground }
        } else {
            Colours::DARK
        }
    }
}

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

/// Draw the panel in the palette's colours (see [`Colours::of`]). A pressed key and an active Shift take the user's accent colour, as a tile would. `enter` is the label of the Enter key.
pub fn draw(c: &mut Canvas, area: Rect, st: State, down: Option<Key>, f: &Fonts, pal: &Palette, accent: u32, enter: &str) {
    let mut l = CommandList::new();
    let _ = record(&mut l, area, st, down, f, pal, accent, enter);
    crate::metro::run(&l, c);
}

/// [`draw`] recorded into a command list (see `metallium-draw`): flat squares, the labels, and the two arrows as lines.
pub fn record(l: &mut CommandList, area: Rect, st: State, down: Option<Key>, f: &Fonts, pal: &Palette, accent: u32, enter: &str) -> Result<(), Full> {
    let Colours { panel, key, special: key_special, ink } = Colours::of(pal);
    l.fill(dr(area), panel)?;
    let arrow = |l: &mut CommandList, a: (i32, i32), b: (i32, i32)| l.line(p(a.0, a.1), p(b.0, b.1), 3 * 16, ink, 255);
    for (r, k) in layout(area, st) {
        let special = matches!(k, Key::Shift | Key::Back | Key::Enter | Key::Layer | Key::More);
        let colour = if Some(k) == down || (k == Key::Shift && st.shift) { accent } else if special { key_special } else { key };
        l.fill(dr(r), colour)?; // flat squares, as tiles are
        let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
        let arm = r.h / 5;
        match k {
            Key::Ch(ch) => {
                let mut b = [0u8; 4];
                record_text_centered(l, r, f.title, ink, ch.encode_utf8(&mut b))?;
            }
            Key::Space => {}
            Key::Layer => record_text_centered(l, r, f.body, ink, if st.symbols { "abc" } else { "123" })?,
            Key::More => record_text_centered(l, r, f.body, ink, if st.more { "123" } else { "=\\<" })?,
            Key::Enter => record_text_centered(l, r, f.body, ink, enter)?,
            Key::Back => {
                // a left arrow
                arrow(l, (cx - arm, cy), (cx + arm, cy))?;
                arrow(l, (cx - arm, cy), (cx - arm / 2, cy - arm / 2))?;
                arrow(l, (cx - arm, cy), (cx - arm / 2, cy + arm / 2))?;
            }
            Key::Shift => {
                // an up arrow
                arrow(l, (cx, cy + arm), (cx, cy - arm))?;
                arrow(l, (cx, cy - arm), (cx - arm / 2, cy - arm / 2))?;
                arrow(l, (cx, cy - arm), (cx + arm / 2, cy - arm / 2))?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dark_theme_keeps_its_colours_and_the_light_theme_has_light_keys() {
        use crate::theme::Palette;
        assert_eq!(Colours::of(&Palette::DARK), Colours::DARK);
        assert_eq!(Colours::of(&Palette::new(0, true)), Colours::DARK, "high contrast dark is the same keyboard");
        let l = Colours::of(&Palette::LIGHT);
        assert_eq!((l.key, l.ink), (0xFFFFFF, 0x000000), "white keys, black ink");
        assert_ne!(l.panel, l.key, "the gaps between keys show");
        assert_ne!(l.special, l.key, "special keys are told apart");
        let hc = Colours::of(&Palette::new(1, true));
        assert_eq!((hc.panel, hc.key), (0x000000, 0xFFFFFF), "high contrast light: black gaps between white keys");
    }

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
