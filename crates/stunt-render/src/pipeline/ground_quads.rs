//! The pipelines for the ground cache's outlines, one quad a segment (`crate::ground_cache`).

use super::{create_pipeline, fragment_state, gouraud_corner_entry, vertex_state};

/// [`super::RenderPipelines::ground_edge_pipeline`] and its depth draw as triangle lists that
/// pull their segments from the ground cache's buffers, with no vertex buffers. Their own
/// pipeline layout, whose `@group(3)` is [`Self::layout`].
#[derive(Debug)]
pub(crate) struct GroundQuadPipelines {
    pub(crate) colour: wgpu::RenderPipeline,
    pub(crate) depth: wgpu::RenderPipeline,
    /// `@group(3)`: binding 0 `gouraud_corners` (one zeroed corner), 7 the cache's vertices, 8
    /// their second stream, 9 its outline list.
    pub(crate) layout: wgpu::BindGroupLayout,
}

/// The [`GroundQuadPipelines`] over the scene's `groups` (camera, palette, model): the colour
/// draw's `targets`, `fragment` and `depth` state, and the depth draw's `masked` targets,
/// `depth_fragment` and `depth_write` state.
pub(super) fn ground_quad_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    groups: [&wgpu::BindGroupLayout; 3],
    primitive: wgpu::PrimitiveState,
    (targets, fragment, depth): (
        &[Option<wgpu::ColorTargetState>],
        &str,
        wgpu::DepthStencilState,
    ),
    (masked, depth_fragment, depth_write): (
        &[Option<wgpu::ColorTargetState>],
        &str,
        wgpu::DepthStencilState,
    ),
) -> GroundQuadPipelines {
    let storage = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    };
    // Four storage buffers, all the device asks for a stage (`limits_for`).
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_ground_quads_layout"),
        entries: &[gouraud_corner_entry(), storage(7), storage(8), storage(9)],
    });
    let [camera, palette, model] = groups;
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_ground_quads_pipeline_layout"),
        bind_group_layouts: &[Some(camera), Some(palette), Some(model), Some(&layout)],
        immediate_size: 0,
    });
    let make = |label, entry, fragment, targets, depth| {
        create_pipeline(
            device,
            label,
            Some(&pipeline_layout),
            vertex_state(shader, entry, &[]),
            fragment_state(shader, fragment, targets),
            wgpu::PrimitiveState {
                cull_mode: None,
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..primitive
            },
            depth,
        )
    };
    GroundQuadPipelines {
        colour: make(
            "stunt_ground_quad_pipeline",
            "vs_modern_ground_edge_lit",
            fragment,
            targets,
            depth,
        ),
        depth: make(
            "stunt_ground_quad_depth_pipeline",
            "vs_modern_ground_edge",
            depth_fragment,
            masked,
            depth_write,
        ),
        layout,
    }
}
