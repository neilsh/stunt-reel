//! The modern look's post chain: one full-screen pass from the scene colour into the destination.
//!
//! Built only when the modern look asks for a post effect or lamp lights (which copy the scene
//! texture), so every other page takes no extra pass. The scene pass draws into [`PostTargets`]' scene texture instead of the destination;
//! [`PostChain::encode`] then writes the destination from it. The plane attachment is never read
//! or written here, so the layer, index and shape planes are untouched.
//!
//! Effects, in the order they run:
//! - bloom (`ModernEffects::bloom`): the dual-filter chain of Jimenez, "Next Generation Post
//!   Processing in Call of Duty: Advanced Warfare" (SIGGRAPH 2014). A bright pass keeps the
//!   finished colour, times the bloom mask in its alpha (`bloom_mask` in `shaders/mode13h.wgsl`:
//!   only what gives light), whose Rec. 709 luma, with the vignette undone, lies above
//!   [`BLOOM_THRESHOLD_LOW`], weighted up to [`BLOOM_THRESHOLD_HIGH`]; 13-tap downsamples take
//!   it to a quarter of the scene ([`BLOOM_FIRST_DIVISOR`]), then halve it, into [`BLOOM_FORMAT`]
//!   levels until one is at most [`BLOOM_LEVEL_ROWS`] rows tall (a Karis
//!   average on the first); 9-tap tent upsamples add each level into the next larger one.
//! - FXAA (`ModernEffects::antialias`), FXAA 3.11 quality preset 12 at its published defaults
//!   (edge threshold 0.166, minimum 0.0833, sub-pixel 0.75), over Rec. 709 luma of the finished
//!   colour.
//! - Ink lines (`ModernEffects::cel`): a dark line where the main pass's depth bends, at
//!   silhouettes and creases between two colours, fading out with distance.
//! - The bloom's composite: the largest level times [`BLOOM_INTENSITY`] over the level count,
//!   vignetted like the scene, added to the pixel and clamped to 1.
//!
//! A pixel whose footprint holds no colour over the threshold gains exactly 0, so the bloom
//! leaves the page away from bright sources byte-identical (`shaders/post.wgsl`).

use wgpu::util::DeviceExt as _;

use super::{Look, ModernEffects, RenderOptions};
use crate::camera::ModernUniform;

/// The luma below which the bloom takes nothing.
///
/// Rec. 709 luma of the finished colour, vignette undone; above the day horizon's grey (index
/// 238, about 0.82), which distant ground fogs to, also after the grade lifts it.
pub const BLOOM_THRESHOLD_LOW: f32 = 0.86;
/// The luma from which the bloom takes the whole colour.
///
/// `smoothstep` between the two thresholds; at or below the sun glow's core, which is darkest
/// (about 0.91) with the sun straight up.
pub const BLOOM_THRESHOLD_HIGH: f32 = 0.90;
/// The share of the blurred bright colour added back, over the number of levels summed.
pub const BLOOM_INTENSITY: f32 = 0.5;
/// The bloom chain stops at the first level at most this many rows tall, so on a page over 128
/// rows the halo is roughly the same share of the picture, within a factor of two, at any size.
pub const BLOOM_LEVEL_ROWS: u32 = 32;
/// The first bloom level is the scene's size over this, rounded up: a quarter, not the half of
/// Jimenez's chain, which on lavapipe skips the costliest level's two passes (#1791).
pub const BLOOM_FIRST_DIVISOR: u32 = 4;
/// The bloom levels' texel format: renderable and filterable on every backend.
pub(crate) const BLOOM_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The uniform of one post pass: the texture it reads, the view rectangle, the effects.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct PostUniform {
    /// `1 / width`, `1 / height`, `width`, `height` of the texture the pass reads: the scene
    /// texture, or the bloom level above (downsample) or below (upsample).
    texel: [f32; 4],
    /// `[x, y, width, height]` of the view rectangle in scene pixels.
    view: [f32; 4],
    /// x: FXAA on (1.0) or off (0.0); y: the bloom's composite scale, 0 when off.
    flags: [f32; 4],
    /// The vignette to undo and redo: strength (0 when off), start, end; then ink lines on (1.0)
    /// or off (0.0).
    vignette: [f32; 4],
    /// The bright pass's luma thresholds, low and high, then unused.
    bloom: [f32; 4],
    /// `1 / width`, `1 / height`, `width`, `height` of the texture the pass writes.
    target_size: [f32; 4],
}

/// Whether `look` with `effects` draws through the post chain: the modern look with a post
/// effect, or with lamp lights, which copy the scene texture, as a window surface cannot be.
fn wants_post(look: Look, effects: ModernEffects) -> bool {
    look == Look::Modern
        && (effects.antialias || effects.bloom || effects.cel || effects.lamp_lights)
}

/// The post pipeline and what each destination's [`PostTargets`] bind to it.
pub(crate) struct PostChain {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    antialias: bool,
    ink: bool,
    vignette: bool,
    /// The bright-pass downsample, the downsample and the additive upsample, when bloom is on.
    bloom: Option<[wgpu::RenderPipeline; 3]>,
}

/// One destination's scene texture, the size of its page or window, and its bind groups.
pub(super) struct PostTargets {
    /// Where the scene pass draws its colour when a chain is built.
    pub(super) scene_view: wgpu::TextureView,
    /// Under cel shading, the smoke's cover of the ink lines (`SceneRenderer::encode_ink_depth`
    /// draws it).
    pub(super) ink_mask: Option<wgpu::TextureView>,
    bind_group: wgpu::BindGroup,
    bloom: Option<BloomTargets>,
}

/// The bloom chain's levels and the bind group each pass reads through.
struct BloomTargets {
    /// Each level, half the size of the one before, the first the scene's over
    /// [`BLOOM_FIRST_DIVISOR`].
    levels: Vec<wgpu::TextureView>,
    /// Per level, the downsample into it: from the scene for the first, else the level before.
    down: Vec<wgpu::BindGroup>,
    /// Per level but the last, the upsample into it from the level after.
    up: Vec<wgpu::BindGroup>,
}

impl PostChain {
    /// The chain for a destination of colour `format` when `options` ask the modern look for a
    /// post effect or for lamp lights (`wants_post`); else `None`, and nothing is built.
    pub(crate) fn open(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        options: RenderOptions,
    ) -> Option<Self> {
        let effects = options.effects;
        if !wants_post(options.look, effects) {
            return None;
        }
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stunt_post_layout"),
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
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // The bloom's largest level, which the finish adds.
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                // The main pass's depth, for the ink lines.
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
                // The smoke's cover of the ink lines.
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("stunt_post_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        let shader = crate::pipeline::post_shader(device);
        let pipeline = crate::pipeline::post_pipeline(device, &shader, format, &layout);
        let bloom = effects
            .bloom
            .then(|| crate::pipeline::bloom_pipelines(device, &shader, &layout));
        Some(Self {
            pipeline,
            layout,
            sampler,
            format,
            antialias: effects.antialias,
            ink: effects.cel,
            vignette: effects.vignette,
            bloom,
        })
    }

    /// A destination's targets: a `width` x `height` scene texture whose view rectangle
    /// `view` (`[x, y, width, height]` in pixels) the pass reads.
    pub(super) fn targets(
        &self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
        view: [u32; 4],
        depth: &wgpu::TextureView,
    ) -> PostTargets {
        let (width, height) = (width.max(1), height.max(1));
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_post_scene_texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            // The summed light pool copies it (`lamps`).
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let scene_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let ink_mask = self.ink.then(|| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("stunt_post_ink_mask"),
                    size: texture.size(),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: crate::pipeline::INK_MASK_FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        });
        let [x, y, w, h] = view.map(|v| v as f32);
        let base = PostUniform {
            texel: texel_of(width, height),
            view: [x, y, w.max(1.0), h.max(1.0)],
            flags: [f32::from(u8::from(self.antialias)), 0.0, 0.0, 0.0],
            vignette: [
                if self.vignette {
                    ModernUniform::VIGNETTE
                } else {
                    0.0
                },
                ModernUniform::VIGNETTE_START,
                ModernUniform::VIGNETTE_END,
                f32::from(u8::from(self.ink)),
            ],
            bloom: [BLOOM_THRESHOLD_LOW, BLOOM_THRESHOLD_HIGH, 0.0, 0.0],
            target_size: texel_of(width, height),
        };
        let bloom = self
            .bloom
            .is_some()
            .then(|| self.bloom_targets(device, &scene_view, depth, width, height, base));
        let (bloom_view, scale) = match &bloom {
            Some(bloom) => (
                bloom.levels.first().unwrap_or(&scene_view),
                BLOOM_INTENSITY / bloom.levels.len() as f32,
            ),
            None => (&scene_view, 0.0),
        };
        let uniform = PostUniform {
            flags: [base.flags[0], scale, 0.0, 0.0],
            ..base
        };
        let bind_group = self.bind_group(
            device,
            "stunt_post",
            // Without ink the shader does not read the third.
            [
                &scene_view,
                bloom_view,
                ink_mask.as_ref().unwrap_or(&scene_view),
            ],
            depth,
            uniform,
        );
        PostTargets {
            scene_view,
            ink_mask,
            bind_group,
            bloom,
        }
    }

    /// The bloom levels for a `width` x `height` scene and the bind groups of their passes, each
    /// pass's uniform `base` with its source and target sizes.
    fn bloom_targets(
        &self,
        device: &wgpu::Device,
        scene_view: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        width: u32,
        height: u32,
        base: PostUniform,
    ) -> BloomTargets {
        let sizes = bloom_level_sizes(width, height);
        let levels: Vec<wgpu::TextureView> = sizes
            .iter()
            .map(|&(w, h)| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some("stunt_post_bloom_level"),
                        size: wgpu::Extent3d {
                            width: w,
                            height: h,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: BLOOM_FORMAT,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                            | wgpu::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                        texture_binding_view_dimension: None,
                    })
                    .create_view(&wgpu::TextureViewDescriptor::default())
            })
            .collect();
        let pass = |source: &wgpu::TextureView, source_size: (u32, u32), target: (u32, u32)| {
            let uniform = PostUniform {
                texel: texel_of(source_size.0, source_size.1),
                target_size: texel_of(target.0, target.1),
                ..base
            };
            // The bloom passes do not read the mask.
            self.bind_group(device, "stunt_post_bloom", [source; 3], depth, uniform)
        };
        let mut down = Vec::with_capacity(levels.len());
        let mut up = Vec::with_capacity(levels.len());
        let mut source = (scene_view, (width, height));
        for (level, &size) in levels.iter().zip(&sizes) {
            down.push(pass(source.0, source.1, size));
            source = (level, size);
        }
        for ((smaller, &smaller_size), &larger_size) in
            levels.iter().zip(&sizes).skip(1).zip(&sizes)
        {
            up.push(pass(smaller, smaller_size, larger_size));
        }
        BloomTargets { levels, down, up }
    }

    /// A bind group reading `source` (binding 0), `bloom` (binding 3) and `ink_mask` (binding 5)
    /// with `uniform`.
    fn bind_group(
        &self,
        device: &wgpu::Device,
        label: &str,
        [source, bloom, ink_mask]: [&wgpu::TextureView; 3],
        depth: &wgpu::TextureView,
        uniform: PostUniform,
    ) -> wgpu::BindGroup {
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: bytemuck::bytes_of(&uniform),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(source),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(bloom),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(ink_mask),
                },
            ],
        })
    }

    /// Writes `dst` from `targets`' scene texture: cleared to `clear`, then the view rectangle
    /// `view` (`[x, y, width, height]` in pixels) drawn through the chain's effects.
    pub(super) fn encode(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        targets: &PostTargets,
        dst: &wgpu::TextureView,
        view: [u32; 4],
        clear: wgpu::Color,
    ) {
        if let (Some([first, down, up]), Some(bloom)) = (&self.bloom, &targets.bloom) {
            for (i, (level, group)) in bloom.levels.iter().zip(&bloom.down).enumerate() {
                let pipeline = if i == 0 { first } else { down };
                bloom_pass(
                    encoder,
                    level,
                    wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    pipeline,
                    group,
                );
            }
            for (level, group) in bloom.levels.iter().zip(&bloom.up).rev() {
                bloom_pass(encoder, level, wgpu::LoadOp::Load, up, group);
            }
        }
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stunt_post_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: dst,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let [x, y, width, height] = view;
        if width == 0 || height == 0 {
            return;
        }
        rpass.set_scissor_rect(x, y, width, height);
        rpass.set_pipeline(&self.pipeline);
        rpass.set_bind_group(0, &targets.bind_group, &[]);
        rpass.draw(0..3, 0..1);
    }
}

/// One full-screen bloom pass of `pipeline` into `level`, reading through `group`.
fn bloom_pass(
    encoder: &mut wgpu::CommandEncoder,
    level: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
    pipeline: &wgpu::RenderPipeline,
    group: &wgpu::BindGroup,
) {
    let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("stunt_post_bloom_pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: level,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    rpass.set_pipeline(pipeline);
    rpass.set_bind_group(0, group, &[]);
    rpass.draw(0..3, 0..1);
}

/// `1 / width`, `1 / height`, `width`, `height`.
fn texel_of(width: u32, height: u32) -> [f32; 4] {
    let (w, h) = (width as f32, height as f32);
    [1.0 / w, 1.0 / h, w, h]
}

/// The bloom levels' sizes for a `width` x `height` scene: each half the one before, rounded up,
/// the first the scene's over [`BLOOM_FIRST_DIVISOR`], the last the first at most
/// [`BLOOM_LEVEL_ROWS`] rows tall.
fn bloom_level_sizes(width: u32, height: u32) -> Vec<(u32, u32)> {
    let half = |v: u32| v.div_ceil(2).max(1);
    let first = |v: u32| v.div_ceil(BLOOM_FIRST_DIVISOR).max(1);
    let mut size = (first(width), first(height));
    let mut sizes = vec![size];
    while size.1 > BLOOM_LEVEL_ROWS {
        size = (half(size.0), half(size.1));
        sizes.push(size);
    }
    sizes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_near_plane_matches_the_shaders() {
        let near = crate::camera::MODERN_NEAR_CLIP;
        for (file, shader, name) in [
            (
                "post.wgsl",
                include_str!("../shaders/post.wgsl"),
                "INK_NEAR",
            ),
            (
                "mode13h.wgsl",
                include_str!("../shaders/mode13h.wgsl"),
                "NEAR_W",
            ),
        ] {
            let line = format!("const {name}: f32 = {near};");
            assert!(shader.contains(&line), "{file} lacks `{line}`");
        }
    }

    #[test]
    fn lamp_lights_alone_open_the_modern_look_s_chain() {
        let plain = ModernEffects {
            antialias: false,
            bloom: false,
            cel: false,
            lamp_lights: false,
            ..ModernEffects::default()
        };
        let lamps = ModernEffects {
            lamp_lights: true,
            ..plain
        };
        assert!(!wants_post(Look::Modern, plain));
        assert!(wants_post(Look::Modern, lamps));
        assert!(!wants_post(Look::Mode13h, lamps));
    }

    #[test]
    fn the_bloom_chain_stops_at_a_level_32_rows_tall() {
        assert_eq!(bloom_level_sizes(320, 240), [(80, 60), (40, 30)]);
        assert_eq!(
            bloom_level_sizes(1280, 960),
            [(320, 240), (160, 120), (80, 60), (40, 30)]
        );
        assert_eq!(bloom_level_sizes(1, 1), [(1, 1)]);
        assert_eq!(bloom_level_sizes(401, 65), [(101, 17)]);
    }

    /// The Rec. 709 luma of an 8-bit colour.
    fn luma([r, g, b]: [f32; 3]) -> f32 {
        (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0
    }

    /// What the grade makes of `rgb` (8-bit), by the formula in `modern_finish`.
    fn graded(rgb: [f32; 3]) -> [f32; 3] {
        let l = luma(rgb) * 255.0;
        let warm = [1.0, 0.35, -1.0];
        let mut out = rgb;
        for (c, w) in out.iter_mut().zip(warm) {
            let saturated = l + (*c - l) * ModernUniform::GRADE_SATURATION;
            let contrasted = (saturated - 127.5) * ModernUniform::GRADE_CONTRAST + 127.5;
            *c = (contrasted + 255.0 * ModernUniform::GRADE_WARM * w).clamp(0.0, 255.0);
        }
        out
    }

    #[test]
    fn the_bright_pass_takes_the_suns_glow_and_none_of_the_sky() {
        let palette = stunt_core::contracts::PaletteControls::default().film_palette();
        let colour = |i: usize| {
            let (r, g, b) = palette.get(i).copied().unwrap_or_default();
            [r, g, b].map(f32::from)
        };
        let sun = colour(239);
        assert!(luma(sun) >= BLOOM_THRESHOLD_HIGH, "the sun {}", luma(sun));
        // The sky gradient (224 to 238, the last the horizon and fog colour) takes nothing, with
        // or without the grade; the glow's core over each takes the whole colour.
        for i in 224..=238 {
            let sky = colour(i);
            for c in [sky, graded(sky)] {
                assert!(luma(c) < BLOOM_THRESHOLD_LOW, "entry {i}: {}", luma(c));
            }
            let core: [f32; 3] = std::array::from_fn(|k| {
                let (s, t) = (sky.get(k).copied(), sun.get(k).copied());
                let (s, t) = (s.unwrap_or_default(), t.unwrap_or_default());
                s + (t - s) * ModernUniform::GLOW
            });
            assert!(
                luma(core) >= BLOOM_THRESHOLD_HIGH,
                "the glow's core over entry {i}: {}",
                luma(core)
            );
        }
    }
}
