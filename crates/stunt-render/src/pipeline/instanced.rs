//! The pipelines for the shared props (`crate::world_instances`).

use super::{
    RenderPipelines, SHADOW_MASK_FORMAT, create_pipeline, fragment_state, gouraud_corner_entry,
    vertex_state,
};

/// The pipelines for the shared props (`crate::world_instances`): the world's
/// base fill and outline, with their depth state and fragment entries, the fill over a
/// vertex buffer of `SodVertex`es alone, which the outline does without: it pulls its segments
/// from storage. Their own pipeline layout, whose `@group(3)` is
/// [`Self::layout`].
#[derive(Debug)]
pub(crate) struct InstancedPipelines {
    /// [`RenderPipelines::terrain_pipeline`] through `vs_terrain_instanced`.
    pub(crate) fill: wgpu::RenderPipeline,
    /// [`RenderPipelines::edge_pipeline`]'s twin through `vs_modern_edge_instanced_lit`, a triangle
    /// list of one quad a segment.
    pub(crate) edge: wgpu::RenderPipeline,
    /// [`ShadowPipelines::backdrop`](super::ShadowPipelines::backdrop)'s twin: zero into the
    /// shadow mask's alpha where a prop shows.
    pub(crate) cover_clear: wgpu::RenderPipeline,
    /// `@group(3)`: binding 0 `gouraud_corners` (one zeroed corner), 5 the frame's instances,
    /// 6 the outline segments.
    pub(crate) layout: wgpu::BindGroupLayout,
}

/// The [`InstancedPipelines`] over the scene's `groups` (camera, palette, model) and colour
/// `targets`, `fragments` the fill's and the outline's entries, `primitives` theirs,
/// `depths` the base and decal states.
pub(super) fn instanced_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    groups: [&wgpu::BindGroupLayout; 3],
    targets: &[Option<wgpu::ColorTargetState>],
    fragments: [&str; 2],
    depths: [&wgpu::DepthStencilState; 2],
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
            wgpu::BindGroupLayoutEntry {
                binding: 6,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });
    let [camera, palette, model] = groups;
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_instanced_props_pipeline_layout"),
        bind_group_layouts: &[Some(camera), Some(palette), Some(model), Some(&layout)],
        immediate_size: 0,
    });
    let buffers = [Some(RenderPipelines::vertex_buffer_layout())];
    let [depth, decal_depth] = depths;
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
            vertex_state(shader, "vs_modern_edge_instanced_lit", &[]),
            fragment_state(shader, edge_fragment, targets),
            wgpu::PrimitiveState {
                cull_mode: None,
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..edge_primitive
            },
            depth.clone(),
        ),
        cover_clear: create_pipeline(
            device,
            "stunt_instanced_cover_clear_pipeline",
            Some(&pipeline_layout),
            vertex_state(shader, "vs_terrain_instanced", &buffers),
            fragment_state(
                shader,
                "fs_instanced_cover_clear",
                &[Some(wgpu::ColorTargetState {
                    format: SHADOW_MASK_FORMAT,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALPHA,
                })],
            ),
            fill_primitive,
            decal_depth.clone(),
        ),
        layout,
    }
}
