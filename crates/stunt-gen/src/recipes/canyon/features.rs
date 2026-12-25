//! The road ledge, inlet water and fallen stones of the road-ridge and pool-point tiles.

use super::point;
use super::rock;
use super::tiles::roof_triangles;
use crate::parts::rock::{Profile, Rock, rock as loft};
use crate::prelude::*;
use crate::solid::{facet, facing};

/// The road ledge's plan polygon, each `[p, q]`.
const ROAD_LEDGE: &[[f32; 2]] = &[
    [0.04, 0.00],
    [0.81, 0.00],
    [0.66, 0.10],
    [0.53, 0.17],
    [0.25, 0.25],
    [0.06, 0.36],
];
/// The ledge's height, as a share of the box height.
const LEDGE_TOP: f32 = 0.5;

/// The inlet's water corners, each `[p, q]`.
const INLET: &[[f32; 2]] = &[[1.00, 0.66], [0.85, 0.64], [0.81, 0.51], [1.00, 0.46]];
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
        [cp - hp * 0.25, cq + hq],
        [cp - hp, cq + hq * 0.4],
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

/// The road-ridge's ledge and stones: a level tarmac bench on rock walls, marker stones
/// along its outer edge and boulders at the far foot.
pub(super) fn road_extras(b: Box3, rng: &mut Rng) -> Model {
    let mut model = Model::new();
    let top: Vec<[f32; 3]> = ROAD_LEDGE
        .iter()
        .map(|&[p, q]| point(b, p, q, LEDGE_TOP))
        .collect();
    let ground: Vec<[f32; 3]> = ROAD_LEDGE
        .iter()
        .map(|&[p, q]| point(b, p, q, 0.0))
        .collect();
    let centre = [
        top.iter().map(|c| c[0]).sum::<f32>() / top.len() as f32,
        top.iter().map(|c| c[2]).sum::<f32>() / top.len() as f32,
    ];
    for i in 0..top.len() {
        let next = (i + 1) % top.len();
        let (Some(&a), Some(&c), Some(&ha), Some(&hc)) =
            (ground.get(i), ground.get(next), top.get(i), top.get(next))
        else {
            continue;
        };
        let out = [
            f32::midpoint(a[0], c[0]) - centre[0],
            0.0,
            f32::midpoint(a[2], c[2]) - centre[1],
        ];
        rock([a, c, hc], out, 0.0, rng, &mut model);
        rock([a, hc, ha], out, 0.0, rng, &mut model);
    }
    for tri in roof_triangles(&top) {
        model.add(facing(&tri, [0.0, 1.0, 0.0]), swatch::ASPHALT, Look::Flat);
    }
    model.ground(GroundKind::Tarmac, |colour| colour == swatch::ASPHALT.0);
    for p in [0.18, 0.34, 0.50, 0.66] {
        stone(
            b,
            [p, 0.0175],
            [0.01, 0.0125],
            [LEDGE_TOP, 0.57],
            0.0,
            rng,
            &mut model,
        );
    }
    stone(
        b,
        [0.62, 0.95],
        [0.04, 0.04],
        [0.0, 0.28],
        0.0,
        rng,
        &mut model,
    );
    stone(
        b,
        [0.845, 0.95],
        [0.025, 0.03],
        [0.0, 0.18],
        0.0,
        rng,
        &mut model,
    );
    model
}

/// The pool-point's inlet and stones: level water over a closing rock wall, a flat islet
/// in it and boulders outside the slope's foot.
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
        [low(0.46), low(0.66), high(0.66)],
        [-1.0, 0.0, 0.0],
        0.0,
        rng,
        &mut model,
    );
    rock(
        [low(0.46), high(0.66), high(0.46)],
        [-1.0, 0.0, 0.0],
        0.0,
        rng,
        &mut model,
    );
    stone(
        b,
        [0.93, 0.565],
        [0.02, 0.025],
        [0.70, 0.80],
        0.35,
        rng,
        &mut model,
    );
    stone(
        b,
        [0.06, 0.08],
        [0.025, 0.025],
        [0.0, 0.22],
        0.0,
        rng,
        &mut model,
    );
    stone(
        b,
        [0.14, 0.09],
        [0.025, 0.025],
        [0.0, 0.14],
        0.0,
        rng,
        &mut model,
    );
    stone(
        b,
        [0.30, 0.05],
        [0.025, 0.025],
        [0.0, 0.18],
        0.0,
        rng,
        &mut model,
    );
    model
}
