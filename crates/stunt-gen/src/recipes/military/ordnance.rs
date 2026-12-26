//! The ordnance kinds' builders, in budget order.
//!
//! Every share is of the local box `b` (x across, y up, z tail to nose), built into the local
//! model the caller places by the row's heading frame.

use stunt_core::contracts::{Activation, EmissiveMaterial};

use crate::prelude::*;
use crate::solid::{self, Caps, Round, SideShading, Solid};

use super::armour::{add, add_box, at};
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

impl Axle {
    fn round(self, sides: usize) -> Round {
        Round {
            axis: Axis::Z,
            centre: [self.centre[0], self.centre[1], 0.0],
            radii: self.radius,
            sides,
            turn: 0.5,
        }
    }
}

/// The ring of `sides` corners at `z` with radius share `share`, a flat side facing up.
fn ring(axle: Axle, z: f32, share: f32, sides: usize) -> Vec<[f32; 3]> {
    axle.round(sides).ring(z, share)
}

/// Adds the round `solid` in `colour`, Gouraud-shading its smooth faces, when `budget` can pay.
pub(super) fn add_round(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    m.try_add_solid(budget, solid, colour, Look::Gouraud);
}

/// The loft of `stations` (length share, radius share) about `axle`, ends capped.
pub(super) fn spindle(b: Box3, axle: Axle, stations: &[[f32; 2]], sides: usize) -> Option<Solid> {
    let stations: Vec<_> = stations
        .iter()
        .map(|&[z, share]| [at(b, 2, z), share])
        .collect();
    Solid::revolve(
        axle.round(sides),
        &stations,
        Caps::Both,
        SideShading::Smooth,
    )
    .ok()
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

    // 1. The body, widest just behind the middle. Its end cap stands 0.005 of the length ahead
    // of the tail fins' rear edges, so the two never share a plane.
    let stations = [
        [0.005, 0.28],
        [0.18, 0.62],
        [0.40, 0.96],
        [0.56, 1.0],
        [0.78, 0.82],
        [0.93, 0.30],
    ];
    // The painted variants carry a long barrel with a blunt nose instead.
    let barrel = [
        [0.005, 0.28],
        [0.18, 0.62],
        [0.36, 0.92],
        [0.72, 0.94],
        [0.86, 0.82],
        [0.93, 0.50],
    ];
    let stations = if blunt { barrel } else { stations };
    let shoulder = if blunt { (0.62, 0.655) } else { (0.70, 0.735) };
    let band_ink = if banded {
        trim
    } else if red_fins {
        swatch::BLACK.lighter(0.12)
    } else {
        swatch::OCHRE
    };
    let mut bands: Vec<([f32; 2], Colour)> = vec![([shoulder.0, shoulder.1], band_ink)];
    if blunt {
        bands.push(([0.80, 0.84], trim));
    }
    if let Some(body) = spindle(b, axle, &with_bands(&stations, &bands), sides) {
        let colours = band_colours(&body, &|p| share_of(b, 2, p[2]), paint, &bands);
        add_painted_round(m, budget, body, colours);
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

    // 3. The tail ring round the fin tips. The shoulder band is painted into the body above.
    let ring_ink = if red_fins {
        trim.darker(0.35)
    } else {
        swatch::BLACK.lighter(0.12)
    };
    let rings = [
        ring(axle, at(b, 2, 0.01), 0.97, sides),
        ring(axle, at(b, 2, 0.11), 0.97, sides),
    ];
    if let Ok(band) = Solid::loft(&rings, Caps::Neither, SideShading::Smooth) {
        add_round(m, budget, band.two_sided(), ring_ink);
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
    let [cx, cy] = axle.centre;
    let [rx, ry] = axle.radius;
    let vane_ink = if has(p, Feature::Banded) {
        swatch::RED
    } else {
        swatch::BLACK.lighter(0.12)
    };
    // The ring where the nose starts to close is painted into the body in `bomb`.
    // 1. The spike.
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
        if let Some(lug) = b.part([0.46, 0.94, z], [0.54, 1.0, z + 0.05]) {
            add_box(m, budget, lug, swatch::BLACK.lighter(0.12));
        }
    }
}

/// The bomb standing nose up: a plump teardrop casing with a blunt ogive nose, a fuze pin and
/// arming vane, flank suspension lugs, and swept cruciform tail fins braced by a shroud ring.
fn upright_bomb(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let dark = swatch::BLACK.lighter(0.12);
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

    // 1. Plump teardrop/barrel body swelling near mid-height, with two painted bands.
    let bands: Vec<([f32; 2], Colour)> = vec![([0.48, 0.52], trim), ([0.66, 0.70], dark)];
    let stations = with_bands(
        &[
            [0.05, 0.28],
            [0.16, 0.54],
            [0.30, 0.76],
            [0.46, 0.88],
            [0.62, 0.86],
            [0.75, 0.72],
        ],
        &bands,
    );
    if let Some(casing) = loft(&stations, Caps::Both) {
        let colours = band_colours(&casing, &|p| share_of(b, 1, p[1]), paint, &bands);
        add_painted_round(m, budget, casing, colours);
    }

    // 2. Blunter ogive nose, stepped fuze collar, narrow pin reaching y = 1.0, and arming vane.
    if let Some(nose) = loft(
        &[[0.75, 0.72], [0.84, 0.56], [0.91, 0.34], [0.945, 0.16]],
        Caps::Both,
    ) {
        add_round(m, budget, nose, paint.darker(0.15));
    }
    if let Some(collar) = loft(&[[0.94, 0.19], [0.968, 0.19], [0.972, 0.11]], Caps::Both) {
        add_round(m, budget, collar, dark);
    }
    if let Some(pin) = loft(&[[0.972, 0.08], [1.0, 0.05]], Caps::Both) {
        add(m, budget, pin, swatch::BLACK);
    }
    for angle in [0.0f32, 90.0, 180.0, 270.0] {
        let vane = [
            [0.06, y(0.972)],
            [0.22, y(0.976)],
            [0.22, y(0.988)],
            [0.06, y(0.986)],
        ];
        if let Some(blade) = radial_fin(&vane, [cx, cz], radius, angle, 0.03 * w) {
            add(m, budget, blade, swatch::RED);
        }
    }

    // 3. Tall swept cruciform tail fins braced by an outer cylindrical shroud ring.
    for angle in [0.0f32, 90.0, 180.0, 270.0] {
        let points = [
            [0.24, y(0.0)],
            [0.93, y(0.0)],
            [0.93, y(0.19)],
            [0.54, y(0.34)],
        ];
        if let Some(solid) = radial_fin(&points, [cx, cz], radius, angle, 0.06 * w) {
            add(m, budget, solid, trim);
        }
    }
    // The ring has a wall, so its rim shows from above; the fin tips end inside it.
    let shroud = [
        [0.99, 0.015],
        [0.99, 0.12],
        [0.89, 0.12],
        [0.89, 0.015],
        [0.99, 0.015],
    ];
    let rings: Vec<_> = shroud
        .iter()
        .rev()
        .map(|&[share, at]| level_ring([cx, cz], radius, y(at), share, ROUND_SIDES))
        .collect();
    // One loft round the whole section, so the inner wall faces the axis.
    if let Ok(ring) = Solid::loft(&rings, Caps::Neither, SideShading::Faceted) {
        add(m, budget, ring, dark);
    }

    // 4. Two suspension lugs on the +x flank near the widest section.
    for [y0, y1] in [[0.43, 0.46], [0.60, 0.63]] {
        if let Some(lug) = b.part([0.90, y0, 0.44], [0.98, y1, 0.56]) {
            add_box(m, budget, lug, dark);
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
    Round {
        axis: Axis::Y,
        centre: [centre[0], 0.0, centre[1]],
        radii: radius,
        sides,
        turn: 0.5,
    }
    .ring(y, share)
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
    // Length shares run 0.04 past the tail to the nose, remapped into the box.
    let z = |share: f32| at(b, 2, (share + 0.04) / 1.04);

    // 1-2. The fuselage, its dark collar painted into it, and the rounded nose.
    let bands: Vec<([f32; 2], Colour)> = vec![([0.8125, 0.8413], swatch::BLACK.lighter(0.12))];
    let stations = with_bands(&[[0.0385, 0.74], [0.125, 1.0], [0.846, 1.0]], &bands);
    if let Some(body) = spindle(b, axle, &stations, sides) {
        let colours = band_colours(&body, &|p| share_of(b, 2, p[2]), paint, &bands);
        add_painted_round(m, budget, body, colours);
    }
    let dome = [[0.846, 1.0], [0.913, 0.90], [0.971, 0.62], [1.0, 0.22]];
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

    // 5. The intake under the belly.
    if let Some(intake) = b.part([0.46, 0.0, 0.327], [0.54, 0.22, 0.5]) {
        add_box(m, budget, intake, swatch::BLACK.lighter(0.12));
    }

    // 6. The exhaust nozzle at the tail, its glow painted on its end.
    if let Some(nozzle) = spindle(b, axle, &[[0.0, 0.66], [0.048, 0.50]], sides) {
        let mut piece = Model::new();
        let free = &mut Budget(u32::MAX);
        add_round(&mut piece, free, nozzle, swatch::BLACK);
        crate::parts::mark::on_points(
            &ring(axle, at(b, 2, 0.0), 0.34, sides),
            [0.0, 0.0, -1.0],
            0.002,
            swatch::OCHRE,
        )
        .lay(&mut piece, free);
        m.try_add(budget, piece);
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
    if let Some(body) = spindle(b, axle, &with_bands(&body, &missile_bands(p)), 8) {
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
    out
}

/// The flaming rocket's pieces: a glass seeker dome, small foreplanes and clipped tail fins
/// with a roller block at each tip.
fn homing_parts(p: &Params, b: Box3, axle: Axle) -> Vec<(Solid, Colour, bool)> {
    let (paint, trim) = colours(p);
    let z = |share: f32| at(b, 2, share);
    let mut out = Vec::new();
    let body = [[0.0, CASING * 0.8], [0.05, CASING], [0.92, CASING]];
    if let Some(body) = spindle(b, axle, &with_bands(&body, &missile_bands(p)), 8) {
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
    let radius = 0.651 * w;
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
        (&[[0.88, 0.172], [0.95, 0.10], [1.0, 0.0]][..], 12, trim),
    ] {
        if let Some(part) = spindle(b, axle, stations, sides) {
            add_round(m, budget, part, ink);
        }
    }
    // The sustainer, with its dark band painted into it.
    let bands: Vec<([f32; 2], Colour)> = vec![([0.56, 0.60], swatch::BLACK.lighter(0.12))];
    let stations = with_bands(&[[0.50, 0.17], [0.88, 0.17]], &bands);
    if let Some(body) = spindle(b, axle, &stations, 12) {
        let colours = band_colours(&body, &|p| share_of(b, 2, p[2]), pale, &bands);
        add_painted_round(m, budget, body, colours);
    }
    // The open interstage: four struts from the booster to the sustainer.
    for (x, y) in [(0.656, 0.50), (0.344, 0.50), (0.50, 0.656), (0.50, 0.344)] {
        let strut = super::armour::round_bar(
            b.point_at([x, y, 0.39]),
            b.point_at([0.5 + 0.5 * (x - 0.5), 0.5 + 0.5 * (y - 0.5), 0.51]),
            0.046 * w,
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
        0.312,
        trim.lighter(0.35),
    );
    // Four lattice fins round the booster's tail: a frame and a cross bar each.
    for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let at = |r: f32, z: f32| b.point_at([0.5 + sx * r, 0.5 + sy * r, z]);
        for (from, to) in [
            (at(0.13, 0.15), at(0.469, 0.15)),
            (at(0.13, 0.27), at(0.469, 0.27)),
            (at(0.469, 0.15), at(0.469, 0.27)),
            (at(0.30, 0.15), at(0.30, 0.27)),
            (at(0.13, 0.21), at(0.469, 0.21)),
        ] {
            add(
                m,
                budget,
                solid::rod(from, to, 0.031 * w, 4),
                trim.lighter(0.35),
            );
        }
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
    let tilted = has(p, Feature::Pitched);
    let centre = b.point_at(if tilted {
        [0.5, 0.6485, 0.525]
    } else {
        [0.5, 0.5, 0.5]
    });
    let [w, h, l] = b.size();
    let radius = w / 2.0;
    let axle = Axle {
        centre: [centre[0], centre[1]],
        radius: [radius, radius],
    };
    let tilt = if tilted { (0.590 * h).atan2(l) } else { 0.0 };
    // With a flame the casing gives up the tail of the box to it; a pitched missile is built
    // round over 0.99 of the length about its centre, then turned.
    let flame = has(p, Feature::Flame);
    let casing = if flame {
        b.part([0.0, 0.0, 0.14], [1.0, 1.0, 1.0]).unwrap_or(b)
    } else if tilted {
        Box3::from_min_max(
            [b.min()[0], b.min()[1], centre[2] - 0.99 * l / 2.0],
            [b.max()[0], b.max()[1], centre[2] + 0.99 * l / 2.0],
        )
        .unwrap_or(b)
    } else {
        b
    };
    add_missile(p, casing, axle, centre, tilt, budget, m);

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

/// The bands painted into a missile's casing, as `(from, to, colour)` length shares: the plain
/// missile's two dark bands, a flame missile's ochre and dark bands, or a banded missile's three
/// trim bands.
fn missile_bands(p: &Params) -> Vec<([f32; 2], Colour)> {
    let (_, trim) = colours(p);
    let dark = swatch::BLACK.lighter(0.12);
    if !has(p, Feature::Flame) {
        return vec![([0.50, 0.525], dark), ([0.76, 0.785], dark)];
    }
    if has(p, Feature::Banded) {
        return vec![
            ([0.30, 0.34], trim),
            ([0.55, 0.59], trim),
            ([0.80, 0.84], trim),
        ];
    }
    vec![([0.72, 0.76], swatch::OCHRE), ([0.40, 0.44], dark)]
}

/// The radius share of `stations` at length share `share`, between the surrounding stations.
fn share_at(stations: &[[f32; 2]], share: f32) -> f32 {
    for (&[z0, r0], &[z1, r1]) in stations.iter().zip(stations.iter().skip(1)) {
        if share >= z0 && share <= z1 {
            return r0 + (r1 - r0) * (share - z0) / (z1 - z0);
        }
    }
    0.0
}

/// `stations` with a station added at each edge of each band in `bands`, so the faces between a
/// band's edges can be painted the band's colour in the one solid.
fn with_bands(stations: &[[f32; 2]], bands: &[([f32; 2], Colour)]) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = stations.to_vec();
    for (edge, _) in bands
        .iter()
        .flat_map(|&([lo, hi], ink)| [(lo, ink), (hi, ink)])
    {
        out.push([edge, share_at(stations, edge)]);
    }
    out.sort_by(|a, b| a[0].total_cmp(&b[0]));
    out
}

/// The per-face colours of `solid`: `base`, except faces lying wholly inside a band, their
/// shares along the banded axis coming from `share_of_point`, take the band's colour.
fn band_colours(
    solid: &Solid,
    share_of_point: &dyn Fn([f32; 3]) -> f32,
    base: Colour,
    bands: &[([f32; 2], Colour)],
) -> Vec<[u8; 3]> {
    solid
        .faces
        .iter()
        .map(|face| {
            let corners = solid.corners(*face);
            let lo = corners
                .iter()
                .map(|p| share_of_point(*p))
                .fold(f32::INFINITY, f32::min);
            let hi = corners
                .iter()
                .map(|p| share_of_point(*p))
                .fold(f32::NEG_INFINITY, f32::max);
            bands
                .iter()
                .find(|&([s0, s1], _)| hi - lo > 1e-6 && lo >= s0 - 1e-5 && hi <= s1 + 1e-5)
                .map_or(base.0, |&(_, ink)| ink.0)
        })
        .collect()
}

/// The share of `b`'s side along `axis` at the metre `v`.
fn share_of(b: Box3, axis: usize, v: f32) -> f32 {
    let [x0, y0, z0] = b.min();
    let [w, h, l] = b.size();
    match axis {
        0 => (v - x0) / w,
        1 => (v - y0) / h,
        _ => (v - z0) / l,
    }
}

/// Adds `solid`, painted face by face in `colours`, Gouraud-shaded, when `budget` can pay.
fn add_painted_round(m: &mut Model, budget: &mut Budget, solid: Solid, colours: Vec<[u8; 3]>) {
    let mut child = Model::new();
    child.add_painted(solid, colours, Look::Gouraud);
    m.try_add(budget, child);
}

/// Adds the pieces of `missile_parts` in `b` about `axle`, pitched by `tilt` about `centre`,
/// the first piece (the casing) with its bands painted into it before the turn.
fn add_missile(
    p: &Params,
    b: Box3,
    axle: Axle,
    centre: [f32; 3],
    tilt: f32,
    budget: &mut Budget,
    m: &mut Model,
) {
    for (index, (solid, ink, round)) in missile_parts(p, b, axle).into_iter().enumerate() {
        if index == 0 {
            let bands = missile_bands(p);
            let colours = band_colours(&solid, &|p| share_of(b, 2, p[2]), ink, &bands);
            add_painted_round(m, budget, pitched(solid, centre, tilt), colours);
        } else {
            add_piece(m, budget, pitched(solid, centre, tilt), ink, round);
        }
    }
}

/// The missile on its launcher: dark legs, a rail slab in trim, and the missile resting nose-up
/// above it.
pub(super) fn rail_missile(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (_, trim) = colours(p);
    let dark = swatch::BLACK.lighter(0.18);

    // 1. The missile: built round over 0.966 of the length, then turned about its centre.
    let centre = b.point_at([0.5, 0.645, 0.530]);
    let [w, h, l] = b.size();
    let radius = 0.40 * w;
    let axle = Axle {
        centre: [centre[0], centre[1]],
        radius: [radius, radius],
    };
    let long = Box3::from_min_max(
        [b.min()[0], b.min()[1], centre[2] - 0.966 * l / 2.0],
        [b.max()[0], b.max()[1], centre[2] + 0.966 * l / 2.0],
    )
    .unwrap_or(b);
    let tilt = (0.398 * h).atan2(l);
    add_missile(p, long, axle, centre, tilt, budget, m);

    // 2. The launcher bed, the pedestal under it and four splayed legs.
    if let Some(bed) = b.part([0.222, 0.252, 0.239], [0.778, 0.344, 0.723]) {
        add_box(m, budget, bed, trim);
    }
    for (lo, hi) in [
        ([0.200, 0.344, 0.278], [0.286, 0.399, 0.685]),
        ([0.715, 0.344, 0.278], [0.800, 0.399, 0.685]),
    ] {
        if let Some(lip) = b.part(lo, hi) {
            add_box(m, budget, lip, trim.darker(0.2));
        }
    }
    if let Some(column) = b.part([0.414, 0.069, 0.433], [0.586, 0.252, 0.550]) {
        add_box(m, budget, column, dark);
    }
    for foot in [
        [0.008, 0.035, 0.491],
        [0.992, 0.035, 0.491],
        [0.5, 0.035, 0.995],
        [0.5, 0.035, 0.065],
    ] {
        let leg = solid::rod(
            b.point_at([0.5, 0.085, 0.491]),
            b.point_at(foot),
            0.035 * w,
            4,
        );
        add(m, budget, leg, dark);
    }
    // 3. The arm holding the missile.
    let arm = solid::rod(
        b.point_at([0.5, 0.344, 0.550]),
        b.point_at([0.5, 0.601, 0.589]),
        0.05 * w,
        4,
    );
    add(m, budget, arm, dark);
}

/// The missile standing on end: an upright casing with a blunt cap, grid fins, a cable raceway
/// and a flared nozzle.
///
/// `pit` stands it over a black octagonal pit; `tube` leaves it an open launch tube without the
/// cap and grid fins.
pub(super) fn standing_missile(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let [cx, _, cz] = b.point_at([0.5, 0.0, 0.5]);
    let [w, _, d] = b.size();
    let half = if has(p, Feature::Pit) { 0.541 } else { 0.5 };
    let radius = [half * w, half * d];
    let y = |share: f32| at(b, 1, share);
    let loft = |stations: &[[f32; 2]], caps: Caps, sides: usize| {
        let rings: Vec<_> = stations
            .iter()
            .map(|&[at, share]| level_ring([cx, cz], radius, y(at), share, sides))
            .collect();
        Solid::loft(&rings, caps, SideShading::Smooth).ok()
    };
    let pit = has(p, Feature::Pit);
    let tube = has(p, Feature::Tube);
    let finless = has(p, Feature::Finless);
    let staged = has(p, Feature::Staged);
    let casing = if pit {
        0.55
    } else if finless {
        1.0
    } else {
        0.68
    };
    let (foot, shoulder) = if tube {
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
    } else {
        let bands: Vec<([f32; 2], Colour)> = vec![
            ([foot + 0.30, foot + 0.322], swatch::BLACK.lighter(0.12)),
            ([shoulder - 0.09, shoulder - 0.068], swatch::OCHRE),
        ];
        let stations = with_bands(&[[foot, casing], [shoulder, casing]], &bands);
        if let Some(body) = loft(&stations, caps, 12) {
            let colours = band_colours(&body, &|p| share_of(b, 1, p[1]), paint, &bands);
            add_painted_round(m, budget, body, colours);
        }
    }
    // 2. The tube's mouth, the finless or staged tip, or a blunt cap.
    if tube {
        if let Some(mouth) = loft(&[[0.955, casing], [0.96, casing]], Caps::Both, 12) {
            add(m, budget, mouth, swatch::BLACK);
        }
        if let Some(rim) = loft(
            &[[0.965, casing * 1.12], [1.0, casing * 1.12]],
            Caps::Neither,
            12,
        ) {
            add_round(m, budget, rim.two_sided(), paint.darker(0.2));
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
        let nose = [[0.91, casing], [0.97, casing * 0.82], [1.0, casing * 0.38]];
        if let Some(nose) = loft(&nose, Caps::Both, 12) {
            add_round(m, budget, nose, paint.darker(0.25));
        }
    }
    // The bands round a finned casing are painted into it above; a finless missile's one trim
    // band is a slice of its casing already.
    // 4. The nozzle under it, flared.
    if let Some(nozzle) = loft(&[[0.0, casing * 0.95], [foot, casing * 0.6]], Caps::Both, 8) {
        add_round(m, budget, nozzle, paint.darker(0.35));
    }
    // 5. A cable raceway and grid fins.
    if !finless {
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
    // 6. The pit, with the scorch painted on its floor in its own piece.
    if pit && let Some(slab) = loft(&[[0.0, 1.0], [0.004, 1.0]], Caps::Both, 8) {
        let mut piece = Model::new();
        let free = &mut Budget(u32::MAX);
        add(&mut piece, free, slab, swatch::BLACK);
        crate::parts::mark::on_points(
            &level_ring([cx, cz], radius, y(0.004), 0.78, 8),
            [0.0, 1.0, 0.0],
            0.002,
            swatch::ROOF_BROWN.darker(0.45),
        )
        .lay(&mut piece, free);
        m.try_add(budget, piece);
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

/// The satellite: a drum with a solar wing on each side, a `trim` cone on top and a thruster
/// bell below; its dish faces +z.
pub(super) fn satellite(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let [cx, _, cz] = b.point_at([0.5, 0.0, 0.5]);
    let [w, _, d] = b.size();
    let radius = [w / 2.0, d / 2.0];
    let y = |share: f32| at(b, 1, share);
    let loft = |stations: &[[f32; 2]]| {
        let rings: Vec<_> = stations
            .iter()
            .map(|&[at, share]| level_ring([cx, cz], radius, y(at), share, 8))
            .collect();
        Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
    };
    // The drum's circumradius share: half the box width across.
    let drum = 0.54;
    let cos8 = (std::f32::consts::PI / 8.0).cos();
    let apothem = drum * radius[0] * cos8;

    // 1. The drum body.
    if let Some(body) = loft(&[[0.14, drum], [0.70, drum]]) {
        add(m, budget, body, paint);
    }

    // 2. The two solar wings, one each side along x reaching the box sides: thin slabs whose
    // large faces look along z, dark blue with a grey frame edge, each with lighter cell
    // lines painted on both faces, in their own piece.
    let (wy0, wy1) = (0.17, 0.65);
    let (wz0, wz1) = (0.475, 0.525);
    let frame = paint.darker(0.45);
    for &(x0s, x1s) in &[(0.0f32, 0.185f32), (0.815, 1.0)] {
        let (x0, x1) = (at(b, 0, x0s), at(b, 0, x1s));
        let (yy0, yy1) = (y(wy0), y(wy1));
        let profile = Profile::poly(&[[x0, yy0], [x1, yy0], [x1, yy1], [x0, yy1]]);
        let Ok(profile) = profile else { continue };
        let Ok(wing) = Solid::extrude(&profile, Axis::Z, at(b, 2, wz0)..at(b, 2, wz1), Caps::Both)
        else {
            continue;
        };
        let mut piece = Model::new();
        let free = &mut Budget(u32::MAX);
        let colours: Vec<[u8; 3]> = wing
            .faces
            .iter()
            .map(|&face| {
                let corners = wing.corners(face);
                let ink = if corners.len() >= 3 {
                    solid::unit(solid::facet([corners[0], corners[1], corners[2]]))
                } else {
                    [0.0, 0.0, 0.0]
                };
                // The large faces and the upright edges are cell blue; the level top and
                // bottom edges take the frame colour.
                if ink[2].abs() > 0.9 || ink[0].abs() > 0.9 {
                    swatch::DARK_BLUE.0
                } else {
                    frame.0
                }
            })
            .collect();
        piece.add_painted(wing, colours, Look::Flat);
        // Cell lines on both faces: two lines along y, and a line along x at each third,
        // cut where it would cross them.
        let half = 0.015;
        let margin = 0.05;
        let vlines = [x0 + (x1 - x0) / 3.0, x0 + 2.0 * (x1 - x0) / 3.0];
        let hlines = [yy0 + (yy1 - yy0) / 3.0, yy0 + 2.0 * (yy1 - yy0) / 3.0];
        let hsegs = [
            [x0 + margin, vlines[0] - half],
            [vlines[0] + half, vlines[1] - half],
            [vlines[1] + half, x1 - margin],
        ];
        for &(zf, out) in &[
            (at(b, 2, wz1), [0.0, 0.0, 1.0]),
            (at(b, 2, wz0), [0.0, 0.0, -1.0]),
        ] {
            for &lx in &vlines {
                let cell = [
                    [lx - half, yy0 + margin, zf],
                    [lx + half, yy0 + margin, zf],
                    [lx + half, yy1 - margin, zf],
                    [lx - half, yy1 - margin, zf],
                ];
                crate::parts::mark::quad(cell, out, 0.004, swatch::BLUE, free, &mut piece);
            }
            for &ly in &hlines {
                for &[sx0, sx1] in &hsegs {
                    let cell = [
                        [sx0, ly - half, zf],
                        [sx1, ly - half, zf],
                        [sx1, ly + half, zf],
                        [sx0, ly + half, zf],
                    ];
                    crate::parts::mark::quad(cell, out, 0.004, swatch::BLUE, free, &mut piece);
                }
            }
        }
        m.try_add(budget, piece);
    }

    // 3. Two short booms into each wing, from inside the drum into the wing's inner edge.
    for &(x_from, x_to) in &[(0.40f32, 0.12f32), (0.60, 0.88)] {
        for wy in [0.29, 0.53] {
            add(
                m,
                budget,
                solid::rod(
                    b.point_at([x_from, wy, 0.5]),
                    b.point_at([x_to, wy, 0.5]),
                    0.014 * w,
                    6,
                ),
                swatch::BLACK.lighter(0.1),
            );
        }
    }

    // 4. The red cone on top, narrower than the drum, its foot buried in the drum and its
    // point at the box top.
    let cone = drum * 0.62;
    if let Some(top) = loft(&[[0.62, cone], [0.73, cone], [0.88, cone * 0.45], [1.0, 0.0]]) {
        add(m, budget, top, trim);
    }

    // 5. The thruster bell under the drum, its rim on the floor and its neck inside the drum.
    if let Some(bell) = loft(&[[0.0, 0.44], [0.03, 0.40], [0.09, 0.26], [0.20, 0.22]]) {
        add(m, budget, bell, paint.darker(0.35));
    }

    // 6. The dish on the front face, pointing +z: a stalk from the drum's centre out through
    // the face into the dish, the dish itself, and a feed spike whose tip reaches the box
    // front.
    let cy = y(0.42);
    let back = [cx, cy, cz + apothem + 0.24];
    add(
        m,
        budget,
        solid::rod([cx, cy, cz], [cx, cy, back[2] + 0.10], 0.018 * w, 6),
        swatch::BLACK.lighter(0.1),
    );
    let dish_point = |depth: f32, r: f32, angle: f32| {
        let (sin, cos) = angle.sin_cos();
        [back[0] + r * cos, cy + r * sin, back[2] + depth]
    };
    let rings: Vec<_> = [(0.0, 0.03), (0.06, 0.20), (0.16, 0.36), (0.32, 0.48)]
        .iter()
        .map(|&(depth, r)| {
            (0..12)
                .map(|k| {
                    dish_point(
                        depth,
                        r,
                        std::f32::consts::TAU * k as f32 / 12.0 + std::f32::consts::PI / 12.0,
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect();
    if let Ok(dish) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        add(m, budget, dish, swatch::WHITE);
    }
    add(
        m,
        budget,
        solid::rod([cx, cy, back[2] - 0.05], [cx, cy, b.max()[2]], 0.010 * w, 4),
        swatch::BLACK.lighter(0.1),
    );

    // 7. The whip antenna at the back, on a short mount from inside the drum, reaching the
    // box back.
    let ay = y(0.58);
    add(
        m,
        budget,
        solid::rod([cx, ay, cz], [cx, ay, cz - apothem - 0.19], 0.020 * w, 6),
        swatch::BLACK.lighter(0.1),
    );
    add(
        m,
        budget,
        solid::rod(
            [cx, ay, cz - apothem - 0.14],
            [cx, ay, b.min()[2]],
            0.008 * w,
            4,
        ),
        swatch::BLACK.lighter(0.1),
    );
}

/// The bullet: a four-triangle dart, flat at the back and pointed at the nose, glowing by day
/// and night.
///
/// Films fly many at once, so it is the smallest closed solid.
pub(super) fn bullet(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let tail = [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]].map(|[x, y]| b.point_at([x, y, 0.0]));
    let nose = [b.point_at([0.5, 0.5, 1.0]); 3];
    // Half strength: at full, the added green turns the orange amber.
    let glow = EmissiveMaterial {
        strength: 0.5,
        activation: Activation::Always,
        ..EmissiveMaterial::night(paint.0)
    };
    if let Ok(round) = Solid::loft(
        &[tail.to_vec(), nose.to_vec()],
        Caps::Both,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, round, paint, Look::Emissive(glow));
    }
}

/// The landmine: a flat eight-sided case with a raised pressure plate, four triangular tabs in
/// trim and a fuze cap.
pub(super) fn mine(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let [cx, _, cz] = b.point_at([0.5, 0.0, 0.5]);
    let [w, _, d] = b.size();
    let radius = [0.541 * w, 0.541 * d];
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
