//! Single palms, agaves and a sapling (#2327), in the palette ramps sampled from the game's
//! shapes: built from the lowpoly trees' swept tubes and two-sided blades, then fitted into the
//! unit box.

use std::f32::consts::TAU;

use super::OpenModelMesh;
use super::Paint;
use super::lowpoly_tree::{Tris, V, add, fit, sub, sweep_tube};

/// Both faces of the flat blade from `root` to `tip`, `half` wide each side of its root.
fn blade(tris: &mut Tris, root: V, tip: V, half: V, paint: Paint) {
    let (l, r) = (add(root, half), sub(root, half));
    tris.push(([l, r, tip], paint));
    tris.push(([r, l, tip], paint));
}

/// The half-width vector across a blade pointing at `angle` round the y axis.
fn across(angle: f32, half: f32) -> V {
    let (s, c) = angle.sin_cos();
    [-s * half, 0.0, c * half]
}

/// The agaves' brown and green (193-197) blades, sampled from 0x3B0A and 0x3B0B: their browns,
/// 102-127, taken from 114 up, as the darker ones snap blue on the island.
const AGAVE_BROWN: Paint = Paint {
    base: 112,
    dim: 2,
    bright: 12,
};
const AGAVE_GREEN: Paint = Paint {
    base: 192,
    dim: 1,
    bright: 5,
};

/// A ring of ten blades from the ground, brown and green in turn, splaying out and up.
fn agave_rosette(tris: &mut Tris, reach: f32, rise: f32) {
    for k in 0..10 {
        #[expect(clippy::cast_precision_loss, reason = "ten blades")]
        let a = 0.2 + k as f32 * TAU / 10.0;
        let (s, c) = a.sin_cos();
        let (r, h) = if k % 2 == 0 {
            (reach, rise)
        } else {
            (reach * 0.75, rise * 1.15)
        };
        let root = [c * 0.03, 0.0, s * 0.03];
        let tip = [c * r, h, s * r];
        let paint = if k % 2 == 0 { AGAVE_BROWN } else { AGAVE_GREEN };
        blade(tris, root, tip, across(a, 0.11), paint);
    }
}

/// `plant:agave`: 0x3B0B, a rosette of spiky blades under three thin seed stalks (119-127).
fn agave() -> Tris {
    const STALK: Paint = Paint {
        base: 119,
        dim: 0,
        bright: 8,
    };
    let mut tris = Tris::new();
    agave_rosette(&mut tris, 0.5, 0.5);
    for (x, z) in [(0.08, 0.02), (-0.05, 0.07), (-0.03, -0.08)] {
        sweep_tube(
            &mut tris,
            &[[0.0, 0.0, 0.0], [x, 1.0, z]],
            &[0.012, 0.006],
            3,
            STALK,
        );
    }
    tris
}

/// `plant:agave:flower`: 0x3B0A, the rosette under a green flower stalk with a yellow (203)
/// head and a pink (30) tip.
fn agave_flower() -> Tris {
    let flat = |base| Paint {
        base,
        dim: 0,
        bright: 0,
    };
    let mut tris = Tris::new();
    agave_rosette(&mut tris, 0.5, 0.75);
    sweep_tube(
        &mut tris,
        &[[0.0, 0.0, 0.0], [0.0, 0.62, 0.0]],
        &[0.03, 0.025],
        5,
        AGAVE_GREEN,
    );
    sweep_tube(
        &mut tris,
        &[[0.0, 0.6, 0.0], [0.0, 0.85, 0.0]],
        &[0.12, 0.05],
        6,
        flat(203),
    );
    sweep_tube(
        &mut tris,
        &[[0.0, 0.85, 0.0], [0.0, 0.95, 0.0]],
        &[0.05, 0.0],
        6,
        flat(30),
    );
    tris
}

/// `plant:sapling`: 0x3B08, a thin green stem (192-197) with pairs of leaves crossing tier by
/// tier, the top pair widest.
fn sapling() -> Tris {
    const STEM: Paint = Paint {
        base: 192,
        dim: 3,
        bright: 5,
    };
    const LEAF: Paint = Paint {
        base: 192,
        dim: 4,
        bright: 6,
    };
    let mut tris = Tris::new();
    sweep_tube(
        &mut tris,
        &[[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        &[0.018, 0.01],
        4,
        STEM,
    );
    for (k, (y, reach)) in [(0.3, 0.18), (0.5, 0.2), (0.7, 0.22), (0.92, 0.4)]
        .into_iter()
        .enumerate()
    {
        #[expect(clippy::cast_precision_loss, reason = "four tiers")]
        let a = k as f32 * TAU / 4.0;
        for side in [0.0, TAU / 2.0] {
            let (s, c) = (a + side).sin_cos();
            let root = [c * 0.015, y, s * 0.015];
            let tip = [c * reach, y + 0.08, s * reach];
            blade(&mut tris, root, tip, across(a + side, 0.03), LEAF);
        }
    }
    tris
}

/// The `name` plant in the unit box, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let tris = match name {
        "plant:agave" => agave(),
        "plant:agave:flower" => agave_flower(),
        "plant:sapling" => sapling(),
        _ => return None,
    };
    Some(fit(tris, [1.0; 3]))
}

#[cfg(test)]
mod tests {
    use super::mesh;

    #[test]
    fn every_plant_has_a_mesh_and_a_bad_one_none() {
        for name in ["plant:agave", "plant:agave:flower", "plant:sapling"] {
            assert!(
                mesh(name).is_some_and(|m| !m.triangles.is_empty()),
                "{name}"
            );
        }
        assert!(mesh("plant:cactus").is_none());
    }
}
