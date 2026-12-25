//! Full-screen pipelines over the finished scene: post, bloom, labels and credits.

use super::{
    color_targets, create_pipeline, depth_stencil, fragment_state, primitive_state, vertex_state,
};

/// The diagnostic look's label overlay: a full-screen triangle that draws the label image
/// (`@group(1)`, laid out by `label_layout`) over the scene wherever it is opaque.
///
/// The pass's plane target, when it has one (`plane_format`), is bound with an empty write
/// mask, so the overlay leaves the index, layer and shape planes as the scene wrote them. No
/// depth test or write.
pub(crate) fn label_pipeline(
    device: &wgpu::Device,
    color_format: wgpu::TextureFormat,
    plane_format: Option<wgpu::TextureFormat>,
    depth_format: wgpu::TextureFormat,
    camera_layout: &wgpu::BindGroupLayout,
    label_layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::include_wgsl!("../shaders/labels.wgsl"));
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_label_pipeline_layout"),
        bind_group_layouts: &[Some(camera_layout), Some(label_layout)],
        immediate_size: 0,
    });
    let mut targets = color_targets(color_format, None);
    let fragment = if let Some(format) = plane_format {
        targets.push(Some(wgpu::ColorTargetState {
            format,
            blend: None,
            write_mask: wgpu::ColorWrites::empty(),
        }));
        "fs_labels_plane"
    } else {
        "fs_labels"
    };
    create_pipeline(
        device,
        "stunt_label_pipeline",
        Some(&layout),
        vertex_state(&shader, "vs_labels", &[]),
        fragment_state(&shader, fragment, &targets),
        primitive_state(wgpu::PrimitiveTopology::TriangleList),
        depth_stencil(
            depth_format,
            false,
            wgpu::CompareFunction::Always,
            wgpu::DepthBiasState::default(),
        ),
    )
}

/// The modern look's post shader module (`shaders/post.wgsl`), which every post pipeline takes.
pub(crate) fn post_shader(device: &wgpu::Device) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::include_wgsl!("../shaders/post.wgsl"))
}

/// The modern look's post pipeline from `shader` ([`post_shader`]): a full-screen triangle
/// writing a `color_format` attachment from the scene texture `post_layout` binds; no depth, no
/// plane.
pub(crate) fn post_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    color_format: wgpu::TextureFormat,
    post_layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_post_pipeline_layout"),
        bind_group_layouts: &[Some(post_layout)],
        immediate_size: 0,
    });
    let targets = color_targets(color_format, None);
    crate::prewarm::render_pipeline(
        device,
        &wgpu::RenderPipelineDescriptor {
            label: Some("stunt_post_pipeline"),
            layout: Some(&layout),
            vertex: vertex_state(shader, "vs_post", &[]),
            fragment: Some(fragment_state(shader, "fs_finish", &targets)),
            primitive: primitive_state(wgpu::PrimitiveTopology::TriangleList),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
    )
}

/// The window's credits overlay (`shaders/credits.wgsl`): a full-screen triangle that copies the
/// 320x200 credits texture's ink onto `color_format`, with its bind group layout.
pub(crate) fn credits_overlay_pipeline(
    device: &wgpu::Device,
    color_format: wgpu::TextureFormat,
) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout) {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_credits_overlay_layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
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
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_credits_overlay_pipeline_layout"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let shader = device.create_shader_module(wgpu::include_wgsl!("../shaders/credits.wgsl"));
    let targets = color_targets(color_format, None);
    let pipeline = crate::prewarm::render_pipeline(
        device,
        &wgpu::RenderPipelineDescriptor {
            label: Some("stunt_credits_overlay_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader, "vs_main", &[]),
            fragment: Some(fragment_state(&shader, "fs_main", &targets)),
            primitive: primitive_state(wgpu::PrimitiveTopology::TriangleList),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
    );
    (pipeline, layout)
}

/// The modern look's bloom pipelines from `shader` ([`post_shader`]), each a full-screen triangle into a
/// bloom level: the bright-pass downsample from the scene texture, the downsample from the level
/// before, and the upsample from the level after, added onto the level it writes.
pub(crate) fn bloom_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    post_layout: &wgpu::BindGroupLayout,
) -> [wgpu::RenderPipeline; 3] {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_bloom_pipeline_layout"),
        bind_group_layouts: &[Some(post_layout)],
        immediate_size: 0,
    });
    let add = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    [
        ("fs_bloom_first", None),
        ("fs_bloom_down", None),
        (
            "fs_bloom_up",
            Some(wgpu::BlendState {
                color: add,
                alpha: add,
            }),
        ),
    ]
    .map(|(entry_point, blend)| {
        let targets = [Some(wgpu::ColorTargetState {
            format: crate::renderer::BLOOM_FORMAT,
            blend,
            write_mask: wgpu::ColorWrites::ALL,
        })];
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some("stunt_bloom_pipeline"),
                layout: Some(&layout),
                vertex: vertex_state(shader, "vs_post", &[]),
                fragment: Some(fragment_state(shader, entry_point, &targets)),
                primitive: primitive_state(wgpu::PrimitiveTopology::TriangleList),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    })
}
