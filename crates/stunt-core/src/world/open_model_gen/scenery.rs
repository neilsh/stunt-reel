//! Generators for the one-off scenery of issue #2121: plants, canopies, statues, a fountain,
//! a pad, a bridge tower and rail yards, each a clean-room mesh named by its form in a unit box
//! standing on `y = 0`; the flat ones are thin slabs the fitting presses onto the ground.

use super::geometry::hexahedron;
use super::{
    CREAM, GRASS, HANGAR_OLIVE, OpenModelMesh, Paint, ROOF_DARK, ROOF_RED, STEEL_RED, WALL_GREY,
    WALL_TAN, WALL_WHITE, YOLK,
};

/// Deep water and a dark roof: the sky ramp's deep end.
pub(super) const BLUE: Paint = Paint {
    base: 224,
    dim: 0,
    bright: 4,
};

/// A canopy's or a pad's periwinkle: the cold steel ramp's bluish levels.
pub(super) const PERIWINKLE: Paint = Paint {
    base: 144,
    dim: 8,
    bright: 15,
};

/// Weathered sage blocks: the olive hill ramp.
pub(super) const SAGE: Paint = Paint {
    base: 176,
    dim: 4,
    bright: 12,
};

/// `p` turned a half turn about the unit box's vertical axis.
///
/// The bodies below are written as the top-view sheets show the originals, which is a half turn
/// from the generator frame, so every helper turns its corners before it draws.
pub(super) fn turn([x, y, z]: [f32; 3]) -> [f32; 3] {
    [1.0 - x, y, 1.0 - z]
}

/// Appends the box `min..max`, turned.
fn cuboid(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3], paint: Paint) {
    let ([x0, y0, z0], [x1, y1, z1]) = (turn(max), turn(min));
    super::cuboid(mesh, [x0, y0.min(y1), z0], [x1, y0.max(y1), z1], paint);
}

/// Appends [`super::landmark::frustum`] about `(x, z)`, turned.
fn frustum(
    mesh: &mut OpenModelMesh,
    (x, z): (f32, f32),
    radii: (f32, f32),
    heights: (f32, f32),
    sides: usize,
    phase: f32,
    paint: Paint,
) {
    let turned = (1.0 - x, 1.0 - z);
    let phase = phase + core::f32::consts::PI;
    super::landmark::frustum(mesh, turned, radii, heights, sides, phase, paint);
}

/// Appends [`super::geometry::beam`] from `a` to `b`, turned.
fn beam(
    mesh: &mut OpenModelMesh,
    a: [f32; 3],
    b: [f32; 3],
    across: [f32; 3],
    half: f32,
    paint: Paint,
) {
    super::geometry::beam(mesh, turn(a), turn(b), across, half, paint);
}

/// A lawn: the green ramp.
pub(super) const LAWN: Paint = Paint {
    base: 192,
    dim: 3,
    bright: 6,
};

/// A flat piece's slab thickness in the unit box.
pub(super) const SLAB: f32 = 0.02;

/// The mesh for the scenery generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    let m = &mut mesh;
    match name {
        "scenery:canopy:octagon" => canopy(m, 8, core::f32::consts::PI / 8.0),
        "scenery:plant:flat:1" => flat_plant(m, true),
        "scenery:plant:basin" => basin_plant(m),
        "scenery:blocks:scattered" => scattered_blocks(m),
        "scenery:fountain:tiers" => tiered_fountain(m),
        "scenery:complex:2" => complex_2(m),
        "scenery:yard:lines" => yard_lines(m),
        "scenery:pad:cables" => cable_pad(m),
        _ => return None,
    }
    Some(mesh)
}

/// Appends a block over `x0..x1` by `z0..z1` from the ground to `height`.
fn block(
    mesh: &mut OpenModelMesh,
    [x0, z0]: [f32; 2],
    [x1, z1]: [f32; 2],
    height: f32,
    paint: Paint,
) {
    cuboid(mesh, [x0, 0.0, z0], [x1, height, z1], paint);
}

/// Appends a ramp over `x0..x1` by `z0..z1`, its roof rising from `low` at `x0` to `high` at
/// `x1`.
fn ramp(
    mesh: &mut OpenModelMesh,
    [x0, z0]: [f32; 2],
    [x1, z1]: [f32; 2],
    (low, high): (f32, f32),
    paint: Paint,
) {
    hexahedron(
        mesh,
        |i, j, k| {
            let top = if i { high } else { low };
            turn([
                if i { x1 } else { x0 },
                if j { top } else { 0.0 },
                if k { z1 } else { z0 },
            ])
        },
        paint,
    );
}

/// Appends a thin bar on the ground from `a` to `b` in plan, `half` wide each side.
pub(super) fn line(
    mesh: &mut OpenModelMesh,
    [ax, az]: [f32; 2],
    [bx, bz]: [f32; 2],
    half: f32,
    paint: Paint,
) {
    let y = SLAB / 2.0;
    let pull = |v: f32| v.clamp(2.0 * half, 1.0 - 2.0 * half);
    let [ax, az, bx, bz] = [ax, az, bx, bz].map(pull);
    beam(mesh, [ax, y, az], [bx, y, bz], [0.0, 1.0, 0.0], half, paint);
}

/// A pavilion: a floor, `sides` posts and a low `sides`-sided pyramid canopy.
fn canopy(mesh: &mut OpenModelMesh, sides: u8, phase: f32) {
    let r = 0.5 / (core::f32::consts::PI / f32::from(sides)).cos();
    frustum(
        mesh,
        (0.5, 0.5),
        (r, r),
        (0.0, 0.04),
        sides.into(),
        phase,
        WALL_GREY,
    );
    for corner in 0..sides {
        let angle = phase + core::f32::consts::TAU * f32::from(corner) / f32::from(sides);
        let (sin, cos) = angle.sin_cos();
        let (x, z) = (0.5 + 0.4 * r * cos, 0.5 + 0.4 * r * sin);
        cuboid(
            mesh,
            [x - 0.015, 0.04, z - 0.015],
            [x + 0.015, 0.7, z + 0.015],
            WALL_WHITE,
        );
    }
    frustum(
        mesh,
        (0.5, 0.5),
        (r, 0.0),
        (0.7, 1.0),
        sides.into(),
        phase,
        PERIWINKLE,
    );
}

/// A plant drawn flat on the ground: grey yards, a blue roof and antenna masts; `masts` swaps
/// the thin antennas for thicker masts and adds an annex.
fn flat_plant(mesh: &mut OpenModelMesh, masts: bool) {
    let h = SLAB;
    ramp(mesh, [0.0, 0.6], [0.25, 1.0], (h, h), WALL_GREY);
    block(mesh, [0.25, 0.6], [0.6, 1.0], h, BLUE);
    block(mesh, [0.6, 0.5], [1.0, 1.0], h, WALL_GREY);
    block(mesh, [0.75, 0.75], [1.0, 1.0], h * 1.5, WALL_WHITE);
    let (half, paint) = if masts {
        (0.01, WALL_WHITE)
    } else {
        (0.003, ROOF_DARK)
    };
    line(mesh, [0.55, 0.0], [0.8, 0.55], half, paint);
    line(mesh, [0.07, 0.35], [0.2, 0.75], half, paint);
    line(
        mesh,
        [0.83, 0.05],
        [0.98, 0.42],
        half,
        if masts { GRASS } else { paint },
    );
    if masts {
        block(mesh, [0.05, 0.85], [0.15, 0.95], h * 1.5, WALL_WHITE);
    }
}

/// The basin plant: a grey hall with a sloped end beside a blue settling basin crossed by
/// walkways.
fn basin_plant(mesh: &mut OpenModelMesh) {
    ramp(mesh, [0.0, 0.0], [0.15, 1.0], (0.2, 1.0), WALL_GREY);
    block(mesh, [0.15, 0.0], [0.45, 1.0], 1.0, WALL_GREY);
    block(mesh, [0.25, 0.25], [0.38, 0.45], 1.0, WALL_WHITE);
    block(mesh, [0.45, 0.0], [0.5, 1.0], 0.3, CREAM);
    block(mesh, [0.5, 0.0], [1.0, 1.0], 0.05, BLUE);
    for z in [0.12, 0.42, 0.65] {
        block(mesh, [0.5, z], [0.82, z + 0.04], 0.12, CREAM);
    }
}

/// Scattered crimson, sage and white blocks of differing heights.
fn scattered_blocks(mesh: &mut OpenModelMesh) {
    for ([x0, z0], [x1, z1], h, paint) in [
        ([0.0, 0.0], [0.06, 0.15], 0.6, WALL_WHITE),
        ([0.06, 0.0], [0.2, 0.25], 1.0, STEEL_RED),
        ([0.2, 0.0], [0.27, 0.4], 0.8, SAGE),
        ([0.27, 0.15], [0.33, 0.3], 0.4, SAGE),
        ([0.42, 0.0], [0.52, 0.12], 0.5, WALL_WHITE),
        ([0.42, 0.2], [0.5, 0.45], 0.7, STEEL_RED),
        ([0.55, 0.6], [0.62, 0.75], 0.6, SAGE),
        ([0.62, 0.3], [0.7, 0.4], 0.3, WALL_WHITE),
        ([0.75, 0.0], [0.82, 0.22], 0.9, SAGE),
        ([0.82, 0.05], [0.9, 0.18], 0.5, WALL_WHITE),
        ([0.9, 0.0], [1.0, 0.25], 1.0, STEEL_RED),
        ([0.3, 0.7], [0.38, 1.0], 0.5, STEEL_RED),
        ([0.75, 0.8], [0.85, 0.95], 0.4, ROOF_DARK),
    ] {
        block(mesh, [x0, z0], [x1, z1], h, paint);
    }
}

/// The tiered fountain: a wide octagon basin of blue water, a column with two dishes and a gilt
/// finial.
fn tiered_fountain(mesh: &mut OpenModelMesh) {
    let phase = core::f32::consts::PI / 8.0;
    let r = 0.5 / phase.cos();
    frustum(mesh, (0.5, 0.5), (r, r), (0.0, 0.14), 8, phase, WALL_GREY);
    frustum(
        mesh,
        (0.5, 0.5),
        (r * 0.92, r * 0.92),
        (0.14, 0.17),
        8,
        phase,
        BLUE,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.13, 0.13),
        (0.17, 0.4),
        8,
        phase,
        WALL_GREY,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.1, 0.24),
        (0.4, 0.45),
        8,
        phase,
        WALL_GREY,
    );
    frustum(mesh, (0.5, 0.5), (0.2, 0.08), (0.45, 0.55), 8, phase, BLUE);
    frustum(
        mesh,
        (0.5, 0.5),
        (0.06, 0.06),
        (0.55, 0.75),
        8,
        phase,
        WALL_GREY,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.05, 0.13),
        (0.75, 0.79),
        8,
        phase,
        WALL_GREY,
    );
    frustum(mesh, (0.5, 0.5), (0.05, 0.0), (0.79, 1.0), 6, 0.0, YOLK);
}

/// Low complex 2: gabled houses of mixed sizes, staggered above a flat road.
fn complex_2(mesh: &mut OpenModelMesh) {
    block(mesh, [0.0, 0.0], [1.0, 0.08], SLAB, WALL_GREY);
    for (from, to, heights, walls, roof) in [
        ([0.0, 0.62], [0.2, 1.0], (0.35, 0.6), WALL_WHITE, ROOF_DARK),
        ([0.08, 0.2], [0.3, 0.42], (0.25, 0.42), WALL_TAN, ROOF_DARK),
        ([0.32, 0.36], [0.52, 0.72], (0.42, 0.72), WALL_TAN, ROOF_RED),
        (
            [0.57, 0.64],
            [0.76, 0.96],
            (0.42, 0.68),
            WALL_WHITE,
            ROOF_DARK,
        ),
        ([0.8, 0.3], [1.0, 0.82], (0.62, 1.0), HANGAR_OLIVE, ROOF_RED),
    ] {
        house(mesh, from, to, heights, walls, roof);
    }
}

/// Appends a house over `x0..x1` by `z0..z1`: walls under a gable roof from `eave` to `ridge`,
/// its ridge along `z`.
fn house(
    mesh: &mut OpenModelMesh,
    [x0, z0]: [f32; 2],
    [x1, z1]: [f32; 2],
    (eave, ridge): (f32, f32),
    walls: Paint,
    roof: Paint,
) {
    let under = eave - 0.04;
    block(mesh, [x0, z0], [x1, z1], under, walls);
    let mid = f32::midpoint(x0, x1);
    for (xs, tops) in [([x0, mid], [eave, ridge]), ([mid, x1], [ridge, eave])] {
        hexahedron(
            mesh,
            |i, j, k| {
                let [x, top] = if i {
                    [xs[1], tops[1]]
                } else {
                    [xs[0], tops[0]]
                };
                turn([x, if j { top } else { under }, if k { z1 } else { z0 }])
            },
            roof,
        );
    }
}

/// A yard drawn flat: bundles of track lines along `x` round a small dark works and a pale pad.
fn yard_lines(mesh: &mut OpenModelMesh) {
    for z in [0.05, 0.09, 0.13, 0.85, 0.89, 0.93, 0.97] {
        line(mesh, [0.0, z], [0.85, z], 0.002, ROOF_DARK);
    }
    block(mesh, [0.38, 0.2], [0.62, 0.8], SLAB * 1.5, WALL_GREY);
    block(mesh, [0.62, 0.4], [0.82, 0.6], SLAB, WALL_WHITE);
    line(mesh, [0.82, 0.5], [1.0, 0.5], 0.003, ROOF_DARK);
}

/// The cable pad: a purple square, a raised octagon deck on a post and four cables from the
/// corners to a peak.
fn cable_pad(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.04, 1.0], PERIWINKLE);
    let phase = core::f32::consts::PI / 8.0;
    frustum(mesh, (0.5, 0.5), (0.3, 0.3), (0.04, 0.18), 8, phase, BLUE);
    frustum(
        mesh,
        (0.5, 0.5),
        (0.08, 0.08),
        (0.18, 0.5),
        8,
        phase,
        ROOF_DARK,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.25, 0.25),
        (0.5, 0.58),
        8,
        phase,
        PERIWINKLE,
    );
    for (x, z) in [(0.02, 0.02), (0.98, 0.02), (0.02, 0.98), (0.98, 0.98)] {
        beam(
            mesh,
            [x, 0.04, z],
            [0.5, 0.98, 0.5],
            [0.0, 1.0, 0.0],
            0.006,
            CREAM,
        );
    }
}
