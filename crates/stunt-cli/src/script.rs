//! `stuntreel script`: check a TOML film script, build it into a film, export a film as one, and
//! list the models and sounds one can name (`docs/film-script.md`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{CommandFactory as _, Parser, Subcommand, ValueEnum};
use stunt_core::flm::{FilmTimeline, FlmDocument};
use stunt_scene::model_names::{ModelInfo, model_list};
use stunt_script::{BuildError, Names, Script, Severity, build, check, export, load, to_toml};

use crate::island_features::default_dir;

/// The game's samples, by chunk id and name.
const SOUNDS_CSV: &str = include_str!("../../../research/formats/audio/sounds.csv");

/// `script` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel script",
    about = "Check, build or export a film script, or list the models and sounds it can name"
)]
struct Options {
    #[command(subcommand)]
    action: Action,
    /// The open-model directory [default: the committed data/open]
    #[arg(long, value_name = "DIR", global = true)]
    open_models: Option<PathBuf>,
}

/// The `script` subcommands.
#[derive(Debug, Subcommand)]
enum Action {
    /// Report every problem found in a script, writing nothing
    Check {
        /// The script to check
        #[arg(value_name = "FILM.TOML")]
        input: PathBuf,
    },
    /// Check a script, then write it as a film
    Build {
        /// The script to build
        #[arg(value_name = "FILM.TOML")]
        input: PathBuf,
        /// The film to write
        #[arg(short, long, value_name = "FILM.FLM")]
        output: PathBuf,
    },
    /// Write a script from a film
    Export {
        /// The film to read
        #[arg(value_name = "FILM.FLM")]
        input: PathBuf,
        /// The script to write
        #[arg(short, long, value_name = "FILM.TOML")]
        output: PathBuf,
    },
    /// Print the ids and names a script can use
    List {
        /// Which ids
        what: Listed,
    },
}

/// What `script list` prints.
#[derive(Clone, Copy, Debug, ValueEnum)]
enum Listed {
    /// Id, name, and width, height and length
    Models,
    /// Id and name
    Sounds,
}

/// Help text for `stuntreel script`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Options::command().render_help().to_string()
}

/// Runs `stuntreel script` with `args` (without the subcommand name): failure when the script
/// has an error or an input cannot be read.
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> ExitCode {
    let argv = std::iter::once("stuntreel script".to_string()).chain(args);
    let options = Options::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let dir = options.open_models.unwrap_or_else(default_dir);
    let result = match options.action {
        Action::Check { input } => compile(&input, &dir).map(|film| exit(film.is_some())),
        Action::Build { input, output } => build_cmd(&input, &output, &dir),
        Action::Export { input, output } => {
            export_cmd(&input, &output, &dir).map(|()| ExitCode::SUCCESS)
        }
        Action::List { what } => list_cmd(what, &dir).map(|()| ExitCode::SUCCESS),
    };
    result.unwrap_or_else(|e| {
        eprintln!("[stuntreel error] {e}");
        ExitCode::FAILURE
    })
}

fn models(dir: &Path) -> Result<Vec<ModelInfo>, String> {
    let (source, open) = crate::assets::dir_source(dir);
    let models = model_list(&stunt_scene::OpenAssets {
        source: &source,
        open: open.into(),
        packs: "assets/packs/".into(),
    })
    .map_err(|e| format!("open models: {e}"))?;
    if models.is_empty() {
        return Err(format!("no open models in {}", dir.display()));
    }
    Ok(models)
}

/// The sound table's `chunk_id` and `name` columns; only a name is ever quoted.
fn sounds() -> BTreeMap<u16, String> {
    SOUNDS_CSV
        .lines()
        .filter_map(|line| {
            let mut fields = line.splitn(5, ',');
            let id = u16::from_str_radix(fields.next()?.strip_prefix("0x")?, 16).ok()?;
            let rest = fields.nth(3)?;
            let name = match rest.strip_prefix('"') {
                Some(quoted) => quoted.rsplit_once('"')?.0.replace("\"\"", "\""),
                None => rest.split(',').next()?.to_owned(),
            };
            Some((id, name))
        })
        .collect()
}

/// What a script can name.
fn names(open_models: &Path) -> Result<Names, String> {
    Ok(Names {
        models: models(open_models)?
            .into_iter()
            .map(|m| (m.id, m.name))
            .collect(),
        sounds: sounds(),
    })
}

fn exit(ok: bool) -> ExitCode {
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The film `input` builds into, after printing every problem found: `None` when one is an
/// error.
fn compile(input: &Path, open_models: &Path) -> Result<Option<Vec<u8>>, String> {
    let text = fs::read_to_string(input).map_err(|e| format!("read {}: {e}", input.display()))?;
    let script = match load(&text) {
        Ok(script) => script,
        Err(e) => {
            eprintln!("error: {e}");
            return Ok(None);
        }
    };
    let names = names(open_models)?;
    let problems = check(&script, &names);
    for problem in &problems {
        eprintln!("{problem}");
    }
    if problems.iter().any(|p| p.severity == Severity::Error) {
        return Ok(None);
    }
    film_bytes(&script)
}

/// Builds a script that checks, and reads the film back as the player will.
fn film_bytes(script: &Script) -> Result<Option<Vec<u8>>, String> {
    let bytes = match build(script) {
        Ok(film) => film
            .to_bytes()
            .map_err(|e| format!("write the film: {e}"))?,
        Err(BuildError::Problems(problems)) => {
            for problem in problems {
                eprintln!("{problem}");
            }
            return Ok(None);
        }
        Err(e) => return Err(e.to_string()),
    };
    let played =
        FilmTimeline::from_bytes(&bytes).map_err(|e| format!("read the film back: {e}"))?;
    if let Some(reason) = played.stop_reason() {
        return Err(format!(
            "the player cannot hold this film ({reason}); make it shorter or put less in it"
        ));
    }
    if let Some(warning) = played.warnings().first() {
        return Err(format!("read the film back: {warning}"));
    }
    Ok(Some(bytes))
}

fn build_cmd(input: &Path, output: &Path, open_models: &Path) -> Result<ExitCode, String> {
    let Some(bytes) = compile(input, open_models)? else {
        return Ok(ExitCode::FAILURE);
    };
    write_whole(output, &bytes).map_err(|e| format!("write {}: {e}", output.display()))?;
    Ok(ExitCode::SUCCESS)
}

/// Writes the film `input` as a script titled after its file, warning of what it could not
/// hold.
fn export_cmd(input: &Path, output: &Path, open_models: &Path) -> Result<(), String> {
    let bytes = fs::read(input).map_err(|e| format!("read {}: {e}", input.display()))?;
    let at = |e| format!("{}: {e}", input.display());
    let film = FlmDocument::from_bytes(&bytes).map_err(at)?;
    let title = input.file_stem().unwrap_or_default().to_string_lossy();
    let exported = export(&film, &names(open_models)?, &title)
        .map_err(|e| format!("{}: {e}", input.display()))?;
    let text = to_toml(&exported.script, &exported.notes);
    write_whole(output, text.as_bytes()).map_err(|e| format!("write {}: {e}", output.display()))?;
    for warning in film.warnings() {
        eprintln!("warning: {warning}");
    }
    for dropped in &exported.dropped {
        eprintln!("warning: dropped {dropped}");
    }
    // Some limits are only found by building, so say now rather than after an edit.
    let built = film_bytes(&exported.script);
    if !matches!(built, Ok(Some(_))) {
        if let Err(e) = built {
            eprintln!("error: {e}");
        }
        eprintln!("warning: the script does not build as it stands");
    }
    Ok(())
}

/// Writes `output` through a file beside it, so a failure leaves what was there.
fn write_whole(output: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut name = output.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}.tmp", std::process::id()));
    let scratch = output.with_file_name(name);
    let written = fs::write(&scratch, bytes).and_then(|()| fs::rename(&scratch, output));
    if written.is_err() {
        drop(fs::remove_file(&scratch));
    }
    written
}

/// `v` metres to a tenth, without a trailing `.0`.
fn metres(v: f32) -> String {
    let text = format!("{v:.1}");
    text.strip_suffix(".0").unwrap_or(&text).to_owned()
}

fn list_cmd(what: Listed, open_models: &Path) -> Result<(), String> {
    let mut out = String::new();
    match what {
        Listed::Models => {
            for m in models(open_models)? {
                let [w, h, l] = m.size.map(metres);
                let _ = writeln!(out, "0x{:04X}  {}  {w} x {h} x {l} m", m.id, m.name);
            }
        }
        Listed::Sounds => {
            for (id, name) in sounds() {
                let _ = writeln!(out, "0x{id:04X}  {name}");
            }
        }
    }
    print!("{out}");
    Ok(())
}
