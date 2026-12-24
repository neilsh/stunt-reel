use super::glb::Paint;
use super::rows::{CompositePlacement, CompositeRow};
use crate::LoadError;
use std::collections::HashMap;
use stunt_core::world::{OpenModelMesh, PropOpenModel, building_masses};

/// `composite`'s placements, each of `load`'s mesh fitted into its box and merged into one mesh.
/// Jointed inputs are rejected before fitting can strip their joints.
pub(super) fn compose_placements(
    composite: &CompositeRow,
    mut load: impl FnMut(&CompositePlacement) -> Result<OpenModelMesh, LoadError>,
    snap: &[(u8, u8, u8); 256],
) -> Result<OpenModelMesh, LoadError> {
    let mut placed = Vec::new();
    for placement in &composite.placements {
        let mesh = load(placement)?;
        reject_jointed(&mesh)?;
        let mesh = mesh.fitted(placement.min, placement.max);
        let all = (0..mesh.triangles.len()).collect();
        placed.push((mesh, all));
    }
    merge(&placed, snap)
}

/// Rejects a jointed mesh input before a fit or merge discards its joints.
fn reject_jointed(mesh: &OpenModelMesh) -> Result<(), LoadError> {
    if mesh.joints.is_empty() {
        Ok(())
    } else {
        Err(LoadError::message(
            "cannot merge a jointed mesh into a compound model",
        ))
    }
}

/// The shortest piece of a generator mesh that counts as a building mass, in metres.
pub(super) const MIN_MASS_HEIGHT: f32 = 1.0;

/// How much worse than the best fit a model may fit a mass and still be picked, as a ratio.
const NEAR_BEST: f32 = 1.15;

/// The box from `lo` to `hi`'s size on each axis.
pub(super) fn extent([lx, ly, lz]: [f32; 3], [hx, hy, hz]: [f32; 3]) -> [f32; 3] {
    [hx - lx, hy - ly, hz - lz]
}

/// `model`'s bounding box size on each axis, each at least a micrometre so a ratio of it stays finite.
fn model_extent(model: &OpenModelMesh) -> [f32; 3] {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for corner in model.triangles.iter().flat_map(|(t, _)| t.iter()) {
        for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(corner) {
            *l = l.min(*v);
            *h = h.max(*v);
        }
    }
    extent(lo, hi).map(|d| d.max(1e-6))
}

/// How far a model of extent `own` ([`model_extent`]) is in proportion from a box of `size`: its
/// largest over its smallest stretch, horizontal sides compared longest to longest.
fn stretch_ratio(own: [f32; 3], size: [f32; 3]) -> f32 {
    let sorted = |[x, y, z]: [f32; 3]| [x.max(z), y, x.min(z)];
    let ([ox, oy, oz], [sx, sy, sz]) = (sorted(own), sorted(size));
    let stretch = [sx / ox, sy / oy, sz / oz];
    stretch.iter().copied().fold(0.0f32, f32::max)
        / stretch.iter().copied().fold(f32::INFINITY, f32::min)
}

/// `p`'s `generator` mesh with each building mass ([`building_masses`]) cut into lots
/// ([`lot_grid`]), each drawn as one of `models`: the best fit, or one within [`NEAR_BEST`] of it
/// picked by the prop id and the lot's place. The ground and other pieces stay. The result is in
/// `p`'s box, so it draws unstretched.
pub(super) fn compose_masses(
    p: &PropOpenModel,
    generator: &OpenModelMesh,
    models: &[OpenModelMesh],
    max_lots: u8,
    snap: &[(u8, u8, u8); 256],
) -> Result<OpenModelMesh, LoadError> {
    reject_jointed(generator)?;
    for model in models {
        reject_jointed(model)?;
    }
    let ground = generator.fitted(p.min, p.max);
    let split = building_masses(&ground, MIN_MASS_HEIGHT);
    let mut parts: Vec<(OpenModelMesh, Vec<usize>)> = vec![(ground, split.keep)];
    // Each model's extent once: the lot search below compares every model with every lot size.
    let extents: Vec<[f32; 3]> = models.iter().map(model_extent).collect();
    let best_fit = |size: [f32; 3]| {
        extents
            .iter()
            .map(|&own| stretch_ratio(own, size))
            .fold(f32::INFINITY, f32::min)
    };
    let mut cell_index = 0usize;
    for (lo, hi) in &split.masses {
        let [nx, nz] = lot_grid(*lo, *hi, max_lots, best_fit);
        let step = [
            (hi[0] - lo[0]) / f32::from(nx),
            (hi[2] - lo[2]) / f32::from(nz),
        ];
        for i in 0..nx {
            for j in 0..nz {
                let cell_lo = [
                    step[0].mul_add(f32::from(i), lo[0]),
                    lo[1],
                    step[1].mul_add(f32::from(j), lo[2]),
                ];
                let cell_hi = [cell_lo[0] + step[0], hi[1], cell_lo[2] + step[1]];
                let size = [step[0], hi[1] - lo[1], step[1]];
                let ratios: Vec<f32> = extents
                    .iter()
                    .map(|&own| stretch_ratio(own, size))
                    .collect();
                let best = ratios.iter().copied().fold(f32::INFINITY, f32::min);
                let near: Vec<usize> = (0..models.len())
                    .filter(|&m| ratios.get(m).is_some_and(|&r| r <= best * NEAR_BEST))
                    .collect();
                let pick = usize::from(p.id)
                    .wrapping_mul(31)
                    .wrapping_add(cell_index)
                    .checked_rem(near.len())
                    .unwrap_or(0);
                cell_index = cell_index.wrapping_add(1);
                let Some(model) = near.get(pick).and_then(|&m| models.get(m)) else {
                    continue;
                };
                let placed = model.fitted(cell_lo, cell_hi);
                let all = (0..placed.triangles.len()).collect();
                parts.push((placed, all));
            }
        }
    }
    merge(&parts, snap)
}

/// Most lots a mass is cut into along `x` and along `z`, unless its row sets `lots`.
pub(super) const MAX_LOTS: u8 = 4;

/// How much worse a fit may be per extra lot and still be chosen over fewer, larger lots.
const LOT_COST: f32 = 0.04;

/// How many lots, at most `max_lots`, along `x` and `z` the mass from `lo` to `hi` is cut into, so
/// that each takes a model whose proportions fit (`best_fit`, a lot's best stretch ratio), more
/// lots costing a little.
fn lot_grid(
    lo: [f32; 3],
    hi: [f32; 3],
    max_lots: u8,
    best_fit: impl Fn([f32; 3]) -> f32,
) -> [u8; 2] {
    let [width, height, depth] = extent(lo, hi);
    let mut choice = ([1, 1], f32::INFINITY);
    for nx in 1..=max_lots.max(1) {
        for nz in 1..=max_lots.max(1) {
            let lots = f32::from(nx) * f32::from(nz);
            let fit = best_fit([width / f32::from(nx), height, depth / f32::from(nz)]);
            let score = fit * LOT_COST.mul_add(lots - 1.0, 1.0);
            if score < choice.1 {
                choice = ([nx, nz], score);
            }
        }
    }
    choice.0
}

/// The listed triangles of each mesh in `parts` as one mesh with their materials; corner colours and normals are kept
/// when any part has them, a part without them taking its palette colour and its facet normal.
/// Jointed inputs are rejected rather than silently stripped of their joints.
pub(super) fn merge(
    parts: &[(OpenModelMesh, Vec<usize>)],
    snap: &[(u8, u8, u8); 256],
) -> Result<OpenModelMesh, LoadError> {
    for (mesh, _) in parts {
        reject_jointed(mesh)?;
    }
    let colours = parts.iter().any(|(m, _)| !m.corner_colours.is_empty());
    let normals = parts.iter().any(|(m, _)| !m.corner_normals.is_empty());
    let mut out = OpenModelMesh::default();
    for (mesh, keep) in parts {
        let slots = out.materials.absorb(&mesh.materials);
        let mut smooth = mesh.smooth.iter().peekable();
        for &index in keep {
            let Some(&(tri, paint)) = mesh.triangles.get(index) else {
                continue;
            };
            while smooth.next_if(|s| s.triangle < index).is_some() {}
            if let Some(s) = smooth.next_if(|s| s.triangle == index) {
                out.smooth.push(stunt_core::world::SmoothTriangle {
                    triangle: out.triangles.len(),
                    ..*s
                });
            }
            if colours {
                let (r, g, b) = snap.get(usize::from(paint)).copied().unwrap_or_default();
                out.corner_colours.push(
                    mesh.corner_colours
                        .get(index)
                        .copied()
                        .unwrap_or([[r, g, b]; 3]),
                );
            }
            if normals {
                let face = facet_normal(tri);
                out.corner_normals
                    .push(mesh.corner_normals.get(index).copied().unwrap_or([face; 3]));
            }
            let slot = slots.slot(mesh.material_slot(index));
            if slot != 0 {
                out.material_of.resize(out.triangles.len(), 0);
                out.material_of.push(slot);
            }
            out.triangles.push((tri, paint));
        }
    }
    Ok(out)
}

/// The unit normal of `tri`, wound as its corners run.
fn facet_normal([a, b, c]: [[f32; 3]; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1].mul_add(v[2], -(u[2] * v[1])),
        u[2].mul_add(v[0], -(u[0] * v[2])),
        u[0].mul_add(v[1], -(u[1] * v[0])),
    ];
    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
    n.map(|x| x / length)
}

/// A Kenney road tile's asphalt height; its kerbs and sidewalks rise above it.
pub(super) const ASPHALT_Y: f32 = 0.01;

/// `mesh` with its kerbs and sidewalks lowered to the asphalt and painted as it, so the road
/// runs the tile's full width with no kerb (Neil, #1880): the asphalt's colour is the commonest
/// among the triangles lying flat at [`ASPHALT_Y`].
pub(super) fn pave_kerbs(mut mesh: OpenModelMesh) -> OpenModelMesh {
    let flat = |t: &[[f32; 3]; 3]| t.iter().all(|c| (c[1] - ASPHALT_Y).abs() < 1e-4);
    let mut counts: HashMap<Paint, usize> = HashMap::new();
    for (index, (t, colour)) in mesh.triangles.iter().enumerate() {
        if flat(t) {
            let corner = mesh.corner_colours.get(index).copied();
            *counts.entry((*colour, corner)).or_default() += 1;
        }
    }
    let Some(((asphalt, asphalt_rgb), _)) = counts.into_iter().max_by_key(|&(key, n)| (n, key))
    else {
        return mesh;
    };
    for (index, (t, colour)) in mesh.triangles.iter_mut().enumerate() {
        if t.iter().any(|c| c[1] > ASPHALT_Y + 1e-4) {
            for c in t.iter_mut() {
                c[1] = c[1].min(ASPHALT_Y);
            }
            *colour = asphalt;
            if let (Some(slot), Some(rgb)) = (mesh.corner_colours.get_mut(index), asphalt_rgb) {
                *slot = rgb;
            }
            if let Some(normals) = mesh.corner_normals.get_mut(index) {
                *normals = [[0.0, 1.0, 0.0]; 3];
            }
        }
    }
    mesh
}
