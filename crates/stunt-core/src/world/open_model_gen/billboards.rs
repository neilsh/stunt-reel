//! Generators for the billboard rows of issue #2339: `billboard:<face>:<legs>:<count>[:<glyph>-<colour>]`
//! boards in colour, `blade:<body>:<trim>[:wedge]` vertical blade signs, `prop:pavilion` (a striped
//! parasol over a tent), and a table of `prop:` one-offs (call box, signpost, bar sign, hung signs,
//! the Rx cut-out, the braced TOXIC board, the upright satellite and the drive-in). Colours and layouts are read by eye
//! from pictures of the game shapes; no geometry is taken from them.

use super::marker::NAVY;
use super::scenery::{BLUE, SAGE};
use super::scenery_misc::{ORANGE, Part, table_mesh};
use super::scenery_ship::orient;
use super::{
    CREAM, GRASS, HANGAR_OLIVE, OpenModelMesh, Paint, ROOF_DARK, ROOF_RED, STEEL_RED, WALL_BRICK,
    WALL_GREY, WALL_TAN, WALL_WHITE, cuboid, prism, tri,
};

/// Sign-post wood: the same dark brown as the lean-to's posts (#2290) and the road-sign posts.
const WOOD: Paint = Paint {
    base: 112,
    dim: 0,
    bright: 4,
};

/// A dark brown board or sign head: the brick ramp's dark levels.
const BROWN: Paint = Paint {
    base: 144,
    dim: 0,
    bright: 3,
};

/// The effect ramp's yellow at 203, which the island recolour leaves alone.
const GOLD: Paint = Paint {
    base: 203,
    dim: 0,
    bright: 0,
};

/// The pavilion's dusty pink gores: the brick ramp's light end.
const ROSE: Paint = Paint {
    base: 144,
    dim: 4,
    bright: 8,
};

/// The pavilion's pale grey-green walls and gores: the road-sign boards' grey-green ramp.
const PALE_GREEN: Paint = Paint {
    base: 160,
    dim: 4,
    bright: 10,
};

/// The drive-in's dark brown lot: the brick ramp's darkest levels.
const LOT: Paint = Paint {
    base: 144,
    dim: 0,
    bright: 1,
};

/// The drive-in's pale blue screen: the sky ramp's lighter levels.
const SCREEN: Paint = Paint {
    base: 224,
    dim: 5,
    bright: 9,
};

/// The TOXIC board's pale skull and bones: the sand ramp's light levels.
const SAND: Paint = Paint {
    base: 64,
    dim: 20,
    bright: 30,
};

/// The colour names of the `billboard:` and `blade:` families.
const COLOURS: &[(&str, Paint)] = &[
    ("red", STEEL_RED),
    ("maroon", ROOF_RED),
    ("brown", BROWN),
    ("wood", WOOD),
    ("green", GRASS),
    ("olive", HANGAR_OLIVE),
    ("sage", SAGE),
    ("grey", WALL_GREY),
    ("dark", ROOF_DARK),
    ("blue", BLUE),
    ("navy", NAVY),
    ("orange", ORANGE),
    ("tan", WALL_TAN),
    ("gold", GOLD),
    ("cream", CREAM),
    ("white", WALL_WHITE),
];

/// The paint named `name`, or `None` for an unknown name.
fn colour(name: &str) -> Option<Paint> {
    COLOURS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, paint)| paint)
}

/// The board glyphs, each as rectangles `[x0, y0, x1, y1]` on the board face (`0..1` each way).
const GLYPHS: &[(&str, &[[f32; 4]])] = &[
    // Two lines of coarse lettering.
    (
        "lines",
        &[
            [0.1, 0.58, 0.2, 0.82],
            [0.26, 0.58, 0.36, 0.82],
            [0.42, 0.58, 0.52, 0.82],
            [0.6, 0.58, 0.9, 0.82],
            [0.3, 0.18, 0.42, 0.42],
            [0.48, 0.18, 0.6, 0.42],
            [0.66, 0.18, 0.78, 0.42],
        ],
    ),
    // An aeroplane seen from below: fuselage, wings and tailplane.
    (
        "plane",
        &[
            [0.66, 0.45, 0.92, 0.55],
            [0.74, 0.2, 0.8, 0.8],
            [0.66, 0.35, 0.69, 0.65],
        ],
    ),
];

/// The board's glyph slab, a little thicker than the board.
const GLYPH_Z: (f32, f32) = (0.43, 0.57);

/// The mesh for a billboard, blade sign, the pavilion or a one-off sign, or `None` for another
/// name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    if let Some(rest) = name.strip_prefix("billboard:") {
        return billboard(rest);
    }
    if let Some(rest) = name.strip_prefix("blade:") {
        return blade(rest);
    }
    if name == "prop:pavilion" {
        return Some(pavilion());
    }
    let mut mesh = table_mesh(TABLE, name)?;
    orient(&mut mesh, false, true);
    Some(mesh)
}

/// The billboard `<face>:<legs>:<count>[:<glyph>-<colour>]`: a board in `face` over `count`
/// legs in `legs` on a dark foot plate. Three legs carry a shallow board high up, as the plain
/// `billboard` does; two legs at the ends carry a deep road-side board. `None` for an unknown
/// colour, count or glyph.
fn billboard(rest: &str) -> Option<OpenModelMesh> {
    let mut parts = rest.split(':');
    let face = colour(parts.next()?)?;
    let legs = colour(parts.next()?)?;
    let (bottom, xs): (f32, &[f32]) = match parts.next()? {
        "2" => (0.4, &[0.08, 0.92]),
        "3" => (0.7, &[0.2, 0.5, 0.8]),
        _ => return None,
    };
    let glyph = match parts.next() {
        Some(spec) => {
            let (glyph, paint) = spec.split_once('-')?;
            let rects = GLYPHS.iter().find(|(known, _)| *known == glyph)?.1;
            Some((rects, colour(paint)?))
        }
        None => None,
    };
    if parts.next().is_some() {
        return None;
    }
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, bottom, 0.45], [1.0, 1.0, 0.55], face);
    cuboid(
        &mut mesh,
        [0.0, bottom - 0.02, 0.44],
        [1.0, bottom, 0.56],
        legs,
    );
    for &x in xs {
        cuboid(
            &mut mesh,
            [x - 0.03, 0.0, 0.47],
            [x + 0.03, bottom - 0.02, 0.53],
            legs,
        );
    }
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.01, 1.0], ROOF_DARK);
    if let Some((rects, paint)) = glyph {
        let span = 1.0 - bottom;
        for &[x0, y0, x1, y1] in rects {
            cuboid(
                &mut mesh,
                [x0, bottom + y0 * span, GLYPH_Z.0],
                [x1, bottom + y1 * span, GLYPH_Z.1],
                paint,
            );
        }
    }
    Some(mesh)
}

/// The blade sign `<body>:<trim>[:wedge]`: a tall narrow board in `body` on a short dark post,
/// with a column of letter tiles in `trim` down both faces and a diamond fin in `trim` behind it;
/// `wedge` instead tapers the board to a point near the ground, on a grass pad, with stepped fins
/// in `trim` down both sides and `trim` letter tiles. `None` for an unknown colour or shape, or a wrong count.
fn blade(rest: &str) -> Option<OpenModelMesh> {
    let mut parts = rest.split(':');
    let body = colour(parts.next()?)?;
    let trim = colour(parts.next()?)?;
    let wedge = match parts.next() {
        None => false,
        Some("wedge") => true,
        Some(_) => return None,
    };
    if parts.next().is_some() {
        return None;
    }
    let mut mesh = OpenModelMesh::default();
    if wedge {
        cuboid(&mut mesh, [0.1, 0.0, 0.2], [0.9, 0.05, 0.8], GRASS);
        for (step, next) in (0..6u8).zip(1..7u8) {
            let (y0, y1) = (
                0.05 + f32::from(step) * 0.158,
                0.05 + f32::from(next) * 0.158,
            );
            let half = 0.06 + f32::from(step) * 0.03;
            cuboid(
                &mut mesh,
                [0.5 - half, y0, 0.4],
                [0.5 + half, y1, 0.6],
                body,
            );
            if step >= 2 {
                let fin = 0.04 + f32::from(step) * 0.05;
                cuboid(
                    &mut mesh,
                    [0.5 - half - fin, y0, 0.47],
                    [0.5 - half, y1, 0.53],
                    trim,
                );
                cuboid(
                    &mut mesh,
                    [0.5 + half, y0, 0.47],
                    [0.5 + half + fin, y1, 0.53],
                    trim,
                );
            }
        }
        for tile in 0..5u8 {
            let y = 0.3 + f32::from(tile) * 0.13;
            cuboid(&mut mesh, [0.44, y, 0.38], [0.56, y + 0.09, 0.62], trim);
        }
        return Some(mesh);
    }
    cuboid(&mut mesh, [0.46, 0.0, 0.46], [0.54, 0.3, 0.54], ROOF_DARK);
    cuboid(&mut mesh, [0.35, 0.3, 0.4], [0.65, 1.0, 0.6], body);
    for tile in 0..4u8 {
        let y = 0.37 + f32::from(tile) * 0.155;
        cuboid(&mut mesh, [0.41, y, 0.38], [0.59, y + 0.12, 0.62], trim);
    }
    for (x0, y0, x1, y1) in [
        (0.0, 0.62, 1.0, 0.7),
        (0.12, 0.54, 0.88, 0.78),
        (0.24, 0.46, 0.76, 0.86),
    ] {
        cuboid(&mut mesh, [x0, y0, 0.47], [x1, y1, 0.53], trim);
    }
    Some(mesh)
}

/// The pavilion (0x3F36): a low pale octagonal tent with a striped roof, under a wide shallow
/// parasol of eight alternating pink and green gores on a pole, with a thin dark spire.
fn pavilion() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    prism(&mut mesh, (0.5, 0.5), 0.34, 0.0, 0.12, SIDES, PALE_GREEN);
    for (door, next) in [(0, 1), (2, 3), (4, 5), (6, 7)] {
        let (a, b) = (ring(door, 0.35, 0.0), ring(next, 0.35, 0.0));
        let (lo, hi) = (
            [a[0] * 0.6 + b[0] * 0.4, a[2] * 0.6 + b[2] * 0.4],
            [a[0] * 0.4 + b[0] * 0.6, a[2] * 0.4 + b[2] * 0.6],
        );
        cuboid(
            &mut mesh,
            [lo[0].min(hi[0]) - 0.015, 0.0, lo[1].min(hi[1]) - 0.015],
            [lo[0].max(hi[0]) + 0.015, 0.09, lo[1].max(hi[1]) + 0.015],
            ROOF_DARK,
        );
    }
    striped_cone(&mut mesh, 0.4, 0.12, 0.32);
    cuboid(&mut mesh, [0.49, 0.3, 0.49], [0.51, 0.74, 0.51], ROOF_DARK);
    striped_cone(
        &mut mesh,
        0.5 / (core::f32::consts::PI / 8.0).cos(),
        0.72,
        0.84,
    );
    cuboid(&mut mesh, [0.485, 0.8, 0.485], [0.515, 1.0, 0.515], NAVY);
    mesh
}

/// The pavilion's octagon sides.
const SIDES: usize = 8;

/// The point of the pavilion's octagon `segment` (faces between corners) at `radius` and `y`.
fn ring(segment: usize, radius: f32, y: f32) -> [f32; 3] {
    #[expect(clippy::cast_precision_loss, reason = "eight segments")]
    let angle = core::f32::consts::TAU * (segment as f32 + 0.5) / SIDES as f32;
    let (sin, cos) = angle.sin_cos();
    [0.5 + radius * cos, y, 0.5 + radius * sin]
}

/// Appends a closed octagonal cone of alternating pink and green gores, from an eave of `radius`
/// at `eave` to an apex at `apex`, centred in the plan.
fn striped_cone(mesh: &mut OpenModelMesh, radius: f32, eave: f32, apex: f32) {
    let (top, centre) = ([0.5, apex, 0.5], [0.5, eave, 0.5]);
    for (segment, next) in (0..SIDES).zip((1..SIDES).chain(core::iter::once(0))) {
        let (b0, b1) = (ring(segment, radius, eave), ring(next, radius, eave));
        let paint = if segment % 2 == 0 { ROSE } else { SAGE };
        tri(mesh, b0, top, b1, paint);
        tri(mesh, centre, b0, b1, paint);
    }
}

/// A slab over the rectangle `u0..u1` by `v0..v1`, from height `lo` to `hi`, in `paint`.
macro_rules! slab {
    ($u0:expr, $v0:expr, $u1:expr, $v1:expr, $lo:expr, $hi:expr, $paint:expr) => {
        Part(
            &[[$u0, $v0], [$u1, $v0], [$u1, $v1], [$u0, $v1]],
            $lo,
            $hi,
            1.0,
            $paint,
        )
    };
}

/// The one-off signs and roadside objects, laid out as the prop sheet's top view shows the
/// original (`u` across, `v` down), with heights as its side and front views show them.
const TABLE: &[(&str, &[Part])] = &[
    (
        // 0x02B9: a call box half-way up a tall post, a blue sign on top, on a tan pad.
        "prop:callbox:post",
        &[
            slab!(0.4, 0.02, 0.6, 0.13, 0.0, 0.86, WOOD),
            slab!(0.0, 0.15, 1.0, 1.0, 0.45, 0.6, WALL_TAN),
            slab!(0.0, 0.01, 1.0, 0.15, 0.84, 1.0, BLUE),
            slab!(0.15, 0.0, 0.85, 0.2, 0.88, 0.96, WALL_WHITE),
        ],
    ),
    (
        // 0x02BA: a brown post with a tan plate half-way up and a round brown head.
        "prop:signpost:round",
        &[
            slab!(0.36, 0.02, 0.64, 0.13, 0.0, 0.84, WOOD),
            slab!(0.0, 0.15, 1.0, 1.0, 0.46, 0.57, WALL_TAN),
            slab!(0.15, 0.0, 0.85, 0.15, 0.8, 0.84, BROWN),
            slab!(0.0, 0.0, 1.0, 0.15, 0.84, 0.96, BROWN),
            slab!(0.15, 0.0, 0.85, 0.15, 0.96, 1.0, BROWN),
        ],
    ),
    (
        // 0x3D06: a dark blade sign lettered BAR in gold down both faces, a cocktail glass on top,
        // on a single grey pole between two low footings.
        "prop:bar-sign",
        &[
            slab!(0.0, 0.38, 0.08, 0.62, 0.0, 0.03, HANGAR_OLIVE),
            slab!(0.92, 0.38, 1.0, 0.62, 0.0, 0.03, HANGAR_OLIVE),
            slab!(0.46, 0.4, 0.54, 0.6, 0.0, 0.4, WALL_GREY),
            slab!(0.35, 0.03, 0.65, 0.97, 0.4, 0.84, ROOF_DARK),
            slab!(0.4, 0.0, 0.6, 1.0, 0.46, 0.55, GOLD),
            slab!(0.4, 0.0, 0.6, 1.0, 0.59, 0.68, GOLD),
            slab!(0.4, 0.0, 0.6, 1.0, 0.72, 0.81, GOLD),
            slab!(0.48, 0.45, 0.52, 0.55, 0.84, 0.9, ROOF_DARK),
            slab!(0.44, 0.4, 0.56, 0.6, 0.9, 0.94, WALL_WHITE),
            slab!(0.4, 0.4, 0.6, 0.6, 0.94, 0.97, WALL_WHITE),
            slab!(0.36, 0.4, 0.64, 0.6, 0.97, 1.0, WALL_WHITE),
        ],
    ),
    (
        // 0x3D12: a blue board in a brown frame, hung from a dark leaning stand's arm.
        "prop:hung-sign:board",
        &[
            slab!(0.4, 0.55, 0.6, 1.0, 0.0, 0.04, ROOF_DARK),
            slab!(0.45, 0.58, 0.55, 0.9, 0.04, 0.25, ROOF_DARK),
            slab!(0.46, 0.58, 0.54, 0.8, 0.25, 0.5, ROOF_DARK),
            slab!(0.47, 0.58, 0.53, 0.7, 0.5, 0.75, ROOF_DARK),
            slab!(0.47, 0.58, 0.53, 0.64, 0.75, 1.0, ROOF_DARK),
            slab!(0.47, 0.05, 0.53, 0.64, 0.96, 1.0, ROOF_DARK),
            slab!(0.7, 0.06, 0.75, 0.1, 0.88, 0.97, WALL_GREY),
            slab!(0.25, 0.06, 0.3, 0.1, 0.88, 0.97, WALL_GREY),
            slab!(0.22, 0.05, 0.78, 0.11, 0.94, 0.99, ROOF_DARK),
            slab!(0.0, 0.05, 1.0, 0.11, 0.4, 0.88, BROWN),
            slab!(0.05, 0.04, 0.95, 0.12, 0.45, 0.83, BLUE),
            slab!(0.12, 0.03, 0.88, 0.13, 0.57, 0.71, ORANGE),
        ],
    ),
    (
        // 0x3D14: an open brown banner frame with blue pennants at its top, on the same stand.
        "prop:hung-sign:banner",
        &[
            slab!(0.4, 0.55, 0.6, 1.0, 0.0, 0.04, ROOF_DARK),
            slab!(0.45, 0.58, 0.55, 0.9, 0.04, 0.25, ROOF_DARK),
            slab!(0.46, 0.58, 0.54, 0.8, 0.25, 0.5, ROOF_DARK),
            slab!(0.47, 0.58, 0.53, 0.7, 0.5, 0.75, ROOF_DARK),
            slab!(0.47, 0.58, 0.53, 0.64, 0.75, 1.0, ROOF_DARK),
            slab!(0.47, 0.05, 0.53, 0.64, 0.96, 1.0, ROOF_DARK),
            slab!(0.25, 0.06, 0.3, 0.1, 0.88, 0.97, WALL_GREY),
            slab!(0.7, 0.06, 0.75, 0.1, 0.88, 0.97, WALL_GREY),
            slab!(0.22, 0.05, 0.78, 0.11, 0.94, 0.99, ROOF_DARK),
            slab!(0.0, 0.05, 1.0, 0.11, 0.82, 0.88, BROWN),
            slab!(0.0, 0.05, 1.0, 0.11, 0.4, 0.46, BROWN),
            slab!(0.95, 0.05, 1.0, 0.11, 0.46, 0.82, BROWN),
            slab!(0.0, 0.05, 0.05, 0.11, 0.46, 0.82, BROWN),
            slab!(0.8, 0.06, 0.95, 0.1, 0.72, 0.82, NAVY),
            slab!(0.84, 0.06, 0.92, 0.1, 0.64, 0.72, NAVY),
            slab!(0.05, 0.06, 0.2, 0.1, 0.72, 0.82, NAVY),
            slab!(0.08, 0.06, 0.16, 0.1, 0.64, 0.72, NAVY),
        ],
    ),
    (
        // 0x3D1A: a pharmacy's tan mortar with a navy Rx and a navy pestle standing out of it.
        "prop:rx",
        &[
            slab!(0.25, 0.1, 0.75, 0.9, 0.0, 0.05, WALL_TAN),
            slab!(0.22, 0.15, 0.78, 0.85, 0.05, 0.08, NAVY),
            slab!(0.3, 0.2, 0.7, 0.8, 0.08, 0.22, WALL_TAN),
            slab!(0.26, 0.2, 0.74, 0.8, 0.22, 0.36, WALL_TAN),
            slab!(0.22, 0.2, 0.78, 0.8, 0.36, 0.48, WALL_TAN),
            slab!(0.18, 0.2, 0.82, 0.8, 0.48, 0.56, WALL_TAN),
            slab!(0.12, 0.15, 0.88, 0.85, 0.56, 0.59, NAVY),
            slab!(0.0, 0.1, 1.0, 0.9, 0.59, 0.67, WALL_TAN),
            // The R: stem, bowl and leg; then the x as two short strokes.
            slab!(0.59, 0.15, 0.64, 0.85, 0.16, 0.5, NAVY),
            slab!(0.5, 0.15, 0.59, 0.85, 0.45, 0.5, NAVY),
            slab!(0.5, 0.15, 0.59, 0.85, 0.33, 0.37, NAVY),
            slab!(0.47, 0.15, 0.52, 0.85, 0.37, 0.47, NAVY),
            slab!(0.49, 0.15, 0.54, 0.85, 0.16, 0.33, NAVY),
            slab!(0.35, 0.15, 0.39, 0.85, 0.16, 0.22, NAVY),
            slab!(0.43, 0.15, 0.47, 0.85, 0.16, 0.22, NAVY),
            slab!(0.39, 0.15, 0.43, 0.85, 0.22, 0.28, NAVY),
            slab!(0.35, 0.15, 0.39, 0.85, 0.28, 0.34, NAVY),
            slab!(0.43, 0.15, 0.47, 0.85, 0.28, 0.34, NAVY),
            // The pestle, stepping up and out of the bowl.
            slab!(0.34, 0.35, 0.44, 0.65, 0.67, 0.75, NAVY),
            slab!(0.28, 0.35, 0.38, 0.65, 0.75, 0.83, NAVY),
            slab!(0.22, 0.35, 0.32, 0.65, 0.83, 0.9, NAVY),
            slab!(0.1, 0.3, 0.28, 0.7, 0.9, 1.0, NAVY),
        ],
    ),
    (
        // 0x3D5A: a brown TOXIC board standing on the ground, a cream skull and crossbones over
        // a pale lettering band, propped by a brace behind.
        "prop:board:toxic",
        &[
            slab!(0.0, 0.03, 1.0, 0.1, 0.04, 1.0, BROWN),
            slab!(0.38, 0.0, 0.62, 0.09, 0.7, 0.9, SAND),
            slab!(0.42, 0.0, 0.58, 0.09, 0.64, 0.7, SAND),
            slab!(0.43, -0.01, 0.48, 0.09, 0.77, 0.83, ROOF_DARK),
            slab!(0.52, -0.01, 0.57, 0.09, 0.77, 0.83, ROOF_DARK),
            slab!(0.26, 0.0, 0.34, 0.09, 0.44, 0.5, SAND),
            slab!(0.34, 0.0, 0.42, 0.09, 0.5, 0.56, SAND),
            slab!(0.58, 0.0, 0.66, 0.09, 0.5, 0.56, SAND),
            slab!(0.66, 0.0, 0.74, 0.09, 0.44, 0.5, SAND),
            slab!(0.58, 0.0, 0.66, 0.09, 0.56, 0.62, SAND),
            slab!(0.66, 0.0, 0.74, 0.09, 0.62, 0.68, SAND),
            slab!(0.34, 0.0, 0.42, 0.09, 0.56, 0.62, SAND),
            slab!(0.26, 0.0, 0.34, 0.09, 0.62, 0.68, SAND),
            slab!(0.12, 0.0, 0.24, 0.09, 0.16, 0.34, ORANGE),
            slab!(0.3, 0.0, 0.42, 0.09, 0.16, 0.34, ORANGE),
            slab!(0.48, 0.0, 0.58, 0.09, 0.16, 0.34, ORANGE),
            slab!(0.64, 0.0, 0.7, 0.09, 0.16, 0.34, ORANGE),
            slab!(0.76, 0.0, 0.88, 0.09, 0.16, 0.34, ORANGE),
            slab!(0.2, 0.1, 0.26, 1.0, 0.0, 0.08, WOOD),
            slab!(0.74, 0.1, 0.8, 1.0, 0.0, 0.08, WOOD),
            slab!(0.2, 0.1, 0.26, 0.7, 0.08, 0.35, WOOD),
            slab!(0.74, 0.1, 0.8, 0.7, 0.08, 0.35, WOOD),
            slab!(0.2, 0.1, 0.26, 0.4, 0.35, 0.68, WOOD),
            slab!(0.74, 0.1, 0.8, 0.4, 0.35, 0.68, WOOD),
            slab!(0.2, 0.1, 0.26, 0.2, 0.68, 0.9, WOOD),
            slab!(0.74, 0.1, 0.8, 0.2, 0.68, 0.9, WOOD),
        ],
    ),
    (
        // 0x3F52: an upright satellite: three octagonal olive pods in a row across a thin dark
        // mast, a dark solar panel above and below them, and a dark dish out of the middle pod.
        "prop:satellite:upright",
        &[
            slab!(0.0, 0.0, 1.0, 1.0, 0.0, 0.002, ROOF_DARK),
            slab!(0.49, 0.49, 0.51, 0.51, 0.002, 1.0, ROOF_DARK),
            slab!(0.0, 0.4, 0.26, 0.6, 0.45, 0.55, HANGAR_OLIVE),
            slab!(0.06, 0.4, 0.2, 0.6, 0.39, 0.61, HANGAR_OLIVE),
            slab!(0.37, 0.4, 0.63, 0.6, 0.45, 0.55, HANGAR_OLIVE),
            slab!(0.43, 0.4, 0.57, 0.6, 0.39, 0.61, HANGAR_OLIVE),
            slab!(0.74, 0.4, 1.0, 0.6, 0.45, 0.55, HANGAR_OLIVE),
            slab!(0.8, 0.4, 0.94, 0.6, 0.39, 0.61, HANGAR_OLIVE),
            slab!(0.3, 0.47, 0.7, 0.53, 0.05, 0.25, ROOF_DARK),
            slab!(0.3, 0.47, 0.7, 0.53, 0.75, 0.95, ROOF_DARK),
            slab!(0.4, 0.6, 0.6, 0.7, 0.4, 0.6, ROOF_DARK),
            slab!(0.44, 0.7, 0.56, 0.8, 0.44, 0.56, ROOF_DARK),
            slab!(0.47, 0.8, 0.53, 0.88, 0.47, 0.53, ROOF_DARK),
        ],
    ),
    (
        // 0x402A: a drive-in cinema: a dark lot with rows of speaker posts, a projection booth,
        // a sand entry strip, and a tall blue screen with two dark heads on a dark base.
        "prop:drive-in",
        &[
            slab!(0.0, 0.0, 1.0, 1.0, 0.0, 0.02, LOT),
            slab!(0.0, 0.0, 1.0, 0.08, 0.0, 0.03, WALL_TAN),
            slab!(0.3, 0.8, 0.98, 0.98, 0.02, 0.3, NAVY),
            slab!(0.3, 0.82, 0.98, 0.86, 0.3, 1.0, SCREEN),
            slab!(0.3, 0.86, 0.98, 0.9, 0.3, 0.75, NAVY),
            slab!(0.7, 0.81, 0.88, 0.91, 0.3, 0.6, ROOF_RED),
            slab!(0.73, 0.81, 0.85, 0.91, 0.6, 0.72, ROOF_RED),
            slab!(0.44, 0.81, 0.62, 0.91, 0.3, 0.56, ROOF_RED),
            slab!(0.47, 0.81, 0.59, 0.91, 0.56, 0.68, ROOF_RED),
            slab!(0.42, 0.42, 0.55, 0.5, 0.02, 0.12, WALL_WHITE),
            slab!(0.87, 0.63, 0.9, 0.65, 0.02, 0.06, WALL_GREY),
            slab!(0.67, 0.63, 0.7, 0.65, 0.02, 0.06, WALL_GREY),
            slab!(0.27, 0.63, 0.3, 0.65, 0.02, 0.06, WALL_GREY),
            slab!(0.07, 0.63, 0.1, 0.65, 0.02, 0.06, WALL_GREY),
            slab!(0.87, 0.33, 0.9, 0.35, 0.02, 0.06, WALL_GREY),
            slab!(0.67, 0.33, 0.7, 0.35, 0.02, 0.06, WALL_GREY),
            slab!(0.27, 0.33, 0.3, 0.35, 0.02, 0.06, WALL_GREY),
            slab!(0.07, 0.33, 0.1, 0.35, 0.02, 0.06, WALL_GREY),
            slab!(0.87, 0.18, 0.9, 0.2, 0.02, 0.06, WALL_GREY),
            slab!(0.47, 0.18, 0.5, 0.2, 0.02, 0.06, WALL_GREY),
            slab!(0.07, 0.18, 0.1, 0.2, 0.02, 0.06, WALL_GREY),
            slab!(0.1, 0.94, 0.15, 0.98, 0.02, 0.08, STEEL_RED),
            slab!(0.45, 0.0, 0.6, 0.08, 0.03, 0.12, WALL_BRICK),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::mesh;
    use crate::world::open_model_gen::{
        GENERATORS, GRASS, HANGAR_OLIVE, OpenModelMesh, Paint, ROOF_DARK, STEEL_RED,
    };

    /// Whether some triangle of `mesh` is shaded on `paint`'s ramp levels.
    fn has(mesh: &OpenModelMesh, paint: Paint) -> bool {
        let shades = paint.base.saturating_add(paint.dim)..=paint.base.saturating_add(paint.bright);
        mesh.triangles
            .iter()
            .any(|(_, index)| shades.contains(index))
    }

    #[test]
    fn a_coloured_billboard_has_its_face_and_leg_paints() {
        let board = mesh("billboard:green:red:2").expect("a coloured billboard");
        assert!(has(&board, GRASS) && has(&board, STEEL_RED));
        let board = mesh("billboard:olive:dark:3:lines-red").expect("a billboard with a glyph");
        assert!(has(&board, HANGAR_OLIVE) && has(&board, ROOF_DARK) && has(&board, STEEL_RED));
    }

    #[test]
    fn a_blade_has_its_body_and_trim_paints() {
        let blade = mesh("blade:red:green").expect("a blade sign");
        assert!(has(&blade, STEEL_RED) && has(&blade, GRASS));
    }

    #[test]
    fn an_unknown_billboard_or_blade_has_no_mesh() {
        for name in [
            "billboard:purple:red:3",
            "billboard:red:red:4",
            "billboard:red",
            "billboard:red:red:3:star-red",
            "billboard:red:red:3:lines-purple",
            "billboard:red:red:3:lines-red:x",
            "blade:red",
            "blade:red:purple",
            "blade:red:red:red",
            "blade:red:red:tall",
            "blade:red:red:wedge:x",
            "prop:nothing",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }

    #[test]
    fn every_one_off_fills_its_plan_and_keeps_its_heights() {
        for (name, parts) in super::TABLE {
            let mesh = mesh(name).expect("a table name has a mesh");
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for c in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
                for a in 0..3 {
                    lo[a] = lo[a].min(c[a]);
                    hi[a] = hi[a].max(c[a]);
                }
            }
            for a in [0, 2] {
                assert!(
                    lo[a].abs() < 1e-5 && (hi[a] - 1.0).abs() < 1e-5,
                    "{name} axis {a}"
                );
            }
            let top = parts.iter().map(|p| p.2).fold(0.0f32, f32::max);
            assert!((hi[1] - top).abs() < 1e-5, "{name} keeps its height");
        }
    }

    #[test]
    fn hung_sign_hangers_touch_a_yard_on_the_bracket_arm() {
        for name in ["prop:hung-sign:board", "prop:hung-sign:banner"] {
            let (_, parts) = super::TABLE
                .iter()
                .find(|(known, _)| *known == name)
                .expect("hung sign table");
            let rect = |p: &super::Part| {
                let [[u0, v0], _, [u1, v1], ..] = p.0 else {
                    panic!("{name}: a slab needs at least three corners");
                };
                (*u0, *v0, *u1, *v1)
            };
            let overlaps = |a: &super::Part, b: &super::Part| {
                let (au0, av0, au1, av1) = rect(a);
                let (bu0, bv0, bu1, bv1) = rect(b);
                au0 < bu1 && bu0 < au1 && av0 < bv1 && bv0 < av1 && a.1 < b.2 && b.1 < a.2
            };
            let hangers: Vec<&super::Part> = parts
                .iter()
                .filter(|p| (p.1 - 0.88).abs() < 1e-6 && p.4 == super::WALL_GREY)
                .collect();
            assert_eq!(hangers.len(), 2, "{name}: hangers");
            // The bracket arm is the tall central slab reaching the hangers' v.
            let arm = parts
                .iter()
                .find(|p| rect(p).1 < 0.1 && (p.2 - 1.0).abs() < 1e-6 && p.4 == ROOF_DARK)
                .expect("bracket arm");
            let yard = parts
                .iter()
                .find(|p| {
                    p.4 == ROOF_DARK && overlaps(p, arm) && hangers.iter().all(|h| overlaps(p, h))
                })
                .unwrap_or_else(|| panic!("{name}: no yard touches arm and both hangers"));
            assert!(
                rect(yard).0 < 0.3 && rect(yard).2 > 0.7,
                "{name}: yard span"
            );
        }
    }

    #[test]
    fn every_one_off_is_a_listed_generator() {
        for name in super::TABLE
            .iter()
            .map(|(name, _)| *name)
            .chain(["prop:pavilion"])
        {
            assert!(GENERATORS.contains(&name), "{name}");
        }
    }
}
