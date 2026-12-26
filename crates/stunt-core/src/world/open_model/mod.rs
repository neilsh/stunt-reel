//! Open-model island geometry: a synthetic world and the shapes that stand in for its props.

mod fit;
mod island;
mod shape;

pub use fit::{MeshJoint, OpenModelMesh, SmoothTriangle};
pub use island::{
    Axis, CityGrid, Coast, District, IslandFeatures, LAND_COLOUR, LOT_COLOUR, OpenModelBox,
    RAIL_COLOUR, ROAD_COLOUR, RUNWAY_COLOUR, Rail, RoadKit, Runway, SEA_COLOUR, box_faces,
    build_open_model_world, drop_town_roads, grid_streets, strip_quad,
};
pub use shape::{
    LAMP_ENTRIES, NIGHT_FACE_ENTRIES, OpenModelStandIns, PropClass, PropOpenModel, Scatter,
    class_colour, grounded_open_shape, is_night_face, open_model_shape,
};

pub(super) use fit::crease_normals;

#[cfg(test)]
pub(super) mod test_helpers {
    use super::*;
    use crate::contracts::EmissiveMaterial;

    pub(super) fn prop_with(
        mesh: OpenModelMesh,
        min: [f32; 3],
        max: [f32; 3],
        flat: bool,
    ) -> PropOpenModel {
        PropOpenModel {
            mesh: Some(mesh),
            colour: None,
            id: 1,
            min,
            max,
            class: PropClass::Building,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat,
            sprite: false,
            dressing: None,
            scatter: None,
        }
    }

    pub(super) fn close3(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4)
    }

    /// Two upward-facing slopes, the first in palette `colour` with no material, the second in `colour + 1`
    /// glowing in `glow`.
    pub(super) fn half_lit(colour: u8, glow: EmissiveMaterial) -> OpenModelMesh {
        let mut mesh = OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [0.0, 1.0, 1.0], [1.0, 0.0, 0.0]], colour),
                (
                    [[1.0, 1.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
                    colour.saturating_add(1),
                ),
            ],
            ..OpenModelMesh::default()
        };
        assert!(mesh.set_material(1, glow));
        mesh
    }

    /// A floor square under a decal strip, a floor square turning about `+z` with a decal of
    /// its own, a floor square with none, and a lamp.
    pub(super) fn decalled_mesh() -> OpenModelMesh {
        let square = |x: f32, y: f32, colour: u8| {
            let [a, b, c, d] = [
                [x, y, 0.0],
                [x, y, 1.0],
                [x + 1.0, y, 1.0],
                [x + 1.0, y, 0.0],
            ];
            [([a, b, c], colour), ([a, c, d], colour)]
        };
        OpenModelMesh {
            // Base: the floor under a decal, the turning floor, a bare floor; then the decals.
            triangles: [
                square(0.0, 0.0, 10),
                square(1.0, 0.0, 11),
                square(2.0, 1.0, 12),
                square(0.0, 0.0, 20),
                square(1.0, 0.0, 21),
            ]
            .concat(),
            decals: 4,
            under_decals: vec![0, 1, 2, 3],
            joints: [2..4, 8..10]
                .map(|triangles| MeshJoint {
                    triangles,
                    pivot: [1.0, 0.0, 0.0],
                    axis: [0.0, 0.0, 1.0],
                    operand: 0x14,
                })
                .to_vec(),
            lamps: vec![([2.5, 1.0, 0.5], 219)],
            keep_orientation: true,
            ..OpenModelMesh::default()
        }
    }
}
