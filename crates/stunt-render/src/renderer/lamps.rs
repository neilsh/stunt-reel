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
//! At night the world's lamps also light their surroundings, in one of two ways; by day neither
//! is encoded. An actor's lamps, a plane's or a car's running lights, do neither: they would
//! flood the actor and the ground below.
//!
//! By default the summed light pool (#2489): each lamp adds its light to an off-screen image in a
//! pass of its own, on the surfaces facing it (`fs_modern_lamp_light`), and the image then lays
//! that light over the scene before the glows (`lamp_light.wgsl`), with a shoulder that keeps
//! pale surfaces from burning out, which is why it reads a copy of the scene. Nothing blocks a
//! lamp's light, so it passes through walls.
//!
//! With lamp light off, the glow pass first lays each lamp's pool on the surface below it (#2503,
//! `vs_modern_lamp_pool` and `fs_modern_lamp_pool`), found from the same depth, screened over
//! the scene so it reads without the bloom.
//! The shadow mask's alpha keeps both kinds of light and the glow off visible blackouts.
//!
//! Viewer-only, like the rest of the modern look: never scored or stored (`docs/SPEC.md` `[I3]`).

use crate::camera::CameraGpuResources;
use crate::palette::PaletteLut;
use crate::pipeline::{LAMP_LIGHT_FORMAT, LampLightPipelines, RenderPipelines};
use crate::scene_renderer::SceneRenderer;

use super::shadow::ShadowTarget;

/// The summed light pool's light image and copy of the scene, at least as large as any target
/// drawn with them, and their bind group.
pub(super) struct LampImage {
    size: (u32, u32),
    view: wgpu::TextureView,
    scene: wgpu::Texture,
    bind_group: wgpu::BindGroup,
}

impl LampImage {
    /// An image of `size` pixels and a scene copy of colour `format`, bound for `light`.
    fn new(
        device: &wgpu::Device,
        light: &LampLightPipelines,
        size: (u32, u32),
        format: wgpu::TextureFormat,
    ) -> Self {
        let texture = |label, format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let view = texture(
            "stunt_lamp_light_image",
            LAMP_LIGHT_FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        )
        .create_view(&wgpu::TextureViewDescriptor::default());
        let scene = texture(
            "stunt_lamp_light_scene_copy",
            format,
            wgpu::TextureUsages::COPY_DST,
        );
        let scene_view = scene.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_lamp_light_image_bind_group"),
            layout: &light.image_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&scene_view),
                },
            ],
        });
        Self {
            size,
            view,
            scene,
            bind_group,
        }
    }
}

/// Whether the lamps lay their night pools (`fs_modern_lamp_pool`) at night share
/// `night_share` (`modern.fill.w`): only at night, so a day frame encodes nothing new, and not
/// when the summed light pool (`lamp_lights`) takes their place.
pub(crate) fn lamp_pools_on(night_share: f32, lamp_lights: bool) -> bool {
    night_share > 0.0 && !lamp_lights
}

/// Encodes the lamp glow pass over `target` on `encoder` when the look has one, with the lamps'
/// night light first: their pools when [`lamp_pools_on`], else at night the summed light pool.
/// Otherwise encodes nothing. No pass has a depth attachment: they read `target`'s depth as a
/// texture. `image` keeps the light image between frames and is replaced when a target outgrows
/// it, so an inset's smaller target shares the main view's.
#[expect(
    clippy::too_many_arguments,
    reason = "the passes read every resource the main pass drew with"
)]
pub(super) fn encode(
    encoder: &mut wgpu::CommandEncoder,
    device: &wgpu::Device,
    pipelines: &RenderPipelines,
    image: &mut Option<LampImage>,
    target: &ShadowTarget<'_>,
    scene: &SceneRenderer,
    camera_resources: &CameraGpuResources,
    palette: &PaletteLut,
    blackout: Option<&wgpu::TextureView>,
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
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(blackout.unwrap_or(&glow.no_blackout)),
            },
        ],
    });
    if let Some(light) = &glow.light
        && camera_resources.night_share() > 0.0
    {
        let (width, height) = target.size;
        let held = image.as_ref().map_or((0, 0), |image| image.size);
        if held.0 < width || held.1 < height {
            *image = None;
        }
        let image = image.get_or_insert_with(|| {
            LampImage::new(
                device,
                light,
                (held.0.max(width), held.1.max(height)),
                target.color.texture().format(),
            )
        });
        {
            let mut rpass =
                target.begin(encoder, "stunt_lamp_light_pass", &image.view, true, false);
            scene.draw_lamp_glow(
                &mut rpass,
                &light.patch,
                &bind_group,
                camera_resources,
                palette,
                true,
            );
        }
        // The apply pass reads the scene it writes over, so it reads a copy. The target is the
        // post chain's scene texture, never a window surface (`PostChain::open`).
        encoder.copy_texture_to_texture(
            target.color.texture().as_image_copy(),
            image.scene.as_image_copy(),
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let mut rpass = target.begin(
            encoder,
            "stunt_lamp_light_apply_pass",
            target.color,
            false,
            false,
        );
        rpass.set_pipeline(&light.apply);
        rpass.set_bind_group(0, &image.bind_group, &[]);
        rpass.draw(0..3, 0..1);
    }
    let mut rpass = target.begin(encoder, "stunt_lamp_glow_pass", target.color, false, false);
    if lamp_pools_on(camera_resources.night_share(), glow.light.is_some()) {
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
