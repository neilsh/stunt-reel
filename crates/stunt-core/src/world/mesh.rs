//! World mesh assembly: the `[I2]` arena model, its nodes, and the `[I5]` decal batch.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use crate::anchor::AnchorPoint;
use crate::contracts::{
    NodeId, NodeKind, RankSphere, RegisterTape, SCENERY_OCEAN, SCENERY_PROP, SCENERY_TERRAIN,
    ShapeMesh, SodModelIr, SodVertex, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, VERTEX_FLAG_SPHERE,
    VisibilityCondition, arena_index, is_sphere_corner,
};

use super::map_bin::MapArea;
use super::placed::{ArenaSpan, MeshSpans};
use super::scenery::{LodGate, Placement};
use super::terrain::{
    ModelFlat, Patches, TerrainRun, TerrainSurface, ground_decal_vertices, lies_on_ground_plane,
    model_flat, prop_overlay_vertices, push_terrain, terrain_overlays, with_neighbours,
};
use super::unbaked::{SharedMesh, UnbakedNode, UnbakedProps, placed_position};

/// Column-major identity `local_matrix` for every world node (the world is drawn untransformed).
pub(super) const IDENTITY_MATRIX: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// The model of a placement that does not draw its shape's shared decode.
#[expect(
    clippy::large_enum_variant,
    reason = "the size of an `Option<SodModelIr>`; boxing would add an allocation per placement"
)]
pub(super) enum PropModel {
    /// Its own decode.
    Own(SodModelIr),
    /// Nothing: the placement is dropped.
    Dropped,
}

impl PropModel {
    /// The model drawn; `None` when the placement is dropped.
    pub(super) fn model(&self) -> Option<&SodModelIr> {
        match self {
            Self::Own(model) => Some(model),
            Self::Dropped => None,
        }
    }
}

/// Placed props' models: the shared decode of each shape, unless the placement at that
/// index has its own [`PropModel`].
pub(super) struct PropModels<'a> {
    pub(super) shapes: &'a HashMap<u16, SodModelIr>,
    pub(super) own: HashMap<usize, PropModel>,
    /// The `SP_1NODE` gate chains placements index (`Placement::chain`).
    pub(super) chains: &'a [Vec<LodGate>],
}

impl PropModels<'_> {
    /// The model drawn for placement `index`, of shape `shape_id`.
    fn get(&self, index: usize, shape_id: u16) -> Option<&SodModelIr> {
        match self.own.get(&index) {
            Some(own) => own.model(),
            None => self.shapes.get(&shape_id),
        }
    }

    /// Whether placement `index` draws its shape's shared decode.
    fn is_shared(&self, index: usize) -> bool {
        !self.own.contains_key(&index)
    }
}

/// Half-width of the ocean and fallback ground quads, in metres.
pub(super) const WORLD_EXTENT: f32 = 32000.0;
/// `SodVertex::flags` bit for unshaded faces.
pub(super) const FLAGS_UNSHADED: u8 = 0x04;
/// Palette index of the ocean quad.
const OCEAN_COLOR: u8 = 208;
/// Palette index of the fallback ground plane drawn when `MAP.BIN` is absent.
const GROUND_COLOR: u8 = 194;
pub(super) const UP: [f32; 3] = [0.0, 1.0, 0.0];

/// Name of the world's flat-ground mesh nodes, which a renderer paints first, in walk order.
///
/// They hold the ocean quad below the ground plane `y = base_y`, every `MAP.BIN` patch flat on
/// that plane in `MAP.BIN` order, then each placed prop's triangles on it in placement order,
/// except that placements sharing an `SP_1NODE` group come together where the group's first
/// placement does.
///
/// `PLAYONE` has no depth buffer and paints the ground in walk order, the later over the
/// earlier; a renderer draws these nodes' slices first, in a forward walk, each over whatever
/// is already there. This order follows `PLAYONE`'s only in part: its tree interleaves
/// patches and props (`research/playone-exe/world-scene-ground-pass.md` section 6.6).
pub const GROUND_NODE: &str = "WORLD_GROUND";

/// The name of a node holding the raised terrain of a coarse or finer ground patch, which its
/// visibility gate shows by camera depth (`super::ground_split`).
const SPLIT_NODE: &str = "WORLD_SPLIT";

/// A run of a world's vertices that placements of one prop shape appended, one after another,
/// all from models that are [`Self::authored`] or all decoded.
///
/// Each placed prop mesh appends its own vertices, so every prop vertex of the world mesh lies
/// in exactly one run and no other vertex lies in any (`World::prop_runs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PropRun {
    /// The run's first vertex in the world mesh.
    pub first: u32,
    /// One past the run's last vertex.
    pub end: u32,
    /// Resource ID of the shape those placements draw.
    pub shape: u16,
    /// Whether those placements draw an authored model ([`SodModelIr::decode`] is `None`),
    /// not the game's shape.
    pub authored: bool,
}

/// Appends vertices `first..end` of shape `shape` to `runs`, which are in vertex order,
/// extending the last run when it ends at `first` with the same shape; an empty range adds
/// nothing.
pub(super) fn record_prop_run(runs: &mut Vec<PropRun>, run: PropRun) {
    if run.end <= run.first {
        return;
    }
    match runs.last_mut() {
        Some(last)
            if last.end == run.first
                && (last.shape, last.authored) == (run.shape, run.authored) =>
        {
            last.end = run.end;
        }
        _ => runs.push(run),
    }
}

/// The register verdict that decides one world prop node's facing gate per draw.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WorldFaceReplay {
    /// The shape's tape in [`WorldFaceReplays::tapes`].
    pub tape: u16,
    /// The index of the [`RegisterTape::replay`] verdict.
    pub verdict: u16,
    /// Where the shape's origin stands, in `[I1]` metres.
    pub pos: [f32; 3],
}

/// The facing gates of a world's props that a register tape decides; the nodes keep their
/// plane test for a view the tape does not apply to.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WorldFaceReplays {
    /// One tape per shape model the nodes draw.
    pub tapes: Vec<RegisterTape>,
    /// Each decided node of [`super::World::ir`], in node order.
    pub nodes: Vec<(NodeId, WorldFaceReplay)>,
}

impl WorldFaceReplays {
    /// The index of `model`'s tape, adding it on the first ask; `None` past `u16::MAX` tapes.
    fn tape_of(
        &mut self,
        indices: &mut HashMap<*const SodModelIr, u16>,
        model: &SodModelIr,
    ) -> Option<u16> {
        let key = std::ptr::from_ref(model);
        if let Some(&index) = indices.get(&key) {
            return Some(index);
        }
        let index = u16::try_from(self.tapes.len()).ok()?;
        self.tapes.push(model.register_tape.clone());
        indices.insert(key, index);
        Some(index)
    }
}

/// Whether the world build ([`super::build_world_as`]) bakes every prop into the mesh or
/// keeps out those a shared mesh can stand for ([`UnbakedProps`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bake {
    /// Every placement's geometry goes into the mesh.
    All,
    /// A `WORLD_GATED` node, from the shared decode and not ground-snapped, gets an empty
    /// window and an [`UnbakedNode`] over its mesh's triangles off the ground plane instead.
    Shared,
}

/// [`build_world_ir_with`] baking every prop.
#[cfg(test)]
pub(super) fn build_world_ir(
    anchors: &[AnchorPoint],
    map_areas: &[MapArea],
    surface: &TerrainSurface,
    instances: &[Placement],
    ir_models: &PropModels<'_>,
    base_y: f32,
    gates: &[Option<VisibilityCondition>],
) -> (SodModelIr, Vec<PropRun>, Vec<MeshSpans>) {
    let (ir, runs, spans, _, _, _) = build_world_ir_with(
        anchors,
        map_areas,
        surface,
        instances,
        ir_models,
        base_y,
        gates,
        Bake::All,
    );
    (ir, runs, spans)
}

/// Builds the consolidated static world scenery and terrain intermediate representation.
///
/// The root `WORLD_BASE` holds raised terrain and props; under it come the [`GROUND_NODE`]
/// nodes of the ocean and the flat terrain, the props' coplanar decals in `WORLD_DECAL`
/// (`[I5]`), then each prop's own flat-ground and gated nodes in placement order. Every
/// vertex is tagged with its scenery class, and the runs of prop vertices come back with the
/// shape of each, in vertex order ([`PropRun`]), then where it put each of `instances`
/// ([`MeshSpans`], in their order), under [`Bake::Shared`] the props it kept out, and the
/// facing gates a register tape decides.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX; the decal counts are growth since the base counts"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "the world build's inputs; `build_world_ir` is the short form"
)]
pub(super) fn build_world_ir_with(
    anchors: &[AnchorPoint],
    map_areas: &[MapArea],
    surface: &TerrainSurface,
    instances: &[Placement],
    ir_models: &PropModels<'_>,
    base_y: f32,
    gates: &[Option<VisibilityCondition>],
    bake: Bake,
) -> (
    SodModelIr,
    Vec<PropRun>,
    Vec<MeshSpans>,
    UnbakedProps,
    Vec<TerrainRun>,
    WorldFaceReplays,
) {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let mut prop_runs = Vec::new();
    let overlays = terrain_overlays(anchors, map_areas);
    let terrain_runs = RefCell::new(Vec::new());
    let terrain = |ir: &mut SodModelIr, patches: Patches, include: &dyn Fn(usize) -> bool| {
        push_terrain(
            ir,
            anchors,
            map_areas,
            &overlays,
            patches,
            base_y,
            include,
            &mut terrain_runs.borrow_mut(),
        );
    };
    let gate_of = |index: usize| gates.get(index).copied().flatten();
    let ungated = |index: usize| gate_of(index).is_none();
    let props: Vec<Option<(&SodModelIr, [f32; 3])>> = instances
        .iter()
        .enumerate()
        .map(|(index, p)| {
            let model = ir_models.get(index, p.shape)?;
            Some((
                model,
                [p.position[0], p.position[1] + base_y, p.position[2]],
            ))
        })
        .collect();
    // Each distinct model's flatness once, keyed by its address: placements share decodes.
    let mut flat_of: HashMap<*const SodModelIr, Option<ModelFlat>> = HashMap::new();
    let flats: Vec<Option<ModelFlat>> = props
        .iter()
        .map(|prop| {
            let (model, _) = (*prop)?;
            *flat_of
                .entry(std::ptr::from_ref(model))
                .or_insert_with(|| model_flat(model))
        })
        .collect();
    // A decal's snapped vertices: on the terrain, else on an earlier flat prop.
    let grounded: Vec<Option<Vec<[f32; 3]>>> = props
        .iter()
        .zip(&flats)
        .map(|(prop, flat)| {
            prop.and_then(|(model, pos)| ground_decal_vertices(model, *flat, pos, surface))
        })
        .zip(prop_overlay_vertices(&props, &flats))
        .map(|(on_terrain, on_prop)| on_terrain.or(on_prop))
        .collect();

    // Ocean water quad at base_y - 1.0 per research/formats/auxiliary/map.md § 3.1.
    let ocean = |ir: &mut SodModelIr| {
        push_flat_quad(ir, base_y - 1.0, OCEAN_COLOR, SCENERY_OCEAN);
    };
    terrain(&mut ir, Patches::Raised { overlay: false }, &ungated);
    let base_runs = push_props(
        &mut ir,
        &mut prop_runs,
        instances,
        &grounded,
        ir_models,
        base_y,
        false,
    );

    let base_indices = arena_index(ir.indices.len());
    let base_vertices = arena_index(ir.vertices.len());
    terrain(&mut ir, Patches::Raised { overlay: true }, &ungated);
    let decal_runs = push_props(
        &mut ir,
        &mut prop_runs,
        instances,
        &grounded,
        ir_models,
        base_y,
        true,
    );
    let decal_indices = arena_index(ir.indices.len()) - base_indices;
    let decal_vertices = arena_index(ir.vertices.len()) - base_vertices;

    let root_base = ir.allocate_node(
        "WORLD_BASE",
        None,
        IDENTITY_MATRIX,
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: base_vertices,
            index_offset: 0,
            index_count: base_indices,
            is_decal: false,
        },
    );
    let always = VisibilityCondition::Always;
    push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, ocean);
    if map_areas.is_empty() {
        push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
            push_flat_quad(ir, base_y, GROUND_COLOR, SCENERY_TERRAIN);
        });
    } else {
        // The flat patches in `MAP.BIN` order, each gated one a node of its own between the
        // runs of the ungated, so the ground paints in the order it did before the gates.
        let mut start = 0;
        let gated = (0..map_areas.len()).filter(|&index| gate_of(index).is_some());
        for end in gated.chain([map_areas.len()]) {
            push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
                terrain(ir, Patches::Flat, &|index| (start..end).contains(&index));
            });
            if let Some(gate) = gate_of(end) {
                push_mesh_node(&mut ir, GROUND_NODE, root_base, gate, false, |ir| {
                    terrain(ir, Patches::Flat, &|index| index == end);
                });
            }
            start = end.saturating_add(1);
        }
    }
    // The raised patches of a split group, each behind its gate.
    for (index, gate) in gates.iter().enumerate() {
        let Some(gate) = *gate else { continue };
        for overlay in [false, true] {
            push_mesh_node(&mut ir, SPLIT_NODE, root_base, gate, overlay, |ir| {
                terrain(ir, Patches::Raised { overlay }, &|i| i == index);
            });
        }
    }
    if decal_indices > 0 {
        ir.allocate_node(
            "WORLD_DECAL",
            Some(root_base),
            IDENTITY_MATRIX,
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: base_vertices,
                vertex_count: decal_vertices,
                index_offset: base_indices,
                index_count: decal_indices,
                is_decal: true,
            },
        );
    }
    let mut sharing = (bake == Bake::Shared).then(Sharing::default);
    let mut replays = WorldFaceReplays::default();
    let node_runs = push_gated_props(
        &mut ir,
        &mut prop_runs,
        root_base,
        instances,
        &grounded,
        ir_models,
        base_y,
        sharing.as_mut(),
        &mut replays,
    );
    let spans = base_runs
        .into_iter()
        .zip(decal_runs)
        .zip(node_runs)
        .map(|((base, decal), nodes)| MeshSpans { base, decal, nodes })
        .collect();
    let terrain_runs = with_neighbours(terrain_runs.into_inner(), map_areas);
    (
        ir,
        prop_runs,
        spans,
        sharing.map_or_default(|s| s.props),
        terrain_runs,
        replays,
    )
}

/// The props a [`Bake::Shared`] build keeps out, and its shared meshes by shape, mesh and
/// flat triangles.
#[derive(Default)]
struct Sharing {
    props: UnbakedProps,
    /// [`UnbakedProps::meshes`] by shape, the mesh's ordinal among the shape's meshes, and the
    /// ordinals of the mesh's triangles the placement lays on the ground plane.
    by_mesh: HashMap<(u16, usize, Vec<usize>), u32>,
}

impl Sharing {
    /// The shared mesh standing for the triangles of `mesh`, ordinal `ordinal` of shape
    /// `placed.shape`, that the placement draws off the ground plane, or `None` when it draws
    /// none or a triangle names a vertex outside the mesh.
    ///
    /// The flat triangles stay with the placement's ground nodes. Which triangles lie flat
    /// depends on the placement's height, so placements share a mesh only when they lay the
    /// same triangles flat.
    /// `triangles` is `mesh` at `placed` as [`Scratch::classify`] leaves it.
    fn share(
        &mut self,
        mesh: &ShapeMesh<'_>,
        triangles: &[Option<Classified<'_>>],
        ordinal: usize,
        placed: Placed<'_>,
    ) -> Option<u32> {
        let mut flat = Vec::new();
        let mut standing = false;
        for (k, tri) in triangles.iter().enumerate() {
            if tri.as_ref()?.flat {
                flat.push(k);
            } else {
                standing = true;
            }
        }
        if !standing {
            return None;
        }
        let meshes = &mut self.props.meshes;
        let index = *self
            .by_mesh
            .entry((placed.shape, ordinal, flat))
            .or_insert_with(|| {
                meshes.push(shared_mesh(mesh, triangles, placed));
                arena_index(meshes.len().saturating_sub(1))
            });
        Some(index)
    }
}

/// The triangles of `mesh` that lie off the ground plane at `placed`, with their vertices in
/// first-use order at their shape-local positions, as [`push_prop_mesh`] appends them.
///
/// It repeats `push_prop_mesh`'s selection rather than sharing it, because that appends
/// placed positions; `unbaked`'s identity test guards that the two agree.
fn shared_mesh(
    mesh: &ShapeMesh<'_>,
    triangles: &[Option<Classified<'_>>],
    placed: Placed<'_>,
) -> SharedMesh {
    let mut shared = SharedMesh {
        shape: placed.shape,
        authored: placed.authored,
        rank_sphere: placed.rank_sphere.map(|s| (s.centre, s.radius)),
        ..SharedMesh::default()
    };
    let mut remap: Vec<Option<u32>> = vec![None; mesh.vertices.len()];
    for &Classified { corners, flat } in triangles.iter().flatten() {
        if flat {
            continue;
        }
        for (local, v, _) in corners {
            let Some(slot) = remap.get_mut(local) else {
                continue;
            };
            let index = *slot.get_or_insert_with(|| {
                shared.vertices.push(as_placed_prop(*v));
                arena_index(shared.vertices.len().saturating_sub(1))
            });
            shared.indices.push(index);
        }
    }
    shared
}

/// Appends the geometry `push` adds as a mesh node named `name` under `parent`, or nothing
/// when it adds no index.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX; the counts are growth since the offsets"
)]
pub(super) fn push_mesh_node(
    ir: &mut SodModelIr,
    name: &str,
    parent: NodeId,
    visibility: VisibilityCondition,
    is_decal: bool,
    push: impl FnOnce(&mut SodModelIr),
) {
    let vertex_offset = arena_index(ir.vertices.len());
    let index_offset = arena_index(ir.indices.len());
    push(ir);
    let index_count = arena_index(ir.indices.len()) - index_offset;
    if index_count > 0 {
        ir.allocate_node(
            name,
            Some(parent),
            IDENTITY_MATRIX,
            visibility,
            NodeKind::Mesh {
                vertex_offset,
                vertex_count: arena_index(ir.vertices.len()) - vertex_offset,
                index_offset,
                index_count,
                is_decal,
            },
        );
    }
}

/// Appends an unshaded, upward-facing quad spanning the world at height `y`.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
fn push_flat_quad(ir: &mut SodModelIr, y: f32, color: u8, scenery_class: u8) {
    let start = arena_index(ir.vertices.len());
    let e = WORLD_EXTENT;
    for [x, z] in [[-e, -e], [e, -e], [e, e], [-e, e]] {
        ir.vertices.push(SodVertex {
            position: [x, y, z],
            normal: UP,
            palette_index: color,
            flags: FLAGS_UNSHADED,
            scenery_class,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        });
    }
    ir.indices
        .extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
}

/// Appends every ungated placed prop mesh slice, translated to its placement and lifted by
/// `base_y`: those whose `is_decal` equals `decals`, except that every slice of a ground
/// decal (`grounded` holds its snapped vertices, parallel to `instances`) goes in the decal
/// batch. Triangles on the ground plane are left to [`push_gated_props`], which makes them
/// [`GROUND_NODE`] nodes, as are slices behind a visibility gate and every slice of a
/// placement behind an `SP_1NODE` gate or the distance cut (`Placement::reach`). Returns
/// each placement's run of indices, in their order, empty for one that adds none.
fn push_props(
    ir: &mut SodModelIr,
    prop_runs: &mut Vec<PropRun>,
    instances: &[Placement],
    grounded: &[Option<Vec<[f32; 3]>>],
    ir_models: &PropModels<'_>,
    base_y: f32,
    decals: bool,
) -> Vec<ArenaSpan> {
    let mut runs = vec![ArenaSpan::default(); instances.len()];
    let mut scratch = Scratch::default();
    for (
        index,
        (
            &Placement {
                shape: shape_id,
                position: pos,
                chain,
                reach,
                ..
            },
            ground,
        ),
    ) in instances.iter().zip(grounded).enumerate()
    {
        let Some(model) = ir_models.get(index, shape_id) else {
            continue;
        };
        if chain != 0 || reach.is_some() {
            continue;
        }
        let start = arena_index(ir.indices.len());
        for mesh in model.meshes() {
            let in_decal_batch = ground.is_some() || mesh.is_decal();
            if in_decal_batch != decals
                || mesh.indices.is_empty()
                || mesh.node.visibility != VisibilityCondition::Always
            {
                continue;
            }
            let placed = Placed {
                pos,
                ground: ground.as_deref(),
                base_y,
                shape: shape_id,
                authored: model.decode().is_none(),
                rank_sphere: model.rank_spheres.first(),
            };
            scratch.classify(&mesh, placed);
            push_prop_mesh(ir, prop_runs, &mesh, placed, false, &mut scratch);
        }
        if let Some(run) = runs.get_mut(index) {
            *run = ArenaSpan {
                start,
                end: arena_index(ir.indices.len()),
            };
        }
    }
    runs
}

/// Appends, per placement and mesh, the prop's flat-ground triangles as [`GROUND_NODE`]
/// nodes, then its gated triangles off the ground plane as a node of its own, each under
/// `parent` with the gate moved into world space, so the renderer evaluates it per frame
/// against the eye like an actor's. A placement behind `SP_1NODE` gates hangs every node
/// under the groups [`lod_parent`] makes for its chain, and one the distance cut may drop
/// (`Placement::reach`) under a group of its own below them with a
/// [`VisibilityCondition::ScaleReach`] at its position; either counts as gated. With
/// `sharing`, a gated node its shape's shared mesh can stand for is kept out of the mesh
/// ([`Sharing::share`]). Returns the run of nodes each placement adds, in their order.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "the gated half of `build_world_ir_with`, which hands it its own inputs"
)]
fn push_gated_props(
    ir: &mut SodModelIr,
    prop_runs: &mut Vec<PropRun>,
    parent: NodeId,
    instances: &[Placement],
    grounded: &[Option<Vec<[f32; 3]>>],
    ir_models: &PropModels<'_>,
    base_y: f32,
    mut sharing: Option<&mut Sharing>,
    replays: &mut WorldFaceReplays,
) -> Vec<ArenaSpan> {
    let mut tape_of: HashMap<*const SodModelIr, u16> = HashMap::new();
    let mut runs_of = vec![ArenaSpan::default(); instances.len()];
    let root = parent;
    let mut groups: HashMap<(NodeId, LodGate), NodeId> = HashMap::new();
    // `lod_parent`'s answer by chain id, once a placement behind that chain has asked.
    let mut parents: Vec<Option<NodeId>> = vec![None; ir_models.chains.len()];
    let mut scratch = Scratch::default();
    // The shared mesh of each shape, mesh ordinal and height (its bits) at which the shared
    // decode lays no triangle flat: the next such placement draws it unclassified.
    let mut standing: HashMap<(u16, usize, u32), u32> = HashMap::new();
    for (
        index,
        (
            &Placement {
                shape: shape_id,
                position: pos,
                chain,
                reach,
                ..
            },
            ground,
        ),
    ) in instances.iter().zip(grounded).enumerate()
    {
        let Some(model) = ir_models.get(index, shape_id) else {
            continue;
        };
        let offset = [pos[0], pos[1] + base_y, pos[2]];
        let mut parent = memo_lod_parent(
            ir,
            parent,
            ir_models,
            chain,
            base_y,
            &mut groups,
            &mut parents,
        );
        if let Some(scale_index) = reach {
            parent = ir.allocate_node(
                "WORLD_REACH",
                Some(parent),
                IDENTITY_MATRIX,
                VisibilityCondition::ScaleReach {
                    point: offset,
                    scale_index,
                },
                NodeKind::TransformGroup,
            );
        }
        let gated_by_lod = parent != root;
        let placed = Placed {
            pos,
            ground: ground.as_deref(),
            base_y,
            shape: shape_id,
            authored: model.decode().is_none(),
            rank_sphere: model.rank_spheres.first(),
        };
        let first_node = arena_index(ir.nodes.len());
        let shared_decode = ir_models.is_shared(index) && ground.is_none();
        for (ordinal, mesh) in model.meshes().enumerate() {
            if mesh.indices.is_empty() {
                continue;
            }
            let replay =
                match mesh.node.visibility {
                    VisibilityCondition::FacesEye {
                        replay: Some(verdict),
                        ..
                    } if !model.register_tape.is_empty() => replays
                        .tape_of(&mut tape_of, model)
                        .map(|tape| WorldFaceReplay {
                            tape,
                            verdict,
                            pos: offset,
                        }),
                    _ => None,
                };
            let before = ir.nodes.len();
            'mesh: {
                let visibility = match mesh.node.visibility {
                    // The node tests the plane; `replays` records the tape's verdict beside it.
                    VisibilityCondition::FacesEye { point, normal, .. } => {
                        VisibilityCondition::FacesEye {
                            point: [
                                point[0] + offset[0],
                                point[1] + offset[1],
                                point[2] + offset[2],
                            ],
                            normal,
                            replay: None,
                        }
                    }
                    VisibilityCondition::BeyondDepth { point, depth } => {
                        VisibilityCondition::BeyondDepth {
                            point: [
                                point[0] + offset[0],
                                point[1] + offset[1],
                                point[2] + offset[2],
                            ],
                            depth,
                        }
                    }
                    other => other,
                };

                let gated = gated_by_lod || mesh.node.visibility != VisibilityCondition::Always;
                let is_decal = ground.is_some() || mesh.is_decal();
                let stands_at = (shape_id, ordinal, pos[1].to_bits());
                if gated
                    && shared_decode
                    && let Some(sharing) = sharing.as_deref_mut()
                    && let Some(&shared) = standing.get(&stands_at)
                {
                    let props = &mut sharing.props;
                    push_unbaked_node(ir, props, parent, visibility, is_decal, shared, placed);
                    break 'mesh;
                }
                // One node per run, all over the mesh's appended vertices, so a run's outline
                // is drawn before the run after it.
                scratch.classify(&mesh, placed);
                let vertex_offset = arena_index(ir.vertices.len());
                let runs = push_prop_mesh(ir, prop_runs, &mesh, placed, true, &mut scratch);
                let vertex_count = arena_index(ir.vertices.len()) - vertex_offset;
                for run in runs {
                    ir.allocate_node(
                        GROUND_NODE,
                        Some(parent),
                        IDENTITY_MATRIX,
                        visibility,
                        NodeKind::Mesh {
                            vertex_offset,
                            vertex_count,
                            index_offset: run.start,
                            index_count: run.end - run.start,
                            is_decal: false,
                        },
                    );
                }

                if !gated {
                    break 'mesh;
                }
                if shared_decode
                    && let Some(sharing) = sharing.as_deref_mut()
                    && let Some(shared) = sharing.share(&mesh, &scratch.triangles, ordinal, placed)
                {
                    if scratch.triangles.iter().flatten().all(|t| !t.flat) {
                        standing.insert(stands_at, shared);
                    }
                    let props = &mut sharing.props;
                    push_unbaked_node(ir, props, parent, visibility, is_decal, shared, placed);
                    break 'mesh;
                }
                push_mesh_node(ir, "WORLD_GATED", parent, visibility, is_decal, |ir| {
                    push_prop_mesh(ir, prop_runs, &mesh, placed, false, &mut scratch);
                });
            }
            if let Some(replay) = replay {
                replays
                    .nodes
                    .extend(ir.nodes.iter().skip(before).map(|node| (node.id, replay)));
            }
        }
        if let Some(run) = runs_of.get_mut(index) {
            *run = ArenaSpan {
                start: first_node,
                end: arena_index(ir.nodes.len()),
            };
        }
    }
    runs_of
}

/// Appends a `WORLD_GATED` node with no geometry of its own, which `props` records as drawing
/// its shared mesh `mesh` at `placed`.
fn push_unbaked_node(
    ir: &mut SodModelIr,
    props: &mut UnbakedProps,
    parent: NodeId,
    visibility: VisibilityCondition,
    is_decal: bool,
    mesh: u32,
    placed: Placed<'_>,
) {
    let node = ir.allocate_node(
        "WORLD_GATED",
        Some(parent),
        IDENTITY_MATRIX,
        visibility,
        NodeKind::Mesh {
            vertex_offset: arena_index(ir.vertices.len()),
            vertex_count: 0,
            index_offset: arena_index(ir.indices.len()),
            index_count: 0,
            is_decal,
        },
    );
    props.nodes.push(UnbakedNode {
        node,
        mesh,
        pos: placed.pos,
        base_y: placed.base_y,
        rank_sphere_at: arena_index(ir.rank_spheres.len()),
    });
}

/// The node a placement behind gate chain `chain` hangs under: `root` for the empty chain,
/// otherwise the innermost of one transform group per gate, shared by placements whose
/// chains start alike.
fn lod_parent(
    ir: &mut SodModelIr,
    root: NodeId,
    ir_models: &PropModels<'_>,
    chain: u32,
    base_y: f32,
    groups: &mut HashMap<(NodeId, LodGate), NodeId>,
) -> NodeId {
    let gates = ir_models
        .chains
        .get(chain as usize)
        .map_or(&[][..], Vec::as_slice);
    let mut node = root;
    for &gate in gates {
        node = *groups.entry((node, gate)).or_insert_with(|| {
            ir.allocate_node(
                "WORLD_LOD",
                Some(node),
                IDENTITY_MATRIX,
                lod_condition(gate, base_y),
                NodeKind::TransformGroup,
            )
        });
    }
    node
}

/// [`lod_parent`], answered from `parents` (by chain id) once a chain has asked.
fn memo_lod_parent(
    ir: &mut SodModelIr,
    root: NodeId,
    ir_models: &PropModels<'_>,
    chain: u32,
    base_y: f32,
    groups: &mut HashMap<(NodeId, LodGate), NodeId>,
    parents: &mut [Option<NodeId>],
) -> NodeId {
    if let Some(node) = parents.get(chain as usize).copied().flatten() {
        return node;
    }
    let node = lod_parent(ir, root, ir_models, chain, base_y, groups);
    if let Some(slot) = parents.get_mut(chain as usize) {
        *slot = Some(node);
    }
    node
}

/// `gate` as the visibility condition the renderer tests, its node position in `[I1]`.
pub(super) fn lod_condition(gate: LodGate, base_y: f32) -> VisibilityCondition {
    let [x, y, z] = gate.raw;
    VisibilityCondition::LodBranch {
        point: [-(x as f32), -(y as f32) + base_y, z as f32],
        ext: gate.ext,
        splitdist: gate.splitdist,
        near: gate.near,
    }
}

/// Where one placement of a prop lies: its position, its ground-snapped vertices if it has
/// them ([`ground_decal_vertices`]), the ground height `base_y`, its shape, and the shape's
/// rank sphere.
#[derive(Clone, Copy)]
struct Placed<'a> {
    pos: [f32; 3],
    ground: Option<&'a [[f32; 3]]>,
    base_y: f32,
    shape: u16,
    /// [`PropRun::authored`] of the model placed.
    authored: bool,
    /// The shape's [`RankSphere`] when it is drawn in list order.
    rank_sphere: Option<&'a RankSphere>,
}

impl Placed<'_> {
    /// The world position of vertex `v`, number `index` of its shape.
    fn position(&self, v: &SodVertex, index: usize) -> [f32; 3] {
        self.ground
            .and_then(|snapped| snapped.get(index))
            .copied()
            .unwrap_or_else(|| placed_position(v.position, self.pos, self.base_y))
    }
}

/// A placed triangle's corners ([`prop_triangle`]) and whether it lies flat ([`lies_flat`]).
#[derive(Clone, Copy)]
struct Classified<'a> {
    corners: [(usize, &'a SodVertex, [f32; 3]); 3],
    flat: bool,
}

/// Buffers one placement's mesh is read through, reused across placements so the world
/// build places and classifies each triangle once per mesh rather than once per pass.
#[derive(Default)]
struct Scratch<'a> {
    /// The mesh's triangles in order, `None` for one with a corner outside the mesh.
    triangles: Vec<Option<Classified<'a>>>,
    /// [`push_prop_mesh`]'s map from a mesh vertex to the one it appended.
    remap: Vec<Option<u32>>,
}

impl<'a> Scratch<'a> {
    /// Fills `triangles` from `mesh` at `placed`.
    fn classify(&mut self, mesh: &ShapeMesh<'a>, placed: Placed<'_>) {
        self.triangles.clear();
        self.triangles
            .extend(mesh.indices.as_chunks::<3>().0.iter().map(|tri| {
                let corners = prop_triangle(mesh, placed, tri)?;
                Some(Classified {
                    flat: lies_flat(&corners, placed),
                    corners,
                })
            }));
    }
}

/// Triangle `tri` of `mesh` at its placement: each corner's vertex number in the mesh, its
/// vertex and its world position; `None` when a corner lies outside the mesh.
fn prop_triangle<'a>(
    mesh: &ShapeMesh<'a>,
    placed: Placed<'_>,
    tri: &[u32; 3],
) -> Option<[(usize, &'a SodVertex, [f32; 3]); 3]> {
    let [a, b, c] = tri.map(|index| {
        let local = index.checked_sub(mesh.vertex_offset)? as usize;
        let v = mesh.vertices.get(local)?;
        Some((local, v, placed.position(v, index as usize)))
    });
    Some([a?, b?, c?])
}

/// Whether a placed face, each corner given with its height over the ground plane, lies flat
/// on it ([`lies_on_ground_plane`]). A sphere's never does: flattening a corner would move the
/// centre its `normal` points to.
pub(crate) fn face_lies_flat<'a>(mut corners: impl Iterator<Item = (&'a SodVertex, f32)>) -> bool {
    corners.all(|(v, height)| {
        !is_sphere_corner(v.flags) && lies_on_ground_plane(std::iter::once(height))
    })
}

/// Where the corner at `p` of a flat face stands: straight up or down on the ground plane
/// `y = base_y`.
pub(crate) const fn on_plane([x, _, z]: [f32; 3], base_y: f32) -> [f32; 3] {
    [x, base_y, z]
}

/// `v` as the world keeps a placed prop's vertex: in the prop scenery class, with no true
/// colour, and of its [`SodVertex::smooth_normal`] the material slot alone, or the whole of it
/// for a disc's rim or a line corner: its plane's or its face's normal.
pub(crate) const fn as_placed_prop(v: SodVertex) -> SodVertex {
    let is_disc = v.flags & VERTEX_FLAG_SPHERE == VERTEX_FLAG_DISC;
    let is_line = v.flags & VERTEX_FLAG_LINE != 0;
    SodVertex {
        scenery_class: SCENERY_PROP,
        true_colour: [0; 4],
        smooth_normal: if is_disc || is_line {
            v.smooth_normal
        } else {
            [0, 0, 0, v.smooth_normal[3]]
        },
        ..v
    }
}

/// [`face_lies_flat`] of a placed triangle.
fn lies_flat(corners: &[(usize, &SodVertex, [f32; 3]); 3], placed: Placed<'_>) -> bool {
    face_lies_flat(corners.iter().map(|&(_, v, p)| (v, p[1] - placed.base_y)))
}

/// Appends the triangles of one prop mesh at its placement that lie on the ground plane
/// `y = base_y` when `on_ground`, or the others otherwise, and returns their index ranges.
/// `scratch` holds the mesh at `placed` as [`Scratch::classify`] leaves it.
/// The vertices it appends go to `prop_runs` under the placement's shape.
///
/// A triangle is on the ground plane when its three corners lie on it
/// ([`lies_on_ground_plane`]); its corners are then put exactly on it.
/// Each range is a run of line triangles or of filled ones, in the mesh's order.
/// A corner shared by the triangles appended stays shared, so outlines skip the edges inside.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
fn push_prop_mesh(
    ir: &mut SodModelIr,
    prop_runs: &mut Vec<PropRun>,
    mesh: &ShapeMesh<'_>,
    placed: Placed<'_>,
    on_ground: bool,
    scratch: &mut Scratch<'_>,
) -> Vec<Range<u32>> {
    let first_vertex = arena_index(ir.vertices.len());
    let mut runs: Vec<(bool, Range<u32>)> = Vec::new();
    let remap = &mut scratch.remap;
    remap.clear();
    remap.resize(mesh.vertices.len(), None);
    for &Classified { corners, flat } in scratch.triangles.iter().flatten() {
        if flat != on_ground {
            continue;
        }
        let is_line = corners[0].1.flags & VERTEX_FLAG_LINE != 0;
        let start = arena_index(ir.indices.len());
        if runs.last().is_none_or(|&(line, _)| line != is_line) {
            runs.push((is_line, start..start));
        }
        for (local, v, p) in corners {
            let Some(slot) = remap.get_mut(local) else {
                continue;
            };
            let index = *slot.get_or_insert_with(|| {
                ir.vertices.push(as_placed_prop(SodVertex {
                    position: if on_ground {
                        on_plane(p, placed.base_y)
                    } else {
                        p
                    },
                    ..*v
                }));
                arena_index(ir.vertices.len() - 1)
            });
            ir.indices.push(index);
        }
        if let Some((_, run)) = runs.last_mut() {
            run.end = arena_index(ir.indices.len());
        }
    }
    let end_vertex = arena_index(ir.vertices.len());
    if let Some(sphere) = placed.rank_sphere
        && end_vertex > first_vertex
    {
        ir.rank_spheres.push(RankSphere {
            vertices: first_vertex..end_vertex,
            centre: placed_position(sphere.centre, placed.pos, placed.base_y),
            radius: sphere.radius,
        });
    }
    record_prop_run(
        prop_runs,
        PropRun {
            first: first_vertex,
            end: end_vertex,
            shape: placed.shape,
            authored: placed.authored,
        },
    );
    runs.into_iter().map(|(_, run)| run).collect()
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{level_terrain, sloped_terrain, square_prop};
    use super::super::{MeshJoint, OpenModelMesh, PropClass, PropOpenModel, open_model_shape};
    use super::*;
    use crate::contracts::{VERTEX_FLAG_LINE_END, VERTEX_FLAG_LINE_SIDE};
    use crate::sod::{DECAL_FLAG_BIT, EPSILON_DISPLACEMENT};

    impl<'a> PropModels<'a> {
        /// Every placement uses the shared decode of its shape.
        fn shared(shapes: &'a HashMap<u16, SodModelIr>) -> Self {
            Self {
                shapes,
                own: HashMap::new(),
                chains: &[],
            }
        }
    }

    /// A world with terrain and a prop has the ocean, the terrain, and base and decal nodes.
    #[test]
    fn test_build_world_ir_structure() {
        // Raw records whose `[I1]` positions are (0, 10, 0), (10, 10, 0) and (10, 10, 10).
        let pts = vec![
            AnchorPoint { x: 0, y: -10, z: 0 },
            AnchorPoint {
                x: -10,
                y: -10,
                z: 0,
            },
            AnchorPoint {
                x: -10,
                y: -10,
                z: 10,
            },
        ];
        let map_areas = vec![MapArea {
            color: 42,
            verts: vec![0, 1, 2],
        }];

        let mut ir_models = HashMap::new();
        let mut prop_ir = SodModelIr::new("TEST_PROP");
        prop_ir.allocate_node(
            "BASE",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 3,
                index_offset: 0,
                index_count: 3,
                is_decal: false,
            },
        );
        prop_ir.allocate_node(
            "DECAL",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 3,
                index_offset: 3,
                index_count: 3,
                is_decal: true,
            },
        );
        prop_ir.vertices.resize(
            3,
            SodVertex {
                position: [1.0, 2.0, 3.0],
                normal: [0.0, 1.0, 0.0],
                palette_index: 10,
                flags: 0,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            },
        );
        prop_ir.indices = vec![0, 1, 2, 0, 1, 2];
        ir_models.insert(0x0100, prop_ir);

        let instances = [Placement::bare(0x0100, [100.0, 50.0, 200.0], 0)];
        let surface = TerrainSurface::new(&pts, &map_areas, 0.0);
        let (world_ir, runs, spans) = build_world_ir(
            &pts,
            &map_areas,
            &surface,
            &instances,
            &PropModels::shared(&ir_models),
            0.0,
            &[],
        );

        // Should contain ocean quad (4 verts), terrain triangle (3 verts), and prop base + decal
        assert!(world_ir.vertices.len() >= 7);
        assert!(world_ir.indices.len() >= 9);

        // The prop's vertices lie in runs of its shape; the ocean and terrain in none.
        assert_runs_tile_the_props(&world_ir, &runs);
        assert!(runs.iter().all(|run| run.shape == 0x0100));

        // Check node separation: WORLD_BASE and WORLD_DECAL
        let base_node = world_ir.nodes.iter().find(|n| n.name == "WORLD_BASE");
        assert!(base_node.is_some());
        let decal_node = world_ir.nodes.iter().find(|n| n.name == "WORLD_DECAL");
        assert!(decal_node.is_some());
        // The prop's spans: one triangle in each batch, inside that batch's own mesh, and no
        // node of its own.
        let mesh_of = |node: Option<&crate::contracts::SodNode>| match node.map(|n| &n.kind) {
            Some(&NodeKind::Mesh {
                index_offset,
                index_count,
                ..
            }) => index_offset..index_offset + index_count,
            _ => 0..0,
        };
        let [span] = spans.as_slice() else {
            panic!("one span per instance");
        };
        assert_eq!(span.base.end - span.base.start, 3);
        assert_eq!(span.decal.end - span.decal.start, 3);
        assert!(mesh_of(base_node).contains(&span.base.start));
        assert_eq!(mesh_of(decal_node).end, span.decal.end);
        assert!(span.nodes.is_empty());

        // Behind an `SP_1NODE` gate the same prop leaves both batches for a mesh node per
        // slice under one `LodBranch` group, which carries the gate in `[I1]`.
        let gate = LodGate {
            raw: [-100, -50, 200],
            ext: 10,
            splitdist: 105,
            near: true,
        };
        let chains = [Vec::new(), vec![gate]];
        let models = PropModels {
            shapes: &ir_models,
            own: HashMap::new(),
            chains: &chains,
        };
        let gated = [Placement {
            chain: 1,
            ..instances[0]
        }];
        let (world_ir, runs, gated_spans) =
            build_world_ir(&pts, &map_areas, &surface, &gated, &models, 0.0, &[]);
        assert_runs_tile_the_props(&world_ir, &runs);
        let lod: Vec<_> = world_ir
            .nodes
            .iter()
            .filter(|n| n.name == "WORLD_LOD")
            .collect();
        assert_eq!(lod.len(), 1);
        assert_eq!(
            lod[0].visibility,
            VisibilityCondition::LodBranch {
                point: [100.0, 50.0, 200.0],
                ext: 10,
                splitdist: 105,
                near: true,
            }
        );
        assert_eq!(lod[0].children.len(), 2, "the base and decal slices");
        let [span] = gated_spans.as_slice() else {
            panic!("one span per instance");
        };
        assert!(span.base.is_empty() && span.decal.is_empty());
        let own: Vec<NodeId> = (span.nodes.start..span.nodes.end).map(NodeId).collect();
        assert_eq!(own, lod[0].children, "its two nodes, not the shared group");
        assert!(
            world_ir.nodes.iter().all(|n| n.name != "WORLD_DECAL"),
            "nothing is left for the ungated decal batch"
        );
    }

    /// Asserts that `runs` are in vertex order, apart, and hold every prop vertex of `ir`
    /// and no other vertex.
    fn assert_runs_tile_the_props(ir: &SodModelIr, runs: &[PropRun]) {
        assert!(runs.iter().all(|run| run.first < run.end), "{runs:?}");
        assert!(
            runs.iter()
                .zip(runs.iter().skip(1))
                .all(|(a, b)| a.end <= b.first),
            "{runs:?}"
        );
        for (n, vertex) in ir.vertices.iter().enumerate() {
            let n = arena_index(n);
            let holding = runs.iter().filter(|run| (run.first..run.end).contains(&n));
            let expected = usize::from(vertex.scenery_class == SCENERY_PROP);
            assert_eq!(holding.count(), expected, "vertex {n}: {vertex:?}");
        }
    }

    /// Each placement's vertices go to a run of its shape; a placement that follows one of
    /// the same shape extends its run, one of another shape starts a new one. The raised
    /// triangles come first, then, past the ocean and ground quads, the ground ones.
    #[test]
    fn prop_runs_name_the_shape_of_each_placements_vertices() {
        let peaked = || square_prop(Some(5.0));
        let models = HashMap::from([(7, peaked()), (9, peaked())]);
        let placements = [
            Placement::bare(7, [0.0; 3], 0),
            Placement::bare(7, [20.0, 0.0, 0.0], 0),
            Placement::bare(9, [40.0, 0.0, 0.0], 0),
            Placement::bare(7, [60.0, 0.0, 0.0], 0),
        ];
        let (ir, runs, _) = build_world_ir(
            &[],
            &[],
            &TerrainSurface::default(),
            &placements,
            &PropModels::shared(&models),
            0.0,
            &[],
        );
        assert_runs_tile_the_props(&ir, &runs);
        let shapes: Vec<u16> = runs.iter().map(|run| run.shape).collect();
        assert_eq!(shapes, [7, 9, 7, 7, 9, 7]);
        // A peak triangle has three vertices and a ground square four.
        let lengths: Vec<u32> = runs.iter().map(|run| run.end - run.first).collect();
        assert_eq!(lengths, [6, 3, 3, 8, 4, 4]);

        // A run that ends where an empty range starts is left alone.
        let mut kept = runs.clone();
        let empty = PropRun {
            first: runs[2].end,
            shape: 7,
            ..runs[2]
        };
        record_prop_run(&mut kept, empty);
        assert_eq!(kept, runs);
    }

    /// Without `MAP.BIN` the world is the ocean quad, then a flat ground quad.
    #[test]
    fn test_build_world_ir_without_map_lays_ocean_then_ground() {
        let (world_ir, _, _) = build_world_ir(
            &[],
            &[],
            &TerrainSurface::default(),
            &[],
            &PropModels::shared(&HashMap::new()),
            5.0,
            &[],
        );
        assert_eq!(world_ir.vertices.len(), 8);
        assert_eq!(world_ir.indices, [0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
        let (ocean, ground) = world_ir.vertices.split_at(4);
        assert!(ocean.iter().all(|v| v.palette_index == OCEAN_COLOR
            && v.scenery_class == SCENERY_OCEAN
            && (v.position[1] - 4.0).abs() < f32::EPSILON));
        assert!(ground.iter().all(|v| v.palette_index == GROUND_COLOR
            && v.scenery_class == SCENERY_TERRAIN
            && (v.position[1] - 5.0).abs() < f32::EPSILON));
        assert!(world_ir.nodes.iter().all(|n| n.name != "WORLD_DECAL"));
    }

    /// The prop vertices that the indices of the world node `node` reach.
    fn prop_vertices(ir: &SodModelIr, node: &str) -> Vec<[f32; 3]> {
        let Some(&NodeKind::Mesh {
            index_offset,
            index_count,
            ..
        }) = ir.nodes.iter().find(|n| n.name == node).map(|n| &n.kind)
        else {
            return Vec::new();
        };
        let mut found: Vec<[f32; 3]> = ir
            .indices
            .iter()
            .skip(index_offset as usize)
            .take(index_count as usize)
            .map(|&i| &ir.vertices[i as usize])
            .filter(|v| v.scenery_class == SCENERY_PROP)
            .map(|v| v.position)
            .collect();
        found.sort_by(|a, b| a.partial_cmp(b).unwrap());
        found.dedup();
        found
    }

    /// The world IR of the sloped terrain with `prop` placed at `at`.
    fn world_with(prop: SodModelIr, at: [f32; 3]) -> SodModelIr {
        let (pts, areas) = sloped_terrain();
        let models = HashMap::from([(0x0391, prop)]);
        let surface = TerrainSurface::new(&pts, &areas, 0.0);
        build_world_ir(
            &pts,
            &areas,
            &surface,
            &[Placement::bare(0x0391, at, 0)],
            &PropModels::shared(&models),
            0.0,
            &[],
        )
        .0
    }

    #[test]
    fn a_flat_prop_on_the_terrain_is_a_decal_snapped_to_its_height() {
        // 4 mm off the plane at the centre: rasterised alone it would tie with the terrain.
        let ir = world_with(square_prop(None), [60.0, 10.604, 20.0]);
        let decal = prop_vertices(&ir, "WORLD_DECAL");
        assert_eq!(decal.len(), 4, "the tile belongs to the decal batch");
        assert!(prop_vertices(&ir, "WORLD_BASE").is_empty());
        for [x, y, _] in decal {
            let terrain = 10.0 + 0.01 * x;
            assert!(
                (y - terrain).abs() < 1e-3,
                "vertex at x={x}: y={y}, terrain={terrain}"
            );
        }
    }

    #[test]
    fn a_flat_prop_above_the_terrain_stays_in_the_base_batch() {
        let ir = world_with(square_prop(None), [60.0, 12.6, 20.0]);
        assert_eq!(prop_vertices(&ir, "WORLD_BASE").len(), 4);
        assert!(prop_vertices(&ir, "WORLD_DECAL").is_empty());
    }

    #[test]
    fn a_standing_prop_stays_in_the_base_batch() {
        let ir = world_with(square_prop(Some(5.0)), [60.0, 10.604, 20.0]);
        assert_eq!(prop_vertices(&ir, "WORLD_BASE").len(), 5);
        assert!(prop_vertices(&ir, "WORLD_DECAL").is_empty());
    }

    /// A placed prop's mesh decals go in the decal batch, still in their tie, and its base,
    /// turning part and lamp stay in the base batch.
    /// A placed prop keeps the face normal on a line's corners (`set_line_host_normals`), and of
    /// a filled vertex's `smooth_normal` the material slot alone.
    #[test]
    fn a_placed_props_line_keeps_its_faces_normal() {
        let mut v = SodVertex {
            position: [0.0; 3],
            normal: [1.0, 0.0, 0.0],
            palette_index: 1,
            flags: VERTEX_FLAG_LINE,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0, 127, 0, 5],
        };
        assert_eq!(as_placed_prop(v).smooth_normal, [0, 127, 0, 5]);
        v.flags = 0;
        assert_eq!(as_placed_prop(v).smooth_normal, [0, 0, 0, 5]);
    }

    #[test]
    fn a_placed_props_mesh_decals_go_in_the_decal_batch() {
        let square = |x: f32, colour: u8| {
            let [a, b, c, d] =
                [[x, 0.0], [x, 1.0], [x + 1.0, 1.0], [x + 1.0, 0.0]].map(|[x, z]| [x, 0.5 * z, z]);
            [([a, b, c], colour), ([a, c, d], colour)]
        };
        let prop = PropOpenModel {
            id: 0x0391,
            min: [0.0, 0.0, 0.0],
            max: [2.0, 1.0, 1.0],
            class: PropClass::Building,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            mesh: Some(OpenModelMesh {
                triangles: [
                    square(0.0, 10),
                    square(1.0, 11),
                    square(0.0, 20),
                    square(1.0, 21),
                ]
                .concat(),
                decals: 4,
                under_decals: vec![0, 1, 2, 3],
                joints: [2..4, 6..8]
                    .map(|triangles| MeshJoint {
                        triangles,
                        pivot: [1.0, 0.0, 0.0],
                        axis: [0.0, 0.0, 1.0],
                        operand: 0x14,
                    })
                    .to_vec(),
                lamps: vec![([1.0, 1.0, 0.5], 219)],
                keep_orientation: true,
                ..OpenModelMesh::default()
            }),
            colour: None,
            dressing: None,
            scatter: None,
        };
        let ir = world_with(open_model_shape(&prop), [60.0, 20.0, 20.0]);
        let drawn = |node: &str| {
            let Some(&NodeKind::Mesh {
                index_offset,
                index_count,
                ..
            }) = ir.nodes.iter().find(|n| n.name == node).map(|n| &n.kind)
            else {
                return std::collections::BTreeSet::new();
            };
            ir.indices
                .iter()
                .skip(index_offset as usize)
                .take(index_count as usize)
                .map(|&i| &ir.vertices[i as usize])
                .filter(|v| v.scenery_class == SCENERY_PROP)
                .map(|v| (v.palette_index, v.decal_tie))
                .collect()
        };
        assert_eq!(drawn("WORLD_DECAL"), [(20, 1), (21, 1)].into());
        assert_eq!(drawn("WORLD_BASE"), [(10, 1), (11, 1), (219, 0)].into());
    }

    /// A list-ranked prop keeps its vertices' ranks, and its rank sphere moves with it.
    #[test]
    fn a_ranked_prop_carries_its_ranks_and_its_moved_rank_sphere() {
        let mut prop = square_prop(Some(5.0));
        for (rank, v) in (1..).zip(&mut prop.vertices) {
            v.list_rank = rank;
        }
        prop.rank_spheres.push(RankSphere {
            vertices: 0..5,
            centre: [0.0, 2.5, 0.0],
            radius: 3.5,
        });
        let local = prop.vertices[0].position;
        let ir = world_with(prop, [500.0, 10.0, 20.0]);

        let [sphere] = ir.rank_spheres.as_slice() else {
            panic!("one rank sphere, got {:?}", ir.rank_spheres);
        };
        let placed = &ir.vertices[sphere.vertices.start as usize..sphere.vertices.end as usize];
        assert_eq!(placed.len(), 5);
        let mut ranks: Vec<u32> = placed.iter().map(|v| v.list_rank).collect();
        ranks.sort_unstable();
        assert_eq!(ranks, [1, 2, 3, 4, 5]);
        // The first triangle's first corner is the shape's vertex 0.
        let moved = placed[0].position;
        let offset = [0, 1, 2].map(|k| moved[k] - local[k]);
        assert_eq!(sphere.centre, [offset[0], 2.5 + offset[1], offset[2]]);
        assert_eq!(sphere.radius, 3.5);
    }

    /// Scenery keeps its baked shade in the modern look: a placed prop carries no paint ramp.
    #[test]
    fn a_placed_prop_carries_no_paint_ramp() {
        let mut v = square_prop(None).vertices[0];
        v.set_ramp([16, 47]);
        assert_eq!(as_placed_prop(v).ramp(), None);
    }

    #[test]
    fn a_flat_prop_with_no_terrain_below_stays_in_the_base_batch() {
        let ir = world_with(square_prop(None), [500.0, 10.0, 20.0]);
        assert_eq!(prop_vertices(&ir, "WORLD_BASE").len(), 4);
        assert!(prop_vertices(&ir, "WORLD_DECAL").is_empty());
    }

    /// Off the terrain, 75 m up, a flat prop lying on an earlier flat prop (the castle's green
    /// strip on its moat, `world-scene-ground-pass.md` section 6.9) is a decal of it: the earlier
    /// one stays in the base batch, the later one is drawn after it in the decal batch.
    #[test]
    fn a_flat_prop_on_an_earlier_flat_prop_is_a_decal() {
        let (pts, areas) = sloped_terrain();
        let mut moat = square_prop(None);
        for v in &mut moat.vertices {
            v.position[0] *= 10.0;
            v.position[2] *= 10.0;
        }
        let models = HashMap::from([(0x04AC, moat), (0x0539, square_prop(None))]);
        let surface = TerrainSurface::new(&pts, &areas, 0.0);
        let placements = [
            Placement::bare(0x04AC, [500.0, 75.0, 20.0], 0),
            Placement::bare(0x0539, [505.0, 75.0, 23.0], 0),
        ];
        let (ir, ..) = build_world_ir(
            &pts,
            &areas,
            &surface,
            &placements,
            &PropModels::shared(&models),
            0.0,
            &[],
        );
        assert_eq!(prop_vertices(&ir, "WORLD_BASE").len(), 4);
        let decal = prop_vertices(&ir, "WORLD_DECAL");
        assert_eq!(decal.len(), 4, "the strip belongs to the decal batch");
        assert!(
            decal
                .iter()
                .all(|&[x, y, _]| (y - 75.0).abs() < 1e-4 && x > 500.0)
        );
    }

    /// A flat prop lying both on the terrain and on an earlier flat prop takes the terrain's
    /// height, not the earlier prop's: the terrain snap comes first.
    #[test]
    fn a_flat_prop_on_the_terrain_and_an_earlier_prop_takes_the_terrain_height() {
        let (pts, areas) = sloped_terrain();
        let mut apron = square_prop(None);
        for v in &mut apron.vertices {
            v.position[0] *= 3.0;
            v.position[2] *= 3.0;
        }
        let models = HashMap::from([(0x0370, apron), (0x0539, square_prop(None))]);
        let surface = TerrainSurface::new(&pts, &areas, 0.0);
        let placements = [
            Placement::bare(0x0370, [60.0, 10.6, 20.0], 0),
            Placement::bare(0x0539, [62.0, 10.6, 18.0], 0),
        ];
        let (ir, ..) = build_world_ir(
            &pts,
            &areas,
            &surface,
            &placements,
            &PropModels::shared(&models),
            0.0,
            &[],
        );
        let decal = prop_vertices(&ir, "WORLD_DECAL");
        assert_eq!(decal.len(), 8, "both props belong to the decal batch");
        for [x, y, _] in decal {
            let terrain = 10.0 + 0.01 * x;
            assert!(
                (y - terrain).abs() < 1e-4,
                "vertex at x={x}: y={y}, terrain={terrain}"
            );
        }
    }

    /// The index counts of the world's prop-holding [`GROUND_NODE`] nodes, in order.
    fn ground_runs(ir: &SodModelIr) -> Vec<u32> {
        ir.meshes()
            .filter(|m| m.node.name == GROUND_NODE)
            .filter(|m| {
                m.indices
                    .iter()
                    .any(|&i| ir.vertices[i as usize].scenery_class == SCENERY_PROP)
            })
            .map(|m| arena_index(m.indices.len()))
            .collect()
    }

    /// A prop flat on the ground plane off the terrain is ground, one node per run of
    /// filled or line triangles, so the fill's outline is drawn before the line.
    #[test]
    fn a_prop_on_the_ground_plane_is_ground_in_runs_of_fill_and_line() {
        let mut prop = square_prop(None);
        let line = |x: f32, flags: u8| SodVertex {
            position: [x, 0.0, 0.0],
            normal: [4.0, 0.0, 0.0],
            palette_index: 40,
            flags: VERTEX_FLAG_LINE | flags,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        prop.vertices.extend([
            line(-2.0, 0),
            line(-2.0, VERTEX_FLAG_LINE_SIDE),
            line(2.0, VERTEX_FLAG_LINE_END | VERTEX_FLAG_LINE_SIDE),
            line(2.0, VERTEX_FLAG_LINE_END),
        ]);
        // Fill, line, then fill again.
        prop.indices = vec![0, 1, 2, 4, 5, 6, 4, 6, 7, 0, 2, 3];
        if let Some(NodeKind::Mesh {
            vertex_count,
            index_count,
            ..
        }) = prop.nodes.first_mut().map(|n| &mut n.kind)
        {
            *vertex_count = 8;
            *index_count = 12;
        }
        let ir = world_with(prop, [500.0, 0.0, 20.0]);
        assert_eq!(ground_runs(&ir), [3, 6, 3]);
        assert!(prop_vertices(&ir, "WORLD_BASE").is_empty());
        assert!(prop_vertices(&ir, GROUND_NODE).iter().all(|p| p[1] == 0.0));
    }

    /// A tile lying 1 mm above level terrain at the ground plane is snapped onto it and is
    /// ground, its decal triangles included.
    #[test]
    fn a_snapped_decal_on_level_terrain_is_ground() {
        let mut prop = square_prop(None);
        for v in &mut prop.vertices {
            v.position[1] = EPSILON_DISPLACEMENT;
            v.flags = DECAL_FLAG_BIT;
        }
        let (pts, areas) = level_terrain();
        let models = HashMap::from([(0x0391, prop)]);
        let surface = TerrainSurface::new(&pts, &areas, 0.0);
        let (ir, _, _) = build_world_ir(
            &pts,
            &areas,
            &surface,
            &[Placement::bare(0x0391, [60.0, 0.0, 20.0], 0)],
            &PropModels::shared(&models),
            0.0,
            &[],
        );
        assert_eq!(ground_runs(&ir), [6]);
        assert!(prop_vertices(&ir, "WORLD_DECAL").is_empty());
    }

    /// Only the triangles on the ground plane leave a standing prop for the ground.
    #[test]
    fn a_standing_prop_keeps_its_raised_triangles_in_the_base_batch() {
        let ir = world_with(square_prop(Some(5.0)), [500.0, 0.0, 20.0]);
        assert_eq!(ground_runs(&ir), [6]);
        assert_eq!(prop_vertices(&ir, "WORLD_BASE").len(), 3);
    }

    /// A standing prop's face 7.8125 mm below the ground plane, as `LOCATION`'s infield lies,
    /// is ground put exactly on the plane, so it paints over ground painted before it.
    #[test]
    fn a_standing_prop_face_just_below_the_ground_plane_is_ground() {
        let ir = world_with(square_prop(Some(5.0)), [500.0, -0.007_812_5, 20.0]);
        assert_eq!(ground_runs(&ir), [6]);
        let ground_heights: Vec<f32> = ir
            .meshes()
            .filter(|m| m.node.name == GROUND_NODE)
            .flat_map(|m| m.indices.iter().map(|&i| &ir.vertices[i as usize]))
            .filter(|v| v.scenery_class == SCENERY_PROP)
            .map(|v| v.position[1])
            .collect();
        assert_eq!(ground_heights.len(), 6);
        assert!(ground_heights.iter().all(|&y| y == 0.0));
        assert_eq!(prop_vertices(&ir, "WORLD_BASE").len(), 3);
    }

    /// A standing prop's face more than `GROUND_LIE_TOLERANCE` off the plane stays in the base
    /// batch at its height.
    #[test]
    fn a_standing_prop_face_off_the_ground_plane_stays_in_the_base_batch() {
        let ir = world_with(square_prop(Some(5.0)), [500.0, 0.2, 20.0]);
        assert!(ground_runs(&ir).is_empty());
        let base = prop_vertices(&ir, "WORLD_BASE");
        assert_eq!(base.len(), 5);
        assert_eq!(base.iter().filter(|p| (p[1] - 0.2).abs() < 1e-6).count(), 4);
    }

    /// A facing gate a register tape decides is recorded for every node its mesh makes, flat
    /// ground and gated alike, once per tape, while the node itself keeps the plane test.
    #[test]
    fn a_taped_facing_gate_is_recorded_beside_every_node_it_gates() {
        let mut prop = square_prop(Some(5.0));
        if let Some(node) = prop.nodes.first_mut() {
            node.visibility = VisibilityCondition::FacesEye {
                point: [0.0, 1.0, 0.0],
                normal: [0.0, 0.0, 1.0],
                replay: Some(0),
            };
        }
        prop.register_tape = RegisterTape {
            steps: vec![crate::contracts::TapeStep::Face { corners: [0, 1, 2] }],
            scale_index: 6,
            ground_y_offset: 0,
        };
        let (pts, areas) = sloped_terrain();
        let surface = TerrainSurface::new(&pts, &areas, 0.0);
        let models = HashMap::from([(0x0391, prop)]);
        let placements = [
            Placement::bare(0x0391, [60.0, 0.0, 20.0], 0),
            Placement::bare(0x0391, [80.0, 30.0, 20.0], 0),
        ];
        let (ir, _, _, _, _, replays) = build_world_ir_with(
            &pts,
            &areas,
            &surface,
            &placements,
            &PropModels::shared(&models),
            0.0,
            &[],
            Bake::All,
        );
        assert_eq!(replays.tapes.len(), 1);
        let gated: Vec<_> = ir
            .nodes
            .iter()
            .filter(|n| matches!(n.visibility, VisibilityCondition::FacesEye { .. }))
            .collect();
        assert!(gated.iter().any(|n| n.name == GROUND_NODE), "a flat node");
        assert_eq!(
            replays.nodes.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            gated.iter().map(|n| n.id).collect::<Vec<_>>()
        );
        for (node, (_, replay)) in gated.iter().zip(&replays.nodes) {
            assert!(matches!(
                node.visibility,
                VisibilityCondition::FacesEye { replay: None, .. }
            ));
            assert_eq!((replay.tape, replay.verdict), (0, 0));
        }
        assert!(
            replays
                .nodes
                .iter()
                .any(|(_, r)| r.pos.map(f32::to_bits) == [80.0f32, 30.0, 20.0].map(f32::to_bits))
        );
    }

    /// A gated prop section leaves the base batch for a `WORLD_GATED` node whose gate is
    /// moved by the prop's placement and tests the plane, whatever the tape decides beside it.
    #[test]
    fn a_facing_gated_prop_section_is_its_own_node_with_the_gate_in_world_space() {
        let mut prop = square_prop(Some(5.0));
        let gate = VisibilityCondition::FacesEye {
            point: [0.0, 1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            replay: Some(3),
        };
        if let Some(node) = prop.nodes.first_mut() {
            node.visibility = gate;
        }
        let ir = world_with(prop, [60.0, 12.6, 20.0]);
        assert!(prop_vertices(&ir, "WORLD_BASE").is_empty());
        assert_eq!(prop_vertices(&ir, "WORLD_GATED").len(), 5);
        let gated = ir.nodes.iter().find(|n| n.name == "WORLD_GATED");
        assert_eq!(
            gated.map(|n| n.visibility),
            Some(VisibilityCondition::FacesEye {
                point: [60.0, 13.6, 20.0],
                normal: [0.0, 0.0, 1.0],
                replay: None,
            })
        );
    }

    /// A prop the distance cut may drop leaves the base batch for its own group, which carries
    /// the cut at its position, and its meshes hang under that group.
    #[test]
    fn a_prop_the_distance_cut_may_drop_hangs_under_its_own_reach_group() {
        let (pts, areas) = sloped_terrain();
        let models = HashMap::from([(0x0391, square_prop(Some(5.0)))]);
        let surface = TerrainSurface::new(&pts, &areas, 0.0);
        let placement = Placement {
            reach: Some(14),
            ..Placement::bare(0x0391, [60.0, 12.6, 20.0], 0)
        };
        let (ir, _, spans) = build_world_ir(
            &pts,
            &areas,
            &surface,
            &[placement],
            &PropModels::shared(&models),
            0.0,
            &[],
        );
        assert!(prop_vertices(&ir, "WORLD_BASE").is_empty());
        assert_eq!(prop_vertices(&ir, "WORLD_GATED").len(), 5);
        let reach: Vec<_> = ir
            .nodes
            .iter()
            .filter(|n| n.name == "WORLD_REACH")
            .collect();
        let [group] = reach.as_slice() else {
            panic!("one reach group, not {}", reach.len());
        };
        assert_eq!(
            group.visibility,
            VisibilityCondition::ScaleReach {
                point: [60.0, 12.6, 20.0],
                scale_index: 14,
            }
        );
        let gated = ir.nodes.iter().find(|n| n.name == "WORLD_GATED");
        assert_eq!(gated.and_then(|n| n.parent), Some(group.id));
        let [span] = spans.as_slice() else {
            panic!("one span per placement");
        };
        assert!(span.base.is_empty() && !span.nodes.is_empty());
    }

    /// A `BZLT` far section of a prop moves with the placement like a facing gate.
    #[test]
    fn a_depth_gated_prop_section_carries_its_point_into_world_space() {
        let mut prop = square_prop(Some(5.0));
        if let Some(node) = prop.nodes.first_mut() {
            node.visibility = VisibilityCondition::BeyondDepth {
                point: [0.0, 1.0, 0.0],
                depth: 40.0,
            };
        }
        let ir = world_with(prop, [60.0, 12.6, 20.0]);
        let gated = ir.nodes.iter().find(|n| n.name == "WORLD_GATED");
        assert_eq!(
            gated.map(|n| n.visibility),
            Some(VisibilityCondition::BeyondDepth {
                point: [60.0, 13.6, 20.0],
                depth: 40.0,
            })
        );
    }

    /// `push_prop_mesh` before #2504, placing and classifying the mesh itself.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "arena indices are u32 offsets into small test meshes"
    )]
    fn oracle_push_prop_mesh(
        ir: &mut SodModelIr,
        prop_runs: &mut Vec<PropRun>,
        mesh: &ShapeMesh<'_>,
        placed: Placed<'_>,
        on_ground: bool,
    ) -> Vec<Range<u32>> {
        let first_vertex = arena_index(ir.vertices.len());
        let mut runs: Vec<(bool, Range<u32>)> = Vec::new();
        let mut remap: Vec<Option<u32>> = vec![None; mesh.vertices.len()];
        for tri in mesh.indices.as_chunks::<3>().0 {
            let Some(corners) = prop_triangle(mesh, placed, tri) else {
                continue;
            };
            if lies_flat(&corners, placed) != on_ground {
                continue;
            }
            let is_line = corners[0].1.flags & VERTEX_FLAG_LINE != 0;
            let start = arena_index(ir.indices.len());
            if runs.last().is_none_or(|&(line, _)| line != is_line) {
                runs.push((is_line, start..start));
            }
            for (local, v, p) in corners {
                let Some(slot) = remap.get_mut(local) else {
                    continue;
                };
                let index = *slot.get_or_insert_with(|| {
                    ir.vertices.push(SodVertex {
                        position: if on_ground {
                            [p[0], placed.base_y, p[2]]
                        } else {
                            p
                        },
                        scenery_class: SCENERY_PROP,
                        true_colour: [0; 4],
                        smooth_normal: [0; 4],
                        ..*v
                    });
                    arena_index(ir.vertices.len() - 1)
                });
                ir.indices.push(index);
            }
            if let Some((_, run)) = runs.last_mut() {
                run.end = arena_index(ir.indices.len());
            }
        }
        let end_vertex = arena_index(ir.vertices.len());
        if let Some(sphere) = placed.rank_sphere
            && end_vertex > first_vertex
        {
            ir.rank_spheres.push(RankSphere {
                vertices: first_vertex..end_vertex,
                centre: placed_position(sphere.centre, placed.pos, placed.base_y),
                radius: sphere.radius,
            });
        }
        record_prop_run(
            prop_runs,
            PropRun {
                first: first_vertex,
                end: end_vertex,
                shape: placed.shape,
                authored: placed.authored,
            },
        );
        runs.into_iter().map(|(_, run)| run).collect()
    }

    /// `Sharing::share`'s flat-triangle list and `shared_mesh` before #2504.
    fn oracle_share(mesh: &ShapeMesh<'_>, placed: Placed<'_>) -> Option<(Vec<usize>, SharedMesh)> {
        let mut flat = Vec::new();
        let mut standing = false;
        for (k, tri) in mesh.indices.as_chunks::<3>().0.iter().enumerate() {
            if lies_flat(&prop_triangle(mesh, placed, tri)?, placed) {
                flat.push(k);
            } else {
                standing = true;
            }
        }
        if !standing {
            return None;
        }
        let mut shared = SharedMesh {
            shape: placed.shape,
            authored: placed.authored,
            rank_sphere: placed.rank_sphere.map(|s| (s.centre, s.radius)),
            ..SharedMesh::default()
        };
        let mut remap: Vec<Option<u32>> = vec![None; mesh.vertices.len()];
        for tri in mesh.indices.as_chunks::<3>().0 {
            let Some(corners) = prop_triangle(mesh, placed, tri) else {
                continue;
            };
            if lies_flat(&corners, placed) {
                continue;
            }
            for (local, v, _) in corners {
                let Some(slot) = remap.get_mut(local) else {
                    continue;
                };
                let index = *slot.get_or_insert_with(|| {
                    shared.vertices.push(SodVertex {
                        scenery_class: SCENERY_PROP,
                        true_colour: [0; 4],
                        smooth_normal: [0; 4],
                        ..*v
                    });
                    arena_index(shared.vertices.len().saturating_sub(1))
                });
                shared.indices.push(index);
            }
        }
        Some((flat, shared))
    }

    /// Placing through one reused [`Scratch`] appends, returns and shares what the old
    /// per-pass placement did: a shape at several heights (flat, within the lie tolerance,
    /// standing), a snapped placement, a triangle naming a vertex outside the mesh, and a
    /// smaller mesh after a larger one.
    #[test]
    fn classifying_once_matches_the_per_pass_placement() {
        let mut stray = square_prop(Some(3.0));
        stray.indices.extend_from_slice(&[0, 2, 99]);
        let models = [square_prop(Some(9.0)), stray, square_prop(None)];
        let sphere = RankSphere {
            vertices: 0..4,
            centre: [0.0, 1.0, 0.0],
            radius: 2.0,
        };
        let snapped = vec![[0.0, 10.0, 0.0]; 5];
        let (mut new, mut old) = (SodModelIr::new("NEW"), SodModelIr::new("OLD"));
        let (mut new_runs, mut old_runs) = (Vec::new(), Vec::new());
        let mut sharing = Sharing::default();
        let mut scratch = Scratch::default();
        for (shape, model) in (1u16..).zip(&models) {
            // A shape's rank sphere is the shape's, the same at every placement.
            let rank_sphere = (shape == 2).then_some(&sphere);
            for (y, ground) in [
                (0.0, None),
                (0.05, None),
                (0.5, None),
                (0.0, Some(snapped.as_slice())),
            ] {
                let placed = Placed {
                    pos: [3.0, y, -4.0],
                    ground,
                    base_y: 10.0,
                    shape,
                    authored: true,
                    rank_sphere,
                };
                for (ordinal, mesh) in model.meshes().enumerate() {
                    scratch.classify(&mesh, placed);
                    let shared = sharing.share(&mesh, &scratch.triangles, ordinal, placed);
                    let expected = oracle_share(&mesh, placed);
                    assert_eq!(shared.is_some(), expected.is_some());
                    if let (Some(index), Some((flat, mesh))) = (shared, expected) {
                        assert_eq!(sharing.by_mesh.get(&(shape, ordinal, flat)), Some(&index));
                        assert_eq!(sharing.props.meshes.get(index as usize), Some(&mesh));
                    }
                    for on_ground in [true, false] {
                        assert_eq!(
                            push_prop_mesh(
                                &mut new,
                                &mut new_runs,
                                &mesh,
                                placed,
                                on_ground,
                                &mut scratch,
                            ),
                            oracle_push_prop_mesh(
                                &mut old,
                                &mut old_runs,
                                &mesh,
                                placed,
                                on_ground
                            )
                        );
                    }
                }
            }
        }
        assert_eq!(new.vertices, old.vertices);
        assert_eq!(new.indices, old.indices);
        assert_eq!(new.rank_spheres, old.rank_spheres);
        assert_eq!(new_runs, old_runs);
        assert!(!new.indices.is_empty());
    }

    /// The memo answers and allocates what calling [`lod_parent`] every time did, for chains
    /// that share a prefix, repeat, and come back after others.
    #[test]
    fn memoised_lod_parents_match_the_unmemoised_ones() {
        let gate = |splitdist: i32, near: bool| LodGate {
            raw: [splitdist, 0, 0],
            ext: 10,
            splitdist,
            near,
        };
        let chains = [
            Vec::new(),
            vec![gate(100, true)],
            vec![gate(100, true), gate(50, false)],
            vec![gate(100, true), gate(50, true)],
            vec![gate(200, false)],
        ];
        let shapes = HashMap::new();
        let models = PropModels {
            shapes: &shapes,
            own: HashMap::new(),
            chains: &chains,
        };
        let order = [2, 0, 2, 1, 3, 4, 2, 3, 1, 4, 0];
        let (mut new, mut old) = (SodModelIr::new("NEW"), SodModelIr::new("OLD"));
        let root_of = |ir: &mut SodModelIr| {
            ir.allocate_node(
                "ROOT",
                None,
                IDENTITY_MATRIX,
                VisibilityCondition::Always,
                NodeKind::TransformGroup,
            )
        };
        let (new_root, old_root) = (root_of(&mut new), root_of(&mut old));
        let (mut new_groups, mut old_groups) = (HashMap::new(), HashMap::new());
        let mut parents = vec![None; chains.len()];
        for chain in order {
            let memoised = memo_lod_parent(
                &mut new,
                new_root,
                &models,
                chain,
                2.0,
                &mut new_groups,
                &mut parents,
            );
            let called = lod_parent(&mut old, old_root, &models, chain, 2.0, &mut old_groups);
            assert_eq!(memoised, called);
        }
        assert_eq!(new.nodes, old.nodes);
        assert_eq!(new.nodes.len(), 5);
    }
}
