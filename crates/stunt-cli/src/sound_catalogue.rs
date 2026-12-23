//! `stuntreel sound-catalogue`: one CSV row per effect and dialogue sample of a game folder's
//! `RES` directory, which films cue them, and the corpus chunks that match no shipped item
//! (#2899).
//!
//! Three tables, picked with `--table`: `sounds` (the inventory: names, types, lengths,
//! duration and level figures), `usage` (per film and chunk id, from the films' `0x9C`
//! cues) and `other` (corpus archive chunks in the sound id range that match no shipped
//! item). `--wav-dir` also writes a WAV preview of each decodable sample, for listening
//! locally; it refuses a folder under the current directory (the repository root under `mise run`) unless it is under `build/`. No audio is committed.
//!
//! `--pages` needs no game: it rewrites the catalogue tables of the two research pages from the
//! committed `sounds.csv` and `sound-labels.toml` (`crate::sound_pages`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use clap::{CommandFactory as _, Parser, ValueEnum};
use sha2::{Digest as _, Sha256};
use stunt_core::flm::{FlmDocument, Op};
use stunt_core::sound::{SAMPLE_RATE_HZ, decode_sample};
use stunt_core::vfs::{all_chunks, res_regions};

use crate::xmidi_catalogue::{
    collect_all_files, csv_field, find_case_insensitive, name_list, refuse_under_work, round_half,
};

/// A sound file this catalogue reads: file name, res index, and whether item 0 starts with a
/// title before the names (`DIALOG.RES` lists its lines from the first piece).
const FILES: [(&str, u8, bool); 4] = [
    ("COMMNSND.SMP", 0xC3, true),
    ("SNDFX1.SMP", 0xC4, true),
    ("SNDFX2.SMP", 0xC5, true),
    ("DIALOG.RES", 0xBF, false),
];

/// The extensions of the game's sound and music files, which `other` matches chunks against.
const SOUND_EXTENSIONS: [&str; 7] = ["smp", "zcr", "xma", "xmm", "xmi", "xmp", "ess"];

/// The lowest chunk id `other` looks at: the dialogue file's res index.
const ID_LOW: u16 = 0xBF00;
/// The highest chunk id `other` looks at: the top of the sound partition.
const ID_HIGH: u16 = 0xCFFF;

/// Header of the `sounds` table.
pub(crate) const SOUNDS_HEADER: &str = "chunk_id,file,res_index,item,name,type,bytes,sha256_8,stub,samples,seconds,peak_pct,rms_db,dc,edge_jump,films,cues,loop_cues";
/// Header of the `usage` table.
const USAGE_HEADER: &str = "film,chunk_id,file,name,cues,loop_cues,in_archive";
/// Header of the `other` table.
const OTHER_HEADER: &str = "chunk_id,type,bytes,sha256_8,kind,archives,archive_paths";

/// Which table to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Table {
    /// One row per shipped effect or dialogue item.
    Sounds,
    /// One row per film and chunk id its `0x9C` cues name.
    Usage,
    /// One row per distinct corpus chunk in the sound range that matches no shipped item.
    Other,
}

/// `sound-catalogue` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel sound-catalogue",
    about = "Write the effect and dialogue sample catalogue of a game folder's RES: names, \
             types, lengths, level figures, the films that cue each sample and the corpus \
             chunks that match no shipped item",
    long_about = "Write the effect and dialogue sample catalogue of a game folder's RES \
             (COMMNSND.SMP, SNDFX1.SMP, SNDFX2.SMP, DIALOG.RES).\n\n\
             Tables (--table): sounds, one row per item; usage, one row per film and chunk id \
             its 0x9C cues name (needs --corpus); other, one row per distinct corpus .ALL \
             chunk in 0xBF00-0xCFFF that matches no shipped item (needs --corpus).\n\n\
             Columns of sounds: samples is the decoded length (types 0, 1, 2 and 4) at 13,889 Hz; \
             seconds is samples / 13,889 rounded to 0.01; peak_pct is the largest distance \
             from the 0x80 silence level as a percent of 128; rms_db is the RMS about the \
             sample's own mean in dB below full scale (128 = 0 dB), one decimal; dc is the \
             mean minus 128, rounded; edge_jump is |first - last| sample; sha256_8 is the \
             first four bytes of the item's SHA-256 in hex (equal values are copies); stub \
             marks a 1-byte item. films, cues and loop_cues (cues with arg1 bit 0x80) are filled only \
             with --corpus. seconds and peak_pct round half away from zero, dc is the mean rounded half up minus 128, and rms_db is formatted to one decimal."
)]
struct Args {
    /// The game folder whose `RES` directory holds the sound files (default: `builds/patched`
    /// beside the corpus that `STUNT_CORPUS` names)
    #[arg(long, value_name = "DIR")]
    game: Option<PathBuf>,
    /// A corpus root whose `.FLM` and `.ALL` files fill `films`, `cues`, `usage` and `other`
    #[arg(long, value_name = "DIR")]
    corpus: Option<PathBuf>,
    /// Which table to write
    #[arg(long, value_enum, default_value = "sounds")]
    table: Table,
    /// Where to write the table (default: stdout); a path under `work/` is refused
    #[arg(long, value_name = "CSV")]
    out: Option<PathBuf>,
    /// Also write `<chunk id>.wav` (8-bit mono) for each decodable sample into this folder,
    /// for listening; refused under the current directory (the repository root under `mise run`) unless under `build/`
    #[arg(long, value_name = "DIR")]
    wav_dir: Option<PathBuf>,
    /// With `--wav-dir`, only these chunk ids (comma list, `0xC302`); default every sample
    #[arg(long, value_name = "IDS", requires = "wav_dir")]
    only: Option<String>,
    /// Read no game: rewrite the tables of `research/formats/audio/sound-effects.md` and
    /// `sound-dialogue.md` from `sounds.csv` and `sound-labels.toml` beside them (run from the
    /// repository root)
    #[arg(long, conflicts_with_all = ["game", "corpus", "table", "out", "wav_dir"])]
    pages: bool,
}

/// Help text for `stuntreel sound-catalogue`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// One shipped sound item.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Item {
    /// The file it is in.
    file: &'static str,
    /// The file's res index.
    res_index: u8,
    /// Its item number, 1 for the first sound after the name list.
    number: usize,
    /// Its chunk id, `(res_index << 8) | (item + 1)`.
    chunk_id: u16,
    /// Its name from item 0 (empty for a stub with no name).
    name: String,
    /// Its bytes, the type byte first.
    bytes: Vec<u8>,
}

/// What the catalogue reads out of a game folder.
#[derive(Debug)]
struct Shipped {
    /// The items of the four sound files, in file then item order.
    items: Vec<Item>,
    /// Every chunk id of any sound or music file mapped to the SHA-256 of each copy.
    copies: BTreeMap<u16, BTreeSet<[u8; 32]>>,
    /// Notes for stderr.
    notes: Vec<String>,
}

/// The `RES` directory of `game`, matched ignoring case.
fn res_dir(game: &Path) -> PathBuf {
    find_case_insensitive(game, "RES")
        .filter(|path| path.is_dir())
        .unwrap_or_else(|| game.join("RES"))
}

/// The chunk id of item `item` (1-based) of a file with res index `index`.
fn chunk_id(index: u8, item: usize) -> Result<u16, String> {
    let low = u8::try_from(item.saturating_add(1))
        .map_err(|_| format!("item {item} of res index 0x{index:02X} has no chunk id"))?;
    Ok(u16::from_be_bytes([index, low]))
}

/// Reads the four sound files of `game` and every other sound file's chunk hashes.
///
/// # Errors
/// A missing sound file, a wrong res index or an item without a chunk id.
fn read_shipped(game: &Path) -> Result<Shipped, String> {
    let dir = res_dir(game);
    let mut shipped = Shipped {
        items: Vec::new(),
        copies: BTreeMap::new(),
        notes: Vec::new(),
    };
    for (file, expected, has_title) in FILES {
        let path = find_case_insensitive(&dir, file)
            .filter(|path| path.is_file())
            .ok_or_else(|| format!("{}: not found", dir.join(file).display()))?;
        let data = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let split = res_regions(&data).map_err(|e| format!("{}: {e}", path.display()))?;
        if split.index != expected {
            return Err(format!(
                "{}: res index 0x{:02X}, expected 0x{expected:02X}",
                path.display(),
                split.index
            ));
        }
        let names = name_list(split.regions.first().copied());
        let skip = usize::from(has_title);
        let count = split.regions.len().saturating_sub(1);
        if names.len().saturating_sub(skip) > count {
            shipped.notes.push(format!(
                "sound-catalogue: {file}: {} names for {count} items",
                names.len().saturating_sub(skip)
            ));
        }
        for (item, region) in split.regions.iter().enumerate().skip(1) {
            shipped.items.push(Item {
                file,
                res_index: expected,
                number: item,
                chunk_id: chunk_id(expected, item)?,
                name: names
                    .get(item.saturating_sub(1).saturating_add(skip))
                    .cloned()
                    .unwrap_or_default(),
                bytes: region.to_vec(),
            });
        }
    }
    for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        let name = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().to_ascii_uppercase());
        let ext = path
            .extension()
            .map_or_else(String::new, |e| e.to_string_lossy().to_ascii_lowercase());
        if !(SOUND_EXTENSIONS.contains(&ext.as_str()) || name == "DIALOG.RES") {
            continue;
        }
        let data = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let split = res_regions(&data).map_err(|e| format!("{}: {e}", path.display()))?;
        for (item, region) in split.regions.iter().enumerate().skip(1) {
            shipped
                .copies
                .entry(chunk_id(split.index, item)?)
                .or_default()
                .insert(Sha256::digest(region).into());
        }
    }
    Ok(shipped)
}

/// Level figures of a decoded sample.
#[derive(Debug, Clone, PartialEq)]
struct Levels {
    /// The largest distance from `0x80`, as a percent of 128, rounded.
    peak_pct: u64,
    /// The RMS about the mean in dB below full scale; `None` for a constant sample.
    rms_db: Option<f64>,
    /// The mean minus 128, rounded.
    dc: i64,
    /// `|first - last|`.
    edge_jump: u8,
}

/// The [`Levels`] of `samples`, `None` for an empty slice.
fn levels(samples: &[u8]) -> Option<Levels> {
    let n = samples.len();
    if n == 0 {
        return None;
    }
    let peak = samples
        .iter()
        .map(|&s| i32::from(s).abs_diff(0x80))
        .max()
        .unwrap_or(0);
    let sum: u64 = samples.iter().map(|&s| u64::from(s)).sum();
    let n64 = u64::try_from(n).unwrap_or(u64::MAX);
    // Integer mean in 1/n units keeps `dc` exact: round_half(sum, n) - 128.
    let mean_rounded = i64::try_from(round_half(sum, n64)).unwrap_or(0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "sample sums and counts stay far below 2^52"
    )]
    let mean = sum as f64 / n as f64;
    let square: f64 = samples
        .iter()
        .map(|&s| {
            let d = f64::from(s) - mean;
            d * d
        })
        .sum();
    #[expect(
        clippy::cast_precision_loss,
        reason = "sample counts stay far below 2^52"
    )]
    let rms = (square / n as f64).sqrt();
    let first = samples.first().copied().unwrap_or(0);
    let last = samples.last().copied().unwrap_or(0);
    Some(Levels {
        peak_pct: round_half(u64::from(peak) * 100, 128),
        rms_db: (rms > 0.0).then(|| 20.0 * (rms / 128.0).log10()),
        dc: mean_rounded - 128,
        edge_jump: first.abs_diff(last),
    })
}

/// `n` samples as seconds at the mixer rate, rounded to 0.01, as text.
fn seconds_text(n: usize) -> String {
    let hundredths = round_half(
        u64::try_from(n).unwrap_or(u64::MAX).saturating_mul(100),
        u64::from(SAMPLE_RATE_HZ),
    );
    format!("{}.{:02}", hundredths / 100, hundredths % 100)
}

/// The first four bytes of `bytes`' SHA-256 as hex, which names a copy across files.
fn hash8(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .take(4)
        .flat_map(|byte| [byte >> 4, byte & 0x0F])
        .filter_map(|nibble| char::from_digit(u32::from(nibble), 16))
        .collect()
}

/// `0x%04X` of a chunk id.
fn hex_id(id: u16) -> String {
    format!("0x{id:04X}")
}

/// One film's cues: chunk id to (cues, looping cues), and the chunk ids of its own `.ALL`.
#[derive(Debug, Default)]
struct FilmUse {
    /// The path relative to the corpus root, `/`-separated.
    film: String,
    /// Chunk id to (cues, cues with the loop bit).
    cues: BTreeMap<u16, (u32, u32)>,
    /// The ids of the sound chunks (`0xBF00..=0xCFFF`) its archive holds; `None` without one.
    archive: Option<BTreeSet<u16>>,
}

/// The path of `path` below `root`, `/`-separated.
fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Every file under `dir` with extension `ext` (any case), in sorted path order, symlinked
/// directories not followed.
fn collect_by_extension(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let read = fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))?;
    let mut paths: Vec<PathBuf> = read.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() && !path.is_symlink() {
            collect_by_extension(&path, ext, out)?;
        } else if path
            .extension()
            .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case(ext))
        {
            out.push(path);
        }
    }
    Ok(())
}

/// The sound-id chunks of an archive's bytes.
fn sound_ids(all: &[u8]) -> Result<BTreeSet<u16>, String> {
    Ok(all_chunks(all)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|(id, _)| id)
        .filter(|id| (ID_LOW..=ID_HIGH).contains(id))
        .collect())
}

/// The sound chunk ids of the `.ALL` at `path`.
fn archive_ids(path: &Path) -> Result<BTreeSet<u16>, String> {
    let data = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    sound_ids(&data).map_err(|e| format!("{}: {e}", path.display()))
}

/// Every distinct `.FLM` under `corpus` (by SHA-256, the first name in path order) with its
/// cues and its sibling `.ALL`'s sound chunk ids; unreadable films go to `skipped`.
fn film_uses(corpus: &Path, skipped: &mut Vec<String>) -> Result<Vec<FilmUse>, String> {
    if !corpus.is_dir() {
        return Err(format!("{}: not a directory", corpus.display()));
    }
    let mut films = Vec::new();
    collect_by_extension(corpus, "flm", &mut films)?;
    let mut seen: BTreeSet<[u8; 32]> = BTreeSet::new();
    let mut uses = Vec::new();
    for path in films {
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) => {
                skipped.push(format!("sound-catalogue: skipped {}: {e}", path.display()));
                continue;
            }
        };
        if !seen.insert(Sha256::digest(&bytes).into()) {
            continue;
        }
        let doc = match FlmDocument::from_bytes(&bytes) {
            Ok(doc) => doc,
            Err(e) => {
                skipped.push(format!("sound-catalogue: skipped {}: {e}", path.display()));
                continue;
            }
        };
        let mut cues: BTreeMap<u16, (u32, u32)> = BTreeMap::new();
        for slice in doc.slices() {
            for op in slice.ops() {
                if let Op::Sound { arg1, arg2 } = op {
                    let entry = cues.entry(*arg2).or_insert((0, 0));
                    entry.0 += 1;
                    if arg1 & 0x80 != 0 {
                        entry.1 += 1;
                    }
                }
            }
        }
        let stem = path
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let sibling = path
            .parent()
            .and_then(|dir| find_case_insensitive(dir, &format!("{stem}.ALL")))
            .filter(|all| all.is_file());
        let archive = match sibling.map(|all| archive_ids(&all)) {
            None => None,
            Some(Ok(ids)) => Some(ids),
            Some(Err(e)) => {
                skipped.push(format!("sound-catalogue: skipped archive of {e}"));
                None
            }
        };
        uses.push(FilmUse {
            film: relative(corpus, &path),
            cues,
            archive,
        });
    }
    Ok(uses)
}

/// The `sounds` table.
fn sounds_table(shipped: &Shipped, uses: Option<&[FilmUse]>) -> String {
    let mut csv = format!("{SOUNDS_HEADER}\n");
    for item in &shipped.items {
        let kind = item.bytes.first().copied();
        let decoded = decode_sample(&item.bytes);
        let (samples, seconds, level) = match &decoded {
            Some(pcm) => (
                pcm.samples.len().to_string(),
                seconds_text(pcm.samples.len()),
                levels(&pcm.samples),
            ),
            None => (String::new(), String::new(), None),
        };
        let (films, cues, loops) = match uses {
            Some(uses) => {
                let mut films = 0u32;
                let (mut cues, mut loops) = (0u32, 0u32);
                for film in uses {
                    if let Some(&(c, l)) = film.cues.get(&item.chunk_id) {
                        films += 1;
                        cues += c;
                        loops += l;
                    }
                }
                (films.to_string(), cues.to_string(), loops.to_string())
            }
            None => (String::new(), String::new(), String::new()),
        };
        let fields = [
            hex_id(item.chunk_id),
            item.file.to_string(),
            format!("0x{:02X}", item.res_index),
            item.number.to_string(),
            item.name.clone(),
            kind.map_or_else(String::new, |k| format!("0x{k:02X}")),
            item.bytes.len().to_string(),
            hash8(&item.bytes),
            if item.bytes.len() == 1 { "yes" } else { "no" }.to_string(),
            samples,
            seconds,
            level
                .as_ref()
                .map_or_else(String::new, |l| l.peak_pct.to_string()),
            level
                .as_ref()
                .and_then(|l| l.rms_db)
                .map_or_else(String::new, |db| format!("{db:.1}")),
            level
                .as_ref()
                .map_or_else(String::new, |l| l.dc.to_string()),
            level
                .as_ref()
                .map_or_else(String::new, |l| l.edge_jump.to_string()),
            films,
            cues,
            loops,
        ];
        push_row(&mut csv, &fields);
    }
    csv
}

/// Appends `fields` to `csv` as one row.
fn push_row(csv: &mut String, fields: &[String]) {
    csv.push_str(
        &fields
            .iter()
            .map(|field| csv_field(field))
            .collect::<Vec<_>>()
            .join(","),
    );
    csv.push('\n');
}

/// The `usage` table: one row per film and chunk id, films in path order.
fn usage_table(shipped: &Shipped, uses: &[FilmUse]) -> String {
    let by_id: BTreeMap<u16, &Item> = shipped
        .items
        .iter()
        .map(|item| (item.chunk_id, item))
        .collect();
    let mut csv = format!("{USAGE_HEADER}\n");
    for film in uses {
        for (&id, &(cues, loops)) in &film.cues {
            let item = by_id.get(&id);
            let in_archive = match &film.archive {
                None => "no-archive",
                Some(ids) if ids.contains(&id) => "yes",
                Some(_) => "no",
            };
            let fields = [
                film.film.clone(),
                hex_id(id),
                item.map_or_else(String::new, |i| i.file.to_string()),
                item.map_or_else(String::new, |i| i.name.clone()),
                cues.to_string(),
                loops.to_string(),
                in_archive.to_string(),
            ];
            push_row(&mut csv, &fields);
        }
    }
    csv
}

/// A group of identical corpus chunks.
#[derive(Debug, Default)]
struct OtherGroup {
    /// Whether the id has a shipped item whose bytes differ.
    differs: bool,
    /// The archives holding it, relative paths.
    archives: BTreeSet<String>,
}

/// The `other` table: corpus `.ALL` chunks in the sound range matching no shipped item.
fn other_table(
    shipped: &Shipped,
    corpus: &Path,
    skipped: &mut Vec<String>,
) -> Result<String, String> {
    if !corpus.is_dir() {
        return Err(format!("{}: not a directory", corpus.display()));
    }
    let mut files = Vec::new();
    collect_all_files(corpus, &mut files)?;
    let mut seen: BTreeSet<[u8; 32]> = BTreeSet::new();
    // (id, type, bytes, first 8 hex of sha) -> group
    let mut groups: BTreeMap<(u16, u8, usize, String), OtherGroup> = BTreeMap::new();
    for path in &files {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) => {
                skipped.push(format!("sound-catalogue: skipped {}: {e}", path.display()));
                continue;
            }
        };
        if !seen.insert(Sha256::digest(&bytes).into()) {
            continue;
        }
        let chunks = match all_chunks(&bytes) {
            Ok(chunks) => chunks,
            Err(e) => {
                skipped.push(format!("sound-catalogue: skipped {}: {e}", path.display()));
                continue;
            }
        };
        for (id, chunk) in chunks {
            if !(ID_LOW..=ID_HIGH).contains(&id) {
                continue;
            }
            let digest: [u8; 32] = Sha256::digest(chunk).into();
            let copies = shipped.copies.get(&id);
            if copies.is_some_and(|set| set.contains(&digest)) {
                continue;
            }
            let hash8 = hash8(chunk);
            let kind = chunk.first().copied().unwrap_or(0);
            let group = groups.entry((id, kind, chunk.len(), hash8)).or_default();
            group.differs = copies.is_some();
            group.archives.insert(relative(corpus, path));
        }
    }
    let mut csv = format!("{OTHER_HEADER}\n");
    for ((id, kind, len, hash8), group) in &groups {
        let paths: Vec<&str> = group.archives.iter().map(String::as_str).collect();
        let fields = [
            hex_id(*id),
            format!("0x{kind:02X}"),
            len.to_string(),
            hash8.clone(),
            if group.differs {
                "bytes-differ"
            } else {
                "no-item"
            }
            .to_string(),
            group.archives.len().to_string(),
            paths.join(";"),
        ];
        push_row(&mut csv, &fields);
    }
    Ok(csv)
}

/// An 8-bit unsigned mono WAV of `samples` at `rate` Hz.
fn wav_bytes(samples: &[u8], rate: u32) -> Vec<u8> {
    let data_len = u32::try_from(samples.len()).unwrap_or(u32::MAX);
    let mut out = Vec::with_capacity(44 + samples.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&data_len.saturating_add(36).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes()); // bytes a second: one byte a sample
    out.extend_from_slice(&1u16.to_le_bytes()); // block align
    out.extend_from_slice(&8u16.to_le_bytes()); // bits
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(samples);
    out
}

/// Refuses `dir` when `root` could commit it: inside `root` and not under `root/build`.
/// Compares absolute paths without touching the disk, so a refused folder is never created.
fn refuse_committable(dir: &Path, root: &Path) -> Result<(), String> {
    let dir = std::path::absolute(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let root = std::path::absolute(root).map_err(|e| format!("{}: {e}", root.display()))?;
    if dir.starts_with(&root) && !dir.starts_with(root.join("build")) {
        return Err(format!(
            "--wav-dir {} is under the current directory; use a folder under build/ or outside it",
            dir.display()
        ));
    }
    Ok(())
}

/// Parses `--only`'s comma list of hex chunk ids.
fn parse_ids(list: &str) -> Result<BTreeSet<u16>, String> {
    list.split(',')
        .map(|piece| {
            let piece = piece.trim();
            let digits = piece
                .strip_prefix("0x")
                .or_else(|| piece.strip_prefix("0X"))
                .unwrap_or(piece);
            u16::from_str_radix(digits, 16).map_err(|_| format!("bad chunk id {piece:?}"))
        })
        .collect()
}

/// Writes a WAV for each decodable item of `shipped` (only `only`, when given) into `dir`;
/// returns how many were written.
fn write_wavs(
    shipped: &Shipped,
    dir: &Path,
    only: Option<&BTreeSet<u16>>,
) -> Result<usize, String> {
    let root = std::env::current_dir().map_err(|e| format!("current dir: {e}"))?;
    refuse_committable(dir, &root)?;
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut written = 0;
    for item in &shipped.items {
        if only.is_some_and(|ids| !ids.contains(&item.chunk_id)) {
            continue;
        }
        let Some(pcm) = decode_sample(&item.bytes) else {
            continue;
        };
        let path = dir.join(format!("{:04X}.wav", item.chunk_id));
        fs::write(&path, wav_bytes(&pcm.samples, pcm.rate_hz))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        written += 1;
    }
    Ok(written)
}

/// Runs `stuntreel sound-catalogue` with `args` (without the subcommand name).
///
/// # Errors
/// A missing sound file, a table that needs `--corpus` without it, or a refused output path.
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel sound-catalogue".to_string()).chain(args);
    let args = Args::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    if args.pages {
        let changed = crate::sound_pages::write(Path::new(crate::sound_pages::PAGES_DIR))?;
        eprintln!(
            "sound-catalogue: {}",
            if changed.is_empty() {
                "pages already up to date".to_string()
            } else {
                format!("rewrote {}", changed.join(", "))
            }
        );
        return Ok(());
    }
    let game = match args.game {
        Some(dir) => dir,
        None => std::env::var_os("STUNT_CORPUS")
            .map(|corpus| Path::new(&corpus).join("..").join("builds").join("patched"))
            .ok_or("pass --game, or run through `mise run sound-catalogue`")?,
    };
    if let Some(out) = &args.out {
        let root = std::env::current_dir().map_err(|e| format!("current dir: {e}"))?;
        refuse_under_work(out, &root)?;
    }
    let only = args.only.as_deref().map(parse_ids).transpose()?;
    let mut notes = Vec::new();
    let shipped = read_shipped(&game)?;
    notes.extend(shipped.notes.iter().cloned());
    let uses = match (&args.corpus, args.table) {
        (Some(corpus), _) => Some(film_uses(corpus, &mut notes)?),
        (None, Table::Sounds) => None,
        (None, _) => return Err("this table needs --corpus".to_string()),
    };
    if let Some(uses) = &uses {
        notes.push(format!(
            "sound-catalogue: {} distinct films read, {} with cues, {} with an archive",
            uses.len(),
            uses.iter().filter(|film| !film.cues.is_empty()).count(),
            uses.iter().filter(|film| film.archive.is_some()).count()
        ));
    }
    let csv = match args.table {
        Table::Sounds => sounds_table(&shipped, uses.as_deref()),
        Table::Usage => usage_table(&shipped, uses.as_deref().unwrap_or(&[])),
        Table::Other => {
            let corpus = args.corpus.as_deref().unwrap_or_else(|| Path::new("."));
            other_table(&shipped, corpus, &mut notes)?
        }
    };
    if args.table == Table::Sounds && args.corpus.is_none() {
        notes.push("sound-catalogue: films, cues, loop_cues: no --corpus".to_string());
    }
    if let Some(dir) = &args.wav_dir {
        let written = write_wavs(&shipped, dir, only.as_ref())?;
        notes.push(format!(
            "sound-catalogue: wrote {written} WAV previews to {}",
            dir.display()
        ));
    }
    for note in &notes {
        eprintln!("{note}");
    }
    if let Some(out) = &args.out {
        let mut tmp_os = out.clone().into_os_string();
        tmp_os.push(".tmp");
        let tmp = PathBuf::from(tmp_os);
        fs::write(&tmp, &csv).map_err(|e| format!("write {}: {e}", tmp.display()))?;
        fs::rename(&tmp, out).map_err(|e| format!("write {}: {e}", out.display()))
    } else {
        print!("{csv}");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    /// A unique empty directory under the system temp dir, removed on drop.
    struct TempTree(PathBuf);

    impl TempTree {
        /// A fresh tree.
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "stuntreel_sound_catalogue_test_{}_{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }

        /// Writes `contents` at `rel`.
        fn file(&self, rel: &str, contents: &[u8]) -> PathBuf {
            let path = self.0.join(rel);
            fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
            fs::write(&path, contents).expect("write");
            path
        }
    }

    impl Drop for TempTree {
        /// Removes the tree.
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    /// A `.RES` file with `res_index` `index` whose item `n` is `items[n - 1]`.
    fn res_file(index: u8, items: &[&[u8]]) -> Vec<u8> {
        let le = |offset: usize| u32::try_from(offset).expect("small").to_le_bytes();
        let mut offset = 4 * (items.len() + 2);
        let mut out = vec![
            b'R',
            b'S',
            index,
            u8::try_from(items.len()).expect("at most 255 items"),
        ];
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

    /// A type-0 item of `n` samples ramping from 0x80.
    fn raw(n: u8) -> Vec<u8> {
        let mut out = vec![0x00];
        out.extend((0..n).map(|i| 0x80u8.wrapping_add(i)));
        out
    }

    /// A type-2 item: row 0, then three steps of +1 and the end marker `00 00`.
    const DELTA: [u8; 5] = [0x02, 0x00, 0xAA, 0x00, 0x00];

    /// A game folder with the four sound files and one music file.
    fn game(t: &TempTree) -> PathBuf {
        let a = raw(10);
        let stub = [0x00u8];
        let common = res_file(0xC3, &[b"Common Sounds\0Alpha\0Beta\0", &a, &DELTA]);
        let fx1 = res_file(0xC4, &[b"Sound Effects #1\0\0Gamma\0", &stub, &a]);
        let fx2 = res_file(0xC5, &[b"Sound Effects #2\0Delta\0", &a]);
        let dialog = res_file(0xBF, &[b"Line one, \"quoted\"\0Line two\0", &a, &DELTA]);
        let music = res_file(
            0xC0,
            &[b"Music #1\0Song\0", &[0x03, b'F', b'O', b'R', b'M']],
        );
        t.file("game/RES/COMMNSND.SMP", &common);
        t.file("game/RES/SNDFX1.SMP", &fx1);
        t.file("game/RES/SNDFX2.SMP", &fx2);
        t.file("game/RES/DIALOG.RES", &dialog);
        t.file("game/RES/MUSIC1.XMA", &music);
        t.0.join("game")
    }

    #[test]
    fn inventory_matches_hand_values() {
        let t = TempTree::new();
        let shipped = read_shipped(&game(&t)).expect("read");
        let csv = sounds_table(&shipped, None);
        let mut lines = csv.lines();
        assert_eq!(lines.next(), Some(SOUNDS_HEADER));
        // 10 samples, 0.00072 s -> 0.00; ramp 0x80..0x89: peak 9/128 = 7%, mean 132.5 -> dc 5,
        // standard deviation sqrt(99/12) = 2.87, 20 log10(2.87 / 128) = -33.0.
        assert_eq!(
            lines.next(),
            Some(
                format!(
                    "0xC302,COMMNSND.SMP,0xC3,1,Alpha,0x00,11,{},no,10,0.00,7,-33.0,5,9,,,",
                    hash8(&raw(10))
                )
                .as_str()
            )
        );
        // DELTA: 0xAA, 0xAA -> six +1 steps from 0x80 is three codes after the row byte.
        let beta = lines.next().expect("beta row");
        assert!(
            beta.starts_with("0xC303,COMMNSND.SMP,0xC3,2,Beta,0x02,5,"),
            "{beta}"
        );
        // The stub has no name and no decode.
        let stub = csv
            .lines()
            .find(|l| l.starts_with("0xC402,"))
            .expect("stub row");
        assert_eq!(
            stub,
            format!(
                "0xC402,SNDFX1.SMP,0xC4,1,,0x00,1,{},yes,,,,,,,,,",
                hash8(&[0])
            )
        );
        // DIALOG has no title: its first piece names item 1; commas and quotes are quoted.
        let dialog = csv
            .lines()
            .find(|l| l.starts_with("0xBF02,"))
            .expect("dialog row");
        assert!(
            dialog.starts_with("0xBF02,DIALOG.RES,0xBF,1,\"Line one, \"\"quoted\"\"\","),
            "{dialog}"
        );
    }

    #[test]
    fn music_file_chunks_are_known_copies() {
        let t = TempTree::new();
        let shipped = read_shipped(&game(&t)).expect("read");
        assert!(shipped.copies.contains_key(&0xC002));
        assert!(shipped.copies.contains_key(&0xC302));
    }

    #[test]
    fn seconds_round_half_away_at_the_mixer_rate() {
        assert_eq!(seconds_text(0), "0.00");
        assert_eq!(seconds_text(13_889), "1.00");
        assert_eq!(seconds_text(6_944), "0.50");
        // 69 samples: 0.0049 s -> 0.00; 70: 0.00504 -> 0.01
        assert_eq!(seconds_text(69), "0.00");
        assert_eq!(seconds_text(70), "0.01");
    }

    #[test]
    fn wav_header_is_a_pcm_mono_8_bit_file() {
        let wav = wav_bytes(&[1, 2, 3], 13_889);
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(wav[4..8].try_into().expect("4")), 39);
        assert_eq!(&wav[8..16], b"WAVEfmt ");
        assert_eq!(
            u32::from_le_bytes(wav[24..28].try_into().expect("4")),
            13_889
        );
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(&wav[44..], &[1, 2, 3]);
    }

    #[test]
    fn wav_dir_inside_the_repository_is_refused() {
        let root = std::env::current_dir().expect("cwd");
        let t = TempTree::new();
        // A folder outside the repository passes; the repository root itself does not.
        refuse_committable(&t.0, &root).expect("temp dir is outside");
        let err = refuse_committable(&root, &root).expect_err("root refused");
        assert!(err.contains("under the current directory"), "{err}");
    }

    #[test]
    fn only_ids_parse_and_reject_junk() {
        assert_eq!(
            parse_ids("0xC302, c303").expect("ids"),
            BTreeSet::from([0xC302, 0xC303])
        );
        let err = parse_ids("0xZZ").expect_err("junk id");
        assert!(err.contains("0xZZ"), "{err}");
    }

    /// A film whose slice holds the `(arg1, arg2)` sound cues, as `.FLM` bytes.
    fn film_with_cues(cues: &[(u8, u16)]) -> Vec<u8> {
        let mut doc = FlmDocument::default();
        let mut slice = stunt_core::flm::Slice::new(1).expect("slice");
        for &(arg1, arg2) in cues {
            slice.ops_mut().push(Op::Sound { arg1, arg2 });
        }
        doc.slices_mut().push(slice);
        doc.to_bytes().expect("film bytes")
    }

    /// A corpus with `FILM.FLM` (and a byte-identical copy) beside `film.all`, and `LONE.FLM`
    /// with no archive; returns the corpus root.
    fn corpus(t: &TempTree) -> PathBuf {
        let film = film_with_cues(&[
            (0x80, 0xC302),
            (0x00, 0xC302),
            (0x00, 0xC303),
            (0x00, 0xC3FF),
        ]);
        let lone = film_with_cues(&[(0x00, 0xC302)]);
        let alpha = raw(10);
        let other = raw(12);
        let song = [0x03, b'F', b'O', b'R', b'M'];
        let all = stunt_core::vfs::write_all(&[
            (0xC302, alpha.as_slice()),
            (0xC303, other.as_slice()),
            (0xC0FF, song.as_slice()),
        ])
        .expect("archive");
        t.file("corpus/a/FILM.FLM", &film);
        t.file("corpus/a/film.all", &all);
        t.file("corpus/b/COPY.FLM", &film);
        t.file("corpus/b/LONE.FLM", &lone);
        t.0.join("corpus")
    }

    #[test]
    fn usage_counts_cues_loops_and_archive_membership() {
        let t = TempTree::new();
        let shipped = read_shipped(&game(&t)).expect("read");
        let mut skipped = Vec::new();
        let uses = film_uses(&corpus(&t), &mut skipped).expect("uses");
        assert!(skipped.is_empty(), "{skipped:?}");
        // COPY.FLM is byte-identical to FILM.FLM and counts once.
        assert_eq!(uses.len(), 2, "{uses:?}");
        assert_eq!(
            usage_table(&shipped, &uses),
            "film,chunk_id,file,name,cues,loop_cues,in_archive\n\
             a/FILM.FLM,0xC302,COMMNSND.SMP,Alpha,2,1,yes\n\
             a/FILM.FLM,0xC303,COMMNSND.SMP,Beta,1,0,yes\n\
             a/FILM.FLM,0xC3FF,,,1,0,no\n\
             b/LONE.FLM,0xC302,COMMNSND.SMP,Alpha,1,0,no-archive\n"
        );
        let sounds = sounds_table(&shipped, Some(&uses));
        let alpha = sounds
            .lines()
            .find(|l| l.starts_with("0xC302,"))
            .expect("alpha");
        assert!(alpha.ends_with(",2,3,1"), "{alpha}");
    }

    #[test]
    fn other_lists_unmatched_chunks_only() {
        let t = TempTree::new();
        let shipped = read_shipped(&game(&t)).expect("read");
        let mut skipped = Vec::new();
        let csv = other_table(&shipped, &corpus(&t), &mut skipped).expect("other");
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.first().copied(), Some(OTHER_HEADER));
        // 0xC302 is a shipped copy, so it is absent; 0xC303 differs; 0xC0FF has no item.
        assert_eq!(lines.len(), 3, "{csv}");
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("0xC303,0x00,13,")
                    && l.contains(",bytes-differ,1,a/film.all")),
            "{csv}"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("0xC0FF,0x03,5,") && l.contains(",no-item,1,")),
            "{csv}"
        );
    }

    #[test]
    fn other_lists_every_archive_of_a_group() {
        let t = TempTree::new();
        let shipped = read_shipped(&game(&t)).expect("read");
        // The archives share the 0xC303 bytes but differ by a song chunk, so none is a duplicate.
        let shared = raw(12);
        for n in 0..4u8 {
            let song = [0x03, n];
            let all = stunt_core::vfs::write_all(&[
                (0xC303, shared.as_slice()),
                (0xC0FF, song.as_slice()),
            ])
            .expect("archive");
            t.file(&format!("corpus/d{n}/x.all"), &all);
        }
        let mut skipped = Vec::new();
        let csv = other_table(&shipped, &t.0.join("corpus"), &mut skipped).expect("other");
        let line = csv
            .lines()
            .find(|l| l.starts_with("0xC303,"))
            .expect("0xC303 group");
        assert!(line.contains(",bytes-differ,4,"), "{line}");
        for n in 0..4 {
            assert!(line.contains(&format!("d{n}/x.all")), "{line}");
        }
    }

    #[test]
    fn tables_need_a_corpus_and_two_runs_agree() {
        let t = TempTree::new();
        let root = game(&t);
        let args = |extra: &[&str]| {
            let mut v = vec!["--game".to_string(), root.display().to_string()];
            v.extend(extra.iter().map(ToString::to_string));
            v
        };
        let err = run(args(&["--table", "usage"])).expect_err("usage needs corpus");
        assert!(err.contains("--corpus"), "{err}");
        let shipped = read_shipped(&root).expect("read");
        assert_eq!(sounds_table(&shipped, None), sounds_table(&shipped, None));
    }
}
