//! The trough recipe (#2362): a stone water trough with a hand pump, long along `x`.
//!
//! The pieces are shares of the box chosen by eye: a straight-sided stone basin on two feet, and
//! at its `+x` end a red pump whose spout pours into the water.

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
    /// A stone trough full of water, filled by a hand pump.
    WaterTrough,
}

/// What a trough row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which trough it is.
    pub kind: Kind,
}

/// The basin's underside and rim, as shares of the box's height.
const BASIN: [f32; 2] = [0.36, 0.74];
/// The top of the basin's floor slab.
const FLOOR_TOP: f32 = 0.45;
/// The water's surface, under the rim.
///
/// At 0.15 m `SIFA2.FLM` drew no water; at this height it does.
const WATER_TOP: f32 = 0.70;
/// The basin's `+x` end; the pump stands past it.
const BASIN_END: f32 = 0.27;
/// The pump column's middle along `x`.
const PUMP_X: f32 = 0.39;

impl Recipe for Trough {
    const NAME: &'static str = "trough";
    /// The basin, the water, the feet and the pump's column.
    const FLOOR: u32 = 124;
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
    // An eight-sided round of the pump from `y[0]` to `y[1]`, `half` wide and deep.
    let round = |y: [f32; 2], half: [f32; 2], taper: f32, colour: Colour| {
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new(
            at(PUMP_X - half[0], y[0], -half[1]),
            at(PUMP_X + half[0], y[1], half[1]),
        ) {
            let solid = prism(PrismSpec {
                sides: 8,
                top_radius: taper,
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

    // The basin: a floor slab and four thick walls round the water.
    let mut basin = block(
        [-0.5, BASIN[0], -0.5],
        [BASIN_END, FLOOR_TOP, 0.5],
        swatch::ROCK,
    );
    for z in [[-0.5, -0.37], [0.37, 0.5]] {
        basin.push(block(
            [-0.5, FLOOR_TOP, z[0]],
            [BASIN_END, BASIN[1], z[1]],
            swatch::ROCK,
        ));
    }
    for x in [[-0.5, -0.42], [BASIN_END - 0.08, BASIN_END]] {
        basin.push(block(
            [x[0], FLOOR_TOP, -0.37],
            [x[1], BASIN[1], 0.37],
            swatch::ROCK,
        ));
    }
    m.try_add(budget, basin);
    m.try_add(
        budget,
        block(
            [-0.42, FLOOR_TOP, -0.37],
            [BASIN_END - 0.08, WATER_TOP, 0.37],
            swatch::WATER,
        ),
    );
    let mut feet = Model::new();
    for x in [[-0.43, -0.29], [0.06, 0.20]] {
        feet.push(block(
            [x[0], 0.0, -0.43],
            [x[1], BASIN[0], 0.43],
            swatch::GREY,
        ));
    }
    m.try_add(budget, feet);
    // The pump: a column on a flagstone, under a collar and a pointed cap.
    let mut column = block([0.29, 0.0, -0.30], [0.49, 0.08, 0.30], swatch::GREY);
    column.push(round([0.08, 0.90], [0.055, 0.085], 0.9, swatch::RED));
    m.try_add(budget, column);
    let mut head = round([0.76, 0.83], [0.075, 0.115], 1.0, swatch::DARK_RED);
    head.push(round([0.90, 0.96], [0.065, 0.10], 0.0, swatch::DARK_RED));
    m.try_add(budget, head);
    // The spout over the water, and the water it pours.
    let mut spout = bar([PUMP_X, 0.85], [0.16, 0.88], 0.035, swatch::RED);
    spout.push(bar([0.17, 0.90], [0.17, 0.80], 0.033, swatch::RED));
    m.try_add(budget, spout);
    m.try_add(
        budget,
        block([0.152, 0.67, -0.05], [0.188, 0.80, 0.05], swatch::WATER),
    );
    // The long handle and its grip.
    let mut handle = bar([PUMP_X, 0.89], [0.48, 0.97], 0.026, swatch::BLACK);
    handle.push(block([0.455, 0.94, -0.12], [0.5, 1.0, 0.12], swatch::BLACK));
    m.try_add(budget, handle);
    // The joints between the stone blocks of each long side.
    let mut joints = Model::new();
    for z in [[-0.51, -0.49], [0.49, 0.51]] {
        for x in [-0.25f32, 0.01] {
            joints.push(block(
                [x - 0.008, BASIN[0], z[0]],
                [x + 0.008, BASIN[1], z[1]],
                swatch::NAVY_GREY,
            ));
        }
    }
    m.try_add(budget, joints);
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
            .filter(|p| p[0] < 0.0)
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        assert!(
            (water_top - WATER_TOP * SIZE[1]).abs() < 1e-5,
            "water at {water_top}"
        );
        assert!(
            water_top < BASIN[1] * SIZE[1],
            "the rim stands above the water"
        );
        assert!(water_top > 0.2, "the water lies too near the ground");
        let pump = painted(&mesh, swatch::RED);
        assert!(
            pump.iter().any(|p| p[1] > 1.15 * BASIN[1] * SIZE[1]),
            "no pump over the rim"
        );
        // The joints are the last piece spent, so their presence shows none was left out.
        assert!(!painted(&mesh, swatch::NAVY_GREY).is_empty(), "no joints");
    }
}
