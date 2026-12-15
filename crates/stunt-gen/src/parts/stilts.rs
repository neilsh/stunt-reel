//! Stilted decks: a deck slab lifted over the ground on square posts.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::Solid;
use crate::space::Box3;

/// The width of a post, in metres.
const POST: f32 = 0.08;

/// A deck over `bounds` from `bounds.max()[1] - thickness` to `bounds.max()[1]`, on square posts.
///
/// `posts` is clamped to 2 to 6. Each post's side is fitted to the narrower footprint, each post
/// box is emitted once, and the posts run from `bounds.min()[1]` to the deck's underside.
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
    let post_size = POST.min(bounds.width()).min(bounds.length());
    if post_size <= 0.0 {
        return model;
    }
    let n = posts.clamp(2, 6);
    let along_x = bounds.width() >= bounds.length();
    let (along_lo, along_hi, side_lo, side_hi) = if along_x {
        (min[0], max[0], min[2], max[2])
    } else {
        (min[2], max[2], min[0], max[0])
    };
    let along = post_line(along_lo, along_hi, n, post_size);
    let sides = post_line(side_lo, side_hi, 2, post_size);
    let post_edges = |centre: f32, lo: f32, hi: f32| {
        if hi - lo <= post_size {
            return (lo, hi);
        }
        let half = post_size / 2.0;
        ((centre - half).max(lo), (centre + half).min(hi))
    };
    let mut stilts = Solid::default();
    let mut placed: Vec<Box3> = Vec::new();
    for position in along {
        for &side in &sides {
            let (x, z) = if along_x {
                (position, side)
            } else {
                (side, position)
            };
            let (x_min, x_max) = post_edges(x, min[0], max[0]);
            let (z_min, z_max) = post_edges(z, min[2], max[2]);
            if x_min >= x_max || z_min >= z_max {
                continue;
            }
            let Ok(post_box) = Box3::try_new([x_min, min[1], z_min], [x_max, under, z_max]) else {
                continue;
            };
            if placed.contains(&post_box) {
                continue;
            }
            placed.push(post_box);
            stilts.append(Solid::box_(post_box));
        }
    }
    if stilts.tris() > 0 {
        model.add(stilts, post, Look::Flat);
    }
    model
}

/// `count` centres spaced from `lo` to `hi`, inset by half a post side, with repeated rounded
/// centres removed; a span no longer than a post gets its midpoint once.
fn post_line(lo: f32, hi: f32, count: u8, side: f32) -> Vec<f32> {
    if hi - lo <= side {
        return vec![f32::midpoint(lo, hi)];
    }
    let half = side / 2.0;
    let (a, b) = (lo + half, hi - half);
    let denom = f32::from(count - 1);
    let mut line: Vec<f32> = (0..count)
        .map(|k| a + (b - a) * (f32::from(k) / denom))
        .collect();
    line.dedup();
    line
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

    #[test]
    fn narrow_decks_fit_their_posts_and_emit_each_once() {
        let cases = [
            ((0.04, 4.0), 4, 4),
            ((0.08, 4.0), 4, 4),
            ((0.080_000_005, 0.080_000_005), 6, 6),
            ((0.080_000_01, 0.080_000_01), 6, 10),
            ((0.04, 0.04), 4, 1),
            ((6.0, 5.0), 4, 8),
        ];
        for ((width, length), posts, want_posts) in cases {
            let bounds =
                Box3::from_min_max([0.0, 0.0, 0.0], [width, 2.0, length]).expect("a valid box");
            let model = stilted_deck(
                bounds,
                0.25,
                posts,
                Colour([80, 60, 40]),
                Colour([200, 190, 160]),
            );
            assert_eq!(
                model.tris(),
                12 + want_posts * 12,
                "{width} x {length} deck with {posts} posts"
            );
            let got = model.bounds().expect("a stilted deck has geometry");
            for axis in 0..3 {
                assert!(
                    got.min()[axis] >= bounds.min()[axis] - 1e-5,
                    "{width} x {length} min axis {axis}: {:?}",
                    got.min()
                );
                assert!(
                    got.max()[axis] <= bounds.max()[axis] + 1e-5,
                    "{width} x {length} max axis {axis}: {:?}",
                    got.max()
                );
            }
        }
    }

    #[test]
    fn post_edges_fit_translated_narrow_decks() {
        let next_x = 10.0f32.next_up();
        for x_max in [10.04, next_x] {
            let bounds =
                Box3::from_min_max([10.0, 0.0, 0.0], [x_max, 2.0, 4.0]).expect("a valid box");
            let model = stilted_deck(
                bounds,
                0.25,
                4,
                Colour([80, 60, 40]),
                Colour([200, 190, 160]),
            );
            assert_eq!(model.tris(), 12 + 4 * 12);
            assert_eq!(model.bounds(), Some(bounds));
            let mesh = model.finish_with(bounds.size(), crate::model::FitMode::Exact);
            for (triangle, _) in mesh.triangles {
                let [a, b, c] = triangle;
                assert_ne!(a, b);
                assert_ne!(b, c);
                assert_ne!(c, a);
            }
        }
    }

    #[test]
    fn rounded_post_boxes_are_emitted_once() {
        let half = 0.080_000_005 / 2.0;
        let bounds =
            Box3::from_min_max([-half, 0.0, -half], [half, 2.0, half]).expect("a valid box");
        let model = stilted_deck(
            bounds,
            0.25,
            6,
            Colour([80, 60, 40]),
            Colour([200, 190, 160]),
        );
        assert_eq!(model.tris(), 12 + 6 * 12);
        let got = model.bounds().expect("a stilted deck has geometry");
        for axis in [0, 2] {
            assert!(got.min()[axis] >= bounds.min()[axis], "min axis {axis}");
            assert!(got.max()[axis] <= bounds.max()[axis], "max axis {axis}");
        }
    }
}
