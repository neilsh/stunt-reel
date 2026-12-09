//! The `map-contacts` documents and their CSV mirrors.
//!
//! Every metre and pixel figure is rounded to two decimals before it is written. Ids are
//! `0xNNNN`; no shape name, vertex or polygon reaches either format.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::Serialize;

use super::agreement::Score;
use super::geometry::{FLAT_M, GROUND_RUN_MIN_M, GroundRun, Kind, Target, TickHit, round2};
use super::recall::Recall;

/// The document schema version; bump on any change a reader must know.
pub(crate) const SCHEMA: u32 = 1;

/// The thresholds written into `contacts.json`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub(crate) struct Constants {
    /// [`super::geometry::TOUCH_M`].
    pub(crate) touch_m: f32,
    /// [`super::geometry::NEAR_M`].
    pub(crate) near_m: f32,
    /// [`super::geometry::GROUND_M`].
    pub(crate) ground_m: f32,
    /// [`super::geometry::GROUND_RUN_MIN_M`].
    pub(crate) ground_run_min_m: f32,
    /// [`super::geometry::FRAMED_MIN_PX`].
    pub(crate) framed_min_px: f32,
}

impl Default for Constants {
    fn default() -> Self {
        Self {
            touch_m: super::geometry::TOUCH_M,
            near_m: super::geometry::NEAR_M,
            ground_m: super::geometry::GROUND_M,
            ground_run_min_m: GROUND_RUN_MIN_M,
            framed_min_px: super::geometry::FRAMED_MIN_PX,
        }
    }
}

/// What the island build counted and hashed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct WorldReport {
    /// Records in the full world's placement list.
    pub(crate) records: usize,
    /// Records that became targets.
    pub(crate) targets: usize,
    /// Records dropped as stand-ins.
    pub(crate) skipped_stand_in: usize,
    /// Records dropped because their shape runs `OP_TAP`.
    pub(crate) skipped_tap: usize,
    /// Records dropped because their shape had no extent.
    pub(crate) skipped_no_extent: usize,
    /// SHA-256 of each scenery file that was found, by canonical name.
    pub(crate) sidata_sha256: BTreeMap<String, String>,
    /// SHA-256 of each `RES` file, by file name.
    pub(crate) res_sha256: BTreeMap<String, String>,
}

/// One placement that some film touched, passed near or framed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct PlacementDoc {
    /// Index into the full world's placement records.
    pub(crate) placement: u32,
    /// Shape id as `0xNNNN`.
    pub(crate) shape: String,
    /// The `SCENERY.scn` node that places it.
    pub(crate) node: u32,
    /// Position in `[I1]` metres.
    pub(crate) position: [f32; 3],
    /// Extent-box size in metres.
    pub(crate) size: [f32; 3],
    /// Whether the vertical size is under [`FLAT_M`].
    pub(crate) flat: bool,
    /// Number of solid boxes.
    pub(crate) solids: usize,
    /// Number of code-8 top collision boxes.
    pub(crate) tops: u32,
    /// `contact`, `near` or `framed`.
    pub(crate) tier: &'static str,
    /// Films with a solid contact.
    pub(crate) films_solid: u32,
    /// Films with a box contact.
    pub(crate) films_box: u32,
    /// Films that passed near.
    pub(crate) films_near: u32,
    /// Films that framed it.
    pub(crate) films_framed: u32,
    /// Solid-contact ticks over every film.
    pub(crate) solid_ticks: u64,
    /// Box-contact ticks over every film.
    pub(crate) box_ticks: u64,
    /// Near ticks over every film.
    pub(crate) near_ticks: u64,
    /// Framed ticks over every film.
    pub(crate) framed_ticks: u64,
    /// Largest pixel size over every film.
    pub(crate) peak_px: f32,
}

/// One target's row in one film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct FilmPlacementDoc {
    /// Index into the full world's placement records.
    pub(crate) placement: u32,
    /// Solid-contact ticks.
    pub(crate) solid_ticks: u64,
    /// Box-contact ticks.
    pub(crate) box_ticks: u64,
    /// Near ticks.
    pub(crate) near_ticks: u64,
    /// First tick with a solid or box contact.
    pub(crate) first_contact_tick: Option<u32>,
    /// Last tick with a solid or box contact.
    pub(crate) last_contact_tick: Option<u32>,
    /// Least extent-box gap seen.
    pub(crate) min_gap_m: Option<f32>,
    /// Actor slots that touched or passed near it.
    pub(crate) slots: Vec<u32>,
    /// Whether the camera touched or passed near it.
    pub(crate) camera: bool,
    /// Framed ticks.
    pub(crate) framed_ticks: u64,
    /// Largest pixel size seen.
    pub(crate) peak_px: f32,
    /// First framed tick.
    pub(crate) first_framed_tick: Option<u32>,
    /// Last framed tick.
    pub(crate) last_framed_tick: Option<u32>,
}

/// One ground run in one film.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct GroundDoc {
    /// The actor slot; `null` for the camera.
    pub(crate) slot: Option<u32>,
    /// First tick of the run.
    pub(crate) first_tick: u32,
    /// Last tick of the run.
    pub(crate) last_tick: u32,
    /// Horizontal distance travelled.
    pub(crate) path_m: f32,
    /// Origin at the first tick.
    pub(crate) start: [f32; 3],
    /// Origin at the last tick.
    pub(crate) end: [f32; 3],
    /// Least ground height.
    pub(crate) ground_min_m: f32,
    /// Greatest ground height.
    pub(crate) ground_max_m: f32,
    /// Ticks whose origin was over the map.
    pub(crate) on_map_ticks: u64,
}

/// One film's entry.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct FilmDoc {
    /// The film's file name.
    pub(crate) name: String,
    /// The path as given on the command line.
    pub(crate) path: String,
    /// SHA-256 of its bytes; empty when it could not be read.
    pub(crate) sha256: String,
    /// Its authored ticks; zero when it could not be read or built.
    pub(crate) ticks: u32,
    /// Why it could not be read or built.
    pub(crate) error: Option<String>,
    /// Packed actor ticks that had no drawable shape extent.
    pub(crate) point_ticks: u64,
    /// `contact`, `ground`, `framed`, `free`, or `null` for an error.
    pub(crate) depends: Option<&'static str>,
    /// Its placement rows.
    pub(crate) placements: Vec<FilmPlacementDoc>,
    /// Contact recall against each `--open-models`, in order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) recall: Vec<Recall>,
    /// The open-model score under `--score-open-models`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) score: Option<Score>,
    /// Its ground runs.
    pub(crate) ground: Vec<GroundDoc>,
}

/// The whole `contacts.json`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Document {
    /// [`SCHEMA`].
    pub(crate) schema: u32,
    /// The commit the run recorded.
    pub(crate) commit: Option<String>,
    /// The thresholds.
    pub(crate) constants: Constants,
    /// What the island build counted and hashed.
    pub(crate) world: WorldReport,
    /// Every target some film touched, passed near or framed.
    pub(crate) placements: Vec<PlacementDoc>,
    /// The films, in the order given.
    pub(crate) films: Vec<FilmDoc>,
}

/// The accumulating row for one placement in one film.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FilmRow {
    /// The target index this row belongs to.
    pub(crate) placement: u32,
    /// Solid-contact ticks.
    pub(crate) solid_ticks: u64,
    /// Box-contact ticks.
    pub(crate) box_ticks: u64,
    /// Near ticks.
    pub(crate) near_ticks: u64,
    /// First tick with a solid or box contact.
    pub(crate) first_contact_tick: Option<u32>,
    /// Last tick with a solid or box contact.
    pub(crate) last_contact_tick: Option<u32>,
    /// Least extent-box gap seen.
    pub(crate) min_gap_m: Option<f32>,
    /// Actor slots that touched or passed near it.
    pub(crate) slots: BTreeSet<u32>,
    /// Whether the camera touched or passed near it.
    pub(crate) camera: bool,
    /// Framed ticks.
    pub(crate) framed_ticks: u64,
    /// Largest pixel size seen.
    pub(crate) peak_px: f32,
    /// First framed tick.
    pub(crate) first_framed_tick: Option<u32>,
    /// Last framed tick.
    pub(crate) last_framed_tick: Option<u32>,
}

impl FilmRow {
    /// A row for `placement` with no contact or framing yet.
    pub(crate) fn new(placement: u32) -> Self {
        Self {
            placement,
            solid_ticks: 0,
            box_ticks: 0,
            near_ticks: 0,
            first_contact_tick: None,
            last_contact_tick: None,
            min_gap_m: None,
            slots: BTreeSet::new(),
            camera: false,
            framed_ticks: 0,
            peak_px: 0.0,
            first_framed_tick: None,
            last_framed_tick: None,
        }
    }

    /// Folds one tick's strongest contact into the row.
    pub(crate) fn record_hit(&mut self, tick: u32, hit: &TickHit) {
        let Some(kind) = hit.kind else {
            return;
        };
        match kind {
            Kind::Solid => self.solid_ticks = self.solid_ticks.saturating_add(1),
            Kind::Box => self.box_ticks = self.box_ticks.saturating_add(1),
            Kind::Near => self.near_ticks = self.near_ticks.saturating_add(1),
        }
        if kind != Kind::Near {
            self.first_contact_tick.get_or_insert(tick);
            self.last_contact_tick = Some(tick);
        }
        self.min_gap_m = Some(self.min_gap_m.map_or(hit.gap, |gap| gap.min(hit.gap)));
        self.slots.extend(hit.slots.iter().copied());
        self.camera |= hit.camera;
    }

    /// Folds the film's framing pass for this placement into the row.
    pub(crate) fn merge_frame(&mut self, state: &super::geometry::FrameState) {
        self.framed_ticks = self.framed_ticks.saturating_add(state.framed_ticks);
        self.peak_px = self.peak_px.max(state.peak_px);
        self.first_framed_tick = min_tick(self.first_framed_tick, state.first_framed_tick);
        self.last_framed_tick = max_tick(self.last_framed_tick, state.last_framed_tick);
    }

    /// Ticks with a solid or box contact.
    pub(crate) fn contact_ticks(&self) -> u64 {
        self.solid_ticks.saturating_add(self.box_ticks)
    }

    /// Whether the film gets a row for this placement at all.
    pub(crate) fn is_written(&self) -> bool {
        self.contact_ticks() > 0 || self.near_ticks > 0 || self.framed_ticks > 0
    }
}

/// What one film contributed to the document.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FilmResult {
    /// The film's file name.
    pub(crate) name: String,
    /// The path as given.
    pub(crate) path: String,
    /// SHA-256 of its bytes; empty when unreadable.
    pub(crate) sha256: String,
    /// Its authored ticks.
    pub(crate) ticks: u32,
    /// Why it could not be read or built.
    pub(crate) error: Option<String>,
    /// Packed actor ticks with no shape extent.
    pub(crate) point_ticks: u64,
    /// Rows by target index.
    pub(crate) rows: BTreeMap<u32, FilmRow>,
    /// Ground runs.
    pub(crate) ground: Vec<GroundRun>,
    /// Contact recall against each `--open-models`, in order.
    pub(crate) recall: Vec<Recall>,
    /// The open-model score under `--score-open-models`.
    pub(crate) score: Option<Score>,
}

impl FilmResult {
    /// A result for a film that could not be read or built.
    pub(crate) fn failed(name: String, path: String, sha256: String, error: String) -> Self {
        Self {
            name,
            path,
            sha256,
            ticks: 0,
            error: Some(error),
            point_ticks: 0,
            rows: BTreeMap::new(),
            ground: Vec::new(),
            recall: Vec::new(),
            score: None,
        }
    }
}

/// The strongest contact tier of a placement.
pub(crate) fn tier(films_solid: u32, films_box: u32, films_near: u32) -> &'static str {
    if films_solid.saturating_add(films_box) > 0 {
        "contact"
    } else if films_near > 0 {
        "near"
    } else {
        "framed"
    }
}

/// What a film depends on: contact, a long ground run, framing, or nothing.
pub(crate) fn depends<'a>(
    rows: impl IntoIterator<Item = &'a FilmRow>,
    ground: &[GroundRun],
) -> &'static str {
    let mut framed = false;
    let mut contact = false;
    for row in rows {
        contact |= row.contact_ticks() > 0;
        framed |= row.framed_ticks > 0;
    }
    if contact {
        "contact"
    } else if ground.iter().any(|run| run.path_m >= GROUND_RUN_MIN_M) {
        "ground"
    } else if framed {
        "framed"
    } else {
        "free"
    }
}

/// One placement's totals over every film.
#[derive(Debug, Clone, Copy, Default)]
struct Aggregate {
    films_solid: u32,
    films_box: u32,
    films_near: u32,
    films_framed: u32,
    solid_ticks: u64,
    box_ticks: u64,
    near_ticks: u64,
    framed_ticks: u64,
    peak_px: f32,
}

/// Joins the island's targets with every film's pass.
pub(crate) fn assemble(
    targets: &[Target],
    films: Vec<FilmResult>,
    world: WorldReport,
    commit: Option<String>,
) -> Document {
    let mut totals: BTreeMap<u32, Aggregate> = BTreeMap::new();
    let mut entries = Vec::with_capacity(films.len());
    for film in films {
        if film.error.is_none() {
            for (&index, row) in &film.rows {
                let aggregate = totals.entry(index).or_default();
                aggregate.solid_ticks = aggregate.solid_ticks.saturating_add(row.solid_ticks);
                aggregate.box_ticks = aggregate.box_ticks.saturating_add(row.box_ticks);
                aggregate.near_ticks = aggregate.near_ticks.saturating_add(row.near_ticks);
                aggregate.framed_ticks = aggregate.framed_ticks.saturating_add(row.framed_ticks);
                aggregate.peak_px = aggregate.peak_px.max(row.peak_px);
                if row.solid_ticks > 0 {
                    aggregate.films_solid = aggregate.films_solid.saturating_add(1);
                }
                if row.box_ticks > 0 {
                    aggregate.films_box = aggregate.films_box.saturating_add(1);
                }
                if row.near_ticks > 0 {
                    aggregate.films_near = aggregate.films_near.saturating_add(1);
                }
                if row.framed_ticks > 0 {
                    aggregate.films_framed = aggregate.films_framed.saturating_add(1);
                }
            }
        }
        entries.push(film);
    }

    let mut placements: Vec<PlacementDoc> = totals
        .into_iter()
        .filter_map(|(index, total)| {
            let target = usize::try_from(index).ok().and_then(|i| targets.get(i));
            let target = target?;
            let size = target.extent.size();
            Some(PlacementDoc {
                placement: target.placement,
                shape: format!("0x{:04X}", target.shape),
                node: target.node,
                position: target.position.map(round2),
                size: size.map(round2),
                flat: size.get(1).is_some_and(|&height| height < FLAT_M),
                solids: target.solids.len(),
                tops: target.tops,
                tier: tier(total.films_solid, total.films_box, total.films_near),
                films_solid: total.films_solid,
                films_box: total.films_box,
                films_near: total.films_near,
                films_framed: total.films_framed,
                solid_ticks: total.solid_ticks,
                box_ticks: total.box_ticks,
                near_ticks: total.near_ticks,
                framed_ticks: total.framed_ticks,
                peak_px: round2(total.peak_px),
            })
        })
        .collect();
    placements.sort_by_key(|row| row.placement);

    let films = entries
        .into_iter()
        .map(|film| film_doc(film, targets))
        .collect();

    Document {
        schema: SCHEMA,
        commit,
        constants: Constants::default(),
        world,
        placements,
        films,
    }
}

/// Converts one film's accumulated result.
fn film_doc(film: FilmResult, targets: &[Target]) -> FilmDoc {
    let FilmResult {
        name,
        path,
        sha256,
        ticks,
        error,
        point_ticks,
        rows,
        ground,
        recall,
        score,
    } = film;
    if let Some(error) = error {
        return FilmDoc {
            name,
            path,
            sha256,
            ticks,
            error: Some(error),
            point_ticks,
            depends: None,
            placements: Vec::new(),
            recall: Vec::new(),
            score: None,
            ground: Vec::new(),
        };
    }
    let depends = depends(rows.values(), &ground);
    let mut placements: Vec<FilmPlacementDoc> = rows
        .into_iter()
        .filter_map(|(index, row)| {
            let target = usize::try_from(index).ok().and_then(|i| targets.get(i))?;
            Some(FilmPlacementDoc {
                placement: target.placement,
                solid_ticks: row.solid_ticks,
                box_ticks: row.box_ticks,
                near_ticks: row.near_ticks,
                first_contact_tick: row.first_contact_tick,
                last_contact_tick: row.last_contact_tick,
                min_gap_m: row.min_gap_m.map(round2),
                slots: row.slots.into_iter().collect(),
                camera: row.camera,
                framed_ticks: row.framed_ticks,
                peak_px: round2(row.peak_px),
                first_framed_tick: row.first_framed_tick,
                last_framed_tick: row.last_framed_tick,
            })
        })
        .collect();
    placements.sort_by_key(|row| row.placement);
    let mut ground: Vec<GroundDoc> = ground.iter().map(ground_doc).collect();
    ground.sort_by_key(|run| (run.slot, run.first_tick));
    FilmDoc {
        name,
        path,
        sha256,
        ticks,
        error: None,
        point_ticks,
        depends: Some(depends),
        placements,
        recall,
        score,
        ground,
    }
}

/// Converts one ground run, rounding its figures.
fn ground_doc(run: &GroundRun) -> GroundDoc {
    GroundDoc {
        slot: run.slot,
        first_tick: run.first_tick,
        last_tick: run.last_tick,
        path_m: round2(run.path_m),
        start: run.start.map(round2),
        end: run.end.map(round2),
        ground_min_m: round2(run.ground_min_m),
        ground_max_m: round2(run.ground_max_m),
        on_map_ticks: run.on_map_ticks,
    }
}

/// The least of two optional ticks.
fn min_tick(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// The greatest of two optional ticks.
fn max_tick(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    }
}

/// `placements.csv`: the top-level placement rows.
pub(crate) fn placements_csv(document: &Document) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "placement,shape,node,position_x,position_y,position_z,size_x,size_y,size_z,flat,solids,tops,tier,films_solid,films_box,films_near,films_framed,solid_ticks,box_ticks,near_ticks,framed_ticks,peak_px"
    );
    for row in &document.placements {
        let [position_x, position_y, position_z] = row.position;
        let [size_x, size_y, size_z] = row.size;
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            row.placement,
            row.shape,
            row.node,
            metres(position_x),
            metres(position_y),
            metres(position_z),
            metres(size_x),
            metres(size_y),
            metres(size_z),
            row.flat,
            row.solids,
            row.tops,
            row.tier,
            row.films_solid,
            row.films_box,
            row.films_near,
            row.films_framed,
            row.solid_ticks,
            row.box_ticks,
            row.near_ticks,
            row.framed_ticks,
            metres(row.peak_px),
        );
    }
    out
}

/// `contacts.csv`: one line per film placement row.
pub(crate) fn contacts_csv(document: &Document) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "film,sha256,placement,solid_ticks,box_ticks,near_ticks,first_contact_tick,last_contact_tick,min_gap_m,slots,camera,framed_ticks,peak_px,first_framed_tick,last_framed_tick"
    );
    for film in &document.films {
        for row in &film.placements {
            let slots = row
                .slots
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(";");
            let _ = writeln!(
                out,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                quote(&film.name),
                film.sha256,
                row.placement,
                row.solid_ticks,
                row.box_ticks,
                row.near_ticks,
                optional_tick(row.first_contact_tick),
                optional_tick(row.last_contact_tick),
                optional_metres(row.min_gap_m),
                slots,
                row.camera,
                row.framed_ticks,
                metres(row.peak_px),
                optional_tick(row.first_framed_tick),
                optional_tick(row.last_framed_tick),
            );
        }
    }
    out
}

/// `ground.csv`: one line per ground run.
pub(crate) fn ground_csv(document: &Document) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "film,sha256,slot,first_tick,last_tick,path_m,start_x,start_y,start_z,end_x,end_y,end_z,ground_min_m,ground_max_m,on_map_ticks"
    );
    for film in &document.films {
        for run in &film.ground {
            let [start_x, start_y, start_z] = run.start;
            let [end_x, end_y, end_z] = run.end;
            let _ = writeln!(
                out,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                quote(&film.name),
                film.sha256,
                run.slot.map_or_else(String::new, |slot| slot.to_string()),
                run.first_tick,
                run.last_tick,
                metres(run.path_m),
                metres(start_x),
                metres(start_y),
                metres(start_z),
                metres(end_x),
                metres(end_y),
                metres(end_z),
                metres(run.ground_min_m),
                metres(run.ground_max_m),
                run.on_map_ticks,
            );
        }
    }
    out
}

/// `films.csv`: one line per film.
pub(crate) fn films_csv(document: &Document) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "film,sha256,ticks,error,depends,point_ticks,contact_placements,near_placements,framed_placements,ground_runs,ground_path_m"
    );
    for film in &document.films {
        let contact = film
            .placements
            .iter()
            .filter(|row| row.solid_ticks.saturating_add(row.box_ticks) > 0)
            .count();
        let near = film
            .placements
            .iter()
            .filter(|row| row.near_ticks > 0)
            .count();
        let framed = film
            .placements
            .iter()
            .filter(|row| row.framed_ticks > 0)
            .count();
        let path: f32 = film.ground.iter().map(|run| run.path_m).sum::<f32>() + 0.0;
        let error = film.error.as_deref().map_or_else(String::new, quote);
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{},{}",
            quote(&film.name),
            film.sha256,
            film.ticks,
            error,
            film.depends.unwrap_or(""),
            film.point_ticks,
            contact,
            near,
            framed,
            film.ground.len(),
            metres(path),
        );
    }
    out
}

/// A two-decimal metre or pixel figure.
fn metres(value: f32) -> String {
    format!("{:.2}", round2(value))
}

/// An optional two-decimal figure, empty when absent.
fn optional_metres(value: Option<f32>) -> String {
    value.map_or_else(String::new, metres)
}

/// An optional tick, empty when absent.
fn optional_tick(value: Option<u32>) -> String {
    value.map_or_else(String::new, |tick| tick.to_string())
}

/// One row per film and open-model island, `islands` naming them in order:
/// `film,island,flat,flat_matched,solid,solid_matched,extra`.
pub(crate) fn recall_csv(document: &Document, islands: &[String]) -> String {
    let mut out = String::from("film,island,flat,flat_matched,solid,solid_matched,extra\n");
    for film in &document.films {
        for (r, island) in film.recall.iter().zip(islands) {
            let _ = writeln!(
                out,
                "{},{},{},{},{},{},{}",
                quote(&film.name),
                quote(island),
                r.flat,
                r.flat_matched,
                r.solid,
                r.solid_matched,
                r.extra
            );
        }
    }
    out
}

/// One row per film scored under `--score-open-models`: `film,contact_ticks,matched_ticks,recall,
/// actor_in_rock,missed_solid,framing_jaccard`, then the 16 placement counts `g<game>_o<ours>`
/// over the kinds `none`, `near`, `box`, `solid`; a ratio with no denominator is empty.
pub(crate) fn score_csv(document: &Document) -> String {
    const KINDS: [&str; 4] = ["none", "near", "box", "solid"];
    let mut out = String::from(
        "film,contact_ticks,matched_ticks,recall,actor_in_rock,missed_solid,framing_jaccard",
    );
    for game in KINDS {
        for ours in KINDS {
            let _ = write!(out, ",g{game}_o{ours}");
        }
    }
    out.push('\n');
    let ratio = |value: Option<f64>| value.map_or_else(String::new, |v| format!("{v:.4}"));
    for film in &document.films {
        let Some(score) = &film.score else {
            continue;
        };
        let _ = write!(
            out,
            "{},{},{},{},{},{},{}",
            quote(&film.name),
            score.contact_ticks,
            score.matched_ticks,
            ratio(score.recall()),
            score.actor_in_rock(),
            score.missed_solid(),
            ratio(score.framing())
        );
        for row in &score.confusion {
            for count in row {
                let _ = write!(out, ",{count}");
            }
        }
        out.push('\n');
    }
    out
}

/// A CSV field quoted with doubled quotes, as the film name always is.
fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}
