//! The modern look's lamp glow, night pools and summed light pool (`renderer::lamps`).

use super::{
    fragment_state, gouraud_corner_entry, primitive_state, screen_target_opaque, vertex_state,
};

/// The modern look's lamp glow (`renderer::lamps`): `vs_modern_lamp` and `fs_modern_lamp_glow`
/// onto the colour target alone, blended premultiplied over the scene, with no depth attachment:
/// the fragment reads the main pass's depth from its `@group(3)` instead. Its own pipeline layout,
/// whose `@group(3)` is [`Self::layout`].
#[derive(Debug)]
pub(crate) struct LampGlowPipeline {
    pub(crate) pipeline: wgpu::RenderPipeline,
    /// The lamps' night pools (#2503): `vs_modern_lamp_pool` and `fs_modern_lamp_pool`, screened
    /// over the scene (`One`, `OneMinusSrc`), the target's alpha kept; same layout as the glow.
    pub(crate) pool: wgpu::RenderPipeline,
    /// `@group(3)`: binding 0 the `gouraud_corners` `vs_modern` reads (one zeroed corner, which
    /// no lamp corner reads), 4 the main pass's depth, and 5 the blackout shadow mask.
    pub(crate) layout: wgpu::BindGroupLayout,
    /// The zeroed corner at binding 0.
    pub(crate) no_corner: wgpu::Buffer,
    /// A zero texel for frames with no blackout mask.
    pub(crate) no_blackout: wgpu::TextureView,
    /// The summed light pool, which takes [`Self::pool`]'s place; `None` without
    /// [`ModernEffects::lamp_lights`](crate::renderer::ModernEffects::lamp_lights).
    pub(crate) light: Option<LampLightPipelines>,
}

/// The summed light pool (lamp light, #2489, `renderer::lamps`).
#[derive(Debug)]
pub(crate) struct LampLightPipelines {
    /// `vs_modern_lamp_light` and `fs_modern_lamp_light` into a [`LAMP_LIGHT_FORMAT`] light
    /// image, the colour screened (`One`, `OneMinusSrc`), the alpha the film's saturation
    /// ([`light_image_target`]); same layout as the glow.
    pub(crate) patch: wgpu::RenderPipeline,
    /// `fs_lamp_apply` (`lamp_light.wgsl`), which writes the lit scene over the colour target.
    pub(crate) apply: wgpu::RenderPipeline,
    /// `@group(0)` of `lamp_light.wgsl`: binding 0 the light image, 1 the scene copy.
    pub(crate) image_layout: wgpu::BindGroupLayout,
}

/// Format of the summed light pool's light image: a normalised one, which screening never takes
/// past full.
pub(crate) const LAMP_LIGHT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The [`LampGlowPipeline`] over the scene's `groups` (camera, palette, model), drawing onto a
/// `color_format` target.
pub(super) fn lamp_glow_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
    groups: [&wgpu::BindGroupLayout; 3],
    color_format: wgpu::TextureFormat,
    primitive: wgpu::PrimitiveState,
    lamp_lights: bool,
) -> LampGlowPipeline {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_lamp_glow_layout"),
        entries: &[
            gouraud_corner_entry(),
            wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 5,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
        ],
    });
    let [camera, palette, model] = groups;
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_lamp_glow_pipeline_layout"),
        bind_group_layouts: &[Some(camera), Some(palette), Some(model), Some(&layout)],
        immediate_size: 0,
    });
    let targets = [Some(wgpu::ColorTargetState {
        format: color_format,
        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let pipeline = crate::prewarm::render_pipeline(
        device,
        &wgpu::RenderPipelineDescriptor {
            label: Some("stunt_modern_lamp_glow_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(shader, "vs_modern_lamp", buffers),
            fragment: Some(fragment_state(shader, "fs_modern_lamp_glow", &targets)),
            primitive,
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
    );
    let screen = [Some(screen_target(color_format))];
    let pool = crate::prewarm::render_pipeline(
        device,
        &wgpu::RenderPipelineDescriptor {
            label: Some("stunt_modern_lamp_pool_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(shader, "vs_modern_lamp_pool", buffers),
            fragment: Some(fragment_state(shader, "fs_modern_lamp_pool", &screen)),
            primitive,
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
    );
    let no_corner = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("stunt_lamp_glow_no_corner"),
        size: size_of::<crate::gouraud::GpuCorner>() as u64,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    });
    let no_blackout = device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_no_blackout"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format: super::SHADOW_MASK_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default());
    let light = lamp_lights.then(|| {
        lamp_light_pipelines(
            device,
            shader,
            &pipeline_layout,
            buffers,
            color_format,
            primitive,
        )
    });
    LampGlowPipeline {
        pipeline,
        pool,
        layout,
        no_corner,
        no_blackout,
        light,
    }
}

/// A `format` target blended as `src_factor * src + dst_factor * dst`, its alpha kept.
fn blend_target(
    format: wgpu::TextureFormat,
    src_factor: wgpu::BlendFactor,
    dst_factor: wgpu::BlendFactor,
) -> wgpu::ColorTargetState {
    wgpu::ColorTargetState {
        format,
        blend: Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor,
                dst_factor,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    }
}

/// [`blend_target`] screening the fragment over the target.
fn screen_target(format: wgpu::TextureFormat) -> wgpu::ColorTargetState {
    blend_target(
        format,
        wgpu::BlendFactor::One,
        wgpu::BlendFactor::OneMinusSrc,
    )
}

/// [`screen_target`] onto the light image, whose alpha keeps the greatest written: every patch
/// writes the film's saturation there.
fn light_image_target() -> wgpu::ColorTargetState {
    let mut target = screen_target(LAMP_LIGHT_FORMAT);
    if let Some(blend) = &mut target.blend {
        blend.alpha = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Max,
        };
    }
    target
}

/// [`LampLightPipelines`] whose patches take the glow's `patch_layout`, onto a `color_format`
/// scene.
fn lamp_light_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    patch_layout: &wgpu::PipelineLayout,
    buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
    color_format: wgpu::TextureFormat,
    primitive: wgpu::PrimitiveState,
) -> LampLightPipelines {
    let texel = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    let image_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_lamp_light_image_layout"),
        entries: &[texel(0), texel(1)],
    });
    let apply_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_lamp_light_apply_layout"),
        bind_group_layouts: &[Some(&image_layout)],
        immediate_size: 0,
    });
    let apply_shader =
        device.create_shader_module(wgpu::include_wgsl!("../shaders/lamp_light.wgsl"));
    let pipeline = |label, layout, vertex, fragment, primitive| {
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex,
                fragment: Some(fragment),
                primitive,
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    let image = [Some(light_image_target())];
    let lit = [Some(screen_target_opaque(color_format))];
    let apply = pipeline(
        "stunt_lamp_light_apply_pipeline",
        &apply_layout,
        vertex_state(&apply_shader, "vs_lamp_apply", &[]),
        fragment_state(&apply_shader, "fs_lamp_apply", &lit),
        primitive_state(wgpu::PrimitiveTopology::TriangleList),
    );
    LampLightPipelines {
        patch: pipeline(
            "stunt_modern_lamp_light_pipeline",
            patch_layout,
            vertex_state(shader, "vs_modern_lamp_light", buffers),
            fragment_state(shader, "fs_modern_lamp_light", &image),
            primitive,
        ),
        apply,
        image_layout,
    }
}
