//! The windmill recipe (#2362): a smock windmill whose sails and door face `+z`, long along `x`.
//!
//! The pieces are shares of the box chosen by eye: an eight-sided base, a gallery, a tapering
//! tower, a small cap, four cloth sails widening toward their tips and a tail vane.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism};

/// The windmill recipe.
#[derive(Clone, Copy, Debug)]
pub struct Windmill;

/// Which windmill a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A smock mill: an eight-sided timber tower with four broad sails.
    Smock,
}

/// What a windmill row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which windmill it is.
    pub kind: Kind,
}

/// The tower's middle along `z`, behind the box's so the sails stand clear of it.
const TOWER_Z: f32 = -0.08;
/// The sail hub's height.
const HUB: f32 = 0.62;
/// The first sail's angle above `+x`, in degrees; the others follow at quarter turns.
const FIRST_SAIL: f32 = 25.0;
/// Where a sail's cloth starts along its stock.
const CLOTH_FROM: f32 = 0.2;
/// The cloth's width at its root and at its tip, as shares of the stock.
const CLOTH_WIDTH: [f32; 2] = [0.07, 0.38];

impl Recipe for Windmill {
    const NAME: &'static str = "windmill";
    /// The base, the tower, the cap and the four cloths.
    const FLOOR: u32 = 134;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Smock => smock(bounds, &mut budget, m),
        }
    }
}

/// Builds the smock mill into `m`, spending from `budget` in piece order.
fn smock(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let size = bounds.size();
    let at = |x: f32, y: f32, z: f32| [x * size[0], y * size[1], z * size[2]];
    let block = |lo: [f32; 3], hi: [f32; 3], colour: Colour| {
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new(at(lo[0], lo[1], lo[2]), at(hi[0], hi[1], hi[2])) {
            model.add(Solid::box_(b), colour, Look::Flat);
        }
        model
    };
    // An eight-sided stage of the tower from `y[0]` to `y[1]`, `half` wide and deep at its foot,
    // its top `taper` times as wide.
    let stage = |y: [f32; 2], half: [f32; 2], taper: f32, cap: BottomCap, colour: Colour| {
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new(
            at(-half[0], y[0], TOWER_Z - half[1]),
            at(half[0], y[1], TOWER_Z + half[1]),
        ) {
            let solid = prism(PrismSpec {
                sides: 8,
                top_radius: taper,
                phase_radians: std::f32::consts::PI / 8.0,
                side_shading: SideShading::Faceted,
                bottom_cap: cap,
            })
            .fit_box(b);
            model.add(solid, colour, Look::Flat);
        }
        model
    };

    m.try_add(
        budget,
        stage(
            [0.0, 0.19],
            [0.175, 0.34],
            0.94,
            BottomCap::Capped,
            swatch::DARK_WOOD,
        ),
    );
    m.try_add(
        budget,
        stage(
            [0.19, 0.56],
            [0.15, 0.30],
            0.66,
            BottomCap::Open,
            swatch::OLIVE_DRAB,
        ),
    );
    let mut cap = stage(
        [0.56, 0.64],
        [0.115, 0.23],
        0.6,
        BottomCap::Capped,
        swatch::OCHRE,
    );
    cap.push(stage(
        [0.64, 0.69],
        [0.069, 0.138],
        0.0,
        BottomCap::Open,
        swatch::OCHRE,
    ));
    m.try_add(budget, cap);

    // The sails: each point is `along` its stock and `across` it, on an ellipse wider than tall.
    let reach = FIRST_SAIL.to_radians().cos();
    let scale = [0.5 * size[0] / reach, (1.0 - HUB) * size[1] / reach];
    let hub_y = HUB * size[1];
    let point = |quarter: f32, along: f32, across: f32| {
        let (sin, cos) = (FIRST_SAIL + 90.0 * quarter).to_radians().sin_cos();
        [
            scale[0] * (along * cos - across * sin),
            hub_y + scale[1] * (along * sin + across * cos),
        ]
    };
    let width = |along: f32| {
        CLOTH_WIDTH[0]
            + (CLOTH_WIDTH[1] - CLOTH_WIDTH[0]) * (along - CLOTH_FROM) / (1.0 - CLOTH_FROM)
    };
    let quarters = [0.0f32, 1.0, 2.0, 3.0];

    let mut cloths = Model::new();
    for q in quarters {
        let outline = [
            point(q, CLOTH_FROM, 0.0),
            point(q, 1.0, 0.0),
            point(q, 1.0, width(1.0)),
            point(q, CLOTH_FROM, width(CLOTH_FROM)),
        ];
        if let Ok(profile) = Profile::poly(&outline)
            && let Ok(solid) = Solid::extrude(
                &profile,
                Axis::Z,
                0.43 * size[2]..0.46 * size[2],
                Caps::Both,
            )
        {
            cloths.add(solid, swatch::FOLIAGE_OLIVE, Look::Flat);
        }
    }
    m.try_add(budget, cloths);

    // The windshaft, its hub and the stocks the cloths hang from.
    let z = 0.465 * size[2];
    let mut shaft = block(
        [-0.012, HUB - 0.015, TOWER_Z],
        [0.012, HUB + 0.015, 0.45],
        swatch::TRUNK,
    );
    shaft.push(block(
        [-0.028, HUB - 0.03, 0.42],
        [0.028, HUB + 0.03, 0.5],
        swatch::TRUNK,
    ));
    m.try_add(budget, shaft);
    let mut stocks = Model::new();
    for q in quarters {
        let [x, y] = point(q, 1.0, 0.0);
        stocks.add(
            Solid::beam([0.0, hub_y, z], [x, y, z], [0.0, 0.0, 1.0], 0.012 * size[1]),
            swatch::TRUNK,
            Look::Flat,
        );
    }
    m.try_add(budget, stocks);

    m.try_add(
        budget,
        stage(
            [0.19, 0.22],
            [0.195, 0.39],
            1.0,
            BottomCap::Capped,
            swatch::TRUNK,
        ),
    );
    // The pale laths across each cloth.
    for along in [0.45f32, 0.7, 0.95] {
        let mut laths = Model::new();
        for q in quarters {
            let [ax, ay] = point(q, along, 0.0);
            let [bx, by] = point(q, along, width(along));
            laths.add(
                Solid::beam([ax, ay, z], [bx, by, z], [0.0, 0.0, 1.0], 0.008 * size[1]),
                swatch::WALL,
                Look::Flat,
            );
        }
        m.try_add(budget, laths);
    }
    // The door under its lintel, and a window on each face the sails turn through.
    let mut door = block([-0.035, 0.0, 0.22], [0.035, 0.13, 0.275], swatch::NAVY_GREY);
    door.push(block(
        [-0.048, 0.13, 0.22],
        [0.048, 0.15, 0.28],
        swatch::WALL,
    ));
    m.try_add(budget, door);
    let mut windows = block([-0.022, 0.30, 0.16], [0.022, 0.36, 0.205], swatch::GLASS);
    windows.push(block(
        [-0.022, 0.30, -0.365],
        [0.022, 0.36, -0.32],
        swatch::GLASS,
    ));
    m.try_add(budget, windows);
    // The tail vane that turns the cap into the wind.
    let mut tail = block(
        [-0.007, HUB - 0.012, -0.47],
        [0.007, HUB + 0.012, TOWER_Z],
        swatch::TRUNK,
    );
    tail.push(block(
        [-0.007, 0.55, -0.5],
        [0.007, 0.72, -0.38],
        swatch::WALL,
    ));
    m.try_add(budget, tail);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// The row of `0x408F`, and its box.
    const ROW: &str = r#"{ kind = "smock" }"#;
    const SIZE: [f32; 3] = [7.27, 6.72, 2.42];

    fn mesh() -> OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget: budget(88, 0),
        };
        build_row(Windmill::NAME, crate::testing::toml_row(ROW), &site).unwrap()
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
        check_recipe::<Windmill>(
            &[recipe_case("smock", ROW)],
            &[(88, 0)],
            CheckOpts {
                fit: Windmill::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_sails_and_the_door_face_plus_z_and_the_mill_is_x_long() {
        let mesh = mesh();
        let cloths = painted(&mesh, swatch::FOLIAGE_OLIVE);
        assert!(!cloths.is_empty());
        assert!(
            cloths.iter().all(|p| p[2] > 0.35 * SIZE[2]),
            "a sail cloth off the front"
        );
        let door = painted(&mesh, swatch::NAVY_GREY);
        assert!(!door.is_empty());
        assert!(door.iter().all(|p| p[2] > 0.0), "the door off the front");
        let spread = |axis: usize| {
            let values = mesh.triangles.iter().flat_map(|(c, _)| c.map(|p| p[axis]));
            values.clone().fold(f32::MIN, f32::max) - values.fold(f32::MAX, f32::min)
        };
        assert!(spread(0) > 2.5 * spread(2), "not long along x");
    }

    #[test]
    fn the_cloths_widen_toward_their_tips() {
        // The first sail's cloth, measured square to its stock in the sails' own plane.
        let mesh = mesh();
        let reach = FIRST_SAIL.to_radians().cos();
        let (sin, cos) = FIRST_SAIL.to_radians().sin_cos();
        let local: Vec<[f32; 2]> = painted(&mesh, swatch::FOLIAGE_OLIVE)
            .into_iter()
            .map(|p| {
                let x = p[0] * reach / (0.5 * SIZE[0]);
                let y = (p[1] - HUB * SIZE[1]) * reach / ((1.0 - HUB) * SIZE[1]);
                [x * cos + y * sin, y * cos - x * sin]
            })
            .filter(|[along, across]| *along > 0.0 && *across > -0.02 && *across < *along * 0.5)
            .collect();
        let widest = |near: f32| {
            local
                .iter()
                .filter(|[along, _]| (along - near).abs() < 0.05)
                .map(|[_, across]| *across)
                .fold(0.0f32, f32::max)
        };
        assert!(
            widest(1.0) > 3.0 * widest(CLOTH_FROM),
            "root {} tip {}",
            widest(CLOTH_FROM),
            widest(1.0)
        );
    }
}
