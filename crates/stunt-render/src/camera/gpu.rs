//! GPU resources: the material buffer, sun maps, bind groups and [`CameraGpuResources`].

use std::mem::offset_of;

use glam::{Mat4, Vec3};
use stunt_core::contracts::{
    Activation, GroundKind, MATERIAL_SLOTS, MaterialTable, PaletteControls, Sheen, WindowMode,
};

use super::modern::linear_light;
use super::{CameraController, CameraUniform, ModernUniform, Projection, SUN_CASCADES, SunShadows};
use crate::renderer::{Look, ModernEffects, SunPreset};
use crate::sprite_light::SpriteLights;

/// One slot of `FaceMaterials` (`mode13h.wgsl`): the linear light a face adds, times its strength,
/// then `[1 when it always glows, 1 for a window grid and 2 for a pane, the ground kind, the
/// sheen]`, the kind 0 (by colour) to 5 (water) in the order of [`GroundKind`] and the sheen 0
/// (matt) to 3 (paint) in the order of [`Sheen`].
type GpuMaterial = [[f32; 4]; 2];

/// `table` as `mode13h.wgsl`'s `FaceMaterials` holds it, the slots past its end dark.
fn gpu_materials(table: &MaterialTable) -> [GpuMaterial; MATERIAL_SLOTS] {
    let mut slots = [[[0.0; 4]; 2]; MATERIAL_SLOTS];
    for (slot, m) in slots.iter_mut().zip(table.slots()) {
        let [r, g, b] = m.colour.map(|c| c * m.strength);
        let always = match m.activation {
            Activation::NightGated => 0.0,
            Activation::Always => 1.0,
        };
        let window = match m.window {
            WindowMode::None => 0.0,
            WindowMode::Grid => 1.0,
            WindowMode::Glass => 2.0,
        };
        let ground = match m.ground {
            GroundKind::ByColour => 0.0,
            GroundKind::Plain => 1.0,
            GroundKind::Grass => 2.0,
            GroundKind::Sand => 3.0,
            GroundKind::Tarmac => 4.0,
            GroundKind::Water => 5.0,
        };
        let sheen = match m.sheen {
            Sheen::Matt => 0.0,
            Sheen::Metal => 1.0,
            Sheen::Glass => 2.0,
            Sheen::Paint => 3.0,
        };
        *slot = [[r, g, b, 0.0], [always, window, ground, sheen]];
    }
    slots
}

/// The uniform buffer holding `table`, which a renderer's cameras share
/// ([`CameraGpuResources::new`]).
#[expect(
    clippy::expect_used,
    reason = "the buffer is created with `mapped_at_creation: true`, so its range is mapped"
)]
pub(crate) fn material_buffer(device: &wgpu::Device, table: &MaterialTable) -> wgpu::Buffer {
    let slots = gpu_materials(table);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("stunt_material_uniform_buffer"),
        size: size_of_val(&slots) as u64,
        usage: wgpu::BufferUsages::UNIFORM,
        mapped_at_creation: true,
    });
    buffer
        .slice(..)
        .get_mapped_range_mut()
        .expect("the material uniform buffer is mapped at creation")
        .copy_from_slice(bytemuck::bytes_of(&slots));
    buffer.unmap();
    buffer
}

/// GPU-resident buffer and bind group manager for camera uniforms.
#[derive(Debug)]
pub(crate) struct CameraGpuResources {
    /// Uniform buffer containing `CameraUniform`.
    pub(crate) buffer: wgpu::Buffer,
    /// Uniform buffer containing `ModernUniform`, bound for every look and read by the modern one
    /// and, for its view, by every look's outline brush.
    pub(crate) modern_buffer: wgpu::Buffer,
    /// The scene's materials ([`material_buffer`]), read by the modern look.
    pub(crate) materials: wgpu::Buffer,
    /// The look the renderer draws in; every look but [`Look::Mode13h`] refreshes `modern_buffer`
    /// all but its view, which every look writes ([`Self::upload_view`]).
    look: Look,
    /// The finish the modern look applies; both off for any other look.
    effects: ModernEffects,
    /// Bind group layout for `@group(0) @binding(0)` and `@binding(1)`, the sun shadow map
    /// and its comparison sampler at `@binding(2)` and `@binding(3)`, the materials at
    /// `@binding(5)`, and the occlusion views at `@binding(6)` to `@binding(8)`.
    pub(crate) bind_group_layout: wgpu::BindGroupLayout,
    /// The main pass's bind group, naming [`Self::occlusion`]'s views when there are any.
    pub(crate) bind_group: wgpu::BindGroup,
    /// [`Self::bind_group`] with the occlusion stand-ins, for the pass that draws the depth and
    /// normals the occlusion is found from.
    pub(crate) bare_bind_group: wgpu::BindGroup,
    map_view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    no_occlusion: [wgpu::TextureView; 3],
    /// The view's occlusion targets, made at its first occluded frame.
    pub(crate) occlusion: Option<crate::renderer::OcclusionTargets>,
    /// [`Self::occluding`].
    occluding: std::cell::Cell<bool>,
    /// The sun shadow maps when the modern look has `--sun-shadows` ([`ModernEffects::sun_shadows`]).
    pub(crate) sun: Option<SunMap>,
    /// [`Self::night_share`].
    night_share: std::cell::Cell<f32>,
}

/// The sun shadow maps' depth targets and the bind groups their depth passes draw with, near
/// to far.
#[derive(Debug)]
pub(crate) struct SunMap {
    /// Their size and reach.
    pub(crate) shadows: SunShadows,
    /// Each map, a layer of one texture, as its depth pass's attachment.
    pub(crate) views: [wgpu::TextureView; SUN_CASCADES],
    /// Each map's matrix, `sun_cascade` in `mode13h.wgsl`.
    buffers: [wgpu::Buffer; SUN_CASCADES],
    /// The depth passes' `@group(0)`: a map's matrix alone at `@binding(4)`, so a pass never
    /// binds the maps it draws into.
    pub(crate) layout: wgpu::BindGroupLayout,
    /// Each map's bind group of [`Self::layout`].
    pub(crate) bind_groups: [wgpu::BindGroup; SUN_CASCADES],
    /// Whether the last [`CameraGpuResources::upload_look`] had a sun high enough to cast.
    casting: std::cell::Cell<bool>,
    /// Each map's matrix as the last [`CameraGpuResources::upload_look`] wrote it.
    matrices: std::cell::Cell<[Mat4; SUN_CASCADES]>,
}

impl SunMap {
    /// [`Self::layout`], for a caller that wants the depth passes' pipelines and no maps.
    pub(crate) fn create_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stunt_sun_depth_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        })
    }

    /// Each map's matrix from eye-relative position to its clip space, near to far, as the last
    /// [`CameraGpuResources::upload_look`] wrote it.
    pub(crate) fn clips(&self) -> [Mat4; SUN_CASCADES] {
        self.matrices.get()
    }
}

/// What a camera bind group names besides the occlusion views.
struct CameraBindings<'a> {
    layout: &'a wgpu::BindGroupLayout,
    buffer: &'a wgpu::Buffer,
    modern_buffer: &'a wgpu::Buffer,
    map_view: &'a wgpu::TextureView,
    sampler: &'a wgpu::Sampler,
    materials: &'a wgpu::Buffer,
}

impl CameraBindings<'_> {
    fn bind(
        &self,
        device: &wgpu::Device,
        [open, depth, normal]: [&wgpu::TextureView; 3],
    ) -> wgpu::BindGroup {
        let view = wgpu::BindingResource::TextureView;
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_camera_bind_group"),
            layout: self.layout,
            entries: &[
                entry(0, self.buffer.as_entire_binding()),
                entry(1, self.modern_buffer.as_entire_binding()),
                entry(2, view(self.map_view)),
                entry(3, wgpu::BindingResource::Sampler(self.sampler)),
                entry(5, self.materials.as_entire_binding()),
                entry(6, view(open)),
                entry(7, view(depth)),
                entry(8, view(normal)),
            ],
        })
    }
}

/// Each sun map's layer of the maps' texture, near to far.
const SUN_LAYERS: [u32; SUN_CASCADES] = [0, 1, 2];

/// The sun shadow map's format.
pub(crate) const SUN_MAP_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

impl CameraGpuResources {
    /// Creates the bind group layout for `@group(0) @binding(0) var<uniform> camera: CameraUniform;`.
    pub(crate) fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        let texture = |binding, sample_type| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let [camera, modern] = [0, 1].map(|binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        });
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stunt_camera_uniform_layout"),
            entries: &[
                camera,
                modern,
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
                // Binding 4 is the sun depth passes' own ([`SunMap::layout`]).
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(size_of::<
                            [GpuMaterial; MATERIAL_SLOTS],
                        >() as u64),
                    },
                    count: None,
                },
                // Ambient occlusion (`--ambient-occlusion`, `renderer::occlusion`): the openness
                // the main pass looks up, and the depth and facet normals it was found from.
                texture(6, wgpu::TextureSampleType::Float { filterable: false }),
                texture(7, wgpu::TextureSampleType::Depth),
                texture(8, wgpu::TextureSampleType::Float { filterable: false }),
            ],
        })
    }

    /// A camera bind group naming `occlusion`'s openness, depth and normal views.
    pub(crate) fn occlusion_bind_group(
        &self,
        device: &wgpu::Device,
        occlusion: [&wgpu::TextureView; 3],
    ) -> wgpu::BindGroup {
        CameraBindings {
            layout: &self.bind_group_layout,
            buffer: &self.buffer,
            modern_buffer: &self.modern_buffer,
            map_view: &self.map_view,
            sampler: &self.sampler,
            materials: &self.materials,
        }
        .bind(device, occlusion)
    }

    /// The openness, depth and normal stand-ins: one texel each.
    pub(crate) fn no_occlusion(&self) -> [&wgpu::TextureView; 3] {
        self.no_occlusion.each_ref()
    }

    /// Whether the last [`Self::upload_look`] left the frame to take ambient occlusion: the
    /// modern look with [`ModernEffects::ambient_occlusion`] through a perspective lens.
    pub(crate) fn occluding(&self) -> bool {
        self.occluding.get()
    }

    /// The look the renderer draws in.
    #[must_use]
    pub(crate) fn look(&self) -> Look {
        self.look
    }

    /// Instantiates buffer and bind group on the device, sizing the sun maps for a page
    /// `page_height` rows tall ([`SunShadows::new`]); `materials` is a [`material_buffer`].
    #[expect(
        clippy::expect_used,
        reason = "the buffer is created with `mapped_at_creation: true`, so its range is mapped"
    )]
    pub(crate) fn new(
        device: &wgpu::Device,
        look: Look,
        effects: ModernEffects,
        page_height: u32,
        materials: wgpu::Buffer,
    ) -> Self {
        let bind_group_layout = Self::create_bind_group_layout(device);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_camera_uniform_buffer"),
            size: size_of::<CameraUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: true,
        });
        buffer
            .slice(..)
            .get_mapped_range_mut()
            .expect("the camera uniform buffer is mapped at creation")
            .copy_from_slice(bytemuck::bytes_of(&CameraUniform::default()));
        buffer.unmap();
        let modern_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_modern_uniform_buffer"),
            size: size_of::<ModernUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: true,
        });
        modern_buffer
            .slice(..)
            .get_mapped_range_mut()
            .expect("the modern uniform buffer is mapped at creation")
            .copy_from_slice(bytemuck::bytes_of(&ModernUniform::default()));
        modern_buffer.unmap();

        let shadows =
            (look == Look::Modern && effects.sun_shadows).then(|| SunShadows::new(page_height));
        // One-texel maps stand in when sun shadows are off, which no shader samples.
        let size = shadows.map_or(1, |shadows| shadows.size);
        let map = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_sun_map"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: u32::try_from(SUN_CASCADES).unwrap_or(1),
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: SUN_MAP_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let map_view = map.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("stunt_sun_map_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::Less),
            ..Default::default()
        });

        let no_occlusion = crate::renderer::occlusion_views(device, [1, 1]);
        let bind_group = CameraBindings {
            layout: &bind_group_layout,
            buffer: &buffer,
            modern_buffer: &modern_buffer,
            map_view: &map_view,
            sampler: &sampler,
            materials: &materials,
        }
        .bind(device, no_occlusion.each_ref());
        let sun = shadows.map(|shadows| {
            let layout = SunMap::create_layout(device);
            let buffers = [(); SUN_CASCADES].map(|()| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("stunt_sun_cascade_buffer"),
                    size: size_of::<[[f32; 4]; 4]>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            });
            let bind_groups = buffers.each_ref().map(|buffer| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("stunt_sun_depth_bind_group"),
                    layout: &layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 4,
                        resource: buffer.as_entire_binding(),
                    }],
                })
            });
            let views = SUN_LAYERS.map(|layer| {
                map.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer: layer,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            });
            SunMap {
                shadows,
                views,
                buffers,
                layout,
                bind_groups,
                casting: std::cell::Cell::new(false),
                matrices: std::cell::Cell::new([Mat4::IDENTITY; SUN_CASCADES]),
            }
        });

        Self {
            buffer,
            modern_buffer,
            materials,
            look,
            effects,
            bind_group_layout,
            bind_group: bind_group.clone(),
            bare_bind_group: bind_group,
            map_view,
            sampler,
            no_occlusion,
            occlusion: None,
            occluding: std::cell::Cell::new(false),
            sun,
            night_share: std::cell::Cell::new(0.0),
        }
    }

    /// The time of day the next [`Self::upload_look`] writes.
    pub(crate) fn set_sun(&mut self, sun: SunPreset) {
        self.effects.sun = sun;
    }

    /// Uploads updated camera uniform data to the GPU buffer.
    pub(crate) fn upload(&self, queue: &wgpu::Queue, uniform: &CameraUniform) {
        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(uniform));
    }

    /// Uploads the modern look's sun, sky and effects for a frame at film tick `tick` whose
    /// film variables 13 to 15 are `film`, seen by `controller`, all but the view rectangle
    /// ([`Self::upload_view`]), with `sprite_lights` and `ocean` (the frame draws one) in the
    /// modern look alone; the parity look writes nothing.
    pub(crate) fn upload_look(
        &self,
        queue: &wgpu::Queue,
        film: PaletteControls,
        tick: f32,
        controller: &CameraController,
        sprite_lights: &SpriteLights,
        ocean: bool,
    ) {
        if self.look != Look::Mode13h {
            let mut uniform = ModernUniform::for_view(film.sky, controller, self.effects, tick);
            let occluding = self.look == Look::Modern
                && self.effects.ambient_occlusion
                && matches!(controller.projection, Projection::Perspective);
            self.occluding.set(occluding);
            if self.look == Look::Modern {
                if occluding {
                    uniform.raster[3] = ModernUniform::OCCLUSION_RADIUS;
                }
                uniform.raster[2] = 1.0;
                uniform.sea[0] = f32::from(u8::from(ocean));
                uniform.sprite_lights = *sprite_lights;
                let [scene, plain, saturation] = film.film_tone();
                uniform.film = [scene, plain, saturation, linear_light(plain)];
            }
            self.night_share.set(uniform.fill[3]);
            if let Some(sun) = &self.sun {
                let rotation = controller.compute_view_rotation();
                let forward = -Vec3::new(rotation.x_axis.z, rotation.y_axis.z, rotation.z_axis.z);
                sun.shadows.apply(
                    &mut uniform,
                    controller.eye_position(),
                    forward.normalize_or_zero(),
                );
                for (buffer, matrix) in sun.buffers.iter().zip(&uniform.sun_view) {
                    queue.write_buffer(buffer, 0, bytemuck::bytes_of(matrix));
                }
                sun.casting.set(uniform.sun_shadow[0] != 0.0);
                sun.matrices
                    .set(uniform.sun_view.map(|m| Mat4::from_cols_array_2d(&m)));
            }
            #[expect(
                clippy::indexing_slicing,
                reason = "the view rectangle is a field, so its offset is inside the uniform"
            )]
            let bytes = &bytemuck::bytes_of(&uniform)[..offset_of!(ModernUniform, view)];
            queue.write_buffer(&self.modern_buffer, 0, bytes);
        }
    }

    /// The night-lit faces' share the last [`Self::upload_look`] wrote (`modern.fill.w`): 0 by
    /// day and in the parity look, up to 1 at night and under `--sun dusk`.
    pub(crate) fn night_share(&self) -> f32 {
        self.night_share.get()
    }

    /// The sun maps when the last [`Self::upload_look`] had a sun high enough to cast; `None`
    /// without `--sun-shadows` or under a lower sun, when the flat shadows draw as before.
    pub(crate) fn casting_sun(&self) -> Option<&SunMap> {
        self.sun.as_ref().filter(|sun| sun.casting.get())
    }

    /// Uploads the view rectangle `[x, y, width, height]` in target pixels that the frame about
    /// to be drawn fills, for the modern vignette to centre on and the outline brush to scale by
    /// (`edge_brush` in `mode13h.wgsl`, [`edge_brush_instances`]).
    /// Call it once a frame, after [`Self::upload_look`] and before the frame's submit.
    pub(crate) fn upload_view(&self, queue: &wgpu::Queue, view: [f32; 4]) {
        queue.write_buffer(
            &self.modern_buffer,
            offset_of!(ModernUniform, view) as u64,
            bytemuck::bytes_of(&view),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_material_reaches_the_shader_as_its_light_and_modes() {
        let mut table = MaterialTable::default();
        table.intern(stunt_core::contracts::EmissiveMaterial {
            colour: [0.5, 0.25, 0.0],
            strength: 2.0,
            activation: Activation::Always,
            window: WindowMode::Grid,
            ground: GroundKind::Water,
            sheen: Sheen::Matt,
            crisp: false,
        });
        for sheen in [Sheen::Metal, Sheen::Glass, Sheen::Paint] {
            table.intern(stunt_core::contracts::EmissiveMaterial {
                sheen,
                ..Default::default()
            });
        }
        let slots = gpu_materials(&table);
        assert_eq!(size_of_val(&slots), 4096, "the WGSL array's size");
        let unlit = |window: f32, ground: f32| [[0.0; 4], [0.0, window, ground, 0.0]];
        let built_in: Vec<_> = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)]
            .into_iter()
            .chain((1..=5u8).map(|g| (0.0, f32::from(g))))
            .map(|(window, ground)| unlit(window, ground))
            .collect();
        assert_eq!(slots[..8], built_in[..]);
        assert_eq!(slots[8], [[1.0, 0.5, 0.0, 0.0], [1.0, 1.0, 5.0, 0.0]]);
        for (slot, sheen) in slots[9..12].iter().zip([1.0, 2.0, 3.0]) {
            assert_eq!(*slot, [[0.0; 4], [0.0, 0.0, 0.0, sheen]]);
        }
        assert!(slots[12..].iter().all(|s| *s == unlit(0.0, 0.0)));
    }
}
