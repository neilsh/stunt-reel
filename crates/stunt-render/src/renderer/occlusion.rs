//! The modern look's ambient occlusion (`--ambient-occlusion`, #3153).
//!
//! The sky fill would light the foot of a wall as brightly as open ground. Two passes ahead of
//! the main one find how much of the sky each facet sees: the opaque scene's depth and facet
//! normals (`vs_occlusion_depth`), then a horizon search over them into an openness image
//! (`fs_occlusion_search` in `mode13h.wgsl`). The main pass averages that image round each pixel,
//! over the texels on the pixel's own facet, and scales only the sky fill of its light by it, so
//! sunlit colour, lamps, sprites, smoke and the sky are left as they are and fog and haze fade
//! the darkening with distance. Nothing carries over between frames.
//!
//! Viewer-only, like the rest of the modern look: never scored or stored (`docs/SPEC.md` `[I3]`).

use crate::camera::CameraGpuResources;
use crate::palette::PaletteLut;
use crate::pipeline::{
    OCCLUSION_DEPTH_FORMAT, OCCLUSION_FORMAT, OCCLUSION_NORMAL_FORMAT, OcclusionPipelines,
    RenderPipelines,
};
use crate::scene_renderer::SceneRenderer;

/// One view's occlusion images, `size` pixels, and the bind group the search reads them by.
#[derive(Debug)]
pub(crate) struct OcclusionTargets {
    size: [u32; 2],
    open: wgpu::TextureView,
    depth: wgpu::TextureView,
    normal: wgpu::TextureView,
    search_bind_group: wgpu::BindGroup,
}

/// The openness, depth and normal images of `size` pixels, in binding order (6, 7, 8).
pub(crate) fn occlusion_views(device: &wgpu::Device, size: [u32; 2]) -> [wgpu::TextureView; 3] {
    [
        ("stunt_occlusion_openness", OCCLUSION_FORMAT),
        ("stunt_occlusion_depth", OCCLUSION_DEPTH_FORMAT),
        ("stunt_occlusion_normals", OCCLUSION_NORMAL_FORMAT),
    ]
    .map(|(label, format)| {
        device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: size[0].max(1),
                    height: size[1].max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
            .create_view(&wgpu::TextureViewDescriptor::default())
    })
}

/// Makes `camera`'s occlusion images reach the far corner of the view rectangle `view`
/// (`[x, y, width, height]`), replacing them and its bind group when the size changed.
fn prepare(device: &wgpu::Device, camera: &mut CameraGpuResources, view: [f32; 4]) {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a view rectangle is whole, non-negative target pixels"
    )]
    let size = [
        (view[0] + view[2]).ceil() as u32,
        (view[1] + view[3]).ceil() as u32,
    ];
    if camera
        .occlusion
        .as_ref()
        .is_some_and(|held| held.size == size)
    {
        return;
    }
    let [open, depth, normal] = occlusion_views(device, size);
    // The search writes `open`, so its group names that binding's stand-in.
    let [no_open, _, _] = camera.no_occlusion();
    let search_bind_group = camera.occlusion_bind_group(device, [no_open, &depth, &normal]);
    camera.bind_group = camera.occlusion_bind_group(device, [&open, &depth, &normal]);
    camera.occlusion = Some(OcclusionTargets {
        size,
        open,
        depth,
        normal,
        search_bind_group,
    });
}

/// Draws the occlusion passes of the view rectangle `view` and submits them ahead of the
/// frame's own passes, when `camera` takes occlusion ([`CameraGpuResources::occluding`]);
/// otherwise does nothing.
#[expect(
    clippy::too_many_arguments,
    reason = "the passes read every resource the main pass draws with"
)]
pub(super) fn encode(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    camera: &mut CameraGpuResources,
    pipelines: Option<&OcclusionPipelines>,
    scene_pipelines: &RenderPipelines,
    scene: &SceneRenderer,
    palette: &PaletteLut,
    view: [f32; 4],
) {
    let Some(pipelines) = pipelines.filter(|_| camera.occluding()) else {
        return;
    };
    prepare(device, camera, view);
    let Some(targets) = &camera.occlusion else {
        return;
    };
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("stunt_occlusion_encoder"),
    });
    let [x, y, width, height] = view;
    {
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stunt_occlusion_depth_pass"),
            color_attachments: &[Some(attachment(
                &targets.normal,
                wgpu::Color {
                    r: 0.5,
                    g: 0.5,
                    b: 0.5,
                    a: 0.0,
                },
            ))],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations {
                    // Depth is reversed (ADR 0054): 0 is farthest.
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rpass.set_viewport(x, y, width, height, 0.0, 1.0);
        rpass.set_bind_group(0, &camera.bare_bind_group, &[]);
        scene.draw_occlusion_depth(&mut rpass, pipelines, scene_pipelines, palette);
    }
    {
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stunt_occlusion_search_pass"),
            color_attachments: &[Some(attachment(&targets.open, wgpu::Color::WHITE))],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rpass.set_viewport(x, y, width, height, 0.0, 1.0);
        rpass.set_pipeline(&pipelines.search);
        rpass.set_bind_group(0, &targets.search_bind_group, &[]);
        rpass.draw(0..3, 0..1);
    }
    queue.submit(std::iter::once(encoder.finish()));
}

/// A colour attachment on `view` cleared to `colour` and kept.
fn attachment(
    view: &wgpu::TextureView,
    colour: wgpu::Color,
) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view,
        resolve_target: None,
        depth_slice: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(colour),
            store: wgpu::StoreOp::Store,
        },
    }
}
