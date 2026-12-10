//! Fits third-party model packs (`assets/packs/`) to open-model props by `data/open/prop_assets.toml`:
//! each model becomes a [`OpenModelMesh`] with one palette index per triangle (`[I3]`).

use crate::assets::OpenAssets;
use crate::glb_import::Texture;

use serde::Deserialize;
use std::collections::HashMap;
#[cfg(test)]
use stunt_core::contracts::MODE_13H_PALETTE;
use stunt_core::island_palette::{IslandPalette, oklab};
use stunt_core::world::{
    District, IslandFeatures, OpenModelMesh, PropOpenModel, RoadKit, Scatter, building_masses,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AssetsFile {
    #[serde(default)]
    asset: Vec<AssetRow>,
    #[serde(default)]
    composite: Vec<CompositeRow>,
    #[serde(default)]
    district: Vec<DistrictRow>,
    #[serde(default)]
    roads: Option<RoadsRow>,
    #[serde(default)]
    letters: Option<LettersRow>,
}

/// One model of a [`CompositeRow`], placed in the box from `min` to `max` (metres).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompositePart {
    model: String,
    min: [f32; 3],
    max: [f32; 3],
    /// Quarter turns of the model before it is fitted to its box.
    #[serde(default)]
    yaw: u8,
}

/// A model built at load time from placed `parts`, named by `models = ["composite:<name>"]` in
/// an asset row (#2207); the parts' boxes together give its extents.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompositeRow {
    name: String,
    parts: Vec<CompositePart>,
}

/// The prefix of a `models` entry that names a [`CompositeRow`].
const COMPOSITE_PREFIX: &str = "composite:";

/// `composite`'s parts, each of `load`'s mesh fitted into its box and merged into one mesh.
fn compose_parts(
    composite: &CompositeRow,
    mut load: impl FnMut(&CompositePart) -> Result<OpenModelMesh, String>,
    snap: &[(u8, u8, u8); 256],
) -> Result<OpenModelMesh, String> {
    let mut parts = Vec::new();
    for part in &composite.parts {
        let mesh = load(part)?.fitted(part.min, part.max);
        let all = (0..mesh.triangles.len()).collect();
        parts.push((mesh, all));
    }
    Ok(merge(&parts, snap))
}

/// The folder under `assets/packs/` holding one model per `letter:<token>` generator (#2110),
/// drawn in place of its block glyph; a token with no model keeps the block glyph.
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
fn letter_tokens(assets: &OpenAssets<'_>) -> Result<HashMap<u16, String>, String> {
    let mut files = assets.list(&assets.open_key("props/"))?;
    files.push(assets.open_key("props.toml"));
    let mut tokens = HashMap::new();
    for path in files
        .iter()
        .filter(|p| p.rsplit_once('.').is_some_and(|(_, ext)| ext == "toml"))
    {
        let Ok(Some(text)) = assets.text(path) else {
            continue;
        };
        let value: toml::Table = toml::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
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

/// A loaded model by its path, yaw, tint and texture.
type MeshKey = (String, u8, Option<[u8; 3]>, Option<String>);

/// One mapping row: a prop id, or every prop of a class, to models under `assets/packs/`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AssetRow {
    #[serde(default)]
    id: Option<u16>,
    /// Several prop ids the row maps alike, in place of one `id`.
    #[serde(default)]
    ids: Vec<u16>,
    #[serde(default)]
    class: Option<String>,
    models: Vec<String>,
    #[serde(default)]
    yaw: u8,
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
}

impl AssetRow {
    /// Whether the row maps `id`, by its `id` or its `ids`.
    fn maps(&self, id: u16) -> bool {
        self.id == Some(id) || self.ids.contains(&id)
    }

    /// Whether the row maps props by id, not by class.
    const fn names_ids(&self) -> bool {
        self.id.is_some() || !self.ids.is_empty()
    }
}

/// Rejects a malformed `[[composite]]` or a `composite:` model named where none is built (a
/// district or scatter row, whose models load as files), and a row whose `dress` and `look`
/// fields do not describe a dress model.
fn check_rows(file: &AssetsFile) -> Result<(), String> {
    for (i, composite) in file.composite.iter().enumerate() {
        if composite.parts.is_empty() {
            return Err(format!("composite {} has no parts", composite.name));
        }
        if file
            .composite
            .iter()
            .take(i)
            .any(|c| c.name == composite.name)
        {
            return Err(format!("composite {} is named twice", composite.name));
        }
        for part in &composite.parts {
            if part.model.starts_with(COMPOSITE_PREFIX) {
                return Err("a composite part is a model, not a composite".to_owned());
            }
            if part.min.iter().zip(&part.max).any(|(lo, hi)| lo >= hi) {
                return Err("a composite part's min is below its max".to_owned());
            }
        }
    }
    let file_only = file.district.iter().flat_map(|d| &d.models).chain(
        file.asset
            .iter()
            .filter(|r| r.scatter.is_some())
            .flat_map(|r| &r.models),
    );
    if file_only
        .into_iter()
        .any(|m| m.starts_with(COMPOSITE_PREFIX))
    {
        return Err("a district or scatter row names a model file, not a composite".to_owned());
    }
    for model in file.asset.iter().flat_map(|r| &r.models) {
        if let Some(name) = model.strip_prefix(COMPOSITE_PREFIX)
            && !file.composite.iter().any(|c| c.name == name)
        {
            return Err(format!("no composite named {name}"));
        }
    }
    for row in &file.asset {
        if !row.ids.is_empty() && (row.id.is_some() || row.class.is_some()) {
            return Err("a row with ids names no id or class".to_owned());
        }
        if row.dress {
            if row.class.is_some() || !row.ids.is_empty() {
                return Err("a dress row needs an id".to_owned());
            }
            if row.split || row.lots.is_some() {
                return Err("split and lots need a row without dress".to_owned());
            }
            if row.look.as_deref() != Some("modern") {
                return Err("a dress row needs look = \"modern\"".to_owned());
            }
            if row.yaw % 2 == 1 {
                return Err("a dress row's yaw is 0 or 2 (its face or the opposite one)".to_owned());
            }
            if row.scatter.is_none() && (row.size.is_some() || !row.avoid.is_empty()) {
                return Err("size and avoid need scatter".to_owned());
            }
            if row
                .size
                .is_some_and(|[lo, hi]| !(lo > 0.0 && hi >= lo && hi.is_finite()))
            {
                return Err("a scatter row's size is [smallest, largest] shares above 0".to_owned());
            }
        } else if row.split && (!row.names_ids() || row.models.is_empty()) {
            return Err("a split row needs ids and models".to_owned());
        } else if !row.split && row.lots.is_some() {
            return Err("lots needs split = true".to_owned());
        } else if row.scatter.is_some() || row.size.is_some() || !row.avoid.is_empty() {
            return Err("scatter, size and avoid need dress = true".to_owned());
        } else if row.look.is_some() {
            return Err("look needs dress = true".to_owned());
        }
    }
    Ok(())
}

/// The mapping row `p` takes: its `id` row, else its class's row unless a `generator` already
/// gave it a mesh.
fn pick_row<'a>(file: &'a AssetsFile, p: &PropOpenModel) -> Option<&'a AssetRow> {
    let class = format!("{:?}", p.class).to_lowercase();
    file.asset
        .iter()
        .find(|r| !r.dress && r.maps(p.id))
        .or_else(|| {
            file.asset
                .iter()
                .find(|r| !r.dress && !r.names_ids() && r.class.as_deref() == Some(class.as_str()))
                .filter(|_| p.mesh.is_none())
        })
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

/// Gives each of `props` the model its `prop_assets.toml` row names, and each city grid a
/// `district` row names its buildings, reading models from `packs`: an `id` row wins over a
/// `class` row, a class row skips a prop that already has a generator's mesh, and a class row
/// with several models picks by the prop's id. A missing mapping
/// file leaves everything as it was. Model colours snap to `snap`, the palette the island draws in;
/// their modern-look corner colours take `island`'s hues ([`IslandPalette::recolour`]).
pub fn apply_prop_assets(
    props: &mut [PropOpenModel],
    features: &mut IslandFeatures,
    assets: &OpenAssets<'_>,
    snap: &[(u8, u8, u8); 256],
    island: Option<&IslandPalette>,
) -> Result<(), String> {
    let mapping = assets.open_key("prop_assets.toml");
    let Ok(Some(text)) = assets.text(&mapping) else {
        return Ok(());
    };
    let file: AssetsFile = toml::from_str(&text).map_err(|e| format!("{mapping}: {e}"))?;
    check_rows(&file).map_err(|e| format!("{mapping}: {e}"))?;
    let mut cache: HashMap<MeshKey, OpenModelMesh> = HashMap::new();
    let letters = match &file.letters {
        Some(row) => Some((row, letter_tokens(assets)?)),
        None => None,
    };
    for p in props.iter_mut() {
        if let Some((row, tokens)) = &letters
            && let Some(token) = tokens.get(&p.id)
            && p.mesh.is_some()
        {
            let path = assets.pack_key(&format!("{}/{}", row.dir, letter_file(token)));
            if assets.bytes(&path)?.is_some() {
                let yaw = p.mesh.as_ref().map_or(0, |m| m.yaw_quarters);
                let key = (path.clone(), yaw, None, None);
                let mesh = if let Some(m) = cache.get(&key) {
                    m.clone()
                } else {
                    let mut m = load_glb(assets, &path, snap, island, None, None)?;
                    m.yaw_quarters = yaw;
                    cache.insert(key, m.clone());
                    m
                };
                p.mesh = Some(mesh);
            }
        }
        let id = p.id;
        let mut load_model = |model: &String, row: &AssetRow| -> Result<OpenModelMesh, String> {
            let key = (model.clone(), row.yaw, row.tint, row.texture.clone());
            if let Some(m) = cache.get(&key) {
                return Ok(m.clone());
            }
            let texture = row.texture.as_ref().map(|t| assets.pack_key(t));
            let load = |model: &str, yaw: u8| -> Result<OpenModelMesh, String> {
                let mut m = load_glb(
                    assets,
                    &assets.pack_key(model),
                    snap,
                    island,
                    row.tint,
                    texture.as_deref(),
                )?;
                m.yaw_quarters = yaw % 4;
                Ok(m)
            };
            let mut m = if let Some(name) = model.strip_prefix(COMPOSITE_PREFIX) {
                let composite = file
                    .composite
                    .iter()
                    .find(|c| c.name == name)
                    .ok_or_else(|| format!("no composite named {name}"))?;
                compose_parts(composite, |part| load(&part.model, part.yaw), snap)?
            } else {
                load(model, row.yaw)?
            };
            m.yaw_quarters = row.yaw % 4;
            cache.insert(key, m.clone());
            Ok(m)
        };
        if let Some(row) = pick_row(&file, p).filter(|r| r.split) {
            let Some(generator) = &p.mesh else {
                return Err(format!(
                    "{}: prop {:#06X} has a split row but no generator mesh to split",
                    mapping, p.id
                ));
            };
            let generator = generator.clone();
            let models = row
                .models
                .iter()
                .map(|model| load_model(model, row))
                .collect::<Result<Vec<_>, _>>()?;
            p.mesh = Some(compose_masses(
                p,
                &generator,
                &models,
                row.lots.unwrap_or(MAX_LOTS),
                snap,
            ));
            p.plane = None;
        } else if let Some(row) = pick_row(&file, p)
            && let Some(mesh) = row
                .models
                .get(usize::from(id) % row.models.len().max(1))
                .map(|model| load_model(model, row))
                .transpose()?
        {
            p.mesh = Some(mesh);
            p.plane = None;
        }
        if let Some(row) = pick_dress_row(&file, p) {
            if p.mesh.is_none() {
                return Err(format!(
                    "{}: prop {:#06X} has a dress row but no mesh for it to stand on",
                    mapping, p.id
                ));
            }
            p.dressing = row
                .models
                .get(usize::from(id) % row.models.len().max(1))
                .map(|model| load_model(model, row))
                .transpose()?;
        }
        if let Some(row) = pick_scatter_row(&file, p) {
            if p.mesh.is_none() {
                return Err(format!(
                    "{}: prop {:#06X} has a scatter row but no mesh for it to stand on",
                    mapping, p.id
                ));
            }
            let mut models = Vec::new();
            for model in &row.models {
                let key = (model.clone(), 0, row.tint, row.texture.clone());
                if let Some(m) = cache.get(&key) {
                    models.push(m.clone());
                    continue;
                }
                let texture = row.texture.as_ref().map(|t| assets.pack_key(t));
                let m = load_glb(
                    assets,
                    &assets.pack_key(model),
                    snap,
                    island,
                    row.tint,
                    texture.as_deref(),
                )?;
                cache.insert(key, m.clone());
                models.push(m);
            }
            p.scatter = Some(Scatter {
                models,
                count: row.scatter.unwrap_or(0),
                size: row.size.unwrap_or([0.05, 0.12]),
                avoid: row.avoid.clone(),
            });
        }
    }
    features.districts = vec![None; features.grids.len()];
    for row in &file.district {
        let slot = features
            .districts
            .get_mut(row.grid)
            .ok_or_else(|| format!("{mapping}: no grid {}", row.grid))?;
        let textures: Vec<Option<String>> = std::iter::once(None)
            .chain(row.textures.iter().map(|t| Some(assets.pack_key(t))))
            .collect();
        let models = textures
            .iter()
            .flat_map(|t| row.models.iter().map(move |m| (m, t)))
            .map(|(m, t)| {
                load_glb(
                    assets,
                    &assets.pack_key(m),
                    snap,
                    island,
                    row.tint,
                    t.as_deref(),
                )
            })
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
            let load = |m: &String| {
                load_glb(assets, &assets.pack_key(m), snap, island, None, None).map(pave_kerbs)
            };
            Ok::<_, String>(RoadKit {
                straight: load(&r.straight)?,
                bend: load(&r.bend)?,
                junction: load(&r.junction)?,
                crossroad: load(&r.crossroad)?,
            })
        })
        .transpose()?;
    Ok(())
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
) -> OpenModelMesh {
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

/// The listed triangles of each mesh in `parts` as one mesh; corner colours and normals are kept
/// when any part has them, a part without them taking its palette colour and its facet normal.
fn merge(parts: &[(OpenModelMesh, Vec<usize>)], snap: &[(u8, u8, u8); 256]) -> OpenModelMesh {
    let colours = parts.iter().any(|(m, _)| !m.corner_colours.is_empty());
    let normals = parts.iter().any(|(m, _)| !m.corner_normals.is_empty());
    let mut out = OpenModelMesh::default();
    for (mesh, keep) in parts {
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
            out.triangles.push((tri, paint));
        }
    }
    out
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

/// The palette entries a model snaps to: the scene ramps below 200. Entries from 200 hold effect
/// colours (orange, magenta, yellow), the sky gradient (224-238, which a film's night fade
/// rewrites) and the interface's, so a texel snapped there drew orange or sky blue (issue #1928).
const SNAP_ENTRIES: usize = 200;

/// The palette index nearest `rgb` (0-255 sRGB per channel) in `OKLab`, a palette entry less
/// saturated than the texel counting its chroma loss again by [`CHROMA_LOSS_WEIGHT`].
#[cfg(test)]
fn nearest_index(rgb: [f32; 3]) -> u8 {
    nearest_index_in(rgb, &MODE_13H_PALETTE, 0, SNAP_ENTRIES)
}

/// The palette index nearest `rgb`, as `nearest_index` picks, among every entry from `first`
/// on, so a sprite cel's pixel never lands on the transparent index 0; a cel may take the
/// effect colours a model may not.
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
    memo: HashMap<([u32; 3], usize, usize), u8>,
}

impl Snapper {
    fn new(palette: &[(u8, u8, u8); 256]) -> Self {
        let lab = palette
            .iter()
            .map(|&(r, g, b)| {
                let [l, a, b] = oklab([f32::from(r), f32::from(g), f32::from(b)]);
                [l, a, b, a.hypot(b)]
            })
            .collect();
        Self {
            palette: *palette,
            lab,
            memo: HashMap::new(),
        }
    }
}

/// The index among `lab[first..end]` nearest `rgb`, counting chroma loss by
/// [`CHROMA_LOSS_WEIGHT`].
fn snapper_search(lab: &[[f32; 4]], rgb: [f32; 3], first: usize, end: usize) -> u8 {
    let [l, a, b] = oklab(rgb);
    let chroma = a.hypot(b);
    let dist = |&(_, &[l2, a2, b2, chroma2]): &(usize, &[f32; 4])| {
        let loss = (chroma - chroma2).max(0.0);
        let d = [l - l2, a - a2, b - b2];
        CHROMA_LOSS_WEIGHT.mul_add(loss * loss, d[0] * d[0] + d[1] * d[1] + d[2] * d[2])
    };
    lab.iter()
        .enumerate()
        .take(end)
        .skip(first)
        .min_by(|x, y| dist(x).total_cmp(&dist(y)))
        .and_then(|(i, _)| u8::try_from(i).ok())
        .unwrap_or(0)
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
fn load_glb(
    assets: &OpenAssets<'_>,
    path: &str,
    snap: &[(u8, u8, u8); 256],
    island: Option<&IslandPalette>,
    tint: Option<[u8; 3]>,
    texture: Option<&str>,
) -> Result<OpenModelMesh, String> {
    let (doc, buffers, images) = crate::glb_import::import(assets, path)?;
    let swap = texture
        .map(|t| {
            let bytes = assets.bytes(t)?.ok_or_else(|| format!("{t}: not found"))?;
            let rgba = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
                .map_err(|e| format!("{t}: {e}"))?
                .into_rgba8();
            Ok::<_, String>(Texture {
                width: rgba.width(),
                height: rgba.height(),
                channels: 4,
                pixels: rgba.into_raw(),
            })
        })
        .transpose()?;
    let mut mesh = OpenModelMesh::default();
    // A model's texels repeat a few colours, so each is recoloured once.
    let mut recoloured = HashMap::new();
    let mut recolour = |c: (u8, u8, u8)| {
        island.map_or(c, |p| *recoloured.entry(c).or_insert_with(|| p.recolour(c)))
    };
    let scene = doc
        .default_scene()
        .or_else(|| doc.scenes().next())
        .ok_or_else(|| format!("{path}: no scene"))?;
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
            let pbr = prim.material().pbr_metallic_roughness();
            let factor = pbr.base_color_factor();
            let texture = pbr.base_color_texture().and_then(|t| {
                swap.as_ref()
                    .or_else(|| images.get(t.texture().source().index()))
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
    ) -> Result<OpenModelMesh, String> {
        let source = crate::test_support::DirSource::new("/");
        let assets = OpenAssets {
            source: &source,
            open: String::new(),
            packs: String::new(),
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

    /// The mesh `model` draws as in the committed mapping `file`: a `composite:<name>` model
    /// composed from its parts, any other model loaded from `assets/packs/`.
    fn load_mapped(
        root: &std::path::Path,
        file: &AssetsFile,
        model: &str,
        texture: Option<&std::path::Path>,
    ) -> OpenModelMesh {
        let packs = root.join("assets/packs");
        let load = |m: &str| {
            load_glb_path(&packs.join(m), &MODE_13H_PALETTE, None, None, texture).expect(m)
        };
        if let Some(name) = model.strip_prefix(COMPOSITE_PREFIX) {
            let composite = file
                .composite
                .iter()
                .find(|c| c.name == name)
                .expect("composite named");
            compose_parts(composite, |part| Ok(load(&part.model)), &MODE_13H_PALETTE).expect(model)
        } else {
            load(model)
        }
    }

    use super::*;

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
        let text = std::fs::read_to_string(root.join("data/open/prop_assets.toml"))
            .expect("mapping reads");
        let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
        let districts = file.district.iter().flat_map(|r| &r.models);
        let roads = file
            .roads
            .iter()
            .flat_map(|r| [&r.straight, &r.bend, &r.junction, &r.crossroad]);
        for model in file
            .asset
            .iter()
            .flat_map(|r| &r.models)
            .chain(districts)
            .chain(roads)
        {
            let mesh = load_mapped(&root, &file, model, None);
            assert!(!mesh.triangles.is_empty(), "{model} has no triangles");
            assert_eq!(mesh.corner_colours.len(), mesh.triangles.len(), "{model}");
            assert_eq!(mesh.corner_normals.len(), mesh.triangles.len(), "{model}");
        }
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

    /// A `letter:` prop draws its glyph model; with no file for its token it keeps the block glyph.
    #[test]
    fn a_letter_prop_takes_its_glyph_and_keeps_the_block_without_one() {
        let root = crate::test_support::workspace_root();
        let dir = std::env::temp_dir().join(format!("letters-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("props")).expect("temp dir");
        std::fs::write(
            dir.join("props/actors-letters.toml"),
            "[[prop]]\nid = 0x3C02\ngenerator = \"letter:excl\"\n",
        )
        .expect("props write");
        let block = || car(0x3C02, stunt_core::world::generator_mesh("letter:excl"));
        let run = |folder: &str| {
            std::fs::write(
                dir.join("prop_assets.toml"),
                format!("[letters]\ndir = \"{folder}\"\n"),
            )
            .expect("mapping write");
            let mut features =
                crate::test_support::read_island_features(&root.join("data/open/features.toml"))
                    .expect("features");
            let mut props = [block()];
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
                    open: "open/".to_owned(),
                    packs: "assets/packs/".to_owned(),
                },
                &MODE_13H_PALETTE,
                None,
            )
            .expect("applies");
            props[0].mesh.clone()
        };
        let glyph = run("quantico-letters/Models");
        assert_ne!(glyph, block().mesh, "the glyph replaces the block");
        assert!(glyph.is_some_and(|m| !m.corner_normals.is_empty()));
        assert_eq!(run("no-such-folder"), block().mesh);
        std::fs::remove_dir_all(&dir).expect("temp dir removes");
    }

    /// The plan's proportion guard: stretching a model to its prop's box may change its aspect by at
    /// most this factor between any two axes, the horizontal axes compared long to long.
    const MAX_STRETCH: f32 = 1.5;

    /// A car prop with `mesh`, id `id`, for [`pick_row`].
    fn car(id: u16, mesh: Option<OpenModelMesh>) -> PropOpenModel {
        PropOpenModel {
            id,
            min: [0.0; 3],
            max: [1.0; 3],
            class: stunt_core::world::PropClass::Car,
            solid: false,
            pass_through: false,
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
    fn a_class_row_skips_a_generator_mesh_and_an_id_row_does_not() {
        let file: AssetsFile = toml::from_str(concat!(
            "[[asset]]\nid = 0x0102\nmodels = [\"id.glb\"]\n",
            "[[asset]]\nclass = \"car\"\nmodels = [\"class.glb\"]\n",
        ))
        .expect("mapping parses");
        let generated = Some(OpenModelMesh::default());
        let models = |p: &PropOpenModel| pick_row(&file, p).map(|r| r.models[0].as_str());
        assert_eq!(models(&car(0x0101, None)), Some("class.glb"));
        assert_eq!(
            models(&car(0x0101, generated.clone())),
            None,
            "the generator's mesh stays"
        );
        assert_eq!(
            models(&car(0x0102, generated)),
            Some("id.glb"),
            "an id row still wins"
        );
    }

    #[test]
    fn a_dress_row_is_not_a_mesh_row() {
        let file: AssetsFile = toml::from_str(concat!(
            "[[asset]]\nid = 0x05F1\ndress = true\nlook = \"modern\"\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 0x05F1\nmodels = [\"m.glb\"]\n",
        ))
        .expect("mapping parses");
        let p = car(0x05F1, None);
        assert_eq!(
            pick_row(&file, &p).map(|r| r.models[0].as_str()),
            Some("m.glb")
        );
        assert_eq!(
            pick_dress_row(&file, &p).map(|r| r.models[0].as_str()),
            Some("d.glb")
        );
        let only_dress: AssetsFile = toml::from_str(
            "[[asset]]\nid = 0x05F1\ndress = true\nlook = \"modern\"\nmodels = [\"d.glb\"]\n",
        )
        .expect("mapping parses");
        assert!(
            pick_row(&only_dress, &p).is_none(),
            "a dress row is no mesh row"
        );
    }

    #[test]
    fn a_scatter_row_is_neither_a_mesh_nor_a_face_dress_row() {
        let file: AssetsFile = toml::from_str(concat!(
            "[[asset]]\nid = 0x05E9\ndress = true\nlook = \"modern\"\nscatter = 5\n",
            "size = [0.1, 0.2]\nmodels = [\"a.glb\", \"b.glb\"]\n",
        ))
        .expect("mapping parses");
        check_rows(&file).expect("a valid scatter row");
        let p = car(0x05E9, None);
        assert!(pick_row(&file, &p).is_none());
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
            assert!(check_rows(&file).is_err(), "{bad}");
        }
    }

    #[test]
    fn check_rows_rejects_bad_dress_rows() {
        let check = |text: &str| {
            let file: AssetsFile = toml::from_str(text).expect("mapping parses");
            check_rows(&file)
        };
        for bad in [
            "[[asset]]\nclass = \"car\"\ndress = true\nlook = \"modern\"\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 0x05F1\ndress = true\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 0x05F1\nlook = \"modern\"\nmodels = [\"m.glb\"]\n",
            "[[asset]]\nid = 0x05F1\ndress = true\nlook = \"classic\"\nmodels = [\"d.glb\"]\n",
            "[[asset]]\nid = 0x05F1\ndress = true\nlook = \"modern\"\nyaw = 1\nmodels = [\"d.glb\"]\n",
        ] {
            assert!(check(bad).is_err(), "{bad}");
        }
        check("[[asset]]\nid = 0x05F1\ndress = true\nlook = \"modern\"\nmodels = [\"d.glb\"]\n")
            .expect("a valid dress row");
    }

    #[test]
    fn check_rows_rejects_bad_ids_and_split_rows() {
        let check = |text: &str| {
            let file: AssetsFile = toml::from_str(text).expect("mapping parses");
            check_rows(&file)
        };
        for bad in [
            "[[asset]]\nids = [1, 2]\nid = 3\nmodels = [\"m.glb\"]\n",
            "[[asset]]\nids = [1, 2]\nclass = \"car\"\nmodels = [\"m.glb\"]\n",
            "[[asset]]\nclass = \"car\"\nsplit = true\nmodels = [\"m.glb\"]\n",
            "[[asset]]\nids = [1, 2]\nsplit = true\nmodels = []\n",
            "[[asset]]\nids = [1, 2]\nlots = 2\nmodels = [\"m.glb\"]\n",
            "[[asset]]\nid = 1\ndress = true\nlook = \"modern\"\nsplit = true\nmodels = [\"d.glb\"]\n",
        ] {
            assert!(check(bad).is_err(), "{bad}");
        }
        check("[[asset]]\nids = [1, 2]\nsplit = true\nlots = 1\nmodels = [\"m.glb\"]\n")
            .expect("a valid split row");
    }

    /// A class row nothing takes is dead weight that misleads a reader (#1956).
    #[test]
    fn every_class_row_matches_a_committed_prop() {
        let root = crate::test_support::workspace_root();
        let text = std::fs::read_to_string(root.join("data/open/prop_assets.toml"))
            .expect("mapping reads");
        let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        for row in file.asset.iter().filter(|r| !r.names_ids()) {
            assert!(
                props
                    .iter()
                    .any(|p| pick_row(&file, p).is_some_and(|hit| std::ptr::eq(hit, row))),
                "class row {:?} matches no prop",
                row.class
            );
        }
    }

    /// Each split row's props draw a generator, take that row, and compose to fill their box.
    #[test]
    fn every_split_row_composes_its_generator_into_its_box() {
        let root = crate::test_support::workspace_root();
        let text = std::fs::read_to_string(root.join("data/open/prop_assets.toml"))
            .expect("mapping reads");
        let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let mut checked = 0;
        for row in file.asset.iter().filter(|r| r.split) {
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
                    pick_row(&file, prop).is_some_and(|hit| std::ptr::eq(hit, row)),
                    "{id:#06x} takes another row"
                );
                let generator = prop.mesh.as_ref().expect("split prop has a generator");
                // Stacked masses sit on each other, never inside: a cap grows its own tier.
                let masses =
                    building_masses(&generator.fitted(prop.min, prop.max), MIN_MASS_HEIGHT).masses;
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
                );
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
                        (lo[i] - prop.min[i]).abs() < 1e-2 && (hi[i] - prop.max[i]).abs() < 1e-2,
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
        assert!(checked >= 150, "only {checked} split props checked");
    }

    #[test]
    fn every_id_mapping_stretches_its_model_within_the_guard() {
        let root = crate::test_support::workspace_root();
        let text = std::fs::read_to_string(root.join("data/open/prop_assets.toml"))
            .expect("mapping reads");
        let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
        let props = crate::test_support::read_props(&root.join("data/open")).expect("props read");
        let sorted = |d: [f32; 3]| [d[0].max(d[2]), d[1], d[0].min(d[2])];
        let mut checked = 0;
        for row in &file.asset {
            if row.dress || row.split {
                continue;
            }
            for id in row.id.into_iter().chain(row.ids.iter().copied()) {
                let Some(prop) = props.iter().find(|p| p.id == id) else {
                    continue;
                };
                let boxed = sorted([0, 1, 2].map(|i| prop.max[i] - prop.min[i]));
                let texture = row
                    .texture
                    .as_ref()
                    .map(|t| root.join("assets/packs").join(t));
                for model in &row.models {
                    let mesh = load_mapped(&root, &file, model, texture.as_deref());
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
    fn check_rows_rejects_bad_composites() {
        let part = "{ model = \"m.glb\", min = [0, 0, 0], max = [1, 1, 1] }";
        let check = |text: &str| {
            let file: AssetsFile = toml::from_str(text).expect("mapping parses");
            check_rows(&file)
        };
        let ok = format!(
            "[[composite]]\nname = \"a\"\nparts = [{part}]\n\
             [[asset]]\nid = 1\nmodels = [\"composite:a\"]\n"
        );
        check(&ok).expect("a valid composite row");
        for bad in [
            "[[composite]]\nname = \"a\"\nparts = []\n".to_owned(),
            format!("[[composite]]\nname = \"a\"\nparts = [{part}]\n[[composite]]\nname = \"a\"\nparts = [{part}]\n"),
            "[[composite]]\nname = \"a\"\nparts = [{ model = \"composite:b\", min = [0, 0, 0], max = [1, 1, 1] }]\n"
                .to_owned(),
            "[[composite]]\nname = \"a\"\nparts = [{ model = \"m.glb\", min = [0, 1, 0], max = [1, 1, 1] }]\n"
                .to_owned(),
            "[[asset]]\nid = 1\nmodels = [\"composite:none\"]\n".to_owned(),
            format!(
                "[[composite]]\nname = \"a\"\nparts = [{part}]\n\
                 [[district]]\ngrid = 0\nmodels = [\"composite:a\"]\nlots = 1\nheight = [1, 2]\nwidth = 1\n"
            ),
            format!(
                "[[composite]]\nname = \"a\"\nparts = [{part}]\n\
                 [[asset]]\nid = 1\ndress = true\nlook = \"modern\"\nscatter = 3\nmodels = [\"composite:a\"]\n"
            ),
        ] {
            assert!(check(&bad).is_err(), "{bad}");
        }
    }

    /// Two parts placed side by side give one mesh over the union of their boxes.
    #[test]
    fn a_composite_fills_the_union_of_its_part_boxes() {
        let unit = |c: u8| {
            let tri = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]];
            OpenModelMesh {
                triangles: vec![(tri, c)],
                ..OpenModelMesh::default()
            }
        };
        let composite: CompositeRow = toml::from_str(
            "name = \"pair\"\nparts = [\
             { model = \"a\", min = [0, 0, 0], max = [1, 1, 1] },\
             { model = \"b\", min = [1, 0, 0], max = [2, 2, 1] }]\n",
        )
        .expect("composite parses");
        let mesh = compose_parts(
            &composite,
            |part| Ok(unit(if part.model == "a" { 1 } else { 2 })),
            &MODE_13H_PALETTE,
        )
        .expect("composes");
        assert_eq!(mesh.triangles.len(), 2);
        let size = mesh_extent(&mesh);
        for (got, want) in size.iter().zip([2.0, 2.0, 1.0]) {
            assert!((got - want).abs() < 1e-4, "{size:?}");
        }
    }

    /// A part is fitted to its own box, so it must not be distorted past the guard inside it.
    #[test]
    fn every_composite_part_fits_its_box_within_the_guard() {
        let root = crate::test_support::workspace_root();
        let text = std::fs::read_to_string(root.join("data/open/prop_assets.toml"))
            .expect("mapping reads");
        let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
        let sorted = |d: [f32; 3]| [d[0].max(d[2]), d[1], d[0].min(d[2])];
        for composite in &file.composite {
            for part in &composite.parts {
                let mesh = load_glb_path(
                    &root.join("assets/packs").join(&part.model),
                    &MODE_13H_PALETTE,
                    None,
                    None,
                    None,
                )
                .expect(&part.model);
                let mut own = sorted(mesh_extent(&mesh));
                if part.yaw % 2 == 1 {
                    own.swap(0, 2);
                }
                let boxed = sorted(extent(part.min, part.max));
                let stretch = [0, 1, 2].map(|i| boxed[i] / own[i].max(1e-6));
                let worst = stretch.iter().copied().fold(0.0f32, f32::max)
                    / stretch.iter().copied().fold(f32::INFINITY, f32::min);
                assert!(
                    worst <= MAX_STRETCH + 1e-3,
                    "{} part {}: stretch ratio {worst}",
                    composite.name,
                    part.model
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
        assert!(toml::from_str::<AssetsFile>(bad).is_err());
    }
}
