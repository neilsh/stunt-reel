use super::rows::EmissiveRow;
use super::snap::{SNAP_ENTRIES, nearest_index_in};
use crate::assets::OpenAssets;
use crate::glb_import::{Import, Texture};
use crate::{AssetError, LoadError};
use std::collections::HashMap;
use std::rc::Rc;
use stunt_core::contracts::EmissiveMaterial;
use stunt_core::island_palette::IslandPalette;
use stunt_core::world::OpenModelMesh;

/// What a row changes about the `.glb` it draws.
#[derive(Clone, Copy, Default)]
pub(super) struct GlbPaint<'a> {
    /// Multiplies the base colour.
    pub(super) tint: Option<[u8; 3]>,
    /// The pack key of the image drawn in place of every base-colour texture.
    pub(super) texture: Option<&'a str>,
    /// The materials that glow.
    pub(super) emissive: &'a [EmissiveRow],
}

/// A triangle's palette index and, when the mesh has them, its corners' own colours.
pub(super) type Paint = (u8, Option<[[u8; 3]; 3]>);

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
pub(super) fn sample_painted_face(image: &Texture, uv: [[f32; 2]; 3]) -> Option<[f32; 3]> {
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
pub(super) fn load_glb_cached(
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
