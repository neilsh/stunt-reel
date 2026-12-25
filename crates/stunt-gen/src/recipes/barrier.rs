//! Barriers: a crossing arm on its mechanism cabinet (#2870), a banded arm on a red box (#2949),
//! and a far row of the red boxes, of our own designs.

use serde::Deserialize;

use crate::parts::mark::{On, mark, rect};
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

/// Adds `solid` in `colour` to `m` when `budget` can pay for it, and says whether it did.
fn add(
    m: &mut Model,
    budget: &mut Budget,
    solid: Option<Solid>,
    colour: Colour,
    look: Look,
) -> bool {
    solid.is_some_and(|solid| m.try_add_solid(budget, solid, colour, look))
}

/// White bands painted round the arm in `arm`, which runs along `axis`, each from and to a share
/// of its length.
fn paint_bands(
    arm: Box3,
    axis: Axis,
    bands: impl IntoIterator<Item = [f32; 2]>,
    budget: &mut Budget,
    m: &mut Model,
) {
    let [x0, y0, z0] = arm.min();
    let [w, _, l] = arm.size();
    let below = FaceFrame {
        o: [x0, y0, z0],
        u: [w, 0.0, 0.0],
        v: [0.0, 0.0, l],
    };
    for band in bands {
        let (top, sides) = if axis == Axis::X {
            (rect(band, [0.0, 1.0]), [On::Front(1.0), On::Back(0.0)])
        } else {
            (rect([0.0, 1.0], band), [On::Left(0.0), On::Right(1.0)])
        };
        let white = swatch::WHITE;
        mark(arm, On::Top(1.0), 1e-4, &top, white).lay(m, budget);
        for side in sides {
            mark(arm, side, 1e-4, &rect(band, [0.0, 1.0]), white).lay(m, budget);
        }
        m.try_decal(budget, &below, 1e-3, &top, white);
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
    let part = |lo: [f32; 3], hi: [f32; 3]| Box3::from_min_max(b.point_at(lo), b.point_at(hi)).ok();
    let cabinet = part([0.0, 0.0, 0.43], [1.0, 0.68, 0.57]).map(Solid::box_);
    add(m, budget, cabinet, swatch::DARK_RED, Look::Flat);
    let neck = part([0.4, 0.68, 0.48], [0.6, 0.78, 0.52]).map(Solid::box_);
    add(m, budget, neck, swatch::GREY, Look::Flat);
    let Some(arm) = part([0.25, 0.78, 0.0], [0.75, 1.0, 1.0]) else {
        return;
    };
    if add(m, budget, Some(Solid::box_(arm)), swatch::RED, Look::Flat) {
        let bands = [1.0f32, 3.0, 5.0, 7.0].map(|band| [band / 9.0, (band + 1.0) / 9.0]);
        paint_bands(arm, Axis::Z, bands, budget, m);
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
        let part = |lo: [f32; 3], hi: [f32; 3]| {
            Box3::from_min_max(at(lo[0], lo[1], lo[2]), at(hi[0], hi[1], hi[2])).ok()
        };
        let cabinet = part(
            [start, 0.0, 0.43 * short],
            [end, 0.68 * height, 0.57 * short],
        )
        .map(Solid::box_);
        add(m, budget, cabinet, swatch::DARK_RED, Look::Flat);
        let Some(arm) = part(
            [start + 0.25 * footprint, 0.78 * height, 0.0],
            [start + 0.75 * footprint, height, short],
        ) else {
            continue;
        };
        if add(m, budget, Some(Solid::box_(arm)), swatch::RED, Look::Flat) {
            let bands = [2.0f32, 6.0].map(|band| [band / 9.0, (band + 1.0) / 9.0]);
            // The arm runs across the row.
            let axis = if across_x { Axis::Z } else { Axis::X };
            paint_bands(arm, axis, bands, budget, m);
        }
    }
}

impl Recipe for Barrier {
    const NAME: &'static str = "barrier";
    const FIT: FitMode = FitMode::Exact;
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

    /// At its real box the row is four copies of 40 triangles, and loses nothing at 200.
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
        assert_eq!(at_200.triangles.len(), 160);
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

    /// Each painted mark a row shows is there at its own budget.
    #[test]
    fn the_rows_lose_no_mark_to_their_budgets() {
        for (row, size, budget) in [
            (r#"{ kind = "boxed_arm" }"#, [1.0, 3.0, 8.0], 340),
            (r#"{ kind = "boxed_arm" }"#, [1.0, 3.0, 8.0], 200),
            (r#"{ kind = "arm_row" }"#, [96.0, 3.0, 8.0], 200),
            (r#"{ kind = "crossing_arm" }"#, [2.14, 0.48, 0.3], 240),
        ] {
            let drawn = |budget| {
                crate::testing::row_mesh::<Barrier>(row, size, 0, budget)
                    .triangles
                    .len()
            };
            assert_eq!(
                drawn(budget),
                drawn(100_000),
                "{row} in {size:?} at {budget}"
            );
        }
    }
}
