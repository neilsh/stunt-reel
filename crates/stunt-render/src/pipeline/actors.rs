//! Pipelines for what moves: the painted actors and the modern look's particles.

use super::{create_pipeline, fragment_state, primitive_state, vertex_state};
use crate::renderer::SparkBlend;

/// The parity look's pipelines for an actor painted in list order (`crate::paint`).
#[derive(Debug)]
pub(crate) struct ActorPaintPipelines {
    /// Its base triangles: `Greater` against the depth drawn so far, writing none, so its
    /// polygons cover each other in list order and other objects keep true depth.
    pub(crate) paint: wgpu::RenderPipeline,
    /// Its own depth afterwards, writing no colour, so later objects test against it.
    pub(crate) depth: wgpu::RenderPipeline,
    /// [`Self::paint`] for an actor painted in the scenery walk's order, which the ground
    /// plane never hides (`mode13h.wgsl` `painted_depth`).
    pub(crate) walk: wgpu::RenderPipeline,
    /// Its decal triangles, as [`Self::walk`] with the decal depth state.
    pub(crate) walk_decal: wgpu::RenderPipeline,
    /// The ground shadow under the film's camera, culling no face, which the ground plane
    /// never hides either; the depth test against props and hills stays.
    pub(crate) shadow: wgpu::RenderPipeline,
}

/// The modern look's pipelines for actors painted in the game's order
/// (`docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md`). Both draw through
/// `vs_modern` with the same discards, so the repaint finds the depth the lay wrote.
#[derive(Debug)]
pub(crate) struct ActorOrderPipelines {
    /// Every painted actor in order, before anything depth-tests against it: depth only,
    /// compare `Always`, so the last one at a pixel leaves its own depth, over the ground's.
    pub(crate) lay: wgpu::RenderPipeline,
    /// [`Self::lay`] for a flat sea-coloured actor shape (`mode13h.wgsl` `fs_modern_sea_lay`),
    /// which writes the ocean plane's depth so cel ink leaves no edge against the sea (#3790).
    pub(crate) sea_lay: wgpu::RenderPipeline,
    /// Their colour in the same order: `GreaterEqual` and no depth write, so a later one
    /// covers an earlier one and what stands nearer still hides them.
    pub(crate) repaint: wgpu::RenderPipeline,
}

/// The modern look's particle explosions and smoke (`crate::particles`): instanced lit spheres
/// in true depth, then additive spark streaks, and a smoke column's blended discs. Their own
/// pipeline layout binds only the camera and palette groups.
#[derive(Debug)]
pub(crate) struct ParticlePipelines {
    /// The spheres: opaque, depth-tested and depth-writing, back faces culled.
    pub(crate) spheres: wgpu::RenderPipeline,
    /// The sparks in `blend`, each pass in draw order (a halo's first): depth-tested, no depth
    /// write.
    pub(crate) sparks: Vec<wgpu::RenderPipeline>,
    /// The smoke columns' discs: depth-tested, no depth write, blended premultiplied over the
    /// colour, read from the spheres' instance layout.
    /// `None` unless smoke draws as billboards.
    pub(crate) smoke_cards: Option<wgpu::RenderPipeline>,
    /// Under cel shading, the smoke discs' opacity alone, drawn into the ink mask.
    pub(crate) smoke_cover: Option<wgpu::RenderPipeline>,
    /// The spinning rotors' blended triangles (`crate::rotors`): depth-tested, no depth write,
    /// premultiplied over, both faces.
    pub(crate) rotors: wgpu::RenderPipeline,
}

/// [`ParticlePipelines`] over the scene's camera and palette `groups` and colour `targets` (the
/// colour target, then the plane when the pass has one), depth-tested from `base_depth`, with
/// only `blend`'s spark pipelines built.
#[expect(clippy::too_many_arguments, reason = "one pass's pipelines")]
pub(super) fn particle_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    groups: [&wgpu::BindGroupLayout; 2],
    targets: &[Option<wgpu::ColorTargetState>],
    base_depth: &wgpu::DepthStencilState,
    sparks: Option<SparkBlend>,
    smoke_cards: bool,
    cel: bool,
) -> ParticlePipelines {
    let [camera, palette] = groups;
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_modern_particle_pipeline_layout"),
        bind_group_layouts: &[Some(camera), Some(palette)],
        immediate_size: 0,
    });
    let plane = targets.len() > 1;
    let add = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    // The colour target blended by `blend`, the plane left alone.
    let blended = |blend: wgpu::BlendState| {
        let mut out = targets.to_vec();
        if let Some(Some(colour)) = out.first_mut() {
            colour.blend = Some(blend);
        }
        if let Some(Some(plane)) = out.get_mut(1) {
            plane.write_mask = wgpu::ColorWrites::empty();
        }
        out
    };
    let added = blended(wgpu::BlendState {
        color: add,
        alpha: add,
    });
    // Premultiplied over; the target's alpha, the bloom mask, kept.
    let over = blended(wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    });
    // Premultiplied over, alpha included: an `over` spark's white core adds itself to the mask.
    let over_emitter = blended(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
    let sphere_buffers = [
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<crate::particles::SphereVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<crate::particles::SphereInstance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Uint32x4],
        }),
    ];
    let spark_buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: size_of::<crate::particles::SparkInstance>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4],
    })];
    let pick = |main: &'static str, with_plane: &'static str| if plane { with_plane } else { main };
    let spheres = create_pipeline(
        device,
        "stunt_modern_particle_sphere_pipeline",
        Some(&layout),
        vertex_state(shader, "vs_modern_particle", &sphere_buffers),
        fragment_state(
            shader,
            pick("fs_modern_particle", "fs_modern_particle_plane"),
            targets,
        ),
        wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..primitive_state(wgpu::PrimitiveTopology::TriangleList)
        },
        base_depth.clone(),
    );
    let spark = |label: &str, vertex: &str, fragment: &str, colour: &[Option<_>]| {
        let plane_entry = format!("{fragment}_plane");
        create_pipeline(
            device,
            label,
            Some(&layout),
            vertex_state(shader, vertex, &spark_buffers),
            fragment_state(shader, if plane { &plane_entry } else { fragment }, colour),
            primitive_state(wgpu::PrimitiveTopology::TriangleStrip),
            wgpu::DepthStencilState {
                depth_write_enabled: Some(false),
                ..base_depth.clone()
            },
        )
    };
    let added_spark = || {
        spark(
            "stunt_modern_particle_spark_pipeline",
            "vs_modern_spark",
            "fs_modern_spark",
            &added,
        )
    };
    let sparks = match sparks {
        Some(SparkBlend::Added) => vec![added_spark()],
        Some(SparkBlend::Over) => vec![spark(
            "stunt_modern_particle_spark_over_pipeline",
            "vs_modern_spark",
            "fs_modern_spark_over",
            &over_emitter,
        )],
        Some(SparkBlend::Halo) => vec![
            spark(
                "stunt_modern_particle_spark_halo_pipeline",
                "vs_modern_spark_halo",
                "fs_modern_spark_halo",
                &over,
            ),
            added_spark(),
        ],
        Some(SparkBlend::Hot) => vec![spark(
            "stunt_modern_particle_spark_hot_pipeline",
            "vs_modern_spark",
            "fs_modern_spark_hot",
            &added,
        )],
        None => Vec::new(),
    };
    let card_buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: size_of::<crate::particles::SphereInstance>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Uint32x4],
    })];
    let smoke_cover = (smoke_cards && cel).then(|| {
        create_pipeline(
            device,
            "stunt_modern_smoke_cover_pipeline",
            Some(&layout),
            vertex_state(shader, "vs_modern_smoke_card", &card_buffers),
            fragment_state(
                shader,
                "fs_modern_smoke_card_cover",
                &[Some(wgpu::ColorTargetState {
                    format: super::INK_MASK_FORMAT,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::RED,
                })],
            ),
            primitive_state(wgpu::PrimitiveTopology::TriangleStrip),
            wgpu::DepthStencilState {
                depth_write_enabled: Some(false),
                ..base_depth.clone()
            },
        )
    });
    let smoke_cards = smoke_cards.then(|| {
        create_pipeline(
            device,
            "stunt_modern_smoke_card_pipeline",
            Some(&layout),
            vertex_state(shader, "vs_modern_smoke_card", &card_buffers),
            fragment_state(
                shader,
                pick("fs_modern_smoke_card", "fs_modern_smoke_card_plane"),
                &over,
            ),
            primitive_state(wgpu::PrimitiveTopology::TriangleStrip),
            wgpu::DepthStencilState {
                depth_write_enabled: Some(false),
                ..base_depth.clone()
            },
        )
    });
    let rotor_buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: size_of::<crate::particles::RotorVertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Uint32x4],
    })];
    let rotors = create_pipeline(
        device,
        "stunt_modern_rotor_pipeline",
        Some(&layout),
        vertex_state(shader, "vs_modern_rotor", &rotor_buffers),
        fragment_state(
            shader,
            pick("fs_modern_rotor", "fs_modern_rotor_plane"),
            &over,
        ),
        primitive_state(wgpu::PrimitiveTopology::TriangleList),
        wgpu::DepthStencilState {
            depth_write_enabled: Some(false),
            ..base_depth.clone()
        },
    );
    ParticlePipelines {
        spheres,
        sparks,
        smoke_cards,
        smoke_cover,
        rotors,
    }
}
