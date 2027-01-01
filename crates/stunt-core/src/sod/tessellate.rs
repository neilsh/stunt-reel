//! Tessellation, attribute-preserving vertex welding, and Scene Graph IR generation.
//!
//! Governed by architectural invariants:
//! - `[I1]` Metric right-handed coordinates and attribute-preserving vertex welding
//! - `[I2]` Flat arena allocation (`Vec<SodNode>` indexed by `NodeId(u32)`)
//! - `[I3]` VGA Mode 13h palette index preservation
//! - `[I5]` Coplanar decal identification (decals keep their position)
//!
//! Reference verification: Gate G03 (`std::mem::size_of::<SodVertex>() == 44`).

use crate::anchor::AnchorPoint;
use std::collections::HashMap;

use crate::contracts::shape::{
    DecodeMode, DecodeRecord, GouraudPolygon, ListPaint, NO_CORNER, NodeId, NodeKind, RankSphere,
    SodModelIr, SodVertex, SortBranches, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, VERTEX_FLAG_LINE_END,
    VERTEX_FLAG_LINE_SIDE, VERTEX_FLAG_PRESHADED, VisibilityCondition, arena_index,
    is_sphere_corner,
};
use crate::hash::FxBuild;
use crate::sod::SodError;
use crate::sod::collision::decode_collision;
use crate::sod::decal::{decal_ties, identify_coplanar_decals, set_line_host_normals};
use crate::sod::ramp::join_neighbours_ramps;
use crate::sod::seams::close_seams;
use crate::sod::vm::{Policy, RawPolygon, run_vm};
use crate::sod::{AngleBank, ShadeLight};

// Compile-time assertion of Gate G03 requirements
const _: () = assert!(
    size_of::<SodVertex>() == 44,
    "SodVertex is a 44-byte vertex"
);
const _: () = assert!(align_of::<SodVertex>() == 4, "SodVertex is 4-byte aligned");

/// Standard 4x4 affine identity matrix in column-major order.
pub const IDENTITY_MATRIX: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// Welded vertex indices by key; nothing iterates it, so its hasher changes no result.
type WeldMap = HashMap<(WeldKey, bool, u32, [i8; 4]), u32, FxBuild>;

/// Attribute tuple key used for vertex deduplication per Invariant `[I1]`.
pub(crate) type WeldKey = (i64, i64, i64, i32, i32, i32, u8, u8);

/// Quantizes vertex attributes into a deduplication key per Invariant `[I1]`.
///
/// Snaps positions within `1e-4 m` and normals within `1e-3` while strictly preserving
/// distinct palette indices and decal flags to prevent normal/color bleeding.
/// [`VERTEX_FLAG_PRESHADED`] is left out, so it changes no weld the parity look draws.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "quantising to the weld grid is the point; `as` saturates a float past the key's range"
)]
pub(crate) fn quantize_weld_key(
    pos: &[f32; 3],
    normal: &[f32; 3],
    palette_index: u8,
    flags: u8,
) -> WeldKey {
    let px = (pos[0] * 10_000.0).round() as i64;
    let py = (pos[1] * 10_000.0).round() as i64;
    let pz = (pos[2] * 10_000.0).round() as i64;
    let nx = (normal[0] * 1_000.0).round() as i32;
    let ny = (normal[1] * 1_000.0).round() as i32;
    let nz = (normal[2] * 1_000.0).round() as i32;
    (
        px,
        py,
        pz,
        nx,
        ny,
        nz,
        palette_index,
        flags & !VERTEX_FLAG_PRESHADED,
    )
}

/// Builds a [`SodModelIr`] from a processed polygon list, no polygon in a decal tie.
#[cfg(test)]
pub(crate) fn build_sod_model_ir(name: &str, polygons: &[RawPolygon]) -> SodModelIr {
    build_tied_sod_model_ir(name, polygons, &[], false)
}

/// [`build_sod_model_ir`] with each polygon's decal tie (`SodVertex::decal_tie`) in `ties`,
/// one per polygon; a polygon past its end is in none.
///
/// With `painted`, a shape that ADR 0056 does not rank gets [`SodModelIr::paint`] with each
/// triangle's place, and no two of its polygons share a vertex, so each polygon's outline and
/// floor bias are its own; its `sorts` are left for the caller
/// (`docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md`).
pub(crate) fn build_tied_sod_model_ir(
    name: &str,
    polygons: &[RawPolygon],
    ties: &[bool],
    painted: bool,
) -> SodModelIr {
    let mut ir = SodModelIr::new(name);

    // Invariant [I2]: Allocate root transform group
    let root_id = ir.allocate_node(
        name,
        None,
        IDENTITY_MATRIX,
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );

    if polygons.is_empty() {
        return ir;
    }

    // Base geometry (is_decal: false) comes first, then decals (is_decal: true) per Invariant [I5].
    // Base batches group every polygon of one visibility: the depth test orders them. Decal
    // batches are runs of consecutive polygons of one visibility, so the nodes in arena order
    // reproduce the stream order the ordered decal pass relies on.
    let ranks = list_ranks(polygons);
    if painted {
        ir.paint = Some(ListPaint::default());
    }
    let paint = ir.paint.is_some();
    for is_decal in [false, true] {
        let matching_polys: Vec<Tessellated<'_>> = polygons
            .iter()
            .enumerate()
            .filter(|(_, p)| p.is_decal == is_decal)
            .map(|(at, p)| {
                let rank = ranks.as_ref().and_then(|r| r.get(at)).copied().unwrap_or(0);
                let place = arena_index(at);
                Tessellated {
                    poly: p,
                    tie: ties.get(at).copied().unwrap_or(false),
                    rank,
                    // A painted polygon welds only to itself.
                    weld: if paint { place.saturating_add(1) } else { rank },
                    place,
                }
            })
            .collect();
        let prefix = if is_decal { "DECAL" } else { "BASE" };

        let mut batches: Vec<(VisibilityCondition, Vec<Tessellated<'_>>)> = Vec::new();
        for t in matching_polys {
            let p = t.poly;
            let reuse = if is_decal {
                batches.last().is_some_and(|(v, _)| *v == p.visibility)
            } else {
                batches.iter().any(|(v, _)| *v == p.visibility)
            };
            if reuse {
                let batch = if is_decal {
                    batches.last_mut()
                } else {
                    batches.iter_mut().find(|(v, _)| *v == p.visibility)
                };
                if let Some((_, polys)) = batch {
                    polys.push(t);
                }
            } else {
                batches.push((p.visibility, vec![t]));
            }
        }

        for (batch_idx, (vis, batch)) in batches.iter().enumerate() {
            let node_name = if batch_idx == 0 {
                format!("{name}_{prefix}")
            } else {
                format!("{name}_{prefix}_{batch_idx}")
            };

            let mut weld_map = WeldMap::default();
            process_polygon_batch(
                &mut ir,
                root_id,
                &node_name,
                batch,
                is_decal,
                *vis,
                &mut weld_map,
            );
        }
    }

    if ranks.is_some() {
        ir.rank_spheres.extend(rank_sphere(&ir.vertices));
    }
    ir
}

/// A polygon on its way to the arena, with its decal tie, its list rank
/// ([`SodVertex::list_rank`]), the rank slot of its weld key and its place in the list.
#[derive(Clone, Copy)]
struct Tessellated<'a> {
    poly: &'a RawPolygon,
    tie: bool,
    rank: u32,
    /// Vertices weld only within one value: the rank, or for a painted shape place + 1.
    weld: u32,
    /// Its index in the decoded polygon list, which a painted shape's triangles record.
    place: u32,
}

/// Each polygon's place in the display list, from 1, an `OP_SPHERE` taking one,
/// when at least a tenth of the places are spheres; `None`, drawn by depth alone, otherwise.
///
/// A shape of spheres (a tree, a bush) is drawn as `PLAYONE` paints it, each later primitive
/// covering the earlier ones; a shape with a sphere among many polygons (a bridge deck, a
/// tower, an aircraft) keeps its depth, since flattening it covers its neighbours wrongly
/// (`docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md`).
fn list_ranks(polygons: &[RawPolygon]) -> Option<Vec<u32>> {
    let (mut rank, mut spheres) = (0u32, 0u32);
    let ranks: Vec<u32> = polygons
        .iter()
        .map(|p| {
            rank = rank.saturating_add(1);
            spheres = spheres.saturating_add(u32::from(p.sphere));
            rank
        })
        .collect();
    (spheres > 0 && spheres.saturating_mul(10) >= rank).then_some(ranks)
}

/// The sphere a ranked shape's `vertices` take their depth from: their bounding box's centre
/// and the distance from it to the farthest of them, unranked `ZLINETO` vertices included.
/// An `OP_SPHERE` corner ([`is_sphere_corner`]) stands for its whole sphere, whose box its
/// tetrahedron's corners already span.
fn rank_sphere(vertices: &[SodVertex]) -> Option<RankSphere> {
    let (first, _) = vertices.split_first()?;
    let (mut lo, mut hi) = (first.position, first.position);
    for v in vertices {
        for ((l, h), c) in lo.iter_mut().zip(&mut hi).zip(v.position) {
            *l = l.min(c);
            *h = h.max(c);
        }
    }
    let [lx, ly, lz] = lo;
    let [hx, hy, hz] = hi;
    let centre = [
        f32::midpoint(lx, hx),
        f32::midpoint(ly, hy),
        f32::midpoint(lz, hz),
    ];
    let radius = vertices
        .iter()
        .map(|v| {
            if is_sphere_corner(v.flags) {
                let [x, y, z] = v.position;
                let [dx, dy, dz] = v.normal;
                distance([x + dx, y + dy, z + dz], centre) + sphere_radius(v.normal)
            } else {
                distance(v.position, centre)
            }
        })
        .fold(MIN_RANK_RADIUS, f32::max);
    Some(RankSphere {
        vertices: 0..arena_index(vertices.len()),
        centre,
        radius,
    })
}

/// The radius of the sphere an `OP_SPHERE` corner whose `normal` (the vector to the centre)
/// is `to_centre` stands for: the tetrahedron's corners lie `√3` radii from its centre.
pub(crate) fn sphere_radius(to_centre: [f32; 3]) -> f32 {
    distance(to_centre, [0.0; 3]) / 3.0f32.sqrt()
}

/// The smallest [`RankSphere::radius`], 1 mm.
pub(crate) const MIN_RANK_RADIUS: f32 = 1e-3;

/// The distance between `a` and `b`.
pub(crate) fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Tessellates and welds a slice of polygons into the model's consolidated buffers,
/// allocating a child [`NodeKind::Mesh`] node under `parent_id`.
fn process_polygon_batch(
    ir: &mut SodModelIr,
    parent_id: NodeId,
    node_name: &str,
    polys: &[Tessellated<'_>],
    is_decal: bool,
    visibility: VisibilityCondition,
    weld_map: &mut WeldMap,
) {
    let vertex_offset = arena_index(ir.vertices.len());
    let index_offset = arena_index(ir.indices.len());

    for &Tessellated {
        poly,
        tie,
        rank,
        weld,
        place,
    } in polys
    {
        let first_triangle = ir.indices.len() / 3;
        push_polygon(ir, poly, tie, rank, weld, weld_map);
        if let Some(paint) = &mut ir.paint {
            let added = (ir.indices.len() / 3).saturating_sub(first_triangle);
            paint.places.extend(std::iter::repeat_n(place, added));
        }
    }

    // The lists only grow after the offsets were taken, so neither subtraction clamps.
    let vertex_count = arena_index(ir.vertices.len()).saturating_sub(vertex_offset);
    let index_count = arena_index(ir.indices.len()).saturating_sub(index_offset);

    if index_count > 0 {
        ir.allocate_node(
            node_name,
            Some(parent_id),
            IDENTITY_MATRIX,
            visibility,
            NodeKind::Mesh {
                vertex_offset,
                vertex_count,
                index_offset,
                index_count,
                is_decal,
            },
        );
    }
}

/// Tessellates one polygon into `ir`, welding its vertices through `weld_map` with `weld` in
/// the key's rank slot; a line becomes a quad ([`push_line`]).
fn push_polygon(
    ir: &mut SodModelIr,
    poly: &RawPolygon,
    tie: bool,
    rank: u32,
    weld: u32,
    weld_map: &mut WeldMap,
) {
    if poly.flags & VERTEX_FLAG_LINE != 0 {
        // A line welds unranked unless the shape is painted.
        let weld = if ir.paint.is_some() { weld } else { 0 };
        push_line(ir, poly, weld_map, weld);
        return;
    }
    let num_v = poly.vertices.len();
    if num_v < 3 {
        return;
    }

    let disc_centre = (poly.flags & VERTEX_FLAG_DISC != 0).then(|| polygon_centroid(poly));
    let mut poly_indices = Vec::with_capacity(num_v);
    for (corner, v_pos) in poly.vertices.iter().enumerate() {
        let palette_index = poly
            .vertex_shade
            .get(corner)
            .map_or(poly.palette_index, |&shade| shade.to_be_bytes()[0]);
        let normal = disc_centre.map_or(poly.normal, |c| {
            [c[0] - v_pos[0], c[1] - v_pos[1], c[2] - v_pos[2]]
        });
        // A sphere's corner welds by its own vector to the centre, so two touching spheres
        // keep their own centres.
        let key_normal = if is_sphere_corner(poly.flags) {
            normal
        } else {
            poly.normal
        };
        let weld_key = (
            quantize_weld_key(v_pos, &key_normal, palette_index, poly.flags),
            tie,
            weld,
            [0; 4],
        );
        if let Some(&existing_idx) = weld_map.get(&weld_key) {
            poly_indices.push(existing_idx);
        } else {
            let new_idx = arena_index(ir.vertices.len());
            if let Some(&at) = poly.tape_corners.get(corner) {
                ir.register_corners.resize(ir.vertices.len(), NO_CORNER);
                ir.register_corners.push(at);
            }
            ir.vertices.push(SodVertex {
                position: *v_pos,
                normal,
                palette_index,
                flags: poly.flags,
                scenery_class: 0,
                decal_tie: u8::from(tie),
                list_rank: rank,
                floor_bias: poly.floor_bias.get(corner).copied().unwrap_or(0.0),
                true_colour: [0; 4],
                // A disc's `normal` points at its centre, so its plane's normal goes here.
                smooth_normal: disc_centre.map_or([0; 4], |_| pack_normal(poly.normal)),
            });
            if let Some(ramp) = poly.ramp
                && let Some(vertex) = ir.vertices.last_mut()
            {
                vertex.set_ramp(ramp);
            }
            weld_map.insert(weld_key, new_idx);
            poly_indices.push(new_idx);
        }
    }

    // Convex polygon fan triangulation: (0, 1, 2), (0, 2, 3), ...
    let fan_start = arena_index(ir.indices.len());
    if let Some((&root_idx, rest)) = poly_indices.split_first() {
        for (&b, &c) in rest.iter().zip(rest.iter().skip(1)) {
            ir.indices.extend([root_idx, b, c]);
        }
    }
    if poly.vertex_shade.len() == num_v {
        ir.gouraud.push(GouraudPolygon {
            corners: poly_indices,
            values: poly.vertex_shade.clone(),
            normals: poly.vertex_normal.clone(),
            flat: poly.flat,
            indices: fan_start..arena_index(ir.indices.len()),
        });
    }
}

/// A unit normal as [`SodVertex::smooth_normal`] holds it: signed 8-bit over 127, slot 0.
fn pack_normal(normal: [f32; 3]) -> [i8; 4] {
    #[expect(clippy::cast_possible_truncation, reason = "clamped to the i8 range")]
    let [x, y, z] = normal.map(|c| (c * 127.0).round().clamp(-127.0, 127.0) as i8);
    [x, y, z, 0]
}

/// The mean of `poly`'s vertices: the centre of a regular polygon such as a disc's outline.
#[expect(
    clippy::cast_precision_loss,
    reason = "a polygon has far fewer than 2^24 vertices"
)]
fn polygon_centroid(poly: &RawPolygon) -> [f32; 3] {
    let n = poly.vertices.len().max(1) as f32;
    let sum = poly.vertices.iter().fold([0.0f32; 3], |acc, v| {
        [acc[0] + v[0], acc[1] + v[1], acc[2] + v[2]]
    });
    sum.map(|c| c / n)
}

/// The four corners of the line quad from `a` to `b` with base `flags`: each position, its
/// vector to the other end, and its flags, two at each endpoint, one per side.
fn line_corners(a: [f32; 3], b: [f32; 3], flags: u8) -> [([f32; 3], [f32; 3], u8); 4] {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ba = [-ab[0], -ab[1], -ab[2]];
    let base = flags | VERTEX_FLAG_LINE;
    [
        (a, ab, base),
        (a, ab, base | VERTEX_FLAG_LINE_SIDE),
        (b, ba, base | VERTEX_FLAG_LINE_END | VERTEX_FLAG_LINE_SIDE),
        (b, ba, base | VERTEX_FLAG_LINE_END),
    ]
}

/// The line quad's indices over its corners `[p, q, r, s]` in [`line_corners`] order, wound
/// both ways so back-face culling keeps one.
const fn line_indices([p, q, r, s]: [u32; 4]) -> [u32; 12] {
    [p, q, r, p, r, s, p, r, q, p, s, r]
}

/// A line vertex at `position` toward `to_other`.
const fn line_vertex(
    position: [f32; 3],
    to_other: [f32; 3],
    palette_index: u8,
    flags: u8,
) -> SodVertex {
    SodVertex {
        position,
        normal: to_other,
        palette_index,
        flags,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    }
}

/// Appends a [`VERTEX_FLAG_LINE`] polygon's segment as a quad of four line vertices, two at
/// each endpoint, one per side, wound both ways so back-face culling keeps one. The quad has no
/// width in the world; the renderer widens it to one pixel on screen. A polygon without two
/// vertices appends nothing. Its corners weld only to keys with `weld_rank`.
fn push_line(ir: &mut SodModelIr, poly: &RawPolygon, weld_map: &mut WeldMap, weld_rank: u32) {
    let [a, b] = poly.vertices[..] else {
        return;
    };
    // The face the segment lies on (`set_line_host_normals`), zero for none.
    let host = pack_normal(poly.normal);
    let mut quad = [0u32; 4];
    // `line_corners` lays two corners at each endpoint.
    let ends = [0, 0, 1, 1];
    for ((slot, end), (position, to_other, flags)) in quad
        .iter_mut()
        .zip(ends)
        .zip(line_corners(a, b, poly.flags))
    {
        let key = (
            quantize_weld_key(&position, &to_other, poly.palette_index, flags),
            false,
            weld_rank,
            host,
        );
        *slot = *weld_map.entry(key).or_insert_with(|| {
            let index = arena_index(ir.vertices.len());
            if let Some(&at) = poly.tape_corners.get(end) {
                ir.register_corners.resize(ir.vertices.len(), NO_CORNER);
                ir.register_corners.push(at);
            }
            ir.vertices.push(SodVertex {
                smooth_normal: host,
                ..line_vertex(position, to_other, poly.palette_index, flags)
            });
            index
        });
    }
    ir.indices.extend(line_indices(quad));
}

/// Appends the quad an `OP_DOT` at `at` in `palette_index` tessellates to, unwelded: a line whose
/// ends are both `at`, which the modern look draws as a lamp.
pub(crate) fn push_dot(ir: &mut SodModelIr, at: [f32; 3], palette_index: u8) {
    let mut quad = [0u32; 4];
    for (slot, (position, to_other, flags)) in quad.iter_mut().zip(line_corners(at, at, 0)) {
        *slot = arena_index(ir.vertices.len());
        ir.vertices
            .push(line_vertex(position, to_other, palette_index, flags));
    }
    ir.indices.extend(line_indices(quad));
}

/// Decodes one `.SOD` bytecode stream into a shape (Seam 3).
///
/// `mode` selects the stop policy:
/// - [`DecodeMode::Strict`]: a blocked stream is an error.
/// - [`DecodeMode::Lenient`]: a blocked stream stops the decode and keeps the geometry so far;
///   the [`DecodeRecord`] carries the stop.
/// - [`DecodeMode::Census`]: `anchors` is ignored, known-width blocking opcodes are stepped over
///   ([`DecodeRecord::stepped_over`]), and the shape has no vertices, indices or sprites.
///
/// `anchors` is the global anchor table `OP_TAP` resolves against.
///
/// # Errors
///
/// A malformed header, operand or truncation fails in every mode; a blocked stream fails
/// only in [`DecodeMode::Strict`]. A violated shape invariant is a decoder defect and is
/// reported as [`SodError::InvariantViolation`].
pub fn decode_sod(
    data: &[u8],
    name: &str,
    anchors: Option<&[AnchorPoint]>,
    mode: DecodeMode,
) -> Result<SodModelIr, SodError> {
    decode_sod_lit(data, name, anchors, mode, ShadeLight::default())
}

/// [`decode_sod`] with the light `OP_SHADES` shades the shape's normals against.
///
/// `PLAYONE` hands each object its own light; [`decode_sod`] uses the observed world light,
/// which is what scenery gets.
///
/// # Errors
///
/// As [`decode_sod`].
pub fn decode_sod_lit(
    data: &[u8],
    name: &str,
    anchors: Option<&[AnchorPoint]>,
    mode: DecodeMode,
    light: ShadeLight,
) -> Result<SodModelIr, SodError> {
    decode_sod_posed(data, name, anchors, mode, light, AngleBank::REST)
}

/// [`decode_sod_lit`] with the angle bank the shape's `ROT*` and `OP_BVGT` read.
///
/// Turns articulated parts (propellers, rotors, control surfaces) into that pose and selects
/// `BVGT` arms. [`AngleBank::REST`] skips every rotation, as [`decode_sod_lit`] does; the
/// operands the walk's rotations and `BVGT` branches read are in [`DecodeRecord::bank_operands`].
///
/// # Errors
///
/// As [`decode_sod`].
pub fn decode_sod_posed(
    data: &[u8],
    name: &str,
    anchors: Option<&[AnchorPoint]>,
    mode: DecodeMode,
    light: ShadeLight,
    bank: AngleBank,
) -> Result<SodModelIr, SodError> {
    decode(data, name, anchors, mode, light, bank, Paint::Depth)
}

/// [`decode_sod_posed`] for a shape the renderer paints in display-list order.
///
/// A shape that ADR 0056 does not rank gets [`SodModelIr::paint`], each triangle's place and
/// each `OP_SORT`'s branches, and no two of its polygons share a vertex
/// (`docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md`).
///
/// # Errors
///
/// As [`decode_sod`].
pub fn decode_sod_painted(
    data: &[u8],
    name: &str,
    anchors: Option<&[AnchorPoint]>,
    mode: DecodeMode,
    light: ShadeLight,
    bank: AngleBank,
) -> Result<SodModelIr, SodError> {
    decode(data, name, anchors, mode, light, bank, Paint::List)
}

/// [`decode_sod_painted`] with the hairline gaps between coplanar pieces closed.
///
/// For a look that draws true positions: where a later piece's side runs along part of an
/// edge, its corner is added to every polygon with that edge
/// (`research/parity/drawing/render-model.md`).
///
/// # Errors
///
/// As [`decode_sod`].
pub fn decode_sod_sealed(
    data: &[u8],
    name: &str,
    anchors: Option<&[AnchorPoint]>,
    mode: DecodeMode,
    light: ShadeLight,
    bank: AngleBank,
) -> Result<SodModelIr, SodError> {
    decode(data, name, anchors, mode, light, bank, Paint::Sealed)
}

/// How [`decode`] lays a shape out.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Paint {
    /// Drawn by depth.
    Depth,
    /// Painted in display-list order.
    List,
    /// [`Self::List`], with the seams closed ([`close_seams`]).
    Sealed,
}

/// [`decode_sod_posed`], [`decode_sod_painted`] or [`decode_sod_sealed`].
fn decode(
    data: &[u8],
    name: &str,
    anchors: Option<&[AnchorPoint]>,
    mode: DecodeMode,
    light: ShadeLight,
    bank: AngleBank,
    paint: Paint,
) -> Result<SodModelIr, SodError> {
    let (policy, anchors, geometry) = match mode {
        DecodeMode::Strict => (Policy::Strict, anchors, true),
        DecodeMode::Lenient => (Policy::Lenient, anchors, true),
        DecodeMode::Census => (Policy::Census, None, false),
    };
    let run = run_vm(data, policy, anchors, light, bank, None)?;
    let polygons = if geometry {
        let mut polygons = identify_coplanar_decals(&run.polygons, 1e-4, 1e-4);
        join_neighbours_ramps(&mut polygons);
        set_line_host_normals(&mut polygons, 1e-4);
        polygons
    } else {
        Vec::new()
    };
    let ties = decal_ties(&polygons, 1e-4, 1e-4);
    let mut polygons = polygons;
    if paint == Paint::Sealed {
        close_seams(&mut polygons);
    }
    let mut ir = build_tied_sod_model_ir(name, &polygons, &ties, paint != Paint::Depth);
    if let Some(paint) = &mut ir.paint {
        // A SORT whose branches never both ended, or ended out of order, orders nothing.
        paint.sorts = run
            .sorts
            .iter()
            .filter_map(|&(start, mid, end, gate)| {
                let (mid, end) = (mid?, end?);
                (start <= mid && mid <= end).then(|| SortBranches {
                    start: arena_index(start),
                    mid: arena_index(mid),
                    end: arena_index(end),
                    gate,
                })
            })
            .collect();
    }
    if geometry {
        ir.sprites = run.sprites;
        ir.register_tape = run.register_tape;
    }
    ir.set_decode(DecodeRecord {
        header: run.header,
        stop: run.stop,
        stepped_over: run.stepped_over,
        returned_at: run.returned_at,
        bank_operands: run.bank_operands,
        collision: decode_collision(data, run.header.collision_meta),
    });
    check_shape_invariants(&ir)?;
    Ok(ir)
}

/// Enforces the invariants every decoded shape must satisfy.
///
/// A violation is a decoder defect, not a property of the input bytes, so it is reported
/// loudly: a dense arena, symmetric parent/child handles under exactly one root, mesh
/// slices contained in the buffers with whole triangles whose indices stay inside their
/// own node's vertex window, and non-decal slices before decal slices in ascending index
/// order. Authored IRs (the world, the synthetic aircraft) are trusted constructions and
/// are not checked here.
pub(crate) fn check_shape_invariants(ir: &SodModelIr) -> Result<(), SodError> {
    let defect = |reason: String| SodError::InvariantViolation { reason };
    for (index, node) in ir.nodes.iter().enumerate() {
        if node.id != NodeId(arena_index(index)) {
            return Err(defect(format!(
                "node {index} carries id {}; the arena must be dense",
                node.id
            )));
        }
        if let Some(parent) = node.parent {
            let parent_node = ir
                .nodes
                .get(parent.0 as usize)
                .ok_or_else(|| defect(format!("node {} names missing parent {parent}", node.id)))?;
            if !parent_node.children.contains(&node.id) {
                return Err(defect(format!(
                    "node {} is not listed among the children of its parent {parent}",
                    node.id
                )));
            }
        }
        for &child in &node.children {
            let child_node = ir
                .nodes
                .get(child.0 as usize)
                .ok_or_else(|| defect(format!("node {} names missing child {child}", node.id)))?;
            if child_node.parent != Some(node.id) {
                return Err(defect(format!(
                    "child {child} of node {} does not point back at it",
                    node.id
                )));
            }
        }
    }

    let roots: Vec<&crate::contracts::shape::SodNode> = ir
        .nodes
        .iter()
        .filter(|node| node.parent.is_none())
        .collect();
    if let [root] = roots.as_slice() {
        if ir.root_nodes.as_slice() != [root.id] {
            return Err(defect(format!(
                "root_nodes {:?} must name the single parentless node {}",
                ir.root_nodes, root.id
            )));
        }
    } else {
        return Err(defect(format!(
            "arena has {} parentless nodes, expected exactly one root",
            roots.len()
        )));
    }

    if let Some(paint) = &ir.paint {
        if paint.places.len() != ir.indices.len() / 3 {
            return Err(defect(format!(
                "{} triangles carry {} places",
                ir.indices.len() / 3,
                paint.places.len()
            )));
        }
        if let Some(sort) = paint
            .sorts
            .iter()
            .find(|s| !(s.start <= s.mid && s.mid <= s.end))
        {
            return Err(defect(format!(
                "a sort's branches {}..{}..{} are out of order",
                sort.start, sort.mid, sort.end
            )));
        }
    }

    let mut decal_seen = false;
    let mut last_index_offset: Option<usize> = None;
    for node in &ir.nodes {
        let NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            index_offset,
            index_count,
            is_decal,
        } = &node.kind
        else {
            continue;
        };
        let vertex_offset = *vertex_offset as usize;
        let vertex_count = *vertex_count as usize;
        let index_offset = *index_offset as usize;
        let index_count = *index_count as usize;
        if !index_count.is_multiple_of(3) {
            return Err(defect(format!(
                "mesh node {} has {index_count} indices, not whole triangles",
                node.name
            )));
        }
        if let Some(last) = last_index_offset
            && index_offset <= last
        {
            return Err(defect(format!(
                "mesh node {} starts at index {index_offset}, not after {last}",
                node.name
            )));
        }
        last_index_offset = Some(index_offset);
        let vertex_end = vertex_offset
            .checked_add(vertex_count)
            .ok_or_else(|| defect(format!("mesh node {} vertex window overflows", node.name)))?;
        let index_end = index_offset
            .checked_add(index_count)
            .ok_or_else(|| defect(format!("mesh node {} index window overflows", node.name)))?;
        if ir.vertices.get(vertex_offset..vertex_end).is_none() {
            return Err(defect(format!(
                "mesh node {} vertex window {vertex_offset}..{vertex_end} leaves the buffer",
                node.name
            )));
        }
        let indices = ir.indices.get(index_offset..index_end).ok_or_else(|| {
            defect(format!(
                "mesh node {} index window {index_offset}..{index_end} leaves the buffer",
                node.name
            ))
        })?;
        for &index in indices {
            if !(vertex_offset..vertex_end).contains(&(index as usize)) {
                return Err(defect(format!(
                    "mesh node {} index {index} leaves its vertex window \
                     {vertex_offset}..{vertex_end}",
                    node.name
                )));
            }
        }
        if *is_decal {
            decal_seen = true;
        } else if decal_seen {
            return Err(defect(format!(
                "mesh node {} is base geometry after a decal slice",
                node.name
            )));
        }
    }
    Ok(())
}
