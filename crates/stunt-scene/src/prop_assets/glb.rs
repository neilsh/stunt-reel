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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prop_assets::Loader;
    use crate::prop_assets::rows::parse_pack;
    use crate::prop_assets::tests::load_glb_path;
    use stunt_core::contracts::{Activation, MODE_13H_PALETTE};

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
}
