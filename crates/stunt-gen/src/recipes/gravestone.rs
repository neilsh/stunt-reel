//! Gravestones (#2870): a flared-arm cross on a tapered pillar, a shield-shaped slab and a slant
//! marker with a plaque, all of our own design.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{SideShading, facing, taper_box};

/// The gravestone recipe.
#[derive(Clone, Copy, Debug)]
pub struct Gravestone;

/// Which gravestone a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A flared-arm cross on a tapered pillar and one sloped foot.
    Cross,
    /// A slab widening to a point, with a diamond inlay.
    Shield,
    /// A low wedge whose face leans back, with a plaque on it.
    Slant,
}

/// An extra a gravestone row may add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A ring behind the arms of a cross.
    Ring,
}

/// The stone a cross or a shield is cut from.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stone {
    /// Dark grey, or black on a shield.
    Dark,
    /// Pale rock on a cross, pale grey on a shield.
    Light,
}

/// What a gravestone row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which gravestone it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
    /// The stone; a cross is light and a shield dark when not named.
    #[serde(default)]
    pub stone: Option<Stone>,
}

/// Lays out shares of the row's box: `x` across, `y` up from the floor, `z` from back to front.
#[derive(Clone, Copy)]
struct Cx {
    b: Box3,
}

impl Cx {
    fn p(self, x: f32, y: f32, z: f32) -> [f32; 3] {
        self.b.point_at([x, y, z])
    }

    /// A tapered box over the shares `x`, `y`, `z`, with `[-x, +x, -z, +z]` top insets.
    fn taper(self, x: [f32; 2], y: [f32; 2], z: [f32; 2], insets: [f32; 4]) -> Option<Solid> {
        let span = Box3::from_min_max(self.p(x[0], y[0], z[0]), self.p(x[1], y[1], z[1])).ok()?;
        Some(taper_box(insets, true).fit_box(span))
    }

    /// The closed loft of the `(x, y)` outlines at their `z` shares, faceted.
    fn loft_xy(self, sections: &[(&[[f32; 2]], f32)]) -> Option<Solid> {
        let rings: Vec<Vec<[f32; 3]>> = sections
            .iter()
            .map(|&(outline, z)| outline.iter().map(|&[x, y]| self.p(x, y, z)).collect())
            .collect();
        Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
    }

    /// A flat polygon facing `+z` through the shares `points`.
    fn front_decal(self, points: &[[f32; 3]]) -> Solid {
        let ring: Vec<[f32; 3]> = points.iter().map(|&[x, y, z]| self.p(x, y, z)).collect();
        facing(&ring, [0.0, 0.0, 1.0])
    }
}

/// Adds `solid` in `colour` to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Option<Solid>, colour: Colour) {
    if let Some(solid) = solid {
        let mut child = Model::new();
        child.add(solid, colour, Look::Flat);
        m.try_add(budget, child);
    }
}

/// The outline of the cross's arms, as `(x, y)` shares.
const CROSS: [[f32; 2]; 12] = [
    [0.35, 1.0],
    [0.65, 1.0],
    [0.57, 0.785],
    [0.92, 0.818],
    [0.92, 0.692],
    [0.57, 0.725],
    [0.67, 0.455],
    [0.33, 0.455],
    [0.43, 0.725],
    [0.08, 0.692],
    [0.08, 0.818],
    [0.43, 0.785],
];

/// The arms of a cross without a ring: shorter in the upright, on a taller pillar.
const SQUAT_CROSS: [[f32; 2]; 12] = [
    [0.35, 1.0],
    [0.65, 1.0],
    [0.57, 0.797],
    [0.92, 0.838],
    [0.92, 0.682],
    [0.57, 0.723],
    [0.67, 0.495],
    [0.33, 0.495],
    [0.43, 0.723],
    [0.08, 0.682],
    [0.08, 0.838],
    [0.43, 0.797],
];

/// A flared cross on a tapered pillar and a sloped foot, with a ring behind it when `ring`;
/// without one the pillar is broader and taller.
fn cross(cx: Cx, ring: bool, stone: Stone, budget: &mut Budget, m: &mut Model) {
    let (arms_colour, pillar_colour, foot_colour) = match stone {
        Stone::Light => (
            swatch::ROCK.lighter(0.25),
            swatch::ROCK.darker(0.15),
            swatch::ROCK.darker(0.15),
        ),
        Stone::Dark => (
            swatch::GREY.darker(0.30),
            swatch::GREY.darker(0.55),
            swatch::GREY.darker(0.30),
        ),
    };
    let outline = if ring { CROSS } else { SQUAT_CROSS };
    let arms: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[x, y]| {
            let p = cx.p(x, y, 0.0);
            [p[0], p[1]]
        })
        .collect();
    let solid = Profile::poly(&arms).ok().and_then(|profile| {
        let span = cx.p(0.0, 0.0, 0.39)[2]..cx.p(0.0, 0.0, 0.61)[2];
        Solid::extrude(&profile, Axis::Z, span, Caps::Both).ok()
    });
    add(m, budget, solid, arms_colour);
    let pillar = if ring {
        cx.taper([0.27, 0.73], [0.14, 0.46], [0.27, 0.73], [0.16; 4])
    } else {
        cx.taper([0.22, 0.78], [0.14, 0.50], [0.22, 0.78], [0.12; 4])
    };
    add(m, budget, pillar, pillar_colour);
    let square = |inset: f32, y: f32| {
        vec![
            cx.p(inset, y, inset),
            cx.p(1.0 - inset, y, inset),
            cx.p(1.0 - inset, y, 1.0 - inset),
            cx.p(inset, y, 1.0 - inset),
        ]
    };
    let foot = Solid::loft(
        &[square(0.0, 0.0), square(0.0, 0.05), square(0.19, 0.14)],
        Caps::Both,
        SideShading::Faceted,
    )
    .ok();
    add(m, budget, foot, foot_colour);
    if ring {
        add(m, budget, Some(hoop(cx)), pillar_colour);
    }
}

/// An octagonal hoop round the crossing, as flat quads: rims in and out, faces front and back.
fn hoop(cx: Cx) -> Solid {
    const OUTER: f32 = 0.31;
    const INNER: f32 = 0.235;
    const Z: [f32; 2] = [0.44, 0.56];
    let [width, height, _] = cx.b.size();
    let aspect = width / height.max(1e-6);
    let at = |k: usize, r: f32, z: f32| {
        let a = (22.5 + 45.0 * k as f32).to_radians();
        cx.p(0.5 + r * a.cos(), 0.755 + aspect * r * a.sin(), z)
    };
    let mut hoop = Solid::default();
    for k in 0..8 {
        let mid = (45.0 + 45.0 * k as f32).to_radians();
        let out = [mid.cos(), mid.sin(), 0.0];
        let inward = [-out[0], -out[1], 0.0];
        for (r, normal) in [(OUTER, out), (INNER, inward)] {
            let ring = [
                at(k, r, Z[0]),
                at(k + 1, r, Z[0]),
                at(k + 1, r, Z[1]),
                at(k, r, Z[1]),
            ];
            hoop.append(facing(&ring, normal));
        }
        for (z, normal) in [(Z[0], [0.0, 0.0, -1.0]), (Z[1], [0.0, 0.0, 1.0])] {
            let ring = [
                at(k, OUTER, z),
                at(k + 1, OUTER, z),
                at(k + 1, INNER, z),
                at(k, INNER, z),
            ];
            hoop.append(facing(&ring, normal));
        }
    }
    hoop
}

/// The shield's outline, as `(x, y)` shares.
const SHIELD: [[f32; 2]; 5] = [
    [0.24, 0.18],
    [0.10, 0.70],
    [0.5, 1.0],
    [0.90, 0.70],
    [0.76, 0.18],
];

/// A shield-shaped slab with a bevelled face, a sloped base and a pale diamond inlay.
fn shield(cx: Cx, stone: Stone, budget: &mut Budget, m: &mut Model) {
    let (slab_colour, base_colour, diamond_colour) = match stone {
        Stone::Dark => (
            swatch::BLACK,
            swatch::GREY.darker(0.45),
            swatch::GREY.darker(0.15),
        ),
        Stone::Light => (
            swatch::GREY.darker(0.15),
            swatch::GREY.lighter(0.20),
            swatch::GREY.darker(0.45),
        ),
    };
    let bevel = SHIELD.map(|[x, y]| [0.5 + (x - 0.5) * 0.80, 0.60 + (y - 0.60) * 0.80]);
    let slab = cx.loft_xy(&[(&SHIELD, 0.30), (&SHIELD, 0.56), (&bevel, 0.72)]);
    add(m, budget, slab, slab_colour);
    let base = cx.taper(
        [0.0, 1.0],
        [0.0, 0.20],
        [0.0, 1.0],
        [0.13, 0.13, 0.20, 0.14],
    );
    add(m, budget, base, base_colour);
    let diamond = cx.front_decal(&[
        [0.5, 0.74, 0.73],
        [0.60, 0.62, 0.73],
        [0.5, 0.50, 0.73],
        [0.40, 0.62, 0.73],
    ]);
    add(m, budget, Some(diamond), diamond_colour);
}

/// The slant stone's outline, as `(x, y)` shares.
const WEDGE: [[f32; 2]; 6] = [
    [0.06, 0.32],
    [0.94, 0.32],
    [0.94, 0.84],
    [0.80, 1.0],
    [0.20, 1.0],
    [0.06, 0.84],
];

/// The plaque's outline, as `(x, y)` shares.
const PLAQUE: [[f32; 2]; 8] = [
    [0.18, 0.47],
    [0.23, 0.43],
    [0.77, 0.43],
    [0.82, 0.47],
    [0.82, 0.77],
    [0.77, 0.81],
    [0.23, 0.81],
    [0.18, 0.77],
];

/// The `z` share of the slant stone's leaning face at height share `y`.
fn slope(y: f32) -> f32 {
    0.94 - 0.70 * (y - 0.32) / 0.68
}

/// A dark wedge leaning back over a chamfered base, a brass plaque raised on its face.
fn slant(cx: Cx, budget: &mut Budget, m: &mut Model) {
    let stone = swatch::GREY.darker(0.50);
    let back: Vec<[f32; 3]> = WEDGE.iter().map(|&[x, y]| cx.p(x, y, 0.06)).collect();
    let face: Vec<[f32; 3]> = WEDGE.iter().map(|&[x, y]| cx.p(x, y, slope(y))).collect();
    let wedge = Solid::loft(&[back, face], Caps::Both, SideShading::Faceted).ok();
    add(m, budget, wedge, stone);
    let nosing = cx.taper([0.06, 0.94], [0.13, 0.32], [0.06, 0.94], [0.0; 4]);
    add(m, budget, nosing, stone);
    let step = |inset: f32, y: f32| {
        vec![
            cx.p(inset, y, inset),
            cx.p(1.0 - inset, y, inset),
            cx.p(1.0 - inset, y, 1.0 - inset),
            cx.p(inset, y, 1.0 - inset),
        ]
    };
    let base = Solid::loft(
        &[step(0.0, 0.0), step(0.0, 0.09), step(0.05, 0.15)],
        Caps::Both,
        SideShading::Faceted,
    )
    .ok();
    add(m, budget, base, swatch::GREY.darker(0.40));
    // The plaque's outline shrunk about its middle, `proud` of the leaning face.
    let on_face = |scale: f32, proud: f32| -> Vec<[f32; 3]> {
        PLAQUE
            .iter()
            .map(|&[x, y]| {
                let (x, y) = (0.5 + (x - 0.5) * scale, 0.62 + (y - 0.62) * scale);
                cx.p(x, y, slope(y) + proud)
            })
            .collect()
    };
    let rim = Solid::loft(
        &[on_face(1.0, -0.02), on_face(0.95, 0.05)],
        Caps::Both,
        SideShading::Faceted,
    )
    .ok();
    add(m, budget, rim, swatch::WOOD.darker(0.20));
    let field = facing(&on_face(0.82, 0.06), [0.0, 0.0, 1.0]);
    add(m, budget, Some(field), swatch::GOLD.darker(0.15));
}

impl Recipe for Gravestone {
    const NAME: &'static str = "gravestone";
    const FLOOR: u32 = 140;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(b) = site.box3() else {
            return;
        };
        let cx = Cx { b };
        let mut budget = site.budget();
        match p.kind {
            Kind::Cross => cross(
                cx,
                p.features.contains(&Feature::Ring),
                p.stone.unwrap_or(Stone::Light),
                &mut budget,
                m,
            ),
            Kind::Shield => shield(cx, p.stone.unwrap_or(Stone::Dark), &mut budget, m),
            Kind::Slant => slant(cx, &mut budget, m),
        }
        m.ground(GroundKind::Plain, |_| true);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Ring) && p.kind != Kind::Cross {
            return Err(RecipeError::invalid("a ring is only for a cross"));
        }
        if p.stone.is_some() && p.kind == Kind::Slant {
            return Err(RecipeError::invalid("a slant stone has one colour"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn gravestones_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case("ring-cross", r#"{ kind = "cross", features = ["ring"] }"#),
            recipe_case("dark-cross", r#"{ kind = "cross", stone = "dark" }"#),
            recipe_case("shield", r#"{ kind = "shield" }"#),
            recipe_case("light-shield", r#"{ kind = "shield", stone = "light" }"#),
            recipe_case("slant", r#"{ kind = "slant" }"#),
        ];
        check_recipe::<Gravestone>(
            &cases,
            &[(164, 0), (62, 0), (58, 0), (2500, 1)],
            CheckOpts {
                fit: Gravestone::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The corners of the mesh of `text`, in a 1 by 2 by 1 box, that carry `colour`.
    fn corners(text: &str, colour: Colour) -> Vec<[f32; 3]> {
        let mut model = Model::new();
        let site = Site {
            size: [1.0, 2.0, 1.0],
            seed: 0,
            budget: 2000,
        };
        let params: Params = toml::from_str(text).expect("params");
        Gravestone::build(&params, &site, &mut model);
        let mesh = model.finish_with(site.size, Gravestone::FIT);
        mesh.corner_colours
            .iter()
            .zip(&mesh.triangles)
            .flat_map(|(colours, (corners, _))| colours.iter().zip(corners))
            .filter(|(c, _)| **c == colour.0)
            .map(|(_, p)| *p)
            .collect()
    }

    #[test]
    fn the_plaque_and_the_diamond_face_plus_z() {
        for (row, inlay) in [
            (r#"kind = "slant""#, swatch::GOLD.darker(0.15)),
            (r#"kind = "shield""#, swatch::GREY.darker(0.15)),
        ] {
            let points = corners(row, inlay);
            assert!(!points.is_empty(), "{row}");
            assert!(points.iter().all(|p| p[2] > 0.0), "{row}: {points:?}");
        }
    }

    #[test]
    fn a_cross_spreads_its_arms_across_x() {
        let points = corners(r#"kind = "cross""#, swatch::ROCK.lighter(0.25));
        let widest = |axis: usize| points.iter().map(|p| p[axis].abs()).fold(0.0_f32, f32::max);
        assert!(widest(0) > 2.0 * widest(2), "{points:?}");
    }

    #[test]
    fn a_ring_reaches_round_the_arms() {
        let rock = swatch::ROCK.darker(0.15);
        let high = |row: &str| corners(row, rock).iter().any(|p| p[1] > 1.2);
        assert!(high("kind = \"cross\"\nfeatures = [\"ring\"]"));
        assert!(!high(r#"kind = "cross""#));
    }

    #[test]
    fn the_stone_picks_the_colours() {
        let dark_cross = "kind = \"cross\"\nstone = \"dark\"";
        let light_shield = "kind = \"shield\"\nstone = \"light\"";
        assert!(corners(dark_cross, swatch::ROCK.lighter(0.25)).is_empty());
        assert!(!corners(dark_cross, swatch::GREY.darker(0.55)).is_empty());
        assert!(corners(light_shield, swatch::BLACK).is_empty());
        assert!(!corners(light_shield, swatch::GREY.lighter(0.20)).is_empty());
        assert!(!corners(r#"kind = "shield""#, swatch::BLACK).is_empty());
    }

    #[test]
    fn a_ring_is_refused_off_a_cross() {
        let params = Params {
            kind: Kind::Shield,
            features: vec![Feature::Ring],
            stone: None,
        };
        assert!(Gravestone::check(&params).is_err());
    }

    #[test]
    fn a_slant_stone_takes_no_stone() {
        let params = Params {
            kind: Kind::Slant,
            features: Vec::new(),
            stone: Some(Stone::Light),
        };
        assert!(Gravestone::check(&params).is_err());
    }
}
