//! A hen's egg lying on its side: a smooth surface of revolution, blunt at `-z`, pointier at `+z`.
//! Or a sunny-side-up fried egg: a lobed white slab with an off-centre yolk dome.

// On the module, as the lint fires inside serde's derive. `Hen {}` and `Fried {}` keep their
// braces because a unit variant of a tagged enum accepts unknown keys.
#![expect(
    clippy::empty_enums,
    reason = "serde's derive for the field-less `Hen {}` and `Fried {}`"
)]

use serde::Deserialize;

use crate::parts::mark::{On, mark};
use crate::prelude::*;
use crate::solid::{BallTier, Round, SideShading, ball};

/// Warm off-white shell: `swatch::WHITE` reads blue-grey, too cold for a hen's egg.
const SHELL: Colour = Colour::rgb(243, 236, 222);
/// Warm yolk yellow, pure orange drawing salmon.
const YOLK: Colour = swatch::YELLOW;
/// Browned tan of the crisp rim.
const CRISP: Colour = Colour::rgb(184, 128, 66);
/// Pale glint on the yolk.
const GLINT: Colour = Colour::rgb(255, 248, 230);

/// The egg recipe.
#[derive(Clone, Copy, Debug)]
pub struct Egg;

/// What an egg row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Params {
    /// A hen's egg.
    Hen {},
    /// A sunny-side-up fried egg.
    Fried {},
}

/// Segments round the egg.
const ROUND: usize = 16;

/// The egg's profile: `(share along its length, radius as a share of the widest radius)` from the
/// blunt end to the pointier end.
const PROFILE: [(f32, f32); 9] = [
    (0.08, 0.52),
    (0.18, 0.78),
    (0.30, 0.94),
    (0.42, 1.00),
    (0.53, 0.98),
    (0.64, 0.90),
    (0.74, 0.78),
    (0.84, 0.62),
    (0.92, 0.42),
];

impl Recipe for Egg {
    const NAME: &'static str = "egg";
    /// The whole egg: two pole fans and eight bands of sixteen.
    const FLOOR: u32 = 288;
    /// The prop box is a cube in exact metres, so the box must not stretch the egg.
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let model = match p {
            Params::Hen {} => egg(bounds),
            Params::Fried {} => fried(bounds),
        };
        m.try_add(&mut budget, model);
    }
}

/// The egg in `bounds`: `0.95` of the box depth long, its widest diameter `0.68` of that length,
/// shrunk whole only so it also fits the box's width and height.
fn egg(bounds: Box3) -> Model {
    let size = bounds.size();
    let length = 0.95 * size[2];
    let diameter = 0.68 * length;
    let shrink = [
        1.0,
        (0.95 * size[0] / diameter).min(1.0),
        (0.95 * size[1] / diameter).min(1.0),
    ]
    .into_iter()
    .fold(f32::INFINITY, f32::min);
    let (length, radius) = (length * shrink, 0.5 * diameter * shrink);
    let centre = bounds.center();

    let round = Round {
        axis: Axis::Z,
        centre: [centre[0], radius, centre[2]],
        radii: [radius; 2],
        sides: ROUND,
        turn: 0.0,
    };
    let stations: Vec<_> = std::iter::once((0.0, 0.0))
        .chain(PROFILE)
        .chain([(1.0, 0.0)])
        .map(|(t, share)| [(t - 0.5) * length, share])
        .collect();
    let solid =
        Solid::revolve(round, &stations, Caps::Neither, SideShading::Smooth).unwrap_or_default();
    let mut model = Model::new();
    model.add(solid, SHELL, Look::Gouraud);
    model
}

/// Points round the fried white, enough for its lobes to read round.
const OUTLINE_SIDES: usize = 26;

/// The white's radius at `theta` radians round its centre: unequal soft lobes with shallow,
/// rounded dents between them.
fn spread(theta: f32) -> f32 {
    1.0 + 0.11 * (3.0 * theta + 0.6).sin()
        + 0.09 * (5.0 * theta + 2.2).sin()
        + 0.05 * (2.0 * theta + 4.0).sin()
}

/// The top of the fried white, as a share of the box height.
const WHITE_TOP: f32 = 0.40;

/// The fried egg in `bounds`: a lobed white reaching all four sides, its top at `WHITE_TOP` of
/// the box, browned arcs along part of its rim, and an off-centre yolk dome reaching the box top.
fn fried(bounds: Box3) -> Model {
    let size = bounds.size();
    // Stretch the outline to touch all four sides of the box, keeping its dents concave.
    let raw: Vec<[f32; 2]> = (0..OUTLINE_SIDES)
        .map(|k| {
            let theta = std::f32::consts::TAU * k as f32 / OUTLINE_SIDES as f32;
            let r = spread(theta);
            let (sin, cos) = theta.sin_cos();
            [0.5 + 0.5 * r * cos, 0.5 + 0.5 * r * sin]
        })
        .collect();
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for &[x, z] in &raw {
        lo = [lo[0].min(x), lo[1].min(z)];
        hi = [hi[0].max(x), hi[1].max(z)];
    }
    let outline: Vec<[f32; 2]> = raw
        .iter()
        .map(|&[x, z]| [(x - lo[0]) / (hi[0] - lo[0]), (z - lo[1]) / (hi[1] - lo[1])])
        .collect();
    // A plate: `Solid::extrude` ear-clips a concave outline, so the dents survive.
    let white = Solid::plate(bounds, Axis::Y, &outline, [0.0, WHITE_TOP]).unwrap_or_default();
    let mut model = Model::new();
    model.add(white, SHELL, Look::Flat);

    // Browned arcs painted on the white's top along two rim arcs, their width tapering to
    // nothing at both ends.
    let mut arc = |start: usize, len: usize| {
        let shrink = |p: [f32; 2], by: f32| [0.5 + (p[0] - 0.5) * by, 0.5 + (p[1] - 0.5) * by];
        let edge: Vec<([f32; 2], [f32; 2])> = outline
            .iter()
            .skip(start)
            .take(len)
            .enumerate()
            .map(|(k, &p)| {
                let taper = (k as f32 / (len - 1) as f32 * std::f32::consts::PI).sin();
                (shrink(p, 0.98), shrink(p, 0.98 - 0.05 * taper))
            })
            .collect();
        // Each step is two triangles, the end ones one, as a decal's ring is convex.
        for (i, pair) in edge.windows(2).enumerate() {
            let &[(a, a_in), (b, b_in)] = pair else {
                continue;
            };
            let halves = [
                (i + 1 < len - 1).then_some([a, b, b_in]),
                (i > 0).then_some([a, b_in, a_in]),
            ];
            for ring in halves.into_iter().flatten() {
                mark(bounds, On::Top(WHITE_TOP), 0.02, &ring, CRISP)
                    .lay(&mut model, &mut Budget(u32::MAX));
            }
        }
    };
    // A longer arc towards `+z` and a shorter one across from it.
    arc(4, 6);
    arc(14, 5);

    // The yolk: a dome sunk slightly into the white, its pole at the top of the box.
    let centre = bounds.point_at([0.42, WHITE_TOP - 0.02, 0.44]);
    let yolk_h = bounds.max()[1] - centre[1];
    let stations: Vec<[f32; 2]> = [
        (0.0, 1.0),
        (0.18, 0.98),
        (0.45, 0.86),
        (0.72, 0.62),
        (0.92, 0.28),
        (1.0, 0.0),
    ]
    .iter()
    .map(|&(along, share)| [along * yolk_h, share])
    .collect();
    let round = Round {
        axis: Axis::Y,
        centre,
        radii: [0.21 * size[0], 0.21 * size[2]],
        sides: 10,
        turn: 0.0,
    };
    let yolk =
        Solid::revolve(round, &stations, Caps::Both, SideShading::Smooth).unwrap_or_default();
    model.add(yolk, YOLK, Look::Gouraud);

    // A small pale glint standing just proud of the yolk's dome.
    let glint = ball(BallTier::Ico)
        .scale([0.05 * size[0], 0.05 * size[1], 0.042 * size[2]])
        .translate(bounds.point_at([0.50, 0.89, 0.37]));
    model.add(glint, GLINT, Look::Flat);
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, check_recipe, corners_in, recipe_case, toml_row};

    fn mesh() -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: [0.2, 0.2, 0.2],
            seed: 0,
            budget: 1080,
        };
        build_row(Egg::NAME, toml_row(r#"{ kind = "hen" }"#), &site).expect("egg row")
    }

    #[test]
    fn egg_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("hen", r#"{ kind = "hen" }"#),
            recipe_case("fried", r#"{ kind = "fried" }"#),
        ];
        check_recipe::<Egg>(
            &cases,
            &[(108, 0)],
            CheckOpts {
                fit: Egg::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_egg_is_smooth_and_facing_out() {
        let mesh = mesh();
        assert!(!mesh.smooth.is_empty(), "some Gouraud triangles");
        assert_eq!(mesh.smooth.len(), 288, "the whole egg");
        // The axis runs along z at x = 0, y = the widest radius (0.68 * 0.95 * 0.2 / 2).
        let radius = 0.0646;
        for s in &mesh.smooth {
            let (corners, _) = mesh.triangles[s.triangle];
            let centre = [0, 1, 2].map(|a| corners.iter().map(|p| p[a]).sum::<f32>() / 3.0);
            let out = [centre[0], centre[1] - radius, 0.0];
            assert!(dot(facet(corners), out) > 0.0, "inward face {}", s.triangle);
        }
        let zs: Vec<f32> = mesh
            .triangles
            .iter()
            .flat_map(|(c, _)| c.iter().map(|p| p[2]))
            .collect();
        assert!(zs.iter().all(|z| z.abs() <= 0.1), "inside the cube");
        assert!(zs.iter().any(|z| *z < -0.09), "reaches the blunt end");
    }

    #[test]
    fn the_fried_egg_fills_its_box_at_the_floor_budget() {
        let fried_mesh = |budget| {
            let site = Site {
                size: [1.1, 0.2, 1.0],
                seed: 0,
                budget,
            };
            build_row(Egg::NAME, toml_row(r#"{ kind = "fried" }"#), &site).expect("fried egg row")
        };
        let at_floor = fried_mesh(288);
        let at_full = fried_mesh(2000);
        let tris = at_floor.triangles.len();
        assert!((200..=288).contains(&tris), "{tris} triangles");
        assert_eq!(tris, at_full.triangles.len(), "same draw at 288 and 2000");

        let eps = 1e-3;
        let whites = corners_in(&at_floor, SHELL);
        assert!(
            whites.iter().any(|p| p[0] <= -0.55 + eps),
            "white reaches -x"
        );
        assert!(
            whites.iter().any(|p| p[0] >= 0.55 - eps),
            "white reaches +x"
        );
        assert!(
            whites.iter().any(|p| p[2] <= -0.5 + eps),
            "white reaches -z"
        );
        assert!(whites.iter().any(|p| p[2] >= 0.5 - eps), "white reaches +z");
        let yolks = corners_in(&at_floor, YOLK);
        assert!(
            yolks.iter().any(|p| (p[1] - 0.2).abs() <= eps),
            "yolk reaches the top"
        );

        assert!(!corners_in(&at_floor, CRISP).is_empty(), "browned rim");

        // The glint stands proud of the yolk dome.
        let glints = corners_in(&at_floor, GLINT);
        assert!(
            glints.iter().any(|p| p[1] > 0.185),
            "glint not visible from above"
        );
    }
}
