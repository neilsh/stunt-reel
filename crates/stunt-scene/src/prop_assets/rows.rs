use crate::LoadError;
use crate::assets::OpenAssets;
use crate::provenance::row_lines;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::collections::HashMap;
use stunt_core::contracts::Activation;
use stunt_core::world::PropOpenModel;
use stunt_gen::fit::{FREE, Share, SizeRule};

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
    off_size: BTreeMap<String, OffSize>,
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
    /// The `[off_size.<name>]` table of its file that excuses its size.
    #[serde(default)]
    pub(crate) off_size: Option<String>,
    /// The shares that table allows, once its file is parsed.
    #[serde(skip)]
    pub(crate) off: [Option<Share>; 3],
}

/// The recipe of the flat ground tiles, which meet their boxes' sides exactly.
const FLAT_TILE: &str = "flat_tile";

impl RecipeRow {
    /// What this row's model is held to in `p`'s box.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the size report (#3538) will read it")
    )]
    pub(crate) fn size_rule(&self, p: &PropOpenModel) -> SizeRule {
        SizeRule {
            off: self.off,
            flat: p.flat || self.recipe == FLAT_TILE,
        }
    }
}

/// Why some rows of a file are far bigger or smaller than their boxes, and by how much: the least
/// and greatest share of the box's side along each axis they miss.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OffSize {
    reason: String,
    x: Option<Share>,
    y: Option<Share>,
    z: Option<Share>,
}

/// Gives each of `rows` the shares of the table it names in `tables`.
///
/// # Errors
/// A row naming no table, a table no row names, or one with no reason, no axis or a share that
/// is not a range past what every row is free to have.
fn excuse_sizes(
    rows: &mut [RecipeRow],
    tables: &BTreeMap<String, OffSize>,
) -> Result<(), LoadError> {
    for (name, table) in tables {
        let shares = [table.x, table.y, table.z];
        let sound = |[lo, hi]: Share| {
            lo > 0.0 && lo <= hi && hi.is_finite() && (lo < 1.0 - FREE || hi > 1.0 + FREE)
        };
        let wrong = if table.reason.trim().is_empty() {
            "has no reason"
        } else if shares.iter().all(Option::is_none) {
            "names no axis"
        } else if !shares.iter().flatten().all(|&s| sound(s)) {
            "has a share that is not a range reaching past the free 5%"
        } else if !rows.iter().any(|r| r.off_size.as_ref() == Some(name)) {
            "excuses no row"
        } else {
            continue;
        };
        return Err(LoadError::message(format!("off_size.{name} {wrong}")));
    }
    for row in rows {
        if let Some(name) = &row.off_size {
            if row.recipe == FLAT_TILE {
                return Err(LoadError::message(format!(
                    "recipe row {:#06X}: a flat tile's size takes no excuse",
                    row.id
                )));
            }
            let table = tables.get(name).ok_or_else(|| {
                LoadError::message(format!("recipe row {:#06X}: no off_size.{name}", row.id))
            })?;
            row.off = [table.x, table.y, table.z];
        }
    }
    Ok(())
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
    excuse_sizes(&mut file.recipe, &BTreeMap::new())?;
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
        excuse_sizes(&mut shard.recipe, &shard.off_size).map_err(at)?;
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
/// drawn in place of its wireframe floor; a token with no model keeps the floor.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prop_assets::tests::{TREE_ROW, applied, car, mem_assets, mem_source};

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

    /// `TREE_ROW`'s row run under `tables`, naming `off_size`.
    fn excused(tables: &str, off_size: Option<&str>, recipe: &str) -> Result<RecipeRow, LoadError> {
        let mut rows = parse_pack(TREE_ROW)?.recipe;
        for row in &mut rows {
            row.off_size = off_size.map(str::to_owned);
            recipe.clone_into(&mut row.recipe);
        }
        let tables: BTreeMap<String, OffSize> = toml::from_str(tables)?;
        excuse_sizes(&mut rows, &tables)?;
        Ok(rows.remove(0))
    }

    #[test]
    fn a_row_gets_its_off_size_tables_shares() {
        let table = "[thin]\nreason = \"Thin.\"\nx = [0.25, 0.4]\nz = [1.0, 1.2]\n";
        let row = excused(table, Some("thin"), "tree").expect("a sound table");
        assert_eq!(row.off, [Some([0.25, 0.4]), None, Some([1.0, 1.2])]);
    }

    #[test]
    fn an_unsound_off_size_is_refused() {
        let thin = |body: &str| format!("[thin]\n{body}\n");
        let sound = thin("reason = \"Thin.\"\nx = [0.25, 0.4]");
        for (table, name, recipe, want) in [
            (sound.clone(), Some("wide"), "tree", "excuses no row"),
            (String::new(), Some("thin"), "tree", "no off_size.thin"),
            (sound.clone(), None, "tree", "excuses no row"),
            (
                thin("reason = \" \"\nx = [0.25, 0.4]"),
                Some("thin"),
                "tree",
                "has no reason",
            ),
            (
                thin("reason = \"Thin.\""),
                Some("thin"),
                "tree",
                "names no axis",
            ),
            (
                thin("reason = \"Thin.\"\nx = [0.96, 1.04]"),
                Some("thin"),
                "tree",
                "past the free 5%",
            ),
            (
                thin("reason = \"Thin.\"\nx = [0.4, 0.25]"),
                Some("thin"),
                "tree",
                "not a range",
            ),
            (sound, Some("thin"), FLAT_TILE, "takes no excuse"),
        ] {
            let refused = excused(&table, name, recipe).map(|row| row.id);
            assert!(
                refused
                    .as_ref()
                    .is_err_and(|e| e.to_string().contains(want)),
                "{table:?} {name:?} {recipe}: {refused:?}"
            );
        }
    }

    #[test]
    fn a_tint_component_over_255_does_not_parse() {
        let bad = "[[asset]]\nid = 1\nmodels = [\"a.glb\"]\ntint = [1, 2, 300]\n";
        assert!(parse_pack(bad).is_err());
    }
}
