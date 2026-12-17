//! Posts: upright square members standing on base points.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::Solid;
use crate::space::Box3;

/// One square post `2 * half` wide and `height` tall, bottom-centred on `base`.
///
/// A non-positive or non-finite `height` or `half` gives an empty model.
#[must_use]
pub fn post(base: [f32; 3], height: f32, half: f32, colour: Colour) -> Model {
    post_row(base, base, 1, height, half, colour)
}

/// `count` square posts spaced evenly from `from` to `to`, both ends included, as one solid.
///
/// `count == 1`, or `from == to` with any nonzero `count`, draws one post at the midpoint.
/// `count == 0`, or a non-positive or non-finite `height` or `half`, gives an empty model.
#[must_use]
pub fn post_row(
    from: [f32; 3],
    to: [f32; 3],
    count: usize,
    height: f32,
    half: f32,
    colour: Colour,
) -> Model {
    let mut posts = Solid::default();
    for base in spaced(from, to, count) {
        if let Some(solid) = post_solid(base, height, half) {
            posts.append(solid);
        }
    }
    let mut model = Model::new();
    if posts.tris() > 0 {
        model.add(posts, colour, Look::Flat);
    }
    model
}

/// `count` points spaced evenly from `from` to `to`, both ends included.
///
/// `count == 1`, or `from == to`, gives the midpoint once; `count == 0` gives none.
#[must_use]
pub fn spaced(from: [f32; 3], to: [f32; 3], count: usize) -> Vec<[f32; 3]> {
    if count == 0 {
        return Vec::new();
    }
    if count == 1 || same(from, to) {
        return vec![lerp(from, to, 0.5)];
    }
    let last = (count - 1) as f32;
    (0..count)
        .map(|k| {
            if k + 1 == count {
                to
            } else {
                lerp(from, to, k as f32 / last)
            }
        })
        .collect()
}

/// The closed box of one post, or `None` when it would have no volume.
pub(crate) fn post_solid(base: [f32; 3], height: f32, half: f32) -> Option<Solid> {
    if !(height.is_finite() && half.is_finite() && height > 0.0 && half > 0.0) {
        return None;
    }
    let [x, y, z] = base;
    Box3::try_new([x - half, y, z - half], [x + half, y + height, z + half])
        .ok()
        .filter(|b| b.width() > 0.0 && b.height() > 0.0 && b.length() > 0.0)
        .map(Solid::box_)
}

/// Whether `a` and `b` are the same point.
pub(crate) fn same(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() <= 0.0)
}

/// `a` moved `t` of the way to `b`.
pub(crate) fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::assert_closed;

    const BROWN: Colour = Colour([110, 80, 50]);

    #[test]
    fn a_post_stands_on_its_base() {
        let model = post([1.0, 2.0, 3.0], 4.0, 0.1, BROWN);
        assert_eq!(model.tris(), 12);
        let b = model.bounds().expect("a post");
        assert_eq!(b.min(), [0.9, 2.0, 2.9]);
        assert_eq!(b.max(), [1.1, 6.0, 3.1]);
        assert_closed(&model);
    }

    #[test]
    fn a_row_includes_both_ends() {
        let model = post_row([0.0; 3], [4.0, 0.0, 0.0], 5, 1.0, 0.05, BROWN);
        assert_eq!(model.tris(), 5 * 12);
        let b = model.bounds().expect("posts");
        assert!((b.min()[0] + 0.05).abs() < 1e-6);
        assert!((b.max()[0] - 4.05).abs() < 1e-6);
        assert_closed(&model);
        assert_eq!(spaced([0.0; 3], [4.0, 0.0, 0.0], 5)[1], [1.0, 0.0, 0.0]);
    }

    #[test]
    fn degenerate_posts_are_empty_or_single() {
        assert_eq!(post_row([0.0; 3], [1.0; 3], 0, 1.0, 0.1, BROWN).tris(), 0);
        assert_eq!(post([0.0; 3], 0.0, 0.1, BROWN).tris(), 0);
        assert_eq!(post([0.0; 3], 1.0, -0.1, BROWN).tris(), 0);
        assert_eq!(post([0.0; 3], f32::NAN, 0.1, BROWN).tris(), 0);
        assert_eq!(post_row([1.0; 3], [1.0; 3], 4, 1.0, 0.1, BROWN).tris(), 12);
        assert_eq!(spaced([0.0; 3], [2.0, 0.0, 0.0], 1), vec![[1.0, 0.0, 0.0]]);
    }
}
