//! Level water, closing rock lips and fallen stones.

use super::tiles::roof_triangles;
use super::{WALL, point, rock};
use crate::parts::rock::{Profile, Rock, rock as loft};
use crate::prelude::*;
use crate::solid::{facet, facing};

/// The water's height, as a share of the box height.
pub(super) const WATER_TOP: f32 = 0.74;

/// One fallen stone: its centre `at`, its half extents, its foot and summit heights and crown.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stone {
    pub at: [f32; 2],
    pub half: [f32; 2],
    pub foot: f32,
    pub height: f32,
    pub crown: f32,
}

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
        rock(corners, facet(corners), 0.0, &WALL, rng, model);
    }
}

/// Level water over the corners `ring`, each `[p, q]`, at [`WATER_TOP`].
pub(super) fn water(b: Box3, ring: &[[f32; 2]]) -> Model {
    let mut model = Model::new();
    let ring3: Vec<[f32; 3]> = ring
        .iter()
        .map(|&[p, q]| point(b, p, q, WATER_TOP))
        .collect();
    for tri in roof_triangles(&ring3) {
        model.add(facing(&tri, [0.0, 1.0, 0.0]), swatch::WATER, Look::Flat);
    }
    model.ground(GroundKind::Water, |colour| colour == swatch::WATER.0);
    model
}

/// A vertical rock wall from the ground to [`WATER_TOP`], its foot along `foot` and its top
/// along `top`, each two `[p, q]`, facing the plan direction `dir`.
pub(super) fn lip(
    b: Box3,
    foot: [[f32; 2]; 2],
    top: [[f32; 2]; 2],
    dir: [f32; 2],
    rng: &mut Rng,
) -> Model {
    let mut model = Model::new();
    let [a, c] = foot.map(|[p, q]| point(b, p, q, 0.0));
    let [top_a, top_c] = top.map(|[p, q]| point(b, p, q, WATER_TOP));
    // `+p` is `-x` and `+q` is `+z`.
    let out = [-dir[0], 0.0, dir[1]];
    rock([a, c, top_c], out, 0.0, &WALL, rng, &mut model);
    rock([a, top_c, top_a], out, 0.0, &WALL, rng, &mut model);
    model
}

/// Each stone of `stones`, fallen on the ground or standing on a terrace.
pub(super) fn stones(b: Box3, stones: &[Stone], rng: &mut Rng) -> Model {
    let mut model = Model::new();
    for s in stones {
        stone(
            b,
            s.at,
            s.half,
            [s.foot, s.height],
            s.crown,
            rng,
            &mut model,
        );
    }
    model
}
