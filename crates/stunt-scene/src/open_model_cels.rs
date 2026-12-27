//! Explosion and smoke cels for the open-model island, drawn from Kenney's Smoke Particles pack
//! (`assets/packs/kenney/smoke-particles/`, CC0) in place of a `.ALL`'s image chunks (#1928).
//!
//! Each cel is one pack PNG shrunk into a square and snapped to the mode 13h palette `[I3]`.
//! The pack's images are stills, so the twelve explosion frames are built by scaling them:
//! a flash, a fireball that grows to the cel's edge and dies down, then black smoke that shrinks away,
//! following how much of each game frame is opaque.

use crate::LoadError;
use crate::assets::OpenAssets;
use std::collections::HashMap;

use image::imageops::FilterType;
use stunt_core::scene::SMOKE_CELS;
use stunt_core::sprite::SpriteImage;
use stunt_core::world::EXPLOSION_CELS;

use crate::prop_assets::{nearest_index_from, nearest_scene_index};

/// Side of each cel in pixels; the renderer stretches a cel to its sprite's square anyway.
const CEL_SIDE: u32 = 64;
/// Alpha at and above which a pack pixel is drawn rather than left transparent.
const OPAQUE_ALPHA: u8 = 128;
/// Each explosion frame: the pack image and the fraction of the cel's side it fills, which
/// rises then falls as the game's frames' opaque areas do (110 to 1,895 pixels and back).
const EXPLOSION_FRAMES: [(&str, f32); 12] = [
    ("flash00.png", 0.25),
    ("flash01.png", 0.42),
    ("explosion00.png", 0.57),
    ("explosion01.png", 0.74),
    ("explosion02.png", 0.83),
    ("explosion03.png", 0.94),
    ("explosion04.png", 0.99),
    ("explosion05.png", 1.0),
    ("explosion04.png", 0.99),
    ("explosion02.png", 0.85),
    ("blackSmoke02.png", 0.58),
    ("blackSmoke03.png", 0.31),
];
/// The smoke column's four puffs, at full size.
const SMOKE_FRAMES: [&str; 4] = [
    "whitePuff00.png",
    "whitePuff01.png",
    "whitePuff02.png",
    "whitePuff03.png",
];
/// The game's fire ramp, palette entries 216-219, dark to bright.
const FIRE_RAMP: [[u8; 3]; 4] = [[240, 136, 0], [252, 184, 0], [252, 228, 0], [252, 244, 236]];

/// Luminance the pack's explosion pixels span (about 0.25 to 0.7 of full), stretched to the whole ramp
/// so the brightest reach the game's white core rather than stopping at its yellow.
const LUMA_SPAN: (f32, f32) = (0.25, 0.7);

/// The explosion and smoke cels by image id, read from the pack directory `dir`.
///
/// # Errors
/// Names the file when a pack image is missing or does not decode.
pub fn read_cels(
    assets: &OpenAssets<'_>,
    dir: &str,
    snap: &[(u8, u8, u8); 256],
) -> Result<HashMap<u16, SpriteImage>, LoadError> {
    let explosion = EXPLOSION_CELS.iter().zip(EXPLOSION_FRAMES);
    let smoke = SMOKE_CELS.iter().zip(SMOKE_FRAMES.map(|f| (f, 1.0)));
    explosion
        .chain(smoke)
        .map(|(&id, (file, fill))| {
            let path = assets.pack_key(&format!("{dir}/{file}"));
            let bytes = assets.bytes(&path)?.ok_or_else(|| {
                LoadError::Asset(crate::AssetError::NotFound { key: path.clone() })
            })?;
            let rgba = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
                .map_err(|e| LoadError::at(path.clone(), e))?
                .to_rgba8();
            let tint = file.starts_with("flash") || file.starts_with("explosion");
            Ok((id, cel(&rgba, fill, tint, snap)))
        })
        .collect()
}

/// `rgb` mapped along [`FIRE_RAMP`] by luminance, dark to bright.
fn tint_fire(rgb: [u8; 3]) -> [u8; 3] {
    let [r, g, b] = rgb.map(f32::from);
    let l = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
    let l = ((l - LUMA_SPAN.0) / (LUMA_SPAN.1 - LUMA_SPAN.0)).clamp(0.0, 1.0);
    let segments = FIRE_RAMP.len() - 1;
    // The stop pair l falls between and how far along it, the last pair taking l = 1.
    let (lo, hi, frac) = FIRE_RAMP
        .iter()
        .zip(FIRE_RAMP.iter().skip(1))
        .zip(0u8..)
        .find_map(|((&lo, &hi), i)| {
            let (start, end) = (
                f32::from(i) / segments as f32,
                f32::from(i + 1) / segments as f32,
            );
            (l <= end).then(|| (lo, hi, (l - start) / (end - start)))
        })
        .unwrap_or_default();
    let mut out = [0u8; 3];
    for (o, (lo, hi)) in out.iter_mut().zip(lo.into_iter().zip(hi)) {
        let (lo, hi) = (f32::from(lo), f32::from(hi));
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the mix of two channels is in 0..=255 and rounds to 0..=255"
        )]
        {
            *o = (lo + (hi - lo) * frac).round() as u8;
        }
    }
    out
}

/// `rgba` shrunk to a square `fill` of the cel's side across (a non-square image is stretched), centred,
/// as palette indices, its colours moved along [`FIRE_RAMP`] first when `tint`.
fn cel(rgba: &image::RgbaImage, fill: f32, tint: bool, snap: &[(u8, u8, u8); 256]) -> SpriteImage {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "fill is in 0..=1, so the side is at most CEL_SIDE"
    )]
    let side = ((CEL_SIDE as f32 * fill).round() as u32).max(1);
    let scaled = image::imageops::resize(rgba, side, side, FilterType::Triangle);
    let offset = (CEL_SIDE - side) / 2;
    let mut cache = HashMap::new();
    let mut pixels = vec![0u8; (CEL_SIDE * CEL_SIDE) as usize];
    for (x, y, px) in scaled.enumerate_pixels() {
        let [r, g, b, a] = px.0;
        if a < OPAQUE_ALPHA {
            continue;
        }
        let rgb = if tint {
            tint_fire([r, g, b])
        } else {
            [r, g, b]
        };
        let index = *cache.entry(rgb).or_insert_with(|| {
            if tint {
                nearest_index_from(rgb.map(f32::from), snap, 1)
            } else {
                // Keep untinted smoke off night-light, effect and interface entries (#3707).
                nearest_scene_index(rgb.map(f32::from), snap)
            }
        });
        if let Some(pixel) = pixels.get_mut(((y + offset) * CEL_SIDE + x + offset) as usize) {
            *pixel = index;
        }
    }
    let side16 = u16::try_from(CEL_SIDE).unwrap_or(u16::MAX);
    SpriteImage {
        width: side16,
        height: side16,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_pack_cels(snap: &[(u8, u8, u8); 256]) -> Result<HashMap<u16, SpriteImage>, LoadError> {
        let source = crate::test_support::repo_source();
        read_cels(
            &crate::test_support::repo_assets(&source),
            "kenney/smoke-particles",
            snap,
        )
    }

    fn pack() -> std::path::PathBuf {
        crate::test_support::workspace_root().join("assets/packs/kenney/smoke-particles")
    }

    #[test]
    fn every_explosion_and_smoke_cel_is_read() {
        let cels = read_pack_cels(&stunt_core::contracts::MODE_13H_PALETTE).unwrap();
        assert_eq!(cels.len(), 16);
        for id in EXPLOSION_CELS.iter().chain(&SMOKE_CELS) {
            let cel = &cels[id];
            assert_eq!((cel.width, cel.height), (64, 64));
            assert!(cel.pixels.iter().any(|&p| p != 0), "cel {id:#X} is blank");
        }
    }

    #[test]
    fn the_fireball_grows_then_shrinks() {
        let cels = read_pack_cels(&stunt_core::contracts::MODE_13H_PALETTE).unwrap();
        let opaque = |id: u16| cels[&id].pixels.iter().filter(|&&p| p != 0).count();
        assert!(opaque(0x1F01) < opaque(0x1F08));
        assert!(opaque(0x1F0C) < opaque(0x1F08));
    }

    #[test]
    fn a_missing_pack_names_the_file() {
        let err = read_cels(
            &crate::test_support::repo_assets(&crate::test_support::DirSource::new("/nonexistent")),
            "kenney/smoke-particles",
            &stunt_core::contracts::MODE_13H_PALETTE,
        )
        .unwrap_err();
        assert!(err.to_string().contains("flash00.png"), "{err}");
    }

    #[test]
    fn cels_snap_to_the_palette_given() {
        let game = stunt_core::contracts::MODE_13H_PALETTE;
        let mut dark = game;
        dark.iter_mut()
            .take(200)
            .skip(1)
            .for_each(|e| *e = (255, 0, 255));
        let a = read_pack_cels(&game).unwrap();
        let b = read_pack_cels(&dark).unwrap();
        assert!(SMOKE_CELS.iter().any(|id| a[id].pixels != b[id].pixels));
    }

    #[test]
    fn tint_fire_maps_white_to_the_ramp_top_and_black_to_its_bottom() {
        assert_eq!(tint_fire([255; 3]), FIRE_RAMP[3]);
        assert_eq!(tint_fire([0; 3]), FIRE_RAMP[0]);
    }

    #[test]
    fn the_fireball_is_yellow_white_not_red() {
        let palette = stunt_core::contracts::MODE_13H_PALETTE;
        let cels = read_pack_cels(&palette).unwrap();
        let mut sums = [0u32; 3];
        let mut count = 0u32;
        for &pixel in &cels[&0x1F08].pixels {
            if pixel == 0 {
                continue;
            }
            let (r, g, b) = palette[usize::from(pixel)];
            for (sum, channel) in sums.iter_mut().zip([r, g, b]) {
                *sum += u32::from(channel);
            }
            count += 1;
        }
        assert!(count > 0, "cel 0x1F08 is blank");
        let mean = |sum: u32| f64::from(sum) / f64::from(count);
        assert!(
            mean(sums[1]) >= 0.8 * mean(sums[0]),
            "fireball mean rgb {sums:?} over {count} pixels"
        );
    }

    #[test]
    fn smoke_cels_are_untinted() {
        let palette = stunt_core::contracts::MODE_13H_PALETTE;
        let cels = read_pack_cels(&palette).unwrap();
        let explosion = EXPLOSION_CELS.iter().copied().zip(EXPLOSION_FRAMES);
        let smoke = SMOKE_CELS
            .iter()
            .copied()
            .zip(SMOKE_FRAMES.map(|file| (file, 1.0)));
        for (id, (file, fill)) in explosion.chain(smoke) {
            if !(id == 0x1F0B || id == 0x1F0C || SMOKE_CELS.contains(&id)) {
                continue;
            }
            let rgba = image::open(pack().join(file)).unwrap().to_rgba8();
            let expected = cel(&rgba, fill, false, &palette);
            assert_eq!(cels[&id].pixels, expected.pixels, "cel {id:#X} ({file})");
        }
    }

    #[test]
    fn untinted_smoke_cels_stay_in_scene_ramps_under_the_island_palette() {
        let path = crate::test_support::workspace_root().join("data/open/palette.toml");
        let text = std::fs::read_to_string(path).unwrap();
        let island = crate::island_features::parse_palette(&text)
            .unwrap()
            .unwrap();
        let snap = island.apply(&stunt_core::contracts::MODE_13H_PALETTE);
        let cels = read_pack_cels(&snap).unwrap();
        for &id in SMOKE_CELS.iter().chain(&[0x1F0B, 0x1F0C]) {
            for &pixel in &cels[&id].pixels {
                if pixel == 0 {
                    continue;
                }
                assert!(
                    (1..crate::prop_assets::SNAP_ENTRIES).contains(&usize::from(pixel)),
                    "cel {id:#X} snapped an opaque pixel to palette entry {pixel}"
                );
            }
        }
    }
}
