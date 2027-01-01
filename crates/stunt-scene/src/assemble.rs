//! Assembling a film's [`FilmScene`] from bytes already read.
//!
//! Nothing here touches the file system, a path, the clock or the console: files arrive as
//! bytes with the names their messages quote, and what the CLI prints goes through
//! [`AssemblyLog`]. That is what lets the web player share it (issue #2135).

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use glam::Mat4;
use stunt_core::anchor::AnchorPoint;
use stunt_core::contracts::palette::PaletteControls;
use stunt_core::contracts::{
    CameraTransform, NodeKind, SodModelIr, SodVertex, TrajectoryRecord, VisibilityCondition,
};
use stunt_core::flm::{
    FILM_RETAINED_BYTES_LIMIT, FilmTimeline, SliceKeyframe, TIMELINE_TICK_SECONDS,
};
use stunt_core::link::{LinkError, SHAPE_INDEX_LIMIT};
use stunt_core::scene::{
    DetailSource, FilmScene, PlacedIsland, SceneError, SceneInputs, SceneReport, ShapeNames,
    ShapeSource, WorldFrom, WorldSource,
};
use stunt_core::sod::{
    AngleBank, DecodeMode, ShadeLight, decode_sod, decode_sod_painted, decode_sod_sealed,
};
use stunt_core::vfs::{ResRegions, res_regions};
use stunt_core::world::{
    OpenModelStandIns, PropClass, PropOpenModel, Rail, SceneryTree, build_open_model_world,
    drop_town_roads, scenery_shape_ids,
};

use crate::island_features::{OpenModels, Role};

/// A file's bytes with the name its error messages quote (the CLI's path, as displayed).
#[derive(Debug)]
pub struct NamedBytes {
    /// The name error messages quote.
    pub name: String,
    /// The file's contents.
    pub bytes: Vec<u8>,
}

/// The island's tables as read: `SIDATA`'s files, or a `PLAYONE.EXE`'s image.
#[derive(Debug, Default)]
pub struct Island {
    /// `ANCHORPT.DAT`, or the image's anchor records.
    pub anchors: Option<Vec<u8>>,
    /// `MAP.BIN`; never with `from_player`.
    pub map: Option<Vec<u8>>,
    /// `SCENERY.scn`, or the image's 16-bit tree when `from_player`.
    pub scenery: Option<Vec<u8>>,
    /// Whether the tables came from a `PLAYONE.EXE`.
    pub from_player: bool,
}

/// A loose `.SOD` model drawn as the film's first actor.
#[derive(Debug)]
pub struct LooseModel {
    /// The file, named as its messages quote it.
    pub file: NamedBytes,
    /// The model's name: the file's stem.
    pub stem: String,
    /// The anchor table found for it; empty when none was.
    pub anchors: Vec<AnchorPoint>,
}

/// Where a scene's shapes come from, with their bytes.
#[derive(Debug)]
pub enum ShapeFiles {
    /// The `--all` archive.
    Archive(NamedBytes),
    /// Every `*.RES` file of a `--game` tree's `RES` directory, sorted by name.
    Res {
        /// The `RES` directory, as messages name it.
        dir: String,
        /// The files, sorted by name.
        files: Vec<NamedBytes>,
    },
    /// No shape files: every actor draws its open model (`--open-models`).
    None,
    /// No archive, tree or open models: one loose model (`--sod`), or the synthetic aircraft
    /// when `None`, is bound to the film's first actor.
    Single(Option<LooseModel>),
    /// Open models, and the film's own custom shapes from its `.ALL`.
    Custom(NamedBytes),
}

/// Everything a scene is assembled from.
#[derive(Debug)]
pub struct SceneFiles<'a> {
    /// The film, parsed by [`parse_film`], or the synthetic orbit ([`synthetic_orbit`]).
    pub timeline: FilmTimeline,
    /// Where the shapes come from.
    pub shapes: ShapeFiles,
    /// The island's tables; empty for the `features.toml` open-model island.
    pub island: Island,
    /// The clean-room open models, as `SceneSources::open_models`.
    pub open_models: Option<&'a OpenModels>,
    /// Whether shapes draw as their open models on `island`, the kit's (issue #1928), but for
    /// the custom shapes a [`ShapeFiles::Custom`] archive holds.
    pub kit: bool,
    /// The scenery detail level.
    pub scenery_detail: u8,
    /// Whether actors draw painted.
    pub paint_actors: bool,
    /// Whether painted actors' shapes have their seams closed, as [`SceneInputs::close_seams`].
    pub close_seams: bool,
    /// Keeps a [`DetailSource`] for window worlds up to this scenery detail level.
    pub source_detail: Option<u8>,
    /// Where the scene's world comes from, a resident one built by an earlier assembly of
    /// these files at `scenery_detail`; only read with a `source_detail`.
    pub world: WorldFrom,
}

/// What assembly reports as it goes, in the order it happens.
pub trait AssemblyLog {
    /// The single-model scene was chosen, with this model's name, for this film.
    fn single_model(&mut self, name: &str, timeline: &FilmTimeline);
    /// `count` of a game tree's `RES` files, in `dir`, hold shapes.
    fn res_shapes(&mut self, count: usize, dir: &str);
    /// The scene loaded, before it is cut to the shapes it draws; `anchors` names where the
    /// anchor table came from, when one was found.
    fn loaded(&mut self, scene: &FilmScene, report: &SceneReport, anchors: Option<&str>);
}

/// An assembled scene, with the time its world took to build.
#[derive(Debug)]
pub struct Assembled {
    /// The scene.
    pub scene: FilmScene,
    /// How long the world took to build.
    pub world_build: Duration,
    /// What builds the film's window worlds; `None` without a source detail or for a single
    /// model.
    pub detail: Option<DetailSource>,
}

/// Why a scene could not be assembled; its text is the CLI's message.
#[derive(Debug)]
pub enum AssembleError {
    /// A named file (film, `RES` file or loose model) did not parse.
    Parse {
        /// The file, as messages name it.
        name: String,
        /// Why it did not parse.
        error: String,
    },
    /// The film parsed but holds no slices.
    NoSlices {
        /// The film, as messages name it.
        name: String,
    },
    /// No `RES` file in `dir` holds shapes.
    NoShapeFiles {
        /// The `RES` directory, as messages name it.
        dir: String,
    },
    /// The scene did not load from the archive `name` (empty with no shape files).
    Archive {
        /// The archive, as messages name it.
        name: String,
        /// Why the scene did not load.
        error: SceneError,
    },
    /// Two `RES` files share a resource index.
    DuplicateIndex {
        /// The files sharing the index.
        names: Vec<String>,
        /// The shared resource index.
        index: u8,
    },
    /// The scene did not load from the `RES` files in `dir`.
    Res {
        /// The `RES` directory, as messages name it.
        dir: String,
        /// Why the scene did not load.
        error: SceneError,
    },
}

impl std::fmt::Display for AssembleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse { name, error } => write!(f, "parse {name}: {error}"),
            Self::NoSlices { name } => write!(f, "{name}: film contains no slices"),
            Self::NoShapeFiles { dir } => write!(
                f,
                "no .RES file in {dir} holds shapes (res_index below 0x{SHAPE_INDEX_LIMIT:02X})"
            ),
            Self::Archive { name, error } => write!(f, "parse {name}: {error}"),
            Self::DuplicateIndex { names, index } => {
                write!(f, "{} share index 0x{index:02X}", names.join(" and "))
            }
            Self::Res { dir, error } => write!(f, "{dir}: {error}"),
        }
    }
}

impl std::error::Error for AssembleError {}

/// Parses the film `file`; a film with no slices is an error too.
///
/// # Errors
///
/// A film that does not parse, hits [`FILM_RETAINED_BYTES_LIMIT`], or has no slices,
/// naming the file.
pub fn parse_film(file: &NamedBytes) -> Result<FilmTimeline, AssembleError> {
    parse_film_within(file, FILM_RETAINED_BYTES_LIMIT)
}

/// Like [`parse_film`], with an injectable retained-state ceiling in bytes.
///
/// # Errors
///
/// A film that does not parse, hits the ceiling, or has no slices, naming the file.
pub fn parse_film_within(file: &NamedBytes, limit: usize) -> Result<FilmTimeline, AssembleError> {
    let parse_error = |e: stunt_core::flm::FlmError| AssembleError::Parse {
        name: file.name.clone(),
        error: e.to_string(),
    };
    let timeline = FilmTimeline::from_bytes_within(&file.bytes, limit)
        .and_then(FilmTimeline::within_limit)
        .map_err(parse_error)?;
    if timeline.slices().is_empty() {
        return Err(AssembleError::NoSlices {
            name: file.name.clone(),
        });
    }
    Ok(timeline)
}

/// Builds the scene from `files`, without the credits font.
///
/// # Errors
///
/// A loose model, `RES` file or archive that does not decode, or a `RES` set with no shapes.
pub fn assemble(
    files: SceneFiles<'_>,
    log: &mut dyn AssemblyLog,
) -> Result<Assembled, AssembleError> {
    let SceneFiles {
        timeline,
        shapes,
        island,
        open_models,
        kit,
        scenery_detail,
        paint_actors,
        close_seams,
        source_detail,
        world,
    } = files;
    if let ShapeFiles::Single(loose) = &shapes {
        let model = decode_loose_model(loose.as_ref(), paint_actors, close_seams)?;
        log.single_model(&model.name, &timeline);
        return Ok(Assembled {
            scene: FilmScene::with_single_model(timeline, model),
            world_build: Duration::ZERO,
            detail: None,
        });
    }
    let kit =
        open_models.filter(|_| kit && matches!(shapes, ShapeFiles::None | ShapeFiles::Custom(_)));
    let (anchors, map) = (island.anchors.as_deref(), island.map.as_deref());
    let scenery = match (&island.scenery, island.from_player) {
        (Some(bytes), true) => Some(SceneryTree::Image(bytes)),
        (Some(bytes), false) => Some(SceneryTree::Scn(bytes)),
        (None, _) => None,
    };
    let regions = split(&shapes, log)?;
    // Only the models the film reads are cloned: its actors' and, on the kit island, those of
    // the shapes its scenery tree places. Whether actor models are given at all still follows
    // the whole list, as it decides whether an actor with no model draws a 1 m box.
    let in_film: HashSet<u16> = timeline
        .slices()
        .iter()
        .flat_map(|slice| &slice.record.actors)
        .map(|actor| actor.shape_id)
        .collect();
    let (actor_models, scenery_models) = match (kit, open_models) {
        (Some(open_model), _) => {
            let placed = scenery.map_or_default(|s| scenery_shape_ids(s).shapes);
            let any = !open_model.props.is_empty() || !open_model.shapes.is_empty();
            (
                any.then(|| open_model.actors_among(|id| in_film.contains(&id))),
                open_model.all_among(Role::Scenery, |id| placed.contains(&id)),
            )
        }
        (None, Some(open_model)) => (
            (!open_model.props.is_empty()).then(|| {
                open_model
                    .props
                    .iter()
                    .filter(|p| in_film.contains(&p.id))
                    .filter_map(|p| open_model.lookup(p.id, Role::Actor))
                    .collect()
            }),
            Vec::new(),
        ),
        (None, None) => (None, Vec::new()),
    };
    let custom: HashSet<u16> = in_film
        .iter()
        .copied()
        .filter(|&id| id != 0 && !open_models.is_some_and(|o| o.names(id)))
        .collect();
    let external_models = open_models.filter(|_| kit.is_none());
    let (world_source, world) = if let Some(open_model) = external_models {
        if matches!(world, WorldFrom::Build | WorldFrom::Around(_)) {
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
            let mut features = open_model.features.clone();
            drop_town_roads(&mut features);
            features.roads.extend(car_roads(
                &timeline,
                actor_models.as_deref().unwrap_or_default(),
            ));
            let built = build_open_model_world(&features, &clear);
            (WorldSource::External, WorldFrom::Resident(Box::new(built)))
        } else {
            (WorldSource::External, world)
        }
    } else {
        (
            WorldSource::Placed(PlacedIsland {
                map,
                scenery,
                // The kit island keeps `PLAYONE`'s `SP_1NODE` cut, its far substitutes drawn as
                // their catch-all boxes: near shapes at every distance took about 6 times the
                // frame time on CTRY (work/2026-12/1928_playone-island-models/README.md).
                scenery_detail,
            }),
            world,
        )
    };
    let hills = kit.map_or_default(|o| o.hills.clone());
    let stand_ins = (actor_models.is_some() || !scenery_models.is_empty() || !hills.is_empty())
        .then(|| {
            let arc: Arc<dyn stunt_core::world::ShapeStandIns> = Arc::new(OpenModelStandIns {
                actors: actor_models,
                scenery: scenery_models,
                hills,
            });
            arc
        });
    let inputs = SceneInputs {
        film: &[],
        shapes: match &shapes {
            ShapeFiles::Archive(file) => Some(ShapeSource::Archive(&file.bytes)),
            ShapeFiles::Custom(file) => Some(ShapeSource::Custom {
                archive: &file.bytes,
                ids: &custom,
            }),
            ShapeFiles::Res { .. } => Some(ShapeSource::Res(&regions)),
            ShapeFiles::None | ShapeFiles::Single(_) => None,
        },
        anchors,
        world: world_source,
        paint_actors,
        close_seams,
        stand_ins,
    };

    let (scene, report, detail) = match source_detail {
        Some(detail) => FilmScene::load_with_detail_source(timeline, &inputs, detail, world)
            .map(|(scene, report, source)| (scene, report, Some(source))),
        None => FilmScene::load_with_world(timeline, &inputs, world)
            .map(|(scene, report)| (scene, report, None)),
    }
    .map_err(|e| describe(&shapes, e, &regions))?;
    // The open models' explosion and smoke shapes draw the pack's cels: the only images without
    // shape files, and over any of the same id from a custom shapes' archive.
    let scene = match (&shapes, open_models) {
        (ShapeFiles::None, Some(open_model)) => scene.with_images(open_model.cels.clone()),
        (ShapeFiles::Custom(_), Some(open_model)) => {
            let mut images: std::collections::HashMap<_, _> = scene
                .images()
                .map(|(id, image)| (id, image.clone()))
                .collect();
            images.extend(open_model.cels.clone());
            scene.with_images(images)
        }
        _ => scene,
    };
    // Whenever open models draw, the island draws in their palette, which their colours were
    // snapped to (issue #1949); a film drawn from its shapes alone keeps the game's.
    let scene = match open_models.and_then(|o| o.palette.clone()) {
        Some(palette) => scene.with_island_palette(palette),
        None => scene,
    };
    let world_build = scene.world_build();
    let anchor_source = if island.from_player {
        "PLAYONE.EXE"
    } else {
        "ANCHORPT.DAT"
    };
    log.loaded(&scene, &report, anchors.is_some().then_some(anchor_source));
    // The renderer uploads every shape the scene holds, and a scene holds the shapes its world
    // places, baked into the world mesh, too (research/makeone-exe/superset.md section 2).
    let scene = scene.drawn_only();
    // Only the game's `RES` files carry names; a `.ALL` archive's chunks do not, so its labels
    // read `ARCHIVE #N` alone.
    let scene = match &shapes {
        ShapeFiles::Res { .. } => scene.with_shape_names(ShapeNames::from_regions(&regions)),
        _ => scene,
    };
    Ok(Assembled {
        scene,
        world_build,
        detail,
    })
}

/// Splits each `RES` file (none otherwise), refusing a file that does not split and a set
/// with no shape file, which would build a scene with nothing to draw.
fn split<'a>(
    shapes: &'a ShapeFiles,
    log: &mut dyn AssemblyLog,
) -> Result<Vec<ResRegions<'a>>, AssembleError> {
    let ShapeFiles::Res { dir, files } = shapes else {
        return Ok(Vec::new());
    };
    let regions = files
        .iter()
        .map(|file| {
            res_regions(&file.bytes).map_err(|e| AssembleError::Parse {
                name: file.name.clone(),
                error: e.to_string(),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let shape_files = regions
        .iter()
        .filter(|r| r.index < SHAPE_INDEX_LIMIT)
        .count();
    if shape_files == 0 {
        return Err(AssembleError::NoShapeFiles { dir: dir.clone() });
    }
    log.res_shapes(shape_files, dir);
    Ok(regions)
}

/// The message for a scene that would not load from `shapes`.
fn describe(shapes: &ShapeFiles, error: SceneError, regions: &[ResRegions<'_>]) -> AssembleError {
    let ShapeFiles::Res { dir, files } = shapes else {
        let archive = match shapes {
            ShapeFiles::Archive(file) | ShapeFiles::Custom(file) => file.name.as_str(),
            _ => "",
        };
        return AssembleError::Archive {
            name: archive.to_owned(),
            error,
        };
    };
    if let SceneError::Res(LinkError::DuplicateIndex { index }) = error {
        let names = files
            .iter()
            .zip(regions)
            .filter(|(_, r)| r.index == index)
            .map(|(file, _)| file.name.clone())
            .collect();
        return AssembleError::DuplicateIndex { names, index };
    }
    AssembleError::Res {
        dir: dir.clone(),
        error,
    }
}

/// Decodes the loose model, painted when `painted` is set (it is drawn as an actor), with its
/// seams closed when `sealed` is too, or returns the synthetic aircraft when there is none.
fn decode_loose_model(
    model: Option<&LooseModel>,
    painted: bool,
    sealed: bool,
) -> Result<SodModelIr, AssembleError> {
    let Some(model) = model else {
        return Ok(create_default_aircraft_ir());
    };
    let anchors = (!model.anchors.is_empty()).then_some(model.anchors.as_slice());
    let bytes = &model.file.bytes;
    let decoded = if painted {
        let decode = if sealed {
            decode_sod_sealed
        } else {
            decode_sod_painted
        };
        decode(
            bytes,
            &model.stem,
            anchors,
            DecodeMode::Strict,
            ShadeLight::default(),
            AngleBank::REST,
        )
    } else {
        decode_sod(bytes, &model.stem, anchors, DecodeMode::Strict)
    };
    decoded.map_err(|e| AssembleError::Parse {
        name: model.file.name.clone(),
        error: e.to_string(),
    })
}

/// A circular fly-by around the origin: one keyframe per 20 ms tick, 60 by default.
#[must_use]
pub fn synthetic_orbit(max_ticks: Option<usize>) -> FilmTimeline {
    let count = max_ticks.unwrap_or(60).max(1);
    let slices = (0u32..)
        .take(count)
        .map(|tick| {
            let t = tick as f32 * TIMELINE_TICK_SECONDS;
            SliceKeyframe {
                record: TrajectoryRecord {
                    tick,
                    camera: CameraTransform {
                        eye: [40.0 * t.cos(), 15.0, 40.0 * t.sin()],
                        target: [0.0, 0.0, 0.0],
                        fov_degrees: 45.0,
                        roll_radians: 0.0,
                        cut_from_previous: tick == 0,
                        ..Default::default()
                    },
                    actors: Vec::new(),
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: stunt_core::contracts::BankVariables::default(),
                },
                tick,
                tick_duration: u8::from(tick != 0),
            }
        })
        .collect();
    FilmTimeline::new(slices, Vec::new())
}

/// Synthesizes a synthetic aircraft model IR if no external .SOD file was specified.
fn create_default_aircraft_ir() -> SodModelIr {
    let mut ir = SodModelIr::new("FOKKER");

    // Fuselage top: palette 40 (light grey); tail: palette 36; wing roundel decal:
    // palette 232 (red), flag = 1 (coplanar decal, Invariant [I5]).
    let vertex = |position: [f32; 3], palette_index: u8, flags: u8| SodVertex {
        position,
        normal: [0.0, 1.0, 0.0],
        palette_index,
        flags,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    ir.vertices = vec![
        vertex([0.0, 0.5, 4.0], 40, 0),   // nose
        vertex([-4.0, 0.5, 0.0], 40, 0),  // left wing tip
        vertex([4.0, 0.5, 0.0], 40, 0),   // right wing tip
        vertex([0.0, 0.5, -4.0], 36, 0),  // tail
        vertex([-4.0, 0.5, 0.0], 36, 0),  // left wing tip, tail colour
        vertex([4.0, 0.5, 0.0], 36, 0),   // right wing tip, tail colour
        vertex([-2.0, 0.5, 0.2], 232, 1), // roundel
        vertex([-2.5, 0.5, -0.2], 232, 1),
        vertex([-1.5, 0.5, -0.2], 232, 1),
    ];
    ir.indices = vec![
        0, 1, 2, // main wing triangle
        // The tail triangle has its own vertices: the renderer interpolates the index
        // across a polygon, so sharing the wing's corners would shade it 40 -> 36.
        4, 3, 5, // fuselage tail triangle
        6, 7, 8, // decal roundel triangle
    ];

    let root = ir.allocate_node(
        "FUSELAGE",
        None,
        Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 6,
            index_offset: 0,
            index_count: 6,
            is_decal: false,
        },
    );
    ir.allocate_node(
        "ROUNDEL_LEFT",
        Some(root),
        Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 6,
            vertex_count: 3,
            index_offset: 6,
            index_count: 3,
            is_decal: true,
        },
    );
    ir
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island_features::ShapeRow;
    use stunt_core::island_palette::IslandPalette;
    use stunt_core::sprite::SpriteImage;

    /// A log that says nothing.
    struct Quiet;

    impl AssemblyLog for Quiet {
        fn single_model(&mut self, _: &str, _: &FilmTimeline) {}
        fn res_shapes(&mut self, _: usize, _: &str) {}
        fn loaded(&mut self, _: &FilmScene, _: &SceneReport, _: Option<&str>) {}
    }

    #[test]
    fn a_source_detail_keeps_the_detail_source() {
        let kept = |source_detail| {
            let files = SceneFiles {
                timeline: synthetic_orbit(Some(2)),
                shapes: ShapeFiles::None,
                island: Island::default(),
                open_models: None,
                kit: false,
                scenery_detail: 1,
                paint_actors: false,
                close_seams: false,
                source_detail,
                world: WorldFrom::Build,
            };
            assemble(files, &mut Quiet).unwrap().detail.is_some()
        };
        assert!(kept(Some(32)));
        assert!(!kept(None));
    }

    /// One actor, drawing shape `0x0001` (`tests/fixtures/README.md`).
    const TIMELINE_FLM: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_timeline.flm");
    /// Holds shape `0x0001`.
    const MINIMAL_ALL: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.all");
    const MINIMAL_SOD: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.sod");

    /// A `shapes.csv` box for each of `ids`, and one cel, image `0x0900`.
    fn open_models(ids: &[u16]) -> OpenModels {
        let cel = SpriteImage {
            width: 1,
            height: 1,
            pixels: vec![1],
        };
        OpenModels {
            features: crate::island_features::parse_island_features(
                "[coast]\ncentre = [0, 0]\nradius = 10\n",
            )
            .unwrap(),
            props: Vec::new(),
            shapes: ids
                .iter()
                .map(|&id| ShapeRow {
                    id,
                    bounds: Some(([-1.0; 3], [1.0; 3])),
                    lift: 0.0,
                    family: String::new(),
                    tris: None,
                    near: 0,
                    films_create: None,
                    line: 2,
                })
                .collect(),
            hills: Vec::new(),
            cels: std::iter::once((0x0900, cel)).collect(),
            palette: IslandPalette::new(&[(90, 140, 60)]),
            origins: Vec::new(),
        }
    }

    /// The scene of the timeline fixture with the custom shapes of `archive` and `models`, on
    /// a kit island whose scenery tree is `tree`.
    fn custom_scene(archive: &[u8], models: &OpenModels, tree: Vec<u8>) -> FilmScene {
        let file = |name: &str, bytes: &[u8]| NamedBytes {
            name: name.to_owned(),
            bytes: bytes.to_vec(),
        };
        let files = SceneFiles {
            timeline: parse_film(&file("T.FLM", TIMELINE_FLM)).unwrap(),
            shapes: ShapeFiles::Custom(file("T.ALL", archive)),
            island: Island {
                anchors: Some(Vec::new()),
                map: None,
                scenery: Some(tree),
                from_player: true,
            },
            open_models: Some(models),
            kit: true,
            scenery_detail: 1,
            paint_actors: false,
            close_seams: false,
            source_detail: None,
            world: WorldFrom::Build,
        };
        assemble(files, &mut Quiet).unwrap().scene
    }

    fn name_of(scene: &FilmScene, id: u16) -> Option<&str> {
        scene
            .shapes()
            .find(|(i, _)| *i == id)
            .map(|(_, ir)| ir.name.as_str())
    }

    #[test]
    fn a_custom_shape_draws_from_the_archive_and_a_named_one_from_its_open_model() {
        let custom = custom_scene(MINIMAL_ALL, &open_models(&[2]), Vec::new());
        assert_eq!(name_of(&custom, 1), Some("MODEL_0001.SOD"));
        assert!(custom.images().any(|(id, _)| id == 0x0900), "the cels stay");

        let stock = custom_scene(MINIMAL_ALL, &open_models(&[1]), Vec::new());
        assert_eq!(name_of(&stock, 1), Some("OPEN_MODEL_0001"));

        let lacking = stunt_core::vfs::write_all(&[(2, MINIMAL_SOD)]).unwrap();
        let boxed = custom_scene(&lacking, &open_models(&[2]), Vec::new());
        assert_ne!(name_of(&boxed, 1), Some("MODEL_0001.SOD"));
    }

    #[test]
    fn scenery_keeps_its_open_model_beside_custom_shapes() {
        // `SP_LIST` over an `SP_POS`, an `SP_1NODE` and an `SP_LIST` of the shapes `0x0101`
        // and `0x0102`, in the 16-bit words `PLAYONE`'s tree holds.
        let tree = [
            20u16, 6, 0, 0, 0, 0, 0, 16, 2, 0x0103, 10, 105, 26, 20, 34, 38, 0, 10, 0x0101, 10,
            0x0102,
        ];
        let tree = tree
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect::<Vec<u8>>();
        let scene = custom_scene(MINIMAL_ALL, &open_models(&[0x0101, 0x0102, 0x0103]), tree);
        let world = scene.world().expect("a kit island");
        assert!(world.placements.records.iter().any(|r| r.shape == 0x0101));
        assert_eq!(name_of(&scene, 1), Some("MODEL_0001.SOD"));
        assert!(scene.images().any(|(id, _)| id == 0x0900));
    }

    #[test]
    fn parse_film_within_rejects_a_film_over_the_retained_limit() {
        let file = NamedBytes {
            name: "MINIMAL.FLM".to_owned(),
            bytes: include_bytes!("../../../tests/fixtures/synthetic_minimal.flm").to_vec(),
        };
        assert!(matches!(
            parse_film_within(&file, 1),
            Err(AssembleError::Parse { name, .. }) if name == "MINIMAL.FLM"
        ));
        parse_film_within(&file, usize::MAX).unwrap();
    }

    /// Still-open car roads come out in actor-id order on every run, after any road that
    /// closed earlier in time (#2848). Eight trailing cars, listed in descending actor-id
    /// order in each slice, make the old `HashMap` drain match this order by chance about
    /// once in 40,000 runs.
    #[test]
    fn car_roads_return_still_open_tracks_in_actor_id_order() {
        use stunt_core::contracts::{ActorTransform, BankVariables, TrajectoryRecord};
        use stunt_core::flm::SliceKeyframe;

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
}
