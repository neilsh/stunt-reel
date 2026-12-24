//! Roofs over a mass: flat, gable, hip, shed, cone and barrel.
//!
//! Each spans a footprint's rectangle (or its octagon, fan or half-ellipse) from the eaves up to the roof's top.
//! Pitched roofs are [`taper_sides`] boxes, their upright sides (a gable's ends, a shed's high wall) drawn in the wall's colour.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use core::f32::consts::PI;

use serde::Deserialize;

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::parts::wall::{Plan, Side, footprint};
use crate::solid::{Face as Tri, Solid, dot, facet, facing, taper_sides};
use crate::space::{Box3, FaceFrame};

/// The fewest chords a barrel roof may use: one chord is flat, so two reach the top.
const MIN_BARREL_FACETS: usize = 2;
/// The most chords a barrel roof may use, bounding its allocation.
const MAX_BARREL_FACETS: usize = 64;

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
    /// Whether it may stand on `plan`: an octagon or half-ellipse takes only a flat or cone roof, a fan only a flat one.
    #[must_use]
    pub const fn fits(self, plan: Plan) -> bool {
        matches!(
            (plan, self),
            (Plan::Rect, _)
                | (Plan::Octagon | Plan::Half, Self::Flat | Self::Cone)
                | (Plan::Fan { .. }, Self::Flat)
        )
    }
}

/// A built roof and the paint surface a flat rectangle roof exposes.
#[derive(Clone, Debug)]
pub struct RoofModel {
    /// The roof's solids in roof and wall colours, ready to add to a building.
    pub model: Model,
    /// The flat rectangle roof's top face, or `None` for pitched, vaulted and polygonal roofs.
    pub top: Option<FaceFrame>,
}

/// The roof of `kind` on `plan` filling `bounds`.
///
/// Its footprint comes from `x` and `z`, its eaves are at `bounds.min()[1]` and its top at
/// `bounds.max()[1]`. A gable's, hip's or barrel's ridge runs along `x` when `ridge_along_x`; a
/// shed falls to `low`. A flat rectangle roof ignores the box top and returns its top face at
/// the eaves in [`RoofModel::top`].
///
/// `barrel_facets` is the number of chords round a barrel roof's half circle; it is clamped to
/// `2..=64` and rounded up to an even count so every supported barrel reaches the box top.
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the box, kind, plan, ridge, fall, two colours and barrel facets are independent"
)]
pub fn roof(
    bounds: Box3,
    kind: Roof,
    plan: Plan,
    ridge_along_x: bool,
    low: Side,
    roof_colour: Colour,
    wall_colour: Colour,
    barrel_facets: usize,
) -> RoofModel {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    let rect = [x0, z0, x1, z1];
    let (w, l) = (x1 - x0, z1 - z0);
    let mut model = Model::new();
    if matches!(plan, Plan::Octagon | Plan::Fan { .. } | Plan::Half) {
        let ring: Vec<[f32; 3]> = footprint(plan, rect)
            .iter()
            .map(|p| [p[0], y0, p[1]])
            .collect();
        let solid = if kind == Roof::Cone {
            cone(&ring, [f32::midpoint(x0, x1), y1, f32::midpoint(z0, z1)])
        } else {
            facing(&ring, [0.0, 1.0, 0.0])
        };
        model.add(solid, roof_colour, Look::Flat);
        return RoofModel { model, top: None };
    }
    let insets = match kind {
        Roof::Flat => {
            // Seen from above, u x v is up: u along z, v along x.
            return RoofModel {
                model,
                top: Some(FaceFrame {
                    o: [x0, y0, z0],
                    u: [0.0, 0.0, l],
                    v: [w, 0.0, 0.0],
                }),
            };
        }
        Roof::Barrel => {
            return barrel(
                bounds,
                ridge_along_x,
                roof_colour,
                wall_colour,
                barrel_facets,
            );
        }
        Roof::Gable if ridge_along_x => [0.0, 0.0, 0.5, 0.5],
        Roof::Gable => [0.5, 0.5, 0.0, 0.0],
        Roof::Hip if ridge_along_x => [(l / 2.0 / w).min(0.5), (l / 2.0 / w).min(0.5), 0.5, 0.5],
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
        let colour = if upright { wall_colour } else { roof_colour };
        model.add(side, colour, Look::Flat);
    }
    RoofModel { model, top: None }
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

/// A half-round vault over `bounds` from `y0` rising to `y1`, its ridge along `x` when
/// `ridge_along_x`.
fn barrel(
    bounds: Box3,
    ridge_along_x: bool,
    roof_colour: Colour,
    wall_colour: Colour,
    barrel_facets: usize,
) -> RoofModel {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    let along_x = ridge_along_x;
    // Work with `a` along the ridge, `c` across it, then swap back.
    let (a0, a1, c0, c1) = if along_x {
        (x0, x1, z0, z1)
    } else {
        (z0, z1, x0, x1)
    };
    let put = |a: f32, c: f32, y: f32| if along_x { [a, y, c] } else { [c, y, a] };
    let clamped = barrel_facets.clamp(MIN_BARREL_FACETS, MAX_BARREL_FACETS);
    // An odd count cannot sample the apex at the middle of a symmetric arc.
    let facets = clamped + (clamped & 1);
    let arc: Vec<(f32, f32)> = (0..=facets)
        .map(|k| {
            #[expect(clippy::cast_precision_loss, reason = "a handful of segments")]
            let th = PI * k as f32 / facets as f32;
            let y = if k == facets / 2 {
                y1
            } else {
                y0 + (y1 - y0) * th.sin()
            };
            (f32::midpoint(c0, c1) - (c1 - c0) / 2.0 * th.cos(), y)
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
    let mut model = Model::new();
    model.add(vault, roof_colour, Look::Smooth);
    for (end, dir) in [(a0, -1.0), (a1, 1.0)] {
        let ring: Vec<[f32; 3]> = arc.iter().map(|&(c, y)| put(end, c, y)).collect();
        model.add(facing(&ring, put(dir, 0.0, 0.0)), wall_colour, Look::Flat);
    }
    RoofModel { model, top: None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use crate::parts::wall::TaperSide;

    fn box3(rect: [f32; 4], y0: f32, y1: f32) -> Box3 {
        Box3::from_min_max([rect[0], y0, rect[1]], [rect[2], y1, rect[3]]).expect("a valid box")
    }

    #[test]
    fn each_kind_costs_its_slopes_and_ends() {
        let rect = [0.0, 0.0, 6.0, 4.0];
        let roof_colour = Colour([90, 80, 70]);
        let wall_colour = Colour([200, 190, 180]);
        let cases = [
            (Roof::Flat, (2, 0)),
            (Roof::Gable, (4, 2)),
            (Roof::Hip, (6, 0)),
            (Roof::Shed, (2, 4)),
            (Roof::Cone, (4, 0)),
            (Roof::Barrel, (12, 10)),
        ];
        for (kind, want) in cases {
            let built = roof(
                box3(rect, 3.0, 4.5),
                kind,
                Plan::Rect,
                true,
                Side::S,
                roof_colour,
                wall_colour,
                6,
            );
            assert_eq!(
                built.model.tris() + if built.top.is_some() { 2 } else { 0 },
                want.0 + want.1,
                "{kind:?}"
            );
            if kind == Roof::Flat {
                assert!(built.model.tris() == 0 && built.top.is_some());
                let face = built.top.expect("a flat roof exposes its top");
                assert_eq!(face.o, [0.0, 3.0, 0.0]);
                assert_eq!(face.u, [0.0, 0.0, 4.0]);
                assert_eq!(face.v, [6.0, 0.0, 0.0]);
            }
        }
        let oct = roof(
            box3(rect, 3.0, 5.0),
            Roof::Cone,
            Plan::Octagon,
            true,
            Side::S,
            roof_colour,
            wall_colour,
            6,
        );
        assert_eq!(oct.model.tris(), 8);
        assert!(oct.top.is_none());
    }

    #[test]
    fn a_fan_takes_a_flat_roof_of_its_trapezoid() {
        let rect = [0.0, 0.0, 1.0, 2.0];
        let built = roof(
            box3(rect, 3.0, 4.0),
            Roof::Flat,
            Plan::Fan {
                taper: TaperSide::X0,
            },
            true,
            Side::S,
            Colour([90, 80, 70]),
            Colour([200; 3]),
            6,
        );
        assert_eq!(built.model.tris(), 2, "one trapezoid");
        assert!(built.top.is_none(), "the fan top is a roof piece");
        let bounds = built.model.bounds().expect("a fan roof has geometry");
        assert!((bounds.min()[0] - 0.0).abs() < 1e-6 && (bounds.max()[0] - 1.0).abs() < 1e-6);
        let span = |x: f32| {
            let z: Vec<f32> = built
                .model
                .clone()
                .finish_with([1.0; 3], FitMode::Exact)
                .triangles
                .into_iter()
                .flat_map(|(corners, _)| corners.into_iter())
                .filter(|v| (v[0] - x).abs() < 1e-6)
                .map(|v| v[2])
                .collect();
            z.iter().copied().fold(f32::MIN, f32::max) - z.iter().copied().fold(f32::MAX, f32::min)
        };
        assert!(span(0.0) < span(1.0), "narrow side at x0");
    }

    #[test]
    fn a_half_cone_uses_the_arc_and_takes_no_other_roof() {
        let rect = [0.0, 0.0, 1.0, 2.0];
        let built = roof(
            box3(rect, 3.0, 4.0),
            Roof::Cone,
            Plan::Half,
            true,
            Side::S,
            Colour([90, 80, 70]),
            Colour([200; 3]),
            6,
        );
        assert_eq!(
            built.model.tris(),
            u32::try_from(crate::parts::wall::HALF_ARC + 1).unwrap(),
            "one triangle per half-ellipse side"
        );
        assert!(built.top.is_none());
        for kind in [Roof::Gable, Roof::Hip, Roof::Shed, Roof::Barrel] {
            assert!(!kind.fits(Plan::Half), "{kind:?} does not fit a half");
        }
    }

    #[test]
    fn slopes_face_up_and_stay_in_the_box() {
        let rect = [1.0, 2.0, 5.0, 4.0];
        let roof_colour = Colour([90, 80, 70]);
        let wall_colour = Colour([200, 190, 180]);
        for kind in [Roof::Gable, Roof::Hip, Roof::Shed, Roof::Cone, Roof::Barrel] {
            for along_x in [true, false] {
                let bounds = box3(rect, 3.0, 4.0);
                let built = roof(
                    bounds,
                    kind,
                    Plan::Rect,
                    along_x,
                    Side::E,
                    roof_colour,
                    wall_colour,
                    6,
                );
                let mesh = built.model.finish_with([1.0; 3], FitMode::Exact);
                for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                    let lo =
                        [0, 1, 2].map(|a| corners.iter().map(|p| p[a]).fold(f32::MAX, f32::min));
                    let hi =
                        [0, 1, 2].map(|a| corners.iter().map(|p| p[a]).fold(f32::MIN, f32::max));
                    assert!(lo[0] >= 1.0 - 1e-5 && hi[0] <= 5.0 + 1e-5, "{kind:?} x");
                    assert!(lo[1] >= 3.0 - 1e-5 && hi[1] <= 4.0 + 1e-5, "{kind:?} y");
                    assert!(lo[2] >= 2.0 - 1e-5 && hi[2] <= 4.0 + 1e-5, "{kind:?} z");
                    if mesh.corner_colours[index][0] == roof_colour.0 {
                        assert!(
                            facet(*corners)[1] > 0.0,
                            "{kind:?} slope faces up on triangle {index}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn barrel_facets_are_bounded_and_reach_the_top() {
        let bounds = box3([0.0, 0.0, 4.0, 2.0], 1.0, 2.0);
        let roof_colour = Colour([90, 80, 70]);
        let wall_colour = Colour([200; 3]);
        for asked in (0..=70usize).chain([usize::MAX]) {
            let built = roof(
                bounds,
                Roof::Barrel,
                Plan::Rect,
                true,
                Side::S,
                roof_colour,
                wall_colour,
                asked,
            );
            let clamped = asked.clamp(MIN_BARREL_FACETS, MAX_BARREL_FACETS);
            let facets = clamped + (clamped & 1);
            assert_eq!(
                built.model.tris(),
                4 * u32::try_from(facets).unwrap_or(u32::MAX) - 2,
                "asked {asked} -> facets {facets}"
            );
            let got = built.model.bounds().expect("a barrel has geometry");
            assert!(
                got.max()[1] <= bounds.max()[1] + 1e-5,
                "asked {asked} stays under the top: {:?}",
                got.max()
            );
            assert!(
                (got.max()[1] - bounds.max()[1]).abs() < 1e-5,
                "asked {asked} reaches the top: {:?}",
                got.max()
            );
            assert!(
                got.min()[1] >= bounds.min()[1] - 1e-5,
                "asked {asked} stays above the eaves: {:?}",
                got.min()
            );
        }
    }

    #[test]
    fn six_facet_barrel_keeps_the_production_arc() {
        let bounds = box3([0.0, 0.0, 4.0, 2.0], 1.0, 2.0);
        let roof_colour = Colour([90, 80, 70]);
        let built = roof(
            bounds,
            Roof::Barrel,
            Plan::Rect,
            true,
            Side::S,
            roof_colour,
            Colour([200; 3]),
            6,
        );
        let mesh = built.model.finish_with([1.0; 3], FitMode::Exact);
        assert_eq!(mesh.triangles.len(), 22);
        let expected: Vec<(f32, f32)> = (0..=6)
            .map(|k| {
                #[expect(clippy::cast_precision_loss, reason = "six segments")]
                let theta = PI * k as f32 / 6.0;
                (1.0 - theta.cos(), 1.0 + theta.sin())
            })
            .collect();
        for (index, (corners, _)) in mesh.triangles.iter().take(12).enumerate() {
            assert_eq!(
                mesh.corner_colours[index][0], roof_colour.0,
                "triangle {index} is roof-coloured"
            );
            for p in corners {
                assert!(
                    p[0].abs() < 1e-5 || (p[0] - 4.0).abs() < 1e-5,
                    "triangle {index} stays on the ridge span: {p:?}"
                );
                assert!(
                    expected
                        .iter()
                        .any(|&(c, y)| (p[2] - c).abs() < 1e-5 && (p[1] - y).abs() < 1e-5),
                    "triangle {index} corner {p:?} lies on the six-facet arc"
                );
            }
        }
    }

    #[test]
    fn mixed_magnitude_barrel_anchors_its_apex_at_the_top() {
        let bounds = box3([0.0, 0.0, 4.0, 2.0], -1_024.0, 0.00002);
        let roof_colour = Colour([90, 80, 70]);
        let wall_colour = Colour([200; 3]);
        for along_x in [true, false] {
            for facets in [2usize, 6, 8] {
                let built = roof(
                    bounds,
                    Roof::Barrel,
                    Plan::Rect,
                    along_x,
                    Side::S,
                    roof_colour,
                    wall_colour,
                    facets,
                );
                let got = built.model.bounds().expect("a barrel has geometry");
                assert_eq!(
                    got.max()[1],
                    bounds.max()[1],
                    "along_x {along_x}, facets {facets} reaches the top exactly: {:?}",
                    got.max()
                );
            }
        }
    }
}
