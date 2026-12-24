//! Corpus-gated: no retail `.SOD` model spends the VM's work budget (branches, polygons,
//! vertex units or sprite frames per stream byte), so the budget stops only crafted or
//! corrupt streams.
//!
//! `corpus/` is gitignored, so this runs only on a machine carrying the game files:
//!
//! ```text
//! mise run test-corpus
//! ```
//!
//! Every compiled model is collected as `stuntreel sod-census` collects them (`.ALL` and
//! `.RES` entries and `.RES` regions with the `0x000C` magic, and loose `.BIN` files), then
//! decoded in Lenient mode and in Census mode, which steps over unimplemented opcodes and
//! `OP_TAP`, so a shape whose Lenient walk stops early still runs to its end.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use stunt_core::sod::{DecodeMode, SodStopReason, decode_sod};
use stunt_core::vfs::{detect_and_parse, res_regions};

const MODEL_MAGIC: [u8; 2] = [0x0C, 0x00];

/// The corpus `STUNT_CORPUS` names, else this checkout's `corpus/`.
fn corpus_root() -> PathBuf {
    std::env::var_os("STUNT_CORPUS").map_or_else(
        || crate::test_support::workspace_root().join("corpus"),
        PathBuf::from,
    )
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// Every distinct model in the corpus, by content, with where it was first found.
fn corpus_models(root: &Path) -> BTreeMap<Vec<u8>, String> {
    let mut files = Vec::new();
    collect_files(root, &mut files);
    let mut models = BTreeMap::new();
    files.sort();
    for path in files {
        let file = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let ext = path
            .extension()
            .map_or_else(String::new, |e| e.to_string_lossy().to_ascii_uppercase());
        let Ok(data) = fs::read(&path) else {
            continue;
        };
        match ext.as_str() {
            "ALL" | "RES" => {
                if let Ok(archive) = detect_and_parse(&data) {
                    for entry in archive.entries.values() {
                        if entry.data.starts_with(&MODEL_MAGIC) {
                            models
                                .entry(entry.data.clone())
                                .or_insert_with(|| format!("{file}:{}", entry.name));
                        }
                    }
                }
                if let Ok(regions) = res_regions(&data) {
                    for (item, region) in regions.regions.into_iter().enumerate() {
                        if region.starts_with(&MODEL_MAGIC) {
                            models
                                .entry(region.to_vec())
                                .or_insert_with(|| format!("{file}: region {item}"));
                        }
                    }
                }
            }
            "BIN" if data.starts_with(&MODEL_MAGIC) => {
                models.entry(data).or_insert(file);
            }
            _ => {}
        }
    }
    models
}

#[test]
#[ignore = "requires the game files in corpus/"]
fn test_no_corpus_model_spends_the_work_budget() {
    let root = corpus_root();
    let models = corpus_models(&root);
    assert!(
        !models.is_empty(),
        "no .SOD models under {}",
        root.display()
    );
    let mut spent = Vec::new();
    for (data, name) in &models {
        for mode in [DecodeMode::Lenient, DecodeMode::Census] {
            let Ok(ir) = decode_sod(data, "CORPUS", None, mode) else {
                continue;
            };
            if let Some(stop) = ir.decode().and_then(|record| record.stop)
                && stop.reason == SodStopReason::MalformedBranch
            {
                spent.push(format!("{name} ({} bytes), {mode:?}: {stop:?}", data.len()));
            }
        }
    }
    assert!(
        spent.is_empty(),
        "{} of {} models stop on MalformedBranch:\n{}",
        spent.len(),
        models.len(),
        spent.join("\n")
    );
}
