//! Single palms, agaves and a sapling (#2327), in the palette ramps sampled from the game's
//! shapes: built from the lowpoly trees' swept tubes and two-sided blades, then fitted into the
//! unit box.

use std::f32::consts::TAU;

use super::OpenModelMesh;
use super::Paint;
use super::lowpoly_tree::{Tris, V, add, fit, sub, sweep_tube};

/// A palm's trunk and fronds: `olive` after 0x0595 (fronds 178-181; its bark, 64, snaps blue on
/// the island, so the pine's 69-73), `green` after 0x3B13 (bark 76, fronds 195-197).
fn palm_paints(fronds: &str) -> Option<(Paint, Paint)> {
    Some(match fronds {
        "olive" => (
            Paint {
                base: 64,
                dim: 5,
                bright: 9,
            },
            Paint {
                base: 168,
                dim: 9,
                bright: 14,
            },
        ),
        "green" => (
            Paint {
                base: 72,
                dim: 2,
                bright: 6,
            },
            Paint {
                base: 192,
                dim: 2,
                bright: 6,
            },
        ),
        _ => return None,
    })
}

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

/// `tree:lowpoly:palm:<fronds>`: a leaning trunk under eight drooping two-sided fronds.
fn palm(fronds: &str) -> Option<Tris> {
    let (bark, leaf) = palm_paints(fronds)?;
    let mut tris = Tris::new();
    let top = [0.06, 0.92, 0.0];
    sweep_tube(
        &mut tris,
        &[[0.0, 0.0, 0.0], [0.03, 0.5, 0.0], top],
        &[0.05, 0.04, 0.03],
        6,
        bark,
    );
    for f in 0..8 {
        #[expect(clippy::cast_precision_loss, reason = "eight fronds")]
        let a = 0.3 + f as f32 * TAU / 8.0;
        let (s, c) = a.sin_cos();
        let mid = [top[0] + c * 0.22, top[1] + 0.05, top[2] + s * 0.22];
        let tip = [top[0] + c * 0.45, top[1] - 0.16, top[2] + s * 0.45];
        // Two blades a frond: up from the crown to its crest, then down to its tip.
        blade(&mut tris, top, mid, across(a, 0.02), leaf);
        blade(&mut tris, mid, tip, across(a, 0.06), leaf);
    }
    Some(tris)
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
        _ => palm(name.strip_prefix("tree:lowpoly:palm:")?)?,
    };
    Some(fit(tris, [1.0; 3]))
}

#[cfg(test)]
mod tests {
    use super::mesh;

    #[test]
    fn every_plant_has_a_mesh_and_a_bad_one_none() {
        for name in [
            "tree:lowpoly:palm:olive",
            "tree:lowpoly:palm:green",
            "plant:agave",
            "plant:agave:flower",
            "plant:sapling",
        ] {
            assert!(
                mesh(name).is_some_and(|m| !m.triangles.is_empty()),
                "{name}"
            );
        }
        assert!(mesh("tree:lowpoly:palm:pink").is_none());
        assert!(mesh("tree:lowpoly:palm").is_none());
        assert!(mesh("plant:cactus").is_none());
    }
}
