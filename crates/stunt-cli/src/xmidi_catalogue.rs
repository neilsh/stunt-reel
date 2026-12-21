//! `stuntreel xmidi-catalogue`: writes one CSV row per XMIDI song of a game folder's
//! `MUSIC1` and `MUSIC2` files (#2752).
//!
//! Rows are keyed by `source` and chunk id, so an id repeated across device copies stays
//! distinct. The event-derived columns and the files' own song names are regenerated from
//! the songs themselves; `key` and `key_r` (a Krumhansl-Schmuckler fit) are never computed,
//! and `corpus_archives` is filled only with `--corpus`. Nothing generated is committed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use clap::{CommandFactory as _, Parser};
use sha2::{Digest as _, Sha256};
use stunt_core::vfs::{all_chunks, res_regions};
use stunt_core::xmidi::{TICKS_PER_SECOND, read_song};

/// The catalogue's header row.
const HEADER: &str = "chunk_id,source,song,bpm,end_ticks,seconds,bars,melodic_channels,drums,notes,key,key_r,corpus_archives";

/// One device copy of the music files, in output order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Variant {
    /// The reference `.XMA` copy.
    Xma,
    /// The `.XMM` copy.
    Xmm,
    /// The `.XMI` copy.
    Xmi,
    /// The `.XMP` copy.
    Xmp,
}

impl Variant {
    /// The file extension (lower case) this variant names.
    fn extension(self) -> &'static str {
        match self {
            Self::Xma => "xma",
            Self::Xmm => "xmm",
            Self::Xmi => "xmi",
            Self::Xmp => "xmp",
        }
    }
}

/// `xmidi-catalogue` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel xmidi-catalogue",
    about = "Write one CSV row per XMIDI song of a game folder's MUSIC1 and MUSIC2: \
             event-derived figures and the file's own song names; key and key_r are never \
             computed",
    long_about = "Write one CSV row per XMIDI song of a game folder's MUSIC1 and MUSIC2: \
             event-derived figures and the file's own song names; key and key_r are never \
             computed.\n\n\
             Columns: bpm is 60,000,000 / tempo_us_per_quarter rounded to the nearest \
             integer; seconds is end_ticks / 120 rounded to one decimal; bars is \
             end_ticks / 120 x BPM / 240 (4/4 at the song's own tempo, from the \
             unrounded seconds and tempo) rounded \
             to two decimals; every rounding is half away from zero. corpus_archives \
             counts distinct --corpus .ALL archives holding the row's chunk id."
)]
struct Args {
    /// The game folder whose `RES` directory holds `MUSIC1` and `MUSIC2` (default:
    /// `stuntisl` in the corpus that `STUNT_CORPUS` names)
    #[arg(long, value_name = "DIR")]
    game: Option<PathBuf>,
    /// Device copies to read, a comma list from `xma,xmm,xmi,xmp` (default: `xma`, the
    /// reference copy); `.ESS` is digital audio (type 2), not XMIDI, and is never read
    #[arg(long, value_name = "LIST")]
    variants: Option<String>,
    /// A corpus root whose `.ALL` archives fill `corpus_archives`, counted distinct by
    /// SHA-256; without it that column is empty
    #[arg(long, value_name = "DIR")]
    corpus: Option<PathBuf>,
    /// Where to write the catalogue (default: stdout); a path under `work/` is refused
    #[arg(long, value_name = "CSV")]
    out: Option<PathBuf>,
}

/// Help text for `stuntreel xmidi-catalogue`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// Runs `stuntreel xmidi-catalogue` with `args` (without the subcommand name).
///
/// # Errors
/// When a requested music file is missing, a song does not read, or `--out` is refused.
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel xmidi-catalogue".to_string()).chain(args);
    let args = Args::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let variants = match &args.variants {
        Some(list) => parse_variants(list)?,
        None => vec![Variant::Xma],
    };
    let game = match args.game {
        Some(dir) => dir,
        None => std::env::var_os("STUNT_CORPUS")
            .map(|corpus| Path::new(&corpus).join("stuntisl"))
            .ok_or("pass --game, or run through `mise run xmidi-catalogue`")?,
    };
    if let Some(out) = &args.out {
        let root = std::env::current_dir().map_err(|e| format!("current dir: {e}"))?;
        refuse_under_work(out, &root)?;
    }
    let (csv, notes) = catalogue(&game, &variants, args.corpus.as_deref())?;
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

/// The variants named by a comma `list`, deduplicated in the order `xma,xmm,xmi,xmp`.
fn parse_variants(list: &str) -> Result<Vec<Variant>, String> {
    let mut wanted = BTreeSet::new();
    for value in list.split(',') {
        let name = value.trim().to_ascii_lowercase();
        let variant = match name.as_str() {
            "xma" => Variant::Xma,
            "xmm" => Variant::Xmm,
            "xmi" => Variant::Xmi,
            "xmp" => Variant::Xmp,
            "ess" => return Err("ess is digital audio (type 2), not XMIDI".to_string()),
            other => return Err(format!("unknown variant {other:?}")),
        };
        wanted.insert(variant);
    }
    Ok(wanted.into_iter().collect())
}

/// `round(n, d)`: `n / d` rounded half away from zero, for `n >= 0` and `d > 0`.
pub(crate) fn round_half(n: u64, d: u64) -> u64 {
    // (2n + d) / (2d); callers keep n far below u64::MAX / 2.
    (2 * n + d) / (2 * d)
}

/// Refuses `out` when it lies inside `root`'s `work/` folder (frozen records).
pub(crate) fn refuse_under_work(out: &Path, root: &Path) -> Result<(), String> {
    let parent = match out.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let parent = fs::canonicalize(&parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    let work = root.join("work");
    if work.exists() {
        let work = fs::canonicalize(&work).map_err(|e| format!("{}: {e}", work.display()))?;
        if parent.starts_with(&work) {
            return Err("--out under work/ is refused: work/ records are frozen".to_string());
        }
    }
    Ok(())
}

/// The `source` name (`MUSIC1.XMA`) for music file number `number` (1 or 2) and `variant`.
fn source_name(number: u8, variant: Variant) -> String {
    format!("MUSIC{number}.{}", variant.extension().to_ascii_uppercase())
}

/// The first of `names` equal to `name` ignoring ASCII case, in sorted order, so names
/// differing only by case resolve deterministically whatever order they were listed in.
fn first_case_insensitive<'a>(names: &[&'a str], name: &str) -> Option<&'a str> {
    names
        .iter()
        .copied()
        .filter(|candidate| candidate.eq_ignore_ascii_case(name))
        .min()
}

/// The entry of `dir` named `name` ignoring ASCII case, when one is there.
pub(crate) fn find_case_insensitive(dir: &Path, name: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let found: Vec<(String, PathBuf)> = entries
        .flatten()
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .collect();
    let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
    let chosen = first_case_insensitive(&names, name)?.to_string();
    found
        .into_iter()
        .find(|(entry_name, _)| *entry_name == chosen)
        .map(|(_, path)| path)
}

/// The path of `MUSIC<number>.<EXT>` under `game`'s `RES` folder, matched ignoring case.
///
/// # Errors
/// `"<path>: not found"` naming the path looked for, when the folder or file is missing.
fn music_file(game: &Path, number: u8, variant: Variant) -> Result<PathBuf, String> {
    let target = source_name(number, variant);
    let res_dir = find_case_insensitive(game, "RES")
        .filter(|path| path.is_dir())
        .unwrap_or_else(|| game.join("RES"));
    match find_case_insensitive(&res_dir, &target).filter(|path| path.is_file()) {
        Some(path) => Ok(path),
        None => Err(format!("{}: not found", res_dir.join(&target).display())),
    }
}

/// The song names in a music file's region 0: NUL-separated, Latin-1, trailing empty
/// pieces (trailing NULs) dropped.
pub(crate) fn name_list(region: Option<&[u8]>) -> Vec<String> {
    let Some(region) = region else {
        return Vec::new();
    };
    let mut names: Vec<String> = region
        .split(|&byte| byte == 0)
        .map(|piece| piece.iter().map(|&byte| char::from(byte)).collect())
        .collect();
    while matches!(names.last(), Some(name) if name.is_empty()) {
        names.pop();
    }
    names
}

/// `field` quoted when it holds a comma, quote or newline.
pub(crate) fn csv_field(field: &str) -> String {
    if field.contains([',', '"', '\n']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Every `.ALL` file under `root` (any case), entries taken in name order and symlinked
/// directories not followed.
pub(crate) fn collect_all_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let read = fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))?;
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in read {
        let entry = entry.map_err(|e| format!("read {}: {e}", dir.display()))?;
        paths.push(entry.path());
    }
    paths.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .cmp(b.file_name().unwrap_or_default())
    });
    for path in paths {
        if path.is_dir() && !path.is_symlink() {
            collect_all_files(&path, out)?;
        } else if path
            .extension()
            .is_some_and(|ext| ext.to_string_lossy().eq_ignore_ascii_case("all"))
        {
            out.push(path);
        }
    }
    Ok(())
}

/// How many distinct archives under `corpus` hold each chunk id, deduplicated by SHA-256;
/// unreadable archives are named in `skipped` and skipped.
fn corpus_counts(corpus: &Path, skipped: &mut Vec<String>) -> Result<BTreeMap<u16, usize>, String> {
    if !corpus.is_dir() {
        return Err(format!("{}: not a directory", corpus.display()));
    }
    let mut files = Vec::new();
    collect_all_files(corpus, &mut files)?;
    let mut seen: BTreeSet<[u8; 32]> = BTreeSet::new();
    let mut counts: BTreeMap<u16, usize> = BTreeMap::new();
    for path in &files {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) => {
                skipped.push(format!("xmidi-catalogue: skipped {}: {e}", path.display()));
                continue;
            }
        };
        if !seen.insert(Sha256::digest(&bytes).into()) {
            continue;
        }
        match all_chunks(&bytes) {
            Ok(chunks) => {
                let ids: BTreeSet<u16> = chunks.iter().map(|&(id, _)| id).collect();
                for id in ids {
                    *counts.entry(id).or_insert(0) += 1;
                }
            }
            Err(e) => skipped.push(format!("xmidi-catalogue: skipped {}: {e}", path.display())),
        }
    }
    Ok(counts)
}

/// The catalogue CSV of the `variants` copies of `game`'s `MUSIC1` and `MUSIC2`, and the
/// stderr lines naming what was left empty and why.
///
/// # Errors
/// A missing music file, a wrong res index, or a song the reader rejects (named by source
/// and chunk id); on error no CSV is produced.
fn catalogue(
    game: &Path,
    variants: &[Variant],
    corpus: Option<&Path>,
) -> Result<(String, Vec<String>), String> {
    let mut notes: Vec<String> = Vec::new();
    let counts = match corpus {
        Some(dir) => corpus_counts(dir, &mut notes)?,
        None => BTreeMap::new(),
    };
    let mut csv = format!("{HEADER}\n");
    let mut nameless: Vec<String> = Vec::new();
    let mut tempoless: Vec<String> = Vec::new();
    for number in [1u8, 2u8] {
        let expected_index = 0xBFu8.wrapping_add(number);
        let mut xma_names: Option<Vec<String>> = None;
        for &variant in variants {
            let path = music_file(game, number, variant)?;
            let source = source_name(number, variant);
            let data = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let split = res_regions(&data).map_err(|e| format!("{}: {e}", path.display()))?;
            if split.index != expected_index {
                return Err(format!(
                    "{}: res index 0x{:02X}, expected 0x{:02X}",
                    path.display(),
                    split.index,
                    expected_index
                ));
            }
            let names = name_list(split.regions.first().copied());
            if variant == Variant::Xma {
                xma_names = Some(names.clone());
            }
            for (k, region) in split.regions.iter().enumerate().skip(1) {
                let low = u8::try_from(k.saturating_add(1))
                    .map_err(|_| format!("{source}: song {k} has no chunk id"))?;
                let id = u16::from_be_bytes([split.index, low]);
                let chunk_id = format!("0x{id:04X}");
                let song = read_song(region).map_err(|e| format!("{source} {chunk_id}: {e}"))?;
                let name = if variant == Variant::Xmi {
                    xma_names
                        .as_ref()
                        .and_then(|xma| xma.get(k))
                        .cloned()
                        .unwrap_or_default()
                } else {
                    names.get(k).cloned().unwrap_or_default()
                };
                if name.is_empty() {
                    nameless.push(format!(
                        "xmidi-catalogue: {source} {chunk_id}: no song name"
                    ));
                }
                let tempo = song
                    .tempo_us_per_quarter()
                    .map(u64::from)
                    .filter(|&us| us > 0);
                let (bpm, bars) = if let Some(us) = tempo {
                    let bpm = round_half(60_000_000, us);
                    // bars x 100 = end x 6e9 / (28_800 x tempo): 120 ticks/s x 240
                    // per bar; reduced, end x 625_000 / (3 x tempo).
                    let end = u64::from(song.end_tick);
                    let hundredths = round_half(end.saturating_mul(625_000), 3 * us);
                    (
                        bpm.to_string(),
                        format!("{}.{:02}", hundredths / 100, hundredths % 100),
                    )
                } else {
                    tempoless.push(format!(
                        "xmidi-catalogue: {source} {chunk_id}: no tempo event (bpm, bars empty)"
                    ));
                    (String::new(), String::new())
                };
                let end = u64::from(song.end_tick);
                let tenths = round_half(end.saturating_mul(10), u64::from(TICKS_PER_SECOND));
                let seconds = format!("{}.{}", tenths / 10, tenths % 10);
                let melodic: BTreeSet<u8> = song
                    .notes
                    .iter()
                    .map(|note| note.channel)
                    .filter(|&channel| channel != 9)
                    .collect();
                let drums = if song.notes.iter().any(|note| note.channel == 9) {
                    "yes"
                } else {
                    "no"
                };
                let archives = match corpus {
                    Some(_) => counts
                        .get(&id)
                        .map_or_else(|| "0".to_string(), ToString::to_string),
                    None => String::new(),
                };
                let fields = [
                    chunk_id,
                    source.clone(),
                    name,
                    bpm,
                    song.end_tick.to_string(),
                    seconds,
                    bars,
                    melodic.len().to_string(),
                    drums.to_string(),
                    song.notes.len().to_string(),
                    String::new(),
                    String::new(),
                    archives,
                ];
                csv.push_str(
                    &fields
                        .iter()
                        .map(|field| csv_field(field))
                        .collect::<Vec<_>>()
                        .join(","),
                );
                csv.push('\n');
            }
        }
    }
    notes.push(
        "xmidi-catalogue: key, key_r: not computed (Krumhansl-Schmuckler fit not ported; see songs.csv)"
            .to_string(),
    );
    if corpus.is_none() {
        notes.push("xmidi-catalogue: corpus_archives: no --corpus".to_string());
    }
    notes.extend(nameless);
    notes.extend(tempoless);
    Ok((csv, notes))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    /// A unique empty directory under the system temp dir, removed on drop.
    struct TempTree(PathBuf);

    impl TempTree {
        /// A fresh tree under a prefix of this module's own.
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "stuntreel_xmidi_catalogue_test_{}_{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }

        /// Creates `rel` (and its parents) holding `contents`; returns its full path.
        fn file(&self, rel: &str, contents: &[u8]) -> PathBuf {
            let path = self.0.join(rel);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("create dirs");
            }
            fs::write(&path, contents).expect("write file");
            path
        }
    }

    impl Drop for TempTree {
        /// Removes the tree.
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    /// An IFF chunk: id, big-endian length, body, and a zero pad byte when the length is odd.
    fn iff(id: [u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + body.len() + (body.len() % 2));
        out.extend_from_slice(&id);
        out.extend_from_slice(&u32::try_from(body.len()).unwrap().to_be_bytes());
        out.extend_from_slice(body);
        if body.len() % 2 == 1 {
            out.push(0);
        }
        out
    }

    /// A type-3 item: `FORM XDIR` with `INFO` count `info_count`, then `CAT XMID` holding
    /// `forms` copies of `FORM XMID` whose chunks are `chunks` (already IFF-framed).
    fn item_from_chunks(chunks: &[u8], info_count: u16, forms: usize) -> Vec<u8> {
        let mut xdir_body = b"XDIR".to_vec();
        xdir_body.extend_from_slice(&iff(*b"INFO", &info_count.to_le_bytes()));
        let mut cat_body = b"XMID".to_vec();
        for _ in 0..forms {
            let mut form_body = b"XMID".to_vec();
            form_body.extend_from_slice(chunks);
            cat_body.extend_from_slice(&iff(*b"FORM", &form_body));
        }
        let mut out = vec![0x03];
        out.extend_from_slice(&iff(*b"FORM", &xdir_body));
        out.extend_from_slice(&iff(*b"CAT ", &cat_body));
        out
    }

    /// A one-song item: `TIMB` (when `timbres` is `Some`, count then pairs) then `EVNT`.
    fn item(events: &[u8], timbres: Option<&[(u8, u8)]>) -> Vec<u8> {
        let mut chunks = Vec::new();
        if let Some(pairs) = timbres {
            let mut body = u16::try_from(pairs.len()).unwrap().to_le_bytes().to_vec();
            for &(patch, bank) in pairs {
                body.push(patch);
                body.push(bank);
            }
            chunks.extend_from_slice(&iff(*b"TIMB", &body));
        }
        chunks.extend_from_slice(&iff(*b"EVNT", events));
        item_from_chunks(&chunks, 1, 1)
    }

    /// A `.RES` file with `res_index` `index` whose item `n` is `items[n - 1]`.
    fn res_file(index: u8, items: &[&[u8]]) -> Vec<u8> {
        let le = |offset: usize| u32::try_from(offset).expect("small").to_le_bytes();
        let mut offset = 4 * (items.len() + 2);
        let count = u8::try_from(items.len()).expect("at most 255 items");
        let mut out = vec![b'R', b'S', index, count];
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

    /// Tempo 120 BPM, a note-on lasting 120 ticks, a 60-tick interval, a drum note, the end.
    const EVENTS_A: [u8; 18] = [
        0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20, 0x90, 0x3C, 0x64, 0x78, 0x3C, 0x99, 0x24, 0x7F, 0x01,
        0xFF, 0x2F, 0x00,
    ];
    /// Tempo 960,000 (62.5 BPM), one note, a 6-tick interval, the end.
    const EVENTS_B: [u8; 14] = [
        0xFF, 0x51, 0x03, 0x0E, 0xA6, 0x00, 0x90, 0x3C, 0x64, 0x01, 0x06, 0xFF, 0x2F, 0x00,
    ];
    /// Tempo 500,000 (120 BPM), one note on channel 1, a 6-tick interval, the end.
    const EVENTS_C: [u8; 14] = [
        0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20, 0x91, 0x3C, 0x64, 0x01, 0x06, 0xFF, 0x2F, 0x00,
    ];
    /// No tempo: one note, a 5-tick interval, the end.
    const EVENTS_D: [u8; 8] = [0x90, 0x3C, 0x64, 0x01, 0x05, 0xFF, 0x2F, 0x00];

    /// A game folder in `t` holding `files` (`RES/MUSIC1.XMA`, ...) of the given bytes.
    fn game(t: &TempTree, files: &[(&str, &[u8])]) -> PathBuf {
        let root = t.0.join("game");
        for (name, bytes) in files {
            let path = root.join("RES").join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("dirs");
            }
            fs::write(&path, bytes).expect("write music file");
        }
        root
    }

    /// The standard synthetic folder: `MUSIC1.XMA` with songs A-D and `MUSIC2.XMA` with A.
    fn standard_game(t: &TempTree) -> PathBuf {
        let a = item(&EVENTS_A, None);
        let b = item(&EVENTS_B, None);
        let c = item(&EVENTS_C, None);
        let d = item(&EVENTS_D, None);
        let music1 = res_file(
            0xC0,
            &[b"Music #1\0Alpha\0Beta\0Gamma\0Delta\0", &a, &b, &c, &d],
        );
        let music2 = res_file(0xC1, &[b"Music #2\0Only\0", &a]);
        game(t, &[("MUSIC1.XMA", &music1), ("MUSIC2.XMA", &music2)])
    }

    #[test]
    fn columns_match_hand_values() {
        let t = TempTree::new();
        let root = standard_game(&t);
        let (csv, _notes) = catalogue(&root, &[Variant::Xma], None).expect("catalogue");
        assert_eq!(
            csv,
            "chunk_id,source,song,bpm,end_ticks,seconds,bars,melodic_channels,drums,notes,key,key_r,corpus_archives\n\
             0xC002,MUSIC1.XMA,Alpha,120,60,0.5,0.25,1,yes,2,,,\n\
             0xC003,MUSIC1.XMA,Beta,63,6,0.1,0.01,1,no,1,,,\n\
             0xC004,MUSIC1.XMA,Gamma,120,6,0.1,0.03,1,no,1,,,\n\
             0xC005,MUSIC1.XMA,Delta,,5,0.0,,1,no,1,,,\n\
             0xC102,MUSIC2.XMA,Only,120,60,0.5,0.25,1,yes,2,,,\n"
        );
    }

    #[test]
    fn two_runs_are_byte_identical() {
        let t = TempTree::new();
        let root = standard_game(&t);
        let first = catalogue(&root, &[Variant::Xma], None).expect("first");
        let second = catalogue(&root, &[Variant::Xma], None).expect("second");
        assert_eq!(first, second);
    }

    #[test]
    fn default_reads_only_xma_and_variants_add_rows_with_distinct_source() {
        let t = TempTree::new();
        let a = item(&EVENTS_A, None);
        let music1_xma = res_file(0xC0, &[b"Music #1\0Alpha\0", &a]);
        let music2_xma = res_file(0xC1, &[b"Music #2\0Only\0", &a]);
        let music1_xmm = res_file(0xC0, &[b"Music #1\0Alpha\0", &a]);
        let music2_xmm = res_file(0xC1, &[b"Music #2\0Only\0", &a]);
        let root = game(
            &t,
            &[
                ("MUSIC1.XMA", &music1_xma),
                ("MUSIC2.XMA", &music2_xma),
                ("MUSIC1.XMM", &music1_xmm),
                ("MUSIC2.XMM", &music2_xmm),
            ],
        );
        let (csv, _notes) = catalogue(&root, &[Variant::Xma], None).expect("default");
        assert!(!csv.contains(".XMM"), "{csv}");
        assert_eq!(csv.lines().count(), 3, "{csv}");
        let variants = parse_variants("xmm,xma").expect("variants");
        assert_eq!(variants, [Variant::Xma, Variant::Xmm]);
        let (csv, _notes) = catalogue(&root, &variants, None).expect("both variants");
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 5, "{csv}");
        assert!(lines[1].starts_with("0xC002,MUSIC1.XMA,"), "{csv}");
        assert!(lines[2].starts_with("0xC002,MUSIC1.XMM,"), "{csv}");
        assert!(lines[3].starts_with("0xC102,MUSIC2.XMA,"), "{csv}");
        assert!(lines[4].starts_with("0xC102,MUSIC2.XMM,"), "{csv}");
    }

    #[test]
    fn res_dir_and_files_match_any_case() {
        let t = TempTree::new();
        let a = item(&EVENTS_A, None);
        let music1 = res_file(0xC0, &[b"Music #1\0Alpha\0", &a]);
        let music2 = res_file(0xC1, &[b"Music #2\0Only\0", &a]);
        let root = t.0.join("game");
        fs::create_dir_all(root.join("res")).expect("dirs");
        fs::write(root.join("res/music1.xma"), &music1).expect("write");
        fs::write(root.join("res/music2.xma"), &music2).expect("write");
        let (csv, _notes) = catalogue(&root, &[Variant::Xma], None).expect("catalogue");
        assert!(csv.contains("MUSIC1.XMA,Alpha"), "{csv}");
        assert!(csv.contains("MUSIC2.XMA,Only"), "{csv}");
    }

    #[test]
    fn case_collision_takes_first_in_sorted_name_order() {
        // Pure over names, so it needs no case-sensitive filesystem: several entries may
        // differ only by case in the list, in any order.
        let names = ["music1.xma", "MUSIC2.XMA", "Music1.Xma", "MUSIC1.XMA"];
        assert_eq!(
            first_case_insensitive(&names, "music1.xma"),
            Some("MUSIC1.XMA")
        );
        assert_eq!(
            first_case_insensitive(&names, "music2.xma"),
            Some("MUSIC2.XMA")
        );
        assert_eq!(first_case_insensitive(&names, "music3.xma"), None);
    }

    #[test]
    fn missing_variant_names_its_path() {
        let t = TempTree::new();
        let root = standard_game(&t);
        let err = catalogue(&root, &[Variant::Xmp], None).expect_err("missing .XMP");
        assert!(err.contains("MUSIC1.XMP"), "{err}");
        assert!(err.contains("not found"), "{err}");
    }

    #[test]
    fn ess_and_unknown_variants_are_refused() {
        let err = parse_variants("ess").expect_err("ess refused");
        assert!(err.contains("ess"), "{err}");
        assert!(err.contains("digital audio"), "{err}");
        let err = parse_variants("xma,zzz").expect_err("unknown refused");
        assert!(err.contains("zzz"), "{err}");
        assert_eq!(parse_variants("XMA,xma").expect("dedup"), [Variant::Xma]);
    }

    /// A folder whose `MUSIC1` has `.XMA` songs A, B and `.XMI` songs A, B, and whose
    /// `MUSIC2` has the same pair, for the `.XMI` name rules.
    fn xmi_game(t: &TempTree) -> PathBuf {
        let a = item(&EVENTS_A, None);
        let b = item(&EVENTS_B, None);
        let music1_xma = res_file(0xC0, &[b"Music #1\0Alpha\0Beta\0", &a, &b]);
        let music2_xma = res_file(0xC1, &[b"Music #2\0Only\0Solo\0", &a, &b]);
        let music1_xmi = res_file(0xC0, &[b"alpha\0beta\0", &a, &b]);
        let music2_xmi = res_file(0xC1, &[b"only\0solo\0", &a, &b]);
        game(
            t,
            &[
                ("MUSIC1.XMA", &music1_xma),
                ("MUSIC2.XMA", &music2_xma),
                ("MUSIC1.XMI", &music1_xmi),
                ("MUSIC2.XMI", &music2_xmi),
            ],
        )
    }

    #[test]
    fn xmi_takes_xma_name_for_the_same_id() {
        let t = TempTree::new();
        let root = xmi_game(&t);
        let (csv, _notes) =
            catalogue(&root, &[Variant::Xma, Variant::Xmi], None).expect("catalogue");
        assert!(csv.contains("0xC002,MUSIC1.XMI,Alpha,"), "{csv}");
        assert!(csv.contains("0xC003,MUSIC1.XMI,Beta,"), "{csv}");
        assert!(csv.contains("0xC102,MUSIC2.XMI,Only,"), "{csv}");
    }

    #[test]
    fn xmi_alone_leaves_song_empty() {
        let t = TempTree::new();
        let root = xmi_game(&t);
        let (csv, notes) = catalogue(&root, &[Variant::Xmi], None).expect("catalogue");
        assert!(csv.contains("0xC002,MUSIC1.XMI,,"), "{csv}");
        assert!(
            notes
                .iter()
                .any(|note| note.contains("MUSIC1.XMI 0xC002: no song name")),
            "{notes:?}"
        );
    }

    #[test]
    fn short_name_list_leaves_song_empty_and_is_reported() {
        let t = TempTree::new();
        let a = item(&EVENTS_A, None);
        let music1 = res_file(0xC0, &[b"Music #1\0", &a]);
        let music2 = res_file(0xC1, &[b"Music #2\0Only\0", &a]);
        let root = game(&t, &[("MUSIC1.XMA", &music1), ("MUSIC2.XMA", &music2)]);
        let (csv, notes) = catalogue(&root, &[Variant::Xma], None).expect("catalogue");
        assert!(csv.contains("0xC002,MUSIC1.XMA,,"), "{csv}");
        assert!(
            notes
                .iter()
                .any(|note| note.contains("MUSIC1.XMA 0xC002: no song name")),
            "{notes:?}"
        );
    }

    #[test]
    fn no_tempo_leaves_bpm_and_bars_empty_and_is_reported() {
        let t = TempTree::new();
        let root = standard_game(&t);
        let (csv, notes) = catalogue(&root, &[Variant::Xma], None).expect("catalogue");
        assert!(csv.contains("0xC005,MUSIC1.XMA,Delta,,5,0.0,,"), "{csv}");
        assert!(
            notes
                .iter()
                .any(|note| note.contains("no tempo event (bpm, bars empty)")),
            "{notes:?}"
        );
    }

    #[test]
    fn key_columns_are_always_empty() {
        let t = TempTree::new();
        let root = standard_game(&t);
        let (csv, notes) = catalogue(&root, &[Variant::Xma], None).expect("catalogue");
        for line in csv.lines().skip(1) {
            assert!(line.ends_with(",,,"), "{line}");
        }
        assert!(
            notes.iter().any(|note| note.contains(
                "key, key_r: not computed (Krumhansl-Schmuckler fit not ported; see songs.csv)"
            )),
            "{notes:?}"
        );
    }

    #[test]
    fn no_corpus_leaves_archives_empty_and_is_reported() {
        let t = TempTree::new();
        let root = standard_game(&t);
        let (_csv, notes) = catalogue(&root, &[Variant::Xma], None).expect("catalogue");
        assert!(
            notes
                .iter()
                .any(|note| note.contains("corpus_archives: no --corpus")),
            "{notes:?}"
        );
    }

    #[test]
    fn corpus_counts_distinct_archives() {
        let t = TempTree::new();
        let root = standard_game(&t);
        let payload: &[u8] = b"song";
        let first = stunt_core::vfs::write_all(&[(0xC002, payload)]).expect("write_all");
        let second =
            stunt_core::vfs::write_all(&[(0xC002, payload), (0xC003, payload)]).expect("write_all");
        t.file("corpus/A.ALL", &first);
        t.file("corpus/sub/b.all", &first);
        t.file("corpus/C.ALL", &second);
        t.file("corpus/BAD.ALL", &[0x01]);
        let (csv, notes) =
            catalogue(&root, &[Variant::Xma], Some(&t.0.join("corpus"))).expect("catalogue");
        assert!(
            csv.contains("0xC002,MUSIC1.XMA,Alpha,120,60,0.5,0.25,1,yes,2,,,2\n"),
            "{csv}"
        );
        assert!(
            csv.contains("0xC003,MUSIC1.XMA,Beta,63,6,0.1,0.01,1,no,1,,,1\n"),
            "{csv}"
        );
        assert!(
            csv.contains("0xC004,MUSIC1.XMA,Gamma,120,6,0.1,0.03,1,no,1,,,0\n"),
            "{csv}"
        );
        assert!(
            notes
                .iter()
                .any(|note| note.contains("skipped") && note.contains("BAD.ALL")),
            "{notes:?}"
        );
        assert!(
            !notes
                .iter()
                .any(|note| note.contains("corpus_archives: no --corpus")),
            "{notes:?}"
        );
    }

    #[test]
    fn malformed_song_names_source_and_id() {
        let t = TempTree::new();
        let a = item(&EVENTS_A, None);
        let bad: &[u8] = &[0x02, 0x00];
        let music1 = res_file(0xC0, &[b"Music #1\0Alpha\0Beta\0", &a, bad]);
        let music2 = res_file(0xC1, &[b"Music #2\0Only\0", &a]);
        let root = game(&t, &[("MUSIC1.XMA", &music1), ("MUSIC2.XMA", &music2)]);
        let err = catalogue(&root, &[Variant::Xma], None).expect_err("malformed");
        assert!(err.contains("MUSIC1.XMA 0xC003"), "{err}");
        assert!(
            err.contains("type byte 2 is not a music (type 3) item"),
            "{err}"
        );
        let out = t.0.join("songs.csv");
        let err = run([
            "--game".to_string(),
            root.to_string_lossy().into_owned(),
            "--out".to_string(),
            out.to_string_lossy().into_owned(),
        ])
        .expect_err("run fails");
        assert!(err.contains("MUSIC1.XMA 0xC003"), "{err}");
        assert!(!out.exists(), "no --out file after a malformed song");
    }

    #[test]
    fn wrong_res_index_is_refused() {
        let t = TempTree::new();
        let a = item(&EVENTS_A, None);
        let music1 = res_file(0xC1, &[b"Music #1\0Alpha\0", &a]);
        let music2 = res_file(0xC1, &[b"Music #2\0Only\0", &a]);
        let root = game(&t, &[("MUSIC1.XMA", &music1), ("MUSIC2.XMA", &music2)]);
        let err = catalogue(&root, &[Variant::Xma], None).expect_err("wrong index");
        assert!(err.contains("res index 0xC1, expected 0xC0"), "{err}");
    }

    #[test]
    fn out_under_work_is_refused() {
        let t = TempTree::new();
        fs::create_dir_all(t.0.join("work")).expect("work dir");
        fs::create_dir_all(t.0.join("other")).expect("other dir");
        let err = refuse_under_work(&t.0.join("work/x.csv"), &t.0).expect_err("under work");
        assert!(err.contains("work/"), "{err}");
        refuse_under_work(&t.0.join("other/x.csv"), &t.0).expect("outside work");
    }
}
