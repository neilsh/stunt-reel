//! Vehicle wheels, axles, rail bogies and tank track runs.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use stunt_core::sod::ROLL_OPERAND;

use crate::colour::Colour;
use crate::decal::LIFT;
use crate::model::{Joint, Look, Model};
use crate::profile::Profile;
use crate::recipe::Budget;
use crate::solid::{self, Caps, Solid};
use crate::space::{Axis, Box3, Detail, FaceFrame, Side};

/// A faceted vehicle wheel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wheel {
    /// Tyre radius in metres.
    pub radius: f32,
    /// Tyre width along `x` in metres.
    pub width: f32,
    /// Polygon side count.
    pub sides: usize,
    /// Hub radius as a share of [`Self::radius`].
    pub hub: f32,
}

impl Wheel {
    /// A wheel for `detail`: 6 sides at the lowest tier, else `detail.facets` (8 or 12).
    #[must_use]
    pub fn for_detail(radius: f32, width: f32, hub: f32, detail: Detail) -> Self {
        let sides = if detail.facets == 4 { 6 } else { detail.facets };
        Self {
            radius,
            width,
            sides,
            hub,
        }
    }

    /// The distance from the centre down to the lowest corner of the faceted rim.
    #[must_use]
    pub fn drop(&self) -> f32 {
        let reach = (0..self.sides)
            .map(|k| (TAU * k as f32 / self.sides as f32).sin())
            .fold(0.0, f32::max);
        self.radius * reach
    }
}

/// The fixed hub thickness as a share of tyre radius.
const HUB_LENGTH: f32 = 0.03;

/// A wheel at `centre`, its tyre along `x` and its hub disc proud of `outer` (`N` and `S` read
/// as `E`).
///
/// A non-positive or non-finite radius, width or hub, or a non-finite centre, gives an empty
/// model.
#[must_use]
pub fn wheel(centre: [f32; 3], w: Wheel, outer: Side, tyre: Colour, hub: Colour) -> Model {
    let mut model = Model::new();
    if !centre.iter().all(|v| v.is_finite())
        || ![w.radius, w.width, w.hub]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
    {
        return model;
    }
    let [x, y, z] = centre;
    let bar = solid::rod(
        [x - w.width / 2.0, y, z],
        [x + w.width / 2.0, y, z],
        w.radius,
        w.sides,
    );
    model.add(bar, tyre, Look::Flat);
    let west = matches!(outer, Side::W);
    let face = if west {
        x - w.width / 2.0
    } else {
        x + w.width / 2.0
    };
    let out = if west { -1.0 } else { 1.0 };
    let cap = solid::rod(
        [face, y, z],
        [face + out * HUB_LENGTH * w.radius, y, z],
        w.radius * w.hub,
        w.sides,
    );
    model.add(cap, hub, Look::Flat);
    model
}

/// The hub of a road wheel as a share of the tyre radius, wide enough for [`hub_holes`] to show.
pub const ROAD_HUB: f32 = 0.66;

/// How many holes [`hub_holes`] lays.
const HOLES: u8 = 5;

/// The `x` out to which the [`hub_holes`] of the wheel at `centre` reach.
#[must_use]
pub fn hole_face(centre: [f32; 3], w: Wheel, outer: Side) -> f32 {
    let out = if matches!(outer, Side::W) { -1.0 } else { 1.0 };
    centre[0] + out * (w.width / 2.0 + HUB_LENGTH * w.radius + LIFT)
}

/// Five dark holes on the hub of the [`wheel`] drawn with the same `centre`, `w` and `outer`,
/// which turn with the distance the vehicle drives along `z`; the tyre and hub stay still.
///
/// The holes go on whole or not at all as `budget` allows, hole by hole; a `model` without that
/// hub is left alone.
pub fn hub_holes(
    model: &mut Model,
    budget: &mut Budget,
    centre: [f32; 3],
    w: Wheel,
    outer: Side,
    colour: Colour,
) {
    let west = matches!(outer, Side::W);
    let out = if west { -1.0 } else { 1.0 };
    let [x, y, z] = centre;
    let face = x + out * (w.width / 2.0 + HUB_LENGTH * w.radius);
    // `u` across `v` points out of the wheel.
    let (u, v) = if west {
        ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0])
    } else {
        ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
    };
    let frame = FaceFrame {
        o: [face, y, z],
        u,
        v,
    };
    let hub = w.radius * w.hub;
    // Short of the tyre's face, which lies the hub's thickness behind.
    let reach = 0.5 * HUB_LENGTH * w.radius;
    let joint = Joint {
        pivot: centre,
        axis: [1.0, 0.0, 0.0],
        operand: ROLL_OPERAND,
    };
    for k in 0..HOLES {
        let at = TAU * f32::from(k) / f32::from(HOLES);
        let ring = [(0.28, -0.42), (0.80, -0.36), (0.80, 0.36), (0.28, 0.42)].map(
            |(share, half): (f32, f32)| {
                let (s, c) = (at + half).sin_cos();
                [share * hub * c, share * hub * s]
            },
        );
        if model.takes_decal(&frame, reach, &ring) {
            let laid = model.try_decal_turning(budget, &frame, reach, &ring, colour.0, joint);
            debug_assert!(laid.is_ok(), "a hub hole's joint: {laid:?}");
        }
    }
}

/// The centres and outer sides of the two wheels of [`axle`] in `b` at length share `z`.
#[must_use]
pub fn axle_ends(b: Box3, z: f32, w: Wheel) -> [([f32; 3], Side); 2] {
    let y = b.min()[1] + w.drop();
    let z = b.min()[2] + z * b.length();
    let inset = w.width / 2.0 + HUB_LENGTH * w.radius;
    [
        ([b.min()[0] + inset, y, z], Side::W),
        ([b.max()[0] - inset, y, z], Side::E),
    ]
}

/// Two wheels across `b` at length share `z`, with their hubs on the outer faces and a thin
/// axle between their centres.
#[must_use]
pub fn axle(b: Box3, z: f32, w: Wheel, tyre: Colour, hub: Colour) -> Model {
    let mut model = Model::new();
    let ends = axle_ends(b, z, w);
    for (centre, side) in ends {
        model.push(wheel(centre, w, side, tyre, hub));
    }
    let [(left, _), (right, _)] = ends;
    model.add(solid::rod(left, right, 0.15 * w.radius, 4), hub, Look::Flat);
    model
}

/// A rail bogie in `b`: a frame slab between the wheels and two axles at length shares 0.25 and
/// 0.75.
#[must_use]
pub fn bogie(b: Box3, w: Wheel, frame: Colour, tyre: Colour, hub: Colour) -> Model {
    let mut model = Model::new();
    let x0 = b.min()[0] + w.width;
    let x1 = b.max()[0] - w.width;
    let bottom = b.min()[1] + w.radius;
    let top = (bottom + 0.4 * w.radius).min(b.max()[1]);
    if let Ok(slab) = Box3::from_min_max([x0, bottom, b.min()[2]], [x1, top, b.max()[2]]) {
        model.add(Solid::box_(slab), frame, Look::Flat);
    }
    model.push(axle(b, 0.25, w, tyre, hub));
    model.push(axle(b, 0.75, w, tyre, hub));
    model
}

/// A tank track run in `b`: the extruded side profile in `belt` colour and `road_wheels` discs
/// standing proud of its `outer` face (`N` and `S` read as `E`) in `wheel` colour.
///
/// The belt stops short of `outer` by the discs' proud depth, so the discs end on the box edge
/// and no two faces share a plane.
#[must_use]
pub fn track_run(b: Box3, road_wheels: u8, outer: Side, belt: Colour, wheel: Colour) -> Model {
    let outline = [
        (0.10f32, 0.00f32),
        (0.90, 0.00),
        (1.00, 0.35),
        (1.00, 1.00),
        (0.00, 1.00),
        (0.00, 0.35),
    ]
    .map(|(zs, ys)| [b.min()[1] + ys * b.height(), b.min()[2] + zs * b.length()]);
    let y = b.min()[1] + 0.4 * b.height();
    let discs = (0..road_wheels).map(|k| {
        let t = if road_wheels == 1 {
            0.5
        } else {
            0.22 + 0.56 * f32::from(k) / f32::from(road_wheels - 1)
        };
        [y, b.min()[2] + t * b.length()]
    });
    belted(b, outer, &outline, discs, belt, wheel)
}

/// As [`track_run`], with a stadium-shaped belt: its ends are arcs as tall as `b`, wrapping the
/// first and last road wheels.
#[must_use]
pub fn rounded_track(b: Box3, road_wheels: u8, outer: Side, belt: Colour, wheel: Colour) -> Model {
    let (height, length) = (b.height(), b.length());
    let r = (0.5 * height).min(0.5 * length);
    let (y0, z0) = (b.min()[1], b.min()[2]);
    let mut outline: Vec<[f32; 2]> = Vec::new();
    let steps = 5;
    // Front arc, bottom to top, then the rear arc, top to bottom: counter-clockwise in (z, y).
    for (centre_z, start) in [(z0 + length - r, -FRAC_PI_2), (z0 + r, FRAC_PI_2)] {
        for k in 0..=steps {
            let angle = start + PI * k as f32 / steps as f32;
            outline.push([y0 + r + r * angle.sin(), centre_z + r * angle.cos()]);
        }
    }
    let discs = (0..road_wheels).map(|k| {
        let t = if road_wheels == 1 {
            0.5
        } else {
            r / length + (1.0 - 2.0 * r / length) * f32::from(k) / f32::from(road_wheels - 1)
        };
        [y0 + 0.5 * height, z0 + t * length]
    });
    belted(b, outer, &outline, discs, belt, wheel)
}

/// The belt cut to `outline` in `[y, z]` metres and a road wheel at each `[y, z]` of `discs`.
fn belted(
    b: Box3,
    outer: Side,
    outline: &[[f32; 2]],
    discs: impl Iterator<Item = [f32; 2]>,
    belt: Colour,
    wheel: Colour,
) -> Model {
    let mut model = Model::new();
    let proud = (0.02 * b.width()).min(0.04);
    let (x0, x1, outer_x, inward) = if matches!(outer, Side::W) {
        (b.min()[0] + proud, b.max()[0], b.min()[0], 1.0)
    } else {
        (b.min()[0], b.max()[0] - proud, b.max()[0], -1.0)
    };
    if let Ok(profile) = Profile::poly(outline)
        && let Ok(solid) = Solid::extrude(&profile, Axis::X, x0..x1, Caps::Both)
    {
        model.add(solid, belt, Look::Flat);
    }
    let embed = (0.05 * b.width()).min(0.1);
    let radius = 0.3 * b.height();
    for [y, z] in discs {
        let disc = solid::rod(
            [outer_x + inward * (proud + embed), y, z],
            [outer_x, y, z],
            radius,
            8,
        );
        model.add(disc, wheel, Look::Flat);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use crate::parts::assert_closed;

    const TYRE: Colour = Colour([30, 26, 26]);
    const HUB: Colour = Colour([170, 170, 170]);
    const FRAME: Colour = Colour([80, 84, 98]);

    fn test_box() -> Box3 {
        Box3::from_size([4.0, 2.0, 6.0]).expect("a valid box")
    }

    fn test_wheel() -> Wheel {
        Wheel {
            radius: 0.4,
            width: 0.25,
            sides: 8,
            hub: 0.4,
        }
    }

    fn assert_inside(model: &Model, b: Box3) {
        let mesh = model.clone().finish_with([1.0; 3], FitMode::Exact);
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for (axis, ((&v, &lo), &hi)) in
                    p.iter().zip(b.min().iter()).zip(b.max().iter()).enumerate()
                {
                    assert!(
                        v >= lo - 1e-4 && v <= hi + 1e-4,
                        "vertex {p:?} outside box on axis {axis}"
                    );
                }
            }
        }
    }

    #[test]
    fn axle_and_bogie_stand_on_the_floor_inside_the_box() {
        let b = test_box();
        let w = test_wheel();
        for (label, model) in [
            ("axle", axle(b, 0.3, w, TYRE, HUB)),
            ("bogie", bogie(b, w, FRAME, TYRE, HUB)),
        ] {
            let low = model.bounds().expect("wheels have bounds").min()[1];
            assert!(low.abs() < 0.001, "{label} lowest y {low}");
            assert_inside(&model, b);
        }
    }

    #[test]
    fn wheels_are_closed_and_reject_bad_parameters() {
        let w = test_wheel();
        let model = wheel([0.0, 1.0, 0.0], w, Side::E, TYRE, HUB);
        assert_closed(&model);
        let west = wheel([0.0, 1.0, 0.0], w, Side::W, TYRE, HUB);
        assert_closed(&west);
        for bad in [
            Wheel { radius: 0.0, ..w },
            Wheel {
                radius: f32::NAN,
                ..w
            },
            Wheel { width: 0.0, ..w },
            Wheel {
                width: f32::INFINITY,
                ..w
            },
            Wheel { hub: 0.0, ..w },
            Wheel { hub: -1.0, ..w },
        ] {
            assert_eq!(
                wheel([0.0, 1.0, 0.0], bad, Side::E, TYRE, HUB).tris(),
                0,
                "{bad:?}"
            );
        }
        assert_eq!(wheel([f32::NAN, 1.0, 0.0], w, Side::E, TYRE, HUB).tris(), 0);
    }

    #[test]
    fn hub_holes_stay_on_the_hub_at_every_angle() {
        for (sides, outer) in [(6, Side::W), (8, Side::E), (12, Side::W)] {
            let w = Wheel {
                sides,
                hub: ROAD_HUB,
                ..test_wheel()
            };
            let centre = [0.0, 1.0, 0.0];
            let mut model = wheel(centre, w, outer, TYRE, HUB);
            hub_holes(&mut model, &mut Budget(1000), centre, w, outer, TYRE);
            let mesh = model.finish_with([1.0; 3], FitMode::Exact);
            // Turning keeps each corner's distance from the axle, and this circle lies inside
            // the hub's flats.
            let flats = w.radius * w.hub * (PI / sides as f32).cos();
            let holes: Vec<usize> = mesh
                .joints
                .iter()
                .flat_map(|joint| joint.triangles.clone())
                .collect();
            assert!(
                holes.len() >= 2 * usize::from(HOLES),
                "{sides} sides: {}",
                holes.len()
            );
            for i in holes {
                for p in mesh.triangles[i].0 {
                    let from_axle = (p[1] - centre[1]).hypot(p[2] - centre[2]);
                    assert!(from_axle <= flats + 1e-5, "{sides} sides: {from_axle} m");
                }
            }
        }
    }

    #[test]
    fn track_run_is_closed_inside_the_box_and_road_wheels_add_faces() {
        let b = test_box();
        let bare = track_run(b, 0, Side::E, TYRE, HUB);
        assert_closed(&bare);
        assert_inside(&bare, b);
        let wheeled = track_run(b, 4, Side::E, TYRE, HUB);
        assert_closed(&wheeled);
        assert_inside(&wheeled, b);
        assert!(wheeled.tris() > bare.tris(), "road wheels add discs");
        let west = track_run(b, 3, Side::W, TYRE, HUB);
        assert_closed(&west);
        assert_inside(&west, b);
    }

    #[test]
    fn rounded_track_is_closed_inside_the_box_and_road_wheels_add_faces() {
        let b = test_box();
        let bare = rounded_track(b, 0, Side::E, TYRE, HUB);
        assert_closed(&bare);
        assert_inside(&bare, b);
        let wheeled = rounded_track(b, 4, Side::E, TYRE, HUB);
        assert_closed(&wheeled);
        assert_inside(&wheeled, b);
        assert!(wheeled.tris() > bare.tris(), "road wheels add discs");
        let west = rounded_track(b, 3, Side::W, TYRE, HUB);
        assert_closed(&west);
        assert_inside(&west, b);
    }

    #[test]
    fn wheel_drop_follows_the_rim_and_detail_sets_sides() {
        let r = 2.0;
        for sides in [8, 12] {
            let w = Wheel {
                radius: r,
                width: 0.3,
                sides,
                hub: 0.4,
            };
            assert!((w.drop() - r).abs() < 1e-5, "{sides} sides");
        }
        let six = Wheel {
            radius: r,
            width: 0.3,
            sides: 6,
            hub: 0.4,
        };
        assert!((six.drop() - r * (PI / 6.0).cos()).abs() < 1e-5);
        for (budget, sides) in [(100, 6), (500, 8), (2000, 12)] {
            let w = Wheel::for_detail(1.0, 0.2, 0.4, Detail::from_budget(budget));
            assert_eq!(w.sides, sides, "budget {budget}");
        }
    }
}
