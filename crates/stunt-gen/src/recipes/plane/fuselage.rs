//! The fuselage loft and the bubble canopy: the six stations of today's builder
//! (`open_model_plane::build`), drawn with stunt-gen shapes from the same rings.

use stunt_core::world::{
    Fuselage, PlacedCanopy, PlacedDome, RING_SIDES, Ramp, Ring, fuselage_rings,
};

use crate::model::{Look, Model};
use crate::prelude::*;
use crate::solid::{Caps, SideShading};

use super::paint;
use super::surfaces::box_model;

/// Stations along a four-ring nacelle or canopy, back to front.
const FOUR_STATIONS: [f32; 4] = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];

/// Pieces each curved end of the fuselage is cut into.
const END_PIECES: u8 = 3;

/// Today's six rings with the tail and nose ends rounded: each end is a quadratic through its
/// three stations, so it keeps their places and sizes, and never grows past the widest of them.
#[must_use]
pub(super) fn rings(f: &Fuselage) -> Vec<Ring> {
    let base = fuselage_rings(f);
    let &[r0, r1, r2, r3, r4, r5] = base.as_slice() else {
        return base;
    };
    let end = |a: Ring, mid: Ring, c: Ring| -> Vec<Ring> {
        // The control point that puts the curve through `mid` halfway, its sizes held to the
        // ends' greatest.
        let control = [0, 2, 3].map(|i| {
            let v = 2.0 * mid[i] - f32::midpoint(a[i], c[i]);
            if i == 0 {
                v
            } else {
                v.clamp(0.0, a[i].max(c[i]))
            }
        });
        quadratic(
            [[a[0], a[2], a[3]], control, [c[0], c[2], c[3]]],
            END_PIECES,
        )
        .into_iter()
        .map(|p| {
            let [z, rx, ry] = p.position;
            [z, a[1], rx, ry]
        })
        .collect()
    };
    let mut out = end(r0, r1, r2);
    out.extend(end(r3, r4, r5));
    out
}

/// The corners of `ring` about `centre_x` (a unit-box share), in `b`'s metres.
#[must_use]
pub(super) fn ring_points(ring: Ring, b: Box3, centre_x: f32) -> Vec<[f32; 3]> {
    let [z, y, rx, ry] = ring;
    (0..RING_SIDES)
        .map(|i| {
            #[expect(clippy::cast_precision_loss, reason = "i and RING_SIDES are below 8")]
            let a = core::f32::consts::TAU * i as f32 / RING_SIDES as f32;
            b.point_at([centre_x + rx * a.cos(), y + ry * a.sin(), z])
        })
        .collect()
}

/// The fuselage: a smooth Gouraud loft through `f`'s rings, its tail cap dark as today.
#[must_use]
pub(super) fn fuselage_model(f: &Fuselage, b: Box3) -> Model {
    let rings: Vec<Vec<[f32; 3]>> = rings(f)
        .into_iter()
        .map(|ring| ring_points(ring, b, 0.5))
        .collect();
    let solid = Solid::loft(&rings, Caps::Both, SideShading::Smooth).unwrap_or_default();
    let tail_z = rings
        .first()
        .and_then(|ring| ring.first())
        .map_or(0.0, |p| p[2]);
    let (main, tail) = (paint(f.paint), paint(Ramp::Black));
    let colours = solid
        .faces
        .iter()
        .map(|&face| {
            let on_tail = solid
                .corners(face)
                .iter()
                .all(|c| (c[2] - tail_z).abs() < 1e-4);
            if on_tail { tail } else { main }
        })
        .map(|c| c.0)
        .collect();
    let mut model = Model::new();
    model.add_painted(solid, colours, Look::Gouraud);
    model
}

/// The bubble canopy: a four-ring loft over the fuselage, glass-sheened as today.
#[must_use]
pub(super) fn canopy_model(f: &Fuselage, c: &PlacedCanopy, b: Box3) -> Model {
    let centre = f.y + f.half_height * 0.85;
    let rings: Vec<Vec<[f32; 3]>> = FOUR_STATIONS
        .into_iter()
        .zip([
            [0.0, 0.0],
            [f.half_width * 0.5, f.half_height * 0.5],
            [f.half_width * 0.45, f.half_height * 0.45],
            [0.0, 0.0],
        ])
        .map(|(t, [rx, ry])| ring_points([c.z[0] + (c.z[1] - c.z[0]) * t, centre, rx, ry], b, 0.5))
        .collect();
    let solid = Solid::loft(&rings, Caps::Both, SideShading::Smooth).unwrap_or_default();
    let mut model = Model::new();
    model.add(solid, swatch::GLASS, Look::Gouraud);
    // Only the canopy is in this child, so the sheen lands on nothing else.
    model.sheen(Sheen::Glass, |rgb| rgb == swatch::GLASS.0);
    model
}

/// The radar dome: a lens-shaped disc revolved about `y`, and a pylon from the fuselage's
/// top up to it, as today. `radius` is a share of the box's depth.
#[must_use]
pub(super) fn dome_model(f: &Fuselage, d: &PlacedDome, b: Box3) -> Model {
    let [cx, cy, cz] = b.point_at([0.5, d.y, d.z]);
    let r = d.radius * b.length();
    let t = d.thickness * b.height();
    let round = Round {
        axis: Axis::Y,
        centre: [cx, cy, cz],
        radii: [r, r],
        sides: 12,
        turn: 0.0,
    };
    let stations = [[-t, 0.0], [0.0, 1.0], [t, 0.0]];
    let mut model = Model::new();
    if let Ok(solid) = Solid::revolve(round, &stations, Caps::Both, SideShading::Faceted) {
        model.add(solid, paint(d.paint), Look::Gouraud);
    }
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
        model.push(box_model(b, lo, hi, paint(d.paint), Look::Flat));
    }
    model
}
