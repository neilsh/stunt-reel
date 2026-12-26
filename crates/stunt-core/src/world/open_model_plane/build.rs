//! Builds a plane's open-model parts from a [`PlaneSpec`], fitted to a prop's measured box.
//!
//! Every length in a spec is a share of the box: `x` across, `y` up, and `z` from the tail
//! (`0`) to the nose (`1`). [`push_spec`] places them and returns one [`JointTurn`] per moving
//! part: each propeller and each gear leg.

use super::resolve::{
    Placed, PlacedCanopy, PlacedDome, PlacedEngine, PlacedRider, PlacedTail, PlacedWing, place,
};
use super::{
    BODY, CanopyKind, DARK, EngineKind, Fuselage, GEAR_MIRROR_OPERAND, GEAR_OPERAND, GLASS, Gear,
    Hull, Nose, PROP_LEGS, PROP_WHEELS, PROPELLER_OPERAND, Paint, Pilot, PlaneSpec, Pose, Profile,
    PropOpenModel, Ramp, Ring, TailKind, WHEEL_RADIUS, push_box, push_lit, push_loft, push_slab,
    push_wheel, unit_to_box,
};
use crate::contracts::shape::SodModelIr;
use crate::contracts::{EmissiveMaterial, JointTurn, Sheen, arena_index};

/// Fuselage section half-sizes at the six stations along `z`, as shares of its widest section.
const FIGHTER_PROFILE: [f32; 6] = [0.15, 0.45, 1.0, 1.0, 0.8, 0.5];

/// Fuselage section half-sizes for a tube that stays wide almost to the tail.
const TUBE_PROFILE: [f32; 6] = [0.2, 0.8, 1.0, 1.0, 0.9, 0.5];

/// Fuselage section half-sizes for a long, thin body that tapers to a point.
const SLIM_PROFILE: [f32; 6] = [0.5, 0.9, 1.0, 0.8, 0.4, 0.0];

/// Stations along the fuselage that [`FIGHTER_PROFILE`] and its siblings describe, tail to nose.
const FUSELAGE_STATIONS: [f32; 6] = [0.0, 0.2, 0.5, 0.8, 0.95, 1.0];

/// Stations along a four-ring nacelle or canopy, back to front.
const FOUR_STATIONS: [f32; 4] = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];

/// The paint a ramp's faces span, from edge-on to facing the light (`[I3]`).
#[must_use]
pub(super) fn ramp(r: Ramp) -> Paint {
    match r {
        Ramp::White => Paint {
            base: 32,
            dim: 20,
            bright: 31,
        },
        Ramp::Grey => Paint {
            base: 32,
            dim: 6,
            bright: 18,
        },
        Ramp::Black => Paint {
            base: 0,
            dim: 2,
            bright: 7,
        },
        Ramp::Red => Paint {
            base: 16,
            dim: 4,
            bright: 13,
        },
        Ramp::Yellow => Paint {
            base: 64,
            dim: 14,
            bright: 31,
        },
        Ramp::Olive => Paint {
            base: 96,
            dim: 8,
            bright: 25,
        },
        Ramp::Green => Paint {
            base: 192,
            dim: 1,
            bright: 7,
        },
        Ramp::Blue => Paint {
            base: 136,
            dim: 0,
            bright: 7,
        },
        Ramp::Glass => Paint {
            base: 32,
            dim: 0,
            bright: 6,
        },
    }
}

/// What appending a plane ([`push_spec`]) or a mesh added: one [`JointTurn`] per moving part
/// (such as each propeller and gear leg), and where its decals, which follow the rest, start.
pub(crate) struct Built {
    pub(crate) turns: Vec<JointTurn>,
    /// The first vertex and the first index of the markings: the ends of `ir`'s lists when it
    /// has none.
    pub(crate) decals: (u32, u32),
}

/// Appends `spec`'s parts, fitted to `p`'s box, to `ir`, then its markings as decals
/// (`[I5]`) over them.
///
/// Parts that reach past the box (a nose spinner, a tall fin) are pulled back in by building
/// once, measuring the overshoot, and building again into a box shrunk by it, so normals and
/// wheel discs stay consistent.
pub(crate) fn push_spec(ir: &mut SodModelIr, p: &PropOpenModel, spec: &PlaneSpec) -> Built {
    let spec = &place(spec);
    let mut trial = SodModelIr::new(String::new());
    // The pilot's proportions come from the full box, so the shrink pass scales it as it does
    // every other part.
    let body = body_scale(p, spec);
    build_parts(&mut trial, p, spec, body);
    let mut lo = p.min;
    let mut hi = p.max;
    for v in &trial.vertices {
        for ((l, h), q) in lo.iter_mut().zip(hi.iter_mut()).zip(v.position) {
            *l = l.min(q);
            *h = h.max(q);
        }
    }
    let mut inner = p.clone();
    for ((((min, max), l), h), (out_min, out_max)) in p
        .min
        .into_iter()
        .zip(p.max)
        .zip(lo)
        .zip(hi)
        .zip(inner.min.iter_mut().zip(inner.max.iter_mut()))
    {
        let span = h - l;
        if span > f32::EPSILON {
            let scale = (max - min) / span;
            *out_min = min + (min - l) * scale;
            *out_max = min + (max - l) * scale;
        }
    }
    let turns = build_parts(ir, &inner, spec, body);
    let decals = (
        arena_index(ir.vertices.len()),
        arena_index(ir.indices.len()),
    );
    super::markings::push_markings(ir, &inner, spec);
    Built { turns, decals }
}

/// Unit-box lengths of one body length (a pilot's head to foot) along each axis of `p`.
fn body_scale(p: &PropOpenModel, spec: &Placed) -> [f32; 3] {
    let size = spec.pilot.map_or(0.0, |pilot| pilot.size);
    let depth = p.max[2] - p.min[2];
    zip3(p.min, p.max, |lo, hi| {
        let span = hi - lo;
        if span > f32::EPSILON {
            size * depth / span
        } else {
            0.0
        }
    })
}

/// Appends each of `spec`'s parts, its pilot `body` (from [`body_scale`]) unit-box lengths to a
/// body length; parts may reach a little past the box. Returns the turns of every moving part.
fn build_parts(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    spec: &Placed,
    body: [f32; 3],
) -> Vec<JointTurn> {
    let mut turns = Vec::new();
    if let Some(fuselage) = spec.fuselage {
        push_fuselage(ir, p, &fuselage);
        if let Some(canopy) = spec.canopy {
            push_canopy(ir, p, &fuselage, &canopy);
        }
        if let Some(dome) = spec.dome {
            push_dome(ir, p, &fuselage, &dome);
        }
    }
    for wing in &spec.wings {
        push_wing(ir, p, wing);
    }
    for hull in &spec.hulls {
        push_hull(ir, p, hull);
    }
    if let Some(fuselage) = spec.fuselage {
        push_high_wing_cabin(ir, p, &fuselage, spec);
    }
    if spec.struts {
        push_struts(ir, p, &spec.wings);
    }
    if let Some(tail) = spec.tail
        && let Some(fuselage) = spec.fuselage
    {
        push_tail(ir, p, &fuselage, &tail, &spec.wings);
    }
    for engine in &spec.engines {
        if let Some(turn) = push_engine(ir, p, engine, spec) {
            turns.push(turn);
        }
    }
    turns.extend(push_gear(ir, p, spec));
    if let Some(pilot) = &spec.pilot {
        push_pilot(ir, p, pilot, &spec.wings, body);
    }
    if let Some(rider) = &spec.rider {
        push_rider(ir, p, rider);
    }
    turns
}

/// A pilot's parts as boxes in body lengths about its hips: `[across, toward the head, toward
/// the face]` corners and whether it is the helmet.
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
                // Thigh forward from the hip, shin down from the knee, upper arm down from the
                // shoulder, forearm forward to the stick.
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

/// Appends `pilot` in `p`'s box, `body` unit-box lengths to a body length along each axis. A
/// prone pilot also hangs by a strap from the first wing above it and holds a control bar braced
/// up to that wing's root.
fn push_pilot(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    pilot: &Pilot,
    wings: &[PlacedWing],
    body: [f32; 3],
) {
    let [bx, by, bz] = body;
    let [hx, hy, hz] = pilot.at;
    // Body `[across, head, face]` to model metres: seated faces the nose; prone lies head to the
    // nose, face down.
    let to_model = |[a, u, f]: [f32; 3]| {
        let unit = match pilot.pose {
            Pose::Seated => [hx + a * bx, hy + u * by, hz + f * bz],
            Pose::Prone => [hx + a * bx, hy - f * by, hz + u * bz],
        };
        unit_to_box(p, unit)
    };
    let identity = |m: [f32; 3]| m;
    for (lo, hi, helmet) in pilot_boxes(pilot.pose) {
        let (a, b) = (to_model(lo), to_model(hi));
        let corners = (zip3(a, b, f32::min), zip3(a, b, f32::max));
        let paint = ramp(if helmet { pilot.helmet } else { pilot.suit });
        push_box(ir, &identity, corners, paint);
    }
    if pilot.pose != Pose::Prone || by <= f32::EPSILON {
        return;
    }
    let Some(wing) = wings.iter().find(|w| w.y > pilot.at[1]) else {
        return;
    };
    // The wing's root, in body lengths toward the face (down when prone).
    let wing_f = (hy - wing.y) / by;
    let rod = 0.012;
    // The strap from the back up to the wing.
    push_rod(
        ir,
        &to_model,
        [0.0, 0.18, -0.07],
        [0.0, 0.18, wing_f],
        rod,
        DARK,
    );
    // The bar below and ahead of the head, its two uprights up to the keel over the chest, and
    // the arms from the shoulders to the bar.
    let ends = [-0.32f32, 0.32].map(|a| [a, 0.46, 0.3]);
    let [left, right] = ends;
    push_rod(ir, &to_model, left, right, rod, DARK);
    for end in ends {
        push_rod(ir, &to_model, end, [0.0, 0.3, wing_f], rod, DARK);
    }
    for side in [-1.0f32, 1.0] {
        let shoulder = [0.14 * side, 0.33, 0.0];
        let hand = [0.2 * side, 0.46, 0.28];
        push_rod(ir, &to_model, shoulder, hand, 0.03, ramp(pilot.suit));
    }
}

/// `f` of `a` and `b`, component by component.
fn zip3(a: [f32; 3], b: [f32; 3], f: impl Fn(f32, f32) -> f32) -> [f32; 3] {
    let [a0, a1, a2] = a;
    let [b0, b1, b2] = b;
    [f(a0, b0), f(a1, b1), f(a2, b2)]
}

/// Appends a thin square rod of half-thickness `half` from `a` to `b`, laid out in a frame that
/// `place` maps affinely into the model.
fn push_rod(
    ir: &mut SodModelIr,
    place: &impl Fn([f32; 3]) -> [f32; 3],
    a: [f32; 3],
    b: [f32; 3],
    half: f32,
    paint: Paint,
) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let cross = |u: [f32; 3], v: [f32; 3]| {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    };
    let unit = |v: [f32; 3]| {
        let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if n > f32::EPSILON {
            v.map(|c| c / n)
        } else {
            [0.0; 3]
        }
    };
    // A rod along `x` has no side across `x`; it takes one across `y`.
    let mut side = unit(cross(d, [1.0, 0.0, 0.0]));
    if side.iter().all(|c| c.abs() <= f32::EPSILON) {
        side = unit(cross(d, [0.0, 1.0, 0.0]));
    }
    let lift = unit(cross(d, side));
    let at = |c: [f32; 3], s: f32, l: f32| {
        let offset = zip3(side, lift, |a, b| (a * s + b * l) * half);
        zip3(c, offset, |a, b| a + b)
    };
    let corners = [
        at(a, -1.0, -1.0),
        at(b, -1.0, -1.0),
        at(b, 1.0, -1.0),
        at(a, 1.0, -1.0),
    ];
    let base = place(a);
    let offset = zip3(
        place(zip3(a, lift, |c, l| c + l * 2.0 * half)),
        base,
        |t, b| t - b,
    );
    push_slab(ir, corners.map(place), offset, paint);
}

/// Appends a rider built into its box over the host, and its struts between the two centrelines.
/// The rider's moving parts do not turn.
fn push_rider(ir: &mut SodModelIr, p: &PropOpenModel, rider: &PlacedRider) {
    let mut inner = p.clone();
    inner.min = unit_to_box(p, rider.lo);
    inner.max = unit_to_box(p, rider.hi);
    build_parts(ir, &inner, &rider.plane, body_scale(&inner, &rider.plane));
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let count = rider.struts;
    // Centreline to centreline, so a strut meets both bodies where they taper.
    let top = rider.plane.fuselage.map_or(rider.lo[1] + 0.01, |f| {
        rider.lo[1] + f.y * (rider.hi[1] - rider.lo[1])
    });
    for i in 0..count {
        let t = if count > 1 {
            0.3 + 0.4 * f32::from(i) / f32::from(count.saturating_sub(1))
        } else {
            0.5
        };
        let z = rider.lo[2] + t * (rider.hi[2] - rider.lo[2]);
        push_box(
            ir,
            &place,
            ([0.495, rider.host_mid, z - 0.008], [0.505, top, z + 0.008]),
            BODY,
        );
    }
}

/// The fuselage loft's rings, tail to nose, with its nose overridden by [`Nose`].
#[must_use]
pub fn fuselage_rings(f: &Fuselage) -> Vec<Ring> {
    let profile = match f.profile {
        Profile::Fighter => FIGHTER_PROFILE,
        Profile::Tube => TUBE_PROFILE,
        Profile::Slim => SLIM_PROFILE,
    };
    let mut rings: Vec<Ring> = FUSELAGE_STATIONS
        .into_iter()
        .zip(profile)
        .map(|(t, factor)| {
            [
                f.z[0] + (f.z[1] - f.z[0]) * t,
                f.y,
                f.half_width * factor,
                f.half_height * factor,
            ]
        })
        .collect();
    let nose = match f.nose {
        Nose::Point => 0.0,
        Nose::Round => 0.3,
        Nose::Cowl => profile[5],
    };
    if let Some(last) = rings.last_mut() {
        last[2] = f.half_width * nose;
        last[3] = f.half_height * nose;
    }
    rings
}

/// Appends the fuselage loft.
fn push_fuselage(ir: &mut SodModelIr, p: &PropOpenModel, f: &Fuselage) {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    push_loft(ir, &place, &fuselage_rings(f), ramp(f.paint), DARK);
}

/// Appends a bubble canopy over the fuselage; cabin windows are painted with the markings.
fn push_canopy(ir: &mut SodModelIr, p: &PropOpenModel, f: &Fuselage, c: &PlacedCanopy) {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    match c.kind {
        CanopyKind::Bubble => {
            let centre = f.y + f.half_height * 0.85;
            let rings: Vec<Ring> = FOUR_STATIONS
                .into_iter()
                .zip([
                    [0.0, 0.0],
                    [f.half_width * 0.5, f.half_height * 0.5],
                    [f.half_width * 0.45, f.half_height * 0.45],
                    [0.0, 0.0],
                ])
                .map(|(t, [rx, ry])| [c.z[0] + (c.z[1] - c.z[0]) * t, centre, rx, ry])
                .collect();
            let first = ir.vertices.len();
            push_loft(ir, &place, &rings, GLASS, GLASS);
            // A full table leaves the canopy matt.
            let slot = ir.materials.intern(EmissiveMaterial {
                sheen: Sheen::Glass,
                ..EmissiveMaterial::default()
            });
            for v in ir.vertices.iter_mut().skip(first) {
                v.set_surface(slot.unwrap_or(0));
            }
        }
        // Cabin windows are painted on the fuselage sides with its markings.
        CanopyKind::None | CanopyKind::Windows => {}
    }
}

/// Appends the radar dome: a lens-shaped disc, and a pylon from the fuselage's top up to it.
fn push_dome(ir: &mut SodModelIr, p: &PropOpenModel, f: &Fuselage, d: &PlacedDome) {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    // `radius` is a share of the box's depth; the ring's half-width is a share of its width.
    let aspect = (p.max[2] - p.min[2]) / (p.max[0] - p.min[0]).max(f32::EPSILON);
    let rings: Vec<Ring> = FOUR_STATIONS
        .into_iter()
        .zip([0.0, 0.95, 0.95, 0.0])
        .map(|(t, factor)| {
            [
                d.z - d.radius + 2.0 * d.radius * t,
                d.y,
                d.radius * aspect * factor,
                d.thickness * factor,
            ]
        })
        .collect();
    push_loft(ir, &place, &rings, ramp(d.paint), DARK);
    let lo = [
        0.5 - 0.15 * f.half_width,
        f.y + 0.8 * f.half_height,
        d.z - 0.3 * d.radius,
    ];
    let hi = [
        0.5 + 0.15 * f.half_width,
        d.y - d.thickness * 0.5,
        d.z + 0.3 * d.radius,
    ];
    if hi[1] > lo[1] {
        push_box(ir, &place, (lo, hi), ramp(d.paint));
    }
}

/// A wing panel's lower face in the unit box: root leading, tip leading, tip trailing and root
/// trailing corners.
pub type Panel = [[f32; 3]; 4];

/// `wing`'s panels, each with the side it is on (`-1` or `1`) and whether it is the outer panel:
/// one per half, or two split at a gull bend.
#[must_use]
pub fn wing_panels(wing: &PlacedWing) -> Vec<(f32, bool, Panel)> {
    let mut panels = Vec::new();
    for side in [-1.0f32, 1.0] {
        let tip_x = 0.5 + side * wing.span * 0.5;
        let root_leading = [0.5, wing.y, wing.z];
        let root_trailing = [0.5, wing.y, wing.z - wing.chord[0]];
        let tip_leading = [tip_x, wing.y + wing.dihedral, wing.z - wing.sweep];
        let tip_trailing = [
            tip_x,
            wing.y + wing.dihedral,
            wing.z - wing.sweep - wing.chord[1],
        ];
        if let Some([fraction, drop]) = wing.gull {
            let bend_x = 0.5 + side * fraction * wing.span * 0.5;
            let bend_y = wing.y - drop;
            let bend_leading_z = wing.z - fraction * wing.sweep;
            let bend_chord = wing.chord[0] + (wing.chord[1] - wing.chord[0]) * fraction;
            let bend_leading = [bend_x, bend_y, bend_leading_z];
            let bend_trailing = [bend_x, bend_y, bend_leading_z - bend_chord];
            panels.push((
                side,
                false,
                [root_leading, bend_leading, bend_trailing, root_trailing],
            ));
            panels.push((
                side,
                true,
                [bend_leading, tip_leading, tip_trailing, bend_trailing],
            ));
        } else {
            panels.push((
                side,
                true,
                [root_leading, tip_leading, tip_trailing, root_trailing],
            ));
        }
    }
    panels
}

/// How far a wing slab rises above its lower face, in metres: a share of `p`'s height.
pub(super) fn wing_rise(p: &PropOpenModel) -> f32 {
    0.02 * (p.max[1] - p.min[1])
}

/// A panel's span share `u` at `x`, and its leading and trailing `z` there; `None` off the panel.
fn panel_chord_at(panel: &Panel, x: f32) -> Option<(f32, f32, f32)> {
    let [inner, outer, _, _] = *panel;
    let span = outer[0] - inner[0];
    if span.abs() <= f32::EPSILON {
        return None;
    }
    let u = (x - inner[0]) / span;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let trailing_inner = panel[3][2];
    let trailing_outer = panel[2][2];
    Some((
        u,
        inner[2] + (outer[2] - inner[2]) * u,
        trailing_inner + (trailing_outer - trailing_inner) * u,
    ))
}

/// A panel's lower-face `y` at span share `u` and `z`, `z` clamped into its chord.
fn panel_y_at(panel: &Panel, u: f32, leading: f32, trailing: f32, z: f32) -> f32 {
    let clamped = z.clamp(trailing.min(leading), trailing.max(leading));
    let chord = leading - trailing;
    let v = if chord.abs() <= f32::EPSILON {
        0.0
    } else {
        (leading - clamped) / chord
    };
    let leading_y = panel[0][1] + (panel[1][1] - panel[0][1]) * u;
    let trailing_y = panel[3][1] + (panel[2][1] - panel[3][1]) * u;
    leading_y + (trailing_y - leading_y) * v
}

/// A panel's lower-face `y` and the `z` clamped into its chord at `(x, z)`, when `x` is on the
/// panel and `z` is at most `max_outside` past its chord.
fn panel_lower_at(panel: &Panel, x: f32, z: f32, max_outside: f32) -> Option<(f32, f32)> {
    let (u, leading, trailing) = panel_chord_at(panel, x)?;
    let (lo, hi) = (trailing.min(leading), trailing.max(leading));
    if (z < lo && lo - z > max_outside) || (z > hi && z - hi > max_outside) {
        return None;
    }
    let clamped = z.clamp(lo, hi);
    Some((panel_y_at(panel, u, leading, trailing, clamped), clamped))
}

/// `wings` lowest first.
fn wings_lowest_first(wings: &[PlacedWing]) -> Vec<&PlacedWing> {
    let mut sorted: Vec<&PlacedWing> = wings.iter().collect();
    sorted.sort_by(|a, b| a.y.total_cmp(&b.y));
    sorted
}

/// A fuselage's tapered half-width and half-height at unit `z` (from [`fuselage_rings`]).
fn fuselage_half_at(f: &Fuselage, z: f32) -> (f32, f32) {
    let rings = fuselage_rings(f);
    let Some(first) = rings.first() else {
        return (f.half_width, f.half_height);
    };
    if z <= first[0] {
        return (first[2], first[3]);
    }
    for pair in rings.windows(2) {
        let [back, front] = pair else { continue };
        if z <= front[0] {
            let span = front[0] - back[0];
            let t = if span.abs() <= f32::EPSILON {
                0.0
            } else {
                (z - back[0]) / span
            };
            return (
                back[2] + (front[2] - back[2]) * t,
                back[3] + (front[3] - back[3]) * t,
            );
        }
    }
    rings
        .last()
        .map_or((f.half_width, f.half_height), |last| (last[2], last[3]))
}

/// Appends the cabin joining a lone high wing to a fuselage whose top it clears.
fn push_high_wing_cabin(ir: &mut SodModelIr, p: &PropOpenModel, f: &Fuselage, spec: &Placed) {
    if spec.wings.len() != 1 || spec.struts {
        return;
    }
    let Some(wing) = spec.wings.first() else {
        return;
    };
    if wing.y <= f.y + f.half_height {
        return;
    }
    let lo_z = (wing.z - wing.chord[0]).max(f.z[0]);
    let hi_z = wing.z.min(f.z[1]);
    if hi_z <= lo_z {
        return;
    }
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let half = 0.8 * f.half_width;
    push_box(
        ir,
        &place,
        ([0.5 - half, f.y, lo_z], [0.5 + half, wing.y + 0.005, hi_z]),
        ramp(f.paint),
    );
}

/// Appends a hull triangle, anticlockwise from outside, unless it has no area.
fn push_hull_triangle(ir: &mut SodModelIr, [a, b, c]: [[f32; 3]; 3], paint: Paint) {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let cross = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    if cross.iter().map(|n| n * n).sum::<f32>() <= 1e-12 {
        return;
    }
    push_lit(ir, [a, b, c, c], paint);
}

/// Appends `hull`: both halves off the shared centreline section, capped at the outer
/// station when it has area.
fn push_hull(ir: &mut SodModelIr, p: &PropOpenModel, hull: &Hull) {
    if hull.stations.len() < 2 {
        return;
    }
    let paint = ramp(hull.paint);
    let sides: Vec<(f32, Vec<[[f32; 3]; 4]>)> = [-1.0f32, 1.0]
        .iter()
        .map(|&side| {
            let stations = hull
                .stations
                .iter()
                .map(|&[u, le, te, crest, top, bottom]| {
                    let x = 0.5 + side * u;
                    [
                        unit_to_box(p, [x, hull.edge, le]),
                        unit_to_box(p, [x, top, crest]),
                        unit_to_box(p, [x, hull.edge, te]),
                        unit_to_box(p, [x, bottom, crest]),
                    ]
                })
                .collect();
            (side, stations)
        })
        .collect();
    for (side, stations) in &sides {
        for pair in stations.windows(2) {
            let [back, front] = pair else { continue };
            let edges = back
                .iter()
                .zip(back.iter().cycle().skip(1))
                .zip(front.iter().zip(front.iter().cycle().skip(1)));
            for ((&a, &b), (&d, &c)) in edges {
                let tris = if *side > 0.0 {
                    [[a, d, c], [a, c, b]]
                } else {
                    [[a, b, c], [a, c, d]]
                };
                for tri in tris {
                    push_hull_triangle(ir, tri, paint);
                }
            }
        }
    }
    let Some(&[_, le, te, crest, top, bottom]) = hull.stations.last() else {
        return;
    };
    let section = [
        (le, hull.edge),
        (crest, top),
        (te, hull.edge),
        (crest, bottom),
    ];
    let area: f32 = section
        .iter()
        .zip(section.iter().cycle().skip(1))
        .take(4)
        .map(|((z0, y0), (z1, y1))| z0 * y1 - z1 * y0)
        .sum();
    if area.abs() <= 2.0 * f32::EPSILON {
        return;
    }
    for (side, stations) in &sides {
        let Some([l, t, e, b]) = stations.last() else {
            continue;
        };
        let tris = if *side > 0.0 {
            [[*l, *e, *t], [*l, *b, *e]]
        } else {
            [[*l, *t, *e], [*l, *e, *b]]
        };
        for tri in tris {
            push_hull_triangle(ir, tri, paint);
        }
    }
}

/// Appends `wing`'s two halves, split at a gull bend if it has one.
fn push_wing(ir: &mut SodModelIr, p: &PropOpenModel, wing: &PlacedWing) {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let rise = wing_rise(p);
    let paint = ramp(wing.paint);
    for (_, _, corners) in wing_panels(wing) {
        push_slab(ir, corners.map(place), [0.0, rise, 0.0], paint);
    }
}

/// Appends a pair of struts between each adjacent pair of stacked wings.
fn push_struts(ir: &mut SodModelIr, p: &PropOpenModel, wings: &[PlacedWing]) {
    for pair in wings.windows(2) {
        let [first, second] = pair else {
            continue;
        };
        let (lower, upper) = if first.y <= second.y {
            (first, second)
        } else {
            (second, first)
        };
        let x_reach = 0.35 * lower.span.min(upper.span);
        let z = upper.z - 0.5 * upper.chord[0];
        let place = |u: [f32; 3]| unit_to_box(p, u);
        for side in [-1.0f32, 1.0] {
            let x = 0.5 + side * x_reach;
            push_box(
                ir,
                &place,
                (
                    [x - 0.005, lower.y, z - 0.005],
                    [x + 0.005, upper.y, z + 0.005],
                ),
                DARK,
            );
        }
    }
}

/// Whether `tail` draws a tailplane.
fn has_tailplane(tail: &PlacedTail) -> bool {
    tail.tailplane_span > 0.0 && tail.tailplane_chord > f32::EPSILON
}

/// The upper-face `y` of the highest wing under `(x, zs)` below `below`, in unit shares.
fn wing_upper_under(wings: &[PlacedWing], x: f32, zs: [f32; 2], below: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for wing in wings {
        for (_, _, panel) in wing_panels(wing) {
            let Some((u, leading, trailing)) = panel_chord_at(&panel, x) else {
                continue;
            };
            let (lo, hi) = (trailing.min(leading), trailing.max(leading));
            let overlap = [zs[0].max(lo), zs[1].min(hi)];
            if overlap[1] < overlap[0] {
                continue;
            }
            // A wing slab rises 0.02 of the box height above its lower face.
            let upper = panel_y_at(
                &panel,
                u,
                leading,
                trailing,
                overlap[0].midpoint(overlap[1]),
            ) + 0.02;
            if upper < below && best.is_none_or(|b| upper > b) {
                best = Some(upper);
            }
        }
    }
    best
}

/// The fins' inner faces in the unit box (root trailing, root leading, tip leading, tip trailing
/// corners) and the slab thickness along `x` in metres.
pub(super) fn fin_quads(
    p: &PropOpenModel,
    f: &Fuselage,
    tail: &PlacedTail,
    wings: &[PlacedWing],
) -> (Vec<Panel>, f32) {
    let x_offset = 0.02 * (p.max[0] - p.min[0]);
    let z0 = tail.z;
    let half_span = tail.fin_spread * 0.5;
    let xs: &[f32] = match tail.kind {
        TailKind::None => &[],
        TailKind::Twin => &[0.5 - half_span, 0.5 + half_span],
        _ => &[0.5],
    };
    let no_tailplane = !has_tailplane(tail);
    let fins = xs
        .iter()
        .map(|&x| {
            let top = match tail.kind {
                TailKind::Twin if x < 0.5 => x - tail.fin_lean,
                TailKind::Twin => x + tail.fin_lean,
                _ => x,
            };
            // An outboard twin fin with no tailplane drops to the wing under it.
            let root_y = if no_tailplane && (x - 0.5).abs() > f.half_width {
                wing_upper_under(wings, x, [z0, z0 + tail.fin_chord], f.y).unwrap_or(f.y)
            } else {
                f.y
            };
            [
                [x, root_y, z0],
                [x, root_y, z0 + tail.fin_chord],
                [top, f.y + tail.fin_height, z0 + 0.35 * tail.fin_chord],
                [top, f.y + tail.fin_height, z0 + 0.05 * tail.fin_chord],
            ]
        })
        .collect();
    (fins, x_offset)
}

/// Appends the fin or fins and the tailplane, if the tail is not [`TailKind::None`].
fn push_tail(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    f: &Fuselage,
    tail: &PlacedTail,
    wings: &[PlacedWing],
) {
    if tail.kind == TailKind::None {
        return;
    }
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let (fins, x_offset) = fin_quads(p, f, tail, wings);
    for corners in fins {
        push_slab(
            ir,
            corners.map(place),
            [x_offset, 0.0, 0.0],
            ramp(tail.paint),
        );
    }
    if has_tailplane(tail) {
        let y = match tail.kind {
            TailKind::T => f.y + tail.fin_height,
            _ => f.y,
        };
        let wing = PlacedWing {
            y,
            z: tail.z + tail.tailplane_chord,
            span: tail.tailplane_span,
            chord: [tail.tailplane_chord, 0.6 * tail.tailplane_chord],
            sweep: 0.3 * tail.tailplane_chord,
            dihedral: 0.0,
            gull: None,
            paint: f.paint,
            pattern: None,
        };
        push_wing(ir, p, &wing);
    }
}

/// Appends a nacelle with four section `radii` from `at.z - length` to `at.z`.
fn push_nacelle(ir: &mut SodModelIr, p: &PropOpenModel, e: &PlacedEngine, radii: [f32; 4]) {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let back = e.at[2] - e.length;
    let front = e.at[2];
    // `radius` is a share of the box's height; the ring's half-width is a share of its width.
    let aspect = (p.max[1] - p.min[1]) / (p.max[0] - p.min[0]).max(f32::EPSILON);
    let rings: Vec<Ring> = FOUR_STATIONS
        .into_iter()
        .zip(radii)
        .map(|(t, radius)| {
            let r = e.nacelle * radius;
            [back + (front - back) * t, e.at[1], r * aspect, r]
        })
        .collect();
    let paint = e.paint.map_or_else(|| ramp(Ramp::Grey), ramp);
    push_loft_at(ir, &place, &rings, e.at[0], paint, DARK);
}

/// Appends a jet intake spike: a cone from just inside the nacelle front to a point
/// [`PlacedEngine::spike`] ahead of it.
fn push_spike(ir: &mut SodModelIr, p: &PropOpenModel, e: &PlacedEngine) {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let aspect = (p.max[1] - p.min[1]) / (p.max[0] - p.min[0]).max(f32::EPSILON);
    let r = e.nacelle * 0.9;
    let rings: [Ring; 2] = [
        [e.at[2] - 0.1 * e.spike, e.at[1], r * aspect, r],
        [e.at[2] + e.spike, e.at[1], 0.0, 0.0],
    ];
    push_loft_at(ir, &place, &rings, e.at[0], DARK, DARK);
}

/// Appends a propeller at `prop_z` and its [`JointTurn`]; `direction` points its spinner.
fn push_propeller(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    e: &PlacedEngine,
    prop_z: f32,
    direction: f32,
) -> JointTurn {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let start = arena_index(ir.vertices.len());
    let aspect = (p.max[1] - p.min[1]) / (p.max[0] - p.min[0]).max(f32::EPSILON);
    let spinner = [
        [prop_z, e.at[1], e.radius * 0.3 * aspect, e.radius * 0.3],
        [prop_z + direction * 0.04, e.at[1], 0.0, 0.0],
    ];
    push_loft_at(ir, &place, &spinner, e.at[0], DARK, DARK);
    let half_thickness = 0.0025;
    let half_width = 0.005;
    let half_x = e.radius * aspect;
    push_box(
        ir,
        &place,
        (
            [
                e.at[0] - half_width,
                e.at[1] - e.radius,
                prop_z - half_thickness,
            ],
            [
                e.at[0] + half_width,
                e.at[1] + e.radius,
                prop_z + half_thickness,
            ],
        ),
        DARK,
    );
    push_box(
        ir,
        &place,
        (
            [
                e.at[0] - half_x,
                e.at[1] - half_width,
                prop_z - half_thickness,
            ],
            [
                e.at[0] + half_x,
                e.at[1] + half_width,
                prop_z + half_thickness,
            ],
        ),
        DARK,
    );
    JointTurn {
        operand: PROPELLER_OPERAND,
        pivot: place([e.at[0], e.at[1], prop_z]),
        axis: [0.0, 0.0, 1.0],
        vertex_offset: start,
        vertex_count: arena_index(ir.vertices.len()).saturating_sub(start),
    }
}

/// Whether `(x, zs)` at `axis_y` lies inside a hull section: its axis set into the hull.
fn hull_covers(hulls: &[Hull], x: f32, zs: [f32; 2], axis_y: f32) -> bool {
    let u = (x - 0.5).abs();
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    hulls.iter().any(|hull| {
        hull.stations.windows(2).any(|pair| {
            let [a, b] = pair else { return false };
            if u < a[0] || u > b[0] || b[0] <= a[0] {
                return false;
            }
            let t = (u - a[0]) / (b[0] - a[0]);
            let [_, le, te, crest, top, bottom] = core::array::from_fn(|i| {
                a.iter().zip(b).nth(i).map_or(0.0, |(&a, &b)| lerp(a, b, t))
            });
            if zs[1] < te.min(le) || zs[0] > te.max(le) {
                return false;
            }
            let z = zs[0].midpoint(zs[1]).clamp(te.min(le), te.max(le));
            let on = |ridge: f32| {
                if z >= crest {
                    if le > crest {
                        lerp(hull.edge, ridge, (le - z) / (le - crest))
                    } else {
                        ridge
                    }
                } else if crest > te {
                    lerp(ridge, hull.edge, (crest - z) / (crest - te))
                } else {
                    ridge
                }
            };
            on(bottom) <= axis_y && axis_y <= on(top)
        })
    })
}

/// Appends a jet nacelle's pylon: up to a wing above it, else a stub to the fuselage centreline.
fn push_jet_pylon(ir: &mut SodModelIr, p: &PropOpenModel, e: &PlacedEngine, spec: &Placed) {
    let length = if e.length > f32::EPSILON {
        e.length
    } else {
        2.0 * e.nacelle.max(e.radius)
    };
    if length <= f32::EPSILON {
        return;
    }
    let back = e.at[2] - length;
    let (z0, z1) = (back + 0.25 * length, back + 0.75 * length);
    let (x, axis_y) = (e.at[0], e.at[1]);
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let paint = ramp(Ramp::Grey);
    let thickness = 0.006 * (p.max[0] - p.min[0]);
    // A nacelle already set into a wing needs no pylon.
    let in_a_wing = spec.wings.iter().any(|wing| {
        wing_panels(wing).iter().any(|(_, _, panel)| {
            panel_chord_at(panel, x).is_some_and(|(u, leading, trailing)| {
                let (lo, hi) = (trailing.min(leading), trailing.max(leading));
                back < hi
                    && e.at[2] > lo
                    && (panel_y_at(panel, u, leading, trailing, z0.midpoint(z1)) - axis_y).abs()
                        <= 0.8 * e.nacelle
            })
        })
    });
    if in_a_wing || hull_covers(&spec.hulls, x, [back, e.at[2]], axis_y) {
        return;
    }
    for wing in wings_lowest_first(&spec.wings) {
        for (_, _, panel) in wing_panels(wing) {
            let Some((u, leading, trailing)) = panel_chord_at(&panel, x) else {
                continue;
            };
            let (lo, hi) = (trailing.min(leading), trailing.max(leading));
            let mid = z0.midpoint(z1).clamp(lo, hi);
            let lower = panel_y_at(&panel, u, leading, trailing, mid);
            if lower <= axis_y {
                continue;
            }
            let mut top = [z0.clamp(lo, hi), z1.clamp(lo, hi)];
            if top[1] - top[0] < 0.5 * (z1 - z0) {
                // Clamping squeezed the top edge onto one edge: grow it into the chord.
                let want = (z1 - z0).min(hi - lo);
                if mid <= lo + f32::EPSILON {
                    top = [lo, lo + want];
                } else if mid >= hi - f32::EPSILON {
                    top = [hi - want, hi];
                } else {
                    top = [mid - 0.5 * want, mid + 0.5 * want];
                }
            }
            let corners = [
                [x, axis_y, z0],
                [x, axis_y, z1],
                [
                    x,
                    panel_y_at(&panel, u, leading, trailing, top[1]) + 0.005,
                    top[1],
                ],
                [
                    x,
                    panel_y_at(&panel, u, leading, trailing, top[0]) + 0.005,
                    top[0],
                ],
            ];
            push_slab(ir, corners.map(place), [thickness, 0.0, 0.0], paint);
            return;
        }
    }
    let Some(f) = spec.fuselage else {
        return;
    };
    let corners = [
        [x, axis_y, z0],
        [x, axis_y, z1],
        [0.5, f.y, z1],
        [0.5, f.y, z0],
    ];
    // The plate leans from the nacelle in to the centreline, so it is thickened across itself.
    let dx = (0.5 - x) * (p.max[0] - p.min[0]);
    let dy = (f.y - axis_y) * (p.max[1] - p.min[1]);
    let span = dx.hypot(dy);
    if span > f32::EPSILON {
        let offset = [-dy / span * thickness, dx / span * thickness, 0.0];
        push_slab(ir, corners.map(place), offset, paint);
    }
}

/// Appends one engine, returning its [`JointTurn`] when it has a propeller.
fn push_engine(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    e: &PlacedEngine,
    spec: &Placed,
) -> Option<JointTurn> {
    match e.kind {
        EngineKind::Jet => {
            push_nacelle(ir, p, e, [0.9, 1.0, 1.0, 0.9]);
            if e.spike > f32::EPSILON {
                push_spike(ir, p, e);
            }
            push_jet_pylon(ir, p, e, spec);
            None
        }
        EngineKind::Prop => {
            if e.length > 0.0 {
                push_nacelle(ir, p, e, [0.6, 1.0, 1.0, 0.8]);
            }
            Some(push_propeller(ir, p, e, e.at[2], 1.0))
        }
        EngineKind::Pusher => {
            if e.length > 0.0 {
                push_nacelle(ir, p, e, [0.6, 1.0, 1.0, 0.8]);
            }
            Some(push_propeller(ir, p, e, e.at[2] - e.length, -1.0))
        }
    }
}

/// Appends the landing gear and returns one [`JointTurn`] per leg.
fn push_gear(ir: &mut SodModelIr, p: &PropOpenModel, spec: &Placed) -> Vec<JointTurn> {
    let first = spec.wings.first();
    match spec.gear {
        Gear::None => Vec::new(),
        Gear::Taildragger => {
            let z = first.map_or(0.7, |wing| wing.z);
            push_main_gear(
                ir,
                p,
                spec,
                z,
                [GEAR_OPERAND, GEAR_MIRROR_OPERAND],
                [0.0, 0.0, 1.0],
            )
        }
        Gear::Tricycle => {
            let z = first.map_or(0.7, |wing| wing.z - 0.6 * wing.chord[0]);
            let mut turns = push_main_gear(ir, p, spec, z, [GEAR_OPERAND; 2], [-1.0, 0.0, 0.0]);
            if let Some(fuselage) = spec.fuselage {
                turns.push(push_nose_gear(ir, p, &fuselage, fuselage.z[1] - 0.08));
            }
            turns
        }
    }
}

/// Appends each main leg with its wheel at unit `z`, returning one [`JointTurn`] per leg on its
/// entry of `operands`.
fn push_main_gear(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    spec: &Placed,
    z: f32,
    operands: [u16; 2],
    axis: [f32; 3],
) -> Vec<JointTurn> {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let radius = WHEEL_RADIUS * (p.max[1] - p.min[1]);
    PROP_LEGS
        .into_iter()
        .zip(PROP_WHEELS)
        .zip(operands)
        .map(|(((lo, hi), wheel), operand)| {
            let mid_x = lo[0].midpoint(hi[0]);
            // The lowest wing covering the leg, its `z` clamped into the chord by at most 0.01.
            let mut wing_top: Option<(f32, f32)> = None;
            for wing in wings_lowest_first(&spec.wings) {
                for (_, _, panel) in wing_panels(wing) {
                    // A wing above the fuselage's centreline is too high to carry a leg.
                    if let Some((lower, clamped)) = panel_lower_at(&panel, mid_x, z, 0.01)
                        && lower > WHEEL_RADIUS
                        && spec.fuselage.is_none_or(|f| lower <= f.y)
                    {
                        wing_top = Some((lower + 0.005, clamped));
                        break;
                    }
                }
                if wing_top.is_some() {
                    break;
                }
            }
            // Else the leg stops level with the belly, on a fixed stub out from the fuselage.
            let (top_y, z) = wing_top.unwrap_or_else(|| {
                spec.fuselage.map_or((hi[1], z), |f| {
                    let (half_w, half_h) = fuselage_half_at(&f, z);
                    let y = f.y - 0.5 * half_h;
                    let inner = 0.5 + (mid_x - 0.5).signum() * 0.5 * half_w;
                    push_box(
                        ir,
                        &place,
                        (
                            [inner.min(mid_x), y - 0.01, z - 0.005],
                            [inner.max(mid_x), y + 0.01, z + 0.005],
                        ),
                        DARK,
                    );
                    (y, z)
                })
            });
            let start = arena_index(ir.vertices.len());
            push_box(
                ir,
                &place,
                ([lo[0], lo[1], z - 0.005], [hi[0], top_y, z + 0.005]),
                DARK,
            );
            let top = [mid_x, top_y, z];
            push_wheel(ir, unit_to_box(p, [wheel[0], WHEEL_RADIUS, z]), radius);
            JointTurn {
                operand,
                pivot: place(top),
                axis,
                vertex_offset: start,
                vertex_count: arena_index(ir.vertices.len()).saturating_sub(start),
            }
        })
        .collect()
}

/// Appends the nose leg with its wheel at unit `z`, returning its [`JointTurn`].
fn push_nose_gear(ir: &mut SodModelIr, p: &PropOpenModel, f: &Fuselage, z: f32) -> JointTurn {
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let start = arena_index(ir.vertices.len());
    let top_y = f.y.max(WHEEL_RADIUS);
    push_box(
        ir,
        &place,
        ([0.495, WHEEL_RADIUS, z - 0.005], [0.505, top_y, z + 0.005]),
        DARK,
    );
    push_wheel(
        ir,
        unit_to_box(p, [0.5, WHEEL_RADIUS, z]),
        WHEEL_RADIUS * (p.max[1] - p.min[1]),
    );
    JointTurn {
        operand: GEAR_MIRROR_OPERAND,
        pivot: place([0.5, top_y, z]),
        axis: [-1.0, 0.0, 0.0],
        vertex_offset: start,
        vertex_count: arena_index(ir.vertices.len()).saturating_sub(start),
    }
}

/// Appends a closed loft through `rings` centred on unit `centre_x` instead of `0.5`.
fn push_loft_at(
    ir: &mut SodModelIr,
    place: &impl Fn([f32; 3]) -> [f32; 3],
    rings: &[Ring],
    centre_x: f32,
    paint: Paint,
    tail_cap: Paint,
) {
    let offset = centre_x - 0.5;
    let shifted = |u: [f32; 3]| place([u[0] + offset, u[1], u[2]]);
    push_loft(ir, &shifted, rings, paint, tail_cap);
}

#[cfg(test)]
mod tests {
    use super::super::face_normal;
    use super::*;
    use crate::sod::{AngleBank, pose_joints};
    use crate::world::{PropClass, PropOpenModel, open_model_shape};

    use super::super::resolve::place;
    use super::super::{Dome, Engine, EngineOn, EnginePart, Hull, Markings, Rider, Wing};
    use super::super::{jet_preset, prop_preset};
    use super::push_spec as spec_builder;
    use crate::contracts::shape::{SodVertex, VERTEX_FLAG_DISC};

    /// The box the acceptance tests fit every preset into.
    fn test_box() -> PropOpenModel {
        PropOpenModel {
            id: 1,
            min: [-2.0, 0.0, -3.0],
            max: [2.0, 1.5, 3.0],
            class: PropClass::Plane,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            mesh: None,
            colour: None,
            dressing: None,
            scatter: None,
        }
    }

    /// A spec with every optional part absent.
    fn empty_spec() -> PlaneSpec {
        PlaneSpec {
            aircraft: String::new(),
            fuselage: None,
            canopy: None,
            dome: None,
            wings: Vec::new(),
            hulls: Vec::new(),
            struts: false,
            tail: None,
            engines: Vec::new(),
            gear: Gear::None,
            markings: Markings::default(),
            rider: None,
            pilot: None,
        }
    }

    /// Whether `point` lies in `p`'s box within a millimetre.
    fn inside(p: &PropOpenModel, point: [f32; 3]) -> bool {
        point
            .iter()
            .enumerate()
            .all(|(axis, &value)| (p.min[axis] - 1e-3..=p.max[axis] + 1e-3).contains(&value))
    }

    /// The mean position of the vertices in `turns`' runs of `ir`.
    fn mean_position(ir: &SodModelIr, turns: &[&JointTurn]) -> [f32; 3] {
        let mut sum = [0.0f32; 3];
        let mut count = 0u16;
        for turn in turns {
            let start = turn.vertex_offset as usize;
            let end = start.saturating_add(turn.vertex_count as usize);
            for vertex in ir.vertices.get(start..end).into_iter().flatten() {
                for (total, value) in sum.iter_mut().zip(vertex.position) {
                    *total += value;
                }
                count = count.saturating_add(1);
            }
        }
        let count = f32::from(count.max(1));
        sum.map(|total| total / count)
    }

    #[test]
    fn twin_fins_take_their_own_place_spread_and_lean() {
        let mut spec = jet_preset();
        let tail = spec.tail.as_mut().expect("the jet preset has a tail");
        tail.kind = TailKind::Twin;
        tail.along = -0.25;
        tail.fin_spread = Some(0.2);
        tail.fin_lean = 0.05;
        let placed = place(&spec);
        let (f, tail) = (
            placed.fuselage.expect("a body"),
            placed.tail.expect("a tail"),
        );
        let (fins, _) = fin_quads(&test_box(), &f, &tail, &placed.wings);
        let xs: Vec<[f32; 2]> = fins.iter().map(|q| [q[0][0], q[2][0]]).collect();
        for (got, want) in xs.iter().zip([[0.4, 0.35], [0.6, 0.65]]) {
            assert!(
                got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6),
                "{xs:?}"
            );
        }
        let z = f.z[0] - 0.25 * (f.z[1] - f.z[0]);
        assert!(fins.iter().all(|q| (q[0][2] - z).abs() < 1e-6));
    }

    #[test]
    fn a_nacelle_slims_without_shortening_the_propeller() {
        let mut spec = prop_preset();
        let width = |spec: &PlaneSpec| {
            let e = place(spec).engines[0];
            let mut ir = SodModelIr::new("nacelle");
            push_nacelle(&mut ir, &test_box(), &e, [1.0; 4]);
            let xs = ir.vertices.iter().map(|v| v.position[0]);
            let max = xs.clone().fold(f32::MIN, f32::max);
            (max - xs.fold(f32::MAX, f32::min), e.radius)
        };
        let (full, radius) = width(&spec);
        spec.engines[0].nacelle = Some(0.5);
        let (slim, same_radius) = width(&spec);
        assert!((slim - 0.5 * full).abs() < 1e-5, "{slim} of {full}");
        assert_eq!(radius, same_radius);
    }

    /// The two halves' corners run opposite ways round, and both upper faces must still draw.
    #[test]
    fn both_wing_halves_draw_their_upper_faces() {
        let p = test_box();
        for gull in [None, Some([0.4, 0.05])] {
            let wing = PlacedWing {
                y: 0.4,
                z: 0.6,
                span: 0.9,
                chord: [0.3, 0.2],
                sweep: 0.1,
                dihedral: 0.05,
                gull,
                paint: Ramp::White,
                pattern: None,
            };
            let mut ir = SodModelIr::new("wing");
            push_wing(&mut ir, &p, &wing);
            // `push_slab` pushes six quads of four corners per panel; the second is the top.
            let tops: Vec<[[f32; 3]; 4]> = ir
                .vertices
                .as_chunks::<24>()
                .0
                .iter()
                .map(|slab| core::array::from_fn(|i| slab[4 + i].position))
                .collect();
            assert_eq!(tops.len(), if gull.is_some() { 4 } else { 2 });
            for top in tops {
                assert!(face_normal(top)[1] < 0.0, "{top:?} is culled from above");
            }
        }
    }

    #[test]
    fn every_preset_vertex_lies_in_its_box() {
        let p = test_box();
        for (name, spec) in [("prop", prop_preset()), ("jet", jet_preset())] {
            let mut ir = SodModelIr::new(format!("TEST_{name}"));
            let _turns = spec_builder(&mut ir, &p, &spec).turns;
            assert!(!ir.vertices.is_empty(), "{name} has no vertices");
            for vertex in &ir.vertices {
                assert!(
                    inside(&p, vertex.position),
                    "{name}: {:?} lies outside the box",
                    vertex.position
                );
            }
        }
    }

    #[test]
    fn only_the_prop_preset_turns_a_propeller() {
        let p = test_box();
        let mut prop_ir = SodModelIr::new("PROP");
        let turns: Vec<_> = spec_builder(&mut prop_ir, &p, &prop_preset())
            .turns
            .into_iter()
            .filter(|turn| turn.operand == PROPELLER_OPERAND)
            .collect();
        assert_eq!(turns.len(), 1, "the prop preset has one propeller");
        assert!(
            inside(&p, turns[0].pivot),
            "the propeller's pivot leaves the box"
        );

        let mut jet_ir = SodModelIr::new("JET");
        let jet_turns = spec_builder(&mut jet_ir, &p, &jet_preset())
            .turns
            .into_iter()
            .filter(|turn| turn.operand == PROPELLER_OPERAND)
            .count();
        assert_eq!(jet_turns, 0, "the jet preset has no propeller");
    }

    #[test]
    fn tricycle_gear_turns_on_0x18_and_nose_on_0x1a() {
        let mut p = test_box();
        let mut spec = jet_preset();
        spec.gear = Gear::Tricycle;
        p.plane = Some(spec);
        let ir = open_model_shape(&p);
        let gear: Vec<JointTurn> = ir
            .joint_turns()
            .copied()
            .filter(|turn| [GEAR_OPERAND, GEAR_MIRROR_OPERAND].contains(&turn.operand))
            .collect();
        assert_eq!(gear.len(), 3, "two main legs and one nose leg");
        let mains: Vec<&JointTurn> = gear
            .iter()
            .filter(|turn| turn.operand == GEAR_OPERAND)
            .collect();
        let nose_count = gear
            .iter()
            .filter(|turn| turn.operand == GEAR_MIRROR_OPERAND)
            .count();
        assert_eq!(mains.len(), 2, "both main legs turn on 0x18");
        assert_eq!(nose_count, 1, "the nose leg turns on 0x1A");
        for turn in &gear {
            assert_eq!(turn.axis, [-1.0, 0.0, 0.0], "the gear swings fore-aft");
            assert!(inside(&p, turn.pivot), "{turn:?} pivots outside the box");
            assert!(turn.vertex_count > 0, "{turn:?} has no vertices");
        }
        let mut runs: Vec<(usize, usize)> = gear
            .iter()
            .map(|turn| {
                let start = turn.vertex_offset as usize;
                (start, start.saturating_add(turn.vertex_count as usize))
            })
            .collect();
        runs.sort_unstable();
        for pair in runs.windows(2) {
            let [earlier, later] = pair else {
                continue;
            };
            assert!(earlier.1 <= later.0, "gear vertex runs overlap");
        }
        assert!(
            runs.last()
                .is_some_and(|&(_, end)| end <= ir.vertices.len()),
            "a gear run leaves the model"
        );

        let posed = pose_joints(&ir, AngleBank::new([0, 0, 0, 0, 0x2000, 0]))
            .expect("a tricycle has joint turns");
        let rest = mean_position(&ir, &mains);
        let turned = mean_position(&posed, &mains);
        assert!(
            turned[2] > rest[2],
            "the main wheels swing toward +z: {rest:?} -> {turned:?}"
        );
        let in_gear = |i: usize| runs.iter().any(|&(start, end)| (start..end).contains(&i));
        for (i, (before, after)) in ir.vertices.iter().zip(&posed.vertices).enumerate() {
            if !in_gear(i) {
                assert_eq!(
                    before.position, after.position,
                    "vertex {i} outside the gear moved"
                );
            }
        }
    }

    #[test]
    fn taildragger_legs_fold_inward() {
        let mut p = test_box();
        p.plane = Some(prop_preset());
        let ir = open_model_shape(&p);
        let gear: Vec<JointTurn> = ir
            .joint_turns()
            .copied()
            .filter(|turn| [GEAR_OPERAND, GEAR_MIRROR_OPERAND].contains(&turn.operand))
            .collect();
        let [left, right] = gear.as_slice() else {
            panic!("two gear legs, got {gear:?}");
        };
        assert_eq!(left.operand, GEAR_OPERAND, "the left leg turns on 0x18");
        assert_eq!(right.operand, GEAR_MIRROR_OPERAND, "the right leg on 0x1A");
        assert_eq!(left.axis, [0.0, 0.0, 1.0]);
        assert_eq!(right.axis, [0.0, 0.0, 1.0]);
        assert!(
            left.pivot[0] < right.pivot[0],
            "the left leg sits on the smaller x"
        );
        assert!(inside(&p, left.pivot) && inside(&p, right.pivot));

        let posed = pose_joints(&ir, AngleBank::new([0, 0, 0, 0, 0x2000, 0xE000]))
            .expect("a taildragger has joint turns");
        let left_rest = mean_position(&ir, &[left]);
        let left_turned = mean_position(&posed, &[left]);
        let right_rest = mean_position(&ir, &[right]);
        let right_turned = mean_position(&posed, &[right]);
        assert!(
            left_turned[0] > left_rest[0],
            "the left wheel folds inward: {left_rest:?} -> {left_turned:?}"
        );
        assert!(
            right_turned[0] < right_rest[0],
            "the right wheel folds inward: {right_rest:?} -> {right_turned:?}"
        );
        for (side, rest, turned) in [
            ("left", left_rest, left_turned),
            ("right", right_rest, right_turned),
        ] {
            assert!(
                turned[1] > rest[1],
                "the {side} wheel rises: {rest:?} -> {turned:?}"
            );
        }
    }

    #[test]
    fn four_prop_engines_give_four_disjoint_vertex_runs() {
        let p = test_box();
        let mut spec = empty_spec();
        let engine = |x: f32| Engine {
            nacelle: None,
            paint: None,
            spike: 0.0,
            kind: EngineKind::Prop,
            on: EngineOn::Part(EnginePart::Fuselage),
            at: [x, 0.5, 0.5],
            mirror: true,
            length: 0.2,
            radius: 0.1,
        };
        spec.engines = vec![engine(-0.3), engine(-0.1)];
        let mut ir = SodModelIr::new("FOUR");
        let turns = spec_builder(&mut ir, &p, &spec).turns;
        assert_eq!(turns.len(), 4, "one turn per propeller");
        let mut previous_end = 0u32;
        for turn in &turns {
            assert!(turn.vertex_count > 0, "a propeller has no vertices");
            assert!(
                turn.vertex_offset >= previous_end,
                "propeller vertex runs overlap"
            );
            previous_end = turn.vertex_offset.saturating_add(turn.vertex_count);
        }
    }

    #[test]
    fn a_biplane_has_more_triangles_than_a_monoplane() {
        let p = test_box();
        let wing = Wing {
            mount: 0.45,
            gap: 0.0,
            along: 0.7,
            span: 1.0,
            chord: [0.2, 0.2],
            sweep: 0.0,
            dihedral: 0.0,
            gull: None,
            paint: Ramp::White,
            pattern: None,
        };
        let mut monoplane = empty_spec();
        monoplane.wings = vec![wing];
        let mut biplane = monoplane.clone();
        biplane.wings.push(Wing {
            mount: 0.25,
            ..wing
        });
        biplane.struts = true;
        let triangles = |spec: &PlaneSpec| {
            let mut ir = SodModelIr::new("TRIANGLES");
            let _turns = spec_builder(&mut ir, &p, spec).turns;
            ir.indices.len() / 3
        };
        assert!(
            triangles(&biplane) > triangles(&monoplane),
            "the strutted biplane should add struts and a second wing"
        );
    }

    fn placed_engine_x(spec: &PlaneSpec) -> Vec<[f32; 3]> {
        place(spec).engines.iter().map(|e| e.at).collect()
    }

    #[test]
    fn a_wing_engine_follows_its_wing_and_a_canopy_its_fuselage() {
        let mut spec = prop_preset();
        spec.wings[0].along = 0.5;
        spec.engines = vec![Engine {
            nacelle: None,
            paint: None,
            spike: 0.0,
            kind: EngineKind::Jet,
            on: EngineOn::Wing(0),
            at: [0.5, -0.05, 0.02],
            mirror: true,
            length: 0.2,
            radius: 0.1,
        }];
        let before = placed_engine_x(&spec);
        spec.wings[0].along = 0.6;
        spec.wings[0].mount = -1.0;
        let after = placed_engine_x(&spec);
        let fuselage = spec.fuselage.expect("the preset has a fuselage");
        let length = fuselage.z[1] - fuselage.z[0];
        for (b, a) in before.iter().zip(&after) {
            assert!((a[2] - b[2] - 0.1 * length).abs() < 1e-6, "{b:?} -> {a:?}");
            assert!(a[1] < b[1], "lowering the wing lowers its engine");
        }
        assert_eq!(after.len(), 2, "a mirrored engine is two");
        assert!(
            (after[0][0] + after[1][0] - 1.0).abs() < 1e-6,
            "mirrored across the centreline"
        );

        let canopy_before = place(&spec).canopy.expect("canopy").z;
        if let Some(f) = spec.fuselage.as_mut() {
            f.z = [0.2, 1.0];
        }
        let canopy_after = place(&spec).canopy.expect("canopy").z;
        assert!(
            canopy_after[0] > canopy_before[0],
            "the canopy moves with the fuselage"
        );
    }

    #[test]
    fn a_bubble_canopy_alone_has_a_glass_sheen() {
        let p = test_box();
        let build = |spec: &PlaneSpec| {
            let mut ir = SodModelIr::new(String::new());
            spec_builder(&mut ir, &p, spec);
            ir
        };
        for spec in [prop_preset(), jet_preset()] {
            let mut bare = spec.clone();
            bare.canopy = None;
            let (ir, bare) = (build(&spec), build(&bare));
            let materials: Vec<_> = ir.materials.slots().collect();
            let glass = ir
                .vertices
                .iter()
                .filter(|v| v.surface() != 0)
                .inspect(|v| assert_eq!(materials[usize::from(v.surface())].sheen, Sheen::Glass))
                .count();
            assert_eq!(glass, ir.vertices.len() - bare.vertices.len());
            assert!(glass > 0);
            assert!(bare.materials.is_empty());
        }
    }

    #[test]
    fn a_dome_adds_triangles_above_the_fuselage() {
        let p = test_box();
        let mut spec = prop_preset();
        spec.dome = Some(Dome {
            along: 0.4,
            height: 2.5,
            radius: 0.12,
            thickness: 0.04,
            paint: Ramp::Grey,
        });
        let build = |spec: &PlaneSpec| {
            let mut ir = SodModelIr::new("DOME");
            let _turns = spec_builder(&mut ir, &p, spec).turns;
            ir
        };
        let max_y = |ir: &SodModelIr| {
            ir.vertices
                .iter()
                .map(|vertex| vertex.position[1])
                .fold(f32::MIN, f32::max)
        };
        let with_dome = build(&spec);
        spec.dome = None;
        let without_dome = build(&spec);
        assert!(
            with_dome.indices.len() > without_dome.indices.len(),
            "the dome should add triangles"
        );
        assert!(
            max_y(&with_dome) > max_y(&without_dome),
            "the dome should sit above the fuselage"
        );
    }

    #[test]
    fn a_mount_past_one_half_height_rests_on_the_fuselage_plus_its_gap() {
        let mut spec = prop_preset();
        let f = spec.fuselage.expect("fuselage");
        spec.wings[0].mount = 3.0;
        spec.wings[0].gap = 0.1;
        let y = place(&spec).wings[0].y;
        assert!((y - (f.y + f.half_height + 0.1)).abs() < 1e-6, "{y}");
    }

    #[test]
    fn a_rider_adds_parts_above_the_host_inside_its_box() {
        let p = test_box();
        let host = jet_preset();
        let mut ridden = host.clone();
        ridden.rider = Some(Box::new(Rider {
            along: [0.2, 0.7],
            span: 0.4,
            height: 0.3,
            gap: 0.3,
            struts: 2,
            plane: PlaneSpec {
                rider: Some(Box::new(Rider {
                    along: [0.0, 1.0],
                    span: 1.0,
                    height: 1.0,
                    gap: 0.0,
                    struts: 1,
                    plane: jet_preset(),
                })),
                ..jet_preset()
            },
        }));
        let (mut plain, mut with_rider) = (SodModelIr::new("plain"), SodModelIr::new("rider"));
        push_spec(&mut plain, &p, &host);
        push_spec(&mut with_rider, &p, &ridden);
        assert!(with_rider.indices.len() > plain.indices.len());
        assert!(with_rider.vertices.iter().all(|v| inside(&p, v.position)));
        let placed = place(&ridden);
        let rider = placed.rider.expect("placed rider");
        assert!(rider.plane.rider.is_none(), "a rider's rider is dropped");
        assert!(rider.lo[1] > rider.host_top);
    }

    #[test]
    fn a_rider_without_a_host_fuselage_is_dropped() {
        let mut spec = empty_spec();
        spec.rider = Some(Box::new(Rider {
            along: [0.0, 1.0],
            span: 1.0,
            height: 1.0,
            gap: 0.0,
            struts: 1,
            plane: jet_preset(),
        }));
        assert!(place(&spec).rider.is_none());
    }

    #[test]
    fn an_engine_on_a_missing_wing_is_dropped() {
        let mut spec = empty_spec();
        spec.engines = vec![Engine {
            nacelle: None,
            paint: None,
            spike: 0.0,
            kind: EngineKind::Jet,
            on: EngineOn::Wing(3),
            at: [0.5, 0.0, 0.0],
            mirror: false,
            length: 0.2,
            radius: 0.1,
        }];
        assert!(place(&spec).engines.is_empty());
    }

    #[test]
    fn an_empty_spec_builds_nothing() {
        let p = test_box();
        let mut ir = SodModelIr::new("EMPTY");
        let turns = spec_builder(&mut ir, &p, &empty_spec()).turns;
        assert!(ir.vertices.is_empty(), "an empty spec has no vertices");
        assert!(ir.indices.is_empty(), "an empty spec has no triangles");
        assert!(turns.is_empty(), "an empty spec has no propellers");
    }

    #[test]
    fn a_pilot_lies_in_the_box_in_either_pose() {
        let p = test_box();
        for pose in [Pose::Seated, Pose::Prone] {
            let mut spec = empty_spec();
            // A wing over the pilot, for the prone pilot's strap and control bar.
            spec.wings = vec![Wing {
                mount: 0.8,
                gap: 0.0,
                along: 1.0,
                span: 1.0,
                chord: [0.9, 0.05],
                sweep: 0.8,
                dihedral: 0.0,
                gull: None,
                paint: Ramp::White,
                pattern: None,
            }];
            spec.pilot = Some(Pilot {
                pose,
                at: [0.5, 0.3, 0.4],
                // Taller than the box: the fit must pull the figure in.
                size: 0.9,
                suit: Ramp::Red,
                helmet: Ramp::Green,
            });
            let mut ir = SodModelIr::new("PILOT");
            spec_builder(&mut ir, &p, &spec);
            let helmet = ramp(Ramp::Green);
            assert!(
                ir.vertices
                    .iter()
                    .any(|v| (helmet.base..helmet.base + 32).contains(&v.palette_index)),
                "{pose:?}: no helmet"
            );
            for v in &ir.vertices {
                assert!(
                    inside(&p, v.position),
                    "{pose:?}: {:?} lies outside the box",
                    v.position
                );
            }
        }
    }

    /// Metres in `p` back to unit-box shares.
    fn to_unit(p: &PropOpenModel, point: [f32; 3]) -> [f32; 3] {
        core::array::from_fn(|i| (point[i] - p.min[i]) / (p.max[i] - p.min[i]))
    }

    #[test]
    fn every_leg_top_touches_a_wing_or_the_fuselage() {
        let p = test_box();
        let mut low = prop_preset();
        if let Some(wing) = low.wings.first_mut() {
            wing.mount = -0.8;
        }
        let mut high = prop_preset();
        if let Some(wing) = high.wings.first_mut() {
            wing.mount = 1.0;
            wing.gap = 0.05;
        }
        let mut tricycle = jet_preset();
        tricycle.gear = Gear::Tricycle;
        let mut rod_legs = tricycle.clone();
        if let Some(wing) = rod_legs.wings.first_mut() {
            wing.chord = [0.05, 0.05];
        }
        for (name, spec, legs) in [
            ("prop", prop_preset(), 2),
            ("low-wing", low, 2),
            ("high-wing", high, 2),
            ("jet tricycle", tricycle, 3),
            ("fuselage stubs", rod_legs, 3),
        ] {
            let mut ir = SodModelIr::new(name);
            let built = spec_builder(&mut ir, &p, &spec);
            let gear: Vec<_> = built
                .turns
                .iter()
                .filter(|t| [GEAR_OPERAND, GEAR_MIRROR_OPERAND].contains(&t.operand))
                .collect();
            assert_eq!(gear.len(), legs, "{name}: leg count");
            let placed = place(&spec);
            for turn in &gear {
                assert!(inside(&p, turn.pivot), "{name}: pivot leaves the box");
                // The turning run holds both the leg and its wheel, which must meet.
                let start = turn.vertex_offset as usize;
                let run = &ir.vertices[start..start + turn.vertex_count as usize];
                let (wheel, leg): (Vec<&SodVertex>, Vec<&SodVertex>) =
                    run.iter().partition(|v| v.flags & VERTEX_FLAG_DISC != 0);
                let xs = leg.iter().map(|v| v.position[0]);
                let (lo, hi) = (
                    xs.clone().fold(f32::MAX, f32::min),
                    xs.fold(f32::MIN, f32::max),
                );
                assert!(
                    wheel
                        .iter()
                        .all(|v| (lo - 1e-4..=hi + 1e-4).contains(&v.position[0])),
                    "{name}: a wheel stands off its leg"
                );
                let unit = to_unit(&p, turn.pivot);
                let on_wing = placed.wings.iter().any(|wing| {
                    wing_panels(wing).iter().any(|(_, _, panel)| {
                        panel_lower_at(panel, unit[0], unit[2], 0.01)
                            .is_some_and(|(y, _)| (unit[1] - (y + 0.005)).abs() < 2e-3)
                    })
                });
                // Else it meets the fuselage: inside it, or at the end of a stub level with its belly.
                let in_fuselage = placed.fuselage.as_ref().is_some_and(|f| {
                    let (_, half_h) = fuselage_half_at(f, unit[2]);
                    (unit[1] - (f.y - 0.5 * half_h)).abs() < 2e-3
                        || ((unit[0] - 0.5).abs() < 2e-3 && (unit[1] - f.y).abs() < 2e-3)
                });
                assert!(
                    on_wing || in_fuselage,
                    "{name}: leg top {unit:?} touches neither a wing nor the fuselage"
                );
            }
        }
    }

    #[test]
    fn a_zero_chord_tailplane_adds_no_geometry() {
        let p = test_box();
        let with_tailplane = prop_preset();
        let mut no_tailplane = prop_preset();
        if let Some(tail) = no_tailplane.tail.as_mut() {
            tail.tailplane_chord = 0.0;
        }
        let count = |spec: &PlaneSpec| {
            let mut ir = SodModelIr::new("TAIL");
            spec_builder(&mut ir, &p, spec);
            ir.vertices.len()
        };
        assert_eq!(
            count(&with_tailplane) - count(&no_tailplane),
            48,
            "a tailplane is two slabs of 24 corners"
        );
        // An outboard twin fin with no tailplane drops to the wing under it.
        let mut twin = no_tailplane.clone();
        if let Some(tail) = twin.tail.as_mut() {
            tail.kind = TailKind::Twin;
        }
        if let Some(wing) = twin.wings.first_mut() {
            wing.along = 0.17;
            wing.mount = -0.5;
        }
        let placed = place(&twin);
        let (f, tail) = (
            placed.fuselage.expect("a body"),
            placed.tail.expect("a tail"),
        );
        let (fins, _) = fin_quads(&p, &f, &tail, &placed.wings);
        let wing_y = placed.wings.first().expect("a wing").y;
        assert_eq!(fins.len(), 2);
        for fin in &fins {
            assert!(
                (fin[0][1] - (wing_y + 0.02)).abs() < 1e-6,
                "fin root {} should sit on the wing's upper face {}",
                fin[0][1],
                wing_y + 0.02
            );
            assert!((fin[1][1] - fin[0][1]).abs() < 1e-6);
        }
    }

    #[test]
    fn a_side_mounted_jet_gets_a_pylon_to_the_fuselage_centreline() {
        let p = test_box();
        let mut spec = jet_preset();
        spec.engines = vec![Engine {
            nacelle: None,
            paint: None,
            spike: 0.0,
            kind: EngineKind::Jet,
            on: EngineOn::Part(EnginePart::Fuselage),
            at: [0.18, 0.8, 0.5],
            mirror: false,
            length: 0.2,
            radius: 0.05,
        }];
        let mut ir = SodModelIr::new("PYLON");
        spec_builder(&mut ir, &p, &spec);
        let placed = place(&spec);
        let f = placed.fuselage.expect("a body");
        let engine = placed.engines.first().expect("the jet");
        // The nacelle's middle half, in unit `z`.
        let (z0, z1) = (
            engine.at[2] - 0.75 * engine.length,
            engine.at[2] - 0.25 * engine.length,
        );
        // The stub's inner edge lies on the centreline, within its own thickness.
        let on_pylon = ir.vertices.iter().any(|v| {
            let u = to_unit(&p, v.position);
            (u[1] - f.y).abs() < 0.02
                && (u[0] - 0.5).abs() < 0.02
                && (z0 - 2e-3..=z1 + 2e-3).contains(&u[2])
        });
        assert!(on_pylon, "no pylon reaches the fuselage centreline");
    }

    /// The signed volume of each closed part of `ir`, in emission order, as
    /// `every_plane_part_faces_outward` (stunt-scene) reckons them: a part ends where every
    /// edge has been walked once each way.
    fn part_volumes(ir: &SodModelIr) -> Vec<f32> {
        let mut open: std::collections::HashMap<([u32; 3], [u32; 3]), i32> =
            std::collections::HashMap::new();
        let mut volume = 0.0;
        let mut parts = Vec::new();
        for triangle in ir.indices.as_chunks::<3>().0 {
            let corners = triangle.map(|i| &ir.vertices[i as usize]);
            if corners.iter().any(|v| v.flags & VERTEX_FLAG_DISC != 0) {
                continue;
            }
            let [a, b, c] = corners.map(|v| v.position);
            let key = |pos: [f32; 3]| pos.map(|v| (v * 1e4).round().to_bits());
            let [ka, kb, kc] = [a, b, c].map(key);
            if ka == kb || kb == kc || kc == ka {
                continue;
            }
            for (from, to) in [(ka, kb), (kb, kc), (kc, ka)] {
                let (edge, step) = if from < to {
                    ((from, to), 1)
                } else {
                    ((to, from), -1)
                };
                let walked = open.entry(edge).or_insert(0);
                *walked = walked.saturating_add(step);
                if *walked == 0 {
                    open.remove(&edge);
                }
            }
            volume += (a[0] * (b[1] * c[2] - b[2] * c[1])
                + a[1] * (b[2] * c[0] - b[0] * c[2])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6.0;
            if open.is_empty() {
                parts.push(volume);
                volume = 0.0;
            }
        }
        assert!(open.is_empty(), "a part never closes");
        parts
    }

    #[test]
    fn a_nacelle_set_into_a_hull_gets_no_pylon() {
        let p = test_box();
        let mut spec = empty_spec();
        spec.engines = vec![Engine {
            nacelle: None,
            paint: None,
            spike: 0.0,
            kind: EngineKind::Jet,
            on: EngineOn::Part(EnginePart::Fuselage),
            at: [0.2, 0.0, 0.65],
            mirror: false,
            length: 0.3,
            radius: 0.12,
        }];
        spec.fuselage = jet_preset().fuselage;
        let parts = |spec: &PlaneSpec| {
            let mut ir = SodModelIr::new("HULL");
            spec_builder(&mut ir, &p, spec);
            part_volumes(&ir).len()
        };
        let bare = parts(&spec);
        let y = spec.fuselage.map_or(0.0, |f| f.y);
        spec.hulls = vec![Hull {
            paint: Ramp::Black,
            edge: y,
            stations: vec![
                [0.0, 1.0, 0.0, 0.5, y + 0.1, y - 0.1],
                [0.4, 0.8, 0.2, 0.5, y + 0.1, y - 0.1],
            ],
        }];
        // The hull adds one part and takes the pylon's away.
        assert_eq!(parts(&spec), bare, "the pylon stayed");
    }

    #[test]
    fn a_hull_and_a_spiked_nacelle_close_and_face_outward() {
        let p = test_box();
        let mut spec = empty_spec();
        spec.hulls = vec![Hull {
            paint: Ramp::Black,
            edge: 0.4,
            stations: vec![
                [0.00, 1.00, 0.02, 0.70, 0.90, 0.10],
                [0.065, 0.90, 0.12, 0.62, 0.75, 0.15],
                [0.13, 0.80, 0.02, 0.55, 0.82, 0.15],
                [0.24, 0.64, 0.19, 0.46, 0.55, 0.28],
                [0.36, 0.45, 0.01, 0.30, 0.50, 0.33],
                [0.465, 0.29, 0.17, 0.24, 0.43, 0.38],
                [0.50, 0.24, 0.24, 0.24, 0.40, 0.40],
            ],
        }];
        spec.engines = vec![Engine {
            nacelle: None,
            paint: Some(Ramp::Black),
            spike: 0.09,
            kind: EngineKind::Jet,
            on: EngineOn::Part(EnginePart::Fuselage),
            at: [0.25, 0.4, 0.65],
            mirror: false,
            length: 0.3,
            radius: 0.12,
        }];
        let mut ir = SodModelIr::new("HULL");
        spec_builder(&mut ir, &p, &spec);
        let volumes = part_volumes(&ir);
        assert_eq!(volumes.len(), 3, "hull, nacelle and spike: {volumes:?}");
        for volume in &volumes {
            assert!(*volume < -1e-7, "a part faces inward: {volume}");
        }
    }

    #[test]
    fn a_high_monoplane_wing_gets_a_cabin() {
        let p = test_box();
        let mut spec = prop_preset();
        if let Some(wing) = spec.wings.first_mut() {
            wing.mount = 1.0;
            wing.gap = 0.04;
        }
        let mut strutted = spec.clone();
        strutted.struts = true;
        let count = |s: &PlaneSpec| {
            let mut ir = SodModelIr::new("CABIN");
            spec_builder(&mut ir, &p, s);
            ir
        };
        let (cabin_ir, strutted_ir) = (count(&spec), count(&strutted));
        assert_eq!(
            cabin_ir.vertices.len() - strutted_ir.vertices.len(),
            24,
            "a cabin is one box"
        );
        let placed = place(&spec);
        let f = placed.fuselage.expect("a body");
        let wing = placed.wings.first().expect("a wing");
        let half = 0.8 * f.half_width;
        let has_cabin_corner = cabin_ir.vertices.iter().any(|v| {
            let u = to_unit(&p, v.position);
            (u[1] - f.y).abs() < 2e-3
                && ((u[0] - (0.5 - half)).abs() < 2e-3 || (u[0] - (0.5 + half)).abs() < 2e-3)
        });
        let has_cabin_top = cabin_ir.vertices.iter().any(|v| {
            let u = to_unit(&p, v.position);
            (u[1] - (wing.y + 0.005)).abs() < 2e-3
        });
        assert!(has_cabin_corner, "no cabin rises from the centreline");
        assert!(has_cabin_top, "no cabin reaches the wing's lower face");
    }
}
