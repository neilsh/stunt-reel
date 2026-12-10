//! The window's credits: a 320x200 RGBA texture drawn over the frame where `paint_credits`
//! paints a page.

use stunt_core::credits::CreditLines;
use stunt_core::font::PFont;

use super::credits::credits_rgba;
use super::{MODE13H_HEIGHT, MODE13H_WIDTH};

/// The credits texture's extent: the Mode 13h raster.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the 320x200 Mode 13h constants"
)]
const EXTENT: wgpu::Extent3d = wgpu::Extent3d {
    width: MODE13H_WIDTH as u32,
    height: MODE13H_HEIGHT as u32,
    depth_or_array_layers: 1,
};

/// The window's credits overlay: the texture `credits_rgba` fills and the pass drawing its ink.
pub(super) struct CreditsOverlay {
    pipeline: wgpu::RenderPipeline,
    texture: wgpu::Texture,
    rect_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// The lines and palette the texture holds; `None` before the first upload.
    #[expect(
        clippy::type_complexity,
        reason = "the credits texture's lines and their 256 palette colours"
    )]
    shown: Option<(CreditLines, [(u8, u8, u8); 256])>,
}

impl CreditsOverlay {
    /// The overlay and its 320x200 texture, for a window of `color_format`.
    pub(super) fn new(device: &wgpu::Device, color_format: wgpu::TextureFormat) -> Self {
        let (pipeline, layout) = crate::pipeline::credits_overlay_pipeline(device, color_format);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_credits_overlay_texture"),
            size: EXTENT,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let rect_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_credits_overlay_rect"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_credits_overlay_bind_group"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: rect_buffer.as_entire_binding(),
                },
            ],
        });
        Self {
            pipeline,
            texture,
            rect_buffer,
            bind_group,
            shown: None,
        }
    }

    /// Uploads `lines` in `palette`'s colours unless the texture already holds them.
    pub(super) fn update(
        &mut self,
        queue: &wgpu::Queue,
        font: &PFont,
        lines: &CreditLines,
        palette: &[(u8, u8, u8); 256],
    ) {
        if self
            .shown
            .as_ref()
            .is_some_and(|(shown, colours)| shown == lines && colours == palette)
        {
            return;
        }
        let rgba = credits_rgba(font, lines, palette);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(EXTENT.width * 4),
                rows_per_image: Some(EXTENT.height),
            },
            EXTENT,
        );
        self.shown = Some((lines.clone(), *palette));
    }

    /// Draws the texture's ink over `view` in `rect` (`[x, y, width, height]` window pixels,
    /// inside `view`).
    pub(super) fn encode(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        rect: [u32; 4],
    ) {
        let [x, y, width, height] = rect;
        if width == 0 || height == 0 {
            return;
        }
        queue.write_buffer(&self.rect_buffer, 0, bytemuck::cast_slice(&rect));
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stunt_credits_overlay_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rpass.set_scissor_rect(x, y, width, height);
        rpass.set_pipeline(&self.pipeline);
        rpass.set_bind_group(0, &self.bind_group, &[]);
        rpass.draw(0..3, 0..1);
    }
}
