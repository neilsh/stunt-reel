//! Two curved carriageways across a square laid on the box, with their lines.

use serde::Deserialize;

use super::plan::{self, Lane, P, square};
use super::road::Paving;
use crate::prelude::*;

/// A point `[x, z]` in 48ths of a side.
type Point = [u8; 2];

/// One quad of a strip, its corners in drawing order.
type Quad = [Point; 4];

/// Which curve a `curve` tile draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Curve {
    /// Two strips from one side, bending to the next.
    SideToBottom,
    /// Two strips from one side, bending toward a corner.
    TopToCorner,
    /// Two strips from one side to the one opposite.
    TopToBottom,
}

impl Curve {
    /// The two strips, and whether their lines run from corner 0 to corner 3 of each quad.
    const fn strips(self) -> ([&'static [Quad]; 2], bool) {
        match self {
            Self::SideToBottom => (
                [
                    &[
                        [[0, 0], [21, 12], [16, 21], [0, 12]],
                        [[21, 12], [32, 24], [28, 32], [16, 21]],
                        [[32, 24], [48, 48], [40, 48], [28, 32]],
                    ],
                    &[
                        [[0, 12], [16, 21], [12, 30], [0, 24]],
                        [[16, 21], [26, 34], [18, 40], [12, 30]],
                        [[26, 34], [35, 48], [27, 48], [18, 40]],
                    ],
                ],
                false,
            ),
            Self::TopToCorner => (
                [
                    &[
                        [[0, 0], [14, 0], [20, 12], [5, 8]],
                        [[5, 8], [20, 12], [24, 24], [14, 24]],
                        [[14, 24], [24, 24], [29, 40], [19, 40]],
                        [[19, 40], [29, 40], [29, 48], [19, 48]],
                    ],
                    &[
                        [[24, 0], [38, 0], [44, 8], [32, 12]],
                        [[32, 12], [44, 8], [48, 24], [38, 28]],
                        [[38, 28], [48, 24], [48, 48], [38, 48]],
                    ],
                ],
                true,
            ),
            Self::TopToBottom => (
                [
                    &[
                        [[0, 0], [10, 0], [10, 18], [0, 24]],
                        [[0, 24], [10, 18], [14, 34], [4, 38]],
                        [[4, 38], [14, 34], [24, 48], [9, 48]],
                    ],
                    &[
                        [[19, 0], [29, 0], [29, 12], [19, 12]],
                        [[19, 12], [29, 12], [36, 28], [24, 30]],
                        [[24, 30], [36, 28], [48, 48], [34, 48]],
                    ],
                ],
                true,
            ),
        }
    }
}

/// The square's point of `p`, mirrored across the middle of its `z` when `mirror`.
fn point([x, z]: Point, mirror: bool) -> P {
    let z = if mirror { 48 - z.min(48) } else { z };
    [f32::from(x) / 48.0, f32::from(z) / 48.0]
}

/// The two long sides of a strip: the first quad's `head` corner, then `corner` of every quad.
fn side(strip: &[[P; 4]], head: usize, corner: usize) -> Vec<P> {
    let first = strip.first().and_then(|quad| quad.get(head));
    first
        .into_iter()
        .chain(strip.iter().filter_map(|quad| quad.get(corner)))
        .copied()
        .collect()
}

/// Paints the two strips of `curve`, mirrored or not, with a dashed centre and yellow edges on
/// each when `lines`.
pub(super) fn paint(bounds: Box3, curve: Curve, mirror: bool, lines: bool) -> Model {
    let (strips, across) = curve.strips();
    let mut c = Paving::new(bounds);
    let [sx, _, sz] = bounds.size();
    let period = plan::DASH_PERIOD * f32::midpoint(sx, sz);
    for strip in strips {
        let strip: Vec<[P; 4]> = strip
            .iter()
            .map(|quad| quad.map(|p| point(p, mirror)))
            .collect();
        let (a, b) = if across {
            (side(&strip, 0, 3), side(&strip, 1, 2))
        } else {
            (side(&strip, 0, 1), side(&strip, 3, 2))
        };
        let width = a
            .iter()
            .zip(&b)
            .map(|(&p, &q)| plan::from_to(p, q))
            .fold(f32::INFINITY, f32::min);
        let edge = |at| Lane {
            at,
            colour: swatch::YELLOW,
            dashed: false,
        };
        let centre = Lane {
            at: 0.5,
            colour: swatch::ROAD_DASH,
            dashed: true,
        };
        let lanes = if lines {
            vec![edge(0.2), centre, edge(0.8)]
        } else {
            Vec::new()
        };
        let [a, b] = [a, b].map(|side| {
            side.into_iter()
                .map(|p| square(bounds, p))
                .collect::<Vec<_>>()
        });
        plan::lay(&mut c, &a, &b, &lanes, plan::line_share(width), period);
    }
    let mut m = c.into_model();
    plan::mark_ground(&mut m);
    m
}
