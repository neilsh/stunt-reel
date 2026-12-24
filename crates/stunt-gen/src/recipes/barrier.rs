//! Barriers: a crossing arm on its mechanism cabinet (#2870), a banded arm on a red box (#2949),
//! and a far row of the red boxes, of our own designs.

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
    /// A far row of boxed arms along the longer side.
    ArmRow,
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
        m.try_add_solid(budget, solid, colour, look);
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

/// A far row of boxed arms along the longer side: `round(long / 32) + 1` copies evenly spaced,
/// the end ones flush with the box ends, each a cabinet and a banded arm across the shorter side
/// (two white bands per copy and no neck, so four copies fit 200 triangles; a lone copy fills
/// the whole longer side).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "a box side is a few hundred metres, in copies of tens of metres"
)]
fn arm_row(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = b.min();
    let [width, height, length] = b.size();
    let across_x = width >= length;
    let (long, short) = if across_x {
        (width, length)
    } else {
        (length, width)
    };
    // `u` runs along the longer side, `v` across it, both in metres from the low corner.
    let at = |u: f32, y: f32, v: f32| {
        if across_x {
            [x0 + u, y0 + y, z0 + v]
        } else {
            [x0 + v, y0 + y, z0 + u]
        }
    };
    let copies = (long / 32.0).round().max(0.0) as usize + 1;
    let footprint = if copies == 1 { long } else { long / 8.0 };
    for i in 0..copies {
        let start = if copies == 1 {
            0.0
        } else {
            i as f32 * (long - footprint) / (copies - 1) as f32
        };
        let end = start + footprint;
        let mut part = |u0: f32, u1: f32, y1: f32, y2: f32, v0: f32, v1: f32, colour| {
            let solid = Box3::from_min_max(at(u0, y1, v0), at(u1, y2, v1))
                .ok()
                .map(Solid::box_);
            add(m, budget, solid, colour, Look::Flat);
        };
        part(
            start,
            end,
            0.0,
            0.68 * height,
            0.43 * short,
            0.57 * short,
            swatch::DARK_RED,
        );
        part(
            start + 0.25 * footprint,
            start + 0.75 * footprint,
            0.78 * height,
            0.98 * height,
            0.0,
            short,
            swatch::RED,
        );
        for band in [2.0f32, 6.0] {
            part(
                start + 0.2 * footprint,
                start + 0.8 * footprint,
                0.77 * height,
                height,
                band / 9.0 * short,
                (band + 1.0) / 9.0 * short,
                swatch::WHITE,
            );
        }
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
            Kind::ArmRow => arm_row(b, &mut budget, m),
        }
        m.ground(GroundKind::Plain, |_| true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, corners_in, recipe_case};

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
    fn an_arm_row_fills_its_box_within_budget() {
        check_recipe::<Barrier>(
            &[recipe_case("arm-row", r#"{ kind = "arm_row" }"#)],
            &[(0, 0), (2, 0)],
            CheckOpts {
                fit: Barrier::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// At its real box the row is four copies of 48 triangles, and loses nothing at 200.
    #[test]
    fn an_arm_row_at_96_metres_is_four_copies_within_200() {
        let build = |budget: u32| {
            let mut model = Model::new();
            let site = Site {
                size: [96.0, 3.0, 8.0],
                seed: 0,
                budget,
            };
            let params = Params { kind: Kind::ArmRow };
            Barrier::build(&params, &site, &mut model);
            model.finish_with(site.size, Barrier::FIT)
        };
        let at_200 = build(200);
        assert_eq!(at_200.triangles.len(), 192);
        assert_eq!(at_200, build(100_000), "budget dropped pieces");
        for band in [swatch::DARK_RED, swatch::RED, swatch::WHITE] {
            assert!(
                corners_in(&at_200, band).iter().any(|p| p[0] < -40.0),
                "{band:?} at the far end"
            );
            assert!(
                corners_in(&at_200, band).iter().any(|p| p[0] > 40.0),
                "{band:?} at the near end"
            );
        }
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
        for band in [swatch::RED, swatch::WHITE] {
            assert!(
                corners_in(&mesh, band).iter().any(|p| p[0] > 0.4),
                "{band:?}"
            );
        }
        let cabinet = corners_in(&mesh, swatch::ROCK.darker(0.15));
        assert!(!cabinet.is_empty());
        assert!(cabinet.iter().all(|p| p[0] < -0.4), "{cabinet:?}");
        let lamp = corners_in(&mesh, swatch::SIGNAL_ORANGE);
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
            corners_in(&mesh, colour)
                .iter()
                .map(|p| p[2].abs())
                .fold(0.0, f32::max)
        };
        assert!(reach(swatch::WHITE) > 2.0 * reach(swatch::DARK_RED));
    }
}
