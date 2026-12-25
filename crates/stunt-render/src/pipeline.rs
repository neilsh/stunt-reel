//! Dual-Pipeline Depth-Bias Presentation Pipeline Architecture.
//!
//! Complies with Architectural Invariants:
//! - `[I3]` VGA Mode 13h palette index color mapping and flat shading.
//! - `[I5]` Ordered decal pass: `GreaterEqual` under reversed depth, no depth write, hardware
//!   depth bias toward the viewer (`constant: 2, slope_scale: 2.0, clamp: 0.0`; the modern look's constant is 32, ADR 0082).

use std::mem::offset_of;

use crate::mesh::ApexVertex;
use stunt_core::contracts::SodVertex;

use crate::renderer::{Explosions, Look, ModernEffects, Smoke, SparkBlend};

pub use stunt_core::frame::{
    LAYER_FIRST_ACTOR, LAYER_NONE, LAYER_OCEAN, LAYER_OVERLAY, LAYER_PROP, LAYER_TERRAIN,
};

/// Format of the optional plane target: two words per pixel, `layer << 8 | unlit palette index`
/// then the pixel's shape word (`RenderedPage::shapes`).
pub(crate) const PLANE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg32Uint;

/// GPU uniform buffer structure for per-model transformation matrix matching WGSL `@group(2) @binding(0)`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct ModelUniform {
    /// 4x4 column-major model-to-eye-relative matrix: the model's world matrix with the eye's
    /// translation taken off (`camera::eye_relative_matrix`).
    pub(crate) model_matrix: [f32; 16],
    /// Base layer id (first word) written to the plane target, added to the vertex's scenery
    /// class (zero except for world vertices); the second word is nonzero for a shadow draw,
    /// which fills every polygon with palette index 0; the third is the shape word the plane
    /// target keeps (`shape id + 1`, zero for no shape); the last is nonzero for a blitted
    /// image, whose vertices the parity look leaves where they project.
    pub(crate) layer: [u32; 4],
    /// The modern look's cel cross-fade ([`stunt_core::scene::CelBlend`]): the first word is
    /// 1 + the neighbouring cel's slot in the sprite atlas (0 for no fade), the second the
    /// neighbour's weight as `f32` bits; the third is nonzero for a shape the modern look draws
    /// without fog or haze ([`Self::airless`]); the last is 0.
    pub(crate) cel_blend: [u32; 4],
}

impl ModelUniform {
    /// The size of one uniform, which every `@group(2)` binding shows.
    pub(crate) const BINDING_SIZE: Option<wgpu::BufferSize> =
        wgpu::BufferSize::new(size_of::<Self>() as u64);

    /// A uniform drawing with `model_matrix` into `layer`, in no shape's pixels.
    #[must_use]
    pub(crate) fn new(model_matrix: [f32; 16], layer: u32) -> Self {
        Self {
            model_matrix,
            layer: [layer, 0, 0, 0],
            cel_blend: [0; 4],
        }
    }

    /// This uniform drawing a blitted image (an `OP_ANIMATE` sprite): the parity look leaves
    /// its vertices where they project instead of on `PLAYONE`'s truncated pixels.
    #[must_use]
    pub(crate) fn blitted(mut self) -> Self {
        self.layer[3] = 1;
        self
    }

    /// This blitted uniform drawing the cel in slot `slot` of the modern look's sprite atlas
    /// (`crate::sprite_atlas`): `layer[3]` is `slot + 1`, still nonzero for a blitted image.
    #[must_use]
    pub(crate) fn cel(mut self, slot: u32) -> Self {
        self.layer[3] = slot.saturating_add(1);
        self
    }

    /// This cel uniform fading its cel with the cel in atlas slot `slot` by `weight`, the
    /// neighbour's share ([`stunt_core::scene::CelBlend::weight`]).
    #[must_use]
    pub(crate) fn cel_blend(mut self, slot: u32, weight: f32) -> Self {
        self.cel_blend = [slot.saturating_add(1), weight.to_bits(), 0, 0];
        self
    }

    /// This uniform drawing a space backdrop (`crate::backdrop`), without fog or haze.
    #[must_use]
    pub(crate) fn airless(mut self) -> Self {
        self.cel_blend[2] = 1;
        self
    }

    /// This uniform marking its pixels in the plane target as shape `shape_id`'s.
    #[must_use]
    pub(crate) fn with_shape(mut self, shape_id: u16) -> Self {
        self.layer[2] = u32::from(shape_id) + 1;
        self
    }

    /// A uniform drawing a ground shadow with `model_matrix` into `layer`: every polygon
    /// flat in palette index 0 and `OP_PERFDISK` discs skipped, as PLAYONE draws one with
    /// `work:0x806C` set (`research/playone-exe/actor-shadow.md`,
    /// `research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc`).
    #[must_use]
    pub(crate) fn shadow(model_matrix: [f32; 16], layer: u32) -> Self {
        Self {
            model_matrix,
            layer: [layer, 1, 0, 0],
            cel_blend: [0; 4],
        }
    }
}

impl Default for ModelUniform {
    fn default() -> Self {
        Self::new(glam::Mat4::IDENTITY.to_cols_array(), 0)
    }
}

/// Everything a set of scene pipelines depends on beyond the device, formats and layouts, so
/// looks and effects with equal keys can share one set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PipelineKey {
    look: Look,
    /// The sparks' blend, when explosions draw particles.
    sparks: Option<SparkBlend>,
    /// Whether billboard smoke or dust draws the particle discs.
    cards: bool,
    /// [`ModernEffects::lamp_lights`].
    lamp_lights: bool,
    /// Cel shading, whose ink lines need [`RenderPipelines::ink_depth`].
    cel: bool,
}

impl PipelineKey {
    /// The key of `look` with `effects`, which only the modern look reads.
    pub(crate) fn new(look: Look, effects: ModernEffects) -> Self {
        let modern = look == Look::Modern;
        Self {
            look,
            sparks: (modern && effects.explosions != Explosions::Cels)
                .then_some(effects.sparks.blend),
            cards: modern && (effects.smoke == Smoke::Billboards || effects.dust),
            lamp_lights: modern && effects.lamp_lights,
            cel: modern && effects.cel,
        }
    }
}

/// The `[I5]` decal pass's constant depth bias, toward the viewer: two steps of the
/// `Depth24Plus` buffer (ADR 0046's magnitude, its sign flipped by reversed depth;
/// `docs/adr/0054-depth-is-reversed-and-infinite.md`).
const DECAL_DEPTH_BIAS_CONSTANT: i32 = 2;
/// [`DECAL_DEPTH_BIAS_CONSTANT`] in the modern look's `Depth32Float`, where a step is a fraction
/// of the triangle's largest depth and two of them are a tenth of a millimetre or so at 1 km
/// (`docs/adr/0082-the-modern-look-takes-32-bit-depth.md`).
const MODERN_DECAL_DEPTH_BIAS_CONSTANT: i32 = 32;
/// The `[I5]` decal pass's slope-scaled depth bias, toward the viewer: two pixels of the decal
/// triangle's own depth gradient.
const DECAL_DEPTH_BIAS_SLOPE_SCALE: f32 = 2.0;

/// Dual presentation pipelines separating base solid geometry from coplanar decals.
#[derive(Debug)]
pub(crate) struct RenderPipelines {
    /// The world's flat-ground pipeline: `Always` depth compare with depth write, so each
    /// slice paints over the last as `PLAYONE` paints the ground (`stunt_core::world::GROUND_NODE`).
    pub(crate) ground_pipeline: wgpu::RenderPipeline,
    /// Line-list pipeline for the outlines of the world's flat-ground slices, compared like
    /// [`Self::ground_pipeline`].
    pub(crate) ground_edge_pipeline: wgpu::RenderPipeline,
    /// Base mesh pipeline with zero depth bias and `Greater` depth compare (depth is reversed:
    /// nearer is larger).
    pub(crate) base_pipeline: wgpu::RenderPipeline,
    /// [`Self::base_pipeline`] for the world's base slices: in every look its terrain
    /// takes its depth per fragment from its own plane, so writing depth there turns off early
    /// depth testing for this pipeline alone (ADR 0059).
    pub(crate) terrain_pipeline: wgpu::RenderPipeline,
    /// The base pipeline with neither depth test nor depth write, for an `OP_ANIMATE` sprite
    /// drawn at its place in the scenery walk: over everything drawn before it, under
    /// whatever is drawn after (`research/playone-exe/scene-walk-actors.md`).
    pub(crate) sprite_pipeline: wgpu::RenderPipeline,
    /// Decal mesh pipeline conforming to `[I5]`: hardware depth bias, `GreaterEqual` compare and
    /// no depth write, so decals drawn in stream order cover the earlier ones on their base.
    pub(crate) decal_pipeline: wgpu::RenderPipeline,
    /// The depth of decals alone, pushed away from the eye by the `[I5]` bias, drawn before the
    /// decal pass: where a decal overhangs its base or has none it hides what is drawn later
    /// behind it (docs/adr/0080-decals-write-a-pushed-back-depth-before-the-decal-pass.md).
    pub(crate) decal_depth_pipeline: wgpu::RenderPipeline,
    /// The decal pipeline without back-face culling, for an actor's ground shadow: its
    /// faces are flattened onto the ground, so a face's winding there no longer says whether
    /// it faces the eye, and culling dropped every face wound downward (a wing's underside)
    /// and broke the shadow into specks.
    pub(crate) shadow_pipeline: wgpu::RenderPipeline,
    /// Line-list pipeline for the world mesh's polygon outlines (`StreamBuffers::draw_edges`),
    /// with the base depth test. Lines are not culled, since they have no winding.
    pub(crate) edge_pipeline: wgpu::RenderPipeline,
    /// The edge pipeline with the decal depth test, for the outlines of decal slices. wgpu
    /// allows depth bias only on triangles, so it compares `GreaterEqual` without the `[I5]`
    /// bias.
    pub(crate) edge_decal_pipeline: wgpu::RenderPipeline,
    /// The modern look's particle explosions, smoke and rotor blur (`crate::particles`,
    /// `crate::rotors`); `None` in every other look.
    pub(crate) particles: Option<ParticlePipelines>,
    /// The parity look's painted actors (`crate::paint`); `None` in every other look.
    pub(crate) actor_paint: Option<ActorPaintPipelines>,
    /// Under cel shading, the depth-only pipeline for actors' decals
    /// (`SceneRenderer::encode_ink_depth`): a flat part drawn as a decal otherwise leaves its depth
    /// only behind it, which outlines it in the wrong place.
    pub(crate) ink_depth: Option<wgpu::RenderPipeline>,
    /// Fullscreen pipeline that paints the sky bands behind all geometry.
    pub(crate) sky_pipeline: wgpu::RenderPipeline,
    /// Solid-black fullscreen pipeline used to paint `[I6]` letterbox bars.
    pub(crate) bar_pipeline: wgpu::RenderPipeline,
    /// Bind group layout for `@group(2) @binding(0)` (`ModelUniform`).
    pub(crate) model_bind_group_layout: wgpu::BindGroupLayout,
    /// Bind group layout for `@group(3) @binding(0)`, a shape's Gouraud corner buffer
    /// ([`crate::gouraud::GpuCorner`]).
    pub(crate) gouraud_bind_group_layout: wgpu::BindGroupLayout,
    /// `@group(3)` for every draw without a corner buffer of its own: one zeroed corner,
    /// which no vertex names.
    pub(crate) no_gouraud: wgpu::BindGroup,
    /// The modern look's soft shadow passes; `None` in every other look.
    pub(crate) shadows: Option<ShadowPipelines>,
    /// The modern look's textured, blended sprites; `None` in every other look.
    pub(crate) sprites: Option<SpritePipelines>,
    /// The modern look's lamp glow; `None` in every other look.
    pub(crate) lamp_glow: Option<LampGlowPipeline>,
    /// The modern look's instanced prop draws (`crate::world_instances`); `None` in every
    /// other look.
    pub(crate) instanced: Option<InstancedPipelines>,
}

/// The pipelines for the shared props (`crate::world_instances`): the world's
/// base fill and outline, with their depth and primitive state and fragment entries, over a
/// vertex buffer of `SodVertex`es alone. Their own pipeline layout, whose `@group(3)` is
/// [`Self::layout`].
#[derive(Debug)]
pub(crate) struct InstancedPipelines {
    /// [`RenderPipelines::terrain_pipeline`] through `vs_terrain_instanced`.
    pub(crate) fill: wgpu::RenderPipeline,
    /// [`RenderPipelines::edge_pipeline`] through `vs_modern_edge_instanced`.
    pub(crate) edge: wgpu::RenderPipeline,
    /// `@group(3)`: binding 0 `gouraud_corners` (one zeroed corner), 5 the frame's instances.
    pub(crate) layout: wgpu::BindGroupLayout,
}

/// The modern look's lamp glow (`renderer::lamps`): `vs_modern_lamp` and `fs_modern_lamp_glow`
/// onto the colour target alone, blended premultiplied over the scene, with no depth attachment:
/// the fragment reads the main pass's depth from its `@group(3)` instead. Its own pipeline layout,
/// whose `@group(3)` is [`Self::layout`].
#[derive(Debug)]
pub(crate) struct LampGlowPipeline {
    pub(crate) pipeline: wgpu::RenderPipeline,
    /// The lamps' night pools (#2503): `vs_modern_lamp_pool` and `fs_modern_lamp_pool`, screened
    /// over the scene (`One`, `OneMinusSrc`), the target's alpha kept; same layout as the glow.
    pub(crate) pool: wgpu::RenderPipeline,
    /// `@group(3)`: binding 0 the `gouraud_corners` `vs_modern` reads (one zeroed corner, which
    /// no lamp corner reads), 4 the main pass's depth (`lamp_depth` in `mode13h.wgsl`).
    pub(crate) layout: wgpu::BindGroupLayout,
    /// The zeroed corner at binding 0.
    pub(crate) no_corner: wgpu::Buffer,
    /// The summed light pool, which takes [`Self::pool`]'s place; `None` without
    /// [`ModernEffects::lamp_lights`].
    pub(crate) light: Option<LampLightPipelines>,
}

/// The summed light pool (`--lamp-lights`, #2489, `renderer::lamps`).
#[derive(Debug)]
pub(crate) struct LampLightPipelines {
    /// `vs_modern_lamp_light` and `fs_modern_lamp_light` into a [`LAMP_LIGHT_FORMAT`] light
    /// image, the colour screened (`One`, `OneMinusSrc`), the alpha the film's saturation
    /// ([`light_image_target`]); same layout as the glow.
    pub(crate) patch: wgpu::RenderPipeline,
    /// `fs_lamp_apply` (`lamp_light.wgsl`), which writes the lit scene over the colour target.
    pub(crate) apply: wgpu::RenderPipeline,
    /// `@group(0)` of `lamp_light.wgsl`: binding 0 the light image, 1 the scene copy.
    pub(crate) image_layout: wgpu::BindGroupLayout,
}

/// Format of the summed light pool's light image: a normalised one, which screening never takes
/// past full.
pub(crate) const LAMP_LIGHT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The modern look's `OP_ANIMATE` sprites (#1697): each one textured quad sampling its cel from
/// the scene's sprite atlas (`crate::sprite_atlas`), feathered at the silhouette, smoothly
/// upscaled and laid over the scene with premultiplied alpha. Their own pipeline layout, whose
/// `@group(3)` is [`Self::layout`]; the shared scene layout and every other look's pipelines
/// are untouched.
#[derive(Debug)]
pub(crate) struct SpritePipelines {
    /// `@group(3)`: binding 0 the `gouraud_corners` `vs_modern` reads (one zeroed corner), 2 the
    /// `R8Uint` atlas of palette indices, 3 each cel's rectangle in it.
    pub(crate) layout: wgpu::BindGroupLayout,
    /// A sprite the scenery walk places: no depth test, as
    /// [`RenderPipelines::sprite_pipeline`].
    pub(crate) placed: wgpu::RenderPipeline,
    /// An unplaced sprite: depth-tested, no depth write, drawn after every other draw.
    pub(crate) unplaced: wgpu::RenderPipeline,
    /// Zero into the shadow mask's red where a placed sprite covers it
    /// ([`ShadowPipelines::sprite_clear`] for the textured quad).
    pub(crate) clear_placed: wgpu::RenderPipeline,
    /// Zero into the shadow mask's red where an unplaced sprite covers it, depth-tested as
    /// [`Self::unplaced`].
    pub(crate) clear_unplaced: wgpu::RenderPipeline,
}

/// Format of the modern look's shadow mask: red the share of a full shadow showing at each pixel,
/// blue that share of the shadow's whole footprint, hidden or not, green 1 on a caster's pixels.
pub(crate) const SHADOW_MASK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Size of the shadow box buffer (`shadow_box` in `mode13h.wgsl`): four `u32`s.
pub(crate) const SHADOW_BOX_SIZE: Option<wgpu::BufferSize> = wgpu::BufferSize::new(16);

/// The modern look's soft shadow (`renderer/shadow.rs`): a mask pass after the main pass, then a
/// composite that darkens the colour under the softened mask.
#[derive(Debug)]
pub(crate) struct ShadowPipelines {
    /// The shadow polygons into the mask's red, with [`RenderPipelines::shadow_pipeline`]'s
    /// vertex stage, depth state and culling, so they cover what they covered in the main pass.
    pub(crate) mask: wgpu::RenderPipeline,
    /// The shadow polygons into the mask's blue with no depth test: the whole footprint, which
    /// the filter reads under an actor's pixels, so the shadow's edge round a body standing on it
    /// is soft and not lit by the body's hole in the red.
    pub(crate) footprint: wgpu::RenderPipeline,
    /// The pixels of an actor that casts a shadow into the mask's green, through the decal depth
    /// state (biased toward the eye, no write), so it passes where the main pass drew the body.
    pub(crate) body: wgpu::RenderPipeline,
    /// Zero into the mask's red through [`RenderPipelines::sprite_pipeline`]'s depth state: a
    /// placed sprite the main pass drew over the shadows.
    pub(crate) sprite_clear: wgpu::RenderPipeline,
    /// Zero into the mask's red through [`RenderPipelines::decal_pipeline`]'s depth state: a walk
    /// step's prop decal the main pass drew over a shadow.
    pub(crate) decal_clear: wgpu::RenderPipeline,
    /// The mask filtered along x over the shadows' box, into a second mask (`shadow.wgsl`).
    pub(crate) blur: wgpu::RenderPipeline,
    /// That mask filtered along y, multiplying the colour target over the shadows' box.
    pub(crate) composite: wgpu::RenderPipeline,
    /// [`Self::blur`]'s and [`Self::composite`]'s `@group(1)`: the mask each reads, its sampler
    /// and the shadow box as a uniform.
    pub(crate) mask_layout: wgpu::BindGroupLayout,
    /// [`Self::mask`]'s `@group(3)`: the shadow box as a storage buffer its fragments widen.
    pub(crate) box_layout: wgpu::BindGroupLayout,
    /// The mask's linear, clamped sampler.
    pub(crate) sampler: wgpu::Sampler,
}

/// `@group(3) @binding(0)`, `gouraud_corners`: a shape's Gouraud corner buffer
/// ([`crate::gouraud::GpuCorner`]).
fn gouraud_corner_entry() -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: wgpu::BufferSize::new(size_of::<crate::gouraud::GpuCorner>() as u64),
        },
        count: None,
    }
}

impl RenderPipelines {
    /// Returns the vertex buffer layout for zero-copy upload of `SodVertex`.
    pub(crate) fn vertex_buffer_layout() -> wgpu::VertexBufferLayout<'static> {
        // Assert compile-time layout compatibility with Invariant [I2] / Seam 3
        const _: () = assert!(
            size_of::<SodVertex>() == 44,
            "SodVertex is a 44-byte vertex"
        );
        const _: () = assert!(align_of::<SodVertex>() == 4, "SodVertex is 4-byte aligned");
        // The offsets the shaders' vertex inputs are laid out against.
        const _: () = assert!(
            offset_of!(SodVertex, position) == 0
                && offset_of!(SodVertex, normal) == 12
                && offset_of!(SodVertex, palette_index) == 24
                && offset_of!(SodVertex, flags) == 25
                && offset_of!(SodVertex, scenery_class) == 26
                && offset_of!(SodVertex, decal_tie) == 27
                && offset_of!(SodVertex, list_rank) == 28
                && offset_of!(SodVertex, floor_bias) == 32
                && offset_of!(SodVertex, true_colour) == 36
                && offset_of!(SodVertex, smooth_normal) == 40,
            "SodVertex's fields lie where vertex_buffer_layout reads them"
        );

        const ATTRIBUTES: [wgpu::VertexAttribute; 7] = [
            // Location 0: position [x, y, z] in metric meters (12 bytes)
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: offset_of!(SodVertex, position) as u64,
                shader_location: 0,
            },
            // Location 1: normal [nx, ny, nz] (12 bytes)
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: offset_of!(SodVertex, normal) as u64,
                shader_location: 1,
            },
            // Location 2: packed attributes (palette_index, flags, scenery_class, decal_tie) (4 bytes);
            // palette_index's offset, with the other three in the bytes after it
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint8x4,
                offset: offset_of!(SodVertex, palette_index) as u64,
                shader_location: 2,
            },
            // Location 4: list_rank (4 bytes); location 3 is the apex stream's
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint32,
                offset: offset_of!(SodVertex, list_rank) as u64,
                shader_location: 4,
            },
            // Location 6: floor_bias (4 bytes)
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32,
                offset: offset_of!(SodVertex, floor_bias) as u64,
                shader_location: 6,
            },
            // Location 8: true_colour, the modern look's sRGB corner colour (4 bytes)
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Unorm8x4,
                offset: offset_of!(SodVertex, true_colour) as u64,
                shader_location: 8,
            },
            // Location 9: smooth_normal, the modern look's corner normal (4 bytes)
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Snorm8x4,
                offset: offset_of!(SodVertex, smooth_normal) as u64,
                shader_location: 9,
            },
        ];

        wgpu::VertexBufferLayout {
            array_stride: size_of::<SodVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        }
    }

    /// Returns the layout of the second vertex stream, [`ApexVertex`]: each vertex's apex
    /// (`outline::Outlined`) at location 3, its prop shape word at location 5 and its terrain
    /// word (`mesh::terrain_word`) at location 7.
    pub(crate) fn apex_buffer_layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBUTES: [wgpu::VertexAttribute; 3] = [
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 0,
                shader_location: 3,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint32,
                offset: size_of::<crate::outline::Apex>() as wgpu::BufferAddress,
                shader_location: 5,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint32,
                offset: (size_of::<crate::outline::Apex>() + size_of::<u32>())
                    as wgpu::BufferAddress,
                shader_location: 7,
            },
        ];
        wgpu::VertexBufferLayout {
            array_stride: size_of::<ApexVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        }
    }

    /// Creates the bind group layout for the per-model uniform (`@group(2)`): one
    /// [`ModelUniform`] at a dynamic offset, so every bind passes one offset (`&[0]` for a
    /// buffer that holds a single uniform).
    pub(crate) fn create_model_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stunt_model_uniform_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                // The fragment stage reads the model matrix to place a Gouraud polygon's
                // corners (`gouraud_index`).
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: ModelUniform::BINDING_SIZE,
                },
                count: None,
            }],
        })
    }

    /// Creates the bind group layout for a shape's Gouraud corner buffer (`@group(3)`): one
    /// read-only storage buffer of [`crate::gouraud::GpuCorner`]s.
    pub(crate) fn create_gouraud_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stunt_gouraud_corners_layout"),
            entries: &[gouraud_corner_entry()],
        })
    }

    /// Compiles shaders and instantiates both base and decal render pipelines.
    pub(crate) fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
        palette_layout: &wgpu::BindGroupLayout,
        key: PipelineKey,
    ) -> Self {
        Self::build(
            device,
            color_format,
            None,
            depth_format,
            camera_layout,
            palette_layout,
            key,
        )
    }

    /// Like [`Self::new`], but every pass using these pipelines must carry a second colour
    /// attachment of `PLANE_FORMAT` that receives `layer << 8 | palette index` and the shape word per pixel.
    pub(crate) fn new_with_plane(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
        palette_layout: &wgpu::BindGroupLayout,
        key: PipelineKey,
    ) -> Self {
        Self::build(
            device,
            color_format,
            Some(PLANE_FORMAT),
            depth_format,
            camera_layout,
            palette_layout,
            key,
        )
    }

    fn build(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        plane_format: Option<wgpu::TextureFormat>,
        depth_format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
        palette_layout: &wgpu::BindGroupLayout,
        key: PipelineKey,
    ) -> Self {
        let PipelineKey {
            look,
            sparks,
            cards,
            lamp_lights,
            cel,
        } = key;
        let fragment_entry = if plane_format.is_some() {
            "fs_main_plane"
        } else {
            "fs_main"
        };
        // The modern and diagnostic looks draw the scene through entry points of their own and the
        // sky through `fs_sky_modern` or `fs_sky_diagnostic`, and keep the bars (`bars.wgsl`) of the parity look.
        let (scene_vertex, scene_edge_vertex, scene_fragment) = match look {
            Look::Mode13h => ("vs_main", "vs_edge", fragment_entry),
            Look::Modern if plane_format.is_some() => {
                ("vs_modern", "vs_modern_edge", "fs_modern_plane")
            }
            Look::Modern => ("vs_modern", "vs_modern_edge", "fs_modern"),
            Look::Diagnostic if plane_format.is_some() => {
                ("vs_diagnostic", "vs_diagnostic_edge", "fs_diagnostic_plane")
            }
            Look::Diagnostic => ("vs_diagnostic", "vs_diagnostic_edge", "fs_diagnostic"),
        };
        let (decal_depth_vertex, decal_depth_fragment) = match look {
            Look::Mode13h => ("vs_decal_depth", "fs_decal_depth"),
            Look::Modern => ("vs_modern_decal_depth", "fs_modern_decal_depth"),
            Look::Diagnostic => ("vs_diagnostic_decal_depth", "fs_diagnostic_decal_depth"),
        };
        // The world's base slice draws terrain through entry points that take its depth per
        // fragment from its own plane, in every look (`vs_terrain`; ADR 0059, #1247).
        let terrain_fragment = match (look, plane_format.is_some()) {
            (Look::Mode13h, true) => "fs_terrain_plane",
            (Look::Mode13h, false) => "fs_terrain",
            (Look::Modern, true) => "fs_modern_terrain_plane",
            (Look::Modern, false) => "fs_modern_terrain",
            (Look::Diagnostic, true) => "fs_diagnostic_terrain_plane",
            (Look::Diagnostic, false) => "fs_diagnostic_terrain",
        };
        // Painted actors exist in the parity look alone.
        let painted_fragment = if plane_format.is_some() {
            "fs_painted_plane"
        } else {
            "fs_painted"
        };
        let sky_fragment_entry = match (look, plane_format.is_some()) {
            (Look::Mode13h, true) => "fs_sky_plane",
            (Look::Mode13h, false) => "fs_sky",
            (Look::Modern, true) => "fs_sky_modern_plane",
            (Look::Modern, false) => "fs_sky_modern",
            (Look::Diagnostic, true) => "fs_sky_diagnostic_plane",
            (Look::Diagnostic, false) => "fs_sky_diagnostic",
        };
        let model_bind_group_layout = Self::create_model_bind_group_layout(device);
        let gouraud_bind_group_layout = Self::create_gouraud_bind_group_layout(device);
        let no_gouraud =
            crate::gouraud::corner_bind_group(device, &gouraud_bind_group_layout, &[]).1;

        // Every scene pipeline, in every look, binds the four groups; `vertex_output` reads a
        // corner's shade from `@group(3)`, and only the parity look's `drawn_index` walks it.
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("stunt_mode13h_pipeline_layout"),
            bind_group_layouts: &[
                Some(camera_layout),
                Some(palette_layout),
                Some(&model_bind_group_layout),
                Some(&gouraud_bind_group_layout),
            ],
            immediate_size: 0,
        });

        let shader_module = crate::shader::mode13h_module(device);
        let vertex_buffers = [
            Some(Self::vertex_buffer_layout()),
            Some(Self::apex_buffer_layout()),
        ];
        let targets = color_targets(color_format, plane_format);

        let decal_bias = if look == Look::Modern {
            MODERN_DECAL_DEPTH_BIAS_CONSTANT
        } else {
            DECAL_DEPTH_BIAS_CONSTANT
        };
        let base_depth_stencil = depth_stencil(
            depth_format,
            true,
            wgpu::CompareFunction::Greater,
            wgpu::DepthBiasState::default(),
        );

        // Decal geometry depth stencil state: Invariant [I5] hardware depth bias.
        // A decal is coplanar with the surface it sits on, so it has to be nudged toward the
        // viewer to win that tie. Depth is reversed (nearer is larger), so the bias toward the
        // viewer is positive; under the standard depth it was negative, and a bias away from the
        // viewer hid decals (work/2026-10/parity-log/log.md, 2026-10-23). The decal pass writes
        // no depth, so a later coplanar decal covers an earlier one, as PLAYONE's painter does;
        // `decal_depth_pipeline` writes theirs first, behind them, so overhangs still hide. The
        // values are in docs/adr/0054-depth-is-reversed-and-infinite.md, and the modern look's
        // constant in docs/adr/0082-the-modern-look-takes-32-bit-depth.md.
        let decal_depth_stencil = depth_stencil(
            depth_format,
            false,
            wgpu::CompareFunction::GreaterEqual,
            wgpu::DepthBiasState {
                constant: decal_bias,
                slope_scale: DECAL_DEPTH_BIAS_SLOPE_SCALE,
                clamp: 0.0,
            },
        );

        let primitive = primitive_state(wgpu::PrimitiveTopology::TriangleList);

        // PLAYONE culls back faces. The models wind clockwise for their outward faces, so the
        // `Ccw` default treated every interior wall as front-facing; culling the true back faces
        // raised CTRY 0.7733 -> 0.7808 and INTRO 0.7175 -> 0.7224 (work/2026-10/parity-log/log.md,
        // 2026-10-24). The two-sided flag (`SodVertex::flags` bit 1) is not decoded yet, so it
        // cannot exempt a polygon here.
        let model_primitive = wgpu::PrimitiveState {
            front_face: wgpu::FrontFace::Cw,
            cull_mode: Some(wgpu::Face::Back),
            ..primitive
        };

        let ground_depth_stencil = wgpu::DepthStencilState {
            depth_compare: Some(wgpu::CompareFunction::Always),
            ..base_depth_stencil.clone()
        };
        let edge_decal_depth_stencil = wgpu::DepthStencilState {
            bias: wgpu::DepthBiasState::default(),
            ..decal_depth_stencil.clone()
        };
        // The bars and the sky ignore depth entirely; both must still match the pass's format.
        let overlay_depth_stencil = depth_stencil(
            depth_format,
            false,
            wgpu::CompareFunction::Always,
            wgpu::DepthBiasState::default(),
        );

        // The line lists draw through `vs_edge`, which clips them to a band around the view
        // (`EDGE_CLIP_BAND` in mode13h.wgsl); triangles are clipped to the view already.
        let scene_pipeline = |label: &str,
                              primitive: wgpu::PrimitiveState,
                              depth_stencil: wgpu::DepthStencilState| {
            let entry = if primitive.topology == wgpu::PrimitiveTopology::LineList {
                scene_edge_vertex
            } else {
                scene_vertex
            };
            create_pipeline(
                device,
                label,
                Some(&pipeline_layout),
                vertex_state(&shader_module, entry, &vertex_buffers),
                fragment_state(&shader_module, scene_fragment, &targets),
                primitive,
                depth_stencil,
            )
        };

        let bar_shader = device.create_shader_module(wgpu::include_wgsl!("shaders/bars.wgsl"));
        let sky_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("stunt_sky_pipeline_layout"),
            bind_group_layouts: &[Some(camera_layout), Some(palette_layout)],
            immediate_size: 0,
        });

        // Lavapipe compiles every pipeline whole, a `mode13h.wgsl` scene pipeline at 40 to 110 ms,
        // so each pipeline (or look-only group) is created on a thread of its own (#1787).
        let edge_primitive = primitive_state(wgpu::PrimitiveTopology::LineList);
        std::thread::scope(|scope| {
            let ground_pipeline = spawn(scope, || {
                scene_pipeline(
                    "stunt_mode13h_ground_pipeline",
                    model_primitive,
                    ground_depth_stencil.clone(),
                )
            });
            let base_pipeline = spawn(scope, || {
                scene_pipeline(
                    "stunt_mode13h_base_pipeline",
                    model_primitive,
                    base_depth_stencil.clone(),
                )
            });
            let terrain_pipeline = spawn(scope, || {
                create_pipeline(
                    device,
                    "stunt_mode13h_terrain_pipeline",
                    Some(&pipeline_layout),
                    vertex_state(&shader_module, "vs_terrain", &vertex_buffers),
                    fragment_state(&shader_module, terrain_fragment, &targets),
                    model_primitive,
                    base_depth_stencil.clone(),
                )
            });
            let sprite_pipeline = spawn(scope, || {
                scene_pipeline(
                    "stunt_mode13h_sprite_pipeline",
                    model_primitive,
                    wgpu::DepthStencilState {
                        depth_write_enabled: Some(false),
                        depth_compare: Some(wgpu::CompareFunction::Always),
                        ..base_depth_stencil.clone()
                    },
                )
            });
            let decal_pipeline = spawn(scope, || {
                scene_pipeline(
                    "stunt_mode13h_decal_pipeline",
                    model_primitive,
                    decal_depth_stencil.clone(),
                )
            });
            // The colour targets are masked: the draw writes depth alone, in the main pass.
            let decal_depth_pipeline = spawn(scope, || {
                let mut targets = targets.clone();
                for target in targets.iter_mut().flatten() {
                    target.write_mask = wgpu::ColorWrites::empty();
                }
                create_pipeline(
                    device,
                    "stunt_decal_depth_pipeline",
                    Some(&pipeline_layout),
                    vertex_state(&shader_module, decal_depth_vertex, &vertex_buffers),
                    fragment_state(&shader_module, decal_depth_fragment, &targets),
                    model_primitive,
                    wgpu::DepthStencilState {
                        depth_write_enabled: Some(true),
                        bias: wgpu::DepthBiasState {
                            constant: -decal_bias,
                            slope_scale: -DECAL_DEPTH_BIAS_SLOPE_SCALE,
                            clamp: 0.0,
                        },
                        ..decal_depth_stencil.clone()
                    },
                )
            });
            // A painted actor's decal runs draw through `decal_pipeline`, whose state is the
            // model primitive with the `[I5]` decal depth: the bias then decides only ties with
            // other objects
            // (docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md).
            let actor_paint = spawn(scope, || {
                let over_ground = |label: &str, depth_stencil: wgpu::DepthStencilState| {
                    create_pipeline(
                        device,
                        label,
                        Some(&pipeline_layout),
                        vertex_state(&shader_module, "vs_painted", &vertex_buffers),
                        fragment_state(&shader_module, painted_fragment, &targets),
                        model_primitive,
                        depth_stencil,
                    )
                };
                (look == Look::Mode13h).then(|| ActorPaintPipelines {
                    walk: over_ground(
                        "stunt_actor_walk_pipeline",
                        depth_stencil(
                            depth_format,
                            false,
                            wgpu::CompareFunction::Greater,
                            wgpu::DepthBiasState::default(),
                        ),
                    ),
                    walk_decal: over_ground(
                        "stunt_actor_walk_decal_pipeline",
                        decal_depth_stencil.clone(),
                    ),
                    paint: scene_pipeline(
                        "stunt_actor_paint_pipeline",
                        model_primitive,
                        depth_stencil(
                            depth_format,
                            false,
                            wgpu::CompareFunction::Greater,
                            wgpu::DepthBiasState::default(),
                        ),
                    ),
                    depth: {
                        let mut targets = targets.clone();
                        for target in targets.iter_mut().flatten() {
                            target.write_mask = wgpu::ColorWrites::empty();
                        }
                        create_pipeline(
                            device,
                            "stunt_actor_paint_depth_pipeline",
                            Some(&pipeline_layout),
                            vertex_state(&shader_module, scene_vertex, &vertex_buffers),
                            fragment_state(&shader_module, scene_fragment, &targets),
                            model_primitive,
                            base_depth_stencil.clone(),
                        )
                    },
                })
            });

            let ink_depth = spawn(scope, || {
                cel.then(|| {
                    create_pipeline(
                        device,
                        "stunt_ink_depth_pipeline",
                        Some(&pipeline_layout),
                        vertex_state(&shader_module, scene_vertex, &vertex_buffers),
                        // No colour: the fragment shader only discards.
                        fragment_state(&shader_module, scene_fragment, &[]),
                        model_primitive,
                        wgpu::DepthStencilState {
                            depth_write_enabled: Some(true),
                            ..decal_depth_stencil.clone()
                        },
                    )
                })
            });

            let ground_edge_pipeline = spawn(scope, || {
                scene_pipeline(
                    "stunt_ground_edge_pipeline",
                    edge_primitive,
                    ground_depth_stencil.clone(),
                )
            });
            // The parity look's world outlines write each terrain line's depth from its patch's
            // plane (`fs_edge`), so the line widens the patch only over what lies behind it.
            let edge_pipeline = spawn(scope, || match look {
                Look::Mode13h => create_pipeline(
                    device,
                    "stunt_edge_pipeline",
                    Some(&pipeline_layout),
                    vertex_state(&shader_module, scene_edge_vertex, &vertex_buffers),
                    fragment_state(
                        &shader_module,
                        if plane_format.is_some() {
                            "fs_edge_plane"
                        } else {
                            "fs_edge"
                        },
                        &targets,
                    ),
                    edge_primitive,
                    base_depth_stencil.clone(),
                ),
                Look::Modern | Look::Diagnostic => scene_pipeline(
                    "stunt_edge_pipeline",
                    edge_primitive,
                    base_depth_stencil.clone(),
                ),
            });
            let edge_decal_pipeline = spawn(scope, || {
                scene_pipeline(
                    "stunt_edge_decal_pipeline",
                    edge_primitive,
                    edge_decal_depth_stencil.clone(),
                )
            });

            // The modern look draws a shadow's colour in the composite, so its main pass writes the
            // plane alone.
            let shadow_pipeline = spawn(scope, || {
                if look == Look::Modern {
                    let mut targets = targets.clone();
                    if let Some(Some(colour)) = targets.first_mut() {
                        colour.write_mask = wgpu::ColorWrites::empty();
                    }
                    create_pipeline(
                        device,
                        "stunt_modern_shadow_pipeline",
                        Some(&pipeline_layout),
                        vertex_state(&shader_module, scene_vertex, &vertex_buffers),
                        fragment_state(&shader_module, scene_fragment, &targets),
                        primitive,
                        decal_depth_stencil.clone(),
                    )
                } else {
                    scene_pipeline(
                        "stunt_mode13h_shadow_pipeline",
                        primitive,
                        decal_depth_stencil.clone(),
                    )
                }
            });
            let shadows = spawn(scope, || {
                (look == Look::Modern).then(|| {
                    let box_layout =
                        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                            label: Some("stunt_shadow_box_layout"),
                            // Binding 0 is `gouraud_corners`, which `vs_modern` reads; the mask passes bind
                            // one zeroed corner there.
                            entries: &[
                                gouraud_corner_entry(),
                                wgpu::BindGroupLayoutEntry {
                                    binding: 1,
                                    visibility: wgpu::ShaderStages::FRAGMENT,
                                    ty: wgpu::BindingType::Buffer {
                                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                                        has_dynamic_offset: false,
                                        min_binding_size: SHADOW_BOX_SIZE,
                                    },
                                    count: None,
                                },
                            ],
                        });
                    let mask_layout =
                        device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                            label: Some("stunt_shadow_mask_pipeline_layout"),
                            bind_group_layouts: &[
                                Some(camera_layout),
                                Some(palette_layout),
                                Some(&model_bind_group_layout),
                                Some(&box_layout),
                            ],
                            immediate_size: 0,
                        });
                    let mask_pipeline = |label, entry, write_mask, primitive, depth_stencil| {
                        let targets = [Some(wgpu::ColorTargetState {
                            format: SHADOW_MASK_FORMAT,
                            blend: None,
                            write_mask,
                        })];
                        create_pipeline(
                            device,
                            label,
                            Some(&mask_layout),
                            vertex_state(&shader_module, "vs_modern", &vertex_buffers),
                            fragment_state(&shader_module, entry, &targets),
                            primitive,
                            depth_stencil,
                        )
                    };
                    let always_depth_stencil = wgpu::DepthStencilState {
                        depth_write_enabled: Some(false),
                        depth_compare: Some(wgpu::CompareFunction::Always),
                        ..base_depth_stencil.clone()
                    };
                    let (blur, composite, mask_layout, sampler) =
                        shadow_composite(device, color_format, camera_layout);
                    ShadowPipelines {
                        mask: mask_pipeline(
                            "stunt_modern_shadow_mask_pipeline",
                            "fs_modern_shadow_mask",
                            wgpu::ColorWrites::RED,
                            primitive,
                            decal_depth_stencil.clone(),
                        ),
                        footprint: mask_pipeline(
                            "stunt_modern_shadow_footprint_pipeline",
                            "fs_modern_shadow_mask",
                            wgpu::ColorWrites::BLUE,
                            primitive,
                            always_depth_stencil.clone(),
                        ),
                        body: mask_pipeline(
                            "stunt_modern_shadow_body_pipeline",
                            "fs_modern_shadow_clear",
                            wgpu::ColorWrites::GREEN,
                            model_primitive,
                            decal_depth_stencil.clone(),
                        ),
                        sprite_clear: mask_pipeline(
                            "stunt_modern_shadow_sprite_clear_pipeline",
                            "fs_modern_shadow_clear",
                            wgpu::ColorWrites::RED,
                            model_primitive,
                            always_depth_stencil,
                        ),
                        decal_clear: mask_pipeline(
                            "stunt_modern_shadow_decal_clear_pipeline",
                            "fs_modern_shadow_clear",
                            wgpu::ColorWrites::RED,
                            model_primitive,
                            decal_depth_stencil.clone(),
                        ),
                        blur,
                        composite,
                        mask_layout,
                        box_layout,
                        sampler,
                    }
                })
            });

            let particles = spawn(scope, || {
                // The rotor blur always draws, whatever `key` leaves out.
                (look == Look::Modern).then(|| {
                    particle_pipelines(
                        device,
                        &shader_module,
                        [camera_layout, palette_layout],
                        &targets,
                        &base_depth_stencil,
                        sparks,
                        cards,
                    )
                })
            });

            let sprites = spawn(scope, || {
                (look == Look::Modern).then(|| {
                    sprite_pipelines(
                        device,
                        &shader_module,
                        &vertex_buffers,
                        [camera_layout, palette_layout, &model_bind_group_layout],
                        &targets,
                        &base_depth_stencil,
                        model_primitive,
                    )
                })
            });

            let lamp_glow = spawn(scope, || {
                (look == Look::Modern).then(|| {
                    lamp_glow_pipeline(
                        device,
                        &shader_module,
                        &vertex_buffers,
                        [camera_layout, palette_layout, &model_bind_group_layout],
                        color_format,
                        model_primitive,
                        lamp_lights,
                    )
                })
            });

            let instanced = spawn(scope, || {
                (look == Look::Modern).then(|| {
                    instanced_pipelines(
                        device,
                        &shader_module,
                        [camera_layout, palette_layout, &model_bind_group_layout],
                        &targets,
                        [terrain_fragment, scene_fragment],
                        &base_depth_stencil,
                        [model_primitive, edge_primitive],
                    )
                })
            });

            // Letterbox bars: no vertex data, no bind groups, constant black output.
            let bar_pipeline = spawn(scope, || {
                create_pipeline(
                    device,
                    "stunt_letterbox_bar_pipeline",
                    None,
                    vertex_state(&bar_shader, "vs_main", &[]),
                    fragment_state(&bar_shader, fragment_entry, &targets),
                    primitive,
                    overlay_depth_stencil.clone(),
                )
            });

            // Sky: first draw of the pass, ignores and never writes depth. It needs no model matrix.
            let sky_pipeline = spawn(scope, || {
                create_pipeline(
                    device,
                    "stunt_sky_pipeline",
                    Some(&sky_layout),
                    vertex_state(&shader_module, "vs_sky", &[]),
                    fragment_state(&shader_module, sky_fragment_entry, &targets),
                    primitive,
                    overlay_depth_stencil.clone(),
                )
            });

            Self {
                ground_pipeline: join(ground_pipeline),
                ground_edge_pipeline: join(ground_edge_pipeline),
                base_pipeline: join(base_pipeline),
                terrain_pipeline: join(terrain_pipeline),
                sprite_pipeline: join(sprite_pipeline),
                decal_pipeline: join(decal_pipeline),
                decal_depth_pipeline: join(decal_depth_pipeline),
                shadow_pipeline: join(shadow_pipeline),
                edge_pipeline: join(edge_pipeline),
                edge_decal_pipeline: join(edge_decal_pipeline),
                particles: join(particles),
                actor_paint: join(actor_paint),
                ink_depth: join(ink_depth),
                sky_pipeline: join(sky_pipeline),
                bar_pipeline: join(bar_pipeline),
                model_bind_group_layout: model_bind_group_layout.clone(),
                gouraud_bind_group_layout: gouraud_bind_group_layout.clone(),
                no_gouraud: no_gouraud.clone(),
                shadows: join(shadows),
                sprites: join(sprites),
                lamp_glow: join(lamp_glow),
                instanced: join(instanced),
            }
        })
    }
}

/// The [`InstancedPipelines`] over the scene's `groups` (camera, palette, model) and colour
/// `targets`, `fragments` the fill's and the outline's entries, `primitives` theirs.
fn instanced_pipelines(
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

/// The [`LampGlowPipeline`] over the scene's `groups` (camera, palette, model), drawing onto a
/// `color_format` target.
fn lamp_glow_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
    groups: [&wgpu::BindGroupLayout; 3],
    color_format: wgpu::TextureFormat,
    primitive: wgpu::PrimitiveState,
    lamp_lights: bool,
) -> LampGlowPipeline {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_lamp_glow_layout"),
        entries: &[
            gouraud_corner_entry(),
            wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
        ],
    });
    let [camera, palette, model] = groups;
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_lamp_glow_pipeline_layout"),
        bind_group_layouts: &[Some(camera), Some(palette), Some(model), Some(&layout)],
        immediate_size: 0,
    });
    let targets = [Some(wgpu::ColorTargetState {
        format: color_format,
        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let pipeline = crate::prewarm::render_pipeline(
        device,
        &wgpu::RenderPipelineDescriptor {
            label: Some("stunt_modern_lamp_glow_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(shader, "vs_modern_lamp", buffers),
            fragment: Some(fragment_state(shader, "fs_modern_lamp_glow", &targets)),
            primitive,
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
    );
    let screen = [Some(screen_target(color_format))];
    let pool = crate::prewarm::render_pipeline(
        device,
        &wgpu::RenderPipelineDescriptor {
            label: Some("stunt_modern_lamp_pool_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(shader, "vs_modern_lamp_pool", buffers),
            fragment: Some(fragment_state(shader, "fs_modern_lamp_pool", &screen)),
            primitive,
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
    );
    let no_corner = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("stunt_lamp_glow_no_corner"),
        size: size_of::<crate::gouraud::GpuCorner>() as u64,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    });
    let light = lamp_lights.then(|| {
        lamp_light_pipelines(
            device,
            shader,
            &pipeline_layout,
            buffers,
            color_format,
            primitive,
        )
    });
    LampGlowPipeline {
        pipeline,
        pool,
        layout,
        no_corner,
        light,
    }
}

/// A `format` target blended as `src_factor * src + dst_factor * dst`, its alpha kept.
fn blend_target(
    format: wgpu::TextureFormat,
    src_factor: wgpu::BlendFactor,
    dst_factor: wgpu::BlendFactor,
) -> wgpu::ColorTargetState {
    wgpu::ColorTargetState {
        format,
        blend: Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor,
                dst_factor,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    }
}

/// [`blend_target`] screening the fragment over the target.
fn screen_target(format: wgpu::TextureFormat) -> wgpu::ColorTargetState {
    blend_target(
        format,
        wgpu::BlendFactor::One,
        wgpu::BlendFactor::OneMinusSrc,
    )
}

/// [`screen_target`] onto the light image, whose alpha keeps the greatest written: every patch
/// writes the film's saturation there.
fn light_image_target() -> wgpu::ColorTargetState {
    let mut target = screen_target(LAMP_LIGHT_FORMAT);
    if let Some(blend) = &mut target.blend {
        blend.alpha = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Max,
        };
    }
    target
}

/// [`LampLightPipelines`] whose patches take the glow's `patch_layout`, onto a `color_format`
/// scene.
fn lamp_light_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    patch_layout: &wgpu::PipelineLayout,
    buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
    color_format: wgpu::TextureFormat,
    primitive: wgpu::PrimitiveState,
) -> LampLightPipelines {
    let texel = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    let image_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_lamp_light_image_layout"),
        entries: &[texel(0), texel(1)],
    });
    let apply_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_lamp_light_apply_layout"),
        bind_group_layouts: &[Some(&image_layout)],
        immediate_size: 0,
    });
    let apply_shader = device.create_shader_module(wgpu::include_wgsl!("shaders/lamp_light.wgsl"));
    let pipeline = |label, layout, vertex, fragment, primitive| {
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex,
                fragment: Some(fragment),
                primitive,
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    let image = [Some(light_image_target())];
    let lit = [Some(screen_target_opaque(color_format))];
    let apply = pipeline(
        "stunt_lamp_light_apply_pipeline",
        &apply_layout,
        vertex_state(&apply_shader, "vs_lamp_apply", &[]),
        fragment_state(&apply_shader, "fs_lamp_apply", &lit),
        primitive_state(wgpu::PrimitiveTopology::TriangleList),
    );
    LampLightPipelines {
        patch: pipeline(
            "stunt_modern_lamp_light_pipeline",
            patch_layout,
            vertex_state(shader, "vs_modern_lamp_light", buffers),
            fragment_state(shader, "fs_modern_lamp_light", &image),
            primitive,
        ),
        apply,
        image_layout,
    }
}

/// [`SpritePipelines`] over the scene's `groups` (camera, palette, model) and colour `targets`
/// (the colour target, then the plane when the pass has one), depth-tested from `base_depth`.
fn sprite_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
    groups: [&wgpu::BindGroupLayout; 3],
    targets: &[Option<wgpu::ColorTargetState>],
    base_depth: &wgpu::DepthStencilState,
    primitive: wgpu::PrimitiveState,
) -> SpritePipelines {
    let fragment_only = wgpu::ShaderStages::FRAGMENT;
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_modern_sprite_layout"),
        entries: &[
            gouraud_corner_entry(),
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: fragment_only,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Uint,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: fragment_only,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(16),
                },
                count: None,
            },
        ],
    });
    let [camera, palette, model] = groups;
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_modern_sprite_pipeline_layout"),
        bind_group_layouts: &[Some(camera), Some(palette), Some(model), Some(&layout)],
        immediate_size: 0,
    });
    // Premultiplied over on the colour target alone: the plane is an integer format, which
    // cannot blend, and takes the sprite's words wherever a fragment survives.
    let mut blended = targets.to_vec();
    if let Some(Some(colour)) = blended.first_mut() {
        colour.blend = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
    }
    let fragment_entry = if targets.len() > 1 {
        "fs_modern_sprite_plane"
    } else {
        "fs_modern_sprite"
    };
    let always = wgpu::DepthStencilState {
        depth_write_enabled: Some(false),
        depth_compare: Some(wgpu::CompareFunction::Always),
        ..base_depth.clone()
    };
    let tested = wgpu::DepthStencilState {
        depth_write_enabled: Some(false),
        ..base_depth.clone()
    };
    let pipeline = |label, entry, targets: &[Option<wgpu::ColorTargetState>], depth| {
        create_pipeline(
            device,
            label,
            Some(&pipeline_layout),
            vertex_state(shader, "vs_modern_sprite", buffers),
            fragment_state(shader, entry, targets),
            primitive,
            depth,
        )
    };
    let mask = [Some(wgpu::ColorTargetState {
        format: SHADOW_MASK_FORMAT,
        blend: None,
        write_mask: wgpu::ColorWrites::RED,
    })];
    SpritePipelines {
        placed: pipeline(
            "stunt_modern_sprite_placed_pipeline",
            fragment_entry,
            &blended,
            always.clone(),
        ),
        unplaced: pipeline(
            "stunt_modern_sprite_unplaced_pipeline",
            fragment_entry,
            &blended,
            tested.clone(),
        ),
        clear_placed: pipeline(
            "stunt_modern_sprite_clear_placed_pipeline",
            "fs_modern_sprite_clear",
            &mask,
            always,
        ),
        clear_unplaced: pipeline(
            "stunt_modern_sprite_clear_unplaced_pipeline",
            "fs_modern_sprite_clear",
            &mask,
            tested,
        ),
        layout,
    }
}

/// The shadow filter's first pass into a [`SHADOW_MASK_FORMAT`] target and its composite over
/// `color_format` (`shadow.wgsl`), their `@group(1)` layout (the mask each reads, its sampler
/// and the shadow box) and the masks' linear, clamped sampler.
///
/// The composite's blend multiplies the target's colour by the fragment's and keeps its alpha.
/// No depth test or write: neither pass carries a depth attachment.
fn shadow_composite(
    device: &wgpu::Device,
    color_format: wgpu::TextureFormat,
    camera_layout: &wgpu::BindGroupLayout,
) -> (
    wgpu::RenderPipeline,
    wgpu::RenderPipeline,
    wgpu::BindGroupLayout,
    wgpu::Sampler,
) {
    let mask_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stunt_shadow_mask_layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: SHADOW_BOX_SIZE,
                },
                count: None,
            },
        ],
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("stunt_shadow_mask_sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_shadow_composite_layout"),
        bind_group_layouts: &[Some(camera_layout), Some(&mask_layout)],
        immediate_size: 0,
    });
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/shadow.wgsl"));
    let targets = [Some(wgpu::ColorTargetState {
        format: color_format,
        blend: Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::Src,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let blur_targets = [Some(wgpu::ColorTargetState {
        format: SHADOW_MASK_FORMAT,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let pipeline = |label, entry, targets| {
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: vertex_state(&shader, "vs_shadow_composite", &[]),
                fragment: Some(fragment_state(&shader, entry, targets)),
                primitive: primitive_state(wgpu::PrimitiveTopology::TriangleList),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    (
        pipeline(
            "stunt_shadow_blur_pipeline",
            "fs_shadow_blur",
            &blur_targets,
        ),
        pipeline(
            "stunt_shadow_composite_pipeline",
            "fs_shadow_composite",
            &targets,
        ),
        mask_layout,
        sampler,
    )
}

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
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/labels.wgsl"));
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
    device.create_shader_module(wgpu::include_wgsl!("shaders/post.wgsl"))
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
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/credits.wgsl"));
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

/// The modern look's sun shadow map passes (`--sun-shadows`).
#[derive(Debug)]
pub(crate) struct SunDepthPipelines {
    /// Draws streamed slices and shapes, through `vs_sun_depth`.
    pub(crate) streamed: wgpu::RenderPipeline,
    /// Draws the instanced props, through `vs_sun_depth_instanced`; `None` when
    /// [`RenderPipelines::instanced`] is.
    pub(crate) instanced: Option<wgpu::RenderPipeline>,
}

/// The [`SunDepthPipelines`], each into a [`crate::camera::SUN_MAP_FORMAT`] target with no
/// colour, nearer the sun winning, no face culled so an open shape still casts. `@group(0)` is
/// `sun_layout`, the cascade's matrix alone (binding 4); `@group(2)` the per-draw model uniform;
/// the instanced pipeline's `@group(3)` the instanced props' layout.
pub(crate) fn sun_depth_pipelines(
    device: &wgpu::Device,
    sun_layout: &wgpu::BindGroupLayout,
    pipelines: &RenderPipelines,
) -> SunDepthPipelines {
    let shader = crate::shader::mode13h_module(device);
    let model_layout = &pipelines.model_bind_group_layout;
    let make = |label: &str,
                entry: &str,
                buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
                groups: &[Option<&wgpu::BindGroupLayout>]| {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: groups,
            immediate_size: 0,
        });
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: vertex_state(&shader, entry, buffers),
                fragment: None,
                primitive: primitive_state(wgpu::PrimitiveTopology::TriangleList),
                depth_stencil: Some(depth_stencil(
                    crate::camera::SUN_MAP_FORMAT,
                    true,
                    wgpu::CompareFunction::Less,
                    wgpu::DepthBiasState::default(),
                )),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    let streamed = make(
        "stunt_sun_depth_pipeline",
        "vs_sun_depth",
        &[
            Some(RenderPipelines::vertex_buffer_layout()),
            Some(RenderPipelines::apex_buffer_layout()),
        ],
        &[Some(sun_layout), None, Some(model_layout)],
    );
    let instanced = pipelines.instanced.as_ref().map(|instanced| {
        make(
            "stunt_instanced_sun_depth_pipeline",
            "vs_sun_depth_instanced",
            &[Some(RenderPipelines::vertex_buffer_layout())],
            &[
                Some(sun_layout),
                None,
                Some(model_layout),
                Some(&instanced.layout),
            ],
        )
    });
    SunDepthPipelines {
        streamed,
        instanced,
    }
}

/// The depth, search and average passes of the modern look's ambient occlusion (`renderer::occlusion`).
#[derive(Debug)]
pub(crate) struct OcclusionPipelines {
    /// The flat ground of streamed slices and shapes, each over what is there.
    pub(crate) ground: wgpu::RenderPipeline,
    /// Base and decal slices, through `vs_occlusion_depth`, nearest winning.
    pub(crate) streamed: wgpu::RenderPipeline,
    /// The instanced props; `None` when [`RenderPipelines::instanced`] is.
    pub(crate) instanced: Option<wgpu::RenderPipeline>,
    /// The horizon search over a full-screen triangle.
    pub(crate) search: wgpu::RenderPipeline,
    /// The search's result averaged over each texel's facet.
    pub(crate) average: wgpu::RenderPipeline,
}

/// The format of the depth the occlusion search reads: the scene's own is not readable as
/// exactly.
pub(crate) const OCCLUSION_DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The format of the normals the occlusion search reads.
pub(crate) const OCCLUSION_NORMAL_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgb10a2Unorm;
/// The format of the openness the main pass reads.
pub(crate) const OCCLUSION_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

/// The [`OcclusionPipelines`], whose `@group(0)` is `camera_layout`.
pub(crate) fn occlusion_pipelines(
    device: &wgpu::Device,
    camera_layout: &wgpu::BindGroupLayout,
    palette_layout: &wgpu::BindGroupLayout,
    pipelines: &RenderPipelines,
) -> OcclusionPipelines {
    let shader = crate::shader::mode13h_module(device);
    let model_layout = &pipelines.model_bind_group_layout;
    let model_primitive = wgpu::PrimitiveState {
        front_face: wgpu::FrontFace::Cw,
        cull_mode: Some(wgpu::Face::Back),
        ..primitive_state(wgpu::PrimitiveTopology::TriangleList)
    };
    let normals = [Some(screen_target_opaque(OCCLUSION_NORMAL_FORMAT))];
    let make = |label: &str,
                entry: &str,
                buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
                groups: &[Option<&wgpu::BindGroupLayout>],
                compare: wgpu::CompareFunction| {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: groups,
            immediate_size: 0,
        });
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: vertex_state(&shader, entry, buffers),
                fragment: Some(fragment_state(&shader, "fs_occlusion_depth", &normals)),
                primitive: model_primitive,
                depth_stencil: Some(depth_stencil(
                    OCCLUSION_DEPTH_FORMAT,
                    true,
                    compare,
                    wgpu::DepthBiasState::default(),
                )),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    let buffers = [
        Some(RenderPipelines::vertex_buffer_layout()),
        Some(RenderPipelines::apex_buffer_layout()),
    ];
    let groups = [
        Some(camera_layout),
        Some(palette_layout),
        Some(model_layout),
        Some(&pipelines.gouraud_bind_group_layout),
    ];
    let ground = make(
        "stunt_occlusion_ground_pipeline",
        "vs_occlusion_depth",
        &buffers,
        &groups,
        wgpu::CompareFunction::Always,
    );
    let streamed = make(
        "stunt_occlusion_depth_pipeline",
        "vs_occlusion_depth",
        &buffers,
        &groups,
        wgpu::CompareFunction::GreaterEqual,
    );
    let instanced = pipelines.instanced.as_ref().map(|instanced| {
        make(
            "stunt_instanced_occlusion_depth_pipeline",
            "vs_occlusion_depth_instanced",
            &[Some(RenderPipelines::vertex_buffer_layout())],
            &[
                Some(camera_layout),
                Some(palette_layout),
                Some(model_layout),
                Some(&instanced.layout),
            ],
            wgpu::CompareFunction::GreaterEqual,
        )
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stunt_occlusion_search_layout"),
        bind_group_layouts: &[Some(camera_layout)],
        immediate_size: 0,
    });
    let full_screen = |label: &str, entry: &str| {
        crate::prewarm::render_pipeline(
            device,
            &wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: vertex_state(&shader, "vs_occlusion_search", &[]),
                fragment: Some(fragment_state(
                    &shader,
                    entry,
                    &[Some(screen_target_opaque(OCCLUSION_FORMAT))],
                )),
                primitive: primitive_state(wgpu::PrimitiveTopology::TriangleList),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
        )
    };
    let search = full_screen("stunt_occlusion_search_pipeline", "fs_occlusion_search");
    let average = full_screen("stunt_occlusion_average_pipeline", "fs_occlusion_average");
    OcclusionPipelines {
        ground,
        streamed,
        instanced,
        search,
        average,
    }
}

/// An unblended `format` colour target.
fn screen_target_opaque(format: wgpu::TextureFormat) -> wgpu::ColorTargetState {
    wgpu::ColorTargetState {
        format,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    }
}

/// The colour target of every pipeline: the colour attachment, then the plane when the pass
/// carries one. Mode 13h flat rendering writes opaque colours, so neither state blends.
fn color_targets(
    color_format: wgpu::TextureFormat,
    plane_format: Option<wgpu::TextureFormat>,
) -> Vec<Option<wgpu::ColorTargetState>> {
    let mut targets = vec![Some(wgpu::ColorTargetState {
        format: color_format,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    })];
    if let Some(format) = plane_format {
        targets.push(Some(wgpu::ColorTargetState {
            format,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        }));
    }
    targets
}

/// A depth-stencil state over `format` that writes depth when `depth_write_enabled` and
/// compares with `depth_compare`, biased by `bias`.
fn depth_stencil(
    format: wgpu::TextureFormat,
    depth_write_enabled: bool,
    depth_compare: wgpu::CompareFunction,
    bias: wgpu::DepthBiasState,
) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format,
        depth_write_enabled: Some(depth_write_enabled),
        depth_compare: Some(depth_compare),
        stencil: wgpu::StencilState::default(),
        bias,
    }
}

/// The primitive state of *topology* with counter-clockwise front faces and no culling, the
/// base each pipeline's variant starts from.
fn primitive_state(topology: wgpu::PrimitiveTopology) -> wgpu::PrimitiveState {
    wgpu::PrimitiveState {
        topology,
        strip_index_format: None,
        front_face: wgpu::FrontFace::Ccw,
        cull_mode: None,
        unclipped_depth: false,
        polygon_mode: wgpu::PolygonMode::Fill,
        conservative: false,
    }
}

/// The vertex stage of `entry_point` in `shader` over `buffers`.
fn vertex_state<'a>(
    shader: &'a wgpu::ShaderModule,
    entry_point: &'a str,
    buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
) -> wgpu::VertexState<'a> {
    wgpu::VertexState {
        module: shader,
        entry_point: Some(entry_point),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        buffers,
    }
}

/// The fragment stage of `entry_point` in `shader` writing `targets`.
fn fragment_state<'a>(
    shader: &'a wgpu::ShaderModule,
    entry_point: &'a str,
    targets: &'a [Option<wgpu::ColorTargetState>],
) -> wgpu::FragmentState<'a> {
    wgpu::FragmentState {
        module: shader,
        entry_point: Some(entry_point),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        targets,
    }
}

/// Creates one render pipeline over *layout*, with the multisample, multiview and cache defaults
/// every pipeline here shares.
fn create_pipeline<'a>(
    device: &wgpu::Device,
    label: &'a str,
    layout: Option<&'a wgpu::PipelineLayout>,
    vertex: wgpu::VertexState<'a>,
    fragment: wgpu::FragmentState<'a>,
    primitive: wgpu::PrimitiveState,
    depth_stencil: wgpu::DepthStencilState,
) -> wgpu::RenderPipeline {
    crate::prewarm::render_pipeline(
        device,
        &wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout,
            vertex,
            fragment: Some(fragment),
            primitive,
            depth_stencil: Some(depth_stencil),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
    )
}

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
    /// The spinning rotors' blended triangles (`crate::rotors`): depth-tested, no depth write,
    /// premultiplied over, both faces.
    pub(crate) rotors: wgpu::RenderPipeline,
}

/// [`ParticlePipelines`] over the scene's camera and palette `groups` and colour `targets` (the
/// colour target, then the plane when the pass has one), depth-tested from `base_depth`, with
/// only `blend`'s spark pipelines built.
fn particle_pipelines(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    groups: [&wgpu::BindGroupLayout; 2],
    targets: &[Option<wgpu::ColorTargetState>],
    base_depth: &wgpu::DepthStencilState,
    sparks: Option<SparkBlend>,
    smoke_cards: bool,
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
    // Premultiplied over; the target's alpha kept.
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
            &over,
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
    let mut card_over = targets.to_vec();
    if let Some(Some(colour)) = card_over.first_mut() {
        colour.blend = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
    }
    if let Some(Some(plane)) = card_over.get_mut(1) {
        plane.write_mask = wgpu::ColorWrites::empty();
    }
    let card_buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: size_of::<crate::particles::SphereInstance>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Uint32x4],
    })];
    let smoke_cards = smoke_cards.then(|| {
        create_pipeline(
            device,
            "stunt_modern_smoke_card_pipeline",
            Some(&layout),
            vertex_state(shader, "vs_modern_smoke_card", &card_buffers),
            fragment_state(
                shader,
                pick("fs_modern_smoke_card", "fs_modern_smoke_card_plane"),
                &card_over,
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
            &card_over,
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
        rotors,
    }
}

/// A pipeline job: a scoped thread natively, run at once on wasm, which has no threads.
#[cfg(not(target_arch = "wasm32"))]
type Job<'scope, T> = std::thread::ScopedJoinHandle<'scope, T>;
#[cfg(target_arch = "wasm32")]
type Job<'scope, T> = (T, std::marker::PhantomData<&'scope ()>);

/// Starts `f` as a [`Job`] in `scope`.
#[cfg(not(target_arch = "wasm32"))]
fn spawn<'scope, T: Send + 'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    f: impl FnOnce() -> T + Send + 'scope,
) -> Job<'scope, T> {
    scope.spawn(f)
}
#[cfg(target_arch = "wasm32")]
fn spawn<'scope, T: Send + 'scope>(
    _scope: &'scope std::thread::Scope<'scope, '_>,
    f: impl FnOnce() -> T + Send + 'scope,
) -> Job<'scope, T> {
    (f(), std::marker::PhantomData)
}

/// The result of a [`Job`], re-raising a thread's panic on this thread.
#[cfg(not(target_arch = "wasm32"))]
fn join<T>(handle: Job<'_, T>) -> T {
    handle
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}
#[cfg(target_arch = "wasm32")]
fn join<T>(job: Job<'_, T>) -> T {
    job.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_no_pipeline_reads_share_a_key() {
        use crate::renderer::{Atmosphere, Sparks, SunPreset};

        let plain = ModernEffects::default();
        let key = |effects| PipelineKey::new(Look::Modern, effects);
        // Every field is named, so a new effect does not compile until it is placed here.
        let shared = ModernEffects {
            grade: true,
            vignette: true,
            detail: true,
            antialias: true,
            cel: false,
            bloom: true,
            sun_shadows: true,
            clouds: true,
            smoke: Smoke::Particles,
            explosions: plain.explosions,
            sparks: plain.sparks,
            dust: plain.dust,
            sun: SunPreset::Dusk,
            ambient_occlusion: plain.ambient_occlusion,
            lamp_lights: plain.lamp_lights,
            atmosphere: Atmosphere::Off,
        };
        assert_eq!(key(shared), key(plain));

        let blasts = |explosions, sparks| {
            key(ModernEffects {
                explosions,
                sparks,
                ..plain
            })
        };
        let sparks = |blend| Sparks {
            blend,
            ..Sparks::DEFAULT
        };
        let restyled = Sparks {
            under_sprites: false,
            width_percent: 100,
            ..Sparks::DEFAULT
        };
        assert_eq!(
            blasts(Explosions::Faceted, restyled),
            blasts(Explosions::Spheres, Sparks::DEFAULT)
        );

        let dust = ModernEffects {
            dust: true,
            ..plain
        };
        let billboards = ModernEffects {
            smoke: Smoke::Billboards,
            ..plain
        };
        assert_eq!(key(billboards), key(dust));

        let lamps = ModernEffects {
            lamp_lights: true,
            ..plain
        };
        let keys = [
            key(plain),
            blasts(Explosions::Spheres, sparks(SparkBlend::Added)),
            blasts(Explosions::Spheres, sparks(SparkBlend::Over)),
            blasts(Explosions::Spheres, sparks(SparkBlend::Halo)),
            blasts(Explosions::Spheres, sparks(SparkBlend::Hot)),
            key(dust),
            key(lamps),
            PipelineKey::new(Look::Mode13h, plain),
            PipelineKey::new(Look::Diagnostic, plain),
        ];
        for (at, one) in keys.iter().enumerate() {
            assert!(!keys[..at].contains(one), "{one:?} has a set of its own");
        }
        for look in [Look::Mode13h, Look::Diagnostic] {
            assert_eq!(PipelineKey::new(look, lamps), PipelineKey::new(look, plain));
        }
    }

    #[test]
    fn test_model_uniform_size() {
        assert_eq!(size_of::<ModelUniform>(), 96);
    }

    #[test]
    fn test_vertex_buffer_layout_stride_and_offsets() {
        let layout = RenderPipelines::vertex_buffer_layout();
        assert_eq!(layout.array_stride, 44);
        assert_eq!(layout.attributes.len(), 7);
        assert_eq!(layout.attributes[0].offset, 0);
        assert_eq!(layout.attributes[1].offset, 12);
        assert_eq!(layout.attributes[2].offset, 24);
        assert_eq!(layout.attributes[3].offset, 28);
        assert_eq!(layout.attributes[3].shader_location, 4);
        assert_eq!(layout.attributes[4].offset, 32);
        assert_eq!(layout.attributes[4].shader_location, 6);
        assert_eq!(layout.attributes[5].offset, 36);
        assert_eq!(layout.attributes[5].shader_location, 8);
        assert_eq!(layout.attributes[6].offset, 40);
        assert_eq!(layout.attributes[6].shader_location, 9);
        let apex = RenderPipelines::apex_buffer_layout();
        assert_eq!(apex.attributes.len(), 3);
        assert_eq!(apex.array_stride, 24);
        assert_eq!(apex.attributes[1].offset, 16);
        assert_eq!(apex.attributes[1].shader_location, 5);
        assert_eq!(apex.attributes[2].offset, 20);
        assert_eq!(apex.attributes[2].shader_location, 7);
    }
}
