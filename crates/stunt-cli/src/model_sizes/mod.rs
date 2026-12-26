//! `stuntreel model-sizes`: how each `stunt-gen` recipe row's model fits its prop's box.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

use clap::{CommandFactory as _, Parser};
use stunt_scene::prop_assets::{RowSize, draft_off_sizes, row_sizes};

use crate::island_features::default_dir;

/// `model-sizes` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel model-sizes",
    about = "Report how each stunt-gen row's model fits its box, built at its true size"
)]
struct Options {
    /// List one recipe's rows, the furthest moved first [default: a line per recipe]
    #[arg(long, value_name = "NAME")]
    recipe: Option<String>,
    /// Only rows of these kinds (a tree's species), comma-separated
    #[arg(
        long,
        value_name = "KIND,...",
        value_delimiter = ',',
        requires = "recipe"
    )]
    kind: Vec<String>,
    /// Print `off_size` tables for the rows still the wrong size, each needing a reason
    #[arg(long, requires = "recipe", conflicts_with = "ids")]
    draft: bool,
    /// Print only the ids with a fault or a visible move, for prop-sheet --ids
    #[arg(long, requires = "recipe")]
    ids: bool,
    /// The open-model directory [default: the committed data/open]
    #[arg(long, value_name = "DIR")]
    open_models: Option<PathBuf>,
}

/// Help text for `stuntreel model-sizes`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Options::command().render_help().to_string()
}

/// Runs `stuntreel model-sizes` with `args` (without the subcommand name).
///
/// # Errors
/// Unreadable open models, a row that does not build, or a filter that matches no row.
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel model-sizes".to_string()).chain(args);
    let options = Options::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let dir = options.open_models.clone().unwrap_or_else(default_dir);
    let (source, open) = crate::assets::dir_source(&dir);
    let assets = stunt_scene::OpenAssets {
        source: &source,
        open: open.into(),
        packs: "assets/packs/".into(),
    };
    let rows = row_sizes(&assets).map_err(|e| e.to_string())?;
    let out = report(&options, &rows)?;
    if options.ids && out.trim().is_empty() {
        eprintln!("[stuntreel] no row has a fault or moves visibly");
    }
    print!("{out}");
    Ok(())
}

/// What `options` asks of `rows`, as stdout text.
fn report(options: &Options, rows: &[RowSize]) -> Result<String, String> {
    let Some(recipe) = &options.recipe else {
        return Ok(summary(rows));
    };
    let of_recipe: Vec<&RowSize> = rows.iter().filter(|r| &r.recipe == recipe).collect();
    if of_recipe.is_empty() {
        let known: BTreeSet<&str> = rows.iter().map(|r| r.recipe.as_str()).collect();
        return Err(format!(
            "no row of recipe {recipe}; the recipes are {}",
            join(known)
        ));
    }
    let kinds: BTreeSet<&str> = of_recipe.iter().filter_map(|r| r.kind.as_deref()).collect();
    if let Some(kind) = options.kind.iter().find(|k| !kinds.contains(k.as_str())) {
        return Err(format!(
            "no {recipe} row of kind {kind}; its kinds are {}",
            join(kinds)
        ));
    }
    let wanted = |row: &RowSize| {
        &row.recipe == recipe
            && (options.kind.is_empty()
                || row.kind.as_ref().is_some_and(|k| options.kind.contains(k)))
    };
    if options.draft {
        return Ok(draft_off_sizes(rows, wanted));
    }
    let mut listed: Vec<&RowSize> = of_recipe.into_iter().filter(|r| wanted(r)).collect();
    if options.ids {
        let ids = listed
            .iter()
            .filter(|r| r.needs_look())
            .map(|r| format!("{:#06X}", r.id));
        return Ok(format!("{}\n", join_with(ids, ",")));
    }
    listed.sort_by(|a, b| b.moved.total_cmp(&a.moved).then(a.id.cmp(&b.id)));
    Ok(listed.into_iter().map(line).collect())
}

fn join<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    join_with(names.into_iter().map(str::to_owned), ", ")
}

fn join_with(parts: impl Iterator<Item = String>, sep: &str) -> String {
    parts.collect::<Vec<_>>().join(sep)
}

/// One row's line.
fn line(row: &RowSize) -> String {
    let [w, h, l] = row.size;
    let [x, y, z] = row.shares;
    let mut out = format!(
        "{:#06X} {}  box {w:.2} x {h:.2} x {l:.2}  share {x:.2} {y:.2} {z:.2}  moves {:.3} m ({:.1}%)",
        row.id,
        row.kind.as_deref().unwrap_or("-"),
        row.moved,
        row.moved_share() * 100.0,
    );
    if !row.faults.is_empty() {
        let faults = row.faults.iter().map(ToString::to_string);
        let _ = write!(out, "  [{}]", join_with(faults, "; "));
    }
    if row.seats() {
        out.push_str("  seat");
    }
    if let Some(name) = &row.excuse {
        let _ = write!(out, "  off_size {name}");
    }
    out.push('\n');
    out
}

/// A recipe's counts. Each row is one of `exact`, `fit`, `seat` and `off`.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    rows: usize,
    exact: usize,
    fit: usize,
    seat: usize,
    off: usize,
    moved: f32,
}

impl Tally {
    fn add(&mut self, row: &RowSize) {
        self.rows += 1;
        let count = if !row.seated.is_empty() {
            &mut self.off
        } else if !row.faults.is_empty() {
            &mut self.seat
        } else if row.exact {
            &mut self.exact
        } else {
            &mut self.fit
        };
        *count += 1;
        self.moved = self.moved.max(row.moved);
    }

    fn line(self, name: &str) -> String {
        let Self {
            rows,
            exact,
            fit,
            seat,
            off,
            moved,
        } = self;
        format!("{name:<18}{rows:>6}{exact:>8}{fit:>6}{seat:>6}{off:>6}{moved:>10.3}\n")
    }
}

/// A line of counts for each recipe, then the total.
fn summary(rows: &[RowSize]) -> String {
    let mut recipes: BTreeMap<&str, Tally> = BTreeMap::new();
    let mut total = Tally::default();
    for row in rows {
        recipes.entry(&row.recipe).or_default().add(row);
        total.add(row);
    }
    let mut out = format!(
        "{:<18}{:>6}{:>8}{:>6}{:>6}{:>6}{:>10}\n",
        "recipe", "rows", "exact", "fit", "seat", "off", "move (m)"
    );
    for (name, tally) in recipes {
        out.push_str(&tally.line(name));
    }
    out.push_str(&total.line("total"));
    out
}

#[cfg(test)]
mod tests;
