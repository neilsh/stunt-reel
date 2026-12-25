//! Plain stand-ins drawn from afar in place of nearer models.

use crate::prelude::*;
use crate::solid::{SideShading, taper_box};

use super::{add, part};

/// Four small ball plinths at the corners of `b`.
pub(super) fn four_legs(b: Box3, budget: &mut Budget, m: &mut Model) {
    let corners = [[0.0, 0.0], [0.8, 0.0], [0.0, 0.8], [0.8, 0.8]];
    // A square ring of half-width `half` (shares) about the share centre at height share `y`.
    let ring = |cx: f32, cz: f32, y: f32, half: f32| -> Vec<[f32; 3]> {
        [
            [cx - half, y, cz - half],
            [cx + half, y, cz - half],
            [cx + half, y, cz + half],
            [cx - half, y, cz + half],
        ]
        .iter()
        .map(|&p| b.point_at(p))
        .collect()
    };
    // 1. The four pillars first, so a short budget still stands at every corner.
    for &[x, z] in &corners {
        if let Some(piece) = part(b, [x, 0.0, z], [x + 0.2, 0.66, z + 0.2]) {
            add(
                m,
                budget,
                taper_box([0.25; 4], true).fit_box(piece),
                swatch::GREY,
            );
        }
    }
    // 2. The four finials, widening then pointed, reaching the top of the box.
    for &[x, z] in &corners {
        let (cx, cz) = (x + 0.1, z + 0.1);
        let rings = [
            ring(cx, cz, 0.76, 0.05),
            ring(cx, cz, 0.88, 0.08),
            vec![b.point_at([cx, 1.0, cz]); 4],
        ];
        if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            add(m, budget, solid, swatch::GREY.lighter(0.15));
        }
    }
    // 3. The four flared collars between pillar and finial.
    for &[x, z] in &corners {
        let (cx, cz) = (x + 0.1, z + 0.1);
        let rings = [ring(cx, cz, 0.66, 0.05), ring(cx, cz, 0.76, 0.1)];
        if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            add(m, budget, solid, swatch::OLIVE_DRAB);
        }
    }
}

/// A bare octagonal roof filling `b`.
pub(super) fn hip_roof(b: Box3, budget: &mut Budget, m: &mut Model) {
    // Cut corners of a regular octagon in the unit square, flat sides on the box faces.
    let c = 1.0 / (2.0 + core::f32::consts::SQRT_2);
    let corners = [
        [0.0, c],
        [c, 0.0],
        [1.0 - c, 0.0],
        [1.0, c],
        [1.0, 1.0 - c],
        [1.0 - c, 1.0],
        [c, 1.0],
        [0.0, 1.0 - c],
    ];
    let ring_at = |y: f32| -> Vec<[f32; 3]> {
        corners
            .iter()
            .map(|&[x, z]| b.point_at([x, y, z]))
            .collect()
    };
    // 1. The octagonal cone from its eave to the apex, closed underneath.
    let apex = b.point_at([0.5, 1.0, 0.5]);
    let cone_rings = [ring_at(0.08), vec![apex; 8]];
    if let Ok(solid) = Solid::loft(&cone_rings, Caps::Both, SideShading::Faceted) {
        add(m, budget, solid, swatch::DARK_WOOD);
    }
    // 2. The thin fascia band under the cone.
    let fascia_rings = [ring_at(0.0), ring_at(0.08)];
    if let Ok(solid) = Solid::loft(&fascia_rings, Caps::Both, SideShading::Faceted) {
        add(m, budget, solid, swatch::DARK_WOOD.darker(0.25));
    }
}
