//! The ordnance kinds' builders, in budget order.
//!
//! Every share is of the local box `b` (x across, y up, z tail to nose), built into the local
//! model the caller places by the row's heading frame.

use crate::prelude::*;
use crate::solid::{self, Caps, SideShading, Solid};

use super::armour::{add, add_box, at, share_box};
use super::{Feature, Kind, Params, colours, has};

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
/// painted nose tip, banded at the shoulder.
///
/// `banded` paints the nose like the body and the band in trim, `red_fins` paints the fins and
/// tail ring in trim, and `upright` stands a slimmer body on its fins, nose up.
pub(super) fn bomb(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    if has(p, Feature::Upright) {
        upright_bomb(p, b, budget, m);
        return;
    }
    let (paint, trim) = colours(p);
    let banded = has(p, Feature::Banded);
    let red_fins = has(p, Feature::RedFins);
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
    let fin_ink = if red_fins { trim } else { swatch::BLACK };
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
                add(m, budget, solid, fin_ink);
            }
        }
    }

    // 3. The tail ring round the fin tips, and 4. the band at the shoulder.
    let ring_ink = if red_fins {
        trim.darker(0.35)
    } else {
        swatch::BLACK.lighter(0.12)
    };
    let band_ink = if banded {
        trim
    } else if red_fins {
        swatch::BLACK.lighter(0.12)
    } else {
        swatch::OCHRE
    };
    for (z0, z1, r0, r1, ink) in [
        (0.01, 0.11, 0.97, 0.97, ring_ink),
        (0.70, 0.735, 0.915, 0.885, band_ink),
    ] {
        let rings = [
            ring(axle, at(b, 2, z0), r0, sides),
            ring(axle, at(b, 2, z1), r1, sides),
        ];
        if let Ok(band) = Solid::loft(&rings, Caps::Neither, SideShading::Smooth) {
            add_round(m, budget, both_sides(band), ink);
        }
    }

    // 5. The nose tip and the fuze on it.
    let (tip_ink, fuze_ink) = if banded {
        (paint.darker(0.15), swatch::RED)
    } else {
        (trim, swatch::BLACK)
    };
    if let Some(tip) = spindle(b, axle, &[[0.93, 0.30], [0.99, 0.10]], sides) {
        add_round(m, budget, tip, tip_ink);
    }
    if let Some(fuze) = spindle(b, axle, &[[0.99 - 0.02 * w / l, 0.06], [1.0, 0.04]], sides) {
        add(m, budget, fuze, fuze_ink);
    }
}

/// The bomb standing nose up: a slim casing on four trim fins, built along `+y`.
fn upright_bomb(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let [cx, _, cz] = b.point_at([0.5, 0.0, 0.5]);
    let [w, _, d] = b.size();
    let radius = [w / 2.0, d / 2.0];
    let y = |share: f32| at(b, 1, share);
    let loft = |stations: &[[f32; 2]], caps: Caps| {
        let rings: Vec<_> = stations
            .iter()
            .map(|&[at, share]| level_ring([cx, cz], radius, y(at), share, ROUND_SIDES))
            .collect();
        Solid::loft(&rings, caps, SideShading::Smooth).ok()
    };

    // 1. The casing and its pointed nose.
    if let Some(casing) = loft(&[[0.02, 0.50], [0.09, 0.66], [0.74, 0.66]], Caps::Both) {
        add_round(m, budget, casing, paint);
    }
    if let Some(nose) = loft(&[[0.74, 0.66], [0.88, 0.40], [1.0, 0.0]], Caps::Both) {
        add_round(m, budget, nose, paint.darker(0.15));
    }
    // 2. The collar under the nose.
    if let Some(collar) = loft(&[[0.70, 0.69], [0.73, 0.69]], Caps::Neither) {
        add_round(m, budget, both_sides(collar), swatch::OCHRE);
    }
    // 3. Four fins it stands on.
    for angle in [0.0f32, 90.0, 180.0, 270.0] {
        let points = [
            [0.55, y(0.0)],
            [1.0, y(0.0)],
            [1.0, y(0.05)],
            [0.55, y(0.19)],
        ];
        if let Some(solid) = radial_fin(&points, [cx, cz], radius, angle, 0.08 * w) {
            add(m, budget, solid, trim);
        }
    }
}

/// A ring of `sides` corners at height `y` about the upright axis through `centre` (x, z),
/// with radius share `share`, a flat side facing `+x`.
fn level_ring(
    centre: [f32; 2],
    radius: [f32; 2],
    y: f32,
    share: f32,
    sides: usize,
) -> Vec<[f32; 3]> {
    let step = std::f32::consts::TAU / sides as f32;
    (0..sides)
        .map(|k| {
            let angle = step * (k as f32 + 0.5);
            [
                centre[0] + share * radius[0] * angle.cos(),
                y,
                centre[1] + share * radius[1] * angle.sin(),
            ]
        })
        .collect()
}

/// An upright fin of `points` (`[radius share, y]`) standing out from the axis through `centre`
/// at a quarter turn `angle` degrees, `thick` metres thick.
fn radial_fin(
    points: &[[f32; 2]],
    centre: [f32; 2],
    radius: [f32; 2],
    angle: f32,
    thick: f32,
) -> Option<Solid> {
    let (sin, cos) = angle.to_radians().sin_cos();
    let along_x = cos.abs() > 0.5;
    let placed: Vec<[f32; 2]> = points
        .iter()
        .map(|&[share, y]| {
            if along_x {
                [centre[0] + cos * share * radius[0], y]
            } else {
                [y, centre[1] + sin * share * radius[1]]
            }
        })
        .collect();
    let profile = Profile::poly(&placed).ok()?;
    let (axis, level) = if along_x {
        (Axis::Z, centre[1])
    } else {
        (Axis::X, centre[0])
    };
    Solid::extrude(
        &profile,
        axis,
        level - thick / 2.0..level + thick / 2.0,
        Caps::Both,
    )
    .ok()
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

/// `solid` turned `radians` nose-up about the `x` axis through `pivot`.
fn pitched(solid: Solid, pivot: [f32; 3], radians: f32) -> Solid {
    let (sin, cos) = radians.sin_cos();
    solid.map(|[x, y, z]| {
        let (dy, dz) = (y - pivot[1], z - pivot[2]);
        [
            x,
            pivot[1] + dy * cos + dz * sin,
            pivot[2] + dz * cos - dy * sin,
        ]
    })
}

/// The share of a missile's half width its casing takes; its fins take the rest.
const CASING: f32 = 0.34;

/// A long thin missile along `z`, pieces as `(solid, colour, round)`: casing, nose, mid fins,
/// tail fins and collars, all about `axle` over the length of `b`.
fn missile_parts(p: &Params, b: Box3, axle: Axle) -> Vec<(Solid, Colour, bool)> {
    let (paint, trim) = colours(p);
    let z = |share: f32| at(b, 2, share);
    let mut out = Vec::new();
    let body = [[0.03, CASING * 0.8], [0.08, CASING], [0.80, CASING]];
    if let Some(body) = spindle(b, axle, &body, 8) {
        out.push((body, paint, true));
    }
    let nose = [[0.80, CASING], [0.91, CASING * 0.62], [1.0, 0.0]];
    if let Some(nose) = spindle(b, axle, &nose, 8) {
        let ink = if p.kind == Kind::RailMissile {
            paint
        } else if has(p, Feature::Flame) {
            trim
        } else {
            paint.lighter(0.12)
        };
        out.push((nose, ink, true));
    }
    let thick = 0.07 * b.width();
    let [cx, cy] = axle.centre;
    for side in [1.0f32, -1.0] {
        for (up, centre, radius, level) in [
            (true, cx, axle.radius[0], cy),
            (false, cy, axle.radius[1], cx),
        ] {
            let across = |share: f32| centre + side * share * radius;
            // Mid fins swept like arrowheads, then larger tail fins.
            for points in [
                [
                    [across(CASING * 0.8), z(0.73)],
                    [across(0.82), z(0.60)],
                    [across(CASING * 0.8), z(0.62)],
                ],
                [
                    [across(CASING * 0.8), z(0.22)],
                    [across(1.0), z(0.0)],
                    [across(CASING * 0.8), z(0.05)],
                ],
            ] {
                if let Some(solid) = fin(&points, up, level, thick) {
                    out.push((solid, trim, false));
                }
            }
        }
    }
    for (z0, share) in [(0.50, CASING * 1.04), (0.76, CASING * 1.04)] {
        let rings = [
            ring(axle, z(z0), share, 8),
            ring(axle, z(z0 + 0.025), share, 8),
        ];
        if let Ok(band) = Solid::loft(&rings, Caps::Neither, SideShading::Smooth) {
            out.push((both_sides(band), swatch::BLACK.lighter(0.12), true));
        }
    }
    out
}

/// Adds `solid` as a round or a flat piece.
fn add_piece(m: &mut Model, budget: &mut Budget, solid: Solid, ink: Colour, round: bool) {
    if round {
        add_round(m, budget, solid, ink);
    } else {
        add(m, budget, solid, ink);
    }
}

/// The missile in flight: a thin casing with a pointed nose and two sets of fins, `pitched`
/// nose-up, with a `flame` glowing at its tail.
pub(super) fn missile(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let centre = b.point_at([0.5, 0.5, 0.5]);
    let [w, h, l] = b.size();
    let radius = w / 2.0;
    let axle = Axle {
        centre: [centre[0], centre[1]],
        radius: [radius, radius],
    };
    let tilt = if has(p, Feature::Pitched) {
        (0.72 * h).atan2(l)
    } else {
        0.0
    };
    // With a flame the casing gives up the tail of the box to it.
    let flame = has(p, Feature::Flame);
    let casing = if flame {
        share_box(b, [0.0, 0.0, 0.14], [1.0, 1.0, 1.0]).unwrap_or(b)
    } else {
        b
    };
    for (solid, ink, round) in missile_parts(p, casing, axle) {
        add_piece(m, budget, pitched(solid, centre, tilt), ink, round);
    }

    if flame {
        // A gold root at the nozzle drawing out to a red tip.
        let pieces = [
            ([[0.07, CASING * 0.75], [0.17, CASING * 0.95]], swatch::GOLD),
            ([[0.0, 0.0], [0.07, CASING * 0.75]], swatch::RED),
        ];
        for (stations, ink) in pieces {
            if let Some(tongue) = spindle(b, axle, &stations, 8) {
                add(m, budget, pitched(tongue, centre, tilt), ink);
            }
        }
        m.lamp(
            [axle.centre[0], axle.centre[1], at(b, 2, 0.10)],
            FLAME_AMBER,
        );
        m.lamp([axle.centre[0], axle.centre[1], at(b, 2, 0.02)], FLAME_RED);
    }
}

/// The lamp palette entry at the flame's root.
const FLAME_AMBER: u8 = 217;

/// The lamp palette entry at the flame's tip.
const FLAME_RED: u8 = 218;

/// The missile on its launcher: a dark tripod, a rail slab in trim with its struts, and the
/// missile resting nose-up above it.
pub(super) fn rail_missile(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (_, trim) = colours(p);
    let dark = swatch::BLACK.lighter(0.18);

    // 1. The missile.
    let centre = b.point_at([0.5, 0.68, 0.5]);
    let [w, h, l] = b.size();
    let radius = 0.42 * w;
    let axle = Axle {
        centre: [centre[0], centre[1]],
        radius: [radius, radius],
    };
    let tilt = (0.42 * h).atan2(l);
    for (solid, ink, round) in missile_parts(p, b, axle) {
        add_piece(m, budget, pitched(solid, centre, tilt), ink, round);
    }

    // 2. The launcher bed, the pedestal under it and three splayed legs.
    if let Some(bed) = share_box(b, [0.24, 0.24, 0.20], [0.76, 0.34, 0.70]) {
        add_box(m, budget, bed, trim);
    }
    for (lo, hi) in [
        ([0.22, 0.34, 0.24], [0.30, 0.40, 0.66]),
        ([0.70, 0.34, 0.24], [0.78, 0.40, 0.66]),
    ] {
        if let Some(lip) = share_box(b, lo, hi) {
            add_box(m, budget, lip, trim.darker(0.2));
        }
    }
    if let Some(column) = share_box(b, [0.42, 0.04, 0.40], [0.58, 0.24, 0.52]) {
        add_box(m, budget, column, dark);
    }
    for foot in [
        [0.04, 0.0, 0.46],
        [0.96, 0.0, 0.46],
        [0.5, 0.0, 0.98],
        [0.5, 0.0, 0.02],
    ] {
        let leg = solid::rod(
            b.point_at([0.5, 0.10, 0.46]),
            b.point_at(foot),
            0.035 * w,
            4,
        );
        add(m, budget, leg, dark);
    }
    // 3. The arm holding the missile.
    let arm = solid::rod(
        b.point_at([0.5, 0.34, 0.52]),
        b.point_at([0.5, 0.62, 0.56]),
        0.05 * w,
        4,
    );
    add(m, budget, arm, dark);
}

/// The missile standing on end: an upright casing with four base fins and a flared nozzle.
///
/// `pit` stands it over a black octagonal pit; `skirt` makes it short and fat, with a flared
/// fin skirt under a trim cone.
pub(super) fn standing_missile(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let [cx, _, cz] = b.point_at([0.5, 0.0, 0.5]);
    let [w, _, d] = b.size();
    let radius = [w / 2.0, d / 2.0];
    let y = |share: f32| at(b, 1, share);
    let loft = |stations: &[[f32; 2]], caps: Caps, sides: usize| {
        let rings: Vec<_> = stations
            .iter()
            .map(|&[at, share]| level_ring([cx, cz], radius, y(at), share, sides))
            .collect();
        Solid::loft(&rings, caps, SideShading::Smooth).ok()
    };
    let skirt = has(p, Feature::Skirt);
    let pit = has(p, Feature::Pit);
    let casing = if skirt {
        0.94
    } else if pit {
        0.55
    } else {
        0.68
    };
    let (foot, shoulder) = if skirt { (0.19, 0.70) } else { (0.035, 0.88) };

    // 1. The casing.
    if let Some(body) = loft(&[[foot, casing], [shoulder, casing]], Caps::Both, 12) {
        add_round(m, budget, body, paint);
    }
    // 2. The nose.
    let (nose, ink): (&[[f32; 2]], Colour) = if skirt {
        (&[[0.70, 0.62], [0.86, 0.34], [1.0, 0.0]], trim)
    } else {
        (
            &[[0.88, casing], [0.95, casing * 0.66], [1.0, 0.0]],
            paint.darker(0.25),
        )
    };
    if let Some(nose) = loft(nose, Caps::Both, 12) {
        add_round(m, budget, nose, ink);
    }
    // 3. Bands round the casing.
    for (at, ink) in [
        (shoulder - 0.07, swatch::OCHRE),
        (foot + 0.30, swatch::BLACK.lighter(0.12)),
    ] {
        if let Some(band) = loft(
            &[[at, casing * 1.04], [at + 0.022, casing * 1.04]],
            Caps::Neither,
            12,
        ) {
            add_round(m, budget, both_sides(band), ink);
        }
    }
    // 4. The nozzle under it, flared.
    let flare = if skirt { 0.62 } else { casing * 0.95 };
    if let Some(nozzle) = loft(&[[0.0, flare], [foot, casing * 0.6]], Caps::Both, 8) {
        add_round(m, budget, nozzle, paint.darker(0.35));
    }
    // 5. Four fins.
    let (reach, top) = if skirt { (1.0, 0.34) } else { (1.0, 0.16) };
    let root = casing * 0.8;
    for angle in [0.0f32, 90.0, 180.0, 270.0] {
        let points = [
            [root, y(0.0)],
            [reach, y(0.0)],
            [reach, y(top * 0.35)],
            [root, y(top)],
        ];
        if let Some(solid) = radial_fin(&points, [cx, cz], radius, angle, 0.07 * w) {
            add(m, budget, solid, paint.darker(0.2));
        }
    }
    if skirt && let Some(flare) = loft(&[[0.05, 1.0], [0.24, casing]], Caps::Neither, 12) {
        add_round(m, budget, both_sides(flare), paint.darker(0.2));
    }
    // 6. The pit.
    if pit {
        if let Some(slab) = loft(&[[0.0, 1.0], [0.004, 1.0]], Caps::Both, 8) {
            add(m, budget, slab, swatch::BLACK);
        }
        if let Some(scorch) = loft(&[[0.0045, 0.78], [0.0065, 0.78]], Caps::Both, 8) {
            add(m, budget, scorch, swatch::ROOF_BROWN.darker(0.45));
        }
    }
}

/// The missile on show: it lies along the box on two thin stands, with a pointed nose cone and
/// three tail fins in the trim colour.
pub(super) fn display_missile(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let trim = trim.lighter(0.2);
    let [cx, cy, _] = b.point_at([0.5, 0.52, 0.0]);
    let [w, h, _] = b.size();
    let axle = Axle {
        centre: [cx, cy],
        radius: [0.36 * w, 0.17 * h],
    };
    let z = |share: f32| at(b, 2, share);

    // 1. The casing and nose cone.
    if let Some(body) = spindle(b, axle, &[[0.05, 0.85], [0.10, 1.0], [0.72, 1.0]], 6) {
        add_round(m, budget, body, paint);
    }
    if let Some(nose) = spindle(b, axle, &[[0.72, 1.0], [1.0, 0.0]], 6) {
        add_round(m, budget, nose, trim);
    }
    // 2. The upright fin and two flat ones at the tail.
    let upright = [
        [cy + 0.6 * axle.radius[1], z(0.0)],
        [at(b, 1, 1.0), z(0.05)],
        [cy + 0.6 * axle.radius[1], z(0.30)],
    ];
    if let Some(solid) = fin(&upright, false, cx, 0.05 * w) {
        add(m, budget, solid, trim);
    }
    for side in [1.0f32, -1.0] {
        let points = [
            [cx + side * 0.6 * axle.radius[0], z(0.02)],
            [cx + side * 0.5 * w, z(0.02)],
            [cx + side * 0.6 * axle.radius[0], z(0.26)],
        ];
        if let Some(solid) = fin(&points, true, cy, 0.04 * h) {
            add(m, budget, solid, trim);
        }
    }
    // 3. Two stands, each a post on a small foot.
    for at_z in [0.22, 0.62] {
        for (lo, hi) in [
            ([0.42, 0.05, at_z], [0.58, 0.40, at_z + 0.04]),
            ([0.20, 0.0, at_z - 0.02], [0.80, 0.05, at_z + 0.06]),
        ] {
            if let Some(part) = share_box(b, lo, hi) {
                add_box(m, budget, part, swatch::ROCK.darker(0.2));
            }
        }
    }
}

/// The landmine: a flat eight-sided case with a raised pressure plate, four triangular tabs in
/// trim and a fuze cap.
pub(super) fn mine(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let [cx, _, cz] = b.point_at([0.5, 0.0, 0.5]);
    let [w, _, d] = b.size();
    let radius = [w / 2.0, d / 2.0];
    let y = |share: f32| at(b, 1, share);
    let slab = |stations: &[[f32; 2]]| {
        let rings: Vec<_> = stations
            .iter()
            .map(|&[at, share]| level_ring([cx, cz], radius, y(at), share, 8))
            .collect();
        Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
    };

    // 1. The case: a low rim and a sloped shoulder.
    if let Some(case) = slab(&[[0.0, 1.0], [0.18, 1.0], [0.68, 0.62]]) {
        add(m, budget, case, paint.lighter(0.08));
    }
    // 2. The pressure plate, stepped.
    if let Some(plate) = slab(&[[0.68, 0.46], [0.84, 0.42]]) {
        add(m, budget, plate, paint.lighter(0.16));
    }
    // 3. Four tabs running down the shoulder from the cap.
    for angle in [0.0f32, 90.0, 180.0, 270.0] {
        let (sin, cos) = angle.to_radians().sin_cos();
        // The cross-section at radius share `r`, half `t` wide, between heights `y0` and `y1`.
        let section = |r: f32, t: f32, y0: f32, y1: f32| -> Vec<[f32; 3]> {
            [(-t, y0), (t, y0), (t, y1), (-t, y1)]
                .iter()
                .map(|&(across, share)| {
                    [
                        cx + radius[0] * (r * cos - across * sin),
                        y(share),
                        cz + radius[1] * (r * sin + across * cos),
                    ]
                })
                .collect()
        };
        let rings = [
            section(0.20, 0.06, 0.70, 0.93),
            section(0.46, 0.11, 0.66, 0.92),
            section(0.86, 0.18, 0.28, 0.46),
        ];
        if let Ok(tab) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            add(m, budget, tab, trim);
        }
    }
    // 4. The fuze cap.
    if let Some(cap) = slab(&[[0.84, 0.18], [1.0, 0.10]]) {
        add(m, budget, cap, swatch::OCHRE);
    }
}
