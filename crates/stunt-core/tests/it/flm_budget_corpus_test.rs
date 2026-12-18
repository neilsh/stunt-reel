//! Corpus-gated: no corpus `.FLM` spends the retained-state ceiling, and the largest
//! accounted total calibrates [`FILM_RETAINED_BYTES_LIMIT`] (issue #2654).
//!
//! `corpus/` is gitignored, so this runs only on a machine carrying the game files:
//!
//! ```text
//! mise run test-corpus
//! ```
//!
//! The population is every distinct (by content) `.FLM` under the corpus root. The root
//! must hold the community-films shard (`corpus/siarchive/Films`), so a run without it
//! fails instead of calibrating on the retail films alone.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use stunt_core::flm::{FILM_RETAINED_BYTES_LIMIT, FilmTimeline, FlmError};

/// The corpus `STUNT_CORPUS` names, else this checkout's `corpus/`.
fn corpus_root() -> PathBuf {
    std::env::var_os("STUNT_CORPUS").map_or_else(
        || crate::test_support::workspace_root().join("corpus"),
        PathBuf::from,
    )
}

fn has_flm_suffix(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.to_string_lossy().eq_ignore_ascii_case("FLM"))
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, out);
        } else if has_flm_suffix(&path) {
            out.push(path);
        }
    }
}

/// Every distinct film in the corpus, by content, with where it was first found.
fn corpus_films(root: &Path) -> BTreeMap<Vec<u8>, String> {
    let mut files = Vec::new();
    collect_files(root, &mut files);
    files.sort();
    let mut films = BTreeMap::new();
    for path in files {
        let Ok(data) = fs::read(&path) else {
            continue;
        };
        let name = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        films.entry(data).or_insert(name);
    }
    films
}

#[test]
#[ignore = "requires the game files in corpus/"]
fn test_no_corpus_film_spends_the_retained_state_ceiling() {
    let root = corpus_root();
    let films = corpus_films(&root);
    assert!(!films.is_empty(), "no .FLM films under {}", root.display());
    let community = root.join("siarchive").join("Films");
    let mut community_films = Vec::new();
    collect_files(&community, &mut community_films);
    assert!(
        !community_films.is_empty(),
        "no .FLM films under {}: the community-films shard is missing",
        community.display()
    );
    let mut measured: Vec<(usize, String)> = Vec::new();
    let mut over: Vec<String> = Vec::new();
    let mut skipped = 0usize;
    for (data, name) in &films {
        let Ok(unbounded) = FilmTimeline::from_bytes_within(data, usize::MAX) else {
            skipped += 1;
            continue;
        };
        measured.push((unbounded.retained_bytes(), name.clone()));
        let bounded = FilmTimeline::from_bytes_within(data, FILM_RETAINED_BYTES_LIMIT)
            .expect("a corpus film parses");
        if matches!(
            bounded.stop_reason(),
            Some(FlmError::RetainedStateLimit { .. })
        ) {
            over.push(format!("{name} ({} bytes)", unbounded.retained_bytes()));
        }
    }
    println!("{} distinct corpus films walked", measured.len());
    if skipped > 0 {
        println!("{skipped} distinct corpus films skipped (header did not parse)");
    }
    measured.sort_by(|a, b| b.cmp(a));
    for (retained, name) in measured.iter().take(5) {
        println!("retained {retained} bytes: {name}");
    }
    assert!(
        over.is_empty(),
        "{} of {} films stop on RetainedStateLimit under the ceiling:\n{}",
        over.len(),
        films.len(),
        over.join("\n")
    );
}
