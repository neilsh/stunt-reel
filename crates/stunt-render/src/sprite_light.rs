//! The modern look's explosion lights (#1715): up to [`SPRITE_LIGHTS`] emissive `OP_ANIMATE`
//! sprites of a frame, each a point light at its centre, lighting the geometry round it
//! (`sprite_light` in `mode13h.wgsl`).
//!
//! A cel's light follows its own texels under the frame's palette: its strength is the cel's
//! emissive share (`sprite_emissive`'s rule, ported in [`emissive`]) and its colour the
//! emissive-weighted mean of those texels, so the light swells and fades with an explosion's cels
//! and with palette fades, and mid-grey smoke lights nothing. Viewer-only, like the rest of the modern
//! look: never scored or stored (`docs/SPEC.md` `[I3]`).

use std::collections::HashMap;

use glam::Vec3;
use stunt_core::scene::SpriteDraw;
use stunt_core::sprite::SpriteImage;

/// How many sprite lights a frame keeps (`SPRITE_LIGHTS` in `mode13h.wgsl`).
pub(crate) const SPRITE_LIGHTS: usize = 8;

/// A light's reach, as a multiple of its sprite's side: past it the light adds nothing.
pub(crate) const SPRITE_LIGHT_REACH: f32 = 4.0;

/// A light's strength for a cel whose texels are all fully emissive: what it adds, times the
/// facet's unlit colour, to a facet facing it from close by.
pub(crate) const SPRITE_LIGHT_GAIN: f32 = 1.5;

/// A texel counts as emissive from its chroma (fire) or its Rec. 709 luma (a white core) between
/// these (`SPRITE_CHROMA` and `SPRITE_LUMA` in `mode13h.wgsl`).
const SPRITE_CHROMA: [f32; 2] = [0.15, 0.45];
const SPRITE_LUMA: [f32; 2] = [0.75, 0.90];

/// The frame's sprite lights as the modern uniform holds them (`ModernUniform::sprite_lights`):
/// light `i` at `2 * i` (its eye-relative position, then its reach in metres) and `2 * i + 1`
/// (its colour times its strength, then padding), the kept lights first and a reach of 0 after
/// them.
pub(crate) type SpriteLights = [[f32; 4]; 2 * SPRITE_LIGHTS];

/// A light competing for one of the [`SPRITE_LIGHTS`] places.
pub(crate) struct RankedLight {
    /// The greater is kept first: the light's strength over its distance from the eye.
    pub(crate) rank: f32,
    /// Its eye-relative position, metres.
    pub(crate) at: Vec3,
    /// Its reach, metres.
    pub(crate) reach: f32,
    /// Its colour times its strength.
    pub(crate) colour: [f32; 3],
}

/// The [`SPRITE_LIGHTS`] lights of `lit` with the highest ranks, highest first, a tie to the
/// earlier, so a tick keeps the same ones every time (`[I4]`).
#[must_use]
pub(crate) fn pack_lights(mut lit: Vec<RankedLight>) -> SpriteLights {
    // A stable sort: equal ranks keep their order.
    lit.sort_by(|a, b| b.rank.total_cmp(&a.rank));
    let mut lights = [[0.0; 4]; 2 * SPRITE_LIGHTS];
    for ([place, colour], light) in lights.as_chunks_mut::<2>().0.iter_mut().zip(lit) {
        let RankedLight {
            at,
            reach,
            colour: [r, g, b],
            ..
        } = light;
        *place = [at.x, at.y, at.z, reach];
        *colour = [r, g, b, 0.0];
    }
    lights
}

/// One cel's palette indices counted, for its light under any palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CelCounts {
    /// How many of the cel's texels hold each palette index.
    counts: [u32; 256],
    /// The cel's texels, transparent ones included.
    texels: u32,
}

impl CelCounts {
    /// Counts `image`'s texels.
    #[must_use]
    pub(crate) fn of(image: &SpriteImage) -> Self {
        let mut counts = [0u32; 256];
        for &index in &image.pixels {
            if let Some(count) = counts.get_mut(usize::from(index)) {
                *count = count.saturating_add(1);
            }
        }
        Self {
            counts,
            texels: u32::from(image.width).saturating_mul(u32::from(image.height)),
        }
    }

    /// The cel's light under `palette`: its emissive share, the emissive weight of its opaque
    /// texels over all its texels (0 to 1), and its colour, their emissive-weighted mean scaled
    /// to unit Rec. 601 luma (`modern_tint`); `None` for a cel with nothing emissive.
    #[must_use]
    pub(crate) fn light(&self, palette: &[(u8, u8, u8); 256]) -> Option<(f32, [f32; 3])> {
        let mut weight = 0.0f32;
        let mut sum = [0.0f32; 3];
        for (&count, &(r, g, b)) in self.counts.iter().zip(palette).skip(1) {
            if count == 0 {
                continue;
            }
            let rgb = [r, g, b].map(|c| f32::from(c) / 255.0);
            #[expect(
                clippy::cast_precision_loss,
                reason = "a cel's texel count, at most 65535^2, as a weight"
            )]
            let w = count as f32 * emissive(rgb);
            weight += w;
            for (total, channel) in sum.iter_mut().zip(rgb) {
                *total += w * channel;
            }
        }
        if weight <= 0.0 || self.texels == 0 {
            return None;
        }
        let mean = sum.map(|c| c / weight);
        let luma = (0.299 * mean[0] + 0.587 * mean[1] + 0.114 * mean[2]).max(1e-4);
        #[expect(
            clippy::cast_precision_loss,
            reason = "a cel's texel count, at most 65535^2, as a divisor"
        )]
        let share = (weight / self.texels as f32).min(1.0);
        Some((share, mean.map(|c| c / luma)))
    }
}

/// `smoothstep` as WGSL defines it.
fn smoothstep([e0, e1]: [f32; 2], x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How emissive a texel of colour `rgb` (0 to 1) is, 0 to 1: `sprite_emissive` in `mode13h.wgsl`.
#[must_use]
pub(crate) fn emissive([r, g, b]: [f32; 3]) -> f32 {
    let chroma = r.max(g).max(b) - r.min(g).min(b);
    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    smoothstep(SPRITE_CHROMA, chroma).max(smoothstep(SPRITE_LUMA, luma))
}

/// The lights of `sprites` seen from `eye` (world `[I1]` metres) under `palette`, each cel's
/// counts by image id in `cels`: one per sprite whose cel gives light, at its centre, reaching
/// [`SPRITE_LIGHT_REACH`] times its side, [`SPRITE_LIGHT_GAIN`] times its share strong. At most
/// [`SPRITE_LIGHTS`] are kept, the strongest for their distance from the eye, a tie to the
/// earlier sprite, so a tick keeps the same ones every time (`[I4]`).
#[must_use]
pub(crate) fn sprite_lights<'a>(
    sprites: impl IntoIterator<Item = &'a SpriteDraw>,
    cels: &HashMap<u16, CelCounts>,
    palette: &[(u8, u8, u8); 256],
    eye: Vec3,
) -> SpriteLights {
    let lit = sprites
        .into_iter()
        .filter_map(|sprite| {
            let (share, colour) = cels.get(&sprite.image_id)?.light(palette)?;
            let at = Vec3::from_array(sprite.centre) - eye;
            let strength = SPRITE_LIGHT_GAIN * share;
            let reach = SPRITE_LIGHT_REACH * sprite.size;
            (reach > 0.0).then(|| RankedLight {
                rank: strength / at.length().max(1.0),
                at,
                reach,
                colour: colour.map(|c| c * strength),
            })
        })
        .collect();
    pack_lights(lit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::{MODE_13H_PALETTE, PaletteControls};

    /// A palette colour, `0..=1`.
    fn rgb(index: u8) -> [f32; 3] {
        let (r, g, b) = MODE_13H_PALETTE[usize::from(index)];
        [r, g, b].map(|c| f32::from(c) / 255.0)
    }

    /// The palette index, outside the sky's (224 to 239), that best fits `score`.
    fn pick(score: impl Fn([f32; 3]) -> f32) -> u8 {
        (1..=223u8)
            .max_by(|&a, &b| score(rgb(a)).total_cmp(&score(rgb(b))))
            .expect("a palette entry")
    }

    fn chroma(c: [f32; 3]) -> f32 {
        c.iter().copied().fold(0.0, f32::max) - c.iter().copied().fold(1.0, f32::min)
    }

    fn luma([r, g, b]: [f32; 3]) -> f32 {
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// The most saturated warm entry: fire.
    fn orange() -> u8 {
        pick(|c| chroma(c) - f32::from(u8::from(c[0] < c[2])))
    }

    /// A smoke grey: no chroma, mid luma.
    fn grey() -> u8 {
        pick(|c| -chroma(c) * 4.0 - (luma(c) - 0.5).abs())
    }

    /// A 4 by 4 cel, its first `opaque` texels `index` and the rest transparent.
    fn cel(index: u8, opaque: usize) -> SpriteImage {
        let mut pixels = vec![0; 16];
        for pixel in pixels.iter_mut().take(opaque) {
            *pixel = index;
        }
        SpriteImage {
            width: 4,
            height: 4,
            pixels,
        }
    }

    fn day() -> [(u8, u8, u8); 256] {
        PaletteControls::default().film_palette()
    }

    #[test]
    fn a_fire_cel_gives_a_warm_light_of_its_whole_share() {
        let (share, [r, _, b]) = CelCounts::of(&cel(orange(), 16))
            .light(&day())
            .expect("fire gives light");
        assert!((share - 1.0).abs() < 1e-6, "share {share}");
        assert!(r > b, "colour {r}, {b}");
    }

    #[test]
    fn smoke_gives_no_light() {
        assert_eq!(CelCounts::of(&cel(grey(), 16)).light(&day()), None);
        assert_eq!(CelCounts::of(&cel(0, 0)).light(&day()), None);
    }

    #[test]
    fn a_half_transparent_cel_gives_half_the_share() {
        let palette = day();
        let (whole, _) = CelCounts::of(&cel(orange(), 16))
            .light(&palette)
            .expect("light");
        let (half, _) = CelCounts::of(&cel(orange(), 8))
            .light(&palette)
            .expect("light");
        assert!((half - whole / 2.0).abs() < 1e-6, "{half} of {whole}");
    }

    #[test]
    fn a_faded_palette_dims_the_light() {
        let counts = CelCounts::of(&cel(orange(), 16));
        let (bright, _) = counts.light(&day()).expect("light");
        let faded = PaletteControls {
            brightness: 24,
            ..PaletteControls::default()
        }
        .film_palette();
        let dim = counts.light(&faded).map_or(0.0, |(share, _)| share);
        assert!(dim < bright, "{dim} under the fade, {bright} without");
    }

    #[test]
    fn the_rule_matches_the_shaders() {
        let shader = include_str!("shaders/mode13h.wgsl");
        for (name, [low, high]) in [
            ("SPRITE_CHROMA", SPRITE_CHROMA),
            ("SPRITE_LUMA", SPRITE_LUMA),
        ] {
            let line = format!("const {name}: vec2<f32> = vec2<f32>({low:.2}, {high:.2});");
            assert!(shader.contains(&line), "mode13h.wgsl lacks `{line}`");
        }
        let count = format!("const SPRITE_LIGHTS: u32 = {SPRITE_LIGHTS}u;");
        assert!(shader.contains(&count), "mode13h.wgsl lacks `{count}`");
    }

    /// `n` fire sprites 1 m across along `-z`, the `i`th `i + 1` metres from the eye.
    fn row_of_fire(n: u16) -> (Vec<SpriteDraw>, HashMap<u16, CelCounts>) {
        let sprites = (0..n)
            .map(|i| SpriteDraw {
                image_id: 1,
                centre: [0.0, 0.0, -f32::from(i + 1)],
                size: 1.0,
                actor: 0,
                after: None,
                blend: None,
            })
            .collect();
        (
            sprites,
            HashMap::from([(1, CelCounts::of(&cel(orange(), 16)))]),
        )
    }

    #[test]
    fn nine_fires_keep_the_eight_nearest_the_same_each_time() {
        let (sprites, cels) = row_of_fire(9);
        let lights = sprite_lights(&sprites, &cels, &day(), Vec3::ZERO);
        let places: Vec<[f32; 4]> = lights
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[place, _]| *place)
            .collect();
        let want: Vec<[f32; 4]> = (1..=8u8)
            .map(|i| [0.0, 0.0, -f32::from(i), SPRITE_LIGHT_REACH])
            .collect();
        assert_eq!(places, want);
        assert_eq!(lights, sprite_lights(&sprites, &cels, &day(), Vec3::ZERO));
    }

    #[test]
    fn unused_lights_reach_nowhere() {
        let (sprites, cels) = row_of_fire(2);
        let lights = sprite_lights(&sprites, &cels, &day(), Vec3::ZERO);
        assert_eq!(
            lights.get(4..),
            Some(&[[0.0; 4]; 2 * SPRITE_LIGHTS - 4][..])
        );
        let none = sprite_lights(std::iter::empty(), &cels, &day(), Vec3::ZERO);
        assert_eq!(none, [[0.0; 4]; 2 * SPRITE_LIGHTS]);
    }
}
