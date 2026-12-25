//! The inlet water and fallen stones of the cleft-ridge and pool-point tiles.

use super::point;
use super::rock;
use super::tiles::roof_triangles;
use crate::parts::rock::{Profile, Rock, rock as loft};
use crate::prelude::*;
use crate::solid::{facet, facing};

/// The inlet's water corners, each `[p, q]`.
const INLET: &[[f32; 2]] = &[[1.00, 0.65], [0.70, 0.70], [0.70, 0.45], [1.00, 0.45]];
/// The water's height, as a share of the box height.
const WATER_TOP: f32 = 0.74;

/// One fallen stone about `centre`, each face in a canyon rock tone.
fn stone(
    b: Box3,
    centre: [f32; 2],
    half: [f32; 2],
    span: [f32; 2],
    crown: f32,
    rng: &mut Rng,
    model: &mut Model,
) {
    let [foot, height] = span;
    let [cp, cq] = centre;
    let [hp, hq] = half;
    let outline = [
        [cp - hp, cq - hq],
        [cp + hp, cq - hq * 0.7],
        [cp + hp * 0.85, cq + hq * 0.65],
        [cp - hp * 0.6, cq + hq],
    ];
    let spec = Rock {
        outline: &outline,
        peak: centre,
        height,
        foot,
        crown,
        profile: Profile::Domed,
    };
    let solid = loft(b, &spec, rng);
    for face in &solid.faces {
        let corners = solid.corners(*face);
        rock(corners, facet(corners), 0.0, rng, model);
    }
}

/// The cleft ridge's two boulders, fallen at its far foot.
pub(super) fn boulders(b: Box3, rng: &mut Rng) -> Model {
    let mut model = Model::new();
    stone(
        b,
        [0.64, 0.91],
        [0.04, 0.04],
        [0.0, 0.28],
        0.0,
        rng,
        &mut model,
    );
    stone(
        b,
        [0.85, 0.87],
        [0.025, 0.03],
        [0.0, 0.18],
        0.0,
        rng,
        &mut model,
    );
    model
}

/// The pool-point's inlet and stones: level water over a closing rock wall, pinnacles on
/// the terrace.
pub(super) fn pool_extras(b: Box3, rng: &mut Rng) -> Model {
    let mut model = Model::new();
    let water: Vec<[f32; 3]> = INLET
        .iter()
        .map(|&[p, q]| point(b, p, q, WATER_TOP))
        .collect();
    for tri in roof_triangles(&water) {
        model.add(facing(&tri, [0.0, 1.0, 0.0]), swatch::WATER, Look::Flat);
    }
    model.ground(GroundKind::Water, |colour| colour == swatch::WATER.0);
    let low = |q: f32| point(b, 1.0, q, 0.0);
    let high = |q: f32| point(b, 1.0, q, WATER_TOP);
    // `+p` is `-x`, so this wall faces out of the tile's far side.
    rock(
        [low(0.50), low(0.65), high(0.65)],
        [-1.0, 0.0, 0.0],
        0.0,
        rng,
        &mut model,
    );
    rock(
        [low(0.50), high(0.65), high(0.50)],
        [-1.0, 0.0, 0.0],
        0.0,
        rng,
        &mut model,
    );
    // Two pinnacles on the terrace.
    stone(
        b,
        [0.28, 0.42],
        [0.035, 0.035],
        [0.45, 0.88],
        0.35,
        rng,
        &mut model,
    );
    stone(
        b,
        [0.41, 0.31],
        [0.028, 0.028],
        [0.45, 0.68],
        0.35,
        rng,
        &mut model,
    );
    model
}
