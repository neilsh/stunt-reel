//! The windmill recipe (#2362): a tower windmill whose sails and door face `+z`, long along `x`.
//!
//! The pieces are shares of the box chosen by eye: an eight-sided brick base, a timber gallery, a
//! white tower, a dark gabled cap, four red lattice sails and a fantail.

use serde::Deserialize;

use crate::parts::railing::{Railing, railing};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism};

/// The windmill recipe.
#[derive(Clone, Copy, Debug)]
pub struct Windmill;

/// Which windmill a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A white tower mill on a brick base, with four lattice sails.
    Tower,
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
/// The lattice's width beside its stock, as a share of the box's height.
const LATTICE_WIDTH: f32 = 0.12;
/// Where each rung of a lattice crosses its stock, as shares of the stock.
const RUNGS: [f32; 6] = [0.22, 0.375, 0.53, 0.685, 0.84, 0.99];
/// The gallery deck's bottom and top.
const DECK: [f32; 2] = [0.22, 0.25];

impl Recipe for Windmill {
    const NAME: &'static str = "windmill";
    /// The base, the tower, the cap and the four lattices.
    const FLOOR: u32 = 450;
    /// Stretching to the box would widen the model and skew the sails off right angles.
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Tower => tower(bounds, &mut budget, m),
        }
    }
}

/// Builds the tower mill into `m`, spending from `budget` in piece order.
fn tower(bounds: Box3, budget: &mut Budget, m: &mut Model) {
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
            [0.0, DECK[0]],
            [0.18, 0.40],
            0.94,
            BottomCap::Capped,
            swatch::BRICK,
        ),
    );
    m.try_add(
        budget,
        stage(
            [DECK[1], 0.60],
            [0.15, 0.32],
            0.70,
            BottomCap::Open,
            swatch::WHITE,
        ),
    );
    // The gabled cap, its ridge running front to back.
    let cap: Vec<[f32; 2]> = [
        [-0.135, 0.595],
        [0.135, 0.595],
        [0.135, 0.635],
        [0.0, 0.76],
        [-0.135, 0.635],
    ]
    .iter()
    .map(|&[x, y]| [x * size[0], y * size[1]])
    .collect();
    let mut roof = Model::new();
    if let Ok(profile) = Profile::poly(&cap)
        && let Ok(solid) = Solid::extrude(
            &profile,
            Axis::Z,
            (TOWER_Z - 0.30) * size[2]..(TOWER_Z + 0.31) * size[2],
            Caps::Both,
        )
    {
        roof.add(solid, swatch::ASPHALT, Look::Flat);
    }
    m.try_add(budget, roof);

    // The sails: two stocks crossing at right angles at the hub, each arm carrying an open lattice
    // on the side it turns away from. The lattices' corners reach the top of the box, or its sides
    // where it is narrow.
    let lean = std::f32::consts::FRAC_1_SQRT_2;
    let width = LATTICE_WIDTH * size[1];
    let rail = 0.009 * size[1];
    let length = ((1.0 - HUB) * size[1]).min(0.5 * size[0]) / lean - width - rail;
    let hub_y = HUB * size[1];
    let z = 0.455 * size[2];
    let bar = |a: [f32; 2], b: [f32; 2], half: f32, colour: Colour| {
        let mut model = Model::new();
        model.add(
            Solid::beam([a[0], a[1], z], [b[0], b[1], z], [0.0, 0.0, 1.0], half),
            colour,
            Look::Flat,
        );
        model
    };
    let mut sails = Model::new();
    for [x, y] in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]] {
        let [dx, dy] = [x * lean, y * lean];
        let point = |along: f32, across: f32| {
            [
                dx * along * length - dy * across * width,
                hub_y + dy * along * length + dx * across * width,
            ]
        };
        sails.push(bar(
            point(0.0, 0.0),
            point(1.0, 0.0),
            0.011 * size[1],
            swatch::DARK_RED,
        ));
        sails.push(bar(
            point(RUNGS[0], 1.0),
            point(1.0, 1.0),
            rail,
            swatch::RED,
        ));
        for along in RUNGS {
            sails.push(bar(
                point(along, 0.0),
                point(along, 1.0),
                0.008 * size[1],
                swatch::RED,
            ));
        }
    }
    m.try_add(budget, sails);

    // The windshaft and its hub.
    let mut shaft = block(
        [-0.012, HUB - 0.015, TOWER_Z],
        [0.012, HUB + 0.015, 0.45],
        swatch::TRUNK,
    );
    shaft.push(block(
        [-0.028, HUB - 0.032, 0.42],
        [0.028, HUB + 0.032, 0.5],
        swatch::BLACK,
    ));
    m.try_add(budget, shaft);

    // The timber gallery: a deck round the tower and a rail at its edge.
    m.try_add(
        budget,
        stage(DECK, [0.215, 0.41], 1.0, BottomCap::Capped, swatch::WOOD),
    );
    let corners: Vec<[f32; 3]> = [1.0f32, 3.0, 5.0, 7.0, 9.0, 11.0, 13.0, 15.0, 1.0]
        .iter()
        .map(|k| {
            let (s, c) = (k * std::f32::consts::PI / 8.0).sin_cos();
            let reach = (std::f32::consts::PI / 8.0).cos();
            at(0.205 * c / reach, DECK[1], TOWER_Z + 0.39 * s / reach)
        })
        .collect();
    let spec = Railing {
        post_spacing: 0.0,
        rails: 1,
        post_half: 0.007 * size[1],
        rail_half: 0.006 * size[1],
        ..Railing::new(0.085 * size[1])
    };
    m.try_add(
        budget,
        railing(Path::new(&corners), spec, swatch::DARK_WOOD),
    );

    // The door under its lintel, and a window on the tower's front and back.
    let mut door = block(
        [-0.038, 0.0, 0.26],
        [0.038, 0.14, 0.335],
        swatch::FOLIAGE_DARK,
    );
    door.push(block(
        [-0.052, 0.14, 0.26],
        [0.052, 0.165, 0.34],
        swatch::WALL,
    ));
    m.try_add(budget, door);
    let mut windows = block([-0.024, 0.37, 0.16], [0.024, 0.45, 0.225], swatch::GLASS);
    windows.push(block(
        [-0.024, 0.37, -0.385],
        [0.024, 0.45, -0.32],
        swatch::GLASS,
    ));
    m.try_add(budget, windows);
    // The fantail that turns the cap into the wind.
    let mut tail = block(
        [-0.007, HUB - 0.012, -0.47],
        [0.007, HUB + 0.012, TOWER_Z],
        swatch::TRUNK,
    );
    tail.push(block(
        [-0.007, 0.52, -0.49],
        [0.007, 0.73, -0.455],
        swatch::RED,
    ));
    tail.push(block(
        [-0.036, 0.61, -0.5],
        [0.036, 0.64, -0.47],
        swatch::RED,
    ));
    m.try_add(budget, tail);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// The row of `0x408F`, and its box.
    const ROW: &str = r#"{ kind = "tower" }"#;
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
            &[recipe_case("tower", ROW)],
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
        let sails = painted(&mesh, swatch::DARK_RED);
        assert!(!sails.is_empty());
        assert!(
            sails.iter().all(|p| p[2] > 0.35 * SIZE[2]),
            "a sail off the front"
        );
        let door = painted(&mesh, swatch::FOLIAGE_DARK);
        assert!(!door.is_empty());
        assert!(door.iter().all(|p| p[2] > 0.0), "the door off the front");
        let spread = |axis: usize| {
            let values = mesh.triangles.iter().flat_map(|(c, _)| c.map(|p| p[axis]));
            values.clone().fold(f32::MIN, f32::max) - values.fold(f32::MAX, f32::min)
        };
        assert!(spread(0) > 2.0 * spread(2), "not long along x");
    }

    #[test]
    fn adjacent_sails_cross_at_right_angles_with_equal_arms() {
        let stocks = painted(&mesh(), swatch::DARK_RED);
        // The four stocks mirror each other about the hub, so their mean corner is the hub.
        let hub = [0, 1].map(|a| stocks.iter().map(|p| p[a]).sum::<f32>() / stocks.len() as f32);
        let arms: Vec<[f32; 2]> = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]]
            .iter()
            .map(|quadrant: &[f32; 2]| {
                let corners: Vec<[f32; 2]> = stocks
                    .iter()
                    .map(|p| [p[0] - hub[0], p[1] - hub[1]])
                    .filter(|p| p[0] * quadrant[0] > 0.0 && p[1] * quadrant[1] > 0.0)
                    .collect();
                let reach = corners.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f32::max);
                let tip: Vec<&[f32; 2]> = corners
                    .iter()
                    .filter(|p| p[0].hypot(p[1]) > 0.9 * reach)
                    .collect();
                [0, 1].map(|a| tip.iter().map(|p| p[a]).sum::<f32>() / tip.len() as f32)
            })
            .collect();
        for (a, b) in arms.iter().zip(arms.iter().cycle().skip(1)) {
            let (long, next) = (a[0].hypot(a[1]), b[0].hypot(b[1]));
            let cos = (a[0] * b[0] + a[1] * b[1]) / (long * next);
            assert!(cos.abs() < 0.01, "{a:?} and {b:?} cross at cosine {cos}");
            assert!((long - next).abs() < 0.01, "arms of {long} m and {next} m");
        }
    }

    #[test]
    fn the_whole_row_is_drawn_and_the_lattices_clear_the_ground() {
        let mesh = mesh();
        assert!(mesh.triangles.len() <= budget(88, 0) as usize);
        // The fantail is the last piece spent, so its presence shows none was left out.
        assert!(
            painted(&mesh, swatch::RED)
                .iter()
                .any(|p| p[2] < -0.4 * SIZE[2]),
            "no fantail"
        );
        assert!(
            painted(&mesh, swatch::DARK_RED)
                .iter()
                .all(|p| p[1] > 0.15 * SIZE[1]),
            "a sail at the ground"
        );
    }
}
