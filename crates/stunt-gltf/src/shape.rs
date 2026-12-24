//! Shape-to-glTF mapping: one shared vertex buffer, one glTF node per [`SodNode`].
//!
//! The model's vertex buffer is written once as `POSITION`, `NORMAL` and `COLOR_0`
//! accessors (`[I1]` metres unchanged, `[I3]` palette colours). Each
//! [`NodeKind::Mesh`] node becomes a glTF mesh whose single primitive reads its slice of
//! the consolidated index buffer. Indices in the IR are global into the vertex buffer (the
//! tessellator's per-batch weld map stores `ir.vertices.len()` positions), so they are
//! written unchanged and `vertex_offset` is not added.
//!
//! A slice's screen-space lines (`VERTEX_FLAG_LINE` quads, which have no world width) become
//! a second primitive in `LINES` mode, one segment per quad, and leave the triangle primitive.
//! A line vertex carries the vector to its segment's other end in `normal`; it is exported
//! with that vector's direction, since glTF requires a unit `NORMAL`.
//! A dot (`OP_DOT`) is a line quad whose corners all have a zero `normal`, the shader's test
//! for a dot; it becomes a one-index `POINTS` primitive, so a viewer draws it as a point (#1688).
//! A disc's rim vertex (`VERTEX_FLAG_DISC`) carries the vector to its centre in `normal`; it
//! is exported with its triangle's front normal instead, and the renderer's lens squeeze is
//! not applied.
//! A sphere (`VERTEX_FLAG_SPHERE`), which the renderer draws as a screen disc from four
//! corner markers, is exported as an icosahedron of its centre and radius on vertices
//! appended after the model's; its corners are left unreferenced. An `OP_BLOCK`
//! (`VERTEX_FLAG_BLOCK`), which the renderer draws as a screen square, is exported as an
//! axis-aligned cube of half-side `size` about its centre, the same way.
//!
//! `[I5]`: decal slices own their vertices (a fresh weld map per batch) and lie in their
//! base's plane. glTF has no depth bias or draw order, so the exporter alone lifts each decal
//! vertex [`EPSILON_DISPLACEMENT`] along its triangle's front normal (the side that winds
//! clockwise, opposite the edge cross product). A decal slice's screen line is lifted along
//! the front of a decal triangle whose plane holds it, found among all the model's decal
//! slices, since one slice can hold decals in several planes (#1323).

use std::collections::HashSet;

use serde_json::{Value, json};
use stunt_core::contracts::{
    NodeId, NodeKind, ShapeMesh, SodModelIr, SodNode, SodVertex, VERTEX_FLAG_DISC,
    VERTEX_FLAG_LINE, VERTEX_FLAG_LINE_END, VERTEX_FLAG_LINE_SIDE, VisibilityCondition,
    get_palette_rgb_float, is_block_corner, is_sphere_corner,
};
use stunt_core::sod::EPSILON_DISPLACEMENT;

use crate::GltfError;
use crate::glb::{
    AccessorKind, AccessorSpec, COMPONENT_FLOAT, COMPONENT_UNSIGNED_INT, GlbBuilder,
    TARGET_ARRAY_BUFFER, TARGET_ELEMENT_ARRAY_BUFFER, num_array, object,
};

/// glTF mesh index for each node of a model, `None` for nodes that draw nothing.
#[derive(Debug)]
pub(crate) struct ShapeAssets {
    mesh_of_node: Vec<Option<usize>>,
}

/// Exports one model as a `.glb`.
///
/// The scene's roots are the model's root nodes; every [`SodNode`] becomes a glTF node with its
/// `local_matrix`, and its visibility condition goes in `extras` (recorded, not evaluated).
/// Slices and bounds are taken from the IR unchecked.
///
/// # Errors
/// - [`GltfError::EmptyModel`] if the model has no vertices or no indices.
/// - [`GltfError::InvalidNodeReference`] if a node lists a child that is not in the arena.
/// - [`GltfError::TooLarge`] if the output would not fit the 4 GiB GLB container.
pub fn export_shape(model: &SodModelIr) -> Result<Vec<u8>, GltfError> {
    if model.vertices.is_empty() || model.indices.is_empty() {
        return Err(GltfError::EmptyModel);
    }
    let mut builder = GlbBuilder::new();
    let assets = add_shape_assets(&mut builder, model)?;
    let roots = instantiate(&mut builder, model, &assets)?;
    builder.finish(&roots)
}

/// Writes `model`'s vertex/index data and meshes once; returns the node-to-mesh table.
///
/// A model without vertices yields no meshes (its nodes can still be instantiated).
///
/// # Errors
/// - [`GltfError::InvalidNodeReference`] if a mesh names a node that is not in the arena.
/// - [`GltfError::TooLarge`] if expanding spheres or blocks overflows `u32` vertex indices.
pub(crate) fn add_shape_assets(
    builder: &mut GlbBuilder,
    model: &SodModelIr,
) -> Result<ShapeAssets, GltfError> {
    let mut mesh_of_node = vec![None; model.nodes.len()];
    if model.vertices.is_empty() {
        return Ok(ShapeAssets { mesh_of_node });
    }
    let mut spheres = Vec::new();
    let lists: Vec<MeshLists> = model
        .meshes()
        .map(|mesh| {
            let split = split_lines(mesh.indices, &model.vertices);
            let (triangles, expanded) =
                expand_spheres(split.triangles, &model.vertices, &mut spheres)?;
            Ok(MeshLists {
                triangles,
                lines: split.lines,
                points: split.points,
                expanded,
            })
        })
        .collect::<Result<Vec<_>, GltfError>>()?;
    let vertex_count = model.vertices.len().saturating_add(spheres.len());
    let mut lifted = lifted_positions(model);
    lifted.extend(spheres.iter().map(|v| v.position));
    let mut normals_out = exported_normals(model);
    normals_out.extend(spheres.iter().map(|v| v.normal));
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for p in &lifted {
        for ((l, h), c) in lo.iter_mut().zip(&mut hi).zip(p) {
            *l = l.min(*c);
            *h = h.max(*c);
        }
    }

    let mut positions = Vec::with_capacity(vertex_count * 12);
    let mut normals = Vec::with_capacity(vertex_count * 12);
    let mut colors = Vec::with_capacity(vertex_count * 16);
    for ((v, lifted), normal) in model
        .vertices
        .iter()
        .chain(&spheres)
        .zip(&lifted)
        .zip(&normals_out)
    {
        for (p, n) in lifted.iter().zip(normal) {
            positions.extend_from_slice(&p.to_le_bytes());
            normals.extend_from_slice(&n.to_le_bytes());
        }
        let (r, g, b) = get_palette_rgb_float(v.palette_index);
        for c in [r, g, b, 1.0] {
            colors.extend_from_slice(&c.to_le_bytes());
        }
    }

    let vec_accessor = |builder: &mut GlbBuilder, data: &[u8], kind: AccessorKind, bounds| {
        let view = builder.add_view(data, Some(TARGET_ARRAY_BUFFER));
        builder.add_accessor(&AccessorSpec {
            view,
            byte_offset: 0,
            component_type: COMPONENT_FLOAT,
            count: vertex_count,
            kind,
            bounds,
        })
    };
    let position = vec_accessor(
        builder,
        &positions,
        AccessorKind::Vec3,
        Some((lo.to_vec(), hi.to_vec())),
    );
    let normal = vec_accessor(builder, &normals, AccessorKind::Vec3, None);
    let color = vec_accessor(builder, &colors, AccessorKind::Vec4, None);

    let index_bytes: Vec<u8> = model.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
    let index_view = builder.add_view(&index_bytes, Some(TARGET_ELEMENT_ARRAY_BUFFER));

    for (mesh, mesh_lists) in model.meshes().zip(&lists) {
        let MeshLists {
            triangles,
            lines,
            points,
            expanded,
        } = mesh_lists;
        if mesh.indices.is_empty() {
            continue;
        }
        let attributes = json!({ "POSITION": position, "NORMAL": normal, "COLOR_0": color });
        let mut primitives = Vec::new();
        if lines.is_empty() && points.is_empty() && !expanded {
            let indices = builder.add_accessor(&AccessorSpec {
                view: index_view,
                byte_offset: mesh.index_offset as usize * 4,
                component_type: COMPONENT_UNSIGNED_INT,
                count: mesh.indices.len(),
                kind: AccessorKind::Scalar,
                bounds: None,
            });
            primitives.push(json!({ "attributes": attributes, "indices": indices, "material": 0 }));
        } else {
            for (list, mode) in [
                (triangles, MODE_TRIANGLES),
                (lines, MODE_LINES),
                (points, MODE_POINTS),
            ] {
                if list.is_empty() {
                    continue;
                }
                let bytes: Vec<u8> = list.iter().flat_map(|i| i.to_le_bytes()).collect();
                let view = builder.add_view(&bytes, Some(TARGET_ELEMENT_ARRAY_BUFFER));
                let indices = builder.add_accessor(&AccessorSpec {
                    view,
                    byte_offset: 0,
                    component_type: COMPONENT_UNSIGNED_INT,
                    count: list.len(),
                    kind: AccessorKind::Scalar,
                    bounds: None,
                });
                primitives.push(json!({
                    "attributes": attributes,
                    "indices": indices,
                    "material": 0,
                    "mode": mode,
                }));
            }
        }
        let node_id = mesh.node.id.0;
        *mesh_of_node
            .get_mut(node_id as usize)
            .ok_or(GltfError::InvalidNodeReference(node_id))? = Some(builder.meshes.len());
        builder
            .meshes
            .push(json!({ "name": mesh.node.name, "primitives": primitives }));
    }
    Ok(ShapeAssets { mesh_of_node })
}

/// glTF primitive mode `POINTS`.
const MODE_POINTS: u32 = 0;
/// glTF primitive mode `LINES`.
const MODE_LINES: u32 = 1;
/// glTF primitive mode `TRIANGLES`.
const MODE_TRIANGLES: u32 = 4;

/// Each vertex's unit `NORMAL`, as glTF requires: its own, except that a [`VERTEX_FLAG_LINE`]
/// vertex, whose `normal` is the vector to its segment's other end, takes that vector's
/// direction, and a [`VERTEX_FLAG_DISC`] vertex, whose `normal` is the vector to its disc's
/// centre, takes the front normal of the first triangle using it (the side that winds
/// clockwise, opposite the edge cross product). The tessellator keeps a disc's two faces on
/// vertices of their own, so each vertex has one front. The material is unlit, so neither
/// replacement changes the look.
fn exported_normals(model: &SodModelIr) -> Vec<[f32; 3]> {
    let mut out: Vec<[f32; 3]> = model
        .vertices
        .iter()
        .map(|v| {
            if v.flags & VERTEX_FLAG_LINE == 0 {
                return v.normal;
            }
            let [x, y, z] = v.normal;
            let len = (x * x + y * y + z * z).sqrt();
            if len < 1e-12 {
                [0.0, 1.0, 0.0]
            } else {
                v.normal.map(|c| c / len)
            }
        })
        .collect();
    let mut done: Vec<bool> = model
        .vertices
        .iter()
        .map(|v| v.flags & VERTEX_FLAG_DISC == 0)
        .collect();
    for tri in model.indices.as_chunks::<3>().0 {
        if tri
            .iter()
            .all(|&i| done.get(i as usize).copied().unwrap_or(true))
        {
            continue;
        }
        let Some(n) = unit_front(tri, &model.vertices) else {
            continue;
        };
        for &i in tri {
            let i = i as usize;
            if let (Some(normal), Some(seen)) = (out.get_mut(i), done.get_mut(i))
                && !*seen
            {
                *seen = true;
                *normal = n;
            }
        }
    }
    out
}

/// Each vertex's exported position, every vertex as decoded except (`[I5]`, #1323):
/// - a vertex of a decal slice's filled triangle, lifted [`EPSILON_DISPLACEMENT`] toward the
///   front of the first such triangle that uses it;
/// - an endpoint of a decal slice's screen line, or a decal slice's dot (`OP_DOT`, its one
///   point), lifted toward the front of the first decal
///   triangle in the model whose plane holds both endpoints and whose bounds meet the line's.
///   A line with no such triangle is not lifted.
fn lifted_positions(model: &SodModelIr) -> Vec<[f32; 3]> {
    let mut out: Vec<[f32; 3]> = model.vertices.iter().map(|v| v.position).collect();
    let mut done = vec![false; out.len()];
    let mut decals: Vec<([u32; 3], [f32; 3])> = Vec::new();
    let mut lines: Vec<u32> = Vec::new();
    for mesh in model.meshes().filter(ShapeMesh::is_decal) {
        let split = split_lines(mesh.indices, &model.vertices);
        for tri in split.triangles.as_chunks::<3>().0 {
            let Some(n) = unit_front(tri, &model.vertices) else {
                continue;
            };
            lift(&mut out, &mut done, tri, n);
            decals.push((*tri, n));
        }
        lines.extend(split.lines);
        // A dot is a segment from its point to itself, so it is lifted like a line endpoint.
        lines.extend(split.points.iter().flat_map(|&p| [p, p]));
    }
    let position = |i: u32| model.vertex(i).map(|v| v.position);
    for seg in lines.as_chunks::<2>().0 {
        let [Some(a), Some(b)] = seg.map(position) else {
            continue;
        };
        let (line_lo, line_hi) = bounds(&[a, b]);
        let front = decals.iter().find_map(|(tri, n)| {
            let [Some(p), Some(q), Some(r)] = tri.map(position) else {
                return None;
            };
            let on_plane = |v: [f32; 3]| dot(*n, sub(v, p)).abs() <= LINE_PLANE_TOL;
            let (lo, hi) = bounds(&[p, q, r]);
            let meets = line_lo.iter().zip(line_hi).zip(lo.iter().zip(hi)).all(
                |((&l_lo, l_hi), (&t_lo, t_hi))| {
                    l_hi >= t_lo - LINE_PLANE_TOL && l_lo <= t_hi + LINE_PLANE_TOL
                },
            );
            (on_plane(a) && on_plane(b) && meets).then_some(*n)
        });
        if let Some(n) = front {
            lift(&mut out, &mut done, seg, n);
        }
    }
    out
}

/// How far, in metres, a line endpoint may sit off a decal triangle's plane and outside its
/// bounds and still lie on it: the tessellator's decal `plane_tol` (`sod/decal.rs`).
const LINE_PLANE_TOL: f32 = 1e-4;

/// The per-axis minimum and maximum of `points`.
fn bounds(points: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for p in points {
        for ((l, h), &c) in lo.iter_mut().zip(hi.iter_mut()).zip(p) {
            *l = l.min(c);
            *h = h.max(c);
        }
    }
    (lo, hi)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Moves each of `indices`' vertices not yet `done` [`EPSILON_DISPLACEMENT`] along `front`.
fn lift(out: &mut [[f32; 3]], done: &mut [bool], indices: &[u32], front: [f32; 3]) {
    for &i in indices {
        let i = i as usize;
        if let (Some(p), Some(seen)) = (out.get_mut(i), done.get_mut(i))
            && !*seen
        {
            *seen = true;
            for (c, nc) in p.iter_mut().zip(front) {
                *c += EPSILON_DISPLACEMENT * nc;
            }
        }
    }
}

/// The unit front normal of a triangle (`-(u x w) = w x u`), or `None` if it has no area.
fn unit_front(tri: &[u32; 3], vertices: &[SodVertex]) -> Option<[f32; 3]> {
    let position = |i: u32| vertices.get(i as usize).map(|v| v.position);
    let [i, j, k] = *tri;
    let (a, b, c) = (position(i)?, position(j)?, position(k)?);
    let (u, w) = (sub(b, a), sub(c, a));
    let n = [
        w[1] * u[2] - w[2] * u[1],
        w[2] * u[0] - w[0] * u[2],
        w[0] * u[1] - w[1] * u[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    (len >= 1e-12).then(|| n.map(|c| c / len))
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// A slice's indices by the primitive that draws them.
struct SplitIndices {
    triangles: Vec<u32>,
    lines: Vec<u32>,
    points: Vec<u32>,
}

/// One mesh's [`SplitIndices`] once its spheres and blocks are expanded.
struct MeshLists {
    triangles: Vec<u32>,
    lines: Vec<u32>,
    points: Vec<u32>,
    /// Whether a sphere or block was expanded, so `triangles` is no longer the mesh's slice.
    expanded: bool,
}

/// Splits a slice's triangle indices into the triangles that are not line quads, one
/// `LINES` segment per line quad and one `POINTS` index per dot. A line quad's segment runs
/// from its corner at the first endpoint to its corner at the second, both on the negative side
/// (`VERTEX_FLAG_LINE*`); a quad whose start corner has a zero `normal` is a dot (`OP_DOT`),
/// which the shader also tests by that normal, and lists its start corner. A segment or dot
/// welded into several triangles is listed once.
fn split_lines(indices: &[u32], vertices: &[SodVertex]) -> SplitIndices {
    const MASK: u8 = VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_END | VERTEX_FLAG_LINE_SIDE;
    let flags = |i: u32| vertices.get(i as usize).map_or(0, |v| v.flags);
    // A dot's corners differ only by `b - a` of one point, so their normal is exactly zero; a
    // subnormal floor only keeps the float comparison out of `==`.
    let is_dot = |i: u32| {
        vertices
            .get(i as usize)
            .is_some_and(|v| v.normal.iter().all(|c| c.abs() < f32::MIN_POSITIVE))
    };
    let mut triangles = Vec::with_capacity(indices.len());
    let mut lines: Vec<u32> = Vec::new();
    let mut points: Vec<u32> = Vec::new();
    for tri in indices.chunks(3) {
        if !tri.iter().any(|&i| flags(i) & VERTEX_FLAG_LINE != 0) {
            triangles.extend_from_slice(tri);
            continue;
        }
        let start = tri.iter().find(|&&i| flags(i) & MASK == VERTEX_FLAG_LINE);
        let end = tri
            .iter()
            .find(|&&i| flags(i) & MASK == VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_END);
        if let (Some(&a), Some(&b)) = (start, end) {
            if is_dot(a) {
                if !points.contains(&a) {
                    points.push(a);
                }
            } else if !lines.chunks(2).any(|seg| seg == [a, b]) {
                lines.extend([a, b]);
            }
        }
    }
    SplitIndices {
        triangles,
        lines,
        points,
    }
}

/// The unit icosahedron's corners, scaled by `1 / sqrt(1 + phi^2)` from `(0, ±1, ±phi)` and
/// its cyclic shifts.
const ICOSAHEDRON: [[f32; 3]; 12] = {
    const A: f32 = 0.525_731_1;
    const B: f32 = 0.850_650_8;
    [
        [-A, B, 0.0],
        [A, B, 0.0],
        [-A, -B, 0.0],
        [A, -B, 0.0],
        [0.0, -A, B],
        [0.0, A, B],
        [0.0, -A, -B],
        [0.0, A, -B],
        [B, 0.0, -A],
        [B, 0.0, A],
        [-B, 0.0, -A],
        [-B, 0.0, A],
    ]
};

/// The icosahedron's faces, counter-clockwise seen from outside (glTF's front).
const ICOSAHEDRON_FACES: [[u32; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

/// The corners of a cube of half-side 1 about the origin, bit `k` of the index setting the `+`
/// side of axis `k`.
const CUBE_CORNERS: [[f32; 3]; 8] = [
    [-1.0, -1.0, -1.0],
    [1.0, -1.0, -1.0],
    [-1.0, 1.0, -1.0],
    [1.0, 1.0, -1.0],
    [-1.0, -1.0, 1.0],
    [1.0, -1.0, 1.0],
    [-1.0, 1.0, 1.0],
    [1.0, 1.0, 1.0],
];

/// The six faces of [`CUBE_CORNERS`], each counter-clockwise seen from outside (glTF's front).
const CUBE_FACES: [[u32; 4]; 6] = [
    [1, 3, 7, 5],
    [0, 4, 6, 2],
    [2, 6, 7, 3],
    [0, 1, 5, 4],
    [4, 5, 7, 6],
    [0, 2, 3, 1],
];

/// Replaces each sphere's corner triangles in `triangles` with an icosahedron about its
/// centre (`position + normal`) of radius `|normal| / sqrt(3)`, appending its vertices to
/// `spheres`, numbered after `vertices`; an `OP_BLOCK`'s corner triangles become a cube of
/// half-side `|normal| / sqrt(3)` about the same centre instead. Returns the triangles and
/// whether any sphere or block was replaced.
fn expand_spheres(
    triangles: Vec<u32>,
    vertices: &[SodVertex],
    spheres: &mut Vec<SodVertex>,
) -> Result<(Vec<u32>, bool), GltfError> {
    let corner = |i: u32| {
        vertices
            .get(i as usize)
            .filter(|v| is_sphere_corner(v.flags))
    };
    if !triangles.iter().any(|&i| corner(i).is_some()) {
        return Ok((triangles, false));
    }
    let mut out = Vec::with_capacity(triangles.len());
    let mut seen: HashSet<u32> = HashSet::new();
    for tri in triangles.chunks(3) {
        let Some(v) = tri.iter().find_map(|&i| corner(i)) else {
            out.extend_from_slice(tri);
            continue;
        };
        // A sphere's two triangles share corners; the first one met draws it.
        if tri.iter().any(|i| seen.contains(i)) {
            continue;
        }
        seen.extend(tri.iter().copied());
        let [x, y, z] = v.normal;
        let radius = (x * x + y * y + z * z).sqrt() / 3f32.sqrt();
        let [px, py, pz] = v.position;
        let [cx, cy, cz] = [px + x, py + y, pz + z];
        let base_len = vertices
            .len()
            .checked_add(spheres.len())
            .ok_or(GltfError::TooLarge)?;
        let base = u32::try_from(base_len).map_err(|_| GltfError::TooLarge)?;
        if is_block_corner(v.flags) {
            base_len
                .checked_add(CUBE_CORNERS.len())
                .and_then(|n| u32::try_from(n).ok())
                .ok_or(GltfError::TooLarge)?;
            let unit = 1.0 / 3f32.sqrt();
            spheres.extend(CUBE_CORNERS.map(|[ux, uy, uz]| SodVertex {
                position: [cx + radius * ux, cy + radius * uy, cz + radius * uz],
                normal: [ux * unit, uy * unit, uz * unit],
                flags: 0,
                ..*v
            }));
            // Each quad of the cube as two triangles, sharing its first and third corners.
            out.extend(
                CUBE_FACES
                    .iter()
                    .flat_map(|&[a, b, c, d]| [a, b, c, a, c, d])
                    .map(|i| base + i),
            );
            continue;
        }
        base_len
            .checked_add(ICOSAHEDRON.len())
            .and_then(|n| u32::try_from(n).ok())
            .ok_or(GltfError::TooLarge)?;
        spheres.extend(ICOSAHEDRON.map(|[ux, uy, uz]| SodVertex {
            position: [cx + radius * ux, cy + radius * uy, cz + radius * uz],
            normal: [ux, uy, uz],
            flags: 0,
            ..*v
        }));
        out.extend(ICOSAHEDRON_FACES.iter().flatten().map(|&i| base + i));
    }
    Ok((out, true))
}

/// Emits one glTF node per model node (an instance of the shared assets); returns the glTF
/// indices of the model's root nodes.
pub(crate) fn instantiate(
    builder: &mut GlbBuilder,
    model: &SodModelIr,
    assets: &ShapeAssets,
) -> Result<Vec<usize>, GltfError> {
    model
        .root_nodes
        .iter()
        .map(|&id| emit_node(builder, model, assets, id))
        .collect()
}

fn emit_node(
    builder: &mut GlbBuilder,
    model: &SodModelIr,
    assets: &ShapeAssets,
    id: NodeId,
) -> Result<usize, GltfError> {
    let node = model
        .node(id)
        .ok_or(GltfError::InvalidNodeReference(id.0))?;
    let index = builder.nodes.len();
    builder.nodes.push(Value::Null);
    let children = node
        .children
        .iter()
        .map(|&child| emit_node(builder, model, assets, child))
        .collect::<Result<Vec<_>, _>>()?;
    *builder
        .nodes
        .get_mut(index)
        .ok_or(GltfError::InvalidNodeReference(id.0))? = node_json(node, assets, &children);
    Ok(index)
}

fn node_json(node: &SodNode, assets: &ShapeAssets, children: &[usize]) -> Value {
    let joint_tag = match &node.kind {
        NodeKind::ArticulatedJoint { joint_tag, .. } => Some(json!(joint_tag)),
        _ => None,
    };
    let extras = object([
        ("visibility", Some(json!(visibility_text(node.visibility)))),
        ("joint_tag", joint_tag),
    ]);
    let mesh = assets
        .mesh_of_node
        .get(node.id.0 as usize)
        .copied()
        .flatten();
    object([
        ("name", Some(json!(node.name))),
        ("matrix", Some(num_array(&node.local_matrix))),
        ("extras", Some(extras)),
        ("mesh", mesh.map(|mesh| json!(mesh))),
        ("children", (!children.is_empty()).then(|| json!(children))),
    ])
}

/// The stable spelling of `visibility` recorded in a node's `extras`: written out
/// variant by variant here, so a change to the derived `Debug` of
/// [`VisibilityCondition`] cannot silently change an exported `.glb`.
fn visibility_text(visibility: VisibilityCondition) -> String {
    match visibility {
        VisibilityCondition::Always => "Always".to_owned(),
        VisibilityCondition::ModernLook => "ModernLook".to_owned(),
        VisibilityCondition::LodDistanceSq(max_distance_sq) => {
            format!("LodDistanceSq({max_distance_sq:?})")
        }
        VisibilityCondition::FacesEye {
            point,
            normal,
            replay,
        } => format!("FacesEye {{ point: {point:?}, normal: {normal:?}, replay: {replay:?} }}"),
        VisibilityCondition::ActorState { mask, expected } => {
            format!("ActorState {{ mask: {mask}, expected: {expected} }}")
        }
        VisibilityCondition::LodBranch {
            point,
            ext,
            splitdist,
            near,
        } => format!(
            "LodBranch {{ point: {point:?}, ext: {ext}, splitdist: {splitdist}, near: {near} }}"
        ),
        VisibilityCondition::BeyondDepth { point, depth } => {
            format!("BeyondDepth {{ point: {point:?}, depth: {depth:?} }}")
        }
        VisibilityCondition::ScaleReach { point, scale_index } => {
            format!("ScaleReach {{ point: {point:?}, scale_index: {scale_index} }}")
        }
        VisibilityCondition::AngleCone { normal, max_dot } => {
            format!("AngleCone {{ normal: {normal:?}, max_dot: {max_dot:?} }}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_text_matches_stable_debug_spelling_for_every_variant() {
        let cases = [
            (VisibilityCondition::Always, "Always"),
            (VisibilityCondition::ModernLook, "ModernLook"),
            (
                VisibilityCondition::LodDistanceSq(9.0),
                "LodDistanceSq(9.0)",
            ),
            (
                VisibilityCondition::FacesEye {
                    point: [1.0, -2.0, 3.5],
                    normal: [0.0, 0.0, 4.0],
                    replay: None,
                },
                "FacesEye { point: [1.0, -2.0, 3.5], normal: [0.0, 0.0, 4.0], replay: None }",
            ),
            (
                VisibilityCondition::FacesEye {
                    point: [1.0, 2.0, 3.0],
                    normal: [0.0, 1.0, 0.0],
                    replay: Some(4),
                },
                "FacesEye { point: [1.0, 2.0, 3.0], normal: [0.0, 1.0, 0.0], replay: Some(4) }",
            ),
            (
                VisibilityCondition::ActorState {
                    mask: 3,
                    expected: 1,
                },
                "ActorState { mask: 3, expected: 1 }",
            ),
            (
                VisibilityCondition::LodBranch {
                    point: [0.0, 1.5, -2.0],
                    ext: 12,
                    splitdist: -50,
                    near: false,
                },
                "LodBranch { point: [0.0, 1.5, -2.0], ext: 12, splitdist: -50, near: false }",
            ),
            (
                VisibilityCondition::BeyondDepth {
                    point: [1.0, 2.0, 3.0],
                    depth: 12.5,
                },
                "BeyondDepth { point: [1.0, 2.0, 3.0], depth: 12.5 }",
            ),
            (
                VisibilityCondition::ScaleReach {
                    point: [4.0, 0.0, -8.0],
                    scale_index: 5,
                },
                "ScaleReach { point: [4.0, 0.0, -8.0], scale_index: 5 }",
            ),
            (
                VisibilityCondition::AngleCone {
                    normal: [0.0, 1.0, 0.0],
                    max_dot: 0.25,
                },
                "AngleCone { normal: [0.0, 1.0, 0.0], max_dot: 0.25 }",
            ),
        ];
        for (condition, want) in cases {
            assert_eq!(visibility_text(condition), want);
            assert_eq!(visibility_text(condition), format!("{condition:?}"));
        }
    }
}
