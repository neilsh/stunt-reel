//! Roofs over a mass: flat, gable, hip, shed, cone and barrel.
//!
//! Each spans a footprint's rectangle (or octagon) from the eaves up to the roof's top. Pitched
//! roofs are [`taper_sides`] boxes,
//! their upright sides (a gable's ends, a shed's high wall) drawn in the wall's colour.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use core::f32::consts::PI;

use serde::Deserialize;

use crate::model::Look;
use crate::parts::bands::Face;
use crate::parts::wall::{Plan, Side, footprint};
use crate::solid::{Face as Tri, Solid, dot, facet, facing, taper_sides};

/// A roof's kind.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Roof {
    /// A level top.
    #[default]
    Flat,
    /// Two slopes meeting at a ridge, upright gable ends.
    Gable,
    /// Four slopes, a short ridge along the longer side.
    Hip,
    /// One slope falling to one side.
    Shed,
    /// Every side sloping to a point (a pyramid over a rectangle).
    Cone,
    /// A half-round vault along the ridge, upright ends.
    Barrel,
}

impl Roof {
    /// Whether it may stand on `plan`: an octagon takes only a flat or cone roof, a fan only a flat one.
    #[must_use]
    pub const fn fits(self, plan: Plan) -> bool {
        matches!(
            (plan, self),
            (Plan::Rect, _) | (Plan::Octagon, Self::Flat | Self::Cone) | (Plan::Fan, Self::Flat)
        )
    }
}

/// A piece of a roof and which colour it takes.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    /// A slope or vault, in the roof's colour with its look.
    Roof(Solid, Look),
    /// An upright end, in the wall's colour.
    Wall(Solid),
    /// A flat top a caller may paint ([`crate::parts::bands`]).
    Top(Face),
}

/// Barrel segments round the half circle.
const BARREL: usize = 6;

/// The roof of `kind` on `plan` in `rect` (`[x0, z0, x1, z1]`) from the eaves at `y0` to its
/// top at `y1`. A gable's, hip's or barrel's ridge runs along `x` when `along_x`; a shed falls
/// to `low`. A flat roof ignores `y1`.
#[must_use]
pub fn roof(
    kind: Roof,
    plan: Plan,
    rect: [f32; 4],
    y0: f32,
    y1: f32,
    along_x: bool,
    low: Side,
) -> Vec<Piece> {
    let [x0, z0, x1, z1] = rect;
    let (w, l) = (x1 - x0, z1 - z0);
    if matches!(plan, Plan::Octagon | Plan::Fan) {
        let ring: Vec<[f32; 3]> = footprint(plan, rect)
            .iter()
            .map(|p| [p[0], y0, p[1]])
            .collect();
        return if kind == Roof::Cone {
            vec![Piece::Roof(
                cone(&ring, [f32::midpoint(x0, x1), y1, f32::midpoint(z0, z1)]),
                Look::Flat,
            )]
        } else {
            vec![Piece::Roof(facing(&ring, [0.0, 1.0, 0.0]), Look::Flat)]
        };
    }
    let insets = match kind {
        Roof::Flat => {
            // Seen from above, u x v is up: u along z, v along x.
            return vec![Piece::Top(Face {
                o: [x0, y0, z0],
                u: [0.0, 0.0, l],
                v: [w, 0.0, 0.0],
            })];
        }
        Roof::Barrel => return barrel(rect, y0, y1, along_x),
        Roof::Gable if along_x => [0.0, 0.0, 0.5, 0.5],
        Roof::Gable => [0.5, 0.5, 0.0, 0.0],
        Roof::Hip if along_x => [(l / 2.0 / w).min(0.5), (l / 2.0 / w).min(0.5), 0.5, 0.5],
        Roof::Hip => [0.5, 0.5, (w / 2.0 / l).min(0.5), (w / 2.0 / l).min(0.5)],
        Roof::Shed => match low {
            Side::W => [1.0, 0.0, 0.0, 0.0],
            Side::E => [0.0, 1.0, 0.0, 0.0],
            Side::S => [0.0, 0.0, 1.0, 0.0],
            Side::N => [0.0, 0.0, 0.0, 1.0],
        },
        Roof::Cone => [0.5; 4],
    };
    let place = |p: [f32; 3]| [x0 + p[0] * w, y0 + p[1] * (y1 - y0), z0 + p[2] * l];
    let mut out = Vec::new();
    for side in taper_sides(insets, false) {
        if side.faces.is_empty() {
            continue;
        }
        let side = side.map(place);
        let n = side
            .faces
            .first()
            .map_or([0.0; 3], |f| facet(side.corners(*f)));
        let upright = n[1].abs() < 0.2 * dot(n, n).sqrt();
        out.push(if upright {
            Piece::Wall(side)
        } else {
            Piece::Roof(side, Look::Flat)
        });
    }
    out
}

/// Triangles from each edge of the flat `ring` up to `apex`, wound outward.
fn cone(ring: &[[f32; 3]], apex: [f32; 3]) -> Solid {
    let mut s = Solid::default();
    for (k, &p) in ring.iter().enumerate() {
        let Some(&q) = ring.get((k + 1) % ring.len()) else {
            continue;
        };
        let out = [
            f32::midpoint(p[0], q[0]) - apex[0],
            1.0,
            f32::midpoint(p[2], q[2]) - apex[2],
        ];
        s.append(facing(&[p, q, apex], out));
    }
    s
}

/// A half-round vault over `rect` from `y0` rising to `y1`, its ridge along `x` when `along_x`.
fn barrel(rect: [f32; 4], y0: f32, y1: f32, along_x: bool) -> Vec<Piece> {
    let [x0, z0, x1, z1] = rect;
    // Work with `a` along the ridge, `c` across it, then swap back.
    let (a0, a1, c0, c1) = if along_x {
        (x0, x1, z0, z1)
    } else {
        (z0, z1, x0, x1)
    };
    let put = |a: f32, c: f32, y: f32| if along_x { [a, y, c] } else { [c, y, a] };
    let arc: Vec<(f32, f32)> = (0..=BARREL)
        .map(|k| {
            #[expect(clippy::cast_precision_loss, reason = "a handful of segments")]
            let th = PI * k as f32 / BARREL as f32;
            (
                f32::midpoint(c0, c1) - (c1 - c0) / 2.0 * th.cos(),
                y0 + (y1 - y0) * th.sin(),
            )
        })
        .collect();
    let mut vault = Solid::default();
    for (a, b) in arc.iter().zip(arc.iter().skip(1)) {
        let verts = vec![
            put(a0, a.0, a.1),
            put(a0, b.0, b.1),
            put(a1, b.0, b.1),
            put(a1, a.0, a.1),
        ];
        let mid = (f32::midpoint(a.0, b.0), f32::midpoint(a.1, b.1));
        let out = put(0.0, mid.0 - f32::midpoint(c0, c1), mid.1 - y0);
        let mut quad = Solid {
            verts,
            faces: vec![
                Tri {
                    v: [0, 1, 2],
                    smooth: true,
                },
                Tri {
                    v: [0, 2, 3],
                    smooth: true,
                },
            ],
        };
        if dot(facet(quad.corners(quad.faces[0])), out) < 0.0 {
            for f in &mut quad.faces {
                f.v.swap(1, 2);
            }
        }
        vault.append(quad);
    }
    let mut out = vec![Piece::Roof(vault, Look::Smooth)];
    for (end, dir) in [(a0, -1.0), (a1, 1.0)] {
        let ring: Vec<[f32; 3]> = arc.iter().map(|&(c, y)| put(end, c, y)).collect();
        out.push(Piece::Wall(facing(&ring, put(dir, 0.0, 0.0))));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(pieces: &[Piece]) -> (u32, u32) {
        pieces.iter().fold((0, 0), |(r, w), p| match p {
            Piece::Roof(s, _) => (r + s.tris(), w),
            Piece::Wall(s) => (r, w + s.tris()),
            Piece::Top(_) => (r + 2, w),
        })
    }

    #[test]
    fn each_kind_costs_its_slopes_and_ends() {
        let rect = [0.0, 0.0, 6.0, 4.0];
        let cases = [
            (Roof::Flat, (2, 0)),
            (Roof::Gable, (4, 2)),
            (Roof::Hip, (6, 0)),
            (Roof::Shed, (2, 4)),
            (Roof::Cone, (4, 0)),
            (Roof::Barrel, (12, 10)),
        ];
        for (kind, want) in cases {
            let p = roof(kind, Plan::Rect, rect, 3.0, 4.5, true, Side::S);
            assert_eq!(tris(&p), want, "{kind:?}");
        }
        let oct = roof(Roof::Cone, Plan::Octagon, rect, 3.0, 5.0, true, Side::S);
        assert_eq!(tris(&oct), (8, 0));
    }

    #[test]
    fn a_fan_takes_a_flat_roof_of_its_trapezoid() {
        let rect = [0.0, 0.0, 1.0, 2.0];
        let p = roof(Roof::Flat, Plan::Fan, rect, 3.0, 4.0, true, Side::S);
        assert_eq!(tris(&p), (2, 0), "one trapezoid");
        let [Piece::Roof(s, _)] = p.as_slice() else {
            panic!("a fan's flat roof is one piece");
        };
        let (lo, hi) = s.bounds();
        assert!(
            (lo[0] - 0.0).abs() < 1e-6 && (hi[0] - 1.0).abs() < 1e-6,
            "x runs the rect"
        );
        let span = |x: f32| {
            let z: Vec<f32> = s
                .verts
                .iter()
                .filter(|v| (v[0] - x).abs() < 1e-6)
                .map(|v| v[2])
                .collect();
            z.iter().copied().fold(f32::MIN, f32::max) - z.iter().copied().fold(f32::MAX, f32::min)
        };
        assert!(span(0.0) < span(1.0), "narrow side at x0");
    }

    #[test]
    fn slopes_face_up_and_stay_in_the_box() {
        let rect = [1.0, 2.0, 5.0, 4.0];
        for kind in [Roof::Gable, Roof::Hip, Roof::Shed, Roof::Cone, Roof::Barrel] {
            for along_x in [true, false] {
                for p in roof(kind, Plan::Rect, rect, 3.0, 4.0, along_x, Side::E) {
                    let (s, roofy) = match p {
                        Piece::Roof(s, _) => (s, true),
                        Piece::Wall(s) => (s, false),
                        Piece::Top(_) => continue,
                    };
                    let (lo, hi) = s.bounds();
                    assert!(lo[0] >= 1.0 - 1e-5 && hi[0] <= 5.0 + 1e-5, "{kind:?} x");
                    assert!(lo[1] >= 3.0 - 1e-5 && hi[1] <= 4.0 + 1e-5, "{kind:?} y");
                    assert!(lo[2] >= 2.0 - 1e-5 && hi[2] <= 4.0 + 1e-5, "{kind:?} z");
                    if roofy {
                        for f in &s.faces {
                            assert!(facet(s.corners(*f))[1] > 0.0, "{kind:?} slope faces up");
                        }
                    }
                }
            }
        }
    }
}
