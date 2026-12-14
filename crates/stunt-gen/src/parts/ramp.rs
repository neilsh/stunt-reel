//! Ramps: a closed slab sloping up from a ground point to a top point.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::Solid;
use crate::space::{Box3, Side};

/// The slab's vertical thickness, in metres.
const THICK: f32 = 0.1;

/// A ramp `width` across from the ground point `from`, its underside, up to the top point `to`,
/// its top, `THICK` thick.
#[must_use]
pub fn ramp(from: [f32; 3], to: [f32; 3], width: f32, colour: Colour) -> Model {
    let w = width.abs().max(1e-6);
    // The beam's section is `w` across horizontally and `THICK` high vertically; its centre line
    // is shifted so the underside starts at `from` and the top ends at `to`.
    let start = [from[0], from[1] + THICK / 2.0, from[2]];
    let end = [to[0], to[1] - THICK / 2.0, to[2]];
    let solid = Solid::beam(start, end, [0.0, THICK / w, 0.0], w / 2.0);
    let mut model = Model::new();
    model.add(solid, colour, Look::Flat);
    model
}

/// A ramp filling `bounds` and rising toward `rise_toward`, its low end on the opposite side.
///
/// For example, `Side::N` starts at `bounds.min()[2]` and reaches `bounds.max()[1]` at
/// `bounds.max()[2]`, spanning the full width in `x`.
#[must_use]
pub fn ramp_in(bounds: Box3, rise_toward: Side, colour: Colour) -> Model {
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
}
