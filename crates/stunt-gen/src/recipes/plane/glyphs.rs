//! A stroke font for painted codes (#1961): each character a few straight strokes on a 4 by 6
//! grid, `x` right and `y` up. Our own design.

/// A stroke: from one grid point to another.
type Stroke = [[f32; 2]; 2];

/// The grid's width and height.
pub(super) const CELL: [f32; 2] = [4.0, 6.0];

/// The distance from one character's left edge to the next's, in grid units.
const ADVANCE: f32 = 6.0;

/// The strokes of `c`, or none for a character [`super::spec::Code`] does not allow.
#[expect(
    clippy::too_many_lines,
    reason = "a table of the 37 characters a code allows"
)]
pub(super) fn glyph(c: char) -> &'static [Stroke] {
    const BOX: [Stroke; 4] = [
        [[0.0, 0.0], [4.0, 0.0]],
        [[4.0, 0.0], [4.0, 6.0]],
        [[4.0, 6.0], [0.0, 6.0]],
        [[0.0, 6.0], [0.0, 0.0]],
    ];
    match c {
        'A' => &[
            [[0.0, 0.0], [0.0, 4.0]],
            [[0.0, 4.0], [2.0, 6.0]],
            [[2.0, 6.0], [4.0, 4.0]],
            [[4.0, 4.0], [4.0, 0.0]],
            [[0.0, 3.0], [4.0, 3.0]],
        ],
        'B' => &[
            [[0.0, 0.0], [0.0, 6.0]],
            [[0.0, 6.0], [3.0, 6.0]],
            [[3.0, 6.0], [4.0, 5.0]],
            [[4.0, 5.0], [4.0, 4.0]],
            [[4.0, 4.0], [3.0, 3.0]],
            [[0.0, 3.0], [3.0, 3.0]],
            [[3.0, 3.0], [4.0, 2.0]],
            [[4.0, 2.0], [4.0, 1.0]],
            [[4.0, 1.0], [3.0, 0.0]],
            [[3.0, 0.0], [0.0, 0.0]],
        ],
        'C' => &[
            [[4.0, 6.0], [0.0, 6.0]],
            [[0.0, 6.0], [0.0, 0.0]],
            [[0.0, 0.0], [4.0, 0.0]],
        ],
        'D' => &[
            [[0.0, 0.0], [0.0, 6.0]],
            [[0.0, 6.0], [2.0, 6.0]],
            [[2.0, 6.0], [4.0, 4.0]],
            [[4.0, 4.0], [4.0, 2.0]],
            [[4.0, 2.0], [2.0, 0.0]],
            [[2.0, 0.0], [0.0, 0.0]],
        ],
        'E' => &[
            [[4.0, 6.0], [0.0, 6.0]],
            [[0.0, 6.0], [0.0, 0.0]],
            [[0.0, 0.0], [4.0, 0.0]],
            [[0.0, 3.0], [3.0, 3.0]],
        ],
        'F' => &[
            [[4.0, 6.0], [0.0, 6.0]],
            [[0.0, 6.0], [0.0, 0.0]],
            [[0.0, 3.0], [3.0, 3.0]],
        ],
        'G' => &[
            [[4.0, 6.0], [0.0, 6.0]],
            [[0.0, 6.0], [0.0, 0.0]],
            [[0.0, 0.0], [4.0, 0.0]],
            [[4.0, 0.0], [4.0, 3.0]],
            [[4.0, 3.0], [2.0, 3.0]],
        ],
        'H' => &[
            [[0.0, 0.0], [0.0, 6.0]],
            [[4.0, 0.0], [4.0, 6.0]],
            [[0.0, 3.0], [4.0, 3.0]],
        ],
        'I' => &[
            [[2.0, 0.0], [2.0, 6.0]],
            [[1.0, 6.0], [3.0, 6.0]],
            [[1.0, 0.0], [3.0, 0.0]],
        ],
        'J' => &[
            [[4.0, 6.0], [4.0, 0.0]],
            [[4.0, 0.0], [0.0, 0.0]],
            [[0.0, 0.0], [0.0, 2.0]],
        ],
        'K' => &[
            [[0.0, 0.0], [0.0, 6.0]],
            [[0.0, 3.0], [4.0, 6.0]],
            [[0.0, 3.0], [4.0, 0.0]],
        ],
        'L' => &[[[0.0, 6.0], [0.0, 0.0]], [[0.0, 0.0], [4.0, 0.0]]],
        'M' => &[
            [[0.0, 0.0], [0.0, 6.0]],
            [[0.0, 6.0], [2.0, 3.0]],
            [[2.0, 3.0], [4.0, 6.0]],
            [[4.0, 6.0], [4.0, 0.0]],
        ],
        'N' => &[
            [[0.0, 0.0], [0.0, 6.0]],
            [[0.0, 6.0], [4.0, 0.0]],
            [[4.0, 0.0], [4.0, 6.0]],
        ],
        'O' => &BOX,
        'P' => &[
            [[0.0, 0.0], [0.0, 6.0]],
            [[0.0, 6.0], [4.0, 6.0]],
            [[4.0, 6.0], [4.0, 3.0]],
            [[4.0, 3.0], [0.0, 3.0]],
        ],
        'Q' => &[BOX[0], BOX[1], BOX[2], BOX[3], [[2.0, 2.0], [4.0, 0.0]]],
        'R' => &[
            [[0.0, 0.0], [0.0, 6.0]],
            [[0.0, 6.0], [4.0, 6.0]],
            [[4.0, 6.0], [4.0, 3.0]],
            [[4.0, 3.0], [0.0, 3.0]],
            [[2.0, 3.0], [4.0, 0.0]],
        ],
        'S' => &[
            [[4.0, 6.0], [0.0, 6.0]],
            [[0.0, 6.0], [0.0, 3.0]],
            [[0.0, 3.0], [4.0, 3.0]],
            [[4.0, 3.0], [4.0, 0.0]],
            [[4.0, 0.0], [0.0, 0.0]],
        ],
        'T' => &[[[0.0, 6.0], [4.0, 6.0]], [[2.0, 6.0], [2.0, 0.0]]],
        'U' => &[
            [[0.0, 6.0], [0.0, 0.0]],
            [[0.0, 0.0], [4.0, 0.0]],
            [[4.0, 0.0], [4.0, 6.0]],
        ],
        'V' => &[[[0.0, 6.0], [2.0, 0.0]], [[2.0, 0.0], [4.0, 6.0]]],
        'W' => &[
            [[0.0, 6.0], [1.0, 0.0]],
            [[1.0, 0.0], [2.0, 3.0]],
            [[2.0, 3.0], [3.0, 0.0]],
            [[3.0, 0.0], [4.0, 6.0]],
        ],
        'X' => &[[[0.0, 0.0], [4.0, 6.0]], [[0.0, 6.0], [4.0, 0.0]]],
        'Y' => &[
            [[0.0, 6.0], [2.0, 3.0]],
            [[4.0, 6.0], [2.0, 3.0]],
            [[2.0, 3.0], [2.0, 0.0]],
        ],
        'Z' => &[
            [[0.0, 6.0], [4.0, 6.0]],
            [[4.0, 6.0], [0.0, 0.0]],
            [[0.0, 0.0], [4.0, 0.0]],
        ],
        '0' => &[BOX[0], BOX[1], BOX[2], BOX[3], [[0.0, 0.0], [4.0, 6.0]]],
        '1' => &[
            [[1.0, 5.0], [2.0, 6.0]],
            [[2.0, 6.0], [2.0, 0.0]],
            [[1.0, 0.0], [3.0, 0.0]],
        ],
        '2' => &[
            [[0.0, 6.0], [4.0, 6.0]],
            [[4.0, 6.0], [4.0, 3.0]],
            [[4.0, 3.0], [0.0, 3.0]],
            [[0.0, 3.0], [0.0, 0.0]],
            [[0.0, 0.0], [4.0, 0.0]],
        ],
        '3' => &[
            [[0.0, 6.0], [4.0, 6.0]],
            [[4.0, 6.0], [4.0, 0.0]],
            [[4.0, 0.0], [0.0, 0.0]],
            [[1.0, 3.0], [4.0, 3.0]],
        ],
        '4' => &[
            [[0.0, 6.0], [0.0, 3.0]],
            [[0.0, 3.0], [4.0, 3.0]],
            [[4.0, 6.0], [4.0, 0.0]],
        ],
        '5' => &[
            [[4.0, 6.0], [0.0, 6.0]],
            [[0.0, 6.0], [0.0, 3.0]],
            [[0.0, 3.0], [3.0, 3.0]],
            [[3.0, 3.0], [4.0, 2.0]],
            [[4.0, 2.0], [4.0, 1.0]],
            [[4.0, 1.0], [3.0, 0.0]],
            [[3.0, 0.0], [0.0, 0.0]],
        ],
        '6' => &[
            [[4.0, 6.0], [0.0, 6.0]],
            [[0.0, 6.0], [0.0, 0.0]],
            [[0.0, 0.0], [4.0, 0.0]],
            [[4.0, 0.0], [4.0, 3.0]],
            [[4.0, 3.0], [0.0, 3.0]],
        ],
        '7' => &[[[0.0, 6.0], [4.0, 6.0]], [[4.0, 6.0], [1.0, 0.0]]],
        '8' => &[BOX[0], BOX[1], BOX[2], BOX[3], [[0.0, 3.0], [4.0, 3.0]]],
        '9' => &[
            [[4.0, 0.0], [4.0, 6.0]],
            [[4.0, 6.0], [0.0, 6.0]],
            [[0.0, 6.0], [0.0, 3.0]],
            [[0.0, 3.0], [4.0, 3.0]],
        ],
        '-' => &[[[1.0, 3.0], [3.0, 3.0]]],
        _ => &[],
    }
}

/// The width of `text` set `height` tall, in `height`'s units.
#[must_use]
pub(super) fn text_width(text: &str, height: f32) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "a code has a few characters")]
    let count = text.chars().count() as f32;
    (ADVANCE * count - (ADVANCE - CELL[0])).max(0.0) * height / CELL[1]
}

/// `text` set `height` tall from the origin, its baseline on `y = 0`, as one quad per stroke
/// `stroke` wide, each stroke's ends lengthened by half its width so strokes meet at corners.
#[must_use]
pub(super) fn stroke_quads(text: &str, height: f32, stroke: f32) -> Vec<[[f32; 2]; 4]> {
    let scale = height / CELL[1];
    let half = 0.5 * stroke;
    let mut quads = Vec::new();
    for (n, c) in text.chars().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a code has a few characters")]
        let left = ADVANCE * n as f32;
        for &[a, b] in glyph(c) {
            let a = [(left + a[0]) * scale, a[1] * scale];
            let b = [(left + b[0]) * scale, b[1] * scale];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            if len <= 1e-9 {
                continue;
            }
            let (ux, uy) = (dx / len * half, dy / len * half);
            let (nx, ny) = (-uy, ux);
            quads.push([
                [a[0] - ux - nx, a[1] - uy - ny],
                [b[0] + ux - nx, b[1] + uy - ny],
                [b[0] + ux + nx, b[1] + uy + ny],
                [a[0] - ux + nx, a[1] - uy + ny],
            ]);
        }
    }
    quads
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALLOWED: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-";

    #[test]
    fn every_allowed_character_has_strokes_inside_its_cell() {
        for c in ALLOWED.chars() {
            let strokes = glyph(c);
            assert!(!strokes.is_empty(), "{c:?} has no strokes");
            for point in strokes.iter().flatten() {
                assert!(
                    (0.0..=CELL[0]).contains(&point[0]) && (0.0..=CELL[1]).contains(&point[1]),
                    "{c:?} has {point:?} outside its cell"
                );
            }
        }
    }

    #[test]
    fn no_two_characters_share_their_strokes() {
        for (i, a) in ALLOWED.chars().enumerate() {
            for b in ALLOWED.chars().skip(i + 1) {
                assert_ne!(glyph(a), glyph(b), "{a:?} and {b:?} look alike");
            }
        }
    }

    #[test]
    fn a_set_code_fits_its_width_and_height() {
        let (height, stroke) = (6.0, 0.6);
        let quads = stroke_quads("A7-X", height, stroke);
        assert_eq!(
            quads.len(),
            glyph('A').len() + glyph('7').len() + glyph('-').len() + glyph('X').len()
        );
        let width = text_width("A7-X", height);
        assert!((width - 22.0).abs() < 1e-5, "{width}");
        for point in quads.iter().flatten() {
            assert!(
                point[0] >= -stroke && point[0] <= width + stroke,
                "{point:?}"
            );
            assert!(
                point[1] >= -stroke && point[1] <= height + stroke,
                "{point:?}"
            );
        }
    }
}
