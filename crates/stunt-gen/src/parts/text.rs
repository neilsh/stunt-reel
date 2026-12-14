//! Blocky sign lettering: each letter a 5 by 5 grid of cells, laid as [`Patch`]es on a sign's
//! face. The glyphs are typed here by hand (#2519); none is read from a game shape (#2507).

use crate::colour::Colour;
use crate::parts::bands::Patch;

/// Columns and rows of a glyph.
const CELLS: usize = 5;

/// A glyph's rows, top first, each five cells where `#` is inked.
type Glyph = (char, [&'static str; CELLS]);

/// The letters and digits a sign may spell; any other character draws as a space.
const GLYPHS: &[Glyph] = &[
    ('A', [".###.", "#...#", "#####", "#...#", "#...#"]),
    ('B', ["####.", "#...#", "####.", "#...#", "####."]),
    ('C', [".####", "#....", "#....", "#....", ".####"]),
    ('D', ["####.", "#...#", "#...#", "#...#", "####."]),
    ('E', ["#####", "#....", "####.", "#....", "#####"]),
    ('F', ["#####", "#....", "####.", "#....", "#...."]),
    ('G', [".####", "#....", "#..##", "#...#", ".###."]),
    ('H', ["#...#", "#...#", "#####", "#...#", "#...#"]),
    ('I', ["#####", "..#..", "..#..", "..#..", "#####"]),
    ('J', ["..###", "...#.", "...#.", "#..#.", ".##.."]),
    ('K', ["#...#", "#..#.", "###..", "#..#.", "#...#"]),
    ('L', ["#....", "#....", "#....", "#....", "#####"]),
    ('M', ["#...#", "##.##", "#.#.#", "#...#", "#...#"]),
    ('N', ["#...#", "##..#", "#.#.#", "#..##", "#...#"]),
    ('O', [".###.", "#...#", "#...#", "#...#", ".###."]),
    ('P', ["####.", "#...#", "####.", "#....", "#...."]),
    ('Q', [".###.", "#...#", "#.#.#", "#..#.", ".##.#"]),
    ('R', ["####.", "#...#", "####.", "#..#.", "#...#"]),
    ('S', [".####", "#....", ".###.", "....#", "####."]),
    ('T', ["#####", "..#..", "..#..", "..#..", "..#.."]),
    ('U', ["#...#", "#...#", "#...#", "#...#", ".###."]),
    ('V', ["#...#", "#...#", "#...#", ".#.#.", "..#.."]),
    ('W', ["#...#", "#...#", "#.#.#", "##.##", "#...#"]),
    ('X', ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"]),
    ('Y', ["#...#", ".#.#.", "..#..", "..#..", "..#.."]),
    ('Z', ["#####", "...#.", "..#..", ".#...", "#####"]),
    ('0', [".###.", "#..##", "#.#.#", "##..#", ".###."]),
    ('1', ["..#..", ".##..", "..#..", "..#..", ".###."]),
    ('2', ["####.", "....#", ".###.", "#....", "#####"]),
    ('3', ["####.", "....#", ".###.", "....#", "####."]),
    ('4', ["#..#.", "#..#.", "#####", "...#.", "...#."]),
    ('5', ["#####", "#....", "####.", "....#", "####."]),
    ('6', [".###.", "#....", "####.", "#...#", ".###."]),
    ('7', ["#####", "...#.", "..#..", ".#...", ".#..."]),
    ('8', [".###.", "#...#", ".###.", "#...#", ".###."]),
    ('9', [".###.", "#...#", ".####", "....#", ".###."]),
];

/// The runs of inked cells in row `r` of `c`'s glyph, as `(first column, columns)`.
fn row_runs(c: char, r: usize) -> Vec<(usize, usize)> {
    let Some((_, rows)) = GLYPHS.iter().find(|(g, _)| *g == c.to_ascii_uppercase()) else {
        return Vec::new();
    };
    let Some(row) = rows.get(r) else {
        return Vec::new();
    };
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (k, cell) in row.chars().enumerate() {
        if cell != '#' {
            continue;
        }
        match out.last_mut() {
            Some((start, n)) if *start + *n == k => *n += 1,
            _ => out.push((k, 1)),
        }
    }
    out
}

/// `text` in `ink` inside `rect`, `[s0, t0, s1, t1]` of a face `size` metres across and up.
///
/// The letters are square-celled and as big as fit with a cell's margin all round: in a line
/// when the rectangle is wider than tall, else stacked top to bottom.
#[must_use]
pub fn letters(text: &str, ink: Colour, rect: [f32; 4], size: [f32; 2]) -> Vec<Patch> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    if n == 0 {
        return Vec::new();
    }
    let [s0, t0, s1, t1] = rect;
    let (w, h) = ((s1 - s0) * size[0], (t1 - t0) * size[1]);
    let stacked = h > w;
    // Cells along and across the run of letters, a gap cell between letters and a margin cell.
    let along = (CELLS + 1) * n + 1;
    let across = CELLS + 2;
    #[expect(clippy::cast_precision_loss, reason = "a few dozen cells")]
    let (along, across) = (along as f32, across as f32);
    let cell = if stacked {
        (h / along).min(w / across)
    } else {
        (w / along).min(h / across)
    };
    if cell <= 0.0 {
        return Vec::new();
    }
    // Centre the block in the rectangle; cells in face fractions.
    let (cs, ct) = (cell / size[0].max(1e-6), cell / size[1].max(1e-6));
    let (block_s, block_t) = if stacked {
        (across * cs, along * ct)
    } else {
        (along * cs, across * ct)
    };
    let (os, ot) = (
        f32::midpoint(s0, s1) - block_s / 2.0,
        f32::midpoint(t0, t1) - block_t / 2.0,
    );
    let mut out = Vec::new();
    for (i, &c) in chars.iter().enumerate() {
        for r in 0..CELLS {
            for (col, len) in row_runs(c, r) {
                #[expect(clippy::cast_precision_loss, reason = "a few dozen cells")]
                let (i, r, col, len) = (i as f32, r as f32, col as f32, len as f32);
                let first = 1.0 + i * (CELLS as f32 + 1.0);
                let rect = if stacked {
                    // Letter i from the top; its rows top first.
                    let top = ot + block_t - (first * ct);
                    let row_top = top - r * ct;
                    [
                        os + (1.0 + col) * cs,
                        row_top - ct,
                        os + (1.0 + col + len) * cs,
                        row_top,
                    ]
                } else {
                    let left = os + first * cs;
                    let row_top = ot + block_t - (1.0 + r) * ct;
                    [
                        left + col * cs,
                        row_top - ct,
                        left + (col + len) * cs,
                        row_top,
                    ]
                };
                out.push(Patch::new(rect, ink));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_five_by_five() {
        for (c, rows) in GLYPHS {
            assert!(rows.iter().all(|r| r.len() == CELLS), "{c}");
        }
    }

    #[test]
    fn letters_stay_in_their_rectangle_and_stack_when_tall() {
        let rect = [0.2, 0.6, 0.8, 0.9];
        for (size, text) in [([10.0, 4.0], "BIJOU"), ([4.0, 12.0], "PARK")] {
            let p = letters(text, Colour([255, 255, 255]), rect, size);
            assert!(!p.is_empty());
            for q in &p {
                let [s0, t0, s1, t1] = q.rect;
                assert!(
                    s0 >= 0.2 - 1e-5 && s1 <= 0.8 + 1e-5,
                    "{text} s {:?}",
                    q.rect
                );
                assert!(
                    t0 >= 0.6 - 1e-5 && t1 <= 0.9 + 1e-5,
                    "{text} t {:?}",
                    q.rect
                );
            }
        }
        let wide = letters("I", Colour([0; 3]), [0.0, 0.0, 1.0, 1.0], [10.0, 1.0]);
        let tall = letters("II", Colour([0; 3]), [0.0, 0.0, 1.0, 1.0], [1.0, 10.0]);
        assert!(wide.len() == 5 && tall.len() == 10, "I is a run a row");
        let top = tall.iter().map(|p| p.rect[3]).fold(0.0, f32::max);
        let first_top = tall.iter().take(3).map(|p| p.rect[3]).fold(0.0, f32::max);
        assert!((top - first_top).abs() < 1e-6, "the first letter is on top");
    }
}
