use super::glb::Paint;
use super::rows::{CompositePlacement, CompositeRow};
use crate::LoadError;
use std::collections::HashMap;
use stunt_core::world::OpenModelMesh;

/// `composite`'s placements, each of `load`'s mesh fitted into its box and merged into one mesh.
/// Jointed inputs are rejected before fitting can strip their joints, and inputs with decals
/// before the merge can drop them.
pub(super) fn compose_placements(
    composite: &CompositeRow,
    mut load: impl FnMut(&CompositePlacement) -> Result<OpenModelMesh, LoadError>,
    snap: &[(u8, u8, u8); 256],
) -> Result<OpenModelMesh, LoadError> {
    let mut placed = Vec::new();
    for placement in &composite.placements {
        let mesh = load(placement)?;
        reject_unmergeable(&mesh)?;
        if mesh.exact_bounds {
            // The merged composite is stretched to its prop by its bounds, which a mesh short of
            // its placement box would shift.
            return Err(LoadError::message(format!(
                "composite {:?}: {} keeps its own size, so it cannot fill its placement",
                composite.name, placement.model
            )));
        }
        let mesh = mesh.fitted(placement.min, placement.max);
        let all = (0..mesh.triangles.len()).collect();
        placed.push((mesh, all));
    }
    merge(&placed, snap)
}

/// Rejects a mesh input with joints or decals, which a fit or merge would discard.
fn reject_unmergeable(mesh: &OpenModelMesh) -> Result<(), LoadError> {
    let lost = if !mesh.joints.is_empty() {
        "jointed mesh"
    } else if mesh.decals > 0 {
        "mesh with decals"
    } else {
        return Ok(());
    };
    Err(LoadError::message(format!(
        "cannot merge a {lost} into a compound model"
    )))
}

/// The listed triangles of each mesh in `parts` as one mesh with their materials; corner colours and normals are kept
/// when any part has them, a part without them taking its palette colour and its facet normal.
/// Inputs with joints or decals are rejected rather than silently stripped of them.
pub(super) fn merge(
    parts: &[(OpenModelMesh, Vec<usize>)],
    snap: &[(u8, u8, u8); 256],
) -> Result<OpenModelMesh, LoadError> {
    for (mesh, _) in parts {
        reject_unmergeable(mesh)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prop_assets::tests::{
        MAX_STRETCH, committed_packs, extent, load_glb_path, mesh_extent,
    };
    use stunt_core::contracts::{EmissiveMaterial, MODE_13H_PALETTE};

    #[test]
    fn paved_road_pieces_have_no_kerb_above_the_asphalt() {
        let root = crate::test_support::workspace_root();
        let mesh = load_glb_path(
            &root.join("assets/packs/kenney/City Kit - Roads/Models/GLB format/road-straight.glb"),
            &MODE_13H_PALETTE,
            None,
            None,
            None,
        )
        .expect("road loads");
        assert!(
            mesh.triangles
                .iter()
                .any(|(t, _)| t.iter().any(|c| c[1] > ASPHALT_Y + 1e-4))
        );
        let paved = pave_kerbs(mesh);
        assert!(
            paved
                .triangles
                .iter()
                .all(|(t, _)| t.iter().all(|c| c[1] <= ASPHALT_Y + 1e-4))
        );
        // The sidewalk band at the tile's edge (`z` past 0.4) now wears the asphalt's colour.
        let edge: Vec<u8> = paved
            .triangles
            .iter()
            .filter(|(t, _)| {
                (t[0][2] + t[1][2] + t[2][2]) / 3.0 > 0.41
                    && t.iter().all(|c| (c[1] - ASPHALT_Y).abs() < 1e-4)
            })
            .map(|&(_, colour)| colour)
            .collect();
        let middle: Vec<u8> = paved
            .triangles
            .iter()
            .filter(|(t, _)| {
                ((t[0][2] + t[1][2] + t[2][2]) / 3.0).abs() < 0.39
                    && t.iter().all(|c| (c[1] - ASPHALT_Y).abs() < 1e-4)
            })
            .map(|&(_, colour)| colour)
            .collect();
        assert!(
            !edge.is_empty() && edge.iter().all(|c| middle.contains(c)),
            "{edge:?} {middle:?}"
        );
    }

    /// Two placements placed side by side give one mesh over the union of their boxes.
    #[test]
    fn a_composite_fills_the_union_of_its_placement_boxes() {
        let unit = |c: u8| {
            let tri = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]];
            OpenModelMesh {
                triangles: vec![(tri, c)],
                ..OpenModelMesh::default()
            }
        };
        let composite: CompositeRow = toml::from_str(
            "name = \"pair\"\nplacements = [\
             { model = \"a\", min = [0, 0, 0], max = [1, 1, 1] },\
             { model = \"b\", min = [1, 0, 0], max = [2, 2, 1] }]\n",
        )
        .expect("composite parses");
        let mesh = compose_placements(
            &composite,
            |placement| Ok(unit(if placement.model == "a" { 1 } else { 2 })),
            &MODE_13H_PALETTE,
        )
        .expect("composes");
        assert_eq!(mesh.triangles.len(), 2);
        let size = mesh_extent(&mesh);
        for (got, want) in size.iter().zip([2.0, 2.0, 1.0]) {
            assert!((got - want).abs() < 1e-4, "{size:?}");
        }
    }

    /// A composite is stretched by its bounds, which a model short of its placement would shift.
    #[test]
    fn compose_placements_rejects_an_exact_placement() {
        let composite: CompositeRow = toml::from_str(
            "name = \"one\"\nplacements = [{ model = \"a\", min = [0, 0, 0], max = [1, 1, 1] }]\n",
        )
        .expect("composite parses");
        let err = compose_placements(
            &composite,
            |_| {
                Ok(OpenModelMesh {
                    triangles: vec![([[0.0; 3], [0.5, 0.0, 0.0], [0.0, 0.5, 0.5]], 1)],
                    exact_bounds: true,
                    ..OpenModelMesh::default()
                })
            },
            &MODE_13H_PALETTE,
        )
        .expect_err("exact placement rejected");
        assert!(err.to_string().contains("keeps its own size"), "{err}");
    }

    /// A placement is fitted to its own box, so it must not be distorted past the guard inside it.
    #[test]
    fn every_composite_placement_fits_its_box_within_the_guard() {
        let root = crate::test_support::workspace_root();
        let packs = committed_packs();
        let sorted = |d: [f32; 3]| [d[0].max(d[2]), d[1], d[0].min(d[2])];
        for composite in packs.iter().flat_map(|(_, pack)| &pack.composite) {
            for placement in &composite.placements {
                let mesh = load_glb_path(
                    &root.join("assets/packs").join(&placement.model),
                    &MODE_13H_PALETTE,
                    None,
                    None,
                    None,
                )
                .expect(&placement.model);
                let mut own = sorted(mesh_extent(&mesh));
                if placement.yaw % 2 == 1 {
                    own.swap(0, 2);
                }
                let boxed = sorted(extent(placement.min, placement.max));
                let stretch = [0, 1, 2].map(|i| boxed[i] / own[i].max(1e-6));
                let worst = stretch.iter().copied().fold(0.0f32, f32::max)
                    / stretch.iter().copied().fold(f32::INFINITY, f32::min);
                assert!(
                    worst <= MAX_STRETCH + 1e-3,
                    "{} placement {}: stretch ratio {worst}",
                    composite.name,
                    placement.model
                );
            }
        }
    }

    #[test]
    fn merge_keeps_each_triangles_material() {
        let glow = |r| EmissiveMaterial::night([r, 0, 0]);
        let tri = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let part = |first: u8, r: u8| {
            let mut mesh = OpenModelMesh {
                triangles: (first..first + 3).map(|c| (tri, c)).collect(),
                ..OpenModelMesh::default()
            };
            assert!(mesh.set_material(1, glow(r)));
            mesh
        };
        let merged = merge(
            &[(part(10, 1), vec![0, 1]), (part(20, 2), vec![2, 1, 0])],
            &MODE_13H_PALETTE,
        )
        .expect("merges");
        let lit: Vec<_> = merged
            .triangles
            .iter()
            .enumerate()
            .map(|(i, &(_, c))| {
                let slot = usize::from(merged.material_slot(i));
                (
                    c,
                    merged
                        .materials
                        .slots()
                        .nth(slot)
                        .copied()
                        .filter(|_| slot != 0),
                )
            })
            .collect();
        assert_eq!(
            lit,
            [
                (10, None),
                (11, Some(glow(1))),
                (22, None),
                (21, Some(glow(2))),
                (20, None)
            ]
        );
    }

    #[test]
    fn merge_rejects_jointed_meshes() {
        let jointed = OpenModelMesh {
            triangles: vec![([[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 1)],
            joints: vec![stunt_core::world::MeshJoint {
                triangles: 0..1,
                pivot: [0.0; 3],
                axis: [0.0, 1.0, 0.0],
                operand: 0x10,
            }],
            ..OpenModelMesh::default()
        };
        let all = (0..jointed.triangles.len()).collect();
        let err = merge(&[(jointed, all)], &MODE_13H_PALETTE).expect_err("jointed rejected");
        assert!(err.to_string().contains("jointed"), "{err}");
    }

    #[test]
    fn merge_rejects_a_mesh_with_decals() {
        let decalled = OpenModelMesh {
            triangles: vec![([[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 1); 2],
            decals: 1,
            under_decals: vec![0],
            ..OpenModelMesh::default()
        };
        let err = merge(&[(decalled, vec![0, 1])], &MODE_13H_PALETTE).expect_err("decals rejected");
        assert!(err.to_string().contains("decals"), "{err}");
    }

    /// A jointed composite placement is rejected before `.fitted()` strips its joints.
    #[test]
    fn compose_placements_rejects_jointed_placements_before_fitting() {
        let composite: CompositeRow = toml::from_str(
            "name = \"one\"\nplacements = [{ model = \"a\", min = [0, 0, 0], max = [1, 1, 1] }]\n",
        )
        .expect("composite parses");
        let err = compose_placements(
            &composite,
            |_| {
                Ok(OpenModelMesh {
                    triangles: vec![([[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 1)],
                    joints: vec![stunt_core::world::MeshJoint {
                        triangles: 0..1,
                        pivot: [0.0; 3],
                        axis: [0.0, 1.0, 0.0],
                        operand: 0x10,
                    }],
                    ..OpenModelMesh::default()
                })
            },
            &MODE_13H_PALETTE,
        )
        .expect_err("jointed placement rejected");
        assert!(err.to_string().contains("jointed"), "{err}");
    }
}
