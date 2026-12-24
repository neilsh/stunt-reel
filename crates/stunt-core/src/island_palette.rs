//! The open-model island's palette: the scene entries recoloured toward a short list of
//! hand-picked anchor colours, each keeping its own lightness (issue #1949).
//!
//! Applies whenever open models draw; a film drawn from its own shapes alone keeps the game's
//! palette, and pixel parity is judged on that path alone. Indices stay indices `[I3]`: only the colours the
//! 256 entries hold change.

use crate::contracts::{MODE_13H_PALETTE, PaletteControls};

/// Scene entries the remap rewrites: below 200, as entries from 200 hold the effect colours,
/// the sky gradient and the interface's.
pub const ISLAND_PALETTE_ENTRIES: usize = 200;

/// Chroma below which an entry counts as grey and takes `GREY_CAST` instead of an anchor's hue.
pub const GREY_CHROMA: f32 = 0.025;

/// The cool blue-grey `[a, b]` near-greys take, after the anchors' rock and asphalt.
const GREY_CAST: [f32; 2] = [-0.006, -0.025];

/// Weight of the lightness difference when picking an entry's anchor: hue and chroma decide,
/// lightness breaks near-ties, so a dark green picks a green rather than the asphalt.
const LIGHTNESS_WEIGHT: f32 = 0.3;

/// Anchor colours, held in `OKLab`, that the scene entries are recoloured toward.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IslandPalette {
    anchors: Vec<[f32; 3]>,
}

impl IslandPalette {
    /// The palette that recolours toward `anchors` (0-255 sRGB); `None` when there are none.
    #[must_use]
    pub fn new(anchors: &[(u8, u8, u8)]) -> Option<Self> {
        (!anchors.is_empty()).then(|| Self {
            anchors: anchors.iter().map(|&c| oklab(rgb(c))).collect(),
        })
    }

    /// `palette` with each entry below [`ISLAND_PALETTE_ENTRIES`] given the hue and chroma of
    /// its nearest anchor (or a cool blue-grey when it is a grey) at its own `OKLab` lightness.
    ///
    /// For the day palette: a film's faded one is [`Self::film_palette`].
    #[must_use]
    pub fn apply(&self, palette: &[(u8, u8, u8); 256]) -> [(u8, u8, u8); 256] {
        let mut out = *palette;
        for entry in out.iter_mut().take(ISLAND_PALETTE_ENTRIES) {
            *entry = self.recolour(*entry);
        }
        out
    }

    /// The palette `controls` produce, with each scene entry recoloured by day and then faded
    /// by [`PaletteControls::film_tone`]'s scene brightness and saturation, at 8 bits.
    #[must_use]
    pub fn film_palette(&self, controls: PaletteControls) -> [(u8, u8, u8); 256] {
        let [scene, _, saturation] = controls.film_tone();
        let mut out = controls.film_palette();
        for (entry, day) in out
            .iter_mut()
            .zip(MODE_13H_PALETTE)
            .take(ISLAND_PALETTE_ENTRIES)
        {
            *entry = fade(self.recolour(day), scene, saturation);
        }
        out
    }

    /// `colour` given the hue and chroma of its nearest anchor (or a cool blue-grey when it is a
    /// grey) at its own `OKLab` lightness, as [`Self::apply`] recolours a scene entry.
    #[must_use]
    pub fn recolour(&self, colour: (u8, u8, u8)) -> (u8, u8, u8) {
        let [l, a, b] = oklab(rgb(colour));
        let [a, b] = if a.hypot(b) > GREY_CHROMA {
            self.nearest([l, a, b])
        } else {
            GREY_CAST
        };
        srgb(from_oklab([l, a, b]))
    }

    /// `[a, b]` of the anchor nearest `lab`.
    fn nearest(&self, [l, a, b]: [f32; 3]) -> [f32; 2] {
        let dist = |k: &&[f32; 3]| {
            let [kl, ka, kb] = **k;
            LIGHTNESS_WEIGHT.mul_add(
                (kl - l) * (kl - l),
                (ka - a) * (ka - a) + (kb - b) * (kb - b),
            )
        };
        self.anchors
            .iter()
            .min_by(|x, y| dist(x).total_cmp(&dist(y)))
            .map_or([a, b], |k| [k[1], k[2]])
    }
}

/// `colour` mixed from its grey by `saturation`, then scaled by `scene`, as the shader fades
/// an open model's own colour.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "both levels are at most 1, so each channel is in 0..=255"
)]
fn fade(colour: (u8, u8, u8), scene: f32, saturation: f32) -> (u8, u8, u8) {
    let [r, g, b] = rgb(colour);
    let grey = 0.125f32.mul_add(b, 0.375f32.mul_add(r, 0.5 * g));
    let [r, g, b] = [r, g, b].map(|c| ((c - grey).mul_add(saturation, grey) * scene).round() as u8);
    (r, g, b)
}

fn rgb((r, g, b): (u8, u8, u8)) -> [f32; 3] {
    [r, g, b].map(f32::from)
}

/// `c` (0-255 sRGB per channel) as `OKLab` `[L, a, b]`.
#[must_use]
pub fn oklab(c: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = c.map(|c| {
        let c = c / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    let [l, m, s] = [
        0.051_445_993f32.mul_add(b, 0.412_221_47f32.mul_add(r, 0.536_332_54 * g)),
        0.107_396_96f32.mul_add(b, 0.211_903_5f32.mul_add(r, 0.680_699_5 * g)),
        0.629_978_7f32.mul_add(b, 0.088_302_46f32.mul_add(r, 0.281_718_85 * g)),
    ]
    .map(f32::cbrt);
    [
        (-0.004_072_047f32).mul_add(s, 0.210_454_26f32.mul_add(l, 0.793_617_8 * m)),
        0.450_593_7f32.mul_add(s, 1.977_998_5f32.mul_add(l, -2.428_592_2 * m)),
        (-0.808_675_77f32).mul_add(s, 0.025_904_037f32.mul_add(l, 0.782_771_77 * m)),
    ]
}

/// `OKLab` `[L, a, b]` as linear sRGB, clamped to `0..=1`.
fn from_oklab([l, a, b]: [f32; 3]) -> [f32; 3] {
    let l_ = 0.215_803_76f32.mul_add(b, 0.396_337_78f32.mul_add(a, l));
    let m_ = (-0.063_854_17f32).mul_add(b, (-0.105_561_346f32).mul_add(a, l));
    let s_ = (-1.291_485_5f32).mul_add(b, (-0.089_484_18f32).mul_add(a, l));
    let [l, m, s] = [l_, m_, s_].map(|v| v * v * v);
    [
        0.230_759_05f32.mul_add(s, 4.076_741_7f32.mul_add(l, -3.307_711_6 * m)),
        (-0.341_319_38f32).mul_add(s, (-1.268_438f32).mul_add(l, 2.609_757_4 * m)),
        1.707_614_7f32.mul_add(s, (-0.004_196_086_3f32).mul_add(l, -0.703_418_6 * m)),
    ]
    .map(|c| c.clamp(0.0, 1.0))
}

/// Linear `c` as an 8-bit sRGB entry.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "each channel is clamped to 0..=1 first, so the product is in 0..=255"
)]
fn srgb(c: [f32; 3]) -> (u8, u8, u8) {
    let [r, g, b] = c.map(|c| {
        let v = if c <= 0.003_130_8 {
            12.92 * c
        } else {
            1.055f32.mul_add(c.powf(1.0 / 2.4), -0.055)
        };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    });
    (r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::PALETTE_CONTROL_FULL;

    fn kenney() -> IslandPalette {
        IslandPalette::new(&[(96, 178, 80), (230, 212, 160), (200, 80, 75)]).expect("anchors")
    }

    #[test]
    fn no_anchors_is_no_palette() {
        assert_eq!(IslandPalette::new(&[]), None);
    }

    #[test]
    fn oklab_round_trips() {
        for c in [(0, 0, 0), (255, 255, 255), (96, 178, 80), (60, 110, 180)] {
            let back = srgb(from_oklab(oklab(rgb(c))));
            let d = |x: u8, y: u8| x.abs_diff(y);
            assert!(
                d(back.0, c.0) <= 1 && d(back.1, c.1) <= 1 && d(back.2, c.2) <= 1,
                "{c:?} -> {back:?}"
            );
        }
    }

    #[test]
    fn entries_from_200_and_lightness_are_kept() {
        let out = kenney().apply(&MODE_13H_PALETTE);
        assert_eq!(out[200..], MODE_13H_PALETTE[200..]);
        for (new, old) in out
            .iter()
            .zip(&MODE_13H_PALETTE)
            .take(ISLAND_PALETTE_ENTRIES)
        {
            let dl = (oklab(rgb(*new))[0] - oklab(rgb(*old))[0]).abs();
            // Gamut clamping may shift a saturated entry's lightness a little.
            assert!(dl < 0.08, "{old:?} -> {new:?}");
        }
    }

    #[test]
    fn a_warm_asphalt_grey_takes_the_cool_cast() {
        let out = kenney().recolour((112, 96, 96));
        let [_, _, b] = oklab(rgb(out));
        assert!(b < 0.0, "{out:?} has b {b}");
    }

    #[test]
    fn an_olive_median_takes_an_olive_anchor_not_grass() {
        // The road median's olive (#2240): with only grass and dirt to pick from it went green.
        let with_olive =
            IslandPalette::new(&[(96, 178, 80), (170, 130, 95), (108, 104, 60)]).expect("anchors");
        let out = with_olive.recolour((112, 96, 60));
        let distance = |to: (u8, u8, u8)| {
            let [_, a, b] = oklab(rgb(out));
            let [_, ta, tb] = oklab(rgb(to));
            ((a - ta).powi(2) + (b - tb).powi(2)).sqrt()
        };
        assert!(
            distance((108, 104, 60)) < distance((96, 178, 80)),
            "{out:?}"
        );
    }

    #[test]
    fn a_film_at_full_levels_draws_the_recoloured_day_palette() {
        let controls = PaletteControls::default();
        assert_eq!(
            kenney().film_palette(controls),
            kenney().apply(&controls.film_palette())
        );
    }

    #[test]
    fn a_film_with_no_saturation_draws_the_scene_entries_grey() {
        for brightness in [PALETTE_CONTROL_FULL, PALETTE_CONTROL_FULL / 2] {
            let out = kenney().film_palette(PaletteControls {
                saturation: 0,
                brightness,
                ..PaletteControls::default()
            });
            for (index, (r, g, b)) in out.into_iter().enumerate().take(ISLAND_PALETTE_ENTRIES) {
                assert!(r == g && g == b, "entry {index} is {r},{g},{b}");
            }
        }
    }

    #[test]
    fn the_scene_entries_fade_in_small_steps() {
        let at = |level: u16| {
            kenney().film_palette(PaletteControls {
                brightness: level * 512,
                ..PaletteControls::default()
            })
        };
        for level in (0..64).rev() {
            let (above, below) = (at(level + 1), at(level));
            for index in 0..ISLAND_PALETTE_ENTRIES {
                let (a, b) = (above[index], below[index]);
                assert!(
                    a.0.abs_diff(b.0) <= 4 && a.1.abs_diff(b.1) <= 4 && a.2.abs_diff(b.2) <= 4,
                    "entry {index} jumps from {a:?} to {b:?} below level {}",
                    level + 1
                );
            }
        }
    }

    #[test]
    fn a_faded_film_keeps_the_games_entries_from_200() {
        for controls in [
            PaletteControls {
                sky: 0x6000,
                ..PaletteControls::default()
            },
            PaletteControls {
                saturation: PALETTE_CONTROL_FULL / 2,
                ..PaletteControls::default()
            },
        ] {
            assert_eq!(
                kenney().film_palette(controls)[ISLAND_PALETTE_ENTRIES..],
                controls.film_palette()[ISLAND_PALETTE_ENTRIES..]
            );
        }
    }

    #[test]
    fn a_green_takes_the_anchor_hue() {
        let mut palette = MODE_13H_PALETTE;
        palette[1] = (40, 140, 40);
        let (r, g, b) = kenney().apply(&palette)[1];
        let [_, a, bb] = oklab(rgb((r, g, b)));
        let [_, ka, kb] = oklab(rgb((96, 178, 80)));
        assert!(
            (a - ka).abs() < 0.02 && (bb - kb).abs() < 0.02,
            "{r},{g},{b}"
        );
    }
}
