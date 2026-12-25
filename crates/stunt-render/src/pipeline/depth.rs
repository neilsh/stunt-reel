//! The modern look's depth passes of their own: sun shadow maps and ambient occlusion.

use super::{
    RenderPipelines, depth_stencil, fragment_state, primitive_state, screen_target_opaque,
    vertex_state,
};

/// The modern look's sun shadow map passes (`--sun-shadows`).
#[derive(Debug)]
pub(crate) struct SunDepthPipelines {
    /// Draws streamed slices and shapes, through `vs_sun_depth`.
    pub(crate) streamed: wgpu::RenderPipeline,
    /// Draws the instanced props, through `vs_sun_depth_instanced`; `None` when
    /// [`RenderPipelines::instanced`] is.
    pub(crate) instanced: Option<wgpu::RenderPipeline>,
}

/// The [`SunDepthPipelines`], each into a [`crate::camera::SUN_MAP_FORMAT`] target with no
/// colour, nearer the sun winning, no face culled so an open shape still casts. `@group(0)` is
/// `sun_layout`, the cascade's matrix alone (binding 4); `@group(2)` the per-draw model uniform;
/// the instanced pipeline's `@group(3)` the instanced props' layout.
pub(crate) fn sun_depth_pipelines(
    device: &wgpu::Device,
    sun_layout: &wgpu::BindGroupLayout,
    pipelines: &RenderPipelines,
) -> SunDepthPipelines {
    let shader = crate::shader::mode13h_module(device);
    let model_layout = &pipelines.model_bind_group_layout;
    let make = |label: &str,
                entry: &str,
                buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
                groups: &[Option<&wgpu::BindGroupLayout>]| {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: groups,
            immediate_size: 0,
        });
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: vertex_state(&shader, entry, buffers),
                fragment: None,
                primitive: primitive_state(wgpu::PrimitiveTopology::TriangleList),
                depth_stencil: Some(depth_stencil(
                    crate::camera::SUN_MAP_FORMAT,
                    true,
                    wgpu::CompareFunction::Less,
                    wgpu::DepthBiasState::default(),
                )),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    let streamed = make(
        "stunt_sun_depth_pipeline",
        "vs_sun_depth",
        &[
            Some(RenderPipelines::vertex_buffer_layout()),
            Some(RenderPipelines::apex_buffer_layout()),
        ],
        &[Some(sun_layout), None, Some(model_layout)],
    );
    let instanced = pipelines.instanced.as_ref().map(|instanced| {
        make(
            "stunt_instanced_sun_depth_pipeline",
            "vs_sun_depth_instanced",
            &[Some(RenderPipelines::vertex_buffer_layout())],
            &[
                Some(sun_layout),
                None,
                Some(model_layout),
                Some(&instanced.layout),
            ],
        )
    });
    SunDepthPipelines {
        streamed,
        instanced,
    }
}

/// The depth, search and average passes of the modern look's ambient occlusion (`renderer::occlusion`).
#[derive(Debug)]
pub(crate) struct OcclusionPipelines {
    /// The flat ground of streamed slices and shapes, each over what is there.
    pub(crate) ground: wgpu::RenderPipeline,
    /// Base and decal slices, through `vs_occlusion_depth`, nearest winning.
    pub(crate) streamed: wgpu::RenderPipeline,
    /// The instanced props; `None` when [`RenderPipelines::instanced`] is.
    pub(crate) instanced: Option<wgpu::RenderPipeline>,
    /// The horizon search over a full-screen triangle.
    pub(crate) search: wgpu::RenderPipeline,
    /// The search's result averaged over each texel's facet.
    pub(crate) average: wgpu::RenderPipeline,
}

/// The format of the depth the occlusion search reads: the scene's own is not readable as
/// exactly.
pub(crate) const OCCLUSION_DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The format of the normals the occlusion search reads.
pub(crate) const OCCLUSION_NORMAL_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgb10a2Unorm;

/// The format of the openness the main pass reads.
pub(crate) const OCCLUSION_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

/// The [`OcclusionPipelines`], whose `@group(0)` is `camera_layout`.
pub(crate) fn occlusion_pipelines(
    device: &wgpu::Device,
    camera_layout: &wgpu::BindGroupLayout,
    palette_layout: &wgpu::BindGroupLayout,
    pipelines: &RenderPipelines,
) -> OcclusionPipelines {
    let shader = crate::shader::mode13h_module(device);
    let model_layout = &pipelines.model_bind_group_layout;
    let model_primitive = wgpu::PrimitiveState {
        front_face: wgpu::FrontFace::Cw,
        cull_mode: Some(wgpu::Face::Back),
        ..primitive_state(wgpu::PrimitiveTopology::TriangleList)
    };
    let normals = [Some(screen_target_opaque(OCCLUSION_NORMAL_FORMAT))];
    let make = |label: &str,
                entry: &str,
                buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
                groups: &[Option<&wgpu::BindGroupLayout>],
                compare: wgpu::CompareFunction| {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: groups,
            immediate_size: 0,
        });
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: vertex_state(&shader, entry, buffers),
                fragment: Some(fragment_state(&shader, "fs_occlusion_depth", &normals)),
                primitive: model_primitive,
                depth_stencil: Some(depth_stencil(
                    OCCLUSION_DEPTH_FORMAT,
                    true,
                    compare,
                    wgpu::DepthBiasState::default(),
                )),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    let buffers = [
        Some(RenderPipelines::vertex_buffer_layout()),
        Some(RenderPipelines::apex_buffer_layout()),
    ];
    let groups = [
        Some(camera_layout),
        Some(palette_layout),
        Some(model_layout),
        Some(&pipelines.gouraud_bind_group_layout),
    ];
    let ground = make(
        "stunt_occlusion_ground_pipeline",
        "vs_occlusion_depth",
        &buffers,
        &groups,
        wgpu::CompareFunction::Always,
    );
    let streamed = make(
        "stunt_occlusion_depth_pipeline",
        "vs_occlusion_depth",
        &buffers,
        &groups,
        wgpu::CompareFunction::GreaterEqual,
    );
    let instanced = pipelines.instanced.as_ref().map(|instanced| {
        make(
            "stunt_instanced_occlusion_depth_pipeline",
            "vs_occlusion_depth_instanced",
            &[Some(RenderPipelines::vertex_buffer_layout())],
            &[
                Some(camera_layout),
                Some(palette_layout),
                Some(model_layout),
                Some(&instanced.layout),
            ],
            wgpu::CompareFunction::GreaterEqual,
        )
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_occlusion_search_layout"),
        bind_group_layouts: &[Some(camera_layout)],
        immediate_size: 0,
    });
    let full_screen = |label: &str, entry: &str| {
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: vertex_state(&shader, "vs_occlusion_search", &[]),
                fragment: Some(fragment_state(
                    &shader,
                    entry,
                    &[Some(screen_target_opaque(OCCLUSION_FORMAT))],
                )),
                primitive: primitive_state(wgpu::PrimitiveTopology::TriangleList),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    let search = full_screen("stunt_occlusion_search_pipeline", "fs_occlusion_search");
    let average = full_screen("stunt_occlusion_average_pipeline", "fs_occlusion_average");
    OcclusionPipelines {
        ground,
        streamed,
        instanced,
        search,
        average,
    }
}
