//! Gated props a shared build keeps out of the world mesh: each a node over a shared shape
//! mesh at its placement, and the expansion back to the mesh the bake would have built.
//!
//! A `WORLD_GATED` node, from the shape's shared decode and not ground-snapped, holds a shape
//! mesh's triangles off the ground plane; its flat ones are ground nodes. It need not hold its
//! own copy of the vertices: they are those of a mesh shared by every placement that lays the
//! same triangles flat, moved by [`placed_position`]. Such a node stays in the world's IR
//! with an empty window at the offsets its geometry would have had, and [`UnbakedProps`]
//! names its mesh and placement
//! (`docs/adr/0060-the-static-world-is-streamed-each-frame-not-uploaded.md`).

use std::collections::HashMap;

use crate::contracts::{
    NodeId, NodeKind, RankSphere, ShapeExtent, SodModelIr, SodVertex, arena_index,
};

use super::mesh::PropRun;

/// Where a shape-local point `local` lies when its shape stands at `pos` on ground height
/// `base_y`: the bake's own addition, so a replay of it is bit-identical to the baked vertex.
///
/// The sum runs left to right, `(local + pos) + base_y` on y; the baked vertices are this sum,
/// and a regrouped one rounds differently in `f32`.
#[must_use]
pub fn placed_position(local: [f32; 3], pos: [f32; 3], base_y: f32) -> [f32; 3] {
    [
        local[0] + pos[0],
        local[1] + pos[1] + base_y,
        local[2] + pos[2],
    ]
}

/// A shape mesh's triangles off the ground plane, as a gated placement draws them.
///
/// It holds the used vertices in first-use order (shape-local positions, scenery class
/// `SCENERY_PROP`), indices into them, and the shape's rank sphere, if it has one, in shape
/// space.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SharedMesh {
    /// Resource ID of the shape.
    pub shape: u16,
    /// [`PropRun::authored`] of the model the mesh came from.
    pub authored: bool,
    /// The vertices the mesh's triangles use, in the order they first use them.
    pub vertices: Vec<SodVertex>,
    /// The mesh's triangles, as indices into [`Self::vertices`].
    pub indices: Vec<u32>,
    /// The shape's rank sphere as `(centre, radius)`, when it is drawn in list order.
    pub rank_sphere: Option<([f32; 3], f32)>,
}

/// One node of the world's IR whose geometry is a [`SharedMesh`] at a placement.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UnbakedNode {
    /// The node, whose mesh window is empty and sits where the geometry would be.
    pub node: NodeId,
    /// Its mesh, as an index into [`UnbakedProps::meshes`].
    pub mesh: u32,
    /// Where the shape's origin stands, before the ground height.
    pub pos: [f32; 3],
    /// The ground height the bake lifts the shape by.
    pub base_y: f32,
    /// Where its placed rank sphere goes among the IR's `rank_spheres`, counted before any
    /// other node's here is inserted; meaningful only when the mesh has a sphere.
    pub rank_sphere_at: u32,
}

/// The gated props a shared build keeps out of its mesh, and the meshes they share.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UnbakedProps {
    /// The shared meshes, each drawn by one or more of [`Self::nodes`].
    pub meshes: Vec<SharedMesh>,
    /// The nodes, in ascending node order.
    pub nodes: Vec<UnbakedNode>,
}

/// One node's geometry as the bake would splice it into the arenas.
struct Splice<'a> {
    node: &'a UnbakedNode,
    mesh: &'a SharedMesh,
    /// The node's window offsets in the remainder.
    vertex_at: u32,
    index_at: u32,
    /// The node's first vertex and index in the expanded arenas.
    vertex_start: u32,
    index_start: u32,
}

#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
impl UnbakedProps {
    /// The vertices and indices the expanded mesh holds: `ir`'s plus every node's mesh.
    #[must_use]
    pub fn baked_counts(&self, ir: &SodModelIr) -> (usize, usize) {
        self.nodes
            .iter()
            .filter_map(|node| self.meshes.get(node.mesh as usize))
            .fold((ir.vertices.len(), ir.indices.len()), |(v, i), mesh| {
                (v + mesh.vertices.len(), i + mesh.indices.len())
            })
    }

    /// The extent of every vertex of the expanded mesh, without expanding it; `None` when it
    /// has none.
    #[must_use]
    pub fn baked_extent(&self, ir: &SodModelIr) -> Option<ShapeExtent> {
        let own: Vec<Option<ShapeExtent>> = self
            .meshes
            .iter()
            .map(|mesh| extent_of(mesh.vertices.iter().map(|v| v.position)))
            .collect();
        let mut total = extent_of(ir.vertices.iter().map(|v| v.position));
        for node in &self.nodes {
            let Some(Some(local)) = own.get(node.mesh as usize) else {
                continue;
            };
            // `f32` addition keeps order, so the placed box is the box of the placed vertices.
            let min = placed_position(local.min, node.pos, node.base_y);
            let max = placed_position(local.max, node.pos, node.base_y);
            let all = total.get_or_insert(ShapeExtent {
                min,
                max,
                radius: 0.0,
            });
            for ((lo, hi), (a, b)) in all
                .min
                .iter_mut()
                .zip(&mut all.max)
                .zip(min.into_iter().zip(max))
            {
                *lo = lo.min(a);
                *hi = hi.max(b);
            }
            // No vertex is farther than the box's farthest corner, by the same rounding.
            let ([ax, ay, az], [bx, by, bz]) = (min.map(f32::abs), max.map(f32::abs));
            let far = distance([ax.max(bx), ay.max(by), az.max(bz)]);
            if far <= all.radius {
                continue;
            }
            if let Some(mesh) = self.meshes.get(node.mesh as usize) {
                all.radius = mesh
                    .vertices
                    .iter()
                    .map(|v| distance(placed_position(v.position, node.pos, node.base_y)))
                    .fold(all.radius, f32::max);
            }
        }
        total
    }

    /// `ir` and its `prop_runs` with every node's geometry spliced back in: the mesh and runs
    /// the bake builds when it keeps no node out.
    #[must_use]
    pub fn expand(&self, ir: &SodModelIr, prop_runs: &[PropRun]) -> (SodModelIr, Vec<PropRun>) {
        let splices = self.splices(ir);
        // Remainder vertex `x` moves past every node spliced at or before it; so does
        // remainder index position `x`.
        let vertex_starts: Vec<u32> = splices.iter().map(|s| s.vertex_at).collect();
        let index_starts: Vec<u32> = splices.iter().map(|s| s.index_at).collect();
        let vertex_added = running_totals(&splices, |s| s.mesh.vertices.len());
        let index_added = running_totals(&splices, |s| s.mesh.indices.len());
        let shift = |starts: &[u32], added: &[u32], x: u32| {
            x + added
                .get(starts.partition_point(|&at| at <= x))
                .copied()
                .unwrap_or(0)
        };
        let shift_vertex = |x: u32| shift(&vertex_starts, &vertex_added, x);
        let shift_index = |x: u32| shift(&index_starts, &index_added, x);

        let mut out = ir.clone();
        let (vertex_total, index_total) = self.baked_counts(ir);
        out.vertices = Vec::with_capacity(vertex_total);
        out.indices = Vec::with_capacity(index_total);
        out.rank_spheres = Vec::new();
        let (mut vertex_cursor, mut index_cursor) = (0usize, 0usize);
        for s in &splices {
            let (vertex_at, index_at) = (s.vertex_at as usize, s.index_at as usize);
            out.vertices
                .extend_from_slice(ir.vertices.get(vertex_cursor..vertex_at).unwrap_or(&[]));
            out.indices.extend(
                ir.indices
                    .get(index_cursor..index_at)
                    .unwrap_or(&[])
                    .iter()
                    .map(|&i| shift_vertex(i)),
            );
            (vertex_cursor, index_cursor) = (vertex_at, index_at);
            out.vertices
                .extend(s.mesh.vertices.iter().map(|v| SodVertex {
                    position: placed_position(v.position, s.node.pos, s.node.base_y),
                    ..*v
                }));
            out.indices
                .extend(s.mesh.indices.iter().map(|&i| i + s.vertex_start));
        }
        out.vertices
            .extend_from_slice(ir.vertices.get(vertex_cursor..).unwrap_or(&[]));
        out.indices.extend(
            ir.indices
                .get(index_cursor..)
                .unwrap_or(&[])
                .iter()
                .map(|&i| shift_vertex(i)),
        );

        let by_node: HashMap<u32, usize> = (0..)
            .zip(&splices)
            .map(|(k, s)| (s.node.node.0, k))
            .collect();
        for node in &mut out.nodes {
            let NodeKind::Mesh {
                vertex_offset,
                vertex_count,
                index_offset,
                index_count,
                ..
            } = &mut node.kind
            else {
                continue;
            };
            if let Some(s) = by_node.get(&node.id.0).and_then(|&k| splices.get(k)) {
                *vertex_offset = s.vertex_start;
                *vertex_count = arena_index(s.mesh.vertices.len());
                *index_offset = s.index_start;
                *index_count = arena_index(s.mesh.indices.len());
            } else {
                *vertex_offset = shift_vertex(*vertex_offset);
                *index_offset = shift_index(*index_offset);
            }
        }

        let placed_sphere = |s: &Splice<'_>| {
            s.mesh.rank_sphere.map(|(centre, radius)| {
                let start = s.vertex_start;
                (
                    s.node.rank_sphere_at,
                    RankSphere {
                        vertices: start..start + arena_index(s.mesh.vertices.len()),
                        centre: placed_position(centre, s.node.pos, s.node.base_y),
                        radius,
                    },
                )
            })
        };
        let mut placed_spheres = splices.iter().filter_map(placed_sphere).peekable();
        for (at, sphere) in (0..).zip(&ir.rank_spheres) {
            while let Some((_, placed)) = placed_spheres.next_if(|(want, _)| *want <= at) {
                out.rank_spheres.push(placed);
            }
            let start = shift_vertex(sphere.vertices.start);
            out.rank_spheres.push(RankSphere {
                vertices: start..start + arena_index(sphere.vertices.len()),
                ..sphere.clone()
            });
        }
        out.rank_spheres
            .extend(placed_spheres.map(|(_, placed)| placed));

        (out, expand_runs(prop_runs, &splices, shift_vertex))
    }

    /// Each node with the window it has in `ir` and the one it gets once expanded, in arena
    /// order (node order breaks ties, which is the bake's push order).
    fn splices<'a>(&'a self, ir: &SodModelIr) -> Vec<Splice<'a>> {
        let mut splices: Vec<Splice<'a>> = self
            .nodes
            .iter()
            .filter_map(|node| {
                let mesh = self.meshes.get(node.mesh as usize)?;
                let NodeKind::Mesh {
                    vertex_offset,
                    index_offset,
                    ..
                } = ir.nodes.get(node.node.0 as usize)?.kind
                else {
                    return None;
                };
                Some(Splice {
                    node,
                    mesh,
                    vertex_at: vertex_offset,
                    index_at: index_offset,
                    vertex_start: 0,
                    index_start: 0,
                })
            })
            .collect();
        splices.sort_by_key(|s| (s.vertex_at, s.index_at, s.node.node.0));
        let (mut vertices, mut indices) = (0, 0);
        for s in &mut splices {
            s.vertex_start = s.vertex_at + vertices;
            s.index_start = s.index_at + indices;
            vertices += arena_index(s.mesh.vertices.len());
            indices += arena_index(s.mesh.indices.len());
        }
        splices
    }
}

/// `0`, then the sum of `len` over the first one, two, … of `splices`.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
fn running_totals(splices: &[Splice<'_>], len: impl Fn(&Splice<'_>) -> usize) -> Vec<u32> {
    let mut totals = vec![0];
    let mut total = 0;
    for s in splices {
        total += arena_index(len(s));
        totals.push(total);
    }
    totals
}

/// The bake's prop runs: `runs` cut where a node was spliced in, moved by `shift_vertex`, and
/// one run per node over its spliced vertices, adjacent runs of one shape merged.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
fn expand_runs(
    runs: &[PropRun],
    splices: &[Splice<'_>],
    shift_vertex: impl Fn(u32) -> u32,
) -> Vec<PropRun> {
    let mut pieces: Vec<PropRun> = Vec::new();
    for run in runs {
        let mut first = run.first;
        let cuts = splices
            .iter()
            .map(|s| s.vertex_at)
            .filter(|&at| run.first < at && at < run.end);
        for end in cuts.chain([run.end]) {
            if end > first {
                let start = shift_vertex(first);
                pieces.push(PropRun {
                    first: start,
                    end: start + (end - first),
                    ..*run
                });
            }
            first = end;
        }
    }
    pieces.extend(splices.iter().map(|s| PropRun {
        first: s.vertex_start,
        end: s.vertex_start + arena_index(s.mesh.vertices.len()),
        shape: s.mesh.shape,
        authored: s.mesh.authored,
    }));
    pieces.sort_by_key(|run| run.first);
    let mut merged: Vec<PropRun> = Vec::with_capacity(pieces.len());
    for run in pieces {
        super::mesh::record_prop_run(&mut merged, run);
    }
    merged
}

fn distance([x, y, z]: [f32; 3]) -> f32 {
    (x * x + y * y + z * z).sqrt()
}

/// The extent of `positions` as [`SodModelIr::extent`] folds its vertices.
fn extent_of(positions: impl Iterator<Item = [f32; 3]>) -> Option<ShapeExtent> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    let mut radius = 0.0f32;
    let mut any = false;
    for position in positions {
        any = true;
        for ((lo, hi), p) in min.iter_mut().zip(&mut max).zip(position) {
            *lo = lo.min(p);
            *hi = hi.max(p);
        }
        let [x, y, z] = position;
        radius = radius.max((x * x + y * y + z * z).sqrt());
    }
    any.then_some(ShapeExtent { min, max, radius })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::super::mesh::{Bake, PropModel, PropModels, build_world_ir_with};
    use super::super::placed::MeshSpans;
    use super::super::scenery::{LodGate, Placement};
    use super::super::terrain::TerrainSurface;
    use super::super::test_support::{sloped_terrain, square_prop};
    use super::*;
    use crate::contracts::{VERTEX_FLAG_LINE, VisibilityCondition};

    /// The ground height of the fixture world: with [`ODD_Y`] it rounds differently when the
    /// sum is reassociated.
    const BASE_Y: f32 = 0.1;
    /// A placement height at which a 3 m peak lands one ulp apart under the two groupings.
    const ODD_Y: f32 = 5.1;

    /// The palette index of [`with_tower`]'s triangle, in material slot 5.
    const TOWER: u8 = 77;
    /// The palette index of [`tower_on_a_tile`]'s square, in material slot 4.
    const LIT_TILE: u8 = 78;

    /// The placement sums left to right on y, to the bits worked out apart from it, and keeps
    /// the sign of a zero sum.
    #[test]
    fn a_placed_position_is_the_left_to_right_sum() {
        let placed = placed_position([1.0, 3.0, -0.0], [20.0, ODD_Y, -0.0], BASE_Y);
        // (3 + 5.1) + 0.1 is 8.200001 in f32; 3 + (5.1 + 0.1) would be 8.2 (0x4103_3333).
        assert_eq!(
            placed.map(f32::to_bits),
            [0x41A8_0000, 0x4103_3334, 0x8000_0000]
        );
    }

    /// `prop`'s one mesh node marked as a coplanar decal.
    fn decal_prop(mut prop: SodModelIr) -> SodModelIr {
        for node in &mut prop.nodes {
            if let NodeKind::Mesh { is_decal, .. } = &mut node.kind {
                *is_decal = true;
            }
        }
        prop
    }

    /// `ir` with a standing triangle mesh node appended, its peak at local `(peak_x, 6, 0)`.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "a handful of fixture indices"
    )]
    fn with_tower(mut ir: SodModelIr, peak_x: f32) -> SodModelIr {
        let start = arena_index(ir.vertices.len());
        let mut peak = ir.vertices[0];
        // Corner colours and normals the bake leaves out of the world, so a shared mesh must too,
        // and a material slot both keep.
        peak.palette_index = TOWER;
        peak.true_colour = [10, 20, 30, 255];
        peak.smooth_normal = [0, 127, 0, 5];
        for (k, position) in [[-1.0, 0.5, 0.0], [1.0, 0.5, 0.0], [peak_x, 6.0, 0.0]]
            .into_iter()
            .enumerate()
        {
            peak.position = position;
            peak.list_rank = arena_index(k);
            ir.vertices.push(peak);
        }
        let index_offset = arena_index(ir.indices.len());
        ir.indices.extend([start, start + 1, start + 2]);
        ir.allocate_node(
            "TOWER",
            None,
            super::super::mesh::IDENTITY_MATRIX,
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: start,
                vertex_count: 3,
                index_offset,
                index_count: 3,
                is_decal: false,
            },
        );
        ir
    }

    /// A two-mesh shape: a standing triangle, then a flat square at local height 0 in material
    /// slot 4.
    fn tower_on_a_tile() -> SodModelIr {
        let mut tile = square_prop(None);
        for v in &mut tile.vertices {
            v.palette_index = LIT_TILE;
            v.smooth_normal = [0, 127, 0, 4];
        }
        let mut ir = with_tower(tile, 0.0);
        // The tower first, as the bake walks the shape's nodes.
        ir.nodes.swap(0, 1);
        for (k, node) in (0..).zip(&mut ir.nodes) {
            node.id = NodeId(k);
        }
        ir.root_nodes = vec![NodeId(0), NodeId(1)];
        ir
    }

    /// Builds the fixture world both ways.
    fn fixture(bake: Bake) -> (SodModelIr, Vec<PropRun>, Vec<MeshSpans>, UnbakedProps) {
        let mut ranked = square_prop(Some(4.0));
        for (rank, v) in (1..).zip(&mut ranked.vertices) {
            v.list_rank = rank;
        }
        ranked.rank_spheres.push(RankSphere {
            vertices: 0..5,
            centre: [0.0, 2.0, 0.0],
            radius: 3.0,
        });
        let mut lines = square_prop(Some(2.0));
        for v in &mut lines.vertices {
            v.flags = VERTEX_FLAG_LINE;
        }
        let shapes = HashMap::from([
            (0x10, square_prop(Some(3.0))),
            (0x11, ranked),
            (0x12, lines),
            (0x13, decal_prop(square_prop(Some(3.0)))),
            (0x14, tower_on_a_tile()),
            (0x15, square_prop(Some(3.0))),
            (0x16, square_prop(None)),
            // Two standing meshes, each its own shared mesh.
            (0x17, with_tower(tower_on_a_tile(), 2.0)),
        ]);
        let gate = LodGate {
            raw: [-250, -5, 0],
            ext: 10,
            splitdist: 105,
            near: true,
        };
        let chains = [Vec::new(), vec![gate]];
        let lod = |shape, position| Placement::bare(shape, position, 1);
        let reach = |shape, position| Placement {
            reach: Some(3),
            ..Placement::bare(shape, position, 0)
        };
        let instances = [
            // Two placements of one shape back to back, then the same shape on the ground,
            // whose flat triangles stay baked as ground nodes and whose peak un-bakes on a
            // mesh of its own.
            lod(0x10, [200.0, 5.0, 0.0]),
            lod(0x10, [220.0, 5.0, 0.0]),
            reach(0x10, [240.0, 0.0, 0.0]),
            // Un-baked between two baked runs of its shape, which the remainder merges.
            lod(0x10, [250.0, 5.0, 0.0]),
            reach(0x10, [270.0, 0.0, 0.0]),
            // Ranked: drawn whole, then on the ground with its sphere baked after it.
            reach(0x11, [260.0, 5.0, 0.0]),
            reach(0x11, [280.0, 0.0, 0.0]),
            Placement::bare(0x11, [300.0, 5.0, 0.0], 0),
            Placement::bare(0x10, [200.0, 5.0, 30.0], 0),
            lod(0x12, [320.0, 5.0, 0.0]),
            lod(0x13, [340.0, 5.0, 0.0]),
            // Its tower un-bakes, its tile stays baked in a run of the same shape.
            lod(0x14, [360.0, 0.0, 0.0]),
            // The shared decode, then one decoded at its placement (`OP_TAP`) at the same
            // height, which must not draw the first's shared mesh.
            lod(0x15, [370.0, 5.0, 0.0]),
            lod(0x15, [380.0, 5.0, 0.0]),
            // Off the terrain, then snapped to the slope at the same height, which must not
            // draw the first's shared mesh either.
            lod(0x16, [460.0, 10.604, 20.0]),
            lod(0x16, [60.0, 10.604, 20.0]),
            lod(0x10, [400.0, ODD_Y, 0.0]),
            lod(0x17, [420.0, 0.0, 0.0]),
            // Beyond the ocean, so the expanded extent depends on the placed vertices.
            lod(0x10, [40_000.0, 5.0, 0.0]),
        ];
        let own = HashMap::from([(13, PropModel::Own(square_prop(Some(2.5))))]);
        let models = PropModels {
            shapes: &shapes,
            own,
            chains: &chains,
        };
        let (pts, areas) = sloped_terrain();
        let surface = TerrainSurface::new(&pts, &areas, BASE_Y);
        let (ir, runs, spans, unbaked, _, _) = build_world_ir_with(
            &pts,
            &areas,
            &surface,
            &instances,
            &models,
            BASE_Y,
            &[],
            bake,
        );
        (ir, runs, spans, unbaked)
    }

    /// Expanding the props a shared build keeps out gives back the baked build exactly: its
    /// IR, prop runs, extent and placement spans.
    #[test]
    fn expanding_the_unbaked_props_gives_the_baked_world() {
        let (peak, pos) = (3.0f32, ODD_Y);
        assert_ne!(
            peak + pos + BASE_Y,
            peak + (pos + BASE_Y),
            "the fixture must tell the two groupings apart"
        );
        let (baked, baked_runs, baked_spans, none) = fixture(Bake::All);
        assert_eq!(none, UnbakedProps::default());
        let (rest, rest_runs, rest_spans, unbaked) = fixture(Bake::Shared);

        // Three of shape 0x10 (and the odd and the far one) whole and two by their peak, the
        // ranked one whole and one by its peak, the lines, the decal, the tower, the two
        // towers and the shared 0x15 and 0x16: on eleven shared meshes, as a placement on the
        // ground lays its tile flat.
        assert_eq!(unbaked.nodes.len(), 16, "{:?}", unbaked.nodes);
        assert_eq!(unbaked.meshes.len(), 11);
        let peak_only = |pos: [f32; 3]| {
            let bits = pos.map(f32::to_bits);
            let node = unbaked
                .nodes
                .iter()
                .find(|n| n.pos.map(f32::to_bits) == bits);
            node.map(|n| unbaked.meshes[n.mesh as usize].indices.len())
        };
        assert_eq!(peak_only([240.0, 0.0, 0.0]), Some(3));
        assert_eq!(peak_only([280.0, 0.0, 0.0]), Some(3));
        assert_eq!(peak_only([200.0, 5.0, 0.0]), Some(9));
        let decals = unbaked.nodes.iter().filter(|n| {
            matches!(
                rest.nodes[n.node.0 as usize].kind,
                NodeKind::Mesh { is_decal: true, .. }
            )
        });
        assert_eq!(decals.count(), 1);
        // Both gates un-bake: a placement behind an `SP_1NODE` chain and one under a
        // distance cut.
        let parent_name = |n: &UnbakedNode| {
            rest.nodes[n.node.0 as usize]
                .parent
                .map(|p| rest.nodes[p.0 as usize].name.as_str())
        };
        for gate in ["WORLD_LOD", "WORLD_REACH"] {
            assert!(
                unbaked.nodes.iter().any(|n| parent_name(n) == Some(gate)),
                "{gate}"
            );
        }
        assert!(rest.vertices.len() < baked.vertices.len());

        let (expanded, runs) = unbaked.expand(&rest, &rest_runs);
        assert_eq!(expanded, baked);
        assert_eq!(runs, baked_runs);
        assert_eq!(rest_spans, baked_spans);
        assert_eq!(
            unbaked.baked_counts(&rest),
            (baked.vertices.len(), baked.indices.len())
        );
        assert_eq!(unbaked.baked_extent(&rest), baked.extent());
        for name in ["WORLD_BASE", "WORLD_DECAL"] {
            let kind = |ir: &SodModelIr| {
                ir.nodes
                    .iter()
                    .find(|n| n.name == name)
                    .map(|n| n.kind.clone())
            };
            assert_eq!(kind(&rest), kind(&baked), "{name}");
        }
    }

    /// With no vertex in the IR the extent is the placed props' own, and a node with a small
    /// box far out sets the radius over an earlier node's larger box.
    #[test]
    fn a_small_box_can_hold_the_farthest_vertex() {
        let mesh = |positions: &[[f32; 3]]| {
            let template = square_prop(None).vertices[0];
            SharedMesh {
                vertices: positions
                    .iter()
                    .map(|&position| SodVertex {
                        position,
                        ..template
                    })
                    .collect(),
                ..SharedMesh::default()
            }
        };
        let node = |mesh| UnbakedNode {
            node: NodeId(0),
            mesh,
            pos: [1.0, ODD_Y, -2.0],
            base_y: BASE_Y,
            rank_sphere_at: 0,
        };
        let unbaked = UnbakedProps {
            meshes: vec![
                mesh(&[[10.0, 0.0, 0.0], [0.0, 10.0, 0.0], [0.0, 0.0, 10.0]]),
                mesh(&[[0.0, 0.0, 30.0]]),
            ],
            nodes: vec![node(0), node(1)],
        };
        let ir = SodModelIr::new("NONE");
        let placed = unbaked.nodes.iter().flat_map(|n| {
            unbaked.meshes[n.mesh as usize]
                .vertices
                .iter()
                .map(|v| placed_position(v.position, n.pos, n.base_y))
        });
        let expected = extent_of(placed).expect("two nodes");
        assert_eq!(unbaked.baked_extent(&ir), Some(expected));
        assert!(
            expected.radius > 28.0,
            "the far point sets it: {expected:?}"
        );
        assert_eq!(UnbakedProps::default().baked_extent(&ir), None);
    }

    /// A placed face keeps its material slot and drops its normal, standing or on the ground
    /// plane, baked or on a shared mesh; a face with no material gets none (#2500).
    #[test]
    fn a_placed_face_keeps_its_material_slot() {
        let (baked, ..) = fixture(Bake::All);
        let (rest, rest_runs, _, unbaked) = fixture(Bake::Shared);
        let (expanded, _) = unbaked.expand(&rest, &rest_runs);
        for (name, ir) in [("baked", &baked), ("expanded", &expanded)] {
            for (palette, slot) in [(TOWER, 5), (LIT_TILE, 4), (193, 0)] {
                let mut faces = ir
                    .vertices
                    .iter()
                    .filter(|v| v.palette_index == palette)
                    .peekable();
                assert!(faces.peek().is_some(), "{name}: nothing in {palette}");
                for v in faces {
                    assert_eq!(v.smooth_normal, [0, 0, 0, slot], "{name}: {palette}");
                }
            }
        }
        let tile = baked
            .vertices
            .iter()
            .find(|v| v.palette_index == LIT_TILE)
            .expect("the tile is placed");
        assert_eq!(
            tile.position[1].to_bits(),
            BASE_Y.to_bits(),
            "the tile lies on the ground"
        );
    }

    /// A world with nothing kept out expands to itself.
    #[test]
    fn expanding_no_props_changes_nothing() {
        let (baked, runs, ..) = fixture(Bake::All);
        assert_eq!(
            UnbakedProps::default().expand(&baked, &runs),
            (baked.clone(), runs)
        );
    }
}
