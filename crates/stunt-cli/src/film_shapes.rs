//! `stuntreel film-shapes`: the shape ids a film's `create` ops bind, with counts, as CSV.
//!
//! Reads every op of every slice, never a sample: one row per distinct `Op::Create` `shape_id`,
//! sorted ascending, with `film` the path's file name and `shape` the id as `0x%04X`.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use clap::{CommandFactory as _, Parser};
use stunt_core::flm::{FlmDocument, Op};

/// `film-shapes` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel film-shapes",
    about = "Print the shape ids a film's create ops bind, and how many creates, as CSV"
)]
struct Args {
    /// The films to survey
    #[arg(long, value_name = "X.FLM", num_args = 1.., required = true)]
    flm: Vec<PathBuf>,
}

/// Help text for `stuntreel film-shapes`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// Runs `stuntreel film-shapes` with `args` (without the subcommand name).
///
/// # Errors
/// When every film failed to read or parse.
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel film-shapes".to_string()).chain(args);
    let args = Args::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    println!("film,shape,creates");
    let mut loaded = 0u32;
    for path in &args.flm {
        let doc = match fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| FlmDocument::from_bytes(&bytes).map_err(|e| e.to_string()))
        {
            Ok(doc) => doc,
            Err(e) => {
                eprintln!("[stuntreel warning] {}: {e}", path.display());
                continue;
            }
        };
        loaded += 1;
        let film = path.file_name().unwrap_or_default().to_string_lossy();
        for row in csv_rows(&film, &shape_counts(&doc)) {
            println!("{row}");
        }
    }
    if loaded == 0 {
        return Err("no film could be read".to_string());
    }
    Ok(())
}

/// Every `Op::Create` shape id across every slice, and how many creates bind it.
fn shape_counts(doc: &FlmDocument) -> BTreeMap<u16, u32> {
    let mut counts = BTreeMap::new();
    for slice in doc.slices() {
        for op in slice.ops() {
            if let Op::Create(create) = op
                && let Some(shape) = create.shape_id
            {
                *counts.entry(shape).or_insert(0) += 1;
            }
        }
    }
    counts
}

/// One CSV row per shape, sorted ascending: `film,0xSHAPE,creates`.
fn csv_rows(film: &str, counts: &BTreeMap<u16, u32>) -> Vec<String> {
    counts
        .iter()
        .map(|(shape, creates)| format!("{film},0x{shape:04X},{creates}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::flm::{Create, SIF_DRAW, SIF_EXISTS, SIF_MOVES, SIF_ROTATES, Slice};

    /// A drawn, moving create: its flags carry the shape id and no static pose.
    const DRAWN: u8 = SIF_EXISTS | SIF_DRAW | SIF_MOVES | SIF_ROTATES;

    fn create(slot: u8, shape_id: Option<u16>) -> Op {
        Op::Create(Create {
            slot,
            type_flags: if shape_id.is_some() { DRAWN } else { 0 },
            shape_id,
            position: None,
            rotation: None,
        })
    }

    /// Two slices: 0x0107 twice in the first, 0x3E57 once in the second, one create unshaped.
    fn film() -> FlmDocument {
        let mut first = Slice::new(0).unwrap();
        first.ops_mut().extend([
            create(0, Some(0x0107)),
            create(1, Some(0x0107)),
            create(2, None),
        ]);
        let mut second = Slice::new(10).unwrap();
        second.ops_mut().push(create(1, Some(0x3E57)));
        let mut doc = FlmDocument::default();
        *doc.slices_mut() = vec![first, second];
        doc
    }

    #[test]
    fn shape_counts_counts_every_create_across_slices() {
        assert_eq!(
            shape_counts(&film()),
            BTreeMap::from([(0x0107, 2), (0x3E57, 1)])
        );
    }

    #[test]
    fn csv_rows_uppercases_four_digit_hex_and_sorts() {
        let counts = BTreeMap::from([(0x0107, 2), (0x3E57, 1)]);
        assert_eq!(
            csv_rows("DEMO.FLM", &counts),
            ["DEMO.FLM,0x0107,2", "DEMO.FLM,0x3E57,1"]
        );
    }
}
