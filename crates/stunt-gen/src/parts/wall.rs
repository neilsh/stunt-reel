//! A mass's walls: the vertical faces round a footprint (a rectangle, a regular octagon stretched into one, a fan or a half-ellipse), each a [`FaceFrame`] that `bands` paints with windows or stripes.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use core::f32::consts::PI;

use serde::Deserialize;

use crate::solid::dot;
use crate::space::FaceFrame;
pub use crate::space::Side;

/// Which side of a fan tapers.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaperSide {
    /// The `x0` side.
    #[default]
    X0,
    /// The `x1` side.
    X1,
}

/// A footprint's shape within its rectangle.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    /// The rectangle.
    #[default]
    Rect,
    /// A regular octagon stretched to the rectangle, its sides facing the axes.
    Octagon,
    /// A trapezoid: narrow along its tapered side, full width along the opposite, the tapered
    /// side inset by a fifth of the depth at each corner.
    Fan {
        /// Which side tapers; `x0` when absent.
        #[serde(default)]
        taper: TaperSide,
    },
    /// A half-ellipse filling its rectangle, flat side on the `x0` edge, bulging to `x1`.
    Half,
}

/// The share of a side an octagon's corner cuts off: `(1 - 1 / (1 + sqrt 2)) / 2`.
pub const OCTAGON_CUT: f32 = 0.146_446_6;

/// The number of chords a half-ellipse footprint's arc uses.
pub const HALF_ARC: usize = 6;

/// The corners of `plan` in `rect` (`[x0, z0, x1, z1]`), in order round it, as `(x, z)`.
#[must_use]
pub fn footprint(plan: Plan, [x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    match plan {
        Plan::Rect => vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]],
        Plan::Octagon => {
            let (cx, cz) = (OCTAGON_CUT * (x1 - x0), OCTAGON_CUT * (z1 - z0));
            vec![
                [x0 + cx, z0],
                [x1 - cx, z0],
                [x1, z0 + cz],
                [x1, z1 - cz],
                [x1 - cx, z1],
                [x0 + cx, z1],
                [x0, z1 - cz],
                [x0, z0 + cz],
            ]
        }
        Plan::Fan { taper } => {
            let d = 0.2 * (z1 - z0);
            match taper {
                TaperSide::X0 => vec![[x0, z0 + d], [x1, z0], [x1, z1], [x0, z1 - d]],
                TaperSide::X1 => vec![[x0, z0], [x1, z0 + d], [x1, z1 - d], [x0, z1]],
            }
        }
        Plan::Half => {
            let (w, d, zc) = (x1 - x0, (z1 - z0) / 2.0, f32::midpoint(z0, z1));
            let arc = f32::from(u16::try_from(HALF_ARC).unwrap_or(0));
            let mut ring = Vec::new();
            for k in 0..=HALF_ARC {
                let step = f32::from(u16::try_from(k).unwrap_or(0));
                let phi = -PI / 2.0 + step * PI / arc;
                let x = if k == 0 || k == HALF_ARC {
                    x0
                } else {
                    x0 + w * phi.cos()
                };
                ring.push([x, zc + d * phi.sin()]);
            }
            ring
        }
    }
}

/// The walls round `ring` from `y0` up to `y1`, each facing out of the ring, `u` along the
/// ground and `v` up.
#[must_use]
pub fn walls(ring: &[[f32; 2]], y0: f32, y1: f32) -> Vec<FaceFrame> {
    let n = ring.len().max(1) as f32;
    let mid = ring
        .iter()
        .fold([0.0, 0.0], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
    let mut out = Vec::new();
    for (k, &p) in ring.iter().enumerate() {
        let Some(&q) = ring.get((k + 1) % ring.len()) else {
            continue;
        };
        let (mut a, mut b) = (p, q);
        let edge_mid = [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
        // u x up = (-dz, 0, dx) * h: turn the edge so that faces away from the middle.
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        if -dz * (edge_mid[0] - mid[0]) + dx * (edge_mid[1] - mid[1]) < 0.0 {
            (a, b) = (b, a);
        }
        out.push(FaceFrame {
            o: [a[0], y0, a[1]],
            u: [b[0] - a[0], 0.0, b[1] - a[1]],
            v: [0.0, y1 - y0, 0.0],
        });
    }
    out
}

/// The index of the wall in `walls` that faces most nearly `side`.
#[must_use]
pub fn facing(walls: &[FaceFrame], side: Side) -> Option<usize> {
    let score = |f: &FaceFrame| {
        let n = f.normal();
        let len = dot(n, n).sqrt().max(1e-9);
        dot(n, side.dir()) / len
    };
    (0..walls.len()).max_by(|&a, &b| score(&walls[a]).total_cmp(&score(&walls[b])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_face_out_and_the_front_is_found() {
        for plan in [
            Plan::Rect,
            Plan::Octagon,
            Plan::Fan {
                taper: TaperSide::X0,
            },
            Plan::Fan {
                taper: TaperSide::X1,
            },
            Plan::Half,
        ] {
            let ring = footprint(plan, [0.0, 0.0, 4.0, 2.0]);
            let w = walls(&ring, 0.0, 3.0);
            assert_eq!(w.len(), ring.len());
            for f in &w {
                let n = f.normal();
                let c = f.point_at(0.5, 0.5);
                assert!(
                    n[0] * (c[0] - 2.0) + n[2] * (c[2] - 1.0) > 0.0,
                    "{plan:?} out"
                );
                assert!(n[1].abs() < 1e-6, "upright");
            }
            for side in [Side::N, Side::S, Side::E, Side::W] {
                let k = facing(&w, side).unwrap();
                let n = w[k].normal();
                assert!(dot(n, side.dir()) > 0.0, "{plan:?} {side:?}");
            }
        }
    }

    #[test]
    fn fan_tapered_on_x0_keeps_the_original_four_points() {
        let ring = footprint(
            Plan::Fan {
                taper: TaperSide::X0,
            },
            [0.0, 0.0, 4.0, 10.0],
        );
        assert_eq!(ring, [[0.0, 2.0], [4.0, 0.0], [4.0, 10.0], [0.0, 8.0]]);
    }

    #[test]
    fn fan_tapered_on_x1_is_the_x0_footprint_mirrored_in_x() {
        let rect = [1.0, 2.0, 5.0, 6.0];
        let x0_ring = footprint(
            Plan::Fan {
                taper: TaperSide::X0,
            },
            rect,
        );
        let x1_ring = footprint(
            Plan::Fan {
                taper: TaperSide::X1,
            },
            rect,
        );
        assert_eq!(x1_ring.len(), x0_ring.len());
        for &[x, z] in &x1_ring {
            assert!(
                (rect[0]..=rect[2]).contains(&x) && (rect[1]..=rect[3]).contains(&z),
                "point ({x}, {z}) outside {rect:?}"
            );
        }
        let mirrored: Vec<[f32; 2]> = x0_ring
            .iter()
            .map(|&[x, z]| [rect[0] + rect[2] - x, z])
            .collect();
        for point in &mirrored {
            assert!(x1_ring.contains(point), "{point:?} missing from x1 ring");
        }
        assert_eq!(
            footprint(
                Plan::Fan {
                    taper: TaperSide::X1,
                },
                [0.0, 0.0, 4.0, 10.0]
            ),
            [[0.0, 0.0], [4.0, 2.0], [4.0, 8.0], [0.0, 10.0]]
        );
    }

    #[test]
    fn fan_taper_defaults_to_x0_when_serde_omits_it() {
        let defaulted: Plan = toml::from_str("fan = {}\n").expect("a fan with no taper");
        assert_eq!(
            defaulted,
            Plan::Fan {
                taper: TaperSide::X0
            }
        );
        let tapered: Plan = toml::from_str("fan = { taper = \"x1\" }\n").expect("an x1 fan");
        assert_eq!(
            tapered,
            Plan::Fan {
                taper: TaperSide::X1
            }
        );
    }

    #[test]
    fn half_footprint_is_a_half_ellipse_in_its_rectangle() {
        let rect = [1.0, 2.0, 5.0, 6.0];
        let ring = footprint(Plan::Half, rect);
        assert_eq!(ring.len(), HALF_ARC + 1);
        assert_eq!(ring.first().map(|p| p[0]), Some(rect[0]));
        assert_eq!(ring.last().map(|p| p[0]), Some(rect[0]));
        for &[x, z] in &ring {
            assert!((rect[0]..=rect[2]).contains(&x), "corner x {x} outside");
            assert!((rect[1]..=rect[3]).contains(&z), "corner z {z} outside");
        }
        let area = ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .map(|(&[x0, z0], &[x1, z1])| x0 * z1 - x1 * z0)
            .sum::<f32>()
            .abs()
            / 2.0;
        let want = PI / 2.0 * (rect[2] - rect[0]) * ((rect[3] - rect[1]) / 2.0);
        assert!(
            (area - want).abs() <= 0.05 * want,
            "area {area} differs from {want}"
        );
    }
}
