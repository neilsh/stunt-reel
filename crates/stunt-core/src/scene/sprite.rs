//! Sprite state: the visibility gate of an `OP_ANIMATE` image and the cel its frame fades with.

use super::frame::CelBlend;
use crate::contracts::{ShapeSprite, VisibilityCondition};

/// The bank operand [`super::angle_bank`] fills with the film clock, one sweep every 16 ticks;
/// a sprite keyed on it loops, so its last frame's neighbour is its first.
pub(super) const CLOCK_SELECTOR: u16 = 0x10;

/// Whether a sprite's visibility gate lets it draw for an actor in `state_mask`.
pub(super) fn sprite_gate_open(sprite: &ShapeSprite, state_mask: u16) -> bool {
    match sprite.visibility {
        VisibilityCondition::ActorState { mask, expected } => state_mask & mask == expected,
        _ => true,
    }
}

/// The frame a sprite's drawn frame ([`ShapeSprite::frame`]) fades with at bank word `phase`,
/// and that frame's weight in `(0, 0.5]`.
///
/// With `p = count × phase`, frame `p >> 16` draws and `r` is the fraction `p` has gone
/// through it: past half way it fades with the next frame by `r - 0.5`, before half way with
/// the previous one by `0.5 - r`. Both sides of a frame switch show the two frames half and
/// half, so the fade is continuous whichever way the word moves. A sprite keyed on
/// [`CLOCK_SELECTOR`] wraps at both ends; any other has no neighbour past either end.
/// `None` for a weight of 0, a frame with no neighbour, or a neighbour with the same image.
pub(super) fn cel_blend(sprite: &ShapeSprite, phase: u16) -> Option<CelBlend> {
    let count = sprite.frames.len();
    if count < 2 {
        return None;
    }
    let position = count.saturating_mul(usize::from(phase));
    let index = position >> 16;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "keeps the low 16 bits, the fraction through the frame"
    )]
    let fraction = f32::from(position as u16) / 65_536.0;
    let wraps = sprite.selector == CLOCK_SELECTOR;
    let (neighbour, weight) = if fraction >= 0.5 {
        let next = index.checked_add(1).filter(|&next| next < count);
        (next.or_else(|| wraps.then_some(0)), fraction - 0.5)
    } else {
        let previous = index.checked_sub(1);
        (
            previous.or_else(|| wraps.then(|| count.saturating_sub(1))),
            0.5 - fraction,
        )
    };
    let image_id = *sprite.frames.get(neighbour?)?;
    (weight > 0.0 && Some(&image_id) != sprite.frames.get(index))
        .then_some(CelBlend { image_id, weight })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sprite of `frames` image ids 1, 2, … keyed on bank operand `selector`.
    fn sprite(frames: u16, selector: u16) -> ShapeSprite {
        ShapeSprite {
            anchor: [0.0; 3],
            size: 1.0,
            selector,
            frames: (1..=frames).collect(),
            visibility: VisibilityCondition::Always,
        }
    }

    /// The animate word's operand, which does not wrap.
    const ANIMATE: u16 = 0x16;

    /// The blend at `phase` as its image and weight.
    fn blend(sprite: &ShapeSprite, phase: u16) -> Option<(u16, f32)> {
        cel_blend(sprite, phase).map(|b| (b.image_id, b.weight))
    }

    #[test]
    fn half_way_through_a_frame_draws_it_alone() {
        // Four frames: frame 1 spans 16384..32768, its middle 24576.
        assert_eq!(blend(&sprite(4, ANIMATE), 24_576), None);
    }

    #[test]
    fn past_half_way_fades_toward_the_next_frame() {
        // Three quarters through frame 1 (image 2): image 3 at a quarter.
        assert_eq!(blend(&sprite(4, ANIMATE), 28_672), Some((3, 0.25)));
    }

    #[test]
    fn before_half_way_fades_with_the_previous_frame() {
        // A quarter through frame 1 (image 2): image 1 at a quarter.
        assert_eq!(blend(&sprite(4, ANIMATE), 20_480), Some((1, 0.25)));
    }

    #[test]
    fn either_side_of_a_switch_shows_the_same_two_frames_half_and_half() {
        let sprite = sprite(4, ANIMATE);
        // The switch from frame 1 to frame 2 is at 32768.
        let (before, after) = (32_767, 32_768);
        assert_eq!(sprite.frame(before), Some(2));
        assert_eq!(sprite.frame(after), Some(3));
        let (image, weight) = blend(&sprite, before).expect("a blend before the switch");
        assert_eq!(image, 3);
        assert!((weight - 0.5).abs() < 1e-3, "{weight}");
        assert_eq!(blend(&sprite, after), Some((2, 0.5)));
    }

    #[test]
    fn the_clock_selector_wraps_at_both_ends() {
        let sprite = sprite(4, CLOCK_SELECTOR);
        // A quarter through frame 0 fades with frame 3; three quarters through frame 3 with 0.
        assert_eq!(blend(&sprite, 4_096), Some((4, 0.25)));
        assert_eq!(blend(&sprite, 61_440), Some((1, 0.25)));
    }

    #[test]
    fn another_selector_has_no_neighbour_past_either_end() {
        let sprite = sprite(4, ANIMATE);
        assert_eq!(blend(&sprite, 4_096), None);
        assert_eq!(blend(&sprite, 61_440), None);
    }

    #[test]
    fn a_one_frame_table_never_fades() {
        assert_eq!(blend(&sprite(1, CLOCK_SELECTOR), 4_096), None);
        assert_eq!(blend(&sprite(1, ANIMATE), 61_440), None);
    }

    #[test]
    fn a_neighbour_with_the_same_image_does_not_fade() {
        let mut sprite = sprite(4, ANIMATE);
        sprite.frames[2] = sprite.frames[1];
        assert_eq!(blend(&sprite, 28_672), None);
    }
}
