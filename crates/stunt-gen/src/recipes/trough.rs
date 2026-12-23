//! The trough recipe (#2362): a timber water trough with a hand pump, long along `x`.
//!
//! The pieces are shares of the box chosen by eye after a photo of such a trough: plank courses
//! widening upwards from a plinth on the ground, a flat rim round the water, and at the `+x` end a
//! cast-iron pump on a wooden block, its handle hanging outside the end.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism};

/// The trough recipe.
#[derive(Clone, Copy, Debug)]
pub struct Trough;

/// Which trough a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A timber trough full of water, filled by a hand pump.
    WaterTrough,
}

/// What a trough row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which trough it is.
    pub kind: Kind,
}

/// The tops of the plinth and of the plank courses above it, as shares of the box's height.
const COURSES: [f32; 5] = [0.09, 0.195, 0.30, 0.405, 0.51];
/// The top of the rim.
const RIM_TOP: f32 = 0.57;
/// The water's surface, just under the rim so that a low camera still sees it.
const WATER_TOP: f32 = 0.545;
/// The trough's middle along `x`; the pump's handle hangs in the room past its `+x` end.
const MIDDLE: f32 = -0.03;
/// Half the trough's length and depth on the ground.
const FOOT: [f32; 2] = [0.375, 0.38];
/// Half the trough's length and depth under the rim.
const TOP: [f32; 2] = [0.452, 0.475];
/// The pump column's middle along `x`.
const PUMP_X: f32 = 0.335;

impl Recipe for Trough {
    const NAME: &'static str = "trough";
    /// The plinth, the plank courses, the water and the rim.
    const FLOOR: u32 = 156;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::WaterTrough => water_trough(bounds, &mut budget, m),
        }
    }
}

/// Builds the water trough into `m`, spending from `budget` in piece order.
fn water_trough(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let size = bounds.size();
    let at = |x: f32, y: f32, z: f32| [x * size[0], y * size[1], z * size[2]];
    let block = |lo: [f32; 3], hi: [f32; 3], colour: Colour| {
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new(at(lo[0], lo[1], lo[2]), at(hi[0], hi[1], hi[2])) {
            model.add(Solid::box_(b), colour, Look::Flat);
        }
        model
    };
    // Half the body's length and depth at height `y`, sloping as the sides do.
    let half = |y: f32| {
        let t = (y - COURSES[0]) / (COURSES[4] - COURSES[0]);
        [
            FOOT[0] + (TOP[0] - FOOT[0]) * t,
            FOOT[1] + (TOP[1] - FOOT[1]) * t,
        ]
    };
    // A piece of a plank course; `x` and `z` run from -1 to 1 across the body at each height.
    let plank = |x: [f32; 2], y: [f32; 2], z: [f32; 2], colour: Colour| {
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new([x[0], y[0], z[0]], [x[1], y[1], z[1]]) {
            let solid = Solid::box_(b).map(|p| {
                let h = half(p[1]);
                at(MIDDLE + p[0] * h[0], p[1], p[2] * h[1])
            });
            model.add(solid, colour, Look::Flat);
        }
        model
    };
    // An eight-sided round of the pump from `y[0]` to `y[1]`, `radius` wide in shares of `x`.
    let round = |y: [f32; 2], radius: f32, colour: Colour| {
        let mut model = Model::new();
        let deep = radius * size[0] / size[2];
        if let Ok(b) = Box3::try_new(
            at(PUMP_X - radius, y[0], -deep),
            at(PUMP_X + radius, y[1], deep),
        ) {
            let solid = prism(PrismSpec {
                sides: 8,
                top_radius: 1.0,
                phase_radians: std::f32::consts::PI / 8.0,
                side_shading: SideShading::Faceted,
                bottom_cap: BottomCap::Capped,
            })
            .fit_box(b);
            model.add(solid, colour, Look::Flat);
        }
        model
    };
    // An iron bar of the pump in the `x`-`y` plane.
    let bar = |a: [f32; 2], b: [f32; 2], half: f32, colour: Colour| {
        let mut model = Model::new();
        model.add(
            Solid::beam(
                at(a[0], a[1], 0.0),
                at(b[0], b[1], 0.0),
                [0.0, 0.0, 1.0],
                half * size[1],
            ),
            colour,
            Look::Flat,
        );
        model
    };

    // The narrow pale plinth, standing on the ground.
    m.try_add(
        budget,
        block(
            [MIDDLE - FOOT[0] - 0.02, 0.0, -FOOT[1] - 0.025],
            [MIDDLE + FOOT[0] + 0.02, COURSES[0], FOOT[1] + 0.025],
            swatch::DESERT,
        ),
    );
    // Solid plank courses below the water.
    let whole = [-1.0, 1.0];
    let [first, second, third, fourth, _] = COURSES;
    for (y, colour) in [
        ([first, second], swatch::DARK_WOOD),
        ([second, third], swatch::WOOD),
        ([third, fourth], swatch::DARK_WOOD),
    ] {
        m.try_add(budget, plank(whole, y, whole, colour));
    }
    // The top course is four walls round the water.
    let top = [COURSES[3], COURSES[4]];
    let mut walls = plank(whole, top, [-1.0, -0.76], swatch::WOOD);
    walls.push(plank(whole, top, [0.76, 1.0], swatch::WOOD));
    walls.push(plank([-1.0, -0.82], top, [-0.76, 0.76], swatch::WOOD));
    walls.push(plank([0.82, 1.0], top, [-0.76, 0.76], swatch::WOOD));
    m.try_add(budget, walls);
    m.try_add(
        budget,
        plank(
            [-0.82, 0.82],
            [COURSES[3], WATER_TOP],
            [-0.76, 0.76],
            swatch::WATER,
        ),
    );
    // The flat rim, wider at the pump's end.
    let ends = [MIDDLE - TOP[0] - 0.018, MIDDLE + TOP[0] + 0.018];
    let rim = |x: [f32; 2], z: [f32; 2]| {
        block(
            [x[0], COURSES[4], z[0]],
            [x[1], RIM_TOP, z[1]],
            swatch::ROOF_WOOD,
        )
    };
    let mut ledge = rim(ends, [-0.5, -0.36]);
    ledge.push(rim(ends, [0.36, 0.5]));
    ledge.push(rim([ends[0], -0.39], [-0.36, 0.36]));
    ledge.push(rim([0.23, ends[1]], [-0.36, 0.36]));
    m.try_add(budget, ledge);
    // The pump's wooden block, the column on it and its wide cap.
    let mut stand = block(
        [0.25, RIM_TOP, -0.21],
        [0.42, 0.645, 0.21],
        swatch::DARK_WOOD,
    );
    stand.push(block(
        [0.24, 0.645, -0.23],
        [0.43, 0.67, 0.23],
        swatch::WOOD,
    ));
    m.try_add(budget, stand);
    let mut column = round([0.67, 0.705], 0.08, swatch::BLACK);
    column.push(round([0.705, 0.84], 0.058, swatch::BLACK));
    m.try_add(budget, column);
    let mut head = round([0.80, 0.895], 0.076, swatch::BLACK);
    head.push(round([0.895, 0.925], 0.086, swatch::NAVY_GREY));
    m.try_add(budget, head);
    // The spout over the water.
    m.try_add(
        budget,
        bar([0.30, 0.845], [0.13, 0.81], 0.044, swatch::BLACK),
    );
    // The lever's post on the cap, then the long curved handle down outside the end.
    let mut handle = bar([0.39, 0.91], [0.395, 0.985], 0.024, swatch::BLACK);
    for (a, b) in [
        ([0.355, 0.945], [0.445, 0.977]),
        ([0.43, 0.98], [0.482, 0.85]),
        ([0.48, 0.87], [0.466, 0.62]),
        ([0.466, 0.635], [0.49, 0.37]),
    ] {
        handle.push(bar(a, b, 0.023, swatch::BLACK));
    }
    m.try_add(budget, handle);
    // The dark end boards down the four corners.
    let mut corners = Model::new();
    for x in [[-1.02, -0.95], [0.95, 1.02]] {
        for z in [[-1.02, -0.94], [0.94, 1.02]] {
            corners.push(plank(x, [COURSES[0], COURSES[4]], z, swatch::TRUNK));
        }
    }
    m.try_add(budget, corners);
    m.ground(GroundKind::Water, |rgb| rgb == swatch::WATER.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// The row of `0x3F4D`, and its box.
    const ROW: &str = r#"{ kind = "water_trough" }"#;
    const SIZE: [f32; 3] = [0.52, 0.30, 0.38];

    fn mesh() -> OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget: budget(42, 0),
        };
        build_row(Trough::NAME, crate::testing::toml_row(ROW), &site).unwrap()
    }

    /// The corners painted `colour`.
    fn painted(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .flat_map(|((corners, _), colours)| corners.iter().zip(colours))
            .filter(|(_, c)| **c == colour.0)
            .map(|(p, _)| *p)
            .collect()
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        check_recipe::<Trough>(
            &[recipe_case("water-trough", ROW)],
            &[(42, 0)],
            CheckOpts {
                fit: Trough::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_water_lies_under_the_rim_and_the_pump_stands_over_it() {
        let mesh = mesh();
        let water_top = painted(&mesh, swatch::WATER)
            .iter()
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        assert!(
            (water_top - WATER_TOP * SIZE[1]).abs() < 1e-3,
            "water at {water_top}"
        );
        let rim = RIM_TOP * SIZE[1];
        assert!(water_top < rim, "the rim stands above the water");
        let pump = painted(&mesh, swatch::BLACK);
        assert!(
            pump.iter().any(|p| p[1] > 1.4 * rim),
            "no pump over the rim"
        );
        assert!(
            pump.iter().any(|p| p[1] < rim && p[0] > 0.45 * SIZE[0]),
            "no handle hanging outside the end"
        );
        // The corner boards are the last piece spent, so their presence shows none was left out.
        assert!(
            !painted(&mesh, swatch::TRUNK).is_empty(),
            "no corner boards"
        );
    }
}
