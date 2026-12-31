//! The offscreen colour and plane targets, their readback buffers and the per-page capture.

use std::collections::VecDeque;

use crate::pipeline::PLANE_FORMAT;

use super::post::{PostChain, PostTargets};
use super::readback::read_back;
use super::shadow::ShadowTarget;
use super::{
    COLOR_FORMAT, Look, Offscreen, Overlay, PageSink, PageSize, RenderError, RenderedPage,
    create_depth_view,
};

/// Bytes per texel of the colour target.
const COLOR_TEXEL_BYTES: u32 = 4;

/// Bytes per texel of the plane target: the layer and index word, then the shape word.
const PLANE_TEXEL_BYTES: u32 = 8;

/// Frames whose pages may be outstanding: one is read back while the next draws.
const FRAMES_IN_FLIGHT: usize = 2;

/// The offscreen colour and plane targets and their CPU readback buffers.
pub(super) struct OffscreenTarget {
    color_texture: wgpu::Texture,
    color_view: wgpu::TextureView,
    plane_texture: wgpu::Texture,
    plane_view: wgpu::TextureView,
    #[cfg(test)]
    pub(super) attach_plane: bool,
    depth_view: wgpu::TextureView,
    /// The modern post chain and the scene texture it reads, when the look asks for one.
    post: Option<(PostChain, PostTargets)>,
    /// A colour and a plane readback buffer per frame that may be in flight.
    readbacks: [Readback; FRAMES_IN_FLIGHT],
    /// The readback buffer the next submission fills.
    next_readback: usize,
    /// Submitted frames whose pages have not reached the sink, oldest first. The submission
    /// that fills the last slot drains the oldest before returning, so one slot is always free
    /// between calls.
    in_flight: VecDeque<InFlight>,
    pub(super) size: PageSize,
    padded_row_bytes: u32,
    plane_padded_row_bytes: u32,
    pub(super) viewport_rows: Option<u32>,
    /// [`Offscreen::frame`].
    pub(super) frame: [u32; 4],
    /// [`Offscreen::widening`].
    pub(super) widen: f32,
    sink: Box<dyn PageSink>,
}

/// The colour and plane readback buffers one submission copies its page into.
struct Readback {
    color: wgpu::Buffer,
    plane: wgpu::Buffer,
}

/// A submitted frame whose page is not read back yet.
struct InFlight {
    /// Index into `OffscreenTarget::readbacks` holding this frame's copy.
    readback: usize,
    /// The submission that wrote the copy; the readback waits for this one only, so a later
    /// frame's submission keeps running while this page is mapped; `None` (no index from the
    /// backend) waits for every submission.
    submission: Option<wgpu::SubmissionIndex>,
    /// What the frame paints over its page, owned because the frame is gone by readback.
    overlay: Option<Overlay>,
}

impl OffscreenTarget {
    pub(super) fn new(
        device: &wgpu::Device,
        target: Offscreen,
        sink: Box<dyn PageSink>,
        post: Option<PostChain>,
        look: Look,
    ) -> Self {
        let size = target.size;
        let extent = wgpu::Extent3d {
            width: size.width,
            height: size.height,
            depth_or_array_layers: 1,
        };
        let color_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_renderer_color_target"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: COLOR_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let color_view = color_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let plane_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_renderer_plane_target"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: PLANE_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let plane_view = plane_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let depth_view = create_depth_view(device, look, size.width, size.height);

        // Texture-to-buffer copies need a 256-byte row pitch; 320 * 4 = 1280 and 320 * 8 = 2560
        // already are one.
        let padded = |texel_bytes: u32| {
            let row = u64::from(size.width).saturating_mul(u64::from(texel_bytes));
            let padded = row.next_multiple_of(u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
            u32::try_from(padded).unwrap_or(u32::MAX)
        };
        let padded_row_bytes = padded(COLOR_TEXEL_BYTES);
        let plane_padded_row_bytes = padded(PLANE_TEXEL_BYTES);
        let buffer_size = u64::from(padded_row_bytes).saturating_mul(u64::from(size.height));
        let plane_buffer_size =
            u64::from(plane_padded_row_bytes).saturating_mul(u64::from(size.height));
        let readback_usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
        let readbacks = std::array::from_fn(|_| Readback {
            color: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("stunt_renderer_readback_buffer"),
                size: buffer_size,
                usage: readback_usage,
                mapped_at_creation: false,
            }),
            plane: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("stunt_renderer_plane_readback_buffer"),
                size: plane_buffer_size,
                usage: readback_usage,
                mapped_at_creation: false,
            }),
        });

        let frame = target.frame();
        let post = post.map(|chain| {
            let targets = chain.targets(
                device,
                size.width,
                size.height,
                view_pixels(frame, target.viewport_rows),
                &depth_view,
            );
            (chain, targets)
        });

        Self {
            color_texture,
            color_view,
            plane_texture,
            plane_view,
            #[cfg(test)]
            attach_plane: true,
            depth_view,
            post,
            readbacks,
            next_readback: 0,
            in_flight: VecDeque::new(),
            size,
            padded_row_bytes,
            plane_padded_row_bytes,
            viewport_rows: target.viewport_rows,
            frame,
            widen: target.widening(),
            sink,
        }
    }

    /// The rectangle the scene is drawn into, `[x, y, width, height]` in target pixels: the
    /// frame, or its top `viewport_rows` rows when set. The viewport is set to it, and the modern
    /// vignette centres on it (`CameraGpuResources::upload_view`).
    pub(super) fn view_rect(&self) -> [f32; 4] {
        view_pixels(self.frame, self.viewport_rows).map(|v| v as f32)
    }

    /// On `encoder`, which may already hold the frame's sun map and occlusion passes: clears both
    /// targets, runs the draw inside the pass (into the post chain's scene texture
    /// when there is one, which then writes the colour target), then `after` on the same encoder
    /// (for passes over the main pass's colour and depth, before the post chain reads it),
    /// copies the page into a readback buffer and submits it, then retires the oldest page once
    /// two frames are in flight, so at most one
    /// stays queued between calls.
    #[expect(
        clippy::too_many_arguments,
        reason = "the pass's draw and the passes after it are separate hooks"
    )]
    pub(super) fn submit(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mut encoder: wgpu::CommandEncoder,
        clear_color: wgpu::Color,
        clear_palette_index: u8,
        draw: impl FnOnce(&mut wgpu::RenderPass<'_>),
        after: impl FnOnce(&mut wgpu::CommandEncoder, &ShadowTarget<'_>),
        overlay: Option<Overlay>,
    ) -> Result<(), RenderError> {
        let readback = self.next_readback;
        self.next_readback = readback.saturating_add(1) % FRAMES_IN_FLIGHT;

        let chain = self.post.as_ref();
        let scene_view = chain.map_or(&self.color_view, |(_, targets)| &targets.scene_view);
        {
            let attachments = [
                Some(wgpu::RenderPassColorAttachment {
                    view: scene_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                }),
                Some(wgpu::RenderPassColorAttachment {
                    view: &self.plane_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: f64::from(clear_palette_index),
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                }),
            ];
            let color_attachments = attachments.as_slice();
            #[cfg(test)]
            let color_attachments = if self.attach_plane {
                color_attachments
            } else {
                color_attachments.split_at(1).0
            };
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("stunt_renderer_render_pass"),
                color_attachments,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(super::DEPTH_CLEAR),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            let [x, y, width, height] = self.view_rect();
            rpass.set_viewport(x, y, width, height, 0.0, 1.0);
            draw(&mut rpass);
        }
        let view = view_pixels(self.frame, self.viewport_rows);
        after(
            &mut encoder,
            &ShadowTarget {
                color: scene_view,
                depth: &self.depth_view,
                size: (self.size.width, self.size.height),
                viewport: self.view_rect(),
                scissor: view,
                ink_mask: chain.and_then(|(_, targets)| targets.ink_mask.as_ref()),
            },
        );
        if let Some((chain, targets)) = chain {
            // Outside the view the scene pass left the clear colour, and so does this pass.
            chain.encode(&mut encoder, targets, &self.color_view, view, clear_color);
        }

        let extent = wgpu::Extent3d {
            width: self.size.width,
            height: self.size.height,
            depth_or_array_layers: 1,
        };
        #[expect(
            clippy::indexing_slicing,
            reason = "readback counts from zero to FRAMES_IN_FLIGHT in steps of one"
        )]
        let buffers = &self.readbacks[readback];
        for (texture, buffer, padded_row_bytes) in [
            (&self.color_texture, &buffers.color, self.padded_row_bytes),
            (
                &self.plane_texture,
                &buffers.plane,
                self.plane_padded_row_bytes,
            ),
        ] {
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(padded_row_bytes),
                        rows_per_image: Some(self.size.height),
                    },
                },
                extent,
            );
        }

        let submission = queue.submit(Some(encoder.finish()));
        self.in_flight.push_back(InFlight {
            readback,
            submission,
            overlay,
        });
        if self.in_flight.len() == FRAMES_IN_FLIGHT {
            self.read_back_oldest(device)?;
        }
        Ok(())
    }

    /// Reads back every submitted frame, handing each page to the sink in submission order.
    pub(super) fn finish(&mut self, device: &wgpu::Device) -> Result<(), RenderError> {
        while !self.in_flight.is_empty() {
            self.read_back_oldest(device)?;
        }
        Ok(())
    }

    /// Maps the oldest submitted frame's buffers, builds its page and offers it to the sink once.
    fn read_back_oldest(&mut self, device: &wgpu::Device) -> Result<(), RenderError> {
        let Some(frame) = self.in_flight.pop_front() else {
            return Ok(());
        };
        #[expect(
            clippy::indexing_slicing,
            reason = "the recorded slot was below FRAMES_IN_FLIGHT when it was filled"
        )]
        let readback = &self.readbacks[frame.readback];
        let rgba = read_back(
            device,
            &readback.color,
            self.size.width,
            COLOR_TEXEL_BYTES,
            self.padded_row_bytes,
            frame.submission.as_ref(),
        )?;
        let words: Vec<u32> = read_back(
            device,
            &readback.plane,
            self.size.width,
            PLANE_TEXEL_BYTES,
            self.plane_padded_row_bytes,
            frame.submission.as_ref(),
        )?
        .as_chunks::<4>()
        .0
        .iter()
        .map(|word| u32::from_le_bytes(*word))
        .collect();
        // Each texel is two words: the layer and index word, then the shape word.
        let (plane, shapes): (Vec<u32>, Vec<u32>) = words
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[plane, shape]| (plane, shape))
            .unzip();

        let mut page = RenderedPage::new(self.size, rgba, &plane, &shapes)?;
        if let Some(overlay) = frame.overlay {
            overlay(&mut page);
        }
        self.sink.accept(page)?;
        Ok(())
    }
}

/// The view rectangle `[x, y, width, height]` in pixels: `frame`, or its top `viewport_rows`
/// rows when set.
fn view_pixels(frame: [u32; 4], viewport_rows: Option<u32>) -> [u32; 4] {
    let [x, y, width, height] = frame;
    let rows = viewport_rows.map_or(height, |rows| rows.min(height));
    [x, y, width, rows]
}
