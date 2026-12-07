//! Explosion and smoke cels for the open-model island, drawn from Kenney's Smoke Particles pack
//! (`assets/packs/kenney/smoke-particles/`, CC0) in place of a `.ALL`'s image chunks (#1928).
//!
//! Each cel is one pack PNG shrunk into a square and snapped to the mode 13h palette `[I3]`.
//! The pack's images are stills, so the twelve explosion frames are built by scaling them:
//! a flash, a fireball that grows to the cel's edge and dies down, then black smoke that shrinks away,
//! following how much of each game frame is opaque.

use std::collections::HashMap;
use std::path::Path;

use image::imageops::FilterType;
use stunt_core::scene::SMOKE_CELS;
use stunt_core::sprite::SpriteImage;
use stunt_core::world::EXPLOSION_CELS;

use crate::prop_assets::nearest_index_from;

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

/// The explosion and smoke cels by image id, read from the pack directory `dir`.
///
/// # Errors
/// Names the file when a pack image is missing or does not decode.
pub(crate) fn read_cels(
    dir: &Path,
    snap: &[(u8, u8, u8); 256],
) -> Result<HashMap<u16, SpriteImage>, String> {
    let explosion = EXPLOSION_CELS.iter().zip(EXPLOSION_FRAMES);
    let smoke = SMOKE_CELS.iter().zip(SMOKE_FRAMES.map(|f| (f, 1.0)));
    explosion
        .chain(smoke)
        .map(|(&id, (file, fill))| {
            let path = dir.join(file);
            let rgba = image::open(&path)
                .map_err(|e| format!("{}: {e}", path.display()))?
                .to_rgba8();
            Ok((id, cel(&rgba, fill, snap)))
        })
        .collect()
}

/// `rgba` shrunk, keeping its aspect, to `fill` of the cel's side, centred, as palette indices.
fn cel(rgba: &image::RgbaImage, fill: f32, snap: &[(u8, u8, u8); 256]) -> SpriteImage {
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
        let index = *cache
            .entry([r, g, b])
            .or_insert_with(|| nearest_index_from([r, g, b].map(f32::from), snap, 1));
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

    fn pack() -> std::path::PathBuf {
        crate::test_support::workspace_root().join("assets/packs/kenney/smoke-particles")
    }

    #[test]
    fn every_explosion_and_smoke_cel_is_read() {
        let cels = read_cels(&pack(), &stunt_core::contracts::MODE_13H_PALETTE).unwrap();
        assert_eq!(cels.len(), 16);
        for id in EXPLOSION_CELS.iter().chain(&SMOKE_CELS) {
            let cel = &cels[id];
            assert_eq!((cel.width, cel.height), (64, 64));
            assert!(cel.pixels.iter().any(|&p| p != 0), "cel {id:#X} is blank");
        }
    }

    #[test]
    fn the_fireball_grows_then_shrinks() {
        let cels = read_cels(&pack(), &stunt_core::contracts::MODE_13H_PALETTE).unwrap();
        let opaque = |id: u16| cels[&id].pixels.iter().filter(|&&p| p != 0).count();
        assert!(opaque(0x1F01) < opaque(0x1F08));
        assert!(opaque(0x1F0C) < opaque(0x1F08));
    }

    #[test]
    fn a_missing_pack_names_the_file() {
        let err = read_cels(
            Path::new("/nonexistent"),
            &stunt_core::contracts::MODE_13H_PALETTE,
        )
        .unwrap_err();
        assert!(err.contains("flash00.png"), "{err}");
    }

    #[test]
    fn cels_snap_to_the_palette_given() {
        let game = stunt_core::contracts::MODE_13H_PALETTE;
        let mut dark = game;
        dark.iter_mut()
            .take(200)
            .skip(1)
            .for_each(|e| *e = (255, 0, 255));
        let a = read_cels(&pack(), &game).unwrap();
        let b = read_cels(&pack(), &dark).unwrap();
        assert!(SMOKE_CELS.iter().any(|id| a[id].pixels != b[id].pixels));
    }
}
