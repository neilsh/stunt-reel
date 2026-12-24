//! The film scene: the timeline bound to its shapes and world, and the frame it draws.

use crate::island_palette::IslandPalette;
use std::cell::RefCell;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;
use std::time::Duration;

use crate::clock::Instant;

use super::labels::ShapeNames;
use crate::anchor::{AnchorPoint, parse_anchor_table};
use crate::contracts::trajectory::DEFAULT_CAMERA_LENS;
use crate::contracts::{
    ActorTransform, BankVariables, CameraTransform, MaterialTable, PaletteControls, ShapeExtent,
    SodModelIr, palette::PALETTE_CONTROL_FULL,
};
use crate::credits::CreditLines;
use crate::flm::{FILM_RETAINED_BYTES_LIMIT, FilmTimeline, FlmError};
use crate::font::PFont;
use crate::link::LinkError;
use crate::sod::{AngleBank, ShadeLight, faces_view};
use crate::sprite::SpriteImage;
use crate::vfs::VfsError;
use crate::world::{
    Bake, GroundPlane, IslandFeatures, OpenHill, Placements, ProbeActor, PropClass, PropOpenModel,
    Rail, SceneryTree, ScnStop, SlotEntry, TapFailure, World, WorldInputs, WorldMesh,
    build_open_model_world, build_world_placed, drop_town_roads, generator_mesh, open_model_shape,
    place_props_among, scenery_shape_ids,
};

use super::bank::{PREVIOUS_FRAME_TICKS, RotorArm, angle_bank};
use super::blast::{
    BLAST_REST_METRES, BlastDraw, BlastGround, BlastSite, BlastWords, blast_solids, is_blast,
};
use super::detail::{CameraPath, DetailSource, DetailWorld, add_placed_extents};
use super::flown::{
    FLOWN_BLAST_SIZE, FlownActor, FlownBlast, blast_cel, replace_slot, water_index,
};
use super::impact::{IMPACT_DUST_SIZE, Impact, ImpactDraw, ImpactMotions, Impacts, last_painted};
use super::projection::{
    GateView, IDENTITY_MATRIX, OpenGates, ViewCamera, camera_heading, distance, facing_matrix,
    lifted, transform_point,
};
use super::shadow::ground_shadow;
use super::shape_override::{ActiveOverride, FIRST_SPARE_ID, OverrideTarget};
use super::shapes::{
    ArchiveShapes, RelitShapes, ShapeSource, SkippedChunk, decode_archive_shapes_painted,
    decode_res_shapes_among,
};
use super::smoke::{SmokeColumn, SmokeDraw, SmokePuff, is_smoke, smoke_column};
use super::spinner::SpinClock;
use super::sprite::{cel_blend, sprite_gate_open};

/// Film ticks between the frame drawn and the drawn frame whose slot position the shadow
/// probe sweeps from (slot `+0x24..+0x2F`, `research/playone-exe/film-load.md` section 5).
///
/// One tick, the commonest spacing of a frame that draws a new tick under the capture harness;
/// 2-tick frames also occur and larger gaps are not ruled out
/// (`research/playone-exe/angle-bank.md` section 2). A frame redrawing the same tick has no
/// motion to sweep. Separate from [`PREVIOUS_FRAME_TICKS`], whose 0 suits the angle bank only.
const SHADOW_PROBE_PREVIOUS_TICKS: f32 = 1.0;

/// Raw bytes of the files that make up one film scene; the caller locates and reads them.
#[derive(Clone, Copy, Debug)]
pub struct SceneInputs<'a> {
    /// `.FLM` film bytes.
    pub film: &'a [u8],
    /// Where the shapes come from, if anywhere.
    pub shapes: Option<ShapeSource<'a>>,
    /// `ANCHORPT.DAT` bytes: the table `OP_TAP` and the terrain resolve against.
    pub anchors: Option<&'a [u8]>,
    /// Where the scene's world comes from.
    pub world: WorldSource<'a>,
    /// Whether the actors' shapes are decoded painted in display-list order, as the parity
    /// look draws them
    /// (`docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md`).
    pub paint_actors: bool,
    /// Boxes drawn for actor shapes the shape source does not supply, by shape id; an actor
    /// shape missing from both draws a 1 m box, even when the slice is empty. `None` leaves
    /// such actors undrawn.
    pub open_model_props: Option<&'a [PropOpenModel]>,
}

impl<'a> SceneInputs<'a> {
    /// The game's island of [`Self::world`]; the empty one for the features island.
    fn placed(&self) -> PlacedIsland<'a> {
        match self.world {
            WorldSource::Placed(island) => island,
            WorldSource::Features(_) => PlacedIsland::default(),
        }
    }
}

/// Where a film scene's world comes from.
#[derive(Clone, Copy, Debug)]
pub enum WorldSource<'a> {
    /// The game's island, placed by its map and scenery tree.
    Placed(PlacedIsland<'a>),
    /// The clean-room open-model island, built from its features alone
    /// (`world::build_open_model_world`).
    Features(&'a IslandFeatures),
}

impl Default for WorldSource<'_> {
    fn default() -> Self {
        Self::Placed(PlacedIsland::default())
    }
}

/// The game's island as a film scene places it.
#[derive(Clone, Copy, Debug)]
pub struct PlacedIsland<'a> {
    /// `MAP.BIN` bytes (terrain patches).
    pub map: Option<&'a [u8]>,
    /// The scenery tree: prop placements, and for an `Image` tree the ground, `map` ignored.
    pub scenery: Option<SceneryTree<'a>>,
    /// How many times `PLAYONE`'s level of detail the scenery draws at: 1 is `PLAYONE`'s
    /// (`WorldInputs::scenery_detail`).
    pub scenery_detail: u8,
    /// Open models for the shapes the scenery tree places, by shape id, used only when
    /// `shapes` is `None`; only ids the tree places take theirs, and a placed id with no row is
    /// not placed. Its row wins over [`SceneInputs::open_model_props`] for an id that is both a
    /// placed shape and an actor's.
    pub models: &'a [PropOpenModel],
    /// Open models of the `OP_TAP` hills, drawn from `anchors` where the tree places a hill
    /// whose shape `shapes` does not supply (issue #1928).
    pub hills: &'a [OpenHill],
}

/// No map, scenery or open models, at `PLAYONE`'s scenery detail.
impl Default for PlacedIsland<'_> {
    fn default() -> Self {
        Self {
            map: None,
            scenery: None,
            scenery_detail: 1,
            models: &[],
            hills: &[],
        }
    }
}

/// Why a film scene could not be built.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SceneError {
    /// The film header was unreadable.
    #[error("film: {0}")]
    Film(FlmError),
    /// The `.ALL` archive container was malformed.
    #[error("archive: {0}")]
    Archive(VfsError),
    /// The `RES` files do not form one shape set: two share an index, or one has too many
    /// items.
    #[error("RES files: {0}")]
    Res(LinkError),
}

/// Size and extent of the built static world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldStats {
    /// Terrain patches placed.
    pub terrain_patches: usize,
    /// Distinct static props placed.
    pub props_placed: usize,
    /// Extent of the world mesh in `[I1]` metres.
    pub bounds: ShapeExtent,
    /// Why the `SCENERY.scn` walk ended early (cycle, budget, depth or a malformed node);
    /// `None` when it ran to the end or there was no scenery.
    pub scenery_stop: Option<ScnStop>,
}

/// What happened while loading a scene: data for the caller to print or assert on.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneReport {
    /// Chunks that failed to decode and were dropped.
    pub skipped: Vec<SkippedChunk>,
    /// True when a non-empty anchor table was supplied.
    pub anchors_loaded: bool,
    /// Why film decoding stopped before the epilogue; `None` for a complete film.
    pub film_stop: Option<FlmError>,
    /// Statistics of the built world; `None` when there is no world.
    pub world: Option<WorldStats>,
    /// Placed `OP_TAP` shapes the world drew partly or not at all ([`World::tap_failures`]).
    pub tap_failures: Vec<TapFailure>,
    /// Open-model materials past the scene's [`MATERIAL_SLOTS`](crate::contracts::MATERIAL_SLOTS),
    /// whose faces do not glow.
    pub materials_dropped: usize,
}

/// Highest a car, train or plane open-model box's floor may ride above the flat open-model ground and still be
/// lowered onto it: the film drives it on the island's own, slightly raised, ground.
const MAX_GROUND_GAP: f32 = 0.6;

/// Adds an open-model box for each of `actors` that `shapes` lacks: its row of `props`, else a
/// 1 m `other` wireframe box (a shape with no data, such as a film's own custom shape whose
/// `.ALL` is missing). Shape 0, which every film's empty slots name, gets none. A car, train or plane
/// model whose lowest point, turned and placed by each of its film poses (`poses`, by shape),
/// stays up to [`MAX_GROUND_GAP`] above `y = 0` is brought down to it, so its wheels touch the
/// flat open-model ground at the attitude the film rests it in (a taildragger's raised nose): a
/// car or train box's floor is stretched down, a plane's whole box is lowered, since stretching
/// a pitched plane would grow it well past the game's.
fn fill_open_model_shapes(
    shapes: &mut HashMap<u16, SodModelIr>,
    actors: &HashSet<u16>,
    props: &[PropOpenModel],
    poses: &HashMap<u16, Vec<[f32; 16]>>,
) {
    for &id in actors.iter().filter(|&&id| id != 0) {
        if let Entry::Vacant(slot) = shapes.entry(id) {
            let fallback = PropOpenModel {
                id,
                min: [-0.5, 0.0, -0.5],
                max: [0.5, 1.0, 0.5],
                class: PropClass::Other,
                solid: false,
                pass_through: false,
                hide_inside: None,
                flat: false,
                sprite: false,
                plane: None,
                mesh: generator_mesh("wireframe"),
                colour: None,
                dressing: None,
                scatter: None,
            };
            let prop = props.iter().find(|p| p.id == id).unwrap_or(&fallback);
            let poses = poses.get(&id).map_or(&[][..], Vec::as_slice);
            slot.insert(grounded_open_shape(prop, poses));
        }
    }
}

/// `prop`'s model for an actor posed by `poses`, a car, train or plane brought down to the
/// ground as [`fill_open_model_shapes`] describes.
fn grounded_open_shape(prop: &PropOpenModel, poses: &[[f32; 16]]) -> SodModelIr {
    let wheeled = matches!(
        prop.class,
        PropClass::Car | PropClass::Train | PropClass::Plane
    );
    let mut shape = open_model_shape(prop);
    if wheeled && (prop.mesh.is_some() || prop.plane.is_some()) {
        let gap = lowest_point(&shape, poses);
        if gap > 0.0 && gap <= MAX_GROUND_GAP {
            // Moving the box moves the turned floor by less than the gap, so a few rounds
            // close what one leaves.
            let mut grounded = prop.clone();
            let mut gap = gap;
            for _ in 0..GROUNDING_ROUNDS {
                grounded.min[1] -= gap;
                if prop.class == PropClass::Plane {
                    grounded.max[1] -= gap;
                }
                shape = open_model_shape(&grounded);
                gap = lowest_point(&shape, poses);
                if gap.abs() < GROUNDING_TOLERANCE {
                    break;
                }
            }
        }
    }
    shape
}

/// The world matrices each actor shape of `timeline` is posed by, over the whole film.
fn actor_poses(
    timeline: &FilmTimeline,
    wanted: impl Fn(u16) -> bool,
) -> HashMap<u16, Vec<[f32; 16]>> {
    let mut poses: HashMap<u16, Vec<[f32; 16]>> = HashMap::new();
    let actors = timeline.slices().iter().flat_map(|s| &s.record.actors);
    for actor in actors.filter(|a| wanted(a.shape_id)) {
        poses
            .entry(actor.shape_id)
            .or_default()
            .push(actor.compute_world_matrix());
    }
    poses
}

/// Moves every shape's materials into `table` in id order, so a scene numbers them the same way
/// on every load; returns how many did not fit.
fn adopt_materials(table: &mut MaterialTable, shapes: &mut HashMap<u16, SodModelIr>) -> usize {
    let mut lit: Vec<(u16, &mut SodModelIr)> = shapes
        .iter_mut()
        .filter(|(_, ir)| !ir.materials.is_empty())
        .map(|(id, ir)| (*id, ir))
        .collect();
    lit.sort_unstable_by_key(|(id, _)| *id);
    lit.into_iter()
        .fold(0, |n, (_, ir)| n.saturating_add(table.adopt(ir)))
}

/// Most stretches [`fill_open_model_shapes`] makes to ground one model.
const GROUNDING_ROUNDS: usize = 4;
/// A grounded model's floor is this close to `y = 0`, in `[I1]` metres.
const GROUNDING_TOLERANCE: f32 = 0.005;

/// The lowest world `y` of `shape`'s vertices over `poses` (actor world matrices, column-major);
/// infinite with no pose or vertex.
fn lowest_point(shape: &SodModelIr, poses: &[[f32; 16]]) -> f32 {
    // Only a matrix's second row reaches `y`, and an actor standing still repeats its own.
    let mut rows: Vec<[u32; 4]> = poses
        .iter()
        .map(|m| [m[1], m[5], m[9], m[13]].map(f32::to_bits))
        .collect();
    rows.sort_unstable();
    rows.dedup();
    rows.iter()
        .flat_map(|row| {
            let [a, b, c, d] = row.map(f32::from_bits);
            shape.vertices.iter().map(move |v| {
                let [x, y, z] = v.position;
                a * x + b * y + c * z + d
            })
        })
        .fold(f32::INFINITY, f32::min)
}

/// Width of the road an open-model car's ground track lays down, in `[I1]` metres.
const CAR_ROAD_WIDTH: f32 = 3.0;
/// Track points closer than this to the last kept one are dropped.
const CAR_ROAD_STEP: f32 = 4.0;
/// Highest a car may be and still count as on the ground.
const CAR_ROAD_MAX_Y: f32 = 1.5;
/// How far a car road runs on past each end of its track, so it doesn't stop under the car.
const CAR_ROAD_RUN_ON: f32 = 30.0;

/// A road strip along each car actor's ground track (as `Rail`s of [`CAR_ROAD_WIDTH`]), from
/// its positions at most [`CAR_ROAD_MAX_Y`] high, thinned to [`CAR_ROAD_STEP`]; a track breaks
/// where the car leaves the ground.
/// Roads that close earlier come first, in time order; those still open at the end follow
/// in actor-id order, so the result is the same on every run.
fn car_roads(timeline: &FilmTimeline, props: &[PropOpenModel]) -> Vec<Rail> {
    let is_car = |id: u16| {
        props
            .iter()
            .any(|p| p.id == id && p.class == PropClass::Car)
    };
    let mut open: BTreeMap<u32, Vec<[f32; 2]>> = BTreeMap::new();
    let mut roads = Vec::new();
    for slice in timeline.slices() {
        for actor in &slice.record.actors {
            if !is_car(actor.shape_id) {
                continue;
            }
            let [x, y, z] = actor.position_meters;
            if y > CAR_ROAD_MAX_Y {
                if let Some(points) = open.remove(&actor.actor_id) {
                    roads.push(points);
                }
                continue;
            }
            let points = open.entry(actor.actor_id).or_default();
            // The last point always follows the car; it is kept once the car is a step past it.
            match points.as_mut_slice() {
                [.., [px, pz], last] if (x - *px).hypot(z - *pz) < CAR_ROAD_STEP => {
                    *last = [x, z];
                }
                _ => points.push([x, z]),
            }
        }
    }
    roads.extend(open.into_values());
    roads
        .into_iter()
        .filter_map(|mut points| {
            run_on(&mut points);
            (points.len() >= 2).then_some(points)
        })
        .map(|points| Rail {
            points,
            width: CAR_ROAD_WIDTH,
        })
        .collect()
}

/// Extends both ends of a road by [`CAR_ROAD_RUN_ON`] along its end segments.
fn run_on(points: &mut [[f32; 2]]) {
    let extend = |end: [f32; 2], inner: [f32; 2]| {
        let (dx, dz) = (end[0] - inner[0], end[1] - inner[1]);
        let len = dx.hypot(dz);
        if len < 0.01 {
            return end;
        }
        let k = CAR_ROAD_RUN_ON / len;
        [end[0] + dx * k, end[1] + dz * k]
    };
    if let [first, second, ..] = points {
        *first = extend(*first, *second);
    }
    if let [.., inner, last] = points {
        *last = extend(*last, *inner);
    }
}

/// The shapes a `--game` scene decodes, among the `present` ids of its `RES` items, and the
/// placements of the walk that chose them: its actors' shapes and those the scenery walk
/// `place` places when every present shape counts as placeable, or `None` (all of them) when
/// that walk records a stop.
///
/// The world places only shapes the walk places, and nothing else draws a shape, so the rest
/// would be decoded for nothing: decoding all 2,516 of the game's shapes was most of
/// `--game`'s extra start-up (`research/makeone-exe/superset.md` section 2). The walk reads a
/// shape only for whether it is placeable, so when every shape it places decodes (the caller
/// checks), it walks the same with the decoded shapes, and the world can take its placements.
/// A walk that halted may have been charged for a shape it did not place, hence every shape
/// then.
fn wanted_shapes(
    present: &HashSet<u16>,
    actor_shapes: &HashSet<u16>,
    scenery: Option<SceneryTree<'_>>,
    place: impl FnOnce(SceneryTree<'_>, &HashSet<u16>) -> Placements,
) -> (Option<HashSet<u16>>, Option<Placements>) {
    let mut wanted = actor_shapes.clone();
    let Some(bytes) = scenery else {
        return (Some(wanted), None);
    };
    let placements = place(bytes, present);
    if placements.stop.is_some() {
        return (None, None);
    }
    wanted.extend(placements.props.iter().map(|p| p.shape));
    (Some(wanted), Some(placements))
}

/// `[I1]` metres in the DOS axes the scenery tree and `PLAYONE`'s walks use; the map is its
/// own inverse.
fn dos_axes(p: [f32; 3]) -> [f32; 3] {
    [-p[0], -p[1], p[2]]
}

/// What an [`ActorDraw`] draws for: an identity that stays the same from tick to tick, while a
/// draw's index in [`SceneFrame::actors`] does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DrawSource {
    /// A film slot, by [`ActorTransform::actor_id`].
    Actor(u32),
    /// A view-facing prop, by its index into [`World::view_facing`].
    ViewFacing(usize),
    /// The loose model a scene bound with no actors draws at the origin.
    Origin,
}

/// One drawable actor in a [`SceneFrame`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorDraw {
    /// The slot, prop or loose model this draw belongs to.
    pub source: DrawSource,
    /// Key of the shape to draw, as accepted by [`FilmScene::shape`].
    pub shape_id: u16,
    /// Column-major model-to-world matrix in `[I1]`.
    pub world_matrix: [f32; 16],
    /// The slot's position in world `[I1]` metres, where `PLAYONE` queues the actor's
    /// pending-list entry (image `0x1A90`); [`Self::world_matrix`]'s origin lies off it by
    /// the shape's ground offset.
    pub position: [f32; 3],
    /// Visibility state mask of the actor at this tick.
    pub state_mask: u16,
    /// Distance in metres from the camera eye to the actor position.
    pub distance: f32,
    /// Model-to-world matrix of the actor's ground shadow, when its slot casts one
    /// (`SIF_SHADOW`): the actor flattened straight down onto the ground plane under its
    /// origin and lifted by the `[I5]` decal displacement. The shadow is the same shape
    /// drawn again through this matrix in palette index 0 (`research/playone-exe/actor-shadow.md`).
    pub shadow_matrix: Option<[f32; 16]>,
    /// True for the view slot's draw: PLAYONE draws its shadow but not the actor (image
    /// `0x1E26`), so a renderer draws only [`Self::shadow_matrix`] and no sprite.
    pub shadow_only: bool,
    /// The light `OP_SHADES` shades the shape's normals against for this draw: the world
    /// light turned by the actor's rotation ([`ShadeLight::for_actor`]), the world light for
    /// a view-facing draw. A renderer decodes the shape again under it
    /// ([`FilmScene::relit_shapes`]) when it differs from the light the scene decoded under.
    pub light: ShadeLight,
    /// The angle-bank words the shape's `OP_ROTX`, `OP_ROTY` and `OP_ROTZ` read at this tick,
    /// every other word 0 ([`AngleBank::only`]). A renderer decodes the shape again in this
    /// pose ([`FilmScene::relit_shapes`]) unless it is [`AngleBank::REST`], the pose the scene
    /// decoded.
    pub bank: AngleBank,
}

/// One image an actor's shape draws in screen space (`OP_ANIMATE`) in a [`SceneFrame`].
///
/// `PLAYONE` blits it as a square `size` across at the anchor's projected point, palette
/// index 0 transparent, with no depth test of its own (`research/playone-exe/sod-animate.md`),
/// at its slot's place in the scenery walk ([`Self::after`]).
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteDraw {
    /// Image resource of the frame, a key of [`FilmScene::image`].
    pub image_id: u16,
    /// Centre of the square in world `[I1]` metres.
    pub centre: [f32; 3],
    /// Side of the square in metres.
    pub size: f32,
    /// Index into [`SceneFrame::actors`] of the actor whose shape draws it, or of the flown
    /// plane whose explosion it is (`usize::MAX` when that plane is not drawn).
    pub actor: usize,
    /// The world's placements the scenery walk draws after this sprite's slot, as ascending
    /// indices into [`World::placements`]' records, only those the world draws
    /// ([`crate::world::PlacementRecords::slot_order`]; `research/playone-exe/scene-walk-actors.md`).
    /// `None` when the walk gives the slot no place: no world, no header or open-model sprite
    /// extent for the slot's extent, or a node on its path that drops it; and for a flown
    /// plane's explosion.
    pub after: Option<Vec<u32>>,
    /// The neighbouring frame the modern look fades this one with, by how far the bank word
    /// has gone through it; `None` for no fade. The other looks draw [`Self::image_id`] alone.
    pub blend: Option<CelBlend>,
}

/// The frame a [`SpriteDraw`] fades with, and its share.
///
/// Near a frame switch the sprite shows both frames, the drawn one at least half, so the cels
/// cross-fade instead of stepping; the share is a function of the tick's bank word, so a tick
/// fades the same every time (`[I4]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CelBlend {
    /// Image resource of the neighbouring frame, a key of [`FilmScene::image`].
    pub image_id: u16,
    /// The neighbouring frame's share, in `(0, 0.5]`; the drawn frame takes the rest.
    pub weight: f32,
}

/// Everything to draw at one tick.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneFrame {
    /// Sampled film tick (50 Hz, fractional for sub-tick interpolation `[I4]`).
    pub tick: f32,
    /// Lens-zoomed camera at this tick.
    pub view: ViewCamera,
    /// The view camera's lens word at this tick, which also scales the scenery's
    /// level-of-detail switch ([`CameraTransform::lod_keeps_subtree`]).
    pub lens: u16,
    /// True when [`FilmScene::world`] should be drawn with an identity transform.
    pub world: bool,
    /// One draw per actor whose shape is in the table, the view slot's a shadow alone
    /// ([`ActorDraw::shadow_only`]). Actors sharing a shape each get their own draw; there is
    /// no de-duplication.
    pub actors: Vec<ActorDraw>,
    /// The images the actors' shapes draw at this tick, and a flown plane's explosion, in
    /// actor order.
    pub sprites: Vec<SpriteDraw>,
    /// The explosions among the actors' `OP_ANIMATE`s whose gate is open, drawn cel or not
    /// ([`BlastDraw`], #1719 spike), and a flown plane's, in actor order.
    pub blasts: Vec<BlastDraw>,
    /// The smoke columns among the actors' `OP_ANIMATE`s whose gate is open, drawn cel or not
    /// ([`SmokeDraw`]), in actor order.
    pub smoke: Vec<SmokeDraw>,
    /// The ground impacts whose dust is up at this tick ([`ImpactDraw`]), in tick order.
    pub impacts: Vec<ImpactDraw>,
    /// One draw per [`World::view_facing`] prop whose shape is in the table, turned with
    /// this tick's camera heading; drawn as props, never with a shadow.
    pub view_facing: Vec<ActorDraw>,
    /// Film variables the palette is built from at this tick.
    pub palette: PaletteControls,
    /// Credits text on screen at this tick (`0x99` until `0x98`), drawn over the scene.
    pub credits: Option<CreditLines>,
    /// Each terrain patch's place in the order the scenery walk from this tick's eye paints
    /// them, by [`World::terrain_runs`]' areas ([`crate::world::GroundOrder::ranks`]); empty without a world.
    pub terrain_ranks: Vec<u16>,
    /// Film var 10 and its rate, which turn the actors' rotors and propellers.
    pub spin: SpinClock,
}

/// An explosion [`FilmScene::sprite_draws`] found, before [`FilmScene::blasts`] places it.
#[derive(Debug, Clone, Copy)]
struct FoundBlast {
    slot: super::blast::BlastSlot,
    actor: usize,
    ordinal: u16,
    centre: [f32; 3],
    size: f32,
    word: u16,
    image_id: Option<u16>,
    /// The age when the caller knows it; `None` reads it from the film's words.
    age: Option<f32>,
}

/// A smoke puff [`FilmScene::sprite_draws`] found, before [`FilmScene::smoke`] gathers it into
/// its column: the slot's actor id, its draw's index and the puff.
type FoundPuff = (u32, usize, SmokePuff);

/// Where a load's static world comes from.
#[derive(Debug, Clone)]
pub enum WorldFrom {
    /// The load builds it.
    Build,
    /// The world, mesh and all, of an earlier load of the same film, shapes and island.
    Resident(Box<World>),
    /// The scene has none: for a load that only wants its [`DetailSource`].
    Nothing,
    /// The load builds it, seen also from these cameras.
    ///
    /// They are not the film's: they widen what the world places and which `RES` shapes are
    /// decoded, but join no detail window. The features island ignores them.
    Around(Vec<CameraTransform>),
}

/// What [`FilmScene::load_building`] built its world from, for a [`DetailSource`].
struct BuiltFrom<'a> {
    anchors: Vec<AnchorPoint>,
    /// Every decoded shape, before [`FilmScene::drawn_only`] cuts them.
    shapes: &'a HashMap<u16, SodModelIr>,
    anchored: HashMap<u16, Vec<u8>>,
    light: ShadeLight,
    cameras: Vec<CameraTransform>,
}

/// A film with the shapes and static world it plays against.
#[derive(Debug, Clone)]
pub struct FilmScene {
    timeline: FilmTimeline,
    pub(super) shapes: HashMap<u16, SodModelIr>,
    world: Option<World>,
    /// The indices into [`World::view_facing`] of the props whose shape is in `shapes`, in
    /// order; rebuilt by [`Self::index_facing`] whenever `shapes` or the world changes.
    facing: Vec<usize>,
    /// Set for a loose model bound with no actors in the film: drawn at the origin.
    origin_shape: Option<u16>,
    /// `PFONT.BIN`, read from the corpus beside the film, for the credits overlay.
    font: Option<PFont>,
    /// Names of the prop shapes, for the diagnostic look's labels; empty unless given.
    shape_names: ShapeNames,
    /// Extents of the world's placed shapes that [`Self::drawn_only`] dropped, for the labels.
    placed_extents: HashMap<u16, ShapeExtent>,
    /// Frames of the shapes' sprites, by resource id.
    images: HashMap<u16, SpriteImage>,
    /// The open-model island's palette, applied over every frame's film palette; `None` keeps
    /// the game's.
    island_palette: Option<IslandPalette>,
    /// The materials every shape's and the world's [`SodVertex::surface`](crate::contracts::SodVertex::surface) slots name.
    pub(super) materials: MaterialTable,
    /// The actors' shape streams, to decode again under each actor's light.
    pub(super) relit: RelitShapes,
    /// The one occurrence drawn from another version of its shape ([`Self::set_override`]).
    pub(super) overridden: Option<ActiveOverride>,
    /// The next spare shape id an override tries.
    pub(super) next_spare: u16,
    /// Wall-clock time [`Self::load_with_timeline`] spent building the world, the scenery walk
    /// included even when choosing the shapes to decode ran it; zero for a scene
    /// built any other way. Read by `stuntreel --report-timing` only.
    world_build: Duration,
    /// Whether frames carry their explosions ([`SceneFrame::blasts`]); set by
    /// [`Self::with_blasts`].
    blasts: bool,
    /// Whether frames carry their smoke columns ([`SceneFrame::smoke`]); set by
    /// [`Self::with_smoke`].
    smoke: bool,
    /// What the explosions read every frame, built on the first frame that has any.
    blast_cache: OnceLock<BlastCache>,
    /// Whether frames carry their ground impacts ([`SceneFrame::impacts`]); set by
    /// [`Self::with_impacts`].
    impacts: bool,
    /// The scene's ground impacts, built on the first frame that asks.
    impact_cache: OnceLock<Impacts>,
    /// What the impacts are worked out from but the ground, kept across a world swap.
    impact_motions: OnceLock<ImpactMotions>,
}

/// Ticks over which [`SpinClock::step`] averages var 10's change: a film's slices hold var 10
/// still for a few ticks at times, which a one-tick change would read as a stopped rotor.
const SPIN_WINDOW_TICKS: u16 = 16;

/// What a scene's explosions read every frame: each slot's ages and each shape's extent.
#[derive(Debug, Clone)]
struct BlastCache {
    words: BlastWords,
    extents: BTreeMap<u16, ShapeExtent>,
}

/// The film variables one frame's angle banks are filled from, and the arm it draws.
#[derive(Debug, Clone, Copy)]
struct FrameBanks {
    /// Film variables 10 and 12 at the frame drawn.
    now: BankVariables,
    /// At the `PLAYONE` frame before it.
    previous: BankVariables,
    /// At the frame word `0x12` measures var 10's change from.
    change_from: BankVariables,
    /// The arm that replaces word `0x12`, if one is named.
    arm: Option<RotorArm>,
}

impl FrameBanks {
    /// The angle bank of an actor whose `.FLM` animate value is `animate` at film tick `tick`:
    /// [`angle_bank`], with word `0x12` [`RotorArm::word`] when an arm is named.
    fn at(self, tick: f32, animate: u16) -> AngleBank {
        let bank = angle_bank(tick, animate, self.now, self.previous, self.change_from);
        self.arm
            .map_or(bank, |arm| bank.with(RotorArm::OPERAND, arm.word()))
    }
}
impl FilmScene {
    /// Assembles a scene from already-built parts.
    #[must_use]
    pub fn new(
        timeline: FilmTimeline,
        mut shapes: HashMap<u16, SodModelIr>,
        mut world: Option<World>,
    ) -> Self {
        let mut materials = MaterialTable::default();
        adopt_materials(&mut materials, &mut shapes);
        if let Some(world) = &mut world {
            materials.adopt(&mut world.ir);
        }
        let mut scene = Self {
            timeline,
            shapes,
            world,
            facing: Vec::new(),
            origin_shape: None,
            font: None,
            shape_names: ShapeNames::default(),
            placed_extents: HashMap::new(),
            images: HashMap::new(),
            island_palette: None,
            materials,
            relit: RelitShapes::default(),
            overridden: None,
            next_spare: FIRST_SPARE_ID,
            world_build: Duration::ZERO,
            blasts: false,
            smoke: false,
            blast_cache: OnceLock::new(),
            impacts: false,
            impact_cache: OnceLock::new(),
            impact_motions: OnceLock::new(),
        };
        scene.index_facing();
        scene
    }

    /// Rebuilds [`Self::facing`] from `shapes` and the world's view-facing props.
    fn index_facing(&mut self) {
        self.facing = self
            .world
            .iter()
            .flat_map(|w| &w.view_facing)
            .enumerate()
            .filter(|(_, prop)| self.shapes.contains_key(&prop.shape))
            .map(|(index, _)| index)
            .collect();
    }

    /// Lights each actor by its own rotation, decoding its shape again from `relit`; without
    /// it every actor keeps the shape as the scene decoded it.
    #[must_use]
    pub fn with_relit_shapes(mut self, relit: RelitShapes) -> Self {
        self.relit = relit;
        self
    }

    /// Makes each frame carry its explosions ([`SceneFrame::blasts`]), which only the modern
    /// look's particles read; without it the list stays empty and costs nothing.
    #[must_use]
    pub fn with_blasts(mut self) -> Self {
        self.blasts = true;
        self
    }

    /// Makes each frame carry its ground impacts ([`SceneFrame::impacts`]), which only the
    /// modern look's dust reads; without it the list stays empty and costs nothing.
    #[must_use]
    pub fn with_impacts(mut self) -> Self {
        self.impacts = true;
        self
    }

    /// The scene's ground impacts ([`Impacts::new`]), built once a world.
    pub fn impacts(&self) -> &Impacts {
        self.impact_cache.get_or_init(|| {
            self.impact_motions().over(|p| {
                let [x, y, z] = p;
                let plane = self
                    .world
                    .as_ref()
                    .map_or(GroundPlane::LEVEL_ZERO, |w| w.ground_plane(x, z, y));
                let [nx, ny, nz] = plane.normal;
                (ny.abs() > 1e-4).then(|| (plane.offset - nx * x - nz * z) / ny)
            })
        })
    }

    /// The timeline's impact motions, built once: each tick of the film is sampled for them.
    /// They stay true across a world swap because every actor shape they took an extent from is
    /// held as it was ([`Self::adopt_detail_shapes`] replaces none), and a window's shapes come
    /// from the load's own, so it adds none an actor uses.
    fn impact_motions(&self) -> &ImpactMotions {
        self.impact_motions.get_or_init(|| {
            // Every actor of every tick asks for its shape's extent, so each shape's extent is
            // computed once; it is a pure function of the shape, so the output is identical.
            let extents: RefCell<HashMap<u16, Option<ShapeExtent>>> = RefCell::new(HashMap::new());
            ImpactMotions::new(&self.timeline, |actor| {
                let shape = self.shapes.get(&actor.shape_id)?;
                let extent = *extents
                    .borrow_mut()
                    .entry(actor.shape_id)
                    .or_insert_with(|| shape.extent());
                let extent = extent?;
                let matrix = lifted(actor.compute_world_matrix(), shape);
                let ([x0, y0, z0], [x1, y1, z1]) = (extent.min, extent.max);
                let lowest = [x0, x1]
                    .into_iter()
                    .flat_map(|x| [y0, y1].into_iter().map(move |y| (x, y)))
                    .flat_map(|(x, y)| [z0, z1].into_iter().map(move |z| [x, y, z]))
                    .map(|corner| transform_point(&matrix, corner)[1])
                    .fold(f32::INFINITY, f32::min);
                Some((lowest, extent.radius))
            })
        })
    }

    /// Makes each frame carry its smoke columns ([`SceneFrame::smoke`]), which only the modern
    /// look's particles read; without it the list stays empty and costs nothing.
    #[must_use]
    pub fn with_smoke(mut self) -> Self {
        self.smoke = true;
        self
    }

    /// The actors' shape streams and the world light the scene's shapes were decoded under.
    #[must_use]
    pub fn relit_shapes(&self) -> &RelitShapes {
        &self.relit
    }

    /// Draws the shapes' sprites with `images`, keyed by resource id; without them a scene
    /// carries no sprite draws.
    #[must_use]
    pub fn with_images(mut self, images: HashMap<u16, SpriteImage>) -> Self {
        self.images = images;
        self
    }

    /// Draws the scene in `palette` over the film's own (issue #1949).
    #[must_use]
    pub fn with_island_palette(mut self, palette: IslandPalette) -> Self {
        self.island_palette = Some(palette);
        self
    }

    /// The materials the scene's vertices name by [`SodVertex::surface`](crate::contracts::SodVertex::surface).
    #[must_use]
    pub const fn materials(&self) -> &MaterialTable {
        &self.materials
    }

    /// The open-model island's palette, when the scene draws in one.
    #[must_use]
    pub fn island_palette(&self) -> Option<&IslandPalette> {
        self.island_palette.as_ref()
    }

    /// Records how long the world took to build.
    #[must_use]
    fn with_world_build(mut self, world_build: Duration) -> Self {
        self.world_build = world_build;
        self
    }

    /// How long [`Self::load_with_timeline`] spent building the world: zero for a scene built
    /// by [`Self::new`] or [`Self::with_single_model`], or loaded without building one.
    #[must_use]
    pub fn world_build(&self) -> Duration {
        self.world_build
    }

    /// The image with resource id `id`, if the scene has it.
    #[must_use]
    pub fn image(&self, id: u16) -> Option<&SpriteImage> {
        self.images.get(&id)
    }

    /// Every sprite image with its resource id, in no particular order.
    pub fn images(&self) -> impl Iterator<Item = (u16, &SpriteImage)> {
        self.images.iter().map(|(id, image)| (*id, image))
    }

    /// Draws credits with `font`; without one a scene carries credits but draws none.
    #[must_use]
    pub fn with_font(mut self, font: PFont) -> Self {
        self.font = Some(font);
        self
    }

    /// The credits font, if one was given.
    #[must_use]
    pub fn font(&self) -> Option<&PFont> {
        self.font.as_ref()
    }

    /// Names the shapes for the diagnostic look's labels; without them labels read `ARCHIVE #N`.
    #[must_use]
    pub fn with_shape_names(mut self, names: ShapeNames) -> Self {
        self.shape_names = names;
        self
    }

    /// The shape names given to [`Self::with_shape_names`].
    #[must_use]
    pub fn shape_names(&self) -> &ShapeNames {
        &self.shape_names
    }

    /// Builds a scene around one loose model that has no archive.
    ///
    /// The model is keyed under the first actor other than the view slot with a nonzero
    /// `shape_id` at the first keyframe, falling back to the first such actor. A film with no
    /// such actor there gets a single draw at the origin with an identity matrix whenever a
    /// frame has none.
    #[must_use]
    pub fn with_single_model(timeline: FilmTimeline, model: SodModelIr) -> Self {
        let actors = timeline
            .slices()
            .first()
            .map_or(&[][..], |slice| slice.record.actors.as_slice());
        let mut drawn = actors.iter().filter(|a| !a.view);
        let bound = drawn
            .clone()
            .find(|a| a.shape_id != 0)
            .or_else(|| drawn.next())
            .map(|a| a.shape_id);
        let key = bound.unwrap_or(0);
        let mut scene = Self::new(timeline, HashMap::from([(key, model)]), None);
        if bound.is_none() {
            scene.origin_shape = Some(key);
        }
        scene
    }

    /// Parses `inputs` into a scene plus a report of what loaded.
    ///
    /// Per-chunk decode failures, partial shapes and a truncated film are reported in the
    /// [`SceneReport`], not fatal. Anchors, map and scenery are optional.
    ///
    /// # Errors
    /// Returns [`SceneError::Film`] if `inputs.film` fails [`FilmTimeline::from_bytes`] or
    /// hits the retained-state ceiling, and otherwise the errors of
    /// [`Self::load_with_timeline`].
    pub fn load(inputs: &SceneInputs<'_>) -> Result<(Self, SceneReport), SceneError> {
        Self::load_within(inputs, FILM_RETAINED_BYTES_LIMIT)
    }

    /// Like [`Self::load`], with an injectable retained-state ceiling in bytes.
    ///
    /// # Errors
    /// Returns [`SceneError::Film`] if `inputs.film` fails to parse or hits the ceiling.
    pub(crate) fn load_within(
        inputs: &SceneInputs<'_>,
        limit: usize,
    ) -> Result<(Self, SceneReport), SceneError> {
        let timeline = FilmTimeline::from_bytes_within(inputs.film, limit)
            .and_then(FilmTimeline::within_limit)
            .map_err(SceneError::Film)?;
        Self::load_with_timeline(timeline, inputs)
    }

    /// Like [`Self::load`], but plays an already-built `timeline`; `inputs.film` is ignored.
    ///
    /// For callers that supply their own timeline (e.g. a synthetic one) yet still want the
    /// archive shapes and world.
    ///
    /// # Errors
    /// Returns [`SceneError::Archive`] if `inputs.shapes` is an archive that is not a
    /// well-formed `.ALL` container, and [`SceneError::Res`] if it is `RES` files that
    /// [`decode_res_shapes`](super::decode_res_shapes) refuses. Never returns [`SceneError::Film`], since `timeline` is
    /// already built.
    pub fn load_with_timeline(
        timeline: FilmTimeline,
        inputs: &SceneInputs<'_>,
    ) -> Result<(Self, SceneReport), SceneError> {
        let detail = inputs.placed().scenery_detail;
        Self::load_building(timeline, inputs, detail, WorldFrom::Build, |_| ())
            .map(|(scene, report, ())| (scene, report))
    }

    /// Like [`Self::load_with_timeline`], keeping what builds the worlds of the film's detail
    /// windows at up to `source_detail` ([`DetailSource::build`]).
    ///
    /// The scene's own world is still built at `inputs.world`'s scenery detail, and `RES` files are
    /// decoded for the greater of the two. `world` says where the scene's world comes from;
    /// the features island always builds it.
    ///
    /// # Errors
    /// As [`Self::load_with_timeline`].
    pub fn load_with_detail_source(
        timeline: FilmTimeline,
        inputs: &SceneInputs<'_>,
        source_detail: u8,
        world: WorldFrom,
    ) -> Result<(Self, SceneReport, DetailSource), SceneError> {
        let windowed = matches!(inputs.world, WorldSource::Placed(_));
        let island = inputs.placed();
        Self::load_building(
            timeline,
            inputs,
            source_detail.max(island.scenery_detail),
            if windowed { world } else { WorldFrom::Build },
            |built| DetailSource {
                anchors: built.anchors,
                shapes: if windowed {
                    built.shapes.clone()
                } else {
                    HashMap::new()
                },
                anchored: built.anchored,
                open_hills: island.hills.to_vec(),
                light: built.light,
                cameras: if windowed { built.cameras } else { Vec::new() },
            },
        )
    }

    /// The load behind [`Self::load_with_timeline`]: `RES` shapes are chosen at `walk_detail`,
    /// `world` says where the world comes from, and `keep` takes what the load read.
    fn load_building<T>(
        timeline: FilmTimeline,
        inputs: &SceneInputs<'_>,
        walk_detail: u8,
        world: WorldFrom,
        keep: impl FnOnce(BuiltFrom<'_>) -> T,
    ) -> Result<(Self, SceneReport, T), SceneError> {
        let anchors = inputs.anchors.map_or_default(parse_anchor_table);
        let island = inputs.placed();

        // `PLAYONE` lights every object from film variable 13 (`0x196C`); the light the
        // first slice sets is the film's. Shapes decode under it; an actor's own light,
        // turned by its rotation, is set per frame (`ActorDraw::light`).
        let light = ShadeLight::world(
            timeline
                .slices()
                .first()
                .map_or(0, |slice| slice.record.palette.sky),
        );
        let actor_shapes: HashSet<u16> = timeline
            .slices()
            .iter()
            .flat_map(|slice| &slice.record.actors)
            .map(|actor| actor.shape_id)
            .collect();
        let cameras: Vec<CameraTransform> = timeline
            .slices()
            .iter()
            .map(|slice| slice.record.camera)
            .collect();
        let extra = match &world {
            WorldFrom::Around(extra) => extra.as_slice(),
            _ => &[],
        };
        let path = CameraPath::new(&[cameras.as_slice(), extra].concat());
        // The scenery's placements when choosing the shapes walked it already, and how long
        // that walk took, which counts toward the world build.
        let mut placements = None;
        let mut walk_time = Duration::ZERO;
        // The world build ignores a shape's paint, so a painted actor shape placed as a
        // prop draws by depth.
        let painted = |id: u16| inputs.paint_actors && actor_shapes.contains(&id);
        let mut decoded = match inputs.shapes {
            Some(ShapeSource::Archive(bytes)) => {
                decode_archive_shapes_painted(bytes, &anchors, light, painted)
                    .map_err(SceneError::Archive)?
            }
            Some(ShapeSource::Res(files)) => {
                let wanted = |present: &HashSet<u16>| {
                    let walk_started = Instant::now();
                    let (wanted, placed) =
                        wanted_shapes(present, &actor_shapes, island.scenery, |scenery, models| {
                            place_props_among(scenery, models, &path.lod_spans, walk_detail)
                        });
                    // A walk at another detail places other props than the build's.
                    if walk_detail == island.scenery_detail {
                        placements = placed;
                        walk_time = walk_started.elapsed();
                    }
                    wanted
                };
                let decoded = decode_res_shapes_among(files, &anchors, light, wanted, painted)
                    .map_err(SceneError::Res)?;
                if decoded.skipped.is_empty() {
                    decoded
                } else {
                    // A shape that fails to decode is not placed, which may change the walk.
                    placements = None;
                    walk_time = Duration::ZERO;
                    decode_res_shapes_among(files, &anchors, light, |_| None, painted)
                        .map_err(SceneError::Res)?
                }
            }
            None => ArchiveShapes::default(),
        };

        if inputs.shapes.is_none()
            && let Some(scenery) = island.scenery
        {
            let placed = scenery_shape_ids(scenery).shapes;
            for prop in island.models.iter().filter(|p| placed.contains(&p.id)) {
                decoded
                    .shapes
                    .entry(prop.id)
                    .or_insert_with(|| open_model_shape(prop));
            }
            // A hill is placed only if it has a shared model; the world draws each placement
            // from the anchors instead (`world::OpenHill`).
            for hill in island.hills.iter().filter(|h| placed.contains(&h.id)) {
                if let Some(prop) = hill.placed(&anchors, [0.0; 3]) {
                    decoded
                        .shapes
                        .entry(hill.id)
                        .or_insert_with(|| open_model_shape(&prop));
                }
            }
        }
        if let Some(props) = inputs.open_model_props {
            let poses = actor_poses(&timeline, |_| true);
            fill_open_model_shapes(&mut decoded.shapes, &actor_shapes, props, &poses);
        }
        // Before the world is built, which copies the shapes' slots.
        let mut materials = MaterialTable::default();
        let mut materials_dropped = adopt_materials(&mut materials, &mut decoded.shapes);
        let world_started = Instant::now();
        let builds = matches!(world, WorldFrom::Build | WorldFrom::Around(_));
        let world = if let WorldFrom::Resident(world) = world {
            Some(*world)
        } else if !builds {
            None
        } else if let WorldSource::Features(features) = inputs.world {
            // Lots stay clear of every point the film's cameras and actors pass through, so no
            // open model building swallows a shot or an actor.
            let clear: Vec<[f32; 3]> = timeline
                .slices()
                .iter()
                .flat_map(|slice| {
                    let actors = slice.record.actors.iter().map(|a| a.position_meters);
                    std::iter::once(slice.record.camera.eye).chain(actors)
                })
                .collect();
            // Cars drive on roads: each car actor's ground track becomes a road strip.
            let mut features = features.clone();
            drop_town_roads(&mut features);
            features.roads.extend(car_roads(
                &timeline,
                inputs.open_model_props.unwrap_or_default(),
            ));
            let mut world = build_open_model_world(&features, &clear);
            materials_dropped = materials_dropped.saturating_add(materials.adopt(&mut world.ir));
            Some(world)
        } else {
            build_world_placed(
                &WorldInputs {
                    anchors: &anchors,
                    map: island.map,
                    scenery: island.scenery,
                    view_eyes: &path.eyes,
                    max_zoom: path.max_zoom,
                    lod_spans: &path.lod_spans,
                    scenery_detail: island.scenery_detail,
                    anchored_shapes: &decoded.anchored,
                    open_hills: island.hills,
                    light,
                },
                &decoded.shapes,
                Bake::Shared,
                placements,
            )
        };
        let world_build = if builds {
            walk_time.saturating_add(world_started.elapsed())
        } else {
            Duration::ZERO
        };
        let anchors_loaded = !anchors.is_empty();
        let kept = keep(BuiltFrom {
            anchors,
            shapes: &decoded.shapes,
            anchored: decoded.anchored,
            light,
            cameras,
        });
        let report = SceneReport {
            skipped: decoded.skipped,
            anchors_loaded,
            film_stop: timeline.stop_reason().copied(),
            world: world.as_ref().map(|w| WorldStats {
                terrain_patches: w.terrain_patches,
                props_placed: w.props_placed,
                bounds: w.bounds,
                scenery_stop: w.scenery_stop,
            }),
            tap_failures: world.as_ref().map_or_default(|w| w.tap_failures.clone()),
            materials_dropped,
        };
        let mut streams = decoded.streams;
        streams.retain(|id, _| actor_shapes.contains(id));
        let relit = RelitShapes::new(streams, light)
            .with_paint(inputs.paint_actors)
            .with_posable(decoded.shapes.iter().map(|(&id, shape)| (id, shape)));
        let mut scene = Self::new(timeline, decoded.shapes, world)
            .with_images(decoded.images)
            .with_relit_shapes(relit)
            .with_world_build(world_build);
        scene.materials = materials;
        Ok((scene, report, kept))
    }

    /// Adds a [`super::DetailWorld`]'s shapes and extents, before its world is first swapped
    /// in; a shape already held is kept.
    pub fn adopt_detail_shapes(
        &mut self,
        shapes: Vec<(u16, SodModelIr)>,
        extents: HashMap<u16, ShapeExtent>,
    ) {
        for (id, shape) in shapes {
            self.shapes.entry(id).or_insert(shape);
        }
        #[expect(
            clippy::iter_over_hash_type,
            reason = "filling a map; the order does not matter"
        )]
        for (id, extent) in extents {
            self.placed_extents.entry(id).or_insert(extent);
        }
        self.index_facing();
        self.blast_cache = OnceLock::new();
    }

    /// Plays against `world` from the next frame on, returning the world it replaces.
    ///
    /// `world` comes from this scene's own load, [`DetailSource::build`] or another scene of
    /// the same film ([`Self::into_detail_world`]), its shapes already
    /// held ([`Self::adopt_detail_shapes`]). A frame must be drawn with the world it was
    /// sampled from. A [`Self::set_override`] of a view-facing prop or a placement is dropped,
    /// its index naming the replaced world's occurrence; a slot's stays.
    pub fn swap_world(&mut self, world: World) -> Option<World> {
        if self
            .overridden
            .is_some_and(|o| !matches!(o.target, OverrideTarget::Actor(_)))
        {
            self.set_override(None);
        }
        let previous = self.world.replace(world);
        self.index_facing();
        self.impact_cache = OnceLock::new();
        self.blast_cache = OnceLock::new();
        previous
    }

    /// The film timeline (use `cues_between` for audio).
    #[must_use]
    pub fn timeline(&self) -> &FilmTimeline {
        &self.timeline
    }

    /// The shape bound to `shape_id`, if the scene has one.
    #[must_use]
    pub fn shape(&self, shape_id: u16) -> Option<&SodModelIr> {
        self.shapes.get(&shape_id)
    }

    /// Every shape with its key, in no particular order.
    pub fn shapes(&self) -> impl Iterator<Item = (u16, &SodModelIr)> {
        self.shapes.iter().map(|(id, ir)| (*id, ir))
    }

    /// The extent of a shape the scene draws or its world places, for the diagnostic labels.
    ///
    /// Survives [`Self::drawn_only`] for the world's placed shapes, whose geometry it drops.
    #[must_use]
    pub fn shape_extent(&self, shape_id: u16) -> Option<ShapeExtent> {
        self.shapes
            .get(&shape_id)
            .and_then(SodModelIr::extent)
            .or_else(|| self.placed_extents.get(&shape_id).copied())
    }

    /// The scene less every shape [`Self::frame`] can never draw. Kept are any slice's actor
    /// shapes, the world's view-facing props whatever their gates, and the origin shape;
    /// the world mesh holds its baked props' own geometry, so their shapes go.
    #[must_use]
    pub fn drawn_only(mut self) -> Self {
        let actors = self
            .timeline
            .slices()
            .iter()
            .flat_map(|slice| &slice.record.actors)
            .map(|actor| actor.shape_id);
        let props = self
            .world
            .iter()
            .flat_map(|w| &w.view_facing)
            .map(|prop| prop.shape);
        let drawn: HashSet<u16> = actors.chain(props).chain(self.origin_shape).collect();
        if let Some(world) = &self.world {
            add_placed_extents(&mut self.placed_extents, world, &self.shapes);
        }
        self.shapes.retain(|id, _| drawn.contains(id));
        self.index_facing();
        self
    }

    /// Frees the world's mesh ([`World::ir`]) and its [`World::prop_runs`], keeping everything
    /// [`Self::frame`] reads.
    ///
    /// For a caller that has copied the mesh and goes on sampling frames. [`Self::world`] then
    /// returns the world with an empty mesh, which a renderer opened after this draws as
    /// nothing.
    pub fn release_world_mesh(&mut self) {
        drop(self.take_world_mesh());
    }

    /// Moves the world's mesh out ([`World::take_mesh`]), leaving the scene as
    /// [`Self::release_world_mesh`] does; `None` when the scene has no world.
    pub fn take_world_mesh(&mut self) -> Option<WorldMesh> {
        self.world.as_mut().map(World::take_mesh)
    }

    /// `prop`'s model as an actor of this film draws it on the open models: a car, train or
    /// plane grounded by the poses the film gives the shape `prop.id`.
    #[must_use]
    pub fn open_actor_shape(&self, prop: &PropOpenModel) -> SodModelIr {
        let poses = actor_poses(&self.timeline, |id| id == prop.id);
        grounded_open_shape(prop, poses.get(&prop.id).map_or(&[][..], Vec::as_slice))
    }

    /// Drops what was worked out from the shapes' extents, for a changed shape set.
    pub(super) fn forget_shape_extents(&mut self) {
        self.blast_cache = OnceLock::new();
    }

    /// The static world, drawn with an identity transform.
    #[must_use]
    pub fn world(&self) -> Option<&World> {
        self.world.as_ref()
    }

    /// Samples the scene at an authored 50 Hz `tick`: [`Self::frame_spanned`] at bank span 0
    /// with no arm.
    ///
    /// An empty timeline yields the default camera and no actors.
    #[must_use]
    pub fn frame(&self, tick: f32) -> SceneFrame {
        self.frame_spanned(tick, 0, None)
    }

    /// Samples the scene at `tick` as seen from `camera`: the view, lens, terrain order,
    /// actor distances, view-facing shapes, sprites and gates follow it. Everything else is as
    /// [`Self::frame`] draws it.
    #[must_use]
    pub fn frame_from(&self, tick: f32, camera: &CameraTransform) -> SceneFrame {
        self.frame_with(tick, 0, None, Some(camera), None)
    }

    /// Samples the scene at `tick` with word `0x12` taking var 10's change over the
    /// `bank_span` ticks before it (clamped to tick 0), or [`RotorArm::word`] when `arm` names
    /// one; every other word is as [`Self::frame`] draws it
    /// (`research/playone-exe/angle-bank.md` section 4.1).
    #[must_use]
    pub fn frame_spanned(&self, tick: f32, bank_span: u32, arm: Option<RotorArm>) -> SceneFrame {
        self.frame_with(tick, bank_span, arm, None, None)
    }

    /// [`Self::frame_from`] with `flown` in place of its slot, or beside the others where the
    /// film has dropped it.
    ///
    /// The film's impact dust for that slot is left out, the film's fade is ignored (its day or
    /// night kept), and a crash adds its explosion.
    #[must_use]
    pub fn frame_flown(
        &self,
        tick: f32,
        camera: &CameraTransform,
        flown: &FlownActor,
    ) -> SceneFrame {
        self.frame_with(tick, 0, None, Some(camera), Some(flown))
    }

    /// The height of the terrain at `p`'s `x` and `z`, of the surfaces there the one nearest
    /// its height; 0 off the map and without a world.
    #[must_use]
    pub fn ground_height(&self, p: [f32; 3]) -> f32 {
        let [x, y, z] = p;
        self.world
            .as_ref()
            .map_or(0.0, |w| w.ground_plane(x, z, y).height_at(x, z))
    }

    /// Whether the surface at `p` is water: no terrain there, or a water colour painted there.
    /// `false` without a world.
    ///
    /// Slower than [`Self::ground_height`], which it need not be asked with: ask at a touch.
    #[must_use]
    pub fn ground_is_water(&self, p: [f32; 3]) -> bool {
        let Some(world) = &self.world else {
            return false;
        };
        let [x, y, z] = p;
        world.ground_colours(x, z, y).is_empty() || {
            let ranks = world.ground_order.ranks(dos_axes(p));
            self.ground_colour(p, &ranks).is_some_and(water_index)
        }
    }

    /// The scene's world, with what another scene of the same film lacks to draw it
    /// ([`Self::adopt_detail_shapes`], [`Self::swap_world`]); `None` without a world.
    #[must_use]
    pub fn into_detail_world(mut self) -> Option<DetailWorld> {
        let world = self.world.take()?;
        add_placed_extents(&mut self.placed_extents, &world, &self.shapes);
        let facing: BTreeSet<u16> = world.view_facing.iter().map(|prop| prop.shape).collect();
        let facing_shapes = facing
            .into_iter()
            .filter_map(|id| self.shapes.remove(&id).map(|shape| (id, shape)))
            .collect();
        Some(DetailWorld {
            world,
            facing_shapes,
            placed_extents: self.placed_extents,
        })
    }

    fn frame_with(
        &self,
        tick: f32,
        bank_span: u32,
        arm: Option<RotorArm>,
        camera: Option<&CameraTransform>,
        flown: Option<&FlownActor>,
    ) -> SceneFrame {
        let world = self.world.is_some();
        let Some(mut record) = self.timeline.sample(tick) else {
            return SceneFrame {
                tick,
                view: ViewCamera::default(),
                lens: DEFAULT_CAMERA_LENS,
                world,
                actors: Vec::new(),
                sprites: Vec::new(),
                blasts: Vec::new(),
                smoke: Vec::new(),
                impacts: Vec::new(),
                view_facing: Vec::new(),
                palette: PaletteControls::default(),
                credits: None,
                terrain_ranks: Vec::new(),
                spin: SpinClock::default(),
            };
        };
        if let Some(flown) = flown {
            replace_slot(&mut record.actors, &flown.now);
        }
        let camera = camera.unwrap_or(&record.camera);
        let eye = camera.eye;
        let heading = camera_heading(camera);
        let previous = self.previous_bank(tick, record.bank);
        let banks = FrameBanks {
            now: record.bank,
            previous,
            change_from: self.bank_ticks_back(tick, bank_span, previous),
            arm,
        };
        let previous_actors = self
            .timeline
            .sample((tick - SHADOW_PROBE_PREVIOUS_TICKS).max(0.0))
            .map(|record| {
                let mut actors = record.actors;
                if let Some(flown) = flown {
                    replace_slot(&mut actors, &flown.before);
                }
                actors
            });
        let mut actors: Vec<ActorDraw> = record
            .actors
            .iter()
            .filter(|a| self.shapes.contains_key(&a.shape_id))
            .filter_map(|a| {
                let shape_id = self.drawn_shape(OverrideTarget::Actor(a.actor_id), a.shape_id);
                Some((a, shape_id, self.shapes.get(&shape_id)?))
            })
            .map(|(a, shape_id, shape)| {
                let own = a.compute_world_matrix();
                let faces = faces_view(shape);
                let world_matrix = if faces {
                    lifted(facing_matrix(heading, a.position_meters), shape)
                } else {
                    lifted(own, shape)
                };
                let light = if faces {
                    self.relit.light()
                } else {
                    self.relit.light().for_actor(a.rotation_quat)
                };
                ActorDraw {
                    source: DrawSource::Actor(a.actor_id),
                    shape_id,
                    world_matrix,
                    position: a.position_meters,
                    state_mask: a.state_mask,
                    distance: distance(eye, a.position_meters),
                    // The shadow entry `0x1C0D` builds its matrix from the slot's own angles
                    // whatever the header says (research/playone-exe/actor-shadow.md).
                    shadow_matrix: a.casts_shadow.then(|| {
                        let before = previous_actors
                            .iter()
                            .flatten()
                            .find(|p| p.actor_id == a.actor_id)
                            .map_or(a.position_meters, |p| p.position_meters);
                        let top = self.shadow_top(shape, before, a.position_meters);
                        self.shadow_matrix(a.position_meters, top, &lifted(own, shape))
                    }),
                    shadow_only: a.view,
                    light,
                    bank: match shape.decode() {
                        Some(decode) => banks.at(tick, a.animate()).only(&decode.bank_operands),
                        None if shape.joint_turns().next().is_some() => {
                            banks.at(tick, a.animate()).only(&shape.bank_operands())
                        }
                        None => AngleBank::REST,
                    },
                }
            })
            .collect();
        let gate_view = GateView::new(camera);
        let open = self.world.as_ref().map_or_else(OpenGates::default, |w| {
            OpenGates::new(&gate_view, &w.gate_nodes)
        });
        let view_facing: Vec<ActorDraw> = self
            .world
            .iter()
            .flat_map(|w| {
                self.facing
                    .iter()
                    .filter_map(|&index| w.view_facing.get(index).map(|p| (index, p)))
            })
            .filter(|(_, p)| {
                open.is_open(p.node) && p.reach.as_ref().is_none_or(|reach| gate_view.holds(reach))
            })
            .map(|(index, p)| {
                let shape_id = self.drawn_shape(OverrideTarget::ViewFacing(index), p.shape);
                ActorDraw {
                    source: DrawSource::ViewFacing(index),
                    shape_id,
                    world_matrix: if shape_id == p.shape {
                        facing_matrix(heading, p.position)
                    } else {
                        self.override_matrix(heading, p.position)
                    },
                    position: p.position,
                    state_mask: 0,
                    distance: distance(eye, p.position),
                    shadow_matrix: None,
                    shadow_only: false,
                    light: self.relit.light(),
                    bank: AngleBank::REST,
                }
            })
            .collect();
        if let Some(shape_id) = self
            .origin_shape
            .filter(|_| record.actors.iter().all(|a| a.view))
        {
            actors.push(ActorDraw {
                source: DrawSource::Origin,
                shape_id,
                world_matrix: IDENTITY_MATRIX,
                position: [0.0; 3],
                state_mask: 0,
                distance: distance(eye, [0.0; 3]),
                shadow_matrix: None,
                shadow_only: false,
                light: self.relit.light(),
                bank: AngleBank::REST,
            });
        }
        let (mut sprites, mut found, puffs) =
            self.sprite_draws(tick, camera, &record.actors, &actors, banks);
        if let Some(flown) = flown
            && let Some(blast) = flown.blast
        {
            let slot = (flown.now.actor_id, flown.now.shape_id);
            self.add_flown_blast(slot, blast, &actors, &mut sprites, &mut found);
        }
        let moving = if found.is_empty() && puffs.is_empty() {
            Vec::new()
        } else {
            moving_draws(&actors, previous_actors.as_deref())
        };
        let terrain_ranks = self
            .world
            .as_ref()
            .map_or_default(|w| w.ground_order.ranks(dos_axes(camera.eye)));
        let blasts = self.blasts(tick, &found, &actors, &view_facing, &moving, &terrain_ranks);
        let smoke = self.smoke(&puffs, &actors, &view_facing, &moving);
        let mut impacts = self.impact_draws(
            tick,
            &actors,
            &view_facing,
            previous_actors.as_deref(),
            &terrain_ranks,
        );
        let mut palette = record.palette;
        if let Some(flown) = flown {
            impacts.retain(|draw| draw.impact.slot != flown.now.actor_id);
            palette.brightness = PALETTE_CONTROL_FULL;
            palette.saturation = PALETTE_CONTROL_FULL;
        }
        // After the particles, whose solids already hold the placement it stands for.
        let mut view_facing = view_facing;
        view_facing.extend(self.placement_draw(eye, heading));
        SceneFrame {
            tick,
            view: ViewCamera::from_authored(camera),
            lens: camera.lens,
            world,
            actors,
            sprites,
            blasts,
            smoke,
            impacts,
            view_facing,
            palette,
            credits: self.timeline.credits_at(tick).cloned(),
            terrain_ranks,
            spin: SpinClock {
                var10: record.bank.var10,
                step: self
                    .timeline
                    .sample((tick - f32::from(SPIN_WINDOW_TICKS)).max(0.0))
                    .map_or(0, |before| {
                        let change = record.bank.var10.wrapping_sub(before.bank.var10);
                        change
                            .cast_signed()
                            .checked_div(SPIN_WINDOW_TICKS.cast_signed())
                            .unwrap_or(0)
                    }),
            },
        }
    }

    /// Adds the explosion of a flown plane, film slot `slot`: its cel to `sprites` when the
    /// scene holds one, and, with [`Self::with_blasts`], itself to `found`; both kept in
    /// actor order.
    fn add_flown_blast(
        &self,
        slot: super::blast::BlastSlot,
        blast: FlownBlast,
        draws: &[ActorDraw],
        sprites: &mut Vec<SpriteDraw>,
        found: &mut Vec<FoundBlast>,
    ) {
        let source = DrawSource::Actor(slot.0);
        // A plane whose shape the scene lacks is not drawn; its explosion still is.
        let actor = draws
            .iter()
            .position(|d| d.source == source)
            .unwrap_or(usize::MAX);
        let image_id = blast_cel(&self.images, blast.age);
        if self.blasts {
            let at = found.partition_point(|b| b.actor <= actor);
            found.insert(
                at,
                FoundBlast {
                    slot,
                    actor,
                    // No shape holds this sprite, so no ordinal of one clashes with it.
                    ordinal: u16::MAX,
                    centre: blast.at,
                    size: FLOWN_BLAST_SIZE,
                    word: 0,
                    image_id,
                    age: Some(blast.age),
                },
            );
        }
        if let Some(image_id) = image_id {
            let at = sprites.partition_point(|s| s.actor <= actor);
            sprites.insert(
                at,
                SpriteDraw {
                    image_id,
                    centre: blast.at,
                    size: FLOWN_BLAST_SIZE,
                    actor,
                    after: None,
                    blend: None,
                },
            );
        }
    }

    /// The sprite draws of `draws`, the actor draws [`Self::frame`] made from `actors` in
    /// order, at `tick`, seen by `camera`, and, with [`Self::with_blasts`] and
    /// [`Self::with_smoke`], the explosions ([`is_blast`]) and smoke puffs ([`is_smoke`]) among
    /// them, drawn cel or not.
    ///
    /// Each sprite's frame comes from its bank word ([`FrameBanks::at`]). Only an `Always` or a
    /// matching `ActorState` gate is evaluated; a sprite under another gate is drawn, since none has
    /// been seen in a stock shape. A frame whose image the scene lacks is not drawn, and a
    /// neighbouring frame whose image it lacks gives no fade ([`SpriteDraw::blend`]).
    fn sprite_draws(
        &self,
        tick: f32,
        camera: &CameraTransform,
        actors: &[ActorTransform],
        draws: &[ActorDraw],
        banks: FrameBanks,
    ) -> (Vec<SpriteDraw>, Vec<FoundBlast>, Vec<FoundPuff>) {
        let drawn = actors
            .iter()
            .filter(|a| self.shapes.contains_key(&a.shape_id));
        let mut out = Vec::new();
        let mut blasts = Vec::new();
        let mut puffs = Vec::new();
        for (index, (actor, draw)) in drawn.zip(draws).enumerate() {
            let Some(shape) = self.shapes.get(&draw.shape_id) else {
                continue;
            };
            let mut after = None;
            for (ordinal, sprite) in (0u16..).zip(&shape.sprites) {
                if draw.shadow_only || !sprite_gate_open(sprite, draw.state_mask) {
                    continue;
                }
                let phase = banks.at(tick, actor.animate()).word(sprite.selector);
                let image_id = sprite
                    .frame(phase)
                    .filter(|id| self.images.contains_key(id));
                let centre = transform_point(&draw.world_matrix, sprite.anchor);
                if self.blasts && is_blast(sprite) {
                    blasts.push(FoundBlast {
                        slot: (actor.actor_id, actor.shape_id),
                        actor: index,
                        ordinal,
                        centre,
                        size: sprite.size,
                        word: phase,
                        image_id,
                        age: None,
                    });
                }
                if self.smoke && is_smoke(sprite) {
                    puffs.push((
                        actor.actor_id,
                        index,
                        SmokePuff {
                            ordinal,
                            centre,
                            size: sprite.size,
                        },
                    ));
                }
                let Some(image_id) = image_id else {
                    continue;
                };
                let blend =
                    cel_blend(sprite, phase).filter(|b| self.images.contains_key(&b.image_id));
                // Every sprite of a slot shares its one entry in the walk.
                let after = after
                    .get_or_insert_with(|| self.drawn_after(camera, actor, shape))
                    .clone();
                out.push(SpriteDraw {
                    image_id,
                    centre,
                    size: sprite.size,
                    actor: index,
                    after,
                    blend,
                });
            }
        }
        (out, blasts, puffs)
    }

    /// The [`BlastDraw`]s of the explosions `found` at `tick` among the frame's actor draws
    /// `draws` and view-facing props `facing`, `moving` whether each draw moved over the tick
    /// before ([`moving_draws`]).
    fn blasts(
        &self,
        tick: f32,
        found: &[FoundBlast],
        draws: &[ActorDraw],
        facing: &[ActorDraw],
        moving: &[bool],
        ranks: &[u16],
    ) -> Vec<BlastDraw> {
        if found.is_empty() {
            return Vec::new();
        }
        let cache = self.blast_cache.get_or_init(|| self.blast_cache());
        found
            .iter()
            .map(|blast| {
                let site = BlastSite {
                    centre: blast.centre,
                    size: blast.size,
                    own: Some(blast.actor),
                    actors: draws,
                    moving,
                };
                BlastDraw {
                    source: DrawSource::Actor(blast.slot.0),
                    ordinal: blast.ordinal,
                    actor: blast.actor,
                    centre: blast.centre,
                    size: blast.size,
                    word: blast.word,
                    age: blast
                        .age
                        .or_else(|| cache.words.age(blast.slot, tick))
                        .unwrap_or(0.0),
                    image_id: blast.image_id,
                    ground_colour: self.ground_colour(blast.centre, ranks),
                    ground: self.ground_round(blast.centre, blast.size),
                    solids: blast_solids(
                        &site,
                        |id| cache.extents.get(&id).copied(),
                        self.world.as_ref().map(|w| &w.placements),
                        facing,
                    ),
                }
            })
            .collect()
    }

    /// The [`SmokeDraw`]s of the smoke `puffs` found among the frame's actor draws `draws` and
    /// view-facing props `facing`, one a slot in actor order; `moving` as for [`Self::blasts`].
    /// A column's solids are an explosion's at its foot, its side the column's
    /// ([`smoke_column`]).
    fn smoke(
        &self,
        puffs: &[FoundPuff],
        draws: &[ActorDraw],
        facing: &[ActorDraw],
        moving: &[bool],
    ) -> Vec<SmokeDraw> {
        if puffs.is_empty() {
            return Vec::new();
        }
        let cache = self.blast_cache.get_or_init(|| self.blast_cache());
        let mut columns: BTreeMap<usize, (u32, Vec<SmokePuff>)> = BTreeMap::new();
        for &(id, actor, puff) in puffs {
            columns
                .entry(actor)
                .or_insert((id, Vec::new()))
                .1
                .push(puff);
        }
        columns
            .into_iter()
            .filter_map(|(actor, (id, puffs))| {
                let SmokeColumn { puffs, foot, size } = smoke_column(puffs)?;
                let site = BlastSite {
                    centre: foot,
                    size,
                    own: Some(actor),
                    actors: draws,
                    moving,
                };
                Some(SmokeDraw {
                    source: DrawSource::Actor(id),
                    actor,
                    puffs,
                    foot,
                    size,
                    ground: self.ground_round(foot, size),
                    solids: blast_solids(
                        &site,
                        |id| cache.extents.get(&id).copied(),
                        self.world.as_ref().map(|w| &w.placements),
                        facing,
                    ),
                })
            })
            .collect()
    }

    /// The [`ImpactDraw`]s of the impacts whose dust is up at `tick`, among the frame's actor
    /// draws `draws` and view-facing props `facing`; `previous` the actors a tick before, as
    /// for [`Self::blasts`]. Empty unless [`Self::with_impacts`].
    fn impact_draws(
        &self,
        tick: f32,
        draws: &[ActorDraw],
        facing: &[ActorDraw],
        previous: Option<&[ActorTransform]>,
        ranks: &[u16],
    ) -> Vec<ImpactDraw> {
        if !self.impacts {
            return Vec::new();
        }
        let live: Vec<Impact> = self.impacts().live(tick).copied().collect();
        if live.is_empty() {
            return Vec::new();
        }
        let cache = self.blast_cache.get_or_init(|| self.blast_cache());
        let moving = moving_draws(draws, previous);
        live.into_iter()
            .map(|impact| {
                let own = draws
                    .iter()
                    .position(|d| d.source == DrawSource::Actor(impact.slot));
                let site = BlastSite {
                    centre: impact.at,
                    size: IMPACT_DUST_SIZE,
                    own,
                    actors: draws,
                    moving: &moving,
                };
                let [x, y, z] = impact.at;
                #[expect(clippy::cast_precision_loss, reason = "film ticks are far below 2^24")]
                let age = tick - impact.tick as f32;
                ImpactDraw {
                    source: DrawSource::Actor(impact.slot),
                    impact,
                    age,
                    ground: self.ground_round(impact.at, IMPACT_DUST_SIZE),
                    solids: blast_solids(
                        &site,
                        |id| cache.extents.get(&id).copied(),
                        self.world.as_ref().map(|w| &w.placements),
                        facing,
                    ),
                    colour: self.ground_colour([x, y, z], ranks),
                }
            })
            .collect()
    }

    /// The palette index of the ground drawn under `p`: a prop lying on the terrain there (a
    /// field, sand, a road), else of the terrain patches level under it the one the walk paints
    /// last by `ranks` ([`SceneFrame::terrain_ranks`]); `None` off the map or without a world.
    fn ground_colour(&self, p: [f32; 3], ranks: &[u16]) -> Option<u8> {
        let [x, y, z] = p;
        let world = self.world.as_ref()?;
        let plane = world.ground_plane(x, z, y);
        let [nx, ny, nz] = plane.normal;
        let y = if ny.abs() > 1e-4 {
            (plane.offset - nx * x - nz * z) / ny
        } else {
            y
        };
        if let Some(colour) = world.cover_colour(x, z, y) {
            return Some(colour);
        }
        last_painted(&world.ground_colours(x, z, y), ranks)
    }

    /// The ground round `centre` for a blast or column `size` across ([`BlastGround::sampled`]),
    /// level at 0 without a world.
    fn ground_round(&self, centre: [f32; 3], size: f32) -> BlastGround {
        let [_, y, _] = centre;
        self.world.as_ref().map_or_else(
            || BlastGround::level(GroundPlane::LEVEL_ZERO),
            |w| BlastGround::sampled(centre, size, |x, z| w.ground_plane(x, z, y)),
        )
    }

    /// The scene's [`BlastCache`]: the ages of every slot whose shape has an explosion, and the
    /// extent of every shape the scene draws or its world places.
    fn blast_cache(&self) -> BlastCache {
        let blasts = |id: u16| {
            self.shapes
                .get(&id)
                .is_some_and(|shape| shape.sprites.iter().any(is_blast))
        };
        // Ordered, not hashed: a blast frame looks up every nearby record's shape.
        let mut extents: BTreeMap<u16, ShapeExtent> = (self.placed_extents.iter())
            .map(|(&id, &extent)| (id, extent))
            .collect();
        #[expect(
            clippy::iter_over_hash_type,
            reason = "filling a map; the order does not matter"
        )]
        for (&id, shape) in &self.shapes {
            if let Some(extent) = shape.extent() {
                extents.insert(id, extent);
            }
        }
        BlastCache {
            words: BlastWords::new(&self.timeline, blasts),
            extents,
        }
    }

    /// The drawn world placements the scenery walk from `camera` draws after `actor`'s
    /// entry, whose shape is `shape` ([`SpriteDraw::after`]).
    fn drawn_after(
        &self,
        camera: &CameraTransform,
        actor: &ActorTransform,
        shape: &SodModelIr,
    ) -> Option<Vec<u32>> {
        let records = &self.world.as_ref()?.placements;
        // An authored open-model sprite shape has no header; it takes the game shape's extent.
        let extent = match shape.decode() {
            Some(record) => {
                SlotEntry::extent_of(record.header.bounding_size, record.header.scale_index)
            }
            None => crate::world::open_model_sprite_extent(actor.shape_id)?,
        };
        let entry = SlotEntry {
            position: dos_axes(actor.position_meters),
            extent,
        };
        let after = records.slot_order(dos_axes(camera.eye), dos_axes(camera.target), entry)?;
        Some(
            (0u32..)
                .zip(after.iter().zip(&records.records))
                .filter(|&(_, (&after, record))| after && record.drawn)
                .map(|(index, _)| index)
                .collect(),
        )
    }

    /// Film variables 10 and 12 at the `PLAYONE` frame before the one at `tick`
    /// ([`PREVIOUS_FRAME_TICKS`] earlier, clamped to tick 0), or `now` when the timeline has
    /// no record there.
    fn previous_bank(&self, tick: f32, now: BankVariables) -> BankVariables {
        self.timeline
            .sample((tick - PREVIOUS_FRAME_TICKS).max(0.0))
            .map_or(now, |record| record.bank)
    }

    /// Film variables 10 and 12 `bank_span` ticks before `tick` (clamped to tick 0), or
    /// `previous` at span 0 or when the timeline has no record there.
    fn bank_ticks_back(&self, tick: f32, bank_span: u32, previous: BankVariables) -> BankVariables {
        if bank_span == 0 {
            return previous;
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "a span is a few ticks, exact in an f32"
        )]
        let back = bank_span as f32;
        self.timeline
            .sample((tick - back).max(0.0))
            .map_or(previous, |record| record.bank)
    }

    /// `ground_shadow` against this scene's world, at `top` when a collision box set one.
    fn shadow_matrix(
        &self,
        position: [f32; 3],
        top: Option<f32>,
        world_matrix: &[f32; 16],
    ) -> [f32; 16] {
        ground_shadow(self.world.as_ref(), position, top, world_matrix)
    }

    /// The height of the code-8 collision box `shape`'s slot overlaps between `previous` and
    /// `current`, if any ([`PlacementRecords::shadow_top`]).
    fn shadow_top(&self, shape: &SodModelIr, previous: [f32; 3], current: [f32; 3]) -> Option<f32> {
        let world = self.world.as_ref()?;
        let decode = shape.decode()?;
        world.placements.shadow_top(&ProbeActor {
            previous,
            current,
            extent: f32::from(decode.header.bounding_size) * decode.header.scale_factor,
            has_own_list: !decode.collision.lists.is_empty(),
        })
    }
}

/// Whether each of `draws` moved more than [`BLAST_REST_METRES`] since `previous`, the slots a
/// tick before; a draw that is not a slot's never moved.
fn moving_draws(draws: &[ActorDraw], previous: Option<&[ActorTransform]>) -> Vec<bool> {
    draws
        .iter()
        .map(|draw| {
            let DrawSource::Actor(id) = draw.source else {
                return false;
            };
            previous
                .into_iter()
                .flatten()
                .find(|p| p.actor_id == id)
                .is_some_and(|p| distance(p.position_meters, draw.position) > BLAST_REST_METRES)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::VisibilityCondition;
    use crate::sod::DecodeMode;
    use crate::world::{PlacementRecords, UnbakedProps};

    /// A pose's turn counts: a model pitched nose-up about its origin reaches lower than its
    /// unturned floor, at its tail.
    #[test]
    fn the_lowest_point_turns_each_vertex_by_its_pose() {
        let vertex = |position: [f32; 3]| crate::contracts::SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: 7,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut shape = SodModelIr::new("PLANE");
        shape.vertices = vec![vertex([0.0, 0.0, 1.0]), vertex([0.0, 0.0, -1.0])];
        let mut level = [0.0; 16];
        for i in [0, 5, 10, 15] {
            level[i] = 1.0;
        }
        level[13] = 0.5;
        assert!((lowest_point(&shape, &[level]) - 0.5).abs() < 1e-6);
        // Nose up 30 degrees about x: y' = y cos - z sin, so the tail (-z) falls by 0.5.
        let (sin, cos) = 30.0f32.to_radians().sin_cos();
        let mut pitched = level;
        pitched[6] = sin;
        pitched[9] = -sin;
        pitched[5] = cos;
        pitched[10] = cos;
        let low = lowest_point(&shape, &[pitched]);
        assert!(low.abs() < 1e-5, "the tail reaches the ground: {low}");
        assert_eq!(lowest_point(&shape, &[]), f32::INFINITY);
        // Repeated poses, and two sharing a second row, fold to the same as each in turn.
        let mut moved = level;
        moved[12] = 7.0;
        moved[13] = 2.0;
        let mut shifted = pitched;
        shifted[12] = 3.0;
        let poses = [moved, level, moved, pitched, shifted, level];
        let each = poses
            .iter()
            .map(|pose| lowest_point(&shape, std::slice::from_ref(pose)))
            .fold(f32::INFINITY, f32::min);
        assert_eq!(lowest_point(&shape, &poses).to_bits(), each.to_bits());
    }

    /// A scene numbers its shapes' materials in id order, whatever order its map holds them in,
    /// then its world's, and leaves no shape a table of its own (#2500).
    #[test]
    fn a_scene_numbers_its_materials_by_shape_id_then_the_world() {
        use crate::contracts::EmissiveMaterial;
        let glow = |r: u8| EmissiveMaterial::night([r, 0, 0]);
        let shape = |r: u8| {
            let mut ir = SodModelIr::new("LIT");
            let mut v = crate::contracts::SodVertex {
                position: [0.0; 3],
                normal: [0.0, 1.0, 0.0],
                palette_index: r,
                flags: 0,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            };
            v.set_surface(ir.materials.intern(glow(r)).expect("room"));
            ir.vertices.push(v);
            ir
        };
        let ids: [u8; 6] = [9, 4, 30, 1, 17, 12];
        let mut shapes: HashMap<u16, SodModelIr> =
            ids.iter().map(|&id| (u16::from(id), shape(id))).collect();
        let mut table = MaterialTable::default();
        assert_eq!(adopt_materials(&mut table, &mut shapes), 0);
        let mut world = shape(99);
        assert_eq!(table.adopt(&mut world), 0);
        let order: Vec<_> = table.slots().skip(8).copied().collect();
        assert_eq!(order, [1, 4, 9, 12, 17, 30, 99].map(glow));
        for ir in shapes.values().chain([&world]) {
            let v = &ir.vertices[0];
            assert!(ir.materials.is_empty());
            assert_eq!(
                table.slots().nth(usize::from(v.surface())),
                Some(&glow(v.palette_index))
            );
        }
    }

    /// A scene whose one shadowed actor, extent 2 m, stands at `y = 6.5` and `z = 5` and at
    /// `x` from each `(tick, x)` key, over one placed object at the origin with one code-8 box
    /// spanning `[I1]` `x` -10 to 0, `y` 2 to 6 (top 6) and `z` 0 to 10.
    fn code_8_box_scene(keys: &[(u32, f32)]) -> FilmScene {
        use crate::contracts::{
            ActorTransform, BoxCode, CollisionBox, CollisionList, CollisionRecord, ShapeCollision,
            TrajectoryRecord,
        };
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};
        use crate::world::{PlacementRecord, ScnNode, TerrainSurface};

        // Bounding size 2 at one metre a unit: an extent of 2 m.
        let words = [
            OP_ID, 2, 0, 0x0000, 0, OP_IPG, 8, 2, 1, 0, OP_POLYZ, 3, 0, 12, 24,
        ];
        let bytes: Vec<u8> = words
            .iter()
            .chain(&[OP_RETURN])
            .flat_map(|w| w.to_le_bytes())
            .collect();
        let tree = decode_sod(&bytes, "TREE", None, DecodeMode::Strict).expect("decode");
        let mut before = 0;
        let slices = keys.iter().map(|&(tick, x)| {
            let tick_duration = tick
                .checked_sub(before)
                .and_then(|d| u8::try_from(d).ok())
                .expect("keys in order, each a short slice");
            before = tick;
            let record = TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: vec![ActorTransform {
                    actor_id: 0,
                    model_name: "TREE".to_string(),
                    shape_id: 9,
                    rotation_quat: [0.0, 0.0, 0.0, 1.0],
                    position_meters: [x, 6.5, 5.0],
                    state_mask: 0,
                    casts_shadow: true,
                    view: false,
                    joint_angles_bam: Vec::new(),
                }],
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables::default(),
            };
            SliceKeyframe {
                record,
                tick,
                tick_duration,
            }
        });
        let timeline = FilmTimeline::new(slices.collect(), Vec::new());
        // DOS x and z 0 to 10 and y -6 to -2: `[I1]` x -10 to 0 and y 2 to 6, top 6.
        let top = CollisionRecord::Box(CollisionBox {
            min: [0, -6, 0],
            max: [10, -2, 10],
            code: BoxCode::Top,
        });
        let world = World {
            unbaked: UnbakedProps::default(),
            terrain_runs: Vec::new(),
            ground_order: crate::world::GroundOrder::default(),
            ir: SodModelIr::new("WORLD"),
            terrain_patches: 0,
            props_placed: 1,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords {
                records: vec![PlacementRecord {
                    shape: 5,
                    position: [0.0; 3],
                    raw: [0; 3],
                    node: ScnNode(1),
                    stand_in: false,
                    path: None,
                    collision: Some(0),
                    drawn: true,
                    mesh: None,
                }],
                steps: Vec::new(),
                collisions: vec![ShapeCollision {
                    lists: vec![CollisionList {
                        offset: 0,
                        records: vec![top],
                    }],
                    stop: None,
                }],
                collision_scales: vec![1.0],
                ..PlacementRecords::default()
            },
            view_facing: Vec::new(),
            gate_nodes: Vec::new(),
            prop_runs: Vec::new(),
        };
        FilmScene::new(timeline, HashMap::from([(9, tree)]), Some(world))
    }

    /// An authored open-model sprite shape has no header to decode, so its slot takes the game
    /// shape's extent; a headerless shape with no such extent has no slot (#1956).
    #[test]
    fn drawn_after_takes_an_authored_sprite_shape_from_its_game_extent() {
        let scene = code_8_box_scene(&[(0, -5.0)]);
        let sprite_id = (0..=u16::MAX)
            .find(|&id| crate::world::open_model_sprite_extent(id).is_some())
            .expect("a sprite-only stock shape");
        let shape = crate::world::open_model_sprite_shape(sprite_id).expect("its sprite shape");
        assert!(shape.decode().is_none(), "an authored shape has no header");
        let camera = CameraTransform {
            eye: [0.0, 10.0, 40.0],
            target: [0.0, 0.0, 0.0],
            ..CameraTransform::default()
        };
        let actor = |shape_id| ActorTransform {
            actor_id: 0,
            model_name: String::new(),
            shape_id,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [-5.0, 6.5, 5.0],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        assert!(
            scene
                .drawn_after(&camera, &actor(sprite_id), &shape)
                .is_some()
        );
        let none = (0..=u16::MAX)
            .find(|&id| crate::world::open_model_sprite_extent(id).is_none())
            .expect("a shape with no sprite extent");
        assert!(scene.drawn_after(&camera, &actor(none), &shape).is_none());
    }

    /// The `y` of the one actor's shadow in `scene` at `tick`.
    fn shadow_y(scene: &FilmScene, tick: f32) -> f32 {
        let frame = scene.frame(tick);
        let [drawn] = frame.actors.as_slice() else {
            panic!("one actor draw");
        };
        drawn.shadow_matrix.expect("the actor casts a shadow")[13]
    }

    /// A shadowed actor over a placed object's code-8 collision box casts its shadow at the
    /// box top; one beside the box keeps the ground (`research/playone-exe/actor-shadow.md`
    /// § 3).
    #[test]
    fn a_shadow_over_a_code_8_box_lies_at_its_top() {
        let lift = crate::sod::EPSILON_DISPLACEMENT;
        let over = code_8_box_scene(&[(0, -5.0)]);
        assert!(
            (shadow_y(&over, 0.0) - (6.0 + lift)).abs() < 1e-5,
            "over the box"
        );
        let beside = code_8_box_scene(&[(0, -30.0)]);
        assert!(
            (shadow_y(&beside, 0.0) - lift).abs() < 1e-5,
            "beside the box"
        );
    }

    /// An actor that crosses the whole box between two drawn frames, from beyond its `-x`
    /// face to beyond its `+x` face, overlaps it on the crossing frame: the probe sweeps from
    /// where the actor stood at the previous drawn frame
    /// (`research/playone-exe/film-load.md` section 5).
    #[test]
    fn a_shadow_crossing_a_code_8_box_between_frames_lies_at_its_top() {
        let lift = crate::sod::EPSILON_DISPLACEMENT;
        let scene = code_8_box_scene(&[(0, -30.0), (1, 20.0), (2, 70.0)]);
        assert!(
            (shadow_y(&scene, 0.0) - lift).abs() < 1e-5,
            "before the box"
        );
        let crossing = shadow_y(&scene, 1.0);
        assert!(
            (crossing - (6.0 + lift)).abs() < 1e-5,
            "on the crossing frame: {crossing}"
        );
        assert!((shadow_y(&scene, 2.0) - lift).abs() < 1e-5, "past the box");
    }

    /// A view-facing actor drops its own rotation for the camera's heading, while its
    /// shadow keeps the slot's rotation; the world's view-facing props are drawn the same
    /// way, at their own positions.
    #[test]
    fn view_facing_shapes_turn_with_the_camera_heading() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};
        use crate::world::{FacingProp, GateNode, TerrainSurface};

        let words = [
            OP_ID, 100, 0, 0x0100, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24,
        ];
        let bytes: Vec<u8> = words
            .iter()
            .chain(&[OP_RETURN])
            .flat_map(|w| w.to_le_bytes())
            .collect();
        let tree = decode_sod(&bytes, "TREE", None, DecodeMode::Strict).expect("decode tree");
        // A quarter turn about +X, which the facing draw must discard.
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let actor = ActorTransform {
            actor_id: 0,
            model_name: "TREE".to_string(),
            shape_id: 9,
            rotation_quat: [half, 0.0, 0.0, half],
            position_meters: [4.0, 0.0, 0.0],
            state_mask: 0,
            casts_shadow: true,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        let record = TrajectoryRecord {
            tick: 0,
            camera: CameraTransform {
                eye: [0.0, 0.0, 8.0],
                target: [0.0, 0.0, 0.0],
                ..CameraTransform::default()
            },
            actors: vec![actor.clone()],
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        };
        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record,
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let world = World {
            unbaked: UnbakedProps::default(),
            terrain_runs: Vec::new(),
            ground_order: crate::world::GroundOrder::default(),
            ir: SodModelIr::new("WORLD"),
            terrain_patches: 0,
            props_placed: 1,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords::default(),
            view_facing: vec![
                FacingProp {
                    shape: 9,
                    position: [-2.0, 1.0, 5.0],
                    node: GateNode::ROOT,
                    reach: None,
                },
                // Behind the stand-in branch of a node at the eye: the near test holds there,
                // so this prop is not drawn.
                FacingProp {
                    shape: 9,
                    position: [7.0, 0.0, 0.0],
                    node: 0,
                    reach: None,
                },
            ],
            gate_nodes: vec![GateNode {
                gate: VisibilityCondition::LodBranch {
                    point: [0.0, 0.0, 8.0],
                    ext: 400,
                    splitdist: 600,
                    near: false,
                },
                parent: GateNode::ROOT,
            }],
            prop_runs: Vec::new(),
        };
        let scene = FilmScene::new(timeline, HashMap::from([(9, tree)]), Some(world));
        let frame = scene.frame(0.0);

        // The camera looks along -Z, so the heading is a half turn about +Y.
        let turned = |x: f32, y: f32, z: f32| {
            [
                -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, x, y, z, 1.0,
            ]
        };
        let near =
            |a: &[f32; 16], b: &[f32; 16]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
        let [drawn] = frame.actors.as_slice() else {
            panic!("one actor draw, got {}", frame.actors.len());
        };
        assert!(near(&drawn.world_matrix, &turned(4.0, 0.0, 0.0)));
        let own = actor.compute_world_matrix();
        let shadow = drawn.shadow_matrix.expect("the actor casts a shadow");
        assert!(near(
            &shadow,
            &scene.shadow_matrix([4.0, 0.0, 0.0], None, &own)
        ));
        let [prop] = frame.view_facing.as_slice() else {
            panic!("one view-facing draw, got {}", frame.view_facing.len());
        };
        assert_eq!(prop.shape_id, 9);
        assert!(near(&prop.world_matrix, &turned(-2.0, 1.0, 5.0)));
        assert_eq!(prop.shadow_matrix, None);
        // A view-facing draw keeps the world light whatever the slot's rotation.
        assert_eq!(drawn.light, ShadeLight::WORLD_0X2D);
        assert_eq!(prop.light, ShadeLight::WORLD_0X2D);
    }

    /// Releasing the world mesh empties it and leaves the frame as it was: the world is still
    /// drawn, the actor keeps its shadow and the view-facing prop its draw.
    #[test]
    fn releasing_the_world_mesh_leaves_frames_unchanged() {
        use crate::contracts::{ActorTransform, SodVertex, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};
        use crate::world::{FacingProp, GateNode, TerrainSurface};

        let words = [
            OP_ID, 100, 0, 0x0100, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24,
        ];
        let bytes: Vec<u8> = words
            .iter()
            .chain(&[OP_RETURN])
            .flat_map(|w| w.to_le_bytes())
            .collect();
        let tree = decode_sod(&bytes, "TREE", None, DecodeMode::Strict).expect("decode tree");
        let record = TrajectoryRecord {
            tick: 0,
            camera: CameraTransform {
                eye: [0.0, 0.0, 8.0],
                target: [0.0, 0.0, 0.0],
                ..CameraTransform::default()
            },
            actors: vec![ActorTransform {
                actor_id: 0,
                model_name: "TREE".to_string(),
                shape_id: 9,
                rotation_quat: [0.0, 0.0, 0.0, 1.0],
                position_meters: [4.0, 0.0, 0.0],
                state_mask: 0,
                casts_shadow: true,
                view: false,
                joint_angles_bam: Vec::new(),
            }],
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        };
        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record,
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let mut mesh = SodModelIr::new("WORLD");
        let corner = SodVertex {
            position: [0.0; 3],
            normal: [0.0, 1.0, 0.0],
            palette_index: 7,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        mesh.vertices = vec![corner; 3];
        mesh.indices = vec![0, 1, 2];
        let world = World {
            unbaked: UnbakedProps {
                meshes: vec![crate::world::SharedMesh::default()],
                nodes: Vec::new(),
            },
            terrain_runs: Vec::new(),
            ground_order: crate::world::GroundOrder::default(),
            ir: mesh,
            terrain_patches: 0,
            props_placed: 1,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords::default(),
            view_facing: vec![FacingProp {
                shape: 9,
                position: [-2.0, 1.0, 5.0],
                node: GateNode::ROOT,
                reach: None,
            }],
            gate_nodes: Vec::new(),
            prop_runs: Vec::new(),
        };
        let mut scene = FilmScene::new(timeline, HashMap::from([(9, tree)]), Some(world));
        let before = scene.frame(0.0);
        assert!(before.world, "the scene draws its world");
        assert_eq!(before.actors.len(), 1);
        assert!(before.actors.iter().all(|a| a.shadow_matrix.is_some()));
        assert_eq!(before.view_facing.len(), 1);

        scene.release_world_mesh();

        let world = scene.world().expect("the world itself stays");
        assert!(world.ir.vertices.is_empty() && world.ir.indices.is_empty());
        assert_eq!(world.ir.name, "WORLD");
        assert_eq!(world.unbaked, UnbakedProps::default());
        assert_eq!(scene.frame(0.0), before);
    }

    /// A rotated actor is lit by its rotation times the world light, an unrotated one by the
    /// world light, and its kept stream decodes under the world light to the scene's shape.
    #[test]
    fn a_rotated_actor_is_lit_by_its_own_rotation() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, decode_sod};

        let words = [
            OP_ID, 100, 0, 0, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN,
        ];
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let shape = decode_sod(&bytes, "BOX", None, DecodeMode::Strict).expect("decode box");
        assert!(!faces_view(&shape));
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let actor = |actor_id, rotation_quat| ActorTransform {
            actor_id,
            model_name: "BOX".to_string(),
            shape_id: 9,
            rotation_quat,
            position_meters: [0.0; 3],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        let pitched = [half, 0.0, 0.0, half];
        let record = TrajectoryRecord {
            tick: 0,
            camera: CameraTransform::default(),
            actors: vec![actor(0, pitched), actor(1, [0.0, 0.0, 0.0, 1.0])],
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        };
        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record,
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let streams = HashMap::from([(9, ("BOX".to_string(), bytes))]);
        let scene = FilmScene::new(timeline, HashMap::from([(9, shape.clone())]), None)
            .with_relit_shapes(RelitShapes::new(streams, ShadeLight::WORLD_0X2D));
        let frame = scene.frame(0.0);

        let [turned, level] = frame.actors.as_slice() else {
            panic!("two actor draws, got {}", frame.actors.len());
        };
        assert_eq!(turned.light, ShadeLight::WORLD_0X2D.for_actor(pitched));
        assert_ne!(turned.light, ShadeLight::WORLD_0X2D);
        assert_eq!(level.light, ShadeLight::WORLD_0X2D);
        let relit = scene.relit_shapes();
        assert_eq!(
            relit.decode(9, ShadeLight::WORLD_0X2D, AngleBank::REST),
            Some(shape)
        );
        assert_eq!(
            relit.decode(10, ShadeLight::WORLD_0X2D, AngleBank::REST),
            None
        );
    }

    /// An actor's draw carries the bank words its shape's `ROT*` read, from film variable 10
    /// at the previous frame, and a shape with no `ROT*` draws at rest.
    #[test]
    fn an_actor_draw_carries_the_bank_words_its_shape_reads() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, OP_ROTZ, decode_sod};

        let shape_of = |words: &[u16]| {
            let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            decode_sod(&bytes, "PART", None, DecodeMode::Strict).expect("decode")
        };
        let quad = [OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN];
        let plain = shape_of(&[[OP_ID, 100, 0, 0, 0].as_slice(), &quad].concat());
        let turning = shape_of(&[[OP_ID, 100, 0, 0, 0, OP_ROTZ, 0x14].as_slice(), &quad].concat());
        let actor = |actor_id, shape_id| ActorTransform {
            actor_id,
            model_name: String::new(),
            shape_id,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0; 3],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        let slice = |tick: u32, var10: u16| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: vec![actor(0, 1), actor(1, 2)],
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables { var10, var12: 9 },
            },
            tick,
            tick_duration: 10,
        };
        let timeline = FilmTimeline::new(vec![slice(0, 0x0100), slice(10, 0x0200)], Vec::new());
        let scene = FilmScene::new(timeline, HashMap::from([(1, plain), (2, turning)]), None);
        // Var 10 climbs 25.6 a tick; with no lag word 0x14 takes it at tick 8, 0x0100 + 204.
        let frame = scene.frame(8.0);
        let [still, turned] = frame.actors.as_slice() else {
            panic!("two actor draws, got {}", frame.actors.len());
        };
        assert_eq!(still.bank, AngleBank::REST);
        assert_eq!(turned.bank, AngleBank::new([0, 0, 0xCC00, 0, 0, 0]));
    }

    /// A frame drawn at bank span 1 takes word `0x12` from the change of film variable 10 over
    /// the tick before; at span 0, the default [`FilmScene::frame`] draws, it is 0; a named
    /// [`RotorArm`] replaces it at either span.
    #[test]
    fn a_frame_at_bank_span_one_reads_var_10_one_tick_back_in_word_0x12() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN, OP_ROTZ, decode_sod};

        let quad = [OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN];
        let words = [[OP_ID, 100, 0, 0, 0, OP_ROTZ, 0x12].as_slice(), &quad].concat();
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let rotor = decode_sod(&bytes, "ROTOR", None, DecodeMode::Strict).expect("decode");
        let slice = |tick: u32, var10: u16| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: vec![ActorTransform {
                    actor_id: 0,
                    model_name: String::new(),
                    shape_id: 1,
                    rotation_quat: [0.0, 0.0, 0.0, 1.0],
                    position_meters: [0.0; 3],
                    state_mask: 0,
                    casts_shadow: false,
                    view: false,
                    joint_angles_bam: Vec::new(),
                }],
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables { var10, var12: 0 },
            },
            tick,
            tick_duration: 10,
        };
        let timeline = FilmTimeline::new(vec![slice(0, 0x0100), slice(10, 0x0200)], Vec::new());
        let var10 = |tick: f32| timeline.sample(tick).expect("a record").bank.var10;
        let change = var10(8.0).wrapping_sub(var10(7.0));
        let scene = FilmScene::new(timeline, HashMap::from([(1, rotor)]), None);
        assert_eq!(scene.frame_spanned(8.0, 0, None), scene.frame(8.0));
        assert_eq!(scene.frame(8.0).actors[0].bank.word(0x12), 0);
        let spanned = scene.frame_spanned(8.0, 1, None);
        assert_eq!(spanned.actors[0].bank.word(0x12), change << 8);
        // The spin clock averages var 10's change over the 16 ticks before (one slice, 256).
        assert_eq!(
            scene.frame(10.0).spin,
            SpinClock {
                var10: 0x0200,
                step: 16
            }
        );
        // Word 0x14 keeps the span-0 frame's value.
        assert_eq!(
            spanned.actors[0].bank.word(0x14),
            scene.frame(8.0).actors[0].bank.word(0x14)
        );
        // A named arm replaces word 0x12 at either span and leaves the others.
        for span in [0, 1] {
            for arm in [RotorArm::Solid, RotorArm::Line] {
                let armed = scene.frame_spanned(8.0, span, Some(arm));
                assert_eq!(armed.actors[0].bank.word(0x12), arm.word());
                assert_eq!(
                    armed.actors[0].bank.with(0x12, 0),
                    scene.frame_spanned(8.0, span, None).actors[0]
                        .bank
                        .with(0x12, 0)
                );
            }
        }
    }

    /// A view-facing prop whose shape the scene lacks draws nothing, with or without
    /// [`FilmScene::drawn_only`], and the props with shapes keep their order.
    #[test]
    fn a_view_facing_prop_without_a_shape_is_not_drawn() {
        use crate::contracts::TrajectoryRecord;
        use crate::flm::SliceKeyframe;
        use crate::world::{FacingProp, GateNode, TerrainSurface};

        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record: TrajectoryRecord {
                    tick: 0,
                    camera: CameraTransform::default(),
                    actors: Vec::new(),
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let prop = |shape: u16, x: f32| FacingProp {
            shape,
            position: [x, 0.0, 0.0],
            node: GateNode::ROOT,
            reach: None,
        };
        let world = World {
            unbaked: UnbakedProps::default(),
            terrain_runs: Vec::new(),
            ground_order: crate::world::GroundOrder::default(),
            ir: SodModelIr::new("WORLD"),
            terrain_patches: 0,
            props_placed: 3,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords::default(),
            view_facing: vec![prop(9, 1.0), prop(5, 2.0), prop(9, 3.0)],
            gate_nodes: Vec::new(),
            prop_runs: Vec::new(),
        };
        let scene = FilmScene::new(
            timeline,
            HashMap::from([(9, SodModelIr::new("TREE"))]),
            Some(world),
        );
        let drawn = |scene: &FilmScene| -> Vec<(u16, f32)> {
            scene
                .frame(0.0)
                .view_facing
                .iter()
                .map(|d| (d.shape_id, d.world_matrix[12]))
                .collect()
        };
        let expected = vec![(9, 1.0), (9, 3.0)];
        assert_eq!(drawn(&scene), expected);
        assert_eq!(drawn(&scene.drawn_only()), expected);
    }

    /// Swapping the world drops what was read off the old one; the impact motions, which no
    /// terrain enters, stay.
    #[test]
    fn swapping_the_world_forgets_the_impacts_and_blasts_of_the_old_one() {
        let mut scene = code_8_box_scene(&[(0, 0.0)]);
        scene.impacts();
        scene.blast_cache.get_or_init(|| scene.blast_cache());
        let world = scene.world().expect("a world").clone();
        scene.swap_world(world);
        assert!(scene.impact_cache.get().is_none());
        assert!(scene.impact_motions.get().is_some());
        assert!(scene.blast_cache.get().is_none());
    }

    /// A drawn-only scene keeps every actor shape of every slice and every view-facing prop,
    /// one reachable only behind a level-of-detail gate included, and nothing else.
    #[test]
    fn a_drawn_only_scene_keeps_the_actor_and_view_facing_shapes() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;
        use crate::world::{FacingProp, GateNode, TerrainSurface};

        let slice = |tick: u32, shape_id: u16| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: vec![ActorTransform {
                    actor_id: 0,
                    model_name: String::new(),
                    shape_id,
                    rotation_quat: [0.0, 0.0, 0.0, 1.0],
                    position_meters: [0.0; 3],
                    state_mask: 0,
                    casts_shadow: false,
                    view: false,
                    joint_angles_bam: Vec::new(),
                }],
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables::default(),
            },
            tick,
            tick_duration: 1,
        };
        // Shape 7 is an actor's but missing from the scene, so nothing can draw it.
        let timeline = FilmTimeline::new(vec![slice(0, 1), slice(10, 2), slice(20, 7)], Vec::new());
        let world = World {
            unbaked: UnbakedProps::default(),
            terrain_runs: Vec::new(),
            ground_order: crate::world::GroundOrder::default(),
            ir: SodModelIr::new("WORLD"),
            terrain_patches: 0,
            props_placed: 1,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords::default(),
            // A tree standing only behind the near branch of a level-of-detail node.
            view_facing: vec![FacingProp {
                shape: 3,
                position: [0.0; 3],
                node: 0,
                reach: None,
            }],
            gate_nodes: vec![GateNode {
                gate: VisibilityCondition::LodBranch {
                    point: [0.0; 3],
                    ext: 400,
                    splitdist: 600,
                    near: true,
                },
                parent: GateNode::ROOT,
            }],
            prop_runs: Vec::new(),
        };
        let shapes = (1..=4).map(|id| (id, SodModelIr::new("SHAPE"))).collect();
        let scene = FilmScene::new(timeline, shapes, Some(world));

        let mut drawn: Vec<u16> = scene.drawn_only().shapes().map(|(id, _)| id).collect();
        drawn.sort_unstable();
        assert_eq!(drawn, [1, 2, 3]);
    }

    /// Props under a closed branch are dropped whatever their inner branches hold, props under
    /// an open one go through their own distance gate, and the draws keep the props' order.
    #[test]
    fn view_facing_props_follow_the_gate_tree_and_their_own_reach() {
        use crate::contracts::TrajectoryRecord;
        use crate::flm::SliceKeyframe;
        use crate::world::{FacingProp, GateNode, TerrainSurface};

        let camera = CameraTransform::default();
        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record: TrajectoryRecord {
                    tick: 0,
                    camera,
                    actors: Vec::new(),
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        // A branch at the eye keeps its subtree, so only its `near` flag decides it.
        let branch = |near, parent| GateNode {
            gate: VisibilityCondition::LodBranch {
                point: camera.eye,
                ext: 400,
                splitdist: 600,
                near,
            },
            parent,
        };
        // Node 0 is closed, 1 holds under it, 2 is open under the root.
        let gate_nodes = vec![
            branch(false, GateNode::ROOT),
            branch(true, 0),
            branch(true, GateNode::ROOT),
        ];
        // Scale index 14 cuts at 256 m at the default lens.
        let reach = |distance: f32| {
            Some(VisibilityCondition::ScaleReach {
                point: [camera.eye[0], camera.eye[1], camera.eye[2] + distance],
                scale_index: 14,
            })
        };
        let prop = |x: f32, node, reach| FacingProp {
            shape: 9,
            position: [x, 0.0, 0.0],
            node,
            reach,
        };
        let world = World {
            unbaked: UnbakedProps::default(),
            terrain_runs: Vec::new(),
            ground_order: crate::world::GroundOrder::default(),
            ir: SodModelIr::new("WORLD"),
            terrain_patches: 0,
            props_placed: 7,
            bounds: ShapeExtent {
                min: [0.0; 3],
                max: [0.0; 3],
                radius: 0.0,
            },
            scenery_stop: None,
            terrain: TerrainSurface::default(),
            tap_failures: Vec::new(),
            placements: PlacementRecords::default(),
            view_facing: vec![
                prop(1.0, 1, None),
                prop(2.0, 1, reach(0.0)),
                prop(3.0, 0, None),
                prop(4.0, 2, None),
                prop(5.0, 2, reach(300.0)),
                prop(6.0, GateNode::ROOT, reach(300.0)),
                prop(7.0, 2, reach(0.0)),
            ],
            gate_nodes,
            prop_runs: Vec::new(),
        };
        let scene = FilmScene::new(
            timeline,
            HashMap::from([(9, SodModelIr::new("TREE"))]),
            Some(world),
        );
        let drawn: Vec<f32> = scene
            .frame(0.0)
            .view_facing
            .iter()
            .map(|d| d.world_matrix[12])
            .collect();
        assert_eq!(drawn, [4.0, 7.0]);
    }

    /// Still-open car roads come out in actor-id order on every run, after any road that
    /// closed earlier in time (#2848). Eight trailing cars, listed in descending actor-id
    /// order in each slice, make the old `HashMap` drain match this order by chance about
    /// once in 40,000 runs.
    #[test]
    fn car_roads_return_still_open_tracks_in_actor_id_order() {
        use crate::contracts::{ActorTransform, TrajectoryRecord};
        use crate::flm::SliceKeyframe;

        let props = [PropOpenModel {
            id: 1,
            min: [0.0; 3],
            max: [0.0; 3],
            class: PropClass::Car,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            mesh: None,
            dressing: None,
            scatter: None,
            colour: None,
        }];
        // Actor id encoded in the lane's x range, so each road names its car.
        let lane = |actor_id: u32| actor_id as f32 * 100.0;
        let actor = |actor_id: u32, x: f32, y: f32| ActorTransform {
            actor_id,
            model_name: String::new(),
            shape_id: 1,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [x, y, 0.0],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        // Descending actor ids in each slice; the early car (id 100) rises above
        // `CAR_ROAD_MAX_Y` in the last slice, closing its road in time order.
        let trailing: Vec<u32> = (0..8).rev().collect();
        let slice = |tick: u32, step: usize, early_y: f32| SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: std::iter::once(actor(100, lane(100) + step as f32 * 10.0, early_y))
                    .chain(
                        trailing
                            .iter()
                            .map(|&id| actor(id, lane(id) + step as f32 * 10.0, 0.0)),
                    )
                    .collect(),
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables::default(),
            },
            tick,
            tick_duration: 10,
        };
        let timeline = FilmTimeline::new(
            vec![slice(0, 0, 0.0), slice(10, 1, 0.0), slice(20, 2, 10.0)],
            Vec::new(),
        );

        let roads = car_roads(&timeline, &props);
        // The closed road first, then the still-open roads in ascending actor-id order;
        // each road runs on 30 m before its first kept point.
        let mut expected: Vec<f32> = vec![lane(100) - CAR_ROAD_RUN_ON];
        expected.extend((0..8).map(|id| lane(id) - CAR_ROAD_RUN_ON));
        let starts: Vec<f32> = roads.iter().map(|road| road.points[0][0]).collect();
        assert_eq!(starts.len(), expected.len(), "one road per car: {starts:?}");
        for (start, want) in starts.iter().zip(&expected) {
            assert!(
                (start - want).abs() < 1e-6,
                "road start {start}, want {want}"
            );
        }
        assert_eq!(
            car_roads(&timeline, &props),
            roads,
            "the same order every run"
        );
    }

    #[test]
    fn load_within_rejects_a_film_over_the_retained_limit() {
        let film = include_bytes!("../../../../tests/fixtures/synthetic_minimal.flm");
        let inputs = SceneInputs {
            film,
            shapes: None,
            anchors: None,
            world: WorldSource::default(),
            paint_actors: false,
            open_model_props: None,
        };
        assert!(matches!(
            FilmScene::load_within(&inputs, 1),
            Err(SceneError::Film(FlmError::RetainedStateLimit { .. }))
        ));
    }
}
