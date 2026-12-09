//! Generators for the one-off scenery of issue #2121: plants, canopies, statues, a fountain,
//! a pad, a bridge tower and rail yards, each a clean-room mesh named by its form in a unit box
//! standing on `y = 0`; the flat ones are thin slabs the fitting presses onto the ground.

use super::nature::hexahedron;
use super::{
    CREAM, GRASS, HANGAR_OLIVE, OpenModelMesh, Paint, ROOF_DARK, STEEL_RED, WALL_GREY, WALL_TAN,
    WALL_WHITE, YOLK,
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

/// A lamp: the sand ramp's bright levels.
const LAMP: Paint = Paint {
    base: 80,
    dim: 10,
    bright: 15,
};

/// Weathered sage blocks: the olive hill ramp.
pub(super) const SAGE: Paint = Paint {
    base: 176,
    dim: 4,
    bright: 12,
};

/// A statue's pale stone: the brick ramp's light end.
const PINK: Paint = Paint {
    base: 144,
    dim: 4,
    bright: 8,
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

/// Appends [`super::landmark::pyramid_frustum`] on `min..max`, turned.
fn pyramid_frustum(
    mesh: &mut OpenModelMesh,
    min: [f32; 3],
    max: [f32; 3],
    inset: f32,
    paint: Paint,
) {
    let ([x0, _, z0], [x1, _, z1]) = (turn(max), turn(min));
    super::landmark::pyramid_frustum(mesh, [x0, min[1], z0], [x1, max[1], z1], inset, paint);
}

/// Appends [`super::infrastructure::beam`] from `a` to `b`, turned.
fn beam(
    mesh: &mut OpenModelMesh,
    a: [f32; 3],
    b: [f32; 3],
    across: [f32; 3],
    half: f32,
    paint: Paint,
) {
    super::infrastructure::beam(mesh, turn(a), turn(b), across, half, paint);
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
        "scenery:tower:suspension" => suspension_tower(m),
        "scenery:canopy:octagon" => canopy(m, 8, core::f32::consts::PI / 8.0),
        "scenery:canopy:square" => canopy(m, 4, core::f32::consts::FRAC_PI_4),
        "scenery:plaza:figures" => plaza(m),
        "scenery:plant:flat:0" => flat_plant(m, false),
        "scenery:plant:flat:1" => flat_plant(m, true),
        "scenery:plant:basin" => basin_plant(m),
        "scenery:statue:plinth" => plinth_statue(m),
        "scenery:statue:gold" => gold_statue(m),
        "scenery:blocks:scattered" => scattered_blocks(m),
        "scenery:fountain:tiers" => tiered_fountain(m),
        "scenery:complex:0" => complex_0(m),
        "scenery:complex:1" => {
            // Its box is long in `z`, so the fitting gives the mesh a quarter turn; a quarter
            // turn the other way first keeps the sheet's layout.
            complex_1(m);
            for (corners, _) in &mut m.triangles {
                *corners = corners.map(|[x, y, z]| [z, y, 1.0 - x]);
            }
        }
        "scenery:complex:2" => complex_2(m),
        "scenery:complex:3" => complex_3(m),
        "scenery:yard:lines" => yard_lines(m),
        "scenery:pad:cables" => cable_pad(m),
        "scenery:rail:yard" => rail_yard(m),
        "scenery:rail:outline" => rail_outline(m),
        "scenery:lawn:triangle" => lawn_triangle(m),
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
    let y = half.max(SLAB / 2.0);
    let pull = |v: f32| v.clamp(2.0 * half, 1.0 - 2.0 * half);
    let [ax, az, bx, bz] = [ax, az, bx, bz].map(pull);
    beam(mesh, [ax, y, az], [bx, y, bz], [0.0, 1.0, 0.0], half, paint);
}

/// The suspension bridge tower: two red legs tied by five cross beams, X-braced at the foot,
/// lamps on top, over a tan footing crossed by a grey deck.
fn suspension_tower(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, SLAB, 1.0], WALL_TAN);
    cuboid(mesh, [0.25, 0.26, 0.0], [0.75, 0.28, 1.0], WALL_GREY);
    for x in [0.12, 0.78] {
        cuboid(mesh, [x, SLAB, 0.3], [x + 0.1, 0.97, 0.7], STEEL_RED);
        cuboid(mesh, [x + 0.02, 0.97, 0.42], [x + 0.08, 1.0, 0.58], LAMP);
    }
    for y in [0.22, 0.45, 0.62, 0.78, 0.93] {
        cuboid(mesh, [0.22, y, 0.38], [0.78, y + 0.03, 0.62], STEEL_RED);
    }
    for (a, b) in [(0.22, 0.78), (0.78, 0.22)] {
        beam(
            mesh,
            [a, 0.04, 0.5],
            [b, 0.22, 0.5],
            [0.0, 0.0, 1.0],
            0.012,
            STEEL_RED,
        );
    }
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

/// The plaza: paving with three figures beside a raised olive lawn.
fn plaza(mesh: &mut OpenModelMesh) {
    block(mesh, [0.0, 0.0], [0.5, 1.0], 0.1, WALL_GREY);
    block(mesh, [0.5, 0.0], [1.0, 1.0], 1.0, HANGAR_OLIVE);
    for (z, paint) in [(0.25, STEEL_RED), (0.5, GRASS), (0.75, YOLK)] {
        cuboid(mesh, [0.22, 0.1, z - 0.03], [0.28, 0.5, z + 0.03], paint);
        cuboid(mesh, [0.23, 0.5, z - 0.02], [0.27, 0.6, z + 0.02], CREAM);
    }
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

/// The plinth statue: an olive octagon base, a grey pillar and an egg-shaped bust.
fn plinth_statue(mesh: &mut OpenModelMesh) {
    let r = 0.5 / (core::f32::consts::PI / 8.0).cos();
    frustum(
        mesh,
        (0.5, 0.5),
        (r, r * 0.9),
        (0.0, 0.08),
        8,
        core::f32::consts::PI / 8.0,
        HANGAR_OLIVE,
    );
    cuboid(mesh, [0.33, 0.08, 0.33], [0.67, 0.7, 0.67], WALL_GREY);
    frustum(
        mesh,
        (0.5, 0.5),
        (0.12, 0.3),
        (0.7, 0.85),
        10,
        0.0,
        WALL_GREY,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.3, 0.0),
        (0.85, 1.0),
        10,
        0.0,
        WALL_GREY,
    );
}

/// The gold statue: a striding gilt figure with an outflung arm on a pale pedestal in a green
/// sunken plaza.
fn gold_statue(mesh: &mut OpenModelMesh) {
    pyramid_frustum(mesh, [0.0, 0.0, 0.0], [1.0, 0.12, 1.0], 0.12, SAGE);
    cuboid(mesh, [0.27, 0.12, 0.27], [0.73, 0.48, 0.73], PINK);
    let x = [1.0, 0.0, 0.0];
    beam(mesh, [0.5, 0.48, 0.38], [0.5, 0.75, 0.46], x, 0.03, YOLK);
    beam(mesh, [0.5, 0.48, 0.62], [0.5, 0.75, 0.54], x, 0.03, YOLK);
    cuboid(mesh, [0.45, 0.75, 0.44], [0.55, 0.92, 0.56], YOLK);
    beam(
        mesh,
        [0.48, 0.88, 0.5],
        [0.22, 0.82, 0.5],
        [0.0, 0.0, 1.0],
        0.025,
        YOLK,
    );
    cuboid(mesh, [0.47, 0.92, 0.47], [0.53, 1.0, 0.53], YOLK);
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

/// Low complex 0: a tall dark block at one end of an olive ramp, a pale hall and an olive apron.
fn complex_0(mesh: &mut OpenModelMesh) {
    block(mesh, [0.75, 0.0], [1.0, 0.37], 1.0, ROOF_DARK);
    ramp(mesh, [0.0, 0.0], [0.75, 0.37], (0.05, 0.6), HANGAR_OLIVE);
    block(mesh, [0.0, 0.5], [0.25, 1.0], 0.8, WALL_GREY);
    ramp(mesh, [0.25, 0.37], [0.4, 1.0], (0.05, 0.05), HANGAR_OLIVE);
}

/// Low complex 1: stepped dark and pale blocks with olive ramps between them.
fn complex_1(mesh: &mut OpenModelMesh) {
    block(mesh, [0.75, 0.05], [1.0, 0.37], 0.8, ROOF_DARK);
    ramp(mesh, [0.75, 0.37], [1.0, 0.5], (0.05, 0.8), HANGAR_OLIVE);
    block(mesh, [0.5, 0.0], [0.75, 0.55], 0.5, WALL_GREY);
    block(mesh, [0.25, 0.55], [0.5, 0.82], 1.0, WALL_WHITE);
    block(mesh, [0.0, 0.55], [0.25, 0.82], 0.8, ROOF_DARK);
    ramp(mesh, [0.0, 0.82], [0.5, 0.95], (0.6, 0.05), HANGAR_OLIVE);
}

/// Low complex 2: an L of low pale blocks round an olive corner block.
fn complex_2(mesh: &mut OpenModelMesh) {
    block(mesh, [0.0, 0.0], [1.0, 0.1], 0.3, WALL_GREY);
    block(mesh, [0.0, 0.5], [0.25, 1.0], 0.4, WALL_WHITE);
    block(mesh, [0.5, 0.5], [0.75, 0.75], 0.6, ROOF_DARK);
    block(mesh, [0.75, 0.5], [1.0, 1.0], 1.0, HANGAR_OLIVE);
}

/// Low complex 3: a dark tower block, a diagonal olive slope and a pale annex.
fn complex_3(mesh: &mut OpenModelMesh) {
    block(mesh, [0.0, 0.0], [0.25, 0.25], 1.0, ROOF_DARK);
    ramp(mesh, [0.25, 0.25], [1.0, 0.5], (0.6, 0.6), HANGAR_OLIVE);
    block(mesh, [0.5, 0.5], [1.0, 1.0], 0.6, ROOF_DARK);
    block(mesh, [0.0, 0.4], [0.5, 0.7], 0.5, WALL_WHITE);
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

/// The rail yard: track along `x`, a tall station hall at one end, a low tan shed row and a
/// signal gantry at the far end.
fn rail_yard(mesh: &mut OpenModelMesh) {
    for z in [0.3, 0.34, 0.47, 0.51] {
        line(mesh, [0.0, z], [1.0, z], 0.004, ROOF_DARK);
    }
    block(mesh, [0.0, 0.39], [1.0, 0.43], 0.05, WALL_GREY);
    line(mesh, [0.0, 0.08], [0.85, 0.08], 0.004, ROOF_DARK);
    block(mesh, [0.0, 0.25], [0.1, 0.6], 1.0, WALL_GREY);
    block(mesh, [0.1, 0.58], [0.55, 0.72], 0.35, WALL_TAN);
    for z in [0.22, 0.58] {
        block(mesh, [0.94, z], [0.96, z + 0.03], 0.6, ROOF_DARK);
    }
    cuboid(mesh, [0.94, 0.6, 0.22], [0.96, 0.65, 0.61], ROOF_DARK);
}

/// A rail outline drawn flat: a long main line, a siding loop and short stub tracks.
fn rail_outline(mesh: &mut OpenModelMesh) {
    let (h, dark) = (0.004, ROOF_DARK);
    line(mesh, [0.0, 0.4], [1.0, 0.4], h, dark);
    for (a, b) in [
        ([0.1, 0.15], [0.9, 0.15]),
        ([0.1, 0.6], [0.9, 0.6]),
        ([0.1, 0.15], [0.1, 0.6]),
        ([0.9, 0.15], [0.9, 0.6]),
        ([0.15, 0.75], [0.25, 0.75]),
        ([0.3, 0.75], [0.55, 0.75]),
        ([0.55, 0.1], [0.55, 0.15]),
    ] {
        line(mesh, a, b, h, dark);
    }
}

/// A right-triangle lawn slab, its right angle at `x = 1, z = 0`, drawn unturned.
fn lawn_triangle(mesh: &mut OpenModelMesh) {
    hexahedron(
        mesh,
        |i, j, k| {
            // A sliver at the far end keeps the slab a closed hexahedron.
            let x = match (i, k) {
                (true, _) => 1.0,
                (false, false) => 0.0,
                (false, true) => 0.998,
            };
            let z = if k { 1.0 } else { 0.0 };
            [x, if j { SLAB } else { 0.0 }, z]
        },
        LAWN,
    );
}
