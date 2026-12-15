//! Stadium seating: equal slices of a box rising in steps from the low end.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::Solid;
use crate::space::{Axis, Box3, Side};

/// `steps` (clamped to 2 to 12) tiers filling `bounds` and rising toward `rise_toward`, each a
/// closed box from `bounds.min()[1]` up to its step top.
///
/// A `step_h` of `Some(h)` makes each step `h` metres taller than the last, capped at the top of
/// `bounds`; `None` divides the box's full height evenly among the steps. A non-positive or
/// non-finite `step_h`, or a box with no height or horizontal footprint, returns an empty model.
#[must_use]
pub fn tiers(
    bounds: Box3,
    rise_toward: Side,
    steps: u8,
    step_h: Option<f32>,
    colour: Colour,
) -> Model {
    let mut model = Model::new();
    let n = steps.clamp(2, 12);
    let base = bounds.min()[1];
    let limit = bounds.max()[1];
    let height = limit - base;
    let step = match step_h {
        Some(h) if h.is_finite() => h.max(0.0),
        Some(_) => 0.0,
        None => height / f32::from(n),
    };
    if height <= 0.0 || step <= 0.0 || bounds.width() <= 0.0 || bounds.length() <= 0.0 {
        return model;
    }
    let axis = match rise_toward {
        Side::E | Side::W => Axis::X,
        Side::N | Side::S => Axis::Z,
    };
    let weights = vec![1.0; usize::from(n)];
    let mut slices = bounds.split(axis, &weights);
    if matches!(rise_toward, Side::W | Side::S) {
        slices.reverse();
    }
    for (index, slice) in (1..=n).zip(slices) {
        let top = (base + step * f32::from(index)).min(limit);
        if top <= base || slice.width() <= 0.0 || slice.length() <= 0.0 {
            continue;
        }
        if let Ok(tier) = Box3::try_new(
            [slice.min()[0], base, slice.min()[2]],
            [slice.max()[0], top, slice.max()[2]],
        ) {
            model.add(Solid::box_(tier), colour, Look::Flat);
        }
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;

    fn highest_at(model: &Model, filter: impl Fn([f32; 3]) -> bool) -> f32 {
        model
            .clone()
            .finish_with([1.0; 3], FitMode::Exact)
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter())
            .filter(|p| filter(**p))
            .map(|p| p[1])
            .fold(f32::MIN, f32::max)
    }

    #[test]
    fn tiers_count_and_climb_toward_the_high_end() {
        let bounds = Box3::from_min_max([0.0, 0.0, 1.0], [8.0, 2.0, 5.0]).expect("a valid box");
        let colour = Colour([180, 170, 150]);
        let model = tiers(bounds, Side::E, 4, None, colour);
        assert_eq!(model.tris(), 4 * 12, "one closed box per tier");
        let got = model.bounds().expect("tiers have geometry");
        for axis in 0..3 {
            assert!(
                (got.min()[axis] - bounds.min()[axis]).abs() < 1e-5,
                "min axis {axis}"
            );
            assert!(
                (got.max()[axis] - bounds.max()[axis]).abs() < 1e-5,
                "max axis {axis}"
            );
        }
        let west = highest_at(&model, |p| p[0] < 2.0);
        let east = highest_at(&model, |p| p[0] > 6.0);
        assert!(
            (east - 2.0).abs() < 1e-4 && west < east,
            "the highest tier is east: west {west}, east {east}"
        );
    }

    #[test]
    fn every_rise_side_climbs_toward_that_side() {
        let bounds = Box3::from_min_max([0.0, 1.0, 2.0], [6.0, 3.0, 8.0]).expect("a valid box");
        for side in [Side::N, Side::S, Side::E, Side::W] {
            let model = tiers(bounds, side, 3, Some(0.5), Colour([180; 3]));
            assert_eq!(model.tris(), 3 * 12);
            let high: fn([f32; 3]) -> bool = match side {
                Side::N => |p: [f32; 3]| p[2] > 6.0,
                Side::S => |p: [f32; 3]| p[2] < 4.0,
                Side::E => |p: [f32; 3]| p[0] > 4.0,
                Side::W => |p: [f32; 3]| p[0] < 2.0,
            };
            let top = highest_at(&model, high);
            assert!(
                (top - (1.0 + 3.0 * 0.5)).abs() < 1e-4,
                "{side:?} climbs to {top}"
            );
            let got = model.bounds().expect("tiers have geometry");
            assert!(got.min()[1] >= 1.0 - 1e-5, "{side:?} stands on the floor");
            assert!(
                got.max()[1] <= bounds.max()[1] + 1e-5,
                "{side:?} stays under the top"
            );
        }
    }

    #[test]
    fn zero_rise_tiers_are_empty_and_charge_no_budget() {
        let colour = Colour([180, 170, 150]);
        let full = Box3::from_min_max([0.0, 1.0, 0.0], [4.0, 2.0, 2.0]).expect("a valid box");
        for step_h in [
            Some(0.0),
            Some(-0.5),
            Some(f32::NAN),
            Some(f32::INFINITY),
            Some(f32::NEG_INFINITY),
        ] {
            let model = tiers(full, Side::E, 4, step_h, colour);
            assert_eq!(model.tris(), 0, "{step_h:?}");
            assert!(model.bounds().is_none(), "{step_h:?}");
        }
        let flat = Box3::from_min_max([0.0, 1.0, 0.0], [4.0, 1.0, 2.0]).expect("a valid box");
        for step_h in [None, Some(0.5)] {
            let model = tiers(flat, Side::E, 4, step_h, colour);
            assert_eq!(model.tris(), 0, "flat {step_h:?}");
            assert!(model.bounds().is_none(), "flat {step_h:?}");
        }
    }
}
