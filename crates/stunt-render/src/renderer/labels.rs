//! The diagnostic look's label overlay: laid out and rasterised on the CPU each frame
//! (`crate::labels`), uploaded to a texture, and drawn over the scene by one pipeline.

use stunt_core::font::PFont;
use stunt_core::scene::ShapeNames;

use stunt_core::scene::FilmScene;

use super::{DEPTH_FORMAT, Look, MODE13H_HEIGHT, MODE13H_WIDTH, RenderOptions};
use crate::camera::CameraGpuResources;
use crate::labels::{Candidate, layout, rasterise};
use crate::pipeline::label_pipeline;

/// The label image's size: the Mode 13h raster.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the 320x200 Mode 13h constants fit u32"
)]
const IMAGE_SIZE: (u32, u32) = (MODE13H_WIDTH as u32, MODE13H_HEIGHT as u32);

/// Label format: raw RGBA, ink and shadow opaque, the rest transparent.
const LABEL_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// What a renderer draws labels with, from the scene's font and shape names.
pub(super) struct LabelPass {
    font: PFont,
    names: ShapeNames,
    /// Rows of the label image: the view's, in Mode 13h pixels.
    pub(super) rows: u32,
    texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
}

impl LabelPass {
    /// The pass for `scene` when `options` ask for labels in the diagnostic look and the scene
    /// has a font, its image `rows` Mode 13h rows tall (`crate::labels::view_rows`); else `None`,
    /// and nothing is built.
    pub(super) fn open(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        plane_format: Option<wgpu::TextureFormat>,
        camera_resources: &CameraGpuResources,
        scene: &FilmScene,
        options: RenderOptions,
        rows: u32,
    ) -> Option<Self> {
        if !options.labels || options.look != Look::Diagnostic {
            return None;
        }
        let font = scene.font()?.clone();
        Some(Self::new(
            rows,
            device,
            color_format,
            plane_format,
            camera_resources,
            font,
            scene.shape_names().clone(),
        ))
    }

    /// A pass drawing into targets of `color_format` and, for an offscreen page, `plane_format`.
    fn new(
        rows: u32,
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        plane_format: Option<wgpu::TextureFormat>,
        camera_resources: &CameraGpuResources,
        font: PFont,
        names: ShapeNames,
    ) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stunt_label_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_label_texture"),
            size: wgpu::Extent3d {
                width: IMAGE_SIZE.0,
                height: rows,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: LABEL_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_label_bind_group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(
                    &texture.create_view(&wgpu::TextureViewDescriptor::default()),
                ),
            }],
        });
        let pipeline = label_pipeline(
            device,
            color_format,
            plane_format,
            DEPTH_FORMAT,
            &camera_resources.bind_group_layout,
            &layout,
        );
        Self {
            font,
            names,
            rows,
            texture,
            bind_group,
            pipeline,
        }
    }

    /// Lays out the labels of `candidates` and uploads their image for the next draw.
    pub(super) fn upload(&self, queue: &wgpu::Queue, candidates: &[Candidate]) {
        let placed = layout(candidates, &self.font, &self.names, self.rows);
        let pixels = rasterise(&placed, &self.font, self.rows);
        queue.write_texture(
            self.texture.as_image_copy(),
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(IMAGE_SIZE.0 * 4),
                rows_per_image: Some(self.rows),
            },
            self.texture.size(),
        );
    }

    /// Draws the uploaded labels over the view the pass has just drawn into.
    pub(super) fn draw(&self, rpass: &mut wgpu::RenderPass<'_>, camera: &CameraGpuResources) {
        rpass.set_pipeline(&self.pipeline);
        rpass.set_bind_group(0, &camera.bind_group, &[]);
        rpass.set_bind_group(1, &self.bind_group, &[]);
        rpass.draw(0..3, 0..1);
    }
}
