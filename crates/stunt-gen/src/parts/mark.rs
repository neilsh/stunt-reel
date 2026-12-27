//! Flat marks laid on a model by the shares of a box: stripes, windows, badges.
//!
//! [`mark`] places a ring on one side of a [`Box3`], [`quad`] on any flat quad, and [`Mark::lay`] makes it a decal of the
//! faces already in the model ([`Model::try_decal`]).
//!
//! Lay a mark inside the piece it lies on, with a `Budget(u32::MAX)`, and let [`Model::try_add`]
//! pay for the piece and its marks together: a model short of triangles then drops a piece, not
//! its marks alone.
//! Only a mark that lies across two pieces is laid later, right after the second one went in.
//! The race sedan's marks predate this and are laid after all its pieces.

use crate::prelude::*;
use crate::solid::{cross, dot, facet, unit};

/// `p - q`.
fn sub(p: [f32; 3], q: [f32; 3]) -> [f32; 3] {
    let ([x, y, z], [i, j, k]) = (p, q);
    [x - i, y - j, z - k]
}

/// A flat mark: a convex ring on a frame, laid on the faces within `reach` of it.
#[derive(Clone, Debug)]
pub struct Mark {
    /// The plane of the mark, facing out of the face it marks.
    pub frame: FaceFrame,
    /// How far from the frame's plane a face may lie, in metres.
    pub reach: f32,
    /// The convex ring, in the frame's `(s, t)` coordinates.
    pub ring: Vec<[f32; 2]>,
    /// The mark's colour.
    pub colour: Colour,
    /// The look in place of the face's own.
    pub look: Option<Look>,
}

impl Mark {
    /// The mark in `look` in place of the face's own, such as a window lit at night.
    #[must_use]
    pub fn with_look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    /// Lays the mark on `model`, as [`Model::try_decal`] does.
    pub fn lay(&self, model: &mut Model, budget: &mut Budget) -> bool {
        let Self {
            frame,
            reach,
            ring,
            colour,
            look,
        } = self;
        match look {
            Some(look) => model.try_decal_as(budget, frame, *reach, ring, *colour, *look),
            None => model.try_decal(budget, frame, *reach, ring, *colour),
        }
    }
}

/// The sides of a box a mark can lie on, each at a share across the box.
#[derive(Clone, Copy, Debug)]
pub enum On {
    /// Level and facing up, at a height share; the ring is in `(x, z)` shares.
    Top(f32),
    /// Facing `-x`, at a width share; the ring is in `(z, y)` shares.
    Left(f32),
    /// Facing `+x`, at a width share; the ring is in `(z, y)` shares.
    Right(f32),
    /// Facing `+z`, at a length share; the ring is in `(x, y)` shares.
    Front(f32),
    /// Facing `-z`, at a length share; the ring is in `(x, y)` shares.
    Back(f32),
}

/// `ring`, in the shares of `b`, on `on`, reaching `reach` of the box's size across the face.
#[must_use]
pub fn mark(b: Box3, on: On, reach: f32, ring: &[[f32; 2]], colour: Colour) -> Mark {
    let [x0, y0, z0] = b.min();
    let [w, h, l] = b.size();
    // Each frame's `u` cross `v` points out of the face.
    let (frame, across, flip) = match on {
        On::Top(y) => (
            FaceFrame {
                o: [x0, y0 + y * h, z0 + l],
                u: [w, 0.0, 0.0],
                v: [0.0, 0.0, -l],
            },
            h,
            [false, true],
        ),
        On::Left(x) => (
            FaceFrame {
                o: [x0 + x * w, y0, z0],
                u: [0.0, 0.0, l],
                v: [0.0, h, 0.0],
            },
            w,
            [false, false],
        ),
        On::Right(x) => (
            FaceFrame {
                o: [x0 + x * w, y0, z0 + l],
                u: [0.0, 0.0, -l],
                v: [0.0, h, 0.0],
            },
            w,
            [true, false],
        ),
        On::Front(z) => (
            FaceFrame {
                o: [x0, y0, z0 + z * l],
                u: [w, 0.0, 0.0],
                v: [0.0, h, 0.0],
            },
            l,
            [false, false],
        ),
        On::Back(z) => (
            FaceFrame {
                o: [x0 + w, y0, z0 + z * l],
                u: [-w, 0.0, 0.0],
                v: [0.0, h, 0.0],
            },
            l,
            [true, false],
        ),
    };
    let ring = ring
        .iter()
        .map(|&[s, t]| {
            [
                if flip[0] { 1.0 - s } else { s },
                if flip[1] { 1.0 - t } else { t },
            ]
        })
        .collect();
    Mark {
        frame,
        reach: reach * across,
        ring,
        colour,
        look: None,
    }
}

/// The convex ring through `points`, metres in the model, as a mark on the faces that face `out`
/// and lie within `reach` metres of the plane of the first three points.
///
/// The points may stand a little off the face they mark: the mark is laid on the face itself.
#[must_use]
pub fn on_points(points: &[[f32; 3]], out: [f32; 3], reach: f32, colour: Colour) -> Mark {
    let [a, b, c] = [0, 1, 2].map(|i| points.get(i).copied().unwrap_or_default());
    let edge = |p: [f32; 3]| sub(p, a);
    let mut n = unit(cross(edge(b), edge(c)));
    if dot(n, out) < 0.0 {
        n = n.map(|x| -x);
    }
    let u = unit(edge(b));
    let v = cross(n, u);
    Mark {
        frame: FaceFrame { o: a, u, v },
        reach,
        ring: points
            .iter()
            .map(|&p| [dot(edge(p), u), dot(edge(p), v)])
            .collect(),
        colour,
        look: None,
    }
}

/// The rectangle from `s0` to `s1` and `t0` to `t1`.
#[must_use]
pub fn rect([s0, s1]: [f32; 2], [t0, t1]: [f32; 2]) -> [[f32; 2]; 4] {
    [[s0, t0], [s1, t0], [s1, t1], [s0, t1]]
}

/// An octagon with half sizes `half` about `centre`.
#[must_use]
pub fn roundel([s, t]: [f32; 2], [hs, ht]: [f32; 2]) -> [[f32; 2]; 8] {
    let (a, b) = (0.414, 1.0);
    [
        [a, b],
        [b, a],
        [b, -a],
        [a, -b],
        [-a, -b],
        [-b, -a],
        [-b, a],
        [-a, b],
    ]
    .map(|[u, v]| [s + u * hs, t + v * ht])
}

/// Lays every mark `lay` lays, or none of them when `budget` cannot pay for them all.
///
/// One decal is all or nothing by itself; this is for a set that reads wrong half laid, such as a
/// stand's aisles.
pub fn together(model: &mut Model, budget: &mut Budget, lay: impl FnOnce(&mut Model, &mut Budget)) {
    let mut painted = model.clone();
    lay(&mut painted, &mut Budget(u32::MAX));
    if budget.spend(painted.tris().saturating_sub(model.tris())) {
        *model = painted;
    }
}

/// Straight up, the way a level face looks.
pub const UP: [f32; 3] = [0.0, 1.0, 0.0];

/// The frame of the flat convex quad `corners` facing `out`, and the corners in it, or `None`
/// when it has no area.
pub(crate) fn quad_frame(
    corners: [[f32; 3]; 4],
    out: [f32; 3],
) -> Option<(FaceFrame, [[f32; 2]; 4])> {
    let [o, b, c, d] = corners;
    // Wound so that the frame's `u` cross `v` points `out`.
    let (b, d) = if dot(facet([o, b, d]), out) < 0.0 {
        (d, b)
    } else {
        (b, d)
    };
    let from_o = |p: [f32; 3]| [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    let frame = FaceFrame {
        o,
        u: from_o(b),
        v: from_o(d),
    };
    let (uu, uv, vv) = (
        dot(frame.u, frame.u),
        dot(frame.u, frame.v),
        dot(frame.v, frame.v),
    );
    let det = uu * vv - uv * uv;
    if det <= 0.0 {
        return None;
    }
    let ring = [o, b, c, d].map(|p| {
        let q = from_o(p);
        let (qu, qv) = (dot(q, frame.u), dot(q, frame.v));
        [(qu * vv - qv * uv) / det, (qv * uu - qu * uv) / det]
    });
    Some((frame, ring))
}

/// Lays the flat convex quad `corners` on the faces that look `out`'s way.
///
/// The corners go in order round the quad, and faces within `reach` metres of its plane take the
/// mark, as in [`Model::try_decal`]. It is for a face that is not a side of a box, such as a slope
/// or a ring's facet.
pub fn quad(
    corners: [[f32; 3]; 4],
    out: [f32; 3],
    reach: f32,
    colour: Colour,
    budget: &mut Budget,
    model: &mut Model,
) -> bool {
    let Some((frame, ring)) = quad_frame(corners, out) else {
        return false;
    };
    model.try_decal(budget, &frame, reach, &ring, colour)
}

#[cfg(test)]
mod tests {
    use stunt_core::world::OpenModelMesh;

    use super::*;
    /// A 2 m cube on the floor, and its box.
    fn cube() -> (Model, Box3) {
        let mut model = Model::new();
        model.add(Solid::cuboid(2.0, 2.0, 2.0), swatch::GREY, Look::Flat);
        let b = Box3::from_min_max([-1.0, 0.0, -1.0], [1.0, 2.0, 1.0]).expect("a box");
        (model, b)
    }

    fn finish(model: Model) -> OpenModelMesh {
        model.finish_with([2.0; 3], FitMode::Exact)
    }

    #[test]
    fn each_side_takes_its_two_shares_and_the_mark_faces_out() {
        // The ring lies from 0.1 to 0.35 along both axes: from -0.8 to -0.3 m across the floor
        // plan, or from 0.2 to 0.7 m up.
        let ring = rect([0.1, 0.35], [0.1, 0.35]);
        for (on, middle, out) in [
            (On::Top(1.0), [-0.55, 2.0, -0.55], [0.0, 1.0, 0.0]),
            (On::Left(0.0), [-1.0, 0.45, -0.55], [-1.0, 0.0, 0.0]),
            (On::Right(1.0), [1.0, 0.45, -0.55], [1.0, 0.0, 0.0]),
            (On::Front(1.0), [-0.55, 0.45, 1.0], [0.0, 0.0, 1.0]),
            (On::Back(0.0), [-0.55, 0.45, -1.0], [0.0, 0.0, -1.0]),
        ] {
            let (mut model, b) = cube();
            assert!(mark(b, on, 0.005, &ring, swatch::RED).lay(&mut model, &mut Budget(100)));
            let mesh = finish(model);
            let decals = &mesh.triangles[mesh.triangles.len() - mesh.decals..];
            assert!(!decals.is_empty(), "{on:?}");
            let corners: Vec<[f32; 3]> = decals.iter().flat_map(|(c, _)| *c).collect();
            for (axis, &want) in middle.iter().enumerate() {
                let values = corners.iter().map(|c| c[axis]);
                let low = values.clone().fold(f32::MAX, f32::min);
                let high = values.fold(f32::MIN, f32::max);
                let got = f32::midpoint(low, high);
                let allowed = crate::decal::LIFT + 1e-3;
                assert!((got - want).abs() < allowed, "{on:?} axis {axis}: {got}");
            }
            for &(corner, _) in decals {
                let facing = dot(facet(corner), out);
                assert!(facing > 0.0, "{on:?} faces in");
            }
        }
    }

    #[test]
    fn marks_laid_together_are_all_paid_for_or_none_is_laid() {
        let (model, b) = cube();
        let ring = rect([0.25, 0.75], [0.25, 0.75]);
        let lay = |m: &mut Model, budget: &mut Budget| {
            for on in [On::Front(1.0), On::Back(0.0)] {
                assert!(mark(b, on, 0.005, &ring, swatch::RED).lay(m, budget));
            }
        };
        for (left, laid) in [(3, 0), (4, 4)] {
            let mut painted = model.clone();
            let mut budget = Budget(left);
            together(&mut painted, &mut budget, lay);
            assert_eq!(painted.tris() - model.tris(), laid, "budget {left}");
            assert_eq!(budget.left(), left - laid);
        }
    }

    #[test]
    fn points_off_a_face_mark_the_face_whichever_way_they_turn() {
        let square = [
            [-0.5, 0.5, 1.01],
            [0.5, 0.5, 1.01],
            [0.5, 1.5, 1.01],
            [-0.5, 1.5, 1.01],
        ];
        let mut turned = square;
        turned.reverse();
        for points in [square, turned] {
            let (mut model, _) = cube();
            let mark = on_points(&points, [0.0, 0.0, 1.0], 0.02, swatch::RED);
            assert!(mark.lay(&mut model, &mut Budget(100)));
            let mesh = finish(model);
            let decals = &mesh.triangles[mesh.triangles.len() - mesh.decals..];
            let corners: Vec<[f32; 3]> = decals.iter().flat_map(|(c, _)| *c).collect();
            assert!(
                corners
                    .iter()
                    .all(|p| (p[2] - 1.0).abs() < crate::decal::LIFT + 1e-3),
                "{corners:?}"
            );
            assert!(corners.iter().all(|p| p[0].abs() < 0.501), "{corners:?}");
        }
    }

    #[test]
    fn reach_is_a_share_of_the_box_across_the_face() {
        let (_, b) = cube();
        let ring = rect([0.0, 1.0], [0.0, 1.0]);
        let reach = mark(b, On::Front(1.0), 0.01, &ring, swatch::RED).reach;
        assert!((reach - 0.02).abs() < 1e-6, "{reach}");
    }

    #[test]
    fn a_roundel_is_an_octagon_of_the_half_sizes_about_its_centre() {
        let ring = roundel([0.5, 0.4], [0.2, 0.1]);
        let span = |k: usize| {
            let values = ring.iter().map(|p| p[k]);
            (
                values.clone().fold(f32::MAX, f32::min),
                values.fold(f32::MIN, f32::max),
            )
        };
        assert_eq!(ring.len(), 8);
        for (got, want) in [(span(0), (0.3, 0.7)), (span(1), (0.3, 0.5))] {
            assert!(
                (got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6,
                "{got:?}"
            );
        }
    }

    #[test]
    fn a_mark_with_its_own_look_is_laid_with_it() {
        let ring = rect([0.25, 0.75], [0.25, 0.75]);
        let (mut model, b) = cube();
        let plain = mark(b, On::Front(1.0), 0.005, &ring, swatch::RED);
        let mut by_hand = model.clone();
        assert!(by_hand.try_decal_as(
            &mut Budget(100),
            &plain.frame,
            plain.reach,
            &plain.ring,
            swatch::RED,
            Look::NightLit,
        ));
        assert!(
            plain
                .with_look(Look::NightLit)
                .lay(&mut model, &mut Budget(100))
        );
        assert_eq!(
            format!("{:?}", finish(model)),
            format!("{:?}", finish(by_hand))
        );
    }
}
