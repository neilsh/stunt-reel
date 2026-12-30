//! The modern look's textured, blended sprites (`crate::sprite_atlas`).

use super::{
    SHADOW_MASK_FORMAT, create_pipeline, fragment_state, gouraud_corner_entry, vertex_state,
};

/// The modern look's `OP_ANIMATE` sprites (#1697): each one textured quad sampling its cel from
/// the scene's sprite atlas (`crate::sprite_atlas`), feathered at the silhouette, smoothly
/// upscaled and laid over the scene with premultiplied alpha. Their own pipeline layout, whose
/// `@group(3)` is [`Self::layout`]; the shared scene layout and every other look's pipelines
/// are untouched.
#[derive(Debug)]
pub(crate) struct SpritePipelines {
    /// `@group(3)`: binding 0 the `gouraud_corners` `vs_modern` reads (one zeroed corner), 2 the
    /// `R8Uint` atlas of palette indices, 3 each cel's rectangle in it.
    pub(crate) layout: wgpu::BindGroupLayout,
    /// A sprite the scenery walk places: no depth test, as
    /// [`RenderPipelines::sprite_pipeline`](super::RenderPipelines::sprite_pipeline).
    pub(crate) placed: wgpu::RenderPipeline,
    /// An unplaced sprite: depth-tested, no depth write, drawn after every other draw.
    pub(crate) unplaced: wgpu::RenderPipeline,
    /// Zero into the shadow mask's red where a placed sprite covers it
    /// ([`ShadowPipelines::sprite_clear`](super::ShadowPipelines::sprite_clear) for the textured quad).
    pub(crate) clear_placed: wgpu::RenderPipeline,
    /// Zero into the shadow mask's red where an unplaced sprite covers it, depth-tested as
    /// [`Self::unplaced`].
    pub(crate) clear_unplaced: wgpu::RenderPipeline,
}

/// [`SpritePipelines`] over the scene's `groups` (camera, palette, model) and colour `targets`
/// (the colour target, then the plane when the pass has one), depth-tested from `base_depth`.
pub(super) fn sprite_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
    groups: [&wgpu::BindGroupLayout; 3],
    targets: &[Option<wgpu::ColorTargetState>],
    base_depth: &wgpu::DepthStencilState,
    primitive: wgpu::PrimitiveState,
) -> SpritePipelines {
    let fragment_only = wgpu::ShaderStages::FRAGMENT;
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_modern_sprite_layout"),
        entries: &[
            gouraud_corner_entry(),
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: fragment_only,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Uint,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: fragment_only,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(16),
                },
                count: None,
            },
        ],
    });
    let [camera, palette, model] = groups;
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_modern_sprite_pipeline_layout"),
        bind_group_layouts: &[Some(camera), Some(palette), Some(model), Some(&layout)],
        immediate_size: 0,
    });
    // Premultiplied over on the colour target alone: the plane is an integer format, which
    // cannot blend, and takes the sprite's words wherever a fragment survives.
    let mut blended = targets.to_vec();
    if let Some(Some(colour)) = blended.first_mut() {
        colour.blend = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
    }
    let fragment_entry = if targets.len() > 1 {
        "fs_modern_sprite_plane"
    } else {
        "fs_modern_sprite"
    };
    let always = wgpu::DepthStencilState {
        depth_write_enabled: Some(false),
        depth_compare: Some(wgpu::CompareFunction::Always),
        ..base_depth.clone()
    };
    let tested = wgpu::DepthStencilState {
        depth_write_enabled: Some(false),
        ..base_depth.clone()
    };
    let pipeline = |label, entry, targets: &[Option<wgpu::ColorTargetState>], depth| {
        create_pipeline(
            device,
            label,
            Some(&pipeline_layout),
            vertex_state(shader, "vs_modern_sprite", buffers),
            fragment_state(shader, entry, targets),
            primitive,
            depth,
        )
    };
    let mask = [Some(wgpu::ColorTargetState {
        format: SHADOW_MASK_FORMAT,
        blend: None,
        write_mask: wgpu::ColorWrites::RED | wgpu::ColorWrites::ALPHA,
    })];
    SpritePipelines {
        placed: pipeline(
            "stunt_modern_sprite_placed_pipeline",
            fragment_entry,
            &blended,
            always.clone(),
        ),
        unplaced: pipeline(
            "stunt_modern_sprite_unplaced_pipeline",
            fragment_entry,
            &blended,
            tested.clone(),
        ),
        clear_placed: pipeline(
            "stunt_modern_sprite_clear_placed_pipeline",
            "fs_modern_sprite_clear",
            &mask,
            always,
        ),
        clear_unplaced: pipeline(
            "stunt_modern_sprite_clear_unplaced_pipeline",
            "fs_modern_sprite_clear",
            &mask,
            tested,
        ),
        layout,
    }
}
