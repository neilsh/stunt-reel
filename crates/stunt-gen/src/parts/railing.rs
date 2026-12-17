//! Railings: posts and horizontal rails following a path.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::parts::post::{lerp, post_solid, same};
use crate::solid::{Solid, cross, dot};
use crate::space::Path;

/// How a railing is drawn, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Railing {
    /// The height of the posts and the top of the top rail above the path.
    pub height: f32,
    /// The greatest distance between posts along a segment; corners always get a post.
    pub post_spacing: f32,
    /// The rails, spaced evenly up to `height`; zero draws posts only.
    pub rails: u8,
    /// Half a post's side.
    pub post_half: f32,
    /// Half a rail's side.
    pub rail_half: f32,
}

impl Railing {
    /// A two-rail railing `height` tall with posts at most 2 m apart, 8 cm posts and 5 cm rails.
    #[must_use]
    pub const fn new(height: f32) -> Self {
        Self {
            height,
            post_spacing: 2.0,
            rails: 2,
            post_half: 0.04,
            rail_half: 0.025,
        }
    }
}

/// A railing standing on `path`: a post at each corner and at most `post_spacing` apart between
/// them, and `rails` rails along each segment, the top one level with the posts' tops.
///
/// The posts are one solid and the rails another. Zero-length and vertical segments get no
/// rails; a non-positive `post_spacing` puts posts at the corners only. A rail is no thicker
/// than its share of `height`. A path with no nonzero segment, or a non-positive or non-finite
/// `height`, gives an empty model.
#[must_use]
pub fn railing(path: Path<'_, 3>, spec: Railing, colour: Colour) -> Model {
    let mut model = Model::new();
    let h = spec.height;
    if !h.is_finite() || h <= 0.0 || path.is_empty() {
        return model;
    }
    let segments: Vec<([f32; 3], [f32; 3])> = path
        .points()
        .windows(2)
        .filter_map(|pair| match pair {
            [a, b] if !same(*a, *b) => Some((*a, *b)),
            _ => None,
        })
        .collect();
    let mut posts = Solid::default();
    let mut bases: Vec<[f32; 3]> = Vec::new();
    for &(a, b) in &segments {
        let length = dot(sub(b, a), sub(b, a)).sqrt();
        let gaps = if spec.post_spacing.is_finite() && spec.post_spacing > 0.0 {
            (length / spec.post_spacing).ceil().max(1.0)
        } else {
            1.0
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a whole number from 1 to 1024"
        )]
        let gaps = gaps.min(1024.0) as usize;
        if !bases.iter().any(|&existing| same(existing, a)) {
            bases.push(a);
        }
        for k in 1..=gaps {
            let base = if k == gaps {
                b
            } else {
                lerp(a, b, k as f32 / gaps as f32)
            };
            if !bases.iter().any(|&existing| same(existing, base)) {
                bases.push(base);
            }
        }
    }
    for base in bases {
        if let Some(solid) = post_solid(base, h, spec.post_half) {
            posts.append(solid);
        }
    }
    let mut rails = Solid::default();
    let count = f32::from(spec.rails);
    if spec.rails > 0 && spec.rail_half.is_finite() && spec.rail_half > 0.0 {
        let half = spec.rail_half.min(h / count / 2.0);
        for &(a, b) in &segments {
            let d = sub(b, a);
            if cross(d, UP).iter().all(|v| v.abs() <= f32::EPSILON) {
                continue;
            }
            for r in 1..=spec.rails {
                let y = h * f32::from(r) / count - half;
                let lift = |p: [f32; 3]| [p[0], p[1] + y, p[2]];
                rails.append(Solid::beam(lift(a), lift(b), UP, half));
            }
        }
    }
    for solid in [posts, rails] {
        if solid.tris() > 0 {
            model.add(solid, colour, Look::Flat);
        }
    }
    model
}

/// Up.
const UP: [f32; 3] = [0.0, 1.0, 0.0];

/// `b - a`.
fn sub(b: [f32; 3], a: [f32; 3]) -> [f32; 3] {
    [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::assert_closed;

    const WHITE: Colour = Colour([230, 230, 220]);

    #[test]
    fn posts_stand_at_corners_and_every_spacing() {
        let points = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 0.0, 3.0]];
        let spec = Railing {
            rails: 0,
            ..Railing::new(1.0)
        };
        let model = railing(Path::new(&points), spec, WHITE);
        // 0, 2, 4 on the first segment; 2 m spacing over 3 m adds two more.
        assert_eq!(model.tris(), 5 * 12);
        assert_closed(&model);
    }

    #[test]
    fn a_closed_loop_draws_each_corner_post_once() {
        let points = [
            [0.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [4.0, 0.0, 4.0],
            [0.0, 0.0, 4.0],
            [0.0, 0.0, 0.0],
        ];
        let spec = Railing {
            rails: 0,
            ..Railing::new(1.0)
        };
        let model = railing(Path::new(&points), spec, WHITE);
        // 2 m spacing on four 4 m sides: 8 distinct posts.
        assert_eq!(model.tris(), 8 * 12);
        assert_closed(&model);
        let with_rails = railing(Path::new(&points), Railing::new(1.0), WHITE);
        assert_closed(&with_rails);
    }

    #[test]
    fn rails_top_out_at_the_post_height() {
        let points = [[0.0, 0.5, 0.0], [6.0, 0.5, 0.0]];
        let model = railing(Path::new(&points), Railing::new(1.0), WHITE);
        assert_eq!(model.tris(), (4 + 2) * 12);
        let b = model.bounds().expect("a railing");
        assert!((b.max()[1] - 1.5).abs() < 1e-5, "{:?}", b.max());
        assert!((b.min()[1] - 0.5).abs() < 1e-5);
        assert!(b.min()[2] >= -0.04 - 1e-6 && b.max()[2] <= 0.04 + 1e-6);
        assert!(b.min()[0] >= -0.04 - 1e-6 && b.max()[0] <= 6.04 + 1e-6);
        assert_closed(&model);
    }

    #[test]
    fn sloped_paths_carry_sloped_rails() {
        let points = [[0.0, 0.0, 0.0], [0.0, 2.0, 4.0]];
        let model = railing(Path::new(&points), Railing::new(1.0), WHITE);
        let b = model.bounds().expect("a railing");
        assert!((b.max()[1] - 3.0).abs() < 1e-4, "{:?}", b.max());
        assert_closed(&model);
    }

    #[test]
    fn thick_rails_are_thinned_to_their_share() {
        let points = [[0.0; 3], [1.0, 0.0, 0.0]];
        let spec = Railing {
            rails: 4,
            rail_half: 1.0,
            ..Railing::new(1.0)
        };
        let b = railing(Path::new(&points), spec, WHITE)
            .bounds()
            .expect("a railing");
        assert!(b.min()[1] >= -1e-6 && b.max()[1] <= 1.0 + 1e-6, "{b:?}");
    }

    #[test]
    fn degenerate_paths_are_empty_or_posts_only() {
        let empty: [[f32; 3]; 0] = [];
        assert_eq!(
            railing(Path::new(&empty), Railing::new(1.0), WHITE).tris(),
            0
        );
        let point = [[1.0; 3], [1.0; 3]];
        assert_eq!(
            railing(Path::new(&point), Railing::new(1.0), WHITE).tris(),
            0
        );
        let line = [[0.0; 3], [1.0, 0.0, 0.0]];
        assert_eq!(
            railing(Path::new(&line), Railing::new(0.0), WHITE).tris(),
            0
        );
        let upright = [[0.0; 3], [0.0, 3.0, 0.0]];
        let spec = Railing {
            post_spacing: -1.0,
            ..Railing::new(1.0)
        };
        assert_eq!(railing(Path::new(&upright), spec, WHITE).tris(), 2 * 12);
    }
}
