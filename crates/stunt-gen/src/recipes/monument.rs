//! Monuments: statues, sculptures and gateways.
//!
//! The tank (#2576) is a chequered tan base with a dark pit and an authored tank silhouette,
//! built from building masses. The other kinds (#2335) are built from closed solids in the box's
//! own orientation, faces toward `+z`, every piece placed by shares of the box and colours chosen
//! by eye.

use core::f32::consts::FRAC_PI_4;

use serde::Deserialize;

use crate::parts::arcade::{Arcade, Head, arcade};
use crate::parts::post::post;
use crate::parts::roof::Roof;
use crate::prelude::*;
use crate::recipes::building::{Bands, BuildingParams, MASSES, Mass, build_masses, check_up_to};
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, taper_box, taper_sides};

/// The monument recipe.
#[derive(Clone, Copy, Debug)]
pub struct Monument;

/// Which monument a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A tank monument on a chequered base with a dark pit.
    Tank,
    /// A white sitting dog with dark ears and a red collar on a low plinth, facing `+z`.
    Dog,
    /// A pink stone gateway with one pointed opening through `z` under a green-topped roof slab.
    PointedArch,
    /// A grey-green moai head and torso with its nose along `+z` and a red-brown topknot.
    Moai,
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
            Kind::Dog => dog(bounds, &mut budget, m),
            Kind::PointedArch => pointed_arch(bounds, site.detail(), &mut budget, m),
            Kind::Moai => moai(bounds, &mut budget, m),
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

/// A square pyramid, apex up, filling the shares `lo` to `hi` of `b`.
fn pyramid(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Option<Solid> {
    let spec = PrismSpec {
        sides: 4,
        top_radius: 0.0,
        phase_radians: FRAC_PI_4,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    };
    part(b, lo, hi).map(|piece| prism(spec).fit_box(piece))
}

/// The dog's white coat.
const DOG_WHITE: Colour = swatch::WHITE;
/// The dog's muzzle, a shade off its coat so a test can find it.
const DOG_MUZZLE: Colour = Colour::hex(0xf4_f4_f4);
/// The dog's dark ears and eye patches.
const DOG_DARK: Colour = Colour::hex(0x3c_34_34);

/// A white dog sitting on a low grey plinth, facing `+z`: haunches, chest, forelegs, head and
/// muzzle, a dark nose, dark pointed ears and eye patches, and a red collar.
fn dog(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.1, 0.0, 0.05],
        [0.9, 0.06, 0.95],
        swatch::GREY,
    );
    if let Some(piece) = part(b, [0.18, 0.06, 0.08], [0.82, 0.42, 0.52]) {
        let haunches = taper_box([0.15, 0.15, 0.15, 0.15], true).fit_box(piece);
        add(m, budget, haunches, DOG_WHITE);
    }
    add_box(
        m,
        budget,
        b,
        [0.28, 0.30, 0.40],
        [0.72, 0.70, 0.72],
        DOG_WHITE,
    );
    let leg_half = 0.06 * b.width() / 2.0;
    let leg_height = 0.36 * b.height();
    for x in [0.36f32, 0.64] {
        let base = b.point_at([x, 0.06, 0.80]);
        m.try_add(budget, post(base, leg_height, leg_half, DOG_WHITE));
    }
    add_box(
        m,
        budget,
        b,
        [0.30, 0.66, 0.52],
        [0.70, 0.92, 0.82],
        DOG_WHITE,
    );
    add_box(
        m,
        budget,
        b,
        [0.40, 0.68, 0.82],
        [0.60, 0.80, 0.98],
        DOG_MUZZLE,
    );
    for x in [0.30f32, 0.62] {
        if let Some(ear) = pyramid(b, [x, 0.92, 0.60], [x + 0.08, 1.0, 0.72]) {
            add(m, budget, ear, DOG_DARK);
        }
    }
    add_box(
        m,
        budget,
        b,
        [0.45, 0.76, 0.98],
        [0.55, 0.81, 1.0],
        DOG_DARK,
    );
    for x in [0.37f32, 0.56] {
        add_box(
            m,
            budget,
            b,
            [x, 0.80, 0.82],
            [x + 0.07, 0.86, 0.83],
            DOG_DARK,
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.27, 0.62, 0.39],
        [0.73, 0.66, 0.73],
        swatch::DARK_RED,
    );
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

/// The moai's grey-green stone.
const MOAI_STONE: Colour = Colour::hex(0x7a_8a_68);
/// The moai's darker brow band.
const MOAI_BROW: Colour = Colour::hex(0x5c_6a_5a);
/// The moai's red-brown topknot.
const MOAI_TOPKNOT: Colour = Colour::hex(0x8c_4a_3a);

/// The moai's side outline as `[y, z]` shares of the box: back, crown, brow, nose, lips and
/// chin, the nose reaching `+z`.
const MOAI_OUTLINE: [[f32; 2]; 12] = [
    [0.0, 0.15],
    [0.0, 0.70],
    [0.38, 0.70],
    [0.42, 0.76],
    [0.50, 0.80],
    [0.62, 1.0],
    [0.74, 0.86],
    [0.82, 0.90],
    [0.92, 0.80],
    [0.92, 0.25],
    [0.60, 0.20],
    [0.40, 0.15],
];

/// A moai: a head and short torso extruded across `x` from its side outline, a dark band at the
/// brow and a red-brown topknot.
fn moai(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [lo, hi] = [b.min(), b.max()];
    let points =
        MOAI_OUTLINE.map(|[y, z]| [lo[1] + y * (hi[1] - lo[1]), lo[2] + z * (hi[2] - lo[2])]);
    let [x0, x1] = [0.10f32, 0.90].map(|x| lo[0] + x * (hi[0] - lo[0]));
    if let Ok(outline) = Profile::poly(&points)
        && let Ok(body) = Solid::extrude(&outline, Axis::X, x0..x1, Caps::Both)
    {
        add(m, budget, body, MOAI_STONE);
    }
    add_box(
        m,
        budget,
        b,
        [0.08, 0.80, 0.78],
        [0.92, 0.84, 0.92],
        MOAI_BROW,
    );
    add_box(
        m,
        budget,
        b,
        [0.20, 0.92, 0.30],
        [0.80, 1.0, 0.75],
        MOAI_TOPKNOT,
    );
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
            recipe_case("dog", r#"{ kind = "dog" }"#),
            recipe_case("pointed_arch", r#"{ kind = "pointed_arch" }"#),
            recipe_case("moai", r#"{ kind = "moai" }"#),
        ];
        check_recipe::<Monument>(
            &cases,
            &[(348, 0), (20, 1), (2500, 1), (182, 0), (48, 0), (44, 0)],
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
    fn the_dog_faces_plus_z() {
        let m = mesh("dog", [3.9, 4.9, 7.8]);
        let muzzle = DOG_MUZZLE.0;
        let corners: Vec<f32> = m
            .triangles
            .iter()
            .zip(&m.corner_colours)
            .flat_map(|((tri, _), colours)| {
                tri.iter()
                    .zip(colours)
                    .filter(|(_, c)| **c == muzzle)
                    .map(|(p, _)| p[2])
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(!corners.is_empty(), "no muzzle drawn");
        assert!(
            corners.iter().all(|&z| z > 0.3 * 7.8),
            "muzzle corners at {corners:?}"
        );
    }

    #[test]
    fn the_moai_nose_points_along_z() {
        let size = [0.22, 1.22, 0.44];
        let m = mesh("moai", size);
        let front = m
            .triangles
            .iter()
            .flat_map(|(tri, _)| tri.iter().copied())
            .max_by(|a, b| a[2].total_cmp(&b[2]))
            .unwrap();
        assert!(front[1] > 0.55 * size[1], "foremost corner at {front:?}");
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
