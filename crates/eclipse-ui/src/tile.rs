//! Tile sizes and the grid they pack into: rows of unit cells filled column by column, as the Metro start screen does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileSize {
    /// 1 x 1 unit.
    Small,
    /// 2 x 2.
    Medium,
    /// 4 x 2.
    Wide,
    /// 4 x 4.
    Large,
}

impl TileSize {
    pub const fn cells(self) -> (i32, i32) {
        match self {
            TileSize::Small => (1, 1),
            TileSize::Medium => (2, 2),
            TileSize::Wide => (4, 2),
            TileSize::Large => (4, 4),
        }
    }
}

/// Where a tile goes: cell column and row of its top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// A grid of `rows` unit rows (the screen's height decides it; Metro uses 4 or 6 for tiles of 2-wide groups). Places `sizes` in order, each in the first free
/// spot scanning columns left to right and rows top to bottom, and writes the cells to `out`. Returns the number of columns used.
pub fn pack(rows: i32, sizes: &[TileSize], out: &mut [Cell]) -> i32 {
    // occupied[col][row] for up to 64 columns
    let mut occ = [0u64; 64];
    let mut used = 0;
    for (i, &s) in sizes.iter().enumerate().take(out.len()) {
        let (w, h) = s.cells();
        'find: for col in 0..64 - w {
            for row in 0..=(rows - h).max(0) {
                if h > rows {
                    break 'find;
                }
                let mask = ((1u64 << h) - 1) << row;
                if (0..w).all(|dx| occ[(col + dx) as usize] & mask == 0) {
                    for dx in 0..w {
                        occ[(col + dx) as usize] |= mask;
                    }
                    out[i] = Cell { col, row };
                    used = used.max(col + w);
                    break 'find;
                }
            }
        }
    }
    used
}

/// The same packing for a screen that scrolls down: `cols` unit columns across, tiles flowing in rows (left to right, then down). Returns the number of rows used.
/// (It is `pack` with the axes swapped: a tile of `w x h` cells is packed as `h x w` into `cols` rows, and the answers are swapped back.)
pub fn pack_rows(cols: i32, sizes: &[TileSize], out: &mut [Cell]) -> i32 {
    // Every tile must fit across: a wide or large tile needs 4 columns.
    let mut occ = [0u64; 64]; // occ[row] = bitmask of the occupied columns (up to 64 columns)
    let mut used = 0;
    for (i, &s) in sizes.iter().enumerate().take(out.len()) {
        let (w, h) = s.cells();
        if w > cols || cols > 64 {
            continue;
        }
        'find: for row in 0..64 - h {
            for col in 0..=(cols - w) {
                let mask = ((1u64 << w) - 1) << col;
                if (0..h).all(|dy| occ[(row + dy) as usize] & mask == 0) {
                    for dy in 0..h {
                        occ[(row + dy) as usize] |= mask;
                    }
                    out[i] = Cell { col, row };
                    used = used.max(row + h);
                    break 'find;
                }
            }
        }
    }
    used
}

/// The pixel rectangle `(x, y, w, h)` of a tile, given the unit and gutter (a tile spans its cells and the gutters between them).
pub fn rect(cell: Cell, size: TileSize, unit: i32, gutter: i32) -> (i32, i32, i32, i32) {
    let (w, h) = size.cells();
    let pitch = unit + gutter;
    (cell.col * pitch, cell.row * pitch, w * pitch - gutter, h * pitch - gutter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use TileSize::*;
    #[test]
    fn packs_like_the_start_screen() {
        let mut c = [Cell { col: 0, row: 0 }; 6];
        let cols = pack(4, &[Wide, Medium, Medium, Small, Small, Small], &mut c);
        assert_eq!(c[0], Cell { col: 0, row: 0 }); // a wide tile on top ...
        assert_eq!(c[1], Cell { col: 0, row: 2 }); // ... two mediums under it
        assert_eq!(c[2], Cell { col: 2, row: 2 });
        assert_eq!(c[3], Cell { col: 4, row: 0 }); // the next column group
        assert_eq!(c[4], Cell { col: 4, row: 1 });
        assert_eq!(c[5], Cell { col: 4, row: 2 });
        assert_eq!(cols, 5);
    }
    #[test]
    fn tiles_do_not_overlap() {
        let sizes = [Large, Wide, Small, Medium, Wide, Small, Small, Medium, Large, Small];
        let mut c = [Cell { col: 0, row: 0 }; 10];
        pack(6, &sizes, &mut c);
        for i in 0..10 {
            for j in i + 1..10 {
                let (a, b) = (rect(c[i], sizes[i], 1, 0), rect(c[j], sizes[j], 1, 0));
                let apart = a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1;
                assert!(apart, "{i} and {j} overlap");
            }
        }
    }
    #[test]
    fn rows_flow_left_to_right_then_down() {
        let mut c = [Cell { col: 0, row: 0 }; 5];
        let rows = pack_rows(4, &[Wide, Medium, Medium, Small, Small], &mut c);
        assert_eq!(c[0], Cell { col: 0, row: 0 }); // a wide tile fills the first two rows
        assert_eq!(c[1], Cell { col: 0, row: 2 });
        assert_eq!(c[2], Cell { col: 2, row: 2 });
        assert_eq!(c[3], Cell { col: 0, row: 4 });
        assert_eq!(c[4], Cell { col: 1, row: 4 });
        assert_eq!(rows, 5);
    }
    #[test]
    fn a_tile_wider_than_the_screen_is_skipped_not_overlapped() {
        let mut c = [Cell { col: 9, row: 9 }; 2];
        pack_rows(2, &[Wide, Small], &mut c);
        assert_eq!(c[0], Cell { col: 9, row: 9 }); // untouched
        assert_eq!(c[1], Cell { col: 0, row: 0 });
    }
    #[test]
    fn pixel_rect_spans_the_gutter() {
        assert_eq!(rect(Cell { col: 2, row: 0 }, Medium, 120, 8), (256, 0, 248, 248));
    }
}
