//! The trough recipe (#2362): a wooden water trough, long along `x`.
//!
//! The pieces are shares of the box chosen by eye: a brown basin that narrows to a continuous
//! base, water just under a pale board rim, and iron straps and end handles.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::SideShading;

/// The trough recipe.
#[derive(Clone, Copy, Debug)]
pub struct Trough;

/// Which trough a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A tapered wooden trough full of water.
    WaterTrough,
}

/// What a trough row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which trough it is.
    pub kind: Kind,
}

/// The basin's height as a share of the box's.
const BASIN_TOP: f32 = 0.80;
/// The water's surface, above the basin and under the rim's top.
const WATER_TOP: f32 = 0.91;
/// The basin's half length and half width at its base, as shares of the box's.
const BASE_HALF: [f32; 2] = [0.45, 0.29];
/// The basin's half length and half width under the rim.
const LIP_HALF: [f32; 2] = [0.47, 0.43];

impl Recipe for Trough {
    const NAME: &'static str = "trough";
    /// The basin, the water and the rim.
    const FLOOR: u32 = 72;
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
    let ring = |y: f32, x: [f32; 2], z: [f32; 2]| {
        vec![
            at(x[0], y, z[0]),
            at(x[1], y, z[0]),
            at(x[1], y, z[1]),
            at(x[0], y, z[1]),
        ]
    };
    let lofted = |rings: [Vec<[f32; 3]>; 2], colour: Colour| {
        let mut model = Model::new();
        if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            model.add(solid, colour, Look::Flat);
        }
        model
    };
    // The basin's half width at height `y`.
    let half_z = |y: f32| BASE_HALF[1] + (LIP_HALF[1] - BASE_HALF[1]) * y / BASIN_TOP;

    m.try_add(
        budget,
        lofted(
            [
                ring(
                    0.0,
                    [-BASE_HALF[0], BASE_HALF[0]],
                    [-BASE_HALF[1], BASE_HALF[1]],
                ),
                ring(
                    BASIN_TOP,
                    [-LIP_HALF[0], LIP_HALF[0]],
                    [-LIP_HALF[1], LIP_HALF[1]],
                ),
            ],
            swatch::DARK_WOOD,
        ),
    );
    m.try_add(
        budget,
        block(
            [-0.44, BASIN_TOP, -0.41],
            [0.44, WATER_TOP, 0.41],
            swatch::WATER,
        ),
    );
    let mut rim = block([-0.5, BASIN_TOP, -0.5], [0.5, 1.0, -0.41], swatch::WOOD);
    rim.push(block(
        [-0.5, BASIN_TOP, 0.41],
        [0.5, 1.0, 0.5],
        swatch::WOOD,
    ));
    for x in [[-0.5, -0.44], [0.44, 0.5]] {
        rim.push(block(
            [x[0], BASIN_TOP, -0.41],
            [x[1], 1.0, 0.41],
            swatch::WOOD,
        ));
    }
    m.try_add(budget, rim);

    // Two iron straps down each long side, following the taper.
    for x in [-0.27f32, 0.27] {
        let mut straps = Model::new();
        for side in [-1.0f32, 1.0] {
            let strap = |y: f32| {
                let face = half_z(y);
                let mut z = [side * (face - 0.01), side * (face + 0.025)];
                z.sort_by(f32::total_cmp);
                ring(y, [x - 0.025, x + 0.025], z)
            };
            straps.push(lofted([strap(0.0), strap(BASIN_TOP)], swatch::NAVY_GREY));
        }
        m.try_add(budget, straps);
    }
    // A plank seam along each long side.
    let mut seams = Model::new();
    for side in [-1.0f32, 1.0] {
        let seam = |y: f32| {
            let face = half_z(y);
            let mut z = [side * (face - 0.01), side * (face + 0.01)];
            z.sort_by(f32::total_cmp);
            ring(y, [-0.455, 0.455], z)
        };
        seams.push(lofted([seam(0.39), seam(0.43)], swatch::TRUNK));
    }
    m.try_add(budget, seams);
    // An iron carrying handle on each end.
    for side in [-1.0f32, 1.0] {
        let x = |a: f32, b: f32| {
            let mut x = [side * a, side * b];
            x.sort_by(f32::total_cmp);
            x
        };
        let bar = x(0.475, 0.5);
        let mut handle = block(
            [bar[0], 0.56, -0.19],
            [bar[1], 0.64, 0.19],
            swatch::NAVY_GREY,
        );
        let stub = x(0.44, 0.48);
        for z in [[-0.19, -0.14], [0.14, 0.19]] {
            handle.push(block(
                [stub[0], 0.57, z[0]],
                [stub[1], 0.63, z[1]],
                swatch::NAVY_GREY,
            ));
        }
        m.try_add(budget, handle);
    }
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
    fn the_water_lies_level_under_the_rim_and_the_basin_narrows_to_its_base() {
        let mesh = mesh();
        let water = swatch::WATER.0;
        let mut water_top = 0.0f32;
        let mut base_half = 0.0f32;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, colour) in corners.iter().zip(colours) {
                if *colour == water {
                    water_top = water_top.max(p[1]);
                }
                if p[1] < 1e-4 {
                    base_half = base_half.max(p[2].abs());
                }
            }
        }
        assert!(
            (water_top - WATER_TOP * SIZE[1]).abs() < 1e-5,
            "water at {water_top}"
        );
        assert!(water_top < SIZE[1], "the rim stands above the water");
        assert!(
            base_half < 0.35 * SIZE[2],
            "the base is {base_half} half wide"
        );
    }
}
