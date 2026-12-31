//! Looks, the kit, and a film's scene built from bytes.

use std::collections::{BTreeSet, HashSet};
use std::fmt;
use std::str::FromStr;
use stunt_audio::music::Songs;
use stunt_audio::sound::{SoundBank, cued_res_sounds};
use stunt_core::contracts::CameraTransform;
use stunt_core::contracts::palette::MODE_13H_PALETTE;
use stunt_core::credits::{ClipRect, CreditLines, draw_credits};
use stunt_core::flm::{FILM_RETAINED_BYTES_LIMIT, FilmTimeline};
use stunt_core::font::PFont;
use stunt_core::gtl::TimbreBank;
use stunt_core::island::PlayerIsland;
use stunt_core::island_palette::IslandPalette;

use stunt_core::link::{SHAPE_INDEX_LIMIT, shape_chunks};
use stunt_core::scene::{
    DetailSource, DetailWindow, DetailWorld, FilmScene, PlacedIsland, SceneInputs, SceneReport,
    ShapeNames, ShapeSource, WorldFrom, WorldSource,
};
use stunt_core::vfs::{ResRegions, parse_all, res_regions};
use stunt_core::world::{PropOpenModel, SceneryTree, World};
use stunt_render::{Explosions, Look, ModernEffects, RenderOptions, Smoke, SunPreset};
use stunt_scene::assemble::{
    AssemblyLog, Island, NamedBytes, SceneFiles, ShapeFiles, assemble, parse_film_within,
};
use stunt_scene::island_features::OpenModels;
use stunt_scene::{AssetSource as _, MemSource};

/// How many times `PLAYONE`'s scenery detail the modern look draws, as `stuntreel --look modern`.
pub const MODERN_SCENERY_DETAIL: u8 = 32;

/// The kit's island, font and instruments, read once from the kit zip.
#[derive(Debug)]
pub struct Kit {
    source: MemSource,
    island: PlayerIsland,
    font: PFont,
    /// `VDATA.BIN`, the music's instruments, when the kit holds a readable one.
    timbres: Option<Vec<u8>>,
    film_limit: usize,
}

/// Why the kit or a film could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum PlayerError {
    /// The kit zip, or a file in it, could not be read.
    #[error("kit: {0}")]
    Kit(String),
    /// The film or its shapes could not be read.
    #[error("film: {0}")]
    Film(String),
    /// The film draws on open models, which the page has not handed over yet.
    #[error("the open models are still loading")]
    NoOpenModels,
    /// The film was asked to draw its own `.ALL`, which it came without.
    #[error("this film came without its .ALL")]
    NoArchive,
    /// The film was asked to draw the game's shapes, and no game `RES` file holds any.
    #[error("no game folder with shape files has been opened")]
    NoGameFiles,
    /// A game `RES` file could not be read.
    #[error("game folder: {0}")]
    Game(String),
}

/// Which shapes a film draws: the page's Shapes picker (D12, issue #2416).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drawn {
    /// Its own `.ALL` archive, the original look.
    Own,
    /// The visitor's game `RES` files, with a box for each custom shape they lack.
    Game,
    /// The open models.
    Open,
}

impl FromStr for Drawn {
    type Err = String;

    /// The shapes named `name` (`own`, `game` or `open`).
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "own" => Ok(Self::Own),
            "game" => Ok(Self::Game),
            "open" => Ok(Self::Open),
            _ => Err(format!("unknown shapes {name:?}")),
        }
    }
}

impl fmt::Display for Drawn {
    /// The name [`FromStr`] reads.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Own => "own",
            Self::Game => "game",
            Self::Open => "open",
        })
    }
}

/// A loaded film's bytes and which shapes it draws.
#[derive(Debug, Clone)]
pub struct FilmBytes {
    /// The `.FLM` script.
    pub flm: Vec<u8>,
    /// Its own `.ALL` archive, when it came with one.
    pub all: Option<Vec<u8>>,
    /// Which shapes it draws; never [`Drawn::Own`] without `all`.
    pub drawn: Drawn,
}

impl FilmBytes {
    /// A film with its archive `all`, drawn on `drawn`.
    #[must_use]
    pub fn with_archive(flm: Vec<u8>, all: Vec<u8>, drawn: Drawn) -> Self {
        Self {
            flm,
            all: Some(all),
            drawn,
        }
    }

    /// A script without an archive, drawn on `drawn`, the game's shapes or the open models.
    ///
    /// # Errors
    /// [`PlayerError::NoArchive`] for [`Drawn::Own`].
    pub fn script(flm: Vec<u8>, drawn: Drawn) -> Result<Self, PlayerError> {
        if drawn == Drawn::Own {
            return Err(PlayerError::NoArchive);
        }
        Ok(Self {
            flm,
            all: None,
            drawn,
        })
    }

    /// The samples and songs it plays: its `.ALL`'s, or, for a film without one, the stock
    /// sounds `timeline`, its own, cues from `game`'s sound files. Songs can play only with a
    /// timbre bank (`has_bank`).
    #[must_use]
    pub fn sounds(
        &self,
        timeline: &FilmTimeline,
        game: &GameFiles,
        has_bank: bool,
    ) -> (SoundBank, Songs) {
        if let Some(all) = &self.all {
            return (SoundBank::from_all(all), Songs::from_all(all, has_bank));
        }
        // Each split as `GameFiles::add_sound` did.
        let files: Vec<ResRegions<'_>> = game
            .sounds
            .iter()
            .filter_map(|file| res_regions(&file.bytes).ok())
            .collect();
        let chunks = cued_res_sounds(&files, timeline);
        (
            SoundBank::from_chunks(chunks.iter().copied()),
            Songs::from_chunks(chunks.iter().copied(), has_bank),
        )
    }

    /// The shapes it draws: its archive, `game`'s files, or `models`. The game's files need
    /// the open models too, which draw the shapes the files lack: a custom shape as a box.
    ///
    /// # Errors
    /// [`PlayerError::NoOpenModels`] when it needs open models and `models` is `None`;
    /// [`PlayerError::NoGameFiles`] when it draws the game's shapes and `game` holds none.
    pub fn shapes<'a>(
        &'a self,
        models: Option<&'a OpenModels>,
        game: &'a GameFiles,
    ) -> Result<FilmShapes<'a>, PlayerError> {
        match (self.drawn, &self.all) {
            (Drawn::Own, Some(all)) => Ok(FilmShapes::Archive(all)),
            (Drawn::Own, None) => Err(PlayerError::NoArchive),
            (Drawn::Game, _) if !game.has_shapes() => Err(PlayerError::NoGameFiles),
            (Drawn::Game, _) => models
                .map(|models| FilmShapes::Game { game, models })
                .ok_or(PlayerError::NoOpenModels),
            // An archive that does not parse gives no custom shapes rather than no film.
            (Drawn::Open, all) => models
                .map(|models| FilmShapes::Open {
                    models,
                    all: all.as_deref().filter(|all| parse_all(all).is_ok()),
                })
                .ok_or(PlayerError::NoOpenModels),
        }
    }
}

/// The visitor's game files, each split once to check it: the `RES` files (issue #2416) and
/// the stock sound files.
#[derive(Debug, Default)]
pub struct GameFiles {
    files: Vec<NamedBytes>,
    /// `MUSIC1.XMA`, `SNDFX1.SMP` and the like, which a film without its `.ALL` plays from.
    sounds: Vec<NamedBytes>,
}

impl GameFiles {
    /// Keeps the `RES` file `bytes`, named `name` in messages; whether it holds shapes.
    ///
    /// # Errors
    /// [`PlayerError::Game`] when it is not a `RES` file, or holds shapes under the index of
    /// a shape file kept, which would leave a shape id meaning two shapes.
    pub fn add(&mut self, name: &str, bytes: Vec<u8>) -> Result<bool, PlayerError> {
        let game_error = |error: String| PlayerError::Game(format!("{name}: {error}"));
        let index = res_regions(&bytes)
            .map_err(|e| game_error(e.to_string()))?
            .index;
        let shapes = index < SHAPE_INDEX_LIMIT;
        if let Some(other) = self
            .files
            .iter()
            .find(|f| shapes && f.bytes.get(2) == Some(&index))
        {
            return Err(game_error(format!(
                "shares index 0x{index:02X} with {}",
                other.name
            )));
        }
        self.files.push(NamedBytes {
            name: name.to_owned(),
            bytes,
        });
        Ok(shapes)
    }

    /// Keeps the sound file `bytes`, a `RES` file by another name, named `name` in messages.
    ///
    /// # Errors
    /// [`PlayerError::Game`] when it is not a `RES` file.
    pub fn add_sound(&mut self, name: &str, bytes: Vec<u8>) -> Result<(), PlayerError> {
        res_regions(&bytes).map_err(|e| PlayerError::Game(format!("{name}: {e}")))?;
        self.sounds.push(NamedBytes {
            name: name.to_owned(),
            bytes,
        });
        Ok(())
    }

    /// Forgets every file, sound files included.
    pub fn clear(&mut self) {
        self.files.clear();
        self.clear_sounds();
    }

    /// Forgets the sound files, keeping the `RES` files.
    pub fn clear_sounds(&mut self) {
        self.sounds.clear();
    }

    /// Whether any sound file is kept.
    #[must_use]
    pub fn has_sounds(&self) -> bool {
        !self.sounds.is_empty()
    }

    /// Whether any kept file holds shapes.
    #[must_use]
    pub fn has_shapes(&self) -> bool {
        self.files
            .iter()
            .any(|f| f.bytes.get(2).is_some_and(|&i| i < SHAPE_INDEX_LIMIT))
    }

    /// Every kept file split, as [`GameFiles::add`] checked it would.
    pub(crate) fn regions(&self) -> Result<Vec<ResRegions<'_>>, PlayerError> {
        self.files
            .iter()
            .map(|f| {
                res_regions(&f.bytes).map_err(|e| PlayerError::Game(format!("{}: {e}", f.name)))
            })
            .collect()
    }
}

fn kit_error(error: impl fmt::Display) -> PlayerError {
    PlayerError::Kit(error.to_string())
}

impl Kit {
    /// Reads `PLAYONE.EXE`'s island, `PFONT.BIN` and `VDATA.BIN` from the kit zip `bytes`. A kit
    /// without a readable `VDATA.BIN` still opens, with music silent.
    ///
    /// # Errors
    /// [`PlayerError::Kit`] when the zip is unreadable or lacks `PLAYONE.EXE` or `PFONT.BIN`.
    pub fn from_zip(bytes: &[u8]) -> Result<Self, PlayerError> {
        let source = MemSource::from_zip(bytes).map_err(kit_error)?;
        let need = |key: &str| {
            source
                .read(key)
                .map_err(kit_error)?
                .map(std::borrow::Cow::into_owned)
                .ok_or_else(|| PlayerError::Kit(format!("no {key} in the kit")))
        };
        let island = PlayerIsland::from_exe(&need("PLAYONE.EXE")?).map_err(kit_error)?;
        let font = PFont::parse(&need("PFONT.BIN")?).map_err(kit_error)?;
        let timbres = readable_timbres(&source);
        Ok(Self {
            source,
            island,
            font,
            timbres,
            film_limit: FILM_RETAINED_BYTES_LIMIT,
        })
    }

    /// The bytes of `VDATA.BIN`, which [`TimbreBank::parse`] reads; `None` when the kit holds
    /// none that does.
    #[must_use]
    pub fn timbres(&self) -> Option<&[u8]> {
        self.timbres.as_deref()
    }

    /// The kit film `name` (such as `CTRY`): its `.FLM` and `.ALL` bytes from `VAULT/`.
    ///
    /// # Errors
    /// [`PlayerError::Kit`] when the kit holds no such film.
    pub fn film(&self, name: &str) -> Result<(Vec<u8>, Vec<u8>), PlayerError> {
        let read = |ext: &str| {
            let key = format!("VAULT/{name}.{ext}");
            self.source
                .read(&key)
                .map_err(kit_error)?
                .map(std::borrow::Cow::into_owned)
                .ok_or_else(|| PlayerError::Kit(format!("no {key} in the kit")))
        };
        Ok((read("FLM")?, read("ALL")?))
    }

    /// The [`SceneInputs`] both archive- and game-drawn films share: the kit island's
    /// anchors and scenery tree, no film bytes or map of their own, and the look's
    /// paint-actors choice; only `shapes`, the stand-in `open_model_props` and the
    /// `scenery_detail` differ between loads.
    fn inputs<'a>(
        &'a self,
        look: PlayerLook,
        scenery_detail: u8,
        shapes: ShapeSource<'a>,
        open_model_props: Option<&'a [PropOpenModel]>,
    ) -> SceneInputs<'a> {
        let stand_ins = open_model_props.map(|props| {
            let arc: std::sync::Arc<dyn stunt_core::world::ShapeStandIns> =
                std::sync::Arc::new(stunt_core::world::OpenModelStandIns {
                    actors: Some(props.to_vec()),
                    ..stunt_core::world::OpenModelStandIns::default()
                });
            arc
        });
        SceneInputs {
            film: &[],
            shapes: Some(shapes),
            anchors: Some(&self.island.anchor_table),
            world: WorldSource::Placed(PlacedIsland {
                scenery: Some(SceneryTree::Image(&self.island.tree)),
                scenery_detail,
                ..PlacedIsland::default()
            }),
            paint_actors: look != PlayerLook::Diagnostic,
            close_seams: look.is_modern(),
            stand_ins,
        }
    }

    /// The scene of the film `flm` on the kit island, its shapes from `shapes`, built for
    /// `look`: painted actors for the classic and modern looks, the modern look's scenery detail and effect
    /// assets, and the font the diagnostic labels draw with.
    ///
    /// # Errors
    /// [`PlayerError::Film`] when the film or its archive is unreadable or the film hits
    /// [`FILM_RETAINED_BYTES_LIMIT`];
    /// [`PlayerError::Game`] when a game file is.
    pub fn scene(
        &self,
        flm: &[u8],
        shapes: FilmShapes<'_>,
        look: PlayerLook,
    ) -> Result<FilmScene, PlayerError> {
        let (scene, _source) = self.build_scene(flm, shapes, look, false, WorldFrom::Build)?;
        Ok(scene)
    }

    /// [`Self::scene`] by detail windows: the scene's own world is at classic detail, and the
    /// [`DetailSource`] builds each window's at a finer one ([`Self::window_world`]). A look with
    /// no finer detail loads as [`Self::scene`] does, with `None`.
    ///
    /// `reuse` is the classic-detail world an earlier call built for the same film, shapes
    /// and files, under any look; the scene then draws it instead of building it again.
    ///
    /// # Errors
    /// As [`Self::scene`].
    pub fn detail_scene(
        &self,
        flm: &[u8],
        shapes: FilmShapes<'_>,
        look: PlayerLook,
        reuse: Option<World>,
    ) -> Result<(FilmScene, Option<DetailSource>), PlayerError> {
        let world = reuse.map_or(WorldFrom::Build, |world| {
            WorldFrom::Resident(Box::new(world))
        });
        self.build_scene(flm, shapes, look, look.scenery_detail() > 1, world)
    }

    /// The modern look's [`DetailSource`] alone, with a scene that has its timeline and no
    /// world: what a worker builds windows from.
    ///
    /// # Errors
    /// As [`Self::scene`], and [`PlayerError::Film`] when the film has no detail windows.
    pub fn window_source(
        &self,
        flm: &[u8],
        shapes: FilmShapes<'_>,
    ) -> Result<(FilmScene, DetailSource), PlayerError> {
        let (scene, source) =
            self.build_scene(flm, shapes, PlayerLook::Modern, true, WorldFrom::Nothing)?;
        let source =
            source.ok_or_else(|| PlayerError::Film("the film has no detail windows".to_owned()))?;
        Ok((scene, source))
    }

    /// The world of `window` at scenery `detail`, from `source`, which
    /// [`Self::detail_scene`] gave; `None` as [`DetailSource::build`] says.
    #[must_use]
    pub fn window_world(
        &self,
        source: &DetailSource,
        window: &DetailWindow,
        detail: u8,
    ) -> Option<DetailWorld> {
        let scenery = SceneryTree::Image(&self.island.tree);
        source.build(scenery, None, window, detail)
    }

    /// The world a flight of the film `flm` from `at` draws, to swap into its loaded scene:
    /// classic-detail scenery seen from the film's cameras and from all round `at`.
    ///
    /// `None` for [`FilmShapes::Archive`], whose shapes are only those the film saw.
    ///
    /// # Errors
    /// As [`Self::scene`].
    pub fn flight_world(
        &self,
        flm: &[u8],
        shapes: FilmShapes<'_>,
        look: PlayerLook,
        at: [f32; 3],
    ) -> Result<Option<DetailWorld>, PlayerError> {
        if matches!(shapes, FilmShapes::Archive(_)) {
            return Ok(None);
        }
        let world = WorldFrom::Around(flight_cameras(at));
        let (scene, _source) = self.build_scene(flm, shapes, look, true, world)?;
        Ok(scene.into_detail_world())
    }

    fn build_scene(
        &self,
        flm: &[u8],
        shapes: FilmShapes<'_>,
        look: PlayerLook,
        windowed: bool,
        world: WorldFrom,
    ) -> Result<(FilmScene, Option<DetailSource>), PlayerError> {
        // Only a load that keeps a detail source takes a world; its source is dropped when
        // the look has no finer detail.
        let takes_world = windowed || matches!(world, WorldFrom::Resident(_));
        // A flight's world is at classic detail in every look, as is its choice of shapes: a
        // grid walked at a finer detail would decode far more than the world places.
        let source_detail = takes_world.then(|| match world {
            WorldFrom::Around(_) => 1,
            _ => look.scenery_detail(),
        });
        let scenery_detail = if windowed { 1 } else { look.scenery_detail() };
        let film_error = |error: &dyn fmt::Display| PlayerError::Film(error.to_string());
        let load = |timeline, inputs: &SceneInputs<'_>, world| match source_detail {
            Some(detail) => FilmScene::load_with_detail_source(timeline, inputs, detail, world)
                .map(|(scene, _report, source)| (scene, windowed.then_some(source))),
            None => FilmScene::load_with_timeline(timeline, inputs)
                .map(|(scene, _report)| (scene, None)),
        };
        let (scene, source) = match shapes {
            FilmShapes::Archive(all) => {
                let timeline = FilmTimeline::from_bytes_within(flm, self.film_limit)
                    .and_then(FilmTimeline::within_limit)
                    .map_err(|e| film_error(&e))?;
                let inputs = self.inputs(look, scenery_detail, ShapeSource::Archive(all), None);
                let (scene, source) = load(timeline, &inputs, world).map_err(|e| film_error(&e))?;
                (scene.drawn_only(), source)
            }
            FilmShapes::Game { game, models } => {
                let regions = game.regions()?;
                let timeline = FilmTimeline::from_bytes_within(flm, self.film_limit)
                    .and_then(FilmTimeline::within_limit)
                    .map_err(|e| film_error(&e))?;
                // The open models stand in for the actor shapes the files lack, a custom
                // shape with no `.ALL` among them as a 1 m box; the island draws the game's.
                let in_film: HashSet<u16> = timeline
                    .slices()
                    .iter()
                    .flat_map(|slice| &slice.record.actors)
                    .map(|actor| actor.shape_id)
                    .collect();
                let actors = models.actors_among(|id| in_film.contains(&id));
                let inputs = self.inputs(
                    look,
                    scenery_detail,
                    ShapeSource::Res(&regions),
                    Some(&actors),
                );
                let (scene, source) = load(timeline, &inputs, world).map_err(|e| film_error(&e))?;
                let scene = scene
                    .drawn_only()
                    .with_shape_names(ShapeNames::from_regions(&regions));
                (scene, source)
            }
            FilmShapes::Open { models, all } => {
                let timeline = parse_film_within(
                    &NamedBytes {
                        name: "the film".to_owned(),
                        bytes: flm.to_vec(),
                    },
                    self.film_limit,
                )
                .map_err(|e| film_error(&e))?;
                let files = SceneFiles {
                    timeline,
                    shapes: all.map_or(ShapeFiles::None, |bytes| {
                        ShapeFiles::Custom(NamedBytes {
                            name: "its .ALL".to_owned(),
                            bytes: bytes.to_vec(),
                        })
                    }),
                    island: Island {
                        anchors: Some(self.island.anchor_table.clone()),
                        map: None,
                        scenery: Some(self.island.tree.clone()),
                        from_player: true,
                    },
                    open_models: Some(models),
                    kit: true,
                    scenery_detail,
                    paint_actors: look != PlayerLook::Diagnostic,
                    close_seams: look.is_modern(),
                    source_detail,
                    world,
                };
                let assembled = assemble(files, &mut QuietLog).map_err(|e| film_error(&e))?;
                (assembled.scene, assembled.detail.filter(|_| windowed))
            }
        };
        let scene = scene.with_font(self.font.clone());
        let scene = if look.is_modern() {
            scene.with_blasts().with_smoke().with_impacts()
        } else {
            scene
        };
        Ok((scene, source))
    }
}

/// Metres between the cameras a flight's world is seen from.
const FLIGHT_GRID_STEP: f32 = 500.0;
/// Cameras of that grid between the takeover and its edge.
const FLIGHT_GRID_RINGS: i16 = 12;
/// How high over sea level they stand, in metres.
const FLIGHT_GRID_HEIGHT: f32 = 100.0;
/// Half the side of the square about the origin outside which the island has nothing to see.
const ISLAND_HALF_SIDE: f32 = 9_000.0;

/// The cameras a flight from `at` adds to the film's: a level one at each point of a grid
/// within 6 km of `at` and over the island.
fn flight_cameras(at: [f32; 3]) -> Vec<CameraTransform> {
    let [x, _, z] = at;
    let reach = f32::from(FLIGHT_GRID_RINGS) * FLIGHT_GRID_STEP;
    let steps = -FLIGHT_GRID_RINGS..=FLIGHT_GRID_RINGS;
    steps
        .clone()
        .flat_map(|i| steps.clone().map(move |k| (i, k)))
        .map(|(i, k)| {
            (
                f32::from(i) * FLIGHT_GRID_STEP,
                f32::from(k) * FLIGHT_GRID_STEP,
            )
        })
        .filter(|&(dx, dz)| dx.hypot(dz) <= reach)
        .map(|(dx, dz)| [x + dx, FLIGHT_GRID_HEIGHT, z + dz])
        .filter(|&[x, _, z]| x.abs() <= ISLAND_HALF_SIDE && z.abs() <= ISLAND_HALF_SIDE)
        .map(|eye| CameraTransform {
            eye,
            target: [eye[0], eye[1], eye[2] - 1_000.0],
            cut_from_previous: true,
            ..CameraTransform::default()
        })
        .collect()
}

/// `VDATA.BIN` from `source`, if it is there and reads as a timbre bank.
fn readable_timbres(source: &MemSource) -> Option<Vec<u8>> {
    let bytes = source.read("VDATA.BIN").ok()??.into_owned();
    TimbreBank::parse(&bytes).ok().map(|_| bytes)
}

/// Where a film's shapes come from.
#[derive(Debug, Clone, Copy)]
pub enum FilmShapes<'a> {
    /// The film's own `.ALL` archive, the original look.
    Archive(&'a [u8]),
    /// The visitor's game `RES` files, and the open models for the actor shapes they lack.
    Game {
        /// The game's files.
        game: &'a GameFiles,
        /// The models drawn for actor shapes `game` lacks.
        models: &'a OpenModels,
    },
    /// The open models, for a film without its `.ALL` or by choice (D12): shapes, the island's
    /// included, draw as their stand-ins, in the open models' palette, but for the custom
    /// shapes `all` holds.
    Open {
        /// The models.
        models: &'a OpenModels,
        /// The film's own `.ALL`, for its custom shapes.
        all: Option<&'a [u8]>,
    },
}

impl FilmShapes<'_> {
    /// The actor shapes of `timeline` drawn as a plain 1 m box: those neither the shape files
    /// nor the open models supply, such as a custom shape whose `.ALL` is missing. Sorted;
    /// none for a film's own archive, which leaves a shape it lacks undrawn.
    ///
    /// # Errors
    /// [`PlayerError::Game`] when the game's files do not split or two share a shape index.
    pub fn boxed(self, timeline: &FilmTimeline) -> Result<Vec<u16>, PlayerError> {
        let (supplied, models) = match self {
            Self::Archive(_) => return Ok(Vec::new()),
            Self::Game { game, models } => {
                let regions = game.regions()?;
                let chunks =
                    shape_chunks(&regions).map_err(|e| PlayerError::Game(e.to_string()))?;
                (chunks.into_keys().collect(), models)
            }
            Self::Open { models, .. } => (
                self.custom(timeline).into_iter().collect::<BTreeSet<_>>(),
                models,
            ),
        };
        Ok(timeline_actor_shapes(timeline)
            .into_iter()
            .filter(|&id| !supplied.contains(&id) && !models.names(id))
            .collect())
    }

    /// The custom actor shapes of `timeline` the open models draw from the film's `.ALL`:
    /// those no row names that it holds. Sorted; none for any other source.
    #[must_use]
    pub fn custom(self, timeline: &FilmTimeline) -> Vec<u16> {
        let Self::Open {
            models,
            all: Some(all),
        } = self
        else {
            return Vec::new();
        };
        let Ok(archive) = parse_all(all) else {
            return Vec::new();
        };
        timeline_actor_shapes(timeline)
            .into_iter()
            .filter(|&id| {
                !models.names(id) && archive.entries.contains_key(&format!("MODEL_{id:04X}.SOD"))
            })
            .collect()
    }
}

/// The actor shapes `timeline` draws, without the empty `0`.
fn timeline_actor_shapes(timeline: &FilmTimeline) -> BTreeSet<u16> {
    timeline
        .slices()
        .iter()
        .flat_map(|slice| &slice.record.actors)
        .map(|actor| actor.shape_id)
        .filter(|&id| id != 0)
        .collect()
}

/// The actor shapes the film script `flm` draws, sorted and distinct, without the empty `0`:
/// the page fetches a lazy pack's zip (#2491) only for a film that names one of its ids.
///
/// # Errors
/// [`PlayerError::Film`] when `flm` is not a film script or hits
/// [`FILM_RETAINED_BYTES_LIMIT`].
pub fn actor_shapes(flm: &[u8]) -> Result<Vec<u16>, PlayerError> {
    actor_shapes_within(flm, FILM_RETAINED_BYTES_LIMIT)
}

/// Like [`actor_shapes`], with an injectable retained-state ceiling in bytes.
fn actor_shapes_within(flm: &[u8], limit: usize) -> Result<Vec<u16>, PlayerError> {
    let timeline = FilmTimeline::from_bytes_within(flm, limit)
        .and_then(FilmTimeline::within_limit)
        .map_err(|e| PlayerError::Film(e.to_string()))?;
    Ok(timeline_actor_shapes(&timeline).into_iter().collect())
}

/// Assembly's progress, which the page does not show.
struct QuietLog;

impl AssemblyLog for QuietLog {
    fn single_model(&mut self, _name: &str, _timeline: &FilmTimeline) {}
    fn res_shapes(&mut self, _count: usize, _dir: &str) {}
    fn loaded(&mut self, _scene: &FilmScene, _report: &SceneReport, _anchors: Option<&str>) {}
}

/// The credits raster's width: `PLAYONE`'s 320-column Mode 13h page.
pub const CREDITS_WIDTH: usize = 320;
/// The credits raster's height: the 200-row page, which the 4:3 frame shows whole (`[I6]`).
pub const CREDITS_HEIGHT: usize = 200;

/// `lines` as 320x200 RGBA rows, in `PLAYONE.EXE`'s glyphs, ink and shadow.
///
/// Ink 255 over a colour 0 shadow, in the colours of the palette `island` recolours; every
/// other pixel is transparent. The text is centred over all 200 rows, as a render without
/// `--viewport-rows` centres it, not in `PLAYONE`'s 185-row view
/// (`research/formats/auxiliary/pfont.md` section 4).
#[must_use]
pub fn credits_rgba(font: &PFont, island: Option<&IslandPalette>, lines: &CreditLines) -> Vec<u8> {
    let palette = island.map_or(MODE_13H_PALETTE, |island| island.apply(&MODE_13H_PALETTE));
    let mut rgba = vec![0; CREDITS_WIDTH * CREDITS_HEIGHT * 4];
    let rect = ClipRect {
        left: 0,
        top: 0,
        right: 319,
        bottom: 199,
    };
    draw_credits(font, lines, rect, &mut |x, y, index| {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return;
        };
        if x >= CREDITS_WIDTH || y >= CREDITS_HEIGHT {
            return;
        }
        let Some(&(r, g, b)) = palette.get(usize::from(index)) else {
            return;
        };
        let at = (y * CREDITS_WIDTH + x) * 4;
        if let Some(pixel) = rgba.get_mut(at..at + 4) {
            pixel.copy_from_slice(&[r, g, b, 255]);
        }
    });
    rgba
}

/// The player's looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerLook {
    /// The game's own Mode 13h look.
    Classic,
    /// The modern look with `stuntreel --look modern`'s default finish, faint cel shading
    /// included.
    Modern,
    /// The modern look without cel shading (`stuntreel --look modern --no-cel`).
    Smooth,
    /// The diagnostic look, objects labelled.
    Diagnostic,
}

/// The modern look's quality preset: what the page's Quality select chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Quality {
    /// Detail, bloom and antialiasing off, for weak GPUs.
    Low,
    /// The look as `stuntreel --look modern` defaults it. The default.
    #[default]
    Standard,
    /// Standard plus opt-in sun shadows and clouds.
    High,
}

impl FromStr for Quality {
    type Err = String;

    /// The preset named `name` (`low`, `standard` or `high`, lowercase only).
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "low" => Ok(Self::Low),
            "standard" => Ok(Self::Standard),
            "high" => Ok(Self::High),
            _ => Err(format!("unknown quality {name:?}")),
        }
    }
}

impl fmt::Display for Quality {
    /// The name [`FromStr`] reads.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Low => "low",
            Self::Standard => "standard",
            Self::High => "high",
        })
    }
}

impl FromStr for PlayerLook {
    type Err = String;

    /// The look named `name` (`classic`, `modern`, `smooth` or `diagnostic`).
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "classic" => Ok(Self::Classic),
            "modern" => Ok(Self::Modern),
            "smooth" => Ok(Self::Smooth),
            "diagnostic" => Ok(Self::Diagnostic),
            _ => Err(format!("unknown look {name:?}")),
        }
    }
}

impl fmt::Display for PlayerLook {
    /// The name [`FromStr`] reads.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Classic => "classic",
            Self::Modern => "modern",
            Self::Smooth => "smooth",
            Self::Diagnostic => "diagnostic",
        })
    }
}

impl PlayerLook {
    /// Whether this is the modern look, with cel shading or without.
    #[must_use]
    pub fn is_modern(self) -> bool {
        matches!(self, Self::Modern | Self::Smooth)
    }

    /// The renderer's look.
    #[must_use]
    pub const fn render_look(self) -> Look {
        match self {
            Self::Classic => Look::Mode13h,
            Self::Modern | Self::Smooth => Look::Modern,
            Self::Diagnostic => Look::Diagnostic,
        }
    }

    /// How many times `PLAYONE`'s scenery detail this look draws.
    #[must_use]
    pub fn scenery_detail(self) -> u8 {
        if self.is_modern() {
            MODERN_SCENERY_DETAIL
        } else {
            1
        }
    }

    /// The render options: the modern look's finish as `stuntreel --look modern` defaults it,
    /// without its opt-in sun shadows and clouds. `quality` changes only the modern look's
    /// effects, and `sun` its time of day; the classic and diagnostic looks ignore both.
    #[must_use]
    pub fn options(self, quality: Quality, sun: SunPreset) -> RenderOptions {
        let modern = self.is_modern();
        let cel = self == Self::Modern;
        let mut options = RenderOptions {
            look: self.render_look(),
            effects: ModernEffects {
                grade: modern,
                vignette: modern && !cel,
                cel,
                detail: modern,
                antialias: modern,
                bloom: modern,
                smoke: if modern {
                    Smoke::Billboards
                } else {
                    Smoke::Cels
                },
                explosions: if modern {
                    Explosions::TexturedFacets
                } else {
                    Explosions::Cels
                },
                dust: modern,
                lamp_lights: modern,
                sun: if modern { sun } else { SunPreset::Film },
                ..ModernEffects::default()
            },
            labels: self == Self::Diagnostic,
            ..RenderOptions::default()
        };
        if modern {
            match quality {
                Quality::Low => {
                    options.effects.detail = false;
                    options.effects.bloom = false;
                    options.effects.antialias = false;
                }
                Quality::Standard => {}
                Quality::High => {
                    options.effects.sun_shadows = true;
                    options.effects.clouds = true;
                }
            }
        }
        options
    }
}

#[cfg(test)]
mod tests {
    use stunt_core::contracts::palette::PaletteControls;
    use stunt_core::contracts::trajectory::{
        AudioCue, BankVariables, CameraTransform, TrajectoryRecord,
    };
    use stunt_core::flm::SliceKeyframe;
    use stunt_core::vfs::write_all;

    use super::*;

    #[test]
    fn looks_parse_by_name() {
        assert_eq!("classic".parse(), Ok(PlayerLook::Classic));
        assert_eq!("modern".parse(), Ok(PlayerLook::Modern));
        assert_eq!("smooth".parse(), Ok(PlayerLook::Smooth));
        assert_eq!("diagnostic".parse(), Ok(PlayerLook::Diagnostic));
        assert_eq!(
            "Modern".parse::<PlayerLook>(),
            Err("unknown look \"Modern\"".to_owned())
        );
        assert_eq!(
            "".parse::<PlayerLook>(),
            Err("unknown look \"\"".to_owned())
        );
        for look in [
            PlayerLook::Classic,
            PlayerLook::Modern,
            PlayerLook::Diagnostic,
        ] {
            assert_eq!(look.to_string().parse(), Ok(look));
        }
    }

    #[test]
    fn only_the_modern_look_takes_the_finish_and_detail() {
        let modern = PlayerLook::Modern.options(Quality::Standard, SunPreset::Film);
        assert_eq!(modern.look, Look::Modern);
        assert!(modern.effects.bloom && modern.effects.antialias && !modern.effects.sun_shadows);
        assert_eq!(modern.effects.smoke, Smoke::Billboards);
        assert_eq!(PlayerLook::Modern.scenery_detail(), MODERN_SCENERY_DETAIL);
        for look in [PlayerLook::Classic, PlayerLook::Diagnostic] {
            assert_eq!(
                look.options(Quality::Standard, SunPreset::Film).effects,
                ModernEffects::default()
            );
            assert_eq!(look.scenery_detail(), 1);
        }
        assert!(
            PlayerLook::Diagnostic
                .options(Quality::Standard, SunPreset::Film)
                .labels
        );
        assert!(
            !PlayerLook::Classic
                .options(Quality::Standard, SunPreset::Film)
                .labels
        );
    }

    #[test]
    fn classic_and_diagnostic_ignore_the_quality() {
        for look in [PlayerLook::Classic, PlayerLook::Diagnostic] {
            let low = look.options(Quality::Low, SunPreset::Film);
            assert_eq!(low, look.options(Quality::Standard, SunPreset::Film));
            assert_eq!(low, look.options(Quality::High, SunPreset::Film));
        }
    }

    #[test]
    fn high_adds_the_modern_looks_sun_shadows_and_clouds() {
        let standard = PlayerLook::Modern.options(Quality::Standard, SunPreset::Film);
        let high = PlayerLook::Modern.options(Quality::High, SunPreset::Film);
        assert!(!standard.effects.sun_shadows && !standard.effects.clouds);
        assert!(high.effects.sun_shadows && high.effects.clouds);
    }

    #[test]
    fn only_the_modern_look_takes_the_sun_and_no_preset_changes_the_shadows() {
        for quality in [Quality::Low, Quality::Standard, Quality::High] {
            for sun in SunPreset::ALL {
                let modern = PlayerLook::Modern.options(quality, sun);
                assert_eq!(modern.effects.sun, sun);
                assert_eq!(modern.effects.sun_shadows, quality == Quality::High);
                for look in [PlayerLook::Classic, PlayerLook::Diagnostic] {
                    assert_eq!(look.options(quality, sun).effects.sun, SunPreset::Film);
                }
            }
        }
    }

    #[test]
    fn modern_is_cel_shaded_and_smooth_has_the_vignette_instead() {
        let modern = PlayerLook::Modern.options(Quality::Standard, SunPreset::Film);
        let smooth = PlayerLook::Smooth.options(Quality::Standard, SunPreset::Film);
        assert!(modern.effects.cel && !modern.effects.vignette);
        assert_eq!(smooth.look, Look::Modern);
        assert_eq!(
            smooth.effects,
            ModernEffects {
                cel: false,
                vignette: true,
                ..modern.effects
            }
        );
        assert_eq!(PlayerLook::Smooth.scenery_detail(), MODERN_SCENERY_DETAIL);
    }

    #[test]
    fn low_turns_off_the_modern_looks_detail_bloom_and_antialias() {
        let mut standard = PlayerLook::Modern.options(Quality::Standard, SunPreset::Film);
        let low = PlayerLook::Modern.options(Quality::Low, SunPreset::Film);
        assert!(!low.effects.detail && !low.effects.bloom && !low.effects.antialias);
        standard.effects.detail = false;
        standard.effects.bloom = false;
        standard.effects.antialias = false;
        assert_eq!(low.effects, standard.effects);
    }

    #[test]
    fn qualities_parse_by_name() {
        assert_eq!("low".parse(), Ok(Quality::Low));
        assert_eq!("standard".parse(), Ok(Quality::Standard));
        assert_eq!("high".parse(), Ok(Quality::High));
        assert_eq!(
            "High".parse::<Quality>(),
            Err("unknown quality \"High\"".to_owned())
        );
        assert_eq!(
            "".parse::<Quality>(),
            Err("unknown quality \"\"".to_owned())
        );
        assert_eq!(Quality::default(), Quality::Standard);
        for quality in [Quality::Low, Quality::Standard, Quality::High] {
            assert_eq!(quality.to_string().parse(), Ok(quality));
        }
    }

    #[test]
    fn credits_draw_ink_over_a_shadow_on_a_transparent_page() {
        let font = PFont::parse(include_bytes!(
            "../../../tests/fixtures/synthetic_pfont.bin"
        ))
        .unwrap();
        let rgba = credits_rgba(&font, None, &CreditLines::new(*b"IL", *b"1"));
        assert_eq!(rgba.len(), CREDITS_WIDTH * CREDITS_HEIGHT * 4);
        let pixels: Vec<&[u8]> = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255)
            .map(|p| &p[..])
            .collect();
        let ink = MODE_13H_PALETTE[255];
        let shadow = MODE_13H_PALETTE[0];
        assert!(
            pixels.iter().any(|p| p[..3] == [ink.0, ink.1, ink.2]),
            "no ink drawn"
        );
        assert!(
            pixels
                .iter()
                .any(|p| p[..3] == [shadow.0, shadow.1, shadow.2]),
            "no shadow drawn"
        );
        assert!(
            rgba.as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[3] == 0 || p[3] == 255)
        );
        // Nothing to draw leaves the page transparent.
        let blank = credits_rgba(&font, None, &CreditLines::new(Vec::new(), Vec::new()));
        assert!(blank.iter().all(|&byte| byte == 0));
    }

    /// A kit with an empty island and the synthetic font, as no `PLAYONE.EXE` is committed.
    fn bare_kit() -> Kit {
        Kit {
            source: MemSource::new(),
            island: PlayerIsland {
                tree: Vec::new(),
                anchor_table: Vec::new(),
                build: "synthetic",
            },
            font: PFont::parse(include_bytes!(
                "../../../tests/fixtures/synthetic_pfont.bin"
            ))
            .unwrap(),
            timbres: None,
            film_limit: FILM_RETAINED_BYTES_LIMIT,
        }
    }

    #[test]
    fn a_kit_without_a_readable_timbre_bank_has_none() {
        let mut source = MemSource::new();
        assert_eq!(readable_timbres(&source), None);
        source.insert("VDATA.BIN", vec![0, 1, 2]);
        assert_eq!(readable_timbres(&source), None);
        // An empty directory is a bank with no timbres.
        source.insert("VDATA.BIN", vec![0xFF, 0xFF]);
        assert_eq!(readable_timbres(&source), Some(vec![0xFF, 0xFF]));
    }

    /// Open models with a bare island and no props or cels, in a palette of their own.
    fn bare_open_models() -> OpenModels {
        OpenModels {
            features: stunt_scene::island_features::parse_island_features(
                "[coast]\ncentre = [0, 0]\nradius = 10\n",
            )
            .unwrap(),
            props: Vec::new(),
            shapes: Vec::new(),
            hills: Vec::new(),
            cels: std::collections::HashMap::new(),
            palette: IslandPalette::new(&[(90, 140, 60), (200, 200, 190)]),
            origins: Vec::new(),
        }
    }

    const MINIMAL_FLM: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.flm");
    const MINIMAL_ALL: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.all");

    #[test]
    fn a_script_without_an_archive_loads_on_the_open_models_in_every_look() {
        let kit = bare_kit();
        let models = bare_open_models();
        let film = FilmBytes::script(MINIMAL_FLM.to_vec(), Drawn::Open).unwrap();
        let game = GameFiles::default();
        for look in [
            PlayerLook::Classic,
            PlayerLook::Modern,
            PlayerLook::Diagnostic,
        ] {
            let scene = kit
                .scene(&film.flm, film.shapes(Some(&models), &game).unwrap(), look)
                .unwrap();
            assert!(scene.timeline().total_ticks() > 0);
            assert!(scene.font().is_some(), "labels and credits need the font");
            assert!(
                scene.island_palette().is_some(),
                "open models draw in their own palette"
            );
        }
    }

    #[test]
    fn only_a_look_with_finer_detail_keeps_a_detail_source() {
        let kit = bare_kit();
        let models = bare_open_models();
        let film = FilmBytes::script(MINIMAL_FLM.to_vec(), Drawn::Open).unwrap();
        let game = GameFiles::default();
        for (look, keeps) in [
            (PlayerLook::Classic, false),
            (PlayerLook::Modern, true),
            (PlayerLook::Diagnostic, false),
        ] {
            let shapes = film.shapes(Some(&models), &game).unwrap();
            let (scene, source) = kit.detail_scene(&film.flm, shapes, look, None).unwrap();
            assert_eq!(source.is_some(), keeps, "{look}");
            assert!(scene.font().is_some());
        }
    }

    #[test]
    fn a_window_source_load_builds_no_world() {
        let kit = bare_kit();
        let models = bare_open_models();
        let film = FilmBytes::script(MINIMAL_FLM.to_vec(), Drawn::Open).unwrap();
        let game = GameFiles::default();
        let shapes = film.shapes(Some(&models), &game).unwrap();
        let (scene, source) = kit.window_source(&film.flm, shapes).unwrap();
        assert!(scene.world().is_none());
        assert_eq!(scene.world_build(), std::time::Duration::ZERO);
        assert!(scene.timeline().total_ticks() > 0);
        assert!(source.retained_bytes() > 0);
    }

    #[test]
    fn a_reused_world_is_drawn_without_building_it_again() {
        let kit = bare_kit();
        let models = bare_open_models();
        let film = FilmBytes::script(MINIMAL_FLM.to_vec(), Drawn::Open).unwrap();
        let game = GameFiles::default();
        let load = |look, reuse| {
            let shapes = film.shapes(Some(&models), &game).unwrap();
            kit.detail_scene(&film.flm, shapes, look, reuse).unwrap()
        };
        let (classic, _) = load(PlayerLook::Classic, None);
        let world = classic.world().unwrap();
        for (look, keeps) in [(PlayerLook::Modern, true), (PlayerLook::Classic, false)] {
            let (scene, source) = load(look, Some(world.clone()));
            let drawn = scene.world().unwrap();
            assert_eq!(source.is_some(), keeps, "{look}");
            assert_eq!(scene.world_build(), std::time::Duration::ZERO, "{look}");
            assert_eq!(drawn.bounds, world.bounds, "{look}");
            assert_eq!(drawn.props_placed, world.props_placed, "{look}");
        }
    }

    #[test]
    fn a_script_waits_for_the_open_models() {
        let film = FilmBytes::script(MINIMAL_FLM.to_vec(), Drawn::Open).unwrap();
        let game = GameFiles::default();
        assert!(matches!(
            film.shapes(None, &game),
            Err(PlayerError::NoOpenModels)
        ));
    }

    #[test]
    fn a_script_has_no_own_shapes() {
        assert!(matches!(
            FilmBytes::script(MINIMAL_FLM.to_vec(), Drawn::Own),
            Err(PlayerError::NoArchive)
        ));
    }

    #[test]
    fn shapes_parse_by_name() {
        assert_eq!("own".parse(), Ok(Drawn::Own));
        assert_eq!("game".parse(), Ok(Drawn::Game));
        assert_eq!("open".parse(), Ok(Drawn::Open));
        for drawn in [Drawn::Own, Drawn::Game, Drawn::Open] {
            assert_eq!(drawn.to_string().parse(), Ok(drawn));
        }
        assert_eq!(
            "Game".parse::<Drawn>(),
            Err("unknown shapes \"Game\"".to_owned())
        );
        assert_eq!("".parse::<Drawn>(), Err("unknown shapes \"\"".to_owned()));
    }

    /// A `RES` file of `index` holding `items`, in the layout `link_scen.res` documents.
    fn res_file(index: u8, items: &[&[u8]]) -> Vec<u8> {
        let le = |offset: usize| u32::try_from(offset).unwrap().to_le_bytes();
        let mut offset = 4 * (items.len() + 2);
        let mut out = vec![b'R', b'S', index, u8::try_from(items.len()).unwrap()];
        for item in items {
            out.extend_from_slice(&le(offset));
            offset += item.len();
        }
        out.extend_from_slice(&le(offset));
        for item in items {
            out.extend_from_slice(item);
        }
        out
    }

    const MINIMAL_SOD: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.sod");

    #[test]
    fn game_files_hold_shapes_only_below_the_sprite_index() {
        let mut game = GameFiles::default();
        assert!(!game.has_shapes());
        assert!(!game.add("SPRITES.RES", res_file(0x80, &[b"x"])).unwrap());
        assert!(!game.has_shapes(), "sprites are not shapes");
        assert!(
            game.add("SHAPES.RES", res_file(0x00, &[MINIMAL_SOD]))
                .unwrap()
        );
        assert!(game.has_shapes());
        game.clear();
        assert!(!game.has_shapes());
    }

    #[test]
    fn game_files_refuse_a_non_res_file_and_a_shared_index() {
        let mut game = GameFiles::default();
        let error = game
            .add("README.TXT", b"not a RES file".to_vec())
            .unwrap_err();
        assert!(
            matches!(&error, PlayerError::Game(m) if m.contains("README.TXT")),
            "{error}"
        );
        game.add("A.RES", res_file(0x01, &[MINIMAL_SOD])).unwrap();
        let error = game
            .add("B.RES", res_file(0x01, &[MINIMAL_SOD]))
            .unwrap_err();
        assert!(
            matches!(&error, PlayerError::Game(m) if m.contains("B.RES") && m.contains("A.RES")),
            "{error}"
        );
    }

    /// A film cueing `ids` at ticks 1, 2 and so on.
    fn cueing(ids: &[u16]) -> FilmTimeline {
        let slices = ids
            .iter()
            .zip(1..)
            .map(|(&sample_id, tick)| SliceKeyframe {
                tick,
                tick_duration: 1,
                record: TrajectoryRecord {
                    tick,
                    camera: CameraTransform::default(),
                    actors: Vec::new(),
                    audio_cues: vec![AudioCue {
                        tick,
                        sample_name: String::new(),
                        sample_id,
                        channel: 0,
                        looped: false,
                        volume: 1.0,
                        pan: 0.0,
                    }],
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
            })
            .collect();
        FilmTimeline::new(slices, Vec::new())
    }

    /// Raw PCM, the sound chunk of type 0.
    const PCM: &[u8] = &[0x00, 0x80, 0x90];

    #[test]
    fn a_script_takes_the_sounds_it_cues_from_the_game_sound_files() {
        let script = FilmBytes::script(MINIMAL_FLM.to_vec(), Drawn::Open).unwrap();
        // A song, a stock effect, a sound no file holds and one on a user's bank.
        let timeline = cueing(&[0xC002, 0xC302, 0xC402, 0xC802]);
        let mut game = GameFiles::default();
        let (samples, songs) = script.sounds(&timeline, &game, true);
        assert_eq!(samples.playable(&timeline), (0, 4));
        assert!(!songs.has_music());

        // Item 0 is the name list; a music chunk has type 3.
        let music = res_file(0xC0, &[b"names", &[0x03]]);
        game.add_sound("MUSIC1.XMA", music).unwrap();
        let effects = res_file(0xC3, &[b"names", PCM]);
        game.add_sound("COMMNSND.SMP", effects).unwrap();
        let (samples, songs) = script.sounds(&timeline, &game, true);
        assert_eq!(samples.ids().collect::<Vec<_>>(), [0xC302]);
        assert!(songs.has_music(), "0xC002 is music, though it cannot play");
        assert!(songs.is_empty());

        game.clear_sounds();
        assert!(!game.has_sounds());
        assert!(
            script
                .sounds(&timeline, &game, true)
                .0
                .ids()
                .next()
                .is_none()
        );
    }

    #[test]
    fn a_film_with_its_archive_ignores_the_game_sound_files() {
        let all = write_all(&[(0xC302, PCM)]).unwrap();
        let own = FilmBytes::with_archive(MINIMAL_FLM.to_vec(), all, Drawn::Own);
        let timeline = cueing(&[0xC302, 0xC402]);
        let mut game = GameFiles::default();
        game.add_sound("SNDFX1.SMP", res_file(0xC4, &[b"names", PCM]))
            .unwrap();
        let (samples, _) = own.sounds(&timeline, &game, true);
        assert_eq!(samples.ids().collect::<Vec<_>>(), [0xC302]);
    }

    #[test]
    fn game_sound_files_must_be_res_files_and_clear_with_the_rest() {
        let mut game = GameFiles::default();
        let error = game
            .add_sound("MUSIC1.XMA", b"not a RES file".to_vec())
            .unwrap_err();
        assert!(
            matches!(&error, PlayerError::Game(m) if m.contains("MUSIC1.XMA")),
            "{error}"
        );
        assert!(!game.has_sounds());
        game.add_sound("MUSIC1.XMA", res_file(0xC0, &[b"names"]))
            .unwrap();
        assert!(game.has_sounds() && !game.has_shapes());
        game.clear();
        assert!(!game.has_sounds());
    }

    #[test]
    fn the_game_shapes_need_the_files_and_the_open_models() {
        let film = FilmBytes::script(MINIMAL_FLM.to_vec(), Drawn::Game).unwrap();
        let models = bare_open_models();
        let mut game = GameFiles::default();
        assert!(matches!(
            film.shapes(Some(&models), &game),
            Err(PlayerError::NoGameFiles)
        ));
        game.add("SHAPES.RES", res_file(0x00, &[MINIMAL_SOD]))
            .unwrap();
        assert!(matches!(
            film.shapes(None, &game),
            Err(PlayerError::NoOpenModels)
        ));
        let scene = bare_kit()
            .scene(
                &film.flm,
                film.shapes(Some(&models), &game).unwrap(),
                PlayerLook::Classic,
            )
            .unwrap();
        assert!(scene.timeline().total_ticks() > 0);
        assert!(
            scene.island_palette().is_none(),
            "the game's shapes keep the game's palette"
        );
    }

    #[test]
    fn a_film_with_its_archive_draws_it_unless_switched_to_open_models() {
        let models = bare_open_models();
        let game = GameFiles::default();
        let own = FilmBytes::with_archive(MINIMAL_FLM.to_vec(), MINIMAL_ALL.to_vec(), Drawn::Own);
        assert!(matches!(
            own.shapes(None, &game),
            Ok(FilmShapes::Archive(_))
        ));
        let open = FilmBytes {
            drawn: Drawn::Open,
            ..own.clone()
        };
        assert!(matches!(
            open.shapes(None, &game),
            Err(PlayerError::NoOpenModels)
        ));
        assert!(matches!(
            open.shapes(Some(&models), &game),
            Ok(FilmShapes::Open { .. })
        ));
        let scene = bare_kit()
            .scene(
                &own.flm,
                own.shapes(None, &game).unwrap(),
                PlayerLook::Classic,
            )
            .unwrap();
        assert!(
            scene.island_palette().is_none(),
            "its own shapes keep the game's palette"
        );
    }

    /// One actor, drawing shape `0x0001` (`tests/fixtures/README.md`).
    const TIMELINE_FLM: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_timeline.flm");

    #[test]
    fn a_shape_no_source_supplies_is_boxed() {
        let models = bare_open_models();
        let timeline = FilmTimeline::from_bytes(TIMELINE_FLM).unwrap();
        let boxed = |shapes: FilmShapes<'_>| shapes.boxed(&timeline).unwrap();
        assert_eq!(
            boxed(FilmShapes::Open {
                models: &models,
                all: None,
            }),
            [0x0001]
        );
        assert!(boxed(FilmShapes::Archive(MINIMAL_ALL)).is_empty());
        let mut game = GameFiles::default();
        game.add("OTHER.RES", res_file(0x01, &[MINIMAL_SOD]))
            .unwrap();
        assert_eq!(
            boxed(FilmShapes::Game {
                game: &game,
                models: &models
            }),
            [0x0001],
            "file 0x01 holds shape 0x0101, not 0x0001"
        );
        game.add("SHAPES.RES", res_file(0x00, &[MINIMAL_SOD]))
            .unwrap();
        let scene = bare_kit()
            .scene(
                TIMELINE_FLM,
                FilmShapes::Game {
                    game: &game,
                    models: &models,
                },
                PlayerLook::Classic,
            )
            .unwrap();
        assert!(
            boxed(FilmShapes::Game {
                game: &game,
                models: &models
            })
            .is_empty()
        );
        assert!(
            scene.shapes().any(|(id, _)| id == 0x0001),
            "the game's shape draws"
        );
    }

    #[test]
    fn a_custom_shape_draws_from_the_films_archive_on_the_open_models() {
        let timeline = FilmTimeline::from_bytes(TIMELINE_FLM).unwrap();
        let bare = bare_open_models();
        let game = GameFiles::default();
        let film =
            FilmBytes::with_archive(TIMELINE_FLM.to_vec(), MINIMAL_ALL.to_vec(), Drawn::Open);
        let shapes = film.shapes(Some(&bare), &game).unwrap();
        assert!(shapes.boxed(&timeline).unwrap().is_empty());
        assert_eq!(shapes.custom(&timeline), [0x0001]);
        let scene = bare_kit()
            .scene(TIMELINE_FLM, shapes, PlayerLook::Classic)
            .unwrap();
        assert!(
            scene
                .shapes()
                .any(|(id, ir)| id == 0x0001 && ir.name == "MODEL_0001.SOD")
        );
        let broken = FilmBytes::with_archive(TIMELINE_FLM.to_vec(), b"nope".to_vec(), Drawn::Open);
        let shapes = broken.shapes(Some(&bare), &game).unwrap();
        assert!(matches!(shapes, FilmShapes::Open { all: None, .. }));
        assert_eq!(shapes.boxed(&timeline).unwrap(), [0x0001]);
        bare_kit()
            .scene(TIMELINE_FLM, shapes, PlayerLook::Classic)
            .unwrap();
    }

    #[test]
    fn a_films_actor_shapes_are_its_actors_ids() {
        assert_eq!(actor_shapes(TIMELINE_FLM).unwrap(), [0x0001]);
        assert!(matches!(actor_shapes(b"nope"), Err(PlayerError::Film(_))));
    }

    #[test]
    fn a_script_that_is_not_a_film_is_refused() {
        let error = bare_kit()
            .scene(
                b"nope",
                FilmShapes::Open {
                    models: &bare_open_models(),
                    all: None,
                },
                PlayerLook::Classic,
            )
            .unwrap_err();
        assert!(matches!(error, PlayerError::Film(_)), "{error}");
    }

    #[test]
    fn over_limit_films_are_refused_in_every_shapes_mode() {
        let mut kit = bare_kit();
        kit.film_limit = 1;
        let models = bare_open_models();
        let mut game = GameFiles::default();
        game.add("SHAPES.RES", res_file(0x00, &[MINIMAL_SOD]))
            .unwrap();
        for shapes in [
            FilmShapes::Archive(MINIMAL_ALL),
            FilmShapes::Game {
                game: &game,
                models: &models,
            },
            FilmShapes::Open {
                models: &models,
                all: None,
            },
        ] {
            assert!(matches!(
                kit.scene(MINIMAL_FLM, shapes, PlayerLook::Classic),
                Err(PlayerError::Film(message)) if message.contains("retained film state limit")
            ));
        }
        assert!(matches!(
            actor_shapes_within(TIMELINE_FLM, 1),
            Err(PlayerError::Film(message)) if message.contains("retained film state limit")
        ));
    }

    #[test]
    fn a_kit_that_is_not_a_zip_is_refused() {
        assert!(matches!(
            Kit::from_zip(b"not a zip"),
            Err(PlayerError::Kit(_))
        ));
    }

    /// [`bare_kit`] whose island places one level-of-detail node `x` metres along `-X`: the
    /// shape `0x0103` from afar, `0x0101` and `0x0102` from near.
    fn kit_with_a_node(x: i16) -> Kit {
        // The words of an `SP_LIST` over an `SP_POS`, an `SP_1NODE` and an `SP_LIST`, as a
        // file holds them; `PLAYONE`'s own tree holds each link two bytes lower, in 16 bits.
        let links = [2, 8, 13, 15, 16];
        let x = i32::from(x);
        let words: [i32; 22] = [
            0, 20, 8, 0, 0, x, 0, 0, 18, 2, 0x0103, 10, 105, 28, 20, 36, 40, 0, 10, 0x0101, 10,
            0x0102,
        ];
        let mut kit = bare_kit();
        kit.island.tree = words
            .iter()
            .enumerate()
            .skip(1)
            .flat_map(|(i, &word)| {
                let word = if links.contains(&i) { word - 2 } else { word };
                u16::try_from(word).unwrap().to_le_bytes()
            })
            .collect();
        kit
    }

    /// Game files with three triangles, the shapes `0x0101` to `0x0103`.
    fn triangles() -> GameFiles {
        let triangle = {
            use stunt_core::sod::{OP_ID, OP_IPG, OP_POLYZ, OP_RETURN};
            move |flags: u16| {
                [
                    OP_ID, 100, 0, flags, 0, OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24,
                    OP_RETURN,
                ]
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect::<Vec<u8>>()
            }
        };
        let mut game = GameFiles::default();
        let items = [triangle(0x0100), triangle(0), triangle(0)];
        let items: Vec<&[u8]> = items.iter().map(Vec::as_slice).collect();
        assert!(game.add("SHAPES.RES", res_file(0x01, &items)).unwrap());
        game
    }

    fn placed_shapes(world: &World) -> BTreeSet<u16> {
        world.placements.records.iter().map(|r| r.shape).collect()
    }

    #[test]
    fn a_flight_world_places_what_stands_far_from_the_films_cameras() {
        let kit = kit_with_a_node(7_000);
        let models = bare_open_models();
        let game = triangles();
        let shapes = FilmShapes::Game {
            game: &game,
            models: &models,
        };
        let film = kit.scene(MINIMAL_FLM, shapes, PlayerLook::Classic).unwrap();
        assert!(!placed_shapes(film.world().unwrap()).contains(&0x0101));
        let at = [-7_000.0, 50.0, 0.0];
        let [classic, modern] = [PlayerLook::Classic, PlayerLook::Modern].map(|look| {
            kit.flight_world(MINIMAL_FLM, shapes, look, at)
                .unwrap()
                .expect("a world")
        });
        assert!(placed_shapes(&classic.world).contains(&0x0101));
        assert_eq!(classic.world.placements, modern.world.placements);
        let facing: Vec<u16> = classic.facing_shapes.iter().map(|(id, _)| *id).collect();
        assert_eq!(facing, [0x0101]);
    }

    #[test]
    fn a_flight_has_a_world_of_its_own_on_the_open_models_alone() {
        let kit = bare_kit();
        let models = bare_open_models();
        let flight = |shapes| {
            kit.flight_world(MINIMAL_FLM, shapes, PlayerLook::Modern, [0.0; 3])
                .unwrap()
        };
        assert!(
            flight(FilmShapes::Open {
                models: &models,
                all: None,
            })
            .is_some()
        );
        assert!(flight(FilmShapes::Archive(MINIMAL_ALL)).is_none());
    }

    #[test]
    fn a_flights_cameras_cover_6_km_round_the_takeover_and_stay_over_the_island() {
        let eyes = |at| -> Vec<[f32; 3]> { flight_cameras(at).iter().map(|c| c.eye).collect() };
        let middle = eyes([100.0, 700.0, -200.0]);
        assert!(middle.contains(&[100.0, 100.0, -200.0]));
        assert!(middle.contains(&[6_100.0, 100.0, -200.0]));
        assert!(middle.contains(&[100.0, 100.0, -6_200.0]));
        assert!(!middle.contains(&[6_100.0, 100.0, 5_800.0]), "a corner");
        assert_eq!(middle.len(), 441, "a disc 12 steps in radius");
        let corner = eyes([8_800.0, 0.0, 8_800.0]);
        assert!(corner.iter().all(|e| e[0] <= 9_000.0 && e[2] <= 9_000.0));
        assert!(corner.len() < middle.len() / 2);
        let camera = flight_cameras([0.0; 3])[0];
        assert!(camera.cut_from_previous);
        assert_eq!(camera.target[1], camera.eye[1], "level");
    }
}
