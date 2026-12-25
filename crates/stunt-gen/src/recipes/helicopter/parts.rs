//! Pieces the helicopter kinds share: solids in box shares, rotors and wheels.

use std::ops::Range;

use stunt_core::world::PROPELLER_OPERAND;

use crate::parts::mark::{On, mark};
use crate::parts::wheel::{Wheel, wheel};
use crate::prelude::*;
use crate::solid::{SideShading, rod};

/// The rotor blades, hub and exhausts.
pub(super) const BLADE: Colour = swatch::BLACK;
/// The red blade tips.
pub(super) const TIP: Colour = swatch::RED;
/// The cockpit and cabin glazing.
pub(super) const GLASS: Colour = swatch::BLUE;

/// The share of the box `b` that the drawn box `drawn` fits, for scaling lengths in metres.
pub(super) fn scale(b: Box3, drawn: [f32; 3]) -> f32 {
    (b.width() / drawn[0])
        .min(b.height() / drawn[1])
        .min(b.length() / drawn[2])
}

/// The solid of a loft through `rings`, capped at both ends; empty when it cannot be built.
pub(super) fn lofted(rings: &[Vec<[f32; 3]>], shading: SideShading) -> Solid {
    Solid::loft(rings, Caps::Both, shading).unwrap_or_default()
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

/// The fuselage section, `[across, up]`: across in half widths, up from belly to roof, with a
/// flat belly and chamfered shoulders.
pub(super) const SECTION: [[f32; 2]; 10] = [
    [0.6, 0.0],
    [1.0, 0.2],
    [1.0, 0.55],
    [0.75, 0.85],
    [0.35, 1.0],
    [-0.35, 1.0],
    [-0.75, 0.85],
    [-1.0, 0.55],
    [-1.0, 0.2],
    [-0.6, 0.0],
];

/// An eight-sided section for glass, engines and fairing.
pub(super) const OVAL: [[f32; 2]; 8] = [
    [0.45, 0.0],
    [1.0, 0.3],
    [1.0, 0.7],
    [0.45, 1.0],
    [-0.45, 1.0],
    [-1.0, 0.7],
    [-1.0, 0.3],
    [-0.45, 0.0],
];

/// The ring of `section` at the share `z`, from `bottom` to `top`, `half` wide about `x`.
pub(super) fn ring(
    b: Box3,
    section: &[[f32; 2]],
    [x, z]: [f32; 2],
    [bottom, top]: [f32; 2],
    half: f32,
) -> Vec<[f32; 3]> {
    section
        .iter()
        .map(|&[across, up]| b.point_at([x + across * half, bottom + up * (top - bottom), z]))
        .collect()
}

/// A loft of `section` through `stations` of `[z, bottom, top, half width]` about `x`.
pub(super) fn hull(b: Box3, section: &[[f32; 2]], x: f32, stations: &[[f32; 4]]) -> Solid {
    let rings: Vec<_> = stations
        .iter()
        .map(|&[z, bottom, top, half]| ring(b, section, [x, z], [bottom, top], half))
        .collect();
    lofted(&rings, SideShading::Smooth)
}

/// The colours of a `solid` lofted through rings of `n` points: [`GLASS`] on the `sides` of the
/// `bands`, `body` elsewhere.
pub(super) fn glazed(
    solid: &Solid,
    n: usize,
    bands: Range<usize>,
    sides: Range<usize>,
    body: Colour,
) -> Vec<[u8; 3]> {
    let last = bands.end.min(solid.faces.len() / (2 * n));
    (0..solid.faces.len())
        .map(|i| {
            // The loft lists each band's sides in ring order, two triangles each, then the caps.
            let (band, side) = (i / (2 * n), (i / 2) % n);
            if (bands.start..last).contains(&band) && sides.contains(&side) {
                GLASS.0
            } else {
                body.0
            }
        })
        .collect()
}

/// Paints a window on the `side` of a hull through `stations` of `[z, bottom, top, half width]`;
/// `outline` is `[y, z]` shares.
pub(super) fn window(
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
    stations: &[[f32; 4]],
    side: f32,
    outline: &[[f32; 2]],
) {
    let z = outline.iter().map(|p| p[1]).sum::<f32>() / outline.len() as f32;
    let x = 0.5 + side * half_width(stations, z);
    let on = if side < 0.0 {
        On::Left(x)
    } else {
        On::Right(x)
    };
    let ring: Vec<_> = outline.iter().map(|&[y, z]| [z, y]).collect();
    // Far enough for the hull's taper along the window.
    mark(b, on, 0.03, &ring, GLASS).lay(m, budget);
}

/// Paints the glass on the flat front cap of a hull: the part of `section` from the share `sill`
/// of its height up, at the station `[z, bottom, top, half width]`, inside a thin rim.
pub(super) fn nose_glass(
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
    section: &[[f32; 2]],
    [z, bottom, top, half]: [f32; 4],
    sill: f32,
) {
    // `section`'s corners above the sill, closed along it where no corner lies there.
    let mut corners: Vec<[f32; 2]> = section.iter().copied().filter(|p| p[1] >= sill).collect();
    if let (Some(&first), Some(&last)) = (corners.first(), corners.last()) {
        if first[1] > sill {
            corners.insert(0, [1.0, sill]);
        }
        if last[1] > sill {
            corners.push([-1.0, sill]);
        }
    }
    let points: Vec<[f32; 2]> = corners
        .iter()
        .map(|&[across, up]| [0.5 + across * half, bottom + up * (top - bottom)])
        .collect();
    let n = points.len() as f32;
    let [cx, cy] = points
        .iter()
        .fold([0.0; 2], |[x, y], p| [x + p[0] / n, y + p[1] / n]);
    // Inset, so the mark stops short of the faces that meet the cap.
    let ring: Vec<_> = points
        .iter()
        .map(|&[x, y]| [cx + 0.92 * (x - cx), cy + 0.92 * (y - cy)])
        .collect();
    mark(b, On::Front(z), 2e-4, &ring, GLASS).lay(m, budget);
}

/// The hull's half width at the share `z`, as a share of the box width.
fn half_width(stations: &[[f32; 4]], z: f32) -> f32 {
    stations
        .windows(2)
        .find_map(|pair| match pair {
            &[[z0, _, _, h0], [z1, _, _, h1]] if (z0..=z1).contains(&z) => {
                Some(h0 + (h1 - h0) * (z - z0) / (z1 - z0))
            }
            _ => None,
        })
        .unwrap_or_default()
}

/// A rotor's place, reach and blades; `hub` is in box shares, the lengths in metres.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rotor<'a> {
    /// The hub's share across, up at the blade roots and along.
    pub hub: [f32; 3],
    /// How far the blade tips reach from the hub, in metres.
    pub radius: f32,
    /// How far the tips rise above the roots, as a share of the box height.
    pub coning: f32,
    /// Each blade's direction and tip sweep direction in `[x, z]`, both unit.
    pub arms: &'a [Arm],
    /// The blade chord.
    pub chord: f32,
    /// The blade thickness, thick enough to survive being seen edge on.
    pub thickness: f32,
    /// How far a tip trails.
    pub sweep: f32,
    /// The hub disc's radius.
    pub hub_radius: f32,
    /// The colour of the swept tips, or plain blades.
    pub tip: Option<Colour>,
}

/// A blade's direction and its tip's sweep direction, both in `[x, z]`.
pub(super) type Arm = ([f32; 2], [f32; 2]);

/// The four blades of a `+` rotor.
pub(super) const CROSS: [Arm; 4] = [
    ([1.0, 0.0], [0.0, -1.0]),
    ([0.0, 1.0], [1.0, 0.0]),
    ([-1.0, 0.0], [0.0, 1.0]),
    ([0.0, -1.0], [-1.0, 0.0]),
];

/// The share of the radius where a coloured tip starts.
const TIP_FROM: f32 = 0.9;

/// A blade station at `at` share of the radius along arm `dir`, trailed `sweep` metres.
fn station(b: Box3, r: Rotor<'_>, (dir, trail): Arm, at: f32, sweep: f32) -> Vec<[f32; 3]> {
    let hub = b.point_at(r.hub);
    let y = hub[1] + r.coning * b.height() * at;
    let reach = r.radius * at;
    let cx = hub[0] + dir[0] * reach + trail[0] * sweep;
    let cz = hub[2] + dir[1] * reach + trail[1] * sweep;
    let [ax, az] = [trail[0] * r.chord / 2.0, trail[1] * r.chord / 2.0];
    let half = r.thickness / 2.0;
    vec![
        [cx - ax, y - half, cz - az],
        [cx + ax, y - half, cz + az],
        [cx + ax, y + half, cz + az],
        [cx - ax, y + half, cz - az],
    ]
}

/// The black blades of `r`, their swept tips when it has a tip colour, and the hub disc,
/// turning about `-y`.
pub(super) fn main_rotor(b: Box3, budget: &mut Budget, m: &mut Model, r: Rotor<'_>) {
    let mut rotor = Model::new();
    for &arm in r.arms {
        // One loft, so the tip is paint and no length lies over another.
        let mut rings = vec![station(b, r, arm, 0.04, 0.0)];
        if r.tip.is_some() {
            rings.push(station(b, r, arm, TIP_FROM, 0.0));
        }
        rings.push(station(b, r, arm, 1.0, r.sweep));
        let blade = lofted(&rings, SideShading::Faceted);
        let colours = (0..blade.faces.len())
            .map(|i| match r.tip {
                // The second band's eight side triangles, then the end cap.
                Some(tip) if (8..16).contains(&i) || i >= 18 => tip.0,
                _ => BLADE.0,
            })
            .collect();
        rotor.add_painted(blade, colours, Look::Flat);
    }
    let hub = b.point_at(r.hub);
    let h = b.height();
    rotor.add(
        rod(
            [hub[0], hub[1] - 0.03 * h, hub[2]],
            [hub[0], hub[1] + 0.04 * h, hub[2]],
            r.hub_radius,
            8,
        ),
        BLADE,
        Look::Flat,
    );
    spinner(m, budget, hub, [0.0, -1.0, 0.0], rotor);
}

/// Adds the still mast of `radius` metres from the share height `from` up to `r`'s hub.
pub(super) fn mast(
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
    r: Rotor<'_>,
    from: f32,
    radius: f32,
) {
    let hub = b.point_at(r.hub);
    let foot = [hub[0], b.point_at([0.0, from, 0.0])[1], hub[2]];
    m.try_add_solid(budget, rod(foot, hub, radius, 8), BLADE, Look::Flat);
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
