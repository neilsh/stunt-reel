//! The generator for the short overpass of issue #2344, a clean-room mesh in a unit box on
//! `y = 0`, read from pictures of the game's shapes (no geometry).

use super::{OpenModelMesh, Paint, cuboid};

/// The pink-brown of the overpass abutments: the brick ramp's darker half, which the
/// island palette turns a warm brown (it has no muted pink).
const PINK: Paint = Paint {
    base: 144,
    dim: 1,
    bright: 5,
};

/// The overpass deck's fascia: the red ramp's dark end.
const FASCIA: Paint = Paint {
    base: 16,
    dim: 1,
    bright: 4,
};

/// The overpass deck's road: the grey ramp, as the other bridge decks.
const ROAD: Paint = Paint {
    base: 32,
    dim: 2,
    bright: 10,
};

/// The generator names this module knows.
#[cfg(test)]
const NAMES: &[&str] = &["bridge:overpass"];

/// The mesh for the tunnel generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    match name {
        "bridge:overpass" => Some(overpass()),
        _ => None,
    }
}

/// The overpass deck's underside and road.
const DECK: (f32, f32) = (0.7, 0.78);

/// A short overpass along `x`: a brick abutment at each end (the far one standing higher), a road deck between them
/// on a dark red fascia, and parapet posts at the abutments' corners.
fn overpass() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [0.1, DECK.1, 1.0], PINK);
    cuboid(&mut mesh, [0.9, 0.0, 0.0], [1.0, 0.86, 1.0], PINK);
    cuboid(&mut mesh, [0.1, DECK.0, 0.25], [0.9, DECK.1, 0.3], FASCIA);
    cuboid(&mut mesh, [0.1, DECK.0, 0.7], [0.9, DECK.1, 0.75], FASCIA);
    cuboid(&mut mesh, [0.1, DECK.0, 0.3], [0.9, DECK.1, 0.7], ROAD);
    for (x0, x1, y0) in [(0.0, 0.1, DECK.1), (0.9, 1.0, 0.86)] {
        for (z0, z1) in [(0.0, 0.12), (0.88, 1.0)] {
            cuboid(&mut mesh, [x0, y0, z0], [x1, 1.0, z1], PINK);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_a_mesh() {
        for name in NAMES {
            assert!(mesh(name).is_some(), "{name} has a mesh");
        }
    }
}
