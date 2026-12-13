//! Stilted decks: a deck slab lifted over the ground on square posts.

use crate::solid::{Solid, taper_box};

/// The width of a post, in metres.
const POST: f32 = 0.08;

/// A deck over `rect` (`[x0, z0, x1, z1]`) from `deck_y - thick` to `deck_y`, on `posts` square
/// posts a long side (2 to 6) from the ground to its underside.
#[must_use]
pub fn stilted_deck(
    rect: [f32; 4],
    deck_y: f32,
    thick: f32,
    posts: u8,
    post_colour: [u8; 3],
    deck_colour: [u8; 3],
) -> Vec<(Solid, [u8; 3])> {
    let [x0, z0, x1, z1] = rect;
    let deck = taper_box([0.0; 4], true).fit([x0, deck_y - thick, z0], [x1, deck_y, z1]);
    let mut out = vec![(deck, deck_colour)];
    let under = deck_y - thick;
    if under <= 0.0 {
        return out;
    }
    let n = posts.clamp(2, 6);
    let (lo, hi, sides) = if x1 - x0 >= z1 - z0 {
        (x0, x1, [z0, z1])
    } else {
        (z0, z1, [x0, x1])
    };
    let along_x = x1 - x0 >= z1 - z0;
    let mut stilt = Solid::default();
    for k in 0..n {
        let t = f32::from(k) / f32::from(n - 1);
        let along = lo + (hi - lo) * t;
        for &side in &sides {
            let (x, z) = if along_x {
                (along, side)
            } else {
                (side, along)
            };
            stilt.append(taper_box([0.0; 4], true).fit(
                [x - POST / 2.0, 0.0, z - POST / 2.0],
                [x + POST / 2.0, under, z + POST / 2.0],
            ));
        }
    }
    out.push((stilt, post_colour));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deck_spans_its_rect_on_posts_that_reach_the_ground() {
        let rect = [1.0, 2.0, 7.0, 5.0];
        let parts = stilted_deck(rect, 3.0, 0.25, 4, [80, 60, 40], [200, 190, 160]);
        let (lo, hi) = parts[0].0.bounds();
        assert!((lo[0] - rect[0]).abs() < 1e-5, "west {lo:?}");
        assert!((lo[2] - rect[1]).abs() < 1e-5, "south {lo:?}");
        assert!((hi[0] - rect[2]).abs() < 1e-5, "east {hi:?}");
        assert!((hi[2] - rect[3]).abs() < 1e-5, "north {hi:?}");
        let feet = parts
            .iter()
            .map(|(s, _)| s.bounds().0[1])
            .fold(f32::MAX, f32::min);
        assert!(feet.abs() < 1e-5, "the lowest point is the ground: {feet}");
    }
}
