//! Reads the clean-room open-model island (`data/open/features.toml`) and actor boxes
//! (`data/open/props/`) (issue #1846).
//!
//! It also reads the catch-all boxes of `data/open/shapes.csv` that every other stock
//! shape draws as (issue #1928).

use std::collections::HashMap;

use crate::LoadError;
use crate::assets::OpenAssets;
use crate::provenance::{Origin, PropSource, PropSources, RowRef, row_lines};
use stunt_core::contracts::MODE_13H_PALETTE;
use stunt_core::island_palette::IslandPalette;

use serde::Deserialize;
use stunt_core::sprite::SpriteImage;
use stunt_core::world::{
    Axis, CityGrid, Coast, IslandFeatures, OpenHill, OpenModelBox, OpenModelMesh, PlaneKind,
    PlaneSpec, PropClass, PropOpenModel, Rail, Runway, class_colour, generator_mesh,
    open_model_sprites,
};

/// Palette index of an open-model tunnel's walls (`[I3]`).
const TUNNEL_COLOUR: u8 = 13;

/// The open-model island and the actor boxes that fill in for missing shapes.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenModels {
    /// `features.toml`: the island's coast, grids, runways, rails and boxes.
    pub features: IslandFeatures,
    /// The props the actor and scenery boxes draw as.
    pub props: Vec<PropOpenModel>,
    /// `shapes.csv`'s rows; empty when the directory has none.
    pub shapes: Vec<ShapeRow>,
    /// `hills.toml`'s `OP_TAP` hills; empty when the directory has none.
    pub hills: Vec<OpenHill>,
    /// The explosion and smoke cels by image id (`crate::open_model_cels`); empty when the
    /// pack is not beside the directory.
    pub cels: HashMap<u16, SpriteImage>,
    /// `palette.toml`'s recolouring; `None` when the directory has none.
    pub palette: Option<IslandPalette>,
    /// What draws each prop and `hills.toml` hill, sorted by id ([`Self::origin`]).
    pub origins: Vec<(u16, Origin)>,
}

/// One `shapes.csv` row: a stock shape's decoded box in its own axes, without the lift.
#[derive(Clone, Debug, PartialEq, serde::Serialize, Deserialize)]
pub struct ShapeRow {
    /// The shape id.
    pub id: u16,
    /// `min` and `max` corners; `None` for a blank row (an `OP_TAP` hill, or no vertices).
    pub bounds: Option<([f32; 3], [f32; 3])>,
    /// Metres the decoder adds to `y`, which a scenery placement adds and an actor never does.
    pub lift: f32,
    /// The shape catalog's colour family, empty when it has none.
    pub family: String,
    /// Its surface triangles, when the file has a `tris` column with a value.
    pub tris: Option<u32>,
    /// Its near island placements, 0 when the file has none.
    pub near: u32,
    /// How many distinct catalogued films create it; `None` when the file has no value.
    pub films_create: Option<u32>,
    /// The row's 1-based line in the file.
    pub line: u32,
}

/// Height in `[I1]` metres below which a catch-all box draws as a flat quad.
const FLAT_HEIGHT: f32 = 0.05;

/// What an open model is drawn for: a placement of the scenery tree or a film's actor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// A placement of the scenery tree.
    Scenery,
    /// A film's actor.
    Actor,
}

/// Palette index a catch-all box of colour family `family` draws in (`[I3]`).
///
/// A typical shade of the shape catalog's family range (`earth` is mostly greens,
/// `twilight` browns); [`class_colour`]'s `other` for an unknown family.
#[must_use]
pub fn family_colour(family: &str) -> u8 {
    match family {
        "shadow" => 10,
        "crimson" => 22,
        "gray" => 44,
        "sand" => 76,
        "olive" => 110,
        "twilight" => 133,
        "steel" => 146,
        "grass" => 174,
        "earth" => 196,
        "sky-water" => 226,
        _ => class_colour(PropClass::Other),
    }
}

impl OpenModels {
    /// What draws shape `id`: its `props/` row's winner or its `hills.toml` row, else, as
    /// [`Self::lookup`] falls back, its `shapes.csv` catch-all box; `None` when none covers it.
    /// An explosion or smoke shape draws the built-in sprite cels, whatever its `props/` or
    /// `shapes.csv` row, which the origin still names.
    #[must_use]
    pub fn origin(&self, id: u16) -> Option<Origin> {
        // `open_model_shape` takes the sprite table before any row's model, and an actor with a
        // blank row has one to draw it on ([`Self::actors`]).
        if !open_model_sprites(id).is_empty() {
            let row = match self.covering(id) {
                Some(origin) => origin.row,
                None => Self::shape_row(self.shapes.iter().find(|r| r.id == id)?),
            };
            return Some(Origin {
                pack: String::new(),
                row,
                via: None,
                draws: "sprite cels".to_owned(),
            });
        }
        if let Some(origin) = self.covering(id) {
            return Some(origin);
        }
        let row = self
            .shapes
            .iter()
            .find(|r| r.id == id && r.bounds.is_some())?;
        Some(Origin {
            pack: String::new(),
            row: Self::shape_row(row),
            via: None,
            draws: "catch-all box".to_owned(),
        })
    }

    /// The `props/` or `hills.toml` origin of `id`.
    fn covering(&self, id: u16) -> Option<Origin> {
        let at = self.origins.binary_search_by_key(&id, |&(i, _)| i).ok()?;
        self.origins.get(at).map(|(_, origin)| origin.clone())
    }

    /// Where `row` sits.
    fn shape_row(row: &ShapeRow) -> RowRef {
        RowRef {
            file: "shapes.csv".to_owned(),
            line: Some(row.line),
        }
    }

    /// The open model shape `id` draws as in `role`, in lookup order: its `props/` row (a
    /// model the row names, `prop_assets.toml`'s, `planes.toml`'s or a `generator`, else the
    /// row's box), then its `shapes.csv` catch-all box in its family's colour. A `props/` box
    /// holds the shape's `shapes.csv` lift and a catch-all box does not; each is lifted for
    /// [`Role::Scenery`] only, as `PLAYONE.EXE` places scene-tree shapes but draws a film actor
    /// at its origin. `None` for an id in neither, and for a blank row: such a shape is not
    /// drawn.
    #[must_use]
    pub fn lookup(&self, id: u16, role: Role) -> Option<PropOpenModel> {
        let row = self.shapes.iter().find(|r| r.id == id);
        if let Some(prop) = self.props.iter().find(|p| p.id == id) {
            let mut prop = prop.clone();
            if role == Role::Actor
                && let Some(lift) = row.map(|r| r.lift)
            {
                prop.min[1] -= lift;
                prop.max[1] -= lift;
            }
            return Some(prop);
        }
        let row = row?;
        let (mut min, mut max) = row.bounds?;
        if role == Role::Scenery {
            min[1] += row.lift;
            max[1] += row.lift;
        }
        Some(PropOpenModel {
            id,
            min,
            max,
            class: PropClass::Other,
            solid: true,
            pass_through: false,
            hide_inside: None,
            // A box with no height (a road, a field) draws as its one quad.
            flat: max[1] - min[1] < FLAT_HEIGHT,
            sprite: false,
            plane: None,
            mesh: None,
            colour: Some(family_colour(&row.family)),
            dressing: None,
            scatter: None,
        })
    }

    /// [`Self::lookup`] of every id `props/` or `shapes.csv` holds, in `role`.
    #[must_use]
    pub fn all(&self, role: Role) -> Vec<PropOpenModel> {
        self.all_among(role, |_| true)
    }

    /// [`Self::all`] of the ids `wanted` keeps, so a film clones only the models it draws.
    pub fn all_among(&self, role: Role, wanted: impl Fn(u16) -> bool) -> Vec<PropOpenModel> {
        let mut ids: Vec<u16> = self
            .props
            .iter()
            .map(|p| p.id)
            .chain(self.shapes.iter().map(|r| r.id))
            .filter(|&id| wanted(id))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter()
            .filter_map(|id| self.lookup(id, role))
            .collect()
    }

    /// The actor models: [`Self::all`] for actors, with an empty box for each blank
    /// `shapes.csv` row, so such an actor (`SMOKE.BIN`, a sprite-only shape) draws nothing
    /// rather than the scene's 1 m fallback box.
    #[must_use]
    pub fn actors(&self) -> Vec<PropOpenModel> {
        self.actors_among(|_| true)
    }

    /// [`Self::actors`] of the ids `wanted` keeps, so a film clones only its actors' models.
    pub fn actors_among(&self, wanted: impl Fn(u16) -> bool) -> Vec<PropOpenModel> {
        let mut props = self.all_among(Role::Actor, &wanted);
        for row in self
            .shapes
            .iter()
            .filter(|r| r.bounds.is_none() && wanted(r.id))
        {
            if !self.props.iter().any(|p| p.id == row.id) {
                props.push(PropOpenModel {
                    id: row.id,
                    min: [0.0; 3],
                    max: [0.0; 3],
                    class: PropClass::Other,
                    solid: false,
                    pass_through: false,
                    hide_inside: None,
                    flat: true,
                    sprite: false,
                    plane: None,
                    mesh: None,
                    colour: None,
                    dressing: None,
                    scatter: None,
                });
            }
        }
        props
    }
}

/// Parses `shapes.csv` (header `id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,...`).
///
/// # Errors
/// A required column is absent, a row ends before one, a row's id, bounds, lift,
/// `films_create`, `tris` or `near` number does not parse, or its box's `min` exceeds its `max`.
pub fn parse_shapes(text: &str) -> Result<Vec<ShapeRow>, LoadError> {
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap_or_default().split(',').collect();
    let column = |name: &str| {
        header
            .iter()
            .position(|h| *h == name)
            .ok_or_else(|| LoadError::message(format!("no {name} column")))
    };
    let id_at = column("id")?;
    let min_at = [column("min_x")?, column("min_y")?, column("min_z")?];
    let max_at = [column("max_x")?, column("max_y")?, column("max_z")?];
    let lift_at = column("lift")?;
    let family_at = column("family")?;
    let required = [id_at, lift_at, family_at]
        .into_iter()
        .chain(min_at)
        .chain(max_at);
    // Later columns (P3a, #2404): a file without them reads as no triangles and no placements.
    let tris_at = column("tris").ok();
    let near_at = column("near").ok();
    let films_at = column("films_create").ok();
    lines
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(n, line)| {
            let fields: Vec<&str> = line.split(',').collect();
            let field = |at: usize| fields.get(at).copied().unwrap_or_default().trim();
            let at = || format!("row {}", n + 2);
            let cut = required.clone().filter(|&c| c >= fields.len()).min();
            if let Some(name) = cut.and_then(|c| header.get(c)) {
                return Err(LoadError::message(format!("{}: no {name} field", at())));
            }
            let id = u16::from_str_radix(field(id_at).trim_start_matches("0x"), 16)
                .map_err(|e| LoadError::at(format!("{}: id", at()), e))?;
            let number = |at_: usize| {
                field(at_)
                    .parse::<f32>()
                    .map_err(|e| LoadError::at(at(), e))
            };
            let [min_x, ..] = min_at;
            let bounds = if field(min_x).is_empty() {
                None
            } else {
                let [a, b, c] = min_at.map(number);
                let min = [a?, b?, c?];
                let [a, b, c] = max_at.map(number);
                let max = [a?, b?, c?];
                ordered(min, max, &format!("shape {id:#06x}"))?;
                Some((min, max))
            };
            let lift = if field(lift_at).is_empty() {
                0.0
            } else {
                number(lift_at)?
            };
            let count = |at_: Option<usize>| match at_.map(field) {
                None | Some("") => Ok(None),
                Some(text) => text
                    .parse::<u32>()
                    .map(Some)
                    .map_err(|e| LoadError::at(at(), e)),
            };
            Ok(ShapeRow {
                id,
                bounds,
                lift,
                family: field(family_at).to_string(),
                tris: count(tris_at)?,
                near: count(near_at)?.unwrap_or(0),
                films_create: count(films_at)?,
                line: u32::try_from(n).unwrap_or(u32::MAX).saturating_add(2),
            })
        })
        .collect()
}

/// Reads `features.toml` and the props ([`load_props`]) from the open-model folder `assets`
/// names, applying `planes.toml`'s plane specs when present.
///
/// Each prop draws from the first of `order`'s shape packs covering it, and city grids get the
/// models `prop_assets.toml` names ([`crate::prop_assets::apply_prop_assets`]); their colours and
/// the smoke cels' are snapped to the palette `palette.toml` recolours, when present.
///
/// # Errors
/// A required table is missing, a table the loader reads is unreadable or invalid,
/// or fitting the pack models or loading smoke cels fails.
pub fn load_open_models(
    assets: &OpenAssets<'_>,
    order: &crate::packs::PackOrder,
) -> Result<OpenModels, LoadError> {
    let optional = |name: &str| assets.text(&assets.open_key(name));
    let palette = match optional("palette.toml")? {
        Some(text) => {
            parse_palette(&text).map_err(|e| LoadError::at(assets.open_key("palette.toml"), e))?
        }
        None => None,
    };
    // Pack models snap to the colours the island will draw, so they keep their own.
    let snap = palette
        .as_ref()
        .map_or(MODE_13H_PALETTE, |p| p.apply(&MODE_13H_PALETTE));
    let (mut props, rows) = load_props_sourced(assets)?;
    let mut sources = PropSources {
        props: rows,
        planes: HashMap::new(),
    };
    if let Some(text) = optional("planes.toml")? {
        let applied = apply_planes(&mut props, &text)
            .map_err(|e| LoadError::at(assets.open_key("planes.toml"), e))?;
        sources.planes = applied
            .into_iter()
            .map(|(id, line)| {
                let file = "planes.toml".to_owned();
                (id, RowRef { file, line })
            })
            .collect();
    }
    let features_key = assets.open_key("features.toml");
    let mut features = parse_island_features(&assets.required_text(&features_key)?)
        .map_err(|e| LoadError::at(features_key.clone(), e))?;
    let mut origins = crate::prop_assets::apply_prop_assets(
        &mut props,
        &mut features,
        assets,
        order,
        &snap,
        palette.as_ref(),
        &sources,
    )?;
    let shapes = match optional("shapes.csv")? {
        Some(text) => {
            parse_shapes(&text).map_err(|e| LoadError::at(assets.open_key("shapes.csv"), e))?
        }
        None => Vec::new(),
    };
    let hills_text = optional("hills.toml")?;
    let hills = match &hills_text {
        Some(text) => {
            parse_hills(text).map_err(|e| LoadError::at(assets.open_key("hills.toml"), e))?
        }
        None => Vec::new(),
    };
    let hill_lines = row_lines(
        hills_text.as_deref().unwrap_or_default(),
        "hill",
        hills.len(),
    );
    for (hill, line) in hills.iter().zip(hill_lines) {
        // A hill id with a prop row draws as the prop.
        if !sources.props.contains_key(&hill.id) {
            let origin = Origin {
                pack: String::new(),
                row: RowRef {
                    file: "hills.toml".to_owned(),
                    line,
                },
                via: None,
                draws: "hill".to_owned(),
            };
            origins.push((hill.id, origin));
        }
    }
    origins.sort_by_key(|&(id, _)| id);
    let pack = "kenney/smoke-particles";
    let cels = if assets
        .list(&format!("{}/", assets.pack_key(pack)))?
        .is_empty()
    {
        HashMap::new()
    } else {
        crate::open_model_cels::read_cels(assets, pack, &snap)?
    };
    Ok(OpenModels {
        features,
        props,
        shapes,
        hills,
        cels,
        palette,
        origins,
    })
}

/// Parses `palette.toml`: its `anchors`, each an `[r, g, b]` triple; `None` when it lists none.
///
/// # Errors
/// `text` is malformed TOML, holds an unknown field, or has no `anchors` list.
pub fn parse_palette(text: &str) -> Result<Option<IslandPalette>, LoadError> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct PaletteFile {
        anchors: Vec<(u8, u8, u8)>,
    }
    let file: PaletteFile = toml::from_str(text)?;
    Ok(IslandPalette::new(&file.anchors))
}

/// Parses `hills.toml`, rejecting an unknown field, an id given twice or a hill with fewer than
/// two anchors.
///
/// # Errors
/// `text` is malformed TOML or holds an unknown field, a hill id is given twice, or a hill
/// has fewer than two anchors.
pub fn parse_hills(text: &str) -> Result<Vec<OpenHill>, LoadError> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Row {
        id: u16,
        anchors: Vec<u16>,
        colour: u8,
        #[serde(default)]
        foot: Option<[f32; 2]>,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct HillsFile {
        #[serde(default)]
        hill: Vec<Row>,
    }
    let file: HillsFile = toml::from_str(text)?;
    let mut seen = std::collections::BTreeSet::new();
    file.hill
        .into_iter()
        .map(|r| {
            if !seen.insert(r.id) {
                return Err(LoadError::message(format!(
                    "hill {:#06x} appears twice",
                    r.id
                )));
            }
            if r.anchors.len() < 2 {
                return Err(LoadError::message(format!(
                    "hill {:#06x} needs two or more anchors",
                    r.id
                )));
            }
            Ok(OpenHill {
                id: r.id,
                anchors: r.anchors,
                colour: r.colour,
                foot: r.foot,
            })
        })
        .collect()
}

/// Replaces each prop's plane preset with its spec from `planes.toml` (issue #1884).
///
/// Returns each applied row's id and the line of its header, `None` when it could not be told.
///
/// # Errors
/// `text` is malformed TOML, a row has an invalid spec or lacks a valid 16-bit unsigned `id`,
/// an id appears in multiple rows, or a row's id has no prop in `props`.
pub fn apply_planes(
    props: &mut [PropOpenModel],
    text: &str,
) -> Result<Vec<(u16, Option<u32>)>, LoadError> {
    #[derive(Deserialize)]
    struct PlanesFile {
        #[serde(default)]
        plane: Vec<toml::Table>,
    }
    let file: PlanesFile = toml::from_str(text)?;
    let lines = row_lines(text, "plane", file.plane.len());
    let mut applied = Vec::with_capacity(lines.len());
    let mut seen = std::collections::BTreeSet::new();
    for (mut row, line) in file.plane.into_iter().zip(lines) {
        let id = row
            .remove("id")
            .and_then(|v| v.as_integer())
            .and_then(|v| u16::try_from(v).ok())
            .ok_or_else(|| LoadError::message("a plane row needs an integer `id`"))?;
        // `aircraft` names what the row was modelled on; it is for people, not the builder.
        row.remove("aircraft");
        if !seen.insert(id) {
            return Err(LoadError::message(format!("plane {id:#06x} appears twice")));
        }
        let spec: PlaneSpec = row
            .try_into()
            .map_err(|e: toml::de::Error| LoadError::at(format!("plane {id:#06x}"), e))?;
        let prop = props
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| LoadError::message(format!("plane {id:#06x} has no prop in props/")))?;
        prop.plane = Some(spec);
        applied.push((id, line));
    }
    Ok(applied)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FeaturesFile {
    coast: CoastRow,
    #[serde(default)]
    grid: Vec<GridRow>,
    #[serde(default)]
    runway: Vec<RunwayRow>,
    #[serde(default)]
    rail: Vec<RailRow>,
    #[serde(default)]
    road: Vec<RailRow>,
    #[serde(default)]
    lot: Vec<RunwayRow>,
    #[serde(default)]
    water: Vec<RailRow>,
    #[serde(default, rename = "box")]
    boxes: Vec<BoxRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CoastRow {
    centre: [f32; 2],
    radius: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GridRow {
    corner: [f32; 2],
    size: [f32; 2],
    #[serde(default)]
    offset: [f32; 2],
    #[serde(default)]
    heading: f32,
    block: f32,
    road_width: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunwayRow {
    ends: [[f32; 2]; 2],
    width: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RailRow {
    points: Vec<[f32; 2]>,
    width: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BoxRow {
    class: String,
    min: [f32; 3],
    max: [f32; 3],
    open: Option<String>,
    #[serde(default)]
    wall: f32,
}

fn positive(value: f32, what: &str) -> Result<f32, LoadError> {
    if value > 0.0 {
        Ok(value)
    } else {
        Err(LoadError::message(format!(
            "{what} must be positive, is {value}"
        )))
    }
}

fn ordered(min: [f32; 3], max: [f32; 3], what: &str) -> Result<(), LoadError> {
    if min.iter().zip(max).all(|(lo, hi)| *lo <= hi) {
        Ok(())
    } else {
        Err(LoadError::message(format!(
            "{what}: min {min:?} exceeds max {max:?}"
        )))
    }
}

fn axis(open: Option<&str>, what: &str) -> Result<Option<Axis>, LoadError> {
    match open {
        None => Ok(None),
        Some("x") => Ok(Some(Axis::X)),
        Some("z") => Ok(Some(Axis::Z)),
        Some(other) => Err(LoadError::message(format!(
            "{what}: open must be \"x\" or \"z\", is {other:?}"
        ))),
    }
}

/// `rows` as polylines named `what` in errors, rejecting one of fewer than 2 points or a
/// non-positive width.
fn polylines(rows: Vec<RailRow>, what: &str) -> Result<Vec<Rail>, LoadError> {
    rows.into_iter()
        .map(|r| {
            if r.points.len() < 2 {
                return Err(LoadError::message(format!(
                    "{what} needs 2 points, has {}",
                    r.points.len()
                )));
            }
            Ok(Rail {
                width: positive(r.width, &format!("{what} width"))?,
                points: r.points,
            })
        })
        .collect()
}

/// Parses the open-model island's features.
///
/// # Errors
/// `text` is malformed TOML or does not match the feature tables.
/// Rejects invalid box bounds, a negative wall thickness, an unknown box class or open axis,
/// a non-positive width, coast radius or grid block size, or a polyline with fewer than two points.
pub fn parse_island_features(text: &str) -> Result<IslandFeatures, LoadError> {
    let file: FeaturesFile = toml::from_str(text)?;
    let coast = Coast {
        centre: file.coast.centre,
        radius: positive(file.coast.radius, "coast radius")?,
    };
    let grids = file
        .grid
        .into_iter()
        .map(|g| {
            Ok(CityGrid {
                corner: g.corner,
                size: g.size,
                offset: g.offset,
                heading_deg: g.heading,
                block: positive(g.block, "grid block")?,
                road_width: positive(g.road_width, "grid road_width")?,
            })
        })
        .collect::<Result<_, LoadError>>()?;
    let runways = file
        .runway
        .into_iter()
        .map(|r| {
            Ok(Runway {
                ends: r.ends,
                width: positive(r.width, "runway width")?,
            })
        })
        .collect::<Result<_, LoadError>>()?;
    let rails = polylines(file.rail, "rail")?;
    let roads = polylines(file.road, "road")?;
    let water = polylines(file.water, "water")?;
    let lots = file
        .lot
        .into_iter()
        .map(|r| {
            Ok(Runway {
                ends: r.ends,
                width: positive(r.width, "lot width")?,
            })
        })
        .collect::<Result<_, LoadError>>()?;
    let boxes = file
        .boxes
        .into_iter()
        .map(|b| {
            ordered(b.min, b.max, "box")?;
            if b.wall < 0.0 {
                return Err(LoadError::message(format!(
                    "box wall must not be negative, is {}",
                    b.wall
                )));
            }
            let colour = match b.class.as_str() {
                "tunnel" => TUNNEL_COLOUR,
                other => class_colour(prop_class(other)?),
            };
            Ok(OpenModelBox {
                min: b.min,
                max: b.max,
                open: axis(b.open.as_deref(), "box")?,
                wall: b.wall,
                colour,
            })
        })
        .collect::<Result<_, LoadError>>()?;
    Ok(IslandFeatures {
        coast,
        grids,
        runways,
        lots,
        water,
        rails,
        boxes,
        districts: Vec::new(),
        roads,
        road_kit: None,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PropsFile {
    /// The group a `props/` file holds, which must be its file stem.
    #[serde(default)]
    group: Option<String>,
    #[serde(default)]
    prop: Vec<PropRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors the file's flag columns"
)]
struct PropRow {
    id: u16,
    /// Both or neither; neither takes the `shapes.csv` box (`default_box`).
    #[serde(default)]
    min: Option<[f32; 3]>,
    #[serde(default)]
    max: Option<[f32; 3]>,
    #[serde(default = "other_class")]
    class: String,
    #[serde(default)]
    solid: bool,
    #[serde(default)]
    pass_through: bool,
    #[serde(default)]
    flat: bool,
    #[serde(default)]
    sprite: bool,
    #[serde(default)]
    plane: Option<String>,
    #[serde(default)]
    generator: Option<String>,
    /// Quarter turns about `+y` for the `generator`'s mesh, on top of its long-axis fit.
    #[serde(default)]
    yaw: Option<u8>,
    #[serde(default)]
    hide_inside: Option<HideInside>,
}

/// The box a camera may stand in without the prop blocking its view, in the prop's own metres.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HideInside {
    min: [f32; 3],
    max: [f32; 3],
}

fn other_class() -> String {
    "other".to_owned()
}

fn prop_class(word: &str) -> Result<PropClass, LoadError> {
    Ok(match word {
        "plane" => PropClass::Plane,
        "car" => PropClass::Car,
        "train" => PropClass::Train,
        "boat" => PropClass::Boat,
        "building" => PropClass::Building,
        "ramp" => PropClass::Ramp,
        "person" => PropClass::Person,
        "tile" => PropClass::Tile,
        "other" => PropClass::Other,
        other => return Err(LoadError::message(format!("unknown class {other:?}"))),
    })
}

fn plane_kind(word: &str) -> Result<PlaneKind, LoadError> {
    Ok(match word {
        "prop" => PlaneKind::Prop,
        "jet" => PlaneKind::Jet,
        other => return Err(LoadError::message(format!("unknown plane {other:?}"))),
    })
}

/// Parses the actor boxes, a row without `min`/`max` taking its `shapes` box (`default_box`).
///
/// # Errors
/// `text` does not match the prop tables, or a row has an unknown class, plane kind or generator,
/// a `yaw` without a generator, or invalid bounds.
/// Planes need explicit bounds, and other props need either both `min` and `max` or a box in `shapes`.
pub fn parse_props(text: &str, shapes: &[ShapeRow]) -> Result<Vec<PropOpenModel>, LoadError> {
    let file: PropsFile = toml::from_str(text)?;
    props_of(file, shapes, &mut HashMap::new())
}

/// A boxless prop row's box: its `shapes.csv` box raised by its `lift`, a zero-thickness axis
/// widened by 0.05 m each side.
fn default_box(id: u16, shapes: &[ShapeRow]) -> Result<([f32; 3], [f32; 3]), LoadError> {
    let row = shapes.iter().find(|r| r.id == id);
    let Some((mut min, mut max)) = row.and_then(|r| r.bounds) else {
        return Err(LoadError::message(format!(
            "prop {id:#06x}: no min/max and no shapes.csv box to default to"
        )));
    };
    let lift = row.map_or(0.0, |r| r.lift);
    min[1] += lift;
    max[1] += lift;
    for (lo, hi) in min.iter_mut().zip(max.iter_mut()) {
        if *hi - *lo < 1e-6 {
            *lo -= 0.05;
            *hi += 0.05;
        }
    }
    Ok((min, max))
}

/// [`parse_props`] of a parsed `file`, building each generator's mesh once into `built` and
/// cloning it for every further row naming it.
fn props_of(
    file: PropsFile,
    shapes: &[ShapeRow],
    built: &mut HashMap<String, OpenModelMesh>,
) -> Result<Vec<PropOpenModel>, LoadError> {
    file.prop
        .into_iter()
        .map(|p| {
            let (min, max) = match (p.min, p.max) {
                (Some(min), Some(max)) => (min, max),
                (None, None) if p.plane.is_some() => {
                    return Err(LoadError::message(format!(
                        "prop {:#06x}: a plane row needs its own min and max",
                        p.id
                    )));
                }
                (None, None) => default_box(p.id, shapes)?,
                _ => {
                    return Err(LoadError::message(format!(
                        "prop {:#06x}: give both min and max, or neither",
                        p.id
                    )));
                }
            };
            ordered(min, max, &format!("prop {:#06x}", p.id))?;
            if let Some(inside) = &p.hide_inside {
                ordered(
                    inside.min,
                    inside.max,
                    &format!("prop {:#06x} hide_inside", p.id),
                )?;
            }
            if p.yaw.is_some() && p.generator.is_none() {
                return Err(LoadError::message(format!(
                    "prop {:#06x}: yaw needs a generator",
                    p.id
                )));
            }
            Ok(PropOpenModel {
                id: p.id,
                min,
                max,
                class: prop_class(&p.class)?,
                solid: p.solid,
                pass_through: p.pass_through,
                hide_inside: p.hide_inside.map(|b| [b.min, b.max]),
                flat: p.flat,
                sprite: p.sprite,
                plane: p
                    .plane
                    .as_deref()
                    .map(plane_kind)
                    .transpose()?
                    .map(PlaneKind::spec),
                mesh: p
                    .generator
                    .as_deref()
                    .map(|name| {
                        let mut mesh = if let Some(mesh) = built.get(name) {
                            mesh.clone()
                        } else {
                            let mesh = generator_mesh(name).ok_or_else(|| {
                                LoadError::message(format!("unknown generator {name:?}"))
                            })?;
                            built.insert(name.to_owned(), mesh.clone());
                            mesh
                        };
                        mesh.yaw_quarters = p.yaw.unwrap_or(0) % 4;
                        Ok::<_, LoadError>(mesh)
                    })
                    .transpose()?,
                colour: None,
                dressing: None,
                scatter: None,
            })
        })
        .collect()
}

/// The props of the open-model folder `assets` names: every `props/*.toml` group file in name order,
/// else the one `props.toml`.
///
/// # Errors
/// Listing `props/` fails, the required props file is missing, or `shapes.csv` or a props
/// file is unreadable or invalid.
/// Rejects simultaneous `props/` and `props.toml`, mismatched group names, out-of-order or
/// duplicate group ids, and invalid prop rows (see [`parse_props`]).
pub fn load_props(assets: &OpenAssets<'_>) -> Result<Vec<PropOpenModel>, LoadError> {
    Ok(load_props_sourced(assets)?.0)
}

/// [`load_props`], with where each prop's row sits.
fn load_props_sourced(
    assets: &OpenAssets<'_>,
) -> Result<(Vec<PropOpenModel>, HashMap<u16, PropSource>), LoadError> {
    let shapes_csv = assets.open_key("shapes.csv");
    let shapes = match assets.text(&shapes_csv)? {
        Some(text) => parse_shapes(&text).map_err(|e| LoadError::at(shapes_csv.clone(), e))?,
        None => Vec::new(),
    };
    let single = assets.open_key("props.toml");
    let listed = assets.list(&assets.open_key("props/"))?;
    let mut sources = HashMap::new();
    if listed.is_empty() {
        let text = assets.required_text(&single)?;
        let at = |e: LoadError| LoadError::at(single.clone(), e);
        let file: PropsFile = toml::from_str(&text).map_err(|e| at(LoadError::from(e)))?;
        prop_sources(&mut sources, "props.toml", &text, &file);
        let props = props_of(file, &shapes, &mut HashMap::new()).map_err(at)?;
        return Ok((props, sources));
    }
    if assets.bytes(&single)?.is_some() {
        return Err(LoadError::message(format!(
            "{}: both props/ and props.toml; keep one",
            assets.open
        )));
    }
    let paths: Vec<String> = listed
        .into_iter()
        .filter(|p| p.rsplit_once('.').is_some_and(|(_, ext)| ext == "toml"))
        .collect();
    let mut props = Vec::new();
    let mut home: HashMap<u16, String> = HashMap::new();
    let mut built = HashMap::new();
    for path in &paths {
        let name = path.rsplit('/').next().unwrap_or_default().to_owned();
        let stem = name.strip_suffix(".toml").unwrap_or(&name).to_owned();
        let at = |e: LoadError| LoadError::at(path.clone(), e);
        let text = assets.required_text(path)?;
        let file: PropsFile = toml::from_str(&text).map_err(|e| at(LoadError::from(e)))?;
        if file.group.as_deref() != Some(stem.as_str()) {
            return Err(at(LoadError::message(format!(
                "group must be {stem:?}, found {:?}",
                file.group
            ))));
        }
        let ids: Vec<u16> = file.prop.iter().map(|p| p.id).collect();
        let backwards = ids.windows(2).find_map(|pair| match *pair {
            [a, b] if a >= b => Some((a, b)),
            _ => None,
        });
        if let Some((a, b)) = backwards {
            return Err(at(LoadError::message(format!(
                "ids out of order: {a:#06x} before {b:#06x}"
            ))));
        }
        for &id in &ids {
            if let Some(other) = home.insert(id, name.clone()) {
                return Err(LoadError::message(format!(
                    "prop {id:#06x} is in both {other} and {name}"
                )));
            }
        }
        let below = path.strip_prefix(assets.open.as_ref()).unwrap_or(path);
        prop_sources(&mut sources, below, &text, &file);
        props.extend(props_of(file, &shapes, &mut built).map_err(at)?);
    }
    Ok((props, sources))
}

/// Adds the `[[prop]]` rows of `file`, parsed from `text`, to `sources`.
fn prop_sources(sources: &mut HashMap<u16, PropSource>, name: &str, text: &str, file: &PropsFile) {
    let lines = row_lines(text, "prop", file.prop.len());
    for (row, line) in file.prop.iter().zip(lines) {
        let row_ref = RowRef {
            file: name.to_owned(),
            line,
        };
        let source = PropSource {
            row: row_ref,
            generator: row.generator.clone(),
        };
        sources.insert(row.id, source);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{default_dir, dir_assets, read_open_models, read_props};
    use stunt_core::contracts::shape::{NodeKind, SodModelIr, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE};

    #[test]
    fn the_committed_files_parse() {
        let open_model = read_open_models(&default_dir()).expect("committed open model");
        let f = &open_model.features;
        assert_eq!(
            (f.grids.len(), f.runways.len(), f.rails.len(), f.boxes.len()),
            (2, 4, 2, 2)
        );
        assert!(
            f.roads.len() > 100 && f.lots.len() > 10,
            "layer 1 (#1894) is present"
        );
        assert!((f.coast.radius - 9200.0).abs() < f32::EPSILON);
        assert!(open_model.props.len() > 50);
    }

    /// `read_props` of a scratch folder holding `files` under `props/` (and `props.toml` when
    /// `single`), named for `case`.
    fn read_scratch_props(
        case: &str,
        files: &[(&str, &str)],
        single: bool,
    ) -> Result<usize, LoadError> {
        let dir =
            std::env::temp_dir().join(format!("stunt-reel-props-{case}-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(dir.join("props"))?;
        for (name, text) in files {
            std::fs::write(dir.join("props").join(name), text)?;
        }
        if single {
            std::fs::write(dir.join("props.toml"), "")?;
        }
        let read = read_props(&dir).map(|props| props.len());
        drop(std::fs::remove_dir_all(&dir));
        read
    }

    #[test]
    fn group_files_read_together_and_refuse_a_misplaced_row() {
        let row = |id: &str| format!("[[prop]]\nid = {id}\nmin = [0, 0, 0]\nmax = [1, 1, 1]\n");
        let a = format!("group = \"a\"\n{}{}", row("0x0101"), row("0x0102"));
        let b = format!("group = \"b\"\n{}", row("0x0103"));
        assert_eq!(
            read_scratch_props("ok", &[("a.toml", &a), ("b.toml", &b)], false)
                .expect("grouped props read"),
            3,
            "three props read together"
        );

        let twice = format!("group = \"b\"\n{}", row("0x0102"));
        let err = read_scratch_props("twice", &[("a.toml", &a), ("b.toml", &twice)], false);
        assert!(
            err.unwrap_err()
                .to_string()
                .contains("0x0102 is in both a.toml and b.toml")
        );

        let named = read_scratch_props("named", &[("c.toml", &a)], false).unwrap_err();
        assert!(named.to_string().contains("group must be \"c\""), "{named}");

        let order = format!("group = \"a\"\n{}{}", row("0x0102"), row("0x0101"));
        let order = read_scratch_props("order", &[("a.toml", &order)], false).unwrap_err();
        assert!(order.to_string().contains("ids out of order"), "{order}");

        let both = read_scratch_props("both", &[("a.toml", &a)], true).unwrap_err();
        assert!(
            both.to_string().contains("both props/ and props.toml"),
            "{both}"
        );
    }

    #[test]
    fn a_shapes_row_cut_before_a_required_column_is_an_error() {
        let header = "id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,tris,near\n";
        for (row, column) in [
            ("0x0101", "min_x"),
            ("0x0101,GAME,-1,0,-2,1,0", "max_z"),
            ("0x0101,GAME,-1,0,-2,1,0,2", "lift"),
            ("0x0101,GAME,-1,0,-2,1,0,2,0", "family"),
        ] {
            let error = parse_shapes(&format!("{header}{row}\n")).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!("row 2: no {column} field"),
                "{row}"
            );
        }
        for row in ["0x0101,GAME,,,,,,,,", "0x0101,GAME,-1,0,-2,1,0,2,0,gray"] {
            let shapes = parse_shapes(&format!("{header}{row}\n")).expect(row);
            assert_eq!((shapes[0].tris, shapes[0].near), (None, 0), "{row}");
        }
    }

    #[test]
    fn a_boxless_row_takes_its_lifted_shapes_box() {
        let shapes = parse_shapes(concat!(
            "id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,category\n",
            "0x0101,VEHICLES,-1,-0.5,-2,1,0.5,2,0.50,gray,\n",
            "0x0102,VEHICLES,-1,0,-2,1,0,2,0.00,gray,\n",
            "0x0103,VEHICLES,,,,,,,,gray,\n",
        ))
        .expect("shapes");
        let props = parse_props("[[prop]]\nid = 0x0101\n[[prop]]\nid = 0x0102\n", &shapes)
            .expect("boxless rows parse");
        assert_eq!(
            (props[0].min, props[0].max),
            ([-1.0, 0.0, -2.0], [1.0, 1.0, 2.0])
        );
        assert_eq!(
            (props[1].min, props[1].max),
            ([-1.0, -0.05, -2.0], [1.0, 0.05, 2.0])
        );
        for (row, words) in [
            ("[[prop]]\nid = 0x0103\n", "no shapes.csv box"),
            ("[[prop]]\nid = 0x0104\n", "no shapes.csv box"),
            ("[[prop]]\nid = 0x0101\nplane = \"jet\"\n", "plane row"),
            (
                "[[prop]]\nid = 0x0101\nmin = [0, 0, 0]\n",
                "both min and max",
            ),
        ] {
            let err = parse_props(row, &shapes).unwrap_err();
            assert!(err.to_string().contains(words), "{err}");
        }
    }

    /// A rider row reads its defaults and refuses an unknown key (#2012); a rider's own rider
    /// parses and the builder drops it (`a_rider_adds_parts_above_the_host_inside_its_box`).
    #[test]
    fn a_rider_parses_with_defaults_and_refuses_unknown_keys() {
        let row = "[rider]\nalong = [0.1, 0.6]\nspan = 0.4\nheight = 0.3\n[rider.plane]\n";
        let spec: PlaneSpec = toml::from_str(row).expect("rider parses");
        let rider = spec.rider.expect("a rider");
        assert_eq!((rider.gap, rider.struts), (0.0, 0));
        assert!(rider.plane.rider.is_none());
        let wrong = row.replace("span = 0.4", "span = 0.4\nwidth = 1");
        let err = toml::from_str::<PlaneSpec>(&wrong).unwrap_err();
        assert!(err.to_string().contains("width"), "{err}");
    }

    #[test]
    fn a_row_takes_class_and_flags_by_default() {
        let props = parse_props(
            "[[prop]]\nid = 0x0101\nmin = [0, 0, 0]\nmax = [1, 1, 1]\n",
            &[],
        )
        .expect("bare row parses");
        assert_eq!(props[0].class, PropClass::Other);
        assert!(!props[0].solid && !props[0].pass_through && !props[0].flat && !props[0].sprite);
    }

    #[test]
    fn water_parses_as_polylines() {
        let text = "[coast]\ncentre = [0, 0]\nradius = 10\n[[water]]\npoints = [[0, 0], [10, 0]]\nwidth = 12\n";
        let f = parse_island_features(text).expect("parses");
        assert_eq!(f.water.len(), 1);
        let one =
            "[coast]\ncentre = [0, 0]\nradius = 10\n[[water]]\npoints = [[0, 0]]\nwidth = 12\n";
        let err = parse_island_features(one).expect_err("one point");
        assert!(err.to_string().contains("water needs 2 points"), "{err}");
    }

    #[test]
    fn a_zero_width_is_refused_by_name() {
        let text = "[coast]\ncentre = [0, 0]\nradius = 10\n[[runway]]\nends = [[0, 0], [1, 0]]\nwidth = 0\n";
        let err = parse_island_features(text).unwrap_err();
        assert!(err.to_string().contains("runway width"), "{err}");
    }

    #[test]
    fn a_road_and_a_lot_parse() {
        let text = "[coast]\ncentre = [0, 0]\nradius = 10\n[[road]]\npoints = [[0, 0], [10, 0], [20, 5]]\nwidth = 4\n[[lot]]\nends = [[0, 0], [20, 0]]\nwidth = 30\n";
        let f = parse_island_features(text).expect("road and lot parse");
        assert_eq!(f.roads.len(), 1);
        assert_eq!(f.roads[0].points.len(), 3);
        assert_eq!(f.roads[0].width, 4.0);
        assert_eq!(f.lots.len(), 1);
        assert_eq!(f.lots[0].ends, [[0.0, 0.0], [20.0, 0.0]]);
        assert_eq!(f.lots[0].width, 30.0);
    }

    #[test]
    fn a_road_needs_two_points() {
        let text =
            "[coast]\ncentre = [0, 0]\nradius = 10\n[[road]]\npoints = [[0, 0]]\nwidth = 4\n";
        let err = parse_island_features(text).unwrap_err();
        assert!(err.to_string().contains("road needs 2 points"), "{err}");
    }

    #[test]
    fn a_zero_lot_width_is_refused_by_name() {
        let text =
            "[coast]\ncentre = [0, 0]\nradius = 10\n[[lot]]\nends = [[0, 0], [1, 0]]\nwidth = 0\n";
        let err = parse_island_features(text).unwrap_err();
        assert!(err.to_string().contains("lot width"), "{err}");
    }

    #[test]
    fn a_prop_with_min_over_max_is_refused() {
        let text = "[[prop]]\nid = 1\nmin = [1, 0, 0]\nmax = [0, 1, 1]\nclass = \"car\"\nsolid = false\npass_through = false\nflat = false\nsprite = false\n";
        let err = parse_props(text, &[]).unwrap_err();
        assert!(err.to_string().contains("exceeds"), "{err}");
    }

    #[test]
    fn a_plane_kind_parses_and_an_unknown_one_is_refused() {
        let row = |plane: &str| {
            format!(
                "[[prop]]\nid = 1\nmin = [0, 0, 0]\nmax = [1, 1, 1]\nclass = \"plane\"\nsolid = false\npass_through = false\nflat = false\nsprite = false\nplane = \"{plane}\"\n"
            )
        };
        let props = parse_props(&row("prop"), &[]).expect("prop parses");
        assert_eq!(
            props.first().and_then(|p| p.plane.clone()),
            Some(PlaneKind::Prop.spec())
        );
        let err = parse_props(&row("glider"), &[]).unwrap_err();
        assert!(err.to_string().contains("unknown plane"), "{err}");
    }

    #[test]
    fn rows_sharing_a_generator_keep_their_own_yaw() {
        let row = |id: u16, yaw: u8| {
            format!(
                "[[prop]]\nid = {id}\nmin = [0, 0, 0]\nmax = [1, 1, 1]\nclass = \"car\"\nsolid = true\npass_through = false\nflat = false\nsprite = false\ngenerator = \"lot:church\"\nyaw = {yaw}\n"
            )
        };
        let props = parse_props(&format!("{}{}", row(1, 1), row(2, 3)), &[]).expect("props parse");
        let mut built = generator_mesh("lot:church").expect("a generator");
        for (prop, yaw) in props.iter().zip([1, 3]) {
            built.yaw_quarters = yaw;
            assert_eq!(prop.mesh.as_ref(), Some(&built));
        }
    }

    #[test]
    fn a_plane_row_replaces_its_props_preset() {
        let row = "[[prop]]\nid = 0x7F04\nmin = [0, 0, 0]\nmax = [1, 1, 1]\nclass = \"plane\"\nsolid = false\npass_through = false\nflat = false\nsprite = false\nplane = \"prop\"\n";
        let mut props = parse_props(row, &[]).expect("prop parses");
        let planes = "[[plane]]\nid = 0x7F04\naircraft = \"triplane\"\ngear = \"none\"\n[[plane.wings]]\nmount = 0.5\nalong = 0.7\nspan = 1.0\nchord = [0.2, 0.2]\n";
        apply_planes(&mut props, planes).expect("plane row parses");
        let spec = props[0].plane.as_ref().expect("a spec");
        assert_eq!(spec.wings.len(), 1);
        assert!(spec.fuselage.is_none());
        let err = apply_planes(&mut props, "[[plane]]\nid = 9\n").unwrap_err();
        assert!(err.to_string().contains("no prop"), "{err}");
        let err = apply_planes(&mut props, "[[plane]]\nid = 0x7F04\nwingz = 1\n").unwrap_err();
        assert!(err.to_string().contains("unknown field"), "{err}");
        let err = apply_planes(
            &mut props,
            "[[plane]]\nid = 0x7F04\n[[plane]]\nid = 0x7F04\n",
        )
        .unwrap_err();
        assert!(err.to_string().contains("twice"), "{err}");
    }

    /// The signed volume of each closed part of `shape`'s undecalled mesh, in emission order:
    /// a part ends where every edge has been walked once each way. Wheel discs are no solid.
    fn part_volumes(shape: &SodModelIr) -> Vec<f32> {
        let index_count = shape
            .nodes
            .iter()
            .find_map(|n| match n.kind {
                NodeKind::Mesh {
                    index_count,
                    is_decal: false,
                    ..
                } => Some(index_count),
                _ => None,
            })
            .expect("a mesh node");
        let mut open = HashMap::new();
        let mut volume = 0.0;
        let mut parts = Vec::new();
        for triangle in shape.indices[..index_count as usize].as_chunks::<3>().0 {
            let corners = triangle.map(|i| &shape.vertices[i as usize]);
            if corners.iter().any(|v| v.flags & VERTEX_FLAG_DISC != 0) {
                continue;
            }
            let [a, b, c] = corners.map(|v| v.position);
            let key = |p: [f32; 3]| p.map(|v| (v * 1e4).round().to_bits());
            let [ka, kb, kc] = [a, b, c].map(key);
            if ka == kb || kb == kc || kc == ka {
                continue;
            }
            for (from, to) in [(ka, kb), (kb, kc), (kc, ka)] {
                let (edge, step) = if from < to {
                    ((from, to), 1)
                } else {
                    ((to, from), -1)
                };
                let walked = open.entry(edge).or_insert(0);
                *walked += step;
                if *walked == 0 {
                    open.remove(&edge);
                }
            }
            volume += (a[0] * (b[1] * c[2] - b[2] * c[1])
                + a[1] * (b[2] * c[0] - b[0] * c[2])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6.0;
            if open.is_empty() {
                parts.push(volume);
                volume = 0.0;
            }
        }
        assert!(open.is_empty(), "{}: a part never closes", shape.name);
        parts
    }

    /// The renderer keeps faces wound clockwise seen from outside, so an outward-facing part's
    /// signed volume is negative.
    #[test]
    fn every_plane_part_faces_outward() {
        let open_model = read_open_models(&default_dir()).expect("committed open models load");
        let planes: Vec<_> = open_model
            .props
            .iter()
            .filter(|p| p.plane.is_some())
            .cloned()
            .collect();
        // The presets stand in for a plane with no row.
        let presets = [PlaneKind::Prop, PlaneKind::Jet].map(|kind| {
            let mut p = planes[0].clone();
            p.plane = Some(kind.spec());
            p
        });
        let mut parts = 0;
        for p in planes.iter().chain(&presets) {
            let volumes = part_volumes(&stunt_core::world::open_model_shape(p));
            // A tail of no chord is flat and encloses nothing.
            let inside_out = volumes.iter().filter(|&&v| v > 1e-7).count();
            assert_eq!(
                inside_out,
                0,
                "{:#06x}: {inside_out} of {} parts are inside out",
                p.id,
                volumes.len()
            );
            parts += volumes.len();
        }
        assert!(parts >= 400, "{parts}");
    }

    /// A part's edge uses, one way and the other, its signed volume and its bounds.
    #[derive(Default)]
    struct Part {
        edges: HashMap<(usize, usize), [u32; 2]>,
        origin: Option<[f64; 3]>,
        volume: f64,
        reach: f64,
    }

    /// The first corner of the part `at` belongs to.
    fn root(parent: &mut [usize], mut at: usize) -> usize {
        while parent[at] != at {
            parent[at] = parent[parent[at]];
            at = parent[at];
        }
        at
    }

    /// How many closed parts of `shape`'s undecalled mesh are inside out or wound both ways. A
    /// part is the triangles joined by shared corners, and is closed when two triangles share
    /// each edge; an open sheet has no outside and is skipped.
    fn inward_parts(shape: &SodModelIr) -> (usize, usize) {
        let mut parent: Vec<usize> = Vec::new();
        let (offset, count) = shape
            .nodes
            .iter()
            .find_map(|n| match n.kind {
                NodeKind::Mesh {
                    index_offset,
                    index_count,
                    is_decal: false,
                    ..
                } => Some((index_offset as usize, index_count as usize)),
                _ => None,
            })
            .expect("a mesh node");
        let mut welds = HashMap::new();
        let mut triangles = Vec::new();
        for t in shape.indices[offset..offset + count].as_chunks::<3>().0 {
            let corners = t.map(|i| &shape.vertices[i as usize]);
            // Wheel discs and lamps are no solid.
            if corners
                .iter()
                .any(|v| v.flags & (VERTEX_FLAG_DISC | VERTEX_FLAG_LINE) != 0)
            {
                continue;
            }
            let at = corners.map(|v| v.position.map(f64::from));
            let ids = at.map(|p| {
                let key = p.map(|v| ((v * 1e4).round() + 0.0).to_bits());
                *welds.entry(key).or_insert_with(|| {
                    parent.push(parent.len());
                    parent.len() - 1
                })
            });
            let [a, b, c] = ids;
            if a == b || b == c || c == a {
                continue;
            }
            for (from, to) in [(a, b), (b, c)] {
                let (from, to) = (root(&mut parent, from), root(&mut parent, to));
                parent[from] = to;
            }
            triangles.push((ids, at));
        }
        let mut parts: HashMap<usize, Part> = HashMap::new();
        for ([ia, ib, ic], at) in triangles {
            let part = parts.entry(root(&mut parent, ia)).or_default();
            for (from, to) in [(ia, ib), (ib, ic), (ic, ia)] {
                part.edges.entry((from.min(to), from.max(to))).or_default()
                    [usize::from(from < to)] += 1;
            }
            let o = *part.origin.get_or_insert(at[0]);
            let [a, b, c] = at.map(|p| [p[0] - o[0], p[1] - o[1], p[2] - o[2]]);
            part.reach = [a, b, c]
                .iter()
                .flatten()
                .fold(part.reach, |r, v| r.max(v.abs()));
            part.volume += (a[0] * (b[1] * c[2] - b[2] * c[1])
                + a[1] * (b[2] * c[0] - b[0] * c[2])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6.0;
        }
        parts
            .values()
            .filter(|p| p.edges.values().all(|[a, b]| a + b == 2))
            .fold((0, 0), |(closed, inward), p| {
                let mixed = p.edges.values().any(|&uses| uses != [1, 1]);
                // Drawn faces wind clockwise seen from outside, so an outward part is negative.
                let bad = mixed || p.volume > 1e-9 * p.reach.powi(3);
                (closed + 1, inward + usize::from(bad))
            })
    }

    /// Hills with a closed part wound both ways: none, since the crag turf wedges were
    /// redrawn with every closed part facing outward.
    const MIXED_WINDING: [u16; 0] = [];

    #[test]
    fn every_closed_part_of_an_open_model_faces_outward() {
        let open_model = read_open_models(&default_dir()).expect("committed open models load");
        let (mut closed, mut failing) = (0, Vec::new());
        for p in open_model.all(Role::Actor) {
            let shape = stunt_core::world::open_model_shape(&p);
            if !shape
                .nodes
                .iter()
                .any(|n| matches!(n.kind, NodeKind::Mesh { .. }))
            {
                continue;
            }
            let (parts, inward) = inward_parts(&shape);
            closed += parts;
            if inward > 0 {
                failing.push(p.id);
            }
        }
        failing.sort_unstable();
        assert_eq!(failing, MIXED_WINDING, "{failing:04x?}");
        assert!(closed >= 13_000, "{closed}");
    }

    /// The olive ramp's ends snap to blue-grey and to wood brown on the island (#3199).
    #[test]
    fn every_olive_plane_face_draws_olive_on_the_island() {
        let open = read_open_models(&default_dir()).expect("committed open models load");
        let out = open
            .palette
            .as_ref()
            .expect("data/open/palette.toml")
            .apply(&MODE_13H_PALETTE);
        let mut olive = 0;
        for p in open.props.iter().filter(|p| p.plane.is_some()) {
            let shape = stunt_core::world::open_model_shape(p);
            // Panel lines are drawn darker on purpose, so only the parts count.
            let parts = shape.nodes.iter().find_map(|n| match n.kind {
                NodeKind::Mesh {
                    vertex_offset,
                    is_decal: true,
                    ..
                } => Some(vertex_offset as usize),
                _ => None,
            });
            for v in shape.vertices.iter().take(parts.unwrap_or(usize::MAX)) {
                let i = usize::from(v.palette_index);
                if !(96..=127).contains(&i) {
                    continue;
                }
                olive += 1;
                let (r, g, b) = out[i];
                assert!(
                    b < g && r.abs_diff(g) <= 8,
                    "{:#06x}: entry {i} draws {:?}",
                    p.id,
                    out[i]
                );
            }
        }
        assert!(olive > 0, "no olive plane");
    }

    #[test]
    fn every_committed_plane_fits_its_box() {
        let open_model = read_open_models(&default_dir()).expect("committed open models load");
        let planes: Vec<_> = open_model
            .props
            .iter()
            .filter(|p| p.plane.is_some())
            .collect();
        assert!(planes.len() >= 45, "{}", planes.len());
        for p in planes {
            let shape = stunt_core::world::open_model_shape(p);
            let decals = shape.nodes.iter().find_map(|n| match n.kind {
                NodeKind::Mesh {
                    vertex_offset,
                    is_decal: true,
                    ..
                } => Some(vertex_offset as usize),
                _ => None,
            });
            for (at, v) in shape.vertices.iter().enumerate() {
                // Markings stand 1 cm off their part, so they may reach that far out.
                let slack = if decals.is_some_and(|d| at >= d) {
                    0.011
                } else {
                    1e-3
                };
                let inside = (0..3).all(|i| {
                    p.min[i] - slack <= v.position[i] && v.position[i] <= p.max[i] + slack
                });
                assert!(
                    inside,
                    "{:#06x}: {:?} outside {:?}..{:?}",
                    p.id, v.position, p.min, p.max
                );
            }
        }
    }

    #[test]
    fn a_generator_parses_and_an_unknown_one_is_refused() {
        let row = |generator: &str| {
            format!(
                "[[prop]]\nid = 1\nmin = [0, 0, 0]\nmax = [1, 1, 1]\nclass = \"other\"\nsolid = false\npass_through = false\nflat = false\nsprite = false\ngenerator = \"{generator}\"\n"
            )
        };
        let props =
            parse_props(&row("person:standing:brown"), &[]).expect("person:standing:brown parses");
        assert!(
            props.first().is_some_and(|p| p.mesh.is_some()),
            "person:standing:brown has a mesh"
        );
        let err = parse_props(&row("nope"), &[]).unwrap_err();
        assert!(err.to_string().contains("unknown generator"), "{err}");
        let turned = parse_props(&format!("{}yaw = 3\n", row("person:standing:brown")), &[])
            .expect("yaw parses");
        assert_eq!(
            turned
                .first()
                .and_then(|p| p.mesh.as_ref())
                .map(|m| m.yaw_quarters),
            Some(3),
            "yaw turns the generator's mesh"
        );
        let err = parse_props(
            &row("person:standing:brown")
                .replace("generator = \"person:standing:brown\"", "yaw = 1"),
            &[],
        )
        .unwrap_err();
        assert!(err.to_string().contains("yaw needs a generator"), "{err}");
    }

    #[test]
    fn a_hide_inside_box_parses_and_a_reversed_one_is_refused() {
        let row = |value: &str| {
            format!("[[prop]]\nid = 1\nmin = [0, 0, 0]\nmax = [1, 1, 1]\nhide_inside = {value}\n")
        };
        let props = parse_props(&row("{ min = [0, 0, 0], max = [1, 0.5, 1] }"), &[]).unwrap();
        assert_eq!(
            props.first().and_then(|p| p.hide_inside),
            Some([[0.0; 3], [1.0, 0.5, 1.0]])
        );
        let err = parse_props(&row("{ min = [0, 0, 0], max = [1, -1, 1] }"), &[]).unwrap_err();
        assert!(err.to_string().contains("hide_inside"), "{err}");
    }

    /// One lookup, in order: a `props/` row (its model, else its box, as written), then the
    /// `shapes.csv` box in its family's colour, lifted only for scenery; a blank row draws
    /// nothing, as scenery not at all and as an actor an empty box.
    #[test]
    fn the_lookup_takes_the_props_row_then_the_catch_all_box() {
        let props = parse_props(
            "[[prop]]\nid = 0x0101\nmin = [-1.0, 0.0, -2.0]\nmax = [1.0, 1.0, 2.0]\nclass = \"car\"\nsolid = true\npass_through = false\nflat = false\nsprite = false\n",
            &[],
        )
        .expect("props");
        let shapes = parse_shapes(concat!(
            "id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,category\n",
            "0x0101,VEHICLES,-9,-9,-9,9,9,9,0.50,gray,\n",
            "0x0102,SCENERY1,-2.00,-1.00,-3.00,2.00,1.00,3.00,5.00,grass,building\n",
            "0x0103,SCENERY1,-4,0,-4,4,0,4,0,sand,flat piece\n",
            "0x0202,SCENERY1,,,,,,,,,hill\n",
        ))
        .expect("shapes");
        let open = OpenModels {
            features: parse_island_features("[coast]\ncentre = [0, 0]\nradius = 10\n")
                .expect("features"),
            props,
            shapes,
            hills: Vec::new(),
            cels: HashMap::new(),
            palette: None,
            origins: Vec::new(),
        };
        let car = open.lookup(0x0101, Role::Scenery).expect("props row");
        assert_eq!(
            (car.class, car.max, car.colour),
            (PropClass::Car, [1.0, 1.0, 2.0], None)
        );
        // A film actor stands at its origin: the row's box loses the lift it holds.
        let car = open.lookup(0x0101, Role::Actor).expect("props row");
        assert_eq!((car.min, car.max), ([-1.0, -0.5, -2.0], [1.0, 0.5, 2.0]));
        let scenery = open.lookup(0x0102, Role::Scenery).expect("catch-all");
        assert_eq!(
            (scenery.min, scenery.max),
            ([-2.0, 4.0, -3.0], [2.0, 6.0, 3.0])
        );
        assert_eq!(scenery.colour, Some(family_colour("grass")));
        let actor = open.lookup(0x0102, Role::Actor).expect("catch-all");
        assert_eq!(
            (actor.min, actor.max),
            ([-2.0, -1.0, -3.0], [2.0, 1.0, 3.0])
        );
        assert!(open.lookup(0x0103, Role::Scenery).expect("flat").flat);
        assert_eq!(open.lookup(0x0202, Role::Scenery), None);
        assert_eq!(open.lookup(0x7777, Role::Actor), None);
        let ids = |props: &[PropOpenModel]| props.iter().map(|p| p.id).collect::<Vec<_>>();
        assert_eq!(ids(&open.all(Role::Scenery)), [0x0101, 0x0102, 0x0103]);
        let actors = open.actors();
        assert_eq!(ids(&actors), [0x0101, 0x0102, 0x0103, 0x0202]);
        assert_eq!(actors[3].max, [0.0; 3]);
        // A film takes only the ids it wants, blank actor rows included.
        let wanted = |id: u16| matches!(id, 0x0102 | 0x0202);
        assert_eq!(ids(&open.all_among(Role::Scenery, wanted)), [0x0102]);
        assert_eq!(ids(&open.actors_among(wanted)), [0x0102, 0x0202]);
    }

    /// An asymmetric partial exact-bounds mesh keeps its local shape, lands on the prop box's
    /// floor centre, and loses the actor lift only for `Role::Actor`, through both placement
    /// paths.
    #[test]
    fn exact_bounds_actor_lift_places_the_same_through_fitted_and_shape() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.2, 0.1, -0.4], [1.2, 0.1, -0.4], [0.2, 0.9, 0.6]], 40)],
            corner_normals: vec![[[0.0, 1.0, 0.0]; 3]],
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let prop = PropOpenModel {
            id: 0x0101,
            min: [10.0, 4.0, -3.0],
            max: [14.0, 8.0, 1.0],
            class: PropClass::Building,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            mesh: Some(mesh),
            colour: None,
            dressing: None,
            scatter: None,
        };
        let open = OpenModels {
            features: parse_island_features("[coast]\ncentre = [0, 0]\nradius = 10\n")
                .expect("features"),
            props: vec![prop],
            shapes: vec![ShapeRow {
                id: 0x0101,
                bounds: None,
                lift: 0.5,
                family: String::new(),
                tris: None,
                near: 0,
                films_create: None,
                line: 2,
            }],
            hills: Vec::new(),
            cels: HashMap::new(),
            palette: None,
            origins: Vec::new(),
        };
        let scenic = open.lookup(0x0101, Role::Scenery).expect("scenery prop");
        let actor = open.lookup(0x0101, Role::Actor).expect("actor prop");
        assert_eq!(scenic.min, [10.0, 4.0, -3.0]);
        assert_eq!(actor.min, [10.0, 3.5, -3.0]);
        let first = |p: &PropOpenModel| {
            p.mesh
                .as_ref()
                .expect("mesh")
                .fitted(p.min, p.max)
                .triangles[0]
                .0[0]
        };
        let scenic_placed = first(&scenic);
        let actor_placed = first(&actor);
        for (got, want) in scenic_placed.iter().zip([12.2, 4.1, -1.4]) {
            assert!((*got - want).abs() < 1e-5, "{scenic_placed:?}");
        }
        for (got, want) in actor_placed.iter().zip([12.2, 3.6, -1.4]) {
            assert!((*got - want).abs() < 1e-5, "{actor_placed:?}");
        }
        let shape_vertex = |p: &PropOpenModel| {
            stunt_core::world::open_model_shape(p)
                .vertices
                .first()
                .expect("a vertex")
                .position
        };
        let scenic_shape = shape_vertex(&scenic);
        let actor_shape = shape_vertex(&actor);
        for (got, want) in scenic_shape.iter().zip([12.2, 4.1, -1.4]) {
            assert!((*got - want).abs() < 1e-5, "{scenic_shape:?}");
        }
        for (got, want) in actor_shape.iter().zip([12.2, 3.6, -1.4]) {
            assert!((*got - want).abs() < 1e-5, "{actor_shape:?}");
        }
    }

    /// The hills films pass only through the empty part of (map-contacts survey, issue #1966).
    const BOX_ONLY_HILLS: [u16; 14] = [
        0x0213, 0x02A5, 0x02A6, 0x03DA, 0x0401, 0x042A, 0x0443, 0x0445, 0x0446, 0x0447, 0x0448,
        0x05DE, 0x05E8, 0x05EE,
    ];

    #[test]
    fn no_box_only_hill_draws_as_a_catch_all_box() {
        let open = read_open_models(&default_dir()).expect("committed open models");
        for id in BOX_ONLY_HILLS {
            let row = open.props.iter().find(|p| p.id == id);
            let row = row.unwrap_or_else(|| panic!("{id:#06x} has no props/ row"));
            assert!(row.mesh.is_some(), "{id:#06x} draws a generator");
            assert!(!row.solid, "{id:#06x} is not solid");
        }
    }

    #[test]
    fn the_committed_hills_cover_every_blank_hill_row_and_bad_rows_are_refused() {
        let open = read_open_models(&default_dir()).expect("committed open models");
        let blank_hills: Vec<u16> = open
            .shapes
            .iter()
            .filter(|r| r.bounds.is_none() && matches!(r.id, 0x0202..=0x0208 | 0x0402..=0x0408))
            .map(|r| r.id)
            .collect();
        let hills: Vec<u16> = open.hills.iter().map(|h| h.id).collect();
        assert_eq!(hills, blank_hills);
        let row = "[[hill]]\nid = 1\nanchors = [1, 2]\ncolour = 3\n";
        assert!(
            parse_hills(&format!("{row}{row}"))
                .unwrap_err()
                .to_string()
                .contains("twice")
        );
        assert!(
            parse_hills("[[hill]]\nid = 1\nanchors = [1]\ncolour = 3\n")
                .unwrap_err()
                .to_string()
                .contains("two or more")
        );
        parse_hills(&format!("{row}size = 2\n")).unwrap_err();
    }

    #[test]
    fn test_parse_hills_reads_foot() {
        let hills = parse_hills(
            "[[hill]]\nid = 1\nanchors = [1, 2]\ncolour = 3\nfoot = [0.25, 0.75]\n\
             [[hill]]\nid = 2\nanchors = [3, 4]\ncolour = 5\n",
        )
        .expect("hills");
        assert_eq!(hills[0].foot, Some([0.25, 0.75]));
        assert_eq!(hills[1].foot, None);
    }

    #[test]
    fn the_committed_shapes_table_parses() {
        let open = read_open_models(&default_dir()).expect("committed open models");
        assert!(open.shapes.len() > 2000);
        assert!(open.shapes.iter().any(|r| r.bounds.is_none()));
    }

    #[test]
    fn the_committed_wires_and_pylons_let_a_plane_through() {
        let props = read_props(&default_dir()).expect("committed props");
        // Overhead wires and pylons, issue #1952: films fly under and between them.
        for id in [
            0x0411, 0x0413, 0x058C, 0x058D, 0x05A7, 0x05B3, 0x05B6, 0x05B9,
        ] {
            let p = props.iter().find(|p| p.id == id).expect("shipped row");
            assert!(!p.solid, "{id:#06x} is solid");
        }
    }

    #[test]
    fn the_committed_island_palette_loads_its_anchors() {
        let open = read_open_models(&default_dir()).expect("committed open models");
        let palette = open.palette.expect("data/open/palette.toml");
        let out = palette.apply(&MODE_13H_PALETTE);
        assert_ne!(out[..200], MODE_13H_PALETTE[..200]);
        assert_eq!(out[200..], MODE_13H_PALETTE[200..]);
    }

    #[test]
    fn the_committed_palette_takes_the_median_olive_not_grass() {
        let open = read_open_models(&default_dir()).expect("committed open models");
        let palette = open.palette.expect("data/open/palette.toml");
        // Scene entry 73 is the road median's olive (112, 96, 60) (#2240).
        let out = palette.recolour((112, 96, 60));
        // Grass greens have G well above R; an olive has them close together.
        assert!(out.1 <= out.0 + 20, "{out:?}");
    }

    /// The entries of the brown and olive ramps that snap blue, as `docs/open-models/README.md`
    /// § Colour states: the darkest are dark and low in chroma, so their nearest anchor is the
    /// blue-grey road or asphalt (#2506).
    #[test]
    fn the_darkest_browns_snap_blue_on_the_island() {
        let open = read_open_models(&default_dir()).expect("committed open models");
        let out = open
            .palette
            .expect("data/open/palette.toml")
            .apply(&MODE_13H_PALETTE);
        let blue: Vec<usize> = (64..=75)
            .chain(100..=127)
            .filter(|&i| {
                let (r, g, b) = out[i];
                b > r.max(g)
            })
            .collect();
        assert_eq!(blue, [64, 65, 100, 101, 102, 103]);
    }

    #[test]
    fn a_palette_file_with_an_unknown_field_is_refused() {
        parse_palette("anchors = []\ntint = 1").unwrap_err();
        assert_eq!(
            parse_palette("anchors = []").expect("an empty palette parses"),
            None,
            "no anchors, no palette"
        );
    }

    /// A blank or absent `films_create` is unknown, a `0` is a count, and an id no prop or hill
    /// covers takes its catch-all row's line; a blank row and an unlisted id have no origin.
    #[test]
    fn a_catch_all_row_gives_the_film_count_and_the_origin() {
        let shapes = parse_shapes(concat!(
            "id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,films_create,tris,near\n",
            "0x0101,GAME,-1,0,-1,1,1,1,0,gray,0,,\n",
            "\n",
            "0x0102,GAME,-1,0,-1,1,1,1,0,gray,7,,\n",
            "0x0103,GAME,,,,,,,,,,,\n",
        ))
        .expect("shapes");
        assert_eq!(
            shapes
                .iter()
                .map(|r| (r.films_create, r.line))
                .collect::<Vec<_>>(),
            [(Some(0), 2), (Some(7), 4), (None, 5)]
        );
        let old = parse_shapes(concat!(
            "id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift,family\n",
            "0x0101,GAME,-1,0,-1,1,1,1,0,gray\n",
        ))
        .expect("shapes without the column");
        assert_eq!(old.first().and_then(|r| r.films_create), None);
        let open = OpenModels {
            features: parse_island_features("[coast]\ncentre = [0, 0]\nradius = 10\n")
                .expect("features"),
            props: Vec::new(),
            shapes,
            hills: Vec::new(),
            cels: HashMap::new(),
            palette: None,
            origins: Vec::new(),
        };
        assert_eq!(
            open.origin(0x0102),
            Some(Origin {
                pack: String::new(),
                row: RowRef {
                    file: "shapes.csv".to_owned(),
                    line: Some(4),
                },
                via: None,
                draws: "catch-all box".to_owned(),
            })
        );
        assert_eq!(open.origin(0x0103), None);
        assert_eq!(open.origin(0x7777), None);
    }

    /// Every committed prop and hill has an origin, and each origin's lines are row headers.
    #[test]
    fn every_committed_origin_points_at_a_row_header() {
        let dir = default_dir();
        let models = read_open_models(&dir).expect("committed open models");
        let ids = models.props.iter().map(|p| p.id);
        for id in ids.chain(models.hills.iter().map(|h| h.id)) {
            assert!(models.origin(id).is_some(), "{id:#06X}");
        }
        let mut files: HashMap<String, String> = HashMap::new();
        for (id, origin) in &models.origins {
            for row in std::iter::once(&origin.row).chain(origin.via.as_ref()) {
                let text = files.entry(row.file.clone()).or_insert_with(|| {
                    std::fs::read_to_string(dir.join(&row.file)).expect("the named file reads")
                });
                let line = row
                    .line
                    .and_then(|n| text.lines().nth(n as usize - 1))
                    .unwrap_or_else(|| panic!("{id:#06X}: {row:?} has no line"));
                assert!(line.trim_start().starts_with("[["), "{id:#06X}: {line}");
            }
        }
        assert!(
            models.origins.iter().any(|(_, o)| o.via.is_some()),
            "a composite or plane leads on"
        );
    }

    /// A sprite-only shape draws its cels, not the box, pack or wireframe its row would give, and
    /// an actor with a blank row draws them too.
    #[test]
    fn an_explosion_or_smoke_shape_draws_its_cels() {
        let models = read_open_models(&default_dir()).expect("committed open models");
        for id in [0x0105, 0x0108, 0x3A80] {
            let origin = models.origin(id).unwrap_or_else(|| panic!("{id:#06X}"));
            assert_eq!(
                (origin.pack.as_str(), origin.draws.as_str(), origin.via),
                ("", "sprite cels", None),
                "{id:#06X}"
            );
            assert!(origin.row.line.is_some(), "{id:#06X}");
        }
    }

    #[test]
    fn every_paved_row_is_marked() {
        use stunt_core::contracts::shape::GroundKind;

        let (source, open) = dir_assets(&default_dir());
        let (props, sources) = load_props_sourced(&OpenAssets {
            source: &source,
            open: open.into(),
            packs: "assets/packs/".into(),
        })
        .expect("committed props");
        let (mut paved_rows, mut plain_rows) = (0, 0);
        for prop in &props {
            let generator = sources.get(&prop.id).and_then(|s| s.generator.as_deref());
            let (Some(name), Some(mesh)) = (generator, &prop.mesh) else {
                continue;
            };
            let flat = name.starts_with("flat:") && !name.starts_with("flat:footprint:");
            let mut marked = false;
            for (i, &(_, colour)) in mesh.triangles.iter().enumerate() {
                let slot = usize::from(mesh.material_slot(i));
                let ground = mesh.materials.slots().nth(slot).expect("a slot").ground;
                let expected = if flat && [38, 39, 43, 46].contains(&colour) {
                    GroundKind::Tarmac
                } else {
                    GroundKind::ByColour
                };
                assert_eq!(
                    ground, expected,
                    "{:#06X} {name}: palette {colour}",
                    prop.id
                );
                marked |= ground == GroundKind::Tarmac;
            }
            if marked {
                assert!(mesh.materials.is_empty(), "{:#06X} {name}", prop.id);
                paved_rows += 1;
            } else if flat {
                plain_rows += 1;
            }
        }
        println!("flat: rows marked {paved_rows}, plain {plain_rows}");
        assert!(paved_rows > 0);
    }
}
