//! Ramps: a closed slab sloping up from a ground point to a top point.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::Solid;
use crate::space::{Box3, Side};

/// The greatest vertical thickness of a ramp slab, in metres.
const THICK: f32 = 0.1;

/// A ramp `width` across from the ground point `from`, its underside, up to the top point `to`,
/// its top, at most `THICK` thick.
///
/// Its thickness is limited to the available rise so its walking surface never slopes down. A
/// ramp with no rise, horizontal run or positive width is empty.
#[must_use]
pub fn ramp(from: [f32; 3], to: [f32; 3], width: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    let rise = to[1] - from[1];
    let run = (to[0] - from[0]).hypot(to[2] - from[2]);
    let w = width.abs();
    if !rise.is_finite()
        || rise <= 0.0
        || !run.is_finite()
        || run <= 0.0
        || !w.is_finite()
        || w <= 0.0
    {
        return model;
    }
    let thick = THICK.min(rise);
    // The beam's section is `w` across horizontally and `thick` high vertically; its centre line
    // is shifted so the underside starts at `from` and the top ends at `to`.
    let start = [from[0], from[1] + thick / 2.0, from[2]];
    let end = [to[0], to[1] - thick / 2.0, to[2]];
    let solid = Solid::beam(start, end, [0.0, thick / w, 0.0], w / 2.0);
    model.add(solid, colour, Look::Flat);
    model
}

/// A ramp filling `bounds` and rising toward `rise_toward`, its low end on the opposite side.
///
/// For example, `Side::N` starts at `bounds.min()[2]` and reaches `bounds.max()[1]` at
/// `bounds.max()[2]`, spanning the full width in `x`. Returns an empty model when `bounds` has no
/// height or no horizontal footprint.
#[must_use]
pub fn ramp_in(bounds: Box3, rise_toward: Side, colour: Colour) -> Model {
    if bounds.height() <= 0.0 || bounds.width() <= 0.0 || bounds.length() <= 0.0 {
        return Model::new();
    }
    let min = bounds.min();
    let max = bounds.max();
    let centre = bounds.center();
    match rise_toward {
        Side::E => ramp(
            [min[0], min[1], centre[2]],
            [max[0], max[1], centre[2]],
            bounds.length(),
            colour,
        ),
        Side::W => ramp(
            [max[0], min[1], centre[2]],
            [min[0], max[1], centre[2]],
            bounds.length(),
            colour,
        ),
        Side::N => ramp(
            [centre[0], min[1], min[2]],
            [centre[0], max[1], max[2]],
            bounds.width(),
            colour,
        ),
        Side::S => ramp(
            [centre[0], min[1], max[2]],
            [centre[0], max[1], min[2]],
            bounds.width(),
            colour,
        ),
    }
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
}
