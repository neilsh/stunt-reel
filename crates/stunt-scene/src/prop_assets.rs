//! Fits third-party model packs (`assets/packs/`) to open-model props.
//!
//! Each prop's model comes from the shape packs of a [`PackOrder`] (ADR 0069,
//! [`crate::packs`]), and `data/open/prop_assets.toml` adds city districts, road pieces,
//! letter glyphs and the models dressing a prop's own.
//! Each model becomes a [`OpenModelMesh`] with one palette index per triangle (`[I3]`).

use crate::assets::OpenAssets;
use crate::glb_import::{Import, Texture};
use crate::packs::{GENERATED, PackOrder, Resolved, read_packs, resolve};
use crate::provenance::{Origin, PropSources, RowRef, row_lines};
use crate::{AssetError, LoadError};

use serde::Deserialize;
use std::collections::HashMap;
use std::rc::Rc;
use stunt_core::contracts::{Activation, EmissiveMaterial, MODE_13H_PALETTE};
use stunt_core::island_palette::{IslandPalette, oklab};
use stunt_core::world::{
    District, IslandFeatures, OpenModelMesh, PropOpenModel, RoadKit, Scatter, building_masses,
    generator_mesh,
};
use stunt_gen::colour::swatch;

/// `prop_assets.toml`: island features and the `dress` rows beside a prop's own model.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AssetsFile {
    #[serde(default)]
    asset: Vec<AssetRow>,
    #[serde(default)]
    district: Vec<DistrictRow>,
    #[serde(default)]
    roads: Option<RoadsRow>,
    #[serde(default)]
    letters: Option<LettersRow>,
}

/// A table pack, `packs/<name>.toml` or a `packs/<name>/` folder ([`parse_pack_dir`]): id rows
/// of models, the composites they name, and id rows a built-in recipe builds (ADR 0069, #2449).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PackFile {
    #[serde(default)]
    pub(crate) pack: PackHeader,
    #[serde(default)]
    pub(crate) asset: Vec<AssetRow>,
    #[serde(default)]
    composite: Vec<CompositeRow>,
    #[serde(default)]
    pub(crate) recipe: Vec<RecipeRow>,
    /// Whether the pack is a folder, each recipe's rows in `<recipe>.toml`.
    #[serde(skip)]
    pub(crate) sharded: bool,
}

impl PackFile {
    /// The key, below the open-model folder, of the file holding pack `name`'s `row`.
    pub(crate) fn row_key(&self, name: &str, row: &RecipeRow) -> String {
        if self.sharded {
            format!("packs/{name}/{}.toml", row.recipe)
        } else {
            format!("packs/{name}.toml")
        }
    }
}

/// One `<recipe>.toml` of a folder pack: that recipe's rows and nothing else.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShardFile {
    #[serde(default)]
    recipe: Vec<RecipeRow>,
}

/// A prop id whose model a [`stunt_gen`] recipe builds at load time from `params`, at the
/// prop's box and its `shapes.csv` triangle budget ([`stunt_gen::budget`]).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecipeRow {
    pub(crate) id: u16,
    /// The recipe's name ([`stunt_gen::RECIPES`]).
    pub(crate) recipe: String,
    /// The seed the recipe varies the model by; the id when absent.
    #[serde(default)]
    pub(crate) seed: Option<u32>,
    /// The row's header line in its file.
    #[serde(skip)]
    pub(crate) line: Option<u32>,
    /// Half turns as quarter turns about `+y`: 0 or 2, since the model is built at its box's
    /// size and an odd turn would swap its width and length.
    #[serde(default)]
    pub(crate) yaw: u8,
    /// What the model is, as the recipe reads it.
    pub(crate) params: toml::Table,
}

/// A table pack's `[pack]` header.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PackHeader {
    /// Whether the pack's models are built in their box's orientation, so the loader turns them
    /// by their row's `yaw` alone ([`OpenModelMesh::keep_orientation`]).
    #[serde(default)]
    pub(crate) keep_orientation: bool,
}

/// Parses and checks a table pack ([`PackFile`]).
pub(crate) fn parse_pack(text: &str) -> Result<PackFile, LoadError> {
    let mut file: PackFile = toml::from_str(text)?;
    check_composites(&file.composite, &file.asset)?;
    check_pack_rows(&file.asset)?;
    check_recipe_rows(&file.recipe, &file.asset)?;
    let lines = row_lines(text, "asset", file.asset.len());
    for (row, line) in file.asset.iter_mut().zip(lines) {
        row.line = line;
    }
    let lines = row_lines(text, "composite", file.composite.len());
    for (row, line) in file.composite.iter_mut().zip(lines) {
        row.line = line;
    }
    number_recipes(text, &mut file.recipe);
    Ok(file)
}

/// Gives each of `rows`, parsed from `text`, its header line.
fn number_recipes(text: &str, rows: &mut [RecipeRow]) {
    let lines = row_lines(text, "recipe", rows.len());
    for (row, line) in rows.iter_mut().zip(lines) {
        row.line = line;
    }
}

/// Parses and checks a folder pack (#2782): `header` is its `pack.toml`, holding the `[pack]`
/// table and no rows, and `shards` each other `(key, text)` of its `*.toml`, in name order.
///
/// # Errors
/// As [`parse_pack`], each naming its file; also a row in `pack.toml`, a shard holding anything
/// but `[[recipe]]` rows, a row whose `recipe` is not its file's stem, ids not ascending in a
/// shard, and an id in two shards.
pub(crate) fn parse_pack_dir(
    header: (&str, &str),
    shards: &[(String, String)],
) -> Result<PackFile, LoadError> {
    let (header_key, header_text) = header;
    let mut file = parse_pack(header_text).map_err(|e| LoadError::at(header_key, e))?;
    if !(file.asset.is_empty() && file.composite.is_empty() && file.recipe.is_empty()) {
        return Err(LoadError::at(
            header_key,
            LoadError::message("rows belong in a <recipe>.toml beside pack.toml"),
        ));
    }
    file.sharded = true;
    for (key, text) in shards {
        let at = |e: LoadError| LoadError::at(key.clone(), e);
        let stem = key
            .rsplit('/')
            .next()
            .and_then(|f| f.strip_suffix(".toml"))
            .unwrap_or(key);
        let mut shard: ShardFile = toml::from_str(text).map_err(|e| at(LoadError::from(e)))?;
        number_recipes(text, &mut shard.recipe);
        for row in &shard.recipe {
            if row.recipe != stem {
                return Err(at(LoadError::message(format!(
                    "recipe row {:#06X} names recipe {:?}; it belongs in {}.toml",
                    row.id, row.recipe, row.recipe
                ))));
            }
        }
        if let Some((a, b)) = shard
            .recipe
            .iter()
            .zip(shard.recipe.iter().skip(1))
            .find(|(a, b)| a.id >= b.id)
        {
            return Err(at(LoadError::message(format!(
                "ids must ascend: {:#06X} comes before {:#06X}",
                a.id, b.id
            ))));
        }
        check_recipe_rows(&shard.recipe, &[]).map_err(at)?;
        for row in &shard.recipe {
            if let Some(other) = file.recipe.iter().find(|r| r.id == row.id) {
                return Err(at(LoadError::message(format!(
                    "prop {:#06X} is also named in {}.toml",
                    row.id, other.recipe
                ))));
            }
        }
        file.recipe.extend(shard.recipe);
    }
    Ok(file)
}

/// Rejects a recipe row whose recipe is unknown or does not take its params, whose yaw is
/// odd or past a turn, or whose id another row of the pack also names.
fn check_recipe_rows(rows: &[RecipeRow], assets: &[AssetRow]) -> Result<(), LoadError> {
    for (i, row) in rows.iter().enumerate() {
        let id = row.id;
        stunt_gen::check_row(&row.recipe, toml::Value::Table(row.params.clone()))
            .map_err(|e| LoadError::at(format!("recipe row {id:#06X}"), e))?;
        if row.yaw % 2 != 0 || row.yaw > 2 {
            return Err(LoadError::message(format!(
                "recipe row {id:#06X}: yaw is 0 or 2, not {}",
                row.yaw
            )));
        }
        if rows.iter().take(i).any(|r| r.id == id) || assets.iter().any(|r| r.maps(id)) {
            return Err(LoadError::message(format!(
                "prop {id:#06X} is named by two rows of the pack"
            )));
        }
    }
    Ok(())
}

/// One model of a [`CompositeRow`], placed in the box from `min` to `max` (metres).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompositePlacement {
    model: String,
    min: [f32; 3],
    max: [f32; 3],
    /// Quarter turns of the model before it is fitted to its box.
    #[serde(default)]
    yaw: u8,
}

/// A model built at load time from its `placements`, named by `models = ["composite:<name>"]` in
/// an asset row (#2207); the placements' boxes together give its extents.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompositeRow {
    name: String,
    placements: Vec<CompositePlacement>,
    /// The row's header line in its file.
    #[serde(skip)]
    line: Option<u32>,
}

/// The prefix of a `models` entry that names a [`CompositeRow`].
const COMPOSITE_PREFIX: &str = "composite:";

/// `composite`'s placements, each of `load`'s mesh fitted into its box and merged into one mesh.
/// Jointed inputs are rejected before fitting can strip their joints.
fn compose_placements(
    composite: &CompositeRow,
    mut load: impl FnMut(&CompositePlacement) -> Result<OpenModelMesh, LoadError>,
    snap: &[(u8, u8, u8); 256],
) -> Result<OpenModelMesh, LoadError> {
    let mut placed = Vec::new();
    for placement in &composite.placements {
        let mesh = load(placement)?;
        reject_jointed(&mesh)?;
        let mesh = mesh.fitted(placement.min, placement.max);
        let all = (0..mesh.triangles.len()).collect();
        placed.push((mesh, all));
    }
    merge(&placed, snap)
}

/// Rejects a jointed mesh input before a fit or merge discards its joints.
fn reject_jointed(mesh: &OpenModelMesh) -> Result<(), LoadError> {
    if mesh.joints.is_empty() {
        Ok(())
    } else {
        Err(LoadError::message(
            "cannot merge a jointed mesh into a compound model",
        ))
    }
}

/// The folder under `assets/packs/` holding one model per `letter:<token>` generator (#2110),
/// drawn in place of its wireframe floor; a token with no model keeps the floor.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LettersRow {
    dir: String,
}

/// The model file of the `letter:<token>` generator `token`, distinct on a case-insensitive file
/// system: `upper-A.glb`, `lower-a.glb`, `digit-0.glb`, else `<token>.glb`
/// (`python/scripts/letter_glbs.py` writes the same names).
fn letter_file(token: &str) -> String {
    let mut chars = token.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_uppercase() => format!("upper-{c}.glb"),
        (Some(c), None) if c.is_ascii_lowercase() => format!("lower-{c}.glb"),
        (Some(c), None) if c.is_ascii_digit() => format!("digit-{c}.glb"),
        _ => format!("{token}.glb"),
    }
}

/// Each prop id of the open model folder `dir` whose `generator` is `letter:<token>`, with its
/// token, read from `props/*.toml` or `props.toml`.
fn letter_tokens(assets: &OpenAssets<'_>) -> Result<HashMap<u16, String>, LoadError> {
    let mut files = assets.list(&assets.open_key("props/"))?;
    files.push(assets.open_key("props.toml"));
    let mut tokens = HashMap::new();
    for path in files
        .iter()
        .filter(|p| p.rsplit_once('.').is_some_and(|(_, ext)| ext == "toml"))
    {
        let Some(text) = assets.text(path)? else {
            continue;
        };
        let value: toml::Table =
            toml::from_str(&text).map_err(|e| LoadError::at(path.clone(), e))?;
        let rows = value.get("prop").and_then(toml::Value::as_array);
        for row in rows.into_iter().flatten() {
            let id = row.get("id").and_then(toml::Value::as_integer);
            let token = row
                .get("generator")
                .and_then(toml::Value::as_str)
                .and_then(|g| g.strip_prefix("letter:"));
            if let (Some(id), Some(token)) = (id.and_then(|i| u16::try_from(i).ok()), token) {
                tokens.insert(id, token.to_owned());
            }
        }
    }
    Ok(tokens)
}

/// The road pieces grid streets and free roads draw as (#1880), each a model path.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoadsRow {
    straight: String,
    bend: String,
    junction: String,
    crossroad: String,
}

/// Buildings for one city grid of `features.toml`, by its 0-based order there.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DistrictRow {
    grid: usize,
    models: Vec<String>,
    lots: u8,
    height: [f32; 2],
    width: f32,
    #[serde(default)]
    tint: Option<[u8; 3]>,
    /// Textures under `assets/packs/` each model is also drawn with, beside its own, so the lots
    /// mix a kit's colour variations.
    #[serde(default)]
    textures: Vec<String>,
}

/// One mapping row: prop ids to models under `assets/packs/`, a pack's model for them or, with
/// `dress`, a model beside theirs.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AssetRow {
    /// The row's header line in its file.
    #[serde(skip)]
    pub(crate) line: Option<u32>,
    #[serde(default)]
    pub(crate) id: Option<u16>,
    /// Several prop ids the row maps alike, in place of one `id`.
    #[serde(default)]
    pub(crate) ids: Vec<u16>,
    pub(crate) models: Vec<String>,
    #[serde(default)]
    pub(crate) yaw: u8,
    /// Whether each building mass of the prop's generator mesh takes the one of `models` that
    /// fits it best, the rest of that mesh (ground, plazas) staying, instead of one model filling
    /// the box (#2164).
    #[serde(default)]
    split: bool,
    /// A split row's most lots a mass is cut into along `x` and along `z` (default 4).
    #[serde(default)]
    lots: Option<u8>,
    #[serde(default)]
    dress: bool,
    #[serde(default)]
    look: Option<String>,
    /// How many tries a dress row makes to place one of its `models` (each listed copy a pick) on
    /// its shape's flanks, instead of fitting one to its open face (#2178).
    #[serde(default)]
    scatter: Option<u32>,
    /// A scatter's smallest and largest instance, as shares of its shape's height.
    #[serde(default)]
    size: Option<[f32; 2]>,
    /// A scatter's palette indices of mesh triangles it keeps clear, such as a road's.
    #[serde(default)]
    avoid: Vec<u8>,
    #[serde(default)]
    tint: Option<[u8; 3]>,
    /// A texture under `assets/packs/` drawn in place of the model's own base-colour texture,
    /// such as a kit's `Models/Textures/variation-a.png`.
    #[serde(default)]
    texture: Option<String>,
    /// The materials of the model that glow, by name; every other one draws as before.
    #[serde(default)]
    emissive: Vec<EmissiveRow>,
}

/// A material of a row's `.glb` that glows in the modern look, in its glTF `emissiveFactor`
/// unless `colour` is given.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub(crate) struct EmissiveRow {
    /// The material's name in the file.
    pub(crate) material: String,
    /// The sRGB colour it glows in; needed when the file gives it no `emissiveFactor`.
    #[serde(default)]
    pub(crate) colour: Option<[u8; 3]>,
    #[serde(default)]
    pub(crate) activation: Activation,
}

/// What a row changes about the `.glb` it draws.
#[derive(Clone, Copy, Default)]
struct GlbPaint<'a> {
    /// Multiplies the base colour.
    tint: Option<[u8; 3]>,
    /// The pack key of the image drawn in place of every base-colour texture.
    texture: Option<&'a str>,
    /// The materials that glow.
    emissive: &'a [EmissiveRow],
}

impl AssetRow {
    /// Whether the row maps `id`, by its `id` or its `ids`.
    pub(crate) fn maps(&self, id: u16) -> bool {
        self.id == Some(id) || self.ids.contains(&id)
    }

    /// Whether the row names a prop id, by its `id` or its `ids`.
    const fn names_ids(&self) -> bool {
        self.id.is_some() || !self.ids.is_empty()
    }
}

/// Rejects a malformed `[[composite]]`, or a `composite:` model of `rows` no composite builds.
fn check_composites(composites: &[CompositeRow], rows: &[AssetRow]) -> Result<(), LoadError> {
    for (i, composite) in composites.iter().enumerate() {
        if composite.placements.is_empty() {
            return Err(LoadError::message(format!(
                "composite {} has no placements",
                composite.name
            )));
        }
        if composites.iter().take(i).any(|c| c.name == composite.name) {
            return Err(LoadError::message(format!(
                "composite {} is named twice",
                composite.name
            )));
        }
        for placement in &composite.placements {
            if placement.model.starts_with(COMPOSITE_PREFIX) {
                return Err(LoadError::message(
                    "a composite placement is a model, not a composite",
                ));
            }
            if placement
                .min
                .iter()
                .zip(&placement.max)
                .any(|(lo, hi)| lo >= hi)
            {
                return Err(LoadError::message(
                    "a composite placement's min is below its max",
                ));
            }
        }
    }
    for model in rows.iter().flat_map(|r| &r.models) {
        if let Some(name) = model.strip_prefix(COMPOSITE_PREFIX)
            && !composites.iter().any(|c| c.name == name)
        {
            return Err(LoadError::message(format!("no composite named {name}")));
        }
    }
    Ok(())
}

/// Rejects a pack row that is a dress row, names no id, has no models, or whose `ids`, `split`
/// or `lots` disagree.
fn check_pack_rows(rows: &[AssetRow]) -> Result<(), LoadError> {
    for row in rows {
        if row.dress
            || row.look.is_some()
            || row.scatter.is_some()
            || row.size.is_some()
            || !row.avoid.is_empty()
        {
            return Err(LoadError::message(
                "dress, look, scatter, size and avoid belong in prop_assets.toml, not a pack",
            ));
        }
        if !row.ids.is_empty() && row.id.is_some() {
            return Err(LoadError::message("a row with ids names no id"));
        }
        if !row.names_ids() {
            return Err(LoadError::message("a pack row needs an id or ids"));
        }
        if row.models.is_empty() {
            return Err(LoadError::message("a pack row needs models"));
        }
        if !row.split && row.lots.is_some() {
            return Err(LoadError::message("lots needs split = true"));
        }
        if !row.emissive.is_empty() && row.models.iter().any(|m| m.starts_with(COMPOSITE_PREFIX)) {
            return Err(LoadError::message(
                "emissive names a model file's materials, not a composite's",
            ));
        }
    }
    Ok(())
}

/// Rejects a `prop_assets.toml` row that is not a dress row (a prop's own model comes from a
/// pack), a `composite:` model (composites live in packs), and a dress row whose fields do not
/// describe a dress model.
fn check_feature_rows(file: &AssetsFile) -> Result<(), LoadError> {
    let models = file
        .district
        .iter()
        .flat_map(|d| &d.models)
        .chain(file.asset.iter().flat_map(|r| &r.models));
    if models.into_iter().any(|m| m.starts_with(COMPOSITE_PREFIX)) {
        return Err(LoadError::message(
            "composites belong in a pack under packs/, not prop_assets.toml",
        ));
    }
    for row in &file.asset {
        if !row.dress {
            return Err(LoadError::message(
                "a prop's own model belongs in a pack under packs/ (ADR 0069); \
                 prop_assets.toml holds dress rows",
            ));
        }
        if row.id.is_none() || !row.ids.is_empty() {
            return Err(LoadError::message("a dress row needs an id"));
        }
        if row.split || row.lots.is_some() {
            return Err(LoadError::message(
                "split and lots need a row without dress",
            ));
        }
        if row.look.as_deref() != Some("modern") {
            return Err(LoadError::message("a dress row needs look = \"modern\""));
        }
        if row.yaw % 2 == 1 {
            return Err(LoadError::message(
                "a dress row's yaw is 0 or 2 (its face or the opposite one)",
            ));
        }
        if row.scatter.is_none() && (row.size.is_some() || !row.avoid.is_empty()) {
            return Err(LoadError::message("size and avoid need scatter"));
        }
        if row
            .size
            .is_some_and(|[lo, hi]| !(lo > 0.0 && hi >= lo && hi.is_finite()))
        {
            return Err(LoadError::message(
                "a scatter row's size is [smallest, largest] shares above 0",
            ));
        }
    }
    Ok(())
}

/// The dress row beside `p`'s shape: the row with `dress` set, `p`'s id and no `scatter`.
fn pick_dress_row<'a>(file: &'a AssetsFile, p: &PropOpenModel) -> Option<&'a AssetRow> {
    file.asset
        .iter()
        .find(|r| r.dress && r.scatter.is_none() && r.id == Some(p.id))
}

/// The scatter row of `p`'s shape: the row with `dress` and `scatter` set and `p`'s id.
fn pick_scatter_row<'a>(file: &'a AssetsFile, p: &PropOpenModel) -> Option<&'a AssetRow> {
    file.asset
        .iter()
        .find(|r| r.dress && r.scatter.is_some() && r.id == Some(p.id))
}

/// A composed model by the pack whose composites it may name, its `composite:` name, yaw, tint
/// and texture.
type CompositeKey = (String, String, u8, Option<[u8; 3]>, Option<String>);

/// A decoded model file by its path, tint, texture and glowing materials: yaw only marks the
/// finished mesh.
type DecodeKey = (String, Option<[u8; 3]>, Option<String>, Vec<EmissiveRow>);

/// Loads models from `assets/packs/`, each file decoded once per [`DecodeKey`], snapped to
/// `snap` and recoloured to `island`.
struct Loader<'a, 's> {
    assets: &'a OpenAssets<'s>,
    snap: &'a [(u8, u8, u8); 256],
    island: Option<&'a IslandPalette>,
    decoded: HashMap<DecodeKey, OpenModelMesh>,
    composed: HashMap<CompositeKey, OpenModelMesh>,
    images: ImageCache,
}

impl Loader<'_, '_> {
    /// The model file `model` turned `yaw` quarters, its colours times `tint`, drawn with
    /// `texture` in place of its own and its `emissive` materials glowing.
    fn file(
        &mut self,
        model: &str,
        yaw: u8,
        tint: Option<[u8; 3]>,
        texture: Option<&str>,
        emissive: &[EmissiveRow],
    ) -> Result<OpenModelMesh, LoadError> {
        let key = (
            self.assets.pack_key(model),
            tint,
            texture.map(|t| self.assets.pack_key(t)),
            emissive.to_vec(),
        );
        let mut m = if let Some(m) = self.decoded.get(&key) {
            m.clone()
        } else {
            let m = load_glb_cached(
                &mut self.images,
                self.assets,
                &key.0,
                self.snap,
                self.island,
                GlbPaint {
                    tint,
                    texture: key.2.as_deref(),
                    emissive,
                },
            )?;
            self.decoded.insert(key, m.clone());
            m
        };
        m.yaw_quarters = yaw % 4;
        Ok(m)
    }

    /// `row`'s model `model`: a file, or a `composite:` of `composites`, the composites of the
    /// pack named `scope`.
    fn row_model(
        &mut self,
        model: &str,
        row: &AssetRow,
        composites: &[CompositeRow],
        scope: &str,
    ) -> Result<OpenModelMesh, LoadError> {
        let Some(name) = model.strip_prefix(COMPOSITE_PREFIX) else {
            return self.file(
                model,
                row.yaw,
                row.tint,
                row.texture.as_deref(),
                &row.emissive,
            );
        };
        let key = (
            scope.to_owned(),
            name.to_owned(),
            row.yaw,
            row.tint,
            row.texture.clone(),
        );
        if let Some(m) = self.composed.get(&key) {
            return Ok(m.clone());
        }
        let composite = composites
            .iter()
            .find(|c| c.name == name)
            .ok_or_else(|| LoadError::message(format!("no composite named {name}")))?;
        let snap = self.snap;
        let mut m = compose_placements(
            composite,
            |placement| {
                self.file(
                    &placement.model,
                    placement.yaw,
                    row.tint,
                    row.texture.as_deref(),
                    &[],
                )
            },
            snap,
        )?;
        m.yaw_quarters = row.yaw % 4;
        self.composed.insert(key, m.clone());
        Ok(m)
    }
}

/// The origin of pack `name`'s `[[asset]]` `row` drawing `draws`, via the first composite of
/// `pack` that `models` name.
fn table_origin(
    name: &str,
    pack: &PackFile,
    row: &AssetRow,
    models: &[String],
    draws: String,
) -> Origin {
    // `[[asset]]` and `[[composite]]` rows are only ever in a pack's one file.
    let file = format!("packs/{name}.toml");
    let via = models
        .iter()
        .filter_map(|m| m.strip_prefix(COMPOSITE_PREFIX))
        .find_map(|wanted| pack.composite.iter().find(|c| c.name == wanted))
        .map(|composite| RowRef {
            file: file.clone(),
            line: composite.line,
        });
    Origin {
        pack: name.to_owned(),
        row: RowRef {
            file,
            line: row.line,
        },
        via,
        draws,
    }
}

/// Gives each of `props` the model of the first pack of `order` covering it ([`crate::packs`]).
///
/// That is a table pack's row model, its `split` row's lots over the prop's generator mesh,
/// or the prop's own generator mesh, plane, sprite or flat quad under `generated`; a prop no
/// pack covers draws a wireframe of its box.
/// Then `prop_assets.toml`, when present, gives a `generated` prop its `[letters]` glyph and
/// its dress model, any prop with a mesh its scatter, and each city grid a `district` row
/// names its buildings.
/// Returns what draws each of `props`, in their order; `sources` says where the prop and plane
/// rows sit, which the origins of those name.
/// Models are read from `packs`; their colours snap to `snap`, the palette the island draws
/// in, and their modern-look corner colours take `island`'s hues
/// ([`IslandPalette::recolour`]).
///
/// # Errors
/// A pack named in `order` is missing, unreadable or invalid, or `prop_assets.toml`, or a
/// props file read for its `[letters]`, is unreadable or invalid.
/// Fitting a model or loading an asset it uses may also fail.
pub fn apply_prop_assets(
    props: &mut [PropOpenModel],
    features: &mut IslandFeatures,
    assets: &OpenAssets<'_>,
    order: &PackOrder,
    snap: &[(u8, u8, u8); 256],
    island: Option<&IslandPalette>,
    sources: &PropSources,
) -> Result<Vec<(u16, Origin)>, LoadError> {
    let packs = read_packs(assets, order)?;
    let mapping = assets.open_key("prop_assets.toml");
    let file = match assets.text(&mapping)? {
        Some(text) => {
            let file: AssetsFile =
                toml::from_str(&text).map_err(|e| LoadError::at(mapping.clone(), e))?;
            check_feature_rows(&file).map_err(|e| LoadError::at(mapping.clone(), e))?;
            Some(file)
        }
        None => None,
    };
    let mut loader = Loader {
        assets,
        snap,
        island,
        decoded: HashMap::new(),
        composed: HashMap::new(),
        images: ImageCache::default(),
    };
    let letters = match file.as_ref().and_then(|f| f.letters.as_ref()) {
        Some(row) => Some((row, letter_tokens(assets)?)),
        None => None,
    };
    // Each prop id's `(tris, placed)` ([`shape_budgets`]), read once the first recipe row needs it.
    let mut budgets: Option<HashMap<u16, (u32, u32)>> = None;
    let mut origins = Vec::with_capacity(props.len());
    for p in props.iter_mut() {
        let resolved = resolve(&packs, p);
        let generated = matches!(resolved, Resolved::Generated);
        let source = sources.props.get(&p.id);
        let prop_row = || {
            source.map_or_else(
                || RowRef {
                    file: String::new(),
                    line: None,
                },
                |s| s.row.clone(),
            )
        };
        let origin = match resolved {
            Resolved::Generated => {
                let mut glyph = None;
                if let Some((row, tokens)) = &letters
                    && let Some(token) = tokens.get(&p.id)
                    && let Some(mesh) = &p.mesh
                {
                    let path = format!("{}/{}", row.dir, letter_file(token));
                    if assets.bytes(&assets.pack_key(&path))?.is_some() {
                        p.mesh = Some(loader.file(&path, mesh.yaw_quarters, None, None, &[])?);
                        glyph = Some(path);
                    }
                }
                // In the order `open_model_shape` picks: a mesh, a sprite, a plane, a flat quad.
                let generator = source.and_then(|s| s.generator.clone());
                let plane = p.mesh.is_none() && !p.sprite && p.plane.is_some();
                let draws = glyph.or(generator).unwrap_or_else(|| {
                    let kind = if p.sprite {
                        "sprite"
                    } else if plane {
                        "plane"
                    } else {
                        "flat quad"
                    };
                    kind.to_owned()
                });
                Origin {
                    pack: GENERATED.to_owned(),
                    row: prop_row(),
                    via: sources.planes.get(&p.id).filter(|_| plane).cloned(),
                    draws,
                }
            }
            Resolved::Table {
                name,
                file: pack,
                row,
            } if row.split => {
                let Some(generator) = p.mesh.clone() else {
                    return Err(LoadError::message(format!(
                        "{}: prop {:#06X} has a split row but no generator mesh to split",
                        assets.open_key(&format!("packs/{name}.toml")),
                        p.id
                    )));
                };
                let models = row
                    .models
                    .iter()
                    .map(|model| loader.row_model(model, row, &pack.composite, name))
                    .collect::<Result<Vec<_>, _>>()?;
                p.mesh = Some(compose_masses(
                    p,
                    &generator,
                    &models,
                    row.lots.unwrap_or(MAX_LOTS),
                    snap,
                )?);
                p.plane = None;
                table_origin(name, pack, row, &row.models, row.models.join(", "))
            }
            Resolved::Table {
                name,
                file: pack,
                row,
            } => {
                // A pack row's models are never empty (`check_pack_rows`).
                let model = row
                    .models
                    .get(usize::from(p.id) % row.models.len().max(1))
                    .ok_or_else(|| {
                        LoadError::message(format!("packs/{name}.toml: a row without models"))
                    })?;
                let mut mesh = loader.row_model(model, row, &pack.composite, name)?;
                mesh.keep_orientation = pack.pack.keep_orientation;
                p.mesh = Some(mesh);
                p.plane = None;
                table_origin(name, pack, row, std::slice::from_ref(model), model.clone())
            }
            Resolved::Recipe {
                name,
                file: pack,
                row,
            } => {
                let budgets = match &budgets {
                    Some(b) => b,
                    None => budgets.insert(shape_budgets(assets)?),
                };
                let (tris, placed) = budgets.get(&p.id).copied().unwrap_or((0, 0));
                let mut mesh = build_recipe(row, p, stunt_gen::budget(tris, placed), snap, island)
                    .map_err(|e| LoadError::at(pack.row_key(name, row), e))?;
                mesh.keep_orientation = pack.pack.keep_orientation;
                p.mesh = Some(mesh);
                p.plane = None;
                Origin {
                    pack: name.to_owned(),
                    row: RowRef {
                        file: pack.row_key(name, row),
                        line: row.line,
                    },
                    via: None,
                    draws: format!("recipe {}", row.recipe),
                }
            }
            Resolved::Floor => {
                p.mesh = generator_mesh("wireframe");
                p.plane = None;
                Origin {
                    pack: String::new(),
                    row: prop_row(),
                    via: None,
                    draws: "wireframe box".to_owned(),
                }
            }
        };
        origins.push((p.id, origin));
        let Some(file) = &file else {
            continue;
        };
        if generated && let Some(row) = pick_dress_row(file, p) {
            if p.mesh.is_none() {
                return Err(LoadError::message(format!(
                    "{}: prop {:#06X} has a dress row but no mesh for it to stand on",
                    mapping, p.id
                )));
            }
            p.dressing = row
                .models
                .get(usize::from(p.id) % row.models.len().max(1))
                .map(|model| loader.row_model(model, row, &[], ""))
                .transpose()?;
        }
        if let Some(row) = pick_scatter_row(file, p) {
            if p.mesh.is_none() {
                return Err(LoadError::message(format!(
                    "{}: prop {:#06X} has a scatter row but no mesh for it to stand on",
                    mapping, p.id
                )));
            }
            let models = row
                .models
                .iter()
                .map(|model| loader.file(model, 0, row.tint, row.texture.as_deref(), &row.emissive))
                .collect::<Result<Vec<_>, _>>()?;
            p.scatter = Some(Scatter {
                models,
                count: row.scatter.unwrap_or(0),
                size: row.size.unwrap_or([0.05, 0.12]),
                avoid: row.avoid.clone(),
            });
        }
    }
    let Some(file) = file else {
        return Ok(origins);
    };
    features.districts = vec![None; features.grids.len()];
    for row in &file.district {
        let slot = features
            .districts
            .get_mut(row.grid)
            .ok_or_else(|| LoadError::message(format!("{mapping}: no grid {}", row.grid)))?;
        let models = std::iter::once(None)
            .chain(row.textures.iter().map(|t| Some(t.as_str())))
            .flat_map(|t| row.models.iter().map(move |m| (m, t)))
            .map(|(m, t)| loader.file(m, 0, row.tint, t, &[]))
            .collect::<Result<_, _>>()?;
        *slot = Some(District {
            models,
            lots: row.lots,
            height: row.height,
            width: row.width,
        });
    }
    features.road_kit = file
        .roads
        .as_ref()
        .map(|r| {
            let mut load = |m: &str| loader.file(m, 0, None, None, &[]).map(pave_kerbs);
            Ok::<_, LoadError>(RoadKit {
                straight: load(&r.straight)?,
                bend: load(&r.bend)?,
                junction: load(&r.junction)?,
                crossroad: load(&r.crossroad)?,
            })
        })
        .transpose()?;
    Ok(origins)
}

/// `row`'s model built at `p`'s box within `budget` triangles, turned by its `yaw`, each
/// triangle's palette index the nearest of `snap` to its corners' mean colour and its corner
/// colours recoloured to `island`, as [`load_glb`] treats a baked model's.
pub(crate) fn build_recipe(
    row: &RecipeRow,
    p: &PropOpenModel,
    budget: u32,
    snap: &[(u8, u8, u8); 256],
    island: Option<&IslandPalette>,
) -> Result<OpenModelMesh, LoadError> {
    let ([x0, y0, z0], [x1, y1, z1]) = (p.min, p.max);
    let [width, height, depth] = [x1 - x0, y1 - y0, z1 - z0];
    let valid_size = width.is_finite()
        && height.is_finite()
        && depth.is_finite()
        && width > 0.0
        && depth > 0.0
        && (height > 0.0 || (p.flat && height == 0.0));
    if !valid_size {
        return Err(LoadError::message(format!(
            "prop {:#06X} has an invalid box for its recipe row",
            p.id
        )));
    }
    // An odd yaw turns the mesh a quarter about +y when placed, so it is authored in the
    // swapped local footprint that lands inside the prop's box.
    let size = if row.yaw % 2 == 1 {
        [depth, height, width]
    } else {
        [width, height, depth]
    };
    let site = stunt_gen::Site {
        size,
        seed: row.seed.unwrap_or_else(|| u32::from(p.id)),
        budget,
    };
    let mesh = stunt_gen::build_row(&row.recipe, toml::Value::Table(row.params.clone()), &site)
        .map_err(|e| LoadError::at(format!("recipe row {:#06X}", row.id), e))?;
    Ok(snap_recipe_mesh(mesh, row.yaw, snap, island))
}

/// How far, in palette entries, a Gouraud ramp reaches each side of its face's own entry.
const RAMP_REACH: u8 = 5;

/// The widest ramp a Gouraud face snapped to palette `index` can shade along, among the entries
/// of nearly that colour: a palette holds some colours twice, once alone and once inside a ramp.
fn gouraud_ramp(index: u8, snap: &[(u8, u8, u8); 256]) -> [u8; 2] {
    let own = snap.get(usize::from(index)).copied().unwrap_or_default();
    let close = |i: &u8| {
        let other = snap.get(usize::from(*i)).copied().unwrap_or_default();
        [(own.0, other.0), (own.1, other.1), (own.2, other.2)]
            .iter()
            .all(|&(a, b)| a.abs_diff(b) <= RAMP_TWIN)
    };
    (0..=u8::MAX)
        .take(SNAP_ENTRIES)
        .filter(close)
        .map(|i| ramp_around(i, snap))
        .max_by_key(|&[low, high]| high - low)
        .unwrap_or([index; 2])
}

/// The most a channel may differ for two palette entries to count as one colour.
const RAMP_TWIN: u8 = 8;

/// The ends of the ramp a Gouraud face snapped to palette `index` shades along.
///
/// The ramp grows from `index` over neighbouring entries of `snap` while each is a darker (below)
/// or lighter (above) shade of the face's own colour: a palette's groups are not all even ramps.
fn ramp_around(index: u8, snap: &[(u8, u8, u8); 256]) -> [u8; 2] {
    let colour = |i: u8| {
        let (r, g, b) = snap.get(usize::from(i)).copied().unwrap_or_default();
        [f32::from(r), f32::from(g), f32::from(b)]
    };
    let luma = |[r, g, b]: [f32; 3]| 0.299 * r + 0.587 * g + 0.114 * b;
    let hue = |c: [f32; 3]| c.map(|v| v / (c[0] + c[1] + c[2]).max(1.0));
    let own = colour(index);
    let shade = |i: u8| {
        let ratio = luma(colour(i)) / luma(own).max(1.0);
        let drift = hue(colour(i)).into_iter().zip(hue(own));
        (0.7..=1.35).contains(&ratio) && drift.map(|(a, b)| (a - b).abs()).all(|d| d <= 0.04)
    };
    let mut low = index;
    while let Some(next) = low.checked_sub(1)
        && index - next <= RAMP_REACH
        && shade(next)
        && luma(colour(next)) <= luma(colour(low))
    {
        low = next;
    }
    let mut high = index;
    while let Some(next) = high.checked_add(1)
        && usize::from(next) < SNAP_ENTRIES
        && next - index <= RAMP_REACH
        && shade(next)
        && luma(colour(next)) >= luma(colour(high))
    {
        high = next;
    }
    [low, high]
}

/// The palette entry of [`swatch::SIGNAL_ORANGE`], an effect colour at or above
/// [`SNAP_ENTRIES`].
const SIGNAL_ORANGE_ENTRY: u8 = 202;

/// Snaps `mesh`'s triangles to `snap` and recolours its corner colours to `island`.
///
/// Night-lit faces stay as they are. A face wholly in [`swatch::SIGNAL_ORANGE`] takes
/// `SIGNAL_ORANGE_ENTRY` and keeps its corner colours.
fn snap_recipe_mesh(
    mut mesh: OpenModelMesh,
    yaw: u8,
    snap: &[(u8, u8, u8); 256],
    island: Option<&IslandPalette>,
) -> OpenModelMesh {
    let mut recoloured = HashMap::new();
    let mut smooth = mesh.smooth.iter_mut().peekable();
    for (triangle, ((_, index), colours)) in mesh
        .triangles
        .iter_mut()
        .zip(&mut mesh.corner_colours)
        .enumerate()
    {
        let shaded = smooth.next_if(|s| s.triangle == triangle);
        if stunt_core::world::is_night_face(*index) {
            continue;
        }
        if colours.iter().all(|c| *c == swatch::SIGNAL_ORANGE.0) {
            *index = SIGNAL_ORANGE_ENTRY;
            if let Some(shaded) = shaded {
                shaded.ramp = [SIGNAL_ORANGE_ENTRY; 2];
            }
            continue;
        }
        let mean = colours
            .iter()
            .fold([0.0f32; 3], |[r, g, b], &[cr, cg, cb]| {
                [
                    r + f32::from(cr) / 3.0,
                    g + f32::from(cg) / 3.0,
                    b + f32::from(cb) / 3.0,
                ]
            });
        *index = nearest_index_in(mean, snap, 0, SNAP_ENTRIES);
        if let Some(shaded) = shaded {
            shaded.ramp = gouraud_ramp(*index, snap);
        }
        if let Some(island) = island {
            for c in colours.iter_mut() {
                let (r, g, b) = *recoloured
                    .entry(*c)
                    .or_insert_with(|| island.recolour((c[0], c[1], c[2])));
                *c = [r, g, b];
            }
        }
    }
    mesh.yaw_quarters = yaw % 4;
    mesh
}

/// Each prop id's `(tris, placed)`, `placed` its `near` placements in the open-model folder's
/// `shapes.csv` ([`crate::island_features::parse_shapes`]) plus its [`far_placements`]; rows
/// with no `tris` skipped, none without the file.
pub(crate) fn shape_budgets(
    assets: &OpenAssets<'_>,
) -> Result<HashMap<u16, (u32, u32)>, LoadError> {
    let key = assets.open_key("shapes.csv");
    let Some(text) = assets.text(&key)? else {
        return Ok(HashMap::new());
    };
    let rows =
        crate::island_features::parse_shapes(&text).map_err(|e| LoadError::at(key.clone(), e))?;
    let far = far_placements(assets)?;
    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let placed = r.near.saturating_add(far.get(&r.id).copied().unwrap_or(0));
            r.tris.map(|tris| (r.id, (tris, placed)))
        })
        .collect())
}

/// Each far version's island placements, from `far-shapes.csv`; empty when there is no file.
///
/// # Errors
/// An unreadable file, or a row whose `far` or `placed` is not a number.
pub fn far_placements(assets: &OpenAssets<'_>) -> Result<HashMap<u16, u32>, LoadError> {
    let key = assets.open_key("far-shapes.csv");
    let Some(text) = assets.text(&key)? else {
        return Ok(HashMap::new());
    };
    text.lines()
        .enumerate()
        .skip(1)
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(n, line)| {
            let at = || format!("{key}: row {}", n + 1);
            let mut fields = line.trim().split(',');
            let id = fields.next().unwrap_or_default().trim_start_matches("0x");
            let id = u16::from_str_radix(id, 16).map_err(|e| LoadError::at(at(), e))?;
            let placed = fields.next_back().unwrap_or_default();
            Ok((id, placed.parse().map_err(|e| LoadError::at(at(), e))?))
        })
        .collect()
}

/// The shortest piece of a generator mesh that counts as a building mass, in metres.
const MIN_MASS_HEIGHT: f32 = 1.0;

/// How much worse than the best fit a model may fit a mass and still be picked, as a ratio.
const NEAR_BEST: f32 = 1.15;

/// The box from `lo` to `hi`'s size on each axis.
fn extent([lx, ly, lz]: [f32; 3], [hx, hy, hz]: [f32; 3]) -> [f32; 3] {
    [hx - lx, hy - ly, hz - lz]
}

/// `model`'s bounding box size on each axis, each at least a micrometre so a ratio of it stays finite.
fn model_extent(model: &OpenModelMesh) -> [f32; 3] {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for corner in model.triangles.iter().flat_map(|(t, _)| t.iter()) {
        for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(corner) {
            *l = l.min(*v);
            *h = h.max(*v);
        }
    }
    extent(lo, hi).map(|d| d.max(1e-6))
}

/// How far a model of extent `own` ([`model_extent`]) is in proportion from a box of `size`: its
/// largest over its smallest stretch, horizontal sides compared longest to longest.
fn stretch_ratio(own: [f32; 3], size: [f32; 3]) -> f32 {
    let sorted = |[x, y, z]: [f32; 3]| [x.max(z), y, x.min(z)];
    let ([ox, oy, oz], [sx, sy, sz]) = (sorted(own), sorted(size));
    let stretch = [sx / ox, sy / oy, sz / oz];
    stretch.iter().copied().fold(0.0f32, f32::max)
        / stretch.iter().copied().fold(f32::INFINITY, f32::min)
}

/// `p`'s `generator` mesh with each building mass ([`building_masses`]) cut into lots
/// ([`lot_grid`]), each drawn as one of `models`: the best fit, or one within [`NEAR_BEST`] of it
/// picked by the prop id and the lot's place. The ground and other pieces stay. The result is in
/// `p`'s box, so it draws unstretched.
fn compose_masses(
    p: &PropOpenModel,
    generator: &OpenModelMesh,
    models: &[OpenModelMesh],
    max_lots: u8,
    snap: &[(u8, u8, u8); 256],
) -> Result<OpenModelMesh, LoadError> {
    reject_jointed(generator)?;
    for model in models {
        reject_jointed(model)?;
    }
    let ground = generator.fitted(p.min, p.max);
    let split = building_masses(&ground, MIN_MASS_HEIGHT);
    let mut parts: Vec<(OpenModelMesh, Vec<usize>)> = vec![(ground, split.keep)];
    // Each model's extent once: the lot search below compares every model with every lot size.
    let extents: Vec<[f32; 3]> = models.iter().map(model_extent).collect();
    let best_fit = |size: [f32; 3]| {
        extents
            .iter()
            .map(|&own| stretch_ratio(own, size))
            .fold(f32::INFINITY, f32::min)
    };
    let mut cell_index = 0usize;
    for (lo, hi) in &split.masses {
        let [nx, nz] = lot_grid(*lo, *hi, max_lots, best_fit);
        let step = [
            (hi[0] - lo[0]) / f32::from(nx),
            (hi[2] - lo[2]) / f32::from(nz),
        ];
        for i in 0..nx {
            for j in 0..nz {
                let cell_lo = [
                    step[0].mul_add(f32::from(i), lo[0]),
                    lo[1],
                    step[1].mul_add(f32::from(j), lo[2]),
                ];
                let cell_hi = [cell_lo[0] + step[0], hi[1], cell_lo[2] + step[1]];
                let size = [step[0], hi[1] - lo[1], step[1]];
                let ratios: Vec<f32> = extents
                    .iter()
                    .map(|&own| stretch_ratio(own, size))
                    .collect();
                let best = ratios.iter().copied().fold(f32::INFINITY, f32::min);
                let near: Vec<usize> = (0..models.len())
                    .filter(|&m| ratios.get(m).is_some_and(|&r| r <= best * NEAR_BEST))
                    .collect();
                let pick = usize::from(p.id)
                    .wrapping_mul(31)
                    .wrapping_add(cell_index)
                    .checked_rem(near.len())
                    .unwrap_or(0);
                cell_index = cell_index.wrapping_add(1);
                let Some(model) = near.get(pick).and_then(|&m| models.get(m)) else {
                    continue;
                };
                let placed = model.fitted(cell_lo, cell_hi);
                let all = (0..placed.triangles.len()).collect();
                parts.push((placed, all));
            }
        }
    }
    merge(&parts, snap)
}

/// Most lots a mass is cut into along `x` and along `z`, unless its row sets `lots`.
const MAX_LOTS: u8 = 4;

/// How much worse a fit may be per extra lot and still be chosen over fewer, larger lots.
const LOT_COST: f32 = 0.04;

/// How many lots, at most `max_lots`, along `x` and `z` the mass from `lo` to `hi` is cut into, so
/// that each takes a model whose proportions fit (`best_fit`, a lot's best stretch ratio), more
/// lots costing a little.
fn lot_grid(
    lo: [f32; 3],
    hi: [f32; 3],
    max_lots: u8,
    best_fit: impl Fn([f32; 3]) -> f32,
) -> [u8; 2] {
    let [width, height, depth] = extent(lo, hi);
    let mut choice = ([1, 1], f32::INFINITY);
    for nx in 1..=max_lots.max(1) {
        for nz in 1..=max_lots.max(1) {
            let lots = f32::from(nx) * f32::from(nz);
            let fit = best_fit([width / f32::from(nx), height, depth / f32::from(nz)]);
            let score = fit * LOT_COST.mul_add(lots - 1.0, 1.0);
            if score < choice.1 {
                choice = ([nx, nz], score);
            }
        }
    }
    choice.0
}

/// The listed triangles of each mesh in `parts` as one mesh with their materials; corner colours and normals are kept
/// when any part has them, a part without them taking its palette colour and its facet normal.
/// Jointed inputs are rejected rather than silently stripped of their joints.
fn merge(
    parts: &[(OpenModelMesh, Vec<usize>)],
    snap: &[(u8, u8, u8); 256],
) -> Result<OpenModelMesh, LoadError> {
    for (mesh, _) in parts {
        reject_jointed(mesh)?;
    }
    let colours = parts.iter().any(|(m, _)| !m.corner_colours.is_empty());
    let normals = parts.iter().any(|(m, _)| !m.corner_normals.is_empty());
    let mut out = OpenModelMesh::default();
    for (mesh, keep) in parts {
        let slots = out.materials.absorb(&mesh.materials);
        let mut smooth = mesh.smooth.iter().peekable();
        for &index in keep {
            let Some(&(tri, paint)) = mesh.triangles.get(index) else {
                continue;
            };
            while smooth.next_if(|s| s.triangle < index).is_some() {}
            if let Some(s) = smooth.next_if(|s| s.triangle == index) {
                out.smooth.push(stunt_core::world::SmoothTriangle {
                    triangle: out.triangles.len(),
                    ..*s
                });
            }
            if colours {
                let (r, g, b) = snap.get(usize::from(paint)).copied().unwrap_or_default();
                out.corner_colours.push(
                    mesh.corner_colours
                        .get(index)
                        .copied()
                        .unwrap_or([[r, g, b]; 3]),
                );
            }
            if normals {
                let face = facet_normal(tri);
                out.corner_normals
                    .push(mesh.corner_normals.get(index).copied().unwrap_or([face; 3]));
            }
            let slot = slots.slot(mesh.material_slot(index));
            if slot != 0 {
                out.material_of.resize(out.triangles.len(), 0);
                out.material_of.push(slot);
            }
            out.triangles.push((tri, paint));
        }
    }
    Ok(out)
}

/// The unit normal of `tri`, wound as its corners run.
fn facet_normal([a, b, c]: [[f32; 3]; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1].mul_add(v[2], -(u[2] * v[1])),
        u[2].mul_add(v[0], -(u[0] * v[2])),
        u[0].mul_add(v[1], -(u[1] * v[0])),
    ];
    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
    n.map(|x| x / length)
}

/// A triangle's palette index and, when the mesh has them, its corners' own colours.
type Paint = (u8, Option<[[u8; 3]; 3]>);

/// A Kenney road tile's asphalt height; its kerbs and sidewalks rise above it.
const ASPHALT_Y: f32 = 0.01;

/// `mesh` with its kerbs and sidewalks lowered to the asphalt and painted as it, so the road
/// runs the tile's full width with no kerb (Neil, #1880): the asphalt's colour is the commonest
/// among the triangles lying flat at [`ASPHALT_Y`].
fn pave_kerbs(mut mesh: OpenModelMesh) -> OpenModelMesh {
    let flat = |t: &[[f32; 3]; 3]| t.iter().all(|c| (c[1] - ASPHALT_Y).abs() < 1e-4);
    let mut counts: HashMap<Paint, usize> = HashMap::new();
    for (index, (t, colour)) in mesh.triangles.iter().enumerate() {
        if flat(t) {
            let corner = mesh.corner_colours.get(index).copied();
            *counts.entry((*colour, corner)).or_default() += 1;
        }
    }
    let Some(((asphalt, asphalt_rgb), _)) = counts.into_iter().max_by_key(|&(key, n)| (n, key))
    else {
        return mesh;
    };
    for (index, (t, colour)) in mesh.triangles.iter_mut().enumerate() {
        if t.iter().any(|c| c[1] > ASPHALT_Y + 1e-4) {
            for c in t.iter_mut() {
                c[1] = c[1].min(ASPHALT_Y);
            }
            *colour = asphalt;
            if let (Some(slot), Some(rgb)) = (mesh.corner_colours.get_mut(index), asphalt_rgb) {
                *slot = rgb;
            }
            if let Some(normals) = mesh.corner_normals.get_mut(index) {
                *normals = [[0.0, 1.0, 0.0]; 3];
            }
        }
    }
    mesh
}

/// How much a palette entry's loss of chroma against the texel counts beyond plain `OKLab`
/// distance, so a saturated texel keeps its colour rather than snapping to a grey of equal
/// lightness (issue #1865).
const CHROMA_LOSS_WEIGHT: f32 = 2.0;

/// The palette entries a model snaps to: the scene ramps below 200.
///
/// Entries from 200 hold effect colours (orange, magenta, yellow), the sky gradient (224-238,
/// which a film's night fade rewrites) and the interface's, so a texel snapped there drew orange
/// or sky blue (issue #1928).
/// A recipe face wholly in [`swatch::SIGNAL_ORANGE`] is the one exception (issue #2952).
pub const SNAP_ENTRIES: usize = 200;

/// The [`MODE_13H_PALETTE`] index below [`SNAP_ENTRIES`] nearest `rgb` (0-255 sRGB per channel).
///
/// Nearest in `OKLab`, a palette entry less saturated than `rgb` counting its chroma loss again
/// by `CHROMA_LOSS_WEIGHT`; a tie takes the lowest index.
#[must_use]
pub fn nearest_index(rgb: [f32; 3]) -> u8 {
    nearest_index_in(rgb, &MODE_13H_PALETTE, 0, SNAP_ENTRIES)
}

/// The palette index nearest `rgb`, as `nearest_index` picks, among every entry from
/// `first` on.
///
/// So a sprite cel's pixel never lands on the transparent index 0; a cel may take the
/// effect colours a model may not.
#[must_use]
pub fn nearest_index_from(rgb: [f32; 3], palette: &[(u8, u8, u8); 256], first: usize) -> u8 {
    nearest_index_in(rgb, palette, first, palette.len())
}

/// The index of `palette` nearest `rgb` among the entries `first..end`, memoised per thread
/// with each palette entry's `OKLab`: converting every entry for every snapped triangle was nine
/// tenths of the open-model load, and most triangles repeat a colour (issue #2135).
fn nearest_index_in(rgb: [f32; 3], palette: &[(u8, u8, u8); 256], first: usize, end: usize) -> u8 {
    thread_local! {
        static SNAP: std::cell::RefCell<Option<Snapper>> = const { std::cell::RefCell::new(None) };
    }
    SNAP.with_borrow_mut(|cached| {
        let snapper = match cached {
            Some(s) if s.palette == *palette => s,
            _ => cached.insert(Snapper::new(palette)),
        };
        *snapper
            .memo
            .entry((rgb.map(f32::to_bits), first, end))
            .or_insert_with(|| snapper_search(&snapper.lab, rgb, first, end))
    })
}

/// A palette's entries in `OKLab` with their chroma, and the snaps already made against it.
struct Snapper {
    palette: [(u8, u8, u8); 256],
    lab: Vec<[f32; 4]>,
    memo: HashMap<([u32; 3], usize, usize), u8, std::hash::BuildHasherDefault<MemoHasher>>,
}

/// A fast, non-cryptographic hasher (the `FxHash` multiply-rotate mix) for the snap memo, whose keys
/// are the texel's colour bits and palette range: `SipHash` on every triangle was most of the memo's
/// cost (issue #2463). Only the memo's speed depends on it, never a snap's index.
#[derive(Default)]
struct MemoHasher(u64);

impl MemoHasher {
    const SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;

    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(Self::SEED);
    }
}

impl std::hash::Hasher for MemoHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.add(u64::from(b));
        }
    }

    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }

    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

impl Snapper {
    fn new(palette: &[(u8, u8, u8); 256]) -> Self {
        let lab = palette
            .iter()
            .map(|&(r, g, b)| lab_chroma([f32::from(r), f32::from(g), f32::from(b)]))
            .collect();
        Self {
            palette: *palette,
            lab,
            memo: HashMap::default(),
        }
    }
}

/// The index among `lab[first..end]` nearest `rgb`, counting chroma loss by
/// [`CHROMA_LOSS_WEIGHT`].
fn snapper_search(lab: &[[f32; 4]], rgb: [f32; 3], first: usize, end: usize) -> u8 {
    let rgb_lab = lab_chroma(rgb);
    let dist = |&(_, entry): &(usize, &[f32; 4])| snap_cost(*entry, rgb_lab);
    lab.iter()
        .enumerate()
        .take(end)
        .skip(first)
        .min_by(|x, y| dist(x).total_cmp(&dist(y)))
        .and_then(|(i, _)| u8::try_from(i).ok())
        .unwrap_or(0)
}

/// `rgb` (0-255 sRGB) as `[l, a, b, chroma]` in `OKLab`.
fn lab_chroma(rgb: [f32; 3]) -> [f32; 4] {
    let [l, a, b] = oklab(rgb);
    [l, a, b, a.hypot(b)]
}

/// The squared cost of snapping a colour `rgb_lab` to palette entry `lab` (both
/// `[l, a, b, chroma]`): their `OKLab` distance squared, plus the chroma the colour loses,
/// squared and weighted by [`CHROMA_LOSS_WEIGHT`].
fn snap_cost(lab: [f32; 4], rgb_lab: [f32; 4]) -> f32 {
    let [l2, a2, b2, chroma2] = lab;
    let [l, a, b, chroma] = rgb_lab;
    let loss = (chroma - chroma2).max(0.0);
    let d = [l - l2, a - a2, b - b2];
    CHROMA_LOSS_WEIGHT.mul_add(loss * loss, d[0] * d[0] + d[1] * d[1] + d[2] * d[2])
}

/// Whether `rgb` (0-255 sRGB) is [`swatch::SIGNAL_ORANGE`].
#[cfg(test)]
fn is_signal_orange(rgb: [f32; 3]) -> bool {
    rgb.map(f32::to_bits) == swatch::SIGNAL_ORANGE.0.map(|c| f32::from(c).to_bits())
}

/// How far `rgb` (0-255 sRGB) lies from the palette entry a model snaps it to: the square root
/// of the least [`snap_cost`] over the entries below [`SNAP_ENTRIES`]; `0` for
/// [`swatch::SIGNAL_ORANGE`], which has an entry of its own.
#[cfg(test)]
pub(crate) fn snap_distance(rgb: [f32; 3], palette: &[(u8, u8, u8); 256]) -> f32 {
    if is_signal_orange(rgb) {
        return 0.0;
    }
    let rgb_lab = lab_chroma(rgb);
    palette[..SNAP_ENTRIES]
        .iter()
        .map(|&(r, g, b)| {
            snap_cost(
                lab_chroma([f32::from(r), f32::from(g), f32::from(b)]),
                rgb_lab,
            )
        })
        .fold(f32::INFINITY, f32::min)
        .sqrt()
}

/// The index among the entries a model snaps to that is nearest `rgb` (0-255 sRGB).
#[cfg(test)]
pub(crate) fn snap_index(rgb: [f32; 3], palette: &[(u8, u8, u8); 256]) -> usize {
    if is_signal_orange(rgb) {
        return usize::from(SIGNAL_ORANGE_ENTRY);
    }
    let rgb_lab = lab_chroma(rgb);
    palette[..SNAP_ENTRIES]
        .iter()
        .enumerate()
        .map(|(i, &(r, g, b))| {
            (
                i,
                snap_cost(
                    lab_chroma([f32::from(r), f32::from(g), f32::from(b)]),
                    rgb_lab,
                ),
            )
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0, |(i, _)| i)
}

/// Texel of `image` at `uv`, wrapped, as 0–255 RGB.
fn sample(image: &Texture, uv: [f32; 2]) -> Option<[f32; 3]> {
    let channels = image.channels;
    if channels == 0 {
        return None;
    }
    let w = usize::try_from(image.width).ok()?;
    let h = usize::try_from(image.height).ok()?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a wrapped coordinate in [0, 1) times an image side is a small non-negative texel"
    )]
    let texel = |t: f32, len: usize| -> Option<usize> {
        Some(((t.rem_euclid(1.0) * len as f32) as usize).min(len.checked_sub(1)?))
    };
    let x = texel(uv[0], w)?;
    let y = texel(uv[1], h)?;
    let at = (y * w + x) * channels;
    let &[r, g, b] = image.pixels.get(at..at + 3)? else {
        return None;
    };
    Some([f32::from(r), f32::from(g), f32::from(b)])
}

/// Mean texel of `image` over the UV rectangle bounding the triangle `uv`, on an 8 x 8 grid, when
/// that rectangle spans at least a texel on both axes, as a painted face does (Blocky
/// Characters); `None` for a swatch point or a one-texel-wide gradient strip (colormap kits).
fn sample_painted_face(image: &Texture, uv: [[f32; 2]; 3]) -> Option<[f32; 3]> {
    const STEPS: u8 = 8;
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for [u, v] in uv {
        lo = [lo[0].min(u), lo[1].min(v)];
        hi = [hi[0].max(u), hi[1].max(v)];
    }
    let [(u0, u1), (v0, v1)] = [(lo[0], hi[0]), (lo[1], hi[1])];
    #[expect(clippy::cast_precision_loss, reason = "image sides are small")]
    let (w, h) = (image.width as f32, image.height as f32);
    if (u1 - u0) * w < 1.0 || (v1 - v0) * h < 1.0 {
        return None;
    }
    let at = |a: f32, b: f32, s: u8| a + (b - a) * (f32::from(s) + 0.5) / f32::from(STEPS);
    let mut sum = [0.0; 3];
    for i in 0..STEPS {
        for j in 0..STEPS {
            let [r, g, b] = sample(image, [at(u0, u1, i), at(v0, v1, j)])?;
            sum = [sum[0] + r, sum[1] + g, sum[2] + b];
        }
    }
    Some(sum.map(|s| s / f32::from(STEPS * STEPS)))
}

/// Reads every triangle of the default scene of the `.glb` at `path`, in its node transforms,
/// coloured by its material's base colour times its texture at the triangle's centre, snapped to
/// `snap`; each corner also keeps that colour at its own texture point, unsnapped but given
/// `island`'s hues when given, and its authored normal, for the modern look. A painted face
/// ([`sample_painted_face`]) instead takes its texture's mean, flat on every corner.
/// `tint` multiplies the base colour first, so white texels take the tint and dark ones stay dark.
/// `texture`, when given, replaces every textured material's base-colour image.
#[cfg(test)]
pub(crate) fn load_glb(
    assets: &OpenAssets<'_>,
    path: &str,
    snap: &[(u8, u8, u8); 256],
    island: Option<&IslandPalette>,
    tint: Option<[u8; 3]>,
    texture: Option<&str>,
) -> Result<OpenModelMesh, LoadError> {
    load_glb_cached(
        &mut ImageCache::default(),
        assets,
        path,
        snap,
        island,
        GlbPaint {
            tint,
            texture,
            emissive: &[],
        },
    )
}

/// Decoded pack imports and swap textures, each keyed by its pack key, so a file decodes once per
/// load however many tints and textures it is drawn with.
#[derive(Default)]
pub(crate) struct ImageCache {
    imports: HashMap<String, Rc<Import>>,
    swaps: HashMap<String, Rc<Texture>>,
}

impl ImageCache {
    /// The import of the `.glb` at `path`, read and decoded on a miss.
    fn import(&mut self, assets: &OpenAssets<'_>, path: &str) -> Result<Rc<Import>, LoadError> {
        if let Some(import) = self.imports.get(path) {
            return Ok(Rc::clone(import));
        }
        let import = Rc::new(crate::glb_import::import(assets, path)?);
        self.imports.insert(path.to_owned(), Rc::clone(&import));
        Ok(import)
    }

    /// The PNG at `key` decoded, read and decoded on a miss.
    fn swap(&mut self, assets: &OpenAssets<'_>, key: &str) -> Result<Rc<Texture>, LoadError> {
        if let Some(texture) = self.swaps.get(key) {
            return Ok(Rc::clone(texture));
        }
        let bytes = assets.bytes(key)?.ok_or_else(|| {
            LoadError::Asset(AssetError::NotFound {
                key: key.to_owned(),
            })
        })?;
        let rgba = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
            .map_err(|e| LoadError::at(key.to_owned(), e))?
            .into_rgba8();
        let texture = Rc::new(Texture {
            width: rgba.width(),
            height: rgba.height(),
            channels: 4,
            pixels: rgba.into_raw(),
        });
        self.swaps.insert(key.to_owned(), Rc::clone(&texture));
        Ok(texture)
    }
}

/// The material each of `rows` gives `doc`'s own, by its index in `doc`.
///
/// # Errors
/// A row names a material `doc` lacks, or one with no `emissiveFactor` and gives no `colour`.
fn emissive_materials(
    doc: &gltf::Document,
    rows: &[EmissiveRow],
) -> Result<HashMap<usize, EmissiveMaterial>, LoadError> {
    let mut out = HashMap::new();
    for row in rows {
        let name = &row.material;
        let mut found = false;
        for material in doc.materials().filter(|m| m.name() == Some(name.as_str())) {
            let lit = match (row.colour, material.emissive_factor()) {
                (Some(rgb), _) => EmissiveMaterial::night(rgb),
                (None, factor) if factor.iter().any(|c| *c > 0.0) => EmissiveMaterial {
                    colour: factor,
                    strength: 1.0,
                    ..EmissiveMaterial::default()
                },
                _ => {
                    return Err(LoadError::message(format!(
                        "material {name:?} has no emissiveFactor; give its emissive row a colour"
                    )));
                }
            };
            found = true;
            if let Some(index) = material.index() {
                out.insert(
                    index,
                    EmissiveMaterial {
                        activation: row.activation,
                        ..lit
                    },
                );
            }
        }
        if !found {
            return Err(LoadError::message(format!("no material named {name:?}")));
        }
    }
    Ok(out)
}

/// [`load_glb`], reusing `images`' decoded imports and swap textures across calls, with
/// `paint`'s changes.
fn load_glb_cached(
    images: &mut ImageCache,
    assets: &OpenAssets<'_>,
    path: &str,
    snap: &[(u8, u8, u8); 256],
    island: Option<&IslandPalette>,
    GlbPaint {
        tint,
        texture,
        emissive,
    }: GlbPaint<'_>,
) -> Result<OpenModelMesh, LoadError> {
    let import = images.import(assets, path)?;
    let (doc, buffers, pack_images) = (&import.0, &import.1, &import.2);
    let glowing = emissive_materials(doc, emissive).map_err(|e| LoadError::at(path, e))?;
    let swap = texture.map(|t| images.swap(assets, t)).transpose()?;
    let mut mesh = OpenModelMesh::default();
    // A model's texels repeat a few colours, so each is recoloured once.
    let mut recoloured = HashMap::new();
    let mut recolour = |c: (u8, u8, u8)| {
        island.map_or(c, |p| *recoloured.entry(c).or_insert_with(|| p.recolour(c)))
    };
    let scene = doc
        .default_scene()
        .or_else(|| doc.scenes().next())
        .ok_or_else(|| LoadError::message(format!("{path}: no scene")))?;
    let mut stack: Vec<(gltf::Node<'_>, glam::Mat4)> =
        scene.nodes().map(|n| (n, glam::Mat4::IDENTITY)).collect();
    while let Some((node, parent)) = stack.pop() {
        let world = parent * glam::Mat4::from_cols_array_2d(&node.transform().matrix());
        let normal_matrix = world.inverse().transpose();
        stack.extend(node.children().map(|c| (c, world)));
        let Some(m) = node.mesh() else { continue };
        for prim in m.primitives() {
            let reader = prim.reader(|b| buffers.get(b.index()).map(Vec::as_slice));
            let Some(positions) = reader.read_positions() else {
                continue;
            };
            let positions: Vec<[f32; 3]> = positions
                .map(|q| world.transform_point3(glam::Vec3::from(q)).to_array())
                .collect();
            let uvs: Option<Vec<[f32; 2]>> =
                reader.read_tex_coords(0).map(|t| t.into_f32().collect());
            let normals: Option<Vec<[f32; 3]>> = reader.read_normals().map(|n| {
                n.map(|q| {
                    normal_matrix
                        .transform_vector3(glam::Vec3::from(q))
                        .normalize_or_zero()
                        .to_array()
                })
                .collect()
            });
            let glow = prim.material().index().and_then(|i| glowing.get(&i));
            let first = mesh.triangles.len();
            let pbr = prim.material().pbr_metallic_roughness();
            let factor = pbr.base_color_factor();
            let texture = pbr.base_color_texture().and_then(|t| {
                swap.as_deref()
                    .or_else(|| pack_images.get(t.texture().source().index()))
            });
            let indices: Vec<u32> = match reader.read_indices() {
                Some(i) => i.into_u32().collect(),
                None => (0..u32::try_from(positions.len()).unwrap_or(0)).collect(),
            };
            for tri in indices.as_chunks::<3>().0 {
                let idx = tri.map(|i| usize::try_from(i).unwrap_or(usize::MAX));
                let [Some(a), Some(b), Some(c)] = idx.map(|i| positions.get(i).copied()) else {
                    continue;
                };
                // The base colour factor taken as sRGB, as the classic snap takes it: Kenney's
                // kits author it so, and decoding it as linear washes their greens out.
                let t = tint.map_or([1.0; 3], |t| t.map(|c| f32::from(c) / 255.0));
                let base = [
                    factor[0] * 255.0 * t[0],
                    factor[1] * 255.0 * t[1],
                    factor[2] * 255.0 * t[2],
                ];
                let tri_uv = uvs.as_ref().and_then(|u| {
                    let [p, q, r] = idx.map(|i| u.get(i).copied());
                    Some([p?, q?, r?])
                });
                let painted = texture
                    .zip(tri_uv)
                    .and_then(|(image, uv)| sample_painted_face(image, uv))
                    .map(|t| {
                        [
                            base[0] * t[0] / 255.0,
                            base[1] * t[1] / 255.0,
                            base[2] * t[2] / 255.0,
                        ]
                    });
                if let Some(rgb) = painted {
                    let [cr, cg, cb] = rgb.map(to_u8);
                    let (cr, cg, cb) = recolour((cr, cg, cb));
                    mesh.corner_colours.push([[cr, cg, cb]; 3]);
                    if let Some(normals) = &normals {
                        mesh.corner_normals
                            .push(idx.map(|i| normals.get(i).copied().unwrap_or([0.0, 0.0, 0.0])));
                    }
                    mesh.triangles
                        .push(([a, b, c], nearest_index_in(rgb, snap, 0, SNAP_ENTRIES)));
                    continue;
                }
                let tinted = |uv: Option<&[f32; 2]>| {
                    let t = texture.zip(uv).and_then(|(image, &uv)| sample(image, uv));
                    t.map_or(base, |[tr, tg, tb]| {
                        let [r, g, b] = base;
                        [r * tr / 255.0, g * tg / 255.0, b * tb / 255.0]
                    })
                };
                mesh.corner_colours.push(idx.map(|i| {
                    let [r, g, b] = tinted(uvs.as_ref().and_then(|u| u.get(i))).map(to_u8);
                    let (r, g, b) = recolour((r, g, b));
                    [r, g, b]
                }));
                if let Some(normals) = &normals {
                    mesh.corner_normals
                        .push(idx.map(|i| normals.get(i).copied().unwrap_or([0.0, 0.0, 0.0])));
                }
                let mut rgb = base;
                if let (Some(image), Some(uvs)) = (texture, &uvs) {
                    let uv = idx
                        .iter()
                        .filter_map(|&i| uvs.get(i))
                        .fold([0.0, 0.0], |a, u| [a[0] + u[0] / 3.0, a[1] + u[1] / 3.0]);
                    if let Some(t) = sample(image, uv) {
                        rgb = [
                            rgb[0] * t[0] / 255.0,
                            rgb[1] * t[1] / 255.0,
                            rgb[2] * t[2] / 255.0,
                        ];
                    }
                }
                mesh.triangles
                    .push(([a, b, c], nearest_index_in(rgb, snap, 0, SNAP_ENTRIES)));
            }
            if let Some(&glow) = glow {
                for index in first..mesh.triangles.len() {
                    mesh.set_material(index, glow);
                }
            }
        }
    }
    if mesh.corner_normals.len() != mesh.triangles.len() {
        // A primitive without normals: light every triangle by its facet.
        mesh.corner_normals.clear();
    }
    Ok(mesh)
}

/// `v` in `0..=255` rounded to a byte.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to 0..=255 first"
)]
fn to_u8(v: f32) -> u8 {
    v.clamp(0.0, 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    /// [`load_glb`] of the file at `path`, with `texture`'s image when given.
    fn load_glb_path(
        path: &std::path::Path,
        snap: &[(u8, u8, u8); 256],
        island: Option<&IslandPalette>,
        tint: Option<[u8; 3]>,
        texture: Option<&std::path::Path>,
    ) -> Result<OpenModelMesh, LoadError> {
        let source = crate::test_support::DirSource::new("/");
        let assets = OpenAssets {
            source: &source,
            open: "".into(),
            packs: "".into(),
        };
        let key = |p: &std::path::Path| {
            let p = std::path::absolute(p).expect("absolute");
            // Keys are '/'-separated, so a Windows path's `\` must become one, or the glb's
            // folder is empty and its relative texture URI resolves from the wrong place.
            p.to_string_lossy()
                .replace('\\', "/")
                .trim_start_matches('/')
                .to_owned()
        };
        load_glb(
            &assets,
            &key(path),
            snap,
            island,
            tint,
            texture.map(key).as_deref(),
        )
    }

    /// The mesh `model` draws as in a committed pack whose composites are `composites`: a
    /// `composite:<name>` model composed from its placements, any other model loaded from
    /// `assets/packs/`.
    fn load_mapped(
        root: &std::path::Path,
        composites: &[CompositeRow],
        model: &str,
        texture: Option<&std::path::Path>,
    ) -> OpenModelMesh {
        let packs = root.join("assets/packs");
        let load = |m: &str| {
            load_glb_path(&packs.join(m), &MODE_13H_PALETTE, None, None, texture).expect(m)
        };
        if let Some(name) = model.strip_prefix(COMPOSITE_PREFIX) {
            let composite = composites
                .iter()
                .find(|c| c.name == name)
                .expect("composite named");
            compose_placements(
                composite,
                |placement| Ok(load(&placement.model)),
                &MODE_13H_PALETTE,
            )
            .expect(model)
        } else {
            load(model)
        }
    }

    /// The committed `prop_assets.toml`.
    fn committed_features() -> AssetsFile {
        let root = crate::test_support::workspace_root();
        let text = std::fs::read_to_string(root.join("data/open/prop_assets.toml"))
            .expect("mapping reads");
        let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
        check_feature_rows(&file).expect("mapping checks");
        file
    }

    /// Each committed table pack under `data/open/packs/`, by name, in name order.
    fn committed_packs() -> Vec<(String, PackFile)> {
        let source = crate::test_support::repo_source();
        let assets = crate::test_support::repo_assets(&source);
        crate::packs::pack_names(&assets)
            .expect("pack names")
            .into_iter()
            .filter(|name| name != GENERATED)
            .map(|name| {
                let file = crate::packs::read_pack(&assets, &name)
                    .unwrap_or_else(|e| panic!("{name}: {e}"))
                    .unwrap_or_else(|| panic!("{name}: no table"));
                (name, file)
            })
            .collect()
    }

    /// A source holding `files`, each `(key, text)`, and the committed models and textures
    /// `models` under `assets/packs/`, laid out with the open-model folder at `open/`.
    fn mem_source(files: &[(&str, &str)], models: &[&str]) -> crate::MemSource {
        let root = crate::test_support::workspace_root();
        files
            .iter()
            .map(|(k, text)| ((*k).to_owned(), text.as_bytes().to_vec()))
            .chain(models.iter().map(|m| {
                let key = format!("assets/packs/{m}");
                let bytes = std::fs::read(root.join(&key)).expect("model reads");
                (key, bytes)
            }))
            .collect()
    }

    fn mem_assets(source: &crate::MemSource) -> OpenAssets<'_> {
        OpenAssets {
            source,
            open: "open/".into(),
            packs: "assets/packs/".into(),
        }
    }

    /// `props` after [`apply_prop_assets`] of `source` in `order`.
    fn applied(
        source: &crate::MemSource,
        order: &str,
        mut props: Vec<PropOpenModel>,
    ) -> Result<Vec<PropOpenModel>, LoadError> {
        let root = crate::test_support::workspace_root();
        let mut features =
            crate::test_support::read_island_features(&root.join("data/open/features.toml"))?;
        apply_prop_assets(
            &mut props,
            &mut features,
            &mem_assets(source),
            &order.parse()?,
            &MODE_13H_PALETTE,
            None,
            &PropSources::default(),
        )?;
        Ok(props)
    }

    use super::*;
    use crate::packs::{axis_gates, stunt_gen_gates};
    use stunt_core::contracts::{SCENERY_PROP, SodModelIr, VERTEX_FLAG_LINE};
    use stunt_core::sod::ShadeLight;
    use stunt_core::world::{GROUND_NODE, LodSpan, WorldInputs, build_world};

    /// A synthetic world holding `shape` placed so its floor at local `floor` lands on world
    /// `y = 0`, for the production ground-plane classification pass.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the synthetic fixture's floors are whole metres"
    )]
    fn fixture_world(shape: SodModelIr, shape_id: u16, floor: f32) -> stunt_core::world::World {
        let mut words = [0i32; 8];
        words[1] = 0; // SP_POS
        words[2] = 0;
        words[3] = floor as i32;
        words[4] = 0;
        words[5] = 12; // next -> word 6
        words[6] = 10; // SP_LEAF
        words[7] = i32::from(shape_id);
        let scenery: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let inputs = WorldInputs {
            anchors: &[],
            map: None,
            scenery: Some(scenery.as_slice().into()),
            view_eyes: &[],
            max_zoom: 1.0,
            lod_spans: &LodSpan::path(&[], 1, 0.804),
            scenery_detail: 1,
            anchored_shapes: &HashMap::new(),
            open_hills: &[],
            light: ShadeLight::default(),
        };
        let shapes = HashMap::from([(shape_id, shape)]);
        build_world(&inputs, &shapes).expect("the synthetic fixture world builds")
    }

    #[test]
    fn a_painted_face_takes_its_mean_and_a_strip_keeps_per_texel_sampling() {
        // 4 x 4: left half black, right half white.
        let pixels = (0..16)
            .flat_map(|i| {
                if i % 4 < 2 {
                    [0, 0, 0]
                } else {
                    [255, 255, 255]
                }
            })
            .collect();
        let image = Texture {
            width: 4,
            height: 4,
            channels: 3,
            pixels,
        };
        let face = sample_painted_face(&image, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]);
        assert_eq!(face, Some([127.5; 3]));
        let strip = sample_painted_face(&image, [[0.1, 0.0], [0.2, 0.0], [0.2, 1.0]]);
        assert_eq!(strip, None);
    }

    #[test]
    fn black_and_white_map_to_their_palette_entries() {
        assert_eq!(
            MODE_13H_PALETTE[usize::from(nearest_index([0.0, 0.0, 0.0]))],
            (0, 0, 0)
        );
        let (r, g, b) = MODE_13H_PALETTE[usize::from(nearest_index([255.0, 255.0, 255.0]))];
        assert!(r > 240 && g > 240 && b > 240);
    }

    #[test]
    fn a_model_skips_the_effect_colours_a_cel_may_take() {
        let magenta = [252.0, 0.0, 252.0];
        assert_eq!(nearest_index(magenta), 30);
        assert_eq!(MODE_13H_PALETTE.get(30), Some(&(248, 108, 176)));
        assert_eq!(nearest_index_from(magenta, &MODE_13H_PALETTE, 0), 209);
        assert_eq!(MODE_13H_PALETTE.get(209), Some(&(252, 0, 252)));
    }

    #[test]
    fn an_exact_or_near_entry_below_200_is_taken_at_its_lowest_index() {
        assert_eq!(nearest_index([128.0, 64.0, 32.0]), 133);
        assert_eq!(nearest_index([120.0, 56.0, 24.0]), 133);
        assert_eq!(MODE_13H_PALETTE.get(133), Some(&(120, 56, 24)));
        // Indices 14, 39 and 214 all hold (116, 104, 104).
        for i in [14, 39, 214] {
            assert_eq!(MODE_13H_PALETTE.get(i), Some(&(116, 104, 104)));
        }
        assert_eq!(nearest_index([116.0, 104.0, 104.0]), 14);
    }

    #[test]
    fn a_saturated_green_keeps_its_colour() {
        // Kenney's roof green snapped by RGB distance to a grey-green of equal lightness.
        let i = nearest_index([97.0, 203.0, 139.0]);
        let (r, g, b) = MODE_13H_PALETTE
            .get(usize::from(i))
            .copied()
            .unwrap_or_default();
        assert!(
            g > r && g > b && u16::from(g) > u16::from(b) + 40,
            "{i}: {r},{g},{b}"
        );
    }

    #[test]
    fn a_pure_red_stays_red() {
        let i = nearest_index([255.0, 0.0, 0.0]);
        let (r, g, b) = MODE_13H_PALETTE
            .get(usize::from(i))
            .copied()
            .unwrap_or_default();
        assert!(r > 150 && g < 100 && b < 100, "{i}: {r},{g},{b}");
    }

    /// `RoadKit` documents each piece's open edges in the mesh's own axes; the loader must keep
    /// them, so a piece meets its road where `stunt_core` turns it to.
    #[test]
    fn each_road_piece_opens_on_the_edges_road_kit_names() {
        let root = crate::test_support::workspace_root();
        let packs = root.join("assets/packs");
        // Edges `+x`, `+z`, `-x`, `-z`: a corner touches the middle of an edge only where the
        // asphalt reaches it.
        let opens = |model: &str| -> [bool; 4] {
            let mesh = load_glb_path(&packs.join(model), &MODE_13H_PALETTE, None, None, None)
                .expect("road piece loads");
            let corners: Vec<[f32; 3]> = mesh.triangles.iter().flat_map(|(t, _)| *t).collect();
            [(0, 0.5), (2, 0.5), (0, -0.5), (2, -0.5)].map(|(axis, side): (usize, f32)| {
                let across = 2 - axis;
                corners
                    .iter()
                    .any(|c| (c[axis] - side).abs() < 1e-3 && c[across].abs() < 0.2)
            })
        };
        for (model, arms) in [
            (
                "kenney/City Kit - Roads/Models/GLB format/road-straight.glb",
                [true, false, true, false],
            ),
            (
                "kenney/City Kit - Roads/Models/GLB format/road-bend.glb",
                [false, true, true, false],
            ),
            (
                "kenney/City Kit - Roads/Models/GLB format/road-intersection.glb",
                [true, true, true, false],
            ),
            (
                "kenney/City Kit - Roads/Models/GLB format/road-crossroad.glb",
                [true; 4],
            ),
        ] {
            assert_eq!(opens(model), arms, "{model}");
        }
    }

    #[test]
    fn paved_road_pieces_have_no_kerb_above_the_asphalt() {
        let root = crate::test_support::workspace_root();
        let mesh = load_glb_path(
            &root.join("assets/packs/kenney/City Kit - Roads/Models/GLB format/road-straight.glb"),
            &MODE_13H_PALETTE,
            None,
            None,
            None,
        )
        .expect("road loads");
        assert!(
            mesh.triangles
                .iter()
                .any(|(t, _)| t.iter().any(|c| c[1] > ASPHALT_Y + 1e-4))
        );
        let paved = pave_kerbs(mesh);
        assert!(
            paved
                .triangles
                .iter()
                .all(|(t, _)| t.iter().all(|c| c[1] <= ASPHALT_Y + 1e-4))
        );
        // The sidewalk band at the tile's edge (`z` past 0.4) now wears the asphalt's colour.
        let edge: Vec<u8> = paved
            .triangles
            .iter()
            .filter(|(t, _)| {
                (t[0][2] + t[1][2] + t[2][2]) / 3.0 > 0.41
                    && t.iter().all(|c| (c[1] - ASPHALT_Y).abs() < 1e-4)
            })
            .map(|&(_, colour)| colour)
            .collect();
        let middle: Vec<u8> = paved
            .triangles
            .iter()
            .filter(|(t, _)| {
                ((t[0][2] + t[1][2] + t[2][2]) / 3.0).abs() < 0.39
                    && t.iter().all(|c| (c[1] - ASPHALT_Y).abs() < 1e-4)
            })
            .map(|&(_, colour)| colour)
            .collect();
        assert!(
            !edge.is_empty() && edge.iter().all(|c| middle.contains(c)),
            "{edge:?} {middle:?}"
        );
    }

    #[test]
    fn every_committed_mapping_model_loads_with_triangles() {
        let root = crate::test_support::workspace_root();
        let file = committed_features();
        let districts = file.district.iter().flat_map(|r| &r.models);
        let roads = file
            .roads
            .iter()
            .flat_map(|r| [&r.straight, &r.bend, &r.junction, &r.crossroad]);
        let features = file
            .asset
            .iter()
            .flat_map(|r| &r.models)
            .chain(districts)
            .chain(roads)
            .map(|m| (&[][..], m));
        let packs = committed_packs();
        let packed = packs.iter().flat_map(|(_, pack)| {
            pack.asset
                .iter()
                .flat_map(|r| &r.models)
                .map(|m| (&*pack.composite, m))
        });
        for (composites, model) in features.chain(packed) {
            let mesh = load_mapped(&root, composites, model, None);
            assert!(!mesh.triangles.is_empty(), "{model} has no triangles");
            assert_eq!(mesh.corner_colours.len(), mesh.triangles.len(), "{model}");
            assert_eq!(mesh.corner_normals.len(), mesh.triangles.len(), "{model}");
        }
    }

    #[test]
    fn a_gouraud_ramp_stops_where_the_palette_stops_being_a_shade() {
        let mut snap = [(0, 0, 0); 256];
        for (i, v) in [(10, 80), (11, 90), (12, 100), (13, 110), (14, 120)] {
            snap[i] = (v, v, v / 2);
        }
        // Too light at 15, and another hue below 10.
        snap[15] = (216, 198, 146);
        snap[9] = (40, 40, 120);
        assert_eq!(ramp_around(12, &snap), [10, 14]);
        assert_eq!(ramp_around(10, &snap), [10, 12]);
        // A lone copy of 12's colour takes 12's ramp.
        snap[100] = snap[12];
        assert_eq!(gouraud_ramp(100, &snap), [10, 14]);
    }

    /// The modern look's corner colours keep the texture's own colours, unsnapped (#1950): a
    /// Kenney building holds more distinct corner colours than palette entries it snaps to, and
    /// colours no palette entry has; its corner normals are unit length.
    #[test]
    fn corner_colours_keep_the_texture_unsnapped_and_normals_are_unit() {
        let root = crate::test_support::workspace_root();
        let mesh = load_glb_path(
            &root
                .join("assets/packs/kenney/City Kit - Commercial/Models/GLB format/building-a.glb"),
            &MODE_13H_PALETTE,
            None,
            None,
            None,
        )
        .expect("model loads");
        let corners: std::collections::BTreeSet<[u8; 3]> =
            mesh.corner_colours.iter().flatten().copied().collect();
        let snapped: std::collections::BTreeSet<u8> =
            mesh.triangles.iter().map(|(_, i)| *i).collect();
        assert!(
            corners.len() > snapped.len(),
            "{} <= {}",
            corners.len(),
            snapped.len()
        );
        assert!(
            corners
                .iter()
                .any(|&[r, g, b]| !MODE_13H_PALETTE.contains(&(r, g, b))),
            "every corner colour is a palette entry"
        );
        for n in mesh.corner_normals.iter().flatten() {
            let length = n.iter().map(|v| v * v).sum::<f32>().sqrt();
            assert!((length - 1.0).abs() < 1e-3, "{n:?}");
        }
    }

    /// Every `letter:` generator has a committed glyph that loads with triangles, its front and
    /// back faces snapping to a red entry of the island palette and its sides to a light one (#2110).
    #[test]
    fn every_letter_has_a_two_tone_glyph() {
        let root = crate::test_support::workspace_root();
        let text = std::fs::read_to_string(root.join("data/open/prop_assets.toml"))
            .expect("mapping reads");
        let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
        let dir = root
            .join("assets/packs")
            .join(&file.letters.expect("a [letters] row").dir);
        // The palette the island draws in, as `read_open_models` snaps pack models to it.
        let palette = crate::island_features::parse_palette(
            &std::fs::read_to_string(root.join("data/open/palette.toml")).expect("palette reads"),
        )
        .expect("palette parses")
        .expect("an island palette");
        let snap = palette.apply(&MODE_13H_PALETTE);
        let mut total = 0;
        for name in stunt_core::world::LETTER_NAMES {
            let token = name.strip_prefix("letter:").expect("letter: prefix");
            let path = dir.join(letter_file(token));
            total += std::fs::metadata(&path).expect("glyph file").len();
            let mesh = load_glb_path(&path, &snap, Some(&palette), None, None).expect(token);
            let (lo, hi) = mesh.triangles.iter().flat_map(|(t, _)| t).fold(
                ([f32::MAX; 3], [f32::MIN; 3]),
                |(lo, hi), c| {
                    (
                        [0, 1, 2].map(|i| lo[i].min(c[i])),
                        [0, 1, 2].map(|i| hi[i].max(c[i])),
                    )
                },
            );
            for i in 0..3 {
                assert!(
                    lo[i].abs() < 1e-3 && (hi[i] - 1.0).abs() < 1e-3,
                    "{token} {lo:?} {hi:?}"
                );
            }
            let colours: std::collections::BTreeSet<u8> =
                mesh.triangles.iter().map(|(_, c)| *c).collect();
            assert_eq!(colours.len(), 2, "{token}: {colours:?}");
            let rgb = |i: &u8| snap[usize::from(*i)];
            let red = colours
                .iter()
                .map(rgb)
                .filter(|&(r, g, b)| u16::from(r) > u16::from(g.max(b)) + 40)
                .count();
            let light = colours
                .iter()
                .map(rgb)
                .filter(|&(r, g, b)| r.min(g).min(b) > 150)
                .count();
            assert_eq!((red, light), (1, 1), "{token}: {colours:?}");
        }
        assert!(total < 4_000_000, "{total} bytes over the budget");
    }

    #[test]
    fn letter_files_differ_by_case_on_any_file_system() {
        assert_eq!(letter_file("A"), "upper-A.glb");
        assert_eq!(letter_file("a"), "lower-a.glb");
        assert_eq!(letter_file("0"), "digit-0.glb");
        assert_eq!(letter_file("arrow_up"), "arrow_up.glb");
        let names: std::collections::BTreeSet<String> = stunt_core::world::LETTER_NAMES
            .iter()
            .map(|n| letter_file(n.trim_start_matches("letter:")).to_lowercase())
            .collect();
        assert_eq!(names.len(), stunt_core::world::LETTER_NAMES.len());
    }

    /// A `letter:` prop draws its glyph model; with no file for its token it keeps the wireframe floor.
    #[test]
    fn a_letter_prop_takes_its_glyph_and_keeps_the_floor_without_one() {
        let root = crate::test_support::workspace_root();
        let dir = std::env::temp_dir().join(format!("letters-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("props")).expect("temp dir");
        std::fs::write(
            dir.join("props/actors-letters.toml"),
            "[[prop]]\nid = 0x3C02\ngenerator = \"letter:excl\"\n",
        )
        .expect("props write");
        let unfitted = || car(0x3C02, generator_mesh("letter:excl"));
        let run = |folder: &str| {
            std::fs::write(
                dir.join("prop_assets.toml"),
                format!("[letters]\ndir = \"{folder}\"\n"),
            )
            .expect("mapping write");
            let mut features =
                crate::test_support::read_island_features(&root.join("data/open/features.toml"))
                    .expect("features");
            let mut props = [unfitted()];
            let glyph = format!(
                "assets/packs/quantico-letters/Models/{}",
                letter_file("excl")
            );
            let source: crate::MemSource = [
                (
                    "open/props/actors-letters.toml".to_owned(),
                    std::fs::read(dir.join("props/actors-letters.toml")).expect("props"),
                ),
                (
                    "open/prop_assets.toml".to_owned(),
                    std::fs::read(dir.join("prop_assets.toml")).expect("mapping"),
                ),
                (
                    glyph.clone(),
                    std::fs::read(root.join(&glyph)).expect("glyph"),
                ),
            ]
            .into_iter()
            .collect();
            apply_prop_assets(
                &mut props,
                &mut features,
                &OpenAssets {
                    source: &source,
                    open: "open/".into(),
                    packs: "assets/packs/".into(),
                },
                &PackOrder::default(),
                &MODE_13H_PALETTE,
                None,
                &PropSources::default(),
            )
            .expect("applies");
            props[0].mesh.clone()
        };
        let glyph = run("quantico-letters/Models");
        assert_ne!(glyph, unfitted().mesh, "the glyph replaces the floor");
        assert!(glyph.is_some_and(|m| !m.corner_normals.is_empty()));
        assert_eq!(run("no-such-folder"), generator_mesh("wireframe"));
        std::fs::remove_dir_all(&dir).expect("temp dir removes");
    }

    /// The plan's proportion guard: stretching a model to its prop's box may change its aspect by at
    /// most this factor between any two axes, the horizontal axes compared long to long.
    const MAX_STRETCH: f32 = 1.5;

    /// A car prop with `mesh`, id `id`.
    fn car(id: u16, mesh: Option<OpenModelMesh>) -> PropOpenModel {
        PropOpenModel {
            id,
            min: [0.0; 3],
            max: [1.0; 3],
            class: stunt_core::world::PropClass::Car,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            mesh,
            colour: None,
            dressing: None,
            scatter: None,
        }
    }

    #[test]
    fn a_pack_table_rejects_class_and_dress_rows() {
        for bad in [
            "[[asset]]\nclass = \"car\"\nmodels = [\"m.glb\"]\n",
            "[[asset]]\nid = 1\ndress = true\nlook = \"modern\"\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 1\nlook = \"modern\"\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 1\nscatter = 3\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 1\navoid = [38]\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 1\nmodels = []\n",
            "[[district]]\ngrid = 0\nmodels = [\"a.glb\"]\nlots = 1\nheight = [1, 2]\nwidth = 1\n",
        ] {
            assert!(parse_pack(bad).is_err(), "{bad}");
        }
        parse_pack("[[asset]]\nid = 1\nmodels = [\"m.glb\"]\n").expect("an id row");
    }

    #[test]
    fn prop_assets_rejects_id_rows_and_composites() {
        for bad in [
            "[[asset]]\nid = 1\nmodels = [\"m.glb\"]\n",
            "[[composite]]\nname = \"a\"\nplacements = []\n",
            "[pack]\nkeep_orientation = true\n",
        ] {
            let checked = toml::from_str::<AssetsFile>(bad)
                .map_err(LoadError::from)
                .and_then(|f| check_feature_rows(&f));
            assert!(checked.is_err(), "{bad}");
        }
    }

    /// A pack table covering a prop's id draws its model, and the default order's `generated`
    /// pack keeps a prop's generator mesh ahead of `kenney`.
    #[test]
    fn the_first_pack_covering_a_prop_draws_its_model() {
        let police = "kenney/Car Kit/Models/GLB format/police.glb";
        let row = format!("[[asset]]\nid = 0x0102\nmodels = [\"{police}\"]\n");
        let source = mem_source(
            &[("open/packs/kenney.toml", &row)],
            &[
                police,
                "kenney/Car Kit/Models/GLB format/Textures/colormap.png",
            ],
        );
        let generated = generator_mesh("lot:house");
        let props = || vec![car(0x0102, generated.clone())];
        let after = applied(&source, "generated,kenney", props()).expect("applies");
        assert_eq!(after[0].mesh, generated, "the generator draws first");
        let before = applied(&source, "kenney,generated", props()).expect("applies");
        assert_ne!(before[0].mesh, generated, "kenney draws first");
        assert!(
            before[0]
                .mesh
                .as_ref()
                .is_some_and(|m| !m.triangles.is_empty())
        );
    }

    /// A pack whose header keeps orientation marks each mesh it draws so, and no other pack's
    /// (D1, #2406); a row may not carry the key.
    #[test]
    fn a_kept_orientation_pack_marks_its_meshes() {
        let police = "kenney/Car Kit/Models/GLB format/police.glb";
        let row = format!("[[asset]]\nid = 0x0102\nmodels = [\"{police}\"]\n");
        let kept = format!("[pack]\nkeep_orientation = true\n\n{row}");
        let source = mem_source(
            &[
                ("open/packs/oriented.toml", &kept),
                ("open/packs/kenney.toml", &row),
            ],
            &[
                police,
                "kenney/Car Kit/Models/GLB format/Textures/colormap.png",
            ],
        );
        for (order, want) in [("oriented", true), ("kenney", false)] {
            let after = applied(&source, order, vec![car(0x0102, None)]).expect("applies");
            let mesh = after[0].mesh.as_ref().expect("a pack mesh");
            assert_eq!(mesh.keep_orientation, want, "{order}");
        }
        let on_row =
            format!("[[asset]]\nid = 1\nkeep_orientation = true\nmodels = [\"{police}\"]\n");
        assert!(parse_pack(&on_row).is_err(), "not a row key");
    }

    #[test]
    fn a_split_row_reads_the_generator_mesh_in_any_order() {
        let shed = "kenney/City Kit - Industrial/Models/GLB format/building-p.glb";
        let row = format!("[[asset]]\nid = 0x0102\nsplit = true\nmodels = [\"{shed}\"]\n");
        let source = mem_source(
            &[("open/packs/kenney.toml", &row)],
            &[
                shed,
                "kenney/City Kit - Industrial/Models/GLB format/Textures/colormap.png",
            ],
        );
        let generator = generator_mesh("lot:house");
        let mut prop = car(0x0102, generator.clone());
        prop.max = [20.0, 6.0, 20.0];
        for order in ["kenney", "kenney,generated"] {
            let after = applied(&source, order, vec![prop.clone()]).expect("applies");
            let mesh = after[0].mesh.as_ref().expect("a split mesh");
            assert_ne!(
                Some(mesh),
                generator.as_ref(),
                "{order}: the lots replace masses"
            );
            assert!(!mesh.triangles.is_empty(), "{order}");
        }
        let unsplit = applied(&source, "generated,kenney", vec![prop]).expect("applies");
        assert_eq!(
            unsplit[0].mesh, generator,
            "generated first keeps the generator"
        );
        let Err(error) = applied(&source, "kenney", vec![car(0x0102, None)]) else {
            panic!("a split row needs a generator mesh");
        };
        assert!(error.to_string().contains("split"), "{error}");
    }

    #[test]
    fn a_prop_no_pack_covers_draws_its_box_as_a_wireframe() {
        let source = mem_source(&[], &[]);
        let mut prop = car(0x0101, None);
        prop.solid = true;
        prop.min = [-1.0, 0.0, -2.0];
        prop.max = [1.0, 3.0, 2.0];
        let after = applied(&source, "generated", vec![prop.clone()]).expect("applies");
        assert_eq!(after[0].mesh, generator_mesh("wireframe"));
        assert_eq!(
            (after[0].min, after[0].max, after[0].solid, after[0].class),
            (prop.min, prop.max, prop.solid, prop.class),
            "box, solidity and class stay"
        );
        let mut generated = car(0x0103, generator_mesh("lot:house"));
        generated.plane = Some(stunt_core::world::PlaneKind::Jet.spec());
        let left_out = applied(&source, "generated", vec![generated.clone()]).expect("applies");
        assert_eq!(left_out[0].mesh, generated.mesh, "generated draws it");
        let source = mem_source(&[("open/packs/picks.toml", "")], &[]);
        let dropped = applied(&source, "picks", vec![generated]).expect("applies");
        assert_eq!(
            dropped[0].mesh,
            generator_mesh("wireframe"),
            "a pack left out draws nothing"
        );
        assert_eq!(dropped[0].plane, None);
    }

    /// A dress row stands its cave on a generator's mesh, and on no pack model ordered ahead of
    /// `generated`.
    #[test]
    fn a_dress_row_applies_only_over_a_generated_mesh() {
        let cave = "kenney/Nature Kit/Models/GLTF format/cliff_cave_stone.glb";
        let police = "kenney/Car Kit/Models/GLB format/police.glb";
        let dress = format!(
            "[[asset]]\nid = 0x05E6\ndress = true\nlook = \"modern\"\nmodels = [\"{cave}\"]\n"
        );
        let row = format!("[[asset]]\nid = 0x05E6\nmodels = [\"{police}\"]\n");
        let source = mem_source(
            &[
                ("open/prop_assets.toml", &dress),
                ("open/packs/other.toml", &row),
            ],
            &[
                cave,
                police,
                "kenney/Car Kit/Models/GLB format/Textures/colormap.png",
            ],
        );
        let hill = || vec![car(0x05E6, generator_mesh("tunnel:hill"))];
        let generated = applied(&source, "generated,other", hill()).expect("applies");
        assert!(
            generated[0].dressing.is_some(),
            "the cave stands on the hill"
        );
        let other = applied(&source, "other,generated", hill()).expect("applies");
        assert!(
            other[0].dressing.is_none(),
            "no cave on another pack's model"
        );
    }

    #[test]
    fn a_scatter_row_is_not_a_face_dress_row() {
        let file: AssetsFile = toml::from_str(concat!(
            "[[asset]]\nid = 0x05E9\ndress = true\nlook = \"modern\"\nscatter = 5\n",
            "size = [0.1, 0.2]\nmodels = [\"a.glb\", \"b.glb\"]\n",
        ))
        .expect("mapping parses");
        check_feature_rows(&file).expect("a valid scatter row");
        let p = car(0x05E9, None);
        assert!(pick_dress_row(&file, &p).is_none());
        assert_eq!(pick_scatter_row(&file, &p).map(|r| r.models.len()), Some(2));
        for bad in [
            "[[asset]]\nid = 0x05E9\nscatter = 5\nmodels = [\"a.glb\"]\n",
            "[[asset]]\nid = 0x05E9\ndress = true\nlook = \"modern\"\nsize = [0.1, 0.2]\nmodels = [\"a.glb\"]\n",
            "[[asset]]\nid = 0x05E9\ndress = true\nlook = \"modern\"\nscatter = 5\nsize = [nan, 0.2]\nmodels = [\"a.glb\"]\n",
            "[[asset]]\nid = 0x05E9\ndress = true\nlook = \"modern\"\nscatter = 5\nsize = [0.1, inf]\nmodels = [\"a.glb\"]\n",
            "[[asset]]\nid = 0x05E9\ndress = true\nlook = \"modern\"\nscatter = 5\nsize = [0.3, 0.1]\nmodels = [\"a.glb\"]\n",
        ] {
            let file: AssetsFile = toml::from_str(bad).expect("mapping parses");
            assert!(check_feature_rows(&file).is_err(), "{bad}");
        }
    }

    #[test]
    fn check_feature_rows_rejects_bad_dress_rows() {
        let check = |text: &str| {
            let file = toml::from_str::<AssetsFile>(text)?;
            check_feature_rows(&file)
        };
        for bad in [
            "[[asset]]\nclass = \"car\"\ndress = true\nlook = \"modern\"\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nids = [1, 2]\ndress = true\nlook = \"modern\"\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 0x05F1\ndress = true\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 0x05F1\nlook = \"modern\"\nmodels = [\"m.glb\"]\n",
            "[[asset]]\nid = 0x05F1\ndress = true\nlook = \"classic\"\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 0x05F1\ndress = true\nlook = \"modern\"\nyaw = 1\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 1\ndress = true\nlook = \"modern\"\nsplit = true\nmodels = [\"d.glb\"]\n",
        ] {
            assert!(check(bad).is_err(), "{bad}");
        }
        check("[[asset]]\nid = 0x05F1\ndress = true\nlook = \"modern\"\nmodels = [\"d.glb\"]\n")
            .expect("a valid dress row");
    }

    #[test]
    fn a_pack_table_rejects_bad_ids_and_split_rows() {
        for bad in [
            "[[asset]]\nids = [1, 2]\nid = 3\nmodels = [\"m.glb\"]\n",
            "[[asset]]\nmodels = [\"m.glb\"]\n",
            "[[asset]]\nids = [1, 2]\nsplit = true\nmodels = []\n",
            "[[asset]]\nids = [1, 2]\nlots = 2\nmodels = [\"m.glb\"]\n",
        ] {
            assert!(parse_pack(bad).is_err(), "{bad}");
        }
        parse_pack("[[asset]]\nids = [1, 2]\nsplit = true\nlots = 1\nmodels = [\"m.glb\"]\n")
            .expect("a valid split row");
    }

    const TREE_ROW: &str = "[[recipe]]\nid = 1\nrecipe = \"tree\"\n\
        params = { species = \"round\", leaf = \"#647718\" }\n";

    #[test]
    fn a_pack_table_rejects_bad_recipe_rows() {
        parse_pack(TREE_ROW).expect("a valid recipe row");
        for bad in [
            TREE_ROW.replace("tree", "bridge"),
            "[[recipe]]\nid = 1\nrecipe = \"building_kind\"\n\
                params = { kind = \"warehouse\" }\n"
                .to_owned(),
            "[[recipe]]\nid = 1\nrecipe = \"building\"\n\
                params = { wall = \"#808080\", masses = [ { box = [0, 0, 1, 1], h = 1 } ] }\n"
                .to_owned(),
            TREE_ROW.replace("round", "oak"),
            format!("{TREE_ROW}yaw = 1\n"),
            format!("{TREE_ROW}yaw = 4\n"),
            format!("{TREE_ROW}\n{TREE_ROW}"),
            format!("{TREE_ROW}\n[[asset]]\nid = 1\nmodels = [\"m.glb\"]\n"),
        ] {
            assert!(parse_pack(&bad).is_err(), "{bad}");
        }
    }

    /// A folder pack's `pack.toml` header and per-recipe rows load like the one-file form, and
    /// a recipe's error names its shard.
    #[test]
    fn a_folder_pack_reads_its_header_and_each_recipe_file() {
        let shapes = "id,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,tris,near\n\
            0x0001,0,0,0,4,9,3,,,6,2000\n";
        let source = mem_source(
            &[
                (
                    "open/packs/stunt-gen/pack.toml",
                    "[pack]\nkeep_orientation = true\n",
                ),
                (
                    "open/packs/stunt-gen/tree.toml",
                    &format!("{TREE_ROW}yaw = 2\n"),
                ),
                ("open/shapes.csv", shapes),
            ],
            &[],
        );
        let mut tree = car(1, None);
        tree.max = [4.0, 9.0, 3.0];
        let after = applied(&source, "stunt-gen", vec![tree]).expect("applies");
        let mesh = after[0].mesh.as_ref().expect("a recipe mesh");
        assert!(mesh.keep_orientation, "the header's keep_orientation");
        assert_eq!(mesh.yaw_quarters, 2, "the row's yaw");
        let file = crate::packs::read_pack(&mem_assets(&source), "stunt-gen")
            .expect("reads")
            .expect("a pack");
        assert_eq!(
            file.row_key("stunt-gen", &file.recipe[0]),
            "packs/stunt-gen/tree.toml"
        );
    }

    /// A folder pack refuses rows in its header, a row in another recipe's file, ids out of
    /// order or in two files, anything but recipe rows in a shard, a missing header, and being a
    /// file too.
    #[test]
    fn a_folder_pack_rejects_misplaced_rows() {
        let tree2 = TREE_ROW.replace("id = 1", "id = 2");
        let header = "[pack]\nkeep_orientation = true\n";
        let cases: Vec<(&str, Vec<(&str, String)>)> = vec![
            (
                "rows belong",
                vec![("pack.toml", format!("{header}\n{TREE_ROW}"))],
            ),
            (
                "belongs in tree.toml",
                vec![
                    ("pack.toml", header.to_owned()),
                    ("fence.toml", TREE_ROW.to_owned()),
                ],
            ),
            (
                "ids must ascend",
                vec![
                    ("pack.toml", header.to_owned()),
                    ("tree.toml", format!("{tree2}\n{TREE_ROW}")),
                ],
            ),
            (
                "also named in",
                vec![
                    ("pack.toml", header.to_owned()),
                    ("tree.toml", TREE_ROW.to_owned()),
                    (
                        "bin.toml",
                        "[[recipe]]\nid = 1\nrecipe = \"bin\"\nparams = { kind = \"trash_can\" }\n"
                            .to_owned(),
                    ),
                ],
            ),
            (
                "unknown field",
                vec![
                    ("pack.toml", header.to_owned()),
                    ("tree.toml", format!("{header}\n{TREE_ROW}")),
                ],
            ),
            ("no pack.toml", vec![("tree.toml", TREE_ROW.to_owned())]),
        ];
        for (want, files) in cases {
            let keyed: Vec<(String, String)> = files
                .iter()
                .map(|(f, t)| (format!("open/packs/stunt-gen/{f}"), t.clone()))
                .collect();
            let refs: Vec<(&str, &str)> = keyed
                .iter()
                .map(|(k, t)| (k.as_str(), t.as_str()))
                .collect();
            let source = mem_source(&refs, &[]);
            let err = crate::packs::read_pack(&mem_assets(&source), "stunt-gen")
                .err()
                .unwrap_or_else(|| panic!("{want}: accepted"));
            assert!(err.to_string().contains(want), "{want}: {err}");
        }
        let source = mem_source(
            &[
                ("open/packs/stunt-gen.toml", TREE_ROW),
                ("open/packs/stunt-gen/pack.toml", header),
            ],
            &[],
        );
        let err = crate::packs::read_pack(&mem_assets(&source), "stunt-gen").err();
        assert!(err.is_some_and(|e| e.to_string().contains("keep one")));
        let source = mem_source(
            &[
                ("open/packs/stunt-gen.toml", TREE_ROW),
                ("open/packs/stunt-gen/tree.toml", TREE_ROW),
            ],
            &[],
        );
        let err = crate::packs::read_pack(&mem_assets(&source), "stunt-gen").err();
        assert!(
            err.is_some_and(|e| e.to_string().contains("keep one")),
            "file and shards"
        );
    }

    /// A far version with no `near` placement is budgeted by its own placements.
    #[test]
    fn a_far_row_is_budgeted_by_its_own_placements() {
        let table = format!("[pack]\nkeep_orientation = true\n\n{TREE_ROW}");
        let shapes = "id,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,tris,near\n\
            0x0001,0,0,0,4,9,3,,,6,0\n";
        let built = |far: &str| {
            let files = [
                ("open/packs/stunt-gen.toml", table.as_str()),
                ("open/shapes.csv", shapes),
                ("open/far-shapes.csv", far),
            ];
            let source = mem_source(&files, &[]);
            let mut tree = car(1, None);
            tree.max = [4.0, 9.0, 3.0];
            applied(&source, "stunt-gen", vec![tree]).map(|after| {
                after[0]
                    .mesh
                    .as_ref()
                    .expect("a recipe mesh")
                    .triangles
                    .len()
            })
        };
        let header = "far,relation,finer,placed\n";
        let few = built(&format!("{header}0x0001,one,0x0002,1\n")).expect("applies");
        let many = built(&format!("{header}0x0001,one,0x0002,2000\n")).expect("applies");
        assert!(few > 60, "placed once, it spends the floor of 200: {few}");
        // budget(6, 2000): 60 tris, the share floor.
        assert!(many <= 60, "placed 2,000 times: {many}");
        let err = built(&format!("{header}0x0001,one,0x0002,x\n")).expect_err("not a count");
        assert!(err.to_string().contains("far-shapes.csv: row 2"), "{err}");
    }

    /// A recipe row's model fills its prop's box within the `shapes.csv` budget, keeps its
    /// orientation, turns by its yaw and takes palette indices from the snap.
    #[test]
    fn a_recipe_row_builds_its_model_within_its_budget() {
        let table = format!("[pack]\nkeep_orientation = true\n\n{TREE_ROW}yaw = 2\n");
        let shapes = "id,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,tris,near\n\
            0x0001,0,0,0,4,9,3,,,6,2000\n";
        let source = mem_source(
            &[
                ("open/packs/stunt-gen.toml", &table),
                ("open/shapes.csv", shapes),
            ],
            &[],
        );
        let mut tree = car(1, None);
        tree.max = [4.0, 9.0, 3.0];
        let after = applied(&source, "stunt-gen", vec![tree]).expect("applies");
        let mesh = after[0].mesh.as_ref().expect("a recipe mesh");
        assert!(mesh.keep_orientation, "kept orientation");
        assert_eq!(mesh.yaw_quarters, 2, "the row's yaw");
        // budget(6, 2000): 60 tris, the share floor.
        assert!(
            mesh.triangles.len() <= 60,
            "{} triangles",
            mesh.triangles.len()
        );
        assert!(
            mesh.triangles
                .iter()
                .all(|(_, i)| usize::from(*i) < SNAP_ENTRIES),
            "snapped"
        );
        let (lo, hi) = (0..3).fold(([f32::MAX; 3], [f32::MIN; 3]), |(mut lo, mut hi), a| {
            for c in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
                lo[a] = lo[a].min(c[a]);
                hi[a] = hi[a].max(c[a]);
            }
            (lo, hi)
        });
        for (a, want) in [4.0, 9.0, 3.0].into_iter().enumerate() {
            assert!((hi[a] - lo[a] - want).abs() < 1e-3, "axis {a}");
        }
    }

    #[test]
    fn signal_orange_alone_reaches_an_effect_entry() {
        use stunt_core::world::SmoothTriangle;
        use stunt_gen::colour::swatch;
        let mut mesh = OpenModelMesh::default();
        for &(_, colour) in swatch::ALL {
            mesh.triangles.push(([[0.0; 3]; 3], 0));
            mesh.corner_colours.push([colour.0; 3]);
        }
        let smooth_orange = mesh.triangles.len();
        mesh.triangles.push(([[0.0; 3]; 3], 0));
        mesh.corner_colours.push([swatch::SIGNAL_ORANGE.0; 3]);
        mesh.smooth.push(SmoothTriangle {
            triangle: smooth_orange,
            normals: [[0.0, 1.0, 0.0]; 3],
            ramp: [0; 2],
        });
        let island = crate::island_features::parse_palette("anchors = [[96, 178, 80]]")
            .expect("parses")
            .expect("has anchors");
        let snap = island.apply(&MODE_13H_PALETTE);
        let after = snap_recipe_mesh(mesh, 0, &snap, Some(&island));
        assert_eq!(after.smooth[0].ramp, [SIGNAL_ORANGE_ENTRY; 2]);
        for (&(name, colour), ((_, index), corners)) in swatch::ALL
            .iter()
            .zip(after.triangles.iter().zip(&after.corner_colours))
        {
            if colour == swatch::SIGNAL_ORANGE {
                assert_eq!(*index, SIGNAL_ORANGE_ENTRY, "{name}");
                assert_eq!(*corners, [colour.0; 3], "{name} keeps its colour");
            } else {
                assert!(usize::from(*index) < SNAP_ENTRIES, "{name} took {index}");
            }
        }
        assert_eq!(
            MODE_13H_PALETTE[usize::from(SIGNAL_ORANGE_ENTRY)],
            swatch::SIGNAL_ORANGE.0.into()
        );
    }

    /// The ids of a pack table's rows.
    fn pack_ids(pack: &PackFile) -> std::collections::BTreeSet<u16> {
        pack.asset
            .iter()
            .flat_map(|r| r.id.into_iter().chain(r.ids.iter().copied()))
            .collect()
    }

    /// `people` holds the 23 posed crew (#2491) and `picks` 6 other ids (towers, hangars, and
    /// the tank `0x3E29`, the one with no generator); `kenney` the 42 with no generator plus the 216
    /// building, lot, town-block and wall ids that went back to their generators (ADR 0069,
    /// #2401); no id is in two of them.
    #[test]
    fn picks_and_kenney_split_the_old_id_rows_by_generator() {
        let root = crate::test_support::workspace_root();
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let packs = committed_packs();
        let ids = |name: &str| pack_ids(&packs.iter().find(|(n, _)| n == name).expect("pack").1);
        let (people, picks, kenney) = (ids("people"), ids("picks"), ids("kenney"));
        assert_eq!((people.len(), picks.len(), kenney.len()), (23, 6, 258));
        assert!(picks.is_disjoint(&kenney) && people.is_disjoint(&picks));
        assert!(people.is_disjoint(&kenney));
        let generator = |id: &u16| {
            props
                .iter()
                .find(|p| p.id == *id)
                .and_then(|p| p.mesh.as_ref())
                .is_some()
        };
        let bare: Vec<u16> = people
            .iter()
            .chain(&picks)
            .copied()
            .filter(|id| !generator(id))
            .collect();
        assert_eq!(bare, [0x3E29], "people and picks ids with no generator");
        assert_eq!(kenney.iter().filter(|id| !generator(id)).count(), 42);
    }

    /// The pack name [`resolve`] picks for `p`: `generated`, the winning table pack's name, or
    /// `floor`.
    fn resolved_pack_name<'a>(packs: &'a [crate::packs::Pack], p: &PropOpenModel) -> &'a str {
        match resolve(packs, p) {
            Resolved::Generated => GENERATED,
            Resolved::Table { name, .. } | Resolved::Recipe { name, .. } => name,
            Resolved::Floor => "floor",
        }
    }

    /// Under the default order, a committed prop a table pack before `generated` covers draws
    /// from the first such pack covering it, every `stunt-gen` recipe row names a committed
    /// prop, the prop count matches the `[[prop]]` rows in `data/open/props/*.toml`, and no
    /// prop draws the floor.
    #[test]
    fn the_default_order_resolves_each_committed_prop_to_its_pack() {
        let root = crate::test_support::workspace_root();
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let source = crate::test_support::repo_source();
        let assets = crate::test_support::repo_assets(&source);
        let packs = read_packs(&assets, &PackOrder::default()).expect("packs read");
        let generated_at = packs
            .iter()
            .position(|pack| matches!(pack, crate::packs::Pack::Generated))
            .expect("default order has generated");
        let mut floor = Vec::new();
        for p in &props {
            let got = resolved_pack_name(&packs, p);
            if got == "floor" {
                floor.push(p.id);
            }
            let expected = packs[..generated_at].iter().find_map(|pack| match pack {
                crate::packs::Pack::Table { name, file }
                    if file.asset.iter().any(|r| r.maps(p.id))
                        || file.recipe.iter().any(|r| r.id == p.id) =>
                {
                    Some(name.as_str())
                }
                _ => None,
            });
            if let Some(expected) = expected {
                assert!(
                    matches!(
                        resolve(&packs, p),
                        Resolved::Table { .. } | Resolved::Recipe { .. }
                    ) && got == expected,
                    "prop {:#06X}: expected table/recipe pack {expected}, got pack {got}",
                    p.id
                );
            }
        }
        assert_eq!(floor, Vec::<u16>::new());
        let committed: std::collections::BTreeSet<u16> = props.iter().map(|p| p.id).collect();
        let stunt_gen = packs
            .iter()
            .find_map(|pack| match pack {
                crate::packs::Pack::Table { name, file } if name == "stunt-gen" => Some(file),
                _ => None,
            })
            .expect("stunt-gen pack in default order");
        for row in &stunt_gen.recipe {
            assert!(
                committed.contains(&row.id),
                "stunt-gen recipe row {:#06X} is not a committed prop",
                row.id
            );
        }
        let mut want = 0;
        for entry in std::fs::read_dir(root.join("data/open/props")).expect("props folder") {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|ext| ext == "toml") {
                let text = std::fs::read_to_string(&path).expect("props file reads");
                want += text
                    .lines()
                    .filter(|line| line.trim() == "[[prop]]")
                    .count();
            }
        }
        assert_eq!(props.len(), want);
    }

    /// Prints the default order's per-pack prop counts for a PR body: `cargo test -p stunt-scene
    /// --lib print_default_order_pack_counts -- --ignored --nocapture`.
    #[test]
    #[ignore = "prints the counts for PR bodies"]
    fn print_default_order_pack_counts() {
        let root = crate::test_support::workspace_root();
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let source = crate::test_support::repo_source();
        let assets = crate::test_support::repo_assets(&source);
        let packs = read_packs(&assets, &PackOrder::default()).expect("packs read");
        let mut counts = std::collections::BTreeMap::<&str, usize>::new();
        for p in &props {
            *counts.entry(resolved_pack_name(&packs, p)).or_default() += 1;
        }
        for (name, count) in &counts {
            println!("{name}: {count}");
        }
        println!("total: {}", counts.values().sum::<usize>());
    }

    /// The #2637 pilot rows resolve by pack order, keep their final box origin and have no
    /// dress, split or scatter rows. `0x058A` keeps its generated fallback mesh; `0x05D8` lost
    /// its own with `bridge:piers` (#2330), so `generated` alone leaves it to the floor.
    #[test]
    fn pilot_arched_bridges_resolve_by_pack_order_and_keep_any_generated_fallback() {
        let root = crate::test_support::workspace_root();
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let source = crate::test_support::repo_source();
        let assets = crate::test_support::repo_assets(&source);
        let features = committed_features();
        let packs_in_tables = committed_packs();
        let base_features =
            crate::test_support::read_island_features(&root.join("data/open/features.toml"))
                .expect("features read");
        let cases = [
            (0x058Au16, Some("bridge:deck"), "footbridge", 440u32),
            (0x05D8, None, "pier_bent", 1740),
        ];
        for &(id, generator, kind, want_budget) in &cases {
            let prop = props
                .iter()
                .find(|p| p.id == id)
                .unwrap_or_else(|| panic!("no prop {id:#06X}"));
            let (want_min, want_max) = match id {
                0x058A => ([0.0, 0.0, -5.0], [1.0, 2.0, 5.0]),
                _ => ([-1.5, 0.0, -6.0], [1.5, 10.3, 6.0]),
            };
            for axis in 0..3 {
                assert!(
                    (prop.min[axis] - want_min[axis]).abs() < 1e-4
                        && (prop.max[axis] - want_max[axis]).abs() < 1e-4,
                    "{id:#06X} box axis {axis}: {:?}..{:?}",
                    prop.min,
                    prop.max
                );
            }
            assert_eq!(
                prop.mesh,
                generator.and_then(generator_mesh),
                "{id:#06X} fallback"
            );
            assert!(
                features.asset.iter().all(|row| !row.maps(id)),
                "pilot {id:#06X} has a prop_assets dress or scatter row"
            );
            for (name, pack) in &packs_in_tables {
                assert!(
                    pack.asset.iter().all(|row| !row.maps(id)),
                    "pilot {id:#06X} has an asset row in {name}"
                );
            }
            let shapes = crate::island_features::parse_shapes(
                &std::fs::read_to_string(root.join("data/open/shapes.csv")).expect("shapes read"),
            )
            .expect("shapes parse");
            let shape = shapes
                .iter()
                .find(|s| s.id == id)
                .unwrap_or_else(|| panic!("no shape row {id:#06X}"));
            let budget = stunt_gen::budget(shape.tris.unwrap_or(0), shape.near);
            assert_eq!(budget, want_budget, "budget for {id:#06X}");

            let orders = [
                ("default", PackOrder::default(), "stunt-gen"),
                (
                    "stunt-gen",
                    "stunt-gen".parse().expect("order"),
                    "stunt-gen",
                ),
                (
                    "generated",
                    "generated".parse().expect("order"),
                    "generated",
                ),
                (
                    "stunt-gen,generated",
                    "stunt-gen,generated".parse().expect("order"),
                    "stunt-gen",
                ),
                (
                    "generated,stunt-gen",
                    "generated,stunt-gen".parse().expect("order"),
                    "generated",
                ),
                (
                    "kenney,generated,stunt-gen",
                    "kenney,generated,stunt-gen".parse().expect("order"),
                    "generated",
                ),
                (
                    "kenney,stunt-gen,generated",
                    "kenney,stunt-gen,generated".parse().expect("order"),
                    "stunt-gen",
                ),
            ];
            let mut recipe_mesh: Option<OpenModelMesh> = None;
            for (label, order, want) in orders {
                // With no fallback, only an order without `stunt-gen` misses the recipe.
                let want = match generator {
                    Some(_) => want,
                    None if order.to_string().contains("stunt-gen") => "stunt-gen",
                    None => "floor",
                };
                let packs = read_packs(&assets, &order).expect("packs read");
                let winner = match resolve(&packs, prop) {
                    Resolved::Recipe { name, file, row } => {
                        assert_eq!(name, "stunt-gen", "{id:#06X} {label}");
                        assert!(
                            file.pack.keep_orientation,
                            "stunt-gen pack keeps orientation"
                        );
                        assert_eq!(row.recipe, "bridge", "{id:#06X} {label}");
                        assert_eq!(row.yaw, 0, "{id:#06X} {label}");
                        assert!(row.seed.is_none(), "{id:#06X} {label}: default seed");
                        assert_eq!(
                            row.params.get("kind").and_then(toml::Value::as_str),
                            Some(kind),
                            "{id:#06X} {label}"
                        );
                        let mesh = build_recipe(row, prop, budget, &MODE_13H_PALETTE, None)
                            .unwrap_or_else(|e| panic!("{id:#06X} {label}: {e}"));
                        assert!(mesh.keep_orientation, "{id:#06X} {label}");
                        assert_eq!(mesh.yaw_quarters, 0, "{id:#06X} {label}");
                        assert_eq!(
                            mesh.fit_turns(prop.min, prop.max),
                            0,
                            "{id:#06X} {label}: no fit turns"
                        );
                        let (mlo, mhi) = pilot_bounds(&mesh);
                        assert!(
                            mhi[2] - mlo[2] > mhi[0] - mlo[0],
                            "{id:#06X} {label}: recipe is Z-long"
                        );
                        assert!(
                            mesh.triangles.len() <= usize::try_from(budget).expect("u32 usize"),
                            "{id:#06X} {label}: triangles {} over {budget}",
                            mesh.triangles.len()
                        );
                        let (lo, hi) = pilot_bounds(&mesh.fitted(prop.min, prop.max));
                        for axis in 0..3 {
                            assert!(
                                (lo[axis] - prop.min[axis]).abs() < 1e-3
                                    && (hi[axis] - prop.max[axis]).abs() < 1e-3,
                                "{id:#06X} {label}: fitted box axis {axis} {lo:?}..{hi:?} vs \
                                 {:?}..{:?}",
                                prop.min,
                                prop.max
                            );
                        }
                        if let Some(first) = &recipe_mesh {
                            assert_eq!(first, &mesh, "{id:#06X} {label}: deterministic recipe");
                        } else {
                            recipe_mesh = Some(mesh);
                        }
                        "stunt-gen"
                    }
                    Resolved::Generated => {
                        let mesh = prop.mesh.as_ref().expect("generated mesh");
                        let generator = generator.expect("a generated prop has a generator");
                        assert_eq!(mesh, &generator_mesh(generator).expect(generator));
                        let (lo, hi) = pilot_bounds(&mesh.fitted(prop.min, prop.max));
                        for axis in 0..3 {
                            assert!(
                                (lo[axis] - prop.min[axis]).abs() < 1e-3
                                    && (hi[axis] - prop.max[axis]).abs() < 1e-3,
                                "{id:#06X} {label}: fallback box axis {axis} {lo:?}..{hi:?} vs \
                                 {:?}..{:?}",
                                prop.min,
                                prop.max
                            );
                        }
                        "generated"
                    }
                    Resolved::Table { name, .. } => {
                        panic!("{id:#06X} {label}: unexpected pack {name}")
                    }
                    Resolved::Floor => {
                        assert!(generator.is_none(), "{id:#06X} {label}: unexpected floor");
                        "floor"
                    }
                };
                assert_eq!(winner, want, "{id:#06X} {label}");
                if winner == "floor" {
                    continue;
                }
                assert!(
                    recipe_mesh.is_some() || want != "stunt-gen",
                    "{id:#06X} {label}: built the recipe mesh"
                );
                let mut loaded_props = vec![prop.clone()];
                let mut loaded_features = base_features.clone();
                apply_prop_assets(
                    &mut loaded_props,
                    &mut loaded_features,
                    &assets,
                    &order,
                    &MODE_13H_PALETTE,
                    None,
                    &PropSources::default(),
                )
                .unwrap_or_else(|e| panic!("{id:#06X} {label} apply_prop_assets: {e}"));
                let loaded = &loaded_props[0];
                assert!(loaded.plane.is_none(), "{id:#06X} {label}: plane cleared");
                assert!(loaded.dressing.is_none(), "{id:#06X} {label}: no dressing");
                assert!(loaded.scatter.is_none(), "{id:#06X} {label}: no scatter");
                let loaded_mesh = loaded.mesh.as_ref().expect("applied mesh");
                if want == "stunt-gen" {
                    assert_eq!(
                        loaded_mesh,
                        recipe_mesh.as_ref().expect("recipe mesh"),
                        "{id:#06X} {label}: apply_prop_assets built recipe mesh"
                    );
                } else {
                    assert_eq!(
                        loaded_mesh,
                        prop.mesh.as_ref().expect("generated mesh"),
                        "{id:#06X} {label}: apply_prop_assets kept fallback mesh"
                    );
                }
            }
        }
    }

    /// The #2576 named recipes and #2525 vessels follow pack precedence in forward and reverse orders.
    #[test]
    fn migrated_recipe_rows_resolve_by_pack_order_and_keep_available_fallbacks() {
        let root = crate::test_support::workspace_root();
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let source = crate::test_support::repo_source();
        let assets = crate::test_support::repo_assets(&source);
        let features = committed_features();
        let packs_in_tables = committed_packs();
        let base_features =
            crate::test_support::read_island_features(&root.join("data/open/features.toml"))
                .expect("features read");
        let shapes = crate::island_features::parse_shapes(
            &std::fs::read_to_string(root.join("data/open/shapes.csv")).expect("shapes read"),
        )
        .expect("shapes parse");
        let cases = [
            (
                0x4014u16,
                "building:flat:brick",
                "building",
                "car_wash",
                16404u32,
                1570u32,
            ),
            (
                0x069C,
                "building:gable:grey",
                "building",
                "house",
                1691,
                200,
            ),
            (0x400F, "building:flat:tan", "monument", "tank", 16399, 2000),
            (
                0x0383,
                "building:gable:brick",
                "stadium",
                "end_stand",
                899,
                200,
            ),
            (
                0x0384,
                "building:gable:brick",
                "stadium",
                "end_stand",
                900,
                580,
            ),
            (
                0x0385,
                "building:gable:brick",
                "stadium",
                "end_stand",
                901,
                200,
            ),
            (0x0386, "building:gable:brick", "channel", "ditch", 902, 200),
            (
                0x06F9,
                "building:flat:tan",
                "building",
                "twin_pavilion",
                1784,
                360,
            ),
            (0x3F4C, "building:flat:tan", "bin", "trash_can", 16204, 500),
            (0x3E04, "", "vessel", "carrier", 15876, 670),
            (0x3E19, "", "vessel", "submarine", 15897, 2000),
            (0x3E25, "", "vessel", "warship", 15909, 480),
            (0x3E26, "", "vessel", "gunboat", 15910, 2000),
            (0x3E50, "", "vessel", "carrier", 15952, 760),
            (0x4132, "", "vessel", "junk", 16754, 690),
            (0x413B, "", "vessel", "liner", 16763, 950),
            (0x413C, "", "vessel", "tanker", 16764, 880),
            (0x413E, "", "vessel", "riverboat", 16766, 2000),
            (0x4141, "", "vessel", "brigantine", 16769, 1370),
            (0x414C, "", "vessel", "rowboat", 16780, 680),
            (0x414D, "", "vessel", "sailboat", 16781, 520),
            (0x414E, "", "vessel", "sailboat", 16782, 500),
            (0x4153, "", "vessel", "sailboat", 16787, 500),
            (0x4154, "", "vessel", "speedboat", 16788, 610),
            (0x415F, "", "vessel", "tugboat", 16799, 1780),
            (0x4162, "", "vessel", "patrol_boat", 16802, 2000),
        ];
        let table_covers = |pack_name: &str, id: u16| {
            packs_in_tables
                .iter()
                .find(|(name, _)| name == pack_name)
                .is_some_and(|(_, pack)| pack.asset.iter().any(|row| row.maps(id)))
        };
        let orders = [
            ("default", PackOrder::default()),
            ("stunt-gen", "stunt-gen".parse().expect("order")),
            ("generated", "generated".parse().expect("order")),
            (
                "stunt-gen,generated",
                "stunt-gen,generated".parse().expect("order"),
            ),
            (
                "generated,stunt-gen",
                "generated,stunt-gen".parse().expect("order"),
            ),
            (
                "kenney,generated,stunt-gen",
                "kenney,generated,stunt-gen".parse().expect("order"),
            ),
            (
                "kenney,stunt-gen,generated",
                "kenney,stunt-gen,generated".parse().expect("order"),
            ),
            (
                "reverse-default",
                "kenney,generated,picks,people,stunt-gen"
                    .parse()
                    .expect("order"),
            ),
            (
                "alternate",
                "people,kenney,picks,generated,stunt-gen"
                    .parse()
                    .expect("order"),
            ),
        ];
        // Loading reads every table and model, so each order reads and applies once for all cases.
        let ordered: Vec<_> = orders
            .iter()
            .map(|(label, order)| {
                let packs = read_packs(&assets, order).expect("packs read");
                let mut loaded: Vec<PropOpenModel> = cases
                    .iter()
                    .map(|&(id, ..)| {
                        props
                            .iter()
                            .find(|p| p.id == id)
                            .unwrap_or_else(|| panic!("no prop {id:#06X}"))
                            .clone()
                    })
                    .collect();
                apply_prop_assets(
                    &mut loaded,
                    &mut base_features.clone(),
                    &assets,
                    order,
                    &MODE_13H_PALETTE,
                    None,
                    &PropSources::default(),
                )
                .unwrap_or_else(|e| panic!("{label} apply_prop_assets: {e}"));
                (*label, packs, loaded)
            })
            .collect();
        for (case, &(id, generator, recipe, kind, seed, want_budget)) in cases.iter().enumerate() {
            let prop = props
                .iter()
                .find(|p| p.id == id)
                .unwrap_or_else(|| panic!("no prop {id:#06X}"));
            assert_eq!(
                prop.mesh,
                generator_mesh(generator),
                "{id:#06X} has the expected generated fallback"
            );
            assert!(
                features.asset.iter().all(|row| !row.maps(id)),
                "#2576 {id:#06X} has a prop_assets dress or scatter row"
            );
            let shape = shapes
                .iter()
                .find(|s| s.id == id)
                .unwrap_or_else(|| panic!("no shape row {id:#06X}"));
            let budget = stunt_gen::budget(shape.tris.unwrap_or(0), shape.near);
            assert_eq!(budget, want_budget, "budget for {id:#06X}");
            let mut recipe_mesh: Option<OpenModelMesh> = None;
            for (label, packs, loaded_props) in &ordered {
                let label = *label;
                let kenney = table_covers("kenney", id);
                let want = match label {
                    "default" | "stunt-gen" | "stunt-gen,generated" => "stunt-gen",
                    "kenney,stunt-gen,generated" => {
                        if kenney {
                            "kenney"
                        } else {
                            "stunt-gen"
                        }
                    }
                    "generated" => {
                        if prop.mesh.is_some() {
                            "generated"
                        } else {
                            "floor"
                        }
                    }
                    "generated,stunt-gen" => {
                        if prop.mesh.is_some() {
                            "generated"
                        } else {
                            "stunt-gen"
                        }
                    }
                    "kenney,generated,stunt-gen" | "reverse-default" | "alternate" => {
                        if kenney {
                            "kenney"
                        } else if prop.mesh.is_some() {
                            "generated"
                        } else {
                            "stunt-gen"
                        }
                    }
                    other => panic!("unexpected order label {other}"),
                };
                let winner = match resolve(packs, prop) {
                    Resolved::Recipe { name, file, row } => {
                        assert_eq!(name, "stunt-gen", "{id:#06X} {label}");
                        assert!(
                            file.pack.keep_orientation,
                            "stunt-gen pack keeps orientation"
                        );
                        assert_eq!(row.recipe, recipe, "{id:#06X} {label}");
                        // A stadium row draws nothing from a seed, so it names none (#2689).
                        let want_seed = (recipe != "stadium").then_some(seed);
                        assert_eq!(row.seed, want_seed, "{id:#06X} {label}");
                        assert_eq!(row.yaw, 0, "{id:#06X} {label}");
                        assert_eq!(
                            row.params.get("kind").and_then(toml::Value::as_str),
                            Some(kind),
                            "{id:#06X} {label}"
                        );
                        assert!(!row.params.contains_key("masses"), "{id:#06X} {label}");
                        let mesh = build_recipe(row, prop, budget, &MODE_13H_PALETTE, None)
                            .unwrap_or_else(|e| panic!("{id:#06X} {label}: {e}"));
                        assert!(mesh.keep_orientation, "{id:#06X} {label}");
                        assert_eq!(mesh.yaw_quarters, 0, "{id:#06X} {label}");
                        assert_eq!(
                            mesh.fit_turns(prop.min, prop.max),
                            0,
                            "{id:#06X} {label}: no fit turns"
                        );
                        assert!(
                            mesh.triangles.len() <= usize::try_from(budget).expect("u32 usize"),
                            "{id:#06X} {label}: triangles {} over {budget}",
                            mesh.triangles.len()
                        );
                        let (lo, hi) = pilot_bounds(&mesh.fitted(prop.min, prop.max));
                        for axis in 0..3 {
                            assert!(
                                (lo[axis] - prop.min[axis]).abs() < 1e-3
                                    && (hi[axis] - prop.max[axis]).abs() < 1e-3,
                                "{id:#06X} {label}: fitted box axis {axis} {lo:?}..{hi:?} vs \
                                 {:?}..{:?}",
                                prop.min,
                                prop.max
                            );
                        }
                        if let Some(first) = &recipe_mesh {
                            assert_eq!(first, &mesh, "{id:#06X} {label}: deterministic recipe");
                        } else {
                            recipe_mesh = Some(mesh);
                        }
                        "stunt-gen"
                    }
                    Resolved::Generated => {
                        let mesh = prop.mesh.as_ref().expect("generated mesh");
                        assert_eq!(mesh, &generator_mesh(generator).expect(generator));
                        "generated"
                    }
                    Resolved::Table { name, .. } => {
                        assert!(name == "kenney", "{id:#06X} {label}: table pack {name}");
                        name
                    }
                    Resolved::Floor => "floor",
                };
                assert_eq!(winner, want, "{id:#06X} {label}");
                assert!(
                    recipe_mesh.is_some() || want != "stunt-gen",
                    "{id:#06X} {label}: built the recipe mesh"
                );
                let loaded = &loaded_props[case];
                assert!(loaded.plane.is_none(), "{id:#06X} {label}: plane cleared");
                assert!(loaded.dressing.is_none(), "{id:#06X} {label}: no dressing");
                assert!(loaded.scatter.is_none(), "{id:#06X} {label}: no scatter");
                let loaded_mesh = loaded.mesh.as_ref().expect("applied mesh");
                match want {
                    "stunt-gen" => assert_eq!(
                        loaded_mesh,
                        recipe_mesh.as_ref().expect("recipe mesh"),
                        "{id:#06X} {label}: apply_prop_assets built recipe mesh"
                    ),
                    "generated" => assert_eq!(
                        loaded_mesh,
                        prop.mesh.as_ref().expect("generated mesh"),
                        "{id:#06X} {label}: apply_prop_assets kept fallback mesh"
                    ),
                    "floor" => assert_eq!(
                        loaded_mesh,
                        &generator_mesh("wireframe").expect("floor wireframe"),
                        "{id:#06X} {label}: apply_prop_assets drew the floor wireframe"
                    ),
                    _ => {}
                }
            }
        }
    }

    fn pilot_bounds(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (tri, _) in &mesh.triangles {
            for p in tri {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(p[axis]);
                    hi[axis] = hi[axis].max(p[axis]);
                }
            }
        }
        (lo, hi)
    }

    /// Each split row's props draw a generator, take that row, and compose to fill their box.
    #[test]
    fn every_split_row_composes_its_generator_into_its_box() {
        let root = crate::test_support::workspace_root();
        let packs = committed_packs();
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let mut checked = 0;
        for (_, pack) in &packs {
            for row in pack.asset.iter().filter(|r| r.split) {
                let models: Vec<OpenModelMesh> = row
                    .models
                    .iter()
                    .map(|m| {
                        load_glb_path(
                            &root.join("assets/packs").join(m),
                            &MODE_13H_PALETTE,
                            None,
                            None,
                            None,
                        )
                        .expect(m)
                    })
                    .collect();
                for &id in row.ids.iter().chain(&row.id) {
                    let prop = props
                        .iter()
                        .find(|p| p.id == id)
                        .expect("split id is a prop");
                    assert!(
                        pack.asset
                            .iter()
                            .find(|r| r.maps(id))
                            .is_some_and(|hit| std::ptr::eq(hit, row)),
                        "{id:#06x} takes another row"
                    );
                    let generator = prop.mesh.as_ref().expect("split prop has a generator");
                    // Stacked masses sit on each other, never inside: a cap grows its own tier.
                    let masses =
                        building_masses(&generator.fitted(prop.min, prop.max), MIN_MASS_HEIGHT)
                            .masses;
                    for (a, (alo, ahi)) in masses.iter().enumerate() {
                        for (blo, bhi) in masses.iter().skip(a + 1) {
                            let apart =
                                |l: f32, h: f32, ol: f32, oh: f32| h - ol <= 0.5 || oh - l <= 0.5;
                            let [al, bl, ah, bh] = [*alo, *blo, *ahi, *bhi];
                            assert!(
                                apart(al[0], ah[0], bl[0], bh[0])
                                    || apart(al[2], ah[2], bl[2], bh[2])
                                    || apart(al[1], ah[1], bl[1], bh[1]),
                                "{id:#06x}: masses {alo:?}..{ahi:?} and {blo:?}..{bhi:?} overlap"
                            );
                        }
                    }
                    let mesh = compose_masses(
                        prop,
                        generator,
                        &models,
                        row.lots.unwrap_or(MAX_LOTS),
                        &MODE_13H_PALETTE,
                    )
                    .expect("compose masses");
                    let mut lo = [f32::INFINITY; 3];
                    let mut hi = [f32::NEG_INFINITY; 3];
                    for corner in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
                        for i in 0..3 {
                            lo[i] = lo[i].min(corner[i]);
                            hi[i] = hi[i].max(corner[i]);
                        }
                    }
                    for i in 0..3 {
                        assert!(
                            (lo[i] - prop.min[i]).abs() < 1e-2
                                && (hi[i] - prop.max[i]).abs() < 1e-2,
                            "{id:#06x} axis {i}: {lo:?}..{hi:?} vs {:?}..{:?}",
                            prop.min,
                            prop.max
                        );
                    }
                    assert_eq!(mesh.corner_colours.len(), mesh.triangles.len(), "{id:#06x}");
                    assert_eq!(mesh.corner_normals.len(), mesh.triangles.len(), "{id:#06x}");
                    checked += 1;
                }
            }
        }
        assert!(checked >= 150, "only {checked} split props checked");
    }

    /// The `kenney` ids of the one former `class = "building"` row, which predates the guard and
    /// stretches its models up to 1.8 times; the default order draws none of them over a model
    /// of their own kind, as none has a generator.
    const FORMER_CLASS_ROW: [u16; 4] = [0x4010, 0x404B, 0x4066, 0x4087];

    #[test]
    fn every_id_mapping_stretches_its_model_within_the_guard() {
        let root = crate::test_support::workspace_root();
        let packs = committed_packs();
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let sorted = |d: [f32; 3]| [d[0].max(d[2]), d[1], d[0].min(d[2])];
        let mut checked = 0;
        for (_, pack) in &packs {
            for row in &pack.asset {
                if row.split {
                    continue;
                }
                for id in row.id.into_iter().chain(row.ids.iter().copied()) {
                    if FORMER_CLASS_ROW.contains(&id) {
                        continue;
                    }
                    let Some(prop) = props.iter().find(|p| p.id == id) else {
                        continue;
                    };
                    let boxed = sorted([0, 1, 2].map(|i| prop.max[i] - prop.min[i]));
                    let texture = row
                        .texture
                        .as_ref()
                        .map(|t| root.join("assets/packs").join(t));
                    for model in &row.models {
                        let mesh = load_mapped(&root, &pack.composite, model, texture.as_deref());
                        let mut own = sorted(mesh_extent(&mesh));
                        if row.yaw % 2 == 1 {
                            own.swap(0, 2);
                        }
                        let stretch = [0, 1, 2].map(|i| boxed[i] / own[i].max(1e-6));
                        let worst = stretch.iter().copied().fold(0.0f32, f32::max)
                            / stretch.iter().copied().fold(f32::INFINITY, f32::min);
                        assert!(
                            worst <= MAX_STRETCH + 1e-3,
                            "{id:#06x} {model}: stretch ratio {worst}"
                        );
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked >= 29, "only {checked} id mappings checked");
    }

    /// The size of `mesh`'s bounding box.
    fn mesh_extent(mesh: &OpenModelMesh) -> [f32; 3] {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for corner in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
            for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(corner) {
                *l = l.min(*v);
                *h = h.max(*v);
            }
        }
        extent(lo, hi)
    }

    #[test]
    fn a_pack_table_rejects_bad_composites() {
        let part = "{ model = \"m.glb\", min = [0, 0, 0], max = [1, 1, 1] }";
        let check = |text: &str| parse_pack(text);
        let ok = format!(
            "[[composite]]\nname = \"a\"\nplacements = [{part}]\n\
             [[asset]]\nid = 1\nmodels = [\"composite:a\"]\n"
        );
        check(&ok).expect("a valid composite row");
        for bad in [
            "[[composite]]\nname = \"a\"\nplacements = []\n".to_owned(),
            format!("[[composite]]\nname = \"a\"\nplacements = [{part}]\n[[composite]]\nname = \"a\"\nplacements = [{part}]\n"),
            "[[composite]]\nname = \"a\"\nplacements = [{ model = \"composite:b\", min = [0, 0, 0], max = [1, 1, 1] }]\n"
                .to_owned(),
            "[[composite]]\nname = \"a\"\nplacements = [{ model = \"m.glb\", min = [0, 1, 0], max = [1, 1, 1] }]\n"
                .to_owned(),
            "[[asset]]\nid = 1\nmodels = [\"composite:none\"]\n".to_owned(),
            format!(
                "[[composite]]\nname = \"a\"\nplacements = [{part}]\n\
                 [[district]]\ngrid = 0\nmodels = [\"composite:a\"]\nlots = 1\nheight = [1, 2]\nwidth = 1\n"
            ),
            format!(
                "[[composite]]\nname = \"a\"\nplacements = [{part}]\n\
                 [[asset]]\nid = 1\ndress = true\nlook = \"modern\"\nscatter = 3\nmodels = [\"composite:a\"]\n"
            ),
            format!(
                "[[composite]]\nname = \"a\"\nplacements = [{part}]\n\
                 [[asset]]\nid = 1\nmodels = [\"composite:a\"]\nemissive = [{{ material = \"m\" }}]\n"
            ),
        ] {
            assert!(check(&bad).is_err(), "{bad}");
        }
    }

    /// A `.glb` of two triangles: one in material `lit`, whose `emissiveFactor` is a deep blue,
    /// and one in `plain`, which has none.
    fn two_material_glb() -> Vec<u8> {
        let corners: [[f32; 3]; 3] = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]];
        let bin: Vec<u8> = corners
            .iter()
            .flatten()
            .flat_map(|c| c.to_le_bytes())
            .collect();
        let mut json = r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],
            "nodes":[{"mesh":0}],"buffers":[{"byteLength":36}],
            "bufferViews":[{"buffer":0,"byteLength":36}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3",
                "min":[0,0,0],"max":[1,1,1]}],
            "materials":[{"name":"plain"},{"name":"lit","emissiveFactor":[0,0.25,0.5]}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0},"material":1},
                {"attributes":{"POSITION":0},"material":0}]}]}"#
            .to_owned();
        while !json.len().is_multiple_of(4) {
            json.push(' ');
        }
        let word = |n: usize| u32::try_from(n).expect("small").to_le_bytes();
        let mut glb = b"glTF".to_vec();
        glb.extend(word(2));
        glb.extend(word(12 + 8 + json.len() + 8 + bin.len()));
        glb.extend(word(json.len()));
        glb.extend(b"JSON");
        glb.extend(json.as_bytes());
        glb.extend(word(bin.len()));
        glb.extend(b"BIN\0");
        glb.extend(bin);
        glb
    }

    /// The synthetic [`two_material_glb`] with `emissive` rows, as a pack row's TOML gives them.
    fn load_emissive(emissive: &str) -> Result<OpenModelMesh, LoadError> {
        let pack = parse_pack(&format!(
            "[[asset]]\nid = 1\nmodels = [\"m.glb\"]\nemissive = {emissive}\n"
        ))?;
        let source = crate::MemSource::from_iter([("m.glb".to_owned(), two_material_glb())]);
        load_glb_cached(
            &mut ImageCache::default(),
            &OpenAssets {
                source: &source,
                open: "".into(),
                packs: "".into(),
            },
            "m.glb",
            &MODE_13H_PALETTE,
            None,
            GlbPaint {
                emissive: &pack.asset[0].emissive,
                ..GlbPaint::default()
            },
        )
    }

    /// Each triangle's material, in the mesh's order.
    fn materials_of(mesh: &OpenModelMesh) -> Vec<EmissiveMaterial> {
        (0..mesh.triangles.len())
            .map(|i| {
                let slot = usize::from(mesh.material_slot(i));
                *mesh
                    .materials
                    .slots()
                    .nth(slot)
                    .expect("the slot is in the table")
            })
            .collect()
    }

    /// Only a material a row names glows, in the file's own factor or the row's colour (#2500).
    #[test]
    fn an_emissive_row_lights_the_material_it_names() {
        let plain = EmissiveMaterial::default();
        let factor = EmissiveMaterial {
            colour: [0.0, 0.25, 0.5],
            strength: 1.0,
            ..plain
        };
        for (rows, want) in [
            ("[]", [plain; 2]),
            ("[{ material = \"lit\" }]", [factor, plain]),
            (
                "[{ material = \"lit\", activation = \"always\" }]",
                [
                    EmissiveMaterial {
                        activation: Activation::Always,
                        ..factor
                    },
                    plain,
                ],
            ),
            (
                "[{ material = \"plain\", colour = [255, 0, 40] }]",
                [plain, EmissiveMaterial::night([255, 0, 40])],
            ),
        ] {
            let mesh = load_emissive(rows).expect(rows);
            assert_eq!(materials_of(&mesh), want, "{rows}");
        }
        assert_eq!(
            load_emissive("[]").expect("loads").triangles,
            load_emissive("[{ material = \"lit\" }]")
                .expect("loads")
                .triangles,
            "a glowing face keeps its day colour"
        );
    }

    #[test]
    fn an_emissive_row_that_cannot_glow_is_an_error() {
        for (rows, want) in [
            ("[{ material = \"glass\" }]", "no material named \"glass\""),
            ("[{ material = \"plain\" }]", "no emissiveFactor"),
        ] {
            let err = load_emissive(rows).expect_err(rows).to_string();
            assert!(err.contains(want) && err.contains("m.glb"), "{rows}: {err}");
        }
    }

    /// A file drawn both plain and glowing decodes for each: the cache does not mix them.
    #[test]
    fn a_kit_window_glows_only_for_the_row_that_asks() {
        let root = crate::test_support::workspace_root();
        let source = crate::test_support::DirSource::new(&root);
        let assets = OpenAssets {
            source: &source,
            open: "data/open/".into(),
            packs: "assets/packs/".into(),
        };
        let mut loader = Loader {
            assets: &assets,
            snap: &MODE_13H_PALETTE,
            island: None,
            decoded: HashMap::new(),
            composed: HashMap::new(),
            images: ImageCache::default(),
        };
        let row = [EmissiveRow {
            material: "windows".to_owned(),
            colour: Some([255, 200, 120]),
            activation: Activation::default(),
        }];
        let model = "kenney/Retro Urban Kit/Models/GLB format/wall-a-flat-window.glb";
        let mut load = |rows| loader.file(model, 0, None, None, rows).expect("loads");
        let (before, lit, after) = (load(&[]), load(&row), load(&[]));
        assert!(before.materials.is_empty());
        assert_eq!(before, after);
        assert_eq!(lit.triangles, before.triangles);
        assert_eq!(lit.corner_colours, before.corner_colours);
        let glowing = materials_of(&lit)
            .iter()
            .filter(|m| **m == EmissiveMaterial::night([255, 200, 120]))
            .count();
        assert!(
            (1..lit.triangles.len()).contains(&glowing),
            "{glowing} of {} triangles glow",
            lit.triangles.len()
        );
    }

    /// Two placements placed side by side give one mesh over the union of their boxes.
    #[test]
    fn a_composite_fills_the_union_of_its_placement_boxes() {
        let unit = |c: u8| {
            let tri = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]];
            OpenModelMesh {
                triangles: vec![(tri, c)],
                ..OpenModelMesh::default()
            }
        };
        let composite: CompositeRow = toml::from_str(
            "name = \"pair\"\nplacements = [\
             { model = \"a\", min = [0, 0, 0], max = [1, 1, 1] },\
             { model = \"b\", min = [1, 0, 0], max = [2, 2, 1] }]\n",
        )
        .expect("composite parses");
        let mesh = compose_placements(
            &composite,
            |placement| Ok(unit(if placement.model == "a" { 1 } else { 2 })),
            &MODE_13H_PALETTE,
        )
        .expect("composes");
        assert_eq!(mesh.triangles.len(), 2);
        let size = mesh_extent(&mesh);
        for (got, want) in size.iter().zip([2.0, 2.0, 1.0]) {
            assert!((got - want).abs() < 1e-4, "{size:?}");
        }
    }

    /// A placement is fitted to its own box, so it must not be distorted past the guard inside it.
    #[test]
    fn every_composite_placement_fits_its_box_within_the_guard() {
        let root = crate::test_support::workspace_root();
        let packs = committed_packs();
        let sorted = |d: [f32; 3]| [d[0].max(d[2]), d[1], d[0].min(d[2])];
        for composite in packs.iter().flat_map(|(_, pack)| &pack.composite) {
            for placement in &composite.placements {
                let mesh = load_glb_path(
                    &root.join("assets/packs").join(&placement.model),
                    &MODE_13H_PALETTE,
                    None,
                    None,
                    None,
                )
                .expect(&placement.model);
                let mut own = sorted(mesh_extent(&mesh));
                if placement.yaw % 2 == 1 {
                    own.swap(0, 2);
                }
                let boxed = sorted(extent(placement.min, placement.max));
                let stretch = [0, 1, 2].map(|i| boxed[i] / own[i].max(1e-6));
                let worst = stretch.iter().copied().fold(0.0f32, f32::max)
                    / stretch.iter().copied().fold(f32::INFINITY, f32::min);
                assert!(
                    worst <= MAX_STRETCH + 1e-3,
                    "{} placement {}: stretch ratio {worst}",
                    composite.name,
                    placement.model
                );
            }
        }
    }

    /// A row's `texture` replaces the kit's colormap: Suburban's variation-c recolours a house.
    #[test]
    fn a_variation_texture_recolours_the_model() {
        let root = crate::test_support::workspace_root();
        let kit = root.join("assets/packs/kenney/City Kit - Suburban/Models");
        let path = kit.join("GLB format/building-type-a.glb");
        let plain = load_glb_path(&path, &MODE_13H_PALETTE, None, None, None).expect("model loads");
        let swapped = load_glb_path(
            &path,
            &MODE_13H_PALETTE,
            None,
            None,
            Some(&kit.join("Textures/variation-c.png")),
        )
        .expect("model loads");
        assert_eq!(plain.corner_colours.len(), swapped.corner_colours.len());
        assert_ne!(plain.corner_colours, swapped.corner_colours);
    }

    #[test]
    fn tint_multiplies_a_white_corner_to_the_tint() {
        let root = crate::test_support::workspace_root();
        let path =
            root.join("assets/packs/kenney/City Kit - Commercial/Models/GLB format/building-a.glb");
        let plain = load_glb_path(&path, &MODE_13H_PALETTE, None, None, None).expect("model loads");
        let grey = load_glb_path(&path, &MODE_13H_PALETTE, None, Some([128, 128, 128]), None)
            .expect("model loads");
        let pairs: Vec<_> = plain
            .corner_colours
            .iter()
            .flatten()
            .zip(grey.corner_colours.iter().flatten())
            .collect();
        assert!(!pairs.is_empty());
        assert!(pairs.iter().all(|(p, g)| (0..3).all(|i| g[i] <= p[i])));
        assert!(pairs.iter().any(|(p, g)| g != p));
    }

    #[test]
    fn a_tint_component_over_255_does_not_parse() {
        let bad = "[[asset]]\nid = 1\nmodels = [\"a.glb\"]\ntint = [1, 2, 300]\n";
        assert!(parse_pack(bad).is_err());
    }

    fn tree_recipe_row() -> RecipeRow {
        RecipeRow {
            line: None,
            id: 1,
            recipe: "tree".to_owned(),
            seed: Some(7),
            yaw: 0,
            params: toml::from_str("species = \"round\"\nleaf = \"#69781c\"").expect("tree params"),
        }
    }

    fn recipe_prop(min: [f32; 3], max: [f32; 3], flat: bool) -> PropOpenModel {
        PropOpenModel {
            id: 1,
            min,
            max,
            class: stunt_core::world::PropClass::Other,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat,
            sprite: false,
            plane: None,
            mesh: None,
            colour: None,
            dressing: None,
            scatter: None,
        }
    }

    #[test]
    fn build_recipe_checks_finite_and_flat_zero_boxes() {
        let row = tree_recipe_row();
        build_recipe(
            &row,
            &recipe_prop([0.0; 3], [4.0, 4.0, 3.0], false),
            200,
            &MODE_13H_PALETTE,
            None,
        )
        .expect("a positive finite box builds");
        build_recipe(
            &row,
            &recipe_prop([0.0; 3], [4.0, 0.0, 3.0], true),
            200,
            &MODE_13H_PALETTE,
            None,
        )
        .expect("a flat prop allows a zero-height box");
        for (min, max, flat) in [
            ([0.0; 3], [4.0, 0.0, 3.0], false),
            ([0.0; 3], [4.0, -1.0, 3.0], true),
            ([0.0; 3], [0.0, 4.0, 3.0], false),
            ([0.0; 3], [4.0, 4.0, 0.0], false),
            ([0.0; 3], [4.0, f32::INFINITY, 3.0], false),
            ([f32::NAN, 0.0, 0.0], [4.0, 4.0, 3.0], false),
        ] {
            assert!(
                build_recipe(
                    &row,
                    &recipe_prop(min, max, flat),
                    200,
                    &MODE_13H_PALETTE,
                    None,
                )
                .is_err(),
                "{min:?}..{max:?} flat {flat}"
            );
        }
    }

    /// The recipe post-build pass snaps and recolours ordinary faces, but leaves night-lit
    /// faces (palette 213) and their corner colours untouched, keeping the arrays aligned, when
    /// built through the loader with an island palette.
    #[test]
    fn night_lit_recipe_faces_skip_snapping_and_recolouring() {
        let row = RecipeRow {
            line: None,
            id: 1,
            recipe: "test_mixed_night".to_owned(),
            seed: Some(7),
            yaw: 0,
            params: toml::Table::new(),
        };
        let prop = recipe_prop([0.0; 3], [4.0, 4.0, 4.0], false);
        let island = IslandPalette::new(&[(0, 0, 255)]).expect("one anchor palette");
        let site = stunt_gen::Site {
            size: [4.0, 4.0, 4.0],
            seed: 7,
            budget: 200,
        };
        let raw = stunt_gen::build_row(&row.recipe, toml::Value::Table(row.params.clone()), &site)
            .expect("fixture builds");
        assert!(raw.exact_bounds);
        assert_eq!(raw.triangles[0].1, 0);
        assert_eq!(raw.triangles[1].1, 213);
        let snapped =
            build_recipe(&row, &prop, 200, &MODE_13H_PALETTE, Some(&island)).expect("recipe loads");
        assert!(snapped.exact_bounds);
        assert_ne!(snapped.triangles[0].1, 0, "ordinary face snaps");
        assert_ne!(
            snapped.corner_colours[0], raw.corner_colours[0],
            "ordinary face recolours"
        );
        assert_eq!(snapped.triangles[1].1, 213, "night face keeps its index");
        assert_eq!(snapped.corner_colours[1], raw.corner_colours[1]);
        assert_eq!(snapped.corner_normals[1], raw.corner_normals[1]);
        assert_eq!(snapped.corner_colours.len(), snapped.triangles.len());
        assert_eq!(snapped.corner_normals.len(), snapped.triangles.len());
    }

    fn flat_tri_area([a, b, c]: &[[f32; 3]; 3]) -> f32 {
        let cross = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
        cross.abs() * 0.5
    }

    fn flat_xz_cross(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    }

    fn flat_covered_point(triangles: &[([[f32; 3]; 3], u8)], p: [f32; 2]) -> bool {
        triangles.iter().any(|(tri, _)| {
            let q = tri.map(|v| [v[0], v[2]]);
            let area = flat_xz_cross(q[0], q[1], q[2]);
            if area.abs() <= 1e-12 {
                return false;
            }
            let sign = if area > 0.0 { 1.0 } else { -1.0 };
            sign * flat_xz_cross(q[0], q[1], p) >= -1e-5
                && sign * flat_xz_cross(q[1], q[2], p) >= -1e-5
                && sign * flat_xz_cross(q[2], q[0], p) >= -1e-5
        })
    }

    fn flat_xz_overlap(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> bool {
        let pa = a.map(|v| [v[0], v[2]]);
        let pb = b.map(|v| [v[0], v[2]]);
        for tri in [pa, pb] {
            for k in 0..3 {
                let p = tri[k];
                let q = tri[(k + 1) % 3];
                let axis = [-(q[1] - p[1]), q[0] - p[0]];
                let len = axis[0].hypot(axis[1]);
                if len <= 0.0 {
                    continue;
                }
                let project = |t: [[f32; 2]; 3]| {
                    t.iter()
                        .map(|v| v[0] * axis[0] + v[1] * axis[1])
                        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                            (lo.min(x), hi.max(x))
                        })
                };
                let (amin, amax) = project(pa);
                let (bmin, bmax) = project(pb);
                let tol = 1e-6 * len;
                if amax <= bmin + tol || bmax <= amin + tol {
                    return false;
                }
            }
        }
        true
    }

    /// The flat `test_flat_canvas` fixture exercises `build_recipe`, the stunt-gen and axis pack
    /// gates, `open_model_shape`, and the production ground-plane classifier: a non-square flat
    /// `Exact` box at every quarter-turn yaw keeps its authored local footprint inside the
    /// yawed local box, paints non-overlapping upward SOD triangles over its painted area,
    /// stands a lamp off the ground, and has its surface classified as ground while the lamp
    /// stays raised.
    #[test]
    fn flat_canvas_recipe_places_flat_sod_geometry_and_lamps() {
        let cases = [
            ([4.0, 2.0, 1.0], [12.0, 2.0, 7.0], 0u8),
            ([4.0, 2.0, 1.0], [12.0, 2.0, 7.0], 1u8),
            ([4.0, 2.0, 1.0], [12.0, 2.0, 7.0], 2u8),
            ([4.0, 2.0, 1.0], [12.0, 2.0, 7.0], 3u8),
        ];
        let slop = 1e-3;
        let budget = 200u32;
        for (min, max, yaw) in cases {
            let prop = recipe_prop(min, max, true);
            let (width, height, depth) = (max[0] - min[0], max[1] - min[1], max[2] - min[2]);
            assert!(height.abs() <= 1e-6, "flat prop size[1] is zero");
            assert_ne!(width, depth, "the yawed box is genuinely non-square");
            let floor = min[1];
            let row = RecipeRow {
                line: None,
                id: 1,
                recipe: "test_flat_canvas".to_owned(),
                seed: Some(7),
                yaw,
                params: toml::Table::new(),
            };
            let mesh = build_recipe(&row, &prop, budget, &MODE_13H_PALETTE, None)
                .unwrap_or_else(|err| panic!("yaw {yaw}: {err}"));
            assert!(mesh.exact_bounds, "flat Exact recipe keeps exact bounds");
            assert!(mesh.keep_orientation, "flat recipe keeps orientation");
            assert_eq!(mesh.yaw_quarters, yaw, "row yaw applies");
            assert!(!mesh.triangles.is_empty(), "fixture paints triangles");
            assert_eq!(mesh.corner_colours.len(), mesh.triangles.len());
            assert_eq!(mesh.corner_normals.len(), mesh.triangles.len());
            assert_eq!(mesh.lamps.len(), 1, "fixture stands one lamp");

            let turns = mesh.yaw_quarters % 4;
            let (local_width, local_length) = if turns % 2 == 1 {
                (depth, width)
            } else {
                (width, depth)
            };
            let (mut lo_x, mut hi_x, mut lo_z, mut hi_z) = (
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
            );
            for (tri, _) in &mesh.triangles {
                for p in tri {
                    assert!(p[1].abs() <= slop, "local vertex {p:?} lies on y = 0");
                    assert!(
                        p[0].abs() <= local_width / 2.0 + slop
                            && p[2].abs() <= local_length / 2.0 + slop,
                        "local vertex {p:?} inside yawed box {local_width} x {local_length}"
                    );
                    lo_x = lo_x.min(p[0]);
                    hi_x = hi_x.max(p[0]);
                    lo_z = lo_z.min(p[2]);
                    hi_z = hi_z.max(p[2]);
                }
            }
            assert!(
                (lo_x + local_width / 2.0).abs() <= slop
                    && (hi_x - local_width / 2.0).abs() <= slop
                    && (lo_z + local_length / 2.0).abs() <= slop
                    && (hi_z - local_length / 2.0).abs() <= slop,
                "yaw {yaw}: authored local footprint {lo_x}..{hi_x} x {lo_z}..{hi_z} fills \
                 {local_width} x {local_length}"
            );
            let area: f32 = mesh
                .triangles
                .iter()
                .map(|(tri, _)| flat_tri_area(tri))
                .sum();
            let expected_area = 0.75 * width * depth;
            assert!(
                (area - expected_area).abs() <= 1e-2,
                "yaw {yaw}: partial coverage keeps the notch blank: {area} vs {expected_area}"
            );
            assert!(
                !flat_covered_point(&mesh.triangles, [local_width / 4.0, local_length / 4.0]),
                "yaw {yaw}: the concave notch stays blank"
            );
            assert!(
                flat_covered_point(&mesh.triangles, [-local_width / 8.0, local_length / 4.0]),
                "yaw {yaw}: overpaint stays on ground already painted"
            );
            for (i, (a, _)) in mesh.triangles.iter().enumerate() {
                for (b, _) in mesh.triangles.iter().skip(i + 1) {
                    assert!(
                        !flat_xz_overlap(a, b),
                        "yaw {yaw}: XZ triangles overlap: {a:?} {b:?}"
                    );
                }
            }
            let mut colours: Vec<[u8; 3]> = Vec::new();
            for corner in mesh.corner_colours.iter().flatten() {
                if !colours.contains(corner) {
                    colours.push(*corner);
                }
            }
            assert!(
                colours.len() >= 2,
                "yaw {yaw}: base and overpaint colours both survive: {colours:?}"
            );

            let placement = axis_gates::exact_placement_error(&prop, &mesh);
            assert!(placement.is_none(), "yaw {yaw}: {placement:?}");
            let failures = stunt_gen_gates::stunt_gen_gate_failures(&prop, budget, &mesh);
            assert!(
                failures.is_empty(),
                "yaw {yaw}: stunt-gen gate failures:\n{}",
                failures.join("\n")
            );
            if yaw == 0 {
                let short = build_recipe(&row, &prop, 18, &MODE_13H_PALETTE, None)
                    .expect("a below-floor budget still builds");
                assert!(
                    short.triangles.is_empty(),
                    "the fixture honors its 19-triangle floor"
                );
                let at_floor = build_recipe(&row, &prop, 19, &MODE_13H_PALETTE, None)
                    .expect("a budget at the floor builds");
                assert_eq!(
                    at_floor.triangles.len(),
                    19,
                    "the fixture's floor matches the triangles it draws"
                );
            }

            let surface_triangles = mesh.triangles.len();
            let mut sod_prop = prop.clone();
            sod_prop.mesh = Some(mesh);
            let shape = stunt_core::world::open_model_shape(&sod_prop);
            let surface: Vec<_> = shape
                .vertices
                .iter()
                .filter(|v| v.flags & VERTEX_FLAG_LINE == 0)
                .collect();
            assert!(!surface.is_empty(), "yaw {yaw}: flat surface draws");
            assert_eq!(
                surface.len(),
                surface_triangles * 3,
                "yaw {yaw}: every surface triangle reaches the SOD shape"
            );
            for v in &surface {
                assert!(
                    (v.normal[0]).abs() <= 1e-5
                        && (v.normal[1] - 1.0).abs() <= 1e-5
                        && v.normal[2].abs() <= 1e-5,
                    "yaw {yaw}: SOD surface normal is upward +Y: {:?}",
                    v.normal
                );
                assert!(
                    (v.position[1] - floor).abs() <= 1e-5,
                    "yaw {yaw}: SOD surface vertex {:?} lies on floor {floor}",
                    v.position
                );
            }
            let lamp_vertices: Vec<_> = shape
                .vertices
                .iter()
                .filter(|v| v.flags & VERTEX_FLAG_LINE != 0)
                .collect();
            assert_eq!(
                lamp_vertices.len(),
                4,
                "yaw {yaw}: one lamp draws four line corners"
            );
            for v in &lamp_vertices {
                assert_eq!(v.palette_index, 219, "SOD lamp keeps its palette index");
                assert!(
                    (v.position[1] - (floor + stunt_gen::LAMP_HEIGHT_M)).abs() <= 1e-5,
                    "yaw {yaw}: SOD lamp vertex {:?} stands at floor + 0.3 m",
                    v.position
                );
            }

            let world = fixture_world(shape, prop.id, floor);
            assert_eq!(world.props_placed, 1, "yaw {yaw}: fixture prop is placed");
            let mut ground_triangles = 0usize;
            let mut raised_triangles = 0usize;
            for mesh in world.ir.meshes() {
                let is_ground = mesh.node.name == GROUND_NODE;
                for tri in mesh.indices.as_chunks::<3>().0 {
                    let vertices: Vec<_> = tri
                        .iter()
                        .map(|&i| {
                            world
                                .ir
                                .vertices
                                .get(usize::try_from(i).expect("an arena index fits usize"))
                                .expect("an arena index is in range")
                        })
                        .collect();
                    if !vertices.iter().all(|v| v.scenery_class == SCENERY_PROP) {
                        continue;
                    }
                    if is_ground {
                        ground_triangles += 1;
                        for v in &vertices {
                            assert!(
                                v.position[1].abs() <= 1e-5,
                                "yaw {yaw}: ground surface vertex {:?} lies on the ground plane",
                                v.position
                            );
                        }
                    } else {
                        raised_triangles += 1;
                        for v in &vertices {
                            assert!(
                                v.flags & VERTEX_FLAG_LINE != 0,
                                "yaw {yaw}: raised prop triangle is the lamp line"
                            );
                            assert!(
                                (v.position[1] - stunt_gen::LAMP_HEIGHT_M).abs() <= 1e-5,
                                "yaw {yaw}: raised lamp vertex {:?} stays off the ground plane",
                                v.position
                            );
                        }
                    }
                }
            }
            assert_eq!(
                ground_triangles, surface_triangles,
                "yaw {yaw}: terrain::lies_on_ground_plane classifies every surface triangle as ground"
            );
            assert_eq!(
                raised_triangles, 4,
                "yaw {yaw}: the lamp's four triangles stay off the ground plane"
            );
        }
    }

    /// The corner hedge 0x3F15 stands its arms on the game's +x and -z sides: halfway along each
    /// side, the points 0.06 of the box in from the +x and -z sides are covered and those from the
    /// -x and +z sides are not.
    #[test]
    fn the_corner_hedge_stands_on_its_games_sides() {
        let root = crate::test_support::workspace_root();
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let prop = props
            .iter()
            .find(|p| p.id == 0x3F15)
            .expect("0x3F15 is a committed prop");
        let mesh = prop.mesh.as_ref().expect("0x3F15 draws a mesh");
        let placed = mesh.fitted(prop.min, prop.max);
        let [x0, _, z0] = prop.min;
        let [x1, _, z1] = prop.max;
        let (inset_x, inset_z) = (0.06 * (x1 - x0), 0.06 * (z1 - z0));
        let (mid_x, mid_z) = (x0.midpoint(x1), z0.midpoint(z1));
        let sides = [
            ("+x", [x1 - inset_x, mid_z], true),
            ("-z", [mid_x, z0 + inset_z], true),
            ("-x", [x0 + inset_x, mid_z], false),
            ("+z", [mid_x, z1 - inset_z], false),
        ];
        for (side, p, covered) in sides {
            assert_eq!(
                flat_covered_point(&placed.triangles, p),
                covered,
                "the {side} side at {p:?}"
            );
        }
    }

    #[test]
    fn merge_keeps_each_triangles_material() {
        let glow = |r| EmissiveMaterial::night([r, 0, 0]);
        let tri = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let part = |first: u8, r: u8| {
            let mut mesh = OpenModelMesh {
                triangles: (first..first + 3).map(|c| (tri, c)).collect(),
                ..OpenModelMesh::default()
            };
            assert!(mesh.set_material(1, glow(r)));
            mesh
        };
        let merged = merge(
            &[(part(10, 1), vec![0, 1]), (part(20, 2), vec![2, 1, 0])],
            &MODE_13H_PALETTE,
        )
        .expect("merges");
        let lit: Vec<_> = merged
            .triangles
            .iter()
            .enumerate()
            .map(|(i, &(_, c))| {
                let slot = usize::from(merged.material_slot(i));
                (
                    c,
                    merged
                        .materials
                        .slots()
                        .nth(slot)
                        .copied()
                        .filter(|_| slot != 0),
                )
            })
            .collect();
        assert_eq!(
            lit,
            [
                (10, None),
                (11, Some(glow(1))),
                (22, None),
                (21, Some(glow(2))),
                (20, None)
            ]
        );
    }

    #[test]
    fn merge_rejects_jointed_meshes() {
        let jointed = OpenModelMesh {
            triangles: vec![([[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 1)],
            joints: vec![stunt_core::world::MeshJoint {
                triangles: 0..1,
                pivot: [0.0; 3],
                axis: [0.0, 1.0, 0.0],
                operand: 0x10,
            }],
            ..OpenModelMesh::default()
        };
        let all = (0..jointed.triangles.len()).collect();
        let err = merge(&[(jointed, all)], &MODE_13H_PALETTE).expect_err("jointed rejected");
        assert!(err.to_string().contains("jointed"), "{err}");
    }

    /// A jointed composite placement is rejected before `.fitted()` strips its joints.
    #[test]
    fn compose_placements_rejects_jointed_placements_before_fitting() {
        let composite: CompositeRow = toml::from_str(
            "name = \"one\"\nplacements = [{ model = \"a\", min = [0, 0, 0], max = [1, 1, 1] }]\n",
        )
        .expect("composite parses");
        let err = compose_placements(
            &composite,
            |_| {
                Ok(OpenModelMesh {
                    triangles: vec![([[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 1)],
                    joints: vec![stunt_core::world::MeshJoint {
                        triangles: 0..1,
                        pivot: [0.0; 3],
                        axis: [0.0, 1.0, 0.0],
                        operand: 0x10,
                    }],
                    ..OpenModelMesh::default()
                })
            },
            &MODE_13H_PALETTE,
        )
        .expect_err("jointed placement rejected");
        assert!(err.to_string().contains("jointed"), "{err}");
    }

    /// A jointed replacement model or generator is rejected before composition fits it and
    /// clears its joints.
    #[test]
    fn compose_masses_rejects_jointed_inputs_before_fitting() {
        let prop = recipe_prop([0.0; 3], [2.0, 2.0, 2.0], false);
        let generator = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 0.0]], 1)],
            keep_orientation: true,
            ..OpenModelMesh::default()
        };
        let model = OpenModelMesh {
            triangles: vec![([[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 2)],
            ..OpenModelMesh::default()
        };
        let jointed = |mut mesh: OpenModelMesh| {
            mesh.joints = vec![stunt_core::world::MeshJoint {
                triangles: 0..1,
                pivot: [0.0; 3],
                axis: [0.0, 1.0, 0.0],
                operand: 0x10,
            }];
            mesh
        };
        let err = compose_masses(
            &prop,
            &jointed(generator.clone()),
            std::slice::from_ref(&model),
            1,
            &MODE_13H_PALETTE,
        )
        .expect_err("jointed generator rejected");
        assert!(err.to_string().contains("jointed"), "{err}");
        let err = compose_masses(&prop, &generator, &[jointed(model)], 1, &MODE_13H_PALETTE)
            .expect_err("jointed replacement rejected");
        assert!(err.to_string().contains("jointed"), "{err}");
    }

    /// Each winner's origin names its own row: a grouped `ids` row, the pack the order picks, a
    /// sharded recipe row, a composite, a generator, a plane and the floor.
    #[test]
    fn an_origin_names_the_winning_row_and_its_line() {
        let car = "kenney/Car Kit/Models/GLB format/police.glb";
        let cave = "kenney/Nature Kit/Models/GLTF format/cliff_cave_stone.glb";
        // Five lines a row, so the `n`th row's header is on line `5 n + 1`.
        let prop = |id: u16, extra: &str| {
            format!(
                "[[prop]]\nid = {id}\nmin = [-1.0, 0.0, -1.0]\nmax = [1.0, 2.0, 1.0]\n{extra}\n"
            )
        };
        let props = [
            prop(0x0201, "generator = \"hedge\""),
            prop(0x0202, ""),
            prop(0x0203, ""),
            prop(0x0204, ""),
            prop(0x0205, ""),
            prop(0x0206, "plane = \"jet\""),
            prop(0x0207, ""),
        ]
        .concat();
        let planes = std::fs::read_to_string(
            crate::test_support::workspace_root().join("data/open/planes.toml"),
        )
        .expect("planes");
        let first = planes.split("[[plane]]").nth(1).expect("a plane row");
        let planes = format!("# ours\n\n[[plane]]{}", first.replace("0x7F02", "0x0206"));
        let a = format!(
            "[[asset]]\nids = [0x0202, 0x0203]\nmodels = [\"{car}\"]\n\n\
             [[asset]]\nid = 0x0205\nmodels = [\"composite:pair\"]\n\n\
             [[composite]]\nname = \"pair\"\nplacements = [{{ model = \"{cave}\", \
             min = [0.0, 0.0, 0.0], max = [1.0, 1.0, 1.0] }}]\n"
        );
        let b = format!("# b\n[[asset]]\nid = 0x0202\nmodels = [\"{cave}\"]\n");
        let source = mem_source(
            &[
                (
                    "open/features.toml",
                    "[coast]\ncentre = [0, 0]\nradius = 10\n",
                ),
                ("open/props.toml", &props),
                ("open/planes.toml", &planes),
                ("open/packs/a.toml", &a),
                ("open/packs/b.toml", &b),
                (
                    "open/packs/r/pack.toml",
                    "[pack]\nkeep_orientation = true\n",
                ),
                (
                    "open/packs/r/tree.toml",
                    "# one tree\n[[recipe]]\nid = 0x0204\nrecipe = \"tree\"\nparams = { species = \
                     \"round\", leaf = \"#69781c\", bark = \"#839383\", trunk = 0.2, lobes = 4 }\n",
                ),
            ],
            &[
                car,
                cave,
                "kenney/Car Kit/Models/GLB format/Textures/colormap.png",
            ],
        );
        let load = |order: &str| {
            crate::island_features::load_open_models(
                &mem_assets(&source),
                &order.parse().expect("order"),
            )
            .expect("loads")
        };
        let at = |file: &str, line: u32| RowRef {
            file: file.to_owned(),
            line: Some(line),
        };
        let origin = |pack: &str, row: RowRef, via: Option<RowRef>, draws: &str| {
            Some(Origin {
                pack: pack.to_owned(),
                row,
                via,
                draws: draws.to_owned(),
            })
        };
        let models = load("a,b,r,generated");
        for (id, want) in [
            (
                0x0201,
                origin("generated", at("props.toml", 1), None, "hedge"),
            ),
            (0x0202, origin("a", at("packs/a.toml", 1), None, car)),
            (0x0203, origin("a", at("packs/a.toml", 1), None, car)),
            (
                0x0204,
                origin("r", at("packs/r/tree.toml", 2), None, "recipe tree"),
            ),
            (
                0x0205,
                origin(
                    "a",
                    at("packs/a.toml", 5),
                    Some(at("packs/a.toml", 9)),
                    "composite:pair",
                ),
            ),
            (
                0x0206,
                origin(
                    "generated",
                    at("props.toml", 26),
                    Some(at("planes.toml", 3)),
                    "plane",
                ),
            ),
            (
                0x0207,
                origin("", at("props.toml", 31), None, "wireframe box"),
            ),
        ] {
            assert_eq!(models.origin(id), want, "{id:#06X}");
        }
        assert_eq!(
            load("b,a,r,generated").origin(0x0202),
            origin("b", at("packs/b.toml", 2), None, cave),
            "the origin follows the winner"
        );
    }
}
