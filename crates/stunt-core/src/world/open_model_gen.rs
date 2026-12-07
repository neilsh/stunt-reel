//! Clean-room procedural open-model meshes by generator name (issue #1863), authored in a unit box; no game geometry.

use super::open_model::{MeshPart, OpenModelMesh};
use super::open_model_plane::PROPELLER_OPERAND;
use super::open_model_plane::{BODY, DARK, GLASS, Paint, TAIL, shade};

/// Generator names [`generator_mesh`] knows.
pub const GENERATORS: &[&str] = &[
    "balloon",
    "paraglider",
    "boat",
    "bird",
    "letter:A",
    "letter:D",
    "letter:I",
    "letter:L",
    "letter:N",
    "letter:S",
    "letter:T",
    "letter:U",
    "camera_rig",
    "egg",
    "fried_egg",
    "post",
    "helicopter",
];

/// Gores around the balloon's envelope.
const GORES: usize = 12;

/// The envelope's profile rings from top to bottom, as `(y, radius)` about the vertical axis.
const RINGS: [(f32, f32); 8] = [
    (1.00, 0.00),
    (0.97, 0.22),
    (0.90, 0.38),
    (0.78, 0.48),
    (0.62, 0.50),
    (0.46, 0.44),
    (0.34, 0.30),
    (0.27, 0.12),
];

/// Canopy cells across the paraglider's span.
const CELLS: usize = 8;

/// The boat hull's cross-sections along `z`, as `(z, bottom half-width, top half-width)`.
const HULL_SECTIONS: [(f32, f32, f32); 4] = [
    (0.00, 0.30, 0.45),
    (0.60, 0.30, 0.48),
    (0.85, 0.15, 0.35),
    (1.00, 0.00, 0.02),
];

/// The bird's rings along `z`, as `(z, centre y, half-width, half-height)`.
const BIRD_RINGS: [(f32, f32, f32, f32); 5] = [
    (0.00, 0.50, 0.01, 0.01),
    (0.25, 0.50, 0.05, 0.06),
    (0.55, 0.50, 0.07, 0.09),
    (0.85, 0.52, 0.05, 0.06),
    (1.00, 0.53, 0.01, 0.01),
];

/// The bank operand whose word is a bird's wing phase, which the game bird shape's `ROTX` reads
/// (`stuntreel sod-census --rot`).
const WING_OPERAND: u16 = 0x1A;

/// The helicopter cabin's rings along `z`, tail end to nose, as `(z, centre y, half-width,
/// half-height)`.
const CABIN_RINGS: [(f32, f32, f32, f32); 4] = [
    (0.45, 0.42, 0.12, 0.20),
    (0.70, 0.40, 0.13, 0.24),
    (0.88, 0.37, 0.10, 0.18),
    (0.97, 0.34, 0.04, 0.08),
];

/// The helicopter's tail boom rings, tail end to cabin.
const BOOM_RINGS: [(f32, f32, f32, f32); 2] = [(0.0, 0.58, 0.02, 0.03), (0.46, 0.50, 0.05, 0.08)];

/// The main rotor's hub in the unit box.
const MAIN_HUB: [f32; 3] = [0.5, 0.94, 0.6];

/// The tail rotor's hub, on the boom's right side.
const TAIL_HUB: [f32; 3] = [0.56, 0.58, 0.05];

/// The light stripe: the grey ramp's bright end.
const CREAM: Paint = Paint {
    base: 32,
    dim: 20,
    bright: 31,
};

/// The basket: a small dark wicker box under the envelope.
const BASKET: Paint = Paint {
    base: 0,
    dim: 9,
    bright: 13,
};

/// The boat's hull: the upper shadow ramp.
const HULL: Paint = Paint {
    base: 0,
    dim: 7,
    bright: 12,
};

/// The block letters: the shadow ramp's upper levels.
const LETTER: Paint = Paint {
    base: 0,
    dim: 8,
    bright: 13,
};

/// The fried egg's yolk: the light end of the 32-level sand ramp.
const YOLK: Paint = Paint {
    base: 64,
    dim: 20,
    bright: 30,
};

/// A camera tripod leg's width and depth in plan.
const LEG_WIDTH: f32 = 0.04;

/// Bands of latitude from the egg's top pole to its bottom pole.
const EGG_BANDS: usize = 6;

/// Segments around the egg's vertical axis.
const EGG_SEGMENTS: usize = 8;

/// Sides of the fried egg's white.
const WHITE_SIDES: usize = 16;

/// Sides of the fried egg's yolk.
const YOLK_SIDES: usize = 12;

/// The glyph of `letter:A`, one row per string top to bottom, `#` filled.
const LETTER_A: [&str; 7] = [
    ".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#",
];

/// The glyph of `letter:D`.
const LETTER_D: [&str; 7] = [
    "####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####.",
];

/// The glyph of `letter:I`.
const LETTER_I: [&str; 7] = [
    "#####", "..#..", "..#..", "..#..", "..#..", "..#..", "#####",
];

/// The glyph of `letter:L`.
const LETTER_L: [&str; 7] = [
    "#....", "#....", "#....", "#....", "#....", "#....", "#####",
];

/// The glyph of `letter:N`.
const LETTER_N: [&str; 7] = [
    "#...#", "##..#", "#.#.#", "#.#.#", "#..##", "#...#", "#...#",
];

/// The glyph of `letter:S`.
const LETTER_S: [&str; 7] = [
    ".####", "#....", "#....", ".###.", "....#", "....#", "####.",
];

/// The glyph of `letter:T`.
const LETTER_T: [&str; 7] = [
    "#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..",
];

/// The glyph of `letter:U`.
const LETTER_U: [&str; 7] = [
    "#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.",
];

/// The `name` generator's mesh in a unit box, or `None` when no generator has that name.
#[must_use]
pub fn generator_mesh(name: &str) -> Option<OpenModelMesh> {
    match name {
        "balloon" => Some(balloon()),
        "paraglider" => Some(paraglider()),
        "boat" => Some(boat()),
        "bird" => Some(bird()),
        "letter:A" => Some(letter(LETTER_A)),
        "letter:D" => Some(letter(LETTER_D)),
        "letter:I" => Some(letter(LETTER_I)),
        "letter:L" => Some(letter(LETTER_L)),
        "letter:N" => Some(letter(LETTER_N)),
        "letter:S" => Some(letter(LETTER_S)),
        "letter:T" => Some(letter(LETTER_T)),
        "letter:U" => Some(letter(LETTER_U)),
        "camera_rig" => Some(camera_rig()),
        "egg" => Some(egg()),
        "fried_egg" => Some(fried_egg()),
        "post" => Some(post()),
        "helicopter" => Some(helicopter()),
        _ => None,
    }
}

/// The balloon as an envelope, basket and four ropes, in a unit box.
fn balloon() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    push_envelope(&mut mesh);
    cuboid(&mut mesh, [0.44, 0.00, 0.44], [0.56, 0.08, 0.56], BASKET);
    for x in [0.445, 0.545] {
        for z in [0.445, 0.545] {
            cuboid(&mut mesh, [x, 0.08, z], [x + 0.01, 0.27, z + 0.01], DARK);
        }
    }
    mesh
}

/// The paraglider as a two-tone canopy over a pilot, in a unit box.
fn paraglider() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (i, next) in (0..CELLS).zip(1..=CELLS) {
        let x0 = i as f32 / CELLS as f32;
        let x1 = next as f32 / CELLS as f32;
        let paint = if i.is_multiple_of(2) { TAIL } else { CREAM };
        let centre = canopy_height(i);
        cuboid(
            &mut mesh,
            [x0, centre - 0.025, 0.30],
            [x1, centre + 0.025, 0.70],
            paint,
        );
    }
    for (x, cell) in [(0.20, 1), (0.40, 3), (0.60, 4), (0.80, 6)] {
        let bottom = canopy_height(cell) - 0.025;
        cuboid(
            &mut mesh,
            [x - 0.005, 0.12, 0.495],
            [x + 0.005, bottom, 0.505],
            DARK,
        );
    }
    cuboid(&mut mesh, [0.47, 0.0, 0.47], [0.53, 0.12, 0.53], BODY);
    mesh
}

/// The paraglider canopy's centre height over cell `i`.
fn canopy_height(i: usize) -> f32 {
    0.80 + 0.15 * (core::f32::consts::PI * (i as f32 + 0.5) / CELLS as f32).sin()
}

/// The boat as a cream-decked hull, a cabin and a roof, in a unit box.
fn boat() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let rings = HULL_SECTIONS.map(hull_ring);
    loft(&mut mesh, &rings, HULL, CREAM, HULL);
    cuboid(&mut mesh, [0.25, 0.35, 0.15], [0.75, 0.75, 0.50], CREAM);
    cuboid(&mut mesh, [0.24, 0.58, 0.20], [0.76, 0.66, 0.45], GLASS);
    cuboid(&mut mesh, [0.22, 0.75, 0.12], [0.78, 0.80, 0.53], TAIL);
    mesh
}

/// The four corners of a hull cross-section, counter-clockwise about `+z`.
fn hull_ring((z, bottom, top): (f32, f32, f32)) -> [[f32; 3]; 4] {
    [
        [0.5 - bottom, 0.0, z],
        [0.5 + bottom, 0.0, z],
        [0.5 + top, 0.35, z],
        [0.5 - top, 0.35, z],
    ]
}

/// The bird as a lofted body with spread wings, a tail and a beak, in a unit box; both wings flap
/// on [`WING_OPERAND`], the left about `+z` and the right about `-z`, as the game's bird shape's
/// `ROTX` turns its own (`stuntreel sod-census --rot`).
fn bird() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let rings = BIRD_RINGS.map(bird_ring);
    loft(&mut mesh, &rings, BODY, BODY, BODY);
    let start = mesh.triangles.len();
    cuboid(&mut mesh, [0.0, 0.50, 0.40], [0.45, 0.53, 0.65], BODY);
    mesh.parts.push(MeshPart {
        triangles: start..mesh.triangles.len(),
        pivot: [0.45, 0.515, 0.525],
        axis: [0.0, 0.0, 1.0],
        operand: WING_OPERAND,
    });
    let start = mesh.triangles.len();
    cuboid(&mut mesh, [0.55, 0.50, 0.40], [1.0, 0.53, 0.65], BODY);
    mesh.parts.push(MeshPart {
        triangles: start..mesh.triangles.len(),
        pivot: [0.55, 0.515, 0.525],
        axis: [0.0, 0.0, -1.0],
        operand: WING_OPERAND,
    });
    cuboid(&mut mesh, [0.40, 0.49, 0.0], [0.60, 0.51, 0.15], BODY);
    cuboid(&mut mesh, [0.49, 0.51, 0.95], [0.51, 0.53, 1.0], BASKET);
    mesh
}

/// The helicopter as a cabin, tail boom, fin and skids under a four-blade main rotor and a
/// two-blade tail rotor, nose toward `+z`, in a unit box; the rotor spans less than its length,
/// so the fit keeps the nose along a box's longer axis. Both rotors turn on the propeller
/// word, the main rotor about `y` and the tail rotor about `x`, as the game's rotor shape's
/// `ROTY` and `ROTX` on word `0x14` turn its own (`stuntreel sod-census --rot`).
fn helicopter() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    loft(&mut mesh, &CABIN_RINGS.map(bird_ring), BODY, BODY, BODY);
    loft(&mut mesh, &BOOM_RINGS.map(bird_ring), BODY, BODY, BODY);
    cuboid(&mut mesh, [0.40, 0.42, 0.80], [0.60, 0.60, 0.90], GLASS);
    cuboid(&mut mesh, [0.49, 0.56, 0.0], [0.51, 0.82, 0.08], TAIL);
    for x in [0.36, 0.62] {
        cuboid(&mut mesh, [x, 0.0, 0.35], [x + 0.02, 0.03, 0.95], DARK);
        for z in [0.50, 0.78] {
            cuboid(&mut mesh, [x, 0.03, z], [x + 0.02, 0.22, z + 0.02], DARK);
        }
    }
    cuboid(&mut mesh, [0.48, 0.62, 0.58], [0.52, 0.92, 0.62], DARK);
    let start = mesh.triangles.len();
    cuboid(&mut mesh, [0.46, 0.92, 0.56], [0.54, 0.96, 0.64], DARK);
    for (min, max) in [
        ([0.54, 0.93, 0.585], [0.95, 0.95, 0.615]),
        ([0.05, 0.93, 0.585], [0.46, 0.95, 0.615]),
        ([0.485, 0.93, 0.64], [0.515, 0.95, 0.95]),
        ([0.485, 0.93, 0.25], [0.515, 0.95, 0.56]),
    ] {
        cuboid(&mut mesh, min, max, DARK);
    }
    mesh.parts.push(MeshPart {
        triangles: start..mesh.triangles.len(),
        pivot: MAIN_HUB,
        axis: [0.0, -1.0, 0.0],
        operand: PROPELLER_OPERAND,
    });
    let start = mesh.triangles.len();
    cuboid(&mut mesh, [0.55, 0.43, 0.04], [0.57, 0.73, 0.06], DARK);
    cuboid(&mut mesh, [0.55, 0.57, 0.0], [0.57, 0.59, 0.10], DARK);
    mesh.parts.push(MeshPart {
        triangles: start..mesh.triangles.len(),
        pivot: TAIL_HUB,
        axis: [1.0, 0.0, 0.0],
        operand: PROPELLER_OPERAND,
    });
    mesh
}

/// The four corners of a bird cross-section, counter-clockwise about `+z`.
fn bird_ring((z, y, half_width, half_height): (f32, f32, f32, f32)) -> [[f32; 3]; 4] {
    [
        [0.5 - half_width, y - half_height, z],
        [0.5 + half_width, y - half_height, z],
        [0.5 + half_width, y + half_height, z],
        [0.5 - half_width, y + half_height, z],
    ]
}

/// The block letter `rows` as one merged box per run of filled cells, in a unit box.
fn letter(rows: [&str; 7]) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (row, glyph) in rows.iter().enumerate() {
        let mut run: Option<(usize, usize)> = None;
        for (column, cell) in glyph.bytes().enumerate() {
            if cell == b'#' {
                let start = run.map_or(column, |(start, _)| start);
                run = Some((start, column));
            } else if let Some((start, end)) = run.take() {
                push_letter_run(&mut mesh, start, end, row);
            }
        }
        if let Some((start, end)) = run {
            push_letter_run(&mut mesh, start, end, row);
        }
    }
    mesh
}

/// Appends the run `start..=end` of glyph `row`'s filled cells as one box.
fn push_letter_run(mesh: &mut OpenModelMesh, start: usize, end: usize, row: usize) {
    let x0 = start as f32 / 5.0;
    let x1 = (end as f32 + 1.0) / 5.0;
    let top = 1.0 - row as f32 / 7.0;
    let bottom = 1.0 - (row as f32 + 1.0) / 7.0;
    cuboid(mesh, [x0, bottom, 0.0], [x1, top, 1.0], LETTER);
}

/// The camera rig as a tripod, head, body, lens and film reel, in a unit box.
fn camera_rig() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (x, z) in [(0.18, 0.18), (0.78, 0.18), (0.48, 0.78)] {
        cuboid(
            &mut mesh,
            [x, 0.0, z],
            [x + LEG_WIDTH, 0.55, z + LEG_WIDTH],
            DARK,
        );
    }
    cuboid(&mut mesh, [0.18, 0.55, 0.18], [0.82, 0.60, 0.82], DARK);
    cuboid(&mut mesh, [0.30, 0.60, 0.30], [0.70, 0.90, 0.75], BODY);
    cuboid(&mut mesh, [0.42, 0.68, 0.75], [0.58, 0.84, 1.0], GLASS);
    cuboid(&mut mesh, [0.35, 0.90, 0.35], [0.65, 1.0, 0.65], DARK);
    mesh
}

/// The egg as a closed latitude-longitude sphere in a unit box, which the fit stretches into an ellipsoid.
fn egg() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let ring = |band: usize, segment: usize| -> [f32; 3] {
        let latitude =
            core::f32::consts::FRAC_PI_2 - core::f32::consts::PI * band as f32 / EGG_BANDS as f32;
        let (sin_latitude, cos_latitude) = latitude.sin_cos();
        let angle = core::f32::consts::TAU * segment as f32 / EGG_SEGMENTS as f32;
        let (sin, cos) = angle.sin_cos();
        let radius = if band == 0 || band == EGG_BANDS {
            0.0
        } else {
            0.5 * cos_latitude
        };
        [
            0.5 + radius * cos,
            0.5 + 0.5 * sin_latitude,
            0.5 + radius * sin,
        ]
    };
    let around = || (0..EGG_SEGMENTS).zip((1..EGG_SEGMENTS).chain(core::iter::once(0)));
    for band in 0..EGG_BANDS {
        let below = band.saturating_add(1);
        for (segment, next) in around() {
            let b0 = ring(band, segment);
            let b1 = ring(band, next);
            let f0 = ring(below, segment);
            let f1 = ring(below, next);
            if band == 0 {
                tri(&mut mesh, b0, f1, f0, CREAM);
            } else if below == EGG_BANDS {
                tri(&mut mesh, b0, b1, f0, CREAM);
            } else {
                tri(&mut mesh, b0, b1, f1, CREAM);
                tri(&mut mesh, b0, f1, f0, CREAM);
            }
        }
    }
    mesh
}

/// The fried egg as a cream white under a yolk, in a unit box.
fn fried_egg() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    prism(&mut mesh, (0.5, 0.5), 0.5, 0.0, 0.3, WHITE_SIDES, CREAM);
    prism(&mut mesh, (0.62, 0.42), 0.18, 0.3, 1.0, YOLK_SIDES, YOLK);
    mesh
}

/// The post as a pole flying a flag, in a unit box.
fn post() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.45, 0.0, 0.45], [0.55, 0.85, 0.55], HULL);
    cuboid(&mut mesh, [0.55, 0.65, 0.48], [1.0, 1.0, 0.52], TAIL);
    mesh
}

/// Appends a closed `sides`-sided prism about `(x, z)`, from `low` to `high`, on `paint`.
fn prism(
    mesh: &mut OpenModelMesh,
    (x, z): (f32, f32),
    radius: f32,
    low: f32,
    high: f32,
    sides: usize,
    paint: Paint,
) {
    let ring = |segment: usize, y: f32| -> [f32; 3] {
        let angle = core::f32::consts::TAU * segment as f32 / sides as f32;
        let (sin, cos) = angle.sin_cos();
        [x + radius * cos, y, z + radius * sin]
    };
    let around = || (0..sides).zip((1..sides).chain(core::iter::once(0)));
    let low_centre = [x, low, z];
    let high_centre = [x, high, z];
    for (segment, next) in around() {
        let b0 = ring(segment, low);
        let b1 = ring(next, low);
        let t0 = ring(segment, high);
        let t1 = ring(next, high);
        quad(mesh, [b0, t0, t1, b1], paint);
        tri(mesh, low_centre, b0, b1, paint);
        tri(mesh, high_centre, t1, t0, paint);
    }
}

/// Appends a closed loft through `rings`, each four corners counter-clockwise about `+z`: sides
/// on `side`, top on `top`, and both ends on `end`.
fn loft(mesh: &mut OpenModelMesh, rings: &[[[f32; 3]; 4]], side: Paint, top: Paint, end: Paint) {
    for (back, front) in rings.iter().zip(rings.iter().skip(1)) {
        for (i, (((&b, &b_next), &f), &f_next)) in back
            .iter()
            .zip(back.iter().cycle().skip(1))
            .zip(front)
            .zip(front.iter().cycle().skip(1))
            .enumerate()
        {
            let paint = if i == 2 { top } else { side };
            quad(mesh, [b, b_next, f_next, f], paint);
        }
    }
    if let (Some(&[fbl, fbr, ftr, ftl]), Some(&[lbl, lbr, ltr, ltl])) =
        (rings.first(), rings.last())
    {
        quad(mesh, [fbl, ftl, ftr, fbr], end);
        quad(mesh, [lbl, lbr, ltr, ltl], end);
    }
}

/// Appends the envelope's 12 gores and its bottom cap, gore `k` red when even and cream when odd.
fn push_envelope(mesh: &mut OpenModelMesh) {
    let ring = |k: usize, y: f32, radius: f32| -> [f32; 3] {
        let angle = core::f32::consts::TAU * k as f32 / GORES as f32;
        let (sin, cos) = angle.sin_cos();
        [0.5 + radius * cos, y, 0.5 + radius * sin]
    };
    let gores = || (0..GORES).zip((1..GORES).chain(core::iter::once(0)));
    for (&(back_y, back_radius), &(front_y, front_radius)) in RINGS.iter().zip(RINGS.iter().skip(1))
    {
        for (k, next) in gores() {
            let paint = if k.is_multiple_of(2) { TAIL } else { CREAM };
            let b0 = ring(k, back_y, back_radius);
            let b1 = ring(next, back_y, back_radius);
            let f0 = ring(k, front_y, front_radius);
            let f1 = ring(next, front_y, front_radius);
            if back_radius < f32::EPSILON {
                // The top ring is a point, so only the quad's lower triangle has area.
                tri(mesh, b0, f1, f0, paint);
            } else {
                tri(mesh, b0, b1, f1, paint);
                tri(mesh, b0, f1, f0, paint);
            }
        }
    }
    if let Some(&(cap_y, cap_radius)) = RINGS.last() {
        let centre = [0.5, cap_y, 0.5];
        for (k, next) in gores() {
            let paint = if k.is_multiple_of(2) { TAIL } else { CREAM };
            tri(
                mesh,
                centre,
                ring(k, cap_y, cap_radius),
                ring(next, cap_y, cap_radius),
                paint,
            );
        }
    }
}

/// The squared area of `a`-`b`-`c`: zero when the corners are collinear.
fn area_squared([a, b, c]: [[f32; 3]; 3]) -> f32 {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let [cx, cy, cz] = c;
    let [ux, uy, uz] = [bx - ax, by - ay, bz - az];
    let [vx, vy, vz] = [cx - ax, cy - ay, cz - az];
    let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    nx * nx + ny * ny + nz * nz
}

/// Appends `a`-`b`-`c` wound outward, coloured on `paint` by its unit normal.
fn tri(mesh: &mut OpenModelMesh, a: [f32; 3], b: [f32; 3], c: [f32; 3], paint: Paint) {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let [cx, cy, cz] = c;
    let [ux, uy, uz] = [bx - ax, by - ay, bz - az];
    let [vx, vy, vz] = [cx - ax, cy - ay, cz - az];
    let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    let normal = [nx / len, ny / len, nz / len];
    mesh.triangles.push(([a, b, c], shade(normal, paint)));
}

/// Appends the nonzero-area triangles of `corners` on `paint`.
fn quad(mesh: &mut OpenModelMesh, corners: [[f32; 3]; 4], paint: Paint) {
    let [a, b, c, d] = corners;
    for [x, y, z] in [[a, b, c], [a, c, d]] {
        if area_squared([x, y, z]) > 0.0 {
            tri(mesh, x, y, z, paint);
        }
    }
}

/// Appends the 12 outward triangles of the box `min..max` on `paint`.
fn cuboid(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3], paint: Paint) {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    for corners in [
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
        [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
    ] {
        quad(mesh, corners, paint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_generator_gives_a_mesh_in_the_unit_box() {
        for &name in GENERATORS {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            assert!(
                mesh.triangles.len() >= 24,
                "{name} has at least 24 triangles; the post is two boxes"
            );
            assert_eq!(mesh.yaw_quarters, 0, "{name} has no yaw quarters");
            for (corners, _) in &mesh.triangles {
                for corner in corners {
                    for value in corner {
                        assert!(
                            (-1e-5..=1.0 + 1e-5).contains(value),
                            "{name}: {corner:?} lies in the unit box"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn an_unknown_generator_has_no_mesh() {
        assert!(generator_mesh("nope").is_none());
    }

    #[test]
    fn an_unknown_letter_has_no_mesh() {
        assert!(generator_mesh("letter:Q").is_none());
    }

    #[test]
    fn a_letter_fills_only_its_glyph() {
        let mesh = generator_mesh("letter:I").expect("I has a mesh");
        assert_eq!(
            mesh.triangles.len(),
            84,
            "I is 7 merged boxes of 12 triangles"
        );
    }

    #[test]
    fn bird_wings_flap_on_word_0x1a() {
        let mesh = generator_mesh("bird").expect("bird has a mesh");
        assert_eq!(mesh.parts.len(), 2, "bird has one part per wing");
        for part in &mesh.parts {
            assert_eq!(part.operand, 0x1A, "a wing turns on word 0x1A");
            assert!(
                part.triangles.start < part.triangles.end,
                "a wing has triangles"
            );
            assert!(
                part.triangles.end <= mesh.triangles.len(),
                "a wing's triangles lie in the mesh"
            );
        }
        assert_ne!(
            mesh.parts[0].axis, mesh.parts[1].axis,
            "the wings turn opposite ways"
        );
        assert_eq!(
            mesh.parts[0].axis.map(|value| -value),
            mesh.parts[1].axis,
            "the wings' axes are opposite"
        );
    }

    #[test]
    fn every_generator_triangle_has_area() {
        for &name in GENERATORS {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            for (corners, _) in &mesh.triangles {
                assert!(
                    area_squared(*corners) > 0.0,
                    "{name}: {corners:?} has nonzero area"
                );
            }
        }
    }

    #[test]
    fn every_generator_is_closed() {
        use std::collections::BTreeMap;

        for &name in GENERATORS {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            let mut edges = BTreeMap::new();
            for (corners, _) in &mesh.triangles {
                let [a, b, c] = *corners;
                let [a, b, c] = [round_corner(a), round_corner(b), round_corner(c)];
                for (start, end) in [(a, b), (b, c), (c, a)] {
                    let edge = if start < end {
                        (start, end)
                    } else {
                        (end, start)
                    };
                    let count = edges.entry(edge).or_insert(0u32);
                    *count = count.saturating_add(1);
                }
            }
            for (edge, count) in edges {
                assert!(
                    count.is_multiple_of(2),
                    "{name}: edge {edge:?} borders {count} triangles"
                );
            }
        }
    }

    /// `corner` on the 1e-4 grid, as an integer triple.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a unit-box coordinate times 1e4 rounds into an i32"
    )]
    fn round_corner(corner: [f32; 3]) -> [i32; 3] {
        corner.map(|value| (value * 10_000.0).round() as i32)
    }
}
