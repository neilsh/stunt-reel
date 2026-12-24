//! `stuntreel film-catalogue`: one CSV row per distinct film under a corpus folder, the web
//! player's film list and hosting manifest (#2413).
//!
//! Films are keyed by the sha256 of their `.FLM` bytes, so a film filed under several names is
//! one row listing every name. A film's `hosting` is `hosted` only when its source is
//! `community`, it reads, binds only stock shapes and loaded in the last sweep; otherwise it
//! names why the film is held.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use clap::{CommandFactory as _, Parser};
use flate2::Compression;
use flate2::write::GzEncoder;
use serde::Deserialize;
use stunt_core::flm::{FilmTimeline, FlmDocument};
use stunt_core::island::PlayerIsland;
use stunt_core::scene::film_prop_count;
use stunt_core::world::{EXPLOSION_SHAPES, SceneryTree, scenery_shape_ids};
use stunt_player::events::{EventKind, film_events};

use crate::film_shapes::shape_counts;
use crate::sound_pages::split_line;

/// The catalogue's header row.
pub(crate) const HEADER: &str = "id,sha256,flm_bytes,gz_bytes,collection,source,hosting,names,alls,ticks,cuts,explosions,titles,props,shapes,custom,wrong_kind,title,author,year";

/// The scenery detail the `props` count is taken at: `PLAYONE`'s own, the classic look's.
const PROPS_DETAIL: u8 = 1;

/// `film-catalogue` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel film-catalogue",
    about = "Write one CSV row per distinct film under a corpus folder: names, archives, length, \
             shapes and whether the web player hosts it"
)]
struct Args {
    /// The folder walked for `.FLM` files (any case), names kept relative to it (default:
    /// `siarchive/Films` in the corpus that `STUNT_CORPUS` names)
    #[arg(long, value_name = "DIR")]
    films: Option<PathBuf>,
    /// Films sorted by hand: `[[film]]` rows of `sha256`, `source` (disney, kit or unknown)
    /// and `note`; any other film is a community film
    #[arg(long, value_name = "TOML", default_value = "data/films/sources.toml")]
    sources: PathBuf,
    /// The stock shape ids, the `id` column of this CSV; any other id is a custom shape
    #[arg(long, value_name = "CSV", default_value = "data/open/shapes.csv")]
    stock: PathBuf,
    /// Open-model verdicts, `id` and `verdict` columns; `wrong-kind` ids fill `wrong_kind`
    #[arg(
        long,
        value_name = "CSV",
        default_value = "work/2026-12/2272_open-model-audit/findings.csv"
    )]
    verdicts: PathBuf,
    /// The load sweep's results, `id` and `status` columns (`ok` or `fails`); a film it lacks
    /// is held as `unswept`
    #[arg(long, value_name = "CSV", default_value = "data/films/loads.csv")]
    loads: PathBuf,
    /// Hand-checked titles, `id` and `title` columns; they win over the films' own credits
    #[arg(long, value_name = "CSV", default_value = "data/films/titles.csv")]
    titles: PathBuf,
    /// Creator initials, year and readme title by `id`, `author`, `year` and `readme_title`
    #[arg(long, value_name = "CSV", default_value = "data/films/creators.csv")]
    creators: PathBuf,
    /// Where to write the catalogue (default: stdout)
    #[arg(long, value_name = "CSV")]
    out: Option<PathBuf>,
    /// The `PLAYONE.EXE` whose island tree the `props` count walks (default: the playone-dist
    /// kit's in the data root)
    #[arg(long, value_name = "PLAYONE.EXE")]
    player: Option<PathBuf>,
}

/// Help text for `stuntreel film-catalogue`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// Runs `stuntreel film-catalogue` with `args` (without the subcommand name).
///
/// # Errors
/// When an input file does not read or parse, or the corpus holds no film.
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel film-catalogue".to_string()).chain(args);
    let args = Args::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let player = args
        .player
        .clone()
        .or_else(crate::island_features::find_kit_player)
        .ok_or("no PLAYONE.EXE for the props count: fetch the kit with `mise run public-assets -- fetch`, or pass --player")?;
    let island = PlayerIsland::from_exe(&read(&player)?)
        .map_err(|e| format!("{}: {e}", player.display()))?;
    let inputs = Inputs {
        sources: read_sources(&args.sources)?,
        stock: csv_cells(&args.stock, ["id"])?
            .iter()
            .map(|[id]| parse_id(id))
            .collect::<Result<_, _>>()?,
        wrong_kind: wrong_kind(&args.verdicts)?,
        loads: if args.loads.exists() {
            read_loads(&args.loads)?
        } else {
            HashMap::new()
        },
        titles: column_map(&args.titles, "id", "title")?,
        creators: creators(&args.creators)?,
        island: Some(IslandTree::new(island.tree)),
    };
    let root = match args.films {
        Some(dir) => dir,
        None => std::env::var_os("STUNT_CORPUS")
            .map(|corpus| Path::new(&corpus).join("siarchive").join("Films"))
            .ok_or("pass --films, or run through `mise run film-catalogue`")?,
    };
    let films = walk(&root)?;
    if films.is_empty() {
        return Err(format!("no .FLM under {}", root.display()));
    }
    let csv = catalogue(&films, &inputs);
    if let Some(path) = &args.out {
        fs::write(path, csv).map_err(|e| format!("write {}: {e}", path.display()))
    } else {
        print!("{csv}");
        Ok(())
    }
}

/// Everything besides the films that decides a row.
#[derive(Debug, Default)]
pub(crate) struct Inputs {
    /// Hand-sorted source by sha256.
    pub(crate) sources: HashMap<String, String>,
    /// The stock shape ids.
    pub(crate) stock: BTreeSet<u16>,
    /// Stock ids whose open model is the wrong kind of thing.
    pub(crate) wrong_kind: BTreeSet<u16>,
    /// The sweep's status by film id.
    pub(crate) loads: HashMap<String, String>,
    /// Hand-checked titles by film id; they win over the credits and the readme.
    pub(crate) titles: HashMap<String, String>,
    /// Creator initials, year and readme title by film id.
    pub(crate) creators: HashMap<String, Creator>,
    /// The island tree the `props` count walks; `None` leaves `props` blank.
    pub(crate) island: Option<IslandTree>,
}

/// Who made a film and when, as its readme or the curator's inventory says.
#[derive(Debug, Clone, Default)]
pub(crate) struct Creator {
    /// Creator initials, never a full name.
    pub(crate) author: String,
    /// Year it was made.
    pub(crate) year: String,
    /// Title its readme gives, the last title to fall back on.
    pub(crate) readme_title: String,
}

/// The island tree the `props` count walks, with every shape id it names.
#[derive(Debug, Clone)]
pub(crate) struct IslandTree {
    /// The tree as `PLAYONE`'s image holds it ([`PlayerIsland::tree`]).
    tree: Vec<u8>,
    /// Every shape id the tree names, all counted as placeable.
    shapes: HashSet<u16>,
}

impl IslandTree {
    /// The tree `tree` (`PLAYONE` image words) and its shape ids.
    pub(crate) fn new(tree: Vec<u8>) -> Self {
        let shapes = scenery_shape_ids(SceneryTree::Image(&tree))
            .shapes
            .into_iter()
            .collect();
        Self { tree, shapes }
    }
}

/// One `.FLM` file found under the corpus.
#[derive(Debug, Clone)]
pub(crate) struct FilmFile {
    /// Its path relative to the corpus, with `/` separators.
    pub(crate) name: String,
    /// Its bytes.
    pub(crate) bytes: Vec<u8>,
    /// Its same-stem `.ALL` beside it: relative path and bytes.
    pub(crate) all: Option<(String, Vec<u8>)>,
}

#[derive(Debug, Deserialize)]
struct SourcesFile {
    film: Vec<SourceRow>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceRow {
    sha256: String,
    source: String,
    #[expect(dead_code, reason = "a note for the reader of the TOML")]
    note: String,
}

fn read_sources(path: &Path) -> Result<HashMap<String, String>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let file: SourcesFile =
        toml::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))?;
    let mut sources = HashMap::new();
    for row in file.film {
        if !matches!(row.source.as_str(), "disney" | "kit" | "unknown") {
            return Err(format!(
                "{}: {} has source {:?}, not disney, kit or unknown",
                path.display(),
                row.sha256,
                row.source
            ));
        }
        if sources.insert(row.sha256.clone(), row.source).is_some() {
            return Err(format!(
                "{}: {} is listed twice",
                path.display(),
                row.sha256
            ));
        }
    }
    Ok(sources)
}

/// The `columns` cells of every row of the CSV at `path`; a row without one is an error,
/// numbered as its line if no line above it is blank.
fn csv_cells<const N: usize>(path: &Path, columns: [&str; N]) -> Result<Vec<[String; N]>, String> {
    csv_rows(path)?
        .into_iter()
        .enumerate()
        .map(|(n, mut row)| {
            let mut cells = [const { String::new() }; N];
            for (cell, column) in cells.iter_mut().zip(columns) {
                *cell = row.remove(column).ok_or_else(|| {
                    format!("{}: row {} has no {column} column", path.display(), n + 2)
                })?;
            }
            Ok(cells)
        })
        .collect()
}

/// Every row of the CSV at `path` as a header-keyed map, quoted fields read whole; a field
/// cannot span lines.
fn csv_rows(path: &Path) -> Result<Vec<HashMap<String, String>>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let split = |line| split_line(line).map_err(|e| format!("{}: {e}", path.display()));
    let mut lines = text.lines();
    let header = split(lines.next().unwrap_or_default())?;
    lines
        .filter(|line| !line.is_empty())
        .map(|line| Ok(header.iter().cloned().zip(split(line)?).collect()))
        .collect()
}

fn parse_id(text: &str) -> Result<u16, String> {
    let hex = text.strip_prefix("0x").unwrap_or(text);
    u16::from_str_radix(hex, 16).map_err(|e| format!("shape id {text:?}: {e}"))
}

fn wrong_kind(path: &Path) -> Result<BTreeSet<u16>, String> {
    csv_cells(path, ["id", "verdict"])?
        .iter()
        .filter(|[_, verdict]| verdict == "wrong-kind")
        .map(|[id, _]| parse_id(id))
        .collect()
}

fn read_loads(path: &Path) -> Result<HashMap<String, String>, String> {
    column_map(path, "id", "status")
}

/// The `value` cell of each row of the CSV at `path`, by its `key` cell.
fn column_map(path: &Path, key: &str, value: &str) -> Result<HashMap<String, String>, String> {
    Ok(csv_cells(path, [key, value])?
        .into_iter()
        .map(|[key, value]| (key, value))
        .collect())
}

fn creators(path: &Path) -> Result<HashMap<String, Creator>, String> {
    Ok(csv_cells(path, ["id", "author", "year", "readme_title"])?
        .into_iter()
        .map(|[id, author, year, readme_title]| {
            let creator = Creator {
                author,
                year,
                readme_title,
            };
            (id, creator)
        })
        .collect())
}

/// Every `.FLM` under `root` (any case), each with its same-stem `.ALL` when one is beside it.
fn walk(root: &Path) -> Result<Vec<FilmFile>, String> {
    let mut films = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        let mut entries: Vec<PathBuf> = fs::read_dir(&dir)
            .map_err(|e| format!("read {}: {e}", dir.display()))?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<Result<_, _>>()
            .map_err(|e| format!("read {}: {e}", dir.display()))?;
        entries.sort();
        for path in &entries {
            if path.is_dir() {
                dirs.push(path.clone());
            } else if has_extension(path, "flm") {
                let all = entries.iter().find(|other| {
                    has_extension(other, "all")
                        && other.file_stem().map(std::ffi::OsStr::to_ascii_lowercase)
                            == path.file_stem().map(std::ffi::OsStr::to_ascii_lowercase)
                });
                films.push(FilmFile {
                    name: relative(root, path),
                    bytes: read(path)?,
                    all: all
                        .map(|all| Ok::<_, String>((relative(root, all), read(all)?)))
                        .transpose()?,
                });
            }
        }
    }
    Ok(films)
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

fn relative(root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    (rel.components())
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))
}

/// A hash's first 16 hex digits, the catalogue's id.
fn short(hash: &str) -> &str {
    hash.get(..16).unwrap_or(hash)
}

/// The size of `bytes` gzipped at the best level.
fn gz_len(bytes: &[u8]) -> usize {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder
        .write_all(bytes)
        .and_then(|()| encoder.finish())
        .map_or(0, |gz| gz.len())
}

/// What the film's bytes say, when they parse.
struct Facts {
    ticks: u32,
    cuts: usize,
    explosions: usize,
    titles: usize,
    /// Props the scenery walk places at [`PROPS_DETAIL`] ([`film_prop_count`]); `None` without
    /// an island tree or slices.
    props: Option<usize>,
    shapes: Vec<u16>,
    /// The first credits line the film draws, as printable text.
    credit: Option<String>,
}

fn facts(bytes: &[u8], island: Option<&IslandTree>) -> Option<Facts> {
    let doc = FlmDocument::from_bytes(bytes).ok()?;
    let timeline = FilmTimeline::from_bytes(bytes).ok()?.within_limit().ok()?;
    let events = film_events(&timeline, |id| EXPLOSION_SHAPES.contains(&id));
    let count = |kind| events.iter().filter(|e| e.kind == kind).count();
    Some(Facts {
        ticks: timeline.total_ticks(),
        cuts: count(EventKind::Cut),
        explosions: count(EventKind::Explosion),
        titles: count(EventKind::Title),
        props: island.and_then(|i| {
            film_prop_count(
                &timeline,
                SceneryTree::Image(&i.tree),
                &i.shapes,
                PROPS_DETAIL,
            )
        }),
        shapes: shape_counts(&doc).into_keys().collect(),
        credit: first_credit(&timeline),
    })
}

/// The first line of the first drawn `0x99` credits: the title, when the film has one.
fn first_credit(timeline: &FilmTimeline) -> Option<String> {
    timeline
        .credits_changes()
        .iter()
        .filter_map(|change| change.lines.as_ref())
        .filter(|lines| lines.is_drawn())
        .map(|lines| printable(&lines.first))
        .find(|text| !text.is_empty())
}

/// The bytes as text, each byte the font cannot draw as a space, runs of spaces collapsed.
fn printable(bytes: &[u8]) -> String {
    let text: String = bytes
        .iter()
        .map(|&b| {
            if (0x20..0x7F).contains(&b) {
                char::from(b)
            } else {
                ' '
            }
        })
        .collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The catalogue CSV of `films`: one row per distinct `.FLM` hash, sorted by id.
pub(crate) fn catalogue(films: &[FilmFile], inputs: &Inputs) -> String {
    let mut by_hash: BTreeMap<String, Vec<&FilmFile>> = BTreeMap::new();
    for film in films {
        by_hash
            .entry(stunt_score::sha256(&film.bytes))
            .or_default()
            .push(film);
    }
    let mut csv = format!("{HEADER}\n");
    for (sha256, mut files) in by_hash {
        files.sort_by(|a, b| a.name.cmp(&b.name));
        csv.push_str(&row(&sha256, &files, inputs));
        csv.push('\n');
    }
    csv
}

fn row(sha256: &str, files: &[&FilmFile], inputs: &Inputs) -> String {
    let id = short(sha256);
    let bytes = files.first().map_or(&[][..], |f| f.bytes.as_slice());
    let collections: BTreeSet<&str> = (files.iter())
        .map(|f| f.name.split('/').next().unwrap_or_default())
        .collect();
    let source = inputs
        .sources
        .get(sha256)
        .map_or("community", String::as_str);
    let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
    let alls: Vec<String> = (files.iter())
        .filter_map(|f| f.all.as_ref())
        .map(|(name, all)| format!("{name}:{}:{}", short(&stunt_score::sha256(all)), all.len()))
        .collect();
    let facts = facts(bytes, inputs.island.as_ref());
    let (stock, custom): (Vec<u16>, Vec<u16>) = (facts.iter())
        .flat_map(|f| f.shapes.iter().copied())
        .partition(|id| inputs.stock.contains(id));
    let wrong: Vec<u16> = (stock.iter().copied())
        .filter(|id| inputs.wrong_kind.contains(id))
        .collect();
    let hosting = hosting(
        source,
        facts.as_ref(),
        custom.len(),
        inputs.loads.get(id).map(String::as_str),
    );
    let ids = |ids: &[u16]| {
        ids.iter()
            .map(|id| format!("0x{id:04X}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let fact = |f: fn(&Facts) -> String| facts.as_ref().map_or_default(f);
    let creator = inputs.creators.get(id);
    let title = title_for(
        id,
        facts.as_ref().and_then(|f| f.credit.as_deref()),
        creator.map_or("", |c| c.readme_title.as_str()),
        &inputs.titles,
    );
    [
        id.to_string(),
        sha256.to_string(),
        bytes.len().to_string(),
        gz_len(bytes).to_string(),
        collections.into_iter().collect::<Vec<_>>().join(";"),
        source.to_string(),
        hosting,
        names.join(";"),
        alls.join(";"),
        fact(|f| f.ticks.to_string()),
        fact(|f| f.cuts.to_string()),
        fact(|f| f.explosions.to_string()),
        fact(|f| f.titles.to_string()),
        facts
            .as_ref()
            .and_then(|f| f.props)
            .map_or_default(|n| n.to_string()),
        ids(&stock),
        custom.len().to_string(),
        ids(&wrong),
        title,
        creator.map_or_default(|c| c.author.clone()),
        creator.map_or_default(|c| c.year.clone()),
    ]
    .iter()
    .map(|field| csv_field(field))
    .collect::<Vec<_>>()
    .join(",")
}

/// The film's title: its hand-checked one, else its first credit, else its readme's. A blank
/// hand-check drops the credit and keeps the readme's title.
fn title_for(
    id: &str,
    credit: Option<&str>,
    readme: &str,
    checked: &HashMap<String, String>,
) -> String {
    match checked.get(id) {
        Some(title) if !title.is_empty() => title.clone(),
        Some(_) => readme.to_string(),
        None => credit.unwrap_or(readme).to_string(),
    }
}

/// Whether the player hosts the film, or the first reason it is held.
fn hosting(source: &str, facts: Option<&Facts>, custom: usize, load: Option<&str>) -> String {
    let held = |why: &str| format!("held:{why}");
    if source != "community" {
        return held(source);
    }
    let Some(facts) = facts else {
        return held("unreadable");
    };
    if facts.shapes.is_empty() {
        return held("no-actors");
    }
    if custom > 0 {
        return held("custom-shapes");
    }
    match load {
        Some("ok") => "hosted".to_string(),
        Some(_) => held("load-fails"),
        None => held("unswept"),
    }
}

/// `field` quoted when it holds a comma, quote or newline.
fn csv_field(field: &str) -> String {
    if field.contains([',', '"', '\n']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

#[cfg(test)]
mod tests {
    use stunt_core::flm::{Create, Op, SIF_DRAW, SIF_EXISTS, Slice};

    use super::*;

    /// A film whose one slice creates `shapes` in slots 1 up (slot 0 is the default view, never
    /// drawn), each at rest at the origin.
    fn film_bytes(shapes: &[u16]) -> Vec<u8> {
        let mut slice = Slice::new(10).unwrap();
        slice
            .ops_mut()
            .push(Op::MaxObj(u8::try_from(shapes.len() + 1).unwrap()));
        for (slot, &shape) in (1u8..).zip(shapes) {
            slice.ops_mut().push(Op::Create(Create {
                slot,
                type_flags: SIF_EXISTS | SIF_DRAW,
                shape_id: Some(shape),
                position: Some([0; 3]),
                rotation: Some([0; 3]),
            }));
        }
        let mut doc = FlmDocument::default();
        *doc.slices_mut() = vec![slice];
        doc.to_bytes().unwrap()
    }

    fn file(name: &str, bytes: &[u8], all: Option<&[u8]>) -> FilmFile {
        FilmFile {
            name: name.to_string(),
            bytes: bytes.to_vec(),
            all: all.map(|a| (name.replace(".FLM", ".ALL"), a.to_vec())),
        }
    }

    fn inputs() -> Inputs {
        Inputs {
            stock: [0x0107, 0x0201, 0x0202].into(),
            wrong_kind: [0x0202].into(),
            ..Inputs::default()
        }
    }

    /// The catalogue's rows as header-keyed maps.
    fn rows(csv: &str) -> Vec<HashMap<&str, &str>> {
        let mut lines = csv.lines();
        let header: Vec<&str> = lines.next().unwrap().split(',').collect();
        lines
            .map(|line| header.iter().copied().zip(line.split(',')).collect())
            .collect()
    }

    #[test]
    fn a_film_under_two_names_is_one_row_listing_both() {
        let bytes = film_bytes(&[0x0201]);
        let films = [
            file("OldPLAY/Vault/A.FLM", &bytes, None),
            file("NewPLAY/Vault/B.FLM", &bytes, Some(b"ALL")),
        ];
        let csv = catalogue(&films, &inputs());
        let rows = rows(&csv);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row["names"], "NewPLAY/Vault/B.FLM;OldPLAY/Vault/A.FLM");
        assert_eq!(row["collection"], "NewPLAY;OldPLAY");
        assert!(row["alls"].starts_with("NewPLAY/Vault/B.ALL:"));
        assert!(row["alls"].ends_with(":3"));
        assert_eq!(row["id"], short(row["sha256"]));
    }

    #[test]
    fn shapes_split_into_stock_and_custom_with_wrong_kinds_listed() {
        let films = [file(
            "F/A.FLM",
            &film_bytes(&[0x0202, 0x0201, 0x4202]),
            None,
        )];
        let csv = catalogue(&films, &inputs());
        let row = &rows(&csv)[0];
        assert_eq!(row["shapes"], "0x0201 0x0202");
        assert_eq!(row["custom"], "1");
        assert_eq!(row["wrong_kind"], "0x0202");
        assert_eq!(row["hosting"], "held:custom-shapes");
    }

    #[test]
    fn a_stock_explosion_counts_as_an_explosion() {
        let films = [file("F/A.FLM", &film_bytes(&[0x0107]), None)];
        let csv = catalogue(&films, &inputs());
        let row = &rows(&csv)[0];
        assert_eq!(row["explosions"], "1");
        assert_eq!(row["ticks"], "10");
    }

    #[test]
    fn only_a_community_stock_film_that_loaded_is_hosted() {
        let bytes = film_bytes(&[0x0201]);
        let id = short(&stunt_score::sha256(&bytes)).to_string();
        let mut inputs = inputs();
        let films = [file("F/A.FLM", &bytes, None)];
        let hosting = |inputs: &Inputs| rows(&catalogue(&films, inputs))[0]["hosting"].to_string();
        assert_eq!(hosting(&inputs), "held:unswept");
        inputs.loads.insert(id.clone(), "fails".to_string());
        assert_eq!(hosting(&inputs), "held:load-fails");
        inputs.loads.insert(id, "ok".to_string());
        assert_eq!(hosting(&inputs), "hosted");
        inputs
            .sources
            .insert(stunt_score::sha256(&bytes), "disney".to_string());
        assert_eq!(hosting(&inputs), "held:disney");
    }

    #[test]
    fn an_unreadable_film_is_held() {
        let films = [file("F/A.FLM", b"NOPE", None)];
        let csv = catalogue(&films, &inputs());
        let row = &rows(&csv)[0];
        assert_eq!(row["hosting"], "held:unreadable");
        assert_eq!(row["ticks"], "");
        assert_eq!(row["props"], "");
    }

    #[test]
    fn props_counts_what_the_island_tree_places_and_is_blank_without_one() {
        let films = [file("F/A.FLM", &film_bytes(&[0x0201]), None)];
        // One SP_LEAF (opcode 10) of shape 0x0201, as PLAYONE's image holds it.
        let mut with_tree = inputs();
        with_tree.island = Some(IslandTree::new(vec![10, 0, 0x01, 0x02]));
        assert_eq!(rows(&catalogue(&films, &with_tree))[0]["props"], "1");
        assert_eq!(rows(&catalogue(&films, &inputs()))[0]["props"], "");
    }

    #[test]
    fn a_hand_checked_title_wins_and_a_blank_one_keeps_the_readme_title() {
        let mut checked = HashMap::new();
        checked.insert("aaaa".to_string(), "Back Stab".to_string());
        checked.insert("bbbb".to_string(), String::new());
        assert_eq!(
            title_for("aaaa", Some("Created by"), "Readme", &checked),
            "Back Stab"
        );
        assert_eq!(
            title_for("bbbb", Some("Created by"), "Readme", &checked),
            "Readme"
        );
        assert_eq!(
            title_for("cccc", Some("THE CHASE"), "Readme", &checked),
            "THE CHASE"
        );
        assert_eq!(title_for("cccc", None, "Readme", &checked), "Readme");
    }

    #[test]
    fn credit_text_drops_what_the_font_cannot_draw() {
        assert_eq!(printable(b"  The\xFF  Chase\x01 "), "The Chase");
    }

    #[test]
    fn walk_pairs_a_same_stem_archive_in_any_case() {
        let dir = std::env::temp_dir().join(format!("film-catalogue-{}", std::process::id()));
        let vault = dir.join("Coll").join("Vault");
        fs::create_dir_all(&vault).unwrap();
        fs::write(vault.join("Real.flm"), film_bytes(&[0x0201])).unwrap();
        fs::write(vault.join("REAL.ALL"), b"x").unwrap();
        fs::write(vault.join("LONE.FLM"), film_bytes(&[0x0202])).unwrap();
        let films = walk(&dir).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        let names: Vec<(&str, Option<&str>)> = (films.iter())
            .map(|f| (f.name.as_str(), f.all.as_ref().map(|a| a.0.as_str())))
            .collect();
        assert_eq!(
            names,
            [
                ("Coll/Vault/LONE.FLM", None),
                ("Coll/Vault/Real.flm", Some("Coll/Vault/REAL.ALL")),
            ]
        );
    }

    /// What `read` makes of a CSV holding `text`, the file's path written as `CSV` in an error.
    fn read_csv<T>(
        name: &str,
        text: &str,
        read: impl FnOnce(&Path) -> Result<T, String>,
    ) -> Result<T, String> {
        let path = std::env::temp_dir().join(format!("{name}-{}.csv", std::process::id()));
        fs::write(&path, text).map_err(|e| e.to_string())?;
        let out = read(&path);
        fs::remove_file(&path).map_err(|e| e.to_string())?;
        out.map_err(|e| e.replace(&path.display().to_string(), "CSV"))
    }

    #[test]
    fn a_row_cut_off_before_the_column_is_an_error() {
        let cells = read_csv("csv-cells", "res,id\nGAME,0x0101\nGAME\n", |p| {
            csv_cells(p, ["id"])
        });
        assert_eq!(cells.unwrap_err(), "CSV: row 3 has no id column");
    }

    #[test]
    fn a_verdict_row_cut_off_is_an_error() {
        let text = "id,group,verdict\n0x0101,actors,wrong-kind\n0x0105,actors\n";
        let ids = read_csv("csv-verdicts", text, wrong_kind);
        assert_eq!(ids.unwrap_err(), "CSV: row 3 has no verdict column");
    }

    #[test]
    fn a_loads_or_titles_row_cut_off_is_an_error_and_a_blank_cell_is_not() {
        let titles = |text| read_csv("csv-titles", text, |p| column_map(p, "id", "title"));
        assert_eq!(
            titles("id,title\naaaa,\n"),
            Ok(HashMap::from([("aaaa".to_string(), String::new())]))
        );
        assert_eq!(
            titles("id,title\naaaa,\nbbbb\n").unwrap_err(),
            "CSV: row 3 has no title column"
        );
        let loads = read_csv(
            "csv-loads",
            "id,commit,status\naaaa,c,ok\nbbbb,c\n",
            read_loads,
        );
        assert_eq!(loads.unwrap_err(), "CSV: row 3 has no status column");
    }

    #[test]
    fn a_creators_row_cut_off_is_an_error_and_a_blank_cell_is_not() {
        let read = |text: String| read_csv("csv-creators", &text, creators);
        let header = "id,author,year,readme_title\n";
        let whole = read(format!("{header}aaaa,L.M.,,\n")).unwrap();
        assert_eq!(whole["aaaa"].readme_title, "");
        let cut = read(format!("{header}aaaa,L.M.,,\nbbbb,T.E.,1992\n"));
        assert_eq!(cut.unwrap_err(), "CSV: row 3 has no readme_title column");
    }

    #[test]
    fn a_quoted_field_with_a_comma_reads_whole() {
        let text = "id,author,year,readme_title\naaaa,L.M.,1992,\"Truck Wars, Part 2\"\n";
        let creators = read_csv("csv-comma-title", text, creators).unwrap();
        assert_eq!(creators["aaaa"].readme_title, "Truck Wars, Part 2");
        let text = "id,shape,verdict\n0x0101,\"a box, open\",wrong-kind\n";
        let ids = read_csv("csv-comma-verdict", text, wrong_kind);
        assert_eq!(ids, Ok(BTreeSet::from([0x0101])));
    }

    #[test]
    fn a_doubled_quote_in_a_quoted_field_reads_as_one() {
        let text = "id,title\naaaa,\"The \"\"Big\"\" One\"\n";
        let titles = read_csv("csv-quotes", text, |p| column_map(p, "id", "title"));
        assert_eq!(titles.unwrap()["aaaa"], "The \"Big\" One");
    }

    #[test]
    fn an_unclosed_quote_is_an_error() {
        let text = "id,title\naaaa,\"Truck Wars\n";
        let titles = read_csv("csv-unclosed", text, |p| column_map(p, "id", "title"));
        assert_eq!(
            titles.unwrap_err(),
            "CSV: unclosed quote in `aaaa,\"Truck Wars`"
        );
    }

    #[test]
    fn a_name_with_a_comma_is_quoted() {
        assert_eq!(csv_field("A,B"), "\"A,B\"");
        assert_eq!(csv_field("WOW#1.FLM"), "WOW#1.FLM");
    }
}
