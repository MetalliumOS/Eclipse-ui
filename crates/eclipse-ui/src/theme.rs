//! The look: flat colour, one accent, large light type. Colours are 0xRRGGBB.
pub const BACKGROUND: u32 = 0x000000;
pub const FOREGROUND: u32 = 0xFFFFFF;
pub const SUBTLE: u32 = 0x9A9A9A;

/// The accent colours a user can choose from (Metro's palette).
pub const ACCENTS: [u32; 8] = [0x0078D7, 0x008A00, 0xE51400, 0xFA6800, 0x6A00FF, 0xD80073, 0x00ABA9, 0x76608A];

/// Spacing: tiles sit on a square grid with a gutter, and a page has a margin.
pub const TILE_UNIT: i32 = 120; // a small tile is one unit square
pub const GUTTER: i32 = 8;
pub const MARGIN: i32 = 40;
/// Page titles are drawn at this scale of the bitmap font (large, light, left-aligned).
pub const TITLE_SCALE: i32 = 5;

/// The colours of a page, which follow the user's theme and contrast settings (`eclipse_proto::setting::THEME`, `HIGH_CONTRAST`). The constants above are the dark palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: u32,
    pub foreground: u32,
    /// Secondary text: captions, hints, values.
    pub subtle: u32,
    /// A flat panel a little off the background (a text field, a switch's track, a status line).
    pub panel: u32,
    /// The same panel while it is pressed or has the keyboard.
    pub panel_active: u32,
    /// Thin rules and inactive marks (page dots, dividers).
    pub line: u32,
    /// Controls that do nothing (yet): dimmed, in every contrast.
    pub disabled: u32,
}

impl Palette {
    pub const DARK: Palette = Palette { background: BACKGROUND, foreground: FOREGROUND, subtle: SUBTLE, panel: 0x1A1A1A, panel_active: 0x262626, line: 0x404040, disabled: 0x6A6A6A };
    pub const LIGHT: Palette = Palette { background: 0xFFFFFF, foreground: 0x000000, subtle: 0x5F5F5F, panel: 0xE6E6E6, panel_active: 0xD4D4D4, line: 0xB0B0B0, disabled: 0xA0A0A0 };

    /// The palette for a theme (`setting::DARK` 0 or `LIGHT` 1) and contrast. High contrast draws secondary text in the foreground colour and makes panels and rules stand out.
    pub fn new(theme: u32, high_contrast: bool) -> Palette {
        let mut p = if theme == 1 { Palette::LIGHT } else { Palette::DARK };
        if high_contrast {
            p.subtle = p.foreground;
            p.line = p.foreground;
            // (dimmed controls stay dimmed, but less so: they must still be readable)
            if theme == 1 {
                p.panel = 0xD0D0D0;
                p.panel_active = 0xB8B8B8;
                p.disabled = 0x707070;
            } else {
                p.panel = 0x303030;
                p.panel_active = 0x484848;
                p.disabled = 0x8C8C8C;
            }
        }
        p
    }
}

impl Default for Palette {
    fn default() -> Palette {
        Palette::DARK
    }
}

/// The colour of text drawn on top of an accent-coloured block (a tile, a selected choice): white, which every accent in [`ACCENTS`] is dark enough for.
pub const ON_ACCENT: u32 = 0xFFFFFF;

/// What a program draws with, as the user chose it: the accent, the theme, the contrast and the text size. Keep one, hand it every SETTING event
/// (`eclipse_proto::ev::SETTING`: `a` key, `b` value) with [`Look::apply`], and draw with [`Look::pal`], [`Look::accent`] and [`Look::fonts`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Look {
    pub accent_index: usize,
    pub theme: u32,
    pub high_contrast: bool,
    pub text_size: u32,
}

/// The setting keys [`Look`] follows (`eclipse_proto::setting`; repeated here because the toolkit does not depend on the protocol).
pub mod keys {
    pub const ACCENT: u32 = 1;
    pub const THEME: u32 = 3;
    pub const TEXT_SIZE: u32 = 4;
    pub const HIGH_CONTRAST: u32 = 9;
}

impl Look {
    /// A look starting with accent `accent_index` and everything else as the defaults.
    pub fn with_accent(accent_index: usize) -> Look {
        Look { accent_index, ..Look::default() }
    }

    /// A setting changed. Returns whether this look changed (draw again).
    pub fn apply(&mut self, key: u32, value: u32) -> bool {
        let before = *self;
        match key {
            keys::ACCENT => self.accent_index = value as usize % ACCENTS.len(),
            keys::THEME => self.theme = value,
            keys::TEXT_SIZE => self.text_size = value.min(2),
            keys::HIGH_CONTRAST => self.high_contrast = value != 0,
            _ => {}
        }
        *self != before
    }

    pub fn pal(&self) -> Palette {
        Palette::new(self.theme, self.high_contrast)
    }

    pub fn accent(&self) -> u32 {
        ACCENTS[self.accent_index % ACCENTS.len()]
    }

    pub fn fonts(&self, m: &crate::metrics::Metrics) -> crate::fonts::Fonts {
        crate::fonts::Fonts::sized(m, self.text_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palettes_differ_where_they_should() {
        assert_eq!(Palette::new(0, false), Palette::DARK);
        assert_eq!(Palette::new(1, false), Palette::LIGHT);
        assert_eq!(Palette::new(7, false), Palette::DARK, "an unknown theme is dark");
        let hc = Palette::new(0, true);
        assert_eq!(hc.subtle, hc.foreground);
        assert_ne!(hc.panel, Palette::DARK.panel);
        assert_ne!(hc.disabled, hc.foreground, "a dimmed control still looks dimmed in high contrast");
        let hl = Palette::new(1, true);
        assert_eq!((hl.background, hl.subtle), (0xFFFFFF, 0x000000));
    }

    #[test]
    fn a_look_follows_the_settings_it_knows_and_ignores_the_rest() {
        let mut l = Look::with_accent(6);
        assert_eq!(l.accent(), ACCENTS[6]);
        assert!(l.apply(keys::THEME, 1));
        assert!(!l.apply(keys::THEME, 1), "the same value is no change");
        assert_eq!(l.pal(), Palette::LIGHT);
        assert!(l.apply(keys::HIGH_CONTRAST, 1));
        assert_eq!(l.pal().subtle, 0x000000);
        assert!(l.apply(keys::TEXT_SIZE, 9));
        assert_eq!(l.text_size, 2);
        assert!(!l.apply(2, 12345), "the name is not part of the look");
        assert!(!l.apply(99, 1));
    }
}
