//! The `.SET` reader and writer round-trip every contest set in `SCENES.RES`.
//!
//! The contest sets live in the data root (`STUNT_DATA_ROOT`), so a checkout without the game
//! files skips. Each scene is a leading byte, a NUL-terminated briefing, a `.SET`, and `0xFF`;
//! `res_regions` splits the archive, and `SetFile` must give back each scene's bytes unchanged.

use std::fs;
use std::io::Write as _;
use std::path::PathBuf;

use stunt_core::set::SetFile;
use stunt_core::vfs::res_regions;

/// One contest scene's `.SET` bytes, named by its briefing's first line.
struct ContestSet<'a> {
    name: String,
    bytes: &'a [u8],
}

/// The data root named by `STUNT_DATA_ROOT`, or `None` when it is unset or empty.
fn data_root() -> Option<PathBuf> {
    std::env::var_os("STUNT_DATA_ROOT")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Prints why the test does not run, past `cargo test`'s capture.
fn skip(reason: &str) {
    drop(writeln!(
        std::io::stderr(),
        "[test] Skipping set roundtrip: {reason}"
    ));
}

/// The contest sets in `SCENES.RES`: region 0 is the 4-byte header, and each later non-empty
/// region is `difficulty, briefing, .SET, 0xFF`.
fn contest_sets(res: &[u8]) -> Vec<ContestSet<'_>> {
    let regions = res_regions(res).expect("SCENES.RES splits into regions");
    assert_eq!(regions.index, 0x90, "SCENES.RES res_index");
    let scenes: Vec<&[u8]> = regions
        .regions
        .iter()
        .skip(1)
        .copied()
        .filter(|scene| !scene.is_empty())
        .collect();
    assert_eq!(scenes.len(), 32, "SCENES.RES holds 32 contest scenes");
    scenes
        .into_iter()
        .enumerate()
        .map(|(index, scene)| {
            let after_lead = &scene[1..];
            let title = after_lead
                .split(|&byte| byte == 0)
                .next()
                .unwrap_or_default();
            let name = if title.is_empty() {
                format!("scene {}", index + 1)
            } else {
                String::from_utf8_lossy(title).into_owned()
            };
            let briefing_end = after_lead
                .windows(2)
                .position(|pair| pair == [0, 0])
                .expect("a contest scene's briefing ends with two NULs");
            ContestSet {
                name,
                bytes: &scene[briefing_end + 3..scene.len() - 1],
            }
        })
        .collect()
}

/// The first offset at which two byte strings differ, or the shorter length when one is a
/// prefix of the other; `None` when they are equal.
fn first_difference(left: &[u8], right: &[u8]) -> Option<usize> {
    left.iter()
        .zip(right)
        .position(|(a, b)| a != b)
        .or_else(|| (left.len() != right.len()).then_some(left.len().min(right.len())))
}

#[test]
fn every_contest_set_round_trips_through_the_set_reader_and_writer() {
    let Some(root) = data_root() else {
        skip("STUNT_DATA_ROOT is unset");
        return;
    };
    let path = root.join("corpus/stuntisl/RES/SCENES.RES");
    if !path.exists() {
        skip(&format!("{} is missing", path.display()));
        return;
    }
    let res = fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let sets = contest_sets(&res);

    let mut failures = Vec::new();
    for set in &sets {
        let parsed = match SetFile::from_bytes(set.bytes) {
            Ok(parsed) => parsed,
            Err(error) => {
                failures.push(format!("{}: from_bytes failed: {error}", set.name));
                continue;
            }
        };
        let out = match parsed.to_bytes() {
            Ok(out) => out,
            Err(error) => {
                failures.push(format!("{}: to_bytes failed: {error}", set.name));
                continue;
            }
        };
        if let Some(offset) = first_difference(set.bytes, &out) {
            failures.push(format!(
                "{}: first difference at offset 0x{offset:04X} (input {} bytes, output {} bytes)",
                set.name,
                set.bytes.len(),
                out.len()
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {} contest sets do not round-trip:\n{}",
        failures.len(),
        sets.len(),
        failures.join("\n")
    );
}
