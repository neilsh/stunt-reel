//! The catalog document: one row per stock shape, its films, and the coverage ranking.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Serialize;

use super::census::{FAMILY_FLOOR, StaticShape};
use super::screen::{FilmTally, Role, Seen};

/// The catalog's JSON schema version; bump on any change a reader must know.
pub(crate) const SCHEMA: u32 = 2;

/// The limits every reader must know, written into both outputs.
pub(crate) const CAVEATS: [&str; 5] = [
    "Kinds count the polygon instructions of one lenient walk of each shape, as `stuntreel sod-trace` prints it; a subroutine the walk runs twice counts twice and a branch not taken counts nothing.",
    "Families count every triangle of the decoded shape (every level of detail and state) by its first vertex's palette index; a family under 5 % is left out.",
    "Screen figures read the layer and shape planes of a Mode 13h render at the reference page geometry: one page per sampled tick, multiplied by the frame step.",
    "An actor-layer pixel in palette index 0 counts as shadow, not body, so a body drawn in index 0 is miscounted as shadow; an actor's sprites count as its body.",
    "Prop-layer pixels with no shape word are counted per film but credited to no shape.",
];

/// One film the catalog rendered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct FilmEntry {
    /// The film's file name (`CTRY.FLM`).
    pub(crate) name: String,
    /// The film's path as `--film` gave it.
    pub(crate) path: String,
    /// SHA-256 of the film's bytes.
    pub(crate) sha256: String,
    /// The film's authored ticks.
    pub(crate) ticks: u32,
    /// Pages rendered (one per sampled tick).
    pub(crate) pages: u32,
    /// Prop-layer pixels with no shape word, times the frame step.
    pub(crate) unnamed_prop_pixel_ticks: u64,
}

/// What one film shows of one shape in one role.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct ShapeInFilm {
    /// The film's file name.
    pub(crate) film: String,
    /// Actor or scenery.
    pub(crate) role: Role,
    /// Whether the film places it in this role: a slot's shape, or a prop its world draws.
    pub(crate) placed: bool,
    /// Ticks with a body pixel of it, sampled ticks times the frame step.
    pub(crate) ticks_visible: u64,
    /// Its screen bounds over the film, `[x0, y0, x1, y1]` inclusive.
    pub(crate) bounds: Option<[u32; 4]>,
    /// Most body pixels on one page.
    pub(crate) peak_pixels: u32,
    /// The film tick to show it at: the first page with most body pixels among those where it
    /// is whole on screen, else among all; `None` when never seen.
    pub(crate) peak_tick: Option<u32>,
    /// Its body pixels on that page.
    pub(crate) peak_tick_pixels: Option<u32>,
    /// Its bounds on that page, `[x0, y0, x1, y1]` inclusive.
    pub(crate) peak_bounds: Option<[u32; 4]>,
    /// Whether those bounds keep clear of the viewport's edges.
    pub(crate) peak_whole: Option<bool>,
    /// Body pixels over the film, times the frame step.
    pub(crate) pixel_ticks: u64,
    /// Shadow pixels over the film, times the frame step.
    pub(crate) shadow_pixel_ticks: u64,
}

/// One row of the catalog.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct ShapeRow {
    /// Shape id as `0xNNNN`.
    pub(crate) id: String,
    /// The static facts.
    #[serde(flatten)]
    pub(crate) facts: StaticShape,
    /// Every film that places or shows it, by film then role.
    pub(crate) films: Vec<ShapeInFilm>,
    /// Body pixels over every film.
    pub(crate) pixel_ticks: u64,
    /// Its place in the coverage ranking, from 1; `None` when no film shows it.
    pub(crate) rank: Option<u32>,
}

/// The page every film was rendered at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct Page {
    /// Page width in pixels.
    pub(crate) width: u32,
    /// Page height in pixels.
    pub(crate) height: u32,
    /// Rows of the scene viewport.
    pub(crate) viewport_rows: u32,
}

/// The whole catalog, as `shapes.json` holds it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Catalog {
    /// [`SCHEMA`].
    pub(crate) schema: u32,
    /// The commit the generator was built from, when the caller names it.
    pub(crate) commit: Option<String>,
    /// SHA-256 of each `RES` file the shapes were read from, by file name.
    pub(crate) res_sha256: BTreeMap<String, String>,
    /// [`CAVEATS`].
    pub(crate) caveats: Vec<&'static str>,
    /// The page geometry.
    pub(crate) page: Page,
    /// Every N-th tick was rendered.
    pub(crate) frame_step: u32,
    /// The films, in the order given.
    pub(crate) films: Vec<FilmEntry>,
    /// Body pixels of every shape over every film.
    pub(crate) pixel_ticks: u64,
    /// One row per stock shape, by id.
    pub(crate) shapes: Vec<ShapeRow>,
}

/// What one film contributes: its entry, its screen tally and the shapes it places.
#[derive(Debug, Clone)]
pub(crate) struct FilmResult {
    /// Its entry.
    pub(crate) entry: FilmEntry,
    /// Its pages' totals.
    pub(crate) tally: FilmTally,
    /// The shapes it places, by role.
    pub(crate) placed: Vec<(u16, Role)>,
}

/// Joins the static rows with every film's results and ranks the shapes by body pixels.
///
/// Shapes a film shows that are not stock (none, for a game tree) are dropped.
pub(crate) fn assemble(
    statics: Vec<StaticShape>,
    films: Vec<FilmResult>,
    frame_step: u32,
    page: Page,
    res_sha256: BTreeMap<String, String>,
    commit: Option<String>,
) -> Catalog {
    let step = u64::from(frame_step);
    let mut rows: Vec<ShapeRow> = statics
        .into_iter()
        .map(|facts| ShapeRow {
            id: format!("0x{:04X}", facts.id),
            facts,
            films: Vec::new(),
            pixel_ticks: 0,
            rank: None,
        })
        .collect();
    let position: BTreeMap<u16, usize> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| (row.facts.id, i))
        .collect();
    let mut entries = Vec::new();
    for film in films {
        let mut keys: BTreeMap<(u16, Role), Seen> = film.tally.seen.clone();
        for &key in &film.placed {
            keys.entry(key).or_default();
        }
        for ((id, role), seen) in keys {
            let Some(row) = position.get(&id).and_then(|&i| rows.get_mut(i)) else {
                continue;
            };
            let pixel_ticks = seen.pixel_ticks * step;
            row.pixel_ticks += pixel_ticks;
            row.films.push(ShapeInFilm {
                film: film.entry.name.clone(),
                role,
                placed: film.placed.contains(&(id, role)),
                ticks_visible: u64::from(seen.ticks) * step,
                bounds: seen.bounds.map(|b| [b.x0, b.y0, b.x1, b.y1]),
                peak_pixels: seen.peak_pixels,
                peak_tick: seen.peak_page.map(|p| p.tick),
                peak_tick_pixels: seen.peak_page.map(|p| p.pixels),
                peak_bounds: seen
                    .peak_page
                    .map(|p| [p.bounds.x0, p.bounds.y0, p.bounds.x1, p.bounds.y1]),
                peak_whole: seen.peak_page.map(|p| p.whole),
                pixel_ticks,
                shadow_pixel_ticks: seen.shadow_pixel_ticks * step,
            });
        }
        entries.push(FilmEntry {
            unnamed_prop_pixel_ticks: film.tally.unnamed_prop_pixel_ticks * step,
            ..film.entry
        });
    }
    for (rank, i) in (1u32..).zip(ranking(&rows)) {
        if let Some(row) = rows.get_mut(i) {
            row.rank = Some(rank);
        }
    }
    Catalog {
        schema: SCHEMA,
        commit,
        res_sha256,
        caveats: CAVEATS.to_vec(),
        page,
        frame_step,
        films: entries,
        pixel_ticks: rows.iter().map(|row| row.pixel_ticks).sum(),
        shapes: rows,
    }
}

/// Indices of the rows any film shows, most body pixels first, ties by shape id.
fn ranking(rows: &[ShapeRow]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len())
        .filter(|&i| rows.get(i).is_some_and(|row| row.pixel_ticks > 0))
        .collect();
    order.sort_by_key(|&i| {
        rows.get(i)
            .map(|row| (std::cmp::Reverse(row.pixel_ticks), row.facts.id))
    });
    order
}

/// `part` of `whole` as a percentage with one decimal.
#[expect(
    clippy::cast_precision_loss,
    reason = "pixel totals stay far below 2^52, and a share is shown to one decimal"
)]
fn percent(part: u64, whole: u64) -> String {
    if whole == 0 {
        return "0.0".to_string();
    }
    format!("{:.1}", part as f64 * 100.0 / whole as f64)
}

/// A cell safe in a Markdown table.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

/// `PLANES #3`.
fn item(row: &ShapeRow) -> String {
    format!("{} #{}", row.facts.file, row.facts.region)
}

/// The colour families of a row, `gray 62%, crimson 20%`.
fn families(row: &ShapeRow) -> String {
    row.facts.geometry.as_ref().map_or_else(String::new, |g| {
        g.families
            .iter()
            .map(|f| format!("{} {:.0}%", f.family, f.share * 100.0))
            .collect::<Vec<_>>()
            .join(", ")
    })
}

/// The films that show a row, `CTRY actor, INTRO scenery`.
fn shown_in(row: &ShapeRow) -> String {
    let mut films: Vec<String> = row
        .films
        .iter()
        .filter(|f| f.pixel_ticks > 0)
        .map(|f| {
            let stem = f.film.split('.').next().unwrap_or(&f.film);
            let role = match f.role {
                Role::Actor => "actor",
                Role::Scenery => "scenery",
            };
            format!("{stem} {role}")
        })
        .collect();
    films.dedup();
    films.join(", ")
}

/// The catalog as `shapes.md`: a header, the top `top` rows of the ranking with their
/// running share, then every shape.
pub(crate) fn markdown(catalog: &Catalog, top: usize) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# Stock shape catalog\n");
    let _ = writeln!(
        out,
        "Generated by `mise run shape-catalog` (schema {}){}; {} films, every {} tick(s), a {}x{} page with {} viewport rows.",
        catalog.schema,
        catalog
            .commit
            .as_ref()
            .map_or_else(String::new, |c| format!(" at `{c}`")),
        catalog.films.len(),
        catalog.frame_step,
        catalog.page.width,
        catalog.page.height,
        catalog.page.viewport_rows,
    );
    let _ = writeln!(out);
    for caveat in CAVEATS {
        let _ = writeln!(out, "- {caveat}");
    }
    let _ = writeln!(out, "\n## Films\n");
    let _ = writeln!(out, "| Film | Ticks | Pages | Unnamed prop pixel-ticks |");
    let _ = writeln!(out, "|---|---:|---:|---:|");
    for film in &catalog.films {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} |",
            film.name, film.ticks, film.pages, film.unnamed_prop_pixel_ticks
        );
    }
    let mut ranked: Vec<&ShapeRow> = catalog.shapes.iter().filter(|r| r.rank.is_some()).collect();
    ranked.sort_by_key(|r| r.rank);
    let _ = writeln!(
        out,
        "\n## Ranking by screen coverage\n\n{} of {} shapes are seen; body pixel-ticks over every film: {}.\n",
        ranked.len(),
        catalog.shapes.len(),
        catalog.pixel_ticks
    );
    let _ = writeln!(
        out,
        "| Rank | Id | Item | Name | Pixel-ticks | Share % | Running % | Shown in | Families (>= {:.0}%) |",
        FAMILY_FLOOR * 100.0
    );
    let _ = writeln!(out, "|---:|---|---|---|---:|---:|---:|---|---|");
    let mut running = 0u64;
    for row in ranked.iter().take(top) {
        running += row.pixel_ticks;
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            row.rank.unwrap_or_default(),
            row.id,
            item(row),
            cell(row.facts.name.as_deref().unwrap_or("")),
            row.pixel_ticks,
            percent(row.pixel_ticks, catalog.pixel_ticks),
            percent(running, catalog.pixel_ticks),
            shown_in(row),
            families(row),
        );
    }
    let _ = writeln!(out, "\n## Every shape\n");
    let _ = writeln!(
        out,
        "| Id | Item | Name | POLYZ | GVPOLY | GVPOLY16 | SHADE | Sphere | Disc | Block | Line | Decal tris | Tris | Families | Films placing | Pixel-ticks | Rank | Stop |"
    );
    let _ = writeln!(
        out,
        "|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---|"
    );
    for row in &catalog.shapes {
        let k = &row.facts.kinds;
        let (tris, decals) = row
            .facts
            .geometry
            .as_ref()
            .map_or((0, 0), |g| (g.triangles, g.decal_triangles));
        let placing = row.films.iter().filter(|f| f.placed).count();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            row.id,
            item(row),
            cell(row.facts.name.as_deref().unwrap_or("")),
            k.polyz,
            k.gvpoly,
            k.gvpoly16,
            k.shade,
            k.sphere,
            k.disc,
            k.block,
            k.line,
            decals,
            tris,
            families(row),
            placing,
            row.pixel_ticks,
            row.rank.map_or_else(String::new, |r| r.to_string()),
            cell(row.facts.stop.as_deref().unwrap_or("")),
        );
    }
    out
}
