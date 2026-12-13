//! Frame geometry and per-pixel layer ids shared by the renderer and the parity scorer.
//!
//! They live here, below both, so a scorer can read them without depending on `wgpu`
//! (#699); `stunt-render` re-exports them unchanged.

/// Base Mode 13h framebuffer width in pixels.
pub const MODE13H_WIDTH: usize = 320;

/// Original Mode 13h framebuffer height in pixels.
pub const MODE13H_HEIGHT: usize = 200;

/// Aspect-corrected 4:3 presentation height in pixels ($200 \times 1.2$).
pub const ASPECT_CORRECTED_HEIGHT: usize = 240;

/// Layer id of pixels no geometry covers (the clear colour).
pub const LAYER_NONE: u32 = 0;
/// Layer id of the world's ocean.
pub const LAYER_OCEAN: u32 = 1;
/// Layer id of the world's terrain.
pub const LAYER_TERRAIN: u32 = 2;
/// Layer id of the world's props.
pub const LAYER_PROP: u32 = 3;
/// Layer id of the 2D credits text drawn over the scene.
pub const LAYER_OVERLAY: u32 = 4;
/// Layer id of the first actor draw; actor draw `n` of a frame is `LAYER_FIRST_ACTOR + n`.
pub const LAYER_FIRST_ACTOR: u32 = 16;

/// Layer id of actor draw `actor`; one past the last id, or no actor at all (`usize::MAX`),
/// gives `u32::MAX`, on 32-bit targets as on 64-bit ones.
#[must_use]
pub fn actor_layer(actor: usize) -> u32 {
    u32::try_from(actor)
        .ok()
        .and_then(|actor| LAYER_FIRST_ACTOR.checked_add(actor))
        .unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actor_layer_counts_from_the_first_actor() {
        assert_eq!(actor_layer(0), LAYER_FIRST_ACTOR);
        assert_eq!(actor_layer(3), LAYER_FIRST_ACTOR + 3);
    }

    #[test]
    fn actor_layer_saturates_instead_of_overflowing() {
        // wasm32's `usize::MAX` is `u32::MAX`: impact dust's no-actor sentinel overflowed there.
        assert_eq!(actor_layer(u32::MAX as usize), u32::MAX);
        assert_eq!(actor_layer(usize::MAX), u32::MAX);
        assert_eq!(
            actor_layer((u32::MAX - LAYER_FIRST_ACTOR) as usize),
            u32::MAX
        );
    }
}
