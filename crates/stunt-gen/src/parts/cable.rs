//! Cables: a sagging line of square segments between two points.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::parts::post::lerp;
use crate::solid::{Solid, cross, dot, unit};
use crate::space::Detail;

/// `segments + 1` points on a parabola from `a` to `b`, hanging `sag` metres below the straight
/// line at its middle.
///
/// A negative or non-finite `sag` hangs straight; `segments == 0` is read as one.
#[must_use]
pub fn sag_curve(a: [f32; 3], b: [f32; 3], sag: f32, segments: usize) -> Vec<[f32; 3]> {
    let sag = if sag.is_finite() { sag.max(0.0) } else { 0.0 };
    let n = segments.max(1);
    (0..=n)
        .map(|k| {
            if k == n {
                return b;
            }
            let t = k as f32 / n as f32;
            let p = lerp(a, b, t);
            [p[0], p[1] - 4.0 * sag * t * (1.0 - t), p[2]]
        })
        .collect()
}

/// A cable of square segments `2 * half` thick from `a` to `b`, sagging `sag` at its middle, as
/// one solid.
///
/// It takes `detail.facets` segments (4, 8 or 12 by tier), or one straight segment when `sag`
/// is not positive. Each segment's sides are squared to the vertical plane through `a` and `b`
/// (to `x` for an upright cable), so the cable keeps within `half` of the curve sideways and up
/// and down. `a == b`, or a non-positive or non-finite `half`, gives an empty model.
#[must_use]
pub fn cable(
    a: [f32; 3],
    b: [f32; 3],
    sag: f32,
    half: f32,
    detail: Detail,
    colour: Colour,
) -> Model {
    let mut model = Model::new();
    let chord = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let finite = a.iter().chain(b.iter()).all(|v| v.is_finite());
    if !finite || dot(chord, chord) <= 0.0 || !half.is_finite() || half <= 0.0 {
        return model;
    }
    let level = cross(chord, [0.0, 1.0, 0.0]);
    let across = if dot(level, level) > f32::EPSILON * dot(chord, chord) {
        unit(level)
    } else {
        [1.0, 0.0, 0.0]
    };
    let segments = if sag.is_finite() && sag > 0.0 {
        detail.facets.max(1)
    } else {
        1
    };
    let points = sag_curve(a, b, sag, segments);
    let mut solid = Solid::default();
    for pair in points.windows(2) {
        if let [p, q] = pair {
            solid.append(Solid::beam(*p, *q, across, half));
        }
    }
    if solid.tris() > 0 {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// A straight square member of half-width `half` from `a` to `b`: 12 triangles, one solid.
#[must_use]
pub fn strut(a: [f32; 3], b: [f32; 3], half: f32, colour: Colour) -> Model {
    cable(a, b, 0.0, half, Detail::from_budget(0), colour)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::assert_closed;
    use crate::space::DetailTier;

    const DARK: Colour = Colour([40, 40, 40]);

    #[test]
    fn the_middle_hangs_by_the_sag() {
        let points = sag_curve([0.0, 10.0, 0.0], [20.0, 12.0, 0.0], 3.0, 8);
        assert_eq!(points.len(), 9);
        let mid = points[4];
        assert!((mid[0] - 10.0).abs() < 1e-5);
        assert!((mid[1] - (11.0 - 3.0)).abs() < 1e-5, "{mid:?}");
        assert_eq!(points[8], [20.0, 12.0, 0.0]);
    }

    #[test]
    fn segments_follow_the_detail_tier() {
        let mut last = 0;
        for budget in [100, 500, 2000] {
            let detail = Detail::from_budget(budget);
            let model = cable([0.0, 5.0, 0.0], [10.0, 5.0, 0.0], 1.0, 0.02, detail, DARK);
            assert_eq!(model.tris() as usize, 12 * detail.facets);
            assert!(model.tris() >= last);
            last = model.tris();
            assert_closed(&model);
        }
        assert_eq!(Detail::from_budget(2000).tier, DetailTier::High);
    }

    #[test]
    fn a_level_cable_hangs_within_its_sag_and_thickness() {
        let detail = Detail::from_budget(2000);
        let model = cable([0.0, 5.0, -1.0], [0.0, 5.0, 9.0], 2.0, 0.05, detail, DARK);
        let b = model.bounds().expect("a cable");
        let reach = 0.05 + 1e-4;
        assert!(b.max()[1] <= 5.0 + reach, "{b:?}");
        assert!(b.min()[1] >= 3.0 - reach && b.min()[1] <= 3.0, "{b:?}");
        assert!(
            b.min()[0] >= -0.05 - 1e-5 && b.max()[0] <= 0.05 + 1e-5,
            "{b:?}"
        );
    }

    #[test]
    fn a_strut_is_one_straight_member() {
        let a = [1.0, 2.0, 3.0];
        let b = [5.0, 2.0, 1.0];
        let half = 0.05;
        let model = strut(a, b, half, DARK);
        assert_eq!(model.tris(), 12, "a strut is one beam");
        assert_closed(&model);
        let bounds = model.bounds().expect("a strut");
        for (axis, ((&lo, &hi), (&start, &end))) in bounds
            .min()
            .iter()
            .zip(bounds.max().iter())
            .zip(a.iter().zip(b.iter()))
            .enumerate()
        {
            assert!(
                lo <= start && start <= hi,
                "axis {axis}: {start} in {lo}..={hi}"
            );
            assert!(lo <= end && end <= hi, "axis {axis}: {end} in {lo}..={hi}");
            let want_lo = start.min(end) - half - 1e-5;
            let want_hi = start.max(end) + half + 1e-5;
            assert!(lo >= want_lo && hi <= want_hi, "axis {axis}: {lo}..={hi}");
        }
        let p = [1.0, 2.0, 3.0];
        assert_eq!(strut(p, p, half, DARK).tris(), 0, "zero length is empty");
        assert_eq!(strut(a, b, 0.0, DARK).tris(), 0, "zero half is empty");
    }

    #[test]
    fn degenerate_cables_are_empty_or_straight() {
        let detail = Detail::from_budget(2000);
        let p = [1.0, 2.0, 3.0];
        assert_eq!(cable(p, p, 1.0, 0.05, detail, DARK).tris(), 0);
        assert_eq!(cable(p, [2.0, 2.0, 3.0], 1.0, 0.0, detail, DARK).tris(), 0);
        assert_eq!(
            cable(p, [f32::NAN, 2.0, 3.0], 1.0, 0.05, detail, DARK).tris(),
            0
        );
        for sag in [0.0, -1.0, f32::NAN] {
            assert_eq!(
                cable(p, [5.0, 2.0, 3.0], sag, 0.05, detail, DARK).tris(),
                12
            );
        }
        let upright = cable([0.0; 3], [0.0, 30.0, 0.0], 0.0, 0.05, detail, DARK);
        assert_eq!(upright.tris(), 12);
        assert_closed(&upright);
        assert_eq!(sag_curve(p, p, 1.0, 0).len(), 2);
    }
}
