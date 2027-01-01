//! The modern look's soft ground shadow.
//!
//! PLAYONE fills an actor's shadow in palette index 0. The modern look keeps that shadow's
//! shape and place but draws it as a see-through darkening with a soft edge, which a blend in
//! the main pass cannot do: the shadow is the whole shape flattened, so its polygons overlap and
//! would darken twice, and the soft edge belongs to their union, not to each triangle.
//! So the main pass writes a shadow to the plane alone (`pipeline::RenderPipelines::shadow_pipeline`),
//! keeping the index, layer and shape planes the parity look's; a mask pass then draws the
//! union into a mask against the main pass's depth, widening a box round the pixels it shades,
//! with the shadow's whole footprint and the pixels of the actors that cast one beside it
//! (`fs_modern_shadow_mask` and `fs_modern_shadow_clear` in `mode13h.wgsl`); and two passes over that box, widened by the filter's reach, filter the mask with a
//! small tent spaced in Mode 13h pixels, along x into a second mask and then along y, the second
//! multiplying the colour by `1 - 0.5 m` except on a caster's own pixels (`shadow.wgsl`). The box keeps their cost to the
//! shadows' share of the view. A frame with no shadow encodes none of the passes, and none run
//! under `--sun-shadows` ([`crate::ModernEffects::sun_shadows`]), whose sun maps shade the
//! ground in the main pass instead.
//!
//! Viewer-only, like the rest of the modern look: never scored or stored (`docs/SPEC.md` `[I3]`).

use crate::camera::CameraGpuResources;
use crate::palette::PaletteLut;
use crate::pipeline::{
    InstancedPipelines, SHADOW_BOX_SIZE, SHADOW_MASK_FORMAT, ShadowPipelines, SpritePipelines,
};
use crate::scene_renderer::SceneRenderer;

/// The shadow masks of one target size, the box round their shadows and their bind groups.
pub(super) struct ShadowMask {
    width: u32,
    height: u32,
    /// The shadows' union, from the mask pass.
    mask: wgpu::TextureView,
    /// The mask filtered along x, from the blur pass.
    blurred: wgpu::TextureView,
    /// `shadow_box` in `mode13h.wgsl`, cleared before each mask pass.
    shadow_box: wgpu::Buffer,
    /// The mask pass's `@group(3)`: the box.
    box_bind_group: wgpu::BindGroup,
    /// The blur pass's `@group(1)`: the mask, the sampler and the box.
    blur_bind_group: wgpu::BindGroup,
    /// The composite's `@group(1)`: the blurred mask, the sampler and the box.
    composite_bind_group: wgpu::BindGroup,
}

impl ShadowMask {
    /// Masks of `width` x `height` pixels, bound for `shadows`.
    fn new(device: &wgpu::Device, shadows: &ShadowPipelines, width: u32, height: u32) -> Self {
        let texture = |label| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: SHADOW_MASK_FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        let mask = texture("stunt_shadow_mask");
        let blurred = texture("stunt_shadow_mask_blurred");
        let shadow_box = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_shadow_box"),
            size: SHADOW_BOX_SIZE.map_or(16, wgpu::BufferSize::get),
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::UNIFORM
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let no_corner = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_shadow_no_corner"),
            size: size_of::<crate::gouraud::GpuCorner>() as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let box_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_shadow_box_bind_group"),
            layout: &shadows.box_layout,
            entries: &[
                // One zeroed Gouraud corner for `vs_modern`; the mask passes read no shade.
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: no_corner.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: shadow_box.as_entire_binding(),
                },
            ],
        });
        let filter_bind_group = |label, input: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &shadows.mask_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(input),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&shadows.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: shadow_box.as_entire_binding(),
                    },
                ],
            })
        };
        let blur_bind_group = filter_bind_group("stunt_shadow_blur_bind_group", &mask);
        let composite_bind_group = filter_bind_group("stunt_shadow_composite_bind_group", &blurred);
        Self {
            width,
            height,
            mask,
            blurred,
            shadow_box,
            box_bind_group,
            blur_bind_group,
            composite_bind_group,
        }
    }
}

/// The target one frame's shadow passes draw over.
pub(crate) struct ShadowTarget<'a> {
    /// The colour attachment the main pass drew.
    pub(crate) color: &'a wgpu::TextureView,
    /// The main pass's depth attachment, stored.
    pub(crate) depth: &'a wgpu::TextureView,
    /// The target's size in pixels.
    pub(crate) size: (u32, u32),
    /// The main pass's viewport, `[x, y, width, height]` in target pixels.
    pub(crate) viewport: [f32; 4],
    /// The rectangle the passes may change, `[x, y, width, height]` in target pixels.
    pub(crate) scissor: [u32; 4],
    /// The post chain's ink mask, under cel shading.
    pub(crate) ink_mask: Option<&'a wgpu::TextureView>,
}

impl ShadowTarget<'_> {
    /// A pass over `view`, cleared to zero, or loaded when `clear` is false, with the main
    /// pass's depth loaded when `depth`, its viewport and scissor set.
    pub(crate) fn begin<'e>(
        &self,
        encoder: &'e mut wgpu::CommandEncoder,
        label: &str,
        view: &wgpu::TextureView,
        clear: bool,
        depth: bool,
    ) -> wgpu::RenderPass<'e> {
        let load = if clear {
            wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
        } else {
            wgpu::LoadOp::Load
        };
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: depth.then_some(wgpu::RenderPassDepthStencilAttachment {
                view: self.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let [x, y, w, h] = self.viewport;
        rpass.set_viewport(x, y, w, h, 0.0, 1.0);
        let [sx, sy, sw, sh] = self.scissor;
        rpass.set_scissor_rect(sx, sy, sw, sh);
        rpass
    }
}

/// Encodes the shadow passes after the main pass and returns the blackout mask for night lamps.
/// `masks` keeps the masks between frames and is replaced when the target's size changes.
#[expect(
    clippy::too_many_arguments,
    reason = "the passes read every resource the main pass drew with"
)]
pub(super) fn encode<'a>(
    encoder: &mut wgpu::CommandEncoder,
    device: &wgpu::Device,
    shadows: Option<&ShadowPipelines>,
    sprites: Option<&SpritePipelines>,
    instanced: Option<&InstancedPipelines>,
    masks: &'a mut Option<ShadowMask>,
    target: &ShadowTarget<'_>,
    scene: &SceneRenderer,
    camera_resources: &CameraGpuResources,
    palette: &PaletteLut,
) -> Option<&'a wgpu::TextureView> {
    let shadows = shadows?;
    let soft_shadows = camera_resources.casting_sun().is_none() && scene.has_shadows();
    let blackouts = camera_resources.night_share() > 0.0 && scene.has_blackouts();
    if !soft_shadows && !blackouts {
        return None;
    }
    let (width, height) = target.size;
    if masks
        .as_ref()
        .is_none_or(|masks| (masks.width, masks.height) != (width, height))
    {
        *masks = Some(ShadowMask::new(device, shadows, width, height));
    }
    let masks = masks.as_ref()?;
    encoder.clear_buffer(&masks.shadow_box, 0, None);
    {
        let mut rpass = target.begin(encoder, "stunt_shadow_mask_pass", &masks.mask, true, true);
        rpass.set_bind_group(0, &camera_resources.bind_group, &[]);
        rpass.set_bind_group(1, &palette.bind_group, &[]);
        rpass.set_bind_group(3, &masks.box_bind_group, &[]);
        scene.draw_shadow_mask(
            &mut rpass,
            shadows,
            sprites,
            instanced,
            &masks.box_bind_group,
            soft_shadows,
            blackouts,
        );
    }
    if !soft_shadows {
        return Some(&masks.mask);
    }
    // Each filter pass covers the box widened by the filter's reach (`vs_shadow_composite`);
    // the blurred mask is cleared, so the composite reads zero past what the first pass drew.
    for (label, view, clear, pipeline, bind_group) in [
        (
            "stunt_shadow_blur_pass",
            &masks.blurred,
            true,
            &shadows.blur,
            &masks.blur_bind_group,
        ),
        (
            "stunt_shadow_composite_pass",
            target.color,
            false,
            &shadows.composite,
            &masks.composite_bind_group,
        ),
    ] {
        let mut rpass = target.begin(encoder, label, view, clear, false);
        rpass.set_pipeline(pipeline);
        rpass.set_bind_group(0, &camera_resources.bind_group, &[]);
        rpass.set_bind_group(1, bind_group, &[]);
        rpass.draw(0..6, 0..1);
    }
    blackouts.then_some(&masks.mask)
}
