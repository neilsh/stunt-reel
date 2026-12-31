//! The film scene: the timeline bound to its shapes and world; [`super::frame`] draws it.

use crate::island_palette::IslandPalette;
use std::cell::RefCell;
use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use crate::clock::Instant;

use super::labels::ShapeNames;
use crate::anchor::{AnchorPoint, parse_anchor_table};
use crate::contracts::{CameraTransform, MaterialTable, ShapeExtent, SodModelIr};
use crate::flm::{FILM_RETAINED_BYTES_LIMIT, FilmTimeline, FlmError};
use crate::font::PFont;
use crate::link::LinkError;
use crate::sod::{AngleBank, ShadeLight};
use crate::sprite::SpriteImage;
use crate::vfs::VfsError;
use crate::world::{
    Bake, GroundPlane, Placements, SceneryTree, ScnStop, ShapeStandIns, TapFailure, World,
    WorldInputs, WorldMesh, build_world_placed, place_props_among, scenery_shape_ids,
};

use super::detail::{CameraPath, DetailSource, DetailWorld, add_placed_extents};
use super::frame::BlastCache;
use super::impact::{ImpactMotions, Impacts};
use super::projection::{lifted, transform_point};
use super::shape_override::{ActiveOverride, FIRST_SPARE_ID, OverrideTarget};
use super::shapes::{
    ArchiveShapes, RelitShapes, ShapeSource, SkippedChunk, decode_archive_shapes_among,
    decode_archive_shapes_painted, decode_res_shapes_among,
};
use super::wheel_roll::WheelRolls;

/// Raw bytes of the files that make up one film scene; the caller locates and reads them.
#[derive(Clone, Debug)]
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
    /// Whether the painted actors' shapes have the hairline gaps between their coplanar
    /// pieces closed, as the modern look draws them
    /// (`docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md`).
    pub close_seams: bool,
    /// Stand-in shapes supplied for ids the shape source lacks.
    pub stand_ins: Option<Arc<dyn ShapeStandIns>>,
}

impl<'a> SceneInputs<'a> {
    /// The game's island of [`Self::world`]; the empty one for an external world.
    fn placed(&self) -> PlacedIsland<'a> {
        match self.world {
            WorldSource::Placed(island) => island,
            WorldSource::External => PlacedIsland::default(),
        }
    }
}

/// Where a film scene's world comes from.
#[derive(Clone, Copy, Debug)]
pub enum WorldSource<'a> {
    /// The game's island, placed by its map and scenery tree.
    Placed(PlacedIsland<'a>),
    /// A world built outside the decoder and passed in through [`WorldFrom::Resident`]; the
    /// decoder adopts its materials after the shapes' materials so numbering matches every
    /// other load.
    External,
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
}

/// No map or scenery, at `PLAYONE`'s scenery detail.
impl Default for PlacedIsland<'_> {
    fn default() -> Self {
        Self {
            map: None,
            scenery: None,
            scenery_detail: 1,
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
    pub(super) timeline: FilmTimeline,
    pub(super) shapes: HashMap<u16, SodModelIr>,
    pub(super) world: Option<World>,
    /// The indices into [`World::view_facing`] of the props whose shape is in `shapes`, in
    /// order; rebuilt by [`Self::index_facing`] whenever `shapes` or the world changes.
    pub(super) facing: Vec<usize>,
    /// Set for a loose model bound with no actors in the film: drawn at the origin.
    pub(super) origin_shape: Option<u16>,
    /// `PFONT.BIN`, read from the corpus beside the film, for the credits overlay.
    font: Option<PFont>,
    /// Names of the prop shapes, for the diagnostic look's labels; empty unless given.
    shape_names: ShapeNames,
    /// Extents of the world's placed shapes that [`Self::drawn_only`] dropped, for the labels.
    pub(super) placed_extents: HashMap<u16, ShapeExtent>,
    /// Game bounding extents for headerless stand-in sprite shapes, by resource id.
    pub(super) sprite_extents: HashMap<u16, i32>,
    /// Frames of the shapes' sprites, by resource id.
    pub(super) images: HashMap<u16, SpriteImage>,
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
    /// Whether frames carry their explosions ([`SceneFrame::blasts`](super::SceneFrame::blasts)); set by
    /// [`Self::with_blasts`].
    pub(super) blasts: bool,
    /// Whether frames carry their smoke columns ([`SceneFrame::smoke`](super::SceneFrame::smoke)); set by
    /// [`Self::with_smoke`].
    pub(super) smoke: bool,
    /// What the explosions read every frame, built on the first frame that has any.
    pub(super) blast_cache: OnceLock<BlastCache>,
    /// Whether frames carry their ground impacts ([`SceneFrame::impacts`](super::SceneFrame::impacts)); set by
    /// [`Self::with_impacts`].
    pub(super) impacts: bool,
    /// The scene's ground impacts, built on the first frame that asks.
    impact_cache: OnceLock<Impacts>,
    /// What the impacts are worked out from but the ground, kept across a world swap.
    impact_motions: OnceLock<ImpactMotions>,
    /// How far each wheeled slot has rolled, built on the first frame that draws one.
    wheel_rolls: OnceLock<WheelRolls>,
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
            sprite_extents: HashMap::new(),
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
            wheel_rolls: OnceLock::new(),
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

    /// Makes each frame carry its explosions ([`SceneFrame::blasts`](super::SceneFrame::blasts)), which only the modern
    /// look's particles read; without it the list stays empty and costs nothing.
    #[must_use]
    pub fn with_blasts(mut self) -> Self {
        self.blasts = true;
        self.index_ground_cover();
        self
    }

    /// Makes each frame carry its ground impacts ([`SceneFrame::impacts`](super::SceneFrame::impacts)), which only the
    /// modern look's dust reads; without it the list stays empty and costs nothing.
    #[must_use]
    pub fn with_impacts(mut self) -> Self {
        self.impacts = true;
        self.index_ground_cover();
        self
    }

    /// Indexes the world's ground cover, which the colour under an explosion or an impact is
    /// looked up in, so that no frame of the loaded world pays for it.
    fn index_ground_cover(&self) {
        if let Some(world) = &self.world {
            world.index_cover();
        }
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
    pub(super) fn impact_motions(&self) -> &ImpactMotions {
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

    /// The timeline's wheel rolls, built once. Like [`Self::impact_motions`] they stay true
    /// across a world swap, which replaces no actor shape.
    pub(super) fn wheel_rolls(&self) -> &WheelRolls {
        self.wheel_rolls
            .get_or_init(|| WheelRolls::new(&self.timeline, |id| self.shapes.get(&id)))
    }

    /// Makes each frame carry its smoke columns ([`SceneFrame::smoke`](super::SceneFrame::smoke)), which only the modern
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
        Self::load_with_world(timeline, inputs, WorldFrom::Build)
    }

    /// Like [`Self::load_with_timeline`], taking `world` for the scene's static world (used when
    /// an external world is passed in via [`WorldFrom::Resident`]).
    ///
    /// # Errors
    /// As [`Self::load_with_timeline`].
    pub fn load_with_world(
        timeline: FilmTimeline,
        inputs: &SceneInputs<'_>,
        world: WorldFrom,
    ) -> Result<(Self, SceneReport), SceneError> {
        let detail = inputs.placed().scenery_detail;
        Self::load_building(timeline, inputs, detail, world, |_| ())
            .map(|(scene, report, ())| (scene, report))
    }

    /// Like [`Self::load_with_timeline`], keeping what builds the worlds of the film's detail
    /// windows at up to `source_detail` ([`DetailSource::build`]).
    ///
    /// The scene's own world is still built at `inputs.world`'s scenery detail, and `RES` files are
    /// decoded for the greater of the two. `world` says where the scene's world comes from;
    /// an external world passes its pre-built world through [`WorldFrom::Resident`].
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
            world,
            |built| DetailSource {
                anchors: built.anchors,
                shapes: if windowed {
                    built.shapes.clone()
                } else {
                    HashMap::new()
                },
                anchored: built.anchored,
                stand_ins: inputs.stand_ins.clone(),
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

        // `PLAYONE` lights every object from film variable 13 (`0x196C`); slice 0's value sets
        // the decode light stored in `RelitShapes` for shapes and scenery, while each frame
        // computes each actor's light from the current tick's variable 13 (`ActorDraw::light`).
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
            Some(ShapeSource::Custom { archive, ids }) => decode_archive_shapes_among(
                archive,
                &anchors,
                light,
                |id| ids.contains(&id),
                painted,
            )
            .map_err(SceneError::Archive)?,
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

        if matches!(inputs.shapes, None | Some(ShapeSource::Custom { .. }))
            && let Some(scenery) = island.scenery
            && let Some(stand_ins) = &inputs.stand_ins
        {
            let placed = scenery_shape_ids(scenery).shapes;
            for id in placed {
                if let Entry::Vacant(slot) = decoded.shapes.entry(id)
                    && let Some(shape) = stand_ins.placed(id, &anchors)
                {
                    slot.insert(shape);
                }
            }
        }
        if let Some(stand_ins) = &inputs.stand_ins {
            let missing: Vec<u16> = actor_shapes
                .iter()
                .copied()
                .filter(|&id| id != 0 && !decoded.shapes.contains_key(&id))
                .collect();
            if !missing.is_empty() {
                let wanted: HashSet<u16> = missing.iter().copied().collect();
                let poses = actor_poses(&timeline, |id| wanted.contains(&id));
                for id in missing {
                    let shape_poses = poses.get(&id).map_or(&[][..], Vec::as_slice);
                    if let Some(shape) = stand_ins.actor(id, shape_poses) {
                        decoded.shapes.insert(id, shape);
                    }
                }
            }
        }
        // Before the world is built, which copies the shapes' slots.
        let mut materials = MaterialTable::default();
        let mut materials_dropped = adopt_materials(&mut materials, &mut decoded.shapes);
        let world_started = Instant::now();
        let builds = matches!(world, WorldFrom::Build | WorldFrom::Around(_));
        let world = if let WorldFrom::Resident(mut world) = world {
            if matches!(inputs.world, WorldSource::External) {
                materials_dropped =
                    materials_dropped.saturating_add(materials.adopt(&mut world.ir));
            }
            Some(*world)
        } else if !builds || !matches!(inputs.world, WorldSource::Placed(_)) {
            None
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
                    stand_ins: inputs.stand_ins.as_deref(),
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
        let mut sprite_extents = HashMap::new();
        if let Some(stand_ins) = &inputs.stand_ins {
            #[expect(
                clippy::iter_over_hash_type,
                reason = "filling a map; the order does not matter"
            )]
            for &id in &actor_shapes {
                if let Some(extent) = stand_ins.sprite_extent(id) {
                    sprite_extents.insert(id, extent);
                }
            }
        }
        let mut streams = decoded.streams;
        streams.retain(|id, _| actor_shapes.contains(id));
        let relit = RelitShapes::new(streams, light)
            .with_paint(inputs.paint_actors)
            .with_seams_closed(inputs.close_seams)
            .with_posable(decoded.shapes.iter().map(|(&id, shape)| (id, shape)));
        // The seams close after the world is built, so the scenery copies of an actor's shape
        // keep their corners and the world serves every look.
        if relit.seals() {
            #[expect(
                clippy::iter_over_hash_type,
                reason = "each shape is replaced alone; the order does not matter"
            )]
            for &id in &actor_shapes {
                if relit.streams_hold(id)
                    && let Some(sealed) = relit.decode(id, light, AngleBank::REST)
                {
                    decoded.shapes.insert(id, sealed);
                }
            }
        }
        let mut scene = Self::new(timeline, decoded.shapes, world)
            .with_images(decoded.images)
            .with_relit_shapes(relit)
            .with_world_build(world_build);
        scene.materials = materials;
        scene.sprite_extents = sprite_extents;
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
    /// its index naming the replaced world's occurrence; a slot's stays. The new world's ground
    /// cover is indexed on the first colour looked up in it, not here.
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

    /// Lets `edit` change the world's mesh arrays alone, for a caller that frees a copy of
    /// them and puts it back; nothing without a world.
    pub fn edit_world_mesh(&mut self, edit: impl FnOnce(&mut World)) {
        if let Some(world) = self.world.as_mut() {
            edit(world);
        }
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

    /// The world matrices this film poses actors of `shape_id` by, over the whole film.
    #[must_use]
    pub fn actor_poses(&self, shape_id: u16) -> Vec<[f32; 16]> {
        actor_poses(&self.timeline, |id| id == shape_id)
            .remove(&shape_id)
            .unwrap_or_default()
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
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::contracts::{BankVariables, PaletteControls, VisibilityCondition};
    use crate::sod::DecodeMode;
    use crate::world::{PlacementRecords, UnbakedProps};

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
    pub(in crate::scene) fn code_8_box_scene(keys: &[(u32, f32)]) -> FilmScene {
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
            face_replays: crate::world::WorldFaceReplays::default(),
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
            face_replays: crate::world::WorldFaceReplays::default(),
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

    /// The colour and solids of an impact are the new world's after a swap, not ones an index
    /// kept from the old.
    #[test]
    fn an_impact_takes_its_colour_and_solids_from_the_world_swapped_in() {
        use crate::contracts::ActorTransform;
        use crate::contracts::TrajectoryRecord;
        use crate::flm::SliceKeyframe;
        use crate::world::TerrainSurface;

        let boxed = code_8_box_scene(&[(0, 0.0)]);
        let shapes: HashMap<u16, SodModelIr> =
            boxed.shapes().map(|(id, ir)| (id, ir.clone())).collect();
        // The 2 m shape falls 0.2 m a tick and stops at tick 100 on the level ground.
        let slices = (0..=110u32)
            .map(|tick| {
                #[expect(clippy::cast_precision_loss, reason = "small ticks")]
                let y = (20.0 - 0.2 * tick as f32).max(0.0);
                let record = TrajectoryRecord {
                    tick,
                    camera: CameraTransform::default(),
                    actors: vec![ActorTransform {
                        actor_id: 0,
                        model_name: "TREE".to_string(),
                        shape_id: 9,
                        rotation_quat: [0.0, 0.0, 0.0, 1.0],
                        position_meters: [0.0, y, 5.0],
                        state_mask: 0,
                        casts_shadow: false,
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
                    tick_duration: 1,
                }
            })
            .collect();
        let timeline = FilmTimeline::new(slices, Vec::new());
        let mut old = boxed.world().expect("a world").clone();
        old.terrain = TerrainSurface::covered(91);
        let mut new = old.clone();
        new.terrain = TerrainSurface::covered(20);
        new.placements.records.clear();

        let mut scene = FilmScene::new(timeline, shapes, Some(old)).with_impacts();
        let dust = |scene: &FilmScene| {
            let impacts = scene.frame(101.0).impacts;
            let [draw] = impacts.as_slice() else {
                panic!("one impact: {impacts:?}");
            };
            (draw.colour, draw.solids.len())
        };
        let (colour, solids) = dust(&scene);
        assert_eq!(colour, Some(91));
        assert!(solids > 0, "the placed box is in reach");
        scene.swap_world(new);
        assert_eq!(dust(&scene), (Some(20), 0));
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
            face_replays: crate::world::WorldFaceReplays::default(),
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

    #[test]
    fn load_within_rejects_a_film_over_the_retained_limit() {
        let film = include_bytes!("../../../../tests/fixtures/synthetic_minimal.flm");
        let inputs = SceneInputs {
            film,
            shapes: None,
            anchors: None,
            world: WorldSource::default(),
            paint_actors: false,
            close_seams: false,
            stand_ins: None,
        };
        assert!(matches!(
            FilmScene::load_within(&inputs, 1),
            Err(SceneError::Film(FlmError::RetainedStateLimit { .. }))
        ));
    }
}
