//! The `World` build: merges the anchor table, `MAP.BIN` terrain and `SCENERY.scn`
//! placements into the identity-transformed model [`build_world`] returns.

use std::collections::HashMap;

use crate::anchor::AnchorPoint;
use crate::contracts::{ShapeExtent, SodModelIr, VisibilityCondition};
use crate::sod::{ShadeLight, faces_view};

use super::ground_order::GroundOrder;
use super::ground_split;
use super::lamps::{WorldLamp, WorldLamps};
use super::map_bin::parse_map_bin_linked;
use super::mesh::{Bake, PropModels, PropRun, build_world_ir_with, lod_condition};
use super::open_hill::OpenHill;
use super::placed::PlacementRecords;
use super::scenery::{
    LodGate, LodSpan, Placement, Placements, SceneryTree, ScnStop, place_props, reaches_a_pixel,
    scale_reach_may_drop,
};
use super::tap_props::{TapFailure, anchored_models};
use super::terrain::{GroundPlane, TerrainRun, TerrainSurface};
use super::unbaked::{UnbakedProps, placed_position};

/// Byte inputs for [`build_world`]; the caller supplies whatever it found on disk.
#[derive(Clone, Copy, Debug)]
pub struct WorldInputs<'a> {
    /// Anchor table from [`crate::anchor::parse_anchor_table`]; empty if `ANCHORPT.DAT` was not found.
    pub anchors: &'a [AnchorPoint],
    /// Raw `MAP.BIN` bytes (30-byte terrain patch records), if found.
    pub map: Option<&'a [u8]>,
    /// The scenery tree, if found. An [`SceneryTree::Image`] tree's Ground polygons are the
    /// terrain, and `map` is ignored.
    pub scenery: Option<SceneryTree<'a>>,
    /// Camera eye positions in time order, in `[I1]` metres. Props that stay sub-pixel along
    /// the polyline through them are not built; empty keeps every prop. They also choose which
    /// props carry `PLAYONE`'s per-frame distance cut ([`VisibilityCondition::ScaleReach`]).
    pub view_eyes: &'a [[f32; 3]],
    /// Largest magnification any camera reaches over PLAYONE's default lens, from the field
    /// of view it draws (base and lens). It scales the focal length of the sub-pixel cull
    /// (`FOCAL_PIXELS` in the `scenery` module) so a zoomed camera never misses a prop.
    pub max_zoom: f32,
    /// Stretches of the camera path, each with its own lens, that choose each `SP_1NODE`'s
    /// level of detail (`place_props` in the `scenery` module); empty keeps every subtree.
    pub lod_spans: &'a [LodSpan],
    /// How many times `PLAYONE`'s split distance each `SP_1NODE` keeps its subtree to: 1 is
    /// `PLAYONE`'s level of detail. A gate whose subtree is mostly shapes the archive lacks
    /// keeps `PLAYONE`'s (`place_props` in the `scenery` module).
    pub scenery_detail: u8,
    /// Streams of the shapes that run `OP_TAP`, by resource ID (`ArchiveShapes::anchored`).
    /// `PLAYONE` loads each tapped anchor less the shape's own origin, so the world decodes
    /// these again at their placement rather than using `shapes`' copy.
    pub anchored_shapes: &'a HashMap<u16, Vec<u8>>,
    /// Open models of `OP_TAP` hills, drawn from `anchors` at each placement of a hill whose
    /// stream `anchored_shapes` lacks (issue #1928).
    pub open_hills: &'a [OpenHill],
    /// The light those shapes are decoded under, as for the rest of `shapes`.
    pub light: ShadeLight,
}

/// The assembled static world and the counts that describe how it was built.
#[derive(Clone, Debug)]
pub struct World {
    /// Ocean, terrain, and props other than [`Self::view_facing`] as one identity-transformed
    /// model (`WORLD_BASE` with an optional `WORLD_DECAL` child), less the geometry of the
    /// nodes in [`Self::unbaked`]; empty once
    /// [`crate::scene::FilmScene::release_world_mesh`] has freed it.
    pub ir: SodModelIr,
    /// Terrain patches parsed from `MAP.BIN` whose vertices all index the anchor table, less
    /// the records `PLAYONE` never draws.
    pub terrain_patches: usize,
    /// Placements the world holds: distinct `(shape, position)` pairs that are not sub-pixel,
    /// [`Self::view_facing`] included.
    pub props_placed: usize,
    /// Extent of every vertex of the mesh as baked ([`Self::baked`]).
    pub bounds: ShapeExtent,
    /// Why the `SCENERY.scn` walk ended before it reached the end of the tree, if it did.
    /// `None` for a tree that was walked in full or when no scenery was supplied; a stop
    /// leaves the props gathered before it in the world.
    pub scenery_stop: Option<ScnStop>,
    /// The terrain's triangles, for the ground plane under a point ([`Self::ground_plane`]).
    pub terrain: TerrainSurface,
    /// Placed `OP_TAP` shapes drawn partly or not at all, in placement order; a failed
    /// placement is reported whether or not the sub-pixel cull would have dropped it.
    pub tap_failures: Vec<TapFailure>,
    /// Props whose shape faces the view ([`crate::sod::HEADER_FACES_VIEW`]), left out of
    /// [`Self::ir`] because their rotation follows the camera; each frame draws them
    /// (`FilmScene::frame`).
    pub view_facing: Vec<FacingProp>,
    /// The `SP_1NODE` branches the [`Self::view_facing`] props stand behind, as a tree: each
    /// node after its parent, one per distinct `(parent, gate)` however many props share it.
    pub gate_nodes: Vec<GateNode>,
    /// The runs of [`Self::ir`]'s vertices that its props appended, in vertex order, each with
    /// the shape it draws: every prop vertex lies in exactly one run and no other vertex in
    /// any. Emptied with the mesh by [`crate::scene::FilmScene::release_world_mesh`].
    pub prop_runs: Vec<PropRun>,
    /// A record of each placement the scenery walk and dedup leave, culled ones included,
    /// in walk order: its node and partition path in the tree and its shape's collision lists.
    pub placements: PlacementRecords,
    /// The gated props left out of [`Self::ir`] as empty nodes over shared meshes; a reader
    /// of their geometry reads [`Self::baked`]. Emptied with the mesh by
    /// [`crate::scene::FilmScene::release_world_mesh`].
    pub unbaked: UnbakedProps,
    /// Where each terrain patch's vertices lie in [`Self::ir`], with the patch across each of
    /// its edges, in vertex order.
    pub terrain_runs: Vec<TerrainRun>,
    /// The order the scenery walk paints the terrain's patches in, from an eye.
    pub ground_order: GroundOrder,
}

/// A prop drawn turned with the camera's heading rather than baked into the world mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacingProp {
    /// Resource ID of the shape.
    pub shape: u16,
    /// Where the shape's origin stands, in `[I1]` metres.
    pub position: [f32; 3],
    /// The innermost [`World::gate_nodes`] entry of the `SP_1NODE` branches it stands
    /// behind, or [`GateNode::ROOT`] when it stands behind none.
    pub node: u32,
    /// The [`VisibilityCondition::ScaleReach`] `PLAYONE`'s distance cut tests on it, when that
    /// may drop it. The prop is drawn on a frame only while its node is open and this holds
    /// (`FilmScene::frame`).
    pub reach: Option<VisibilityCondition>,
}

/// One `SP_1NODE` branch of [`World::gate_nodes`]: a [`VisibilityCondition::LodBranch`] in
/// `[I1]`, open on a frame while it holds and its parent is open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateNode {
    /// The branch's gate.
    pub gate: VisibilityCondition,
    /// The enclosing branch's index in [`World::gate_nodes`], smaller than this node's own, or
    /// [`Self::ROOT`] for an outermost branch.
    pub parent: u32,
}

/// The parts of a [`World`] only a renderer of its mesh reads: [`World::ir`],
/// [`World::prop_runs`] and [`World::unbaked`], taken by [`World::take_mesh`].
#[derive(Clone, Debug)]
pub struct WorldMesh {
    /// [`World::ir`].
    pub ir: SodModelIr,
    /// [`World::prop_runs`].
    pub prop_runs: Vec<PropRun>,
    /// [`World::unbaked`].
    pub unbaked: UnbakedProps,
}

impl GateNode {
    /// The open node above every outermost branch: the `parent` of such a branch, and the
    /// `node` of a prop that stands behind none.
    pub const ROOT: u32 = u32::MAX;
}

impl World {
    /// Moves out [`Self::ir`], [`Self::prop_runs`] and [`Self::unbaked`], leaving an empty mesh
    /// of the same name; every other field stays.
    pub fn take_mesh(&mut self) -> WorldMesh {
        let empty = SodModelIr::new(&self.ir.name);
        WorldMesh {
            ir: std::mem::replace(&mut self.ir, empty),
            prop_runs: std::mem::take(&mut self.prop_runs),
            unbaked: std::mem::take(&mut self.unbaked),
        }
    }

    /// The plane of the terrain triangle under `(x, z)` nearest height `y`, or the level
    /// plane `y = 0` off the map: PLAYONE's shadow queue `0x19FC` solves the height on one
    /// plane and takes `y = 0` for a null plane (`0x1A12`)
    /// (`research/playone-exe/actor-shadow.md`).
    #[must_use]
    pub fn ground_plane(&self, x: f32, z: f32, y: f32) -> GroundPlane {
        self.terrain
            .plane_near(x, z, y)
            .unwrap_or(GroundPlane::LEVEL_ZERO)
    }

    /// The terrain patches under `(x, z)` level with the one nearest height `y`, each its
    /// `MAP.BIN` area and palette index ([`TerrainSurface::colours_near`]).
    #[must_use]
    pub fn ground_colours(&self, x: f32, z: f32, y: f32) -> Vec<(u16, u8)> {
        self.terrain.colours_near(x, z, y)
    }

    /// The palette index of the prop lying on the terrain at `(x, z)` near height `y`
    /// ([`TerrainSurface::cover_near`]).
    #[must_use]
    pub fn cover_colour(&self, x: f32, z: f32, y: f32) -> Option<u8> {
        self.terrain.cover_near(x, z, y)
    }

    /// [`Self::ir`] and [`Self::prop_runs`] with [`Self::unbaked`] spliced back in: the mesh
    /// as the bake builds it with every prop's geometry in it.
    #[must_use]
    pub fn baked(&self) -> (SodModelIr, Vec<PropRun>) {
        self.unbaked.expand(&self.ir, &self.prop_runs)
    }
}

/// Builds the static world from its raw inputs and the film archive's decoded shapes.
///
/// `shapes` maps resource IDs to decoded models; only those IDs can be placed as props.
/// Returns `None` when there is nothing to build: no scenery bytes, no anchors, and no
/// usable terrain patches.
#[must_use]
#[expect(
    clippy::implicit_hasher,
    reason = "callers hold the std `HashMap` from `decode_archive_shapes`; a hasher parameter would spread through the crate for no caller"
)]
pub fn build_world(inputs: &WorldInputs<'_>, shapes: &HashMap<u16, SodModelIr>) -> Option<World> {
    build_world_as(inputs, shapes, Bake::Shared)
}

/// [`build_world`] with the props `bake` keeps out of the mesh; [`Bake::All`] gives the mesh
/// [`World::baked`] expands to, for comparing the two.
#[must_use]
#[expect(
    clippy::implicit_hasher,
    reason = "callers hold the std `HashMap` from `decode_archive_shapes`; a hasher parameter would spread through the crate for no caller"
)]
pub fn build_world_as(
    inputs: &WorldInputs<'_>,
    shapes: &HashMap<u16, SodModelIr>,
    bake: Bake,
) -> Option<World> {
    build_world_placed(inputs, shapes, bake, None, &HashMap::new())
}

/// [`build_world_as`] with the scenery's `placements` when the caller walked it already, with
/// the keys of `shapes` placeable; `None` walks it here. `lamps` holds each shape's lamps in
/// shape space, for [`PlacementRecords::lamps`].
pub(crate) fn build_world_placed(
    inputs: &WorldInputs<'_>,
    shapes: &HashMap<u16, SodModelIr>,
    bake: Bake,
    placements: Option<Placements>,
    lamps: &HashMap<u16, Vec<([f32; 3], u8)>>,
) -> Option<World> {
    let pts = inputs.anchors;
    let (map_areas, map_links) = inputs
        .map
        .map_or_default(|bytes| parse_map_bin_linked(bytes, pts.len()));

    if inputs.scenery.is_none() && pts.is_empty() && map_areas.is_empty() {
        return None;
    }

    let mut placements = placements.unwrap_or_else(|| {
        inputs.scenery.map_or_default(|bytes| {
            place_props(bytes, shapes, inputs.lod_spans, inputs.scenery_detail)
        })
    });
    // `PLAYONE` drops a far prop on a frame by distance against its scale; only a prop that
    // some eye puts past that cut carries the per-frame test.
    for p in &mut placements.props {
        p.reach = shapes
            .get(&p.shape)
            .and_then(SodModelIr::decode)
            .map(|decode| decode.header.scale_index)
            .filter(|&scale| scale_reach_may_drop(scale, p.position, inputs.view_eyes));
    }
    let base_y = 0.0;
    let (facing, fixed) = split_view_facing(&placements.props, shapes);

    // The cull sizes each prop by the model it draws, so an `OP_TAP` placement is decoded
    // first: its tapped points depend on where it stands.
    let (mut own, tap_failures) = anchored_models(inputs, &fixed);
    let mut shared_radii: HashMap<u16, f32> = HashMap::new();
    let mut visible = |model: Option<&SodModelIr>, shared: bool, p: &Placement| {
        let radius_of = |m: Option<&SodModelIr>| {
            m.and_then(SodModelIr::extent)
                .map_or(0.0, |extent| extent.radius)
        };
        let radius = if shared {
            *shared_radii
                .entry(p.shape)
                .or_insert_with(|| radius_of(model))
        } else {
            radius_of(model)
        };
        reaches_a_pixel(radius, p.position, inputs.view_eyes, inputs.max_zoom)
    };
    let mut kept = Vec::with_capacity(fixed.len());
    let mut kept_own = HashMap::new();
    let mut fixed_drawn = Vec::with_capacity(fixed.len());
    for (index, p) in fixed.into_iter().enumerate() {
        let anchored = own.remove(&index);
        let shows = match &anchored {
            Some(own) => visible(own.model(), false, &p),
            None => visible(shapes.get(&p.shape), true, &p),
        };
        fixed_drawn.push(shows);
        if shows {
            if let Some(own) = anchored {
                kept_own.insert(kept.len(), own);
            }
            kept.push(p);
        }
    }
    let facing_drawn: Vec<bool> = facing
        .iter()
        .map(|p| visible(shapes.get(&p.shape), true, p))
        .collect();
    let facing: Vec<Placement> = facing
        .into_iter()
        .zip(&facing_drawn)
        .filter_map(|(p, &shows)| shows.then_some(p))
        .collect();
    let drawn = interleave_drawn(&placements.props, shapes, &fixed_drawn, &facing_drawn);
    let props_placed = kept.len().saturating_add(facing.len());
    let (view_facing, gate_nodes) = facing_props(&facing, &placements.chains, base_y);
    let fixed = kept;
    let models = PropModels {
        shapes,
        own: kept_own,
        chains: &placements.chains,
    };

    // `PLAYONE`'s own tree comes with no `MAP.BIN`: its Ground polygons are the terrain.
    let (map_areas, groups) = if let Some(SceneryTree::Image(_)) = inputs.scenery {
        ground_split::tree_ground(pts, &placements.ground_leaves, &placements.grounds)
    } else {
        let groups =
            ground_split::verified_groups(pts, &map_areas, &map_links, &placements.grounds);
        (map_areas, groups)
    };
    let terrain = TerrainSurface::new(pts, &map_areas, base_y);
    let gates = ground_split::gates(map_areas.len(), &groups, base_y);
    let (ir, prop_runs, spans, unbaked, terrain_runs) = build_world_ir_with(
        pts, &map_areas, &terrain, &fixed, &models, base_y, &gates, bake,
    );
    // The mesh holds the drawn props that do not face the view, in walk order.
    let mut spans = spans.into_iter();
    let mesh: Vec<_> = placements
        .props
        .iter()
        .zip(&drawn)
        .map(|(p, &shows)| {
            (shows && !shapes.get(&p.shape).is_some_and(faces_view))
                .then(|| spans.next())
                .flatten()
        })
        .collect();
    let ground_order = GroundOrder::new(
        placements.steps.clone(),
        &placements.ground_leaves,
        &map_areas,
    );
    let mut records = PlacementRecords::new(
        &placements.props,
        std::mem::take(&mut placements.steps),
        shapes,
        &drawn,
        &mesh,
    );
    records.lamps = world_lamps(&placements, &drawn, shapes, lamps, base_y);
    let terrain = terrain.with_cover(&ir);
    // `build_world_ir` always emits the ocean quad, so the extent exists.
    let bounds = unbaked.baked_extent(&ir)?;
    Some(World {
        ir,
        terrain_patches: map_areas.len(),
        props_placed,
        bounds,
        scenery_stop: placements.stop,
        terrain,
        tap_failures,
        view_facing,
        gate_nodes,
        prop_runs,
        placements: records,
        unbaked,
        terrain_runs,
        ground_order,
    })
}

/// Whether each of `props` is drawn, in their order, from the flags of the props that do not
/// face the view (`fixed`) and of those that do (`facing`), each in walk order as
/// [`split_view_facing`] parts them.
fn interleave_drawn(
    props: &[Placement],
    shapes: &HashMap<u16, SodModelIr>,
    fixed: &[bool],
    facing: &[bool],
) -> Vec<bool> {
    let (mut fixed, mut facing) = (fixed.iter(), facing.iter());
    props
        .iter()
        .map(|p| {
            let flags = if shapes.get(&p.shape).is_some_and(faces_view) {
                &mut facing
            } else {
                &mut fixed
            };
            flags.next().copied().unwrap_or(false)
        })
        .collect()
}

/// `props` split into those whose shape faces the view and the rest, each in walk order.
fn split_view_facing(
    props: &[Placement],
    shapes: &HashMap<u16, SodModelIr>,
) -> (Vec<Placement>, Vec<Placement>) {
    props
        .iter()
        .partition(|p| shapes.get(&p.shape).is_some_and(faces_view))
}

/// The lamps (`lamps`, by shape) of each of `placements`' props that `drawn` marks and whose
/// shape does not face the view, each behind the gates of its chain, in walk order.
fn world_lamps(
    placements: &Placements,
    drawn: &[bool],
    shapes: &HashMap<u16, SodModelIr>,
    lamps: &HashMap<u16, Vec<([f32; 3], u8)>>,
    base_y: f32,
) -> WorldLamps {
    let mut gates = GateTree::default();
    let mut placed = Vec::new();
    let fixed = placements
        .props
        .iter()
        .zip(drawn)
        .filter(|&(p, &shows)| shows && !shapes.get(&p.shape).is_some_and(faces_view));
    for (p, _) in fixed {
        let Some(own) = lamps.get(&p.shape) else {
            continue;
        };
        let node = gates.node(p.chain, &placements.chains, base_y);
        let reach = reach_condition(p, base_y);
        placed.extend(own.iter().map(|&(at, index)| WorldLamp {
            position: placed_position(at, p.position, base_y),
            index,
            node,
            reach,
        }));
    }
    WorldLamps {
        lamps: placed,
        gates: gates.nodes,
    }
}

/// `p`'s distance cut as the frame tests it, at its position.
fn reach_condition(p: &Placement, base_y: f32) -> Option<VisibilityCondition> {
    p.reach.map(|scale_index| VisibilityCondition::ScaleReach {
        point: [p.position[0], p.position[1] + base_y, p.position[2]],
        scale_index,
    })
}

/// The gate tree the chains asked of it make: a branch that several chains share, the same
/// gate under the same parent, is one node.
#[derive(Default)]
struct GateTree {
    nodes: Vec<GateNode>,
    ids: HashMap<(u32, LodGate), u32>,
    chain_nodes: HashMap<u32, u32>,
}

impl GateTree {
    /// The node of the innermost gate of `chains[chain]`, or [`GateNode::ROOT`] when it has
    /// none.
    #[expect(
        clippy::expect_used,
        reason = "a node is stored for each gate the scenery walk visited, which its budget of 64 visits a word keeps far below `u32::MAX`; wrapping would make a branch the always-open root"
    )]
    fn node(&mut self, chain: u32, chains: &[Vec<LodGate>], base_y: f32) -> u32 {
        let Self {
            nodes,
            ids,
            chain_nodes,
        } = self;
        *chain_nodes.entry(chain).or_insert_with(|| {
            let gates = chains.get(chain as usize).map_or(&[][..], Vec::as_slice);
            gates.iter().fold(GateNode::ROOT, |parent, &gate| {
                *ids.entry((parent, gate)).or_insert_with(|| {
                    let id = u32::try_from(nodes.len()).expect("fewer than `u32::MAX` gate nodes");
                    nodes.push(GateNode {
                        gate: lod_condition(gate, base_y),
                        parent,
                    });
                    id
                })
            })
        })
    }
}

/// `props`, whose shapes face the view, as drawn each frame, each behind the gates of its
/// chain in `chains`, in walk order; and the gate tree those chains make.
///
/// A view-facing prop is drawn from its shape's shared decode, so it gets neither the
/// per-placement `OP_TAP` decode nor the ground-decal snap of a baked prop; the type-8 trees
/// of the reference archives run no `OP_TAP`.
fn facing_props(
    props: &[Placement],
    chains: &[Vec<LodGate>],
    base_y: f32,
) -> (Vec<FacingProp>, Vec<GateNode>) {
    let mut gates = GateTree::default();
    let facing = props
        .iter()
        .map(|p| FacingProp {
            shape: p.shape,
            position: p.position,
            node: gates.node(p.chain, chains, base_y),
            reach: reach_condition(p, base_y),
        })
        .collect();
    (facing, gates.nodes)
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{square_prop, tap_stream};
    use super::*;
    use crate::contracts::VisibilityCondition;
    use crate::sod::DecodeMode;

    /// `build_world` over one `SP_POS` to raw `(x, 0, 0)` then an `SP_LEAF` of the `OP_TAP`
    /// shape `0x0400` (`tap_stream` with its third point at the origin), seen from `eye`.
    /// Returns the props placed.
    fn tap_props_placed(anchors: &[AnchorPoint], x: i32, eye: [f32; 3]) -> usize {
        use crate::sod::{OP_CLRV, OP_PUTV};
        let stream = tap_stream(0, 6, &[OP_CLRV, OP_PUTV, 0x18]);
        let shared = crate::sod::decode_sod(
            &stream,
            "MODEL_0400.SOD",
            Some(anchors),
            DecodeMode::Lenient,
        )
        .expect("decode against the unshifted table");
        let shapes = HashMap::from([(0x0400, shared)]);
        let streams = HashMap::from([(0x0400, stream)]);
        let scenery: Vec<u8> = [0, 0, x, 0, 0, 12, 10, 0x0400]
            .iter()
            .flat_map(|w: &i32| w.to_le_bytes())
            .collect();
        let eyes = [eye];
        let inputs = WorldInputs {
            anchors,
            map: None,
            scenery: Some(scenery.as_slice().into()),
            view_eyes: &eyes,
            max_zoom: 1.0,
            lod_spans: &LodSpan::path(&eyes, 1, 0.804),
            scenery_detail: 1,
            anchored_shapes: &streams,
            open_hills: &[],
            light: ShadeLight::default(),
        };
        build_world(&inputs, &shapes).expect("a world").props_placed
    }

    /// A tapped hill whose anchors lie near the island origin, placed 1,000 m out and seen
    /// from the origin: the shared decode, against the unshifted table, spans 1 m about the
    /// shape's origin and would be culled, but the placement's own decode reaches back
    /// 1,000 m to its anchors and is kept.
    #[test]
    fn test_build_world_sizes_a_tap_prop_by_its_own_decode_when_kept() {
        let anchors = [
            AnchorPoint { x: 0, y: 0, z: 0 },
            AnchorPoint { x: 1, y: 0, z: 0 },
        ];
        assert_eq!(tap_props_placed(&anchors, 1000, [0.0; 3]), 1);
    }

    /// The converse: anchors 1 m from the placement, seen 2,000 m away. The shared decode
    /// spans the 1,000 m to the anchors and would be kept; the placement's own decode is
    /// 1 m across and is culled.
    #[test]
    fn test_build_world_sizes_a_tap_prop_by_its_own_decode_when_culled() {
        let anchors = [
            AnchorPoint {
                x: 1000,
                y: 0,
                z: 0,
            },
            AnchorPoint {
                x: 1001,
                y: 0,
                z: 0,
            },
        ];
        assert_eq!(tap_props_placed(&anchors, 1000, [-1000.0, 0.0, 2000.0]), 0);
    }

    /// A baked prop of `scale_index` 14, whose cut falls at 256 m at the default lens, gets a
    /// `ScaleReach` group only when some eye puts its largest coordinate there or beyond.
    #[test]
    fn a_prop_carries_the_distance_cut_only_where_an_eye_reaches_it() {
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};
        let words = [
            OP_ID, 100, 0, 14, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN,
        ];
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let shape = decode_sod(&bytes, "SMALL", None, DecodeMode::Strict).expect("decode");
        assert_eq!(shape.decode().map(|d| d.header.scale_index), Some(14));
        let shapes = HashMap::from([(0x0300, shape)]);
        // One `SP_POS` at the origin, then an `SP_LEAF` of shape `0x0300`.
        let scenery: Vec<u8> = [0, 0, 0, 0, 0, 12, 10, 0x0300]
            .iter()
            .flat_map(|w: &i32| w.to_le_bytes())
            .collect();
        // The near eye keeps the millimetre shape above the sub-pixel cull.
        let reach_groups = |far: f32| -> Vec<VisibilityCondition> {
            let eyes = [[0.0, 0.0, 2.0], [0.0, 0.0, far]];
            let inputs = WorldInputs {
                anchors: &[],
                map: None,
                scenery: Some(scenery.as_slice().into()),
                view_eyes: &eyes,
                max_zoom: 1.0,
                lod_spans: &LodSpan::path(&eyes, 0, 0.804),
                scenery_detail: 1,
                anchored_shapes: &HashMap::new(),
                open_hills: &[],
                light: ShadeLight::default(),
            };
            let world = build_world(&inputs, &shapes).expect("a world");
            assert_eq!(world.props_placed, 1);
            world
                .ir
                .nodes
                .iter()
                .filter(|n| n.name == "WORLD_REACH")
                .map(|n| n.visibility)
                .collect()
        };
        assert!(reach_groups(255.0).is_empty());
        let [gate] = reach_groups(256.0)[..] else {
            panic!("one reach group past the cut");
        };
        let VisibilityCondition::ScaleReach { scale_index, .. } = gate else {
            panic!("a ScaleReach gate, not {gate:?}");
        };
        assert_eq!(scale_index, 14);
    }

    /// A placement of a shape with header flag bit 0 leaves the world mesh for the
    /// per-frame view-facing list; the others stay, each list in walk order.
    #[test]
    fn view_facing_props_are_split_from_the_baked_ones_in_walk_order() {
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};
        let words = [
            OP_ID, 100, 0, 0x0100, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24,
        ];
        let bytes: Vec<u8> = words
            .iter()
            .chain(&[OP_RETURN])
            .flat_map(|w| w.to_le_bytes())
            .collect();
        let tree = decode_sod(&bytes, "TREE", None, DecodeMode::Strict).expect("decode tree");
        let shapes = HashMap::from([(0x3A3, tree), (0x100, square_prop(None))]);
        let at = |shape, x, chain| Placement::bare(shape, [x, 0.0, 0.0], chain);
        let gate = LodGate {
            raw: [10, -20, 30],
            ext: 400,
            splitdist: 600,
            near: true,
        };
        let chains = [Vec::new(), vec![gate]];
        let props = [
            at(0x3A3, 1.0, 0),
            at(0x100, 2.0, 1),
            at(0x3A3, 3.0, 1),
            at(0x999, 4.0, 0),
        ];
        let (facing, fixed) = split_view_facing(&props, &shapes);
        let (drawn, nodes) = facing_props(&facing, &chains, 0.0);
        assert_eq!(
            drawn,
            vec![
                FacingProp {
                    shape: 0x3A3,
                    position: [1.0, 0.0, 0.0],
                    node: GateNode::ROOT,
                    reach: None,
                },
                FacingProp {
                    shape: 0x3A3,
                    position: [3.0, 0.0, 0.0],
                    node: 0,
                    reach: None,
                },
            ]
        );
        assert_eq!(
            nodes,
            vec![GateNode {
                gate: VisibilityCondition::LodBranch {
                    point: [-10.0, 20.0, 30.0],
                    ext: 400,
                    splitdist: 600,
                    near: true,
                },
                parent: GateNode::ROOT,
            }]
        );
        assert_eq!(fixed, vec![at(0x100, 2.0, 1), at(0x999, 4.0, 0)]);
    }

    /// Chains that share an outer branch share its node; the same gate under another parent is
    /// a node of its own, and every node follows its parent.
    #[test]
    fn chains_that_share_a_branch_share_its_gate_node() {
        let gate = |x| LodGate {
            raw: [x, 0, 0],
            ext: 400,
            splitdist: 600,
            near: true,
        };
        let (a, b, c) = (gate(1), gate(2), gate(3));
        let chains = [
            Vec::new(),
            vec![a],
            vec![a, b],
            vec![a, c],
            vec![b],
            vec![a, b],
        ];
        let props: Vec<_> = (0..6)
            .map(|chain| Placement::bare(0x3A3, [0.0; 3], chain))
            .collect();
        let (facing, nodes) = facing_props(&props, &chains, 0.0);
        let node_of: Vec<u32> = facing.iter().map(|p| p.node).collect();
        assert_eq!(node_of, [GateNode::ROOT, 0, 1, 2, 3, 1]);
        let parents: Vec<u32> = nodes.iter().map(|n| n.parent).collect();
        assert_eq!(parents, [GateNode::ROOT, 0, 0, GateNode::ROOT]);
        assert!(
            parents
                .iter()
                .enumerate()
                .all(|(i, &p)| p == GateNode::ROOT || (p as usize) < i)
        );
    }
}
