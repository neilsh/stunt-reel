//! Curved bands: one closed, curved band of a box extruded across x.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::profile::Profile;
use crate::solid::{Caps, Solid};
use crate::space::{Axis, Box3, Detail};

/// A closed curved band filling `bounds` in x and z, its outer crown at the top of the box.
///
/// The inner edge stands on `bounds.min()[1]` at both ends and rises by `rise` at mid-span; the
/// outer edge is `thickness` directly above it, so `bounds` must be `rise + thickness` tall. The
/// curve is `detail.facets` chords (rounded up to an even count, at least two) in the YZ plane,
/// extruded along x with both caps. Invalid parameters or a box that does not match the rise and
/// thickness return an empty model.
#[must_use]
pub fn curved_band(
    bounds: Box3,
    rise: f32,
    thickness: f32,
    detail: Detail,
    colour: Colour,
) -> Model {
    let mut model = Model::new();
    let [width, height, length] = bounds.size();
    let tolerance = 1e-4 * height.max(1.0);
    if width <= 0.0
        || length <= 0.0
        || !rise.is_finite()
        || rise <= 0.0
        || !thickness.is_finite()
        || thickness <= 0.0
        || (rise + thickness - height).abs() > tolerance
    {
        return model;
    }
    let chords = detail.facets.max(2).next_multiple_of(2);
    let base = bounds.min()[1];
    let z0 = bounds.min()[2];
    let at = |k: usize| {
        let t = k as f32 / chords as f32;
        (4.0 * t * (1.0 - t), z0 + length * t)
    };
    let mut points = Vec::with_capacity((chords + 1) * 2);
    for k in 0..=chords {
        let (bump, z) = at(k);
        points.push([base + thickness + rise * bump, z]);
    }
    for k in (0..=chords).rev() {
        let (bump, z) = at(k);
        points.push([base + rise * bump, z]);
    }
    let Ok(profile) = Profile::poly(&points) else {
        return model;
    };
    let Ok(solid) = Solid::extrude(
        &profile,
        Axis::X,
        bounds.min()[0]..bounds.max()[0],
        Caps::Both,
    ) else {
        return model;
    };
    model.add(solid, colour, Look::Flat);
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use crate::solid::{dot, facet};

    fn bounds() -> Box3 {
        Box3::from_min_max([-1.0, 2.0, -5.0], [1.0, 5.0, 5.0]).expect("a valid box")
    }

    fn closed_and_outward(model: &Model, size: [f32; 3]) -> bool {
        let mesh = model.clone().finish_with(size, FitMode::Exact);
        if mesh.triangles.is_empty() {
            return false;
        }
        let mut edges = Vec::with_capacity(mesh.triangles.len() * 3);
        let mut volume = 0.0f32;
        for (corners, _) in &mesh.triangles {
            let normal = facet(*corners);
            assert!(
                dot(normal, normal) > 1e-12,
                "degenerate triangle {corners:?} normal {normal:?}"
            );
            let [a, b, c] = *corners;
            volume += dot(a, crate::solid::cross(b, c)) / 6.0;
            let bits = corners.map(|p| p.map(f32::to_bits));
            edges.extend([(bits[0], bits[1]), (bits[1], bits[2]), (bits[2], bits[0])]);
        }
        edges.sort_unstable();
        let unique = edges.windows(2).all(|pair| pair.first() != pair.last());
        unique
            && edges
                .iter()
                .all(|&(a, b)| edges.binary_search(&(b, a)).is_ok())
            && volume > 0.0
    }

    #[test]
    fn a_band_extrudes_a_closed_curve_with_its_crown_vertex() {
        for (budget, chords) in [(120, 4), (440, 8), (2000, 12)] {
            let detail = Detail::from_budget(budget);
            assert_eq!(detail.facets, chords, "budget {budget}");
            let model = curved_band(bounds(), 2.3, 0.7, detail, Colour([120, 110, 70]));
            let want = u32::try_from(4 * 2 * (chords + 1) - 4).expect("fits u32");
            assert_eq!(model.tris(), want, "budget {budget}");
            let got = model.bounds().expect("a curved band has geometry");
            for axis in 0..3 {
                assert!(
                    (got.min()[axis] - bounds().min()[axis]).abs() < 1e-5,
                    "min axis {axis}: {:?}",
                    got.min()
                );
                assert!(
                    (got.max()[axis] - bounds().max()[axis]).abs() < 1e-5,
                    "max axis {axis}: {:?}",
                    got.max()
                );
            }
            assert!(
                closed_and_outward(&model, bounds().size()),
                "budget {budget}: band is closed and outward"
            );
            let mesh = model.finish_with(bounds().size(), FitMode::Exact);
            let centre = mesh
                .triangles
                .iter()
                .flat_map(|(t, _)| t.iter())
                .filter(|p| p[2].abs() < 1e-5)
                .map(|p| p[1])
                .fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
            assert!(
                (centre.0 - 4.3).abs() < 1e-5 && (centre.1 - 5.0).abs() < 1e-5,
                "mid-span thickness spans {centre:?}"
            );
        }
    }

    #[test]
    fn invalid_bands_are_empty() {
        let good = bounds();
        let detail = Detail::from_budget(440);
        let colour = Colour([120, 110, 70]);
        for (bounds, rise, thickness) in [
            (good, 0.0, 0.5),
            (good, -1.0, 0.5),
            (good, f32::NAN, 0.5),
            (good, 1.5, 0.0),
            (good, 1.5, -0.5),
            (good, 1.5, 0.25),
            (
                Box3::try_new([0.0, 0.0, 0.0], [0.0, 2.0, 2.0]).expect("a box"),
                1.5,
                0.5,
            ),
        ] {
            let model = curved_band(bounds, rise, thickness, detail, colour);
            assert_eq!(
                model.tris(),
                0,
                "{bounds:?} rise {rise} thickness {thickness}"
            );
        }
    }
}
