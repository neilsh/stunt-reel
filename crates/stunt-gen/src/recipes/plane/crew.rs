//! The pilot and the rider plane: today's `push_pilot` boxes and rods in body lengths
//! about the hips, and `push_rider`'s static build of the rider plane in its own box on
//! struts over the host, its moving parts fixed.

use stunt_core::world::{Pilot, PlacedRider, PlacedWing, Pose, Ramp};

use crate::model::{Look, Model};
use crate::prelude::*;
use crate::recipe::Budget;
use crate::solid::{cross, unit};

use super::paint;
use super::surfaces::{box_model, slab};

/// A pilot's parts as boxes in body lengths about its hips: `[across, toward the head,
/// toward the face]` corners and whether it is the helmet.
type BodyBox = ([f32; 3], [f32; 3], bool);

/// The torso, helmeted head and arms every pose shares, then the legs of `pose`.
fn pilot_boxes(pose: Pose) -> Vec<BodyBox> {
    let mut boxes = vec![
        ([-0.11, 0.0, -0.07], [0.11, 0.36, 0.07], false),
        ([-0.065, 0.37, -0.06], [0.065, 0.51, 0.07], true),
    ];
    for side in [-1.0f32, 1.0] {
        let across = |a: f32, b: f32| if side > 0.0 { [a, b] } else { [-b, -a] };
        let [a0, a1] = across(0.02, 0.1);
        match pose {
            Pose::Seated => {
                let [s0, s1] = across(0.11, 0.17);
                // Thigh forward from the hip, shin down from the knee, upper arm down from
                // the shoulder, forearm forward to the stick.
                boxes.push(([a0, -0.05, -0.04], [a1, 0.05, 0.27], false));
                boxes.push(([a0, -0.3, 0.19], [a1, 0.0, 0.28], false));
                boxes.push(([s0, 0.12, -0.04], [s1, 0.34, 0.04], false));
                boxes.push(([s0, 0.12, 0.0], [s1, 0.18, 0.2], false));
            }
            Pose::Prone => {
                // Legs straight on from the hips; the arms reach the control bar as rods.
                boxes.push(([a0, -0.48, -0.05], [a1, 0.0, 0.05], false));
            }
        }
    }
    boxes
}

/// Unit-box lengths of one body length along each axis of `outer`: `size` is a share of
/// the box's depth, so a body length measures `size` along `z` and the same metres along
/// `x` and `y`.
#[must_use]
pub(super) fn body_scale(pilot: Option<Pilot>, outer: Box3) -> [f32; 3] {
    let size = pilot.map_or(0.0, |p| p.size);
    let depth = outer.length();
    [outer.width(), outer.height(), outer.length()].map(|span| {
        if span > f32::EPSILON {
            size * depth / span
        } else {
            0.0
        }
    })
}

/// A thin square rod of half-thickness `half`, in body lengths, from `a` to `b`, laid out
/// in body space and mapped by `place` into metres.
fn rod(
    m: &mut Model,
    place: &impl Fn([f32; 3]) -> [f32; 3],
    a: [f32; 3],
    b: [f32; 3],
    half: f32,
    colour: Colour,
) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let mut side = unit(cross(d, [1.0, 0.0, 0.0]));
    if side.iter().all(|c| c.abs() <= f32::EPSILON) {
        side = unit(cross(d, [0.0, 1.0, 0.0]));
    }
    let lift = unit(cross(d, side));
    let at = |c: [f32; 3], s: f32, l: f32| {
        [
            c[0] + (side[0] * s + lift[0] * l) * half,
            c[1] + (side[1] * s + lift[1] * l) * half,
            c[2] + (side[2] * s + lift[2] * l) * half,
        ]
    };
    let corners = [
        at(a, -1.0, -1.0),
        at(b, -1.0, -1.0),
        at(b, 1.0, -1.0),
        at(a, 1.0, -1.0),
    ];
    let base = place(a);
    let raised = place([
        a[0] + lift[0] * 2.0 * half,
        a[1] + lift[1] * 2.0 * half,
        a[2] + lift[2] * 2.0 * half,
    ]);
    let offset = [
        raised[0] - base[0],
        raised[1] - base[1],
        raised[2] - base[2],
    ];
    m.add(slab(corners.map(place), offset), colour, Look::Gouraud);
}

/// The pilot in box `b`, `body` unit-box lengths to a body length along each axis: seated
/// faces the nose; prone lies head to the nose, face down, hanging by a strap from the
/// first wing above it and holding a control bar braced up to that wing's root.
#[must_use]
pub(super) fn pilot_model(pilot: &Pilot, wings: &[PlacedWing], b: Box3, body: [f32; 3]) -> Model {
    let [bx, by, bz] = body;
    let [hx, hy, hz] = pilot.at;
    let to_unit = |[a, u, f]: [f32; 3]| match pilot.pose {
        Pose::Seated => [hx + a * bx, hy + u * by, hz + f * bz],
        Pose::Prone => [hx + a * bx, hy - f * by, hz + u * bz],
    };
    let place = |p: [f32; 3]| b.point_at(to_unit(p));
    let mut m = Model::new();
    for (lo, hi, helmet) in pilot_boxes(pilot.pose) {
        let (p, q) = (to_unit(lo), to_unit(hi));
        let (lo_u, hi_u) = (
            [p[0].min(q[0]), p[1].min(q[1]), p[2].min(q[2])],
            [p[0].max(q[0]), p[1].max(q[1]), p[2].max(q[2])],
        );
        m.push(box_model(
            b,
            lo_u,
            hi_u,
            paint(if helmet { pilot.helmet } else { pilot.suit }),
            Look::Flat,
        ));
    }
    if pilot.pose != Pose::Prone || by <= f32::EPSILON {
        return m;
    }
    let Some(wing) = wings.iter().find(|w| w.y > pilot.at[1]) else {
        return m;
    };
    // The wing's root, in body lengths toward the face (down when prone).
    let wing_f = (hy - wing.y) / by;
    let dark = paint(Ramp::Black);
    // The strap from the back up to the wing.
    rod(
        &mut m,
        &place,
        [0.0, 0.18, -0.07],
        [0.0, 0.18, wing_f],
        0.012,
        dark,
    );
    // The bar below and ahead of the head, its two uprights up to the keel over the chest,
    // and the arms from the shoulders to the bar.
    let ends = [-0.32f32, 0.32].map(|a| [a, 0.46, 0.3]);
    rod(&mut m, &place, ends[0], ends[1], 0.012, dark);
    for end in ends {
        rod(&mut m, &place, end, [0.0, 0.3, wing_f], 0.012, dark);
    }
    for side in [-1.0f32, 1.0] {
        rod(
            &mut m,
            &place,
            [0.14 * side, 0.33, 0.0],
            [0.2 * side, 0.46, 0.28],
            0.03,
            paint(pilot.suit),
        );
    }
    m
}

/// The rider plane built statically in its box over the host, and its struts between the
/// two centrelines; the rider's moving parts do not turn, so its joints are laid in flat.
#[must_use]
pub(super) fn rider_model(rider: &PlacedRider, host_b: Box3, budget: &mut Budget) -> Model {
    let mut m = Model::new();
    let Ok(rb) = Box3::try_new(host_b.point_at(rider.lo), host_b.point_at(rider.hi)) else {
        return m;
    };
    let aspect = rb.height() / rb.width().max(f32::EPSILON);
    let body = body_scale(rider.plane.pilot, rb);
    let (built, joints, _) = super::build_static(&rider.plane, rb, aspect, body, budget, false);
    m.push(built);
    for (_, child) in joints {
        m.push(child);
    }
    // Centreline to centreline, so a strut meets both bodies where they taper.
    let top = rider.plane.fuselage.map_or(rider.lo[1] + 0.01, |f| {
        rider.lo[1] + f.y * (rider.hi[1] - rider.lo[1])
    });
    let count = rider.struts;
    for i in 0..count {
        let t = if count > 1 {
            0.3 + 0.4 * f32::from(i) / f32::from(count.saturating_sub(1))
        } else {
            0.5
        };
        let z = rider.lo[2] + t * (rider.hi[2] - rider.lo[2]);
        let strut = box_model(
            host_b,
            [0.495, rider.host_mid, z - 0.008],
            [0.505, top, z + 0.008],
            paint(Ramp::Grey),
            Look::Flat,
        );
        if budget.spend(strut.tris()) {
            m.push(strut);
        }
    }
    m
}
