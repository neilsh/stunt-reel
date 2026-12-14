//! Stilted decks: a deck slab lifted over the ground on square posts.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::Solid;
use crate::space::Box3;

/// The width of a post, in metres.
const POST: f32 = 0.08;

/// A deck over `bounds` from `bounds.max()[1] - thickness` to `bounds.max()[1]`, on `posts`
/// (clamped to 2 to 6) square posts a long side from `bounds.min()[1]` to the deck's underside.
#[must_use]
pub fn stilted_deck(bounds: Box3, thickness: f32, posts: u8, post: Colour, deck: Colour) -> Model {
    let min = bounds.min();
    let max = bounds.max();
    let thick = if thickness.is_finite() {
        thickness.max(0.0)
    } else {
        0.0
    };
    let under = max[1] - thick;
    let deck_box =
        Box3::try_new([min[0], under, min[2]], [max[0], max[1], max[2]]).unwrap_or(bounds);
    let mut model = Model::new();
    model.add(Solid::box_(deck_box), deck, Look::Flat);
    if under <= min[1] {
        return model;
    }
    let n = posts.clamp(2, 6);
    let along_x = bounds.width() >= bounds.length();
    let (along_lo, along_hi, side_lo, side_hi) = if along_x {
        (min[0], max[0], min[2], max[2])
    } else {
        (min[2], max[2], min[0], max[0])
    };
    let along = inset_ends(along_lo, along_hi);
    let sides = inset_ends(side_lo, side_hi);
    let mut stilts = Solid::default();
    for k in 0..n {
        let t = f32::from(k) / f32::from(n - 1);
        let position = along[0] + (along[1] - along[0]) * t;
        for side in sides {
            let (x, z) = if along_x {
                (position, side)
            } else {
                (side, position)
            };
            let post_box = Box3::try_new(
                [x - POST / 2.0, min[1], z - POST / 2.0],
                [x + POST / 2.0, under, z + POST / 2.0],
            )
            .unwrap_or(bounds);
            stilts.append(Solid::box_(post_box));
        }
    }
    model.add(stilts, post, Look::Flat);
    model
}

/// The centres at each end of `lo..hi`, inset by half [`POST`], or the middle twice when the span
/// is narrower than a post.
fn inset_ends(lo: f32, hi: f32) -> [f32; 2] {
    let a = lo + POST / 2.0;
    let b = hi - POST / 2.0;
    if a <= b {
        [a, b]
    } else {
        let mid = f32::midpoint(lo, hi);
        [mid, mid]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deck_spans_its_box_on_posts_that_reach_the_ground() {
        let bounds = Box3::from_min_max([1.0, 0.0, 2.0], [7.0, 3.0, 5.0]).expect("a valid box");
        let model = stilted_deck(
            bounds,
            0.25,
            4,
            Colour([80, 60, 40]),
            Colour([200, 190, 160]),
        );
        let got = model.bounds().expect("a stilted deck has geometry");
        for axis in 0..3 {
            assert!(
                (got.min()[axis] - bounds.min()[axis]).abs() < 1e-5,
                "min axis {axis}: {:?}",
                got.min()
            );
            assert!(
                (got.max()[axis] - bounds.max()[axis]).abs() < 1e-5,
                "max axis {axis}: {:?}",
                got.max()
            );
        }
        assert_eq!(model.tris(), 12 + 8 * 12, "deck plus eight posts");
    }

    #[test]
    fn a_deck_with_no_room_under_it_has_no_posts() {
        let bounds = Box3::from_min_max([0.0, 1.0, 0.0], [4.0, 1.25, 2.0]).expect("a valid box");
        let model = stilted_deck(
            bounds,
            0.25,
            4,
            Colour([80, 60, 40]),
            Colour([200, 190, 160]),
        );
        assert_eq!(model.tris(), 12, "only the deck");
        assert_eq!(model.bounds().expect("a deck").min()[1], 1.0);
    }
}
