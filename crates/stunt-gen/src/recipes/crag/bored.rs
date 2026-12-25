//! Bored tunnel mountains: one broken rock mass over a clear passage, with a masonry frame
//! at each mouth. The masses beside the passage are surfaces whose walls along the passage
//! are its side walls; a broad roof rock spans from the west mass to the east mass over
//! the passage, footing at the passage height so its flat bottom cap is the passage
//! ceiling, its sides overlapping both side masses with no gap between them.

use super::masonry;
use crate::parts::rock::{Profile, Rock, rock, surface, tones};
use crate::prelude::*;

/// The straight layout's west mass points, chosen by eye: ground points west, passage-edge
/// points at the passage height 0.28 inside, flaring to the frame's outer edge at 0.26 at
/// each mouth so no rock shares the frame's face, and a shoulder at 0.85 inside.
pub(super) const STRAIGHT_WEST_POINTS: &[[f32; 3]] = &[
    [0.0, 0.0, 0.0],
    [0.40, 0.0, 0.26],
    [0.43, 0.5, 0.28],
    [0.40, 1.0, 0.26],
    [0.0, 1.0, 0.0],
    [0.18, 0.48, 0.85],
];

/// The straight layout's west mass triangulation: a fan from the shoulder point.
pub(super) const STRAIGHT_WEST_TRIS: &[[usize; 3]] =
    &[[0, 1, 5], [1, 2, 5], [2, 3, 5], [3, 4, 5], [4, 0, 5]];

/// The straight layout's east mass points, chosen by eye: ground points east,
/// passage-edge points flaring from height 0.28 inside to 0.26 at the frame's outer edge,
/// and a shoulder at 0.90 inside.
pub(super) const STRAIGHT_EAST_POINTS: &[[f32; 3]] = &[
    [0.60, 0.0, 0.26],
    [1.0, 0.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.60, 1.0, 0.26],
    [0.57, 0.5, 0.28],
    [0.82, 0.52, 0.90],
];

/// The straight layout's east mass triangulation: a fan from the shoulder point.
pub(super) const STRAIGHT_EAST_TRIS: &[[usize; 3]] =
    &[[0, 1, 5], [1, 2, 5], [2, 3, 5], [3, 4, 5], [4, 0, 5]];

/// The straight layout's roof rock, chosen by eye: a broad 6-corner pointed rock spanning
/// `p` 0.18..0.82, set back to `q` 0.012..0.988 behind the frames, wide enough to overlap both side masses,
/// footing at the passage height 0.28, summit at full height over the passage near the
/// middle.
pub(super) const STRAIGHT_ROOF: Rock<'_> = Rock {
    outline: &[
        [0.20, 0.012],
        [0.80, 0.012],
        [0.82, 0.5],
        [0.80, 0.988],
        [0.20, 0.988],
        [0.18, 0.5],
    ],
    peak: [0.50, 0.48],
    height: 1.0,
    foot: 0.28,
    crown: 0.0,
    profile: Profile::Pointed,
};

/// The portal layout's west mass points, chosen by eye: ground points west and north,
/// passage-edge points at the passage height 0.15 along the bent corridor, flaring to the
/// frame's outer edge at 0.14 at the `q = 0` mouth, and a shoulder at 0.85 inside west of
/// the corridor.
pub(super) const PORTAL_WEST_POINTS: &[[f32; 3]] = &[
    [0.0, 0.0, 0.0],
    [0.41, 0.0, 0.14],
    [0.44, 0.45, 0.15],
    [0.61, 0.76, 0.15],
    [0.25, 1.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.28, 0.42, 0.85],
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
/// points at height 0.15 along the bent corridor (0.14 at the frame's outer edge at the
/// `q = 0` mouth) and a shoulder at 0.75 inside.
pub(super) const PORTAL_EAST_POINTS: &[[f32; 3]] = &[
    [0.59, 0.0, 0.14],
    [1.0, 0.0, 0.0],
    [1.0, 0.5, 0.0],
    [0.71, 0.70, 0.15],
    [0.56, 0.45, 0.15],
    [0.80, 0.32, 0.75],
];

/// The portal layout's east mass triangulation: a fan from the shoulder point.
pub(super) const PORTAL_EAST_TRIS: &[[usize; 3]] =
    &[[0, 1, 5], [1, 2, 5], [2, 3, 5], [3, 4, 5], [4, 0, 5]];

/// The portal layout's straight-section roof rock, chosen by eye: a broad 4-corner domed
/// rock over the first passage section, spanning `p` 0.30..0.70 so it overlaps both side
/// masses, footing at the passage height 0.15, summit at full height over the passage.
pub(super) const PORTAL_ROOF_1: Rock<'_> = Rock {
    outline: &[[0.30, 0.012], [0.70, 0.012], [0.70, 0.48], [0.30, 0.48]],
    peak: [0.50, 0.30],
    height: 1.0,
    foot: 0.15,
    crown: 0.0,
    profile: Profile::Domed,
};

/// The portal layout's bent-section roof rock, chosen by eye: a broad 4-corner domed rock
/// over the diagonal section, overlapping both side masses, footing at height 0.152,
/// summit at 0.85.
pub(super) const PORTAL_ROOF_2: Rock<'_> = Rock {
    outline: &[[0.36, 0.38], [0.66, 0.38], [0.74, 0.66], [0.56, 0.78]],
    peak: [0.55, 0.55],
    height: 0.85,
    foot: 0.152,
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
/// (`p` 0.43..0.57, height 0.28), their walls along the passage forming its side walls, and
/// one broad pointed roof mass over the passage footing at 0.28 (its bottom cap is the
/// passage ceiling where it spans the passage, buried inside the side masses elsewhere,
/// its sides overlapping both masses so the whole reads as one mountain with no sky
/// between the parts), plus a masonry frame (two jambs and a lintel) inside the box at
/// each mouth on the `q = 0` and `q = 1` faces, with the rock behind it set back so the
/// masses still reach those faces beside it. One summit at full height over the
/// passage near the middle (the roof rock), two lower shoulders joined to it (the surface
/// points at 0.85 and 0.90).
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
            &[[0.40, 0.0], [0.434, 0.0], [0.434, 0.03], [0.40, 0.03]],
            &[[0.566, 0.0], [0.60, 0.0], [0.60, 0.03], [0.566, 0.03]],
            &[[0.40, 0.0], [0.60, 0.0], [0.60, 0.03], [0.40, 0.03]],
        ],
        [
            &[[0.40, 0.97], [0.434, 0.97], [0.434, 1.0], [0.40, 1.0]],
            &[[0.566, 0.97], [0.60, 0.97], [0.60, 1.0], [0.566, 1.0]],
            &[[0.40, 0.97], [0.60, 0.97], [0.60, 1.0], [0.40, 1.0]],
        ],
    ];
    for (mouth, pieces) in mouths.iter().enumerate() {
        for (i, outline) in pieces.iter().enumerate() {
            let span = if i == 2 { [0.275, 0.38] } else { [0.0, 0.275] };
            let stream = format!("bored-straight-frame-{mouth}-{i}");
            masonry(site, bounds, &stream, outline, span, budget, m);
        }
    }
}

/// The portal bored mountain over the footprint `[0,0] [1,0] [1,0.5] [0.25,1] [0,1]`:
/// west and east surface masses either side of the bent passage (height 0.15 enters at
/// `p` 0.44..0.56 on the `q = 0` face, runs north to about `q` 0.45, then bends to leave
/// through the diagonal face around `[0.66, 0.73]`), two broad domed roof masses footing
/// at 0.15 and 0.152 over its sections (their bottom caps are the passage ceiling where they span
/// the passage, buried inside the side masses elsewhere, their sides overlapping both
/// masses so the whole reads as one mountain), and a masonry frame (two jambs and a
/// lintel) inside the box at each mouth. One summit at full height over the passage (the
/// first roof rock) and lower shoulders joined to it (the west surface point at 0.85, the
/// east at 0.75 and the second roof at 0.85).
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
        &[[0.41, 0.0], [0.444, 0.0], [0.444, 0.03], [0.41, 0.03]],
        &[[0.556, 0.0], [0.59, 0.0], [0.59, 0.03], [0.556, 0.03]],
        &[[0.41, 0.0], [0.59, 0.0], [0.59, 0.03], [0.41, 0.03]],
    ];
    for (i, outline) in south.iter().enumerate() {
        let span = if i == 2 { [0.145, 0.24] } else { [0.0, 0.145] };
        let stream = format!("bored-portal-frame-south-{i}");
        masonry(site, bounds, &stream, outline, span, budget, m);
    }
    let [diag_jamb_w, diag_jamb_e, diag_lintel] = [
        [
            [0.579, 0.751],
            [0.609, 0.761],
            [0.599, 0.786],
            [0.569, 0.766],
        ],
        [
            [0.689, 0.681],
            [0.719, 0.701],
            [0.709, 0.726],
            [0.679, 0.706],
        ],
        [
            [0.594, 0.736],
            [0.694, 0.676],
            [0.714, 0.706],
            [0.614, 0.766],
        ],
    ];
    for (i, outline) in [&diag_jamb_w, &diag_jamb_e, &diag_lintel]
        .into_iter()
        .enumerate()
    {
        let span = if i == 2 { [0.145, 0.24] } else { [0.0, 0.145] };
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

    /// Whether the ray from `origin` along +z meets the triangle `a b c` ahead of it.
    fn ray_hits(origin: [f32; 3], [a, b, c]: [[f32; 3]; 3]) -> bool {
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        // Cross product of direction [0, 0, 1] with e2.
        let pvec = [-e2[1], e2[0], 0.0];
        let det = e1[0] * pvec[0] + e1[1] * pvec[1] + e1[2] * pvec[2];
        if det.abs() < 1e-12 {
            return false;
        }
        let tvec = [origin[0] - a[0], origin[1] - a[1], origin[2] - a[2]];
        let u = (tvec[0] * pvec[0] + tvec[1] * pvec[1] + tvec[2] * pvec[2]) / det;
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let qvec = [
            tvec[1] * e1[2] - tvec[2] * e1[1],
            tvec[2] * e1[0] - tvec[0] * e1[2],
            tvec[0] * e1[1] - tvec[1] * e1[0],
        ];
        let v = qvec[2] / det;
        if v < 0.0 || u + v > 1.0 {
            return false;
        }
        let t = (e2[0] * qvec[0] + e2[1] * qvec[1] + e2[2] * qvec[2]) / det;
        t > 0.0
    }

    /// Asserts a ray along `q` from just outside the `q = 0` face at every sampled
    /// `[p, height]` point hits some triangle of `params`' mesh: the mountain covers the
    /// passage from the front view, with no sky between its parts.
    fn assert_mountain_covers(params: &super::super::Params, size: [f32; 3], samples: &[[f32; 2]]) {
        let site = Site {
            size,
            seed: 0,
            budget: 2000,
        };
        let mut m = Model::new();
        Crag::build(params, &site, &mut m);
        let mesh = m.finish_with(size, Crag::FIT);
        for &[p, h] in samples {
            let origin = [
                -size[0] / 2.0 + (1.0 - p) * size[0],
                h * size[1],
                -size[2] / 2.0 - 0.01,
            ];
            assert!(
                mesh.triangles
                    .iter()
                    .any(|(corners, _)| ray_hits(origin, *corners)),
                "sky at p {p}, height {h} on the q = 0 face"
            );
        }
    }

    #[test]
    fn the_straight_mountain_covers_its_passage_from_the_front() {
        let mut samples = Vec::new();
        for p in [0.44, 0.47, 0.50, 0.53, 0.56] {
            for h in [0.30, 0.36, 0.42, 0.48] {
                samples.push([p, h]);
            }
        }
        assert_mountain_covers(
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
    fn the_portal_mountain_covers_its_passage_from_the_front() {
        let mut samples = Vec::new();
        for p in [0.44, 0.47, 0.50, 0.53, 0.56] {
            for h in [0.18, 0.24, 0.30, 0.36, 0.42, 0.48] {
                samples.push([p, h]);
            }
        }
        assert_mountain_covers(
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
