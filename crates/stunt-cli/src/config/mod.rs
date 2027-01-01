//! Command-line options for the playback modes (`stuntreel [options] [<film>]`).

use std::env;
use std::path::{Path, PathBuf};

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::error::ErrorKind;
use clap::{CommandFactory as _, FromArgMatches as _, Parser};

use stunt_core::scene::RotorArm;
use stunt_render::{
    Atmosphere, Explosions, Look, ModernEffects, Offscreen, RenderOptions, Smoke, SparkBlend,
    Sparks, SunPreset,
};

use crate::{
    export, film_shapes, film_slots, link, map_contacts, set_cmd, shape_catalog, shape_views,
    sod_census, sod_trace,
};

/// Options as clap parses them, before cross-option rules and companion discovery.
#[derive(Debug, Parser)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the command line's independent on/off flags; grouping them only moves the lint"
)]
#[command(
    name = "stuntreel",
    about = "StuntReel Presentation Engine (stuntreel)"
)]
struct Options {
    /// A .FLM film and/or its .ALL archive; a missing companion is looked up beside the other
    #[arg(value_name = "FILM", num_args = 0..=2)]
    inputs: Vec<PathBuf>,
    /// Procedural .SOD model to bind to actor 1
    #[arg(long, value_name = "MODEL.SOD")]
    sod: Option<PathBuf>,
    /// Bind every actor `shape_id` to its .SOD chunk in the archive
    #[arg(long, value_name = "MOVIE.ALL")]
    all: Option<PathBuf>,
    /// Instead of an archive, read every shape from the game tree's RES/*.RES files (names
    /// match any case); scenery is then searched for from the film
    #[arg(long, value_name = "TREE", conflicts_with = "all")]
    game: Option<PathBuf>,
    /// Write the render store to DIR (`frames.zst`, `layers.zst`, `palettes.zst`,
    /// `preview/` and `render.json`, by 0-based 50 Hz tick); with --sample-count or
    /// --video, `DIR/sample_NNNN.png` instead
    #[arg(long, value_name = "DIR")]
    out_dir: Option<PathBuf>,
    /// 0-based, inclusive film ticks to render; 0..=N covers ticks 0 through N
    /// (default: ticks 0..=total, the film's last tick included); one PNG per tick from a range,
    /// or --at-ticks, may name total+1, which draws the clock's last state (tick T draws the state at T-1)
    #[arg(long = "tick-range", value_name = "A..=B", value_parser = parse_tick_span)]
    tick_span: Option<TickSpan>,
    /// Removed: `--tick-range A..=B` replaces it (0-based, inclusive)
    #[arg(long, hide = true, num_args = 0.., value_name = "A..B")]
    frames: Option<Vec<String>>,
    /// Render exactly these 0-based film ticks (comma-separated), in one process
    #[arg(
        long = "at-ticks",
        value_name = "T,T,...",
        value_parser = parse_tick_list,
        requires = "out_dir",
        conflicts_with_all = ["tick_span", "sample_count", "video"]
    )]
    ticks: Option<TickList>,
    /// Draw these 0-based film ticks (comma-separated) with word `0x12` taking var 10's change
    /// over the tick before (bank span 1), as a capture's page pairs with them; a tick the run
    /// does not render is ignored
    #[arg(
        long = "bank-span-ticks",
        value_name = "T,T,...",
        value_parser = parse_tick_list,
        requires = "out_dir"
    )]
    bank_span_ticks: Option<TickList>,
    /// Draw these 0-based film ticks with word `0x12` set to draw a rotor or propeller arm
    /// (comma-separated `T:solid` or `T:line`), as a capture's page is labelled; a tick the run
    /// does not render is ignored
    #[arg(
        long = "rotor-arm-ticks",
        value_name = "T:ARM,...",
        value_parser = parse_arm_ticks,
        requires = "out_dir"
    )]
    rotor_arm_ticks: Option<ArmTicks>,
    /// Directory searched first for ANCHORPT.DAT, MAP.BIN and SCENERY.scn; then the archive's
    /// directory (the film's with --game), its parent and grandparent, then sidata/ or SIDATA/
    /// inside the parent (names match any case)
    #[arg(long, value_name = "DIR")]
    sidata: Option<PathBuf>,
    /// PLAYONE's PFONT.BIN for the credits text; by default it is searched for in --sidata,
    /// then beside the archive, in the --game tree and beside the film, their parent and
    /// grandparent, and a sidata directory there (the engine root holds it, beside VAULT)
    #[arg(long, value_name = "PFONT.BIN")]
    font: Option<PathBuf>,
    /// Play on the island in this PLAYONE.EXE (the playone-dist kit's, or a Patch #3 build)
    /// instead of ANCHORPT.DAT, MAP.BIN and SCENERY.scn; without the flag, a PLAYONE.EXE found
    /// where those files are searched for is used when SCENERY.scn is not found; a film with no
    /// archive, game tree or model draws every shape as an open model on it (default: the kit's,
    /// found in the data root); with --open-models and an archive or game tree it is not used
    #[arg(long, value_name = "PLAYONE.EXE")]
    player: Option<PathBuf>,
    /// Render the film to a video container (.mp4, .webm, .mkv, .avi) via ffmpeg
    #[arg(long, value_name = "FILE")]
    video: Option<PathBuf>,
    /// Leave the film's effects and music out of the --video file, which holds them when the
    /// film's .ALL, or the --game tree, has them
    #[arg(long, requires = "video")]
    no_sound: bool,
    /// Tick stride for --out-dir frame extraction
    #[arg(long, value_name = "N", default_value_t = 1, value_parser = parse_positive_usize)]
    frame_step: usize,
    /// Render N evenly spaced frames across the selected tick range
    #[arg(
        long,
        value_name = "N",
        value_parser = parse_positive_usize,
        requires = "out_dir",
        conflicts_with = "video"
    )]
    sample_count: Option<usize>,
    /// Video sampling rate; container duration follows authored ticks
    #[arg(long, value_name = "HZ", default_value_t = 30.0, value_parser = parse_fps)]
    fps: f32,
    /// Offscreen framebuffer width
    #[arg(long, value_name = "PX", default_value_t = 320, value_parser = clap::value_parser!(u32).range(1..))]
    width: u32,
    /// Offscreen framebuffer height
    #[arg(long, value_name = "PX", default_value_t = 240, value_parser = clap::value_parser!(u32).range(1..))]
    height: u32,
    /// Offscreen only: draw the scene into the top N rows (PLAYONE uses 185 of 200)
    #[arg(long, value_name = "N")]
    viewport_rows: Option<u32>,
    /// Mode 13h palette index used to clear the framebuffer (default: 233 with an archive,
    /// --game or the kit island, else 180)
    #[arg(long, value_name = "I")]
    clear_index: Option<u8>,
    /// Render on the software adapter (lavapipe), even when a GPU is available
    #[arg(long)]
    software_only: bool,
    /// How the film is shaded: mode13h (flat palette indices, what is scored against PLAYONE),
    /// modern (viewer-only lighting and fog) or diagnostic (viewer-only: each object its own
    /// colour, outlines, ground grid); a viewer-only look takes --out-dir only with --at-ticks,
    /// writing `DIR/tick_NNNNN.png` stills instead of the store, which holds Mode 13h
    #[arg(long, value_enum, value_name = "LOOK", default_value_t = LookArg::Mode13h)]
    look: LookArg,
    /// With --look modern: leave the colour ungraded (no added saturation, contrast or warm shift)
    #[arg(long)]
    no_grade: bool,
    /// With --look modern: leave the view's corners undarkened
    #[arg(long)]
    no_vignette: bool,
    /// With --look modern: no procedural surface detail (ground materials, water ripples and
    /// glint, building windows)
    #[arg(long)]
    no_detail: bool,
    /// With --look modern: a drifting cloud layer in the sky, and its shadows on the ground
    #[arg(long)]
    clouds: bool,
    /// With --look modern: the time of day: the film's own sun (default), an afternoon sun, or a low dawn or dusk sun
    #[arg(long, value_parser = sun_parser())]
    sun: Option<SunPreset>,
    /// With --look modern: leave polygon edges jagged (no FXAA pass)
    #[arg(long)]
    no_antialias: bool,
    /// With --look modern: keep the sun, lamps, fire and other bright lights from bleeding light past their edges
    #[arg(long)]
    no_bloom: bool,
    /// With --look modern: smooth shading, no ink outlines, and the vignette, in place of the
    /// default faint cel shading
    #[arg(long)]
    no_cel: bool,
    /// With --look modern: cast shadows from the film's sun (buildings, terrain and
    /// actors), in place of the actors' flat shadows
    #[arg(long)]
    sun_shadows: bool,
    /// With --look modern: darken the sky's fill in corners, at the foot of walls and under
    /// things (ambient occlusion)
    #[arg(long)]
    ambient_occlusion: bool,
    /// With --look modern: at night lay a soft pool under each lamp, in place of the default
    /// lamp light on the surfaces facing it
    #[arg(long)]
    no_lamp_lights: bool,
    /// With --look modern: how SMOKE.BIN's smoke columns are drawn: cels (the film's flat
    /// smoke images), particles (a stream of lit smoke spheres, kept out of solids) or
    /// billboards (the stream as soft discs blended over the scene; the default)
    #[arg(long, value_enum, value_name = "STYLE")]
    smoke: Option<SmokeArg>,
    /// With --look modern: how explosions are drawn: textured-facets (lit faceted spheres of
    /// fire and smoke with sparks, kept out of solids; the default), spheres (smooth),
    /// faceted (each facet one tone) or cels (the film's flat explosion images)
    #[arg(long, value_enum, value_name = "STYLE")]
    explosions: Option<ExplosionsArg>,
    /// With --look modern: how particle explosions blend their sparks: hot (white-hot, twice
    /// as bright, for bloom; the default), added (yellow-white light added), over (a deep
    /// orange streak with a white core over what is behind) or halo (a dark halo, then the
    /// added light)
    #[arg(long, value_enum, value_name = "BLEND")]
    sparks: Option<SparkBlendArg>,
    /// With --look modern: draw the sparks last, over the sprites the scenery walk
    /// places, rather than before them (where a placed sprite covers them)
    #[arg(long)]
    sparks_over_sprites: bool,
    /// With --look modern: each spark streak SCALE times its base width (default 2.5)
    #[arg(long, value_name = "SCALE", value_parser = parse_spark_width)]
    spark_width: Option<u16>,
    /// With --look modern: draw the scenery at N times PLAYONE's level of detail, so a far
    /// town shows its houses rather than their stand-ins (default 32; 1 is PLAYONE's)
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u8).range(1..))]
    scenery_detail: Option<u8>,
    /// With --look modern, headless only: draw each tick from the world of its detail window,
    /// which is whole shots spanning at least this many ticks, built and swapped in as it is
    /// reached; --report-timing prints each window's cost
    #[arg(long, value_name = "MIN_TICKS", value_parser = clap::value_parser!(u32).range(1..))]
    detail_window: Option<u32>,
    /// Open models from DIR (`--open-models=DIR`) (default the repository's data/open): a film
    /// with no archive or game tree draws every shape as one on the kit island when the kit is
    /// found, else plays on DIR's features.toml island; with an archive or game tree, the
    /// features.toml island, its props/ boxes standing in for the actor shapes it lacks
    #[arg(
        long = "open-models",
        alias = "stand-in-island",
        value_name = "DIR",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "data/open"
    )]
    open_models: Option<PathBuf>,
    /// Play the film on the kit island with open models even when its .ALL is beside it,
    /// which is then not looked up; name the .ALL to draw its custom shapes from it (a film
    /// with no .ALL plays so whenever the kit is found)
    #[arg(long, conflicts_with_all = ["game", "sod"])]
    force_open_models: bool,
    /// With open models: the shape packs to draw props from, comma-separated, first covering
    /// a prop wins (default stunt-gen,people,picks,generated,kenney); a pack with no table is an
    /// error naming the known packs, and a pack left out draws nothing (ADR 0069)
    #[arg(long, value_name = "PACK,...", value_parser = clap::value_parser!(stunt_scene::PackOrder))]
    packs: Option<stunt_scene::PackOrder>,
    /// With --look diagnostic: draw no object labels (each shows its name over its archive and
    /// item number)
    #[arg(long)]
    no_labels: bool,
    /// Run offscreen without opening a window
    #[arg(long)]
    headless: bool,
    /// Headless only: print the resident memory after the scene is built, the renderer opened,
    /// the world mesh freed and the frames rendered, and the process peak at the end
    #[arg(long)]
    report_memory: bool,
    /// Headless only: print to stderr the time of the scene build, the renderer open and the
    /// frame loop, with the world build and the world and shape uploads inside them
    #[arg(long)]
    report_timing: bool,
    /// Save the offscreen rendered frame to a PNG file
    #[arg(short = 'o', long = "output", value_name = "FILE")]
    output: Option<PathBuf>,
    /// Maximum authored 50 Hz ticks to evaluate/render
    #[arg(long = "ticks", value_name = "COUNT")]
    max_ticks: Option<usize>,
    /// Render the --out-dir store in N child processes, each a run of whole film seconds with
    /// `LP_NUM_THREADS=1`, and join their stores into one byte-identical to a 1-worker render;
    /// N is bounded to one a core, at least 8
    #[arg(long, value_name = "N", default_value_t = 1, value_parser = parse_positive_usize)]
    workers: usize,
    /// Internal: render only worker K's film seconds of a --workers run, into its own store
    #[arg(long, hide = true, value_name = "K", requires = "out_dir")]
    shard: Option<usize>,
}

/// The modern look's default `--scenery-detail`: four times the community `si-8x` patch's
/// factor: of 8, 16, 32 and 64, the first that gives `BALLOON`'s far road its colour
/// (`research/playone-exe/lod.md` section 4.6).
pub(crate) const MODERN_SCENERY_DETAIL: u8 = 32;

/// The `--smoke` choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum SmokeArg {
    Cels,
    Particles,
    Billboards,
}

impl From<SmokeArg> for Smoke {
    fn from(smoke: SmokeArg) -> Self {
        match smoke {
            SmokeArg::Cels => Self::Cels,
            SmokeArg::Particles => Self::Particles,
            SmokeArg::Billboards => Self::Billboards,
        }
    }
}

/// The `--explosions` choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum ExplosionsArg {
    TexturedFacets,
    Spheres,
    Faceted,
    Cels,
}

impl From<ExplosionsArg> for Explosions {
    fn from(explosions: ExplosionsArg) -> Self {
        match explosions {
            ExplosionsArg::TexturedFacets => Self::TexturedFacets,
            ExplosionsArg::Spheres => Self::Spheres,
            ExplosionsArg::Faceted => Self::Faceted,
            ExplosionsArg::Cels => Self::Cels,
        }
    }
}

/// The `--sun` choices, [`SunPreset::ALL`] by name.
fn sun_parser() -> impl TypedValueParser<Value = SunPreset> {
    PossibleValuesParser::new(SunPreset::ALL.map(SunPreset::name))
        .try_map(|name| name.parse::<SunPreset>())
}

/// The `--sparks` choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum SparkBlendArg {
    Added,
    Over,
    Halo,
    Hot,
}

impl From<SparkBlendArg> for SparkBlend {
    fn from(blend: SparkBlendArg) -> Self {
        match blend {
            SparkBlendArg::Added => Self::Added,
            SparkBlendArg::Over => Self::Over,
            SparkBlendArg::Halo => Self::Halo,
            SparkBlendArg::Hot => Self::Hot,
        }
    }
}

/// The `--look` choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum LookArg {
    Mode13h,
    Modern,
    Diagnostic,
}

impl From<LookArg> for Look {
    fn from(look: LookArg) -> Self {
        match look {
            LookArg::Mode13h => Self::Mode13h,
            LookArg::Modern => Self::Modern,
            LookArg::Diagnostic => Self::Diagnostic,
        }
    }
}

/// CLI configuration parsed from command-line arguments.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the command line's independent on/off flags; grouping them only moves the lint"
)]
pub(crate) struct CliConfig {
    pub flm_path: Option<PathBuf>,
    pub sod_path: Option<PathBuf>,
    pub all_path: Option<PathBuf>,
    /// Game tree whose `RES` files supply the shapes (`--game`); never set with `all_path`.
    pub game_dir: Option<PathBuf>,
    pub out_dir: Option<PathBuf>,
    /// The 0-based inclusive ticks from `--tick-range`, resolved against the film clock
    /// by [`crate::playback`]; `None` renders ticks `0..=total_ticks`.
    pub tick_span: Option<TickSpan>,
    /// Exact 0-based film ticks from `--at-ticks`, ascending and distinct.
    pub tick_list: Option<TickList>,
    /// Film ticks drawn at bank span 1 (`--bank-span-ticks`), ascending and distinct.
    pub bank_span_ticks: TickList,
    /// Film ticks drawn with a named arm (`--rotor-arm-ticks`), ascending and distinct.
    pub rotor_arm_ticks: ArmTicks,
    /// Directory searched first for `ANCHORPT.DAT`, `MAP.BIN` and `SCENERY.scn`.
    pub sidata_dir: Option<PathBuf>,
    /// `PFONT.BIN` named with `--font`; `None` searches as for the scenery files, from the
    /// archive and then from the film.
    pub font_path: Option<PathBuf>,
    /// `PLAYONE.EXE` whose island the world is built from (`--player`).
    pub player_path: Option<PathBuf>,
    pub width: u32,
    pub height: u32,
    /// Draw the scene into the top this-many rows of the frame only (`--viewport-rows`).
    pub viewport_rows: Option<u32>,
    pub clear_index: u8,
    /// Render on the software adapter even when a GPU is available (`--software-only`).
    pub software_only: bool,
    /// How the film is shaded (`--look`); only the default is ever scored or stored.
    pub look: Look,
    /// The finish `--look modern` adds (grade, detail, bloom, antialiasing, cel shading and lamp
    /// light unless `--no-grade`, `--no-vignette`, `--no-detail`, `--no-bloom`, `--no-antialias`,
    /// `--no-cel` or `--no-lamp-lights`, the vignette with `--no-cel`, `--sun-shadows`,
    /// `--ambient-occlusion`, `--clouds`, particle explosions unless `--explosions cels`, and particle smoke unless
    /// `--smoke cels`);
    /// all off for any other look.
    pub effects: ModernEffects,
    /// How many times `PLAYONE`'s level of detail the scenery draws at (`--scenery-detail`):
    /// [`MODERN_SCENERY_DETAIL`] by default in the modern look, 1 in any other.
    pub scenery_detail: u8,
    /// `--detail-window`: the ticks each window world at least spans; `None` draws one world.
    pub detail_window: Option<u32>,
    /// `--open-models`'s directory; `data/open`, the default, is searched for upward.
    pub open_models: Option<PathBuf>,
    /// `--force-open-models`: the film's `.ALL` is not looked up beside it; one named gives
    /// its custom shapes and its sound.
    pub force_open_models: bool,
    /// `--packs`: the open models' pack order, if not the default.
    pub packs: Option<stunt_scene::PackOrder>,
    /// Whether `--clear-index` named `clear_index`.
    pub clear_index_named: bool,
    /// Whether actor shapes are decoded with their display-list order: the parity and modern
    /// looks (`docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md`).
    pub paint_actors: bool,
    /// Whether painted actors' shapes have their seams closed: the modern look.
    pub close_seams: bool,
    /// Whether `--look diagnostic` labels each object; off for any other look (`--no-labels`).
    pub labels: bool,
    pub headless: bool,
    /// Print the resident memory at each stage of a headless render (`--report-memory`).
    pub report_memory: bool,
    /// Print the start-up and loop times of a headless render to stderr (`--report-timing`).
    pub report_timing: bool,
    pub output_png: Option<PathBuf>,
    pub max_ticks: Option<usize>,
    pub video_path: Option<PathBuf>,
    /// `--no-sound`: the video has no sound track.
    pub no_sound: bool,
    pub frame_step: usize,
    pub sample_count: Option<usize>,
    pub fps: f32,
    /// Child processes the render store is split across (`--workers`); 1 renders in-process.
    pub workers: usize,
    /// The worker this process is in a `--workers` run (`--shard`); its `out_dir` is already
    /// [`crate::workers::shard_dir`] of the run's.
    pub shard: Option<usize>,
}

impl CliConfig {
    pub(crate) fn parse() -> Result<Self, clap::Error> {
        Self::parse_from(env::args().skip(1))
    }

    /// Parses `args` (without the program name).
    pub(crate) fn parse_from(args: impl IntoIterator<Item = String>) -> Result<Self, clap::Error> {
        let mut command = Options::command().after_help(after_help());
        let argv = std::iter::once("stuntreel".to_string()).chain(args);
        let options = Options::from_arg_matches(&command.try_get_matches_from_mut(argv)?)?;
        Self::from_options(options).map_err(|msg| command.error(ErrorKind::ArgumentConflict, msg))
    }

    /// The render options this configuration asks for, headless or windowed.
    #[must_use]
    pub(crate) fn render_options(&self) -> RenderOptions {
        RenderOptions {
            clear_palette_index: self.clear_index,
            software_only: self.software_only,
            look: self.look,
            effects: self.effects,
            labels: self.labels,
            stream_buffer_cap: None,
            ground_cache_budget: None,
        }
    }

    fn from_options(options: Options) -> Result<Self, String> {
        let Options {
            inputs,
            sod: sod_path,
            all: mut all_path,
            game: game_dir,
            out_dir,
            tick_span,
            frames,
            ticks: tick_list,
            bank_span_ticks,
            rotor_arm_ticks,
            sidata: sidata_dir,
            font: font_path,
            player: player_path,
            video: video_path,
            no_sound,
            frame_step,
            sample_count,
            fps,
            width,
            height,
            viewport_rows,
            clear_index,
            software_only,
            look,
            no_grade,
            no_vignette,
            no_detail,
            clouds,
            sun,
            no_antialias,
            no_bloom,
            no_cel,
            sun_shadows,
            ambient_occlusion,
            no_lamp_lights,
            smoke,
            explosions,
            sparks,
            sparks_over_sprites,
            spark_width,
            scenery_detail,
            detail_window,
            open_models,
            force_open_models,
            packs,
            no_labels,
            headless,
            report_memory,
            report_timing,
            output: output_png,
            max_ticks,
            workers,
            shard,
        } = options;

        if frames.is_some() {
            return Err(
                "--frames was replaced by --tick-range A..=B (0-based film ticks, inclusive); \
                 --frames A..B rendered ticks A-1 through B-2, so use --tick-range A-1..=B-2"
                    .to_string(),
            );
        }

        let mut flm_path = None;
        for path in inputs {
            let is_all = path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("all"));
            if is_all && all_path.is_none() {
                all_path = Some(path);
            } else if flm_path.is_none() {
                flm_path = Some(path);
            } else if all_path.is_none() {
                all_path = Some(path);
            } else {
                return Err(format!("Unrecognized argument: {}", path.display()));
            }
        }

        let headless =
            headless || out_dir.is_some() || video_path.is_some() || output_png.is_some();
        if viewport_rows.is_some() && !headless {
            return Err(
                "--viewport-rows applies to offscreen renders only; add --headless, -o, --out-dir or --video"
                    .to_string(),
            );
        }
        let frame_height = Offscreen::new(width, height).frame()[3];
        if let Some(rows) = viewport_rows
            && !(1..=frame_height).contains(&rows)
        {
            return Err(format!(
                "--viewport-rows {rows} is outside 1..={frame_height}, the height of the page's frame"
            ));
        }

        if output_png.is_some() {
            for (set, flag) in [
                (out_dir.is_some(), "--out-dir"),
                (video_path.is_some(), "--video"),
            ] {
                if set {
                    return Err(format!(
                        "-o writes one PNG and cannot be combined with {flag}; drop -o or {flag}"
                    ));
                }
            }
        }

        if sod_path.is_some() {
            for (set, flag) in [
                (all_path.is_some(), "--all"),
                (game_dir.is_some(), "--game"),
            ] {
                if set {
                    return Err(format!(
                        "--sod binds a loose model, which a run with {flag} never loads; drop --sod or {flag}"
                    ));
                }
            }
        }

        if fps > MAX_FPS {
            return Err(format!(
                "--fps {fps} is above the {MAX_FPS} fps bound (20 samples per 50 Hz tick); use {MAX_FPS} or less"
            ));
        }

        // H.264 with 4:2:0 chroma has no odd sizes; VP9 (.webm) does.
        if let Some(path) = &video_path
            && !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("webm"))
            && (width % 2 != 0 || height % 2 != 0)
        {
            return Err(format!(
                "--video {width}x{height}: H.264 needs an even --width and --height; \
                 change them or write a .webm"
            ));
        }

        if report_memory && !headless {
            return Err(
                "--report-memory applies to offscreen renders only; add --headless, -o, --out-dir or --video"
                    .to_string(),
            );
        }

        if report_timing && !headless {
            return Err(
                "--report-timing applies to offscreen renders only; add --headless, -o, --out-dir or --video"
                    .to_string(),
            );
        }

        if detail_window.is_some() && !headless {
            return Err(
                "--detail-window applies to offscreen renders only; add --headless, -o, --out-dir \
                 or --video"
                    .to_string(),
            );
        }

        if let (Some(_), Some(all)) = (&game_dir, &all_path) {
            return Err(format!(
                "--game reads the shapes in place of an archive; drop {} or --game",
                all.display()
            ));
        }

        // With `--game` the shapes need no archive, so none is looked for beside the film.
        if force_open_models && flm_path.is_none() {
            return Err("--force-open-models needs a film; name its .FLM".to_string());
        }
        if sod_path.is_none() && game_dir.is_none() && !force_open_models {
            if let Some(flm) = &flm_path
                && all_path.is_none()
            {
                all_path = companion(flm, "ALL");
            } else if let Some(all) = &all_path
                && flm_path.is_none()
            {
                flm_path = companion(all, "FLM");
            }
        }

        let viewer_look = match look {
            LookArg::Mode13h => None,
            LookArg::Modern => Some("modern"),
            LookArg::Diagnostic => Some("diagnostic"),
        };
        if let Some(name) = viewer_look
            && out_dir.is_some()
        {
            if tick_list.is_none() {
                return Err(format!(
                    "--look {name} is viewer-only and the render store holds Mode 13h renders; \
                     drop --out-dir (use -o for a still, --at-ticks for stills or --video for a film)"
                ));
            }
            for (set, flag) in [
                (bank_span_ticks.is_some(), "--bank-span-ticks"),
                (rotor_arm_ticks.is_some(), "--rotor-arm-ticks"),
                (workers > 1, "--workers"),
            ] {
                if set {
                    return Err(format!(
                        "{flag} serves the Mode 13h render store scored against a capture; \
                         --look {name} with --at-ticks writes stills only"
                    ));
                }
            }
        }

        for (flag, on) in [
            ("--no-grade", no_grade),
            ("--no-vignette", no_vignette),
            ("--no-detail", no_detail),
            ("--clouds", clouds),
            ("--sun", sun.is_some()),
            ("--no-antialias", no_antialias),
            ("--no-bloom", no_bloom),
            ("--no-cel", no_cel),
            ("--sun-shadows", sun_shadows),
            ("--ambient-occlusion", ambient_occlusion),
            ("--no-lamp-lights", no_lamp_lights),
            ("--smoke", smoke.is_some()),
            ("--explosions", explosions.is_some()),
            ("--sparks", sparks.is_some()),
            ("--sparks-over-sprites", sparks_over_sprites),
            ("--spark-width", spark_width.is_some()),
            ("--scenery-detail", scenery_detail.is_some()),
            ("--detail-window", detail_window.is_some()),
        ] {
            if on && look != LookArg::Modern {
                return Err(format!("{flag} needs the modern look; add --look modern"));
            }
        }

        if no_labels && look != LookArg::Diagnostic {
            return Err(
                "--no-labels drops the diagnostic look's object labels; add --look diagnostic"
                    .to_string(),
            );
        }

        // Each worker is a process that loads the whole film. The store is the same at any
        // count, and a child parses the same line, so both sides bound it alike.
        let limit = max_workers();
        if workers > limit && shard.is_none() {
            eprintln!(
                "[stuntreel warning] --workers {workers} is bounded to {limit} on this machine"
            );
        }
        let workers = workers.min(limit);

        if workers > 1 {
            if out_dir.is_none() {
                return Err(
                    "--workers splits the --out-dir render store; add --out-dir".to_string()
                );
            }
            if video_path.is_some() || sample_count.is_some() || output_png.is_some() {
                return Err(
                    "--workers splits whole-tick renders only; drop --video, --sample-count or -o"
                        .to_string(),
                );
            }
        }
        if let Some(shard) = shard
            && shard >= workers
        {
            return Err(format!("--shard {shard} is not below --workers {workers}"));
        }
        let out_dir = match (shard, out_dir) {
            (Some(shard), Some(dir)) => Some(crate::workers::shard_dir(&dir, shard)),
            (_, dir) => dir,
        };

        let has_shapes = all_path.is_some() || game_dir.is_some();
        let clear_index_named = clear_index.is_some();
        let clear_index = clear_index.unwrap_or(if has_shapes { 233 } else { 180 });

        Ok(Self {
            flm_path,
            sod_path,
            all_path,
            game_dir,
            out_dir,
            tick_span,
            tick_list,
            bank_span_ticks: bank_span_ticks.unwrap_or_default(),
            rotor_arm_ticks: rotor_arm_ticks.unwrap_or_default(),
            sidata_dir,
            font_path,
            player_path,
            width,
            height,
            viewport_rows,
            clear_index,
            software_only,
            look: look.into(),
            effects: ModernEffects {
                grade: look == LookArg::Modern && !no_grade,
                vignette: look == LookArg::Modern && !no_vignette && no_cel,
                detail: look == LookArg::Modern && !no_detail,
                antialias: look == LookArg::Modern && !no_antialias,
                bloom: look == LookArg::Modern && !no_bloom,
                cel: look == LookArg::Modern && !no_cel,
                sun_shadows,
                ambient_occlusion,
                lamp_lights: look == LookArg::Modern && !no_lamp_lights,
                clouds,
                smoke: match look {
                    LookArg::Modern => smoke.map_or(Smoke::Billboards, Into::into),
                    LookArg::Mode13h | LookArg::Diagnostic => Smoke::Cels,
                },
                explosions: match look {
                    LookArg::Modern => explosions.map_or(Explosions::TexturedFacets, Into::into),
                    LookArg::Mode13h | LookArg::Diagnostic => Explosions::Cels,
                },
                dust: look == LookArg::Modern,
                atmosphere: Atmosphere::Fade,
                sun: sun.unwrap_or_default(),
                sparks: Sparks {
                    blend: sparks.map_or(SparkBlend::Hot, Into::into),
                    under_sprites: !sparks_over_sprites,
                    width_percent: spark_width.unwrap_or(Sparks::DEFAULT.width_percent),
                },
            },
            scenery_detail: match look {
                LookArg::Modern => scenery_detail.unwrap_or(MODERN_SCENERY_DETAIL),
                LookArg::Mode13h | LookArg::Diagnostic => 1,
            },
            detail_window,
            open_models,
            force_open_models,
            packs,
            clear_index_named,
            paint_actors: matches!(look, LookArg::Mode13h | LookArg::Modern),
            close_seams: look == LookArg::Modern,
            labels: look == LookArg::Diagnostic && !no_labels,
            headless,
            report_memory,
            report_timing,
            output_png,
            max_ticks,
            video_path,
            no_sound,
            frame_step,
            sample_count,
            fps,
            workers,
            shard,
        })
    }
}

/// The file beside `path` with extension `ext` in upper or lower case, if it exists.
fn companion(path: &Path, ext: &str) -> Option<PathBuf> {
    [ext.to_ascii_uppercase(), ext.to_ascii_lowercase()]
        .into_iter()
        .map(|e| path.with_extension(e))
        .find(|p| p.is_file())
}

/// The 0-based, inclusive ticks `--tick-range A..=B` asked for.
///
/// `first` and `last` are film-clock ticks as everywhere else in the project;
/// [`crate::playback`] clamps `last` to one past the film's clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TickSpan {
    first: usize,
    last: usize,
}

impl TickSpan {
    /// The inclusive span `first..=last` of 0-based ticks.
    pub(crate) fn new(first: usize, last: usize) -> Self {
        Self { first, last }
    }

    /// The first rendered tick.
    #[must_use]
    pub(crate) fn first(self) -> usize {
        self.first
    }

    /// The last rendered tick, included.
    #[must_use]
    pub(crate) fn last(self) -> usize {
        self.last
    }
}

/// The 0-based film ticks `--at-ticks` named, ascending and without repeats.
pub(crate) type TickList = Vec<usize>;

/// Parses `--at-ticks 48,92,1009` into an ascending, de-duplicated tick list.
fn parse_tick_list(spec: &str) -> Result<TickList, String> {
    let mut ticks = spec
        .split(',')
        .map(|part| {
            part.trim()
                .parse::<usize>()
                .map_err(|e| format!("invalid tick {part:?}: {e}"))
        })
        .collect::<Result<TickList, String>>()?;
    ticks.sort_unstable();
    ticks.dedup();
    Ok(ticks)
}

/// The film ticks `--rotor-arm-ticks` named with their arms, ascending by tick and distinct.
pub(crate) type ArmTicks = Vec<(usize, RotorArm)>;

/// Parses `--rotor-arm-ticks 92:line,48:solid` into an ascending arm list; a tick named twice
/// is refused unless both name the same arm.
fn parse_arm_ticks(spec: &str) -> Result<ArmTicks, String> {
    let mut ticks = spec
        .split(',')
        .map(|part| {
            let (tick, arm) = part
                .trim()
                .split_once(':')
                .ok_or_else(|| format!("expected T:solid or T:line, got {part:?}"))?;
            let tick = tick
                .parse::<usize>()
                .map_err(|e| format!("invalid tick {part:?}: {e}"))?;
            let arm = match arm {
                "solid" => RotorArm::Solid,
                "line" => RotorArm::Line,
                _ => return Err(format!("{part:?}: the arm is solid or line")),
            };
            Ok((tick, arm))
        })
        .collect::<Result<ArmTicks, String>>()?;
    ticks.sort_unstable_by_key(|&(tick, _)| tick);
    ticks.dedup();
    if let Some(&[(tick, _), _]) = ticks
        .windows(2)
        .find(|pair| matches!(pair, [(a, _), (b, _)] if a == b))
    {
        return Err(format!("tick {tick} is named with both arms"));
    }
    Ok(ticks)
}

/// Parses `A..=B` into a 0-based inclusive tick span.
pub(crate) fn parse_tick_span(spec: &str) -> Result<TickSpan, String> {
    let (first, last) = spec
        .split_once("..=")
        .ok_or_else(|| format!("expected A..=B (0-based, inclusive), got {spec:?}"))?;
    let first = first
        .trim()
        .parse::<usize>()
        .map_err(|e| format!("invalid range start: {e}"))?;
    let last = last
        .trim()
        .parse::<usize>()
        .map_err(|e| format!("invalid range end: {e}"))?;
    if last < first {
        return Err(format!("{spec:?}: end must not be less than start"));
    }
    Ok(TickSpan::new(first, last))
}

fn parse_positive_usize(text: &str) -> Result<usize, String> {
    match text.parse::<usize>() {
        Ok(0) => Err("must be greater than zero".to_string()),
        Ok(n) => Ok(n),
        Err(e) => Err(e.to_string()),
    }
}

/// `--spark-width`'s scale as a whole percentage, 0.1 to 10.
fn parse_spark_width(text: &str) -> Result<u16, String> {
    let scale = text.parse::<f32>().map_err(|e| e.to_string())?;
    if !(0.1..=10.0).contains(&scale) {
        return Err("must be from 0.1 to 10".to_string());
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked to 10 to 1000 above"
    )]
    Ok((scale * 100.0).round() as u16)
}

/// The most `--workers`: one a core, and at least 8 so a small machine can still ask for more.
fn max_workers() -> usize {
    std::thread::available_parallelism()
        .map_or(1, std::num::NonZeroUsize::get)
        .max(8)
}

/// The highest `--fps`: 20 samples per 50 Hz tick, above any display rate.
const MAX_FPS: f32 = 1000.0;

fn parse_fps(text: &str) -> Result<f32, String> {
    let rate = text.parse::<f32>().map_err(|e| e.to_string())?;
    if rate <= 0.0 || !rate.is_finite() {
        return Err("must be a positive finite number".to_string());
    }
    Ok(rate)
}

/// Help text after the options: the subcommands and the window's key bindings.
fn after_help() -> String {
    let indent = |usage: &str| format!("  {}", usage.replace('\n', "\n  "));
    format!(
        "Subcommands:\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n\
         Interactive Keyboard Controls:\n  \
         Space   Pause / Resume timeline playback\n  \
         M       Sound on / off (off at start)\n  \
         C       Toggle between Authored Camera and Free-Cam\n  \
         W / S   Free-Cam: Move Forward / Backward\n  \
         A / D   Free-Cam: Strafe Left / Right\n  \
         Q / E   Free-Cam: Move Down / Up\n  \
         Esc     Exit presentation",
        indent(&crate::parity::usage()),
        indent(&export::usage()),
        indent(&crate::cad_export::usage()),
        indent(&crate::model_sizes::usage()),
        indent(&shape_views::usage()),
        indent(&crate::shape_boxes::usage()),
        indent(&crate::palette_nearest::usage()),
        indent(&shape_catalog::usage()),
        indent(&map_contacts::usage()),
        indent(&sod_census::usage()),
        indent(&sod_trace::usage()),
        indent(&film_slots::usage()),
        indent(&crate::film_catalogue::usage()),
        indent(&crate::xmidi_catalogue::usage()),
        indent(&crate::sound_catalogue::usage()),
        indent(&crate::music_wav::usage()),
        indent(&film_shapes::usage()),
        indent(&set_cmd::usage()),
        indent(&crate::script::usage()),
        indent(&link::usage()),
    )
}

#[cfg(test)]
mod tests;
