//! Sawtooth roofs: parallel pitched bays, each a long slope and a vertical north-light glazed
//! face on its tall side.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::facing;
use crate::space::{Axis, Box3};

/// A roof of `bays` (clamped to 2 to 8) filling `bounds`, rising from its floor to its top.
///
/// Its ridges run along `Axis::X` or `Axis::Z` (`Axis::Y` is treated as `Axis::Z`). Each bay is a
/// long slope in `roof` to a vertical glazed face in `glass`.
#[must_use]
pub fn sawtooth_roof(
    bounds: Box3,
    bays: u8,
    ridge_along: Axis,
    glass: Colour,
    roof: Colour,
) -> Model {
    let min = bounds.min();
    let max = bounds.max();
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    let along_x = matches!(ridge_along, Axis::X);
    let n = bays.clamp(2, 8);
    let (a0, a1, b0, b1) = if along_x {
        (z0, z1, x0, x1)
    } else {
        (x0, x1, z0, z1)
    };
    let put = |a: f32, y: f32, b: f32| if along_x { [b, y, a] } else { [a, y, b] };
    let pitch = (a1 - a0) / f32::from(n);
    let mut model = Model::new();
    for k in 0..n {
        let low = a0 + pitch * f32::from(k);
        let high = low + pitch;
        let slope = [
            put(low, y0, b0),
            put(low, y0, b1),
            put(high, y1, b1),
            put(high, y1, b0),
        ];
        model.add(facing(&slope, [0.0, 1.0, 0.0]), roof, Look::Flat);
        let glazed = [
            put(high, y0, b0),
            put(high, y0, b1),
            put(high, y1, b1),
            put(high, y1, b0),
        ];
        model.add(facing(&glazed, put(1.0, 0.0, 0.0)), glass, Look::Flat);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;

    #[test]
    fn bays_pair_a_slope_with_its_glazing_within_the_roof() {
        let bounds = Box3::from_min_max([1.0, 2.0, 3.0], [9.0, 3.0, 7.0]).expect("a valid box");
        let glass = Colour([120, 160, 200]);
        let roof = Colour([90, 80, 70]);
        for ridge_along in [Axis::X, Axis::Z] {
            let model = sawtooth_roof(bounds, 4, ridge_along, glass, roof);
            assert_eq!(model.tris(), 16, "four triangles a bay");
            let got = model.bounds().expect("a sawtooth has geometry");
            for axis in 0..3 {
                assert!(
                    got.min()[axis] >= bounds.min()[axis] - 1e-5,
                    "{ridge_along:?} axis {axis} stays inside"
                );
                assert!(
                    got.max()[axis] <= bounds.max()[axis] + 1e-5,
                    "{ridge_along:?} axis {axis} stays inside"
                );
            }
            assert!(
                (got.max()[1] - bounds.max()[1]).abs() < 1e-5,
                "the tallest ridge reaches the top"
            );
            let mesh = model.finish_with([1.0; 3], FitMode::Exact);
            let colours: Vec<[u8; 3]> = mesh
                .corner_colours
                .iter()
                .map(|corners| corners[0])
                .collect();
            assert!(colours.contains(&glass.0), "glass is painted");
            assert!(colours.contains(&roof.0), "roof is painted");
        }
    }

    #[test]
    fn bay_count_is_clamped_to_two_through_eight() {
        let bounds = Box3::unit();
        let glass = Colour([1, 2, 3]);
        let roof = Colour([4, 5, 6]);
        assert_eq!(
            sawtooth_roof(bounds, 1, Axis::X, glass, roof).tris(),
            8,
            "at least two bays"
        );
        assert_eq!(
            sawtooth_roof(bounds, 99, Axis::Z, glass, roof).tris(),
            32,
            "at most eight bays"
        );
    }
}
