//! A flown aircraft: one film slot drawn where a viewer flies it (ADR 0079).

use std::collections::HashMap;

use crate::contracts::ActorTransform;
use crate::contracts::palette::get_palette_rgb_float;
use crate::sprite::SpriteImage;
use crate::world::EXPLOSION_CELS;

/// The side of a flown plane's explosion, in metres.
pub const FLOWN_BLAST_SIZE: f32 = 8.0;

/// An aircraft drawn where a viewer flies it, in place of its film slot.
#[derive(Debug, Clone, PartialEq)]
pub struct FlownActor {
    /// The plane at the tick drawn.
    pub now: ActorTransform,
    /// The plane one tick before, which the shadow probe and the moving solids read.
    pub before: ActorTransform,
    /// The explosion of a crash, while it lasts.
    pub blast: Option<FlownBlast>,
}

/// A flown plane's explosion at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlownBlast {
    /// Its centre, in world `[I1]` metres.
    pub at: [f32; 3],
    /// How far through it is, 0 to 1.
    pub age: f32,
}

/// Puts `flown` in the place of the actor with its `actor_id`, or when there is none before the
/// first actor of a higher one; it is drawn whole even where the film's slot is the view
/// camera's.
pub(super) fn replace_slot(actors: &mut Vec<ActorTransform>, flown: &ActorTransform) {
    let flown = ActorTransform {
        view: false,
        ..flown.clone()
    };
    // A sample is not always in `actor_id` order: from midway between two slices, a slot only
    // the later one holds comes last.
    if let Some(slot) = actors.iter_mut().find(|a| a.actor_id == flown.actor_id) {
        *slot = flown;
        return;
    }
    let at = actors
        .iter()
        .position(|a| a.actor_id > flown.actor_id)
        .unwrap_or(actors.len());
    actors.insert(at, flown);
}

/// The cel of an explosion `age` (0 to 1) through: of those `images` holds, the one nearest its
/// frame of [`EXPLOSION_CELS`], the earlier of two equally near; `None` when it holds none.
pub(super) fn blast_cel(images: &HashMap<u16, SpriteImage>, age: f32) -> Option<u16> {
    let last = EXPLOSION_CELS.len().saturating_sub(1);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a dozen frames; a negative or NaN age saturates to the first"
    )]
    let frame = ((age * EXPLOSION_CELS.len() as f32) as usize).min(last);
    EXPLOSION_CELS
        .iter()
        .enumerate()
        .filter(|(_, id)| images.contains_key(id))
        .min_by_key(|(index, _)| index.abs_diff(frame))
        .map(|(_, &id)| id)
}

/// Whether palette `index` draws water, as the shader's `water_index` (`mode13h.wgsl`) has it,
/// judged on the game's own colours: the deep-blue ramp, or a blue entry from 200.
pub(super) fn water_index(index: u8) -> bool {
    if index < 200 {
        return (136..=143).contains(&index);
    }
    let (r, g, b) = get_palette_rgb_float(index);
    b > r + 0.08 && b >= g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_is_the_deep_blue_ramp_and_the_blue_entries_from_200() {
        for (index, water) in [
            (135, false),
            (136, true),
            (143, true),
            // A slate grey with a blue cast, below 200: judged by index.
            (144, false),
            (159, false),
            (200, false),
            (224, true),
            (230, true),
        ] {
            assert_eq!(water_index(index), water, "entry {index}");
        }
    }
}
