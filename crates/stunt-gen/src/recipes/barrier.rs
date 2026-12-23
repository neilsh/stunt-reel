//! Barriers: a crossing arm on its mechanism cabinet (#2870) and a banded arm on a red box
//! (#2949), of our own designs.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{SideShading, taper_box};

/// The barrier recipe.
#[derive(Clone, Copy, Debug)]
pub struct Barrier;

/// Which barrier a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A lowered red-and-white arm running to `+x` from a cabinet with a counterweight.
    CrossingArm,
    /// A red box under a long arm along `z`, banded red and white.
    BoxedArm,
}

/// What a barrier row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which barrier it is.
    pub kind: Kind,
}

/// The point at the shares `x`, `y`, `z` of the row's box.
fn at(b: Box3, x: f32, y: f32, z: f32) -> [f32; 3] {
    b.point_at([x, y, z])
}

/// A tapered box over the shares `x`, `y`, `z`, with `[-x, +x, -z, +z]` top insets.
fn taper(b: Box3, x: [f32; 2], y: [f32; 2], z: [f32; 2], insets: [f32; 4]) -> Option<Solid> {
    let span = Box3::from_min_max(at(b, x[0], y[0], z[0]), at(b, x[1], y[1], z[1])).ok()?;
    Some(taper_box(insets, true).fit_box(span))
}

/// Adds `solid` in `colour` to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Option<Solid>, colour: Colour, look: Look) {
    if let Some(solid) = solid {
        let mut child = Model::new();
        child.add(solid, colour, look);
        m.try_add(budget, child);
    }
}

/// Where the arm starts and ends along `x`.
const ARM: [f32; 2] = [0.22, 1.0];
/// How far each cut between two bands leans toward the tip from the arm's foot to its top.
const LEAN: f32 = 0.05;
/// The bands along the arm.
const BANDS: u8 = 5;

/// The arm's section at share `t` of its length, cut at a lean, thinning toward the tip.
fn section(b: Box3, t: f32, lean: f32) -> Vec<[f32; 3]> {
    let x = ARM[0] + (ARM[1] - ARM[0]) * t;
    let (low, high) = (0.54 + 0.10 * t, 0.80 - 0.06 * t);
    vec![
        at(b, x, low, 0.62),
        at(b, x, low, 0.92),
        at(b, x + lean, high, 0.92),
        at(b, x + lean, high, 0.62),
    ]
}

/// The arm in slanted bands, red first.
fn arm(b: Box3, budget: &mut Budget, m: &mut Model) {
    for band in 0..BANDS {
        let t = |k: u8| f32::from(k) / f32::from(BANDS);
        // Both ends of the arm are cut square; only the joins lean.
        let lean = |k: u8| {
            if k == 0 || k == BANDS { 0.0 } else { LEAN }
        };
        let near = section(b, t(band), lean(band));
        let far = section(b, t(band + 1), lean(band + 1));
        let solid = Solid::loft(&[near, far], Caps::Both, SideShading::Faceted).ok();
        let colour = if band % 2 == 0 {
            swatch::RED
        } else {
            swatch::WHITE
        };
        add(m, budget, solid, colour, Look::Flat);
    }
}

/// A cabinet at the `-x` end under a sloped lid and a lamp, the arm from its `+z` face and a
/// counterweight wedge behind the pivot.
fn crossing_arm(b: Box3, budget: &mut Budget, m: &mut Model) {
    let stone = swatch::ROCK.darker(0.15);
    let cabinet = taper(
        b,
        [0.09, 0.27],
        [0.0, 0.80],
        [0.0, 0.66],
        [0.01, 0.01, 0.06, 0.0],
    );
    add(m, budget, cabinet, stone, Look::Flat);
    let lid = taper(
        b,
        [0.08, 0.28],
        [0.80, 0.90],
        [0.0, 0.66],
        [0.04, 0.04, 0.20, 0.10],
    );
    add(m, budget, lid, swatch::GREY.darker(0.40), Look::Flat);
    arm(b, budget, m);
    let weight = Profile::poly(&[
        [at(b, 0.0, 0.0, 0.0)[0], at(b, 0.0, 0.46, 0.0)[1]],
        [at(b, 0.10, 0.0, 0.0)[0], at(b, 0.0, 0.40, 0.0)[1]],
        [at(b, 0.22, 0.0, 0.0)[0], at(b, 0.0, 0.62, 0.0)[1]],
        [at(b, 0.22, 0.0, 0.0)[0], at(b, 0.0, 0.76, 0.0)[1]],
        [at(b, 0.0, 0.0, 0.0)[0], at(b, 0.0, 0.76, 0.0)[1]],
    ])
    .ok()
    .and_then(|profile| {
        let span = at(b, 0.0, 0.0, 0.68)[2]..at(b, 0.0, 0.0, 1.0)[2];
        Solid::extrude(&profile, Axis::Z, span, Caps::Both).ok()
    });
    add(m, budget, weight, swatch::GREY.darker(0.50), Look::Flat);
    let lamp = taper(
        b,
        [0.14, 0.22],
        [0.90, 1.0],
        [0.18, 0.50],
        [0.02, 0.02, 0.08, 0.08],
    );
    add(m, budget, lamp, swatch::SIGNAL_ORANGE, Look::Flat);
}

/// A red box, a grey neck and a long arm over them along `z` in red and white bands.
fn boxed_arm(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut part = |lo: [f32; 3], hi: [f32; 3], colour| {
        let solid = Box3::from_min_max(b.point_at(lo), b.point_at(hi))
            .ok()
            .map(Solid::box_);
        add(m, budget, solid, colour, Look::Flat);
    };
    part([0.0, 0.0, 0.43], [1.0, 0.68, 0.57], swatch::DARK_RED);
    part([0.4, 0.68, 0.48], [0.6, 0.78, 0.52], swatch::GREY);
    part([0.25, 0.78, 0.0], [0.75, 0.98, 1.0], swatch::RED);
    for band in [1.0f32, 3.0, 5.0, 7.0] {
        let z = [band, band + 1.0].map(|edge| edge / 9.0);
        part([0.2, 0.77, z[0]], [0.8, 1.0, z[1]], swatch::WHITE);
    }
}

impl Recipe for Barrier {
    const NAME: &'static str = "barrier";
    const FLOOR: u32 = 100;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(b) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::CrossingArm => crossing_arm(b, &mut budget, m),
            Kind::BoxedArm => boxed_arm(b, &mut budget, m),
        }
        m.ground(GroundKind::Plain, |_| true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn a_crossing_arm_fills_its_box_within_budget() {
        check_recipe::<Barrier>(
            &[recipe_case("crossing-arm", r#"{ kind = "crossing_arm" }"#)],
            &[(24, 0), (2500, 1)],
            CheckOpts {
                fit: Barrier::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn a_boxed_arm_fills_its_box_within_budget() {
        check_recipe::<Barrier>(
            &[recipe_case("boxed-arm", r#"{ kind = "boxed_arm" }"#)],
            &[(34, 20)],
            CheckOpts {
                fit: Barrier::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_arm_runs_to_plus_x_in_red_and_white_from_a_cabinet_at_minus_x() {
        let mut model = Model::new();
        let site = Site {
            size: [2.14, 0.48, 0.30],
            seed: 0,
            budget: 2000,
        };
        let params = Params {
            kind: Kind::CrossingArm,
        };
        Barrier::build(&params, &site, &mut model);
        let mesh = model.finish_with(site.size, Barrier::FIT);
        let corners = |colour: Colour| -> Vec<[f32; 3]> {
            mesh.corner_colours
                .iter()
                .zip(&mesh.triangles)
                .flat_map(|(colours, (points, _))| colours.iter().zip(points))
                .filter(|(c, _)| **c == colour.0)
                .map(|(_, p)| *p)
                .collect()
        };
        for band in [swatch::RED, swatch::WHITE] {
            assert!(corners(band).iter().any(|p| p[0] > 0.4), "{band:?}");
        }
        let cabinet = corners(swatch::ROCK.darker(0.15));
        assert!(!cabinet.is_empty());
        assert!(cabinet.iter().all(|p| p[0] < -0.4), "{cabinet:?}");
        let lamp = corners(swatch::SIGNAL_ORANGE);
        assert!(lamp.iter().any(|p| p[1] > 0.47), "{lamp:?}");
    }

    #[test]
    fn the_boxed_arm_is_longer_than_its_box() {
        let mut model = Model::new();
        let site = Site {
            size: [1.0, 3.0, 8.0],
            seed: 0,
            budget: 340,
        };
        let params = Params {
            kind: Kind::BoxedArm,
        };
        Barrier::build(&params, &site, &mut model);
        let mesh = model.finish_with(site.size, Barrier::FIT);
        let reach = |colour: Colour| {
            mesh.corner_colours
                .iter()
                .zip(&mesh.triangles)
                .flat_map(|(colours, (points, _))| colours.iter().zip(points))
                .filter(|(c, _)| **c == colour.0)
                .map(|(_, p)| p[2].abs())
                .fold(0.0, f32::max)
        };
        assert!(reach(swatch::WHITE) > 2.0 * reach(swatch::DARK_RED));
    }
}
