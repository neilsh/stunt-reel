//! The sprite tables of the stock shapes that draw only sprites (the nine in the game's `RES`
//! files that carry any sprite): the explosion sizes and the smoke
//! columns, so a film without a `.ALL` still draws its blasts and smoke (issue #1928).
//!
//! The tables are the decoded `OP_ANIMATE` records of the game's own shapes (`stuntreel
//! shape-views` lists them): anchors and sizes only, no image bytes. The cel images these
//! frames name come from an open pack instead.

use crate::contracts::{ShapeSprite, SodModelIr, VisibilityCondition};
use crate::scene::{SMOKE_CELS, SMOKE_SELECTOR};

/// The explosion shapes `0x0105`-`0x010C`, each twice the size of the one before.
pub const EXPLOSION_SHAPES: core::ops::RangeInclusive<u16> = 0x0105..=0x010C;
/// The explosion's cel ids, first frame to last.
pub const EXPLOSION_CELS: [u16; 12] = [
    0x1F01, 0x1F02, 0x1F03, 0x1F04, 0x1F05, 0x1F06, 0x1F07, 0x1F08, 0x1F09, 0x1F0A, 0x1F0B, 0x1F0C,
];
/// The smoke-column shapes: `0x010D` and `SMOKE.BIN`'s `0x3A80`, which share one table.
pub const SMOKE_SHAPES: [u16; 2] = [0x010D, 0x3A80];
/// Bank word an explosion's frame follows.
const EXPLOSION_SELECTOR: u16 = 0x16;
/// Side of the smallest explosion's square in metres.
const SMALLEST_EXPLOSION: f32 = 2.0;
/// A smoke column's puffs bottom to top: centre height and side, in 1/256 m.
const SMOKE_PUFFS: [(u16, u16); 11] = [
    (0, 150),
    (100, 225),
    (250, 325),
    (600, 525),
    (900, 725),
    (1500, 900),
    (2000, 725),
    (2550, 525),
    (2750, 325),
    (2900, 225),
    (3050, 150),
];

/// The sprites stock shape `id` draws, empty when it is not one of the sprite-only shapes.
#[must_use]
pub fn open_model_sprites(id: u16) -> Vec<ShapeSprite> {
    if EXPLOSION_SHAPES.contains(&id) {
        let doublings = i32::from(id.wrapping_sub(*EXPLOSION_SHAPES.start()));
        let size = SMALLEST_EXPLOSION * 2f32.powi(doublings);
        return vec![ShapeSprite {
            // The game's records sit two sides up, but its decoder lifts them by the same
            // `ground_y_offset` an actor's draw takes back out, so the fireball centres on
            // the actor's origin; an authored shape has no lift to take out.
            anchor: [0.0; 3],
            size,
            selector: EXPLOSION_SELECTOR,
            frames: EXPLOSION_CELS.to_vec(),
            visibility: VisibilityCondition::Always,
        }];
    }
    if !SMOKE_SHAPES.contains(&id) {
        return Vec::new();
    }
    SMOKE_PUFFS
        .iter()
        .enumerate()
        .map(|(i, &(y, side))| {
            let mut frames = SMOKE_CELS.to_vec();
            frames.rotate_left(i.checked_rem(SMOKE_CELS.len()).unwrap_or(0));
            ShapeSprite {
                anchor: [0.0, f32::from(y) / 256.0, 0.0],
                size: f32::from(side) / 256.0,
                selector: SMOKE_SELECTOR,
                frames,
                visibility: VisibilityCondition::Always,
            }
        })
        .collect()
}

/// The slot extent `PLAYONE`'s walk gives sprite-only stock shape `id`, else `None`.
///
/// It is `(bounding_size >> scale_index) + 1` from the game's header (explosions 16,384 over a scale index
/// from 12 down to 5, smoke columns 6,700 over 9).
#[must_use]
pub fn open_model_sprite_extent(id: u16) -> Option<i32> {
    if EXPLOSION_SHAPES.contains(&id) {
        let doublings = u32::from(id.wrapping_sub(*EXPLOSION_SHAPES.start()));
        return 4i32
            .checked_shl(doublings)
            .map(|reach| reach.saturating_add(1));
    }
    SMOKE_SHAPES.contains(&id).then_some(14)
}

/// Stock shape `id` as its sprites alone, or `None` when it is not a sprite-only shape.
#[must_use]
pub fn open_model_sprite_shape(id: u16) -> Option<SodModelIr> {
    let sprites = open_model_sprites(id);
    (!sprites.is_empty()).then(|| {
        let mut ir = SodModelIr::new(format!("OPEN_MODEL_{id:04X}"));
        ir.sprites = sprites;
        ir
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::is_smoke;

    #[test]
    fn explosions_double_in_size_and_centre_on_the_origin() {
        let small = &open_model_sprites(0x0105)[0];
        let big = &open_model_sprites(0x010C)[0];
        assert_eq!((small.size, small.anchor), (2.0, [0.0; 3]));
        assert_eq!(big.size, 256.0);
        assert_eq!(small.frames.len(), 12);
    }

    #[test]
    fn smoke_columns_read_as_smoke() {
        for id in SMOKE_SHAPES {
            let sprites = open_model_sprites(id);
            assert_eq!(sprites.len(), 11);
            assert!(sprites.iter().all(is_smoke));
            assert_eq!(sprites[1].frames, [0x1F12, 0x1F13, 0x1F14, 0x1F11]);
        }
    }

    #[test]
    fn extents_follow_the_game_headers() {
        assert_eq!(open_model_sprite_extent(0x0105), Some(5));
        assert_eq!(open_model_sprite_extent(0x0107), Some(17));
        assert_eq!(open_model_sprite_extent(0x010C), Some(513));
        assert_eq!(open_model_sprite_extent(0x3A80), Some(14));
        assert_eq!(open_model_sprite_extent(0x0104), None);
    }

    #[test]
    fn other_shapes_draw_no_sprites() {
        assert!(open_model_sprite_shape(0x0104).is_none());
        assert!(open_model_sprite_shape(0x0200).is_none());
    }
}
