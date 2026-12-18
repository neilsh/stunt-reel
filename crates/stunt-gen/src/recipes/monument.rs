//! Monuments: statues, sculptures and gateways.
//!
//! The tank (#2576) is a chequered tan base with a dark pit and an authored tank silhouette,
//! built from building masses. The other kinds (#2335) are built from closed solids in the box's
//! own orientation, faces toward `+z`, every piece placed by shares of the box and colours chosen
//! by eye.

use serde::Deserialize;

use crate::parts::arcade::{Arcade, Head, arcade};
use crate::parts::cable::strut;
use crate::parts::roof::Roof;
use crate::prelude::*;
use crate::recipes::building::{Bands, BuildingParams, MASSES, Mass, build_masses, check_up_to};
use crate::solid::taper_sides;

/// The monument recipe.
#[derive(Clone, Copy, Debug)]
pub struct Monument;

/// Which monument a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A tank monument on a chequered base with a dark pit.
    Tank,
    /// A pink stone gateway with one pointed opening through `z` under a green-topped roof slab.
    PointedArch,
    /// An upright bronze ring on a plinth in a square pool of water.
    RingFountain,
}

/// What a monument row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which monument it is.
    pub kind: Kind,
}

impl Recipe for Monument {
    const NAME: &'static str = "monument";
    /// The smallest real budget (`stunt_gen::budget` never gives less): every solid-built kind
    /// draws all its pieces within it.
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Tank => build_masses(&tank(), site, m),
            Kind::PointedArch => pointed_arch(bounds, site.detail(), &mut budget, m),
            Kind::RingFountain => ring_fountain(bounds, &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        match p.kind {
            Kind::Tank => check_up_to(&tank(), MASSES).map_err(RecipeError::from),
            _ => Ok(()),
        }
    }
}

/// The box spanning the shares `lo` to `hi` of `b`, when it has volume.
fn part(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Option<Box3> {
    let piece = Box3::try_new(b.point_at(lo), b.point_at(hi)).ok()?;
    (piece.width() > 0.0 && piece.height() > 0.0 && piece.length() > 0.0).then_some(piece)
}

/// Adds `solid` in `colour` to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    let mut child = Model::new();
    child.add(solid, colour, Look::Flat);
    m.try_add(budget, child);
}

/// Adds a closed box over the shares `lo` to `hi` of `b` when it has volume and `budget` can
/// pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, b: Box3, lo: [f32; 3], hi: [f32; 3], c: Colour) {
    if let Some(piece) = part(b, lo, hi) {
        add(m, budget, Solid::box_(piece), c);
    }
}

/// The gateway's pink stone.
const ARCH_STONE: Colour = Colour::hex(0xe0_c8_c0);
/// The gateway's darker pilasters, cornice and keystone.
const ARCH_TRIM: Colour = Colour::hex(0xc8_a0_90);
/// The gateway's green roof top.
const ARCH_ROOF: Colour = Colour::hex(0x5c_8a_5c);

/// The wall's share of the gateway's height; the roof slab takes the rest.
const ARCH_WALL: f32 = 0.9;

/// A pink stone gateway built x-long: one pointed opening through `z`, darker pilasters at both
/// ends on both faces, a keystone over the apex and a roof slab whose sloped sides are stone and
/// whose top is green.
fn pointed_arch(b: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let spec = Arcade {
        openings: 1,
        opening_share: 0.5,
        spring: 0.5,
        head: Head::Pointed,
        sill: 0.0,
    };
    if let Some(wall) = part(b, [0.0, 0.0, 0.15], [1.0, ARCH_WALL, 0.85]) {
        m.try_add(budget, arcade(wall, Axis::X, spec, detail, ARCH_STONE));
    }
    for x in [0.04f32, 0.84] {
        add_box(
            m,
            budget,
            b,
            [x, 0.0, 0.10],
            [x + 0.12, ARCH_WALL, 0.90],
            ARCH_TRIM,
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.46, 0.80, 0.12],
        [0.54, ARCH_WALL, 0.88],
        ARCH_TRIM,
    );
    if let Some(piece) = part(b, [0.0, ARCH_WALL, 0.08], [1.0, 1.0, 0.92]) {
        let mut roof = Model::new();
        let [mx, px, mz, pz, top, floor] = taper_sides([0.08, 0.08, 0.15, 0.15], true);
        for side in [mx, px, mz, pz, floor] {
            roof.add(side.map(|p| piece.point_at(p)), ARCH_TRIM, Look::Flat);
        }
        roof.add(top.map(|p| piece.point_at(p)), ARCH_ROOF, Look::Flat);
        m.try_add(budget, roof);
    }
}

/// The fountain pool's stone rim and plinth.
const POOL_STONE: Colour = swatch::GREY;
/// The ring sculpture's bronze.
const BRONZE: Colour = swatch::DARK_WOOD;

/// The pool's water depth and rim height, shares of the box height.
const POOL_WATER: f32 = 0.06;
/// The pool rim's height, a share of the box height.
const POOL_RIM: f32 = 0.1;
/// The rim's thickness, a share of the box each way.
const RIM: f32 = 0.05;
/// The ring's centre height and radius, shares of the box height.
const RING: (f32, f32) = (0.64, 0.28);

/// A square pool of water inside a low stone rim, a square plinth in its middle, and an upright
/// eight-sided bronze ring standing on the plinth, its face toward `z`.
fn ring_fountain(b: Box3, budget: &mut Budget, m: &mut Model) {
    let water = [RIM, 0.0, RIM];
    add_box(
        m,
        budget,
        b,
        water,
        [1.0 - RIM, POOL_WATER, 1.0 - RIM],
        swatch::WATER,
    );
    for (lo, hi) in [
        ([0.0, 0.0, 0.0], [1.0, POOL_RIM, RIM]),
        ([0.0, 0.0, 1.0 - RIM], [1.0, POOL_RIM, 1.0]),
        ([0.0, 0.0, RIM], [RIM, POOL_RIM, 1.0 - RIM]),
        ([1.0 - RIM, 0.0, RIM], [1.0, POOL_RIM, 1.0 - RIM]),
    ] {
        add_box(m, budget, b, lo, hi, POOL_STONE);
    }
    let foot = RING.0 - RING.1;
    add_box(
        m,
        budget,
        b,
        [0.4, POOL_WATER, 0.4],
        [0.6, foot + 0.03, 0.6],
        POOL_STONE,
    );
    let [_, height, _] = b.size();
    let centre = b.point_at([0.5, RING.0, 0.5]);
    let radius = RING.1 * height;
    let half = 0.075 * height;
    let mut corners = Vec::with_capacity(9);
    let mut angle = core::f32::consts::FRAC_PI_8;
    for _ in 0..9 {
        corners.push([
            centre[0] + radius * angle.cos(),
            centre[1] + radius * angle.sin(),
            centre[2],
        ]);
        angle += core::f32::consts::FRAC_PI_4;
    }
    let mut ring = Model::new();
    for (&from, &to) in corners.iter().zip(corners.iter().skip(1)) {
        ring.push(strut(from, to, half, BRONZE));
    }
    m.try_add(budget, ring);
}

/// The chequered bunker base, dark pit, green turret and barrel.
fn tank() -> BuildingParams {
    let tan = Colour::hex(0xa0_8850);
    let cream = Colour::hex(0xd8_b878);
    let pit_colour = Colour::hex(0x4c_1020);
    let green = Colour::hex(0x8c_9c88);
    let masses = vec![
        Mass {
            rect: [0.0, 0.0, 1.0, 1.0],
            h: 0.7,
            bands: Some(Bands {
                colours: vec![tan, cream],
                n: 4,
                across: Axis::X,
                check: true,
                rows: 2,
            }),
            roof_bands: Some(Bands {
                colours: vec![tan, cream],
                n: 6,
                across: Axis::X,
                check: true,
                rows: 0,
            }),
            ..Mass::default()
        },
        Mass {
            rect: [0.25, 0.25, 0.75, 0.75],
            h: 0.75,
            wall: Some(pit_colour),
            roof_colour: Some(pit_colour),
            ..Mass::default()
        },
        Mass {
            rect: [0.3, 0.3, 0.7, 0.65],
            y0: 0.7,
            h: 0.3,
            roof: Roof::Hip,
            pitch: Some(0.5),
            wall: Some(green),
            roof_colour: Some(green),
            ..Mass::default()
        },
        Mass {
            rect: [0.45, 0.65, 0.55, 1.0],
            y0: 0.85,
            h: 0.05,
            wall: Some(green),
            roof_colour: Some(green),
            ..Mass::default()
        },
    ];
    BuildingParams::authored(tan, Side::S, masses)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn monument_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("tank", r#"{ kind = "tank" }"#),
            recipe_case("pointed_arch", r#"{ kind = "pointed_arch" }"#),
            recipe_case("ring_fountain", r#"{ kind = "ring_fountain" }"#),
        ];
        check_recipe::<Monument>(
            &cases,
            &[(348, 0), (20, 1), (2500, 1), (48, 0), (128, 0)],
            CheckOpts {
                fit: Monument::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn monument_design_validates_under_the_masses_cap() {
        check_up_to(&tank(), MASSES).unwrap();
    }

    /// The mesh of `kind` in a `size` box at a full budget.
    fn mesh(kind: &str, size: [f32; 3]) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size,
            seed: 1,
            budget: 2000,
        };
        let params = crate::testing::toml_row(&format!(r#"{{ kind = "{kind}" }}"#));
        build_row("monument", params, &site).unwrap()
    }

    #[test]
    fn the_arch_is_open_through_z() {
        let size = [9.7, 10.3, 4.8];
        let m = mesh("pointed_arch", size);
        let (x, y) = (0.0, 0.2 * size[1]);
        let blocked = m.triangles.iter().any(|(tri, _)| crosses_z_ray(*tri, x, y));
        assert!(!blocked, "a triangle blocks the opening");
    }

    /// Whether the triangle `t` meets the line through `(x, y)` running along `z`.
    fn crosses_z_ray(t: [[f32; 3]; 3], x: f32, y: f32) -> bool {
        let d = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
        let [a, b, c] = t;
        let (s0, s1, s2) = (d(a, b), d(b, c), d(c, a));
        let neg = s0 < 0.0 || s1 < 0.0 || s2 < 0.0;
        let pos = s0 > 0.0 || s1 > 0.0 || s2 > 0.0;
        !(neg && pos)
    }
}
