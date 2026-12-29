//! The pipelines for the shared props (`crate::world_instances`).

use super::{RenderPipelines, create_pipeline, fragment_state, gouraud_corner_entry, vertex_state};

/// The pipelines for the shared props (`crate::world_instances`): the world's
/// base fill and outline, with their depth state and fragment entries, the fill over a
/// vertex buffer of `SodVertex`es alone, which the outline does without: it pulls its segments
/// from storage. Their own pipeline layout, whose `@group(3)` is
/// [`Self::layout`].
#[derive(Debug)]
pub(crate) struct InstancedPipelines {
    /// [`RenderPipelines::terrain_pipeline`] through `vs_terrain_instanced`.
    pub(crate) fill: wgpu::RenderPipeline,
    /// [`RenderPipelines::edge_pipeline`]'s twin through `vs_modern_edge_instanced`, a triangle
    /// list of one quad a segment.
    pub(crate) edge: wgpu::RenderPipeline,
    /// `@group(3)`: binding 0 `gouraud_corners` (one zeroed corner), 5 the frame's instances,
    /// 6 the outline segments.
    pub(crate) layout: wgpu::BindGroupLayout,
}

fn vertex_storage_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// The pipelines for the cached ground's outline quads (`crate::ground_cache`), pulled from
/// storage bindings 7, 8 and 9 with no vertex buffers. Their own pipeline layout, whose `@group(3)`
/// is [`Self::layout`].
#[derive(Debug)]
pub(crate) struct GroundEdgePipelines {
    /// [`RenderPipelines::ground_edge_pipeline`]'s twin through `vs_modern_ground_edge`, writing
    /// no depth.
    pub(crate) colour: wgpu::RenderPipeline,
    /// [`RenderPipelines::ground_edge_depth_pipeline`]'s twin through `vs_modern_ground_edge` and
    /// the discard-only fragment shader, with colour targets masked.
    pub(crate) depth: wgpu::RenderPipeline,
    /// `@group(3)`: binding 0 `gouraud_corners` (one zeroed corner), 7 vertices, 8 apexes,
    /// 9 outline indices.
    pub(crate) layout: wgpu::BindGroupLayout,
}

/// The [`InstancedPipelines`] over the scene's `groups` (camera, palette, model) and colour
/// `targets`, `fragments` the fill's and the outline's entries, `primitives` theirs.
pub(super) fn instanced_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    groups: [&wgpu::BindGroupLayout; 3],
    targets: &[Option<wgpu::ColorTargetState>],
    fragments: [&str; 2],
    depth: &wgpu::DepthStencilState,
    primitives: [wgpu::PrimitiveState; 2],
) -> InstancedPipelines {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_instanced_props_layout"),
        entries: &[
            gouraud_corner_entry(),
            wgpu::BindGroupLayoutEntry {
                binding: 5,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(size_of::<
                        crate::world_instances::PropInstance,
                    >() as u64),
                },
                count: None,
            },
            vertex_storage_entry(6),
        ],
    });
    let [camera, palette, model] = groups;
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_instanced_props_pipeline_layout"),
        bind_group_layouts: &[Some(camera), Some(palette), Some(model), Some(&layout)],
        immediate_size: 0,
    });
    let buffers = [Some(RenderPipelines::vertex_buffer_layout())];
    let make = |label: &str, entry: &str, fragment: &str, primitive: wgpu::PrimitiveState| {
        create_pipeline(
            device,
            label,
            Some(&pipeline_layout),
            vertex_state(shader, entry, &buffers),
            fragment_state(shader, fragment, targets),
            primitive,
            depth.clone(),
        )
    };
    let [fill_fragment, edge_fragment] = fragments;
    let [fill_primitive, edge_primitive] = primitives;
    InstancedPipelines {
        fill: make(
            "stunt_instanced_fill_pipeline",
            "vs_terrain_instanced",
            fill_fragment,
            fill_primitive,
        ),
        edge: create_pipeline(
            device,
            "stunt_instanced_edge_pipeline",
            Some(&pipeline_layout),
            vertex_state(shader, "vs_modern_edge_instanced", &[]),
            fragment_state(shader, edge_fragment, targets),
            wgpu::PrimitiveState {
                cull_mode: None,
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..edge_primitive
            },
            depth.clone(),
        ),
        layout,
    }
}

/// The [`GroundEdgePipelines`] over the scene's `groups` (camera, palette, model), colour
/// `targets`, `fragments` the colour and depth-only entries, `depth` the ground depth state and
/// `edge_primitive` the outline primitive base.
pub(super) fn ground_edge_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    groups: [&wgpu::BindGroupLayout; 3],
    targets: &[Option<wgpu::ColorTargetState>],
    fragments: [&str; 2],
    depth: &wgpu::DepthStencilState,
    edge_primitive: wgpu::PrimitiveState,
) -> GroundEdgePipelines {
    // Bindings 0, 7, 8 and 9 fill all 4 vertex-stage storage buffers in downlevel_defaults.
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_ground_edge_quads_layout"),
        entries: &[
            gouraud_corner_entry(),
            vertex_storage_entry(7),
            vertex_storage_entry(8),
            vertex_storage_entry(9),
        ],
    });
    let [camera, palette, model] = groups;
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_ground_edge_quads_pipeline_layout"),
        bind_group_layouts: &[Some(camera), Some(palette), Some(model), Some(&layout)],
        immediate_size: 0,
    });
    let quad_primitive = wgpu::PrimitiveState {
        cull_mode: None,
        topology: wgpu::PrimitiveTopology::TriangleList,
        ..edge_primitive
    };
    let [colour_fragment, depth_fragment] = fragments;
    let mut masked = targets.to_vec();
    for target in masked.iter_mut().flatten() {
        target.write_mask = wgpu::ColorWrites::empty();
    }
    GroundEdgePipelines {
        colour: create_pipeline(
            device,
            "stunt_ground_edge_quad_pipeline",
            Some(&pipeline_layout),
            vertex_state(shader, "vs_modern_ground_edge", &[]),
            fragment_state(shader, colour_fragment, targets),
            quad_primitive,
            wgpu::DepthStencilState {
                depth_write_enabled: Some(false),
                ..depth.clone()
            },
        ),
        depth: create_pipeline(
            device,
            "stunt_ground_edge_quad_depth_pipeline",
            Some(&pipeline_layout),
            vertex_state(shader, "vs_modern_ground_edge", &[]),
            fragment_state(shader, depth_fragment, &masked),
            quad_primitive,
            depth.clone(),
        ),
        layout,
    }
}
