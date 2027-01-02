//! Draws a [`SceneFrame`] of a [`FilmScene`]: the world plus one draw per actor.
//!
//! Every shape is uploaded once. An actor whose light differs from the scene's
//! ([`stunt_core::scene::ActorDraw::light`]), or whose shape's parts are turned by the angle
//! bank ([`stunt_core::scene::ActorDraw::bank`]), draws its own copy of its shape decoded under
//! that light and bank, since `OP_SHADES` bakes the light into the colours and the `ROT*`
//! opcodes turn the parts as the shape decodes; the copy is kept while the actor draws the same
//! shape, and a new light or bank rewrites its vertices only when they change.
//! Each draw, the world's included, gets its own per-draw uniform, a [`ModelUniform`] at its
//! own dynamic offset in one uniform buffer, so two actors sharing a shape render at their own
//! poses within one render pass. Its matrix is eye-relative ([`eye_relative_matrix`]): the
//! camera uniform carries no translation. [`SceneRenderer::prepare`] uploads every per-draw
//! uniform of a frame with one `Queue::write_buffer` before the pass is submitted, never one per
//! draw (`research/render-perf/lavapipe-render-time.md`).
//!
//! Frame use is two-phase because a render pass borrows its bind groups: call
//! [`SceneRenderer::prepare`] (uploads camera and matrices, may grow the uniform buffer), then
//! [`SceneRenderer::draw`] inside the pass. Opaque base meshes of every draw precede the
//! decal meshes of every draw per `[I5]`, which write no depth, so a later decal covers an
//! earlier one wherever both pass against the base. Before those, decals write their depth behind
//! them, ground shadows aside, so one with nothing under it hides what is drawn later behind it. An actor that casts a shadow gets a second draw of
//! its shape, flattened onto the ground and filled in palette index 0, which lies on the
//! terrain and so goes in the decal pass whole, through a pipeline that culls no faces.
//!
//! A sprite (`OP_ANIMATE`, [`SpriteDraw`]) is its image uploaded once as a unit square of
//! one quad per run of equal pixels, index 0 left out, drawn through a per-draw uniform whose matrix
//! turns the square to face the camera at the sprite's centre and size, in its actor's layer.
//! A sprite the scenery walk gives a place ([`SpriteDraw::after`]) is drawn after the
//! depth-tested draws, among the actors in painted order, with no depth test, then the world's props the walk draws after it are drawn again
//! from their own runs of the world mesh, so they cover it; the world's main draw leaves them
//! out. The world stays depth-tested throughout (`research/parity/drawing/painter-order.md`).
//! The modern look lays every painted actor's depth before the depth-tested draws and paints
//! their colours at the same places as the parity look
//! (docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md).
//! The modern look draws each sprite instead as one quad sampling its cel from the scene's
//! sprite atlas ([`SpriteAtlas`]), laid over what is there with a feathered edge
//! ([`crate::pipeline::SpritePipelines`]); an unplaced one is then drawn after every other
//! draw, depth-tested but writing no depth.
//!
//! A view-facing prop whose box ([`GpuModel::bounds`]) lies wholly outside the view frustum is
//! skipped, as the world's off-screen nodes are, since it would cover no pixel
//! ([`GpuModel::in_frustum`] keeps a prop with discs under a lens other than the default; the
//! world's walk keeps a node whose subtree holds discs likewise).
//!
//! Complies with `[I1]` (frames arrive in right-handed metres) and `[I5]`.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use stunt_core::clock::Instant;

use glam::{Mat4, Vec3};

use stunt_core::contracts::{
    CameraTransform, ListPaint, NodeKind, SCENERY_OCEAN, ShapeExtent, SodModelIr, SodVertex,
    VERTEX_FLAG_LINE, VERTEX_FLAG_PRESHADED, VisibilityCondition,
};
use stunt_core::scene::{
    ActiveOverride, FilmScene, OverrideTarget, RelitShapes, SceneFrame, SpriteDraw,
    is_giant_shadow_caster,
};
use stunt_core::sod::{AngleBank, ROLL_OPERAND, ShadeLight};
use stunt_core::sprite::SpriteImage;
use stunt_core::world::{
    ArenaSpan, GROUND_NODE, MeshSpans, PlacementRecords, PropRun, TerrainRun, UnbakedProps, World,
    WorldMesh,
};

use crate::backdrop::is_space_backdrop;
use crate::camera::{
    CameraController, CameraGpuResources, CameraMode, MODERN_NEAR_CLIP, Projection, SUN_CASCADES,
    eye_relative_matrix, terrain_ranks,
};
use crate::eye_clip::{EyeClip, SIDE_PIXELS, close_near, closest_inside_near, cut_actor};
use crate::gouraud::{GpuCorner, outlined_shape, walked};
use crate::ground_cache::{GroundCache, GroundCacheStats};
use crate::labels::Candidate;
use crate::mesh::{
    GpuMeshSlice, GpuModel, NodeBounds, OurProps, TaggedSlices, WorldSlices, frustum_keeps,
    is_our_prop,
};
use crate::outline::outlines_all;
use crate::outline::{Outlined, outlined_cut, turned};
use crate::paint::PaintRun;
use crate::palette::PaletteLut;
use crate::particles::{ParticleGpu, merge_lights};
use crate::pick::PickedObject;
use crate::pipeline::{
    InstancedPipelines, LAYER_PROP, ModelUniform, OcclusionPipelines, RenderPipelines,
    ShadowPipelines, SpritePipelines, SunDepthPipelines,
};
use crate::renderer::{Look, ModernEffects, ShadowTarget, UploadTimes};
use crate::rotors::{Rotors, leave_out, rotor_spin};
use crate::sprite_atlas::{SpriteAtlas, quad_ir};
use crate::sprite_light::{CelCounts, SpriteLights, sprite_lights};
use crate::stream_buffers::{StreamBuffers, StreamBytes};
use crate::world_instances::{OutlineCut, WorldInstances};
use crate::world_stream::{StreamSource, WorldStream};
use stunt_core::contracts::{NodeId, SodNode, arena_index};
use stunt_core::hash::FxBuild;
use stunt_core::island_palette::IslandPalette;

/// What a draw reads its geometry from: an uploaded shape's buffers, the world stream's, or
/// the ground cache's.
#[derive(Clone, Copy, Debug)]
enum Drawable<'a> {
    Model(&'a GpuModel),
    Stream(&'a StreamBuffers),
    Ground(&'a GroundCache),
}

impl<'a> Drawable<'a> {
    /// The `@group(3)` bind group it draws with: a shape's corner buffer's, else `shared`.
    fn corner_group(&self, shared: &'a wgpu::BindGroup) -> &'a wgpu::BindGroup {
        match self {
            Self::Model(model) => model.corner_group(shared),
            Self::Stream(_) | Self::Ground(_) => shared,
        }
    }

    fn draw_slices(&self, rpass: &mut wgpu::RenderPass<'_>, meshes: &[GpuMeshSlice]) {
        match self {
            Self::Model(model) => model.draw_slices(rpass, meshes),
            Self::Stream(buffers) => buffers.draw_slices(rpass, meshes),
            Self::Ground(cache) => cache.draw_slices(rpass, meshes),
        }
    }

    /// The outlines of `meshes` in `instances` brush stamps; only the world has an outline list,
    /// so a shape draws none.
    fn draw_edges(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        meshes: &[GpuMeshSlice],
        instances: u32,
    ) {
        match self {
            Self::Stream(buffers) => buffers.draw_edges(rpass, meshes, instances),
            // The cache's outlines are quads (`GroundCache::draw_edge_quads`).
            Self::Model(_) | Self::Ground(_) => {}
        }
    }
}

/// Bit-exact inputs to [`GpuModel::collect_world_meshes`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WorldWalkKey {
    world_gen: u64,
    eye: [u32; 3],
    lod_eye: [u32; 3],
    lod_target: [u32; 3],
    lens: u16,
    view_proj: [u32; 16],
    disc_depth_scale: u32,
    modern: bool,
    /// The view matrix the world's register gates replay with.
    replay_view: Option<[[i16; 3]; 3]>,
}

/// Bit-exact form of [`EyeClip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EyeClipKey {
    eye: [u64; 3],
    w_row: [u64; 4],
    near: u64,
    x_row: [u64; 4],
    y_row: [u64; 4],
    side: [u64; 2],
}

impl From<EyeClip> for EyeClipKey {
    fn from(clip: EyeClip) -> Self {
        Self {
            eye: clip.eye.map(f64::to_bits),
            w_row: clip.w_row.map(f64::to_bits),
            near: clip.near.to_bits(),
            x_row: clip.x_row.map(f64::to_bits),
            y_row: clip.y_row.map(f64::to_bits),
            side: clip.side.map(f64::to_bits),
        }
    }
}

/// Bit-exact inputs to the world walk, override cut, instancing partition, and stream clip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WorldStreamPrefix {
    walk: WorldWalkKey,
    hidden: Option<usize>,
    eye_clip: Option<EyeClipKey>,
    sun_clips: Option<[[u32; 16]; SUN_CASCADES]>,
    outline_cut: Option<([u32; 3], u32)>,
}

/// Full cache key of a prepared world stream, adding the sorted placed draws' `after` lists.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WorldStreamKey {
    prefix: WorldStreamPrefix,
    /// Whether each is a giant shadow, and its list.
    placed_after: Vec<(bool, Vec<u32>)>,
}

/// Post-stream world slices and walk state reused when [`WorldStreamKey`] matches.
#[derive(Debug)]
struct CachedWorldStream {
    key: WorldStreamKey,
    world_ground: Vec<GpuMeshSlice>,
    world_base: Vec<GpuMeshSlice>,
    world_decals: Vec<GpuMeshSlice>,
    step_props: Vec<(Vec<GpuMeshSlice>, Vec<GpuMeshSlice>)>,
    stand_in_at: usize,
    hidden_shown: bool,
    drawn: Option<Vec<bool>>,
}

/// The static world, drawn each frame from a stream of the slices its walk keeps, save the
/// ground the modern look keeps in [`GroundCache`].
#[derive(Debug)]
struct StreamedWorld {
    /// Its planned nodes and slices, which the walk culls; it has no buffers of its own.
    model: GpuModel,
    /// The mesh the stream copies slices from and the table of props kept out of it, kept
    /// here because the CLI frees the scene's copy once the renderer is open.
    source: StreamSource,
    stream: WorldStream,
    buffers: StreamBuffers,
    /// The ground kept on the device; `None` outside the modern look.
    ground: Option<GroundCache>,
    /// Whether the last streamed frame's world ground slices address `ground`, not `buffers`.
    ground_cached: bool,
    /// The instanced props; `None` outside the modern look, or when no shared mesh can be
    /// instanced.
    instanced: Option<WorldInstances>,
    /// Incremented whenever `swap_world` installs a new world.
    world_gen: u64,
    /// Last frame's post-stream world slices and walk metadata for unchanged-frame reuse.
    cached_stream: Option<CachedWorldStream>,
    /// Whether a bug in the slice lists has been reported.
    reported: bool,
}

impl StreamedWorld {
    /// A planned world with no stream yet.
    fn new(model: GpuModel, source: StreamSource) -> Self {
        Self {
            model,
            source,
            stream: WorldStream::default(),
            buffers: StreamBuffers::default(),
            ground: None,
            ground_cached: false,
            instanced: None,
            world_gen: 0,
            cached_stream: None,
            reported: false,
        }
    }

    fn invalidate_cache(&mut self) {
        self.cached_stream = None;
    }
}

/// A world planned for the stream, which [`crate::Renderer::swap_world`] installs.
#[derive(Debug)]
pub struct PlannedWorld {
    pub(crate) model: GpuModel,
    pub(crate) source: StreamSource,
    pub(crate) placements: WorldPlacements,
}

impl PlannedWorld {
    /// Plans `world` for a renderer drawing `look`, moving its mesh out ([`World::take_mesh`]).
    #[must_use]
    pub fn take_from(world: &mut World, look: Look) -> Self {
        let mesh = world.take_mesh();
        let (model, source, placements) = plan_stream(world, Some(mesh), look);
        Self {
            model,
            source,
            placements,
        }
    }

    /// The bytes of the nodes, geometry and placement tables held, allocator overhead aside.
    #[must_use]
    pub fn source_bytes(&self) -> usize {
        [
            self.model.node_bytes(),
            self.source.bytes(),
            size_of_val(&*self.placements.spans),
            size_of_val(&*self.placements.owner),
        ]
        .into_iter()
        .fold(0, usize::saturating_add)
    }

    /// Frees the arrays of `world`'s mesh that a plan made from a copy of them holds too,
    /// leaving its nodes; [`crate::Renderer::restore_mesh_copy`] copies them back once that
    /// plan is installed.
    pub fn free_mesh_copy(&self, world: &mut World) {
        world.ir.vertices = Vec::new();
        world.ir.indices = Vec::new();
        world.ir.rank_spheres = Vec::new();
        world.prop_runs = Vec::new();
        world.unbaked = UnbakedProps::default();
    }
}

/// Which uploaded model a prepared draw uses.
#[derive(Clone, Copy, Debug)]
enum Target {
    /// The static world, drawn through the per-draw uniform with this index.
    World { uniform: usize },
    /// An actor shape drawn through the per-draw uniform with this index.
    Shape { shape_id: u16, uniform: usize },
    /// The actor with this index in the frame, drawn from its shape decoded under its own
    /// light through the per-draw uniform with this index.
    Lit { actor: usize, uniform: usize },
    /// The actor with this index in the frame, drawn from its shape cut at the eye for this
    /// draw through the per-draw uniform with this index.
    Cut { actor: usize, uniform: usize },
    /// A sprite's image drawn through the per-draw uniform with this index.
    Image { image_id: u16, uniform: usize },
}

/// Sprites or a giant shadow at one place in the scenery walk, then the world's props the walk
/// draws after them and before the next place, and the actors nearer the eye than the sprites.
#[derive(Debug)]
struct WalkStep {
    /// The giant shadow, drawn with no depth test; the step then has no sprites.
    shadow: Option<PreparedDraw>,
    /// The sprites, drawn with no depth test.
    sprites: Vec<PreparedDraw>,
    /// The props, through the world's uniform.
    props: PreparedDraw,
    /// The actors drawn by depth after the sprites and before the next step: those the walk
    /// paints after the sprites where the frame paints actors ([`SceneRenderer::painted`]),
    /// else those whose view depth is less than the sprites' slot's. All of them follow a giant
    /// shadow, as do the view-facing draws the walk places after it.
    actors: Vec<PreparedDraw>,
    /// The painted actors the walk paints after the sprites and before the next step's, in
    /// its order.
    painted: Vec<PreparedDraw>,
}

/// A sprite or giant shadow the scenery walk places.
#[derive(Debug)]
struct PlacedDraw<'a> {
    /// The placement records the walk draws after it, then, for a giant shadow, the terrain
    /// patches ([`WorldPlacements::areas`]).
    after: Cow<'a, [u32]>,
    /// How many of [`Self::after`] are placement records.
    followers: usize,
    /// The frame's view-facing draws the walk draws after it: a giant shadow's alone.
    facing_after: &'a [u32],
    /// A sprite's slot's view depth, as `PLAYONE`'s entry sort compares actors.
    depth: f32,
    /// A sprite's actor's place in the frame's paint order, where the frame paints actors.
    place: Option<u32>,
    /// A sprite's centre's distance from the eye.
    distance: f32,
    /// Its draw.
    draw: PreparedDraw,
}

impl PlacedDraw<'_> {
    fn is_shadow(&self) -> bool {
        self.draw.shadow.is_shadow()
    }

    /// Whether an actor at view depth `depth`, with `place` in the paint order where it has one,
    /// is drawn after this: every actor is after a giant shadow.
    fn before_actor(&self, depth: f32, place: Option<u32>) -> bool {
        self.is_shadow()
            || match place {
                Some(place) => self.place.is_some_and(|own| own < place),
                None => depth < self.depth,
            }
    }
}

/// Gives each sprite walked before a giant shadow the place of the last such shadow, so that it is
/// drawn over it, as every other actor is.
fn lift_sprites(placed: &mut [PlacedDraw<'_>]) {
    // The last shadow has the fewest followers.
    let last = placed
        .iter()
        .filter(|draw| draw.is_shadow())
        .min_by_key(|draw| (draw.followers, draw.after.len()))
        .map(|draw| (draw.followers, draw.after.to_vec()));
    let Some((followers, after)) = last else {
        return;
    };
    for sprite in placed
        .iter_mut()
        .filter(|draw| !draw.is_shadow() && draw.followers > followers)
    {
        sprite.followers = followers;
        sprite.after = Cow::Owned(after.clone());
    }
}

/// Orders placed sprites by paint place, then follower count (descending), then distance
/// (descending). A giant shadow has no paint place, so with one among them the follower count
/// comes first, then a shadow before a sprite.
fn sort_placed(placed: &mut [PlacedDraw<'_>]) {
    let shadows = placed.iter().any(PlacedDraw::is_shadow);
    placed.sort_by(|a, b| {
        let followers = b.followers.cmp(&a.followers);
        let by_walk = if shadows {
            // Between two shadows the terrain counts too.
            followers
                .then(b.is_shadow().cmp(&a.is_shadow()))
                .then(b.after.len().cmp(&a.after.len()))
        } else {
            std::cmp::Ordering::Equal
        };
        by_walk
            .then(a.place.cmp(&b.place))
            .then(followers)
            .then(b.distance.total_cmp(&a.distance))
    });
}

/// Where the world mesh holds each placement, for drawing some apart from the rest.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct WorldPlacements {
    /// The `WORLD_BASE` node, whose one slice holds the ungated props' base triangles, and
    /// its index run (`stunt_core::world` builds both).
    base: Option<(NodeId, ArenaSpan)>,
    /// The `WORLD_DECAL` node, which holds their decals, and its index run.
    decal: Option<(NodeId, ArenaSpan)>,
    /// Each placement record's spans, in record order, then each raised terrain patch's.
    spans: Vec<Option<MeshSpans>>,
    /// The entry of [`Self::spans`] each node was made for alone, by node id.
    owner: Vec<Option<u32>>,
    /// The `MAP.BIN` area of each raised terrain patch, in the order of the patches' spans.
    areas: Vec<u16>,
}

impl WorldPlacements {
    /// The placements of `records` and the raised patches of `terrain` in the world mesh `ir`.
    fn new(ir: &SodModelIr, records: &PlacementRecords, terrain: &[TerrainRun]) -> Self {
        let nodes = &ir.nodes;
        let mesh_node = |name: &str| {
            nodes.iter().find(|n| n.name == name).and_then(|n| {
                let NodeKind::Mesh {
                    index_offset,
                    index_count,
                    ..
                } = n.kind
                else {
                    return None;
                };
                let end = index_offset.checked_add(index_count)?;
                Some((
                    n.id,
                    ArenaSpan {
                        start: index_offset,
                        end,
                    },
                ))
            })
        };
        let mut spans: Vec<Option<MeshSpans>> = records.records.iter().map(|r| r.mesh).collect();
        let mut owner = vec![None; nodes.len()];
        for (record, span) in (0u32..).zip(&spans) {
            for node in span.iter().flat_map(|s| s.nodes.start..s.nodes.end) {
                if let Some(slot) = owner.get_mut(node as usize) {
                    *slot = Some(record);
                }
            }
        }
        let base = mesh_node("WORLD_BASE");
        let decal = mesh_node("WORLD_DECAL");
        let mut areas = Vec::new();
        for (node, slot) in nodes.iter().zip(&mut owner) {
            let NodeKind::Mesh {
                index_offset: start,
                index_count,
                ..
            } = node.kind
            else {
                continue;
            };
            // A flat patch is painted with the ground, before the walk's placed draws.
            if node.name == GROUND_NODE {
                continue;
            }
            let end = start.saturating_add(index_count);
            for (area, run) in terrain_spans(&ir.indices, ArenaSpan { start, end }, terrain) {
                let mut patch = MeshSpans::default();
                if base.is_some_and(|(id, _)| id == node.id) {
                    patch.base = run;
                } else if decal.is_some_and(|(id, _)| id == node.id) {
                    patch.decal = run;
                } else {
                    *slot = u32::try_from(spans.len()).ok();
                }
                spans.push(Some(patch));
                areas.push(area);
            }
        }
        Self {
            base,
            decal,
            spans,
            owner,
            areas,
        }
    }

    /// `after`, a giant shadow's followers among the records, with the raised patches of `areas`
    /// (ascending) as entries of [`Self::spans`].
    fn with_terrain(&self, after: &[u32], areas: &[u16]) -> Vec<u32> {
        let records = self.spans.len().saturating_sub(self.areas.len());
        let patches = (records..)
            .zip(&self.areas)
            .filter(|(_, area)| areas.binary_search(area).is_ok())
            .filter_map(|(entry, _)| u32::try_from(entry).ok());
        after.iter().copied().chain(patches).collect()
    }

    /// The record `node` was made for alone.
    fn record_of(&self, node: NodeId) -> Option<usize> {
        let record = self.owner.get(node.0 as usize).copied().flatten()?;
        Some(record as usize)
    }

    /// Whether the walk kept any of each placement record's geometry, in record order: a slice of
    /// a node made for it, or its run of a base or decal batch that is drawn.
    fn drawn(&self, ground: &[(NodeId, GpuMeshSlice)], tagged: &TaggedSlices) -> Vec<bool> {
        let batched = |slices: &[(NodeId, GpuMeshSlice)], batch: Option<(NodeId, ArenaSpan)>| {
            batch.is_some_and(|(id, _)| slices.iter().any(|&(node, _)| node == id))
        };
        let base = batched(&tagged.base, self.base);
        let decal = batched(&tagged.decals, self.decal);
        let mut drawn: Vec<bool> = self
            .spans
            .iter()
            .map(|spans| {
                spans.is_some_and(|s| base && !s.base.is_empty() || decal && !s.decal.is_empty())
            })
            .collect();
        for &(node, _) in ground.iter().chain(&tagged.base).chain(&tagged.decals) {
            if let Some(slot) = self.record_of(node).and_then(|r| drawn.get_mut(r)) {
                *slot = true;
            }
        }
        drawn
    }

    /// Takes `record`'s ground slices out of `ground`, and says where among those left the walk
    /// paints its flat faces: in their place, or, when it had none, before the first later
    /// record's.
    fn take_ground(&self, record: usize, ground: &mut Vec<(NodeId, GpuMeshSlice)>) -> usize {
        let owns = |node: NodeId| self.record_of(node) == Some(record);
        let at = ground
            .iter()
            .position(|&(node, _)| owns(node))
            .or_else(|| {
                ground
                    .iter()
                    .position(|&(node, _)| self.record_of(node).is_some_and(|r| r > record))
            })
            .unwrap_or(ground.len());
        ground.retain(|&(node, _)| !owns(node));
        at
    }

    /// The world draw's base or decal slices (`decals`), each with its node, less the props
    /// `rank` puts after a sprite, which go to `steps` by rank (rank 1 to the first); `None`
    /// when `cut` (the slice, then the start and end of the run of indices to keep) cannot cut
    /// a slice there.
    fn split(
        &self,
        slices: Vec<(NodeId, GpuMeshSlice)>,
        rank: &[usize],
        decals: bool,
        steps: &mut [Vec<GpuMeshSlice>],
        cut: impl Fn(GpuMeshSlice, u32, u32) -> Option<GpuMeshSlice>,
    ) -> Option<Vec<GpuMeshSlice>> {
        let batch = if decals { self.decal } else { self.base };
        let mut kept = Vec::with_capacity(slices.len());
        for (node, slice) in slices {
            if batch.is_some_and(|(id, _)| id == node) {
                // The terrain's runs come first in a batch.
                let records = self.spans.len().saturating_sub(self.areas.len());
                let entries = (records..self.spans.len()).chain(0..records);
                let moved = entries.filter_map(|entry| {
                    let span = self
                        .spans
                        .get(entry)?
                        .map(|s| if decals { s.decal } else { s.base })?;
                    let rank = rank.get(entry).copied().unwrap_or(0);
                    (rank > 0 && !span.is_empty()).then_some((span, rank))
                });
                kept.extend(cut_out(slice, moved, steps, |start, end| {
                    cut(slice, start, end)
                })?);
                continue;
            }
            let owner = self.owner.get(node.0 as usize).copied().flatten();
            let rank = owner
                .and_then(|r| rank.get(r as usize))
                .copied()
                .unwrap_or(0);
            match rank.checked_sub(1).and_then(|step| steps.get_mut(step)) {
                Some(step) => step.push(slice),
                None => kept.push(slice),
            }
        }
        Some(kept)
    }
}

/// The raised terrain patches of `terrain` (in vertex order) drawn by the run `within` of
/// `indices`, whose terrain comes first: each one's area and its part of the run.
fn terrain_spans(
    indices: &[u32],
    within: ArenaSpan,
    terrain: &[TerrainRun],
) -> Vec<(u16, ArenaSpan)> {
    let patch_of = |vertex: u32| {
        let after = terrain.partition_point(|run| run.first_vertex <= vertex);
        let run = terrain.get(after.checked_sub(1)?)?;
        let corner = vertex.saturating_sub(run.first_vertex) as usize;
        (corner < run.across.len()).then_some(run)
    };
    let mut spans = Vec::new();
    let mut start = within.start;
    while start < within.end
        && let Some(run) = indices.get(start as usize).and_then(|&v| patch_of(v))
    {
        // A patch is a fan: one triangle for each corner past the second.
        let corners = u32::try_from(run.across.len()).unwrap_or(u32::MAX);
        let triangles = corners.saturating_sub(2).max(1);
        let end = start
            .saturating_add(triangles.saturating_mul(3))
            .min(within.end);
        spans.push((run.area, ArenaSpan { start, end }));
        start = end;
    }
    spans
}

/// The batch of instanced props the world draw draws.
const WORLD_BATCH: u32 = 0;

/// The batch of instanced props walk step `at` draws.
fn step_batch(at: usize) -> u32 {
    u32::try_from(at).unwrap_or(u32::MAX).saturating_add(1)
}

/// Whether `steps` hold a giant shadow; the first step then does, since no sprite comes before one
/// ([`lift_sprites`]).
fn has_shadow(steps: &[WalkStep]) -> bool {
    steps.first().is_some_and(|step| step.shadow.is_some())
}

/// The step of `after`, which lists the followers of each of the walk's placed draws, that each
/// of `records` placement records goes in, counted from 1, and 0 for none: as many as list it,
/// or, `with_shadows` among them, the last that does. `hidden`, a record the world draw leaves
/// out altogether, ranks past every one, after the last step.
fn walk_ranks(
    records: usize,
    after: &[&[u32]],
    with_shadows: bool,
    hidden: Option<usize>,
) -> Vec<usize> {
    let mut rank = vec![0usize; records];
    for (step, followers) in (1..).zip(after) {
        for &record in *followers {
            if let Some(r) = rank.get_mut(record as usize) {
                *r = if with_shadows {
                    step
                } else {
                    r.saturating_add(1)
                };
            }
        }
    }
    if let Some(r) = hidden.and_then(|record| rank.get_mut(record)) {
        *r = after.len().saturating_add(1);
    }
    rank
}

/// `whole` less the `moved` spans (ascending, each with its rank), which go to `steps` by
/// rank; `whole` itself when none moves. `None` when `cut` cannot cut `whole` at a span's
/// ends.
fn cut_out(
    whole: GpuMeshSlice,
    moved: impl Iterator<Item = (ArenaSpan, usize)>,
    steps: &mut [Vec<GpuMeshSlice>],
    cut: impl Fn(u32, u32) -> Option<GpuMeshSlice>,
) -> Option<Vec<GpuMeshSlice>> {
    let end = whole.index_offset.checked_add(whole.index_count)?;
    let mut at = whole.index_offset;
    let mut kept = Vec::new();
    for (span, rank) in moved {
        if span.start < at || span.end > end {
            return None;
        }
        if span.start > at {
            kept.push(cut(at, span.start)?);
        }
        steps
            .get_mut(rank.checked_sub(1)?)?
            .push(cut(span.start, span.end)?);
        at = span.end;
    }
    if at == whole.index_offset {
        return Some(vec![whole]);
    }
    if at < end {
        kept.push(cut(at, end)?);
    }
    Some(kept)
}

/// Whether a [`PreparedDraw`] is a ground shadow, and which kind.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum ShadowKind {
    #[default]
    None,
    /// An ordinary ground shadow, darkened through the modern look's soft shadow mask.
    Soft,
    /// A giant ground shadow drawn without haze, fog or the soft shadow mask
    /// ([`is_giant_shadow_caster`]).
    Blackout,
}

impl ShadowKind {
    fn is_shadow(self) -> bool {
        self != Self::None
    }
}

/// One draw ready to encode: visible ground, base and decal slices of a target.
#[derive(Debug)]
struct PreparedDraw {
    target: Target,
    /// The flat-ground slices in draw order: the world's, or a placement's replacement's; empty
    /// for every other draw.
    ground: Vec<GpuMeshSlice>,
    base: Vec<GpuMeshSlice>,
    decals: Vec<GpuMeshSlice>,
    /// Whether this draw is a ground shadow (drawn without back-face culling), and which kind.
    shadow: ShadowKind,
    /// A flat sea-coloured game shape drawn as the modern ocean plane (#3790).
    sea: bool,
    /// A Modern backdrop that lamps leave unlit.
    blackout: bool,
    /// The body of an actor that casts a shadow, which the modern look's shadows never darken:
    /// its own shadow drawn on it, flattened from its shape, reads as a smudge.
    body: bool,
    /// A painted actor's body: its triangles in painted order, as runs of
    /// [`SceneRenderer::paint`]'s indices; `None` for every other draw.
    paint_runs: Option<Vec<PaintRun>>,
    /// A shape's box in its own space and its eye-relative matrix, which a sun map's depth pass
    /// tests to skip a caster outside the map (#1788); `None` draws into every map.
    caster_box: Option<(Mat4, NodeBounds)>,
}

/// A frame's painted actor indices ([`crate::paint::PaintOrder::append`]) and the index buffer
/// they are uploaded to, which grows to the next power of two and never shrinks.
#[derive(Debug, Default)]
struct PaintIndices {
    indices: Vec<u32>,
    buffer: Option<wgpu::Buffer>,
}

impl PaintIndices {
    /// Writes the frame's indices to the buffer, growing it first if they do not fit.
    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.indices.is_empty() {
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(&self.indices);
        if self
            .buffer
            .as_ref()
            .is_none_or(|b| b.size() < bytes.len() as u64)
        {
            self.buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("actor_paint_indices"),
                size: (bytes.len() as u64).next_power_of_two(),
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let Some(buffer) = &self.buffer {
            queue.write_buffer(buffer, 0, bytes);
        }
    }
}

/// A frame's per-draw uniforms: [`ModelUniform`]s `stride` bytes apart, staged during
/// `prepare` and uploaded with one `write_buffer` to a uniform buffer that one bind group
/// shows at each one's dynamic offset.
#[derive(Debug)]
struct DrawUniforms {
    /// Bytes between uniforms: a [`ModelUniform`] rounded up to the device's uniform offset
    /// alignment.
    stride: usize,
    /// This frame's uniforms, packed `stride` apart.
    staged: Vec<u8>,
    /// `None` until a frame has a uniform to upload.
    gpu: Option<DrawUniformBuffer>,
}

/// The uniform buffer behind [`DrawUniforms`], `capacity` uniforms long, and its bind group.
#[derive(Debug)]
struct DrawUniformBuffer {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    capacity: usize,
}

impl DrawUniforms {
    fn new(device: &wgpu::Device) -> Self {
        Self {
            stride: size_of::<ModelUniform>()
                .next_multiple_of(device.limits().min_uniform_buffer_offset_alignment as usize),
            staged: Vec::new(),
            gpu: None,
        }
    }

    /// Empties the staged uniforms for a new frame.
    fn clear(&mut self) {
        self.staged.clear();
    }

    /// Stages `uniform` after the others and returns its index.
    fn push(&mut self, uniform: &ModelUniform) -> usize {
        let index = self.staged.len().checked_div(self.stride).unwrap_or(0);
        self.staged.extend_from_slice(bytemuck::bytes_of(uniform));
        let Some(len) = index
            .checked_add(1)
            .and_then(|count| count.checked_mul(self.stride))
        else {
            return index;
        };
        self.staged.resize(len, 0);
        index
    }

    /// Writes the staged uniforms with one `write_buffer`, first growing the buffer to the next
    /// power of two that holds them (at least double its capacity); it never shrinks.
    fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
    ) {
        let needed = self.staged.len().checked_div(self.stride).unwrap_or(0);
        if needed == 0 {
            return;
        }
        let capacity = self.gpu.as_ref().map_or(0, |gpu| gpu.capacity);
        if needed > capacity {
            let capacity = needed.next_power_of_two().max(capacity.saturating_mul(2));
            self.gpu = Some(self.new_buffer(device, layout, capacity));
        }
        if let Some(gpu) = &self.gpu {
            queue.write_buffer(&gpu.buffer, 0, &self.staged);
        }
    }

    /// The bind group and dynamic offset of uniform `index`; `None` before any upload, or
    /// for an offset past `u32`.
    fn binding(&self, index: usize) -> Option<(&wgpu::BindGroup, u32)> {
        let offset = u32::try_from(index.checked_mul(self.stride)?).ok()?;
        Some((&self.gpu.as_ref()?.bind_group, offset))
    }

    fn new_buffer(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        capacity: usize,
    ) -> DrawUniformBuffer {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_scene_actor_model_uniforms"),
            size: (capacity as u64).saturating_mul(self.stride as u64),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_scene_actor_model_bind_group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &buffer,
                    offset: 0,
                    size: ModelUniform::BINDING_SIZE,
                }),
            }],
        });
        DrawUniformBuffer {
            buffer,
            bind_group,
            capacity,
        }
    }
}

/// What a new decode of an actor's lit shape asks of the model its slot holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refresh {
    /// The decode equals what the model holds.
    Keep,
    /// Only the vertices differ: the model's indices, nodes and slices still fit them.
    Rewrite,
    /// Another shape, or the decode's indices or nodes differ (welding and outlines can
    /// move them at equal counts): upload a new model.
    Upload,
}

/// The decode a lit model was uploaded from, less what the GPU keeps of it.
#[derive(Debug)]
struct LitLayout {
    shape_id: u16,
    vertices: Vec<SodVertex>,
    indices: Vec<u32>,
    nodes: Vec<SodNode>,
    /// The Gouraud corner buffer, whose shades change with the light where the vertices'
    /// whole levels may not.
    corners: Vec<GpuCorner>,
    /// A painted shape's places and `SORT`s; the model's paint order holds their gates.
    paint: Option<ListPaint>,
}

impl LitLayout {
    fn of(shape_id: u16, ir: &SodModelIr, corners: &[GpuCorner]) -> Self {
        Self {
            shape_id,
            vertices: ir.vertices.clone(),
            indices: ir.indices.clone(),
            nodes: ir.nodes.clone(),
            corners: corners.to_vec(),
            paint: ir.paint.clone(),
        }
    }

    /// Whether `paint` orders the triangles as the uploaded one does: the same places and
    /// `SORT` ranges, the gates aside.
    fn same_order(&self, paint: Option<&ListPaint>) -> bool {
        let ranges = |p: &ListPaint| -> Vec<(u32, u32, u32)> {
            p.sorts.iter().map(|s| (s.start, s.mid, s.end)).collect()
        };
        match (self.paint.as_ref(), paint) {
            (None, None) => true,
            (Some(a), Some(b)) => a.places == b.places && ranges(a) == ranges(b),
            _ => false,
        }
    }

    /// What `ir`, shape `shape_id` decoded again with the corner buffer `corners`, asks of a
    /// model uploaded from `self`.
    fn refresh(&self, shape_id: u16, ir: &SodModelIr, corners: &[GpuCorner]) -> Refresh {
        if self.shape_id != shape_id
            || self.vertices.len() != ir.vertices.len()
            || self.indices != ir.indices
            || self.nodes != ir.nodes
            || self.corners.len() != corners.len()
            || !self.same_order(ir.paint.as_ref())
        {
            Refresh::Upload
        } else if self.vertices == ir.vertices && self.corners == corners {
            Refresh::Keep
        } else {
            Refresh::Rewrite
        }
    }
}

/// The light and angle bank an actor's shape is decoded under, and whether its spinners'
/// triangles are left out (drawn blended instead, [`Rotors`]).
type Pose = (ShadeLight, AngleBank, bool);

/// A relit decode outlined, with its Gouraud corners ([`outlined_shape`]).
type LitDecode = (Outlined, Vec<GpuCorner>);

/// The most relit decodes [`SceneRenderer`] keeps before it drops them all.
///
/// A flying actor's pose changes almost every frame, so most entries are never reused, and a
/// decode is about 380 KB: 1024 entries held about 380 MiB on CTRY, and growing the browser's
/// wasm memory toward that slowed each frame for the first 20 s (#2171).
const DECODE_CACHE_MAX: usize = 64;

/// An actor's shape decoded under the actor's own light and bank, with the decode last
/// uploaded.
#[derive(Debug)]
struct LitShape {
    pose: Pose,
    layout: LitLayout,
    model: GpuModel,
}

impl LitShape {
    /// Takes the register tape and `SORT` gates of `ir`, a new pose's decode of the same
    /// layout: a flag face in a part the bank rotates moves with the pose though the layout
    /// does not.
    fn take_gates(&mut self, ir: &SodModelIr) {
        let paint = ir.paint.clone();
        self.model.register_tape.clone_from(&ir.register_tape);
        if let (Some(order), Some(new)) = (self.model.paint.as_mut(), paint.as_ref()) {
            let gates: Vec<_> = new.sorts.iter().map(|s| s.gate).collect();
            order.set_gates(&gates);
        }
        self.layout.paint = paint;
    }

    /// Uploads `shape`, shape `shape_id` decoded under `pose` and outlined, with its corner
    /// buffer `corners` bound through `corner_layout`, as a model of its own.
    fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        corner_layout: &wgpu::BindGroupLayout,
        shape_id: u16,
        pose: Pose,
        (shape, corners): (&Outlined, &[GpuCorner]),
    ) -> Self {
        Self {
            pose,
            layout: LitLayout::of(shape_id, &shape.ir, corners),
            model: GpuModel::from_outlined(device, queue, shape).with_corners(
                device,
                corner_layout,
                corners,
            ),
        }
    }
}

/// What the diagnostic labels read of a scene: each shape's extent and where the world places
/// its shapes, which the world mesh bakes into one.
#[derive(Debug)]
struct LabelSource {
    extents: HashMap<u16, ShapeExtent>,
    /// The shape, origin in world metres and placement record index of each placement the
    /// world mesh holds; view-facing props come from the frame instead.
    placements: Vec<(u16, [f32; 3], usize)>,
    /// Columns of the view the candidates are projected into (`crate::labels::view_columns`).
    columns: u32,
    /// Rows of the view the candidates are projected into (`crate::labels::view_rows`).
    rows: u32,
}

impl LabelSource {
    fn new(scene: &FilmScene, columns: u32, rows: u32) -> Self {
        let mut extents: HashMap<u16, ShapeExtent> = scene
            .shapes()
            .filter_map(|(id, ir)| Some((id, ir.extent()?)))
            .collect();
        let mut placements = Vec::new();
        for (index, record) in scene
            .world()
            .iter()
            .flat_map(|w| w.placements.records.iter().enumerate())
            .filter(|(_, record)| record.mesh.is_some())
        {
            if let Some(extent) = scene.shape_extent(record.shape) {
                extents.entry(record.shape).or_insert(extent);
                placements.push((record.shape, record.position, index));
            }
        }
        Self {
            extents,
            placements,
            columns,
            rows,
        }
    }

    /// The candidate for `shape` drawn by `matrix` (model to world), anchored at its box's
    /// centre and sized by its bounding radius, a sphere about the model origin.
    fn candidate(
        &self,
        shape: u16,
        object: PickedObject,
        matrix: &Mat4,
        eye: Vec3,
        rotation_proj: &Mat4,
    ) -> Option<Candidate> {
        let extent = self.extents.get(&shape)?;
        let middle = (Vec3::from_array(extent.min) + Vec3::from_array(extent.max)) * 0.5;
        Candidate::project(
            shape,
            object,
            matrix.transform_point3(middle),
            extent.radius,
            eye,
            rotation_proj,
            [self.columns, self.rows],
        )
    }
}

/// GPU renderer for the scene frames of one [`FilmScene`].
#[derive(Debug)]
pub(crate) struct SceneRenderer {
    /// The look the renderer draws, which decides what is outlined ([`outlines_all`]).
    look: Look,
    shapes: HashMap<u16, GpuModel>,
    /// Every sprite image of the scene as a unit square: its runs ([`sprite_ir`]), or in the
    /// modern look one quad ([`quad_ir`]) that samples [`Self::atlas`].
    images: HashMap<u16, GpuModel>,
    /// The modern look's atlas of the scene's cels; `None` in every other look.
    atlas: Option<SpriteAtlas>,
    /// The modern look's particle explosions, smoke and blurred rotors; `None` in every other
    /// look.
    particles: Option<ParticleGpu>,
    /// Each cel's palette indices counted, by image id, for its explosion light
    /// ([`sprite_lights`]); empty in every look but the modern one.
    cels: HashMap<u16, CelCounts>,
    /// The scene's space backdrops, by shape id.
    backdrops: HashSet<u16>,
    /// The scene's shapes large enough for a blackout ground shadow, by shape id.
    blackout_shadows: HashSet<u16>,
    /// The scene's flat sea-coloured game shapes, by shape id (#3790).
    sea_shapes: HashSet<u16>,
    /// Whether the installed world holds an ocean quad.
    ocean: bool,
    /// The world and its stream.
    world: Option<StreamedWorld>,
    /// `@group(3)` of the instanced prop draws; `None` when no prop may be instanced.
    prop_layout: Option<wgpu::BindGroupLayout>,
    /// `@group(3)` of the ground cache's outline quads; `None` outside the modern look.
    ground_layout: Option<wgpu::BindGroupLayout>,
    /// The cap on each world stream buffer, for a world installed later.
    stream_cap: Option<u64>,
    /// [`crate::RenderOptions::ground_cache_budget`].
    ground_budget: Option<u64>,
    /// The actors' shape streams, decoded again under each actor's own light and bank.
    relit: RelitShapes,
    /// Each actor's shape decoded under its own light and bank, by actor index in the frame;
    /// `None` for an actor drawn under the scene's light at rest.
    lit: Vec<Option<LitShape>>,
    /// Each actor slot's shape cut at the eye for this frame's draw ([`Self::cut_at_eye`]).
    cut: Vec<Option<GpuModel>>,
    /// The relit decodes, outlined, by shape and pose (`None` for a decode that failed), so a
    /// pose seen before is not decoded again (a turned wheel's pose is not kept); cleared past
    /// [`DECODE_CACHE_MAX`] entries.
    decodes: HashMap<(u16, Pose), Option<Rc<LitDecode>>>,
    /// The modern look's blurred rotors and propellers; `None` in every other look.
    rotors: Option<Rotors>,
    uniforms: DrawUniforms,
    model_layout: wgpu::BindGroupLayout,
    /// The layout of a shape's Gouraud corner buffer's bind group (`@group(3)`).
    corner_layout: wgpu::BindGroupLayout,
    prepared: Vec<PreparedDraw>,
    /// Where the world mesh holds each placement.
    placements: WorldPlacements,
    /// The frame's sprites and giant shadows the scenery walk places, in walk order, drawn after
    /// [`Self::prepared`].
    steps: Vec<WalkStep>,
    /// Whether the last [`Self::prepare`] paints actors in the game's order
    /// ([`SceneFrame::paint_order`]): the parity and modern looks under the film's camera.
    painting: bool,
    /// Whether this frame is the parity look under the film's own camera, whose ground
    /// shadows the ground plane never hides.
    painted_shadows: bool,
    /// The painted actors the walk paints before any placed sprite, in its order.
    painted: Vec<PreparedDraw>,
    /// How long [`Self::new`] spent uploading the shapes, and planning the world and copying
    /// its mesh.
    upload_times: UploadTimes,
    /// What the diagnostic labels read; `None` until [`Self::enable_labels`].
    labels: Option<LabelSource>,
    /// The frame's objects that may carry a label; empty without [`Self::labels`].
    candidates: Vec<Candidate>,
    /// The frame's painted actor indices and their buffer.
    paint: PaintIndices,
    /// The open-model island's recolouring, which the modern look's sprite and smoke light
    /// reads the film palette in (recoloured by day, then faded), as the palette LUT does.
    island: Option<IslandPalette>,
    /// The scene's shape override, its spare shape among [`Self::shapes`].
    overridden: Option<ActiveOverride>,
    /// Where among the world's ground slices a prop's replacement paints its flat faces; past
    /// the end for a view-facing one.
    stand_in_at: usize,
}

/// `ir` outlined for `look` and uploaded, with its Gouraud corners bound through `corner_layout`.
fn upload_shape(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    corner_layout: &wgpu::BindGroupLayout,
    ir: &SodModelIr,
    look: Look,
) -> GpuModel {
    let (shape, corners) = outlined_shape(ir, look);
    GpuModel::from_outlined(device, queue, &shape).with_corners(device, corner_layout, &corners)
}

/// [`upload_shape`] for the scene's shape `id`. A placement's replacement in `overridden` is
/// baked as a world prop, so its vertices take the shape word a world prop run would give them;
/// it has no Gouraud corners for that word to displace.
fn upload_scene_shape(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    corner_layout: &wgpu::BindGroupLayout,
    (id, ir): (u16, &SodModelIr),
    overridden: Option<ActiveOverride>,
    look: Look,
) -> GpuModel {
    let placement =
        overridden.filter(|o| o.drawn == id && matches!(o.target, OverrideTarget::Placement(_)));
    let Some(placement) = placement else {
        return upload_shape(device, queue, corner_layout, ir, look);
    };
    let (mut shape, corners) = outlined_shape(ir, look);
    shape
        .word
        .fill(u32::from(placement.shape).saturating_add(1));
    GpuModel::from_outlined(device, queue, &shape).with_corners(device, corner_layout, &corners)
}

impl SceneRenderer {
    /// Caps each world stream buffer at `cap` bytes below the device's limit
    /// ([`crate::RenderOptions::stream_buffer_cap`]); `None` lifts the cap.
    pub(crate) fn cap_stream_buffers(&mut self, cap: Option<u64>) {
        self.stream_cap = cap;
        if let Some(world) = &mut self.world {
            world.buffers.set_cap(cap);
        }
    }

    /// [`crate::RenderOptions::ground_cache_budget`], set before the first frame.
    pub(crate) fn set_ground_cache_budget(&mut self, budget: Option<u64>) {
        self.ground_budget = budget;
    }

    /// [`crate::Renderer::ground_cache_stats`].
    pub(crate) fn ground_cache_stats(&self) -> Option<GroundCacheStats> {
        self.world.as_ref()?.ground.as_ref().map(GroundCache::stats)
    }

    /// Uploads every shape of `scene`, and plans its world for the stream from `taken`, the
    /// world mesh the caller took from `scene`, or from a copy of `scene`'s when `None`.
    #[must_use]
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pipelines: &RenderPipelines,
        scene: &FilmScene,
        taken: Option<WorldMesh>,
        look: Look,
        effects: &ModernEffects,
    ) -> Self {
        let layout = &pipelines.model_bind_group_layout;
        // Shapes drawn per frame (actors and view-facing props such as the flat trees) take
        // their polygon outlines as line quads; the world mesh takes its props' outlines as a
        // line list over its own vertices, which quads would multiply about five times
        // (research/playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends).
        let shapes_started = Instant::now();
        let shapes = scene
            .shapes()
            .map(|(id, ir)| {
                let layout = &pipelines.gouraud_bind_group_layout;
                let overridden = scene.active_override();
                let model = upload_scene_shape(device, queue, layout, (id, ir), overridden, look);
                (id, model)
            })
            .collect();
        let atlas = pipelines
            .sprites
            .as_ref()
            .map(|sprites| SpriteAtlas::new(device, queue, &sprites.layout, scene.images()));
        let particles = pipelines.particles.as_ref().map(|_| {
            ParticleGpu::new(
                device,
                queue,
                effects.smoke,
                effects.explosions,
                effects.sparks,
                effects.dust,
                scene.island_palette(),
            )
        });
        let cels = if atlas.is_some() {
            scene
                .images()
                .map(|(id, image)| (id, CelCounts::of(image)))
                .collect()
        } else {
            HashMap::new()
        };
        let images = scene
            .images()
            .map(|(id, image)| {
                let ir = if atlas.is_some() {
                    quad_ir()
                } else {
                    sprite_ir(image)
                };
                (id, GpuModel::from_ir(device, queue, &ir))
            })
            .collect();
        let shapes_time = shapes_started.elapsed();
        let prop_layout = pipelines.instanced.as_ref().map(|p| p.layout.clone());
        let ground_layout = pipelines.ground_quads.as_ref().map(|p| p.layout.clone());
        let world_started = Instant::now();
        // The stream copies slices out of the mesh, so no device buffer holds the world. Each
        // streamed prop vertex carries its shape word, which the plane's shape word reads.
        let (placements, world) = scene.world().map_or_default(|w| {
            let (model, source, placements) = plan_stream(w, taken, look);
            let mut world = StreamedWorld::new(model, source);
            world.ground = ground_layout.clone().map(GroundCache::new);
            world.instanced = prop_layout
                .as_ref()
                .and_then(|layout| WorldInstances::new(device, &world.source.source(), layout));
            (placements, Some(world))
        });
        let world_time = if world.is_some() {
            world_started.elapsed()
        } else {
            Duration::ZERO
        };
        Self {
            look,
            shapes,
            images,
            atlas,
            particles,
            cels,
            backdrops: scene
                .shapes()
                .filter(|(_, ir)| is_space_backdrop(ir))
                .map(|(id, _)| id)
                .collect(),
            blackout_shadows: scene
                .shapes()
                .filter(|(_, ir)| is_giant_shadow_caster(ir))
                .map(|(id, _)| id)
                .collect(),
            ocean: world.as_ref().is_some_and(|w| holds_ocean(&w.source)),
            sea_shapes: scene
                .shapes()
                .filter(|(_, ir)| is_sea_shape(ir))
                .map(|(id, _)| id)
                .collect(),
            world,
            prop_layout,
            ground_layout,
            stream_cap: None,
            ground_budget: None,
            relit: scene.relit_shapes().clone(),
            lit: Vec::new(),
            cut: Vec::new(),
            decodes: HashMap::new(),
            rotors: pipelines.particles.is_some().then(Rotors::default),
            uniforms: DrawUniforms::new(device),
            model_layout: layout.clone(),
            corner_layout: pipelines.gouraud_bind_group_layout.clone(),
            prepared: Vec::new(),
            placements,
            steps: Vec::new(),
            painting: false,
            painted_shadows: false,
            painted: Vec::new(),
            labels: None,
            candidates: Vec::new(),
            paint: PaintIndices::default(),
            island: scene.island_palette().cloned(),
            overridden: scene.active_override(),
            stand_in_at: 0,
            upload_times: UploadTimes {
                shapes: shapes_time,
                world: world_time,
            },
        }
    }

    /// [`crate::Renderer::restore_mesh_copy`].
    pub(crate) fn restore_mesh_copy(&self, world: &mut World) {
        if let Some(streamed) = &self.world {
            streamed.source.copy_mesh_to(world);
        }
    }

    /// [`crate::Renderer::swap_world`].
    pub(crate) fn swap_world(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: &FilmScene,
        next: PlannedWorld,
    ) -> Option<PlannedWorld> {
        // The scene drops an override of the old world's occurrences with that world.
        if self.overridden != scene.active_override() {
            self.set_override(device, queue, scene);
        }
        for (id, ir) in scene.shapes() {
            self.shapes
                .entry(id)
                .or_insert_with(|| upload_shape(device, queue, &self.corner_layout, ir, self.look));
        }
        let PlannedWorld {
            model,
            source,
            placements,
        } = next;
        let placements = std::mem::replace(&mut self.placements, placements);
        self.ocean = holds_ocean(&source);
        let previous = if let Some(world) = &mut self.world {
            world.reported = false;
            world.world_gen = world.world_gen.wrapping_add(1);
            world.invalidate_cache();
            // The cached ground and the arena are the old world's meshes.
            world.ground = self.ground_layout.clone().map(GroundCache::new);
            world.ground_cached = false;
            world.instanced = self
                .prop_layout
                .as_ref()
                .and_then(|layout| WorldInstances::new(device, &source.source(), layout));
            Some(PlannedWorld {
                model: std::mem::replace(&mut world.model, model),
                source: std::mem::replace(&mut world.source, source),
                placements,
            })
        } else {
            let mut world = StreamedWorld::new(model, source);
            world.ground = self.ground_layout.clone().map(GroundCache::new);
            world.buffers.set_cap(self.stream_cap);
            world.instanced = self
                .prop_layout
                .as_ref()
                .and_then(|layout| WorldInstances::new(device, &world.source.source(), layout));
            self.world = Some(world);
            None
        };
        if let Some(labels) = &self.labels {
            let (columns, rows) = (labels.columns, labels.rows);
            self.enable_labels(scene, columns, rows);
        }
        self.candidates.clear();
        previous
    }

    /// Draws the override `scene`, the scene this was opened on, holds now, or none
    /// ([`FilmScene::set_override`]).
    pub(crate) fn set_override(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: &FilmScene,
    ) {
        if let Some(old) = self.overridden.take() {
            self.shapes.remove(&old.drawn);
        }
        self.overridden = scene.active_override();
        if let Some(world) = &mut self.world {
            world.invalidate_cache();
        }
        if let Some(new) = self.overridden
            && let Some(ir) = scene.shape(new.drawn)
        {
            let shape = (new.drawn, ir);
            let model = upload_scene_shape(
                device,
                queue,
                &self.corner_layout,
                shape,
                Some(new),
                self.look,
            );
            self.shapes.insert(new.drawn, model);
        }
        self.relit = scene.relit_shapes().clone();
    }

    /// The placement record [`PickedObject::Placement`] `index` names; `None` while not
    /// collecting candidates.
    pub(crate) fn placement_record(&self, index: usize) -> Option<usize> {
        let &(_, _, record) = self.labels.as_ref()?.placements.get(index)?;
        Some(record)
    }

    /// The shape id a draw of `shape_id` stands for: the overridden occurrence's own.
    fn original_shape(&self, shape_id: u16) -> u16 {
        match self.overridden {
            Some(o) if o.drawn == shape_id => o.shape,
            _ => shape_id,
        }
    }

    /// Starts collecting each frame's label candidates from `scene`, the scene this was opened
    /// on, projected into a view `columns` Mode 13h pixels wide and `rows` tall; the parity look
    /// never calls it, so it collects nothing.
    pub(crate) fn enable_labels(&mut self, scene: &FilmScene, columns: u32, rows: u32) {
        self.labels = Some(LabelSource::new(scene, columns, rows));
    }

    /// Stops collecting label candidates, as before [`Self::enable_labels`].
    pub(crate) fn disable_labels(&mut self) {
        self.labels = None;
        self.candidates.clear();
    }

    /// True between [`Self::enable_labels`] and [`Self::disable_labels`].
    pub(crate) fn collects_candidates(&self) -> bool {
        self.labels.is_some()
    }

    /// Projects later label candidates into a view `columns` Mode 13h pixels wide, for a window
    /// whose width changed; a no-op before [`Self::enable_labels`].
    pub(crate) fn set_label_columns(&mut self, columns: u32) {
        if let Some(labels) = &mut self.labels {
            labels.columns = columns;
        }
    }

    /// The label candidates of the frame last prepared: its drawn view-facing props, actors and
    /// world placements, sphere-culled to the view.
    pub(crate) fn label_candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    /// How long [`Self::new`] spent uploading the shapes and planning the world.
    pub(crate) fn upload_times(&self) -> UploadTimes {
        self.upload_times
    }

    /// The bytes the world stream has carried and copied over the frames prepared so far;
    /// `None` without a world.
    pub(crate) fn stream_bytes(&self) -> Option<StreamBytes> {
        self.world.as_ref().map(|world| world.buffers.bytes())
    }

    /// Uploads the camera and per-draw matrices for `frame` and selects visible meshes.
    ///
    /// The camera is `frame.view` unless `camera` overrides it (e.g. a free camera);
    /// an override does not change the per-actor LOD distances carried by the frame. Facing
    /// gates are tested against the eye of the camera that renders: the override's when
    /// there is one, otherwise `frame.view.eye`.
    /// Actors whose shape was not uploaded are skipped.
    ///
    /// The view is widened `widen` times past the Mode 13h raster (Hor+,
    /// [`CameraController::widen`]): 1 but for a viewer look's page wider than 4:3.
    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera_resources: &CameraGpuResources,
        frame: &SceneFrame,
        camera: Option<&CameraController>,
        widen: f32,
    ) {
        self.prepare_view(device, queue, camera_resources, frame, camera, widen, true);
    }

    /// [`Self::prepare`] for an inset view: the main view's label candidates and their columns
    /// stay as they are, so the inset neither picks nor disturbs the main view's picking.
    pub(crate) fn prepare_inset(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera_resources: &CameraGpuResources,
        frame: &SceneFrame,
        camera: Option<&CameraController>,
        widen: f32,
    ) {
        self.prepare_view(device, queue, camera_resources, frame, camera, widen, false);
    }

    /// [`Self::prepare`], clearing and collecting the label candidates only when `candidates`.
    #[expect(
        clippy::too_many_arguments,
        reason = "the view's frame and camera inputs, plus whether to collect label candidates"
    )]
    fn prepare_view(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera_resources: &CameraGpuResources,
        frame: &SceneFrame,
        camera: Option<&CameraController>,
        widen: f32,
        candidates: bool,
    ) {
        let mut controller = camera.cloned().unwrap_or_else(|| {
            let mut authored = CameraController::default();
            authored.set_authored_transform(frame.view);
            authored
        });
        controller.widen = widen;
        if camera_resources.look() == Look::Modern
            && controller.projection == Projection::Perspective
        {
            controller.near_clip = controller.near_clip.min(MODERN_NEAR_CLIP);
        }
        // Under the film's own camera the parity and modern looks paint actors in `PLAYONE`'s
        // order ([`SceneFrame::paint_order`]), and the parity look skips what its cull drops
        // ([`ActorDraw::culled`]); a wider or detached view is not the game's.
        let game_camera = controller.projection == Projection::Perspective
            && controller.mode == CameraMode::Authored
            && controller.authored == frame.view;
        let game_cull = camera_resources.look() == Look::Mode13h && game_camera;
        self.painted_shadows = game_cull;
        let game_order =
            game_camera && matches!(camera_resources.look(), Look::Mode13h | Look::Modern);
        // Each actor's place in the order the game paints them, when it paints any.
        let places = (game_order && !frame.paint_order.is_empty()).then(|| {
            let mut places = vec![None; frame.actors.len()];
            for (place, &actor) in (0u32..).zip(&frame.paint_order) {
                if let Some(slot) = places.get_mut(actor as usize) {
                    *slot = Some(place);
                }
            }
            places
        });
        let eye = controller.eye_position();
        let mut camera_uniform = controller.build_uniform_with_sky(frame.palette.sky);
        if game_cull {
            let base_clip = EyeClip::new(
                [0.0; 3],
                &Mat4::from_cols_array(&camera_uniform.rotation_proj),
                controller.near_clip,
                camera_uniform.line_half_ndc,
            );
            let near = self.close_actor_near(frame, eye, places.as_deref(), &base_clip);
            if near < controller.near_clip {
                controller.near_clip = near;
                camera_uniform = controller.build_uniform_with_sky(frame.palette.sky);
            }
        }
        let controller = &controller;
        camera_uniform.terrain_ranks = terrain_ranks(&frame.terrain_ranks);
        camera_resources.upload(queue, &camera_uniform);
        let palette = self.island.as_ref().map_or_else(
            || frame.palette.film_palette(),
            |i| i.film_palette(frame.palette),
        );
        let particle_lights = self
            .particles
            .as_mut()
            .map(|particles| particles.prepare(device, queue, frame, eye, game_order));
        // With the particles' lights, a cel they replace gives none of its own.
        let mut lit = frame
            .sprites
            .iter()
            .filter(|sprite| {
                !self
                    .particles
                    .as_ref()
                    .is_some_and(|p| p.hides(frame, sprite))
            })
            .peekable();
        let cel_lights = if self.cels.is_empty() || lit.peek().is_none() {
            SpriteLights::default()
        } else {
            sprite_lights(lit, &self.cels, &palette, eye)
        };
        let lights =
            particle_lights.map_or(cel_lights, |lights| merge_lights(&lights, &cel_lights));
        camera_resources.upload_look(
            queue,
            frame.palette,
            frame.tick,
            controller,
            &lights,
            frame.world && self.ocean,
        );
        // The world walk's gates: the film camera's eye and lens, whatever renders.
        let lod_view = CameraTransform {
            eye: frame.view.eye,
            target: frame.view.target,
            lens: frame.lens,
            ..CameraTransform::default()
        };
        let rotation_proj = Mat4::from_cols_array(&camera_uniform.rotation_proj);
        // The parity look cuts the world draw at the eye plane and `PLAYONE`'s side planes
        // before the shader snaps it (`EyeClip`); the viewer looks snap nothing, so they draw the world as it is.
        let eye_clip = (camera_resources.look() == Look::Mode13h
            && controller.projection == Projection::Perspective)
            .then(|| {
                EyeClip::new(
                    eye.to_array().map(f64::from),
                    &rotation_proj,
                    controller.near_clip,
                    controller.build_uniform().line_half_ndc,
                )
            });
        // Each sun map's matrix from the world's space, when the frame draws the maps.
        let sun_clips = camera_resources.casting_sun().map(|sun| {
            let world =
                Mat4::from_cols_array(&eye_relative_matrix(eye, &Mat4::IDENTITY.to_cols_array()));
            sun.clips().map(|clip| clip * world)
        });
        let outline_cut = (controller.projection == Projection::Perspective).then(|| {
            OutlineCut::new(
                eye,
                &rotation_proj,
                controller.build_uniform().line_half_ndc[1],
            )
        });

        self.prepared.clear();
        self.steps.clear();
        self.painted.clear();
        self.painting = false;
        self.uniforms.clear();
        if candidates {
            self.candidates.clear();
        }
        self.paint.indices.clear();
        let mut world_slices = None;
        let mut world_at = None;
        let mut cache_hit_at = None;
        let mut world_prefix: Option<WorldStreamPrefix> = None;
        // The placement an override stands in for, and whether the walk would draw it.
        let hidden = self.overridden.and_then(|o| match o.target {
            OverrideTarget::Placement(record) => Some((o.drawn, record)),
            _ => None,
        });
        let mut hidden_shown = false;
        // A view-facing prop's replacement has its flat faces apart too, painted after all the
        // world's ground; a placement's take the place its original's had.
        let facing = self.overridden.and_then(|o| match o.target {
            OverrideTarget::ViewFacing(_) => Some(o.drawn),
            _ => None,
        });
        self.stand_in_at = usize::MAX;
        // The records the walk keeps, worked out only for the labels' list or a swapped placement.
        let mut drawn = Vec::new();
        let need_drawn = (candidates && self.labels.is_some()) || hidden.is_some();
        if !frame.world
            && let Some(streamed) = &mut self.world
        {
            streamed.invalidate_cache();
        }
        if frame.world
            && let Some(streamed) = &self.world
        {
            // The world's own matrix, and with the camera's the one its vertices reach clip
            // space by, in the shader's order: the cull sees what the draw would.
            let world_matrix = eye_relative_matrix(eye, &Mat4::IDENTITY.to_cols_array());
            let view_proj = rotation_proj * Mat4::from_cols_array(&world_matrix);
            let modern = camera_resources.look() == Look::Modern;
            let replay_view = (camera_resources.look() == Look::Mode13h)
                .then(|| controller.authored_view_matrix())
                .flatten();
            let prefix = WorldStreamPrefix {
                walk: WorldWalkKey {
                    world_gen: streamed.world_gen,
                    eye: eye.to_array().map(f32::to_bits),
                    lod_eye: lod_view.eye.map(f32::to_bits),
                    lod_target: lod_view.target.map(f32::to_bits),
                    lens: lod_view.lens,
                    view_proj: view_proj.to_cols_array().map(f32::to_bits),
                    disc_depth_scale: camera_uniform.disc_depth_scale.to_bits(),
                    modern,
                    replay_view,
                },
                hidden: hidden.map(|(_, record)| record),
                eye_clip: eye_clip.map(EyeClipKey::from),
                sun_clips: sun_clips
                    .map(|clips| clips.map(|m| m.to_cols_array().map(f32::to_bits))),
                outline_cut: outline_cut.map(|c| c.key()),
            };
            world_prefix = Some(prefix);
            let stage1_hit = streamed.cached_stream.as_ref().filter(|cached| {
                cached.key.prefix == prefix && (!need_drawn || cached.drawn.is_some())
            });
            let uniform = self.uniforms.push(&ModelUniform::new(world_matrix, 0));
            if let Some(cached) = stage1_hit {
                self.stand_in_at = cached.stand_in_at;
                hidden_shown = cached.hidden_shown;
                if candidates
                    && self.labels.is_some()
                    && let Some(cached_drawn) = &cached.drawn
                {
                    drawn.clone_from(cached_drawn);
                }
                self.prepared.push(PreparedDraw {
                    target: Target::World { uniform },
                    ground: Vec::new(),
                    base: Vec::new(),
                    decals: Vec::new(),
                    shadow: ShadowKind::None,
                    sea: false,
                    blackout: false,
                    body: false,
                    paint_runs: None,
                    caster_box: None,
                });
                let at = self.prepared.len() - 1;
                world_at = Some(at);
                cache_hit_at = Some((at, view_proj, modern, replay_view));
            } else {
                let WorldSlices { ground, tagged } = streamed.model.collect_world_meshes(
                    eye,
                    Some(&lod_view),
                    view_proj,
                    camera_uniform.disc_depth_scale,
                    modern,
                    replay_view,
                );
                let mut ground = ground;
                if need_drawn {
                    // Before a swapped record's slices leave the draw, so it still counts as drawn.
                    drawn = self.placements.drawn(&ground, &tagged);
                }
                if let Some((_, record)) = hidden
                    && drawn.get(record) == Some(&true)
                {
                    hidden_shown = true;
                    self.stand_in_at = self.placements.take_ground(record, &mut ground);
                }
                let TaggedSlices { base, decals } = tagged;
                let untag =
                    |tagged: &[(NodeId, GpuMeshSlice)]| tagged.iter().map(|&(_, m)| m).collect();
                self.prepared.push(PreparedDraw {
                    target: Target::World { uniform },
                    ground: untag(&ground),
                    base: untag(&base),
                    decals: untag(&decals),
                    shadow: ShadowKind::None,
                    sea: false,
                    blackout: false,
                    body: false,
                    paint_runs: None,
                    caster_box: None,
                });
                // The push just above leaves at least one prepared draw.
                let at = self.prepared.len() - 1;
                world_at = Some(at);
                world_slices = Some((at, TaggedSlices { base, decals }));
            }
        }

        // Each view-facing draw's index in `prepared` and in the frame.
        let mut facing_draws: Vec<(usize, u32)> = Vec::new();
        for (index, prop) in (0u32..).zip(&frame.view_facing) {
            // A placement's replacement draws only where the walk draws the placement itself,
            // so the scenery's level of detail holds.
            let shape_id = prop.shape_id;
            let stand_in = hidden.is_some_and(|(drawn, _)| drawn == shape_id);
            if stand_in && !hidden_shown {
                continue;
            }
            let Some(model) = self.shapes.get(&prop.shape_id) else {
                continue;
            };
            // A prop whose box is off screen draws no pixel, so it is skipped before its
            // walk; the box is tested by the matrix its vertices reach clip space by.
            let model_matrix = eye_relative_matrix(eye, &prop.world_matrix);
            if !model.in_frustum(
                rotation_proj * Mat4::from_cols_array(&model_matrix),
                camera_uniform.disc_depth_scale,
            ) {
                continue;
            }
            let to_model = Mat4::from_cols_array(&prop.world_matrix).inverse();
            let local_eye = to_model.transform_point3(eye);
            let view = model_view(&to_model, frame);
            let modern = camera_resources.look() == Look::Modern;
            // A prop's replacement has its flat faces apart, to paint with the ground.
            let (meshes, ground) = if stand_in || facing == Some(shape_id) {
                model.collect_ground_apart(prop.state_mask, prop.distance, local_eye, &view, modern)
            } else {
                let meshes = model.collect_visible_meshes(
                    prop.state_mask,
                    prop.distance,
                    local_eye,
                    Some(&view),
                    &[],
                    modern,
                );
                (meshes, Vec::new())
            };
            if meshes.0.is_empty() && meshes.1.is_empty() && ground.is_empty() {
                continue;
            }
            let original = self.original_shape(shape_id);
            // The placement's own candidate stands for its replacement.
            if candidates && !stand_in {
                self.candidates
                    .extend(self.labels.as_ref().and_then(|labels| {
                        let matrix = Mat4::from_cols_array(&prop.world_matrix);
                        labels.candidate(
                            original,
                            PickedObject::ViewFacing(prop.source),
                            &matrix,
                            eye,
                            &rotation_proj,
                        )
                    }));
            }
            let caster_box = caster_box(model, &model_matrix);
            // A placement's replacement names the prop layer in its vertices' class, as the
            // world it stands in does; any other shape's vertices name none.
            let layer = if stand_in { 0 } else { LAYER_PROP };
            let mut uniform = ModelUniform::new(model_matrix, layer).with_shape(original);
            if model.authored && self.look != Look::Mode13h {
                uniform = uniform.perspective_shade();
            }
            let mut draw = self.stage(
                |uniform| Target::Shape { shape_id, uniform },
                &uniform,
                meshes,
            );
            draw.caster_box = caster_box;
            facing_draws.push((self.prepared.len(), index));
            self.prepared.push(draw);
            if !ground.is_empty() {
                let mut draw = self.stage(
                    |uniform| Target::Shape { shape_id, uniform },
                    &uniform,
                    (Vec::new(), Vec::new()),
                );
                draw.ground = ground;
                self.prepared.push(draw);
            }
        }
        // Each slot's depth along the view axis, as `PLAYONE`'s entry sort compares actors: at
        // the slot's position, not the model matrix's lifted origin
        // (research/playone-exe/scene-walk-actors.md section 6).
        let back = controller.compute_view_matrix().row(2).truncate();
        let actor_depths: Vec<f32> = frame
            .actors
            .iter()
            .map(|a| (eye - Vec3::from_array(a.position)).dot(back))
            .collect();
        let mut actor_draws = Vec::new();
        self.lit.resize_with(frame.actors.len(), || None);
        let spin = rotor_spin(frame.spin.step);
        if let Some(rotors) = &mut self.rotors {
            rotors.clear();
        }
        let place_of = |slot: usize| places.as_ref()?.get(slot).copied().flatten();
        // Each actor cut at the eye is uploaded for this frame's draw alone.
        self.cut.clear();
        self.cut.resize_with(frame.actors.len(), || None);
        let actor_clip = (game_cull || (camera_resources.look() == Look::Modern && game_camera))
            .then(|| {
                EyeClip::new(
                    [0.0; 3],
                    &rotation_proj,
                    controller.near_clip,
                    camera_uniform.line_half_ndc,
                )
            });
        let mut painted: Vec<(u32, PreparedDraw)> = Vec::new();
        let mut placed: Vec<PlacedDraw<'_>> = Vec::new();
        for (slot, actor) in frame.actors.iter().enumerate() {
            // A spinning rotor leaves the opaque draw for the blended one (`Rotors::blur`).
            let blur = spin > 0.0
                && !actor.shadow_only
                && self
                    .rotors
                    .as_mut()
                    .is_some_and(|rotors| rotors.blur(&self.relit, eye, frame.spin, actor));
            // A slot drawn under the scene's light at rest keeps its model for the actor's next
            // turn.
            let lit = (blur || actor.light != self.relit.light() || actor.bank != AngleBank::REST)
                && self.relight(
                    device,
                    queue,
                    slot,
                    actor.shape_id,
                    (actor.light, actor.bank, blur),
                );
            // An actor that reaches behind the eye is drawn cut there, and one whose shape's
            // unit is coarser than its distance's is drawn on `PLAYONE`'s whole-number
            // corners in the parity look, though its shadow is drawn from neither. The modern
            // look clips space backdrops the same way so #3846's corner rule holds for them.
            if let Some(clip) = actor_clip.filter(|_| {
                !actor.shadow_only
                    && !actor.culled
                    && (game_cull || self.backdrops.contains(&actor.shape_id))
            }) {
                let matrix = Mat4::from_cols_array(&eye_relative_matrix(eye, &actor.world_matrix));
                let whole =
                    (camera_resources.look() == Look::Mode13h).then_some((controller, frame.lens));
                self.redraw_actor(
                    device,
                    queue,
                    slot,
                    actor,
                    lit,
                    blur,
                    (&clip, matrix),
                    whole,
                );
            }
            let model = if lit {
                self.lit
                    .get(slot)
                    .and_then(Option::as_ref)
                    .map(|l| &l.model)
            } else {
                self.shapes.get(&actor.shape_id)
            };
            let Some(model) = model else {
                continue;
            };
            let redrawn = self.cut.get(slot).and_then(Option::as_ref);
            let body = redrawn.unwrap_or(model);
            let cut = redrawn.is_some();
            let to_model = Mat4::from_cols_array(&actor.world_matrix).inverse();
            let local_eye = to_model.transform_point3(eye);
            let hidden = model.hidden_from(local_eye);
            let view = model_view(&to_model, frame);
            // An actor's facing gates take their verdicts from `PLAYONE`'s integer registers of
            // this draw where its register tape models them.
            let verdicts = if model.register_tape.is_empty() {
                Vec::new()
            } else {
                controller
                    .draw_words(
                        frame.lens,
                        &actor.world_matrix,
                        actor.rotation,
                        &model.register_tape,
                    )
                    .map_or_else(Vec::new, |words| model.register_tape.replay(&words))
            };
            let (base, decals) = body.collect_visible_meshes(
                actor.state_mask,
                actor.distance,
                local_eye,
                Some(&view),
                &verdicts,
                camera_resources.look() == Look::Modern,
            );
            // The parity look paints an actor's shape in list order under a perspective
            // camera (docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md),
            // the modern look only an actor with a place among the others, whose depth its lay
            // pass writes (docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md).
            let paint_runs = body
                .paint
                .as_ref()
                .filter(|_| match camera_resources.look() {
                    Look::Mode13h => controller.projection == Projection::Perspective,
                    Look::Modern => place_of(slot).is_some(),
                    Look::Diagnostic => false,
                })
                .map(|order| {
                    let visible: Vec<GpuMeshSlice> = base.iter().chain(&decals).copied().collect();
                    let flags = order.flags(local_eye, &verdicts);
                    order.append(&visible, &flags, &mut self.paint.indices)
                });
            // The shadow draw's facing gates test the flattened faces, as `PLAYONE`'s `REJ`
            // does, so it holds faces the eye-side lists lack (the view slot's, whose eye is
            // inside its shape).
            let shadow = actor.shadow_matrix.map(|matrix| {
                // A still slot's level plane is the game's; the parity look and modern blackout
                // shadows take it (research/playone-exe/actor-shadow.md § 3).
                let matrix = match camera_resources.look() {
                    Look::Mode13h => actor.still_shadow_matrix.unwrap_or(matrix),
                    Look::Modern if self.blackout_shadows.contains(&actor.shape_id) => {
                        actor.still_shadow_matrix.unwrap_or(matrix)
                    }
                    Look::Modern | Look::Diagnostic => matrix,
                };
                let relative = eye_relative_matrix(eye, &matrix);
                let (base, decals) = model.collect_shadow_meshes(
                    actor.state_mask,
                    actor.distance,
                    Mat4::from_cols_array(&relative),
                    Some(&view),
                    camera_resources.look() == Look::Modern,
                );
                (relative, base.into_iter().chain(decals).collect::<Vec<_>>())
            });
            if base.is_empty()
                && decals.is_empty()
                && shadow.as_ref().is_none_or(|(_, m)| m.is_empty())
            {
                continue;
            }
            let layer = stunt_core::frame::actor_layer(slot);
            // The shadow lies on the terrain, so all of it is a decal [I5]. PLAYONE's entry
            // sort (`0x1B88`) paints every shadow before every actor; here the depth test
            // keeps the actor in front of its shadow where the two overlap
            // (research/playone-exe/actor-shadow.md).
            let shape_id = actor.shape_id;
            let target = |uniform| {
                if lit {
                    Target::Lit {
                        actor: slot,
                        uniform,
                    }
                } else {
                    Target::Shape { shape_id, uniform }
                }
            };
            let model_matrix = eye_relative_matrix(eye, &actor.world_matrix);
            let caster_box = caster_box(model, &model_matrix);
            let casts = shadow.is_some();
            let sea = camera_resources.look() == Look::Modern
                && frame.world
                && self.sea_shapes.contains(&shape_id);
            let authored = model.authored;
            let scale_index = model.register_tape.scale_index;
            if let Some((relative, meshes)) = shadow.filter(|_| !sea) {
                let blackout = camera_resources.look() == Look::Modern
                    && self.blackout_shadows.contains(&shape_id);
                let mut uniform = ModelUniform::shadow(relative, layer);
                if blackout {
                    uniform = uniform.airless();
                }
                let mut draw = self.stage(target, &uniform, (Vec::new(), meshes));
                draw.shadow = if blackout {
                    ShadowKind::Blackout
                } else {
                    ShadowKind::Soft
                };
                // Under the game's own camera a giant shadow takes its place in the walk.
                let giant = frame
                    .giant_shadows
                    .iter()
                    .find(|giant| game_order && giant.actor == slot);
                match giant {
                    Some(giant) => placed.push(PlacedDraw {
                        after: Cow::Owned(
                            self.placements
                                .with_terrain(&giant.after, &giant.terrain_after),
                        ),
                        followers: giant.after.len(),
                        facing_after: &giant.facing_after,
                        depth: 0.0,
                        place: None,
                        distance: 0.0,
                        draw,
                    }),
                    None => self.prepared.push(draw),
                }
            }
            // The game's closed shapes hide their near faces from an eye inside them, so films
            // put the camera there; an open model's parts would fill the view instead.
            // An actor the game's walk never draws has no place.
            let place = place_of(slot);
            if actor.shadow_only
                || hidden
                || (game_cull && actor.culled)
                || (game_cull && places.is_some() && place.is_none())
            {
                continue;
            }
            let original = self.original_shape(shape_id);
            if candidates {
                self.candidates
                    .extend(self.labels.as_ref().and_then(|labels| {
                        let matrix = Mat4::from_cols_array(&actor.world_matrix);
                        labels.candidate(
                            original,
                            PickedObject::Actor(actor.source),
                            &matrix,
                            eye,
                            &rotation_proj,
                        )
                    }));
            }
            let mut uniform = ModelUniform::new(model_matrix, layer);
            // Per draw: a view-facing prop shares the upload but keeps `PLAYONE`'s pixels.
            if authored && self.look == Look::Mode13h {
                uniform = uniform.unplaced();
            }
            // A shape with no `.SOD` header has scale index 0, which names no unit.
            if !authored && scale_index != 0 && self.look == Look::Mode13h {
                uniform = uniform.register_scale(scale_index);
            }
            if authored && self.look != Look::Mode13h {
                uniform = uniform.perspective_shade();
            }
            let backdrop = self.backdrops.contains(&shape_id);
            if backdrop {
                uniform = uniform.airless();
            }
            if sea {
                uniform = uniform.sea_surface();
            }
            let body_target = |uniform| {
                if cut {
                    Target::Cut {
                        actor: slot,
                        uniform,
                    }
                } else {
                    target(uniform)
                }
            };
            let mut draw = self.stage(body_target, &uniform, (base, decals));
            draw.sea = sea;
            draw.blackout = backdrop && camera_resources.look() == Look::Modern;
            draw.body = casts && !sea;
            draw.caster_box = caster_box;
            draw.paint_runs = paint_runs;
            if let Some(place) = place.filter(|_| draw.paint_runs.is_some()) {
                painted.push((place, draw));
            } else {
                self.prepared.push(draw);
                if let Some(&depth) = actor_depths.get(slot) {
                    // The push just above leaves at least one prepared draw.
                    actor_draws.push((self.prepared.len() - 1, depth, place));
                }
            }
        }
        painted.sort_by_key(|&(place, _)| place);

        if candidates
            && frame.world
            && let Some(labels) = &self.labels
        {
            for (index, &(shape, position, record)) in labels.placements.iter().enumerate() {
                if drawn.get(record) != Some(&true) {
                    continue;
                }
                let matrix = Mat4::from_translation(Vec3::from_array(position));
                self.candidates.extend(labels.candidate(
                    shape,
                    PickedObject::Placement(index),
                    &matrix,
                    eye,
                    &rotation_proj,
                ));
            }
        }

        // Sprites have no shadow: `PLAYONE` skips `OP_ANIMATE` in the shadow pass.
        let view = controller.compute_view_matrix();
        // The parity look blits each sprite as `PLAYONE`'s square of whole pixels.
        let raster = (camera_resources.look() == Look::Mode13h
            && controller.projection == Projection::Perspective)
            .then(|| RasterSquare::new(controller));
        for sprite in &frame.sprites {
            if self
                .particles
                .as_ref()
                .is_some_and(|p| p.hides(frame, sprite))
            {
                continue;
            }
            // A culled actor's display list never runs, so it blits no sprite; a flown
            // plane's explosion names no actor when the plane is not drawn.
            if game_cull && frame.actors.get(sprite.actor).is_some_and(|a| a.culled) {
                continue;
            }
            let Some(model) = self.images.get(&sprite.image_id) else {
                continue;
            };
            let square = match &raster {
                Some(raster) => match raster.snap(&view, eye, sprite) {
                    Some(square) => square,
                    None => continue,
                },
                None => Square::of(sprite),
            };
            let (base, decals) = model.collect_visible_meshes(
                0,
                0.0,
                eye,
                None,
                &[],
                camera_resources.look() == Look::Modern,
            );
            let layer = stunt_core::frame::actor_layer(sprite.actor);
            // Blitted, not filled: its run quads keep their projection, so the square covers
            // the pixels whose centres it holds (`research/playone-exe/sod-animate.md` § 4),
            // in the parity look the blit's square of whole pixels.
            let mut uniform = ModelUniform::new(
                eye_relative_matrix(eye, &billboard_matrix(&view, square)),
                layer,
            )
            .blitted();
            if let Some(atlas) = &self.atlas {
                let Some(slot) = atlas.slot(sprite.image_id) else {
                    continue;
                };
                uniform = uniform.cel(slot);
                // A neighbour with no slot in the atlas gives no fade.
                if let Some((next, weight)) = sprite
                    .blend
                    .and_then(|b| Some((atlas.slot(b.image_id)?, b.weight)))
                {
                    uniform = uniform.cel_blend(next, weight);
                }
            }
            let image_id = sprite.image_id;
            let draw = self.stage(
                |uniform| Target::Image { image_id, uniform },
                &uniform,
                (base, decals),
            );
            // A frame with places gives an actor without one no walk step, so its sprite is
            // depth-tested.
            match (&sprite.after, actor_depths.get(sprite.actor)) {
                (Some(after), Some(&depth))
                    if places.is_none() || place_of(sprite.actor).is_some() =>
                {
                    let distance = (Vec3::from_array(sprite.centre) - eye).length();
                    placed.push(PlacedDraw {
                        after: Cow::Borrowed(after.as_slice()),
                        followers: after.len(),
                        facing_after: &[],
                        place: place_of(sprite.actor),
                        depth,
                        distance,
                        draw,
                    });
                }
                _ => self.prepared.push(draw),
            }
        }
        self.painting = places.is_some();
        lift_sprites(&mut placed);
        sort_placed(&mut placed);
        let stage2_hit = cache_hit_at.and_then(|(at, ..)| {
            let cached = self.world.as_ref()?.cached_stream.as_ref()?;
            let matches = placed.len() == cached.key.placed_after.len()
                && placed
                    .iter()
                    .zip(&cached.key.placed_after)
                    .all(|(sprite, (shadow, after))| {
                        sprite.is_shadow() == *shadow && *sprite.after == **after
                    });
            matches.then_some(at)
        });
        if let Some(at) = stage2_hit {
            let (world_ground, world_base, world_decals, step_props) =
                match self.world.as_ref().and_then(|w| w.cached_stream.as_ref()) {
                    Some(cached) => (
                        cached.world_ground.clone(),
                        cached.world_base.clone(),
                        cached.world_decals.clone(),
                        cached.step_props.clone(),
                    ),
                    None => (Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                };
            let target = if let Some(world) = self.prepared.get_mut(at) {
                world.ground = world_ground;
                world.base = world_base;
                world.decals = world_decals;
                Some(world.target)
            } else {
                None
            };
            if let Some(target) = target {
                self.place_steps(
                    placed,
                    target,
                    step_props,
                    &actor_draws,
                    &facing_draws,
                    painted,
                );
            }
            if let (Some(particles), Some(rotors)) = (&mut self.particles, &self.rotors) {
                particles.set_rotors(device, queue, rotors.corners());
            }
            self.uniforms.upload(device, queue, &self.model_layout);
            self.paint.upload(device, queue);
            return;
        }
        // Stage 1 hit but Stage 2 missed (rare: camera/world identical while sprite `after` changed).
        if let (Some((at, view_proj, modern, replay_view)), Some(streamed)) =
            (cache_hit_at, &self.world)
        {
            let WorldSlices { ground, tagged } = streamed.model.collect_world_meshes(
                eye,
                Some(&lod_view),
                view_proj,
                camera_uniform.disc_depth_scale,
                modern,
                replay_view,
            );
            let mut ground = ground;
            if hidden_shown && let Some((_, record)) = hidden {
                self.stand_in_at = self.placements.take_ground(record, &mut ground);
            }
            let TaggedSlices { base, decals } = tagged;
            let untag =
                |tagged: &[(NodeId, GpuMeshSlice)]| tagged.iter().map(|&(_, m)| m).collect();
            if let Some(world) = self.prepared.get_mut(at) {
                world.ground = untag(&ground);
                world.base = untag(&base);
                world.decals = untag(&decals);
            }
            world_slices = Some((at, TaggedSlices { base, decals }));
        }
        let placed_after: Vec<(bool, Vec<u32>)> = placed
            .iter()
            .map(|s| (s.is_shadow(), s.after.to_vec()))
            .collect();
        let cut_ok = self.place_sprites(
            placed,
            world_slices,
            &actor_draws,
            &facing_draws,
            painted,
            hidden.map(|(_, record)| record),
        );
        if let (Some(particles), Some(rotors)) = (&mut self.particles, &self.rotors) {
            particles.set_rotors(device, queue, rotors.corners());
        }
        let restage_ok = self.stream_world(device, queue, eye_clip, sun_clips, outline_cut);
        if let Some(streamed) = &mut self.world {
            if frame.world
                && restage_ok
                && cut_ok
                && let (Some(prefix), Some(world)) =
                    (world_prefix, world_at.and_then(|at| self.prepared.get(at)))
            {
                let step_props = self
                    .steps
                    .iter()
                    .map(|step| (step.props.base.clone(), step.props.decals.clone()))
                    .collect();
                let cached_drawn = if need_drawn {
                    if drawn.is_empty() {
                        streamed
                            .cached_stream
                            .as_ref()
                            .filter(|c| c.key.prefix.walk == prefix.walk)
                            .and_then(|c| c.drawn.clone())
                    } else {
                        Some(drawn)
                    }
                } else {
                    None
                };
                streamed.cached_stream = Some(CachedWorldStream {
                    key: WorldStreamKey {
                        prefix,
                        placed_after,
                    },
                    world_ground: world.ground.clone(),
                    world_base: world.base.clone(),
                    world_decals: world.decals.clone(),
                    step_props,
                    stand_in_at: self.stand_in_at,
                    hidden_shown,
                    drawn: cached_drawn,
                });
            } else {
                streamed.invalidate_cache();
            }
        }
        self.uniforms.upload(device, queue, &self.model_layout);
        self.paint.upload(device, queue);
    }

    /// Streams every world slice list of the frame (the world draw's ground, base and decals,
    /// then each walk step's props) and writes the stream to its buffer; the lists then address
    /// the stream, save the ground where the ground cache takes it ([`GroundCache::place`], in
    /// the modern look with no eye clip), which then addresses the cache. The props drawn instanced
    /// leave the base lists of the world draw and, with a giant shadow, of the walk steps first
    /// (`crate::world_instances`); where none are instanced, tied props are reordered instead
    /// ([`overtake`]). The world draw's ground, base and decals are cut at
    /// `eye_clip`'s plane when it is `Some` ([`EyeClip`]), and so are the walk
    /// steps' props where they hold a giant shadow.
    ///
    /// A slice outside the source is a bug: the frame draws no world, instanced props included,
    /// and the failure is reported once. Returns `true` when restaging succeeded.
    #[expect(
        clippy::print_stderr,
        reason = "the renderer has no logger; a bug here must show in a store check"
    )]
    fn stream_world(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        eye_clip: Option<EyeClip>,
        sun_clips: Option<[Mat4; SUN_CASCADES]>,
        outline_cut: Option<OutlineCut>,
    ) -> bool {
        let Some(streamed) = &mut self.world else {
            return false;
        };
        // Take the instanced props out of the world draw's base list and, with a giant
        // shadow, the walk steps' before the stream stages them; without one those stay on it.
        if let Some(instanced) = &mut streamed.instanced {
            instanced.clear();
            let world = self
                .prepared
                .iter_mut()
                .filter(|draw| matches!(draw.target, Target::World { .. }))
                .map(|draw| (WORLD_BATCH, &mut draw.base));
            let steps = if has_shadow(&self.steps) {
                self.steps.as_mut_slice()
            } else {
                &mut []
            };
            let steps = (0..)
                .map(step_batch)
                .zip(steps)
                .map(|(batch, step)| (batch, &mut step.props.base));
            let mut bases: Vec<_> = world.chain(steps).collect();
            instanced.partition(
                device,
                queue,
                &streamed.source.source(),
                &mut bases,
                outline_cut,
                sun_clips.as_ref(),
            );
        }
        // Nothing pushes the streamed props, so a tie goes to the first drawn.
        if streamed.instanced.is_none() {
            let source = streamed.source.source();
            let overtakes = &source.unbaked_slices.overtakes;
            let base = self
                .prepared
                .iter_mut()
                .filter(|draw| matches!(draw.target, Target::World { .. }))
                .map(|draw| &mut draw.base);
            for list in base.chain(self.steps.iter_mut().map(|step| &mut step.props.base)) {
                overtake(list, overtakes, |slice| source.unbaked_place(slice));
            }
        }
        // The ground stays on the device where nothing cuts it, so it leaves the stream.
        streamed.ground_cached = false;
        let mut lists: Vec<&mut Vec<GpuMeshSlice>> = Vec::new();
        let mut clips = Vec::new();
        let mut cached_ground = Vec::new();
        for draw in &mut self.prepared {
            if matches!(draw.target, Target::World { .. }) {
                if eye_clip.is_none()
                    && let Some(cache) = &mut streamed.ground
                {
                    let whole = streamed
                        .model
                        .nodes
                        .iter()
                        .filter(|node| node.name == GROUND_NODE)
                        .filter_map(|node| node.mesh);
                    streamed.ground_cached = cache.place(
                        device,
                        queue,
                        &streamed.source.source(),
                        whole,
                        self.ground_budget,
                        &mut draw.ground,
                    );
                }
                if streamed.ground_cached {
                    cached_ground.push(&mut draw.ground);
                } else {
                    lists.push(&mut draw.ground);
                    clips.push(eye_clip);
                }
                lists.extend([&mut draw.base, &mut draw.decals]);
                clips.extend([eye_clip; 2]);
            }
        }
        let clip = eye_clip.filter(|_| has_shadow(&self.steps));
        for step in &mut self.steps {
            lists.extend([&mut step.props.base, &mut step.props.decals]);
            // What a giant shadow comes before may be terrain, cut like the world draw's.
            clips.extend([clip; 2]);
        }
        let source = streamed.source.source();
        if streamed.stream.restage(&source, &mut lists, &clips).is_ok() {
            streamed.buffers.write(device, queue, &streamed.stream);
            return true;
        }
        for list in lists.into_iter().chain(cached_ground) {
            list.clear();
        }
        if let Some(instanced) = &mut streamed.instanced {
            instanced.clear();
        }
        if !streamed.reported {
            streamed.reported = true;
            eprintln!(
                "[stuntreel] world stream: a world slice lies outside the mesh; drawing no world"
            );
        }
        false
    }

    /// Puts `placed`, the sprites the scenery walk places (each with the placements it draws
    /// after the sprite, its slot's view depth and its centre's distance from the eye) and the
    /// giant shadows, in
    /// [`Self::steps`] in walk order with the
    /// props drawn after each, and takes those props out of the world's draw, whose base and
    /// decal slices `world` gives with their nodes. Each of `actors` (an index into
    /// [`Self::prepared`], the actor's view depth and its place) that follows a placed
    /// sprite (by place where it has one, else nearer than the sprite's slot) leaves
    /// [`Self::prepared`] for the step of the last such sprite. `painted`, the painted actors
    /// by place, goes to [`Self::painted`] and the steps the same way. Every actor follows a
    /// giant shadow, and so does each of `facing` (an index into [`Self::prepared`] and the
    /// view-facing draw's in the frame) that a shadow lists.
    ///
    /// Sprites go by place where the frame paints actors; ties, and frames that do not, go
    /// the one with more props after it first, then the one whose centre is farther. A prop
    /// goes after as many sprites as place it after them. Without places that keeps the
    /// walk's order when the sprites' sets of props after them nest, as
    /// they do for sprites of one slot; for sprites of different slots it approximates it. When there is
    /// no world draw or its slices cannot be cut, the sprites are drawn as unplaced ones and the
    /// giant shadows by depth.
    ///
    /// The same cut leaves `hidden`, a placement record an override stands in for, out of the
    /// world's draw: it goes to a step past the last sprite's, which nothing draws.
    ///
    /// `placed` must already be sorted by [`sort_placed`]. Returns `false` when a cut was needed
    /// and fell back to unplaced sprites.
    fn place_sprites(
        &mut self,
        placed: Vec<PlacedDraw<'_>>,
        world: Option<(usize, TaggedSlices)>,
        actors: &[(usize, f32, Option<u32>)],
        facing: &[(usize, u32)],
        painted: Vec<(u32, PreparedDraw)>,
        hidden: Option<usize>,
    ) -> bool {
        let painted_all = |painted: Vec<(u32, PreparedDraw)>| painted.into_iter().map(|(_, d)| d);
        if placed.is_empty() && hidden.is_none() {
            self.painted.extend(painted_all(painted));
            return true;
        }
        let after: Vec<&[u32]> = placed.iter().map(|sprite| &*sprite.after).collect();
        let shadows = placed.iter().any(PlacedDraw::is_shadow);
        let rank = walk_ranks(self.placements.spans.len(), &after, shadows, hidden);
        let cut = world.zip(self.world.as_ref()).and_then(
            |((at, tagged), StreamedWorld { source, .. })| {
                // One past the sprites' steps for the hidden record, which the zip below drops.
                let steps = placed.len().saturating_add(1);
                let mut base_steps = vec![Vec::new(); steps];
                let mut decal_steps = vec![Vec::new(); steps];
                let cut = |whole, start, end| source.source().cut(whole, start, end);
                let base =
                    self.placements
                        .split(tagged.base, &rank, false, &mut base_steps, cut)?;
                let decals =
                    self.placements
                        .split(tagged.decals, &rank, true, &mut decal_steps, cut)?;
                Some((at, base, decals, base_steps.into_iter().zip(decal_steps)))
            },
        );
        let Some((at, base, decals, props)) = cut else {
            self.prepared
                .extend(placed.into_iter().map(|sprite| sprite.draw));
            self.painted.extend(painted_all(painted));
            return false;
        };
        let Some(world) = self.prepared.get_mut(at) else {
            self.prepared
                .extend(placed.into_iter().map(|sprite| sprite.draw));
            self.painted.extend(painted_all(painted));
            return false;
        };
        world.base = base;
        world.decals = decals;
        let target = world.target;
        self.place_steps(placed, target, props, actors, facing, painted);
        true
    }

    /// Moves actors and painted actors into [`Self::steps`] beside `placed` and `props`.
    fn place_steps(
        &mut self,
        placed: Vec<PlacedDraw<'_>>,
        target: Target,
        props: impl IntoIterator<Item = (Vec<GpuMeshSlice>, Vec<GpuMeshSlice>)>,
        actors: &[(usize, f32, Option<u32>)],
        facing: &[(usize, u32)],
        painted: Vec<(u32, PreparedDraw)>,
    ) {
        if placed.is_empty() {
            self.painted.extend(painted.into_iter().map(|(_, d)| d));
            return;
        }
        // Each actor goes after the last placed draw in walk order it follows.
        let step_after = |depth: f32, place: Option<u32>| {
            placed
                .iter()
                .rposition(|placed| placed.before_actor(depth, place))
        };
        let mut step_of: Vec<Option<usize>> = vec![None; self.prepared.len()];
        for &(index, depth, place) in actors {
            if let Some(slot) = step_of.get_mut(index) {
                *slot = step_after(depth, place);
            }
        }
        for &(index, prop) in facing {
            if let Some(slot) = step_of.get_mut(index) {
                *slot = placed
                    .iter()
                    .rposition(|placed| placed.facing_after.contains(&prop));
            }
        }
        let mut moved_painted: Vec<Vec<PreparedDraw>> = std::iter::repeat_with(Vec::new)
            .take(placed.len())
            .collect();
        for (place, draw) in painted {
            match step_after(0.0, Some(place)).and_then(|s| moved_painted.get_mut(s)) {
                Some(step) => step.push(draw),
                None => self.painted.push(draw),
            }
        }
        let mut moved: Vec<Vec<PreparedDraw>> = std::iter::repeat_with(Vec::new)
            .take(placed.len())
            .collect();
        let mut kept = Vec::with_capacity(self.prepared.len());
        for (draw, step) in self.prepared.drain(..).zip(step_of) {
            match step.and_then(|s| moved.get_mut(s)) {
                Some(step) => step.push(draw),
                None => kept.push(draw),
            }
        }
        self.prepared = kept;
        let moved = moved.into_iter().zip(moved_painted);
        for ((placed, (base, decals)), (actors, painted)) in
            placed.into_iter().zip(props).zip(moved)
        {
            let (shadow, sprites) = if placed.is_shadow() {
                (Some(placed.draw), Vec::new())
            } else {
                (None, vec![placed.draw])
            };
            self.steps.push(WalkStep {
                shadow,
                sprites,
                props: PreparedDraw {
                    target,
                    ground: Vec::new(),
                    base,
                    decals,
                    shadow: ShadowKind::None,
                    sea: false,
                    blackout: false,
                    body: false,
                    paint_runs: None,
                    caster_box: None,
                },
                actors,
                painted,
            });
        }
    }

    /// Whether actor `slot`'s shape `shape_id` decoded under `pose` is in `self.lit`,
    /// decoding it first if not.
    ///
    /// The slot's model is kept while a new decode keeps its shape, indices and nodes
    /// ([`LitLayout::refresh`]): a new pose then rewrites its vertices, and only when they
    /// changed. False, with the slot cleared, when the scene keeps no stream for the shape or
    /// it fails to decode; the actor then draws the shape uploaded at start-up.
    fn relight(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slot: usize,
        shape_id: u16,
        pose: Pose,
    ) -> bool {
        let Some(entry) = self.lit.get(slot) else {
            return false;
        };
        if entry
            .as_ref()
            .is_some_and(|lit| lit.layout.shape_id == shape_id && lit.pose == pose)
        {
            return true;
        }
        let decoded = self.decode(shape_id, pose);
        let Some(entry) = self.lit.get_mut(slot) else {
            return false;
        };
        let Some(decoded) = decoded else {
            *entry = None;
            return false;
        };
        let (shape, corners) = &*decoded;
        if let Some(lit) = entry.as_mut() {
            match lit.layout.refresh(shape_id, &shape.ir, corners) {
                Refresh::Keep => {
                    lit.pose = pose;
                    lit.take_gates(&shape.ir);
                    return true;
                }
                Refresh::Rewrite if lit.model.rewrite_vertices(queue, shape, corners) => {
                    lit.pose = pose;
                    lit.layout.vertices.clone_from(&shape.ir.vertices);
                    lit.layout.corners.clone_from(corners);
                    lit.take_gates(&shape.ir);
                    return true;
                }
                Refresh::Rewrite | Refresh::Upload => {}
            }
        }
        *entry = Some(LitShape::upload(
            device,
            queue,
            &self.corner_layout,
            shape_id,
            pose,
            (shape, corners),
        ));
        true
    }

    /// The near plane distance for a parity-look frame: `clip.near` unless part of a visible game
    /// actor lies in front of the eye, inside `clip`'s side planes, closer than `clip.near`
    /// (`research/playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane`).
    fn close_actor_near(
        &mut self,
        frame: &SceneFrame,
        eye: Vec3,
        places: Option<&[Option<u32>]>,
        clip: &EyeClip,
    ) -> f32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "EyeClip::near is stored from CameraController::near_clip (f32)"
        )]
        let base_near = clip.near as f32;
        let mut closest: Option<f64> = None;
        for (slot, actor) in frame.actors.iter().enumerate() {
            if actor.shadow_only
                || actor.culled
                || places.is_some_and(|p| p.get(slot).copied().flatten().is_none())
            {
                continue;
            }
            let Some(model) = self.shapes.get(&actor.shape_id) else {
                continue;
            };
            if model.authored {
                continue;
            }
            let to_model = Mat4::from_cols_array(&actor.world_matrix).inverse();
            if model.hidden_from(to_model.transform_point3(eye)) {
                continue;
            }
            let matrix = Mat4::from_cols_array(&eye_relative_matrix(eye, &actor.world_matrix));
            // The box is the rest pose's, so it says nothing of a turned part.
            if actor.bank == AngleBank::REST && !model.reaches_behind(clip, matrix) {
                continue;
            }
            let Some(decoded) = self.decode(actor.shape_id, (actor.light, actor.bank, false))
            else {
                continue;
            };
            let ir = &decoded.0.ir;
            if let Some(w) = closest_inside_near(clip, matrix, &ir.vertices, &ir.indices) {
                closest = Some(closest.map_or(w, |b| b.min(w)));
            }
        }
        close_near(base_near, closest)
    }

    /// Uploads into `self.cut` the model actor `slot` of the frame draws for this frame
    /// alone, where that differs from its shape: its vertices moved to `PLAYONE`'s
    /// whole-number corners ([`CameraController::whole_number_corners`], for the camera and
    /// lens of `whole`), and cut at `clip`'s planes where it reaches behind the eye
    /// (`crate::eye_clip::cut_actor`). `lit` says its shape is `self.lit`'s, and `matrix` takes
    /// its vertices to `clip`'s coordinates. Only a game's shape is redrawn.
    #[expect(clippy::too_many_arguments, reason = "one actor's draw")]
    fn redraw_actor(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slot: usize,
        actor: &stunt_core::scene::ActorDraw,
        lit: bool,
        blur: bool,
        (clip, matrix): (&EyeClip, Mat4),
        whole: Option<(&CameraController, u16)>,
    ) {
        let model = if lit {
            self.lit
                .get(slot)
                .and_then(Option::as_ref)
                .map(|l| &l.model)
        } else {
            self.shapes.get(&actor.shape_id)
        };
        let Some(model) = model.filter(|m| !m.authored) else {
            return;
        };
        let behind = model.reaches_behind(clip, matrix);
        let coarse = whole.filter(|(controller, _)| {
            controller
                .register_unit(&actor.world_matrix, model.register_tape.scale_index)
                .1
        });
        if !behind && coarse.is_none() {
            return;
        }
        // Only a game's shape has a decode record.
        let Some(ir) = self
            .relit
            .decode(actor.shape_id, actor.light, actor.bank)
            .filter(|ir| ir.decode().is_some())
        else {
            return;
        };
        let corners = coarse.and_then(|(controller, lens)| {
            controller.whole_number_corners(
                lens,
                &actor.world_matrix,
                actor.rotation,
                &ir.register_tape,
            )
        });
        let mut moved;
        let ir = match &corners {
            Some(corners) => {
                moved = ir;
                place_corners(&mut moved, corners);
                &moved
            }
            None => &ir,
        };
        let mut shape = walked(ir);
        if blur && let Some(rotors) = &mut self.rotors {
            for spinner in rotors
                .posed(&self.relit, actor.shape_id, actor.light, actor.bank)
                .iter()
            {
                leave_out(&mut shape.ir.indices, &spinner.triangles);
            }
        }
        // A moved corner can lie behind the eye where the shape's box does not.
        let on = (behind || corners.is_some())
            .then(|| cut_actor(&mut shape, clip, matrix))
            .flatten();
        let outlined = match on {
            Some(on) => outlined_cut(&shape.ir, &shape.word, self.look, &on),
            None if corners.is_some() => {
                crate::outline::outlined_with_words(&shape.ir, &shape.word, self.look)
            }
            None => return,
        };
        let Some(entry) = self.cut.get_mut(slot) else {
            return;
        };
        *entry = Some(
            GpuModel::from_outlined(device, queue, &outlined).with_corners(
                device,
                &self.corner_layout,
                &shape.corners,
            ),
        );
    }

    /// Shape `shape_id` decoded under `pose` and outlined, from [`Self::decodes`] when it holds
    /// the pair; `None` when the scene keeps no stream for the shape or it fails to decode.
    fn decode(&mut self, shape_id: u16, pose: Pose) -> Option<Rc<LitDecode>> {
        // Our wheels turn every frame on a moving vehicle, so their outline is turned from the
        // one at rest, not built again (#3684). Not kept: an angle seldom comes back in time.
        // The rest outline is looked up under one light, since ours carry none and an actor's
        // light turns with it.
        let (_, bank, blur) = pose;
        if bank.word(ROLL_OPERAND) != 0
            && self.shapes.get(&shape_id).is_some_and(|m| m.authored)
            && let Some(rest) = self.decode(
                shape_id,
                (self.relit.light(), bank.with(ROLL_OPERAND, 0), blur),
            )
            && rest.1.is_empty()
            && let Some(outline) = turned(&rest.0, bank)
        {
            return Some(Rc::new((outline, Vec::new())));
        }
        if self.decodes.len() >= DECODE_CACHE_MAX && !self.decodes.contains_key(&(shape_id, pose)) {
            self.decodes.clear();
        }
        let spinners = self
            .rotors
            .as_mut()
            .filter(|_| pose.2)
            .map(|rotors| rotors.posed(&self.relit, shape_id, pose.0, pose.1));
        let (relit, look) = (&self.relit, self.look);
        self.decodes
            .entry((shape_id, pose))
            .or_insert_with(|| {
                relit.decode(shape_id, pose.0, pose.1).map(|ir| {
                    let Some(spinners) = &spinners else {
                        return Rc::new(outlined_shape(&ir, look));
                    };
                    // The Gouraud walk lays each polygon's fan down again in place, so the
                    // spinners leave its fans afterwards.
                    let mut w = walked(&ir);
                    for spinner in spinners.iter() {
                        leave_out(&mut w.ir.indices, &spinner.triangles);
                    }
                    Rc::new((
                        crate::outline::outlined_with_words(&w.ir, &w.word, look),
                        w.corners,
                    ))
                })
            })
            .clone()
    }

    /// Queues a draw's uniform for `target` and returns its [`PreparedDraw`] without queueing it.
    fn stage(
        &mut self,
        target: impl FnOnce(usize) -> Target,
        uniform: &ModelUniform,
        (base, decals): (Vec<GpuMeshSlice>, Vec<GpuMeshSlice>),
    ) -> PreparedDraw {
        let index = self.uniforms.push(uniform);
        let [_, shadow, ..] = uniform.layer;
        PreparedDraw {
            target: target(index),
            ground: Vec::new(),
            base,
            decals,
            shadow: if shadow != 0 {
                ShadowKind::Soft
            } else {
                ShadowKind::None
            },
            sea: false,
            blackout: false,
            body: false,
            paint_runs: None,
            caster_box: None,
        }
    }

    /// Paints `slices`, flat ground of `draw`, each over what is there, then its outline.
    fn paint_ground(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        draw: &PreparedDraw,
        slices: &[GpuMeshSlice],
        edge_instances: u32,
    ) {
        if slices.is_empty() {
            return;
        }
        let Some((model, bind_group, offset)) = self.resolve_ground(draw.target) else {
            return;
        };
        rpass.set_bind_group(2, bind_group, &[offset]);
        rpass.set_bind_group(3, model.corner_group(&pipelines.no_gouraud), &[]);
        for slice in slices {
            let slices = std::slice::from_ref(slice);
            rpass.set_pipeline(&pipelines.ground_pipeline);
            model.draw_slices(rpass, slices);
            if slice.edge_count == 0 {
                continue;
            }
            if let (Drawable::Ground(cache), Some(quads)) = (model, &pipelines.ground_quads) {
                rpass.set_pipeline(&quads.colour);
                cache.draw_edge_quads(rpass, slices);
                rpass.set_bind_group(3, &pipelines.no_gouraud, &[]);
            } else {
                rpass.set_pipeline(&pipelines.ground_edge_pipeline);
                model.draw_edges(rpass, slices, edge_instances);
            }
        }
    }

    /// The depth of the outlines of `slices`, flat ground of `draw`.
    fn outline_ground_depth(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        draw: &PreparedDraw,
        slices: &[GpuMeshSlice],
        edge_instances: u32,
    ) {
        let Some((model, bind_group, offset)) = self.resolve_ground(draw.target) else {
            return;
        };
        rpass.set_bind_group(2, bind_group, &[offset]);
        rpass.set_bind_group(3, model.corner_group(&pipelines.no_gouraud), &[]);
        if let (Drawable::Ground(cache), Some(quads)) = (model, &pipelines.ground_quads) {
            rpass.set_pipeline(&quads.depth);
            cache.draw_edge_quads(rpass, slices);
            rpass.set_bind_group(3, &pipelines.no_gouraud, &[]);
        } else if let Some(depth) = &pipelines.ground_edge_depth_pipeline {
            rpass.set_pipeline(depth);
            model.draw_edges(rpass, slices, edge_instances);
        }
    }

    /// Encodes the draws chosen by the last [`Self::prepare`] into `rpass`, the world's outlines
    /// in `edge_instances` brush stamps (`camera::edge_brush_instances` of the view's width),
    /// save those drawn as quads.
    ///
    /// The pass must target the formats `pipelines` was built for.
    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        camera_resources: &CameraGpuResources,
        palette: &PaletteLut,
        edge_instances: u32,
    ) {
        rpass.set_bind_group(0, &camera_resources.bind_group, &[]);
        rpass.set_bind_group(1, &palette.bind_group, &[]);
        rpass.set_bind_group(3, &pipelines.no_gouraud, &[]);

        // The world's flat ground first, each slice over what is there, then its outline:
        // a run of lines that follows is a slice of its own, so no outline covers it. A
        // placement's replacement paints its flat faces where the walk painted the placement's,
        // a view-facing prop's after them all, an order chosen here so that they show over it.
        let world = self
            .prepared
            .iter()
            .find(|draw| matches!(draw.target, Target::World { .. }));
        let stand_in = self
            .prepared
            .iter()
            .find(|draw| matches!(draw.target, Target::Shape { .. }) && !draw.ground.is_empty());
        let (under, over) = world.map_or((&[][..], &[][..]), |world| {
            world
                .ground
                .split_at(self.stand_in_at.min(world.ground.len()))
        });
        let runs = [
            world.map(|draw| (draw, under)),
            stand_in.map(|draw| (draw, draw.ground.as_slice())),
            world.map(|draw| (draw, over)),
        ];
        if pipelines.ground_edge_depth_pipeline.is_some() {
            for (draw, slices) in runs.into_iter().flatten() {
                self.outline_ground_depth(rpass, pipelines, draw, slices, edge_instances);
            }
        }
        for (draw, slices) in runs.into_iter().flatten() {
            self.paint_ground(rpass, pipelines, draw, slices, edge_instances);
        }

        // The sky, only where the ground and its outlines left the depth clear, so it is not
        // shaded under them. It must precede every draw that writes no depth, or it would paint
        // over that draw.
        rpass.set_bind_group(0, &camera_resources.bind_group, &[]);
        rpass.set_bind_group(1, &palette.bind_group, &[]);
        rpass.set_pipeline(&pipelines.sky_pipeline);
        rpass.draw(0..3, 0..1);
        // The modern look's painted actors, depth only, before anything tests against them.
        if pipelines.actor_order.is_some() {
            for draw in self.painted_draws() {
                self.encode_painted_lay(rpass, pipelines, draw);
            }
        }
        // Nothing drawn before a giant shadow shows through it, so what the walk gives no place
        // waits for the last one.
        let last_shadow = self.steps.iter().rposition(|step| step.shadow.is_some());
        let sprites_wait = self.painting || last_shadow.is_some();
        // The modern look draws its unplaced sprites last, blended (`Self::draw_modern_sprites`).
        let modern_sprites = self.atlas.as_ref().zip(pipelines.sprites.as_ref());
        for decal_pass in [false, true] {
            if decal_pass {
                self.draw_decal_depth(rpass, pipelines, &self.prepared);
            }
            for draw in &self.prepared {
                // Where actors are painted, the unplaced sprites wait for their depth.
                if (modern_sprites.is_some() || sprites_wait)
                    && matches!(draw.target, Target::Image { .. })
                {
                    continue;
                }
                let base = if matches!(draw.target, Target::World { .. }) {
                    &pipelines.terrain_pipeline
                } else {
                    &pipelines.base_pipeline
                };
                let instanced = matches!(draw.target, Target::World { .. })
                    .then(|| self.instanced(WORLD_BATCH))
                    .flatten();
                self.encode(
                    rpass,
                    pipelines,
                    draw,
                    decal_pass,
                    base,
                    edge_instances,
                    instanced,
                );
            }
        }
        // The explosions' spheres, opaque in true depth, before what the walk places: a prop,
        // actor or unplaced sprite behind one is hidden, a nearer one drawn over it; a placed
        // sprite skips the depth test and draws over it wherever it stands.
        let particles = self.particles.as_ref().zip(pipelines.particles.as_ref());
        let draw_blasts = |rpass: &mut wgpu::RenderPass<'_>| {
            if let Some((particles, pipelines)) = particles {
                particles.draw_spheres(rpass, pipelines);
                // `Sparks::under_sprites`: the sparks here, so a placed sprite and a nearer prop,
                // actor or unplaced sprite cover them; the sparks write no depth, so one behind
                // does too.
                if particles.sparks_under_sprites() {
                    particles.draw_sparks(rpass, pipelines);
                }
            }
        };
        if last_shadow.is_none() {
            draw_blasts(rpass);
        }
        // The painted actors, each over the last whatever their depths, and each placed
        // sprite at its place among them: over everything drawn so far, then the props the
        // scenery walk draws after it and its actors, depth-tested against the world.
        for draw in &self.painted {
            self.encode_painted_colour(rpass, pipelines, draw, true);
        }
        for (at, step) in self.steps.iter().enumerate() {
            if let (Some(shadow), Some(pipeline)) = (&step.shadow, &pipelines.giant_shadow_pipeline)
                && let Some((model, bind_group, offset)) = self.resolve(shadow.target)
            {
                rpass.set_pipeline(pipeline);
                rpass.set_bind_group(2, bind_group, &[offset]);
                rpass.set_bind_group(3, model.corner_group(&pipelines.no_gouraud), &[]);
                model.draw_slices(rpass, &shadow.decals);
            }
            if last_shadow == Some(at) {
                draw_blasts(rpass);
            }
            if let Some((atlas, sprites)) = modern_sprites {
                self.draw_modern_sprites(rpass, &step.sprites, &sprites.placed, atlas);
            } else {
                for sprite in &step.sprites {
                    self.encode(
                        rpass,
                        pipelines,
                        sprite,
                        false,
                        &pipelines.sprite_pipeline,
                        edge_instances,
                        None,
                    );
                }
            }
            // The props after a giant shadow may include terrain.
            let props_pipeline = if has_shadow(&self.steps) {
                &pipelines.terrain_pipeline
            } else {
                &pipelines.base_pipeline
            };
            let instanced = self.instanced(step_batch(at));
            for decal_pass in [false, true] {
                if decal_pass {
                    let draws = std::iter::once(&step.props).chain(&step.actors);
                    self.draw_decal_depth(rpass, pipelines, draws);
                }
                let actors = step
                    .actors
                    .iter()
                    .map(|d| (d, &pipelines.base_pipeline, None));
                let props = std::iter::once((&step.props, props_pipeline, instanced));
                for (draw, base, instanced) in props.chain(actors) {
                    self.encode(
                        rpass,
                        pipelines,
                        draw,
                        decal_pass,
                        base,
                        edge_instances,
                        instanced,
                    );
                }
            }
            for draw in &step.painted {
                self.encode_painted_colour(rpass, pipelines, draw, true);
            }
        }
        // Their depths only now, so none hid a later one.
        for draw in self.painted_draws() {
            self.encode_painted_depth(rpass, pipelines, draw);
        }
        // Without the atlas's blended sprites, the unplaced ones the first loop left out.
        if sprites_wait && modern_sprites.is_none() {
            for decal_pass in [false, true] {
                for draw in self.unplaced_sprites() {
                    self.encode(
                        rpass,
                        pipelines,
                        draw,
                        decal_pass,
                        &pipelines.base_pipeline,
                        edge_instances,
                        None,
                    );
                }
            }
        }
        if let Some((atlas, sprites)) = modern_sprites {
            self.draw_modern_sprites(rpass, self.unplaced_sprites(), &sprites.unplaced, atlas);
        }
        // The smoke columns' discs after everything opaque: blended from the farthest,
        // depth-tested, writing no depth.
        if let Some((particles, pipelines)) = particles {
            rpass.set_bind_group(0, &camera_resources.bind_group, &[]);
            rpass.set_bind_group(1, &palette.bind_group, &[]);
            particles.draw_smoke_cards(rpass, pipelines.smoke_cards.as_ref());
            particles.draw_rotors(rpass, pipelines);
        }
        // Otherwise the sparks last: blended, depth-tested, writing no depth.
        if let Some((particles, pipelines)) = particles
            && !particles.sparks_under_sprites()
        {
            rpass.set_bind_group(0, &camera_resources.bind_group, &[]);
            rpass.set_bind_group(1, &palette.bind_group, &[]);
            particles.draw_sparks(rpass, pipelines);
        }
    }

    /// The painted actors in the order they are painted: [`Self::painted`], then each step's.
    fn painted_draws(&self) -> impl Iterator<Item = &PreparedDraw> {
        self.painted
            .iter()
            .chain(self.steps.iter().flat_map(|step| &step.painted))
    }

    /// The sprites [`Self::prepared`] holds: those the scenery walk does not place.
    fn unplaced_sprites(&self) -> impl Iterator<Item = &PreparedDraw> {
        self.prepared
            .iter()
            .filter(|draw| matches!(draw.target, Target::Image { .. }))
    }

    /// Encodes `sprites` in order through `pipeline`, one of the modern look's sprite pipelines,
    /// with `atlas`'s group at `@group(3)`; the next draw sets its own `@group(3)` again.
    fn draw_modern_sprites<'d>(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        sprites: impl IntoIterator<Item = &'d PreparedDraw>,
        pipeline: &wgpu::RenderPipeline,
        atlas: &SpriteAtlas,
    ) {
        rpass.set_pipeline(pipeline);
        rpass.set_bind_group(3, &atlas.bind_group, &[]);
        for sprite in sprites {
            self.encode_slices(rpass, sprite, &sprite.base);
        }
    }

    /// Under cel shading, writes the depth of actors' decals, and of a replaced prop's stand-in's,
    /// at the decals (the colour passes write it only behind them), for the post chain to
    /// outline, and the smoke and dust discs' cover into `target`'s ink mask; otherwise does
    /// nothing.
    /// Run after every pass that reads the main pass's depth, so only the ink lines see it.
    pub(crate) fn encode_ink_depth(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipelines: &RenderPipelines,
        target: &ShadowTarget<'_>,
        camera_resources: &CameraGpuResources,
        palette: &PaletteLut,
    ) {
        let Some(pipeline) = &pipelines.ink_depth else {
            return;
        };
        // First, while the depth is still the one the discs were tested against.
        debug_assert!(target.ink_mask.is_some(), "cel ink without its mask");
        if let Some(mask) = target.ink_mask {
            let mut rpass = target.begin(encoder, "stunt_ink_mask_pass", mask, true, true);
            if let Some(particles) = &self.particles
                && let Some(cards) = &pipelines.particles
            {
                rpass.set_bind_group(0, &camera_resources.bind_group, &[]);
                rpass.set_bind_group(1, &palette.bind_group, &[]);
                particles.draw_smoke_cards(&mut rpass, cards.smoke_cover.as_ref());
            }
        }
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stunt_ink_depth_pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: target.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let [x, y, width, height] = target.viewport;
        rpass.set_viewport(x, y, width, height, 0.0, 1.0);
        let [x, y, width, height] = target.scissor;
        rpass.set_scissor_rect(x, y, width, height);
        rpass.set_pipeline(pipeline);
        rpass.set_bind_group(0, &camera_resources.bind_group, &[]);
        rpass.set_bind_group(1, &palette.bind_group, &[]);
        // Painted actors are left out: their lay pass wrote their decals' depth, and a hidden
        // one's decals must not overwrite it.
        let actors = self.steps.iter().flat_map(|step| &step.actors);
        for draw in self.prepared.iter().chain(actors) {
            if draw.shadow.is_shadow()
                || draw.sea
                || matches!(draw.target, Target::World { .. } | Target::Image { .. })
            {
                continue;
            }
            let Some((model, bind_group, offset)) = self.resolve(draw.target) else {
                continue;
            };
            rpass.set_bind_group(2, bind_group, &[offset]);
            rpass.set_bind_group(3, model.corner_group(&pipelines.no_gouraud), &[]);
            model.draw_slices(&mut rpass, &draw.decals);
        }
    }

    /// Whether the last [`Self::prepare`] queued a soft ground shadow with anything to draw.
    pub(crate) fn has_shadows(&self) -> bool {
        self.prepared
            .iter()
            .any(|draw| draw.shadow == ShadowKind::Soft && !draw.decals.is_empty())
    }

    /// Whether the last preparation queued a blackout draw with anything to draw.
    pub(crate) fn has_blackouts(&self) -> bool {
        self.prepared
            .iter()
            .chain(self.painted_draws())
            .chain(self.steps.iter().filter_map(|step| step.shadow.as_ref()))
            .any(|draw| {
                (draw.blackout || draw.shadow == ShadowKind::Blackout)
                    && (!draw.base.is_empty() || !draw.decals.is_empty())
            })
    }

    /// Encodes the modern look's shadow mask (`renderer::shadow`) into `rpass`, whose depth
    /// attachment holds the main pass's depth: every ground shadow through `shadows.mask` (what
    /// shows) and `shadows.footprint` (all of it), the pixels of every actor that casts one
    /// through `shadows.body`, then no shadow showing where a walk step's placed sprites, prop
    /// decals or actors that cast none cover them (the painted actors that cast none too), and the step's casters through `shadows.body`. The outlines the main pass
    /// strokes over a shadow are not taken out, so a shadow still darkens them.
    /// With the modern look's textured sprites (`sprites`), a sprite clears the shadow only where
    /// its cel shows, and the unplaced sprites, which write no depth, clear it last; `box_group`
    /// is the mask passes' `@group(3)`, set again after a sprite's. At night the alpha channel
    /// holds the visible blackout coverage for the lamps, which the props drawn over a giant shadow
    /// clear, the instanced ones through `twins`.
    #[expect(
        clippy::too_many_arguments,
        reason = "the pass, its pipelines and what this frame's mask holds"
    )]
    pub(crate) fn draw_shadow_mask(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        shadows: &ShadowPipelines,
        sprites: Option<&SpritePipelines>,
        twins: Option<&InstancedPipelines>,
        box_group: &wgpu::BindGroup,
        soft_shadows: bool,
        blackouts: bool,
    ) {
        let modern_sprites = self.atlas.as_ref().zip(sprites);
        for (enabled, pipeline, kind) in [
            (soft_shadows, &shadows.mask, ShadowKind::Soft),
            (soft_shadows, &shadows.footprint, ShadowKind::Soft),
            (blackouts, &shadows.blackout, ShadowKind::Blackout),
        ] {
            if !enabled {
                continue;
            }
            rpass.set_pipeline(pipeline);
            for draw in self.prepared.iter().filter(|draw| draw.shadow == kind) {
                self.encode_slices(rpass, draw, &draw.decals);
            }
        }
        if blackouts {
            rpass.set_pipeline(&shadows.backdrop);
            for draw in self
                .prepared
                .iter()
                .filter(|draw| draw.blackout && draw.shadow == ShadowKind::None)
            {
                self.encode_slices(rpass, draw, &draw.base);
                self.encode_slices(rpass, draw, &draw.decals);
            }
        }
        rpass.set_pipeline(&shadows.decal_clear);
        for draw in self.painted.iter().filter(|draw| !draw.body) {
            self.encode_slices(rpass, draw, &draw.base);
            self.encode_slices(rpass, draw, &draw.decals);
        }
        rpass.set_pipeline(&shadows.body);
        for draw in self
            .prepared
            .iter()
            .chain(&self.painted)
            .filter(|draw| draw.body)
        {
            self.encode_slices(rpass, draw, &draw.base);
            self.encode_slices(rpass, draw, &draw.decals);
        }
        if blackouts {
            self.paint_lamp_cover(rpass, shadows, &self.painted);
        }
        let mut covered = false;
        for (at, step) in self.steps.iter().enumerate() {
            if blackouts && let Some(shadow) = &step.shadow {
                covered = true;
                rpass.set_pipeline(&shadows.giant);
                self.encode_slices(rpass, shadow, &shadow.decals);
            }
            if covered {
                // The props drawn over a giant shadow take the lamps again.
                rpass.set_pipeline(&shadows.backdrop);
                self.encode_slices(rpass, &step.props, &step.props.base);
                if let Some(((instanced, batch), twins)) = self.instanced(step_batch(at)).zip(twins)
                    && let Some((_, bind_group, offset)) = self.resolve(step.props.target)
                {
                    rpass.set_pipeline(&twins.cover_clear);
                    rpass.set_bind_group(2, bind_group, &[offset]);
                    instanced.draw_fills(rpass, Some(batch));
                    rpass.set_bind_group(3, box_group, &[]);
                }
            }
            if let Some((atlas, sprites)) = modern_sprites {
                self.draw_modern_sprites(rpass, &step.sprites, &sprites.clear_placed, atlas);
                rpass.set_bind_group(3, box_group, &[]);
            } else {
                rpass.set_pipeline(&shadows.sprite_clear);
                for sprite in &step.sprites {
                    self.encode_slices(rpass, sprite, &sprite.base);
                }
            }
            rpass.set_pipeline(&shadows.decal_clear);
            self.encode_slices(rpass, &step.props, &step.props.decals);
            for body in [false, true] {
                rpass.set_pipeline(if body {
                    &shadows.body
                } else {
                    &shadows.decal_clear
                });
                let casters = step.actors.iter().chain(&step.painted);
                for draw in casters.filter(|draw| draw.body == body) {
                    self.encode_slices(rpass, draw, &draw.base);
                    self.encode_slices(rpass, draw, &draw.decals);
                }
            }
            if blackouts {
                self.paint_lamp_cover(rpass, shadows, &step.painted);
            }
        }
        if let Some((atlas, sprites)) = modern_sprites {
            self.draw_modern_sprites(
                rpass,
                self.unplaced_sprites(),
                &sprites.clear_unplaced,
                atlas,
            );
        }
    }

    /// Replays the painted actors' lamp coverage in the same order as their colour.
    fn paint_lamp_cover(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        shadows: &ShadowPipelines,
        painted: &[PreparedDraw],
    ) {
        rpass.set_pipeline(&shadows.painted_cover);
        for draw in painted {
            self.encode_slices(rpass, draw, &draw.base);
            self.encode_slices(rpass, draw, &draw.decals);
        }
    }

    /// Encodes the modern look's sun shadow casters into `rpass`, the sun map's depth pass
    /// (`--sun-shadows`) of map `map`, through `pipelines` with `sun_bind_group` at `@group(0)`:
    /// the base and decal slices the last [`Self::prepare`] chose, the world's (culled to the
    /// view), the props' and the actors', and the instanced props the map touches; no ground
    /// shadow or sprite.
    pub(crate) fn draw_sun_depth(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &SunDepthPipelines,
        sun_bind_group: &wgpu::BindGroup,
        map: usize,
        sun_clip: Mat4,
    ) {
        rpass.set_pipeline(&pipelines.streamed);
        rpass.set_bind_group(0, sun_bind_group, &[]);
        let casts = |draw: &&PreparedDraw| {
            !draw.shadow.is_shadow()
                && !draw.sea
                && !matches!(draw.target, Target::Image { .. })
                && draw
                    .caster_box
                    .is_none_or(|(matrix, bounds)| frustum_keeps(sun_clip * matrix, bounds))
        };
        for draw in self.prepared.iter().chain(&self.painted).filter(casts) {
            self.encode_slices(rpass, draw, &draw.base);
            self.encode_slices(rpass, draw, &draw.decals);
        }
        for step in &self.steps {
            for draw in std::iter::once(&step.props)
                .chain(&step.actors)
                .chain(&step.painted)
                .filter(casts)
            {
                self.encode_slices(rpass, draw, &draw.base);
                self.encode_slices(rpass, draw, &draw.decals);
            }
        }
        // The instanced props, placed by the world draw's model uniform.
        let world = self
            .prepared
            .iter()
            .find(|draw| matches!(draw.target, Target::World { .. }))
            .and_then(|draw| self.resolve(draw.target));
        if let (Some(instanced), Some(pipeline), Some((_, bind_group, offset))) =
            (self.instances(), &pipelines.instanced, world)
        {
            rpass.set_pipeline(pipeline);
            rpass.set_bind_group(2, bind_group, &[offset]);
            instanced.draw_casters(rpass, map);
        }
    }

    /// Encodes the depth and facet normals of the opaque scene into `rpass` for the modern
    /// look's ambient occlusion: the flat ground, then the base and decal slices of the world,
    /// the props and the actors, and the instanced props; no ground shadow or sprite. `rpass`
    /// holds the camera's bind group of stand-ins.
    pub(crate) fn draw_occlusion_depth(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &OcclusionPipelines,
        scene: &RenderPipelines,
        palette: &PaletteLut,
    ) {
        rpass.set_bind_group(1, &palette.bind_group, &[]);
        rpass.set_bind_group(3, &scene.no_gouraud, &[]);
        let steps = || {
            self.steps
                .iter()
                .flat_map(|step| std::iter::once(&step.props).chain(&step.actors))
        };
        let solid = |draw: &&PreparedDraw| {
            !draw.shadow.is_shadow() && !draw.sea && !matches!(draw.target, Target::Image { .. })
        };
        rpass.set_pipeline(&pipelines.ground);
        for draw in self.prepared.iter().filter(solid) {
            self.encode_ground(rpass, draw);
        }
        // The painted actors over the ground and each other, as the main pass lays them.
        for draw in self.painted_draws().filter(|draw| !draw.sea) {
            self.draw_painted_whole(rpass, scene, draw);
        }
        rpass.set_bind_group(3, &scene.no_gouraud, &[]);
        rpass.set_pipeline(&pipelines.streamed);
        for draw in self.prepared.iter().chain(steps()).filter(solid) {
            self.encode_slices(rpass, draw, &draw.base);
            self.encode_slices(rpass, draw, &draw.decals);
        }
        // The instanced props, placed by the world draw's model uniform.
        let world = self
            .prepared
            .iter()
            .find(|draw| matches!(draw.target, Target::World { .. }))
            .and_then(|draw| self.resolve(draw.target));
        if let (Some(instanced), Some(pipeline), Some((_, bind_group, offset))) =
            (self.instances(), &pipelines.instanced, world)
        {
            rpass.set_pipeline(pipeline);
            rpass.set_bind_group(2, bind_group, &[offset]);
            instanced.draw_fills(rpass, None);
        }
    }

    /// Encodes the modern look's lamp glow (`renderer::lamps`) into `rpass` through `pipeline`,
    /// with `glow_group` at `@group(3)`: every slice the main pass drew that may hold an `OP_DOT`
    /// lamp, the world's ground, base and decal slices and the props' and actors'; no ground
    /// shadow or sprite, which hold none. With `world_only`, the world's slices alone: no actor's.
    pub(crate) fn draw_lamp_glow(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipeline: &wgpu::RenderPipeline,
        glow_group: &wgpu::BindGroup,
        camera_resources: &CameraGpuResources,
        palette: &PaletteLut,
        world_only: bool,
    ) {
        rpass.set_pipeline(pipeline);
        rpass.set_bind_group(0, &camera_resources.bind_group, &[]);
        rpass.set_bind_group(1, &palette.bind_group, &[]);
        rpass.set_bind_group(3, glow_group, &[]);
        let glows = |draw: &&PreparedDraw| {
            !draw.shadow.is_shadow()
                && match draw.target {
                    Target::World { .. } => true,
                    Target::Shape { .. } | Target::Lit { .. } | Target::Cut { .. } => !world_only,
                    Target::Image { .. } => false,
                }
        };
        let steps = self.steps.iter().flat_map(|step| {
            std::iter::once(&step.props)
                .chain(&step.actors)
                .chain(&step.painted)
        });
        let draws = self.prepared.iter().chain(&self.painted).chain(steps);
        for draw in draws.filter(glows) {
            self.encode_ground(rpass, draw);
            for meshes in [&draw.base, &draw.decals] {
                self.encode_slices(rpass, draw, meshes);
            }
        }
    }

    /// Encodes `draw`'s flat ground through the pipeline `rpass` has set.
    fn encode_ground(&self, rpass: &mut wgpu::RenderPass<'_>, draw: &PreparedDraw) {
        if draw.ground.is_empty() {
            return;
        }
        let Some((model, bind_group, offset)) = self.resolve_ground(draw.target) else {
            return;
        };
        rpass.set_bind_group(2, bind_group, &[offset]);
        model.draw_slices(rpass, &draw.ground);
    }

    /// Encodes `meshes` of `draw` through the pipeline `rpass` has set.
    fn encode_slices(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw: &PreparedDraw,
        meshes: &[GpuMeshSlice],
    ) {
        if meshes.is_empty() {
            return;
        }
        let Some((model, bind_group, offset)) = self.resolve(draw.target) else {
            return;
        };
        rpass.set_bind_group(2, bind_group, &[offset]);
        model.draw_slices(rpass, meshes);
    }

    /// The frame's instanced props of `batch` ([`WORLD_BATCH`], [`step_batch`]), with their
    /// pipelines' draws still to make; `None` when it has none.
    fn instanced(&self, batch: u32) -> Option<(&WorldInstances, u32)> {
        self.instances()
            .filter(|instanced| instanced.holds(batch))
            .map(|instanced| (instanced, batch))
    }

    /// The frame's instanced props of every batch; `None` when it has none.
    fn instances(&self) -> Option<&WorldInstances> {
        self.world
            .as_ref()?
            .instanced
            .as_ref()
            .filter(|instanced| !instanced.is_empty())
    }

    /// What the world's streamed slices draw from: the stream's buffer.
    fn world_drawable(&self) -> Option<Drawable<'_>> {
        self.world
            .as_ref()
            .map(|world| Drawable::Stream(&world.buffers))
    }

    /// [`Self::resolve`] for `target`'s flat ground, which the world's may draw from the
    /// ground cache instead of the stream.
    fn resolve_ground(&self, target: Target) -> Option<(Drawable<'_>, &wgpu::BindGroup, u32)> {
        let (model, bind_group, offset) = self.resolve(target)?;
        let cache = self
            .world
            .as_ref()
            .filter(|world| matches!(target, Target::World { .. }) && world.ground_cached)
            .and_then(|world| world.ground.as_ref());
        Some((cache.map_or(model, Drawable::Ground), bind_group, offset))
    }

    /// The geometry, bind group and dynamic offset `target` draws through; `None` when the
    /// model or the uniform is missing.
    fn resolve(&self, target: Target) -> Option<(Drawable<'_>, &wgpu::BindGroup, u32)> {
        let (model, uniform) = match target {
            Target::World { uniform } => (self.world_drawable()?, uniform),
            Target::Shape { shape_id, uniform } => {
                (Drawable::Model(self.shapes.get(&shape_id)?), uniform)
            }
            Target::Lit { actor, uniform } => (
                Drawable::Model(&self.lit.get(actor)?.as_ref()?.model),
                uniform,
            ),
            Target::Cut { actor, uniform } => {
                (Drawable::Model(self.cut.get(actor)?.as_ref()?), uniform)
            }
            Target::Image { image_id, uniform } => {
                (Drawable::Model(self.images.get(&image_id)?), uniform)
            }
        };
        let (bind_group, offset) = self.uniforms.binding(uniform)?;
        Some((model, bind_group, offset))
    }

    /// Writes the depth of the decals of `draws` behind them, ahead of their decal pass
    /// ([`RenderPipelines::decal_depth_pipeline`]). A ground shadow hides nothing, and a painted
    /// actor writes its own depth ([`Self::encode_painted_depth`]).
    fn draw_decal_depth<'d>(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        draws: impl IntoIterator<Item = &'d PreparedDraw>,
    ) {
        for draw in draws {
            if draw.shadow.is_shadow() || draw.paint_runs.is_some() || draw.decals.is_empty() {
                continue;
            }
            let Some((model, bind_group, offset)) = self.resolve(draw.target) else {
                continue;
            };
            rpass.set_pipeline(&pipelines.decal_depth_pipeline);
            rpass.set_bind_group(2, bind_group, &[offset]);
            rpass.set_bind_group(3, model.corner_group(&pipelines.no_gouraud), &[]);
            model.draw_slices(rpass, &draw.decals);
        }
    }

    /// Encodes a painted actor's runs in painted order, writing no depth, so each covers
    /// what is drawn before it; `in_walk`, over the ground plane too
    /// (docs/adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md).
    /// The modern look repaints over the depth its lay wrote, and reads no `in_walk`.
    fn encode_painted_colour(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        draw: &PreparedDraw,
        in_walk: bool,
    ) {
        if let Some(order) = &pipelines.actor_order {
            rpass.set_pipeline(&order.repaint);
            self.draw_painted_whole(rpass, pipelines, draw);
            return;
        }
        let (Some(paint), Some(runs)) = (pipelines.actor_paint.as_ref(), &draw.paint_runs) else {
            return;
        };
        if !self.bind_painted(rpass, pipelines, draw) {
            return;
        }
        for run in runs {
            rpass.set_pipeline(match (run.decal, in_walk) {
                (false, false) => &paint.paint,
                (false, true) => &paint.walk,
                (true, false) => &pipelines.decal_pipeline,
                (true, true) => &paint.walk_decal,
            });
            rpass.draw_indexed(run.indices.clone(), 0, 0..1);
        }
    }

    /// Encodes a painted actor's base and decal slices depth only, so later objects test
    /// against it
    /// (docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md).
    fn encode_painted_depth(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        draw: &PreparedDraw,
    ) {
        let (Some(paint), Some(runs)) = (pipelines.actor_paint.as_ref(), &draw.paint_runs) else {
            return;
        };
        // Its decals' depth too: a decal whose base is gated off or culled still covers what
        // lies behind it, as the `traintnl` 1189 houses show (ADR 0066). The depth test makes
        // the order irrelevant (#1789).
        if !runs.is_empty() {
            rpass.set_pipeline(&paint.depth);
            self.draw_painted_whole(rpass, pipelines, draw);
        }
    }

    /// Writes a painted actor's depth over whatever is there
    /// ([`crate::pipeline::ActorOrderPipelines::lay`]).
    fn encode_painted_lay(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        draw: &PreparedDraw,
    ) {
        if let Some(order) = &pipelines.actor_order {
            rpass.set_pipeline(if draw.sea { &order.sea_lay } else { &order.lay });
            self.draw_painted_whole(rpass, pipelines, draw);
        }
    }

    /// Draws a painted actor's runs, which hold every visible base and decal triangle one
    /// after another, in one draw through the pipeline `rpass` has set; sets its `@group(3)`.
    fn draw_painted_whole(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        draw: &PreparedDraw,
    ) {
        if let Some(runs) = &draw.paint_runs
            && let (Some(first), Some(last)) = (runs.first(), runs.last())
            && self.bind_painted(rpass, pipelines, draw)
        {
            rpass.draw_indexed(first.indices.start..last.indices.end, 0, 0..1);
        }
    }

    /// Binds a painted draw's uniform, corners and the frame's paint indices; false when one
    /// is missing.
    fn bind_painted(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        draw: &PreparedDraw,
    ) -> bool {
        let (Some(indices), Some((Drawable::Model(gpu), bind_group, offset))) =
            (self.paint.buffer.as_ref(), self.resolve(draw.target))
        else {
            return false;
        };
        rpass.set_bind_group(2, bind_group, &[offset]);
        rpass.set_bind_group(3, gpu.corner_group(&pipelines.no_gouraud), &[]);
        gpu.bind_paint(rpass, indices)
    }

    /// Encodes `draw`'s decal slices when `decal_pass`, else its base slices through `base`,
    /// with the world's outlines in `edge_instances` brush stamps after its slices. `instanced`
    /// are the props taken out of those base slices, as a batch, drawn with them: every fill before every
    /// outline, streamed before instanced.
    #[expect(
        clippy::too_many_arguments,
        reason = "the pass, the draw and how this pass takes it"
    )]
    fn encode(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pipelines: &RenderPipelines,
        draw: &PreparedDraw,
        decal_pass: bool,
        base: &wgpu::RenderPipeline,
        edge_instances: u32,
        instanced: Option<(&WorldInstances, u32)>,
    ) {
        // A painted body under another camera than the game's: depth orders it against the rest.
        if draw.paint_runs.is_some() {
            if !decal_pass {
                self.encode_painted_colour(rpass, pipelines, draw, false);
                self.encode_painted_depth(rpass, pipelines, draw);
            }
            return;
        }
        let meshes = if decal_pass { &draw.decals } else { &draw.base };
        // A frame whose base slices were all taken has an empty list and still draws them.
        let instanced = instanced
            .filter(|_| !decal_pass)
            .zip(pipelines.instanced.as_ref());
        if meshes.is_empty() && instanced.is_none() {
            return;
        }
        let Some((model, bind_group, offset)) = self.resolve(draw.target) else {
            return;
        };
        rpass.set_bind_group(2, bind_group, &[offset]);
        rpass.set_bind_group(3, model.corner_group(&pipelines.no_gouraud), &[]);
        let world = matches!(draw.target, Target::World { .. });
        if decal_pass {
            // A world decal slice's outline follows its own fill, so a later slice covers
            // it as it covers the fill: the decal pass writes no depth to hide it ([I5]).
            if world {
                for slice in meshes {
                    let slices = std::slice::from_ref(slice);
                    rpass.set_pipeline(&pipelines.decal_pipeline);
                    model.draw_slices(rpass, slices);
                    if slice.edge_count > 0 {
                        rpass.set_pipeline(&pipelines.edge_decal_pipeline);
                        model.draw_edges(rpass, slices, edge_instances);
                    }
                }
                return;
            }
            // A shadow is all decal, drawn through a pipeline that culls no faces.
            // Under the film's camera the parity look paints a shadow over the ground, as
            // PLAYONE does (ADR 0081), whether or not it paints any actor.
            let painted = pipelines
                .actor_paint
                .as_ref()
                .filter(|_| self.painted_shadows);
            rpass.set_pipeline(match draw.shadow {
                ShadowKind::Blackout => pipelines
                    .blackout_shadow_pipeline
                    .as_ref()
                    .unwrap_or(&pipelines.shadow_pipeline),
                ShadowKind::Soft => {
                    painted.map_or(&pipelines.shadow_pipeline, |paint| &paint.shadow)
                }
                ShadowKind::None => &pipelines.decal_pipeline,
            });
            model.draw_slices(rpass, meshes);
            return;
        }
        rpass.set_pipeline(base);
        model.draw_slices(rpass, meshes);
        if let Some(((instanced, batch), twins)) = instanced {
            rpass.set_pipeline(&twins.fill);
            instanced.draw_fills(rpass, Some(batch));
            rpass.set_bind_group(3, model.corner_group(&pipelines.no_gouraud), &[]);
        }
        // Only the world has an outline list.
        if world {
            rpass.set_pipeline(&pipelines.edge_pipeline);
            model.draw_edges(rpass, meshes, edge_instances);
        }
        if let Some(((instanced, batch), twins)) = instanced {
            rpass.set_pipeline(&twins.edge);
            instanced.draw_edges(rpass, batch);
        }
    }
}

/// `frame`'s camera taken into a model's space by `to_model`, the inverse of its world
/// matrix, for the gates that test depth along the view axis.
fn model_view(to_model: &Mat4, frame: &SceneFrame) -> CameraTransform {
    CameraTransform {
        eye: to_model
            .transform_point3(Vec3::from_array(frame.view.eye))
            .to_array(),
        target: to_model
            .transform_point3(Vec3::from_array(frame.view.target))
            .to_array(),
        lens: frame.lens,
        ..CameraTransform::default()
    }
}

/// A sprite's square in world `[I1]` metres: its centre and its side.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Square {
    centre: Vec3,
    size: f32,
}

impl Square {
    fn of(sprite: &SpriteDraw) -> Self {
        Self {
            centre: Vec3::from_array(sprite.centre),
            size: sprite.size,
        }
    }
}

/// How far right of and below its corner pixel's top-left the blit's square is drawn, in
/// pixels: half, so a pixel's centre samples the texel `0x7DE6`'s step gives its index.
const BLIT_PHASE: f32 = 0.5;

/// The Mode 13h raster a perspective view projects onto, for placing a sprite as
/// `PLAYONE`'s `OP_ANIMATE` blits it (`research/playone-exe/sod-animate.md` § 3).
struct RasterSquare {
    /// Pixels per unit of `x / depth` and of `y / depth`.
    focal: [f32; 2],
    /// The view centre in raster pixels, `(columns / 2, rows / 2)`: `(160, 92.5)` on the
    /// 185-row view.
    centre: [f32; 2],
}

impl RasterSquare {
    fn new(controller: &CameraController) -> Self {
        let proj = controller.compute_proj_matrix();
        let [half_x, half_y] = controller.build_uniform().line_half_ndc;
        let (columns, rows) = (1.0 / half_x, 1.0 / half_y);
        Self {
            focal: [proj.x_axis.x * columns / 2.0, proj.y_axis.y * rows / 2.0],
            centre: [columns / 2.0, rows / 2.0],
        }
    }

    /// `sprite`'s square moved and resized to draw `PLAYONE`'s blit, seen from `eye` through
    /// `view`: its side the floor of the projected size, its top-left corner the centre's
    /// projection truncated toward the view centre (whose pixel is the centre's floor: row 92
    /// against our 92.5) less half the side, and the square half a pixel right of and below
    /// that corner, so the pixel centre `j + ½` samples source texel `trunc(j × step)` as
    /// `0x7DE6` does (`research/playone-exe/sod-animate.md` § 3).
    /// `None` for a side of 0 pixels, or a centre at or behind the eye plane or [`SIDE_PIXELS`]
    /// or more from the view centre on either axis, which `PLAYONE`'s clip flag skips (`0xA9E9`,
    /// `research/playone-exe/sod-animate.md` § 1).
    fn snap(&self, view: &Mat4, eye: Vec3, sprite: &SpriteDraw) -> Option<Square> {
        let rotation = Mat4::from_cols(view.x_axis, view.y_axis, view.z_axis, glam::Vec4::W);
        let at = rotation.transform_vector3(Vec3::from_array(sprite.centre) - eye);
        let depth = -at.z;
        if depth <= 0.0 {
            return None;
        }
        let [fx, fy] = self.focal;
        let [cx, cy] = self.centre;
        let off = [fx * at.x / depth, fy * at.y / depth];
        if off
            .into_iter()
            .any(|offset| f64::from(offset.abs()) >= SIDE_PIXELS)
        {
            return None;
        }
        let side = (fx * sprite.size / depth).floor();
        if side < 1.0 {
            return None;
        }
        let x = cx + fx * at.x / depth;
        let y = cy - fy * at.y / depth;
        let half = (side / 2.0).floor();
        let left = cx.floor() + (x - cx).trunc() - half + BLIT_PHASE;
        let top = cy.floor() + (y - cy).trunc() - half + BLIT_PHASE;
        let snapped = Vec3::new(
            (left + side / 2.0 - cx) * depth / fx,
            -(top + side / 2.0 - cy) * depth / fy,
            at.z,
        );
        Some(Square {
            centre: eye + rotation.transpose().transform_vector3(snapped),
            size: side * depth / fx,
        })
    }
}

/// The matrix that draws [`sprite_ir`]'s unit square as `square`: facing the camera whose
/// view matrix is `view`, `size` across, centred on its centre.
///
/// The square lies in the view plane, so it is `size` wide and tall on screen at the
/// centre's depth, as `PLAYONE` blits it (`research/playone-exe/sod-animate.md`).
fn billboard_matrix(view: &Mat4, square: Square) -> [f32; 16] {
    let right = view.row(0).truncate() * square.size;
    let up = view.row(1).truncate() * square.size;
    let back = view.row(2).truncate();
    let centre = square.centre;
    Mat4::from_cols(
        right.extend(0.0),
        up.extend(0.0),
        back.extend(0.0),
        centre.extend(1.0),
    )
    .to_cols_array()
}

/// `image` as a unit square in the `z = 0` plane, `x` right and `y` up from `-0.5` to `0.5`:
/// one quad per run of equal pixels, wound clockwise seen from `+z`, as the base pipeline
/// keeps, with index 0 left out as `PLAYONE`'s blitter skips it.
fn sprite_ir(image: &SpriteImage) -> SodModelIr {
    let mut ir = SodModelIr::new("SPRITE");
    let (width, height) = (f32::from(image.width), f32::from(image.height));
    for run in image.runs() {
        let x0 = f32::from(run.start) / width - 0.5;
        let x1 = f32::from(run.end) / width - 0.5;
        let top = 0.5 - f32::from(run.row) / height;
        let bottom = 0.5 - (f32::from(run.row) + 1.0) / height;
        let first = arena_index(ir.vertices.len());
        for [x, y] in [[x0, bottom], [x0, top], [x1, top], [x1, bottom]] {
            ir.vertices.push(SodVertex {
                position: [x, y, 0.0],
                normal: [0.0, 0.0, 1.0],
                palette_index: run.index,
                // Drawn art, not a lit surface: a lighting look leaves it as it is.
                flags: VERTEX_FLAG_PRESHADED,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            });
        }
        ir.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first.saturating_add(corner)));
    }
    let root = ir.allocate_node(
        "SPRITE",
        None,
        Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    ir.allocate_node(
        "PIXELS",
        Some(root),
        Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: arena_index(ir.vertices.len()),
            index_offset: 0,
            index_count: arena_index(ir.indices.len()),
            is_decal: false,
        },
    );
    ir
}

/// Moves each loser of `overtakes` that `list` draws before its winner to just after it, so the
/// winner, drawn first, takes the tie. `place` names a slice's node.
fn overtake(
    list: &mut [GpuMeshSlice],
    overtakes: &[(u32, u32)],
    place: impl Fn(GpuMeshSlice) -> Option<usize>,
) {
    if overtakes.is_empty() {
        return;
    }
    let mut at: HashMap<usize, Option<usize>, FxBuild> = overtakes
        .iter()
        .flat_map(|&(winner, loser)| [(winner as usize, None), (loser as usize, None)])
        .collect();
    for (k, &slice) in list.iter().enumerate() {
        if let Some(found) = place(slice).and_then(|node| at.get_mut(&node)) {
            *found = Some(k);
        }
    }
    for &(winner, loser) in overtakes {
        let (winner, loser) = (winner as usize, loser as usize);
        let (Some(&Some(w)), Some(&Some(l))) = (at.get(&winner), at.get(&loser)) else {
            continue;
        };
        if l < w
            && let Some(between) = list.get_mut(l..=w)
        {
            between.rotate_left(1);
            for slot in at.values_mut().flatten() {
                if *slot > l && *slot <= w {
                    *slot -= 1;
                }
            }
            at.insert(loser, Some(w));
        }
    }
}

/// Whether the world `source` streams holds an ocean quad.
fn holds_ocean(source: &StreamSource) -> bool {
    let ocean = |v: &SodVertex| v.scenery_class == SCENERY_OCEAN;
    source.vertices.iter().any(ocean)
}

/// `world` planned for the stream, the source the stream copies from, and where its placements
/// lie in the mesh, from `taken`, the mesh taken from `world`, or from a copy of `world`'s mesh
/// when `None`. The un-baked props that tie with another in one plane are settled
/// ([`crate::coplanar::ties`]): instanced draws push by rank, and the others reorder.
fn plan_stream(
    world: &World,
    taken: Option<WorldMesh>,
    look: Look,
) -> (GpuModel, StreamSource, WorldPlacements) {
    let (ir, unbaked) = taken.as_ref().map_or((&world.ir, &world.unbaked), |mesh| {
        (&mesh.ir, &mesh.unbaked)
    });
    let prop_runs = taken
        .as_ref()
        .map_or(&world.prop_runs, |mesh| &mesh.prop_runs);
    let thinned = !outlines_all(look, true);
    let ours = OurProps {
        runs: prop_runs,
        thinned,
    };
    let (mut model, edges, mut unbaked_slices) =
        GpuModel::plan_outlined(ir, unbaked, outlines_in_world, Some(ours));
    // Only the Mode 13h look takes the game's 16-bit facing verdicts.
    if look == Look::Mode13h
        && let Some(plan) = &mut model.walk_plan
    {
        let replays = taken
            .as_ref()
            .map_or(&world.face_replays, |mesh| &mesh.face_replays);
        plan.bind_replays(replays);
    }
    let ties = crate::coplanar::ties(ir, unbaked);
    unbaked_slices.push_ranks = ties.push_ranks;
    unbaked_slices.overtakes = ties.overtakes;
    let placements = WorldPlacements::new(ir, &world.placements, &world.terrain_runs);
    // Only the parts the stream reads are copied, never the whole mesh.
    let (mut vertices, indices, rank_spheres, prop_runs, mut unbaked) = match taken {
        Some(mut mesh) => (
            std::mem::take(&mut mesh.ir.vertices),
            std::mem::take(&mut mesh.ir.indices),
            std::mem::take(&mut mesh.ir.rank_spheres),
            mesh.prop_runs,
            mesh.unbaked,
        ),
        None => (
            world.ir.vertices.clone(),
            world.ir.indices.clone(),
            world.ir.rank_spheres.clone(),
            world.prop_runs.clone(),
            world.unbaked.clone(),
        ),
    };
    if thinned {
        stamp_our_widths(&mut vertices, &indices, &prop_runs, &mut unbaked);
    }
    let source = StreamSource {
        unbaked,
        unbaked_slices,
        terrain: world.terrain_runs.clone(),
        ..StreamSource::new(vertices, indices, edges, prop_runs, rank_spheres)
    };
    (model, source, placements)
}

/// Gives the vertices of our own props their parts' widths ([`crate::outline::stamp_widths`]),
/// in the world's mesh and in our shared meshes.
fn stamp_our_widths(
    vertices: &mut [SodVertex],
    indices: &[u32],
    runs: &[PropRun],
    unbaked: &mut UnbakedProps,
) {
    let ours: Vec<bool> = (0..)
        .zip(vertices.iter())
        .map(|(i, v)| is_our_prop(v, i, runs))
        .collect();
    crate::outline::stamp_widths(vertices, indices, |i| ours.get(i as usize) == Some(&true));
    for mesh in unbaked.meshes.iter_mut().filter(|m| m.authored) {
        crate::outline::stamp_widths(&mut mesh.vertices, &mesh.indices, |_| true);
    }
}

/// Whether a world triangle with the corner `vertex` is outlined: a prop's or a terrain
/// patch's filled polygon ([`crate::outline::outlines`]), not the ocean's. A terrain line takes
/// its patch's plane depth in the parity look (`fs_edge` in `mode13h.wgsl`), and the viewer
/// looks drop it (`research/parity/drawing/terrain-loss.md` § 4).
fn outlines_in_world(vertex: &SodVertex) -> bool {
    crate::outline::outlines(vertex) && vertex.scenery_class != SCENERY_OCEAN
}

/// The ocean's palette index (`stunt-core/src/world/mesh.rs`).
const OCEAN_INDEX: u8 = 208;

/// Whether `ir` is a game shape whose every filled face is flat and in the sea's colours
/// ([`OCEAN_INDEX`] or the deep-water ramp 136..=143), with at least one fill in [`OCEAN_INDEX`]
/// (#3790). Outline vertices (`VERTEX_FLAG_LINE`) are ignored.
fn is_sea_shape(ir: &SodModelIr) -> bool {
    if ir.decode().is_none()
        || ir
            .vertices
            .iter()
            .any(|v| v.flags & VERTEX_FLAG_PRESHADED != 0)
    {
        return false;
    }
    let mut has_ocean = false;
    for corners in ir.indices.as_chunks::<3>().0 {
        for &i in corners {
            let Some(v) = ir.vertices.get(i as usize) else {
                return false;
            };
            if v.flags & VERTEX_FLAG_LINE != 0 {
                continue;
            }
            if v.palette_index == OCEAN_INDEX {
                has_ocean = true;
            } else if !(136..=143).contains(&v.palette_index) {
                return false;
            }
        }
    }
    has_ocean
}

/// [`PreparedDraw::caster_box`] for `model` drawn through the eye-relative `matrix`: `None` when
/// it has no box, or disc rims the lens may move off it.
fn caster_box(model: &GpuModel, matrix: &[f32; 16]) -> Option<(Mat4, NodeBounds)> {
    let bounds = model.bounds.filter(|_| !model.discs)?;
    Some((Mat4::from_cols_array(matrix), bounds))
}

/// Moves each vertex of `ir` the register tape models to its point of `corners`
/// ([`CameraController::whole_number_corners`]), where no floor is left to expect. A line's
/// vector to its other end follows that end.
fn place_corners(ir: &mut SodModelIr, corners: &[[f32; 3]]) {
    let old: Vec<[f32; 3]> = ir.vertices.iter().map(|v| v.position).collect();
    for (vertex, &corner) in ir.vertices.iter_mut().zip(&ir.register_corners) {
        if let Some(&at) = corners.get(corner as usize) {
            vertex.position = at;
            vertex.floor_bias = 0.0;
        }
    }
    // Each line vertex that has a moved end, with its vector to the moved other end.
    let lines: Vec<usize> = (0..old.len())
        .filter(|&at| {
            ir.vertices
                .get(at)
                .is_some_and(|v| v.flags & VERTEX_FLAG_LINE != 0)
        })
        .collect();
    let turned: Vec<(usize, [f32; 3])> = lines
        .iter()
        .filter_map(|&at| {
            let (vertex, &from) = (ir.vertices.get(at)?, old.get(at)?);
            let to = (Vec3::from_array(from) + Vec3::from_array(vertex.normal)).to_array();
            let other = lines.iter().copied().find(|&other| {
                old.get(other)
                    .is_some_and(|p| p.iter().zip(to).all(|(a, b)| (a - b).abs() < 1e-3))
            })?;
            let end = ir.vertices.get(other)?.position;
            let normal = Vec3::from_array(end) - Vec3::from_array(vertex.position);
            Some((at, normal.to_array()))
        })
        .collect();
    for (at, normal) in turned {
        if let Some(vertex) = ir.vertices.get_mut(at) {
            vertex.normal = normal;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{GpuMeshSlice, LitLayout, Refresh, overtake};
    use stunt_core::contracts::{NodeKind, SodModelIr, SodVertex, VisibilityCondition};

    #[test]
    fn a_loser_drawn_first_moves_to_just_after_its_winner() {
        // Slices stand for the nodes of their index offsets.
        let drawn = |order: &[u32], overtakes: &[(u32, u32)]| {
            let mut list: Vec<GpuMeshSlice> = order
                .iter()
                .map(|&node| GpuMeshSlice {
                    index_offset: node,
                    index_count: 3,
                    is_decal: false,
                    edge_offset: 0,
                    edge_count: 0,
                })
                .collect();
            overtake(&mut list, overtakes, |s| Some(s.index_offset as usize));
            list.iter().map(|s| s.index_offset).collect::<Vec<_>>()
        };
        assert_eq!(drawn(&[1, 5, 2, 6], &[(2, 1)]), [5, 2, 1, 6]);
        assert_eq!(drawn(&[2, 5, 1], &[(2, 1)]), [2, 5, 1], "already after");
        assert_eq!(drawn(&[1, 5], &[(2, 1)]), [1, 5], "no winner drawn");
        assert_eq!(drawn(&[5, 2], &[(2, 1)]), [5, 2], "no loser drawn");
        // 3 beats 2 beats 1, listed from the chain's front.
        assert_eq!(drawn(&[1, 2, 5, 3], &[(3, 2), (2, 1)]), [5, 3, 2, 1]);
        // 1 loses to both 2 and 3.
        assert_eq!(drawn(&[1, 3, 5, 2], &[(2, 1), (3, 1)]), [3, 5, 2, 1]);
    }

    /// Two triangles over four vertices, each vertex at palette index `colour`, drawn by
    /// `indices`.
    fn quad(colour: u8, indices: [u32; 6]) -> SodModelIr {
        let vertex = |x: f32, y: f32| SodVertex {
            position: [x, y, 0.0],
            normal: [0.0, 0.0, 1.0],
            palette_index: colour,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut ir = SodModelIr::new("QUAD");
        ir.vertices = vec![
            vertex(0.0, 0.0),
            vertex(1.0, 0.0),
            vertex(1.0, 1.0),
            vertex(0.0, 1.0),
        ];
        ir.indices = indices.to_vec();
        ir.allocate_node(
            "QUAD",
            None,
            Mat4::IDENTITY.to_cols_array(),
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

    /// `quad`, painted with places `places` and one `SORT` `0..1..2` gated by a face at `z`.
    fn painted(colour: u8, places: [u32; 2], z: f32) -> SodModelIr {
        let mut ir = quad(colour, ONE_DIAGONAL);
        ir.paint = Some(ListPaint {
            places: places.to_vec(),
            sorts: vec![stunt_core::contracts::SortBranches {
                start: 0,
                mid: 1,
                end: 2,
                gate: VisibilityCondition::FacesEye {
                    point: [0.0, 0.0, z],
                    normal: [0.0, 0.0, 1.0],
                    replay: None,
                },
            }],
        });
        ir
    }

    /// A pose that moves only a `SORT`'s gate keeps the layout; other places upload.
    #[test]
    fn a_moved_sort_gate_keeps_the_layout_and_other_places_upload() {
        let layout = LitLayout::of(9, &painted(40, [0, 1], 0.0), &[]);
        assert_eq!(
            layout.refresh(9, &painted(40, [0, 1], 5.0), &[]),
            Refresh::Keep
        );
        assert_eq!(
            layout.refresh(9, &painted(41, [0, 1], 5.0), &[]),
            Refresh::Rewrite
        );
        assert_eq!(
            layout.refresh(9, &painted(40, [1, 0], 0.0), &[]),
            Refresh::Upload
        );
        assert_eq!(
            layout.refresh(9, &quad(40, ONE_DIAGONAL), &[]),
            Refresh::Upload
        );
    }

    const ONE_DIAGONAL: [u32; 6] = [0, 2, 1, 0, 3, 2];
    const OTHER_DIAGONAL: [u32; 6] = [0, 3, 1, 1, 3, 2];

    /// The same decode keeps the model, as the old renderer's one upload per shape did.
    #[test]
    fn an_unchanged_decode_keeps_the_model() {
        let layout = LitLayout::of(9, &quad(40, ONE_DIAGONAL), &[]);
        assert_eq!(
            layout.refresh(9, &quad(40, ONE_DIAGONAL), &[]),
            Refresh::Keep
        );
    }

    /// New colours over the same indices and nodes rewrite the vertices in place.
    #[test]
    fn new_colours_over_the_same_indices_rewrite_the_vertices() {
        let layout = LitLayout::of(9, &quad(40, ONE_DIAGONAL), &[]);
        assert_eq!(
            layout.refresh(9, &quad(41, ONE_DIAGONAL), &[]),
            Refresh::Rewrite
        );
    }

    /// Indices that differ at equal vertex and index counts, as welding by palette index and
    /// the outlines can make them, upload a new model rather than rebinding the old indices.
    #[test]
    fn other_indices_at_equal_counts_upload_a_new_model() {
        let layout = LitLayout::of(9, &quad(40, ONE_DIAGONAL), &[]);
        let moved = quad(41, OTHER_DIAGONAL);
        assert_eq!(moved.indices.len(), layout.indices.len());
        assert_eq!(moved.vertices.len(), layout.vertices.len());
        assert_eq!(layout.refresh(9, &moved, &[]), Refresh::Upload);
        assert_eq!(
            layout.refresh(9, &quad(40, OTHER_DIAGONAL), &[]),
            Refresh::Upload,
            "equal vertices do not save other indices"
        );
    }

    /// New Gouraud shades over the same corners rewrite the vertices and corners in place.
    #[test]
    fn new_corner_shades_rewrite_the_vertices() {
        let corner = |shade| GpuCorner {
            position: [0.0, 0.0, 0.0, 1.0],
            info: [shade, 0, 3, 0],
        };
        let layout = LitLayout::of(9, &quad(40, ONE_DIAGONAL), &[corner(0x2800)]);
        assert_eq!(
            layout.refresh(9, &quad(40, ONE_DIAGONAL), &[corner(0x2880)]),
            Refresh::Rewrite
        );
        assert_eq!(
            layout.refresh(9, &quad(40, ONE_DIAGONAL), &[]),
            Refresh::Upload
        );
    }

    /// Another shape in the slot uploads a new model.
    #[test]
    fn another_shape_uploads_a_new_model() {
        let layout = LitLayout::of(9, &quad(40, ONE_DIAGONAL), &[]);
        assert_eq!(
            layout.refresh(10, &quad(40, ONE_DIAGONAL), &[]),
            Refresh::Upload
        );
    }

    use super::*;

    /// A slice of indices `start..end`, as a cut gives it.
    fn run(start: u32, end: u32) -> GpuMeshSlice {
        GpuMeshSlice {
            index_offset: start,
            index_count: end - start,
            is_decal: false,
            edge_offset: 0,
            edge_count: 0,
        }
    }

    fn span(start: u32, end: u32) -> ArenaSpan {
        ArenaSpan { start, end }
    }

    /// A world whose base slice `0..30` holds three props, at `6..12`, `12..18` and
    /// `24..30`, and whose node 5 was made for the third alone.
    fn three_props() -> WorldPlacements {
        let spans = |base: ArenaSpan, nodes: ArenaSpan| MeshSpans {
            base,
            decal: ArenaSpan::default(),
            nodes,
        };
        WorldPlacements {
            base: Some((NodeId(0), span(0, 30))),
            decal: None,
            spans: vec![
                Some(spans(span(6, 12), ArenaSpan::default())),
                Some(spans(span(12, 18), ArenaSpan::default())),
                Some(spans(span(24, 30), span(5, 6))),
                None,
            ],
            owner: vec![None, None, None, None, None, Some(2)],
            areas: Vec::new(),
        }
    }

    #[test]
    fn props_after_a_sprite_leave_the_world_draw_for_its_step() {
        let world = three_props();
        let slices = vec![(NodeId(0), run(0, 30)), (NodeId(5), run(40, 43))];
        let mut steps = vec![Vec::new(), Vec::new()];
        // The second prop follows one sprite, the third both.
        let kept = world.split(slices, &[0, 1, 2, 0], false, &mut steps, |_, a, b| {
            Some(run(a, b))
        });
        assert_eq!(kept, Some(vec![run(0, 12), run(18, 24)]));
        assert_eq!(steps, [vec![run(12, 18)], vec![run(24, 30), run(40, 43)]]);
    }

    /// The world draw's kept slices and each step's, when `sprites` follow those records and
    /// `hidden` is left out.
    fn cut_three(
        sprites: &[&[u32]],
        hidden: Option<usize>,
    ) -> (Vec<GpuMeshSlice>, Vec<Vec<GpuMeshSlice>>) {
        let world = three_props();
        let rank = walk_ranks(world.spans.len(), sprites, false, hidden);
        let slices = vec![(NodeId(0), run(0, 30)), (NodeId(5), run(40, 43))];
        let mut steps = vec![Vec::new(); sprites.len() + 1];
        let kept = world
            .split(slices, &rank, false, &mut steps, |_, a, b| Some(run(a, b)))
            .expect("every span lies in its slice");
        (kept, steps)
    }

    /// A hidden prop leaves the draw alone: the others keep their spans, and each sprite's step
    /// keeps the props it covered.
    #[test]
    fn a_hidden_prop_leaves_the_world_draw_and_the_others_stay() {
        let (kept, steps) = cut_three(&[], Some(1));
        assert_eq!(kept, [run(0, 12), run(18, 30), run(40, 43)]);
        assert_eq!(steps, [vec![run(12, 18)]]);

        // One sprite before the third prop and another before the first and third: the hidden
        // middle one goes past both steps.
        let (kept, steps) = cut_three(&[&[2], &[0, 2]], Some(1));
        assert_eq!(kept, [run(0, 6), run(18, 24)]);
        assert_eq!(
            steps,
            [
                vec![run(6, 12)],
                vec![run(24, 30), run(40, 43)],
                vec![run(12, 18)]
            ]
        );

        // A hidden prop a sprite would have covered is not redrawn after it.
        let (kept, steps) = cut_three(&[&[1]], Some(1));
        assert_eq!(kept, [run(0, 12), run(18, 30), run(40, 43)]);
        assert_eq!(steps, [vec![], vec![run(12, 18)]]);
    }

    fn slices(nodes: &[u32]) -> Vec<(NodeId, GpuMeshSlice)> {
        nodes.iter().map(|&n| (NodeId(n), run(0, 3))).collect()
    }

    /// A batched prop is drawn while its batch is, and any prop while a node made for it is.
    #[test]
    fn a_prop_is_drawn_while_the_walk_keeps_a_slice_of_it() {
        let mut world = three_props();
        let drawn = |world: &WorldPlacements, ground: &[u32], base: &[u32], decals: &[u32]| {
            let tagged = TaggedSlices {
                base: slices(base),
                decals: slices(decals),
            };
            world.drawn(&slices(ground), &tagged)
        };
        // Record 3 has no spans.
        assert_eq!(drawn(&world, &[], &[0], &[]), [true, true, true, false]);
        // Record 2 has no span in the batch here: its own node alone holds it.
        if let Some(Some(spans)) = world.spans.get_mut(2) {
            spans.base = ArenaSpan::default();
        }
        assert_eq!(drawn(&world, &[], &[0], &[]), [true, true, false, false]);
        assert_eq!(drawn(&world, &[5], &[0], &[]), [true, true, true, false]);
        assert_eq!(drawn(&world, &[], &[0, 5], &[]), [true, true, true, false]);
        assert_eq!(drawn(&world, &[], &[5], &[]), [false, false, true, false]);
        // A decal batch likewise.
        world.decal = Some((NodeId(1), span(0, 6)));
        if let Some(Some(spans)) = world.spans.get_mut(0) {
            spans.base = ArenaSpan::default();
            spans.decal = span(0, 6);
        }
        assert_eq!(drawn(&world, &[], &[], &[1]), [true, false, false, false]);
        assert_eq!(drawn(&world, &[], &[], &[]), [false; 4]);
    }

    /// A hidden prop's ground slices are taken out, and its replacement paints in their place.
    #[test]
    fn a_hidden_props_ground_slices_leave_their_place() {
        let world = three_props();
        let mut ground = vec![(NodeId(5), run(40, 43)), (NodeId(3), run(43, 46))];
        assert_eq!(world.take_ground(2, &mut ground), 0);
        assert_eq!(ground, [(NodeId(3), run(43, 46))]);
        assert_eq!(world.take_ground(2, &mut Vec::new()), 0);
        // With no ground slice of its own it paints under the later prop's and over the rest.
        let mut ground = vec![(NodeId(3), run(43, 46)), (NodeId(5), run(40, 43))];
        assert_eq!(world.take_ground(1, &mut ground), 1);
        assert_eq!(ground.len(), 2);
    }

    #[test]
    fn a_slice_no_prop_leaves_is_kept_whole_and_uncut() {
        let world = three_props();
        let mut steps = vec![Vec::new()];
        let kept = world.split(
            vec![(NodeId(0), run(0, 30))],
            &[0, 0, 0, 0],
            false,
            &mut steps,
            |_, _, _| None,
        );
        assert_eq!(kept, Some(vec![run(0, 30)]));
        assert!(steps[0].is_empty());
    }

    #[test]
    fn a_slice_the_model_cannot_cut_gives_no_split() {
        let world = three_props();
        let mut steps = vec![Vec::new()];
        let kept = world.split(
            vec![(NodeId(0), run(0, 30))],
            &[1, 0, 0, 0],
            false,
            &mut steps,
            |_, _, _| None,
        );
        assert_eq!(kept, None);
    }

    #[test]
    fn sprite_square_has_one_clockwise_quad_per_run() {
        // Row 0: two 5s then a 0; row 1: a 7 then two 0s.
        let image = SpriteImage {
            width: 3,
            height: 2,
            pixels: vec![5, 5, 0, 7, 0, 0],
        };
        let ir = sprite_ir(&image);
        assert_eq!(ir.vertices.len(), 8);
        assert_eq!(ir.indices.len(), 12);
        let corners: Vec<[f32; 3]> = ir.vertices.iter().map(|v| v.position).collect();
        let third = 1.0 / 3.0;
        assert_eq!(corners[0], [-0.5, 0.0, 0.0]);
        assert_eq!(corners[2], [2.0 * third - 0.5, 0.5, 0.0]);
        assert_eq!(ir.vertices[0].palette_index, 5);
        assert_eq!(ir.vertices[4].palette_index, 7);
        // Clockwise from +z: the z of (b - a) x (c - b) is negative.
        for tri in ir.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| corners[i as usize]);
            let cross_z = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
            assert!(cross_z < 0.0, "triangle {tri:?} winds counter-clockwise");
        }
        assert_eq!(ir.meshes().count(), 1);
    }

    #[test]
    fn billboard_faces_the_camera_at_the_sprite_centre() {
        // A camera at +z looking down -z: right is +x, up +y.
        let mut camera = CameraController::default();
        camera.set_authored_transform(stunt_core::scene::ViewCamera {
            eye: [0.0, 0.0, 10.0],
            target: [0.0; 3],
            fov_degrees: 60.0,
            roll_radians: 0.0,
            view_matrix: None,
        });
        let view = camera.compute_view_matrix();
        let sprite = SpriteDraw {
            image_id: 1,
            centre: [1.0, 2.0, 3.0],
            size: 4.0,
            actor: 0,
            after: None,
            blend: None,
        };
        let m = Mat4::from_cols_array(&billboard_matrix(&view, Square::of(&sprite)));
        let top_right = m.transform_point3(Vec3::new(0.5, 0.5, 0.0));
        assert!((top_right - Vec3::new(3.0, 4.0, 3.0)).length() < 1e-5);
        let normal = m.transform_vector3(Vec3::Z);
        assert!(
            (normal - Vec3::Z).length() < 1e-5,
            "the square faces the eye"
        );
    }

    /// A world built as the renderer's scenes are, its gated prop kept out of the mesh, plans
    /// and streams bit for bit as the world built from the same inputs with every prop baked:
    /// the shared mesh keeps each shape-local zero's sign, which the placement's x of -0.0
    /// keeps apart.
    #[test]
    fn the_default_build_streams_bit_for_bit_as_the_baked_build() {
        use super::{World, plan_stream};
        use crate::mesh::GpuMeshSlice;
        use crate::world_stream::WorldStream;
        use std::collections::HashMap;
        use stunt_core::contracts::SCENERY_PROP;
        use stunt_core::sod::ShadeLight;
        use stunt_core::world::{Bake, LodSpan, WorldInputs, build_world, build_world_as};

        const SHAPE: u16 = 0x0105;
        let vertex = |position| SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: 7,
            flags: 0,
            scenery_class: SCENERY_PROP,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut shape = SodModelIr::new("PROP");
        shape.vertices = vec![
            vertex([-0.0, 1.0, 0.0]),
            vertex([1.0, 1.0, 0.0]),
            vertex([0.0, 2.0, 1.0]),
            vertex([-0.0, 2.0, 1.0]),
        ];
        shape.indices = vec![0, 1, 2, 0, 2, 3];
        shape.allocate_node(
            "PROP",
            None,
            Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 4,
                index_offset: 0,
                index_count: 6,
                is_decal: false,
            },
        );
        let shapes = HashMap::from([(SHAPE, shape)]);
        // Word 1: SP_POS raw (0, -20, 30), so the prop stands at x = -0.0, 20 m up.
        // Word 6: SP_1NODE (stand-in 0x0999, ext 10, splitdist 105), its subtree -> word 11.
        // Word 11: SP_LEAF of the shape.
        let words = [
            0,
            0,
            0,
            -20,
            30,
            12,
            2,
            0x0999,
            10,
            105,
            22,
            10,
            i32::from(SHAPE),
        ];
        let scenery: Vec<u8> = words.iter().flat_map(|w: &i32| w.to_le_bytes()).collect();
        // Beside the prop and 3 km off, across the node's split distance.
        let eyes = [[0.0, -20.0, 40.0], [0.0, -20.0, 3000.0]];
        let inputs = WorldInputs {
            anchors: &[],
            map: None,
            scenery: Some(scenery.as_slice().into()),
            view_eyes: &eyes,
            max_zoom: 1.0,
            lod_spans: &LodSpan::path(&eyes, 1, 0.804),
            scenery_detail: 1,
            anchored_shapes: &HashMap::new(),
            stand_ins: None,
            light: ShadeLight::default(),
        };
        let shared = build_world(&inputs, &shapes).expect("world");
        let baked = build_world_as(&inputs, &shapes, Bake::All).expect("world");
        assert!(
            !shared.unbaked.nodes.is_empty(),
            "the default build un-bakes the prop"
        );
        assert!(baked.unbaked.nodes.is_empty());

        // `take` plans from the world's mesh moved out, as `Renderer::offscreen` does, rather
        // than from a copy of it.
        let streamed = |world: &World, take: bool| {
            let mut world = world.clone();
            let taken = take.then(|| world.take_mesh());
            let (model, source, placements) = plan_stream(&world, taken, Look::Mode13h);
            let mut list: Vec<GpuMeshSlice> = model.nodes.iter().filter_map(|n| n.mesh).collect();
            let mut stream = WorldStream::default();
            stream
                .restage(&source.source(), &mut [&mut list], &[])
                .expect("every slice is held");
            (model, stream, list, placements)
        };
        let (model, stream, list, _) = streamed(&shared, false);
        let (baked_model, baked_stream, baked_list, _) = streamed(&baked, false);
        assert_eq!(model.bounds, baked_model.bounds);
        assert_eq!(model.discs, baked_model.discs);
        assert_eq!(model.nodes.len(), baked_model.nodes.len());
        for (node, baked_node) in model.nodes.iter().zip(&baked_model.nodes) {
            assert_eq!(node.bounds, baked_node.bounds, "{}", node.name);
            assert_eq!(node.discs, baked_node.discs, "{}", node.name);
            assert_eq!(node.mesh, baked_node.mesh, "{}", node.name);
        }
        assert_eq!(list, baked_list);
        let vertex_bits = |stream: &WorldStream| {
            stream
                .vertices
                .iter()
                .map(|v| {
                    let SodVertex {
                        position,
                        normal,
                        palette_index,
                        flags,
                        scenery_class,
                        decal_tie,
                        list_rank,
                        floor_bias,
                        true_colour,
                        smooth_normal,
                    } = *v;
                    (
                        position.map(f32::to_bits),
                        normal.map(f32::to_bits),
                        palette_index,
                        flags,
                        scenery_class,
                        decal_tie,
                        list_rank,
                        floor_bias.to_bits(),
                        true_colour,
                        smooth_normal,
                    )
                })
                .collect::<Vec<_>>()
        };
        let apex_bits = |stream: &WorldStream| {
            stream
                .apex
                .iter()
                .map(|v| (v.apex.map(f32::to_bits), v.prop_shape))
                .collect::<Vec<_>>()
        };
        assert_eq!(vertex_bits(&stream), vertex_bits(&baked_stream));
        assert_eq!(apex_bits(&stream), apex_bits(&baked_stream));
        assert_eq!(stream.indices, baked_stream.indices);
        assert_eq!(stream.edges, baked_stream.edges);
        assert!(!stream.edges.is_empty());
        // A taken mesh plans, places and streams as a copied one.
        for world in [&shared, &baked] {
            let (model, stream, list, placements) = streamed(world, false);
            let (taken_model, taken_stream, taken_list, taken_placements) = streamed(world, true);
            assert_eq!(list, taken_list);
            assert_eq!(model.bounds, taken_model.bounds);
            let meshes =
                |model: &GpuModel| model.nodes.iter().map(|node| node.mesh).collect::<Vec<_>>();
            assert_eq!(meshes(&model), meshes(&taken_model));
            assert_eq!(vertex_bits(&stream), vertex_bits(&taken_stream));
            assert_eq!(apex_bits(&stream), apex_bits(&taken_stream));
            assert_eq!(stream.indices, taken_stream.indices);
            assert_eq!(stream.edges, taken_stream.edges);
            assert_eq!(placements.base, taken_placements.base);
            assert_eq!(placements.decal, taken_placements.decal);
            assert_eq!(placements.spans, taken_placements.spans);
            assert_eq!(placements.owner, taken_placements.owner);
        }
        // The prop reaches both signs of zero on x.
        for zero in [-0.0f32, 0.0] {
            assert!(
                stream
                    .vertices
                    .iter()
                    .any(|v| v.scenery_class == SCENERY_PROP
                        && v.position[0].to_bits() == zero.to_bits()),
                "{zero:?}"
            );
        }
    }

    /// A line vertex's normal is its vector to the other end, so it follows an end the
    /// register corners move.
    #[test]
    fn a_line_follows_the_end_its_register_corner_moves() {
        use super::place_corners;
        use stunt_core::contracts::{NO_CORNER, VERTEX_FLAG_LINE};

        let end = |x: f32, to: f32| SodVertex {
            position: [x, 0.0, 0.0],
            normal: [to, 0.0, 0.0],
            palette_index: 7,
            flags: VERTEX_FLAG_LINE,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.5,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut ir = SodModelIr::new("LINE");
        ir.vertices = vec![end(1.0, 2.0), end(3.0, -2.0)];
        ir.register_corners = vec![0, NO_CORNER];
        place_corners(&mut ir, &[[0.5, 0.0, 0.0]]);
        let got: Vec<_> = ir.vertices.iter().map(|v| (v.position, v.normal)).collect();
        assert_eq!(
            got,
            [
                ([0.5, 0.0, 0.0], [2.5, 0.0, 0.0]),
                ([3.0, 0.0, 0.0], [-2.5, 0.0, 0.0]),
            ]
        );
    }

    /// Two props placed by `SP_LEAF` under no `SP_1NODE` bake into one `WORLD_BASE` slice; a
    /// sprite drawn between them cuts that shared slice into pieces whose streamed outlines
    /// are the whole slice's outline, in order.
    #[test]
    fn a_sprite_between_two_baked_props_cuts_their_shared_slice() {
        use super::plan_stream;
        use crate::mesh::GpuMeshSlice;
        use crate::outline::numbered_boundary_edges;
        use crate::world_stream::WorldStream;
        use std::collections::HashMap;
        use stunt_core::contracts::SCENERY_PROP;
        use stunt_core::sod::ShadeLight;
        use stunt_core::world::{LodSpan, WorldInputs, build_world};

        const SHAPE: u16 = 0x0105;
        let vertex = |position| SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: 7,
            flags: 0,
            scenery_class: SCENERY_PROP,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut shape = SodModelIr::new("PROP");
        shape.vertices = vec![
            vertex([-0.0, 1.0, 0.0]),
            vertex([1.0, 1.0, 0.0]),
            vertex([0.0, 2.0, 1.0]),
            vertex([-0.0, 2.0, 1.0]),
        ];
        shape.indices = vec![0, 1, 2, 0, 2, 3];
        shape.allocate_node(
            "PROP",
            None,
            Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 4,
                index_offset: 0,
                index_count: 6,
                is_decal: false,
            },
        );
        let shapes = HashMap::from([(SHAPE, shape)]);
        // SP_XPLANE's two children: each an SP_POS -> SP_LEAF placement. No SP_1NODE, so
        // both bake.
        let ptr = |word: usize| i32::try_from(word * 2).expect("small");
        let words = [
            0,
            6,
            ptr(5),
            ptr(12),
            0,
            0,
            0,
            -20,
            30,
            ptr(10),
            10,
            i32::from(SHAPE),
            0,
            -10,
            -20,
            30,
            ptr(17),
            10,
            i32::from(SHAPE),
        ];
        let scenery: Vec<u8> = words.iter().flat_map(|w: &i32| w.to_le_bytes()).collect();
        let inputs = WorldInputs {
            anchors: &[],
            map: None,
            scenery: Some(scenery.as_slice().into()),
            view_eyes: &[[0.0, -20.0, 40.0]],
            max_zoom: 1.0,
            lod_spans: &LodSpan::path(&[[0.0, -20.0, 40.0]], 1, 0.804),
            scenery_detail: 1,
            anchored_shapes: &HashMap::new(),
            stand_ins: None,
            light: ShadeLight::default(),
        };
        let world = build_world(&inputs, &shapes).expect("world");
        assert!(world.unbaked.nodes.is_empty(), "both props bake");
        assert_eq!(world.placements.records.len(), 2, "both props are placed");
        let spans: Vec<MeshSpans> = world
            .placements
            .records
            .iter()
            .map(|record| record.mesh.expect("a baked prop's spans"))
            .collect();
        assert!(spans.iter().all(|span| !span.base.is_empty()));
        assert!(
            spans[0].base.end <= spans[1].base.start,
            "props share a slice in order"
        );

        let (model, source, placements) = plan_stream(&world, None, Look::Mode13h);
        let cut_source = source.source();
        let (base_node, whole) = model
            .nodes
            .iter()
            .find(|node| node.name == "WORLD_BASE")
            .and_then(|node| node.mesh.map(|mesh| (node.id, mesh)))
            .expect("a base slice");
        assert!(whole.index_count > 0);

        // The sprite draws between the two: the second prop's span moves to its step.
        let ranked = 1;
        let mut rank = vec![0usize; placements.spans.len()];
        rank[ranked] = 1;
        let mut steps = vec![Vec::new()];
        let kept = placements
            .split(
                vec![(base_node, whole)],
                &rank,
                false,
                &mut steps,
                |whole, start, end| cut_source.cut(whole, start, end),
            )
            .expect("the plan cuts every span end");
        assert!(!kept.is_empty(), "the world keeps a piece before the prop");
        assert_eq!(steps[0].len(), 1);
        let moved = steps[0][0];
        assert_eq!(
            (moved.index_offset, moved.index_count),
            (
                spans[ranked].base.start,
                spans[ranked].base.end - spans[ranked].base.start
            )
        );

        // Restaged in the world's own order, the kept pieces then the step's moved one, the
        // outlines are the whole slice's.
        let mut list = kept;
        list.extend(steps[0].iter().copied());
        let mut stream = WorldStream::default();
        stream
            .restage(&cut_source, &mut [&mut list], &[])
            .expect("every piece is the source's");

        let at = |vertices: &[SodVertex], pairs: &[[u32; 2]]| -> Vec<([u32; 3], [u32; 3])> {
            pairs
                .iter()
                .map(|&[p, q]| {
                    (
                        vertices[p as usize].position.map(f32::to_bits),
                        vertices[q as usize].position.map(f32::to_bits),
                    )
                })
                .collect()
        };
        let run = |slice: GpuMeshSlice| -> Vec<[u32; 2]> {
            stream.edges
                [slice.edge_offset as usize..(slice.edge_offset + slice.edge_count) as usize]
                .as_chunks::<2>()
                .0
                .to_vec()
        };
        let moved_triangles = &cut_source.indices
            [moved.index_offset as usize..(moved.index_offset + moved.index_count) as usize];
        let moved_edges: Vec<[u32; 2]> =
            numbered_boundary_edges(moved_triangles, moved_triangles, |_| true)
                .into_iter()
                .map(|(edges, _)| edges)
                .collect();
        let moved_streamed = *list.last().expect("the step's moved piece");
        assert_eq!(
            at(&stream.vertices, &run(moved_streamed)),
            at(cut_source.vertices, &moved_edges),
            "the moved piece's outline is its triangles' boundary edges"
        );

        let whole_edges: Vec<[u32; 2]> = cut_source.edges
            [whole.edge_offset as usize..(whole.edge_offset + whole.edge_count) as usize]
            .as_chunks::<2>()
            .0
            .to_vec();
        let streamed: Vec<[u32; 2]> = list.iter().flat_map(|&slice| run(slice)).collect();
        assert_eq!(
            at(&stream.vertices, &streamed),
            at(cut_source.vertices, &whole_edges),
            "kept plus moved outlines are the whole slice's, in order"
        );
    }
}
