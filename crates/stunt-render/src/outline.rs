//! Polygon outlines: the edge pixels `PLAYONE`'s inclusive spans add to a filled polygon.
//!
//! `PLAYONE`'s flat filler `0x7571` draws every row of a polygon from its top row to its
//! bottom row and every span from its left end to its right end, both ends included, so a
//! polygon draws at least a pixel on every row it crosses, however thin it is. A rasteriser
//! that samples pixel centres can cover a pixel less per row and per column, and drops a
//! sliver under a pixel wide altogether: in `INTRO.FLM` the light half of each distant pine
//! (`research/playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends`). [`outlined`] gives the
//! renderer those pixels back by drawing each polygon's outline as one-pixel screen lines, the same
//! lines a `ZLINETO` draws (`research/playone-exe/sod-vm-lines.md#lines-moveto-zlineto-and-linecol`).
//! An outline costs four vertices and twelve indices an edge, so it is drawn this way on the
//! shapes the renderer places per frame; the world draws the [`numbered_boundary_edges`] of its
//! props as a line list over its own vertices instead (`GpuModel::plan_outlined`), at two
//! indices an edge.

use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

use glam::Vec3;

use stunt_core::contracts::{
    JointTurn, NodeKind, SodModelIr, SodVertex, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE,
    VERTEX_FLAG_LINE_END, VERTEX_FLAG_LINE_SIDE, VERTEX_FLAG_NO_OUTLINE, arena_index,
};
use stunt_core::hash::FxBuild;
use stunt_core::sod::{AngleBank, ROLL_OPERAND, TurnedJoint};
use stunt_core::world::SharedMesh;

use crate::renderer::Look;

/// Every line-corner bit of `SodVertex::flags`.
const LINE_FLAGS: u8 = VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_SIDE | VERTEX_FLAG_LINE_END;

/// Whether a triangle with the corner `vertex` is outlined: a filled polygon's, not a line's,
/// not one marked [`VERTEX_FLAG_NO_OUTLINE`] and not an `OP_PERFDISK` disc's, whose rows and spans `0xD11D` sets exactly and the vertex
/// shader reproduces (`snap_disc`;
/// `research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc`).
pub(crate) fn outlines(vertex: &SodVertex) -> bool {
    vertex.flags & (VERTEX_FLAG_LINE | VERTEX_FLAG_DISC | VERTEX_FLAG_NO_OUTLINE) == 0
}

/// One vertex's entry in the second vertex stream: a point and a radius.
pub(crate) type Apex = [f32; 4];

/// Vertex `v`'s apex before outlining, `v` standing at `position`: the centre and radius of
/// `sphere`, its [`stunt_core::contracts::RankSphere`] if it lies in one, when it is
/// list-ranked (`SodVertex::list_rank`) and filled, since it takes its depth from there;
/// otherwise `position` and 0, which culls no line corner.
pub(crate) fn own_apex(v: &SodVertex, position: [f32; 3], sphere: Option<([f32; 3], f32)>) -> Apex {
    let [x, y, z] = position;
    sphere
        .filter(|_| v.list_rank != 0 && v.flags & VERTEX_FLAG_LINE == 0)
        .map_or([x, y, z, 0.0], |([cx, cy, cz], radius)| {
            [cx, cy, cz, radius]
        })
}

/// Each of `ir`'s vertices' [`own_apex`].
pub(crate) fn own_apexes(ir: &SodModelIr) -> Vec<Apex> {
    let mut apex: Vec<Apex> = ir
        .vertices
        .iter()
        .map(|v| own_apex(v, v.position, None))
        .collect();
    for sphere in &ir.rank_spheres {
        let range = sphere.vertices.start as usize..sphere.vertices.end as usize;
        let (Some(slots), Some(vertices)) = (apex.get_mut(range.clone()), ir.vertices.get(range))
        else {
            continue;
        };
        for (slot, v) in slots.iter_mut().zip(vertices) {
            *slot = own_apex(v, v.position, Some((sphere.centre, sphere.radius)));
        }
    }
    apex
}

/// [`own_apexes`] of the source vertices `range` of a model whose vertices are `vertices`,
/// without the other vertices' entries; `spheres` must be ascending and disjoint, as a world
/// builds them, so that each vertex finds its sphere in one pass.
pub(crate) fn own_apexes_of<'a>(
    vertices: &'a [SodVertex],
    range: std::ops::Range<usize>,
    spheres: &'a [stunt_core::contracts::RankSphere],
) -> impl Iterator<Item = Apex> + 'a {
    let mut next = spheres.partition_point(|s| s.vertices.end as usize <= range.start);
    let window = vertices.get(range.clone()).unwrap_or_default();
    window.iter().zip(range).map(move |(v, at)| {
        while spheres
            .get(next)
            .is_some_and(|s| s.vertices.end as usize <= at)
        {
            next = next.saturating_add(1);
        }
        let sphere = spheres
            .get(next)
            .filter(|s| s.vertices.start as usize <= at)
            .map(|s| (s.centre, s.radius));
        own_apex(v, v.position, sphere)
    })
}

/// A shape with its outlines, and each vertex's apex.
#[derive(Debug, Clone)]
pub(crate) struct Outlined {
    /// The shape with each mesh node's outline drawn after its triangles ([`outlined`]).
    pub ir: SodModelIr,
    /// One apex per vertex of `ir`, in the same order: for a line corner the outline added,
    /// the position of the third vertex of the one filled triangle its edge bounds, so the
    /// shader culls the corner with that triangle, and 0; for any other vertex, its
    /// [`own_apexes`] entry.
    pub apex: Vec<Apex>,
    /// One shape word per vertex of `ir`, in the same order: a line corner's is its edge
    /// end's ([`crate::gouraud::Walked::word`]); 0 throughout for a shape outlined by
    /// [`outlined`].
    pub word: Vec<u32>,
    /// For each vertex of `ir`, the source vertex it copies and the source vertex its apex
    /// comes from, so that [`turned`] can move it with its part.
    pub from: Vec<[u32; 2]>,
}

/// `rest`, an outline of an authored shape whose wheels are at rest, with them turned by
/// `bank`'s [`ROLL_OPERAND`] word, without outlining the posed shape again. Edges are matched,
/// and each line quad's diagonal chosen, as at rest, so a turned part whose corners meet a
/// still part's in one pose and not another can differ from outlining that pose.
/// `None` when the shape has no wheel, or a wheel shares vertices with a joint that is not a wheel.
#[must_use]
pub(crate) fn turned(rest: &Outlined, bank: AngleBank) -> Option<Outlined> {
    let range = |t: &JointTurn| t.vertex_offset..t.vertex_offset.saturating_add(t.vertex_count);
    let (wheels, others): (Vec<&JointTurn>, Vec<&JointTurn>) = rest
        .ir
        .joint_turns()
        .partition(|t| t.operand == ROLL_OPERAND);
    let shared = |w: &&JointTurn| {
        others
            .iter()
            .any(|o| range(o).start < range(w).end && range(w).start < range(o).end)
    };
    if wheels.is_empty() || wheels.iter().any(shared) {
        return None;
    }
    let mut out = rest.clone();
    let angle = bank.word(ROLL_OPERAND);
    for wheel in wheels {
        let (part, turn) = (range(wheel), TurnedJoint::new(wheel, angle));
        for ((v, apex), &[source, third]) in out
            .ir
            .vertices
            .iter_mut()
            .zip(&mut out.apex)
            .zip(&rest.from)
        {
            if part.contains(&source) {
                // A line corner's `normal` is the vector to its other end, which turns too.
                v.position = turn.point(v.position);
                v.normal = turn.direction(v.normal);
                v.smooth_normal = turn.smooth_normal(v.smooth_normal);
            }
            if part.contains(&third) {
                let [x, y, z, radius] = *apex;
                let [x, y, z] = turn.point([x, y, z]);
                *apex = [x, y, z, radius];
            }
        }
    }
    Some(out)
}

/// [`outlined_with_words`] with no shape words, every word 0.
#[cfg(test)]
#[must_use]
pub(crate) fn outlined(ir: &SodModelIr) -> Outlined {
    outlined_with_words(ir, &[], Look::Mode13h)
}

/// Whether `look` outlines every polygon of a shape, or of a world prop, that is `authored`,
/// or not: in the modern look ours, which have no `PLAYONE` pixels to give back, keep an outline
/// only where a part, or a decal's mark, is about a pixel wide on the page ([`width_code`]).
pub(crate) fn outlines_all(look: Look, authored: bool) -> bool {
    !(authored && look == Look::Modern)
}

/// The width in metres of width code 1, and the codes to a doubling; `outline_width` in
/// `mode13h.wgsl` decodes them.
const CODE_FLOOR_M: f32 = 0.01;
const CODES_PER_OCTAVE: f32 = 4.0;
/// The bit of [`SodVertex::decal_tie`] saying `smooth_normal` holds the part's long axis, above
/// the width code's six bits.
const HAS_AXIS: u8 = 0x80;
const CODE_MAX: f32 = 63.0;

/// The width code, `1..=63`, of the triangle `corners` (indices into `vertices`): its width
/// across its longest edge, on a log scale from 1 cm, and that edge's direction, the part's long
/// axis. `None` for a line corner's or a degenerate triangle.
fn width_code(vertices: &[SodVertex], corners: &[u32]) -> Option<(u8, Vec3)> {
    let at = |i: u32| {
        vertices
            .get(i as usize)
            .filter(|v| v.flags & VERTEX_FLAG_LINE == 0)
            .map(|v| Vec3::from_array(v.position))
    };
    let &[a, b, c] = corners else { return None };
    let (a, b, c) = (at(a)?, at(b)?, at(c)?);
    let longest = [b - a, c - b, a - c]
        .into_iter()
        .max_by(|p, q| p.length_squared().total_cmp(&q.length_squared()))?;
    let width = (b - a).cross(c - a).length() / longest.length();
    if !(width.is_finite() && width > 1e-4) {
        return None;
    }
    let code = 1.0 + CODES_PER_OCTAVE * (width / CODE_FLOOR_M).log2();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 1..=63"
    )]
    Some((
        code.round().clamp(1.0, CODE_MAX) as u8,
        longest.normalize_or_zero(),
    ))
}

/// How many width codes wider the face across a long edge is for a triangle to be its rim:
/// about three times as wide.
const RIM_CODES: u8 = 6;

/// The longest edge, in metres, under which a decal's triangle is a speck, not a line.
const SPECK_M: f32 = 0.25;

/// For each of the decal triangles `triangles` (indices into `vertices`), whether a look that
/// does not [`outlines_all`] gives it no outline: it is a speck, such as a wheel's hub hole,
/// which an outline would grow into a blot.
pub(crate) fn specks(vertices: &[SodVertex], triangles: &[u32]) -> Vec<bool> {
    triangles
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| {
                Vec3::from_array(vertices.get(i as usize).map_or([0.0; 3], |v| v.position))
            });
            a.distance(b).max(b.distance(c)).max(c.distance(a)) < SPECK_M
        })
        .collect()
}

/// The triangles [`unoutlined`] matches at a time, and how far past them it looks: more than
/// a slab's sides lie from its faces, few enough that the edge table stays in the cache.
const WINDOW: usize = 512;
const MARGIN: usize = 64;

/// A multiplicative hash of an edge's six position words: the standard one costs a whole
/// world's load seconds.
#[derive(Default)]
struct EdgeHasher(u64);

impl Hasher for EdgeHasher {
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u32(u32::from(b));
        }
    }

    fn write_u32(&mut self, i: u32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(i)).wrapping_mul(0x51_7C_C1_B7_27_22_0A_95);
    }
}

type Across = HashMap<([u32; 3], [u32; 3]), u8, BuildHasherDefault<EdgeHasher>>;

/// For each of the triangles `triangles` (indices into `vertices`), whether a look that does
/// not [`outlines_all`] gives it no outline: it is a point, or it is the rim of a much wider
/// face, as the side of a thin slab is, and so no thin part. Faces meet where their corners
/// are at the same places, and no more than [`MARGIN`] triangles past a [`WINDOW`] apart.
pub(crate) fn unoutlined(vertices: &[SodVertex], triangles: &[u32]) -> Vec<bool> {
    let corners = triangles.as_chunks::<3>().0;
    // A triangle of no width but some length is a line of its own, as narrow as can be.
    let own: Vec<u8> = corners
        .iter()
        .map(|t| {
            width_code(vertices, t).map_or_else(
                || {
                    let at = t.map(|i| vertices.get(i as usize).map(|v| v.position));
                    u8::from(at[0] != at[1] || at[1] != at[2])
                },
                |(code, _)| code,
            )
        })
        .collect();
    // The edges of `t` as pairs of places, and the same with each edge under half as long as
    // the longest replaced by it. A face is met across any edge, a short end included; a
    // triangle looks only along its long ones, so a thin part's end does not widen it.
    let meeting_edges = |t: &[u32; 3]| {
        let at =
            t.map(|i| Vec3::from_array(vertices.get(i as usize).map_or([0.0; 3], |v| v.position)));
        let [a, b, c] = at;
        let edges = [[a, b], [b, c], [c, a]];
        let length = |[p, q]: [Vec3; 2]| p.distance_squared(q);
        let [ab, bc, ca] = edges;
        let longest =
            [bc, ca].into_iter().fold(
                ab,
                |most, e| if length(e) > length(most) { e } else { most },
            );
        let key = |[p, q]: [Vec3; 2]| {
            let bits = |p: Vec3| p.to_array().map(f32::to_bits);
            let (p, q) = (bits(p), bits(q));
            (p.min(q), p.max(q))
        };
        let long = edges.map(|edge| {
            key(if length(edge) >= 0.25 * length(longest) {
                edge
            } else {
                longest
            })
        });
        (edges.map(key), long)
    };
    let mut out = Vec::with_capacity(corners.len());
    let mut across = Across::default();
    for start in (0..corners.len()).step_by(WINDOW) {
        let end = corners.len().min(start + WINDOW);
        let seen = start.saturating_sub(MARGIN)..corners.len().min(end + MARGIN);
        let edges: Vec<_> = corners
            .iter()
            .take(seen.end)
            .skip(seen.start)
            .map(meeting_edges)
            .collect();
        // The widest face each triangle reaches across its long edges. A raised triangle
        // writes its width back, so the other half of a side's quad reaches the face too.
        let mut widest: Vec<u8> = own
            .iter()
            .take(seen.end)
            .skip(seen.start)
            .copied()
            .collect();
        across.clear();
        for ((all, _), &code) in edges.iter().zip(&widest) {
            if code != 0 {
                for &edge in all {
                    let held = across.entry(edge).or_insert(code);
                    *held = code.max(*held);
                }
            }
        }
        // Forward then back: either half of a side's quad may be the one that meets the face.
        let mut raise = |edges: &[([u32; 3], [u32; 3]); 3], code: &mut u8| {
            let held = *code;
            if held == 0 {
                return;
            }
            for edge in edges {
                *code = across.get(edge).map_or(*code, |&w| w.max(*code));
            }
            if *code > held {
                for &edge in edges {
                    across.insert(edge, *code);
                }
            }
        };
        for ((_, long), code) in edges.iter().zip(&mut widest) {
            raise(long, code);
        }
        for ((_, long), code) in edges.iter().zip(&mut widest).rev() {
            raise(long, code);
        }
        out.extend(
            own.iter()
                .take(end)
                .skip(start)
                .zip(widest.iter().skip(start - seen.start))
                .map(|(&own, &widest)| own == 0 || widest >= own.saturating_add(RIM_CODES)),
        );
    }
    out
}

/// Puts width code `code` in bits 1..=6 of `v`'s [`SodVertex::decal_tie`], unless it already
/// holds a narrower one, and returns whether it did.
fn narrow(v: &mut SodVertex, code: u8) -> bool {
    let held = (v.decal_tie >> 1) & 0x3F;
    let narrower = held == 0 || code < held;
    if narrower {
        v.decal_tie = (v.decal_tie & (1 | HAS_AXIS)) | (code << 1);
    }
    narrower
}

/// Puts `axis` in `v`'s `smooth_normal` and marks it, unless `v` has a corner normal there to
/// keep.
fn set_axis(v: &mut SodVertex, axis: Vec3) {
    let [x, y, z, slot] = v.smooth_normal;
    if [x, y, z] != [0; 3] && v.decal_tie & HAS_AXIS == 0 {
        return;
    }
    #[expect(clippy::cast_possible_truncation, reason = "a unit vector times 127")]
    let [x, y, z] = axis.to_array().map(|c| (c * 127.0).round() as i8);
    v.smooth_normal = [x, y, z, slot];
    v.decal_tie |= HAS_AXIS;
}

/// A face of the game's narrower than this across, in metres, may be half of a bar:
/// `LOCATION`'s goalposts are 12.5 cm.
const BAR_M: f32 = 0.25;

/// The corner places of `mesh`, if it is a face of the game's narrower than [`BAR_M`].
fn narrow_face(mesh: &SharedMesh) -> Option<Vec<Vec3>> {
    if mesh.authored || mesh.indices.is_empty() {
        return None;
    }
    let at = |i: u32| {
        Vec3::from_array(
            mesh.vertices
                .get(i as usize)
                .map_or([0.0; 3], |v| v.position),
        )
    };
    let narrow = mesh.indices.as_chunks::<3>().0.iter().all(|t| {
        let [a, b, c] = t.map(at);
        let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
        (b - a).cross(c - a).length() < BAR_M * longest
    });
    narrow.then(|| mesh.indices.iter().map(|&i| at(i)).collect())
}

/// For each of `meshes`, whether it is one side of a bar of the game's: a narrow face whose
/// shape holds another across from it, no further off than [`BAR_M`].
pub(crate) fn bar_sides(meshes: &[SharedMesh]) -> Vec<bool> {
    let faces: Vec<Option<Vec<Vec3>>> = meshes.iter().map(narrow_face).collect();
    let mut shapes: BTreeMap<u16, Vec<usize>> = BTreeMap::new();
    for (at, (mesh, face)) in meshes.iter().zip(&faces).enumerate() {
        if face.is_some() {
            shapes.entry(mesh.shape).or_default().push(at);
        }
    }
    let covered =
        |p: &[Vec3], q: &[Vec3]| p.iter().all(|a| q.iter().any(|b| a.distance(*b) <= BAR_M));
    let mut out = vec![false; meshes.len()];
    for of_shape in shapes.values() {
        for &a in of_shape {
            let Some(Some(p)) = faces.get(a) else {
                continue;
            };
            let across = of_shape.iter().any(|&b| {
                b != a
                    && faces
                        .get(b)
                        .and_then(Option::as_ref)
                        .is_some_and(|q| covered(p, q) && covered(q, p))
            });
            if let Some(slot) = out.get_mut(a) {
                *slot = across;
            }
        }
    }
    out
}

/// Takes [`stamp_widths`]' marks off `vertices`, leaving them as they were.
pub(crate) fn unstamp_widths(vertices: &mut [SodVertex]) {
    for v in vertices {
        if v.decal_tie & HAS_AXIS != 0 {
            let [_, _, _, slot] = v.smooth_normal;
            v.smooth_normal = [0, 0, 0, slot];
        }
        v.decal_tie &= 1;
    }
}

/// Gives each corner of the triangles of `indices` that `ours` takes the width code and long
/// axis of the narrowest of them it is in, which the modern look's outline lists read as the
/// part's width and the way it runs.
pub(crate) fn stamp_widths(
    vertices: &mut [SodVertex],
    indices: &[u32],
    ours: impl Fn(u32) -> bool,
) {
    for t in indices.as_chunks::<3>().0 {
        if !ours(t[0]) {
            continue;
        }
        let Some((code, axis)) = width_code(vertices, t) else {
            continue;
        };
        for &i in t {
            if let Some(v) = vertices.get_mut(i as usize)
                && narrow(v, code)
            {
                set_axis(v, axis);
            }
        }
    }
}

/// For each corner of the whole triangles of `triangles` (indices into `vertices`), the index
/// its edges are counted under. A triangle of ours owns its three corners, where the game's
/// decoder shares a polygon's: so in a triangle `shared` takes, corners alike in place,
/// normal and look count as the first of them. Any other corner counts as itself.
///
/// A triangle with two corners in one place, which is a line, keeps its own.
///
/// Places are matched bit for bit: corners cut from one source corner stay so, and a
/// tolerance would reach whole f32 steps of a world's coordinates. Normals, which each
/// triangle works out for itself, are matched to a thousandth, as the decoder's weld does.
pub(crate) fn shared_corners(
    vertices: &[SodVertex],
    triangles: &[u32],
    shared: impl Fn(&[u32; 3]) -> bool,
) -> Vec<u32> {
    // Not sized up front: a world slice may hold few triangles of ours.
    // Every key part is hashed as a whole word: [`EdgeHasher`] is quick only so.
    let mut first = HashMap::<_, u32, BuildHasherDefault<EdgeHasher>>::default();
    let mut counted = Vec::with_capacity(triangles.len());
    for t in triangles.as_chunks::<3>().0 {
        // Adding 0.0 makes -0.0 the same place as 0.0.
        let bits = |p: [f32; 3]| p.map(|c| (c + 0.0).to_bits());
        // A triangle with two corners in one place is a line, which shares nothing: matched,
        // its two long edges would cancel each other, or a face's edge.
        let ours = shared(t) && {
            let [a, b, c] = t.map(|i| vertices.get(i as usize).map(|v| bits(v.position)));
            a != b && b != c && c != a
        };
        counted.extend(t.map(|i| {
            let Some(v) = vertices.get(i as usize).filter(|_| ours) else {
                return i;
            };
            let [x, y, z] = bits(v.position);
            #[expect(clippy::cast_possible_truncation, reason = "a unit vector times 1000")]
            let [nx, ny, nz] = v.normal.map(|c| (c * 1e3).round() as i32);
            let look = u32::from_le_bytes([v.palette_index, v.flags, v.decal_tie, 0]);
            let colour = u32::from_le_bytes(v.true_colour);
            let smooth = u32::from_le_bytes(v.smooth_normal.map(i8::cast_unsigned));
            let key = (x, y, z, nx, ny, nz, look, colour, smooth);
            *first.entry(key).or_insert(i)
        }));
    }
    counted
}

/// `ir` with each mesh node's outline drawn after its triangles, in the same node, and
/// each vertex's apex and shape word ([`Outlined`]): `word`'s entry for each vertex of `ir`
/// (0 past its end), and a line corner its edge end's.
///
/// The outline is every edge exactly one of the node's filled triangles uses ([`outlines`]), where
/// a look that [`outlines_all`] of an authored shape, or any look in a decal node of one, takes
/// the [`shared_corners`] of its triangles with no shape word as one, as a one-pixel screen line whose ends take the colours of the edge's vertices. A polygon's
/// own fan diagonals are used twice, and so is an edge between two coplanar polygons of
/// one colour when the decoder has welded their vertices (`tessellate.rs` welds by position,
/// normal, colour and flags), so neither is outlined. Triangles of line
/// corners are lines already and are left alone. The outline vertices are appended after
/// `ir`'s, whose vertices and vertex windows stay as they were; a mesh node whose windows
/// leave the buffers, which [`SodModelIr::meshes`] already skips, is left empty.
///
/// A painted shape's [`SodModelIr::paint`] places are rebuilt in step: a copied triangle keeps
/// its place, and each edge's four triangles take the place of the triangle using the edge.
///
/// Where `look` does not [`outlines_all`] of `ir`, each line corner carries its triangle's
/// [`width_code`], by which the shader drops the line where the part is wide on the page; an
/// [`unoutlined`] triangle gets no outline, nor does one of [`specks`] in a decal node, whose
/// marks have no rims.
///
/// The lines are wound both ways, like every line; the shader collapses a corner whose
/// apex's triangle faces away, unless the polygon is two-sided, so a back-facing polygon's
/// outline is culled with it as `PLAYONE` culls it.
#[must_use]
pub(crate) fn outlined_with_words(ir: &SodModelIr, word: &[u32], look: Look) -> Outlined {
    outlined_cut(ir, word, look, &[])
}

/// [`outlined_with_words`] of a shape cut at the eye (`crate::eye_clip::cut_actor`), whose
/// vertices lie on the planes `on` gives, one bit each: an edge whose ends share a plane is the
/// cut's own, and gets no outline.
#[must_use]
pub(crate) fn outlined_cut(ir: &SodModelIr, word: &[u32], look: Look, on: &[u8]) -> Outlined {
    let authored = ir.decode().is_none();
    let all = outlines_all(look, authored);
    let triangles: HashMap<_, &[u32]> = ir.meshes().map(|m| (m.node.id, m.indices)).collect();
    let mut out = ir.clone();
    let mut apex = own_apexes(&out);
    let mut words: Vec<u32> = (0..ir.vertices.len())
        .map(|v| word.get(v).copied().unwrap_or(0))
        .collect();
    let mut from: Vec<[u32; 2]> = (0..arena_index(ir.vertices.len()))
        .map(|v| [v, v])
        .collect();
    out.indices = Vec::with_capacity(ir.indices.len().saturating_mul(3));
    let source_places = ir.paint.as_ref().map(|p| p.places.as_slice());
    let mut places = source_places.map(|_| Vec::new());
    for node in &mut out.nodes {
        let NodeKind::Mesh {
            vertex_count,
            index_offset,
            index_count,
            is_decal,
            ..
        } = &mut node.kind
        else {
            continue;
        };
        let source = triangles.get(&node.id).copied().unwrap_or_default();
        // The place of each of `source`'s triangles, numbered from 0 in `source`.
        let first = (*index_offset / 3) as usize;
        let place = |number: usize| {
            source_places
                .and_then(|p| p.get(first.saturating_add(number)))
                .copied()
                .unwrap_or(0)
        };
        if source.is_empty() {
            *vertex_count = 0;
        }
        let start = arena_index(out.indices.len());
        let mut sink = Sink {
            vertices: &mut out.vertices,
            indices: &mut out.indices,
            apex: &mut apex,
            word: &mut words,
            from: &mut from,
            places: places.as_mut(),
            // Our own actors' outlines in the parity look lie at their own depths too.
            aligned: look == Look::Modern || (authored && look == Look::Mode13h),
            facets: look == Look::Modern,
        };
        // The modern look's outlines of ours stay as they are, sized per triangle.
        let counted = if authored && (all || *is_decal) {
            // Gouraud corners, which carry a shape word, are lit one by one.
            let flat = |i: &u32| word.get(*i as usize).is_none_or(|&w| w == 0);
            shared_corners(&ir.vertices, source, |t| t.iter().all(flat))
        } else {
            source.to_vec()
        };
        if *is_decal {
            append_decal_fans(&mut sink, &ir.vertices, source, &counted, !all, on, place);
        } else {
            sink.indices.extend_from_slice(source);
            if let Some(p) = sink.places.as_deref_mut() {
                p.extend((0..source.len() / 3).map(place));
            }
            append_outline(&mut sink, &ir.vertices, source, &counted, !all, on, place);
        }
        *index_offset = start;
        *index_count = arena_index(out.indices.len()).saturating_sub(start);
    }
    if let (Some(paint), Some(places)) = (out.paint.as_mut(), places) {
        paint.places = places;
    }
    Outlined {
        ir: out,
        apex,
        word: words,
        from,
    }
}

/// The buffers an outline is appended to.
struct Sink<'a> {
    vertices: &'a mut Vec<SodVertex>,
    indices: &'a mut Vec<u32>,
    apex: &'a mut Vec<Apex>,
    /// One shape word per vertex of `vertices`.
    word: &'a mut Vec<u32>,
    /// [`Outlined::from`], one entry per vertex of `vertices`.
    from: &'a mut Vec<[u32; 2]>,
    /// A painted shape's place per triangle of `indices`; `None` for any other shape.
    places: Option<&'a mut Vec<u32>>,
    /// Whether an edge's quad is laid out the same way from either face ([`push_segment`]).
    aligned: bool,
    /// Whether an edge of a triangle with no area takes its apex from its polygon's other triangles
    /// ([`facing_edge`]).
    facets: bool,
}

impl Sink<'_> {
    /// Records `count` triangles just appended at `place`, for a painted shape.
    fn placed(&mut self, place: u32, count: usize) {
        if let Some(p) = self.places.as_deref_mut() {
            p.extend(std::iter::repeat_n(place, count));
        }
    }
}

/// Whether the edge from `p` to `q` lies along a plane its shape was cut at ([`outlined_cut`]).
fn cut_edge(on: &[u8], [p, q, _]: [u32; 3]) -> bool {
    let planes = |i: u32| on.get(i as usize).copied().unwrap_or(0);
    planes(p) & planes(q) != 0
}

/// Appends a decal node's `triangles` (indices into `source`) fan by fan, each fan (a run of
/// triangles sharing their first corner, one decoded polygon) followed by its share of the
/// node's outline, so a later decal covers an earlier one's outline as it covers its fill:
/// the decal pass writes no depth to hide it (`[I5]`). Edges and fans are matched by `counted`,
/// each corner's [`shared_corners`] entry. Each line corner carries its triangle's
/// [`width_code`] when `sized`.
fn append_decal_fans(
    sink: &mut Sink<'_>,
    source: &[SodVertex],
    triangles: &[u32],
    counted: &[u32],
    sized: bool,
    on: &[u8],
    place: impl Fn(usize) -> u32,
) {
    let filled = |i: u32| source.get(i as usize).is_some_and(outlines);
    let ends = |p: u32, q: u32| (p.min(q), p.max(q));
    let keys = counted.as_chunks::<3>().0;
    let skip = if sized {
        specks(source, triangles)
    } else {
        Vec::new()
    };
    let mut pending: HashMap<(u32, u32), ([u32; 3], Option<u8>)> =
        numbered_boundary_edges_with_apex(triangles, counted, filled)
            .into_iter()
            .filter(|&(edge, number)| !cut_edge(on, edge) && skip.get(number) != Some(&true))
            .filter_map(|(edge, number)| {
                let t = triangles.as_chunks::<3>().0.get(number)?;
                let k = keys.get(number)?;
                let key = |i: u32| t.iter().zip(k).find(|c| *c.0 == i).map_or(i, |c| *c.1);
                let code = sized
                    .then(|| width_code(source, t))
                    .flatten()
                    .map(|(code, _)| code);
                Some((ends(key(edge[0]), key(edge[1])), (edge, code)))
            })
            .collect();
    let mut number: usize = 0;
    for fan in keys.chunk_by(|a, b| a[0] == b[0]) {
        let drawn = triangles.as_chunks::<3>().0.iter().skip(number);
        for (k, &t) in drawn.take(fan.len()).enumerate() {
            sink.indices.extend(t);
            sink.placed(place(number.saturating_add(k)), 1);
        }
        for (k, &[a, b, c]) in fan.iter().enumerate() {
            for (p, q) in [(a, b), (b, c), (c, a)] {
                let Some((edge, code)) = pending.remove(&ends(p, q)) else {
                    continue;
                };
                let triangle = number.saturating_add(k);
                let edge = if sink.facets {
                    facing_edge(source, triangles, edge, triangle)
                } else {
                    edge
                };
                push_edge(sink, source, edge, code, place(triangle));
            }
        }
        number = number.saturating_add(fan.len());
    }
}

/// Appends the outline of the filled triangles `triangles` (indices into `source`) to
/// `vertices` and `indices`, each corner carrying its triangle's [`width_code`] when `sized`.
fn append_outline(
    sink: &mut Sink<'_>,
    source: &[SodVertex],
    triangles: &[u32],
    counted: &[u32],
    sized: bool,
    on: &[u8],
    place: impl Fn(usize) -> u32,
) {
    let filled = |i: u32| source.get(i as usize).is_some_and(outlines);
    let skip = if sized {
        unoutlined(source, triangles)
    } else {
        Vec::new()
    };
    for (edge, number) in numbered_boundary_edges_with_apex(triangles, counted, filled) {
        let code = triangles
            .as_chunks::<3>()
            .0
            .get(number)
            .filter(|_| sized)
            .and_then(|t| width_code(source, t))
            .map(|(code, _)| code);
        if skip.get(number) == Some(&true) || cut_edge(on, edge) {
            continue;
        }
        let edge = if sink.facets {
            facing_edge(source, triangles, edge, number)
        } else {
            edge
        };
        push_edge(sink, source, edge, code, place(number));
    }
}

/// `edge`, whose apex is the third corner of triangle `number` of `triangles`, or, where that triangle
/// has no area, the corner of its fan furthest to the inside of the edge, so that the edge faces and is
/// lit as its polygon; `edge` itself where the fan has no such corner.
fn facing_edge(source: &[SodVertex], triangles: &[u32], edge: [u32; 3], number: usize) -> [u32; 3] {
    let at = |i: u32| {
        source
            .get(i as usize)
            .map_or(Vec3::ZERO, |v| Vec3::from(v.position))
    };
    let area = |[a, b, c]: [u32; 3]| (at(b) - at(a)).cross(at(c) - at(a));
    let [p, q, _] = edge;
    let along = at(q) - at(p);
    // Twice a triangle's area, as a share of the square of the edge, below which it has none.
    let least = 1e-5 * along.length_squared();
    if area(edge).length() > least {
        return edge;
    }
    let all = triangles.as_chunks::<3>().0;
    let Some(hub) = all.get(number).map(|t| t[0]) else {
        return edge;
    };
    let before = all.iter().take(number).rev().take_while(|t| t[0] == hub);
    let after = all.iter().skip(number).take_while(|t| t[0] == hub);
    let fan: Vec<[u32; 3]> = before.chain(after).copied().collect();
    let facing: Vec3 = fan.iter().map(|&t| area(t)).sum();
    fan.iter()
        .flatten()
        .map(|&r| ([p, q, r], area([p, q, r]).dot(facing.normalize_or_zero())))
        .filter(|&(_, inside)| inside > least)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(edge, |(found, _)| found)
}

/// Appends the boundary edge `[p, q, apex]` (indices into `source`) as a line quad whose
/// corners all take the apex's position and the width code `code`, and whose four triangles
/// take `place`.
fn push_edge(
    sink: &mut Sink<'_>,
    source: &[SodVertex],
    [p, q, r]: [u32; 3],
    code: Option<u8>,
    place: u32,
) {
    let at = |i: u32| source.get(i as usize);
    if let (Some(a), Some(b), Some(c)) = (at(p), at(q), at(r)) {
        let first = sink.vertices.len();
        push_segment(sink.vertices, sink.indices, a, b, sink.aligned);
        if let (Some(code), Some(corners)) = (code, sink.vertices.get_mut(first..)) {
            for v in corners {
                narrow(v, code);
            }
        }
        sink.placed(place, 4);
        let [x, y, z] = c.position;
        sink.apex.resize(sink.vertices.len(), [x, y, z, 0.0]);
        // `push_segment` lays two corners at `a`, then two at `b`.
        let end_word = |i: u32| sink.word.get(i as usize).copied().unwrap_or(0);
        let (wp, wq) = (end_word(p), end_word(q));
        sink.word.extend([wp, wp, wq, wq]);
        sink.from.extend([[p, r], [p, r], [q, r], [q, r]]);
    }
}

/// The outline of the triangles `triangles` as edges between their indices: every edge
/// exactly one of them uses, its ends matched by `counted` ([`shared_corners`], or `triangles`
/// to match indices), in first-use order, each from its first corner to its second,
/// with the number of the triangle that uses it, counted from 0 in `triangles`, so the
/// numbers never decrease.
///
/// A triangle with a corner `outlined` rejects is skipped, neither counted nor outlined.
pub(crate) fn numbered_boundary_edges(
    triangles: &[u32],
    counted: &[u32],
    outlined: impl Fn(u32) -> bool,
) -> Vec<([u32; 2], usize)> {
    numbered_boundary_edges_with_apex(triangles, counted, outlined)
        .into_iter()
        .map(|([p, q, _], number)| ([p, q], number))
        .collect()
}

/// [`numbered_boundary_edges`]' edges and triangle numbers, each edge followed by the third
/// corner of the one triangle using it.
fn numbered_boundary_edges_with_apex(
    triangles: &[u32],
    counted: &[u32],
    outlined: impl Fn(u32) -> bool,
) -> Vec<([u32; 3], usize)> {
    // Each undirected edge's use count, keyed by its sorted ends, in first-use order.
    let corners = triangles.len();
    let mut uses: HashMap<(u32, u32), u32, FxBuild> =
        HashMap::with_capacity_and_hasher(corners / 2, FxBuild::default());
    let mut order: Vec<([u32; 3], usize, (u32, u32))> = Vec::with_capacity(corners / 2);
    let pairs = triangles
        .as_chunks::<3>()
        .0
        .iter()
        .zip(counted.as_chunks::<3>().0);
    for (number, (tri, key)) in pairs.enumerate() {
        if !tri.iter().all(|&i| outlined(i)) {
            continue;
        }
        let [a, b, c] = *tri;
        let [x, y, z] = *key;
        for (edge, (j, k)) in [
            ([a, b, c], (x, y)),
            ([b, c, a], (y, z)),
            ([c, a, b], (z, x)),
        ] {
            let ends = (j.min(k), j.max(k));
            let count = uses.entry(ends).or_insert(0);
            if *count == 0 {
                order.push((edge, number, ends));
            }
            *count = count.saturating_add(1);
        }
    }
    order
        .into_iter()
        .filter(|(.., ends)| uses.get(ends) == Some(&1))
        .map(|(edge, number, _)| (edge, number))
        .collect()
}

/// Appends the segment from `a` to `b` as a line quad, laid out as the decoder lays out a
/// `ZLINETO` (`stunt_core::sod` `push_line`): two corners at each end, one per side, each
/// carrying the vector to the other end in `normal`, wound both ways so back-face culling
/// keeps one.
///
/// When `aligned`, the indices start from the end whose position sorts first, so the two faces
/// of a shared edge lay the same triangles and their depths tie to the bit (#3573): in the
/// modern look, and in the parity look for our own shapes, whose outline depths follow the line
/// there too.
fn push_segment(
    vertices: &mut Vec<SodVertex>,
    indices: &mut Vec<u32>,
    a: &SodVertex,
    b: &SodVertex,
    aligned: bool,
) {
    let ab = [
        b.position[0] - a.position[0],
        b.position[1] - a.position[1],
        b.position[2] - a.position[2],
    ];
    let ba = ab.map(|d| -d);
    let corner = |end: &SodVertex, to_other: [f32; 3], bits: u8| SodVertex {
        normal: to_other,
        flags: (end.flags & !LINE_FLAGS) | VERTEX_FLAG_LINE | bits,
        ..*end
    };
    let p = arena_index(vertices.len());
    vertices.extend([
        corner(a, ab, 0),
        corner(a, ab, VERTEX_FLAG_LINE_SIDE),
        corner(b, ba, VERTEX_FLAG_LINE_END | VERTEX_FLAG_LINE_SIDE),
        corner(b, ba, VERTEX_FLAG_LINE_END),
    ]);
    let [q, r, s] = [1, 2, 3].map(|k| p.saturating_add(k));
    let [p, q, r, s] = if aligned && b.position < a.position {
        [s, r, q, p]
    } else {
        [p, q, r, s]
    };
    indices.extend([p, q, r, p, r, s, p, r, q, p, s, r]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::VisibilityCondition;
    use stunt_core::sod::{
        DecodeMode, OP_COLOR, OP_ID, OP_POLYZ, OP_RETURN, OP_VECTORS, decode_sod,
    };

    fn vertex(position: [f32; 3], palette_index: u8) -> SodVertex {
        SodVertex {
            position,
            normal: [0.0, 0.0, 1.0],
            palette_index,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        }
    }

    /// A quad split into two triangles along its diagonal, as the decoder fans it.
    fn quad() -> SodModelIr {
        let mut ir = SodModelIr::new("QUAD");
        ir.vertices = vec![
            vertex([0.0, 0.0, 0.0], 7),
            vertex([1.0, 0.0, 0.0], 7),
            vertex([1.0, 1.0, 0.0], 9),
            vertex([0.0, 1.0, 0.0], 7),
        ];
        ir.indices = vec![0, 1, 2, 0, 2, 3];
        ir.allocate_node(
            "BASE",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 4,
                index_offset: 0,
                index_count: 6,
                is_decal: false,
            },
        );
        ir
    }

    /// A still quad and a wheel's quad beside it, turning about `x`.
    fn wheeled() -> SodModelIr {
        let mut ir = quad();
        for v in quad().vertices {
            let [x, y, z] = v.position;
            ir.vertices.push(vertex([x + 2.0, y, z], v.palette_index));
        }
        ir.indices.extend(quad().indices.iter().map(|i| i + 4));
        ir.allocate_node(
            "WHEEL",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 4,
                vertex_count: 4,
                index_offset: 6,
                index_count: 6,
                is_decal: true,
            },
        );
        ir.allocate_node(
            "HUB",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::ArticulatedJoint {
                joint_tag: String::new(),
                rest_matrix: [0.0; 16],
                turn: Some(JointTurn {
                    operand: ROLL_OPERAND,
                    pivot: [2.5, 0.5, 0.0],
                    axis: [1.0, 0.0, 0.0],
                    vertex_offset: 4,
                    vertex_count: 4,
                }),
            },
        );
        ir
    }

    /// Turning the outline at rest gives the outline of the turned shape.
    #[test]
    fn a_turned_outline_is_the_outline_of_the_turned_shape() {
        let ir = wheeled();
        let bank = AngleBank::REST.with(ROLL_OPERAND, 0x2000);
        let posed = stunt_core::sod::pose_joints(&ir, bank).expect("posable");
        for look in [Look::Mode13h, Look::Modern] {
            let want = outlined_with_words(&posed, &[], look);
            let got = turned(&outlined_with_words(&ir, &[], look), bank).expect("a wheel");
            assert_eq!(got.ir.indices, want.ir.indices);
            assert_eq!(got.ir.vertices.len(), want.ir.vertices.len());
            let near = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
            for (g, w) in got.ir.vertices.iter().zip(&want.ir.vertices) {
                assert!(near(&g.position, &w.position), "{g:?} {w:?}");
                assert!(near(&g.normal, &w.normal), "{g:?} {w:?}");
                assert_eq!((g.flags, g.decal_tie), (w.flags, w.decal_tie));
                let off = g.smooth_normal.iter().zip(w.smooth_normal);
                assert!(
                    off.map(|(&g, w)| g.abs_diff(w)).all(|d| d <= 1),
                    "{g:?} {w:?}"
                );
            }
            for (g, w) in got.apex.iter().zip(&want.apex) {
                assert!(near(g, w), "{g:?} {w:?}");
            }
        }
        assert!(turned(&outlined(&quad()), bank).is_none(), "no wheel");
    }

    /// A ranked filled vertex's apex is its rank sphere; a ranked line corner's, an unranked
    /// vertex's and an outline corner's stay points with no radius.
    #[test]
    fn a_ranked_filled_vertex_carries_its_rank_sphere() {
        let mut ir = quad();
        for v in &mut ir.vertices[..3] {
            v.list_rank = 1;
        }
        ir.vertices[2].flags |= VERTEX_FLAG_LINE;
        ir.rank_spheres.push(stunt_core::contracts::RankSphere {
            vertices: 0..4,
            centre: [0.5, 0.5, 0.0],
            radius: 0.75,
        });
        let apex = own_apexes(&ir);
        assert_eq!(apex[0], [0.5, 0.5, 0.0, 0.75]);
        assert_eq!(apex[1], [0.5, 0.5, 0.0, 0.75]);
        assert_eq!(
            apex[2],
            [1.0, 1.0, 0.0, 0.0],
            "a line corner keeps its own point"
        );
        assert_eq!(
            apex[3],
            [0.0, 1.0, 0.0, 0.0],
            "an unranked vertex keeps its own point"
        );

        ir.vertices[2].flags &= !VERTEX_FLAG_LINE;
        let out = outlined(&ir);
        assert_eq!(out.apex[2], [0.5, 0.5, 0.0, 0.75]);
        assert!(out.apex[4..].iter().all(|a| a[3] == 0.0));
    }

    #[test]
    fn a_quad_gets_its_four_edges_not_its_diagonal() {
        let ir = quad();
        let out = outlined(&ir).ir;
        // The two triangles, then four line quads of four corners and twelve indices.
        assert_eq!(out.vertices.len(), 4 + 4 * 4);
        assert_eq!(out.indices.len(), 6 + 4 * 12);
        assert_eq!(&out.indices[..6], &*ir.indices);
        let mesh = out.meshes().next().expect("the quad's node");
        assert_eq!(mesh.indices.len(), out.indices.len());
        let (lines, rest) = out.vertices[4..].as_chunks::<4>();
        assert!(rest.is_empty());
        assert!(
            lines
                .iter()
                .flatten()
                .all(|v| v.flags & VERTEX_FLAG_LINE != 0)
        );
        let at = |v: &SodVertex, p: [f32; 3]| {
            v.position.iter().zip(p).all(|(a, b)| (a - b).abs() < 1e-6)
        };
        // No line runs along the diagonal from vertex 0 to vertex 2.
        let diagonal = lines.iter().any(|[a, _, b, _]| {
            (at(a, [0.0, 0.0, 0.0]) && at(b, [1.0, 1.0, 0.0]))
                || (at(b, [0.0, 0.0, 0.0]) && at(a, [1.0, 1.0, 0.0]))
        });
        assert!(!diagonal);
        // An end takes its vertex's colour, so the edge into vertex 2 runs from 7 to 9.
        let [start, _, end, _] = lines
            .iter()
            .find(|[a, ..]| at(a, [1.0, 0.0, 0.0]))
            .expect("the edge from vertex 1 to vertex 2");
        assert_eq!((start.palette_index, end.palette_index), (7, 9));
        assert!(at(
            &SodVertex {
                position: start.normal,
                ..*start
            },
            [0.0, 1.0, 0.0]
        ));
    }

    /// [`quad`] in one colour with each triangle owning its three corners, as an open model's do.
    fn unshared_quad() -> SodModelIr {
        let mut ir = quad();
        ir.vertices = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [-0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ]
        .map(|p| vertex(p, 7))
        .to_vec();
        ir.indices = (0..6).collect();
        let NodeKind::Mesh { vertex_count, .. } = &mut ir.nodes[0].kind else {
            unreachable!("the quad's node is a mesh")
        };
        *vertex_count = 6;
        ir
    }

    fn lines(out: &Outlined) -> usize {
        out.ir
            .vertices
            .iter()
            .filter(|v| v.flags & VERTEX_FLAG_LINE != 0)
            .count()
            / 4
    }

    #[test]
    fn corners_of_ours_in_one_place_and_look_share_their_edges() {
        assert_eq!(lines(&outlined(&unshared_quad())), 4);

        let mut two_colours = unshared_quad();
        for v in &mut two_colours.vertices[3..] {
            v.palette_index = 9;
        }
        assert_eq!(lines(&outlined(&two_colours)), 6);

        // A triangle with two corners in one place is a line, outlined as it is.
        let mut segment = unshared_quad();
        segment.vertices[2] = segment.vertices[1];
        segment.indices.truncate(3);
        let NodeKind::Mesh { index_count, .. } = &mut segment.nodes[0].kind else {
            unreachable!("the quad's node is a mesh")
        };
        *index_count = 3;
        assert_eq!(lines(&outlined(&segment)), 3);

        // The two halves of a slanted face can have normals a rounding step apart.
        let mut slanted = unshared_quad();
        for (k, v) in slanted.vertices.iter_mut().enumerate() {
            v.normal = [0.6, 0.0, if k < 3 { 0.8 } else { f32::next_up(0.8) }];
        }
        assert_eq!(lines(&outlined(&slanted)), 4);

        // Gouraud corners are lit one by one, so they are not shared.
        let gouraud = outlined_with_words(&unshared_quad(), &[1; 6], Look::Mode13h);
        assert_eq!(lines(&gouraud), 6);
    }

    #[test]
    fn a_decal_fan_of_ours_shares_its_corners_too() {
        let mut ir = unshared_quad();
        let NodeKind::Mesh { is_decal, .. } = &mut ir.nodes[0].kind else {
            unreachable!("the quad's node is a mesh")
        };
        *is_decal = true;
        assert_eq!(lines(&outlined(&ir)), 4);
    }

    #[test]
    fn boundary_edges_skip_the_diagonal_and_rejected_triangles() {
        let ir = quad();
        let edges = numbered_boundary_edges(&ir.indices, &ir.indices, |_| true);
        assert_eq!(
            edges,
            vec![([0, 1], 0), ([1, 2], 0), ([2, 3], 1), ([3, 0], 1)]
        );
        // Rejecting vertex 1 drops the first triangle, so the diagonal is the second's edge.
        let edges = numbered_boundary_edges(&ir.indices, &ir.indices, |i| i != 1);
        assert_eq!(edges, vec![([0, 2], 1), ([2, 3], 1), ([3, 0], 1)]);
    }

    #[test]
    fn an_edge_three_triangles_use_is_not_outlined() {
        let edges = numbered_boundary_edges(
            &[0, 1, 2, 1, 0, 3, 0, 1, 4],
            &[0, 1, 2, 1, 0, 3, 0, 1, 4],
            |_| true,
        );
        assert_eq!(
            edges,
            vec![
                ([1, 2], 0),
                ([2, 0], 0),
                ([0, 3], 1),
                ([3, 1], 1),
                ([1, 4], 2),
                ([4, 0], 2),
            ]
        );
    }

    /// Asserts that `ir`'s outline corners each carry the apex of the quad triangle their edge
    /// bounds: triangle 0-1-2 owns edges 0-1 and 1-2, triangle 0-2-3 owns 2-3 and 3-0.
    fn assert_quad_apexes(ir: &SodModelIr) {
        let out = outlined(ir);
        assert_eq!(out.apex.len(), out.ir.vertices.len());
        let bits = |p: [f32; 3]| p.map(f32::to_bits);
        let point = |a: &Apex| [a[0], a[1], a[2]];
        // The triangles' own vertices keep their positions, with no radius.
        for (v, apex) in out.ir.vertices.iter().zip(&out.apex).take(4) {
            assert_eq!(bits(v.position), bits(point(apex)));
            assert_eq!(apex[3], 0.0);
        }
        let expected = [2, 0, 0, 2].map(|i: usize| bits(ir.vertices[i].position));
        let (lines, rest) = out.apex[4..].as_chunks::<4>();
        assert!(rest.is_empty());
        assert_eq!(lines.len(), expected.len());
        for (corners, want) in lines.iter().zip(expected) {
            assert!(
                corners
                    .iter()
                    .all(|c| bits(point(c)) == want && c[3] == 0.0)
            );
        }
    }

    #[test]
    fn each_outline_corner_carries_its_triangles_third_vertex() {
        assert_quad_apexes(&quad());
    }

    #[test]
    fn a_decal_outline_carries_its_apex_too() {
        let mut ir = quad();
        if let Some(NodeKind::Mesh { is_decal, .. }) = ir.nodes.first_mut().map(|n| &mut n.kind) {
            *is_decal = true;
        }
        assert_quad_apexes(&ir);
    }

    /// The apex of each outline edge, in x and y steps of 1 m, of a decoded shape of one polygon
    /// with its corners at those steps, fanned from the first, in `look`.
    fn fan_apexes(corners: &[[i16; 2]], look: Look) -> Vec<[i16; 2]> {
        let count = u16::try_from(corners.len()).expect("a few corners");
        let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, count, 0];
        words.extend(
            corners
                .iter()
                .flat_map(|&[x, y]| [x, y, 0])
                .map(i16::cast_unsigned),
        );
        words.extend([OP_COLOR, 7, OP_POLYZ, count]);
        words.extend((0..count).map(|n| n * 12));
        words.push(OP_RETURN);
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let ir = decode_sod(&bytes, "FAN", None, DecodeMode::Strict).expect("the fan decodes");
        let step = ir.vertices[1].position[0] - ir.vertices[0].position[0];
        let out = outlined_with_words(&ir, &[], look);
        let (lines, _) = out.apex[ir.vertices.len()..].as_chunks::<4>();
        #[expect(clippy::cast_possible_truncation, reason = "whole steps")]
        lines
            .iter()
            .map(|c| [c[0][0], c[0][1]].map(|m| (m / step).round() as i16))
            .collect()
    }

    /// Edges 0-1 and 1-2 bound a triangle with no area, so they take the corner off their line.
    #[test]
    fn an_edge_of_a_triangle_with_no_area_takes_its_polygons_corner_in_the_modern_look() {
        let corners = [[0, 0], [1, 0], [2, 0], [0, 1]];
        let modern = fan_apexes(&corners, Look::Modern);
        assert_eq!(modern, [[0, 1], [0, 1], [0, 0], [2, 0]]);
        let parity = fan_apexes(&corners, Look::Mode13h);
        assert_eq!(parity, [[2, 0], [0, 0], [0, 0], [2, 0]]);
    }

    #[test]
    fn a_polygon_that_is_all_one_line_keeps_its_own_apexes() {
        let corners = [[0, 0], [1, 0], [2, 0], [3, 0]];
        assert_eq!(
            fan_apexes(&corners, Look::Modern),
            fan_apexes(&corners, Look::Mode13h)
        );
    }

    #[test]
    fn a_two_sided_polygons_outline_keeps_its_two_sided_bit() {
        let mut ir = quad();
        for v in &mut ir.vertices {
            v.flags |= TWO_SIDED;
        }
        let out = outlined(&ir);
        assert!(
            out.ir.vertices[4..]
                .iter()
                .all(|v| v.flags & TWO_SIDED != 0)
        );
    }

    /// `SodVertex::flags` bit 1, a two-sided polygon (`SodVertex::flags`).
    const TWO_SIDED: u8 = 0x02;

    #[test]
    fn a_polygon_marked_crisp_is_not_outlined() {
        let mut vertex: SodVertex = bytemuck::Zeroable::zeroed();
        assert!(outlines(&vertex));
        vertex.flags = VERTEX_FLAG_NO_OUTLINE;
        assert!(!outlines(&vertex));
    }

    /// `0xD11D` fills a disc's rows and spans exactly, so a disc, decal or not, gets no
    /// outline; a filled polygon beside it still does.
    #[test]
    fn a_disc_is_not_outlined() {
        for decal in [false, true] {
            let mut ir = quad();
            if let Some(NodeKind::Mesh { is_decal, .. }) = ir.nodes.first_mut().map(|n| &mut n.kind)
            {
                *is_decal = decal;
            }
            for v in &mut ir.vertices {
                v.flags |= VERTEX_FLAG_DISC;
            }
            let out = outlined(&ir).ir;
            assert_eq!(out.vertices.len(), 4, "decal {decal}");
            assert_eq!(out.indices, ir.indices, "decal {decal}");
        }
        assert_eq!(outlined(&quad()).ir.vertices.len(), 4 + 4 * 4);
    }

    /// The modern look outlines the game's shapes, which carry a decode record, and only the
    /// thin parts of ours, its decals sized the same way.
    #[test]
    fn the_modern_look_sizes_the_outlines_of_ours_their_decals_included() {
        let decoded = decode_sod(
            include_bytes!("../../../tests/fixtures/synthetic_minimal.sod"),
            "MINIMAL",
            None,
            DecodeMode::Strict,
        )
        .expect("the fixture decodes");
        let mut pole = quad();
        for v in &mut pole.vertices {
            v.position = [v.position[0] * 0.2, v.position[1] * 10.0, 0.0];
        }
        let mut mark = pole.clone();
        if let Some(NodeKind::Mesh { is_decal, .. }) = mark.nodes.first_mut().map(|n| &mut n.kind) {
            *is_decal = true;
        }
        for look in [Look::Mode13h, Look::Modern, Look::Diagnostic] {
            let modern = look == Look::Modern;
            let outlined = |ir: &SodModelIr| crate::gouraud::outlined_shape(ir, look).0.ir;
            let codes = |ir: &SodModelIr, from: usize| -> Vec<u8> {
                ir.vertices[from..]
                    .iter()
                    .map(|v| v.decal_tie >> 1)
                    .collect()
            };
            let game = outlined(&decoded);
            assert!(game.vertices.len() > decoded.vertices.len(), "{look:?}");
            assert!(codes(&game, 0).iter().all(|&c| c == 0), "decoded, {look:?}");
            let ours = outlined(&pole);
            // Four edges of four corners, each with the pole's 0.2 m: code 18.
            let code = if modern { 18 } else { 0 };
            assert_eq!(codes(&ours, 4), [code; 16], "{look:?}");
            assert_eq!(codes(&ours, 0)[..4], [0; 4], "{look:?}");
            let marked = outlined(&mark);
            assert_eq!(codes(&marked, 4), [code; 16], "decal, {look:?}");
        }
    }

    /// `quad` with each triangle owning its corners, as our models' polygons do.
    fn split_quad() -> SodModelIr {
        let mut ir = quad();
        ir.vertices = ir
            .indices
            .iter()
            .map(|&i| ir.vertices[i as usize])
            .collect();
        ir.indices = (0..6).collect();
        if let Some(NodeKind::Mesh { vertex_count, .. }) = ir.nodes.first_mut().map(|n| &mut n.kind)
        {
            *vertex_count = 6;
        }
        ir
    }

    /// A decal of ours in the modern look outlines its boundary, not its diagonal, and a
    /// narrow mark beside a wide one keeps its outline.
    #[test]
    fn a_modern_decal_of_ours_outlines_its_boundary_alone() {
        let mut ir = split_quad();
        if let Some(NodeKind::Mesh { is_decal, .. }) = ir.nodes.first_mut().map(|n| &mut n.kind) {
            *is_decal = true;
        }
        let out = outlined_with_words(&ir, &[], Look::Modern).ir;
        assert_eq!(out.vertices.len(), 6 + 4 * 4);
        assert!(out.vertices[6..].iter().all(|v| v.decal_tie >> 1 != 0));

        // A 1 m quad with a 1 cm strip along its right side.
        let strip = [
            [1.0, 0.0],
            [1.01, 0.0],
            [1.01, 1.0],
            [1.0, 0.0],
            [1.01, 1.0],
            [1.0, 1.0],
        ];
        ir.vertices.extend(strip.map(|[x, y]| SodVertex {
            position: [x, y, 0.0],
            palette_index: 7,
            ..ir.vertices[0]
        }));
        ir.indices.extend(6..12);
        if let Some(NodeKind::Mesh {
            vertex_count,
            index_count,
            ..
        }) = ir.nodes.first_mut().map(|n| &mut n.kind)
        {
            (*vertex_count, *index_count) = (12, 12);
        }
        let out = outlined_with_words(&ir, &[], Look::Modern).ir;
        assert_eq!(out.vertices.len(), 12 + 8 * 4);
    }

    /// A speck, such as a wheel's hub hole, would grow into a blot under an outline, so in the
    /// modern look it gets none; the parity look outlines it as before.
    #[test]
    fn a_decal_speck_of_ours_gets_no_modern_outline() {
        let mut ir = split_quad();
        for v in &mut ir.vertices {
            v.position = v.position.map(|c| c * 0.1);
        }
        if let Some(NodeKind::Mesh { is_decal, .. }) = ir.nodes.first_mut().map(|n| &mut n.kind) {
            *is_decal = true;
        }
        let vertices = |look| outlined_with_words(&ir, &[], look).ir.vertices.len();
        assert_eq!(vertices(Look::Modern), 6);
        assert_eq!(vertices(Look::Mode13h), 6 + 4 * 4);
    }

    #[test]
    fn stamped_widths_keep_the_narrowest_part_and_the_decal_tie() {
        let mut ir = quad();
        let second: Vec<SodVertex> = ir
            .vertices
            .iter()
            .map(|v| SodVertex {
                position: [v.position[0] * 0.02, v.position[1], v.position[2]],
                ..*v
            })
            .collect();
        ir.vertices.extend(second);
        ir.vertices[0].decal_tie = 1;
        // A 1 m quad, 0.7 m across its diagonal, a 2 cm one sharing its first corner, and nothing on a skipped one.
        let indices = [0, 1, 2, 0, 2, 3, 0, 5, 6, 0, 6, 7];
        stamp_widths(&mut ir.vertices, &indices, |i| i == 0);
        let codes: Vec<u8> = ir
            .vertices
            .iter()
            .map(|v| (v.decal_tie >> 1) & 0x3F)
            .collect();
        assert_eq!(codes[0], 5);
        assert_eq!(codes[1..4], [26; 3]);
        assert_eq!(codes[4], 0);
        assert_eq!(codes[5..], [5; 3]);
        assert_eq!(ir.vertices[0].decal_tie & 1, 1);
        // The narrow quad's long axis is its diagonal, near `y`, and unstamping leaves all as it was.
        assert_eq!(ir.vertices[5].smooth_normal[1].unsigned_abs(), 127);
        unstamp_widths(&mut ir.vertices);
        assert_eq!(ir.vertices[0].decal_tie, 1);
        assert!(ir.vertices[1..].iter().all(|v| v.decal_tie == 0));
        assert!(ir.vertices.iter().all(|v| v.smooth_normal == [0; 4]));
    }

    /// Two faces' outlines on the edge they share are laid corner for corner alike in the
    /// modern look, so that their depths tie exactly; other looks keep the order each face
    /// crosses it in (#3573).
    #[test]
    fn the_modern_look_lays_a_shared_edges_two_outlines_alike() {
        let mut ir = SodModelIr::new("TWO");
        ir.vertices = vec![
            vertex([0.0, 0.0, 0.0], 7),
            vertex([0.0, 1.0, 0.0], 7),
            vertex([-1.0, 0.0, 0.0], 7),
            vertex([0.0, 1.0, 0.0], 9),
            vertex([0.0, 0.0, 0.0], 9),
            vertex([1.0, 0.0, 0.0], 9),
        ];
        ir.indices = vec![0, 2, 1, 3, 5, 4];
        ir.allocate_node(
            "BASE",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 6,
                index_offset: 0,
                index_count: 6,
                is_decal: false,
            },
        );
        // The corners each outline's twelve indices name, for the two on the shared edge.
        let shared = |look| {
            let out = outlined_with_words(&ir, &[], look).ir;
            out.indices[6..]
                .as_chunks::<12>()
                .0
                .iter()
                .map(|strip| {
                    strip
                        .iter()
                        .map(|&i| {
                            let v = out.vertices[i as usize];
                            (v.position, v.flags & VERTEX_FLAG_LINE_SIDE)
                        })
                        .collect::<Vec<_>>()
                })
                .filter(|corners| corners.iter().all(|(p, _)| p[0] == 0.0))
                .collect::<Vec<_>>()
        };
        let modern = shared(Look::Modern);
        assert_eq!(modern.len(), 2);
        assert_eq!(modern[0], modern[1]);
        let ours = shared(Look::Mode13h);
        assert_eq!(ours[0], ours[1]);
        let diagnostic = shared(Look::Diagnostic);
        assert_ne!(diagnostic[0], diagnostic[1]);
        let out = outlined_with_words(&ir, &[], Look::Diagnostic).ir;
        let [p, q, r, s] = [0, 1, 2, 3].map(|k| 6 + k);
        assert_eq!(out.indices[6..18], [p, q, r, p, r, s, p, r, q, p, s, r]);
    }

    #[test]
    fn lines_are_not_outlined_again() {
        let ir = outlined(&quad()).ir;
        let twice = outlined(&ir).ir;
        assert_eq!(twice.vertices.len(), ir.vertices.len() + 4 * 4);
    }

    /// Two unwelded quads, as a painted decode lays them out, at places 0 and 1.
    fn painted_quads(decal: bool) -> SodModelIr {
        let mut ir = quad();
        let second: Vec<SodVertex> = ir
            .vertices
            .iter()
            .map(|v| SodVertex {
                position: [v.position[0] + 1.0, v.position[1], v.position[2]],
                ..*v
            })
            .collect();
        ir.vertices.extend(second);
        ir.indices.extend([4, 5, 6, 4, 6, 7]);
        if let Some(NodeKind::Mesh {
            vertex_count,
            index_count,
            is_decal,
            ..
        }) = ir.nodes.first_mut().map(|n| &mut n.kind)
        {
            *vertex_count = 8;
            *index_count = 12;
            *is_decal = decal;
        }
        ir.paint = Some(stunt_core::contracts::ListPaint {
            places: vec![0, 0, 1, 1],
            sorts: Vec::new(),
        });
        ir
    }

    /// Each outline triangle takes its polygon's place, base or decal, and every triangle
    /// keeps one.
    #[test]
    fn a_painted_outline_takes_its_polygons_place() {
        for decal in [false, true] {
            let out = outlined(&painted_quads(decal)).ir;
            let places = &out.paint.as_ref().expect("painted").places;
            assert_eq!(places.len(), out.indices.len() / 3, "decal {decal}");
            // The first quad's fill and four edges, then the second's (decal) or both fills
            // then both outlines (base).
            let want: Vec<u32> = if decal {
                [vec![0; 2 + 16], vec![1; 2 + 16]].concat()
            } else {
                [vec![0, 0, 1, 1], vec![0; 16], vec![1; 16]].concat()
            };
            assert_eq!(places, &want, "decal {decal}");
        }
    }
}
