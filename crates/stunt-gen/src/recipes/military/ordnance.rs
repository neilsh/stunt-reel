//! The ordnance kinds' builders, in budget order.
//!
//! Every share is of the local box `b` (x across, y up, z tail to nose), built into the local
//! model the caller places by the row's heading frame.

use crate::prelude::*;
use crate::solid::{Caps, SideShading, Solid};

use super::armour::{add, add_box, at, share_box};
use super::{Params, colours};

/// The corners round a bomb's or missile's body, enough for its Gouraud shading to read round.
const ROUND_SIDES: usize = 12;

/// The half-widths of a body of revolution about the box's long axis: its centre `(x, y)` and
/// the radii that a ring of radius share 1 reaches in `x` and `y`.
#[derive(Clone, Copy)]
struct Axle {
    centre: [f32; 2],
    radius: [f32; 2],
}

/// The ring of `sides` corners at `z` with radius share `share`, a flat side facing up.
fn ring(axle: Axle, z: f32, share: f32, sides: usize) -> Vec<[f32; 3]> {
    let step = std::f32::consts::TAU / sides as f32;
    (0..sides)
        .map(|k| {
            let angle = step * (k as f32 + 0.5);
            [
                axle.centre[0] + share * axle.radius[0] * angle.cos(),
                axle.centre[1] + share * axle.radius[1] * angle.sin(),
                z,
            ]
        })
        .collect()
}

/// `solid` with a second copy of it wound the other way, so both sides draw.
///
/// The copy has vertices of its own, so the two sides' smooth normals do not cancel.
fn both_sides(mut solid: Solid) -> Solid {
    let mut back = solid.clone();
    for face in &mut back.faces {
        face.v.swap(1, 2);
    }
    solid.append(back);
    solid
}

/// Adds the round `solid` in `colour`, Gouraud-shading its smooth faces, when `budget` can pay.
pub(super) fn add_round(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    let mut child = Model::new();
    child.add(solid, colour, Look::Gouraud);
    m.try_add(budget, child);
}

/// The loft of `stations` (length share, radius share) about `axle`, ends capped.
fn spindle(b: Box3, axle: Axle, stations: &[[f32; 2]], sides: usize) -> Option<Solid> {
    let rings: Vec<_> = stations
        .iter()
        .map(|&[z, share]| ring(axle, at(b, 2, z), share, sides))
        .collect();
    Solid::loft(&rings, Caps::Both, SideShading::Smooth).ok()
}

/// A flat fin of `points` (`[across, length]` in metres), `thick` metres thick about `level`:
/// a horizontal fin (`across` is x) with `up`, else an upright one (`across` is y).
fn fin(points: &[[f32; 2]], up: bool, level: f32, thick: f32) -> Option<Solid> {
    let profile = Profile::poly(points).ok()?;
    let axis = if up { Axis::Y } else { Axis::X };
    Solid::extrude(
        &profile,
        axis,
        level - thick / 2.0..level + thick / 2.0,
        Caps::Both,
    )
    .ok()
}

/// The free-fall bomb: a swelling body, four tail fins in a cross, a dark tail ring and a
/// painted nose tip, with an ochre band at the shoulder.
pub(super) fn bomb(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let sides = ROUND_SIDES;
    let [cx, cy, _] = b.point_at([0.5, 0.5, 0.0]);
    let [w, h, l] = b.size();
    let axle = Axle {
        centre: [cx, cy],
        radius: [w / 2.0, h / 2.0],
    };

    // 1. The body, widest just behind the middle.
    let stations = [
        [0.0, 0.28],
        [0.18, 0.62],
        [0.40, 0.96],
        [0.56, 1.0],
        [0.78, 0.82],
        [0.93, 0.30],
    ];
    if let Some(body) = spindle(b, axle, &stations, sides) {
        add_round(m, budget, body, paint);
    }

    // 2. The four tail fins, a + cross reaching the ring.
    let thick = 0.05 * w;
    for side in [1.0f32, -1.0] {
        for (up, centre, radius, level) in [
            (true, cx, axle.radius[0], cy),
            (false, cy, axle.radius[1], cx),
        ] {
            let across = |share: f32| centre + side * share * radius;
            let z = |share: f32| at(b, 2, share);
            let points = [
                [across(0.15), z(0.0)],
                [across(1.0), z(0.0)],
                [across(1.0), z(0.11)],
                [across(0.45), z(0.27)],
            ];
            if let Some(solid) = fin(&points, up, level, thick) {
                add(m, budget, solid, swatch::BLACK);
            }
        }
    }

    // 3. The tail ring round the fin tips.
    let rings = [
        ring(axle, at(b, 2, 0.01), 0.97, sides),
        ring(axle, at(b, 2, 0.11), 0.97, sides),
    ];
    if let Ok(band) = Solid::loft(&rings, Caps::Neither, SideShading::Smooth) {
        add_round(m, budget, both_sides(band), swatch::BLACK.lighter(0.12));
    }

    // 4. An ochre filling band round the shoulder.
    let shoulder = [
        ring(axle, at(b, 2, 0.70), 0.915, sides),
        ring(axle, at(b, 2, 0.735), 0.885, sides),
    ];
    if let Ok(band) = Solid::loft(&shoulder, Caps::Neither, SideShading::Smooth) {
        add_round(m, budget, both_sides(band), swatch::OCHRE);
    }

    // 5. The nose tip and the fuze on it.
    if let Some(tip) = spindle(b, axle, &[[0.93, 0.30], [0.99, 0.10]], sides) {
        add_round(m, budget, tip, trim);
    }
    if let Some(fuze) = spindle(b, axle, &[[0.99 - 0.02 * w / l, 0.06], [1.0, 0.04]], sides) {
        add(m, budget, fuze, swatch::BLACK);
    }
}

/// The cruise missile: a slim fuselage with a painted nose cone, swept wings, canards, three
/// tail fins, an air intake under the belly and a glowing exhaust.
pub(super) fn cruise_missile(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let sides = ROUND_SIDES;
    let [cx, cy, _] = b.point_at([0.5, 0.42, 0.0]);
    let [w, h, _] = b.size();
    let radius = 0.31 * h;
    let axle = Axle {
        centre: [cx, cy],
        radius: [radius, radius],
    };
    let z = |share: f32| at(b, 2, share);

    // 1-2. The fuselage and the nose cone.
    if let Some(body) = spindle(b, axle, &[[0.0, 0.74], [0.09, 1.0], [0.83, 1.0]], sides) {
        add_round(m, budget, body, paint);
    }
    if let Some(nose) = spindle(b, axle, &[[0.83, 1.0], [0.93, 0.62], [1.0, 0.0]], sides) {
        add_round(m, budget, nose, trim);
    }

    // 3. The swept wings, tips at the box's sides.
    let thick = 0.06 * h;
    for side in [1.0f32, -1.0] {
        let root = cx + side * 0.7 * radius;
        let tip = cx + side * 0.5 * w;
        let points = [
            [root, z(0.62)],
            [tip, z(0.36)],
            [tip, z(0.27)],
            [root, z(0.42)],
        ];
        if let Some(wing) = fin(&points, true, cy - 0.1 * radius, thick) {
            add(m, budget, wing, paint);
        }
    }

    // 4. Two swept tail planes and the upright fin.
    let tail = paint.darker(0.15);
    for side in [1.0f32, -1.0] {
        let root = cx + side * 0.7 * radius;
        let tip = cx + side * 0.19 * w;
        let points = [
            [root, z(0.17)],
            [tip, z(0.06)],
            [tip, z(0.0)],
            [root, z(0.0)],
        ];
        if let Some(plane) = fin(&points, true, cy, thick) {
            add(m, budget, plane, tail);
        }
    }
    let upright = [
        [cy + 0.8 * radius, z(0.0)],
        [at(b, 1, 1.0), z(0.01)],
        [at(b, 1, 1.0), z(0.07)],
        [cy + 0.8 * radius, z(0.17)],
    ];
    if let Some(fin) = fin(&upright, false, cx, thick) {
        add(m, budget, fin, tail);
    }

    // 5. Two small canards and a dark band behind the nose.
    for side in [1.0f32, -1.0] {
        let root = cx + side * 0.7 * radius;
        let tip = cx + side * 0.14 * w;
        let points = [
            [root, z(0.77)],
            [tip, z(0.70)],
            [tip, z(0.67)],
            [root, z(0.69)],
        ];
        if let Some(canard) = fin(&points, true, cy, thick) {
            add(m, budget, canard, tail);
        }
    }
    let collar = [
        ring(axle, z(0.795), 1.03, sides),
        ring(axle, z(0.825), 1.03, sides),
    ];
    if let Ok(band) = Solid::loft(&collar, Caps::Neither, SideShading::Smooth) {
        add_round(m, budget, both_sides(band), swatch::BLACK.lighter(0.12));
    }

    // 6. The intake under the belly.
    if let Some(intake) = share_box(b, [0.46, 0.0, 0.30], [0.54, 0.22, 0.48]) {
        add_box(m, budget, intake, swatch::BLACK.lighter(0.12));
    }

    // 7. The exhaust nozzle at the tail.
    if let Some(nozzle) = spindle(b, axle, &[[-0.035, 0.66], [0.01, 0.50]], sides) {
        add_round(m, budget, nozzle, swatch::BLACK);
    }
    // The glow inside it.
    if let Some(glow) = spindle(b, axle, &[[-0.04, 0.34], [-0.03, 0.34]], sides) {
        add(m, budget, glow, swatch::OCHRE);
    }
}
