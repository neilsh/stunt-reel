//! `PLAYONE`'s Gouraud polygon fill: the edge walks of the span-table builder `0xCA5D` and
//! the span interpolation of the filler `0x75DB`, in integers
//! (`research/playone-exe/terrain-shade.md` section 6).
//!
//! [`walk_value`] is the specification the renderer's fragment walk (`mode13h.wgsl`
//! `walk_shade`) is tested against.

/// One corner of a polygon on screen: its pixel `[column, row]`, rows counting down, and
/// its 8.8 shade, `(palette index << 8) | fraction`.
pub type WalkCorner = ([i32; 2], u16);

/// The 8.8 shade `PLAYONE`'s filler writes at `pixel` of the polygon `corners`.
///
/// `corners` are in stream order, at least one; `None` when a walk does not reach the
/// bottom row, which a polygon whose corners run round its outline always does.
///
/// A row above or below the polygon is taken as its nearest row, and a pixel left or right
/// of its row's span as the span's nearer end; [`walk_covers`] says which pixels the
/// filler writes. A row whose span is empty (its right end left of its left end, which
/// `PLAYONE` skips) gives its left end's value.
#[must_use]
pub fn walk_value(corners: &[WalkCorner], pixel: [i32; 2]) -> Option<u16> {
    let row = pixel[1].clamp(top_row(corners)?, bottom_row(corners)?);
    let (left_x, right_x, left_v, right_v) = row_ends(corners, row)?;
    Some(span_value(left_x, right_x, left_v, right_v, pixel[0]))
}

/// Whether `PLAYONE`'s filler writes `pixel` of the polygon `corners`.
///
/// It does when the row lies between the top and bottom corners' rows and the column between
/// the row's span ends, all inclusive (the column walks of [`walk_value`];
/// `research/playone-exe/sod-vm-spans.md`, polygon spans include both ends). `None` when a
/// column walk does not reach the bottom row.
#[must_use]
pub fn walk_covers(corners: &[WalkCorner], pixel: [i32; 2]) -> Option<bool> {
    let [x, y] = pixel;
    let (top, bottom) = (top_row(corners)?, bottom_row(corners)?);
    let row = y.clamp(top, bottom);
    let (left_x, right_x) = if top == bottom {
        (
            corners.iter().map(|&([x, _], _)| x).min()?,
            corners.iter().map(|&([x, _], _)| x).max()?,
        )
    } else {
        let first = corners.iter().position(|&([_, y], _)| y == top)?;
        let column = |i: usize| corners.get(i).map(|&([x, y], _)| [y, x]);
        (
            walk(corners.len(), column, first, Side::Left, row, bottom)?,
            walk(corners.len(), column, first, Side::Right, row, bottom)?,
        )
    };
    Some(row == y && (left_x..=right_x).contains(&x))
}

/// The least row of `corners`.
fn top_row(corners: &[WalkCorner]) -> Option<i32> {
    corners.iter().map(|&([_, y], _)| y).min()
}

/// The greatest row of `corners`.
fn bottom_row(corners: &[WalkCorner]) -> Option<i32> {
    corners.iter().map(|&([_, y], _)| y).max()
}

/// The left and right columns and shades `0xCA5D`'s walks write at `row`, which lies between
/// the polygon's top and bottom rows.
fn row_ends(corners: &[WalkCorner], row: i32) -> Option<(i32, i32, i32, i32)> {
    let top = top_row(corners)?;
    let bottom = bottom_row(corners)?;
    if top == bottom {
        // `0xCAB4`: one span from the least to the greatest column. The shade pass reuses
        // the column bounds `[0x41CC]`/`[0x41CE]` as its two ends.
        let least = corners.iter().map(|&([x, _], _)| x).min()?;
        let greatest = corners.iter().map(|&([x, _], _)| x).max()?;
        return Some((least, greatest, least, greatest));
    }
    // The column pass starts at the first topmost corner (`0xC9D4` keeps the first
    // strictly lesser row), the shade pass at the last (`0x99DD` overwrites on equal).
    let first = corners.iter().position(|&([_, y], _)| y == top)?;
    let last = corners.iter().rposition(|&([_, y], _)| y == top)?;
    let column = |i: usize| corners.get(i).map(|&([x, y], _)| [y, x]);
    let shade = |i: usize| corners.get(i).map(|&([_, y], v)| [y, i32::from(v)]);
    let n = corners.len();
    Some((
        walk(n, column, first, Side::Left, row, bottom)?,
        walk(n, column, first, Side::Right, row, bottom)?,
        walk(n, shade, last, Side::Left, row, bottom)?,
        walk(n, shade, last, Side::Right, row, bottom)?,
    ))
}

/// The filler `0x75DB` at column `x` of the span from `left_x` to `right_x` whose ends
/// have the shades `left_v` and `right_v`: the per-pixel step is the 16-bit difference over
/// the span's width by `idiv` (`0x7620`), accumulated in 16 bits (`0x7671`).
fn span_value(left_x: i32, right_x: i32, left_v: i32, right_v: i32, x: i32) -> u16 {
    let start = low_word(left_v);
    let width = right_x.saturating_sub(left_x).saturating_add(1);
    if width <= 0 {
        return start;
    }
    #[expect(
        clippy::cast_possible_wrap,
        reason = "`sub ax, [bx]` then `cwd`: the difference as a signed word"
    )]
    let difference = i32::from(low_word(right_v).wrapping_sub(start) as i16);
    // `idiv` truncates toward zero, as `/` does.
    let step = difference.checked_div(width).unwrap_or(0);
    let k = x.saturating_sub(left_x).clamp(0, width.saturating_sub(1));
    start.wrapping_add(low_word(k.wrapping_mul(step)))
}

/// The low 16 bits of `v`, the register word `PLAYONE` keeps.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the walk's values are 16-bit registers"
)]
fn low_word(v: i32) -> u16 {
    v as u16
}

/// Which walk of `0xCA5D` fills a column of the span table.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    /// The left ends: backward through the corners (`sub si, 4`), the Gouraud stepper
    /// `0xCB18`, a 16.16 step from the start value.
    Left,
    /// The right ends: forward (`add si, 4`), the `POLYZ` walk `0xCDE6`, half a step ahead
    /// on a shallow edge and a midpoint error term on a steep one.
    Right,
}

/// The value walk `side` writes at `row` (between the polygon's top and `bottom`) over the
/// `n` points `point` reads as `[row, value]`, from the topmost point `start`; `None` if it
/// runs past every point without reaching `bottom`.
fn walk(
    n: usize,
    point: impl Fn(usize) -> Option<[i32; 2]>,
    start: usize,
    side: Side,
    row: i32,
    bottom: i32,
) -> Option<i32> {
    let next = |i: usize| match side {
        Side::Left => i.checked_sub(1).unwrap_or_else(|| n.saturating_sub(1)),
        Side::Right => i.saturating_add(1).checked_rem(n).unwrap_or(0),
    };
    let mut from = start;
    // Each corner starts at most one edge, so a walk that reaches the bottom does so in
    // `n` edges; the guard stops one that does not.
    for _ in 0..=n.saturating_mul(2) {
        let [y0, v0] = point(from)?;
        // Skip upward corners with the start fixed; a level one restarts there
        // (`0xCB21..0xCB2C`, `0xCDEC..0xCDF7`).
        let mut to = next(from);
        let mut level = false;
        for _ in 0..n {
            let y = point(to)?[0];
            if y == y0 {
                level = true;
                break;
            }
            if y > y0 {
                break;
            }
            to = next(to);
        }
        if level {
            from = to;
            continue;
        }
        let [y1, v1] = point(to)?;
        if y1 <= y0 {
            return None;
        }
        let edge = Edge {
            v0,
            v1,
            rows: y1.saturating_sub(y0),
        };
        if row < y1 {
            return Some(match side {
                Side::Left => edge.stepped(row.saturating_sub(y0)),
                Side::Right => edge.polyz(row.saturating_sub(y0)),
            });
        }
        if y1 == bottom {
            // The last row takes the end corner's own value (`movsw`), except at the end
            // of a falling shallow right edge, which adds half the whole step (`0xCED8`).
            return Some(match side {
                Side::Left => v1,
                Side::Right => edge.polyz_last(),
            });
        }
        from = to;
    }
    None
}

/// One edge of a walk: from value `v0` to `v1` over `rows` rows (at least 1).
struct Edge {
    v0: i32,
    v1: i32,
    rows: i32,
}

impl Edge {
    /// The signed 16-bit `v0 - v1` (`sub ax, [si+2]`), and its magnitude.
    fn difference(&self) -> (i32, u32) {
        #[expect(
            clippy::cast_possible_wrap,
            reason = "the walks compare the difference as a signed word"
        )]
        let d = i32::from(low_word(self.v0).wrapping_sub(low_word(self.v1)) as i16);
        (d, d.unsigned_abs())
    }

    /// The 16.16 step of `magnitude` over the edge's rows by two `div`s, and the second
    /// one's remainder.
    fn step(&self, magnitude: u32) -> (u32, u32) {
        let rows = self.rows.unsigned_abs().max(1);
        // `rows` is at least 1, so neither division nor remainder fails.
        let quotient = magnitude.checked_div(rows).unwrap_or(0);
        let rest = magnitude.checked_rem(rows).unwrap_or(0) << 16;
        (
            (quotient << 16) | rest.checked_div(rows).unwrap_or(0),
            rest.checked_rem(rows).unwrap_or(0),
        )
    }

    /// The 16.16 start value, `v0` in the high word.
    fn start(&self) -> u32 {
        u32::from(low_word(self.v0)) << 16
    }

    /// The Gouraud stepper `0xCB18` at row `r` of the edge: a 16.16 accumulator from the
    /// start value plus the second `div`'s remainder, stepping by the magnitude's step
    /// negated for a falling edge (`neg ax; sbb bx, 0` at `0xCB65`); its high word.
    fn stepped(&self, r: i32) -> i32 {
        let (d, magnitude) = self.difference();
        let (step, remainder) = self.step(magnitude);
        let step = if d >= 0 { step.wrapping_neg() } else { step };
        let acc = self
            .start()
            .wrapping_add(remainder)
            .wrapping_add(step.wrapping_mul(r.unsigned_abs()));
        i32::from(high_word(acc))
    }

    /// The `POLYZ` forward walk `0xCDE6` at row `r` of the edge (below its last row).
    fn polyz(&self, r: i32) -> i32 {
        let (d, magnitude) = self.difference();
        let r = r.unsigned_abs();
        let rows = self.rows.unsigned_abs().max(1);
        if magnitude <= rows {
            // Steep (`0xCE4E`, `0xCEE4`): one unit per borrow of an error term starting at
            // `rows` and losing `2 * magnitude` a row.
            let units = magnitude
                .saturating_mul(2)
                .saturating_mul(r)
                .saturating_add(rows.saturating_sub(1))
                .checked_div(rows.saturating_mul(2))
                .unwrap_or(0);
            let units = i32::try_from(units).unwrap_or(0);
            return if d >= 0 {
                self.v0.saturating_sub(units)
            } else {
                self.v0.saturating_add(units)
            };
        }
        let (step, _) = self.step(magnitude);
        let half = step >> 1;
        let acc = if d >= 0 {
            // Falling (`0xCE91`): the first row at the start value, then half a step
            // behind it.
            if r == 0 {
                return self.v0;
            }
            self.start()
                .wrapping_sub(half)
                .wrapping_sub(step.wrapping_mul(r.saturating_sub(1)))
        } else {
            // Rising (`0xCE09`): half a step ahead from the first row.
            self.start()
                .wrapping_add(half)
                .wrapping_add(step.wrapping_mul(r))
        };
        i32::from(high_word(acc))
    }

    /// The `POLYZ` walk's value at the polygon's bottom row when this edge ends there.
    fn polyz_last(&self) -> i32 {
        let (d, magnitude) = self.difference();
        let rows = self.rows.unsigned_abs().max(1);
        if d >= 0 && magnitude > rows {
            let whole = i32::try_from(magnitude.checked_div(rows).unwrap_or(0)).unwrap_or(0);
            self.v1.saturating_add(whole >> 1)
        } else {
            self.v1
        }
    }
}

/// The high word of a 16.16 accumulator.
fn high_word(acc: u32) -> u16 {
    acc.to_be_bytes()
        .first_chunk::<2>()
        .map_or(0, |&w| u16::from_be_bytes(w))
}

#[cfg(test)]
#[path = "gouraud_tests.rs"]
mod tests;
