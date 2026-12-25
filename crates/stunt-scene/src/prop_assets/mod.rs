//! Fits third-party model packs (`assets/packs/`) to open-model props.
//!
//! Each prop's model comes from the shape packs of a [`PackOrder`] (ADR 0069,
//! [`crate::packs`]), and `data/open/prop_assets.toml` adds city districts, road pieces,
//! letter glyphs and the models dressing a prop's own.
//! Each model becomes a [`OpenModelMesh`] with one palette index per triangle (`[I3]`).

mod budgets;
mod compose;
mod glb;
mod rows;
mod sizes;
mod snap;

use self::compose::{MAX_LOTS, compose_masses, compose_placements, pave_kerbs};
use self::glb::{GlbPaint, ImageCache, load_glb_cached};
use self::rows::{
    AssetsFile, COMPOSITE_PREFIX, CompositeRow, EmissiveRow, check_feature_rows, letter_file,
    letter_tokens, pick_dress_row, pick_scatter_row,
};
use self::snap::snap_recipe_mesh;
use crate::LoadError;
use crate::assets::OpenAssets;
use crate::packs::{GENERATED, PackOrder, Resolved, read_packs, resolve};
use crate::provenance::{Origin, PropSources, RowRef};
use std::collections::HashMap;
use stunt_core::island_palette::IslandPalette;
use stunt_core::world::{
    District, IslandFeatures, OpenModelMesh, PropOpenModel, RoadKit, Scatter, generator_mesh,
};

pub use budgets::far_placements;
pub(crate) use budgets::shape_budgets;
#[cfg(test)]
pub(crate) use glb::load_glb;
pub(crate) use rows::{AssetRow, PackFile, RecipeRow, parse_pack, parse_pack_dir};
pub use sizes::{RowSize, draft_off_sizes, row_sizes};
pub use snap::{SNAP_ENTRIES, nearest_index, nearest_index_from};
#[cfg(test)]
pub(crate) use snap::{snap_distance, snap_index};

/// A composed model by the pack whose composites it may name, its `composite:` name, yaw, tint
/// and texture.
type CompositeKey = (String, String, u8, Option<[u8; 3]>, Option<String>);

/// A decoded model file by its path, tint, texture and glowing materials: yaw only marks the
/// finished mesh.
type DecodeKey = (String, Option<[u8; 3]>, Option<String>, Vec<EmissiveRow>);

/// Loads models from `assets/packs/`, each file decoded once per [`DecodeKey`], snapped to
/// `snap` and recoloured to `island`.
pub(super) struct Loader<'a, 's> {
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
            if p.dressing.as_ref().is_some_and(|m| m.decals > 0) {
                return Err(LoadError::message(format!(
                    "{}: prop {:#06X} has a dress model with decals, which dressing would drop",
                    mapping, p.id
                )));
            }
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
    let site = recipe_site(row, p, budget)?;
    let mesh = stunt_gen::build_row(&row.recipe, toml::Value::Table(row.params.clone()), &site)
        .map_err(|e| LoadError::at(format!("recipe row {:#06X}", row.id), e))?;
    Ok(snap_recipe_mesh(mesh, row.yaw, snap, island))
}

/// Where `row`'s model is built: `p`'s box, the row's seed and `budget`.
///
/// # Errors
/// A box with a side that is not finite or not above zero, but for a flat prop's height.
fn recipe_site(
    row: &RecipeRow,
    p: &PropOpenModel,
    budget: u32,
) -> Result<stunt_gen::Site, LoadError> {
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
    Ok(stunt_gen::Site {
        size,
        seed: row.seed.unwrap_or_else(|| u32::from(p.id)),
        budget,
    })
}

#[cfg(test)]
mod tests;
