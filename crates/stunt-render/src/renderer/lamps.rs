//! The modern look's lamp glow.
//!
//! In the modern look an `OP_DOT` lamp is a disc whose centre takes white (`lamp_core` in
//! `mode13h.wgsl`). The main pass draws only the disc's opaque core; a pass after it lays the
//! light round the core over whatever the scene left behind the lamp, out to the disc's rim
//! (`vs_modern_lamp` and `fs_modern_lamp_glow`). Blending the glow in the main pass cannot do
//! this: a glow fragment there either writes depth, so whatever draws later behind the lamp is
//! hidden under its faint rim (dark rings round LOCATION's bridge lamps over the ocean), or
//! writes none, and the lamp is lost under what draws later. The pass reads the main pass's depth
//! as a texture rather than testing against it: a lamp whose centre the scene hides takes no
//! glow, and the rest of a glow is hidden only by what stands more than a tenth of the lamp's
//! distance in front of it (`LAMP_GLOW_REACH`), not by the ground it sits on. It runs after the
//! ground shadow's composite, so a shadow does not darken a glow, and before the post chain,
//! whose bloom takes it.
//!
//! At night the same pass first lays each world lamp's pool on the surface below it (#2503,
//! `vs_modern_lamp_pool` and `fs_modern_lamp_pool`), found from the same depth, screened over
//! the scene so it reads without the bloom; by day it is not encoded at all. An actor's lamps, a
//! plane's or a car's running lights, lay none: they would flood the actor and the ground below.
//! Under `--lamp-lights` a scene with open-model lamps lays no pool: its lamps light their
//! surroundings instead (`lamp_light`).
//!
//! Viewer-only, like the rest of the modern look: never scored or stored (`docs/SPEC.md` `[I3]`).

use crate::camera::CameraGpuResources;
use crate::palette::PaletteLut;
use crate::pipeline::RenderPipelines;
use crate::scene_renderer::SceneRenderer;

use super::shadow::ShadowTarget;

/// Whether the lamps lay their night pools (`fs_modern_lamp_pool`) at night share
/// `night_share` (`modern.fill.w`): only at night, so a day frame encodes nothing new, and not
/// when the scene's lamps light their surroundings themselves (`lamp_lights`,
/// [`SceneRenderer::lights_lamps`]).
pub(crate) fn lamp_pools_on(night_share: f32, lamp_lights: bool) -> bool {
    night_share > 0.0 && !lamp_lights
}

/// Encodes the lamp glow pass over `target` on `encoder` when the look has one, the lamps' night
/// pools first when [`lamp_pools_on`]; otherwise encodes nothing. The pass has no depth
/// attachment: it reads `target`'s depth as a texture.
pub(super) fn encode(
    encoder: &mut wgpu::CommandEncoder,
    device: &wgpu::Device,
    pipelines: &RenderPipelines,
    target: &ShadowTarget<'_>,
    scene: &SceneRenderer,
    camera_resources: &CameraGpuResources,
    palette: &PaletteLut,
) {
    let Some(glow) = pipelines.lamp_glow.as_ref() else {
        return;
    };
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("stunt_lamp_glow_bind_group"),
        layout: &glow.layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: glow.no_corner.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(target.depth),
            },
        ],
    });
    let mut rpass = target.begin(encoder, "stunt_lamp_glow_pass", target.color, false, false);
    if lamp_pools_on(camera_resources.night_share(), scene.lights_lamps()) {
        scene.draw_lamp_glow(
            &mut rpass,
            &glow.pool,
            &bind_group,
            camera_resources,
            palette,
            true,
        );
    }
    scene.draw_lamp_glow(
        &mut rpass,
        &glow.pipeline,
        &bind_group,
        camera_resources,
        palette,
        false,
    );
}

#[cfg(test)]
mod tests {
    use super::lamp_pools_on;

    #[test]
    fn pools_are_encoded_only_at_night_and_without_lamp_lights() {
        assert!(
            !lamp_pools_on(0.0, false),
            "a day frame encodes no pool, so it stays byte-identical"
        );
        assert!(lamp_pools_on(0.01, false));
        assert!(lamp_pools_on(1.0, false));
        assert!(!lamp_pools_on(1.0, true), "lamp lights replace the pools");
    }
}
