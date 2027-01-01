//! Locating a film's input files and assembling its [`FilmScene`].
//!
//! The CLI only finds and reads files and prints diagnostics; every film-to-frame
//! decision lives in [`stunt_core::scene`]. The demo fallbacks here (a synthetic orbit
//! camera, a synthetic aircraft) construct the same core types as real inputs.
//!
//! # Scenery file search
//!
//! `ANCHORPT.DAT`, `MAP.BIN` and `SCENERY.scn` are looked up by [`find_scenery_file`] in
//! this order, taking the first directory that holds a case-insensitive filename match:
//!
//! 1. the directory given with `--sidata <dir>`;
//! 2. the directory of the archive (of the film with `--game`, or of the `--sod` model when
//!    there is neither);
//! 3. its parent directory;
//! 4. its grandparent directory;
//! 5. `sidata/` or `SIDATA/` inside the parent directory (a sibling of the archive's directory).

use crate::detail_window::DetailFiles;
use crate::island_features::OpenModels;
use stunt_scene::assemble::{
    AssemblyLog, Island, LooseModel, NamedBytes, SceneFiles, ShapeFiles, assemble, parse_film,
    synthetic_orbit,
};

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use stunt_audio::music::Songs;
use stunt_audio::sound::{SoundBank, cued_res_sounds};
use stunt_core::anchor::{AnchorPoint, parse_anchor_table};
use stunt_core::contracts::SodModelIr;
use stunt_core::flm::{FilmTimeline, TIMELINE_HZ};
use stunt_core::font::PFont;
use stunt_core::gtl::TimbreBank;
use stunt_core::island::PlayerIsland;
use stunt_core::scene::{FilmScene, SceneReport, WorldFrom, WorldStats};
use stunt_core::sod::SodStop;
use stunt_core::vfs::{parse_all, res_regions};
use stunt_core::world::UnbakedProps;
use stunt_parity::FilmId;

use crate::link::find_ci;
use stunt_score::parity_artifacts::film_identity;

/// `path` when it names a directory, else why not: a directory the command line names must
/// exist, unlike the candidates the search tries on its own.
pub(crate) fn existing_dir(path: &Path) -> Result<PathBuf, String> {
    match fs::metadata(path) {
        Ok(meta) if meta.is_dir() => Ok(path.to_path_buf()),
        Ok(_) => Err(format!("{}: not a directory", path.display())),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// [`existing_dir`] as a clap value parser.
pub(crate) fn parse_existing_dir(text: &str) -> Result<PathBuf, String> {
    existing_dir(Path::new(text))
}

/// Locates the scenery data file `filename` (see the module docs for the search order).
///
/// `base` is the archive path (the film with `--game`, or the `--sod` model); `sidata` is
/// the explicit `--sidata` directory, searched first.
///
/// # Errors
///
/// A candidate that exists but cannot be inspected or listed. Such a candidate stops the
/// search rather than falling through to the next one.
pub(crate) fn find_scenery_file(
    sidata: Option<&Path>,
    base: &Path,
    filename: &str,
) -> Result<Option<PathBuf>, String> {
    let base = std::path::absolute(base).unwrap_or_else(|_| base.to_path_buf());
    let mut candidates: Vec<PathBuf> = sidata.map(Path::to_path_buf).into_iter().collect();
    if let Some(dir) = base.parent() {
        candidates.push(dir.to_path_buf());
        if let Some(parent) = dir.parent() {
            candidates.push(parent.to_path_buf());
            if let Some(grandparent) = parent.parent() {
                candidates.push(grandparent.to_path_buf());
            }
            candidates.push(parent.join("sidata"));
            candidates.push(parent.join("SIDATA"));
        }
    }
    for dir in &candidates {
        if let Some(path) = find_in_dir(dir, filename)? {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

/// Whether `path` is a file. A missing path is `false`; any other metadata error is returned.
fn is_file_at(path: &Path) -> Result<bool, String> {
    match fs::metadata(path) {
        Ok(meta) => Ok(meta.is_file()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("inspect {}: {e}", path.display())),
    }
}

/// Finds `filename` in `dir`, preferring an exact-case match over a case-insensitive one.
///
/// A missing `dir` is `Ok(None)`; a `dir` or entry that cannot be inspected or listed is an error.
fn find_in_dir(dir: &Path, filename: &str) -> Result<Option<PathBuf>, String> {
    match fs::metadata(dir) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Ok(None),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("inspect {}: {e}", dir.display())),
    }
    let exact = dir.join(filename);
    if is_file_at(&exact)? {
        return Ok(Some(exact));
    }
    let entries = fs::read_dir(dir).map_err(|e| format!("list {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("list {}: {e}", dir.display()))?;
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(filename)
        {
            let path = entry.path();
            return Ok(is_file_at(&path)?.then_some(path));
        }
    }
    Ok(None)
}

/// Reads a scenery file located by [`find_scenery_file`].
///
/// `Ok(None)` means no candidate directory holds `filename`; a located file that cannot be
/// read is an error, not an absence.
pub(crate) fn read_scenery_file(
    sidata: Option<&Path>,
    base: &Path,
    filename: &str,
) -> Result<Option<Vec<u8>>, String> {
    let Some(path) = find_scenery_file(sidata, base, filename)? else {
        return Ok(None);
    };
    fs::read(&path)
        .map(Some)
        .map_err(|e| format!("read {}: {e}", path.display()))
}

/// The anchor table of `ANCHORPT.DAT`, empty when the file is not found.
///
/// # Errors
///
/// A located `ANCHORPT.DAT` that cannot be read.
pub(crate) fn read_anchor_table(
    sidata: Option<&Path>,
    base: &Path,
) -> Result<Vec<AnchorPoint>, String> {
    Ok(read_scenery_file(sidata, base, "ANCHORPT.DAT")?
        .map_or_default(|data| parse_anchor_table(&data)))
}

/// The island for a scene whose archive is `base`: `--player`'s, else the scenery files,
/// else a `PLAYONE.EXE` found as a scenery file when `SCENERY.scn` is not, as the
/// playone-dist kit holds one beside its `VAULT` (ADR 0067).
///
/// # Errors
///
/// A located file that cannot be read, or a `--player` with no island in it; a found
/// `PLAYONE.EXE` with none is warned about and passed over.
fn read_island(src: &SceneSources<'_>, base: &Path) -> Result<Island, String> {
    if let Some(player) = src.player {
        return player_island(player);
    }
    let scenery = read_scenery_file(src.sidata, base, "SCENERY.scn")?;
    if scenery.is_none()
        && let Some(player) = find_scenery_file(src.sidata, base, "PLAYONE.EXE")?
    {
        match player_island(&player) {
            Ok(island) => return Ok(island),
            Err(e) => eprintln!("[stuntreel warning] {e}; not used"),
        }
    }
    Ok(Island {
        anchors: read_scenery_file(src.sidata, base, "ANCHORPT.DAT")?,
        map: read_scenery_file(src.sidata, base, "MAP.BIN")?,
        scenery,
        from_player: false,
    })
}

/// The island in the `PLAYONE.EXE` at `path`.
fn player_island(path: &Path) -> Result<Island, String> {
    let island = PlayerIsland::from_exe(&read_file(path)?)
        .map_err(|e| format!("island from {}: {e}", path.display()))?;
    println!(
        "[stuntreel] scene: island from {} ({} PLAYONE)",
        path.display(),
        island.build
    );
    Ok(Island {
        anchors: Some(island.anchor_table),
        map: None,
        scenery: Some(island.tree),
        from_player: true,
    })
}

/// Which files to build a scene from, as chosen on the command line.
pub(crate) struct SceneSources<'a> {
    pub(crate) flm: Option<&'a Path>,
    pub(crate) all: Option<&'a Path>,
    /// Game tree whose `RES/*.RES` files supply the shapes when there is no archive.
    pub(crate) game: Option<&'a Path>,
    pub(crate) sod: Option<&'a Path>,
    pub(crate) sidata: Option<&'a Path>,
    /// `PFONT.BIN` for the credits; `None` looks it up as a scenery file.
    pub(crate) font: Option<&'a Path>,
    /// `PLAYONE.EXE` whose island the world is built from (`--player`); `None` uses the
    /// scenery files, or a `PLAYONE.EXE` found as one ([`read_island`]).
    pub(crate) player: Option<&'a Path>,
    /// Length of the synthetic orbit; real films are capped by the caller.
    pub(crate) max_ticks: Option<usize>,
    /// How many times `PLAYONE`'s level of detail the scenery draws at; 1 is `PLAYONE`'s.
    pub(crate) scenery_detail: u8,
    /// Whether actor shapes, the loose `--sod` model included, are decoded painted in
    /// display-list order, as the parity and modern looks draw them
    /// (`docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md`).
    pub(crate) paint_actors: bool,
    /// Whether painted actors' shapes have their seams closed, as the modern look draws them.
    pub(crate) close_seams: bool,
    /// The clean-room open-model island (`--open-models`): the world is built from it, never
    /// from the scenery files, and its boxes fill in for missing actor shapes.
    pub(crate) open_models: Option<&'a OpenModels>,
    /// With `open_models` and no game tree: build the world from `player`'s island (the
    /// playone-dist kit's) with scenery and actors drawn as their open models
    /// ([`OpenModels::lookup`]), rather than from `features.toml` (issue #1928). `all`, when
    /// given, supplies the actor shapes the open models do not name (issue #3730), and the
    /// film's sound.
    pub(crate) kit_layout: bool,
}

/// Builds the film scene once and prints its diagnostics.
///
/// With an archive or a game tree, every actor binds to its shape and the world is built
/// from the located scenery files. Without either, a single loose model (`--sod` or the
/// synthetic aircraft) is bound to the film's first actor.
///
/// Every input that is named must load: an unreadable or unparseable film, archive, game
/// `RES` tree or `--sod` model, or a film with no slices, is an error. The synthetic orbit
/// stands in only when no film is named, and the synthetic aircraft only when no model is.
pub(crate) fn build_scene(src: &SceneSources<'_>) -> Result<FilmScene, String> {
    build_identified_scene(src).map(|(scene, _)| scene)
}

/// [`build_scene`], with the film identity of the `.FLM` and archive bytes the scene was
/// built from, as a render records it.
pub(crate) fn build_identified_scene(
    src: &SceneSources<'_>,
) -> Result<(FilmScene, FilmId), String> {
    build_timed_scene(src).map(|(scene, film, _)| (scene, film))
}

/// How long [`build_timed_scene`] took, for `--report-timing`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SceneTimes {
    /// The whole build: reading the files, decoding, the world and the credits font.
    pub total: Duration,
    /// The world build inside it; zero for a scene with no archive or game tree.
    pub world: Duration,
}

/// [`build_identified_scene`], with the time it took.
pub(crate) fn build_timed_scene(
    src: &SceneSources<'_>,
) -> Result<(FilmScene, FilmId, SceneTimes), String> {
    let (scene, film, times, _) = build_scene_keeping(src, None)?;
    Ok((scene, film, times))
}

/// [`build_timed_scene`], keeping what builds window worlds up to `source_detail`.
///
/// # Errors
///
/// As [`build_scene`], and for a film with no scenery-built world.
pub(crate) fn build_windowed_scene(
    src: &SceneSources<'_>,
    source_detail: u8,
) -> Result<(FilmScene, FilmId, SceneTimes, Option<DetailFiles>), String> {
    let built = build_scene_keeping(src, Some(source_detail))?;
    if built.3.is_none() {
        return Err("--detail-window needs a film drawn on an island".to_string());
    }
    Ok(built)
}

fn build_scene_keeping(
    src: &SceneSources<'_>,
    source_detail: Option<u8>,
) -> Result<(FilmScene, FilmId, SceneTimes, Option<DetailFiles>), String> {
    let started = Instant::now();
    let (scene, film, world, detail) = build_film_scene(src, source_detail)?;
    let scene = attach_font(scene, src)?;
    let times = SceneTimes {
        total: started.elapsed(),
        world,
    };
    Ok((scene, film, times, detail))
}

/// Gives the scene its credits font: the `--font` file, which must load, or else, for a
/// film that sets credits, a `PFONT.BIN` found as a scenery file is, from the archive, the
/// game tree and then the film (the engine root beside `VAULT` holds one). A film whose font
/// is missing or does not load still plays, without its credits text.
fn attach_font(scene: FilmScene, src: &SceneSources<'_>) -> Result<FilmScene, String> {
    if let Some(path) = src.font {
        let font = load_font(path)?;
        println!("[stuntreel] credits font: {}", path.display());
        return Ok(scene.with_font(font));
    }
    if !scene.timeline().has_credits() {
        return Ok(scene);
    }
    match search_font(src) {
        Ok((path, font)) => {
            println!("[stuntreel] credits font: {}", path.display());
            Ok(scene.with_font(font))
        }
        Err(error) => {
            eprintln!("[stuntreel warning] film has credits but {error}; pass --font");
            Ok(scene)
        }
    }
}

/// Gives a scene with no font one for the diagnostic look's object labels, found as
/// [`attach_font`] finds the credits font. Without one it warns and the labels are not drawn.
pub(crate) fn attach_label_font(scene: FilmScene, src: &SceneSources<'_>) -> FilmScene {
    if scene.font().is_some() {
        return scene;
    }
    match search_font(src) {
        Ok((path, font)) => {
            println!("[stuntreel] label font: {}", path.display());
            scene.with_font(font)
        }
        Err(error) => {
            eprintln!("[stuntreel warning] no object labels, {error}; pass --font");
            scene
        }
    }
}

/// The first `PFONT.BIN` that loads ([`search_file`]).
fn search_font(src: &SceneSources<'_>) -> Result<(PathBuf, PFont), String> {
    search_file(
        src.sidata,
        src.all,
        src.game,
        src.flm,
        "PFONT.BIN",
        load_font,
    )
}

/// The first file `name` that `load` takes, found as a scenery file from the archive, the
/// game tree and then the film. A candidate that does not load leaves the next one still to
/// try.
fn search_file<T>(
    sidata: Option<&Path>,
    all: Option<&Path>,
    game: Option<&Path>,
    flm: Option<&Path>,
    name: &str,
    load: impl Fn(&Path) -> Result<T, String>,
) -> Result<(PathBuf, T), String> {
    let mut error = format!("no {name} was found");
    let game = game.map(game_search_base);
    for base in [all, game.as_deref(), flm].into_iter().flatten() {
        let path = match find_scenery_file(sidata, base, name) {
            Ok(Some(path)) => path,
            Ok(None) => continue,
            Err(e) => {
                error = e;
                continue;
            }
        };
        match load(&path) {
            Ok(loaded) => return Ok((path, loaded)),
            Err(e) => error = e,
        }
    }
    Err(error)
}

/// The game's sound files, in its `RES` folder: the `AdLib` songs and the stock samples
/// ([`sound-files.md`](../../../../research/formats/audio/sound-files.md)).
const GAME_SOUND_FILES: [&str; 5] = [
    "MUSIC1.XMA",
    "MUSIC2.XMA",
    "COMMNSND.SMP",
    "SNDFX1.SMP",
    "SNDFX2.SMP",
];

/// What a film's sound plays from.
pub(crate) struct FilmSounds {
    pub(crate) samples: SoundBank,
    pub(crate) songs: Songs,
    /// `VDATA.BIN`, the music's instruments; `None` when none that reads was found.
    pub(crate) timbres: Option<TimbreBank>,
}

/// Where [`read_film_sounds`] looks: the command line's archive, game tree, film and
/// `--sidata`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SoundSources<'a> {
    pub(crate) all: Option<&'a Path>,
    pub(crate) game: Option<&'a Path>,
    pub(crate) flm: Option<&'a Path>,
    pub(crate) sidata: Option<&'a Path>,
}

/// A film's samples and songs: its archive's, or, for a film without one, the stock sounds
/// it cues from the `--game` tree's sound files. `VDATA.BIN` is searched for as `PFONT.BIN`
/// is. A file that is missing or does not read is silent, with a warning where it should
/// have been there.
pub(crate) fn read_film_sounds(src: SoundSources<'_>, timeline: &FilmTimeline) -> FilmSounds {
    let timbres = search_file(
        src.sidata,
        src.all,
        src.game,
        src.flm,
        "VDATA.BIN",
        |path| {
            TimbreBank::parse(&read_file(path)?)
                .map_err(|e| format!("parse {}: {e}", path.display()))
        },
    );
    let has_bank = timbres.is_ok();
    let (samples, songs) = match (src.all, src.game) {
        (Some(all), _) => match read_file(all) {
            Ok(bytes) => (
                SoundBank::from_all(&bytes),
                Songs::from_all(&bytes, has_bank),
            ),
            Err(e) => {
                eprintln!("[stuntreel warning] no sound: {e}");
                (SoundBank::default(), Songs::default())
            }
        },
        (None, Some(tree)) => game_sounds(tree, timeline, has_bank),
        (None, None) => (SoundBank::default(), Songs::default()),
    };
    let timbres = match timbres {
        Ok((_, bank)) => Some(bank),
        Err(e) => {
            if songs.has_music() {
                eprintln!("[stuntreel warning] music is silent: {e}");
            }
            None
        }
    };
    FilmSounds {
        samples,
        songs,
        timbres,
    }
}

/// The samples and songs `timeline` cues, from the sound files of the game tree `tree`.
fn game_sounds(tree: &Path, timeline: &FilmTimeline, has_bank: bool) -> (SoundBank, Songs) {
    let dir = match find_ci(tree, "RES") {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("[stuntreel warning] no sound: --game: {e}");
            return (SoundBank::default(), Songs::default());
        }
    };
    let files: Vec<(PathBuf, Vec<u8>)> = GAME_SOUND_FILES
        .iter()
        .filter_map(|name| find_ci(&dir, name).ok())
        .filter_map(|path| match read_file(&path) {
            Ok(bytes) => Some((path, bytes)),
            Err(e) => {
                eprintln!("[stuntreel warning] {e}");
                None
            }
        })
        .collect();
    let regions: Vec<_> = files
        .iter()
        .filter_map(|(path, bytes)| match res_regions(bytes) {
            Ok(regions) => Some(regions),
            Err(e) => {
                eprintln!("[stuntreel warning] {}: {e}", path.display());
                None
            }
        })
        .collect();
    let chunks = cued_res_sounds(&regions, timeline);
    (
        SoundBank::from_chunks(chunks.iter().copied()),
        Songs::from_chunks(chunks.iter().copied(), has_bank),
    )
}

/// The warning naming the film's custom shapes that draw as boxes, those neither the open
/// models name nor the archive holds; `None` when there are none.
fn boxed_custom_warning(
    timeline: &FilmTimeline,
    shapes: &ShapeFiles,
    models: &OpenModels,
) -> Option<String> {
    let held = match shapes {
        ShapeFiles::Custom(file) => Some(parse_all(&file.bytes).ok()),
        _ => None,
    };
    let boxed: BTreeSet<u16> = timeline
        .slices()
        .iter()
        .flat_map(|slice| &slice.record.actors)
        .map(|actor| actor.shape_id)
        .filter(|&id| id != 0 && !models.names(id))
        .filter(|id| {
            !held
                .iter()
                .flatten()
                .any(|a| a.entries.contains_key(&format!("MODEL_{id:04X}.SOD")))
        })
        .collect();
    if boxed.is_empty() {
        return None;
    }
    let ids: Vec<String> = boxed
        .iter()
        .take(4)
        .map(|id| format!("0x{id:04X}"))
        .collect();
    let more = if boxed.len() > 4 { ", …" } else { "" };
    let hint = if held.is_none() {
        "; name the film's .ALL with --all"
    } else {
        ""
    };
    let count = match boxed.len() {
        1 => "1 custom shape draws as a box".to_owned(),
        n => format!("{n} custom shapes draw as boxes"),
    };
    Some(format!(
        "[stuntreel warning] {count} ({}{more}){hint}",
        ids.join(", ")
    ))
}

/// Reads and parses a `PFONT.BIN`.
fn load_font(path: &Path) -> Result<PFont, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    PFont::parse(&bytes).map_err(|e| format!("parse {}: {e}", path.display()))
}

/// Builds the scene from the film, archive and scenery, without the credits font, with the
/// identity of the film and archive bytes it read, the time its world took to build, and with
/// a `source_detail` what builds its window worlds.
fn build_film_scene(
    src: &SceneSources<'_>,
    source_detail: Option<u8>,
) -> Result<(FilmScene, FilmId, Duration, Option<DetailFiles>), String> {
    let film = src.flm.map(named_file).transpose()?;
    let timeline = match &film {
        Some(file) => parse_film(file).map_err(|e| e.to_string())?,
        None => synthetic_orbit(src.max_ticks),
    };

    // Scenery is searched for from the archive, or from the film when the shapes come from a
    // game tree, as `PLAYONE`'s own files sit beside `VAULT`.
    let (shapes, base) = match (src.all, src.game) {
        (Some(all), _) if src.kit_layout => {
            (ShapeFiles::Custom(named_file(all)?), all.to_path_buf())
        }
        (Some(all), _) => (ShapeFiles::Archive(named_file(all)?), all.to_path_buf()),
        (None, Some(tree)) => (
            read_res_tree(tree)?,
            src.flm
                .map_or_else(|| game_search_base(tree), Path::to_path_buf),
        ),
        (None, None) if src.open_models.is_some() => (ShapeFiles::None, PathBuf::new()),
        (None, None) => (ShapeFiles::Single(read_loose_model(src)?), PathBuf::new()),
    };

    let kit = src
        .open_models
        .filter(|_| src.kit_layout && matches!(shapes, ShapeFiles::None | ShapeFiles::Custom(_)));
    let island = if matches!(shapes, ShapeFiles::Single(_)) {
        Island::default()
    } else if let Some(open_model) = kit {
        let player = src
            .player
            .ok_or("open models on the kit island need its PLAYONE.EXE")?;
        let island = player_island(player)?;
        println!(
            "[stuntreel] scene: open models on the kit island ({} prop rows, {} shapes.csv rows)",
            open_model.props.len(),
            open_model.shapes.len()
        );
        island
    } else if let Some(open_model) = src.open_models {
        let f = &open_model.features;
        println!(
            "[stuntreel] scene: open-model island ({} grids, {} runways, {} rails, {} boxes; {} prop boxes)",
            f.grids.len(),
            f.runways.len(),
            f.rails.len(),
            f.boxes.len(),
            open_model.props.len()
        );
        Island::default()
    } else {
        read_island(src, &base)?
    };
    if let Some(warning) = kit.and_then(|models| boxed_custom_warning(&timeline, &shapes, models)) {
        eprintln!("{warning}");
    }
    let archive = match &shapes {
        // Custom shapes alone do not make the render one of the film's own archive.
        ShapeFiles::Archive(file) => Some(file.bytes.as_slice()),
        _ => None,
    };
    let identity = film_identity(
        src.flm.zip(film.as_ref().map(|f| f.bytes.as_slice())),
        archive,
    );
    // Assembly drops the island's tables, which window worlds are built from.
    let kept = source_detail.map(|_| {
        (
            island.scenery.clone().map(|s| (s, island.from_player)),
            island.map.clone(),
        )
    });
    let assembled = assemble(
        SceneFiles {
            timeline,
            shapes,
            island,
            open_models: src.open_models,
            kit: src.kit_layout,
            scenery_detail: src.scenery_detail,
            paint_actors: src.paint_actors,
            close_seams: src.close_seams,
            source_detail,
            world: WorldFrom::Build,
        },
        &mut PrintLog,
    )
    .map_err(|e| e.to_string())?;
    let detail = assembled
        .detail
        .zip(kept)
        .map(|(source, (scenery, map))| DetailFiles {
            source,
            scenery,
            map,
        });
    Ok((assembled.scene, identity, assembled.world_build, detail))
}

/// Prints assembly's progress as the CLI always has.
struct PrintLog;

impl AssemblyLog for PrintLog {
    fn single_model(&mut self, name: &str, timeline: &FilmTimeline) {
        println!("[stuntreel] scene: single model {name}");
        print_film(timeline);
    }

    fn res_shapes(&mut self, count: usize, dir: &str) {
        println!("[stuntreel] scene: shapes from {count} RES files in {dir}");
    }

    fn loaded(&mut self, scene: &FilmScene, report: &SceneReport, anchors: Option<&str>) {
        print_report(scene, report, anchors);
    }
}

/// The file at `path`, named by its displayed path.
fn named_file(path: &Path) -> Result<NamedBytes, String> {
    Ok(NamedBytes {
        name: path.display().to_string(),
        bytes: read_file(path)?,
    })
}

/// The `--sod` model with the anchor table found for it, or `None` for the synthetic aircraft.
fn read_loose_model(src: &SceneSources<'_>) -> Result<Option<LooseModel>, String> {
    let Some(path) = src.sod else {
        return Ok(None);
    };
    let file = named_file(path)?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("MODEL")
        .to_string();
    let anchors = read_anchor_table(src.sidata, path)?;
    Ok(Some(LooseModel {
        file,
        stem,
        anchors,
    }))
}

fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))
}

/// A path inside `tree`, so that [`find_scenery_file`] searches the tree itself first.
fn game_search_base(tree: &Path) -> PathBuf {
    tree.join("RES")
}

/// Every `*.RES` file of `<tree>/RES` with its bytes, sorted by path, both names in any case
/// (`[I8]`).
///
/// # Errors
///
/// A missing tree, `RES` directory or `.RES` file, or one that cannot be read, names the path.
pub(crate) fn read_res_files(tree: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let (_, paths) = res_paths(tree)?;
    paths
        .into_iter()
        .map(|path| read_file(&path).map(|bytes| (path, bytes)))
        .collect()
}

/// Reads every `*.RES` file of `<tree>/RES`, both names in any case (`[I8]`).
///
/// A missing tree, `RES` directory or `.RES` file, or one that cannot be read, is an error
/// that names the path.
fn read_res_tree(tree: &Path) -> Result<ShapeFiles, String> {
    let (dir, paths) = res_paths(tree)?;
    let files = paths
        .iter()
        .map(|path| named_file(path))
        .collect::<Result<_, _>>()?;
    Ok(ShapeFiles::Res {
        dir: dir.display().to_string(),
        files,
    })
}

/// The `RES` directory of `tree` and its `*.RES` files, sorted by path.
fn res_paths(tree: &Path) -> Result<(PathBuf, Vec<PathBuf>), String> {
    let dir = find_ci(tree, "RES").map_err(|e| format!("--game: {e}"))?;
    let list_err = |e: std::io::Error| format!("cannot list {}: {e}", dir.display());
    let mut paths = Vec::new();
    for entry in fs::read_dir(&dir).map_err(list_err)? {
        let path = entry.map_err(list_err)?.path();
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("RES"))
            && path.is_file()
        {
            paths.push(path);
        }
    }
    paths.sort();
    if paths.is_empty() {
        return Err(format!("no .RES file in {}", dir.display()));
    }
    Ok((dir, paths))
}

/// Decoded shapes that stopped early, ordered by shape id so the report is stable.
fn partial_shapes(scene: &FilmScene) -> Vec<(u16, SodStop)> {
    let mut partial: Vec<(u16, SodStop)> = scene
        .shapes()
        .filter_map(|(id, shape)| shape.decode()?.stop.map(|stop| (id, stop)))
        .collect();
    partial.sort_by_key(|(shape_id, _)| *shape_id);
    partial
}

/// Prints what loaded: models, partial SODs, anchors, world, and the film's extent.
fn print_report(scene: &FilmScene, report: &SceneReport, anchors: Option<&str>) {
    let partial = partial_shapes(scene);
    println!(
        "[stuntreel] scene: {} models loaded, {} skipped, {} partial",
        scene.shapes().count(),
        report.skipped.len(),
        partial.len()
    );
    for chunk in &report.skipped {
        eprintln!(
            "[stuntreel] scene: {} failed to decode: {}",
            chunk.name, chunk.error
        );
    }
    for (shape_id, stop) in &partial {
        println!(
            "[stuntreel] partial SOD 0x{shape_id:04X} stopped at 0x{:04X} opcode 0x{:04X} ({})",
            stop.offset, stop.opcode, stop.reason
        );
    }
    println!(
        "[stuntreel] anchors: {}",
        match (report.anchors_loaded, anchors) {
            (true, Some(source)) => format!("loaded from {source}"),
            (false, Some(source)) => format!("{source} found but empty"),
            (_, None) => "ANCHORPT.DAT not found".to_string(),
        }
    );
    match (&report.world, scene.world()) {
        (Some(stats), Some(world)) => {
            for line in world_lines(stats, &world.ir, &world.unbaked) {
                println!("{line}");
            }
        }
        _ => println!("[stuntreel] world: none"),
    }
    for failure in &report.tap_failures {
        eprintln!(
            "[stuntreel] TAP shape 0x{:04X} at {:?}: {:?}",
            failure.shape_id, failure.position, failure.reason
        );
    }
    if report.materials_dropped > 0 {
        eprintln!(
            "[stuntreel] {} glowing materials past the scene's {} slots; their faces stay dark",
            report.materials_dropped,
            stunt_core::contracts::MATERIAL_SLOTS
        );
    }
    if let Some(stop) = report.world.and_then(|stats| stats.scenery_stop) {
        eprintln!(
            "[stuntreel] scenery stopped at byte 0x{:04X} opcode 0x{:04X} ({})",
            stop.offset, stop.opcode, stop.reason
        );
    }
    print_film(scene.timeline());
    if let Some(reason) = &report.film_stop {
        eprintln!(
            "[stuntreel] film stopped early after {} slices: {reason}",
            scene.timeline().slices().len()
        );
    }
}

/// The report's `world:` and `world props:` lines for a world of `ir` with `unbaked` kept out.
///
/// The `world:` line's counts are the mesh's as baked, so it reads as it did before the props
/// were un-baked; the `world props:` line ends with the vertices the mesh holds.
fn world_lines(stats: &WorldStats, ir: &SodModelIr, unbaked: &UnbakedProps) -> [String; 2] {
    let (min, max) = (stats.bounds.min, stats.bounds.max);
    let (vertices, indices) = unbaked.baked_counts(ir);
    [
        format!(
            "[stuntreel] world: {} terrain patches, {} static props, {} vertices, {} indices, \
             bounds X({}..{}) Y({}..{}) Z({}..{})",
            stats.terrain_patches,
            stats.props_placed,
            vertices,
            indices,
            min[0],
            max[0],
            min[1],
            max[1],
            min[2],
            max[2]
        ),
        format!(
            "[stuntreel] world props: {} un-baked nodes on {} shared meshes, {} vertices baked",
            unbaked.nodes.len(),
            unbaked.meshes.len(),
            ir.vertices.len()
        ),
    ]
}

/// Prints the timeline's extent and any evaluation warnings.
fn print_film(timeline: &FilmTimeline) {
    println!(
        "[stuntreel] film: {} slices, {} ticks ({:.3} s at {} Hz)",
        timeline.slices().len(),
        timeline.total_ticks(),
        timeline.duration_seconds(),
        TIMELINE_HZ
    );
    for warning in timeline.warnings() {
        eprintln!("[stuntreel] {warning}");
    }
    if let Some(reason) = timeline.stop_reason() {
        eprintln!(
            "[stuntreel] film stopped early after {} slices: {reason}",
            timeline.slices().len()
        );
    }
}

#[cfg(test)]
mod tests;
