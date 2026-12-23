//! The ordnance kinds' builders, in budget order.
//!
//! Every share is of the local box `b` (x across, y up, z tail to nose), built into the local
//! model the caller places by the row's heading frame.

use stunt_core::contracts::{Activation, EmissiveMaterial};

use crate::prelude::*;
use crate::solid::{self, Caps, SideShading, Solid};

use super::armour::{add, add_box, at, share_box};
use super::{Feature, Kind, Params, colours, has};

/// The corners round a bomb's or missile's body, enough for its Gouraud shading to read round.
const ROUND_SIDES: usize = 12;

/// The half-widths of a body of revolution about the box's long axis: its centre `(x, y)` and
/// the radii that a ring of radius share 1 reaches in `x` and `y`.
#[derive(Clone, Copy)]
pub(super) struct Axle {
    pub(super) centre: [f32; 2],
    pub(super) radius: [f32; 2],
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
pub(super) fn spindle(b: Box3, axle: Axle, stations: &[[f32; 2]], sides: usize) -> Option<Solid> {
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

/// The free-fall bomb: a swelling body, four tail fins in a cross, a dark tail ring, a shoulder
/// band and a nose tip in the trim colour.
///
/// `banded` (trim band) and `red_fins` (trim fins and tail ring) instead take a blunt nose in the
/// body colour with a trim ring, a fuze spike with its arming vane, and two lugs.
/// `upright` stands a slimmer body on its fins, nose up.
pub(super) fn bomb(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    if has(p, Feature::Upright) {
        upright_bomb(p, b, budget, m);
        return;
    }
    let (paint, trim) = colours(p);
    let banded = has(p, Feature::Banded);
    let red_fins = has(p, Feature::RedFins);
    let sides = ROUND_SIDES;
    let blunt = banded || red_fins;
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
    // The painted variants carry a long barrel with a blunt nose instead.
    let barrel = [
        [0.0, 0.28],
        [0.18, 0.62],
        [0.36, 0.92],
        [0.72, 0.94],
        [0.86, 0.82],
        [0.93, 0.50],
    ];
    let stations = if blunt { barrel } else { stations };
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
    let shoulder = if blunt {
        (0.62, 0.655, 0.945, 0.945)
    } else {
        (0.70, 0.735, 0.915, 0.885)
    };
    for (z0, z1, r0, r1, ink) in [
        (0.01, 0.11, 0.97, 0.97, ring_ink),
        (shoulder.0, shoulder.1, shoulder.2, shoulder.3, band_ink),
    ] {
        let rings = [
            ring(axle, at(b, 2, z0), r0, sides),
            ring(axle, at(b, 2, z1), r1, sides),
        ];
        if let Ok(band) = Solid::loft(&rings, Caps::Neither, SideShading::Smooth) {
            add_round(m, budget, both_sides(band), ink);
        }
    }

    // 5. The nose tip and the fuze on it, or a fuze spike with its arming vane and two lugs.
    if blunt {
        blunt_nose(p, b, axle, budget, m);
        return;
    }
    if let Some(tip) = spindle(b, axle, &[[0.93, 0.30], [0.99, 0.10]], sides) {
        add_round(m, budget, tip, trim);
    }
    if let Some(fuze) = spindle(b, axle, &[[0.99 - 0.02 * w / l, 0.06], [1.0, 0.04]], sides) {
        add(m, budget, fuze, swatch::BLACK);
    }
}

/// The blunt bomb's front end: a fuze spike with a four-bladed arming vane, and two suspension
/// lugs on its back.
fn blunt_nose(p: &Params, b: Box3, axle: Axle, budget: &mut Budget, m: &mut Model) {
    let (_, trim) = colours(p);
    let [cx, cy] = axle.centre;
    let [rx, ry] = axle.radius;
    let vane_ink = if has(p, Feature::Banded) {
        swatch::RED
    } else {
        swatch::BLACK.lighter(0.12)
    };
    // 1. A painted ring where the nose starts to close.
    let rings = [
        ring(axle, at(b, 2, 0.80), 0.90, ROUND_SIDES),
        ring(axle, at(b, 2, 0.84), 0.865, ROUND_SIDES),
    ];
    if let Ok(band) = Solid::loft(&rings, Caps::Neither, SideShading::Smooth) {
        add_round(m, budget, both_sides(band), trim);
    }
    // 2. The spike.
    if let Some(spike) = spindle(b, axle, &[[0.93, 0.12], [1.0, 0.08]], 8) {
        add(m, budget, spike, swatch::BLACK);
    }
    // 3. The vane.
    let thick = 0.012 * b.size()[2];
    for (up, centre, radius, level) in [(true, cx, rx, cy), (false, cy, ry, cx)] {
        let points = [
            [centre - 0.30 * radius, at(b, 2, 0.965)],
            [centre + 0.30 * radius, at(b, 2, 0.965)],
            [centre + 0.30 * radius, at(b, 2, 0.985)],
            [centre - 0.30 * radius, at(b, 2, 0.985)],
        ];
        if let Some(blade) = fin(&points, up, level, thick) {
            add(m, budget, blade, vane_ink);
        }
    }
    // 4. The lugs.
    for z in [0.40, 0.64] {
        if let Some(lug) = share_box(b, [0.46, 0.94, z], [0.54, 1.0, z + 0.05]) {
            add_box(m, budget, lug, swatch::BLACK.lighter(0.12));
        }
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

/// The cruise missile: a slim fuselage with a rounded nose in the trim colour, straight wings,
/// three tail fins, an air intake under the belly and a glowing exhaust.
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

    // 1-2. The fuselage and the rounded nose.
    if let Some(body) = spindle(b, axle, &[[0.0, 0.74], [0.09, 1.0], [0.84, 1.0]], sides) {
        add_round(m, budget, body, paint);
    }
    let dome = [[0.84, 1.0], [0.91, 0.90], [0.97, 0.62], [1.0, 0.22]];
    if let Some(nose) = spindle(b, axle, &dome, sides) {
        add_round(m, budget, nose, trim);
    }

    // 3. Straight slim wings at mid-body, tips at the box's sides, with a cap on each.
    let thick = 0.06 * h;
    for side in [1.0f32, -1.0] {
        let root = cx + side * 0.7 * radius;
        let tip = cx + side * 0.48 * w;
        let points = [
            [root, z(0.55)],
            [tip, z(0.51)],
            [tip, z(0.43)],
            [root, z(0.40)],
        ];
        if let Some(wing) = fin(&points, true, cy - 0.1 * radius, thick) {
            add(m, budget, wing, paint);
        }
        let cap = [
            [tip, z(0.53)],
            [cx + side * 0.5 * w, z(0.51)],
            [cx + side * 0.5 * w, z(0.41)],
            [tip, z(0.41)],
        ];
        if let Some(cap) = fin(&cap, true, cy - 0.1 * radius, 2.0 * thick) {
            add(m, budget, cap, trim.darker(0.25));
        }
    }

    // 4. Three tail fins: one upright to the box top, two splayed below.
    let tail = paint.darker(0.15);
    let reach = at(b, 1, 1.0) - cy;
    for angle in [0.0f32, 120.0, -120.0] {
        let points = [
            [cx - thick / 2.0, cy + 0.8 * radius],
            [cx + thick / 2.0, cy + 0.8 * radius],
            [cx + thick / 2.0, cy + reach],
            [cx - thick / 2.0, cy + reach],
        ];
        let Ok(profile) = Profile::poly(&points) else {
            continue;
        };
        if let Ok(blade) = Solid::extrude(&profile, Axis::Z, z(0.0)..z(0.13), Caps::Both) {
            let (sin, cos) = angle.to_radians().sin_cos();
            let turned = blade.map(|[x, y, z]| {
                let (dx, dy) = (x - cx, y - cy);
                [cx + dx * cos - dy * sin, cy + dx * sin + dy * cos, z]
            });
            add(m, budget, turned, tail);
        }
    }

    // 5. A dark band behind the nose.
    let collar = [
        ring(axle, z(0.805), 1.03, sides),
        ring(axle, z(0.835), 1.03, sides),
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
    if has(p, Feature::Flame) {
        return homing_parts(p, b, axle);
    }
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

/// The flaming rocket's pieces: a glass seeker dome, small foreplanes and clipped tail fins
/// with a roller block at each tip.
fn homing_parts(p: &Params, b: Box3, axle: Axle) -> Vec<(Solid, Colour, bool)> {
    let (paint, trim) = colours(p);
    let z = |share: f32| at(b, 2, share);
    let mut out = Vec::new();
    let body = [[0.0, CASING * 0.8], [0.05, CASING], [0.92, CASING]];
    if let Some(body) = spindle(b, axle, &body, 8) {
        out.push((body, paint, true));
    }
    let banded = has(p, Feature::Banded);
    let dome = [[0.92, CASING], [0.97, CASING * 0.75], [1.0, CASING * 0.25]];
    if let Some(dome) = spindle(b, axle, &dome, 8) {
        out.push((dome, if banded { trim } else { swatch::GLASS }, true));
    }
    let thick = 0.07 * b.width();
    let [cx, cy] = axle.centre;
    for side in [1.0f32, -1.0] {
        for (up, centre, radius, level) in [
            (true, cx, axle.radius[0], cy),
            (false, cy, axle.radius[1], cx),
        ] {
            let across = |share: f32| centre + side * share * radius;
            let fore = [
                [across(CASING * 0.8), z(0.89)],
                [across(0.62), z(0.82)],
                [across(0.62), z(0.79)],
                [across(CASING * 0.8), z(0.79)],
            ];
            let tail = [
                [across(CASING * 0.8), z(0.24)],
                [across(1.0), z(0.13)],
                [across(1.0), z(0.0)],
                [across(CASING * 0.8), z(0.0)],
            ];
            let roller = [
                [across(0.84), z(0.0)],
                [across(1.0), z(0.0)],
                [across(1.0), z(0.04)],
                [across(0.84), z(0.04)],
            ];
            for (points, ink, depth) in [
                (fore, trim, thick),
                (tail, trim, thick),
                (roller, swatch::BLACK.lighter(0.12), 2.5 * thick),
            ] {
                if let Some(solid) = fin(&points, up, level, depth) {
                    out.push((solid, ink, false));
                }
            }
        }
    }
    let bands: &[(f32, Colour)] = if banded {
        &[(0.30, trim), (0.55, trim), (0.80, trim)]
    } else {
        &[(0.72, swatch::OCHRE), (0.40, swatch::BLACK.lighter(0.12))]
    };
    for &(z0, ink) in bands {
        let rings = [
            ring(axle, z(z0), CASING * 1.04, 8),
            ring(axle, z(z0 + 0.04), CASING * 1.04, 8),
        ];
        if let Ok(band) = Solid::loft(&rings, Caps::Neither, SideShading::Smooth) {
            out.push((both_sides(band), ink, true));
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

/// Four swept fins at 45 degrees reaching `reach` share out, with root chord `root` and tip
/// chord `tip` along z.
fn cross_fins(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    root: [f32; 2],
    tip: [f32; 2],
    reach: f32,
    colour: Colour,
) {
    let thick = 0.02 * b.width();
    for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let at = |r: f32, z: f32| b.point_at([0.5 + sx * r, 0.5 + sy * r, z]);
        let quad = [
            at(0.05, root[0]),
            at(0.05, root[1]),
            at(reach, tip[1]),
            at(reach, tip[0]),
        ];
        let normal = solid::unit(solid::facet([quad[0], quad[1], quad[2]]));
        let half = [
            0.5 * thick * normal[0],
            0.5 * thick * normal[1],
            0.5 * thick * normal[2],
        ];
        let ring = |sign: f32| -> Vec<[f32; 3]> {
            quad.iter()
                .map(|p| {
                    [
                        p[0] + sign * half[0],
                        p[1] + sign * half[1],
                        p[2] + sign * half[2],
                    ]
                })
                .collect()
        };
        if let Ok(fin) = Solid::loft(&[ring(-1.0), ring(1.0)], Caps::Both, SideShading::Faceted) {
            add(m, budget, fin, colour);
        }
    }
}

/// The staged missile: a booster with four lattice fins, an open interstage, a slim sustainer
/// with foreplanes behind a pointed nose and the same exhaust flame the plain missile draws.
/// The casings are a pale shade of the paint; the nose and fins take the trim.
fn staged_missile(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let w = b.width();
    let radius = w / 2.0;
    let centre = b.point_at([0.5, 0.5, 0.0]);
    let axle = Axle {
        centre: [centre[0], centre[1]],
        radius: [radius, radius],
    };
    let (paint, trim) = colours(p);
    let pale = paint.lighter(0.3);
    for (stations, sides, ink) in [
        (&[[0.11, 0.26], [0.14, 0.32], [0.37, 0.32]][..], 12, pale),
        (&[[0.37, 0.32], [0.40, 0.20]][..], 12, swatch::NAVY_GREY),
        (&[[0.50, 0.17], [0.88, 0.17]][..], 12, pale),
        (&[[0.88, 0.172], [0.95, 0.10], [1.0, 0.0]][..], 12, trim),
    ] {
        if let Some(part) = spindle(b, axle, stations, sides) {
            add_round(m, budget, part, ink);
        }
    }
    // The open interstage: four struts from the booster to the sustainer.
    for (x, y) in [(0.62, 0.50), (0.38, 0.50), (0.50, 0.62), (0.50, 0.38)] {
        let strut = super::armour::round_bar(
            b.point_at([x, y, 0.39]),
            b.point_at([0.5 + 0.5 * (x - 0.5), 0.5 + 0.5 * (y - 0.5), 0.51]),
            0.035 * w,
            4,
        );
        add_round(m, budget, strut, swatch::NAVY_GREY);
    }
    // Small foreplanes just behind the nose.
    cross_fins(
        m,
        budget,
        b,
        [0.76, 0.86],
        [0.76, 0.79],
        0.24,
        trim.lighter(0.35),
    );
    // Four lattice fins round the booster's tail: a frame and a cross bar each.
    for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let at = |r: f32, z: f32| b.point_at([0.5 + sx * r, 0.5 + sy * r, z]);
        for (from, to) in [
            (at(0.10, 0.15), at(0.36, 0.15)),
            (at(0.10, 0.27), at(0.36, 0.27)),
            (at(0.36, 0.15), at(0.36, 0.27)),
            (at(0.23, 0.15), at(0.23, 0.27)),
            (at(0.10, 0.21), at(0.36, 0.21)),
        ] {
            add(
                m,
                budget,
                solid::rod(from, to, 0.024 * w, 4),
                trim.lighter(0.35),
            );
        }
    }
    if let Some(band) = spindle(b, axle, &[[0.56, 0.19], [0.60, 0.19]], 12) {
        add_round(m, budget, band, swatch::BLACK.lighter(0.12));
    }
    if has(p, Feature::Flame) {
        let tongues = [
            ([[0.07, CASING * 0.75], [0.17, CASING * 0.95]], swatch::GOLD),
            ([[0.0, 0.0], [0.07, CASING * 0.75]], swatch::RED),
        ];
        for (stations, ink) in tongues {
            if let Some(tongue) = spindle(b, axle, &stations, 8) {
                add_round(m, budget, tongue, ink);
            }
        }
        m.lamp(
            [axle.centre[0], axle.centre[1], at(b, 2, 0.10)],
            FLAME_AMBER,
        );
        m.lamp([axle.centre[0], axle.centre[1], at(b, 2, 0.02)], FLAME_RED);
    }
}

/// The missile in flight: a thin casing with a pointed nose and two sets of fins, `pitched`
/// nose-up.
///
/// `flame` glows at its tail and takes a glass dome, foreplanes and clipped tail fins.
pub(super) fn missile(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    if has(p, Feature::Booster) {
        staged_missile(p, b, budget, m);
        return;
    }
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

/// The missile on its launcher: dark legs, a rail slab in trim, and the missile resting nose-up
/// above it.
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

    // 2. The launcher bed, the pedestal under it and four splayed legs.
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

/// The missile standing on end: an upright casing with a blunt cap, grid fins, a cable raceway
/// and a flared nozzle.
///
/// `pit` stands it over a black octagonal pit; `tube` leaves it an open launch tube without the
/// cap and grid fins; `skirt` makes it short and fat, with four fins and a flared skirt under a
/// trim cone.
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
    let tube = has(p, Feature::Tube);
    let finless = has(p, Feature::Finless);
    let staged = has(p, Feature::Staged);
    let casing = if skirt {
        0.94
    } else if pit {
        0.55
    } else if finless {
        1.0
    } else {
        0.68
    };
    let (foot, shoulder) = if skirt {
        (0.19, 0.70)
    } else if tube {
        (0.035, 0.97)
    } else if staged {
        (0.04, 0.93)
    } else if finless {
        (0.035, 0.76)
    } else {
        (0.035, 0.91)
    };

    // 1. The casing, open at the top on a tube, or the three tapering stages.
    let caps = if tube { Caps::Neither } else { Caps::Both };
    // A finless missile's band is a slice of its casing, so it never stands proud of it.
    let band = if p.trim.is_some() { trim } else { paint };
    // Its shoulders and nose are a lighter shade than the casing.
    let shade = paint.lighter(0.25);
    if staged {
        for (stations, ink) in [
            (&[[foot, 1.0], [0.30, 1.0]][..], paint),
            (&[[0.30, 1.0], [0.36, 1.0]][..], band),
            (&[[0.36, 1.0], [0.48, 1.0]][..], paint),
            (&[[0.48, 1.0], [0.54, 0.62]][..], shade),
            (&[[0.54, 0.62], [0.78, 0.62]][..], paint),
            (&[[0.78, 0.62], [0.84, 0.36]][..], shade),
            (&[[0.84, 0.36], [0.93, 0.36]][..], paint),
        ] {
            if let Some(part) = loft(stations, Caps::Both, 12) {
                add_round(m, budget, part, ink);
            }
        }
    } else if finless {
        for (stations, ink) in [
            (&[[foot, 1.0], [0.30, 1.0]][..], paint),
            (&[[0.30, 1.0], [0.36, 1.0]][..], band),
            (&[[0.36, 1.0], [0.76, 1.0]][..], paint),
        ] {
            if let Some(part) = loft(stations, caps, 12) {
                add_round(m, budget, part, ink);
            }
        }
    } else if let Some(body) = loft(&[[foot, casing], [shoulder, casing]], caps, 12) {
        add_round(m, budget, body, paint);
    }
    // 2. The tube's mouth, the finless or staged tip, the fat missile's cone, or a blunt cap.
    if tube {
        if let Some(mouth) = loft(&[[0.955, casing], [0.96, casing]], Caps::Both, 12) {
            add(m, budget, mouth, swatch::BLACK);
        }
        if let Some(rim) = loft(
            &[[0.965, casing * 1.12], [1.0, casing * 1.12]],
            Caps::Neither,
            12,
        ) {
            add_round(m, budget, both_sides(rim), paint.darker(0.2));
        }
    } else if staged {
        if let Some(tip) = loft(&[[0.93, 0.36], [1.0, 0.0]], Caps::Both, 12) {
            add_round(m, budget, tip, shade);
        }
    } else if finless {
        if let Some(tip) = loft(&[[0.76, 1.0], [0.92, 0.62], [1.0, 0.30]], Caps::Both, 12) {
            add_round(m, budget, tip, shade);
        }
    } else {
        let (nose, ink): (&[[f32; 2]], Colour) = if skirt {
            (&[[0.70, 0.62], [0.86, 0.34], [1.0, 0.0]], trim)
        } else {
            (
                &[[0.91, casing], [0.97, casing * 0.82], [1.0, casing * 0.38]],
                paint.darker(0.25),
            )
        };
        if let Some(nose) = loft(nose, Caps::Both, 12) {
            add_round(m, budget, nose, ink);
        }
    }
    // 3. Bands round the casing; a finless missile's one trim band is part of its casing.
    if !finless {
        for (at, ink) in [
            (shoulder - 0.09, swatch::OCHRE),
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
    }
    // 4. The nozzle under it, flared.
    let flare = if skirt { 0.62 } else { casing * 0.95 };
    if let Some(nozzle) = loft(&[[0.0, flare], [foot, casing * 0.6]], Caps::Both, 8) {
        add_round(m, budget, nozzle, paint.darker(0.35));
    }
    // 5. The fat missile's exhaust throat, fins and skirt, or a cable raceway and grid fins.
    if skirt {
        if let Some(throat) = loft(&[[0.0, 0.26], [0.004, 0.26]], Caps::Both, 8) {
            add(
                m,
                budget,
                throat.map(|[x, y, z]| [x, y - 0.006, z]),
                swatch::OCHRE,
            );
        }
        for angle in [0.0f32, 90.0, 180.0, 270.0] {
            let points = [
                [casing * 0.8, y(0.0)],
                [1.0, y(0.0)],
                [1.0, y(0.12)],
                [casing * 0.8, y(0.34)],
            ];
            if let Some(solid) = radial_fin(&points, [cx, cz], radius, angle, 0.07 * w) {
                add(m, budget, solid, paint.darker(0.2));
            }
        }
        if let Some(flare) = loft(&[[0.05, 1.0], [0.24, casing]], Caps::Neither, 12) {
            add_round(m, budget, both_sides(flare), paint.darker(0.2));
        }
    } else if !finless {
        let spine = [
            [casing * 0.9, y(foot + 0.06)],
            [casing * 1.18, y(foot + 0.06)],
            [casing * 1.18, y(shoulder - 0.12)],
            [casing * 0.9, y(shoulder - 0.12)],
        ];
        if let Some(solid) = radial_fin(&spine, [cx, cz], radius, 0.0, 0.14 * w) {
            add(m, budget, solid, paint.darker(0.2));
        }
        if !tube {
            grid_fins(p, b, [cx, cz], radius, casing, budget, m);
        }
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

/// Four lattice fins low on a standing missile: two slats and an end bar each, out to the box.
fn grid_fins(
    p: &Params,
    b: Box3,
    centre: [f32; 2],
    radius: [f32; 2],
    casing: f32,
    budget: &mut Budget,
    m: &mut Model,
) {
    let (paint, _) = colours(p);
    let y = |share: f32| at(b, 1, share);
    let thick = 0.20 * b.width();
    for angle in [0.0f32, 90.0, 180.0, 270.0] {
        let slat = |low: f32| {
            [
                [casing * 0.9, y(low)],
                [1.0, y(low)],
                [1.0, y(low + 0.008)],
                [casing * 0.9, y(low + 0.008)],
            ]
        };
        let bar = [
            [0.90, y(0.085)],
            [1.0, y(0.085)],
            [1.0, y(0.153)],
            [0.90, y(0.153)],
        ];
        for points in [slat(0.085), slat(0.145), bar] {
            if let Some(solid) = radial_fin(&points, centre, radius, angle, thick) {
                add(m, budget, solid, paint.darker(0.3));
            }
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

/// The bullet: a six-sided round, narrower at the back and pointed at the nose, glowing by day
/// and night.
pub(super) fn bullet(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let [cx, cy, _] = b.point_at([0.5, 0.5, 0.0]);
    let [w, h, _] = b.size();
    let axle = Axle {
        centre: [cx, cy],
        radius: [w / 2.0, h / 2.0],
    };
    let rings: Vec<_> = [[0.0, 0.7], [0.15, 1.0], [0.6, 1.0], [1.0, 0.0]]
        .iter()
        .map(|&[z, share]| ring(axle, at(b, 2, z), share, 6))
        .collect();
    // Half strength: at full, the added green turns the orange amber.
    let glow = EmissiveMaterial {
        strength: 0.5,
        activation: Activation::Always,
        ..EmissiveMaterial::night(paint.0)
    };
    if let Ok(round) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        let mut child = Model::new();
        child.add(round, paint, Look::Emissive(glow));
        m.try_add(budget, child);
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
