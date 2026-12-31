//! Dual-Pipeline Depth-Bias Presentation Pipeline Architecture.
//!
//! Complies with Architectural Invariants:
//! - `[I3]` VGA Mode 13h palette index color mapping and flat shading.
//! - `[I5]` Ordered decal pass: `GreaterEqual` under reversed depth, no depth write, hardware
//!   depth bias toward the viewer (`constant: 2, slope_scale: 2.0, clamp: 0.0`; the modern look's constant is 32, ADR 0082).

mod actors;
mod depth;
mod ground_quads;
mod instanced;
mod lamps;
mod post;
mod shadows;
mod sprites;

pub(crate) use actors::{ActorOrderPipelines, ActorPaintPipelines, ParticlePipelines};
pub(crate) use depth::{
    OCCLUSION_DEPTH_FORMAT, OCCLUSION_FORMAT, OCCLUSION_NORMAL_FORMAT, OcclusionPipelines,
    SunDepthPipelines, occlusion_pipelines, sun_depth_pipelines,
};
pub(crate) use ground_quads::GroundQuadPipelines;
pub(crate) use instanced::InstancedPipelines;
pub(crate) use lamps::{LAMP_LIGHT_FORMAT, LampGlowPipeline, LampLightPipelines};
pub(crate) use post::{
    bloom_pipelines, credits_overlay_pipeline, label_pipeline, post_pipeline, post_shader,
};
pub(crate) use shadows::{SHADOW_BOX_SIZE, SHADOW_MASK_FORMAT, ShadowPipelines};
pub(crate) use sprites::SpritePipelines;

use actors::particle_pipelines;
use ground_quads::ground_quad_pipelines;
use instanced::instanced_pipelines;
use lamps::lamp_glow_pipeline;
use shadows::shadow_pipelines;
use sprites::sprite_pipelines;

use std::mem::offset_of;

use crate::mesh::ApexVertex;
use stunt_core::contracts::SodVertex;

use crate::renderer::{Explosions, Look, ModernEffects, Smoke, SparkBlend};

pub use stunt_core::frame::{
    LAYER_FIRST_ACTOR, LAYER_NONE, LAYER_OCEAN, LAYER_OVERLAY, LAYER_PROP, LAYER_TERRAIN,
};

/// The ink mask's format: how much the smoke covers each pixel.
pub(crate) const INK_MASK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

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
    /// target keeps (`shape id + 1`, zero for no shape); the last is nonzero for a draw whose
    /// vertices the parity look leaves where they project: a blitted image, or an actor of our
    /// own shape ([`Self::unplaced`]).
    pub(crate) layer: [u32; 4],
    /// The modern look's cel cross-fade ([`stunt_core::scene::CelBlend`]): the first word is
    /// 1 + the neighbouring cel's slot in the sprite atlas (0 for no fade), the second the
    /// neighbour's weight as `f32` bits; the third is nonzero for a shape the modern look draws
    /// without fog or haze ([`Self::airless`]); bit 0 of the last shades Gouraud faces in perspective
    /// ([`Self::perspective_shade`]), bit 1 shades a flat sea-coloured actor shape as the ocean
    /// ([`Self::sea_surface`]), and bits 8 to 15 are 1 + the scale index of an actor's shape
    /// in the parity look ([`Self::register_scale`]), 0 for none.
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

    /// This uniform drawing an actor of our own shape in the parity look: its corners stay where
    /// they project, and its Gouraud faces are shaded across the whole face rather than by
    /// `PLAYONE`'s edge walk, so its marks draw whole. Never set in the modern look, where
    /// `layer[3]` is a sprite's cel slot.
    #[must_use]
    pub(crate) fn unplaced(mut self) -> Self {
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

    /// This uniform drawing an actor of a game shape in the parity look, whose register unit
    /// is no finer than the shape's own, `2^(1 - scale_index)` m.
    #[must_use]
    pub(crate) fn register_scale(mut self, scale_index: u8) -> Self {
        self.cel_blend[3] |= (u32::from(scale_index) + 1) << 8;
        self
    }

    /// This uniform shading its Gouraud faces in perspective in the viewer looks, for a shape of
    /// ours: screen-linear shading leaves its corners' range on a face reaching behind the eye.
    #[must_use]
    pub(crate) fn perspective_shade(mut self) -> Self {
        self.cel_blend[3] |= 1;
        self
    }

    /// This uniform shading a flat sea-coloured game shape as the ocean plane in the modern look
    /// (#3790).
    #[must_use]
    pub(crate) fn sea_surface(mut self) -> Self {
        self.cel_blend[3] |= 2;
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
    /// The modern look's depth of the ground outlines, drawn before any ground; `None` in the
    /// other looks, whose `ground_edge_pipeline` writes it.
    pub(crate) ground_edge_depth_pipeline: Option<wgpu::RenderPipeline>,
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
    /// The modern look's unculled blackout shadow pipeline (solid black, colour writes on,
    /// tested just in front of the flat ground plane via `modern_over_depth`); `None` in other
    /// looks.
    pub(crate) blackout_shadow_pipeline: Option<wgpu::RenderPipeline>,
    /// A giant ground shadow at its place in the scenery walk: unculled, over all drawn before
    /// it, writing no depth; `None` in the diagnostic look, which keeps depth order.
    pub(crate) giant_shadow_pipeline: Option<wgpu::RenderPipeline>,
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
    /// The modern look's painted actors; `None` in every other look.
    pub(crate) actor_order: Option<ActorOrderPipelines>,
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
    /// The modern look's ground outlines from the ground cache, in place of
    /// `ground_edge_pipeline` and `ground_edge_depth_pipeline`.
    pub(crate) ground_quads: Option<GroundQuadPipelines>,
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
        // In the modern look the world's outlines are lit at their corners, through entry points
        // of their own; a decal's outline and the depth-only draws are not.
        let (lit_edge_vertex, lit_edge_fragment) = match look {
            Look::Modern if plane_format.is_some() => {
                ("vs_modern_edge_lit", "fs_modern_edge_lit_plane")
            }
            Look::Modern => ("vs_modern_edge_lit", "fs_modern_edge_lit"),
            Look::Mode13h | Look::Diagnostic => (scene_edge_vertex, scene_fragment),
        };
        // A decal's outline keeps its mark's colour in the looks with colours of their own.
        let edge_decal_vertex = match look {
            Look::Modern => "vs_modern_edge_decal",
            Look::Mode13h | Look::Diagnostic => scene_edge_vertex,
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
        // The parity look's painted actors alone draw through entry points of their own.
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
        // The sky draws at the cleared depth, only where nothing has written it since.
        let sky_depth_stencil = depth_stencil(
            depth_format,
            false,
            wgpu::CompareFunction::Equal,
            wgpu::DepthBiasState::default(),
        );
        // The bars ignore depth entirely, but must still match the pass's format.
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
            let (entry, fragment) = if primitive.topology == wgpu::PrimitiveTopology::LineList {
                (lit_edge_vertex, lit_edge_fragment)
            } else {
                (scene_vertex, scene_fragment)
            };
            create_pipeline(
                device,
                label,
                Some(&pipeline_layout),
                vertex_state(&shader_module, entry, &vertex_buffers),
                fragment_state(&shader_module, fragment, &targets),
                primitive,
                depth_stencil,
            )
        };

        let bar_shader = device.create_shader_module(wgpu::include_wgsl!("../shaders/bars.wgsl"));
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
                    shadow: create_pipeline(
                        device,
                        "stunt_actor_walk_shadow_pipeline",
                        Some(&pipeline_layout),
                        vertex_state(&shader_module, "vs_painted", &vertex_buffers),
                        fragment_state(&shader_module, painted_fragment, &targets),
                        primitive,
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

            let actor_order = spawn(scope, || {
                (look == Look::Modern).then(|| {
                    let mut masked = targets.clone();
                    for target in masked.iter_mut().flatten() {
                        target.write_mask = wgpu::ColorWrites::empty();
                    }
                    ActorOrderPipelines {
                        // The fragment shader only discards, as `scene_fragment` does, so no
                        // pixel is shaded for nothing.
                        lay: create_pipeline(
                            device,
                            "stunt_actor_order_lay_pipeline",
                            Some(&pipeline_layout),
                            vertex_state(&shader_module, scene_vertex, &vertex_buffers),
                            fragment_state(&shader_module, decal_depth_fragment, &masked),
                            model_primitive,
                            ground_depth_stencil.clone(),
                        ),
                        sea_lay: create_pipeline(
                            device,
                            "stunt_actor_order_sea_lay_pipeline",
                            Some(&pipeline_layout),
                            vertex_state(&shader_module, scene_vertex, &vertex_buffers),
                            fragment_state(&shader_module, "fs_modern_sea_lay", &masked),
                            model_primitive,
                            ground_depth_stencil.clone(),
                        ),
                        repaint: scene_pipeline(
                            "stunt_actor_order_repaint_pipeline",
                            model_primitive,
                            depth_stencil(
                                depth_format,
                                false,
                                wgpu::CompareFunction::GreaterEqual,
                                wgpu::DepthBiasState::default(),
                            ),
                        ),
                    }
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
                        fragment_state(&shader_module, decal_depth_fragment, &[]),
                        model_primitive,
                        wgpu::DepthStencilState {
                            depth_write_enabled: Some(true),
                            ..decal_depth_stencil.clone()
                        },
                    )
                })
            });

            // In the modern look a ground outline gives depth only where no ground covers it, so
            // that the sky stays off it: the outlines' depth is drawn first
            // (`ground_edge_depth_pipeline`), and the fills, which always pass, overwrite it. A
            // line's depth is its own, not the fill's at that pixel, which over a fill would
            // leave a crease for the cel ink (#3705).
            let ground_edge_pipeline = spawn(scope, || {
                scene_pipeline(
                    "stunt_ground_edge_pipeline",
                    edge_primitive,
                    wgpu::DepthStencilState {
                        depth_write_enabled: Some(look != Look::Modern),
                        ..ground_depth_stencil.clone()
                    },
                )
            });
            // The colour targets are masked: the draw writes depth alone, in the main pass, through
            // the fragment shader that only discards, so no pixel is shaded for nothing.
            let ground_edge_depth_pipeline = spawn(scope, || {
                (look == Look::Modern).then(|| {
                    let mut targets = targets.clone();
                    for target in targets.iter_mut().flatten() {
                        target.write_mask = wgpu::ColorWrites::empty();
                    }
                    create_pipeline(
                        device,
                        "stunt_ground_edge_depth_pipeline",
                        Some(&pipeline_layout),
                        vertex_state(&shader_module, scene_edge_vertex, &vertex_buffers),
                        fragment_state(&shader_module, decal_depth_fragment, &targets),
                        edge_primitive,
                        ground_depth_stencil.clone(),
                    )
                })
            });
            let ground_quads = spawn(scope, || {
                (look == Look::Modern).then(|| {
                    let mut masked = targets.clone();
                    for target in masked.iter_mut().flatten() {
                        target.write_mask = wgpu::ColorWrites::empty();
                    }
                    ground_quad_pipelines(
                        device,
                        &shader_module,
                        [camera_layout, palette_layout, &model_bind_group_layout],
                        edge_primitive,
                        (
                            &targets,
                            lit_edge_fragment,
                            wgpu::DepthStencilState {
                                depth_write_enabled: Some(false),
                                ..ground_depth_stencil.clone()
                            },
                        ),
                        (&masked, decal_depth_fragment, ground_depth_stencil.clone()),
                    )
                })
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
                create_pipeline(
                    device,
                    "stunt_edge_decal_pipeline",
                    Some(&pipeline_layout),
                    vertex_state(&shader_module, edge_decal_vertex, &vertex_buffers),
                    fragment_state(&shader_module, scene_fragment, &targets),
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
            let blackout_shadow_pipeline = spawn(scope, || {
                (look == Look::Modern).then(|| {
                    let entry = if plane_format.is_some() {
                        "fs_modern_blackout_shadow_plane"
                    } else {
                        "fs_modern_blackout_shadow"
                    };
                    create_pipeline(
                        device,
                        "stunt_modern_blackout_shadow_pipeline",
                        Some(&pipeline_layout),
                        vertex_state(&shader_module, scene_vertex, &vertex_buffers),
                        fragment_state(&shader_module, entry, &targets),
                        primitive,
                        depth_stencil(
                            depth_format,
                            false,
                            wgpu::CompareFunction::GreaterEqual,
                            wgpu::DepthBiasState::default(),
                        ),
                    )
                })
            });
            let giant_shadow_pipeline = spawn(scope, || {
                (look != Look::Diagnostic).then(|| {
                    scene_pipeline(
                        "stunt_giant_shadow_pipeline",
                        primitive,
                        depth_stencil(
                            depth_format,
                            false,
                            wgpu::CompareFunction::Always,
                            wgpu::DepthBiasState::default(),
                        ),
                    )
                })
            });
            let shadows = spawn(scope, || {
                (look == Look::Modern).then(|| {
                    shadow_pipelines(
                        device,
                        &shader_module,
                        &vertex_buffers,
                        [camera_layout, palette_layout, &model_bind_group_layout],
                        color_format,
                        [primitive, model_primitive],
                        [&base_depth_stencil, &decal_depth_stencil],
                    )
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
                        cel,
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
                        [terrain_fragment, lit_edge_fragment],
                        [&base_depth_stencil, &decal_depth_stencil],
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

            // Sky: drawn after the flat ground, where that left the depth clear, and never writing
            // it. It needs no model matrix.
            let sky_pipeline = spawn(scope, || {
                create_pipeline(
                    device,
                    "stunt_sky_pipeline",
                    Some(&sky_layout),
                    vertex_state(&shader_module, "vs_sky", &[]),
                    fragment_state(&shader_module, sky_fragment_entry, &targets),
                    primitive,
                    sky_depth_stencil.clone(),
                )
            });

            Self {
                ground_pipeline: join(ground_pipeline),
                ground_edge_pipeline: join(ground_edge_pipeline),
                ground_edge_depth_pipeline: join(ground_edge_depth_pipeline),
                base_pipeline: join(base_pipeline),
                terrain_pipeline: join(terrain_pipeline),
                sprite_pipeline: join(sprite_pipeline),
                decal_pipeline: join(decal_pipeline),
                decal_depth_pipeline: join(decal_depth_pipeline),
                shadow_pipeline: join(shadow_pipeline),
                blackout_shadow_pipeline: join(blackout_shadow_pipeline),
                giant_shadow_pipeline: join(giant_shadow_pipeline),
                edge_pipeline: join(edge_pipeline),
                edge_decal_pipeline: join(edge_decal_pipeline),
                particles: join(particles),
                actor_paint: join(actor_paint),
                actor_order: join(actor_order),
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
                ground_quads: join(ground_quads),
            }
        })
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
