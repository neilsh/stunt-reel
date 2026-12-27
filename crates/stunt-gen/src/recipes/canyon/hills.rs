//! The hill spur: one broken rock surface with two tops, a gully and a level bench.

use super::{TOP, WALL, rock};
use crate::prelude::*;
use crate::solid::{dot, facet, facing};

/// The spur's points `[p, q, height]`, chosen by eye: the outline `L`, `T1`, `C`, `T2`, `R`,
/// `E`, `M`, `N` and `W`, then `K1` and `K2` on the slope and the bench `B1`, `B2`, `B3`.
const POINTS: &[[f32; 3]] = &[
    [0.00, 0.00, 0.00],
    [0.35, 0.00, 1.00],
    [0.45, 0.05, 0.60],
    [0.60, 0.00, 0.75],
    [0.80, 0.15, 0.00],
    [1.00, 0.90, 0.00],
    [0.65, 0.80, 0.00],
    [0.35, 1.00, 0.00],
    [0.10, 0.60, 0.00],
    [0.20, 0.30, 0.40],
    [0.45, 0.45, 0.30],
    [0.65, 0.35, 0.40],
    [0.80, 0.65, 0.40],
    [0.60, 0.65, 0.40],
];

/// The spur's triangulation; the gully runs `C` (2) to `K2` (10) and on to `N` (7).
const TRIS: &[[usize; 3]] = &[
    [0, 1, 9],
    [1, 2, 9],
    [2, 10, 9],
    [2, 11, 10],
    [2, 3, 11],
    [3, 4, 11],
    [4, 12, 11],
    [4, 5, 12],
    [5, 6, 12],
    [6, 13, 12],
    [11, 12, 13],
    [11, 13, 10],
    [10, 13, 6],
    [6, 7, 10],
    [7, 9, 10],
    [7, 8, 9],
    [8, 0, 9],
];

/// The outline and the bench, which the seed never moves.
const FIXED: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 13];

/// The spur in the box `bounds`: canyon rock, with an olive top on its level bench.
pub(super) fn spur(bounds: Box3, rng: &mut Rng) -> Model {
    let solid = crate::parts::rock::surface(bounds, POINTS, TRIS, 1, FIXED, rng);
    let mut model = Model::new();
    for face in &solid.faces {
        let corners = solid.corners(*face);
        let normal = facet(corners);
        let level = normal[1] > 0.0 && normal[1] * normal[1] > 0.999 * dot(normal, normal);
        if level {
            model.add(facing(&corners, normal), TOP, Look::Flat);
        } else {
            rock(corners, normal, 0.0, &WALL, rng, &mut model);
        }
    }
    model.ground(GroundKind::Plain, |colour| colour == TOP.0);
    model
}
