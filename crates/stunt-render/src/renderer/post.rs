//! The modern look's post chain: one full-screen pass from the scene colour into the destination.
//!
//! Built only when the modern look asks for a post effect, so every other page takes no extra
//! pass. The scene pass draws into [`PostTargets`]' scene texture instead of the destination;
//! [`PostChain::encode`] then writes the destination from it. The plane attachment is never read
//! or written here, so the layer, index and shape planes are untouched.
//!
//! Effects: FXAA (`ModernEffects::antialias`), FXAA 3.11 quality preset 12 at its published
//! defaults (edge threshold 0.166, minimum 0.0833, sub-pixel 0.75), over Rec. 709 luma of the
//! finished colour (`shaders/post.wgsl`).

use wgpu::util::DeviceExt as _;

use super::{Look, RenderOptions};

/// The post pass's uniform: the texture's texel size, the view rectangle and the effect flags.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct PostUniform {
    /// `1 / width`, `1 / height`, `width`, `height` of the scene texture.
    texel: [f32; 4],
    /// `[x, y, width, height]` of the view rectangle in pixels.
    view: [f32; 4],
    /// x: FXAA on (1.0) or off (0.0).
    flags: [f32; 4],
}

/// The post pipeline and what each destination's [`PostTargets`] bind to it.
pub(super) struct PostChain {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    antialias: bool,
}

/// One destination's scene texture, the size of its page or window, and its bind group.
pub(super) struct PostTargets {
    /// Where the scene pass draws its colour when a chain is built.
    pub(super) scene_view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

impl PostChain {
    /// The chain for a destination of colour `format` when `options` ask the modern look for a
    /// post effect; else `None`, and nothing is built.
    pub(super) fn open(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        options: RenderOptions,
    ) -> Option<Self> {
        if options.look != Look::Modern || !options.effects.antialias {
            return None;
        }
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stunt_post_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("stunt_post_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        let pipeline = crate::pipeline::post_pipeline(device, format, &layout);
        Some(Self {
            pipeline,
            layout,
            sampler,
            format,
            antialias: options.effects.antialias,
        })
    }

    /// A destination's targets: a `width` x `height` scene texture whose view rectangle
    /// `view` (`[x, y, width, height]` in pixels) the pass reads.
    pub(super) fn targets(
        &self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
        view: [u32; 4],
    ) -> PostTargets {
        let (width, height) = (width.max(1), height.max(1));
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_post_scene_texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let scene_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let [x, y, w, h] = view.map(|v| v as f32);
        let uniform = PostUniform {
            texel: [
                1.0 / width as f32,
                1.0 / height as f32,
                width as f32,
                height as f32,
            ],
            view: [x, y, w.max(1.0), h.max(1.0)],
            flags: [f32::from(u8::from(self.antialias)), 0.0, 0.0, 0.0],
        };
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("stunt_post_uniform"),
            contents: bytemuck::bytes_of(&uniform),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_post_bind_group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&scene_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: buffer.as_entire_binding(),
                },
            ],
        });
        PostTargets {
            scene_view,
            bind_group,
        }
    }

    /// Writes `dst` from `targets`' scene texture: cleared to `clear`, then the view rectangle
    /// `view` (`[x, y, width, height]` in pixels) drawn through the chain's effects.
    pub(super) fn encode(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        targets: &PostTargets,
        dst: &wgpu::TextureView,
        view: [u32; 4],
        clear: wgpu::Color,
    ) {
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stunt_post_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: dst,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let [x, y, width, height] = view;
        if width == 0 || height == 0 {
            return;
        }
        rpass.set_scissor_rect(x, y, width, height);
        rpass.set_pipeline(&self.pipeline);
        rpass.set_bind_group(0, &targets.bind_group, &[]);
        rpass.draw(0..3, 0..1);
    }
}
