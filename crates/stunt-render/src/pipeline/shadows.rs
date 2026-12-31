//! The modern look's soft shadow passes (`renderer/shadow.rs`).

use super::{create_pipeline, fragment_state, gouraud_corner_entry, primitive_state, vertex_state};

/// Format of the modern look's shadow mask: red the share of a full shadow showing at each pixel,
/// blue that share of the shadow's whole footprint, hidden or not, green 1 on a caster's pixels,
/// and alpha 1 over a blackout draw that a lamp must leave unlit.
pub(crate) const SHADOW_MASK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Size of the shadow box buffer (`shadow_box` in `mode13h.wgsl`): four `u32`s.
pub(crate) const SHADOW_BOX_SIZE: Option<wgpu::BufferSize> = wgpu::BufferSize::new(16);

/// The modern look's soft shadow (`renderer/shadow.rs`): a mask pass after the main pass, then a
/// composite that darkens the colour under the softened mask.
#[derive(Debug)]
pub(crate) struct ShadowPipelines {
    /// The shadow polygons into the mask's red, with [`RenderPipelines::shadow_pipeline`](super::RenderPipelines::shadow_pipeline)'s
    /// vertex stage, depth state and culling, so they cover what they covered in the main pass.
    pub(crate) mask: wgpu::RenderPipeline,
    /// The blackout shadow polygons into the mask's alpha, at the depth used by their colour.
    pub(crate) blackout: wgpu::RenderPipeline,
    /// [`Self::blackout`] with no depth test, for a giant shadow at its place in the walk.
    pub(crate) giant: wgpu::RenderPipeline,
    /// A depth-tested backdrop into the mask's alpha without changing the soft shadow mask.
    pub(crate) backdrop: wgpu::RenderPipeline,
    /// The visible pixels of a painted actor into the mask's alpha in walk order, depth-tested
    /// at the actor's own depth.
    pub(crate) painted_cover: wgpu::RenderPipeline,
    /// The shadow polygons into the mask's blue with no depth test: the whole footprint, which
    /// the filter reads under an actor's pixels, so the shadow's edge round a body standing on it
    /// is soft and not lit by the body's hole in the red.
    pub(crate) footprint: wgpu::RenderPipeline,
    /// The pixels of an actor that casts a shadow into the mask's green, through the decal depth
    /// state (biased toward the eye, no write), so it passes where the main pass drew the body.
    pub(crate) body: wgpu::RenderPipeline,
    /// Zero into the mask's red through [`RenderPipelines::sprite_pipeline`](super::RenderPipelines::sprite_pipeline)'s depth state: a
    /// placed sprite the main pass drew over the shadows.
    pub(crate) sprite_clear: wgpu::RenderPipeline,
    /// Zero into the mask's red through [`RenderPipelines::decal_pipeline`](super::RenderPipelines::decal_pipeline)'s depth state: a walk
    /// step's prop decal the main pass drew over a shadow.
    pub(crate) decal_clear: wgpu::RenderPipeline,
    /// The mask filtered along x over the shadows' box, into a second mask (`shadow.wgsl`).
    pub(crate) blur: wgpu::RenderPipeline,
    /// That mask filtered along y, multiplying the colour target over the shadows' box.
    pub(crate) composite: wgpu::RenderPipeline,
    /// [`Self::blur`]'s and [`Self::composite`]'s `@group(1)`: the mask each reads, its sampler
    /// and the shadow box as a uniform.
    pub(crate) mask_layout: wgpu::BindGroupLayout,
    /// [`Self::mask`]'s `@group(3)`: the shadow box as a storage buffer its fragments widen.
    pub(crate) box_layout: wgpu::BindGroupLayout,
    /// The mask's linear, clamped sampler.
    pub(crate) sampler: wgpu::Sampler,
}

/// The [`ShadowPipelines`] over the scene's `groups` (camera, palette, model), compositing onto a
/// `color_format` target; `primitives` are the unculled and the model's, `depths` the base and
/// decal states.
pub(super) fn shadow_pipelines(
    device: &wgpu::Device,
    shader_module: &wgpu::ShaderModule,
    vertex_buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
    groups: [&wgpu::BindGroupLayout; 3],
    color_format: wgpu::TextureFormat,
    primitives: [wgpu::PrimitiveState; 2],
    depths: [&wgpu::DepthStencilState; 2],
) -> ShadowPipelines {
    let [camera_layout, palette_layout, model_bind_group_layout] = groups;
    let [primitive, model_primitive] = primitives;
    let [base_depth_stencil, decal_depth_stencil] = depths;
    let box_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_shadow_box_layout"),
        // Binding 0 is `gouraud_corners`, which `vs_modern` reads; the mask passes bind
        // one zeroed corner there.
        entries: &[
            gouraud_corner_entry(),
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: SHADOW_BOX_SIZE,
                },
                count: None,
            },
        ],
    });
    let mask_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_shadow_mask_pipeline_layout"),
        bind_group_layouts: &[
            Some(camera_layout),
            Some(palette_layout),
            Some(model_bind_group_layout),
            Some(&box_layout),
        ],
        immediate_size: 0,
    });
    let mask_pipeline = |label, entry, write_mask, primitive, depth_stencil| {
        let targets = [Some(wgpu::ColorTargetState {
            format: SHADOW_MASK_FORMAT,
            blend: None,
            write_mask,
        })];
        create_pipeline(
            device,
            label,
            Some(&mask_layout),
            vertex_state(shader_module, "vs_modern", vertex_buffers),
            fragment_state(shader_module, entry, &targets),
            primitive,
            depth_stencil,
        )
    };
    let always_depth_stencil = wgpu::DepthStencilState {
        depth_write_enabled: Some(false),
        depth_compare: Some(wgpu::CompareFunction::Always),
        ..base_depth_stencil.clone()
    };
    let coverage_depth_stencil = wgpu::DepthStencilState {
        bias: wgpu::DepthBiasState::default(),
        ..decal_depth_stencil.clone()
    };
    let (blur, composite, mask_layout, sampler) =
        shadow_composite(device, color_format, camera_layout);
    ShadowPipelines {
        mask: mask_pipeline(
            "stunt_modern_shadow_mask_pipeline",
            "fs_modern_shadow_mask",
            wgpu::ColorWrites::RED,
            primitive,
            decal_depth_stencil.clone(),
        ),
        blackout: mask_pipeline(
            "stunt_modern_blackout_mask_pipeline",
            "fs_modern_blackout_mask",
            wgpu::ColorWrites::ALPHA,
            primitive,
            coverage_depth_stencil.clone(),
        ),
        giant: mask_pipeline(
            "stunt_modern_giant_shadow_mask_pipeline",
            "fs_modern_blackout_mask",
            wgpu::ColorWrites::ALPHA,
            primitive,
            always_depth_stencil.clone(),
        ),
        backdrop: mask_pipeline(
            "stunt_modern_backdrop_mask_pipeline",
            "fs_modern_shadow_clear",
            wgpu::ColorWrites::ALPHA,
            model_primitive,
            decal_depth_stencil.clone(),
        ),
        painted_cover: mask_pipeline(
            "stunt_modern_painted_lamp_mask_pipeline",
            "fs_modern_shadow_clear",
            wgpu::ColorWrites::ALPHA,
            model_primitive,
            coverage_depth_stencil,
        ),
        footprint: mask_pipeline(
            "stunt_modern_shadow_footprint_pipeline",
            "fs_modern_shadow_mask",
            wgpu::ColorWrites::BLUE,
            primitive,
            always_depth_stencil.clone(),
        ),
        body: mask_pipeline(
            "stunt_modern_shadow_body_pipeline",
            "fs_modern_shadow_clear",
            wgpu::ColorWrites::GREEN | wgpu::ColorWrites::ALPHA,
            model_primitive,
            decal_depth_stencil.clone(),
        ),
        sprite_clear: mask_pipeline(
            "stunt_modern_shadow_sprite_clear_pipeline",
            "fs_modern_shadow_clear",
            wgpu::ColorWrites::RED | wgpu::ColorWrites::ALPHA,
            model_primitive,
            always_depth_stencil,
        ),
        decal_clear: mask_pipeline(
            "stunt_modern_shadow_decal_clear_pipeline",
            "fs_modern_shadow_clear",
            wgpu::ColorWrites::RED | wgpu::ColorWrites::ALPHA,
            model_primitive,
            decal_depth_stencil.clone(),
        ),
        blur,
        composite,
        mask_layout,
        box_layout,
        sampler,
    }
}

/// The shadow filter's first pass into a [`SHADOW_MASK_FORMAT`] target and its composite over
/// `color_format` (`shadow.wgsl`), their `@group(1)` layout (the mask each reads, its sampler
/// and the shadow box) and the masks' linear, clamped sampler.
///
/// The composite's blend multiplies the target's colour by the fragment's and keeps its alpha.
/// No depth test or write: neither pass carries a depth attachment.
fn shadow_composite(
    device: &wgpu::Device,
    color_format: wgpu::TextureFormat,
    camera_layout: &wgpu::BindGroupLayout,
) -> (
    wgpu::RenderPipeline,
    wgpu::RenderPipeline,
    wgpu::BindGroupLayout,
    wgpu::Sampler,
) {
    let mask_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_shadow_mask_layout"),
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
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: SHADOW_BOX_SIZE,
                },
                count: None,
            },
        ],
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("stunt_shadow_mask_sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_shadow_composite_layout"),
        bind_group_layouts: &[Some(camera_layout), Some(&mask_layout)],
        immediate_size: 0,
    });
    let shader = device.create_shader_module(wgpu::include_wgsl!("../shaders/shadow.wgsl"));
    let targets = [Some(wgpu::ColorTargetState {
        format: color_format,
        blend: Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::Src,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let blur_targets = [Some(wgpu::ColorTargetState {
        format: SHADOW_MASK_FORMAT,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let pipeline = |label, entry, targets| {
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: vertex_state(&shader, "vs_shadow_composite", &[]),
                fragment: Some(fragment_state(&shader, entry, targets)),
                primitive: primitive_state(wgpu::PrimitiveTopology::TriangleList),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    (
        pipeline(
            "stunt_shadow_blur_pipeline",
            "fs_shadow_blur",
            &blur_targets,
        ),
        pipeline(
            "stunt_shadow_composite_pipeline",
            "fs_shadow_composite",
            &targets,
        ),
        mask_layout,
        sampler,
    )
}
