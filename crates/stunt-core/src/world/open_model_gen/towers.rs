//! Generators for the tall lattice structures of issue #2274 (the tower crane, the red-and-white radio mast and the
//! Eiffel-type tower) and the playground props of issue #2275 (the swing set and the seesaw), each a clean-room mesh
//! named by its form in a unit box on `y = 0`.
//!
//! The crane's jib runs along x (drawn toward `+x`, then mirrored so it ends toward `-x`, as the game's shape shows in
//! `prop-sheet`): the game's crane box is long in `z`, and the fitter turns a mesh whose long axis
//! differs from the box's.

use super::{
    OpenModelMesh, Paint, STEEL_RED, WALL_GREY, WALL_TAN, WALL_WHITE, bar, cuboid, gable_roof,
};

/// The mast's beacon: the effect ramp's orange end, which the island recolour leaves alone.
const BEACON: Paint = Paint {
    base: 201,
    dim: 0,
    bright: 0,
};

/// The swing seats: the brick ramp's dark browns.
const SEAT: Paint = Paint {
    base: 144,
    dim: 0,
    bright: 3,
};

/// The seesaw's plank: the grey ramp's darker levels.
const PLANK: Paint = Paint {
    base: 32,
    dim: 2,
    bright: 10,
};

/// The generator names this module knows.
#[cfg(test)]
const NAMES: &[&str] = &[
    "crane:tower",
    "mast:radio",
    "tower:eiffel",
    "swing:set",
    "seesaw",
];

/// The mesh for the tower generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    match name {
        "crane:tower" => {
            crane(&mut mesh);
            mirror_x(&mut mesh);
        }
        "mast:radio" => mast(&mut mesh),
        "tower:eiffel" => eiffel(&mut mesh),
        "swing:set" => swing_set(&mut mesh),
        "seesaw" => seesaw(&mut mesh),
        _ => return None,
    }
    Some(mesh)
}

/// Appends `part` to `mesh` with each corner moved by `f`, which must keep the part's handedness.
fn append_moved(mesh: &mut OpenModelMesh, part: OpenModelMesh, f: impl Fn([f32; 3]) -> [f32; 3]) {
    for ([a, b, c], paint) in part.triangles {
        mesh.triangles.push(([f(a), f(b), f(c)], paint));
    }
}

/// Mirrors `mesh` across `x = 0.5`, keeping its faces facing outward.
fn mirror_x(mesh: &mut OpenModelMesh) {
    for ([a, b, c], _) in &mut mesh.triangles {
        for corner in [&mut *a, &mut *b, &mut *c] {
            corner[0] = 1.0 - corner[0];
        }
        core::mem::swap(b, c);
    }
}

/// A square lattice section of four corner legs between half-widths `lo` and `hi` of the centre (0.5, 0.5),
/// from `y0` to `y1`, with an X of braces on each face.
fn section(
    mesh: &mut OpenModelMesh,
    (y0, lo): (f32, f32),
    (y1, hi): (f32, f32),
    leg: f32,
    paint: Paint,
) {
    let corner = |half: f32, sx: f32, sz: f32| [0.5 + sx * half, 0.5 + sz * half];
    let at = |half: f32, y: f32, (sx, sz): (f32, f32)| {
        let [x, z] = corner(half, sx, sz);
        [x, y, z]
    };
    let signs = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for s in signs {
        bar(mesh, at(lo, y0, s), at(hi, y1, s), leg, paint);
    }
    for (a, b) in signs.iter().zip(signs.iter().cycle().skip(1)) {
        bar(mesh, at(lo, y0, *a), at(hi, y1, *b), leg / 2.0, paint);
        bar(mesh, at(lo, y0, *b), at(hi, y1, *a), leg / 2.0, paint);
    }
}

/// The tower crane: a square grey lattice mast, a triangular lattice jib out along x (mirrored to `-x` by `mesh`) with a short counter-jib,
/// and a red pennant on a pole above the mast's head.
fn crane(m: &mut OpenModelMesh) {
    // Drawn with the mast at x 0-0.25 and the jib toward +x; `mesh` mirrors it. The mast fills the whole of z; the box's x is the game's long axis.
    let (mast_x, head) = (0.25f32, 0.8f32);
    let leg = 0.02;
    // Four legs and the X-braces of each of three storeys, in the mast's own x-z footprint.
    let (x0, z0, z1) = (0.02, 0.02, 0.98);
    let x1 = mast_x - 0.02;
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
        cuboid(
            m,
            [x - leg / 2.0, 0.0, z - leg / 2.0],
            [x + leg / 2.0, head, z + leg / 2.0],
            WALL_GREY,
        );
    }
    let storeys = [0.0, 0.2, 0.4, 0.6, 0.8];
    for (&a, &b) in storeys.iter().zip(storeys.iter().skip(1)) {
        for (px, qx, z) in [(x0, x1, z0), (x0, x1, z1)] {
            bar(m, [px, a, z], [qx, b, z], leg / 2.0, WALL_GREY);
            bar(m, [qx, a, z], [px, b, z], leg / 2.0, WALL_GREY);
        }
        for (x, p, q) in [(x0, z0, z1), (x1, z0, z1)] {
            bar(m, [x, a, p], [x, b, q], leg / 2.0, WALL_GREY);
            bar(m, [x, a, q], [x, b, p], leg / 2.0, WALL_GREY);
        }
        cuboid(
            m,
            [x0, b - leg / 2.0, z0],
            [x1, b + leg / 2.0, z1],
            WALL_GREY,
        );
    }
    // The jib: a top chord along x, a lower chord rising to meet it at the tip, and zig-zag members between.
    let (jz0, jz1) = (0.45, 0.55);
    for (a, b) in [(jz0, jz0 + 0.02), (jz1 - 0.02, jz1)] {
        cuboid(m, [mast_x, 0.78, a], [1.0, 0.8, b], WALL_GREY);
    }
    cuboid(m, [mast_x, 0.55, 0.49], [0.3, 0.58, 0.51], WALL_GREY);
    bar(
        m,
        [mast_x, 0.55, 0.5],
        [0.98, 0.78, 0.5],
        leg / 2.0,
        WALL_GREY,
    );
    let ribs = [0.3, 0.45, 0.6, 0.75, 0.9];
    for (&from, &to) in ribs.iter().zip(ribs.iter().skip(1)) {
        let low = |x: f32| 0.55 + (x - mast_x) / (0.98 - mast_x) * 0.23;
        bar(
            m,
            [from, low(from), 0.5],
            [to, 0.78, 0.5],
            leg / 2.0,
            WALL_GREY,
        );
    }
    for x in ribs {
        let low = 0.55 + (x - mast_x) / (0.98 - mast_x) * 0.23;
        bar(m, [x, low, 0.5], [x, 0.78, 0.5], leg / 2.0, WALL_GREY);
    }
    // The pennant: a pole on the mast's outer edge and a red flag of two steps pointing along the jib.
    cuboid(m, [0.01, head, 0.49], [0.03, 1.0, 0.51], WALL_GREY);
    cuboid(m, [0.03, 0.9, 0.49], [0.11, 1.0, 0.51], STEEL_RED);
    cuboid(m, [0.11, 0.93, 0.49], [0.18, 0.97, 0.51], STEEL_RED);
}

/// The radio mast: a tapering four-leg lattice in red and white bands, an orange beacon on its tip.
fn mast(m: &mut OpenModelMesh) {
    let bands = [
        (0.0, 0.5, 0.25, 0.32, STEEL_RED),
        (0.25, 0.32, 0.5, 0.24, WALL_WHITE),
        (0.5, 0.24, 0.75, 0.15, STEEL_RED),
        (0.75, 0.15, 0.88, 0.08, WALL_WHITE),
    ];
    for (y0, lo, y1, hi, paint) in bands {
        section(m, (y0, lo - 0.02), (y1, hi - 0.02), 0.04, paint);
        cuboid(
            m,
            [0.5 - hi, y1 - 0.01, 0.5 - hi],
            [0.5 + hi, y1 + 0.01, 0.5 + hi],
            paint,
        );
    }
    cuboid(m, [0.46, 0.88, 0.46], [0.54, 0.9, 0.54], WALL_WHITE);
    cuboid(m, [0.47, 0.9, 0.47], [0.53, 1.0, 0.53], BEACON);
}

/// The Eiffel-type tower: four legs flaring out over their feet, a platform where the arches meet, a
/// narrower second stage with a platform, a slim shaft and a spire.
fn eiffel(m: &mut OpenModelMesh) {
    // (height, half-width of the leg centres) along the curve of one leg.
    let profile = [
        (0.0, 0.4),
        (0.07, 0.36),
        (0.14, 0.32),
        (0.21, 0.28),
        (0.34, 0.2),
        (0.48, 0.13),
        (0.62, 0.095),
        (0.8, 0.06),
    ];
    let signs = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for (&a, &b) in profile.iter().zip(profile.iter().skip(1)) {
        let side = 0.16 - 0.14 * a.0;
        for (sx, sz) in signs {
            bar(
                m,
                [0.5 + sx * a.1, a.0, 0.5 + sz * a.1],
                [0.5 + sx * b.1, b.0, 0.5 + sz * b.1],
                side,
                WALL_GREY,
            );
        }
    }
    // The platforms, then the shaft and spire above the second stage.
    for (y, half, thick) in [(0.21, 0.34, 0.03), (0.48, 0.19, 0.025), (0.8, 0.1, 0.02)] {
        cuboid(
            m,
            [0.5 - half, y - thick / 2.0, 0.5 - half],
            [0.5 + half, y + thick / 2.0, 0.5 + half],
            WALL_GREY,
        );
    }
    bar(m, [0.5, 0.485, 0.5], [0.5, 0.62, 0.5], 0.16, WALL_GREY);
    bar(m, [0.5, 0.62, 0.5], [0.5, 0.79, 0.5], 0.12, WALL_GREY);
    bar(m, [0.5, 0.81, 0.5], [0.5, 0.9, 0.5], 0.05, WALL_GREY);
    bar(m, [0.5, 0.9, 0.5], [0.5, 1.0, 0.5], 0.025, WALL_GREY);
}

/// The swing set: an A-frame of tan legs at each end of x, a top bar between them, and three dark seats on thin
/// hangers, as the game's 0x3F42 shows.
fn swing_set(m: &mut OpenModelMesh) {
    for x in [0.02, 0.98] {
        for z in [0.03, 0.97] {
            bar(m, [x, 0.0, z], [x, 0.97, 0.5], 0.03, WALL_TAN);
        }
    }
    cuboid(m, [0.0, 0.95, 0.47], [1.0, 1.0, 0.53], WALL_TAN);
    for centre in [0.18, 0.5, 0.82] {
        cuboid(
            m,
            [centre - 0.11, 0.24, 0.4],
            [centre + 0.11, 0.27, 0.6],
            SEAT,
        );
        for x in [centre - 0.1, centre + 0.1] {
            cuboid(
                m,
                [x - 0.004, 0.27, 0.496],
                [x + 0.004, 0.95, 0.504],
                WALL_GREY,
            );
        }
    }
}

/// The seesaw: a grey footing block, a grey wedge pivot across it, and a darker plank tilted about 25 degrees in the box
/// (about 15 once fitted to the game's long, low box) with a handle at each end, as the game's 0x404F shows.
fn seesaw(m: &mut OpenModelMesh) {
    cuboid(m, [0.0, 0.0, 0.0], [0.92, 0.33, 1.0], WALL_GREY);
    // The pivot: a gable whose ridge runs along x, turned so it runs along z.
    let mut wedge = OpenModelMesh::default();
    gable_roof(&mut wedge, [0.33, 0.33, 0.25], [0.67, 0.67, 0.7], WALL_GREY);
    for ([_, b, c], _) in &mut wedge.triangles {
        // Swapping x and z mirrors the part, so swap two corners to keep it facing out.
        core::mem::swap(b, c);
    }
    append_moved(m, wedge, |[x, y, z]| [z, y, x]);
    // The plank and its handles, drawn flat on y = 0 and sheared onto the tilt.
    let tilt = |[x, y, z]: [f32; 3]| [x, y + 0.87 - 0.42 * x, z];
    let mut plank = OpenModelMesh::default();
    cuboid(&mut plank, [0.0, 0.0, 0.33], [1.0, 0.06, 0.67], PLANK);
    for (x0, x1) in [(0.0, 0.03), (0.97, 1.0)] {
        cuboid(&mut plank, [x0, 0.06, 0.4], [x1, 0.12, 0.6], PLANK);
    }
    append_moved(m, plank, tilt);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corners(name: &str) -> Vec<[f32; 3]> {
        mesh(name)
            .expect("a tower")
            .triangles
            .iter()
            .flat_map(|(c, _)| c.iter().copied())
            .collect()
    }

    #[test]
    fn every_tower_name_is_a_listed_generator_with_a_mesh() {
        for &name in NAMES {
            assert!(super::super::GENERATORS.contains(&name), "{name} is listed");
            assert!(mesh(name).is_some(), "{name} has a mesh");
        }
    }

    #[test]
    fn the_crane_jib_reaches_out_above_its_mast() {
        assert!(
            corners("crane:tower")
                .iter()
                .any(|c| c[0] < 0.05 && c[1] > 0.7 && c[1] < 0.85),
            "the jib's tip is at the far -x end, below the pennant pole's top"
        );
    }

    #[test]
    fn the_mast_is_red_banded_and_tapers() {
        let mesh = mesh("mast:radio").expect("a mast");
        assert!(
            mesh.triangles
                .iter()
                .any(|(_, p)| (STEEL_RED.base..STEEL_RED.base + 16).contains(p)),
            "red bands"
        );
        let width_at = |lo: f32, hi: f32| {
            let xs: Vec<f32> = corners("mast:radio")
                .iter()
                .filter(|c| c[1] > lo && c[1] < hi)
                .map(|c| c[0])
                .collect();
            let max = xs.iter().copied().fold(0.0, f32::max);
            let min = xs.iter().copied().fold(1.0, f32::min);
            max - min
        };
        assert!(width_at(-0.01, 0.1) > 1.5 * width_at(0.7, 0.8));
    }

    #[test]
    fn the_eiffel_tower_is_wider_at_its_feet_than_at_the_second_stage() {
        let span = |lo: f32, hi: f32| {
            let xs: Vec<f32> = corners("tower:eiffel")
                .iter()
                .filter(|c| c[1] > lo && c[1] < hi)
                .map(|c| c[0])
                .collect();
            xs.iter().copied().fold(0.0, f32::max) - xs.iter().copied().fold(1.0, f32::min)
        };
        assert!(span(-0.01, 0.1) > 2.0 * span(0.5, 0.6));
    }

    #[test]
    fn the_swing_set_hangs_three_seats_low_under_a_top_bar() {
        let mesh = mesh("swing:set").expect("a swing set");
        let seat_tops: Vec<f32> = mesh
            .triangles
            .iter()
            .filter(|(_, p)| (SEAT.base..SEAT.base + 16).contains(p))
            .flat_map(|(c, _)| c.iter().map(|v| v[1]))
            .collect();
        assert!(
            !seat_tops.is_empty() && seat_tops.iter().all(|&y| y < 0.3),
            "low dark seats"
        );
        assert!(
            corners("swing:set")
                .iter()
                .any(|c| c[0] < 0.01 && c[1] > 0.99),
            "the top bar spans the box"
        );
    }

    #[test]
    fn the_seesaw_plank_tilts_from_high_to_low() {
        let top_at = |lo: f32, hi: f32| {
            corners("seesaw")
                .iter()
                .filter(|c| c[0] >= lo && c[0] <= hi)
                .map(|c| c[1])
                .fold(0.0, f32::max)
        };
        assert!(top_at(0.0, 0.05) > 0.9, "the high end");
        assert!(top_at(0.93, 1.0) < 0.6, "the low end");
    }

    #[test]
    fn no_tower_is_drawn_in_the_dark_roof_paint() {
        for &name in NAMES {
            let mesh = mesh(name).expect("a tower");
            assert!(
                mesh.triangles.iter().all(|(_, p)| *p >= 16),
                "{name} avoids the dark tripod's paint"
            );
        }
    }
}
