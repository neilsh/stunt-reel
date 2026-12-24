//! The modern look's sprite atlas (#1697): every `OP_ANIMATE` cel of a scene that fits the
//! device's texture limit, packed once into one `R8Uint` texture of palette indices
//! (0 transparent), with each cel's rectangle in a storage table, bound at `@group(3)` of the
//! modern sprite pipelines
//! ([`crate::pipeline::SpritePipelines`]). A sprite's draw names its cel by its slot in the
//! table ([`crate::pipeline::ModelUniform::cel`]) and draws [`quad_ir`]'s one quad.
//!
//! The parity and diagnostic looks keep `sprite_ir`'s run quads and never build an atlas.

use std::collections::HashMap;

use glam::Mat4;
use stunt_core::contracts::{
    NodeKind, SodModelIr, SodVertex, VERTEX_FLAG_PRESHADED, VisibilityCondition,
};
use stunt_core::sprite::SpriteImage;

/// The atlas's width in texels; cels are packed in shelves no wider, and one wider is given a
/// shelf of its own. 2048 is `downlevel_defaults`' 2D texture limit.
const ATLAS_WIDTH: u32 = 2048;

/// Where each cel lies in the atlas: its slot by image id, and its rectangle `[x, y, width,
/// height]` by slot.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct AtlasLayout {
    pub(crate) slots: HashMap<u16, u32>,
    pub(crate) rects: Vec<[u32; 4]>,
    /// The atlas's size in texels, at least 1 by 1.
    pub(crate) size: [u32; 2],
}

impl AtlasLayout {
    /// Shelf-packs `images`, in ascending image id so a scene packs the same every time,
    /// into at most `limit` by `limit` texels. A cel that does not fit is left out.
    pub(crate) fn pack<'a>(
        images: impl Iterator<Item = (u16, &'a SpriteImage)>,
        limit: u32,
    ) -> Self {
        let mut sorted: Vec<_> = images.collect();
        sorted.sort_by_key(|&(id, _)| id);
        let mut layout = Self::default();
        let (mut x, mut y, mut shelf, mut width) = (0u32, 0u32, 0u32, 1u32);
        let mut slot = 0u32;
        for (id, image) in sorted {
            let (w, h) = (u32::from(image.width), u32::from(image.height));
            if w > limit || h > limit {
                continue;
            }
            if x > 0 && x.saturating_add(w) > ATLAS_WIDTH {
                y = y.saturating_add(shelf);
                (x, shelf) = (0, 0);
            }
            if y.saturating_add(h) > limit {
                continue;
            }
            layout.slots.insert(id, slot);
            slot = slot.saturating_add(1);
            layout.rects.push([x, y, w, h]);
            x = x.saturating_add(w);
            shelf = shelf.max(h);
            width = width.max(x);
        }
        layout.size = [width, y.saturating_add(shelf).max(1)];
        layout
    }

    /// The atlas's texels, row-major, each cel's pixels at its rectangle and 0 elsewhere.
    pub(crate) fn texels<'a>(
        &self,
        images: impl Iterator<Item = (u16, &'a SpriteImage)>,
    ) -> Vec<u8> {
        let [width, height] = self.size;
        let Some(len) = (width as usize).checked_mul(height as usize) else {
            return Vec::new();
        };
        let mut texels = vec![0u8; len];
        for (id, image) in images {
            let Some(&[x, y, w, _]) = self
                .slots
                .get(&id)
                .and_then(|&slot| self.rects.get(slot as usize))
            else {
                continue;
            };
            for (row, pixels) in (0u32..).zip(image.pixels.chunks_exact(w as usize)) {
                let Some(start) = u64::from(y)
                    .checked_add(u64::from(row))
                    .and_then(|at| at.checked_mul(u64::from(width)))
                    .and_then(|at| at.checked_add(u64::from(x)))
                    .and_then(|at| usize::try_from(at).ok())
                else {
                    continue;
                };
                let Some(end) = start.checked_add(pixels.len()) else {
                    continue;
                };
                if let Some(dest) = texels.get_mut(start..end) {
                    dest.copy_from_slice(pixels);
                }
            }
        }
        texels
    }
}

/// A scene's atlas on the device and the `@group(3)` bind group that reads it.
#[derive(Debug)]
pub(crate) struct SpriteAtlas {
    slots: HashMap<u16, u32>,
    pub(crate) bind_group: wgpu::BindGroup,
}

impl SpriteAtlas {
    /// Uploads `images` once, bound through `layout` ([`crate::pipeline::SpritePipelines::layout`]).
    pub(crate) fn new<'a>(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        images: impl Iterator<Item = (u16, &'a SpriteImage)>,
    ) -> Self {
        use wgpu::util::DeviceExt as _;
        let images: Vec<_> = images.collect();
        let limit = device.limits().max_texture_dimension_2d;
        let packed = AtlasLayout::pack(images.iter().copied(), limit);
        let [width, height] = packed.size;
        let texture = device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("stunt_modern_sprite_atlas"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Uint,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &packed.texels(images.into_iter()),
        );
        let rects = if packed.rects.is_empty() {
            vec![[0u32; 4]]
        } else {
            packed.rects.clone()
        };
        let table = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("stunt_modern_sprite_cels"),
            contents: bytemuck::cast_slice(&rects),
            usage: wgpu::BufferUsages::STORAGE,
        });
        // `vs_modern` reads `gouraud_corners` at binding 0; no vertex of the quad names one.
        let corner = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("stunt_modern_sprite_no_corner"),
            contents: bytemuck::cast_slice(&[crate::gouraud::GpuCorner::default()]),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_modern_sprite_group"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: corner.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: table.as_entire_binding(),
                },
            ],
        });
        Self {
            slots: packed.slots,
            bind_group,
        }
    }

    /// The slot of image `image_id`'s cel, `None` for an image the atlas does not hold.
    pub(crate) fn slot(&self, image_id: u16) -> Option<u32> {
        self.slots.get(&image_id).copied()
    }
}

/// The unit square of a modern sprite, `x` right and `y` up from `-0.5` to `0.5` in the `z = 0`
/// plane, as one clockwise quad seen from `+z` (as `sprite_ir`'s runs), pre-shaded so no light
/// touches it; `vs_modern_sprite` derives the cel coordinate from its position.
pub(crate) fn quad_ir() -> SodModelIr {
    let mut ir = SodModelIr::new("SPRITE");
    for [x, y] in [[-0.5, -0.5], [-0.5, 0.5], [0.5, 0.5], [0.5, -0.5]] {
        ir.vertices.push(SodVertex {
            position: [x, y, 0.0],
            normal: [0.0, 0.0, 1.0],
            palette_index: 0,
            flags: VERTEX_FLAG_PRESHADED,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        });
    }
    ir.indices.extend([0, 1, 2, 0, 2, 3]);
    let root = ir.allocate_node(
        "SPRITE",
        None,
        Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    ir.allocate_node(
        "CEL",
        Some(root),
        Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 4,
            index_offset: 0,
            index_count: 6,
            is_decal: false,
        },
    );
    ir
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(width: u16, height: u16, fill: u8) -> SpriteImage {
        SpriteImage {
            width,
            height,
            pixels: vec![fill; usize::from(width) * usize::from(height)],
        }
    }

    #[test]
    fn cels_pack_by_id_into_shelves_and_keep_their_pixels() {
        let wide = image(2000, 2, 9);
        let small = image(3, 4, 7);
        let next = image(100, 1, 5);
        let images = [(0x10Bu16, &next), (0x105, &wide), (0x107, &small)];
        let layout = AtlasLayout::pack(images.iter().copied(), 2048);
        assert_eq!(layout.slots[&0x105], 0);
        assert_eq!(layout.slots[&0x107], 1);
        assert_eq!(
            layout.rects,
            [[0, 0, 2000, 2], [2000, 0, 3, 4], [0, 4, 100, 1]]
        );
        assert_eq!(layout.size, [2003, 5]);
        let texels = layout.texels(images.iter().copied());
        let at = |x: u32, y: u32| texels[(y * 2003 + x) as usize];
        assert_eq!(
            (at(0, 0), at(1999, 1), at(2000, 3), at(99, 4), at(100, 4)),
            (9, 9, 7, 5, 0)
        );
        assert_eq!(at(2000, 4), 0);
    }

    #[test]
    fn no_cel_packs_a_one_texel_atlas() {
        let layout = AtlasLayout::pack(std::iter::empty(), 2048);
        assert_eq!(layout.size, [1, 1]);
        assert!(layout.rects.is_empty());
    }

    #[test]
    fn a_cel_past_the_limit_is_left_out() {
        let (wide, tall, fits) = (image(2049, 1, 1), image(2048, 2047, 2), image(3, 1, 3));
        let images = [(1u16, &wide), (2, &tall), (3, &tall), (4, &fits)];
        let layout = AtlasLayout::pack(images.iter().copied(), 2048);
        // The second tall cel would start below the atlas; the small one then fits under the first.
        assert_eq!(layout.slots, HashMap::from([(2, 0), (4, 1)]));
        assert_eq!(layout.rects, [[0, 0, 2048, 2047], [0, 2047, 3, 1]]);
    }
}
