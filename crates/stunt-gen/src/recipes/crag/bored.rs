//! Bored tunnel mountains: broken rock over a clear passage, with a masonry frame at each
//! mouth. Each mass beside the passage is a surface whose wall along the passage is the
//! passage's side wall; the roof over the passage is a `rock` whose flat bottom cap at the
//! passage height is the passage ceiling.

use super::masonry;
use crate::parts::rock::{Profile, Rock, rock, surface, tones};
use crate::prelude::*;

/// The straight layout's west mass points, chosen by eye: ground points west, passage-edge
/// points at the passage height 0.28, and a shoulder at 0.85 inside.
pub(super) const STRAIGHT_WEST_POINTS: &[[f32; 3]] = &[
    [0.0, 0.0, 0.0],
    [0.43, 0.0, 0.28],
    [0.43, 0.5, 0.28],
    [0.43, 1.0, 0.28],
    [0.0, 1.0, 0.0],
    [0.18, 0.48, 0.85],
];

/// The straight layout's west mass triangulation: a fan from the shoulder point.
pub(super) const STRAIGHT_WEST_TRIS: &[[usize; 3]] =
    &[[0, 1, 5], [1, 2, 5], [2, 3, 5], [3, 4, 5], [4, 0, 5]];

/// The straight layout's east mass points, chosen by eye: ground points east,
/// passage-edge points at height 0.28 and a shoulder at 0.90 inside.
pub(super) const STRAIGHT_EAST_POINTS: &[[f32; 3]] = &[
    [0.57, 0.0, 0.28],
    [1.0, 0.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.57, 1.0, 0.28],
    [0.57, 0.5, 0.28],
    [0.82, 0.52, 0.90],
];

/// The straight layout's east mass triangulation: a fan from the shoulder point.
pub(super) const STRAIGHT_EAST_TRIS: &[[usize; 3]] =
    &[[0, 1, 5], [1, 2, 5], [2, 3, 5], [3, 4, 5], [4, 0, 5]];

/// The straight layout's roof rock over the passage, chosen by eye: a 6-corner pointed
/// rock over the passage strip from `q = 0` to `q = 1`, footing at the passage height
/// 0.28, summit at full height near the middle.
pub(super) const STRAIGHT_ROOF: Rock<'_> = Rock {
    outline: &[
        [0.43, 0.0],
        [0.57, 0.0],
        [0.58, 0.5],
        [0.57, 1.0],
        [0.43, 1.0],
        [0.42, 0.5],
    ],
    peak: [0.50, 0.48],
    height: 1.0,
    foot: 0.28,
    crown: 0.0,
    profile: Profile::Pointed,
};

/// The portal layout's west mass points, chosen by eye: ground points west and north,
/// passage-edge points at the passage height 0.15 along the bent corridor, and a
/// full-height summit inside west of the corridor.
pub(super) const PORTAL_WEST_POINTS: &[[f32; 3]] = &[
    [0.0, 0.0, 0.0],
    [0.44, 0.0, 0.15],
    [0.44, 0.45, 0.15],
    [0.61, 0.76, 0.15],
    [0.25, 1.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.28, 0.42, 1.0],
];

/// The portal layout's west mass triangulation: a fan from the summit point.
pub(super) const PORTAL_WEST_TRIS: &[[usize; 3]] = &[
    [0, 1, 6],
    [1, 2, 6],
    [2, 3, 6],
    [3, 4, 6],
    [4, 5, 6],
    [5, 0, 6],
];

/// The portal layout's east mass points, chosen by eye: ground points east, passage-edge
/// points at height 0.15 along the bent corridor and a shoulder at 0.75 inside.
pub(super) const PORTAL_EAST_POINTS: &[[f32; 3]] = &[
    [0.56, 0.0, 0.15],
    [1.0, 0.0, 0.0],
    [1.0, 0.5, 0.0],
    [0.71, 0.70, 0.15],
    [0.56, 0.45, 0.15],
    [0.80, 0.32, 0.75],
];

/// The portal layout's east mass triangulation: a fan from the shoulder point.
pub(super) const PORTAL_EAST_TRIS: &[[usize; 3]] =
    &[[0, 1, 5], [1, 2, 5], [2, 3, 5], [3, 4, 5], [4, 0, 5]];

/// The portal layout's straight-section roof rock, chosen by eye: a 4-corner domed rock
/// over the first passage section, footing at the passage height 0.15, summit at 0.70.
pub(super) const PORTAL_ROOF_1: Rock<'_> = Rock {
    outline: &[[0.44, 0.0], [0.56, 0.0], [0.56, 0.45], [0.44, 0.45]],
    peak: [0.50, 0.28],
    height: 0.70,
    foot: 0.15,
    crown: 0.0,
    profile: Profile::Domed,
};

/// The portal layout's bent-section roof rock, chosen by eye: a 4-corner domed rock over
/// the diagonal section, footing at height 0.15, summit at 0.65.
pub(super) const PORTAL_ROOF_2: Rock<'_> = Rock {
    outline: &[[0.44, 0.45], [0.56, 0.45], [0.71, 0.70], [0.61, 0.76]],
    peak: [0.58, 0.58],
    height: 0.65,
    foot: 0.15,
    crown: 0.0,
    profile: Profile::Domed,
};

/// One painted roof rock from its own stream, added when `budget` can pay for it.
fn roof_rock(
    site: &Site,
    bounds: Box3,
    stream: &str,
    r: &Rock<'_>,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut rng = site.rng(stream);
    let solid = rock(bounds, r, &mut rng);
    let mut child = Model::new();
    child.add_painted(solid.clone(), tones(&solid, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
}

/// The straight bored mountain: west and east surface masses either side of the passage
/// (`p` 0.43..0.57, height 0.28), their walls along the passage forming its side walls, a
/// pointed roof rock over the passage footing at 0.28 with its bottom cap as the ceiling,
/// and a masonry frame (two jambs and a lintel) inside the box at each mouth on the
/// `q = 0` and `q = 1` faces. One summit at full height near the middle (the roof rock),
/// two lower shoulders (the surface points at 0.85 and 0.90).
pub(super) fn straight(
    site: &Site,
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut rng = site.rng("bored-straight-west");
    let surf = surface(
        bounds,
        STRAIGHT_WEST_POINTS,
        STRAIGHT_WEST_TRIS,
        1,
        &[],
        &mut rng,
    );
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    let mut rng = site.rng("bored-straight-east");
    let surf = surface(
        bounds,
        STRAIGHT_EAST_POINTS,
        STRAIGHT_EAST_TRIS,
        1,
        &[],
        &mut rng,
    );
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    roof_rock(
        site,
        bounds,
        "bored-straight-roof",
        &STRAIGHT_ROOF,
        base,
        budget,
        m,
    );
    let mouths: [[&[[f32; 2]]; 3]; 2] = [
        [
            &[[0.40, 0.0], [0.43, 0.0], [0.43, 0.03], [0.40, 0.03]],
            &[[0.57, 0.0], [0.60, 0.0], [0.60, 0.03], [0.57, 0.03]],
            &[[0.40, 0.0], [0.60, 0.0], [0.60, 0.03], [0.40, 0.03]],
        ],
        [
            &[[0.40, 0.97], [0.43, 0.97], [0.43, 1.0], [0.40, 1.0]],
            &[[0.57, 0.97], [0.60, 0.97], [0.60, 1.0], [0.57, 1.0]],
            &[[0.40, 0.97], [0.60, 0.97], [0.60, 1.0], [0.40, 1.0]],
        ],
    ];
    for (mouth, pieces) in mouths.iter().enumerate() {
        for (i, outline) in pieces.iter().enumerate() {
            let span = if i == 2 { [0.28, 0.38] } else { [0.0, 0.34] };
            let stream = format!("bored-straight-frame-{mouth}-{i}");
            masonry(site, bounds, &stream, outline, span, budget, m);
        }
    }
}

/// The portal bored mountain over the footprint `[0,0] [1,0] [1,0.5] [0.25,1] [0,1]`:
/// west and east surface masses either side of the bent passage (height 0.15 enters at
/// `p` 0.44..0.56 on the `q = 0` face, runs north to about `q` 0.45, then bends to leave
/// through the diagonal face around `[0.66, 0.73]`), two domed roof rocks footing at
/// 0.15 over its sections with their bottom caps as the ceiling, and a masonry frame
/// (two jambs and a lintel) inside the box at each mouth. One summit at full height west
/// of the corridor and two lower shoulders (the east surface point at 0.75, the roofs).
pub(super) fn portal(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng("bored-portal-west");
    let surf = surface(
        bounds,
        PORTAL_WEST_POINTS,
        PORTAL_WEST_TRIS,
        1,
        &[],
        &mut rng,
    );
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    let mut rng = site.rng("bored-portal-east");
    let surf = surface(
        bounds,
        PORTAL_EAST_POINTS,
        PORTAL_EAST_TRIS,
        1,
        &[],
        &mut rng,
    );
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    roof_rock(
        site,
        bounds,
        "bored-portal-roof-1",
        &PORTAL_ROOF_1,
        base,
        budget,
        m,
    );
    roof_rock(
        site,
        bounds,
        "bored-portal-roof-2",
        &PORTAL_ROOF_2,
        base,
        budget,
        m,
    );
    let south: [&[[f32; 2]]; 3] = [
        &[[0.41, 0.0], [0.44, 0.0], [0.44, 0.03], [0.41, 0.03]],
        &[[0.56, 0.0], [0.59, 0.0], [0.59, 0.03], [0.56, 0.03]],
        &[[0.41, 0.0], [0.59, 0.0], [0.59, 0.03], [0.41, 0.03]],
    ];
    for (i, outline) in south.iter().enumerate() {
        let span = if i == 2 { [0.15, 0.24] } else { [0.0, 0.20] };
        let stream = format!("bored-portal-frame-south-{i}");
        masonry(site, bounds, &stream, outline, span, budget, m);
    }
    let [diag_jamb_w, diag_jamb_e, diag_lintel] = [
        [[0.575, 0.745], [0.605, 0.755], [0.595, 0.78], [0.565, 0.76]],
        [[0.685, 0.675], [0.715, 0.695], [0.705, 0.72], [0.675, 0.70]],
        [[0.59, 0.73], [0.69, 0.67], [0.71, 0.70], [0.61, 0.76]],
    ];
    for (i, outline) in [&diag_jamb_w, &diag_jamb_e, &diag_lintel]
        .into_iter()
        .enumerate()
    {
        let span = if i == 2 { [0.15, 0.24] } else { [0.0, 0.20] };
        let stream = format!("bored-portal-frame-diag-{i}");
        masonry(site, bounds, &stream, outline, span, budget, m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::crag::Crag;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    /// The closest distance from `p` to the triangle `a b c`.
    fn point_triangle_distance(p: [f32; 3], [a, b, c]: [[f32; 3]; 3]) -> f32 {
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let d1 = ab[0] * ap[0] + ab[1] * ap[1] + ab[2] * ap[2];
        let d2 = ac[0] * ap[0] + ac[1] * ap[1] + ac[2] * ap[2];
        let (u, v) = if d1 <= 0.0 && d2 <= 0.0 {
            (0.0, 0.0)
        } else {
            let bp = [p[0] - b[0], p[1] - b[1], p[2] - b[2]];
            let d3 = ab[0] * bp[0] + ab[1] * bp[1] + ab[2] * bp[2];
            let d4 = ac[0] * bp[0] + ac[1] * bp[1] + ac[2] * bp[2];
            if d3 >= 0.0 && d4 <= d3 {
                (1.0, 0.0)
            } else {
                let cp = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
                let d5 = ab[0] * cp[0] + ab[1] * cp[1] + ab[2] * cp[2];
                let d6 = ac[0] * cp[0] + ac[1] * cp[1] + ac[2] * cp[2];
                if d6 >= 0.0 && d5 <= d6 {
                    (0.0, 1.0)
                } else {
                    let vc = d1 * d4 - d3 * d2;
                    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
                        let v = d1 / (d1 - d3);
                        (v, 0.0)
                    } else {
                        let vb = d5 * d2 - d1 * d6;
                        if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
                            let w = d2 / (d2 - d6);
                            (0.0, w)
                        } else {
                            let va = d3 * d6 - d5 * d4;
                            if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
                                let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
                                (1.0 - w, w)
                            } else {
                                let denom = 1.0 / (va + vb + vc);
                                (vb * denom, vc * denom)
                            }
                        }
                    }
                }
            }
        };
        let closest = [
            a[0] + ab[0] * u + ac[0] * v,
            a[1] + ab[1] * u + ac[1] * v,
            a[2] + ab[2] * u + ac[2] * v,
        ];
        ((p[0] - closest[0]).powi(2) + (p[1] - closest[1]).powi(2) + (p[2] - closest[2]).powi(2))
            .sqrt()
    }

    /// Asserts no triangle of `params`' mesh comes within a millimetre of any sample point
    /// (shares `[p, q, height]` of the box at `size`).
    fn assert_passage_clear(params: &super::super::Params, size: [f32; 3], samples: &[[f32; 3]]) {
        let site = Site {
            size,
            seed: 0,
            budget: 2000,
        };
        let mut m = Model::new();
        Crag::build(params, &site, &mut m);
        let mesh = m.finish_with(size, Crag::FIT);
        let lo = [-size[0] / 2.0, 0.0, -size[2] / 2.0];
        for &[p, q, h] in samples {
            let point = [
                lo[0] + (1.0 - p) * size[0],
                h * size[1],
                lo[2] + q * size[2],
            ];
            for (corners, _) in &mesh.triangles {
                let d = point_triangle_distance(point, *corners);
                assert!(
                    d > 0.001,
                    "triangle crosses the passage at {p}, {q}, {h} (d {d})"
                );
            }
        }
    }

    #[test]
    fn bored_rows_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case(
                "straight-0x0644",
                r#"{ kind = "bored", layout = "straight", stone = "grey" }"#,
            ),
            recipe_case(
                "portal-0x03d5",
                r#"{ kind = "bored", layout = "portal", stone = "grey" }"#,
            ),
            recipe_case(
                "portal-0x03d7",
                r#"{ kind = "bored", layout = "portal", stone = "grey" }"#,
            ),
        ];
        check_recipe::<Crag>(
            &cases,
            &[(16, 0)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn nothing_crosses_the_straight_passage() {
        let mut samples = Vec::new();
        for q in [0.02, 0.25, 0.5, 0.75, 0.98] {
            for p in [0.44, 0.5, 0.56] {
                for h in [0.07, 0.14, 0.21] {
                    samples.push([p, q, h]);
                }
            }
        }
        assert_passage_clear(
            &super::super::Params {
                kind: super::super::Kind::Bored,
                layout: Some(super::super::Layout::Straight),
                stone: super::super::Stone::Grey,
                features: Vec::new(),
            },
            [16.0, 8.0, 16.0],
            &samples,
        );
    }

    #[test]
    fn nothing_crosses_the_portal_passage() {
        let mut samples = Vec::new();
        for q in [0.05, 0.2, 0.35] {
            for p in [0.46, 0.5, 0.54] {
                for h in [0.05, 0.10] {
                    samples.push([p, q, h]);
                }
            }
        }
        for [p, q] in [[0.52, 0.47], [0.56, 0.55], [0.60, 0.63], [0.64, 0.70]] {
            for h in [0.05, 0.10] {
                samples.push([p, q, h]);
            }
        }
        assert_passage_clear(
            &super::super::Params {
                kind: super::super::Kind::Bored,
                layout: Some(super::super::Layout::Portal),
                stone: super::super::Stone::Grey,
                features: Vec::new(),
            },
            [16.0, 4.0, 16.0],
            &samples,
        );
    }
}
