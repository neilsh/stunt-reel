//! Fits third-party model packs (`assets/packs/`) to open-model props by `data/open/prop_assets.toml`:
//! each model becomes a [`OpenModelMesh`] with one palette index per triangle (`[I3]`).

use crate::assets::OpenAssets;
use crate::glb_import::Texture;

use serde::Deserialize;
#[cfg(test)]
use stunt_core::contracts::MODE_13H_PALETTE;
use stunt_core::island_palette::{IslandPalette, oklab};
use stunt_core::world::{District, IslandFeatures, OpenModelMesh, PropOpenModel, RoadKit, Scatter};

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
fn letter_tokens(
    assets: &OpenAssets<'_>,
) -> Result<std::collections::HashMap<u16, String>, String> {
    let mut files = assets.list(&assets.open_key("props/"))?;
    files.push(assets.open_key("props.toml"));
    let mut tokens = std::collections::HashMap::new();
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
    #[serde(default)]
    class: Option<String>,
    models: Vec<String>,
    #[serde(default)]
    yaw: u8,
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

/// Rejects a row whose `dress` and `look` fields do not describe a dress model.
fn check_rows(file: &AssetsFile) -> Result<(), String> {
    for row in &file.asset {
        if row.dress {
            if row.class.is_some() {
                return Err("a dress row needs an id".to_owned());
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
        .find(|r| !r.dress && r.id == Some(p.id))
        .or_else(|| {
            file.asset
                .iter()
                .find(|r| !r.dress && r.id.is_none() && r.class.as_deref() == Some(class.as_str()))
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
pub(crate) fn apply_prop_assets(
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
    let mut cache: std::collections::HashMap<MeshKey, OpenModelMesh> =
        std::collections::HashMap::new();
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
        let mut load = |row: &AssetRow| -> Result<Option<OpenModelMesh>, String> {
            let Some(model) = row.models.get(usize::from(id) % row.models.len().max(1)) else {
                return Ok(None);
            };
            let key = (model.clone(), row.yaw, row.tint, row.texture.clone());
            if let Some(m) = cache.get(&key) {
                return Ok(Some(m.clone()));
            }
            let texture = row.texture.as_ref().map(|t| assets.pack_key(t));
            let mut m = load_glb(
                assets,
                &assets.pack_key(model),
                snap,
                island,
                row.tint,
                texture.as_deref(),
            )?;
            m.yaw_quarters = row.yaw % 4;
            cache.insert(key, m.clone());
            Ok(Some(m))
        };
        if let Some(row) = pick_row(&file, p)
            && let Some(mesh) = load(row)?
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
            p.dressing = load(row)?;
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

/// A triangle's palette index and, when the mesh has them, its corners' own colours.
type Paint = (u8, Option<[[u8; 3]; 3]>);

/// A Kenney road tile's asphalt height; its kerbs and sidewalks rise above it.
const ASPHALT_Y: f32 = 0.01;

/// `mesh` with its kerbs and sidewalks lowered to the asphalt and painted as it, so the road
/// runs the tile's full width with no kerb (Neil, #1880): the asphalt's colour is the commonest
/// among the triangles lying flat at [`ASPHALT_Y`].
fn pave_kerbs(mut mesh: OpenModelMesh) -> OpenModelMesh {
    let flat = |t: &[[f32; 3]; 3]| t.iter().all(|c| (c[1] - ASPHALT_Y).abs() < 1e-4);
    let mut counts: std::collections::HashMap<Paint, usize> = std::collections::HashMap::new();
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
pub(crate) fn nearest_index_from(rgb: [f32; 3], palette: &[(u8, u8, u8); 256], first: usize) -> u8 {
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
    memo: std::collections::HashMap<([u32; 3], usize, usize), u8>,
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
            memo: std::collections::HashMap::new(),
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
                    let (cr, cg, cb) = island.map_or((cr, cg, cb), |p| p.recolour((cr, cg, cb)));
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
                    let (r, g, b) = island.map_or((r, g, b), |p| p.recolour((r, g, b)));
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
        let source = crate::assets::DirSource::new("/");
        let assets = OpenAssets {
            source: &source,
            open: String::new(),
            packs: String::new(),
        };
        let key = |p: &std::path::Path| {
            let p = std::path::absolute(p).expect("absolute");
            p.to_string_lossy().trim_start_matches('/').to_owned()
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
            let mesh = load_glb_path(
                &root.join("assets/packs").join(model),
                &MODE_13H_PALETTE,
                None,
                None,
                None,
            )
            .expect(model);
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
                crate::island_features::read_island_features(&root.join("data/open/features.toml"))
                    .expect("features");
            let mut props = [block()];
            let glyph = format!(
                "assets/packs/quantico-letters/Models/{}",
                letter_file("excl")
            );
            let source: stunt_scene::MemSource = [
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

    /// A class row nothing takes is dead weight that misleads a reader (#1956).
    #[test]
    fn every_class_row_matches_a_committed_prop() {
        let root = crate::test_support::workspace_root();
        let text = std::fs::read_to_string(root.join("data/open/prop_assets.toml"))
            .expect("mapping reads");
        let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
        let props =
            crate::island_features::read_props(&root.join("data/open")).expect("props read");
        for row in file.asset.iter().filter(|r| r.id.is_none()) {
            assert!(
                props
                    .iter()
                    .any(|p| pick_row(&file, p).is_some_and(|hit| std::ptr::eq(hit, row))),
                "class row {:?} matches no prop",
                row.class
            );
        }
    }

    #[test]
    fn every_id_mapping_stretches_its_model_within_the_guard() {
        let root = crate::test_support::workspace_root();
        let text = std::fs::read_to_string(root.join("data/open/prop_assets.toml"))
            .expect("mapping reads");
        let file: AssetsFile = toml::from_str(&text).expect("mapping parses");
        let props =
            crate::island_features::read_props(&root.join("data/open")).expect("props read");
        let sorted = |d: [f32; 3]| [d[0].max(d[2]), d[1], d[0].min(d[2])];
        let mut checked = 0;
        for row in &file.asset {
            if row.dress {
                continue;
            }
            let Some(id) = row.id else { continue };
            let Some(prop) = props.iter().find(|p| p.id == id) else {
                continue;
            };
            let boxed = sorted([0, 1, 2].map(|i| prop.max[i] - prop.min[i]));
            let texture = row
                .texture
                .as_ref()
                .map(|t| root.join("assets/packs").join(t));
            for model in &row.models {
                let mesh = load_glb_path(
                    &root.join("assets/packs").join(model),
                    &MODE_13H_PALETTE,
                    None,
                    None,
                    texture.as_deref(),
                )
                .expect(model);
                let mut lo = [f32::INFINITY; 3];
                let mut hi = [f32::NEG_INFINITY; 3];
                for corner in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
                    for i in 0..3 {
                        lo[i] = lo[i].min(corner[i]);
                        hi[i] = hi[i].max(corner[i]);
                    }
                }
                let own = sorted([0, 1, 2].map(|i| hi[i] - lo[i]));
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
        assert!(checked >= 29, "only {checked} id mappings checked");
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
