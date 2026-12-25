//! The `bridge` recipe's `twin_beam`: two lattice girders along `x` with cross ties.
//!
//! One girder stands at each `z` edge, the box's full height, leaving the middle half open:
//! a top and a bottom chord, posts at the ends and the middle, and a zig-zag of triangular
//! struts. Ties join the girders at the top.

use crate::prelude::*;
use crate::solid::SideShading;

/// Tan stone/wood of the chords and ties.
const MAIN: Colour = Colour::rgb(180, 140, 110);
/// Darker tan of the posts and struts.
const DARK: Colour = Colour::rgb(148, 112, 84);
/// Each girder's share of the box width.
const GIRDER_SHARE: f32 = 0.25;
/// Top chord depth, as a share of the box height.
const TOP_SHARE: f32 = 0.18;
/// Bottom chord depth, as a share of the box height.
const BOTTOM_SHARE: f32 = 0.14;
/// Post length along `x`, as a share of the box length.
const POST_SHARE: f32 = 0.018;
/// Struts in one girder.
const STRUTS: u16 = 8;
/// Strut half-thickness, as a share of the box height.
const STRUT_SHARE: f32 = 0.06;
/// Cross-tie centres along `x`, as shares of the length.
const TIES: [f32; 5] = [0.12, 0.31, 0.5, 0.69, 0.88];
/// Cross-tie length along `x`, as a share of the box length.
const TIE_SHARE: f32 = 0.018;

/// The box from `lo` to `hi` in `colour`, when it has volume and fits `budget`.
fn block(budget: &mut Budget, m: &mut Model, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    if let Ok(b) = Box3::try_new(lo, hi)
        && b.has_volume()
    {
        m.try_add_solid(budget, Solid::box_(b), colour, Look::Flat);
    }
}

/// A triangular strut from `a` to `b` in the `x`-`y` plane, flat on the plane `z = flat` and
/// pointed at `z = point`.
fn strut(a: [f32; 2], b: [f32; 2], half: f32, flat: f32, point: f32) -> Option<Solid> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx.hypot(dy);
    if length <= 0.0 || half <= 0.0 {
        return None;
    }
    let (vx, vy) = (-dy / length * half, dx / length * half);
    let ring = |p: [f32; 2]| {
        vec![
            [p[0] + vx, p[1] + vy, flat],
            [p[0] - vx, p[1] - vy, flat],
            [p[0], p[1], point],
        ]
    };
    Solid::loft(&[ring(a), ring(b)], Caps::Both, SideShading::Faceted).ok()
}

/// Adds the two girders, then their struts and the ties as whole groups.
pub(super) fn twin_beam(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    let (len, height, width) = (x1 - x0, y1 - y0, z1 - z0);
    let girder = GIRDER_SHARE * width;
    let top = y1 - TOP_SHARE * height;
    let bottom = y0 + BOTTOM_SHARE * height;
    let post = POST_SHARE * len;
    // Each girder's outer face and inner face.
    let sides = [(z0, z0 + girder), (z1, z1 - girder)];

    // The chords and end posts alone fill the box.
    for (outer, inner) in sides {
        let (lo, hi) = (outer.min(inner), outer.max(inner));
        let inset = girder * 0.08;
        block(budget, m, [x0, top, lo], [x1, y1, hi], MAIN);
        block(budget, m, [x0, y0, lo], [x1, bottom, hi], MAIN);
        for x in [x0 + len * 0.004, x1 - len * 0.004 - post] {
            let sink = height * 0.03;
            block(
                budget,
                m,
                [x, bottom - sink, lo + inset],
                [x + post, top + sink, hi - inset],
                DARK,
            );
        }
    }

    let mut web = Model::new();
    let step = len / f32::from(STRUTS);
    let half = STRUT_SHARE * height;
    for (outer, inner) in sides {
        for k in 0..STRUTS {
            let xa = x0 + step * f32::from(k);
            let (mut from, mut to) = (bottom, top);
            if k % 2 == 1 {
                std::mem::swap(&mut from, &mut to);
            }
            // Each strut stops short of the next, so no two share an edge.
            if let Some(solid) = strut(
                [xa + step * 0.02, from],
                [xa + step * 0.98, to],
                half,
                inner + (outer - inner) * 0.1,
                inner + (outer - inner) * 0.9,
            ) {
                web.add(solid, DARK, Look::Flat);
            }
        }
        let mid = f32::midpoint(x0, x1);
        let lo = outer.min(inner) + girder * 0.14;
        let hi = outer.max(inner) - girder * 0.14;
        if let Ok(b) = Box3::try_new(
            [mid - post / 2.0, bottom * 0.97 + y0 * 0.03, lo],
            [mid + post / 2.0, top + height * 0.02, hi],
        ) && b.has_volume()
        {
            web.add(Solid::box_(b), DARK, Look::Flat);
        }
    }
    m.try_add(budget, web);

    let mut ties = Model::new();
    let reach = girder / 2.0;
    for share in TIES {
        let x = x0 + len * share;
        let half_x = TIE_SHARE * len / 2.0;
        if let Ok(b) = Box3::try_new(
            [x - half_x, top + height * 0.02, z0 + reach],
            [x + half_x, y1 - height * 0.02, z1 - reach],
        ) && b.has_volume()
        {
            ties.add(Solid::box_(b), MAIN, Look::Flat);
        }
    }
    m.try_add(budget, ties);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The nominal box: 56 x 4 x 8 m.
    fn nominal() -> Box3 {
        Box3::try_new([-28.0, 0.0, -4.0], [28.0, 4.0, 4.0]).expect("the nominal box")
    }

    fn built(tris: u32) -> Model {
        let mut m = Model::new();
        let mut budget = Budget(tris);
        twin_beam(nominal(), &mut budget, &mut m);
        m
    }

    #[test]
    fn the_girders_fill_the_box_at_the_floor_budget() {
        assert_eq!(built(120).bounds(), Some(nominal()));
    }

    #[test]
    fn both_row_budgets_draw_everything() {
        let full = built(100_000).tris();
        assert_eq!((built(340).tris(), built(480).tris()), (full, full));
    }

    #[test]
    fn the_solids_are_closed() {
        let mesh = built(100_000).finish(nominal().size());
        assert!(crate::testing::is_closed(&mesh));
    }

    #[test]
    fn the_gap_between_the_girders_is_open_from_the_ends() {
        let mesh = built(100_000).finish(nominal().size());
        // No corner sits in the middle half of the width below the ties.
        for (corners, _) in &mesh.triangles {
            for c in corners {
                assert!(
                    c[2].abs() >= 1.9 || c[1] > 3.0,
                    "a part in the gap at {c:?}"
                );
            }
        }
    }
}
