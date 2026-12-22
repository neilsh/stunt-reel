//! Pieces the helicopter kinds share: solids in box shares, rotors and wheels.

use stunt_core::world::PROPELLER_OPERAND;

use crate::parts::wheel::{Wheel, wheel};
use crate::prelude::*;
use crate::solid::{SideShading, rod};

/// The rotor blades, hub and exhausts.
pub(super) const BLADE: Colour = swatch::BLACK;
/// The red blade tips.
pub(super) const TIP: Colour = swatch::RED;
/// The cockpit and cabin glazing.
pub(super) const GLASS: Colour = swatch::BLUE;

/// Adds `solid` in `colour` and `look` when `budget` can pay for it.
pub(super) fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour, look: Look) {
    let mut child = Model::new();
    child.add(solid, colour, look);
    m.try_add(budget, child);
}

/// The solid of a loft through `rings`, capped at both ends; empty when it cannot be built.
pub(super) fn lofted(rings: &[Vec<[f32; 3]>], shading: SideShading) -> Solid {
    Solid::loft(rings, Caps::Both, shading).unwrap_or_default()
}

/// The closed box from the shares `lo` to the shares `hi` of `b`.
pub(super) fn block(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    Box3::try_new(b.point_at(lo), b.point_at(hi)).map_or_else(|_| Solid::default(), Solid::box_)
}

/// Adds `child` as a rotor turning about `pivot` on `axis` with the propeller word, when
/// `budget` can pay for it.
pub(super) fn spinner(
    m: &mut Model,
    budget: &mut Budget,
    pivot: [f32; 3],
    axis: [f32; 3],
    child: Model,
) {
    if !budget.spend(child.tris()) {
        return;
    }
    let joint = Joint {
        pivot,
        axis,
        operand: PROPELLER_OPERAND,
    };
    // A rotor has no lamps or joints of its own and a principal axis, so this cannot fail.
    let added = m.add_joint(joint, child);
    debug_assert!(added.is_ok(), "rotor joint refused");
}

/// A rotor's place and reach, in box shares.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rotor {
    /// The hub's share across, up at the blade roots and along.
    pub hub: [f32; 3],
    /// How far the blade tips reach from the hub, in metres.
    pub radius: f32,
    /// How far the tips rise above the roots, as a share of the box height.
    pub coning: f32,
}

/// The four directions of a `+` rotor in `[x, z]`, with each tip's sweep direction.
const ARMS: [([f32; 2], [f32; 2]); 4] = [
    ([1.0, 0.0], [0.0, -1.0]),
    ([0.0, 1.0], [1.0, 0.0]),
    ([-1.0, 0.0], [0.0, 1.0]),
    ([0.0, -1.0], [-1.0, 0.0]),
];

/// The share of the radius where the red tip starts.
const TIP_FROM: f32 = 0.9;
/// The blade chord in metres.
const CHORD_M: f32 = 0.4;
/// The blade thickness in metres, thick enough to survive being seen edge on.
const THICK_M: f32 = 0.06;
/// How far a swept tip trails in metres.
const SWEEP_M: f32 = 0.16;

/// A blade station at `at` share of the radius along arm `dir`, trailed `sweep` metres.
fn station(
    b: Box3,
    r: Rotor,
    (dir, trail): ([f32; 2], [f32; 2]),
    at: f32,
    sweep: f32,
) -> Vec<[f32; 3]> {
    let hub = b.point_at(r.hub);
    let y = hub[1] + r.coning * b.height() * at;
    let reach = r.radius * at;
    let cx = hub[0] + dir[0] * reach + trail[0] * sweep;
    let cz = hub[2] + dir[1] * reach + trail[1] * sweep;
    let [ax, az] = [trail[0] * CHORD_M / 2.0, trail[1] * CHORD_M / 2.0];
    let half = THICK_M / 2.0;
    vec![
        [cx - ax, y - half, cz - az],
        [cx + ax, y - half, cz + az],
        [cx + ax, y + half, cz + az],
        [cx - ax, y + half, cz - az],
    ]
}

/// The four black blades of `r`, their four swept red tips and the hub disc, turning about `-y`.
pub(super) fn main_rotor(b: Box3, budget: &mut Budget, m: &mut Model, r: Rotor) {
    let mut rotor = Model::new();
    for arm in ARMS {
        let inner = [
            station(b, r, arm, 0.04, 0.0),
            station(b, r, arm, TIP_FROM, 0.0),
        ];
        rotor.add(lofted(&inner, SideShading::Faceted), BLADE, Look::Flat);
        let outer = [
            station(b, r, arm, TIP_FROM - 0.005, 0.0),
            station(b, r, arm, 1.0, SWEEP_M),
        ];
        rotor.add(lofted(&outer, SideShading::Faceted), TIP, Look::Flat);
    }
    let hub = b.point_at(r.hub);
    let h = b.height();
    rotor.add(
        rod(
            [hub[0], hub[1] - 0.03 * h, hub[2]],
            [hub[0], hub[1] + 0.04 * h, hub[2]],
            0.42,
            8,
        ),
        BLADE,
        Look::Flat,
    );
    spinner(m, budget, hub, [0.0, -1.0, 0.0], rotor);
}

/// Adds the still mast from the share height `from` up to `r`'s hub.
pub(super) fn mast(b: Box3, budget: &mut Budget, m: &mut Model, r: Rotor, from: f32) {
    let hub = b.point_at(r.hub);
    let foot = [hub[0], b.point_at([0.0, from, 0.0])[1], hub[2]];
    add(m, budget, rod(foot, hub, 0.14, 8), BLADE, Look::Flat);
}

/// Adds a wheel of `radius` metres standing on the floor under the shares `[x, z]`, and a strut
/// from its axle up to the shares `top`.
pub(super) fn gear(
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
    [x, z]: [f32; 2],
    radius: f32,
    top: [f32; 3],
) {
    let w = Wheel {
        radius,
        width: radius * 0.8,
        sides: 8,
        hub: 0.45,
    };
    let foot = b.point_at([x, 0.0, z]);
    let centre = [foot[0], foot[1] + w.drop(), foot[2]];
    let outer = if x < 0.5 { Side::W } else { Side::E };
    let mut child = wheel(centre, w, outer, swatch::TYRE, swatch::GREY);
    child.add(
        rod(centre, b.point_at(top), radius * 0.25, 4),
        BLADE,
        Look::Flat,
    );
    m.try_add(budget, child);
}
