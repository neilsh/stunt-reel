//! Jittered faceted rocks lofted from a plan outline to one summit.

use crate::prelude::*;
use crate::solid::{SideShading, dot, facet};

/// A rock over a plan outline, rising to one summit.
///
/// Plan points are `[p, q]` shares of a box: `p` runs left to right on a sheet's top view and
/// `q` bottom to top, so `x = 1 - p` and `z = q`. Heights are shares of the box height.
#[derive(Clone, Copy, Debug)]
pub struct Rock<'a> {
    /// The convex plan outline, in order, 4 to 9 corners.
    pub outline: &'a [[f32; 2]],
    /// The plan position of the summit.
    pub peak: [f32; 2],
    /// The summit height share.
    pub height: f32,
    /// The ground height share (usually 0.0).
    pub foot: f32,
}

/// The faceted rock of `r` in the box `b`, jittered by `rng`; empty when it cannot be lofted.
///
/// Corners move only inward toward the peak, so the rock never leaves the outline or passes
/// `height`. The foot ring is never jittered, so the rock keeps to its tile sides.
#[must_use]
pub fn rock(b: Box3, r: &Rock<'_>, rng: &mut Rng) -> Solid {
    let [peak_p, peak_q] = r.peak;
    let at = |[p, q]: [f32; 2], y: f32| b.point_at([1.0 - p, y, q]);
    let toward = |[p, q]: [f32; 2], t: f32| [p + (peak_p - p) * t, q + (peak_q - q) * t];
    let span = r.height - r.foot;
    let ring = |move_share: (f32, f32), height_share: (f32, f32), rng: &mut Rng| {
        r.outline
            .iter()
            .map(|&corner| {
                let t = rng.range(move_share.0, move_share.1);
                let s = rng.range(height_share.0, height_share.1);
                at(toward(corner, t), r.foot + span * s)
            })
            .collect::<Vec<_>>()
    };
    let rings = vec![
        r.outline
            .iter()
            .map(|&corner| at(corner, r.foot))
            .collect::<Vec<_>>(),
        ring((0.08, 0.22), (0.3, 0.5), rng),
        ring((0.42, 0.65), (0.65, 0.92), rng),
        vec![at(r.peak, r.height); r.outline.len()],
    ];
    Solid::loft(&rings, Caps::Start, SideShading::Faceted).unwrap_or_default()
}

/// A closed flat-topped rock lofted from `foot` toward `top`.
///
/// Unless `flat`, the midpoint of every outline edge is an extra corner (the foot ring keeps
/// the outline's straight sides exactly), each top corner gets its own height share, and a
/// centre pole above the centroid closes the top in uneven facets, so no large level face is
/// left. A `flat` slab keeps the level top ring. Corners move inward toward the outline's
/// centroid by a share drawn per corner from `0.0..inset`. Empty when it cannot be lofted.
/// Plan points read as in [`Rock`].
#[must_use]
pub fn slab(
    b: Box3,
    outline: &[[f32; 2]],
    foot: f32,
    top: f32,
    inset: f32,
    flat: bool,
    rng: &mut Rng,
) -> Solid {
    let at = |[p, q]: [f32; 2], y: f32| b.point_at([1.0 - p, y, q]);
    let n = outline.len().max(1) as f32;
    let centroid = outline
        .iter()
        .fold([0.0; 2], |sum, &[p, q]| [sum[0] + p / n, sum[1] + q / n]);
    let [centroid_p, centroid_q] = centroid;
    let toward = |[p, q]: [f32; 2], t: f32| [p + (centroid_p - p) * t, q + (centroid_q - q) * t];
    if flat {
        let rings = vec![
            outline
                .iter()
                .map(|&corner| at(corner, foot))
                .collect::<Vec<_>>(),
            outline
                .iter()
                .map(|&corner| at(toward(corner, rng.range(0.0, inset)), top))
                .collect::<Vec<_>>(),
        ];
        return Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default();
    }
    let mut corners = Vec::with_capacity(outline.len() * 2);
    for (&corner, &next) in outline
        .iter()
        .zip(outline.iter().skip(1).chain(outline.first()))
    {
        corners.push(corner);
        corners.push([
            f32::midpoint(corner[0], next[0]),
            f32::midpoint(corner[1], next[1]),
        ]);
    }
    let span = top - foot;
    let top_ring: Vec<[f32; 3]> = corners
        .iter()
        .map(|&corner| {
            let t = rng.range(0.0, inset);
            let s = rng.range(0.55, 1.0);
            at(toward(corner, t), foot + span * s)
        })
        .collect();
    let centre = foot + span * rng.range(0.8, 1.15);
    let rings = vec![
        corners
            .iter()
            .map(|&corner| at(corner, foot))
            .collect::<Vec<_>>(),
        top_ring,
        vec![at(centroid, centre); corners.len()],
    ];
    let mut solid = Solid::loft(&rings, Caps::Start, SideShading::Faceted).unwrap_or_default();
    // The bottom fan's triangles at corner 0 are collinear in exact arithmetic (each joins
    // the corner to a neighbouring midpoint); drop the slivers f32 leaves at large boxes.
    let span2: f32 = b.size().iter().map(|s| s * s).sum();
    let min_area2 = span2 * span2 * 1e-9;
    let keep: Vec<bool> = solid
        .faces
        .iter()
        .map(|face| {
            let n = facet(solid.corners(*face));
            dot(n, n) > min_area2
        })
        .collect();
    solid.faces = solid
        .faces
        .iter()
        .zip(keep)
        .filter_map(|(&face, keep)| keep.then_some(face))
        .collect();
    solid
}

/// One colour per face of `solid`, each drawn from a darker, the base and a lighter shade of
/// `base` by `rng`.
#[must_use]
pub fn tones(solid: &Solid, base: Colour, rng: &mut Rng) -> Vec<[u8; 3]> {
    let shades = [base.darker(0.16).0, base.0, base.lighter(0.10).0];
    solid
        .faces
        .iter()
        .map(|_| match rng.next_u32() % 3 {
            0 => shades[0],
            1 => shades[1],
            _ => shades[2],
        })
        .collect()
}
