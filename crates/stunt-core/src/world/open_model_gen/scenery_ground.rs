//! Generators for the ground and road one-offs of issues #2149 and #2167: strips, roundabouts,
//! spikes, rock scatters, lawns, road lines, camo patches, hedge walls and a striped plate, each a table of pieces laid out as the top-view sheet
//! shows the original (see [`super::scenery::turn`]).

use super::scenery::{BLUE, LAWN, PERIWINKLE, SAGE, SLAB, line, turn};
use super::{
    HANGAR_OLIVE, OpenModelMesh, Paint, ROOF_DARK, WALL_BRICK, WALL_GREY, WALL_TAN, WALL_WHITE, tri,
};

/// A road's grey.
const ROAD: Paint = Paint {
    base: 32,
    dim: 4,
    bright: 10,
};

/// Olive scrub and hills: the olive ramp's light levels.
const SCRUB: Paint = Paint {
    base: 96,
    dim: 10,
    bright: 20,
};

/// Brown rock: the grey ramp's darker levels.
const ROCK: Paint = Paint {
    base: 32,
    dim: 2,
    bright: 12,
};

/// A water channel: the sky ramp's deep end.
const NAVY: Paint = Paint {
    base: 224,
    dim: 0,
    bright: 2,
};

/// Camo green: the leaf ramp's mid levels.
const CAMO_GREEN: Paint = Paint {
    base: 168,
    dim: 3,
    bright: 8,
};

/// Pale grey sign plate: the grey ramp's light levels.
const PLATE: Paint = Paint {
    base: 32,
    dim: 16,
    bright: 20,
};

/// Sand: the tan ramp.
const SAND: Paint = WALL_TAN;

/// Khaki scrub earth: the olive ramp's bright levels.
const KHAKI: Paint = Paint {
    base: 96,
    dim: 14,
    bright: 24,
};

/// Dark brown earth: the grey ramp's dark end.
const BROWN: Paint = Paint {
    base: 32,
    dim: 0,
    bright: 6,
};

/// Bright olive scrub: the leaf ramp.
const LEAF: Paint = Paint {
    base: 168,
    dim: 6,
    bright: 14,
};

/// Dark green island: the leaf ramp's dark levels.
const DARK_LEAF: Paint = Paint {
    base: 168,
    dim: 1,
    bright: 5,
};

/// Light olive earth: the olive ramp's bright levels.
const OLIVE: Paint = Paint {
    base: 96,
    dim: 12,
    bright: 22,
};

/// One part of a one-off, in the sheet's plan coordinates `[x, z]` of the unit box.
enum Piece {
    /// A star-shaped polygon from `low` to `high`, its top scaled by the last value about its
    /// centre (1 for a prism).
    Slab(&'static [[f32; 2]], f32, f32, f32, Paint),
    /// A thin bar along a polyline, `half` wide each side.
    Line(&'static [[f32; 2]], f32, Paint),
    /// A three-sided spike about a centre: base radius, height, base phase in turns.
    Spike([f32; 2], f32, f32, f32, Paint),
}

use Piece::{Line, Slab, Spike};

/// A rectangle's corners.
macro_rules! rect {
    ($x0:expr, $z0:expr, $x1:expr, $z1:expr) => {
        &[[$x0, $z0], [$x1, $z0], [$x1, $z1], [$x0, $z1]]
    };
}

/// An octagon about `(x, z)` with radii `rx` and `rz`.
macro_rules! octagon {
    ($x:expr, $z:expr, $rx:expr, $rz:expr) => {
        &[
            [$x + $rx, $z + 0.41 * $rz],
            [$x + 0.41 * $rx, $z + $rz],
            [$x - 0.41 * $rx, $z + $rz],
            [$x - $rx, $z + 0.41 * $rz],
            [$x - $rx, $z - 0.41 * $rz],
            [$x - 0.41 * $rx, $z - $rz],
            [$x + 0.41 * $rx, $z - $rz],
            [$x + $rx, $z - 0.41 * $rz],
        ]
    };
}

const H: f32 = SLAB;
const HAIR: f32 = 0.003;

/// A roundabout: a grey ring round an olive island, a road across and a spur to one corner.
macro_rules! roundabout {
    ($half:expr) => {
        &[
            Line(&[[0.0, 0.5], [1.0, 0.5]], $half, ROAD),
            Line(&[[0.55, 0.7], [0.97, 0.98]], $half, ROAD),
            Slab(octagon!(0.45, 0.5, 0.3, 0.48), 0.0, H * 1.5, 1.0, ROAD),
            Slab(octagon!(0.45, 0.5, 0.19, 0.3), 0.0, H * 2.0, 1.0, DARK_LEAF),
        ]
    };
}

/// A water strip: a navy parallelogram.
macro_rules! strip {
    ($($p:expr),*) => {
        &[Slab(&[$($p),*], 0.0, H, 1.0, NAVY)]
    };
}

/// Generator names and their pieces.
const TABLE: &[(&str, &[Piece])] = &[
    (
        "scenery:wall:stepped",
        &[
            Slab(rect!(0.4, 0.0, 0.6, 1.0), 0.1, 0.4, 1.0, HANGAR_OLIVE),
            Slab(rect!(0.4, 0.0, 0.6, 0.5), 0.4, 0.7, 1.0, HANGAR_OLIVE),
        ],
    ),
    (
        "scenery:strip:maroon",
        &[
            Slab(rect!(0.0, 0.0, 0.1, 1.0), 0.0, 1.0, 1.0, HANGAR_OLIVE),
            Slab(rect!(0.1, 0.0, 0.9, 1.0), 0.0, 1.0, 1.0, BROWN),
            Slab(rect!(0.9, 0.0, 1.0, 1.0), 0.0, 1.0, 1.0, HANGAR_OLIVE),
        ],
    ),
    (
        "scenery:wedge:slate",
        &[
            Slab(rect!(0.0, 0.0, 1.0, 0.34), 0.0, 1.0, 1.0, PERIWINKLE),
            Slab(rect!(0.0, 0.34, 1.0, 0.67), 0.0, 0.66, 1.0, PERIWINKLE),
            Slab(rect!(0.0, 0.67, 1.0, 1.0), 0.0, 0.33, 1.0, PERIWINKLE),
        ],
    ),
    (
        "scenery:spikes:0",
        &[
            Spike([0.15, 0.2], 0.12, 1.0, 0.05, SCRUB),
            Spike([0.8, 0.2], 0.15, 0.5, 0.4, SCRUB),
            Spike([0.8, 0.6], 0.12, 1.0, 0.2, SCRUB),
            Spike([0.35, 0.85], 0.14, 0.8, 0.6, SCRUB),
        ],
    ),
    (
        "scenery:spikes:1",
        &[
            Spike([0.3, 0.2], 0.17, 0.6, 0.1, SCRUB),
            Spike([0.7, 0.65], 0.2, 1.0, 0.5, SCRUB),
            Spike([0.17, 0.8], 0.15, 0.55, 0.3, SCRUB),
        ],
    ),
    (
        "scenery:spikes:2",
        &[
            Spike([0.3, 0.25], 0.25, 1.0, 0.0, SCRUB),
            Spike([0.7, 0.8], 0.18, 0.6, 0.45, SCRUB),
            // A pebble keeps the pair a solid's 12 triangles or more.
            Spike([0.9, 0.15], 0.04, 0.15, 0.2, SCRUB),
        ],
    ),
    (
        "scenery:park:pond",
        &[
            Slab(&[[0.0, 0.0], [0.7, 0.68], [0.0, 0.68]], 0.0, H, 1.0, LAWN),
            Slab(
                &[[0.12, 0.3], [0.25, 0.22], [0.35, 0.32], [0.2, 0.42]],
                0.0,
                H * 1.5,
                1.0,
                BLUE,
            ),
            Slab(rect!(0.0, 0.68, 0.7, 1.0), 0.0, H, 1.0, ROAD),
            Slab(rect!(0.8, 0.85, 0.98, 1.0), 0.0, H, 1.0, ROAD),
        ],
    ),
    (
        "scenery:lot:lights",
        &[
            Line(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]],
                0.004,
                WALL_TAN,
            ),
            Slab(rect!(0.05, 0.2, 0.08, 0.27), 0.0, 1.0, 1.0, WALL_WHITE),
            Slab(rect!(0.25, 0.15, 0.28, 0.22), 0.0, 1.0, 1.0, WALL_WHITE),
            Slab(rect!(0.45, 0.1, 0.48, 0.17), 0.0, 1.0, 1.0, WALL_WHITE),
            Slab(rect!(0.55, 0.3, 0.58, 0.37), 0.0, 1.0, 1.0, WALL_WHITE),
            Slab(rect!(0.85, 0.3, 0.88, 0.37), 0.0, 1.0, 1.0, WALL_WHITE),
            Slab(rect!(0.13, 0.55, 0.16, 0.62), 0.0, 1.0, 1.0, WALL_WHITE),
            Slab(rect!(0.38, 0.75, 0.41, 0.82), 0.0, 1.0, 1.0, WALL_WHITE),
            Slab(rect!(0.75, 0.6, 0.78, 0.67), 0.0, 1.0, 1.0, WALL_WHITE),
        ],
    ),
    (
        "scenery:slab:slant",
        &[Slab(
            &[[0.14, 0.0], [0.4, 0.0], [0.88, 1.0], [0.6, 1.0]],
            0.0,
            1.0,
            1.0,
            WALL_GREY,
        )],
    ),
    (
        "scenery:slab:rhomb",
        &[Slab(
            &[[0.0, 0.0], [0.66, 0.0], [1.0, 1.0], [0.34, 1.0]],
            0.0,
            1.0,
            1.0,
            WALL_GREY,
        )],
    ),
    (
        "scenery:slab:railed",
        &[
            Slab(
                &[[0.0, 0.0], [0.65, 0.0], [1.0, 1.0], [0.35, 1.0]],
                0.0,
                0.65,
                1.0,
                SAGE,
            ),
            Line(&[[0.04, 0.02], [0.67, 0.02]], 0.01, ROOF_DARK),
            Line(&[[0.35, 0.98], [0.98, 0.98]], 0.01, ROOF_DARK),
        ],
    ),
    (
        "scenery:hills:crossroads",
        &[
            Slab(rect!(0.02, 0.0, 0.98, 0.45), 0.0, 1.0, 0.3, LEAF),
            Slab(rect!(0.02, 0.55, 0.98, 1.0), 0.0, 1.0, 0.3, LEAF),
            Line(&[[0.5, 0.0], [0.5, 1.0]], 0.02, ROAD),
            Line(&[[0.0, 0.47], [1.0, 0.47]], 0.012, ROAD),
            Line(&[[0.0, 0.53], [1.0, 0.53]], 0.012, ROAD),
        ],
    ),
    (
        "scenery:hills:crossroads:2",
        &[
            Slab(rect!(0.02, 0.0, 0.8, 0.45), 0.0, 1.0, 0.3, LEAF),
            Slab(rect!(0.15, 0.55, 0.95, 1.0), 0.0, 1.0, 0.3, LEAF),
            Line(&[[0.5, 0.0], [0.5, 1.0]], 0.02, ROAD),
            Line(&[[0.0, 0.47], [1.0, 0.47]], 0.012, ROAD),
            Line(&[[0.0, 0.52], [1.0, 0.48]], 0.012, ROAD),
        ],
    ),
    (
        "scenery:roads:sparse",
        &[
            Slab(&[[0.15, 0.25], [0.5, 0.2], [0.5, 0.3]], 0.0, 1.0, 0.2, LAWN),
            Slab(
                &[[0.58, 0.33], [0.7, 0.35], [0.78, 0.7]],
                0.0,
                0.6,
                0.2,
                LAWN,
            ),
            Line(&[[0.0, 0.25], [0.53, 0.2]], HAIR, ROAD),
            Line(&[[0.15, 0.32], [0.45, 0.45], [0.65, 0.7]], HAIR, ROAD),
            Line(&[[0.5, 0.2], [0.5, 0.5]], HAIR, ROAD),
            Line(&[[0.95, 0.4], [0.95, 0.9]], HAIR, ROAD),
        ],
    ),
    (
        "scenery:roads:sparse:2",
        &[
            Slab(
                &[[0.35, 0.25], [0.65, 0.3], [0.6, 0.4]],
                0.0,
                1.0,
                0.2,
                LAWN,
            ),
            Slab(
                &[[0.62, 0.5], [0.75, 0.5], [0.72, 0.85]],
                0.0,
                0.6,
                0.2,
                LAWN,
            ),
            Line(&[[0.2, 0.02], [0.75, 0.02]], HAIR, ROAD),
            Line(&[[0.35, 0.35], [0.5, 0.5], [0.65, 0.85]], HAIR, ROAD),
            Line(&[[0.5, 0.5], [0.78, 0.5], [0.75, 0.98]], HAIR, ROAD),
        ],
    ),
    (
        "scenery:slab:ell",
        &[
            Slab(rect!(0.0, 0.0, 1.0, 0.25), 0.0, 1.0, 1.0, HANGAR_OLIVE),
            Slab(rect!(0.0, 0.25, 0.25, 1.0), 0.0, 1.0, 1.0, HANGAR_OLIVE),
            Slab(
                &[[0.25, 0.25], [0.5, 0.25], [0.25, 0.45]],
                0.0,
                1.0,
                1.0,
                HANGAR_OLIVE,
            ),
        ],
    ),
    (
        "scenery:patches:scrub",
        &[
            Slab(
                &[
                    [0.0, 0.2],
                    [0.2, 0.2],
                    [0.45, 0.42],
                    [0.35, 0.5],
                    [0.15, 0.4],
                    [0.0, 0.4],
                ],
                0.0,
                H,
                1.0,
                SCRUB,
            ),
            Slab(
                &[
                    [0.25, 0.42],
                    [0.35, 0.5],
                    [0.35, 0.85],
                    [0.25, 1.0],
                    [0.15, 0.85],
                    [0.25, 0.7],
                ],
                0.0,
                H,
                1.0,
                SCRUB,
            ),
            Slab(
                &[
                    [0.55, 0.55],
                    [0.65, 0.45],
                    [0.75, 0.45],
                    [0.85, 0.6],
                    [0.98, 0.6],
                    [1.0, 0.7],
                    [0.9, 0.82],
                    [0.6, 0.82],
                    [0.5, 0.72],
                ],
                0.0,
                H,
                1.0,
                SCRUB,
            ),
        ],
    ),
    ("scenery:roundabout", roundabout!(0.035)),
    ("scenery:roundabout:wide", roundabout!(0.05)),
    (
        "scenery:roads:diamond",
        &[
            Line(
                &[
                    [0.46, 0.04],
                    [0.7, 0.43],
                    [0.51, 0.81],
                    [0.22, 0.46],
                    [0.46, 0.04],
                ],
                HAIR,
                ROAD,
            ),
            Line(&[[0.0, 0.24], [0.33, 0.24]], HAIR, ROAD),
            Line(&[[0.6, 0.24], [1.0, 0.24]], HAIR, ROAD),
            Line(&[[0.46, 0.82], [0.52, 0.98]], HAIR, ROAD),
            Line(&[[0.58, 0.75], [0.8, 0.98]], HAIR, ROAD),
        ],
    ),
    (
        "scenery:roads:pair",
        &[
            Line(&[[0.04, 0.02], [0.53, 0.59], [0.99, 0.98]], HAIR, ROAD),
            Line(&[[0.27, 0.02], [0.53, 0.29], [0.99, 0.7]], HAIR, ROAD),
        ],
    ),
    (
        "scenery:roads:bend",
        &[
            Line(&[[0.07, 0.0], [0.5, 0.8], [1.0, 0.85]], 0.08, ROAD),
            Line(&[[0.45, 0.0], [0.62, 0.25], [1.0, 0.4]], 0.08, ROAD),
        ],
    ),
    (
        "scenery:roads:bend:thin",
        &[
            Line(&[[0.04, 0.0], [0.4, 0.6], [1.0, 0.95]], HAIR, ROAD),
            Line(&[[0.45, 0.0], [0.6, 0.25], [1.0, 0.5]], HAIR, ROAD),
        ],
    ),
    (
        "scenery:road:kink",
        &[Line(&[[0.04, 0.02], [0.5, 0.2], [0.99, 0.97]], HAIR, ROAD)],
    ),
    (
        "scenery:road:diagonal",
        &[Line(&[[0.02, 0.02], [0.5, 0.48], [0.98, 0.98]], HAIR, ROAD)],
    ),
    (
        "scenery:lawn:road",
        &[
            Slab(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 0.95], [0.0, 0.1]],
                0.0,
                H,
                1.0,
                LAWN,
            ),
            Line(&[[0.0, 0.12], [1.0, 0.97]], 0.015, ROAD),
            Slab(rect!(0.75, 0.0, 1.0, 0.5), 0.0, 0.6, 1.0, WALL_GREY),
            Slab(rect!(0.1, 0.05, 0.12, 0.09), 0.0, 1.0, 1.0, ROOF_DARK),
            Slab(rect!(0.3, 0.2, 0.32, 0.24), 0.0, 1.0, 1.0, ROOF_DARK),
            Slab(rect!(0.45, 0.1, 0.47, 0.14), 0.0, 1.0, 1.0, ROOF_DARK),
            Slab(rect!(0.6, 0.35, 0.62, 0.39), 0.0, 1.0, 1.0, ROOF_DARK),
        ],
    ),
    (
        "scenery:lawn:lake",
        &[
            Slab(rect!(0.0, 0.0, 1.0, 1.0), 0.0, H, 1.0, LAWN),
            Slab(
                &[[0.13, 0.15], [0.35, 0.05], [0.47, 0.15], [0.15, 0.25]],
                0.0,
                H * 1.5,
                1.0,
                BLUE,
            ),
            Slab(
                &[
                    [0.45, 0.08],
                    [0.75, 0.0],
                    [1.0, 0.25],
                    [0.85, 0.45],
                    [0.62, 0.45],
                    [0.5, 0.3],
                ],
                0.0,
                H * 1.5,
                1.0,
                BLUE,
            ),
            Slab(
                &[
                    [0.62, 0.45],
                    [0.85, 0.45],
                    [0.98, 0.6],
                    [0.75, 0.75],
                    [0.62, 0.6],
                ],
                0.0,
                H * 1.5,
                1.0,
                BLUE,
            ),
        ],
    ),
    (
        "scenery:block:brick",
        &[Slab(rect!(0.0, 0.0, 1.0, 1.0), 0.0, 1.0, 1.0, WALL_BRICK)],
    ),
    (
        "scenery:block:olive",
        &[Slab(rect!(0.0, 0.0, 1.0, 1.0), 0.0, 1.0, 1.0, OLIVE)],
    ),
    (
        "scenery:strip:water:0",
        strip!([0.04, 0.0], [0.3, 0.0], [1.0, 1.0], [0.74, 1.0]),
    ),
    (
        "scenery:strip:water:1",
        strip!([0.73, 0.0], [1.0, 0.0], [0.31, 1.0], [0.04, 1.0]),
    ),
    (
        "scenery:strip:water:2",
        strip!([0.04, 0.0], [0.18, 0.0], [1.0, 1.0], [0.86, 1.0]),
    ),
    (
        "scenery:strip:water:3",
        strip!([0.84, 0.0], [1.0, 0.0], [0.15, 1.0], [0.0, 1.0]),
    ),
    (
        "scenery:strip:water:4",
        strip!(
            [0.0, 0.0],
            [0.05, 0.0],
            [1.0, 0.9],
            [1.0, 1.0],
            [0.95, 1.0],
            [0.0, 0.1]
        ),
    ),
    (
        "scenery:strip:water:5",
        strip!(
            [0.0, 0.9],
            [0.95, 0.0],
            [1.0, 0.0],
            [1.0, 0.1],
            [0.05, 1.0],
            [0.0, 1.0]
        ),
    ),
    (
        "scenery:line:water:0",
        &[Line(&[[0.04, 1.0], [0.96, 0.0]], HAIR, NAVY)],
    ),
    (
        "scenery:line:water:1",
        &[Line(&[[0.0, 0.0], [1.0, 1.0]], HAIR, NAVY)],
    ),
    (
        "scenery:line:water:2",
        &[Line(&[[0.0, 1.0], [1.0, 0.0]], HAIR, NAVY)],
    ),
    (
        "scenery:lines:grid",
        &[
            Line(&[[0.6, 0.13], [0.85, 0.13]], HAIR, ROAD),
            Line(&[[0.18, 0.2], [0.62, 0.2]], HAIR, ROAD),
            Line(&[[0.0, 0.4], [0.92, 0.4]], HAIR, ROAD),
            Line(&[[0.15, 0.58], [0.83, 0.58]], HAIR, ROAD),
            Line(&[[0.15, 0.7], [0.3, 0.7]], HAIR, ROAD),
            Line(&[[0.45, 0.7], [0.92, 0.7]], HAIR, ROAD),
            Line(&[[0.6, 0.0], [0.6, 0.2]], HAIR, ROAD),
            Line(&[[0.27, 0.15], [0.27, 0.7]], HAIR, ROAD),
            Line(&[[0.92, 0.4], [0.92, 0.7]], HAIR, ROAD),
            Line(&[[0.55, 0.6], [0.55, 1.0]], HAIR, ROAD),
        ],
    ),
    (
        "scenery:lines:grid:2",
        &[
            Line(&[[0.2, 0.0], [0.2, 0.95]], HAIR, ROAD),
            Line(&[[0.8, 0.37], [0.8, 0.5]], HAIR, ROAD),
            Line(&[[0.0, 0.5], [1.0, 0.5]], HAIR, ROAD),
            Line(&[[0.2, 0.37], [0.8, 0.37]], HAIR, ROAD),
            Line(&[[0.2, 0.65], [0.65, 0.65]], HAIR, ROAD),
            Line(&[[0.18, 0.2], [0.33, 0.2]], HAIR, ROAD),
            Line(&[[0.48, 0.3], [0.62, 0.3]], HAIR, ROAD),
            Line(&[[0.33, 0.85], [0.48, 0.85]], HAIR, ROAD),
            Line(&[[0.33, 0.97], [0.48, 0.97]], HAIR, ROAD),
        ],
    ),
    (
        "scenery:rail:bands",
        &[
            Slab(rect!(0.04, 0.55, 0.98, 0.62), 0.0, H, 1.0, ROAD),
            Line(&[[0.1, 0.4], [0.85, 0.4]], 0.004, ROOF_DARK),
            Line(&[[0.15, 0.48], [0.6, 0.48]], 0.004, ROOF_DARK),
            Slab(rect!(0.25, 0.7, 0.33, 0.8), 0.0, H, 1.0, ROAD),
            Slab(rect!(0.42, 0.7, 0.8, 0.8), 0.0, H, 1.0, ROAD),
            Slab(rect!(0.28, 0.3, 0.33, 0.38), 0.0, H, 1.0, ROAD),
        ],
    ),
    (
        "scenery:rocks:0",
        &[
            Slab(
                &[
                    [0.27, 0.05],
                    [0.4, 0.0],
                    [0.65, 0.25],
                    [0.82, 0.5],
                    [0.7, 0.6],
                    [0.45, 0.4],
                    [0.27, 0.15],
                ],
                0.0,
                0.6,
                0.8,
                ROCK,
            ),
            Slab(
                &[[0.27, 0.75], [0.37, 0.68], [0.47, 0.8], [0.37, 0.9]],
                0.0,
                0.5,
                0.8,
                ROCK,
            ),
        ],
    ),
    (
        "scenery:rocks:1",
        &[
            Slab(octagon!(0.1, 0.5, 0.07, 0.45), 0.0, 1.0, 0.3, ROCK),
            Slab(octagon!(0.9, 0.5, 0.07, 0.45), 0.0, 0.6, 0.5, ROCK),
        ],
    ),
    (
        "scenery:rocks:2",
        &[
            Slab(rect!(0.45, 0.2, 0.8, 0.35), 0.0, 0.6, 0.8, ROCK),
            Slab(rect!(0.02, 0.7, 0.1, 0.85), 0.0, 1.0, 0.5, ROCK),
        ],
    ),
    (
        "scenery:rocks:3",
        &[
            Slab(
                &[[0.02, 0.25], [0.15, 0.07], [0.45, 0.35], [0.32, 0.5]],
                0.0,
                0.6,
                0.8,
                ROCK,
            ),
            Slab(
                &[
                    [0.62, 0.25],
                    [0.95, 0.25],
                    [0.95, 0.6],
                    [0.8, 0.8],
                    [0.62, 0.75],
                ],
                0.0,
                1.0,
                0.8,
                ROCK,
            ),
            Slab(
                &[[0.13, 0.7], [0.42, 0.68], [0.5, 0.95], [0.22, 0.92]],
                0.0,
                0.4,
                0.8,
                ROCK,
            ),
        ],
    ),
    (
        "scenery:rocks:4",
        &[
            Slab(
                &[[0.18, 0.33], [0.3, 0.28], [0.38, 0.33], [0.3, 0.4]],
                0.0,
                0.3,
                0.8,
                ROCK,
            ),
            Slab(
                &[
                    [0.5, 0.05],
                    [0.78, 0.05],
                    [0.85, 0.2],
                    [0.78, 0.33],
                    [0.5, 0.33],
                ],
                0.0,
                0.6,
                0.8,
                ROCK,
            ),
            Slab(
                &[[0.42, 0.7], [0.65, 0.68], [0.6, 0.95], [0.38, 0.95]],
                0.0,
                1.0,
                0.6,
                ROCK,
            ),
        ],
    ),
    (
        "scenery:camo:sand",
        &[
            Slab(
                rect!(0.4286, 0.0000, 0.5714, 0.0714),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.2143, 0.0714, 0.4286, 0.1429), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.4286, 0.0714, 0.5714, 0.1429),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5714, 0.0714, 0.7857, 0.1429), 0.0, 1.0, 1.0, SAND),
            Slab(rect!(0.1429, 0.1429, 0.3571, 0.2143), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.3571, 0.1429, 0.6429, 0.2143),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.6429, 0.1429, 0.7143, 0.2143), 0.0, 1.0, 1.0, KHAKI),
            Slab(rect!(0.7143, 0.1429, 0.8571, 0.2143), 0.0, 1.0, 1.0, SAND),
            Slab(rect!(0.1429, 0.2143, 0.3571, 0.2857), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.3571, 0.2143, 0.6429, 0.2857),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.6429, 0.2143, 0.7143, 0.2857), 0.0, 1.0, 1.0, KHAKI),
            Slab(rect!(0.7143, 0.2143, 0.8571, 0.2857), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.8571, 0.2143, 1.0000, 0.2857),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.1429, 0.2857, 0.3571, 0.3571), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.3571, 0.2857, 0.6429, 0.3571),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.6429, 0.2857, 0.7143, 0.3571), 0.0, 1.0, 1.0, KHAKI),
            Slab(rect!(0.7143, 0.2857, 0.8571, 0.3571), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.8571, 0.2857, 1.0000, 0.3571),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.0000, 0.3571, 0.2857, 0.4286), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.2857, 0.3571, 0.4286, 0.4286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.4286, 0.3571, 0.5000, 0.4286), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.5000, 0.3571, 0.5714, 0.4286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.5714, 0.3571, 0.6429, 0.4286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.6429, 0.3571, 1.0000, 0.4286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.0000, 0.4286, 0.1429, 0.5000),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.1429, 0.4286, 0.2857, 0.5000), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.2857, 0.4286, 0.4286, 0.5000),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.4286, 0.4286, 0.5000, 0.5000), 0.0, 1.0, 1.0, SAND),
            Slab(rect!(0.5000, 0.4286, 0.6429, 0.5000), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.6429, 0.4286, 0.8571, 0.5000),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.8571, 0.4286, 0.9286, 0.5000), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.0000, 0.5000, 0.1429, 0.5714),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.1429, 0.5000, 0.2857, 0.5714), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.2857, 0.5000, 0.5000, 0.5714),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.5000, 0.6429, 0.5714), 0.0, 1.0, 1.0, SAND),
            Slab(rect!(0.0714, 0.5714, 0.2857, 0.6429), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.2857, 0.5714, 0.5000, 0.6429),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.5714, 0.5714, 0.6429), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.5714, 0.5714, 0.8571, 0.6429),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.6429, 0.5000, 0.7143),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.6429, 0.5714, 0.7143), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.5714, 0.6429, 0.8571, 0.7143),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.7143, 0.5000, 0.7857),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.7143, 0.5714, 0.7857), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.5714, 0.7143, 0.9286, 0.7857),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.7857, 0.5000, 0.8571),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.7857, 0.5714, 0.8571), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.5714, 0.7857, 0.9286, 0.8571),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.8571, 0.3571, 0.9286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.4286, 0.8571, 0.5714, 0.9286), 0.0, 1.0, 1.0, SAND),
            Slab(
                rect!(0.5714, 0.8571, 0.9286, 0.9286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.9286, 0.3571, 1.0000),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
        ],
    ),
    (
        "scenery:camo:khaki",
        &[
            Slab(
                rect!(0.4286, 0.0000, 0.5714, 0.0714),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.2143, 0.0714, 0.4286, 0.1429), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.4286, 0.0714, 0.5714, 0.1429),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5714, 0.0714, 0.7857, 0.1429), 0.0, 1.0, 1.0, KHAKI),
            Slab(rect!(0.1429, 0.1429, 0.3571, 0.2143), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.3571, 0.1429, 0.6429, 0.2143),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.6429, 0.1429, 0.8571, 0.2143), 0.0, 1.0, 1.0, KHAKI),
            Slab(rect!(0.1429, 0.2143, 0.3571, 0.2857), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.3571, 0.2143, 0.6429, 0.2857),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.6429, 0.2143, 0.8571, 0.2857), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.8571, 0.2143, 1.0000, 0.2857),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.1429, 0.2857, 0.3571, 0.3571), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.3571, 0.2857, 0.6429, 0.3571),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.6429, 0.2857, 0.8571, 0.3571), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.8571, 0.2857, 1.0000, 0.3571),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.0000, 0.3571, 0.2857, 0.4286), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.2857, 0.3571, 0.4286, 0.4286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.4286, 0.3571, 0.5000, 0.4286), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.5000, 0.3571, 1.0000, 0.4286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.0000, 0.4286, 0.1429, 0.5000),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.1429, 0.4286, 0.2857, 0.5000), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.2857, 0.4286, 0.4286, 0.5000),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.4286, 0.4286, 0.6429, 0.5000), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.6429, 0.4286, 0.8571, 0.5000),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.8571, 0.4286, 0.9286, 0.5000), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.0000, 0.5000, 0.1429, 0.5714),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.1429, 0.5000, 0.2857, 0.5714), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.2857, 0.5000, 0.5000, 0.5714),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.5000, 0.6429, 0.5714), 0.0, 1.0, 1.0, KHAKI),
            Slab(rect!(0.0714, 0.5714, 0.2857, 0.6429), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.2857, 0.5714, 0.5000, 0.6429),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.5714, 0.5714, 0.6429), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.5714, 0.5714, 0.8571, 0.6429),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.6429, 0.5000, 0.7143),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.6429, 0.5714, 0.7143), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.5714, 0.6429, 0.8571, 0.7143),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.7143, 0.5000, 0.7857),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.7143, 0.5714, 0.7857), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.5714, 0.7143, 0.9286, 0.7857),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.7857, 0.5000, 0.8571),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.5000, 0.7857, 0.5714, 0.8571), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.5714, 0.7857, 0.9286, 0.8571),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.8571, 0.3571, 0.9286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(rect!(0.4286, 0.8571, 0.5714, 0.9286), 0.0, 1.0, 1.0, KHAKI),
            Slab(
                rect!(0.5714, 0.8571, 0.9286, 0.9286),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
            Slab(
                rect!(0.1429, 0.9286, 0.3571, 1.0000),
                0.0,
                1.0,
                1.0,
                CAMO_GREEN,
            ),
        ],
    ),
    (
        "scenery:hedge:tree:0",
        &[
            Slab(
                &[
                    [0.0, 0.0],
                    [0.012, 0.0],
                    [1.0, 0.988],
                    [1.0, 1.0],
                    [0.988, 1.0],
                    [0.0, 0.012],
                ],
                0.0,
                1.0,
                1.0,
                LEAF,
            ),
            Slab(octagon!(0.13, 0.62, 0.08, 0.13), 0.0, 1.0, 0.6, LEAF),
        ],
    ),
    (
        "scenery:hedge:tree:1",
        &[
            Slab(
                &[
                    [0.0, 0.0],
                    [0.012, 0.0],
                    [1.0, 0.988],
                    [1.0, 1.0],
                    [0.988, 1.0],
                    [0.0, 0.012],
                ],
                0.0,
                1.0,
                1.0,
                LEAF,
            ),
            Slab(octagon!(0.88, 0.37, 0.08, 0.13), 0.0, 1.0, 0.6, LEAF),
        ],
    ),
    (
        "scenery:hedge:line",
        &[Slab(
            &[
                [0.0, 0.0],
                [0.008, 0.0],
                [1.0, 0.992],
                [1.0, 1.0],
                [0.992, 1.0],
                [0.0, 0.008],
            ],
            0.0,
            1.0,
            1.0,
            LEAF,
        )],
    ),
    (
        "scenery:plate:striped",
        &[
            Slab(rect!(0.06, 0.0, 1.0, 1.0), 0.0, 0.94, 1.0, PLATE),
            Slab(rect!(0.0, 0.4, 0.19, 0.6), 0.9, 1.0, 1.0, WALL_BRICK),
            Slab(rect!(0.24, 0.4, 0.41, 0.6), 0.94, 1.0, 1.0, WALL_TAN),
            Slab(rect!(0.47, 0.4, 0.66, 0.6), 0.94, 1.0, 1.0, BLUE),
            Slab(rect!(0.70, 0.4, 0.89, 0.6), 0.94, 1.0, 1.0, WALL_TAN),
        ],
    ),
];

/// Names drawn for boxes longer in `z` than in `x`.
///
/// The fitting gives such a box's mesh a quarter turn, so these are built with `x` and `z`
/// swapped, which lands the sheet's layout back where the original has it.
const LONG_Z: &[&str] = &[
    "scenery:wall:stepped",
    "scenery:strip:maroon",
    "scenery:slab:slant",
    "scenery:park:pond",
    "scenery:roads:sparse:2",
    "scenery:strip:water:0",
    "scenery:strip:water:1",
    "scenery:strip:water:2",
    "scenery:strip:water:3",
    "scenery:line:water:0",
    "scenery:rocks:0",
    "scenery:rocks:4",
];

/// The mesh for the ground one-off `name`, or `None` for another name.
///
/// The mesh is stretched to fill the unit square in plan, so the fitting's long-axis test
/// sees a tie whatever the pieces span.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let (_, pieces) = TABLE.iter().find(|(n, _)| *n == name)?;
    let swap = LONG_Z.contains(&name);
    let at = |[x, z]: [f32; 2]| if swap { [1.0 - z, x] } else { [x, z] };
    let mut mesh = OpenModelMesh::default();
    for piece in *pieces {
        match *piece {
            Slab(points, low, high, top, paint) => {
                let points: Vec<[f32; 2]> = points.iter().copied().map(at).collect();
                slab(&mut mesh, &points, (low, high), top, paint);
            }
            Line(points, half, paint) => {
                for pair in points.windows(2) {
                    if let [a, b] = pair {
                        let (a, b) = (at(*a), at(*b));
                        if half > SLAB / 2.0 {
                            // A wide road is a flat band, not a bar as tall as it is wide.
                            let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
                            let length = dx.hypot(dz).max(f32::EPSILON);
                            let [sx, sz] = [-dz / length * half, dx / length * half];
                            let band = [
                                [a[0] + sx, a[1] + sz],
                                [b[0] + sx, b[1] + sz],
                                [b[0] - sx, b[1] - sz],
                                [a[0] - sx, a[1] - sz],
                            ];
                            slab(&mut mesh, &band, (0.0, H), 1.0, paint);
                        } else {
                            line(&mut mesh, a, b, half, paint);
                        }
                    }
                }
            }
            Spike(centre, radius, height, phase, paint) => {
                spike(&mut mesh, at(centre), radius, height, phase, paint);
            }
        }
    }
    fill_plan(&mut mesh);
    Some(mesh)
}

/// Stretches `mesh` in `x` and `z` to span exactly `0..1`.
fn fill_plan(mesh: &mut OpenModelMesh) {
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for &[x, y, z] in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
        lo = [lo[0].min(x), lo[1].min(y), lo[2].min(z)];
        hi = [hi[0].max(x), hi[1].max(y), hi[2].max(z)];
    }
    let fit = |v: f32, l: f32, h: f32| ((v - l) / (h - l).max(f32::EPSILON)).clamp(0.0, 1.0);
    for (corners, _) in &mut mesh.triangles {
        for c in corners.iter_mut() {
            *c = [fit(c[0], lo[0], hi[0]), c[1], fit(c[2], lo[2], hi[2])];
        }
    }
}

/// Appends `a b c` turned, wound away from `inside`.
fn outward(mesh: &mut OpenModelMesh, [a, b, c]: [[f32; 3]; 3], inside: [f32; 3], paint: Paint) {
    let [a, b, c, inside] = [a, b, c, inside].map(turn);
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let away = [
        (a[0] + b[0] + c[0]) / 3.0 - inside[0],
        (a[1] + b[1] + c[1]) / 3.0 - inside[1],
        (a[2] + b[2] + c[2]) / 3.0 - inside[2],
    ];
    if n[0] * away[0] + n[1] * away[1] + n[2] * away[2] >= 0.0 {
        tri(mesh, a, b, c, paint);
    } else {
        tri(mesh, a, c, b, paint);
    }
}

/// Appends a star-shaped prism over `points` on `low..high`, its top scaled by `top` about the
/// polygon's centre.
fn slab(
    mesh: &mut OpenModelMesh,
    points: &[[f32; 2]],
    (low, high): (f32, f32),
    top: f32,
    paint: Paint,
) {
    #[expect(clippy::cast_precision_loss, reason = "a polygon has a few corners")]
    let n = points.len() as f32;
    let cx = points.iter().map(|p| p[0]).sum::<f32>() / n;
    let cz = points.iter().map(|p| p[1]).sum::<f32>() / n;
    let inside = [cx, f32::midpoint(low, high), cz];
    let base = |[x, z]: [f32; 2]| [x, low, z];
    let roof = |[x, z]: [f32; 2]| [cx + (x - cx) * top, high, cz + (z - cz) * top];
    for (&p, &q) in points.iter().zip(points.iter().cycle().skip(1)) {
        outward(mesh, [[cx, low, cz], base(p), base(q)], inside, paint);
        outward(mesh, [[cx, high, cz], roof(p), roof(q)], inside, paint);
        outward(mesh, [base(p), base(q), roof(q)], inside, paint);
        outward(mesh, [base(p), roof(q), roof(p)], inside, paint);
    }
}

/// Appends a three-sided spike about `centre`.
fn spike(
    mesh: &mut OpenModelMesh,
    [x, z]: [f32; 2],
    radius: f32,
    height: f32,
    phase: f32,
    paint: Paint,
) {
    let corner = |k: f32| {
        let angle = core::f32::consts::TAU * (phase + k / 3.0);
        let (sin, cos) = angle.sin_cos();
        [x + radius * cos, 0.0, z + radius * sin]
    };
    let [a, b, c] = [corner(0.0), corner(1.0), corner(2.0)];
    let apex = [x, height, z];
    let inside = [x, height / 4.0, z];
    for face in [[a, b, c], [a, b, apex], [b, c, apex], [c, a, apex]] {
        outward(mesh, face, inside, paint);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_long_z_name_is_in_the_table() {
        for name in super::LONG_Z {
            assert!(super::TABLE.iter().any(|(n, _)| n == name), "{name}");
        }
    }
}
