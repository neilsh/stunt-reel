//! Authentic IBM PC VGA Mode 13h 256-color palette mapping.
//!
//! Adheres strictly to Architectural Invariant `[I3]`.
//! Entries 0..239 are the Stunt Island scene palette from the community
//! `SODParse/pal.h`; entries 240..254 are the 48-byte palette `PLAYONE.EXE`
//! loads from its embedded segment `0x1DE7` (image `0x1DE74`, also chunk
//! `0x801E`), and entry 255 is the `0x3F` written over it by `0x48E0..0x48EF`.
//! Every channel is a 6-bit DAC level shifted left by two. The table is
//! game-derived, not the IBM VGA default and not synthetic; see `NOTICE.md`
//! and `research/playone-exe/palette-fade.md`.

/// Authentic VGA Mode 13h 256-color DAC palette RGB entries (0..255).
pub const MODE_13H_PALETTE: [(u8, u8, u8); 256] = [
    (0, 0, 0),
    (4, 4, 4),
    (12, 12, 12),
    (20, 20, 20),
    (32, 28, 28),
    (40, 36, 36),
    (48, 40, 40),
    (56, 48, 48),
    (64, 56, 56),
    (76, 64, 64),
    (84, 72, 72),
    (92, 80, 80),
    (100, 88, 88),
    (108, 96, 96),
    (116, 104, 104),
    (128, 112, 112),
    (60, 12, 24),
    (72, 12, 28),
    (84, 16, 32),
    (96, 20, 36),
    (108, 20, 40),
    (120, 24, 48),
    (132, 24, 52),
    (144, 28, 56),
    (156, 32, 60),
    (168, 32, 64),
    (180, 36, 68),
    (196, 40, 76),
    (208, 40, 80),
    (220, 44, 84),
    (248, 108, 176),
    (252, 156, 220),
    (80, 64, 64),
    (84, 68, 68),
    (88, 72, 72),
    (96, 80, 80),
    (100, 84, 84),
    (104, 92, 92),
    (112, 96, 96),
    (116, 104, 104),
    (120, 108, 108),
    (128, 116, 116),
    (132, 120, 120),
    (136, 128, 128),
    (144, 132, 132),
    (148, 140, 140),
    (152, 144, 144),
    (160, 152, 152),
    (164, 156, 156),
    (168, 160, 160),
    (176, 168, 168),
    (180, 172, 172),
    (184, 180, 180),
    (192, 184, 184),
    (196, 192, 192),
    (200, 196, 196),
    (208, 204, 204),
    (212, 208, 208),
    (216, 216, 216),
    (224, 220, 220),
    (228, 228, 228),
    (232, 232, 232),
    (240, 240, 240),
    (244, 244, 244),
    (60, 52, 32),
    (64, 56, 36),
    (72, 64, 40),
    (76, 64, 40),
    (84, 72, 44),
    (88, 76, 48),
    (96, 84, 52),
    (100, 84, 52),
    (108, 92, 56),
    (112, 96, 60),
    (120, 104, 64),
    (128, 108, 68),
    (132, 112, 72),
    (140, 120, 76),
    (144, 124, 76),
    (152, 128, 80),
    (156, 132, 84),
    (164, 140, 88),
    (168, 144, 88),
    (176, 148, 92),
    (180, 152, 96),
    (188, 160, 100),
    (196, 168, 104),
    (200, 172, 108),
    (208, 176, 112),
    (212, 180, 112),
    (220, 188, 116),
    (224, 192, 120),
    (232, 196, 124),
    (236, 200, 124),
    (244, 208, 128),
    (252, 216, 136),
    (40, 36, 24),
    (40, 40, 24),
    (48, 44, 28),
    (48, 48, 28),
    (56, 52, 32),
    (56, 56, 32),
    (64, 60, 36),
    (64, 60, 36),
    (68, 68, 40),
    (72, 68, 40),
    (76, 72, 44),
    (84, 80, 48),
    (84, 80, 48),
    (92, 84, 52),
    (92, 88, 52),
    (96, 92, 56),
    (100, 96, 60),
    (104, 100, 60),
    (108, 104, 64),
    (112, 108, 64),
    (116, 112, 68),
    (120, 116, 72),
    (128, 120, 72),
    (128, 124, 76),
    (132, 128, 76),
    (136, 128, 80),
    (140, 136, 84),
    (144, 136, 84),
    (148, 140, 88),
    (152, 144, 88),
    (156, 148, 92),
    (164, 156, 96),
    (0, 0, 0),
    (52, 24, 0),
    (68, 28, 0),
    (84, 36, 4),
    (100, 44, 12),
    (120, 56, 24),
    (140, 72, 32),
    (156, 84, 52),
    (28, 40, 96),
    (40, 48, 116),
    (56, 52, 136),
    (60, 64, 144),
    (68, 80, 160),
    (80, 96, 176),
    (96, 116, 196),
    (112, 132, 216),
    (112, 84, 76),
    (124, 96, 88),
    (140, 112, 104),
    (156, 128, 120),
    (168, 144, 132),
    (184, 160, 152),
    (200, 176, 168),
    (216, 196, 188),
    (76, 72, 96),
    (84, 84, 112),
    (100, 100, 132),
    (120, 120, 148),
    (136, 136, 164),
    (152, 156, 176),
    (168, 176, 196),
    (184, 188, 200),
    (80, 96, 80),
    (96, 112, 96),
    (116, 132, 116),
    (132, 148, 132),
    (152, 168, 152),
    (172, 188, 172),
    (188, 204, 188),
    (208, 224, 208),
    (32, 48, 8),
    (36, 52, 8),
    (44, 60, 8),
    (48, 68, 12),
    (56, 76, 12),
    (60, 80, 16),
    (68, 88, 16),
    (76, 96, 20),
    (84, 104, 20),
    (96, 112, 20),
    (100, 120, 24),
    (112, 128, 24),
    (120, 136, 32),
    (124, 144, 28),
    (128, 148, 32),
    (136, 152, 32),
    (140, 156, 36),
    (148, 160, 48),
    (152, 164, 64),
    (156, 168, 72),
    (164, 172, 88),
    (164, 176, 92),
    (172, 180, 88),
    (184, 184, 100),
    (36, 68, 20),
    (44, 80, 24),
    (52, 92, 32),
    (60, 104, 36),
    (68, 120, 44),
    (80, 132, 52),
    (88, 144, 60),
    (100, 160, 68),
    (196, 56, 0),
    (224, 84, 0),
    (252, 128, 0),
    (240, 184, 28),
    (20, 140, 184),
    (60, 84, 108),
    (208, 8, 160),
    (148, 0, 108),
    (16, 72, 120),
    (252, 0, 252),
    (252, 0, 252),
    (252, 0, 252),
    (252, 0, 252),
    (160, 152, 152),
    (116, 104, 104),
    (252, 0, 0),
    (240, 136, 0),
    (252, 184, 0),
    (252, 228, 0),
    (252, 244, 236),
    (140, 144, 168),
    (160, 164, 184),
    (176, 180, 204),
    (196, 200, 220),
    (64, 148, 232),
    (64, 156, 232),
    (48, 164, 236),
    (52, 172, 244),
    (68, 176, 240),
    (80, 176, 236),
    (96, 180, 232),
    (108, 184, 232),
    (124, 188, 228),
    (136, 192, 224),
    (152, 192, 232),
    (164, 200, 236),
    (180, 204, 244),
    (192, 216, 248),
    (208, 224, 252),
    (252, 248, 148),
    (0, 0, 0),
    (64, 48, 48),
    (80, 72, 72),
    (96, 80, 76),
    (120, 96, 88),
    (144, 120, 116),
    (164, 144, 140),
    (236, 12, 0),
    (40, 28, 20),
    (48, 40, 32),
    (72, 60, 60),
    (104, 88, 88),
    (128, 104, 100),
    (156, 132, 128),
    (184, 168, 152),
    (252, 252, 252),
];

/// Returns the 8-bit integer `(R, G, B)` tuple for a Mode 13h palette index (`0..=255`).
#[inline]
#[expect(
    clippy::indexing_slicing,
    reason = "a u8 index cannot leave the 256-entry table"
)]
#[must_use]
pub fn get_palette_rgb(index: u8) -> (u8, u8, u8) {
    MODE_13H_PALETTE[usize::from(index)]
}

/// Returns the normalized floating-point `(R, G, B)` tuple in `[0.0, 1.0]`.
#[inline]
#[must_use]
pub fn get_palette_rgb_float(index: u8) -> (f32, f32, f32) {
    let (r, g, b) = get_palette_rgb(index);
    (
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
    )
}

/// Film variable value at which brightness and saturation are unchanged (`0x8000`).
pub const PALETTE_CONTROL_FULL: u16 = 0x8000;

/// Palette entries rebuilt from the film variables (`0..240`); the 16 cursor and
/// button-bar entries above them never change.
pub const FILM_PALETTE_ENTRIES: usize = 240;

/// Sky colour pairs at `DS:0x09DE`, 6-bit DAC units: `(day, night)` for the R, G, B of
/// the zenith colour, then of the horizon colour (`research/playone-exe/palette-fade.md`).
const SKY_COLOUR_PAIRS: [[u8; 2]; 6] = [[0, 0], [40, 0], [63, 0], [52, 26], [52, 0], [52, 26]];

/// Entries 213-214 for day (`DS:0x09F0`) and night (`DS:0x09F6`), 6-bit DAC units.
const LIGHT_ENTRIES: [[[u8; 3]; 2]; 2] =
    [[[40, 38, 38], [29, 26, 26]], [[63, 46, 0], [56, 55, 55]]];

/// First palette entry of the 15-step sky gradient written from [`SKY_COLOUR_PAIRS`].
const SKY_GRADIENT_FIRST: usize = 224;

/// First of the two entries replaced from [`LIGHT_ENTRIES`].
const LIGHT_ENTRY_FIRST: usize = 213;

/// The film variables `PLAYONE.EXE` builds the palette from (`CS:0x0EE6` → `CS:0x0FD2`).
///
/// Raw `u16` values of film variables 13, 14 and 15, sampled per frame with the same
/// linear interpolation as `PLAYONE` (`CS:0x136F`). [`Self::default`] is the unfaded day
/// palette, not what a film that never sets the variables gets: the player starts all 16 at 0 (black).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PaletteControls {
    /// Var 13: night term. `|value| - 0x2000`, clamped to `0..=0x4000`, darkens the
    /// scene entries, moves the sky gradient toward its night colours and, from
    /// `0x2000` on, switches entries 213-214 to their night colours.
    pub sky: u16,
    /// Var 14: brightness; [`PALETTE_CONTROL_FULL`] is unchanged, `0` is black.
    pub brightness: u16,
    /// Var 15: saturation; [`PALETTE_CONTROL_FULL`] is unchanged, `0` is grey.
    pub saturation: u16,
}

impl Default for PaletteControls {
    fn default() -> Self {
        Self {
            sky: 0,
            brightness: PALETTE_CONTROL_FULL,
            saturation: PALETTE_CONTROL_FULL,
        }
    }
}

impl PaletteControls {
    /// Scene brightness (night darkening included), plain brightness and saturation, each a
    /// share of 1, for a colour outside the palette; [`Self::default`] gives 1 of each.
    #[must_use]
    pub fn film_tone(&self) -> [f32; 3] {
        let levels = self.levels();
        [
            levels.scene_brightness,
            levels.brightness,
            levels.saturation,
        ]
        .map(|level| f32::from(u8::try_from(level).unwrap_or(64)) / 64.0)
    }

    /// The levels [`Self::film_palette`] and [`Self::film_tone`] share.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "night and brightness are each at most 64, so every product is below 2^15 in i32"
    )]
    fn levels(self) -> Levels {
        // Night term: |var13| - 0x2000 clamped to 0..=0x4000; its high byte is 0..=64.
        let night_term = (i32::from(self.sky.cast_signed()).abs() - 0x2000).clamp(0, 0x4000);
        let night = night_term >> 8;
        // Brightness and saturation: high byte halved, rounding up, so 0x8000 is 64.
        let half_high = |value: u16| i32::from(((value >> 8) as u8).div_ceil(2)).min(64);
        let brightness = half_high(self.brightness);
        Levels {
            night,
            // The scene entries below the split are also darkened by the night term.
            scene_brightness: ((0x80 - (night + (night >> 1))) * brightness * 2) >> 8,
            brightness,
            saturation: half_high(self.saturation),
        }
    }

    /// Builds the 8-bit palette these controls produce, as `CS:0x0FD2` does.
    ///
    /// Entries `0..240` are rebuilt from [`MODE_13H_PALETTE`] in 6-bit DAC units, with
    /// the sky gradient (224-238) and entries 213-214 replaced first; entries 240-255
    /// are returned unchanged. Output keeps the table's `level * 4` expansion.
    #[must_use]
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "6-bit DAC levels (0..=63), night, brightness and saturation (each at most 64) and a 15-step ramp keep every product below 2^20 in i32"
    )]
    pub fn film_palette(&self) -> [(u8, u8, u8); 256] {
        let mut base: [[i32; 3]; 256] = MODE_13H_PALETTE
            .map(|(r, g, b)| [i32::from(r >> 2), i32::from(g >> 2), i32::from(b >> 2)]);

        let Levels {
            night,
            scene_brightness,
            brightness,
            saturation,
        } = self.levels();

        // Zenith and horizon colours, then the 15-step gradient between them. `/` on
        // `i32` truncates toward zero like `idiv`; `>> 6` floors like `imul; shl; ah`.
        let [zr, zg, zb, hr, hg, hb] = SKY_COLOUR_PAIRS.map(|[day, night_colour]| {
            let day = i32::from(day);
            day + (((i32::from(night_colour) - day) * night) >> 6)
        });
        let (zenith, horizon) = ([zr, zg, zb], [hr, hg, hb]);
        let gradient = base.iter_mut().skip(SKY_GRADIENT_FIRST).take(15);
        for (entry, step) in gradient.zip(1..=15) {
            for ((value, z), h) in entry.iter_mut().zip(zenith).zip(horizon) {
                *value = z + (h - z) * step / 15;
            }
        }
        let [day_lights, night_lights] = LIGHT_ENTRIES;
        let lights = if night >= 0x20 {
            night_lights
        } else {
            day_lights
        };
        for (entry, colour) in base.iter_mut().skip(LIGHT_ENTRY_FIRST).zip(lights) {
            *entry = colour.map(i32::from);
        }

        let split = if night >= 0x20 { 209 } else { 215 };

        let mut out = MODE_13H_PALETTE;
        let entries = out.iter_mut().zip(base).enumerate();
        for (index, (entry, [r, g, b])) in entries.take(FILM_PALETTE_ENTRIES) {
            let bright = if index < split {
                scene_brightness
            } else {
                brightness
            };
            let grey = (((3 * r + b) >> 2) + g) >> 1;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to 0..=63, so `<< 2` is at most 252"
            )]
            let tone = |c: i32| {
                let level = ((grey + (((c - grey) * saturation) >> 6)) * bright) >> 6;
                (level.clamp(0, 63) << 2) as u8
            };
            *entry = (tone(r), tone(g), tone(b));
        }
        out
    }
}

/// [`PaletteControls`] as `PLAYONE` applies them, each out of 64.
struct Levels {
    night: i32,
    scene_brightness: i32,
    brightness: i32,
    saturation: i32,
}

#[cfg(test)]
mod tests;
