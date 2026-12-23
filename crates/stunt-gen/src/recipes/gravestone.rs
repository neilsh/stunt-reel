//! Gravestones (#2870): a flared-arm cross on a tapered pillar, a shield-shaped slab and a pair of
//! leaning tablets, all of our own design.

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
    /// A dark slab widening to a point, with a pale diamond inlay.
    Shield,
    /// Two pointed tablets leaning back, with a spine between them.
    Double,
}

/// An extra a gravestone row may add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A ring behind the arms of a cross.
    Ring,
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

/// A flared cross on a tapered pillar and a sloped foot, with a ring behind it when `ring`.
fn cross(cx: Cx, ring: bool, budget: &mut Budget, m: &mut Model) {
    let main = swatch::ROCK.darker(0.15);
    let pale = swatch::ROCK.lighter(0.25);
    let arms: Vec<[f32; 2]> = CROSS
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
    add(m, budget, solid, pale);
    let pillar = cx.taper([0.27, 0.73], [0.14, 0.46], [0.27, 0.73], [0.16; 4]);
    add(m, budget, pillar, main);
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
    add(m, budget, foot, main);
    if ring {
        add(m, budget, Some(hoop(cx)), main);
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
fn shield(cx: Cx, budget: &mut Budget, m: &mut Model) {
    let bevel = SHIELD.map(|[x, y]| [0.5 + (x - 0.5) * 0.80, 0.60 + (y - 0.60) * 0.80]);
    let slab = cx.loft_xy(&[(&SHIELD, 0.30), (&SHIELD, 0.56), (&bevel, 0.72)]);
    add(m, budget, slab, swatch::BLACK);
    let base = cx.taper(
        [0.0, 1.0],
        [0.0, 0.20],
        [0.0, 1.0],
        [0.13, 0.13, 0.20, 0.14],
    );
    add(m, budget, base, swatch::GREY.darker(0.45));
    let diamond = cx.front_decal(&[
        [0.5, 0.74, 0.73],
        [0.60, 0.62, 0.73],
        [0.5, 0.50, 0.73],
        [0.40, 0.62, 0.73],
    ]);
    add(m, budget, Some(diamond), swatch::GREY.darker(0.15));
}

/// The `-x` tablet's outline, as `(x, y)` shares; the other is its mirror.
const TABLET: [[f32; 2]; 7] = [
    [0.05, 0.22],
    [0.05, 0.70],
    [0.13, 0.90],
    [0.27, 1.0],
    [0.41, 0.90],
    [0.485, 0.70],
    [0.485, 0.22],
];

/// The `z` share of a tablet's leaning front at height share `y`.
fn lean(y: f32) -> f32 {
    0.78 - 0.28 * (y - 0.22)
}

/// Two pointed tablets leaning back over a base, a spine between them and a plaque on each.
fn double(cx: Cx, budget: &mut Budget, m: &mut Model) {
    for mirrored in [false, true] {
        let x = |x: f32| if mirrored { 1.0 - x } else { x };
        let back: Vec<[f32; 3]> = TABLET.iter().map(|&[u, v]| cx.p(x(u), v, 0.30)).collect();
        let front: Vec<[f32; 3]> = TABLET
            .iter()
            .map(|&[u, v]| cx.p(x(u), v, lean(v)))
            .collect();
        let tablet = Solid::loft(&[back, front], Caps::Both, SideShading::Faceted).ok();
        add(m, budget, tablet, swatch::WALL);
    }
    let base = cx.taper(
        [0.0, 1.0],
        [0.0, 0.24],
        [0.0, 1.0],
        [0.06, 0.06, 0.18, 0.10],
    );
    add(m, budget, base, swatch::GREY.darker(0.30));
    let spine = cx.taper(
        [0.45, 0.55],
        [0.22, 0.82],
        [0.36, 0.84],
        [0.3, 0.3, 0.0, 0.45],
    );
    add(m, budget, spine, swatch::GREY.darker(0.30));
    for mirrored in [false, true] {
        let x = |x: f32| if mirrored { 1.0 - x } else { x };
        let plaque = [
            [0.13, 0.42],
            [0.40, 0.42],
            [0.40, 0.66],
            [0.27, 0.76],
            [0.13, 0.66],
        ]
        .map(|[u, v]| [x(u), v, lean(v) + 0.012]);
        add(
            m,
            budget,
            Some(cx.front_decal(&plaque)),
            swatch::GREY.darker(0.15),
        );
    }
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
            Kind::Cross => cross(cx, p.features.contains(&Feature::Ring), &mut budget, m),
            Kind::Shield => shield(cx, &mut budget, m),
            Kind::Double => double(cx, &mut budget, m),
        }
        m.ground(GroundKind::Plain, |_| true);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Ring) && p.kind != Kind::Cross {
            return Err(RecipeError::invalid("a ring is only for a cross"));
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
            recipe_case("plain-cross", r#"{ kind = "cross" }"#),
            recipe_case("shield", r#"{ kind = "shield" }"#),
            recipe_case("double", r#"{ kind = "double" }"#),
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

    #[test]
    fn a_ring_is_refused_off_a_cross() {
        let params = Params {
            kind: Kind::Shield,
            features: vec![Feature::Ring],
        };
        assert!(Gravestone::check(&params).is_err());
    }
}
