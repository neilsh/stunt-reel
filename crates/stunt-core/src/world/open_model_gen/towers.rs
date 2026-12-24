//! Generators for the playground props of issue #2275 (the swing set and the seesaw), each a clean-room mesh named by
//! its form in a unit box on `y = 0`.

use super::{OpenModelMesh, Paint, WALL_GREY, WALL_TAN, bar, cuboid, gable_roof};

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
const NAMES: &[&str] = &["swing:set", "seesaw"];

/// The mesh for the tower generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    match name {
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
