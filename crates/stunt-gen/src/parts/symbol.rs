//! Sign symbols (#2559): pictograms that say what a building is, in place of words.
//!
//! Each is a 7 by 7 grid of cells laid as [`Patch`]es on a sign's face, typed here by hand; none
//! is read from a game shape (#2507).

use serde::Deserialize;

use crate::colour::Colour;
use crate::parts::bands::Patch;

/// Columns and rows of a symbol.
const CELLS: usize = 7;

/// A pictogram for a sign.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Symbol {
    /// A five-pointed star: shows, a stage.
    Star,
    /// A bed: rooms to stay in.
    Bed,
    /// A shopping cart: a shop.
    Cart,
    /// A braced crate: goods stored.
    Crate,
    /// A pillared front under a pediment: a civic hall.
    Columns,
    /// A gear: works, offices.
    Gear,
    /// A cup on a saucer: a cafe.
    Cup,
    /// A fuel pump: a station.
    Pump,
    /// A tall letter H: a hospital (#2559 D8).
    H,
    /// A plain equal-armed cross: a pharmacy.
    Cross,
    /// A cowboy hat: a tall creased crown over a wide brim curling up at the ends.
    Hat,
    /// A water drop: a point at the top swelling to a round bulb at the bottom.
    Drop,
}

impl Symbol {
    /// The symbol's rows, top first, each seven cells where `#` is inked.
    const fn rows(self) -> [&'static str; CELLS] {
        match self {
            Self::Star => [
                "...#...", "..###..", "#######", ".#####.", "..###..", ".##.##.", "##...##",
            ],
            Self::Bed => [
                ".......", "#......", "#.###..", "#######", "#######", "#.....#", "#.....#",
            ],
            Self::Cart => [
                "##.....", ".######", ".#####.", ".#####.", "..####.", ".......", "..#..#.",
            ],
            Self::Crate => [
                "#######", "##...##", "#.#.#.#", "#..#..#", "#.#.#.#", "##...##", "#######",
            ],
            Self::Columns => [
                "...#...", "..###..", "#######", ".......", ".#.#.#.", ".#.#.#.", "#######",
            ],
            Self::Gear => [
                "..#.#..", ".#####.", "###.###", "##...##", "###.###", ".#####.", "..#.#..",
            ],
            Self::Cup => [
                ".......", "#####..", "#####.#", "#####.#", "#####..", ".###...", "#######",
            ],
            Self::H => [
                "##...##", "##...##", "##...##", "#######", "##...##", "##...##", "##...##",
            ],
            Self::Cross => [
                "..###..", "..###..", "#######", "#######", "#######", "..###..", "..###..",
            ],
            Self::Pump => [
                "####...", "#..#.#.", "####..#", "####..#", "####.##", "####...", "#####..",
            ],
            Self::Hat => [
                ".##.##.", ".#####.", ".#####.", ".#####.", "#.###.#", "..###..", ".......",
            ],
            Self::Drop => [
                "...#...", "..###..", "..###..", ".#####.", ".#####.", ".#####.", "..###..",
            ],
        }
    }
}

/// `count` copies of `symbol` in `ink`, in a row centred in `rect` (`[s0, t0, s1, t1]` of a face
/// `size` metres across and up), square-celled with a cell's gap between them and round them.
#[must_use]
pub fn symbols(
    symbol: Symbol,
    count: u8,
    ink: Colour,
    rect: [f32; 4],
    size: [f32; 2],
) -> Vec<Patch> {
    let n = usize::from(count.max(1));
    let [s0, t0, s1, t1] = rect;
    let (w, h) = ((s1 - s0) * size[0], (t1 - t0) * size[1]);
    #[expect(clippy::cast_precision_loss, reason = "a few dozen cells")]
    let (along, across) = (((CELLS + 1) * n + 1) as f32, (CELLS + 2) as f32);
    let cell = (w / along).min(h / across);
    if cell <= 0.0 {
        return Vec::new();
    }
    let (cs, ct) = (cell / size[0].max(1e-6), cell / size[1].max(1e-6));
    let (os, ot) = (
        f32::midpoint(s0, s1) - along * cs / 2.0,
        f32::midpoint(t0, t1) - across * ct / 2.0,
    );
    let mut out = Vec::new();
    for i in 0..n {
        for (r, row) in symbol.rows().iter().enumerate() {
            for (col, c) in row.chars().enumerate() {
                if c != '#' {
                    continue;
                }
                #[expect(clippy::cast_precision_loss, reason = "a few dozen cells")]
                let (i, r, col) = (i as f32, r as f32, col as f32);
                let left = os + (1.0 + i * (CELLS as f32 + 1.0) + col) * cs;
                let top = ot + (across - 1.0 - r) * ct;
                out.push(Patch::new([left, top - ct, left + cs, top], ink));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Symbol; 12] = [
        Symbol::Star,
        Symbol::Bed,
        Symbol::Cart,
        Symbol::Crate,
        Symbol::Columns,
        Symbol::Gear,
        Symbol::Cup,
        Symbol::Pump,
        Symbol::H,
        Symbol::Cross,
        Symbol::Hat,
        Symbol::Drop,
    ];

    #[test]
    fn every_symbol_is_seven_by_seven() {
        for s in ALL {
            assert!(s.rows().iter().all(|r| r.len() == CELLS), "{s:?}");
        }
    }

    #[test]
    fn symbols_stay_in_their_rectangle() {
        let rect = [0.2, 0.6, 0.8, 0.9];
        for s in ALL {
            for count in 1..=3 {
                let p = symbols(s, count, Colour([255; 3]), rect, [10.0, 4.0]);
                assert!(!p.is_empty(), "{s:?}");
                for q in &p {
                    let [s0, t0, s1, t1] = q.rect;
                    assert!(s0 >= 0.2 - 1e-5 && s1 <= 0.8 + 1e-5, "{s:?} s {:?}", q.rect);
                    assert!(t0 >= 0.6 - 1e-5 && t1 <= 0.9 + 1e-5, "{s:?} t {:?}", q.rect);
                }
            }
        }
    }
}
