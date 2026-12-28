//! `stuntreel script`: check a TOML film script, and list the models and sounds one can name
//! (`docs/film-script.md`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{CommandFactory as _, Parser, Subcommand, ValueEnum};
use stunt_scene::model_names::{ModelInfo, model_list};
use stunt_script::{Names, Severity, check, load};

use crate::island_features::default_dir;

/// The game's samples, by chunk id and name.
const SOUNDS_CSV: &str = include_str!("../../../research/formats/audio/sounds.csv");

/// `script` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel script",
    about = "Check a film script, or list the models and sounds it can name"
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
        Action::Check { input } => check_cmd(&input, &dir),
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

fn check_cmd(input: &Path, open_models: &Path) -> Result<ExitCode, String> {
    let text = fs::read_to_string(input).map_err(|e| format!("read {}: {e}", input.display()))?;
    let script = match load(&text) {
        Ok(script) => script,
        Err(e) => {
            eprintln!("error: {e}");
            return Ok(ExitCode::FAILURE);
        }
    };
    let names = Names {
        models: models(open_models)?
            .into_iter()
            .map(|m| (m.id, m.name))
            .collect(),
        sounds: sounds(),
    };
    let problems = check(&script, &names);
    for problem in &problems {
        eprintln!("{problem}");
    }
    Ok(if problems.iter().any(|p| p.severity == Severity::Error) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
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
