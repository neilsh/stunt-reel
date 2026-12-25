//! The diagnostic look's label overlay: laid out and rasterised on the CPU each frame
//! (`crate::labels`), uploaded to a texture, and drawn over the scene by one pipeline.

use stunt_core::font::PFont;
use stunt_core::scene::ShapeNames;

use stunt_core::scene::FilmScene;

use super::{Look, RenderOptions, depth_format};
use crate::camera::CameraGpuResources;
use crate::labels::{Candidate, layout, rasterise};
use crate::pipeline::label_pipeline;

/// Label format: raw RGBA, ink and shadow opaque, the rest transparent.
const LABEL_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// What a renderer draws labels with, from the scene's font and shape names.
pub(super) struct LabelPass {
    font: PFont,
    names: ShapeNames,
    /// Columns of the label image: the view's, in Mode 13h pixels (`crate::labels::view_columns`).
    pub(super) columns: u32,
    /// Rows of the label image: the view's, in Mode 13h pixels.
    pub(super) rows: u32,
    layout: wgpu::BindGroupLayout,
    texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
}

impl LabelPass {
    /// The pass for `scene` when `options` ask for labels in the diagnostic look and the scene
    /// has a font, its image `[columns, rows]` Mode 13h pixels
    /// (`crate::labels::view_columns`, `crate::labels::view_rows`); else `None`, and nothing is
    /// built.
    pub(super) fn open(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        plane_format: Option<wgpu::TextureFormat>,
        camera_resources: &CameraGpuResources,
        scene: &FilmScene,
        options: RenderOptions,
        [columns, rows]: [u32; 2],
    ) -> Option<Self> {
        if !options.labels || options.look != Look::Diagnostic {
            return None;
        }
        let font = scene.font()?.clone();
        Some(Self::new(
            [columns, rows],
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
        [columns, rows]: [u32; 2],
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
        let (texture, bind_group) = image(device, &layout, columns, rows);
        let pipeline = label_pipeline(
            device,
            color_format,
            plane_format,
            // The pass exists in the diagnostic look alone ([`Self::open`]).
            depth_format(Look::Diagnostic),
            &camera_resources.bind_group_layout,
            &layout,
        );
        Self {
            font,
            names,
            columns,
            rows,
            layout,
            texture,
            bind_group,
            pipeline,
        }
    }

    /// Makes the label image `columns` wide, for a window whose width changed; a no-op at the
    /// width it has.
    pub(super) fn set_columns(&mut self, device: &wgpu::Device, columns: u32) {
        if columns != self.columns {
            (self.texture, self.bind_group) = image(device, &self.layout, columns, self.rows);
            self.columns = columns;
        }
    }

    /// Lays out the labels of `candidates` and uploads their image for the next draw.
    pub(super) fn upload(&self, queue: &wgpu::Queue, candidates: &[Candidate]) {
        let placed = layout(candidates, &self.font, &self.names, self.columns, self.rows);
        let pixels = rasterise(&placed, &self.font, self.columns, self.rows);
        queue.write_texture(
            self.texture.as_image_copy(),
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.columns.saturating_mul(4)),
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

/// The label image texture, `columns` x `rows`, and its bind group under `layout`.
fn image(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    columns: u32,
    rows: u32,
) -> (wgpu::Texture, wgpu::BindGroup) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("stunt_label_texture"),
        size: wgpu::Extent3d {
            width: columns,
            height: rows,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: LABEL_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("stunt_label_bind_group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(
                &texture.create_view(&wgpu::TextureViewDescriptor::default()),
            ),
        }],
    });
    (texture, bind_group)
}
