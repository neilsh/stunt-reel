//! The hill spur: one broken rock surface over a seven-point outline.

use super::rock;
use crate::prelude::*;

/// The spur's points `[p, q, height]`: `L`, `T1`, `C`, `T2`, `R`, `E` and `N` on the
/// outline, then `K1`, `K2` and `K3` inside.
const POINTS: &[[f32; 3]] = &[
    [0.00, 0.00, 0.00],
    [0.31, 0.00, 1.00],
    [0.43, 0.00, 0.66],
    [0.56, 0.00, 0.84],
    [0.71, 0.22, 0.00],
    [1.00, 1.00, 0.00],
    [0.25, 0.88, 0.00],
    [0.24, 0.42, 0.50],
    [0.47, 0.50, 0.34],
    [0.66, 0.55, 0.30],
];

/// The spur's triangulation: the gully runs `C` (2) to `K2` (8) and on to `N` (6).
const TRIS: &[[usize; 3]] = &[
    [0, 1, 7],
    [1, 8, 7],
    [1, 2, 8],
    [2, 3, 8],
    [3, 9, 8],
    [3, 4, 9],
    [4, 5, 9],
    [6, 0, 7],
    [6, 7, 8],
    [6, 8, 9],
    [6, 9, 5],
];

/// The outline points, which the seed never moves.
const FIXED: &[usize] = &[0, 1, 2, 3, 4, 5, 6];

/// The spur in the box `bounds`: its broken surface, each face in a canyon rock tone.
pub(super) fn spur(bounds: Box3, rng: &mut Rng) -> Model {
    let solid = crate::parts::rock::surface(bounds, POINTS, TRIS, 1, FIXED, rng);
    let mut model = Model::new();
    for face in &solid.faces {
        let corners = solid.corners(*face);
        rock(corners, crate::solid::facet(corners), 0.0, rng, &mut model);
    }
    model
}
