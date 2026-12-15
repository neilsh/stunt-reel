//! Ramps: a closed slab sloping up from a ground point to a top point.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::{Solid, dot, facet};
use crate::space::{Box3, Side};

/// The greatest vertical thickness of a ramp slab, in metres.
const THICK: f32 = 0.1;

/// A ramp `width` across from the ground point `from`, its underside, up to the top point `to`,
/// its top, at most `THICK` thick.
///
/// Its thickness is limited to the available rise so its walking surface never slopes down. A
/// ramp with no rise or horizontal run, no positive width, or no representable slab is empty.
#[must_use]
pub fn ramp(from: [f32; 3], to: [f32; 3], width: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    let dx = to[0] - from[0];
    let dz = to[2] - from[2];
    let run = dx.hypot(dz);
    let w = width.abs();
    if !run.is_finite() || run <= 0.0 || !w.is_finite() || w <= 0.0 {
        return model;
    }
    let Some((low_y, high_y)) = ramp_levels(from[1], to[1]) else {
        return model;
    };
    // The slab is `w` across horizontally, its exact underside starts at `from` and its exact
    // top ends at `to`.
    let horizontal = w / 2.0;
    let side = [-dz / run * horizontal, dx / run * horizontal];
    let low = [from[0], from[2]];
    let high = [to[0], to[2]];
    let solid = closed_slab(
        [
            [low[0] - side[0], low[1] - side[1]],
            [low[0] + side[0], low[1] + side[1]],
        ],
        [
            [high[0] - side[0], high[1] - side[1]],
            [high[0] + side[0], high[1] + side[1]],
        ],
        low_y,
        high_y,
    );
    if nondegenerate(&solid) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// A ramp filling `bounds` and rising toward `rise_toward`, its low end on the opposite side.
///
/// For example, `Side::N` starts at `bounds.min()[2]` and reaches `bounds.max()[1]` at
/// `bounds.max()[2]`, spanning the full width in `x`. Returns an empty model when `bounds` has no
/// height or no horizontal footprint, or no representable slab thickness or width.
#[must_use]
pub fn ramp_in(bounds: Box3, rise_toward: Side, colour: Colour) -> Model {
    let mut model = Model::new();
    if bounds.height() <= 0.0 || bounds.width() <= 0.0 || bounds.length() <= 0.0 {
        return model;
    }
    let min = bounds.min();
    let max = bounds.max();
    let Some((low_y, high_y)) = ramp_levels(min[1], max[1]) else {
        return model;
    };
    let (low, high) = match rise_toward {
        Side::E => (
            [[min[0], min[2]], [min[0], max[2]]],
            [[max[0], min[2]], [max[0], max[2]]],
        ),
        Side::W => (
            [[max[0], max[2]], [max[0], min[2]]],
            [[min[0], max[2]], [min[0], min[2]]],
        ),
        Side::N => (
            [[max[0], min[2]], [min[0], min[2]]],
            [[max[0], max[2]], [min[0], max[2]]],
        ),
        Side::S => (
            [[min[0], max[2]], [max[0], max[2]]],
            [[min[0], min[2]], [max[0], min[2]]],
        ),
    };
    let solid = closed_slab(low, high, low_y, high_y);
    if nondegenerate(&solid) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// The exact bottom and top elevations at a ramp's low and high ends, or `None` when its rise or
/// representable thickness collapses.
fn ramp_levels(from: f32, to: f32) -> Option<([f32; 2], [f32; 2])> {
    let rise = to - from;
    if !rise.is_finite() || rise <= 0.0 {
        return None;
    }
    let thick = THICK.min(rise);
    let low_bottom = from;
    let low_top = (from + thick).min(to);
    let high_bottom = (to - thick).max(from);
    let high_top = to;
    if low_top <= low_bottom || high_bottom >= high_top {
        return None;
    }
    Some(([low_bottom, low_top], [high_bottom, high_top]))
}

/// A closed slab with horizontal edges `low` and `high` (each `[left, right]`) and the given
/// bottom and top elevations at its low and high ends.
fn closed_slab(
    low: [[f32; 2]; 2],
    high: [[f32; 2]; 2],
    low_y: [f32; 2],
    high_y: [f32; 2],
) -> Solid {
    Solid::box_(Box3::unit()).map(|p| {
        let high_end = p[0] > 0.0;
        let top = p[1] > 0.0;
        let right = p[2] > 0.0;
        let edge = match (high_end, right) {
            (false, false) => low[0],
            (false, true) => low[1],
            (true, false) => high[0],
            (true, true) => high[1],
        };
        let y = match (high_end, top) {
            (false, false) => low_y[0],
            (false, true) => low_y[1],
            (true, false) => high_y[0],
            (true, true) => high_y[1],
        };
        [edge[0], y, edge[1]]
    })
}

/// Whether every face of `solid` spans a nonzero area.
fn nondegenerate(solid: &Solid) -> bool {
    solid.faces.iter().all(|face| {
        let n = facet(solid.corners(*face));
        dot(n, n) > 0.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;

    #[test]
    fn a_ramp_spans_from_its_ground_point_to_its_top() {
        let from = [1.0, 0.0, 2.0];
        let to = [7.0, 3.0, 5.0];
        let model = ramp(from, to, 2.0, Colour([140, 130, 120]));
        let bounds = model.bounds().expect("a ramp has geometry");
        assert!(
            (bounds.min()[1] - from[1]).abs() < 1e-5,
            "the foot is {:?}",
            bounds.min()
        );
        assert!(
            (bounds.max()[1] - to[1]).abs() < 1e-5,
            "the top is {:?}",
            bounds.max()
        );
        assert_eq!(model.tris(), 12, "a closed beam has twelve triangles");
    }

    #[test]
    fn ramp_in_fills_the_box_and_rises_toward_its_side() {
        let bounds = Box3::from_min_max([1.0, 2.0, 3.0], [7.0, 5.0, 11.0]).expect("a valid box");
        for side in [Side::N, Side::S, Side::E, Side::W] {
            let model = ramp_in(bounds, side, Colour([180, 170, 160]));
            let got = model.bounds().expect("a ramp in a box has geometry");
            for axis in 0..3 {
                assert!(
                    (got.min()[axis] - bounds.min()[axis]).abs() < 1e-4,
                    "{side:?} min axis {axis}"
                );
                assert!(
                    (got.max()[axis] - bounds.max()[axis]).abs() < 1e-4,
                    "{side:?} max axis {axis}"
                );
            }
            let mesh = model.finish_with([1.0; 3], FitMode::Exact);
            let high: fn([f32; 3]) -> bool = match side {
                Side::N => |p: [f32; 3]| p[2] > 10.0,
                Side::S => |p: [f32; 3]| p[2] < 4.0,
                Side::E => |p: [f32; 3]| p[0] > 6.0,
                Side::W => |p: [f32; 3]| p[0] < 2.0,
            };
            assert!(
                mesh.triangles
                    .iter()
                    .flat_map(|(corners, _)| corners.iter())
                    .filter(|p| high(**p))
                    .any(|p| (p[1] - bounds.max()[1]).abs() < 1e-4),
                "{side:?} reaches the top at its high end"
            );
        }
    }

    #[test]
    fn short_ramps_stay_in_their_box_and_never_slope_down() {
        let bounds = Box3::from_min_max([1.0, 2.0, 3.0], [7.0, 2.05, 11.0]).expect("a valid box");
        for side in [Side::N, Side::S, Side::E, Side::W] {
            let model = ramp_in(bounds, side, Colour([180, 170, 160]));
            let got = model.bounds().expect("a short ramp has geometry");
            for axis in 0..3 {
                assert!(
                    got.min()[axis] >= bounds.min()[axis] - 1e-5,
                    "{side:?} min axis {axis}: {:?} below {:?}",
                    got.min(),
                    bounds.min()
                );
                assert!(
                    got.max()[axis] <= bounds.max()[axis] + 1e-5,
                    "{side:?} max axis {axis}: {:?} above {:?}",
                    got.max(),
                    bounds.max()
                );
            }
            let (axis, low, high) = match side {
                Side::N => (2, bounds.min()[2], bounds.max()[2]),
                Side::S => (2, bounds.max()[2], bounds.min()[2]),
                Side::E => (0, bounds.min()[0], bounds.max()[0]),
                Side::W => (0, bounds.max()[0], bounds.min()[0]),
            };
            let mesh = model.finish_with([1.0; 3], FitMode::Exact);
            let mut low_top = f32::MIN;
            let mut high_top = f32::MIN;
            for p in mesh
                .triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter())
            {
                if (p[axis] - low).abs() < 1e-4 {
                    low_top = low_top.max(p[1]);
                }
                if (p[axis] - high).abs() < 1e-4 {
                    high_top = high_top.max(p[1]);
                }
            }
            assert!(
                low_top > f32::MIN && high_top > f32::MIN,
                "{side:?} has vertices at both ends"
            );
            assert!(
                high_top >= low_top - 1e-5,
                "{side:?} low top {low_top} is above high top {high_top}"
            );
        }
    }

    #[test]
    fn zero_height_ramps_are_empty() {
        let bounds = Box3::from_min_max([1.0, 2.0, 3.0], [7.0, 2.0, 11.0]).expect("a valid box");
        let colour = Colour([180, 170, 160]);
        for side in [Side::N, Side::S, Side::E, Side::W] {
            let model = ramp_in(bounds, side, colour);
            assert_eq!(model.tris(), 0, "{side:?}");
            assert!(model.bounds().is_none(), "{side:?}");
        }
        for to in [[3.0, 2.0, 5.0], [3.0, 1.0, 5.0]] {
            let model = ramp([1.0, 2.0, 3.0], to, 2.0, colour);
            assert_eq!(model.tris(), 0, "ramp to {to:?}");
            assert!(model.bounds().is_none(), "ramp to {to:?}");
        }
    }

    #[test]
    fn high_ramps_stay_inside_a_one_ulp_box() {
        let colour = Colour([180, 170, 160]);
        let one_ulp: f32 = 1.0 / 8_192.0;
        for rise in [one_ulp, 2.0 * one_ulp, 1.0] {
            let bounds = Box3::from_min_max([1.0, 1_024.0, 3.0], [7.0, 1_024.0 + rise, 11.0])
                .expect("a valid box");
            for side in [Side::N, Side::S, Side::E, Side::W] {
                let model = ramp_in(bounds, side, colour);
                let got = model.bounds().expect("a nondegenerate ramp");
                assert_eq!(got, bounds, "{side:?} rise {rise}");
                assert_eq!(model.tris(), 12, "{side:?} rise {rise}");
            }
        }
    }

    #[test]
    fn ramps_with_no_representable_slab_are_empty() {
        let colour = Colour([180, 170, 160]);
        // A tenth of a metre is below one ULP at 1e8, so the thick slab collapses.
        let bounds =
            Box3::from_min_max([0.0, 1.0e8, 0.0], [4.0, 1.0e8 + 8.0, 2.0]).expect("a valid box");
        let model = ramp_in(bounds, Side::E, colour);
        assert_eq!(model.tris(), 0);
        assert!(model.bounds().is_none());
        // A metre of width is below one ULP at 1e8, so the slab has no horizontal width.
        let model = ramp([1.0e8, 0.0, 1.0e8], [1.0e8 + 8.0, 1.0, 1.0e8], 1.0, colour);
        assert_eq!(model.tris(), 0);
        assert!(model.bounds().is_none());
    }
}
