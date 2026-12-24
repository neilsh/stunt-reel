//! Generators for the distinct hills of issues #2328, #2329 and #2407: peaks, wedges, mesas,
//! flat patches, canyon rocks and bored fields, each a table of pieces laid out as the prop
//! sheet's top view shows the original (`u` across, `v` down), with heights as its side and front
//! views show them. The `:z` and `:t` suffixes of [`super::scenery_ship`] orient them.

use super::geometry::hexahedron;
use super::scenery_misc::fill_plan;
use super::scenery_ship::{orient, outward, prism, suffixes};
use super::{OpenModelMesh, Paint};

/// One part of a hill, in the sheet's plan coordinates `[u, v]` of the unit box.
enum Piece {
    /// A prism over a star-shaped polygon from `low` to `high`, its top scaled by the last value
    /// about the polygon's centre (1 for upright sides).
    Slab(&'static [[f32; 2]], f32, f32, f32, Paint),
    /// A star-shaped polygon of `[u, v, height]` corners, upright sides from its lowest corner's
    /// height to each corner's, and a roof fanned up to the apex `[u, v, height]`.
    Peak(&'static [[f32; 3]], [f32; 3], Paint),
    /// A height field over the grid lines `us` by `vs`, `heights[j][i]` over `(us[i], vs[j])`,
    /// bored along `v` between `us[i0]` and `us[i1]` (grid lines) up to `top`.
    Bored(
        &'static [f32],
        &'static [f32],
        &'static [&'static [f32]],
        Bore,
        Paint,
    ),
}

use Piece::{Bored, Peak, Slab};

/// A bore along `v` through a [`Piece::Bored`] field: its sides as grid-line indices into `us`
/// and its roof's height; `Bore(0, 0, 0.0)` bores nothing.
#[derive(Clone, Copy)]
struct Bore(usize, usize, f32);

/// The mesh of the hill `name` (less its `:z` and `:t` suffixes), or `None` for another name.
///
/// The mesh is stretched to fill the unit square in plan, so the fitting's long-axis test sees a
/// tie whatever the pieces span, then half-turned unless `:z` (the fitting quarter-turns a mesh
/// for a box longer in `z`) or `:t` says otherwise, so the top view shows it as the table lays it
/// out.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let (base, long_z, half) = suffixes(name);
    let (_, pieces) = TABLE.iter().find(|(n, _)| *n == base)?;
    let mut mesh = OpenModelMesh::default();
    for piece in *pieces {
        match *piece {
            Slab(points, low, high, top, paint) => {
                slab(&mut mesh, points, (low, high), top, paint);
            }
            Peak(points, apex, paint) => peak(&mut mesh, points, apex, paint),
            Bored(us, vs, heights, bore, paint) => bored(&mut mesh, us, vs, heights, bore, paint),
        }
    }
    fill_plan(&mut mesh);
    // The fitting's quarter turn of a long-z box lands a `:z` mesh as the sheet shows it.
    orient(&mut mesh, long_z, half == long_z);
    Some(mesh)
}

/// The centre of the plan of `points`.
fn centre<const N: usize>(points: &[[f32; N]]) -> [f32; 2] {
    #[expect(clippy::cast_precision_loss, reason = "a polygon has a few corners")]
    let n = points.len() as f32;
    [
        points.iter().map(|p| p[0]).sum::<f32>() / n,
        points.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

/// Appends a prism over `points` on `low..high`, its top scaled by `top` about their centre.
fn slab(
    mesh: &mut OpenModelMesh,
    points: &[[f32; 2]],
    (low, high): (f32, f32),
    top: f32,
    paint: Paint,
) {
    let [cu, cv] = centre(points);
    prism(
        mesh,
        points,
        |[u, v], end| {
            if end {
                [cu + (u - cu) * top, high, cv + (v - cv) * top]
            } else {
                [u, low, v]
            }
        },
        paint,
    );
}

/// Appends the polygon `points` fanned from its centre at its lowest corner's height, its
/// upright sides up to each corner's height, and its roof fanned up to `apex`.
fn peak(mesh: &mut OpenModelMesh, points: &[[f32; 3]], [au, av, ah]: [f32; 3], paint: Paint) {
    let [cu, cv] = centre(points);
    let base = points.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
    let inside = [
        f32::midpoint(cu, au),
        f32::midpoint(base, ah),
        f32::midpoint(cv, av),
    ];
    let apex = [au, ah, av];
    for (&[pu, pv, ph], &[qu, qv, qh]) in points.iter().zip(points.iter().cycle().skip(1)) {
        let (p0, q0) = ([pu, base, pv], [qu, base, qv]);
        let (p1, q1) = ([pu, ph, pv], [qu, qh, qv]);
        outward(mesh, [[cu, base, cv], p0, q0], inside, paint);
        outward(mesh, [p0, q0, q1], inside, paint);
        outward(mesh, [p0, q1, p1], inside, paint);
        outward(mesh, [p1, q1, apex], inside, paint);
    }
}

/// Appends the height field `heights` over `us` by `vs` as one column per cell from the ground,
/// or from the bore's roof over the bore, as `tunnel_mountain` and `tunnel_hill` in
/// [`super::nature`] build theirs.
fn bored(
    mesh: &mut OpenModelMesh,
    us: &[f32],
    vs: &[f32],
    heights: &[&[f32]],
    Bore(i0, i1, roof): Bore,
    paint: Paint,
) {
    for (vv, rows) in vs.windows(2).zip(heights.windows(2)) {
        let (&[v0, v1], &[near, far]) = (vv, rows) else {
            continue;
        };
        let cells = us.windows(2).zip(near.windows(2)).zip(far.windows(2));
        for (i, ((uu, hn), hf)) in cells.enumerate() {
            let (&[u0, u1], &[h00, h10], &[h01, h11]) = (uu, hn, hf) else {
                continue;
            };
            let low = if (i0..i1).contains(&i) { roof } else { 0.0 };
            hexahedron(
                mesh,
                |hi_u, hi_y, hi_v| {
                    let top = match (hi_u, hi_v) {
                        (false, false) => h00,
                        (true, false) => h10,
                        (false, true) => h01,
                        (true, true) => h11,
                    };
                    [
                        if hi_u { u1 } else { u0 },
                        if hi_y { top } else { low },
                        if hi_v { v1 } else { v0 },
                    ]
                },
                paint,
            );
        }
    }
}

/// Brown mountain rock: the brown ramp's light levels (its dark levels read olive).
const BROWN: Paint = Paint {
    base: 112,
    dim: 11,
    bright: 15,
};

/// Canyon walls: the sand ramp's mid levels.
const TAN: Paint = Paint {
    base: 80,
    dim: 0,
    bright: 8,
};

/// Olive hill slopes and patches: the olive hill ramp.
const OLIVE: Paint = Paint {
    base: 176,
    dim: 3,
    bright: 9,
};

/// A road's grey.
const ROAD: Paint = Paint {
    base: 32,
    dim: 4,
    bright: 10,
};

/// Water beside a rock: the effect colours' navy, which the island palette leaves as it is.
const WATER: Paint = Paint {
    base: 205,
    dim: 0,
    bright: 0,
};

/// The thickness of a flat patch or a ground strip, a share of the box height.
const FLAT: f32 = 0.004;

/// A rectangle's corners.
macro_rules! rect {
    ($u0:expr, $v0:expr, $u1:expr, $v1:expr) => {
        &[[$u0, $v0], [$u1, $v0], [$u1, $v1], [$u0, $v1]]
    };
}

/// The olive wedge beside a road of 0x0446: high against its right edge, falling to a tip on the
/// left, with the road along its foot.
const WEDGE_ROAD: &[Piece] = &[
    Peak(
        &[
            [0.0, 0.5, 0.0],
            [0.75, 0.0, 0.0],
            [1.0, 0.0, 0.3],
            [1.0, 0.8, 1.0],
            [0.5, 0.9, 0.5],
        ],
        [0.82, 0.55, 1.0],
        OLIVE,
    ),
    Slab(
        &[
            [0.0, 0.97],
            [1.0, 0.76],
            [1.0, 0.84],
            [0.2, 1.0],
            [0.0, 1.0],
        ],
        0.0,
        FLAT,
        1.0,
        ROAD,
    ),
];

/// The hills, by generator name.
const TABLE: &[(&str, &[Piece])] = &[
    (
        "hill:crag:brown:flat",
        &[Slab(
            &[
                [0.0, 0.0],
                [0.5, 0.0],
                [0.95, 0.12],
                [1.0, 0.56],
                [0.5, 1.0],
                [0.15, 0.46],
            ],
            0.0,
            1.0,
            0.3,
            BROWN,
        )],
    ),
    ("hill:wedge:olive:road", WEDGE_ROAD),
    (
        "hill:wedge:olive:road:2",
        &[
            Peak(
                &[
                    [0.0, 0.5, 0.0],
                    [0.5, 0.1, 0.5],
                    [1.0, 0.2, 1.0],
                    [1.0, 1.0, 0.3],
                    [0.75, 1.0, 0.0],
                ],
                [0.82, 0.45, 1.0],
                OLIVE,
            ),
            Slab(
                &[
                    [0.0, 0.03],
                    [0.0, 0.0],
                    [0.2, 0.0],
                    [1.0, 0.16],
                    [1.0, 0.24],
                ],
                0.0,
                FLAT,
                1.0,
                ROAD,
            ),
        ],
    ),
    (
        "hill:patch:olive:0",
        &[
            Slab(rect!(0.15, 0.0, 0.55, 0.2), 0.0, FLAT, 1.0, OLIVE),
            Slab(rect!(0.0, 0.2, 0.55, 0.5), 0.0, FLAT, 1.0, OLIVE),
            Slab(
                &[[0.55, 0.17], [1.0, 0.13], [1.0, 0.45], [0.6, 0.35]],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(rect!(0.0, 0.5, 0.5, 0.75), 0.0, FLAT, 1.0, OLIVE),
            Slab(
                &[[0.75, 0.5], [1.0, 0.6], [0.9, 0.68], [0.72, 0.58]],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[[0.1, 0.85], [0.3, 0.75], [0.3, 0.95], [0.15, 1.0]],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[
                    [0.45, 0.75],
                    [0.75, 0.75],
                    [1.0, 0.9],
                    [0.85, 1.0],
                    [0.45, 0.85],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
        ],
    ),
    (
        "hill:patch:olive:1",
        &[
            Slab(
                &[
                    [0.0, 0.0],
                    [0.12, 0.0],
                    [0.35, 0.15],
                    [0.5, 0.08],
                    [1.0, 0.08],
                    [1.0, 0.7],
                    [0.0, 0.7],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[
                    [0.12, 0.7],
                    [0.45, 0.7],
                    [0.55, 0.83],
                    [0.38, 0.93],
                    [0.25, 0.93],
                    [0.12, 0.8],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[
                    [0.75, 0.7],
                    [1.0, 0.7],
                    [1.0, 0.8],
                    [0.75, 1.0],
                    [0.65, 0.93],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
        ],
    ),
    (
        "hill:patch:olive:2",
        &[
            Slab(
                &[
                    [0.0, 0.0],
                    [0.12, 0.0],
                    [0.37, 0.18],
                    [0.55, 0.09],
                    [0.75, 0.09],
                    [1.0, 0.27],
                    [1.0, 0.45],
                    [0.0, 0.45],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(rect!(0.0, 0.45, 0.13, 0.72), 0.0, FLAT, 1.0, OLIVE),
            Slab(
                &[[0.35, 0.45], [1.0, 0.45], [1.0, 0.73], [0.6, 0.73]],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[
                    [0.0, 0.75],
                    [0.13, 0.72],
                    [0.45, 0.85],
                    [0.3, 1.0],
                    [0.12, 0.9],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[[0.62, 0.73], [0.88, 0.73], [1.0, 0.92], [0.65, 1.0]],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
        ],
    ),
    (
        "hill:patch:olive:3",
        &[
            Slab(rect!(0.0, 0.0, 1.0, 0.25), 0.0, FLAT, 1.0, OLIVE),
            Slab(
                &[
                    [0.0, 0.25],
                    [0.12, 0.25],
                    [0.25, 0.5],
                    [0.5, 0.77],
                    [0.25, 1.0],
                    [0.0, 0.72],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[
                    [0.5, 0.25],
                    [1.0, 0.25],
                    [1.0, 0.63],
                    [0.88, 0.8],
                    [0.75, 1.0],
                    [0.63, 0.9],
                    [0.7, 0.55],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
        ],
    ),
    (
        "hill:patch:olive:4",
        &[
            Slab(
                &[[0.0, 0.0], [0.12, 0.0], [0.5, 0.32], [0.5, 0.5], [0.0, 0.5]],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[
                    [0.5, 0.32],
                    [0.6, 0.25],
                    [0.88, 0.38],
                    [1.0, 0.25],
                    [1.0, 0.5],
                    [0.5, 0.5],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[
                    [0.12, 0.5],
                    [0.38, 0.5],
                    [0.45, 0.8],
                    [0.38, 0.88],
                    [0.2, 0.88],
                    [0.12, 0.75],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
            Slab(
                &[
                    [0.5, 0.5],
                    [0.75, 0.5],
                    [1.0, 0.75],
                    [0.75, 1.0],
                    [0.62, 0.85],
                    [0.5, 0.62],
                ],
                0.0,
                FLAT,
                1.0,
                OLIVE,
            ),
        ],
    ),
    (
        "hill:canyon:water",
        &[
            Slab(rect!(0.0, 0.0, 1.0, 1.0), 0.0, 0.04, 1.0, TAN),
            Slab(
                &[
                    [0.3, 0.6],
                    [0.5, 0.35],
                    [0.72, 0.5],
                    [0.75, 1.0],
                    [0.25, 1.0],
                ],
                0.04,
                0.06,
                1.0,
                WATER,
            ),
            Slab(
                &[
                    [0.0, 0.15],
                    [0.15, 0.05],
                    [0.5, 0.0],
                    [0.75, 0.05],
                    [1.0, 0.25],
                    [1.0, 0.45],
                    [0.6, 0.3],
                    [0.25, 0.45],
                    [0.0, 0.5],
                ],
                0.0,
                1.0,
                0.85,
                TAN,
            ),
            Slab(
                &[
                    [0.0, 0.5],
                    [0.25, 0.45],
                    [0.28, 0.8],
                    [0.22, 1.0],
                    [0.0, 1.0],
                ],
                0.0,
                0.7,
                0.8,
                TAN,
            ),
            Slab(
                &[
                    [0.65, 0.35],
                    [1.0, 0.45],
                    [1.0, 1.0],
                    [0.78, 1.0],
                    [0.75, 0.6],
                ],
                0.0,
                0.7,
                0.8,
                TAN,
            ),
        ],
    ),
    (
        "prop:slide:water",
        &[
            Bored(
                &[0.0, 1.0],
                &[0.0, 0.3, 0.6, 0.8, 1.0],
                &[
                    &[0.02, 0.02],
                    &[0.2, 0.2],
                    &[0.55, 0.55],
                    &[0.75, 0.75],
                    &[0.02, 0.02],
                ],
                Bore(0, 0, 0.0),
                super::WALL_GREY,
            ),
            Bored(
                &[0.15, 0.85],
                &[0.0, 0.3, 0.6, 0.8, 0.82],
                &[
                    &[0.05, 0.05],
                    &[0.24, 0.24],
                    &[0.59, 0.59],
                    &[0.79, 0.79],
                    &[0.79, 0.79],
                ],
                Bore(0, 0, 0.0),
                WATER,
            ),
            Slab(
                rect!(0.1, 0.84, 0.9, 0.86),
                0.5,
                0.53,
                1.0,
                super::WALL_GREY,
            ),
            Slab(rect!(0.1, 0.9, 0.9, 0.92), 0.3, 0.33, 1.0, super::WALL_GREY),
            Slab(
                rect!(0.1, 0.95, 0.9, 0.97),
                0.12,
                0.15,
                1.0,
                super::WALL_GREY,
            ),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::{Bored, Peak, Slab, TABLE, mesh};

    /// The `(min, max)` corners of `name`'s mesh.
    fn bounds(name: &str) -> ([f32; 3], [f32; 3]) {
        let mesh = mesh(name).expect("a table name has a mesh");
        assert!(!mesh.triangles.is_empty(), "{name} is empty");
        mesh.triangles.iter().flat_map(|(t, _)| t.iter()).fold(
            ([f32::MAX; 3], [f32::MIN; 3]),
            |(lo, hi), c| {
                (
                    [lo[0].min(c[0]), lo[1].min(c[1]), lo[2].min(c[2])],
                    [hi[0].max(c[0]), hi[1].max(c[1]), hi[2].max(c[2])],
                )
            },
        )
    }

    #[test]
    fn every_hill_fills_its_plan_and_keeps_its_heights() {
        for (name, pieces) in TABLE {
            let (lo, hi) = bounds(name);
            for (axis, (l, h)) in [(0, (lo[0], hi[0])), (2, (lo[2], hi[2]))] {
                assert!(
                    l.abs() < 1e-5 && (h - 1.0).abs() < 1e-5,
                    "{name} axis {axis}"
                );
            }
            let top = pieces
                .iter()
                .map(|p| match *p {
                    Slab(_, _, high, _, _) => high,
                    Peak(points, apex, _) => points.iter().map(|p| p[2]).fold(apex[2], f32::max),
                    Bored(_, _, heights, _, _) => heights
                        .iter()
                        .flat_map(|r| r.iter())
                        .copied()
                        .fold(0.0, f32::max),
                })
                .fold(0.0f32, f32::max);
            assert!((hi[1] - top).abs() < 1e-5, "{name} keeps its height");
        }
    }

    #[test]
    fn every_hill_is_a_listed_generator() {
        for (name, _) in TABLE {
            assert!(super::super::GENERATORS.contains(name), "{name}");
        }
    }

    #[test]
    fn a_peak_rises_to_its_apex() {
        let mesh = mesh("hill:wedge:olive:road").expect("known");
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .fold([0.0f32; 3], |a, c| if c[1] > a[1] { *c } else { a });
        assert!((top[1] - 1.0).abs() < 1e-6, "{top:?}");
    }
}
