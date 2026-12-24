use crate::LoadError;
use crate::assets::OpenAssets;
use crate::provenance::row_lines;
use serde::Deserialize;
use std::collections::HashMap;
use stunt_core::contracts::Activation;
use stunt_core::world::PropOpenModel;

/// `prop_assets.toml`: island features and the `dress` rows beside a prop's own model.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AssetsFile {
    #[serde(default)]
    pub(super) asset: Vec<AssetRow>,
    #[serde(default)]
    pub(super) district: Vec<DistrictRow>,
    #[serde(default)]
    pub(super) roads: Option<RoadsRow>,
    #[serde(default)]
    pub(super) letters: Option<LettersRow>,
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
    pub(super) composite: Vec<CompositeRow>,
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
pub(super) struct CompositePlacement {
    pub(super) model: String,
    pub(super) min: [f32; 3],
    pub(super) max: [f32; 3],
    /// Quarter turns of the model before it is fitted to its box.
    #[serde(default)]
    pub(super) yaw: u8,
}

/// A model built at load time from its `placements`, named by `models = ["composite:<name>"]` in
/// an asset row (#2207); the placements' boxes together give its extents.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CompositeRow {
    pub(super) name: String,
    pub(super) placements: Vec<CompositePlacement>,
    /// The row's header line in its file.
    #[serde(skip)]
    pub(super) line: Option<u32>,
}

/// The prefix of a `models` entry that names a [`CompositeRow`].
pub(super) const COMPOSITE_PREFIX: &str = "composite:";

/// The folder under `assets/packs/` holding one model per `letter:<token>` generator (#2110),
/// drawn in place of its block glyph; a token with no model keeps the block glyph.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LettersRow {
    pub(super) dir: String,
}

/// The model file of the `letter:<token>` generator `token`, distinct on a case-insensitive file
/// system: `upper-A.glb`, `lower-a.glb`, `digit-0.glb`, else `<token>.glb`
/// (`python/scripts/letter_glbs.py` writes the same names).
pub(super) fn letter_file(token: &str) -> String {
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
pub(super) fn letter_tokens(assets: &OpenAssets<'_>) -> Result<HashMap<u16, String>, LoadError> {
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
pub(super) struct RoadsRow {
    pub(super) straight: String,
    pub(super) bend: String,
    pub(super) junction: String,
    pub(super) crossroad: String,
}

/// Buildings for one city grid of `features.toml`, by its 0-based order there.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DistrictRow {
    pub(super) grid: usize,
    pub(super) models: Vec<String>,
    pub(super) lots: u8,
    pub(super) height: [f32; 2],
    pub(super) width: f32,
    #[serde(default)]
    pub(super) tint: Option<[u8; 3]>,
    /// Textures under `assets/packs/` each model is also drawn with, beside its own, so the lots
    /// mix a kit's colour variations.
    #[serde(default)]
    pub(super) textures: Vec<String>,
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
    pub(super) split: bool,
    /// A split row's most lots a mass is cut into along `x` and along `z` (default 4).
    #[serde(default)]
    pub(super) lots: Option<u8>,
    #[serde(default)]
    dress: bool,
    #[serde(default)]
    look: Option<String>,
    /// How many tries a dress row makes to place one of its `models` (each listed copy a pick) on
    /// its shape's flanks, instead of fitting one to its open face (#2178).
    #[serde(default)]
    pub(super) scatter: Option<u32>,
    /// A scatter's smallest and largest instance, as shares of its shape's height.
    #[serde(default)]
    pub(super) size: Option<[f32; 2]>,
    /// A scatter's palette indices of mesh triangles it keeps clear, such as a road's.
    #[serde(default)]
    pub(super) avoid: Vec<u8>,
    #[serde(default)]
    pub(super) tint: Option<[u8; 3]>,
    /// A texture under `assets/packs/` drawn in place of the model's own base-colour texture,
    /// such as a kit's `Models/Textures/variation-a.png`.
    #[serde(default)]
    pub(super) texture: Option<String>,
    /// The materials of the model that glow, by name; every other one draws as before.
    #[serde(default)]
    pub(super) emissive: Vec<EmissiveRow>,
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
pub(super) fn check_feature_rows(file: &AssetsFile) -> Result<(), LoadError> {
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
pub(super) fn pick_dress_row<'a>(file: &'a AssetsFile, p: &PropOpenModel) -> Option<&'a AssetRow> {
    file.asset
        .iter()
        .find(|r| r.dress && r.scatter.is_none() && r.id == Some(p.id))
}

/// The scatter row of `p`'s shape: the row with `dress` and `scatter` set and `p`'s id.
pub(super) fn pick_scatter_row<'a>(
    file: &'a AssetsFile,
    p: &PropOpenModel,
) -> Option<&'a AssetRow> {
    file.asset
        .iter()
        .find(|r| r.dress && r.scatter.is_some() && r.id == Some(p.id))
}
