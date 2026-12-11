//! Generators for the distinct hills of issues #2328, #2329 and #2407: peaks, wedges, mesas,
//! flat patches, canyon rocks and bored tunnel hills, each a table of pieces laid out as the prop
//! sheet's top view shows the original (`u` across, `v` down), with heights as its side and front
//! views show them. The `:z` and `:t` suffixes of [`super::scenery_ship`] orient them.

use super::nature::hexahedron;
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

/// Grey-green rock, painted stone grey (Neil, D1): the steel grey ramp's light levels.
const STONE: Paint = Paint {
    base: 32,
    dim: 10,
    bright: 16,
};

/// A pale summit cap: the grey ramp's top.
const CAP: Paint = Paint {
    base: 0,
    dim: 12,
    bright: 15,
};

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

/// A gorge floor's dark brown: the timber ramp's dark end.
const GORGE: Paint = Paint {
    base: 64,
    dim: 0,
    bright: 4,
};

/// Olive hill slopes and patches: the olive hill ramp.
const OLIVE: Paint = Paint {
    base: 176,
    dim: 3,
    bright: 9,
};

/// A grass top on a rock wall: the green ramp's dark levels.
const TURF: Paint = Paint {
    base: 192,
    dim: 0,
    bright: 3,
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

/// A paved pad's mauve: the brick ramp's light end.
const PAD: Paint = Paint {
    base: 144,
    dim: 4,
    bright: 8,
};

/// The thickness of a flat patch or a ground strip, a share of the box height.
const FLAT: f32 = 0.004;

/// A rectangle's corners.
macro_rules! rect {
    ($u0:expr, $v0:expr, $u1:expr, $v1:expr) => {
        &[[$u0, $v0], [$u1, $v0], [$u1, $v1], [$u0, $v1]]
    };
}

/// An octagon about `(u, v)` with radii `ru` and `rv`, its corners at `h`.
macro_rules! octagon {
    ($u:expr, $v:expr, $ru:expr, $rv:expr, $h:expr) => {
        &[
            [$u + $ru, $v + 0.41 * $rv, $h],
            [$u + 0.41 * $ru, $v + $rv, $h],
            [$u - 0.41 * $ru, $v + $rv, $h],
            [$u - $ru, $v + 0.41 * $rv, $h],
            [$u - $ru, $v - 0.41 * $rv, $h],
            [$u - 0.41 * $ru, $v - $rv, $h],
            [$u + 0.41 * $ru, $v - $rv, $h],
            [$u + $ru, $v - 0.41 * $rv, $h],
        ]
    };
}

/// The mesa with a lighthouse of 0x020F and 0x0210: a flat-topped block, a paved pad beside it
/// and a white tower with a red lamp on its top.
const MESA_LIGHTHOUSE: &[Piece] = &[
    Slab(rect!(0.22, 0.0, 1.0, 0.73), 0.0, 0.45, 0.75, BROWN),
    Slab(
        &[
            [0.0, 0.1],
            [0.22, 0.1],
            [0.22, 0.8],
            [0.7, 0.8],
            [0.7, 1.0],
            [0.3, 1.0],
            [0.12, 0.8],
            [0.0, 0.45],
        ],
        0.0,
        FLAT,
        1.0,
        PAD,
    ),
    Slab(
        rect!(0.57, 0.19, 0.63, 0.25),
        0.45,
        0.92,
        0.7,
        super::WALL_WHITE,
    ),
    Slab(
        rect!(0.58, 0.2, 0.62, 0.24),
        0.92,
        1.0,
        0.3,
        super::STEEL_RED,
    ),
];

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
        "hill:crag:stone:0",
        &[
            Peak(
                &[
                    [0.6, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [1.0, 1.0, 0.0],
                    [0.6, 1.0, 0.0],
                ],
                [0.8, 0.5, 1.0],
                STONE,
            ),
            Peak(
                &[[0.15, 0.45, 0.0], [0.65, 0.05, 0.0], [0.65, 0.95, 0.0]],
                [0.6, 0.5, 0.75],
                STONE,
            ),
            Peak(
                &[
                    [0.0, 0.75, 0.0],
                    [0.2, 0.7, 0.0],
                    [0.15, 1.0, 0.0],
                    [0.0, 1.0, 0.0],
                ],
                [0.08, 0.85, 0.25],
                STONE,
            ),
        ],
    ),
    (
        "hill:tunnel:stone:0",
        &[Bored(
            &[0.0, 0.25, 0.5, 0.62, 0.75, 1.0],
            &[0.0, 0.5, 1.0],
            &[
                &[0.3, 0.2, 0.22, 0.22, 0.22, 0.05],
                &[0.7, 0.45, 1.0, 0.75, 0.5, 0.05],
                &[0.4, 0.3, 0.3, 0.25, 0.25, 0.05],
            ],
            Bore(3, 4, 0.13),
            STONE,
        )],
    ),
    (
        "hill:tunnel:stone:1",
        &[Bored(
            &[0.0, 0.25, 0.5, 0.62, 0.75, 1.0],
            &[0.0, 0.5, 1.0],
            &[
                &[0.25, 0.2, 0.2, 0.2, 0.2, 0.05],
                &[0.7, 0.45, 1.0, 0.75, 0.5, 0.05],
                &[0.25, 0.2, 0.2, 0.2, 0.2, 0.05],
            ],
            Bore(3, 4, 0.13),
            STONE,
        )],
    ),
    (
        "hill:tunnel:stone:2",
        &[Bored(
            &[0.0, 0.25, 0.43, 0.5, 0.57, 0.88, 1.0],
            &[0.0, 0.5, 0.8, 1.0],
            &[
                &[0.15, 0.2, 0.35, 0.35, 0.35, 0.15, 0.1],
                &[0.55, 0.35, 0.85, 1.0, 0.85, 0.25, 0.35],
                &[0.3, 0.25, 0.32, 0.32, 0.32, 0.2, 0.2],
                &[0.4, 0.4, 0.5, 0.5, 0.5, 0.3, 0.3],
            ],
            Bore(2, 4, 0.27),
            STONE,
        )],
    ),
    (
        "hill:crag:stone:slope",
        &[Peak(
            &[
                [0.0, 0.0, 0.6],
                [1.0, 0.0, 0.0],
                [0.75, 0.8, 0.0],
                [0.0, 0.55, 0.55],
            ],
            [0.45, 0.35, 1.0],
            STONE,
        )],
    ),
    (
        "hill:crag:stone:wedge",
        &[Peak(
            &[
                [0.0, 0.0, 0.0],
                [0.5, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.75, 0.5, 0.0],
                [0.5, 1.0, 0.0],
                [0.25, 0.5, 0.0],
            ],
            [0.5, 0.02, 1.0],
            STONE,
        )],
    ),
    (
        "hill:crag:stone:water",
        &[
            Peak(
                &[
                    [0.05, 0.0, 0.0],
                    [0.75, 0.15, 0.0],
                    [1.0, 0.4, 0.0],
                    [1.0, 1.0, 0.0],
                    [0.12, 1.0, 0.0],
                ],
                [0.5, 0.5, 1.0],
                STONE,
            ),
            Slab(
                &[[0.0, 0.0], [0.05, 0.0], [0.12, 1.0], [0.0, 1.0]],
                0.0,
                0.03,
                1.0,
                WATER,
            ),
        ],
    ),
    (
        "hill:crag:stone:vee",
        &[
            Peak(
                &[[0.05, 0.0, 0.0], [1.0, 0.0, 0.0], [0.52, 0.95, 0.0]],
                [0.5, 0.35, 1.0],
                STONE,
            ),
            Peak(
                &[[0.4, 0.9, 0.0], [0.5, 0.9, 0.0], [0.45, 1.0, 0.0]],
                [0.45, 0.94, 0.3],
                STONE,
            ),
            Slab(
                &[[0.0, 0.0], [0.05, 0.0], [0.52, 0.95], [0.5, 1.0]],
                0.0,
                0.03,
                1.0,
                WATER,
            ),
            Slab(
                &[[1.0, 0.25], [1.0, 0.33], [0.53, 0.98], [0.5, 0.97]],
                0.0,
                0.03,
                1.0,
                WATER,
            ),
        ],
    ),
    (
        "hill:crag:stone:shards",
        &[
            Peak(
                &[[0.25, 0.5, 0.0], [1.0, 0.0, 0.0], [1.0, 0.88, 0.0]],
                [0.95, 0.45, 1.0],
                STONE,
            ),
            Peak(
                &[
                    [0.0, 0.73, 0.0],
                    [0.35, 0.67, 0.0],
                    [0.22, 1.0, 0.0],
                    [0.0, 1.0, 0.0],
                ],
                [0.15, 0.8, 0.3],
                STONE,
            ),
            Peak(
                &[[0.6, 0.62, 0.0], [0.8, 0.6, 0.0], [0.68, 0.88, 0.0]],
                [0.7, 0.68, 0.35],
                STONE,
            ),
        ],
    ),
    (
        "hill:crag:stone:spikes",
        &[
            Peak(
                &[[0.0, 0.25, 0.0], [0.57, 0.5, 0.0], [0.0, 0.75, 0.0]],
                [0.04, 0.5, 1.0],
                STONE,
            ),
            Peak(
                &[[0.57, 0.12, 0.0], [1.0, 0.0, 0.0], [1.0, 0.5, 0.0]],
                [0.88, 0.17, 0.55],
                STONE,
            ),
            Peak(
                &[[0.5, 0.77, 0.0], [0.75, 0.9, 0.0], [0.58, 1.0, 0.0]],
                [0.6, 0.88, 0.25],
                STONE,
            ),
        ],
    ),
    (
        "hill:crag:stone:jagged",
        &[
            Peak(
                &[
                    [0.0, 0.23, 0.0],
                    [0.66, 0.47, 0.0],
                    [0.5, 1.0, 0.0],
                    [0.13, 0.75, 0.0],
                ],
                [0.2, 0.6, 1.0],
                STONE,
            ),
            Peak(
                &[[0.66, 0.0, 0.0], [1.0, 0.1, 0.0], [0.68, 0.2, 0.0]],
                [0.75, 0.1, 0.25],
                STONE,
            ),
            Peak(
                &[[0.88, 0.6, 0.0], [1.0, 0.5, 0.0], [0.98, 0.7, 0.0]],
                [0.95, 0.6, 0.15],
                STONE,
            ),
        ],
    ),
    (
        "hill:crag:stone:cluster",
        &[
            Peak(
                &[
                    [0.1, 0.5, 0.0],
                    [0.35, 0.0, 0.0],
                    [0.68, 0.0, 0.0],
                    [0.9, 0.3, 0.0],
                    [0.68, 0.5, 0.0],
                    [0.35, 0.9, 0.0],
                ],
                [0.5, 0.35, 1.0],
                STONE,
            ),
            Peak(
                &[
                    [0.35, 0.3, 0.0],
                    [0.65, 0.45, 0.0],
                    [0.5, 1.0, 0.0],
                    [0.2, 0.6, 0.0],
                ],
                [0.45, 0.6, 0.7],
                STONE,
            ),
            Peak(
                &[[0.0, 0.25, 0.0], [0.08, 0.2, 0.0], [0.08, 0.35, 0.0]],
                [0.05, 0.27, 0.2],
                STONE,
            ),
            Peak(
                &[[0.86, 0.03, 0.0], [1.0, 0.0, 0.0], [1.0, 0.28, 0.0]],
                [0.95, 0.1, 0.35],
                STONE,
            ),
        ],
    ),
    (
        "hill:crag:brown:capped",
        &[
            Peak(
                &[
                    [0.07, 0.3, 0.0],
                    [0.22, 0.0, 0.0],
                    [0.84, 0.0, 0.0],
                    [1.0, 0.38, 0.0],
                    [0.95, 0.78, 0.0],
                    [0.22, 1.0, 0.0],
                ],
                [0.45, 0.47, 0.97],
                BROWN,
            ),
            Peak(octagon!(0.45, 0.47, 0.1, 0.1, 0.82), [0.45, 0.47, 1.0], CAP),
        ],
    ),
    (
        "hill:crag:brown:tall",
        &[Slab(
            &[
                [0.0, 0.47],
                [0.25, 0.1],
                [0.8, 0.0],
                [0.95, 0.5],
                [1.0, 1.0],
                [0.12, 0.85],
            ],
            0.0,
            1.0,
            0.12,
            BROWN,
        )],
    ),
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
    (
        "hill:crag:brown:blade",
        &[Peak(
            &[
                [0.0, 0.0, 0.0],
                [0.5, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.75, 0.67, 0.0],
                [0.5, 0.67, 0.0],
                [0.25, 1.0, 0.0],
            ],
            [0.5, 0.3, 1.0],
            BROWN,
        )],
    ),
    (
        "hill:crag:brown:steep",
        &[Peak(
            &[
                [0.0, 1.0, 0.0],
                [0.56, 0.0, 0.0],
                [0.8, 0.36, 0.0],
                [1.0, 1.0, 0.0],
                [0.83, 1.0, 1.0],
                [0.17, 1.0, 1.0],
            ],
            [0.5, 0.92, 1.0],
            BROWN,
        )],
    ),
    (
        "hill:crag:brown:low",
        &[Peak(
            octagon!(0.5, 0.5, 0.5, 0.5, 0.0),
            [0.5, 0.5, 1.0],
            BROWN,
        )],
    ),
    (
        "hill:crag:brown:low:pad",
        &[
            Peak(octagon!(0.5, 0.45, 0.5, 0.45, 0.0), [0.5, 0.45, 1.0], BROWN),
            Slab(rect!(0.12, 0.88, 0.88, 1.0), 0.0, FLAT, 1.0, PAD),
        ],
    ),
    ("hill:mesa:lighthouse", MESA_LIGHTHOUSE),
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
        "hill:wedge:stone:corner",
        &[Peak(
            &[
                [0.0, 0.75, 0.0],
                [0.5, 0.38, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 0.5, 0.5],
                [1.0, 1.0, 1.0],
                [0.5, 0.88, 0.5],
            ],
            [0.5, 0.5, 1.0],
            STONE,
        )],
    ),
    (
        "hill:wedge:stone:strip",
        &[Peak(
            &[
                [0.0, 0.0, 1.0],
                [0.45, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.45, 1.0, 1.0],
                [0.0, 1.0, 1.0],
            ],
            [0.2, 0.5, 1.0],
            STONE,
        )],
    ),
    (
        "hill:wedge:stone:turf",
        &[
            Peak(
                &[
                    [1.0, 0.0, 0.0],
                    [1.0, 0.5, 0.97],
                    [1.0, 1.0, 0.97],
                    [0.0, 1.0, 0.97],
                    [0.0, 0.8, 0.4],
                    [0.25, 0.6, 0.8],
                ],
                [0.62, 0.75, 0.97],
                STONE,
            ),
            Slab(
                &[[0.3, 0.55], [1.0, 0.5], [1.0, 1.0], [0.05, 1.0]],
                0.97,
                1.0,
                1.0,
                TURF,
            ),
        ],
    ),
    (
        "hill:wedge:stone:turf:2",
        &[
            Peak(
                &[
                    [0.0, 0.05, 0.0],
                    [0.92, 0.1, 0.97],
                    [1.0, 0.0, 0.97],
                    [1.0, 1.0, 0.97],
                    [0.36, 1.0, 0.97],
                    [0.11, 0.76, 0.0],
                ],
                [0.75, 0.6, 0.97],
                STONE,
            ),
            Slab(
                &[
                    [0.6, 0.37],
                    [0.92, 0.12],
                    [1.0, 0.02],
                    [1.0, 1.0],
                    [0.38, 1.0],
                ],
                0.97,
                1.0,
                1.0,
                TURF,
            ),
        ],
    ),
    (
        "hill:wedge:stone:ridge",
        &[
            Peak(
                &[
                    [0.0, 0.0, 0.0],
                    [0.5, 0.5, 0.0],
                    [1.0, 0.45, 0.0],
                    [1.0, 1.0, 0.97],
                    [0.0, 1.0, 0.97],
                ],
                [0.5, 0.92, 0.97],
                STONE,
            ),
            Slab(rect!(0.0, 0.92, 1.0, 1.0), 0.97, 1.0, 1.0, TURF),
        ],
    ),
    (
        "hill:wedge:stone:spur",
        &[
            Peak(
                &[
                    [0.55, 0.0, 0.9],
                    [1.0, 1.0, 0.0],
                    [0.3, 1.0, 0.0],
                    [0.3, 0.64, 0.0],
                    [0.0, 0.5, 0.0],
                ],
                [0.6, 0.05, 1.0],
                STONE,
            ),
            Slab(rect!(0.3, 0.75, 0.45, 1.0), 0.0, 0.45, 1.0, PAD),
        ],
    ),
    (
        "hill:wedge:stone:pair",
        &[
            Peak(
                &[[0.25, 1.0, 0.0], [1.0, 0.2, 1.0], [1.0, 1.0, 1.0]],
                [0.97, 0.6, 1.0],
                STONE,
            ),
            Peak(
                &[[0.0, 0.2, 0.0], [0.25, 0.0, 0.25], [0.25, 0.4, 0.25]],
                [0.24, 0.2, 0.25],
                STONE,
            ),
        ],
    ),
    (
        "hill:ridge:brown",
        &[
            Peak(
                &[
                    [0.0, 0.4, 0.0],
                    [0.18, 0.0, 0.0],
                    [0.5, 0.6, 0.0],
                    [0.5, 1.0, 1.0],
                    [0.0, 1.0, 1.0],
                ],
                [0.2, 0.75, 1.0],
                BROWN,
            ),
            Peak(
                &[
                    [0.5, 0.6, 0.0],
                    [0.88, 0.1, 0.0],
                    [1.0, 0.2, 0.0],
                    [1.0, 1.0, 1.0],
                    [0.5, 1.0, 1.0],
                ],
                [0.8, 0.75, 1.0],
                BROWN,
            ),
        ],
    ),
    (
        "hill:ramps:brown",
        &[
            Peak(
                &[
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [1.0, 0.62, 1.0],
                    [0.0, 0.62, 1.0],
                ],
                [0.5, 0.6, 1.0],
                GORGE,
            ),
            Peak(
                &[
                    [0.0, 0.81, 1.0],
                    [1.0, 0.81, 1.0],
                    [1.0, 1.0, 0.0],
                    [0.0, 1.0, 0.0],
                ],
                [0.5, 0.84, 1.0],
                GORGE,
            ),
        ],
    ),
    (
        "hill:ramp:brown",
        &[Peak(
            &[
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 1.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            [0.5, 0.25, 1.0],
            BROWN,
        )],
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
        "hill:canyon:0",
        &[
            Slab(rect!(0.0, 0.0, 1.0, 1.0), 0.0, 0.12, 1.0, GORGE),
            Slab(
                &[[0.0, 0.0], [0.4, 0.0], [0.35, 0.45], [0.12, 0.5]],
                0.0,
                1.0,
                0.8,
                TAN,
            ),
            Slab(
                &[
                    [0.45, 0.05],
                    [1.0, 0.0],
                    [1.0, 0.7],
                    [0.8, 1.0],
                    [0.55, 1.0],
                    [0.48, 0.5],
                ],
                0.0,
                1.0,
                0.8,
                TAN,
            ),
            Slab(
                &[[0.0, 0.55], [0.4, 0.5], [0.45, 1.0], [0.0, 1.0]],
                0.0,
                0.9,
                0.8,
                TAN,
            ),
        ],
    ),
    (
        "hill:canyon:1",
        &[
            Slab(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 0.8], [0.6, 1.0], [0.0, 1.0]],
                0.0,
                0.12,
                1.0,
                GORGE,
            ),
            Slab(rect!(0.0, 0.0, 0.15, 1.0), 0.0, 1.0, 0.7, TAN),
            Slab(
                &[
                    [0.3, 0.0],
                    [0.42, 0.0],
                    [0.38, 0.5],
                    [0.42, 1.0],
                    [0.28, 1.0],
                    [0.3, 0.5],
                ],
                0.0,
                1.0,
                0.7,
                TAN,
            ),
            Slab(
                &[
                    [0.72, 0.0],
                    [0.85, 0.0],
                    [1.0, 0.75],
                    [0.8, 1.0],
                    [0.68, 1.0],
                    [0.8, 0.6],
                ],
                0.0,
                1.0,
                0.7,
                TAN,
            ),
        ],
    ),
    (
        "hill:canyon:2",
        &[
            Slab(
                &[
                    [0.05, 0.15],
                    [0.25, 0.0],
                    [0.85, 0.0],
                    [1.0, 0.25],
                    [0.65, 0.75],
                    [0.5, 1.0],
                    [0.15, 1.0],
                ],
                0.0,
                0.12,
                1.0,
                GORGE,
            ),
            Slab(
                &[
                    [0.0, 0.2],
                    [0.12, 0.0],
                    [0.2, 0.0],
                    [0.12, 0.45],
                    [0.05, 0.45],
                ],
                0.0,
                1.0,
                0.7,
                TAN,
            ),
            Slab(
                &[
                    [0.55, 0.0],
                    [0.75, 0.0],
                    [1.0, 0.25],
                    [0.65, 0.6],
                    [0.6, 0.6],
                ],
                0.0,
                1.0,
                0.7,
                TAN,
            ),
            Peak(
                &[
                    [0.15, 0.6, 1.0],
                    [0.65, 0.6, 1.0],
                    [0.65, 0.8, 0.5],
                    [0.45, 1.0, 0.0],
                    [0.15, 1.0, 0.0],
                ],
                [0.4, 0.62, 1.0],
                TAN,
            ),
        ],
    ),
    (
        "hill:canyon:3",
        &[
            Slab(
                &[
                    [0.08, 0.05],
                    [0.35, 0.0],
                    [0.85, 0.1],
                    [1.0, 0.45],
                    [0.6, 0.65],
                    [0.1, 0.6],
                ],
                0.0,
                0.35,
                0.85,
                TAN,
            ),
            Slab(rect!(0.0, 0.6, 0.55, 1.0), 0.0, 0.1, 1.0, GORGE),
            Slab(
                &[[0.0, 0.65], [0.15, 0.6], [0.15, 1.0], [0.0, 1.0]],
                0.0,
                1.0,
                0.8,
                TAN,
            ),
            Slab(
                &[[0.4, 0.6], [0.55, 0.65], [0.55, 1.0], [0.4, 1.0]],
                0.0,
                1.0,
                0.8,
                TAN,
            ),
        ],
    ),
    (
        "hill:canyon:4",
        &[
            Slab(
                &[
                    [0.05, 0.1],
                    [1.0, 0.05],
                    [1.0, 0.7],
                    [0.6, 0.75],
                    [0.3, 0.75],
                    [0.0, 0.45],
                ],
                0.0,
                0.12,
                1.0,
                GORGE,
            ),
            Slab(
                &[[0.1, 0.05], [0.9, 0.0], [1.0, 0.1], [0.5, 0.2], [0.12, 0.2]],
                0.0,
                1.0,
                0.8,
                TAN,
            ),
            Slab(
                &[[0.0, 0.25], [0.12, 0.2], [0.15, 0.7], [0.05, 0.5]],
                0.0,
                1.0,
                0.8,
                TAN,
            ),
            Slab(
                &[
                    [0.25, 0.75],
                    [0.6, 0.5],
                    [0.75, 0.5],
                    [0.75, 1.0],
                    [0.35, 1.0],
                    [0.25, 0.85],
                ],
                0.0,
                1.0,
                0.8,
                TAN,
            ),
        ],
    ),
    (
        "hill:canyon:water",
        &[
            Slab(rect!(0.0, 0.0, 1.0, 1.0), 0.0, 0.08, 1.0, GORGE),
            Slab(
                &[
                    [0.3, 0.6],
                    [0.5, 0.35],
                    [0.72, 0.5],
                    [0.75, 1.0],
                    [0.25, 1.0],
                ],
                0.08,
                0.1,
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
        "hill:canyon:bridge",
        &[
            Slab(
                &[
                    [0.05, 0.2],
                    [0.3, 0.0],
                    [0.5, 0.2],
                    [0.55, 0.45],
                    [0.38, 0.6],
                    [0.38, 1.0],
                    [0.12, 0.95],
                    [0.1, 0.6],
                    [0.0, 0.45],
                ],
                0.0,
                0.92,
                0.85,
                TAN,
            ),
            Slab(
                &[
                    [0.15, 0.3],
                    [0.3, 0.15],
                    [0.43, 0.3],
                    [0.35, 0.52],
                    [0.18, 0.55],
                ],
                0.92,
                0.95,
                1.0,
                GORGE,
            ),
            Slab(
                &[
                    [0.7, 0.12],
                    [0.85, 0.05],
                    [1.0, 0.15],
                    [1.0, 0.45],
                    [0.85, 0.55],
                    [0.7, 0.45],
                ],
                0.0,
                0.92,
                0.85,
                TAN,
            ),
            Slab(
                &[[0.77, 0.18], [0.93, 0.2], [0.93, 0.4], [0.8, 0.43]],
                0.92,
                0.95,
                1.0,
                GORGE,
            ),
            Slab(rect!(0.5, 0.28, 0.73, 0.36), 0.8, 0.9, 1.0, PAD),
            Slab(rect!(0.5, 0.28, 0.73, 0.36), 0.9, 1.0, 1.0, TAN),
        ],
    ),
    (
        "hill:canyon:5",
        &[
            Slab(rect!(0.0, 0.0, 1.0, 1.0), 0.0, 0.1, 1.0, GORGE),
            Slab(
                &[
                    [0.0, 0.0],
                    [0.38, 0.0],
                    [0.3, 0.35],
                    [0.15, 0.7],
                    [0.0, 0.7],
                ],
                0.0,
                1.0,
                0.8,
                TAN,
            ),
            Slab(rect!(0.0, 0.75, 0.38, 1.0), 0.0, 0.7, 0.8, TAN),
            Slab(
                &[
                    [0.6, 0.15],
                    [0.88, 0.5],
                    [0.75, 0.75],
                    [0.88, 1.0],
                    [0.5, 1.0],
                    [0.38, 0.55],
                ],
                0.0,
                1.0,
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
        let mesh = mesh("hill:crag:brown:low").expect("known");
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .fold([0.0f32; 3], |a, c| if c[1] > a[1] { *c } else { a });
        assert!((top[1] - 1.0).abs() < 1e-6, "{top:?}");
    }

    #[test]
    fn every_tunnel_bore_is_open_end_to_end() {
        for (name, pieces) in TABLE.iter().filter(|(n, _)| n.starts_with("hill:tunnel:")) {
            let mesh = mesh(name).expect("known");
            for piece in *pieces {
                let Bored(us, _, _, super::Bore(i0, i1, roof), _) = *piece else {
                    continue;
                };
                // The mesh is half-turned, so the bore's side `u` lands at `x = 1 - u`.
                let (left, right) = (1.0 - us[i1], 1.0 - us[i0]);
                // A face that covers a point of the bore, seen along z, would block it.
                for (x, y) in [(0.25, 0.1), (0.5, 0.5), (0.75, 0.9), (0.5, 0.95)] {
                    let p = [left + (right - left) * x, roof * y];
                    for ([a, b, c], _) in &mesh.triangles {
                        let cross = |u: &[f32; 3], v: &[f32; 3]| {
                            (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0])
                        };
                        let (d0, d1, d2) = (cross(a, b), cross(b, c), cross(c, a));
                        let inside = (d0 > 1e-6 && d1 > 1e-6 && d2 > 1e-6)
                            || (d0 < -1e-6 && d1 < -1e-6 && d2 < -1e-6);
                        assert!(
                            !inside,
                            "{name}: {a:?} {b:?} {c:?} blocks the bore at {p:?}"
                        );
                    }
                }
            }
        }
    }
}
