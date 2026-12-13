//! A mass's walls: the vertical faces round a footprint (a rectangle or a regular octagon
//! stretched into one), each a [`Face`] that `bands` paints with windows or stripes.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use serde::Deserialize;

use crate::parts::bands::Face;
use crate::solid::dot;

/// A footprint's shape within its rectangle.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    /// The rectangle.
    #[default]
    Rect,
    /// A regular octagon stretched to the rectangle, its sides facing the axes.
    Octagon,
    /// A trapezoid: narrow along the `-x` side, full width along `+x`, its `-x` side inset by a fifth of the depth at each corner.
    Fan,
}

/// A side of the box, by the way it faces: `n` is `+z`, `s` `-z`, `e` `+x`, `w` `-x`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// `+z`.
    N,
    /// `-z`.
    #[default]
    S,
    /// `+x`.
    E,
    /// `-x`.
    W,
}

impl Side {
    /// The way it faces.
    #[must_use]
    pub const fn dir(self) -> [f32; 3] {
        match self {
            Self::N => [0.0, 0.0, 1.0],
            Self::S => [0.0, 0.0, -1.0],
            Self::E => [1.0, 0.0, 0.0],
            Self::W => [-1.0, 0.0, 0.0],
        }
    }
}

/// The share of a side an octagon's corner cuts off: `(1 - 1 / (1 + sqrt 2)) / 2`.
pub const OCTAGON_CUT: f32 = 0.146_446_6;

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
        Plan::Fan => {
            let d = 0.2 * (z1 - z0);
            vec![[x0, z0 + d], [x1, z0], [x1, z1], [x0, z1 - d]]
        }
    }
}

/// The walls round `ring` from `y0` up to `y1`, each facing out of the ring, `u` along the
/// ground and `v` up.
#[must_use]
pub fn walls(ring: &[[f32; 2]], y0: f32, y1: f32) -> Vec<Face> {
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
        out.push(Face {
            o: [a[0], y0, a[1]],
            u: [b[0] - a[0], 0.0, b[1] - a[1]],
            v: [0.0, y1 - y0, 0.0],
        });
    }
    out
}

/// The index of the wall in `walls` that faces most nearly `side`.
#[must_use]
pub fn facing(walls: &[Face], side: Side) -> Option<usize> {
    let score = |f: &Face| {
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
        for plan in [Plan::Rect, Plan::Octagon, Plan::Fan] {
            let ring = footprint(plan, [0.0, 0.0, 4.0, 2.0]);
            let w = walls(&ring, 0.0, 3.0);
            assert_eq!(w.len(), ring.len());
            for f in &w {
                let n = f.normal();
                let c = f.at(0.5, 0.5);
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
}
