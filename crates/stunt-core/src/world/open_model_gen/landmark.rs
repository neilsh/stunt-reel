//! Generators for the landmark family of issue #2050: large one-off structures and ruins, each
//! a clean-room mesh named by its form and authored in a unit box standing on `y = 0`.

#![expect(
    clippy::arithmetic_side_effects,
    reason = "segment and step counters stay below 20, far from usize or u8 overflow"
)]

use super::infrastructure::beam;
use super::nature::hexahedron;
use super::{
    CREAM, GRASS, HANGAR_OLIVE, ISLAND_ROCK, OpenModelMesh, Paint, ROOF_DARK, ROOF_RED, STEEL_RED,
    WALL_BRICK, WALL_GREY, WALL_TAN, WALL_WHITE, YOLK, area_squared, cuboid, tri,
};

/// The mesh for the landmark generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    let m = &mut mesh;
    match name {
        "landmark:pyramid" => smooth_pyramid(m),
        "landmark:pyramid:stepped" => stepped_pyramid(m),
        "landmark:arch" => arch(m),
        "landmark:arch:curve" => curved_arch(m),
        "landmark:skyscraper" => skyscraper(m),
        "landmark:skyscraper:spire" => spire_skyscraper(m),
        "landmark:skyscraper:twin" => twin_skyscraper(m),
        "landmark:tower:clock" => clock_tower(m),
        "landmark:tower:round" => round_tower(m, 0.0),
        "landmark:tower:mound" => mound_tower(m),
        "landmark:tower:dome" => dome_tower(m),
        "landmark:observatory" => observatory(m),
        "landmark:hall:dome" => dome_hall(m),
        "landmark:hall:columns" => column_hall(m),
        "landmark:hall:tower" => tower_hall(m),
        "landmark:hall:pool" => pool_hall(m),
        "landmark:temple" => temple(m),
        "landmark:pagoda" => pagoda(m),
        "landmark:stadium" => stadium(m),
        "landmark:ring:5" => pentagon_ring(m),
        "landmark:drum" => drum(m),
        "landmark:fountain" => fountain(m),
        "landmark:butte" => butte(m),
        "landmark:stones" => stones(m),
        "landmark:head" => head(m),
        "landmark:statue" => statue(m),
        "landmark:figure:dog" => dog(m),
        "landmark:figure:sphinx" => sphinx(m),
        "landmark:cafe" => cafe(m),
        "landmark:platform:oil" => oil_platform(m),
        "landmark:shells" => shells(m),
        _ => {
            let seed = name.strip_prefix("landmark:ruin:")?.parse::<u32>().ok()?;
            if seed > 6 {
                return None;
            }
            ruin(m, seed);
        }
    }
    Some(mesh)
}

/// Appends `a`-`b`-`c` on `paint` when it has area.
fn face(mesh: &mut OpenModelMesh, a: [f32; 3], b: [f32; 3], c: [f32; 3], paint: Paint) {
    if area_squared([a, b, c]) > 0.0 {
        tri(mesh, a, b, c, paint);
    }
}

/// Appends a closed `sides`-sided frustum about `(x, z)` from radius `r0` at `low` to `r1` (zero
/// for a cone) at `high`, its first corner at angle `phase`.
pub(super) fn frustum(
    mesh: &mut OpenModelMesh,
    (x, z): (f32, f32),
    (r0, r1): (f32, f32),
    (low, high): (f32, f32),
    sides: usize,
    phase: f32,
    paint: Paint,
) {
    #[expect(clippy::cast_precision_loss, reason = "sides is small")]
    let ring = |segment: usize, radius: f32, y: f32| -> [f32; 3] {
        let angle = phase + core::f32::consts::TAU * segment as f32 / sides as f32;
        let (sin, cos) = angle.sin_cos();
        [x + radius * cos, y, z + radius * sin]
    };
    for segment in 0..sides {
        let next = (segment + 1) % sides;
        let (b0, b1) = (ring(segment, r0, low), ring(next, r0, low));
        let (t0, t1) = (ring(segment, r1, high), ring(next, r1, high));
        face(mesh, b0, t0, t1, paint);
        face(mesh, b0, t1, b1, paint);
        face(mesh, [x, low, z], b0, b1, paint);
        face(mesh, [x, high, z], t1, t0, paint);
    }
}

/// Appends a closed square frustum on `min.y..max.y`, its base `min..max` in plan and its top
/// inset by `inset` of the base on each side (0.5 for a pyramid).
pub(super) fn pyramid_frustum(
    mesh: &mut OpenModelMesh,
    min: [f32; 3],
    max: [f32; 3],
    inset: f32,
    paint: Paint,
) {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    let (dx, dz) = ((x1 - x0) * inset, (z1 - z0) * inset);
    hexahedron(
        mesh,
        |i, j, k| {
            let (grow_x, grow_z) = if j { (dx, dz) } else { (0.0, 0.0) };
            [
                if i { x1 - grow_x } else { x0 + grow_x },
                if j { y1 } else { y0 },
                if k { z1 - grow_z } else { z0 + grow_z },
            ]
        },
        paint,
    );
}

/// Appends a square pyramid with its base `min..max` in plan on `min.y` and its apex at `max.y`.
fn pyramid(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3], paint: Paint) {
    pyramid_frustum(mesh, min, max, 0.5, paint);
}

/// Appends a dome of `bands` bands about `(x, z)`, radius `radius` at `low`, rising `rise`.
fn dome(
    mesh: &mut OpenModelMesh,
    centre: (f32, f32),
    radius: f32,
    low: f32,
    rise: f32,
    paint: Paint,
) {
    const BANDS: usize = 4;
    for band in 0..BANDS {
        #[expect(clippy::cast_precision_loss, reason = "band is below 4")]
        let (a0, a1) = (
            core::f32::consts::FRAC_PI_2 * band as f32 / BANDS as f32,
            core::f32::consts::FRAC_PI_2 * (band + 1) as f32 / BANDS as f32,
        );
        let top = if band + 1 == BANDS {
            0.0
        } else {
            radius * a1.cos()
        };
        frustum(
            mesh,
            centre,
            (radius * a0.cos(), top),
            (low + rise * a0.sin(), low + rise * a1.sin()),
            12,
            0.0,
            paint,
        );
    }
}

/// The smooth pyramid: a stone pyramid with a pale capstone.
fn smooth_pyramid(mesh: &mut OpenModelMesh) {
    pyramid_frustum(mesh, [0.0; 3], [1.0, 0.92, 1.0], 0.46, WALL_TAN);
    pyramid(mesh, [0.46, 0.92, 0.46], [0.54, 1.0, 0.54], CREAM);
}

/// The stepped pyramid: six shrinking tiers under a shrine block.
fn stepped_pyramid(mesh: &mut OpenModelMesh) {
    for tier in 0..6u8 {
        let t = f32::from(tier);
        let inset = 0.06 * t;
        cuboid(
            mesh,
            [inset, 0.13 * t, inset],
            [1.0 - inset, 0.13 * (t + 1.0), 1.0 - inset],
            WALL_TAN,
        );
    }
    cuboid(mesh, [0.38, 0.78, 0.38], [0.62, 1.0, 0.62], WALL_BRICK);
}

/// The block arch: two piers and a lintel spanning `x`, open along `z`.
fn arch(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [0.24, 0.78, 1.0], WALL_WHITE);
    cuboid(mesh, [0.76, 0.0, 0.0], [1.0, 0.78, 1.0], WALL_WHITE);
    cuboid(mesh, [0.0, 0.78, 0.0], [1.0, 1.0, 1.0], WALL_WHITE);
}

/// The curved arch: a tapering steel curve in the `x`-`y` plane from foot to foot.
fn curved_arch(mesh: &mut OpenModelMesh) {
    const STEPS: usize = 16;
    #[expect(clippy::cast_precision_loss, reason = "step is at most 16")]
    let at = |step: usize| -> ([f32; 2], f32, f32) {
        let t = step as f32 / STEPS as f32;
        let angle = core::f32::consts::PI * (t - 0.5);
        let width = 0.07 - 0.04 * angle.cos();
        let depth = 0.5 - 0.25 * angle.cos();
        let x = 0.5 + (0.5 - width) * angle.sin();
        let y = (1.0 - width) * angle.cos().max(0.0).powf(0.7);
        ([x, y], width, depth)
    };
    let normal = |step: usize| -> [f32; 2] {
        let (before, _, _) = at(step.saturating_sub(1));
        let (after, _, _) = at((step + 1).min(STEPS));
        let (dx, dy) = (after[0] - before[0], after[1] - before[1]);
        let length = (dx * dx + dy * dy).sqrt().max(f32::EPSILON);
        [-dy / length, dx / length]
    };
    for step in 0..STEPS {
        let ends = [(at(step), normal(step)), (at(step + 1), normal(step + 1))];
        hexahedron(
            mesh,
            |i, j, k| {
                let (([x, y], width, depth), [nx, ny]) = if i { ends[1] } else { ends[0] };
                let s = if j { width } else { -width };
                let z = if k { 0.5 + depth } else { 0.5 - depth };
                [
                    (x + s * nx).clamp(0.0, 1.0),
                    (y + s * ny).clamp(0.0, 1.0),
                    z,
                ]
            },
            WALL_GREY,
        );
    }
    // Foot plates pin the footprint to the full `x` width, so the fitting never turns the arch.
    cuboid(mesh, [0.0, 0.0, 0.0], [0.1, 0.02, 1.0], WALL_GREY);
    cuboid(mesh, [0.9, 0.0, 0.0], [1.0, 0.02, 1.0], WALL_GREY);
}

/// The setback skyscraper: four shrinking tiers and a mast.
fn skyscraper(mesh: &mut OpenModelMesh) {
    for (inset, low, high) in [
        (0.0, 0.0, 0.55),
        (0.1, 0.55, 0.75),
        (0.2, 0.75, 0.87),
        (0.3, 0.87, 0.93),
    ] {
        cuboid(
            mesh,
            [inset, low, inset],
            [1.0 - inset, high, 1.0 - inset],
            WALL_GREY,
        );
    }
    cuboid(mesh, [0.46, 0.93, 0.46], [0.54, 1.0, 0.54], ROOF_DARK);
}

/// The spired skyscraper: a tapering shaft on a wide foot, ending in a needle.
fn spire_skyscraper(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.06, 1.0], ROOF_DARK);
    pyramid_frustum(mesh, [0.15, 0.06, 0.15], [0.85, 0.8, 0.85], 0.3, WALL_WHITE);
    pyramid(mesh, [0.36, 0.8, 0.36], [0.64, 1.0, 0.64], WALL_WHITE);
}

/// The twin skyscraper: two separate square towers along `x`, each with a roof block.
fn twin_skyscraper(mesh: &mut OpenModelMesh) {
    for (x0, x1, top) in [(0.0, 0.36, 0.97), (0.64, 1.0, 0.97)] {
        cuboid(mesh, [x0, 0.0, 0.0], [x1, top, 1.0], ROOF_DARK);
        cuboid(mesh, [x0 + 0.1, top, 0.3], [x1 - 0.1, 1.0, 0.7], WALL_GREY);
    }
}

/// The clock tower: a shaft, a wider clock stage and a pointed roof.
fn clock_tower(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.1, 0.0, 0.1], [0.9, 0.62, 0.9], WALL_TAN);
    cuboid(mesh, [0.0, 0.62, 0.0], [1.0, 0.76, 1.0], WALL_TAN);
    for (min, max) in [
        ([0.25, 0.64, -0.0], [0.75, 0.74, 0.02]),
        ([0.25, 0.64, 0.98], [0.75, 0.74, 1.0]),
        ([0.0, 0.64, 0.25], [0.02, 0.74, 0.75]),
        ([0.98, 0.64, 0.25], [1.0, 0.74, 0.75]),
    ] {
        cuboid(mesh, min, max, WALL_WHITE);
    }
    cuboid(mesh, [0.12, 0.76, 0.12], [0.88, 0.82, 0.88], WALL_TAN);
    pyramid(mesh, [0.12, 0.82, 0.12], [0.88, 1.0, 0.88], ROOF_DARK);
}

/// The round tower: a tapering drum with a wider gallery and lantern, on a plinth of `plinth`.
fn round_tower(mesh: &mut OpenModelMesh, plinth: f32) {
    frustum(
        mesh,
        (0.5, 0.5),
        (0.42, 0.3),
        (plinth, 0.86),
        12,
        0.0,
        WALL_WHITE,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.4, 0.4),
        (0.86, 0.9),
        12,
        0.0,
        WALL_GREY,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.22, 0.2),
        (0.9, 1.0),
        12,
        0.0,
        WALL_WHITE,
    );
    if plinth <= 0.0 {
        frustum(
            mesh,
            (0.5, 0.5),
            (0.5, 0.5),
            (0.0, 0.02),
            12,
            0.0,
            WALL_GREY,
        );
    }
}

/// The mound tower: a round tower on a broad rock mound.
fn mound_tower(mesh: &mut OpenModelMesh) {
    pyramid_frustum(mesh, [0.0, 0.0, 0.0], [1.0, 0.22, 1.0], 0.25, ISLAND_ROCK);
    frustum(
        mesh,
        (0.5, 0.5),
        (0.12, 0.09),
        (0.22, 0.9),
        12,
        0.0,
        WALL_WHITE,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.13, 0.13),
        (0.9, 0.94),
        12,
        0.0,
        WALL_GREY,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.07, 0.06),
        (0.94, 1.0),
        12,
        0.0,
        WALL_WHITE,
    );
}

/// The domed tower: a round drum under a tall dome.
fn dome_tower(mesh: &mut OpenModelMesh) {
    frustum(mesh, (0.5, 0.5), (0.5, 0.5), (0.0, 0.6), 12, 0.0, WALL_GREY);
    dome(mesh, (0.5, 0.5), 0.5, 0.6, 0.4, WALL_WHITE);
}

/// The observatory: a square block with a dome on top.
fn observatory(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.45, 1.0], WALL_GREY);
    dome(mesh, (0.5, 0.5), 0.4, 0.45, 0.55, WALL_WHITE);
}

/// The domed hall: a square hall under a central dome, a slender tower at each corner.
fn dome_hall(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.12, 0.0, 0.12], [0.88, 0.45, 0.88], WALL_WHITE);
    frustum(
        mesh,
        (0.5, 0.5),
        (0.26, 0.26),
        (0.45, 0.55),
        12,
        0.0,
        WALL_WHITE,
    );
    dome(mesh, (0.5, 0.5), 0.26, 0.55, 0.37, WALL_WHITE);
    cuboid(mesh, [0.48, 0.92, 0.48], [0.52, 1.0, 0.52], HANGAR_OLIVE);
    for (x, z) in [(0.05, 0.06), (0.95, 0.06), (0.05, 0.94), (0.95, 0.94)] {
        frustum(mesh, (x, z), (0.05, 0.05), (0.0, 0.7), 8, 0.0, WALL_WHITE);
        frustum(mesh, (x, z), (0.05, 0.0), (0.7, 0.82), 8, 0.0, WALL_WHITE);
    }
}

/// The column hall: a plinth, a row of columns on each side and a flat roof slab.
fn column_hall(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.12, 1.0], WALL_GREY);
    cuboid(mesh, [0.2, 0.12, 0.2], [0.8, 0.82, 0.8], WALL_GREY);
    for k in 0..6u8 {
        let x = 0.08 + 0.168 * f32::from(k);
        for z in [0.08, 0.92] {
            frustum(
                mesh,
                (x, z),
                (0.045, 0.045),
                (0.12, 0.82),
                8,
                0.0,
                WALL_WHITE,
            );
        }
    }
    cuboid(mesh, [0.0, 0.82, 0.0], [1.0, 1.0, 1.0], WALL_WHITE);
}

/// The hall with a tower: a long gabled hall and a tapered tower at one end.
fn tower_hall(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [0.7, 0.55, 1.0], WALL_GREY);
    super::gable_roof(mesh, [0.0, 0.55, 0.0], [0.7, 0.75, 1.0], ROOF_DARK);
    pyramid_frustum(mesh, [0.74, 0.0, 0.3], [1.0, 0.9, 0.7], 0.4, HANGAR_OLIVE);
    pyramid(mesh, [0.84, 0.9, 0.47], [0.9, 1.0, 0.53], HANGAR_OLIVE);
}

/// The hall with a pool: a tall hall beside a low pool basin, a roof block and a mast.
fn pool_hall(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [0.62, 0.6, 1.0], WALL_GREY);
    cuboid(mesh, [0.62, 0.0, 0.0], [1.0, 0.08, 1.0], WALL_WHITE);
    cuboid(mesh, [0.66, 0.08, 0.1], [0.96, 0.1, 0.9], CREAM);
    cuboid(mesh, [0.2, 0.6, 0.3], [0.42, 0.68, 0.7], WALL_WHITE);
    cuboid(mesh, [0.3, 0.68, 0.48], [0.32, 1.0, 0.52], HANGAR_OLIVE);
}

/// The temple: three stepped tiers and a gabled shrine on top.
fn temple(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.35, 1.0], WALL_TAN);
    cuboid(mesh, [0.15, 0.35, 0.1], [0.85, 0.6, 0.9], WALL_TAN);
    cuboid(mesh, [0.35, 0.6, 0.25], [0.65, 0.82, 0.75], WALL_TAN);
    super::gable_roof(mesh, [0.35, 0.82, 0.25], [0.65, 1.0, 0.75], ROOF_RED);
}

/// The pagoda: a walled base and three shrinking tiers, each under a flared hipped roof.
fn pagoda(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.1, 0.0, 0.1], [0.9, 0.3, 0.9], WALL_BRICK);
    pyramid_frustum(mesh, [0.0, 0.3, 0.0], [1.0, 0.42, 1.0], 0.3, GRASS);
    cuboid(mesh, [0.25, 0.42, 0.25], [0.75, 0.62, 0.75], GRASS);
    pyramid_frustum(mesh, [0.12, 0.62, 0.12], [0.88, 0.74, 0.88], 0.3, GRASS);
    cuboid(mesh, [0.35, 0.74, 0.35], [0.65, 0.84, 0.65], GRASS);
    pyramid(mesh, [0.22, 0.84, 0.22], [0.78, 1.0, 0.78], GRASS);
}

/// The stadium: an oval ring of raked stands around an open pitch.
fn stadium(mesh: &mut OpenModelMesh) {
    const SEGMENTS: usize = 16;
    #[expect(clippy::cast_precision_loss, reason = "segment is at most 16")]
    let at = |segment: usize, inner: bool| -> [f32; 2] {
        let angle = core::f32::consts::TAU * segment as f32 / SEGMENTS as f32;
        let (sin, cos) = angle.sin_cos();
        let scale = if inner { 0.62 } else { 1.0 };
        [0.5 + 0.5 * scale * cos, 0.5 + 0.5 * scale * sin]
    };
    for segment in 0..SEGMENTS {
        let next = segment + 1;
        hexahedron(
            mesh,
            |i, j, k| {
                let [x, z] = at(if k { segment } else { next }, !i);
                let y = match (j, i) {
                    (false, _) => 0.0,
                    (true, false) => 0.35,
                    (true, true) => 1.0,
                };
                [x, y, z]
            },
            WALL_GREY,
        );
    }
    cuboid(mesh, [0.25, 0.0, 0.25], [0.75, 0.02, 0.75], GRASS);
}

/// The pentagonal ring: five low trapezoid blocks around an open court.
fn pentagon_ring(mesh: &mut OpenModelMesh) {
    let at = |corner: usize, inner: bool| -> [f32; 2] {
        #[expect(clippy::cast_precision_loss, reason = "corner is at most 5")]
        let angle = -core::f32::consts::FRAC_PI_2 + core::f32::consts::TAU * corner as f32 / 5.0;
        let (sin, cos) = angle.sin_cos();
        let radius = if inner { 0.3 } else { 0.5 };
        [0.5 + radius * cos, 0.5 + radius * sin]
    };
    for corner in 0..5 {
        hexahedron(
            mesh,
            |i, j, k| {
                let [x, z] = at(if k { corner } else { corner + 1 }, !i);
                [x, if j { 1.0 } else { 0.0 }, z]
            },
            WALL_GREY,
        );
    }
    cuboid(mesh, [0.38, 0.0, 0.38], [0.62, 0.1, 0.62], GRASS);
}

/// The drum: an eight-sided crown on a wide brim.
fn drum(mesh: &mut OpenModelMesh) {
    let phase = core::f32::consts::PI / 8.0;
    let r = 0.5 / phase.cos();
    frustum(mesh, (0.5, 0.5), (r, r), (0.0, 0.2), 8, phase, ROOF_DARK);
    frustum(
        mesh,
        (0.5, 0.5),
        (0.36, 0.34),
        (0.2, 0.55),
        8,
        phase,
        WALL_BRICK,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.34, 0.3),
        (0.55, 1.0),
        8,
        phase,
        WALL_BRICK,
    );
}

/// The fountain: a round basin, a stem and a flared bowl under a block.
fn fountain(mesh: &mut OpenModelMesh) {
    frustum(
        mesh,
        (0.5, 0.5),
        (0.5, 0.5),
        (0.0, 0.22),
        12,
        0.0,
        WALL_GREY,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.1, 0.48),
        (0.22, 0.62),
        12,
        0.0,
        ROOF_DARK,
    );
    cuboid(mesh, [0.3, 0.62, 0.3], [0.7, 1.0, 0.7], WALL_TAN);
}

/// The butte: a steep rock mesa with a darker crater floor on top.
fn butte(mesh: &mut OpenModelMesh) {
    let phase = core::f32::consts::PI / 8.0;
    let r = 0.5 / phase.cos();
    frustum(
        mesh,
        (0.5, 0.5),
        (r, 0.3),
        (0.0, 0.96),
        8,
        phase,
        ISLAND_ROCK,
    );
    frustum(
        mesh,
        (0.5, 0.5),
        (0.24, 0.2),
        (0.96, 1.0),
        8,
        phase,
        ROOF_DARK,
    );
}

/// The standing stones: three upright slabs along `x`.
fn stones(mesh: &mut OpenModelMesh) {
    for (x0, x1, top) in [(0.0, 0.28, 0.85), (0.36, 0.64, 1.0), (0.72, 1.0, 0.75)] {
        cuboid(mesh, [x0, 0.0, 0.0], [x1, top, 1.0], ISLAND_ROCK);
    }
}

/// The carved head: a tall block head with a jutting brow and nose on a short neck.
fn head(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.1, 0.0, 0.1], [0.9, 0.2, 0.7], ISLAND_ROCK);
    cuboid(mesh, [0.0, 0.2, 0.0], [1.0, 0.9, 0.7], ISLAND_ROCK);
    cuboid(mesh, [0.05, 0.9, 0.05], [0.95, 1.0, 0.65], ISLAND_ROCK);
    cuboid(mesh, [0.35, 0.45, 0.7], [0.65, 0.75, 1.0], ISLAND_ROCK);
}

/// The statue: a stepped pedestal, a robed figure and a raised arm.
fn statue(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.12, 1.0], WALL_GREY);
    pyramid_frustum(
        mesh,
        [0.15, 0.12, 0.15],
        [0.85, 0.42, 0.85],
        0.15,
        WALL_GREY,
    );
    frustum(mesh, (0.5, 0.5), (0.2, 0.13), (0.42, 0.82), 10, 0.0, GRASS);
    frustum(mesh, (0.5, 0.5), (0.07, 0.07), (0.82, 0.9), 8, 0.0, GRASS);
    beam(
        mesh,
        [0.6, 0.78, 0.5],
        [0.66, 0.97, 0.5],
        [0.0, 0.0, 1.0],
        0.035,
        GRASS,
    );
    cuboid(mesh, [0.62, 0.97, 0.47], [0.69, 1.0, 0.53], YOLK);
}

/// The sitting dog: haunches, chest, head and ears, facing `+z` before [`turned`] lays it
/// along `x`, so a box long in `z` turns it back.
fn dog(mesh: &mut OpenModelMesh) {
    turned(mesh, [0.1, 0.0, 0.0], [0.9, 0.4, 0.55], WALL_WHITE);
    turned(mesh, [0.2, 0.0, 0.55], [0.8, 0.65, 0.8], WALL_WHITE);
    turned(mesh, [0.25, 0.6, 0.55], [0.75, 0.9, 1.0], WALL_WHITE);
    turned(mesh, [0.25, 0.9, 0.6], [0.38, 1.0, 0.72], WALL_WHITE);
    turned(mesh, [0.62, 0.9, 0.6], [0.75, 1.0, 0.72], WALL_WHITE);
    turned(mesh, [0.0, 0.0, 0.1], [0.1, 0.25, 0.5], WALL_WHITE);
    turned(mesh, [0.9, 0.0, 0.1], [1.0, 0.25, 0.5], WALL_WHITE);
}

/// The sphinx: a long lying body with forepaws reaching `+z` and a raised head, laid along `x`
/// by [`turned`] like the dog.
fn sphinx(mesh: &mut OpenModelMesh) {
    turned(mesh, [0.15, 0.0, 0.0], [0.85, 0.45, 0.65], WALL_TAN);
    turned(mesh, [0.0, 0.0, 0.62], [0.32, 0.2, 1.0], WALL_TAN);
    turned(mesh, [0.68, 0.0, 0.62], [1.0, 0.2, 1.0], WALL_TAN);
    turned(mesh, [0.25, 0.0, 0.55], [0.75, 0.7, 0.8], WALL_TAN);
    turned(mesh, [0.3, 0.7, 0.58], [0.7, 1.0, 0.85], WALL_TAN);
}

/// Appends the box `min..max` turned a quarter about `+y` so its `+z` faces `-x`: a figure
/// authored long in `z` comes out long in `x`, which the fitting turns along a box's long axis.
fn turned(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3], paint: Paint) {
    cuboid(
        mesh,
        [1.0 - max[2], min[1], min[0]],
        [1.0 - min[2], max[1], max[0]],
        paint,
    );
}

/// The cafe: a low pavilion with a flat roof and striped awnings over a terrace.
fn cafe(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.08, 1.0], WALL_GREY);
    cuboid(mesh, [0.15, 0.08, 0.2], [0.85, 0.75, 0.8], WALL_WHITE);
    cuboid(mesh, [0.1, 0.75, 0.15], [0.9, 0.85, 0.85], ROOF_RED);
    for (x0, x1, paint) in [
        (0.0, 0.33, ROOF_RED),
        (0.33, 0.67, WALL_WHITE),
        (0.67, 1.0, ROOF_RED),
    ] {
        hexahedron(
            mesh,
            |i, j, k| {
                let x = if i { x1 } else { x0 };
                let z = if k { 1.0 } else { 0.8 };
                let y = match (j, k) {
                    (false, _) => 0.55,
                    (true, false) => 0.75,
                    (true, true) => 0.6,
                };
                [x, if j { y } else { y - 0.05 }, z]
            },
            paint,
        );
    }
    cuboid(mesh, [0.4, 0.85, 0.4], [0.6, 1.0, 0.6], WALL_WHITE);
}

/// The oil platform: four legs under a deck, with a derrick and a block of quarters on top.
fn oil_platform(mesh: &mut OpenModelMesh) {
    for x in [0.08, 0.92] {
        for z in [0.1, 0.9] {
            frustum(mesh, (x, z), (0.06, 0.06), (0.0, 0.45), 8, 0.0, ROOF_DARK);
        }
    }
    cuboid(mesh, [0.0, 0.45, 0.0], [1.0, 0.52, 1.0], WALL_GREY);
    cuboid(mesh, [0.05, 0.52, 0.1], [0.4, 0.68, 0.55], WALL_WHITE);
    pyramid_frustum(mesh, [0.55, 0.52, 0.35], [0.85, 0.96, 0.65], 0.4, STEEL_RED);
    cuboid(mesh, [0.69, 0.96, 0.49], [0.71, 1.0, 0.51], STEEL_RED);
}

/// The shells: two tilted pointed shells in a row along `x`, opening toward `+z`.
fn shells(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.1, 1.0], WALL_GREY);
    for (x0, x1, top) in [(0.02, 0.49, 1.0), (0.51, 0.98, 0.9)] {
        hexahedron(
            mesh,
            |i, j, k| {
                let x = if i { x1 } else { x0 };
                let (y, z) = match (j, k) {
                    (false, false) => (0.1, 0.1),
                    (false, true) => (0.1, 0.9),
                    (true, false) => (top, 0.2),
                    (true, true) => (0.1 + (top - 0.1) * 0.3, 0.98),
                };
                [x, y, z]
            },
            WALL_WHITE,
        );
    }
}

/// A seeded ruin: a ring of broken walls whose sections stand at uneven heights with gaps, at
/// least one corner standing full height, on a dark floor.
fn ruin(mesh: &mut OpenModelMesh, seed: u32) {
    const THICK: f32 = 0.12;
    const SECTIONS: u8 = 4;
    let paint = if seed.is_multiple_of(2) {
        WALL_GREY
    } else {
        WALL_TAN
    };
    let roll = |wall: u32, section: u32| -> f32 {
        let mut h = seed
            .wrapping_mul(0x9E37_79B9)
            .wrapping_add(wall.wrapping_mul(0x85EB_CA6B))
            .wrapping_add(section.wrapping_mul(0xC2B2_AE35));
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        #[expect(clippy::cast_precision_loss, reason = "a 16-bit roll")]
        let unit = (h & 0xFFFF) as f32 / 65535.0;
        unit
    };
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.03, 1.0], ROOF_DARK);
    for wall in 0..4u32 {
        for section in 0..SECTIONS {
            let r = roll(wall, u32::from(section));
            let corner = section == 0 && wall == 0;
            if !corner && r < 0.2 {
                continue;
            }
            let height = if corner { 1.0 } else { 0.3 + 0.7 * r };
            let a = f32::from(section) / f32::from(SECTIONS);
            let b = f32::from(section + 1) / f32::from(SECTIONS);
            let (min, max) = match wall {
                0 => ([a, 0.03, 0.0], [b, height, THICK]),
                1 => ([a, 0.03, 1.0 - THICK], [b, height, 1.0]),
                2 => (
                    [0.0, 0.03, a.max(THICK)],
                    [THICK, height, b.min(1.0 - THICK)],
                ),
                _ => (
                    [1.0 - THICK, 0.03, a.max(THICK)],
                    [1.0, height, b.min(1.0 - THICK)],
                ),
            };
            if max[2] > min[2] {
                cuboid(mesh, min, max, paint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for corner in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
            for i in 0..3 {
                lo[i] = lo[i].min(corner[i]);
                hi[i] = hi[i].max(corner[i]);
            }
        }
        (lo, hi)
    }

    #[test]
    fn each_landmark_stands_on_the_ground_and_fills_its_footprint() {
        for &name in super::super::GENERATORS
            .iter()
            .filter(|name| name.starts_with("landmark:") && **name != "landmark:alcatraz")
        {
            let mesh = mesh(name).expect("a landmark name has a mesh");
            let (lo, hi) = bounds(&mesh);
            assert!(lo[1].abs() < 1e-4, "{name}: base at y = 0, not {}", lo[1]);
            assert!(hi[1] > 0.95, "{name}: reaches the box top, not {}", hi[1]);
            for axis in [0, 2] {
                assert!(
                    hi[axis] - lo[axis] >= 0.9,
                    "{name}: footprint spans {} on axis {axis}",
                    hi[axis] - lo[axis]
                );
            }
        }
    }

    #[test]
    fn each_landmark_is_at_least_as_long_in_x_as_in_z() {
        // The fitting turns a mesh whose `z` is longer; landmarks are authored long in `x`.
        for &name in super::super::GENERATORS
            .iter()
            .filter(|n| n.starts_with("landmark:") && **n != "landmark:alcatraz")
        {
            let (lo, hi) = bounds(&mesh(name).expect("landmark"));
            assert!(hi[0] - lo[0] >= hi[2] - lo[2], "{name} is longer in z");
        }
    }

    #[test]
    fn the_figures_lie_along_x() {
        // Their heads sit off-centre along their length, so a head far from 0.5 in x shows the
        // figure was laid along x, which the fitting turns into a box long in z.
        for name in ["landmark:figure:dog", "landmark:figure:sphinx"] {
            let head: Vec<[f32; 3]> = mesh(name)
                .expect("figure")
                .triangles
                .iter()
                .flat_map(|(t, _)| t.iter().copied())
                .filter(|c| c[1] > 0.9)
                .collect();
            #[expect(clippy::cast_precision_loss, reason = "a few dozen corners")]
            let n = head.len() as f32;
            let x = head.iter().map(|c| c[0]).sum::<f32>() / n;
            let z = head.iter().map(|c| c[2]).sum::<f32>() / n;
            assert!(
                (x - 0.5).abs() > (z - 0.5).abs(),
                "{name}: head at x {x}, z {z}"
            );
        }
    }

    #[test]
    fn the_twin_skyscraper_has_two_separate_towers() {
        let mesh = mesh("landmark:skyscraper:twin").expect("twin");
        let in_gap = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .any(|c| (0.37..0.63).contains(&c[0]) && c[1] > 0.0);
        assert!(!in_gap, "nothing stands between the towers");
    }

    #[test]
    fn a_stadium_is_open_in_the_middle() {
        let mesh = mesh("landmark:stadium").expect("stadium");
        let high_middle = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .any(|c| (0.3..0.7).contains(&c[0]) && (0.3..0.7).contains(&c[2]) && c[1] > 0.05);
        assert!(!high_middle, "the pitch is open to the sky");
    }

    #[test]
    fn the_oil_platform_stands_on_legs() {
        let mesh = mesh("landmark:platform:oil").expect("oil platform");
        let under_middle = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .any(|c| (0.2..0.8).contains(&c[0]) && (0.2..0.8).contains(&c[2]) && c[1] < 0.44);
        assert!(!under_middle, "open below the deck between its legs");
    }

    #[test]
    fn an_unknown_ruin_seed_has_no_mesh() {
        assert!(mesh("landmark:ruin:7").is_none());
        assert!(mesh("landmark:nothing").is_none());
    }
}
