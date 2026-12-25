//! The tank monument (#2576): a chequered tan base with a dark pit and an authored tank
//! silhouette, preserving the proportions and colours drafted by eye for its row.
//!
//! The ball plinth is a slim tapered grey pillar on a darker step, an olive hexagonal collar that
//! flares upward and a faceted grey finial.

use serde::Deserialize;

use crate::parts::mark::{On, mark, rect};
use crate::parts::roof::Roof;
use crate::prelude::*;
use crate::recipes::building::{
    Bands, BuildingParams, MASSES, MASSES_FLOOR, Mass, build_masses, check_up_to,
};
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, taper_box};

/// The monument recipe.
#[derive(Clone, Copy, Debug)]
pub struct Monument;

/// Which monument a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A tank monument on a chequered base with a dark pit.
    Tank,
    /// A slim tapered grey pillar on a step, a flared olive collar and a faceted grey finial.
    BallPlinth,
}

/// What a monument row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which monument it is.
    pub kind: Kind,
}

/// The ball plinth's foot rectangle, pillar top and pillar inset shares.
const BALL_PLINTH_FOOT_P: [f32; 2] = [0.18, 0.82];
const BALL_PLINTH_FOOT_Q: [f32; 2] = [0.18, 0.82];
const BALL_PLINTH_TOP_T: f32 = 0.62;
const BALL_PLINTH_INSET: f32 = 0.20;
/// The darker stepped base under the pillar: its `p`/`q` shares and height share.
const BALL_PLINTH_STEP: [f32; 2] = [0.0, 1.0];
const BALL_PLINTH_STEP_T: f32 = 0.08;
/// The collar's side count: hexagonal rather than the pyramid's four.
const BALL_PLINTH_CAP_SIDES: usize = 6;
const BALL_PLINTH_CAP_T: [f32; 2] = [0.62, 0.73];
/// The collar's radius at its foot and how many times wider its top is.
const BALL_PLINTH_CAP_RADIUS: f32 = 0.24;
const BALL_PLINTH_CAP_FLARE: f32 = 1.7;
/// The finial's height shares: its foot, its widest ring and its point.
const BALL_PLINTH_GEM_T: [f32; 3] = [0.72, 0.84, 1.0];
/// The finial's radii at its foot and at its widest ring.
const BALL_PLINTH_GEM_RADIUS: [f32; 2] = [0.16, 0.30];
const BALL_PLINTH_GEM_SIDES: usize = 8;

impl Recipe for Monument {
    const NAME: &'static str = "monument";
    const FIT: FitMode = FitMode::Exact;
    const FLOOR: u32 = MASSES_FLOOR;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        match p.kind {
            Kind::Tank => {
                build_masses(&design(), site, m);
                paint_pit(site, m);
            }
            Kind::BallPlinth => ball_plinth(site, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        match p.kind {
            Kind::Tank => check_up_to(&design(), MASSES).map_err(RecipeError::from),
            Kind::BallPlinth => Ok(()),
        }
    }
}

/// The dark pit the turret stands in.
const PIT: Colour = Colour::hex(0x4c_1020);
/// The height of the bunker's roof, as a share of the box.
const ROOF: f32 = 0.7;

/// Paints the pit on the bunker's roof, when the roof was drawn.
fn paint_pit(site: &Site, m: &mut Model) {
    let Ok(b) = site.box3() else {
        return;
    };
    let roof = ROOF * b.height();
    let level = |c: [f32; 3]| (c[1] - roof).abs() < 1e-3;
    let roofed = m.solids.iter().any(|part| {
        let faces = part.solid.faces.iter();
        faces
            .into_iter()
            .any(|face| part.solid.corners(*face).into_iter().all(level))
    });
    // A short budget draws the bunker coarser, with no roof at this height.
    if !roofed {
        return;
    }
    let mut budget = Budget(site.budget.saturating_sub(m.tris()));
    let ring = rect([0.25, 0.75], [0.25, 0.75]);
    mark(b, On::Top(ROOF), 1e-3, &ring, PIT).lay(m, &mut budget);
}

/// The tank design.
fn design() -> BuildingParams {
    tank()
}

/// Builds the ball plinth directly from its four closed solids, spending in table order.
fn ball_plinth(site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else {
        return;
    };
    let mut budget = site.budget();
    let [width, height, length] = bounds.size();
    let min = bounds.min();
    let centre = bounds.center();
    let x_at = |p: f32| bounds.max()[0] - width * p;
    let z_at = |q: f32| min[2] + length * q;
    let y_at = |t: f32| min[1] + height * t;

    let xa = x_at(BALL_PLINTH_FOOT_P[0]);
    let xb = x_at(BALL_PLINTH_FOOT_P[1]);
    let (x0, x1) = (xa.min(xb), xa.max(xb));
    let (z0, z1) = (z_at(BALL_PLINTH_FOOT_Q[0]), z_at(BALL_PLINTH_FOOT_Q[1]));
    if let Ok(foot) = Box3::try_new([x0, y_at(0.0), z0], [x1, y_at(BALL_PLINTH_TOP_T), z1])
        && foot.has_volume()
    {
        let short = foot.width().min(foot.length());
        let ix = BALL_PLINTH_INSET * short / foot.width();
        let iz = BALL_PLINTH_INSET * short / foot.length();
        m.try_add_solid(
            &mut budget,
            taper_box([ix, ix, iz, iz], false).fit_box(foot),
            swatch::GREY,
            Look::Flat,
        );
    }

    let radius = BALL_PLINTH_CAP_RADIUS * width.min(length);
    let cap_y0 = y_at(BALL_PLINTH_CAP_T[0]);
    let cap_y1 = y_at(BALL_PLINTH_CAP_T[1]);
    let cap = prism(PrismSpec {
        sides: BALL_PLINTH_CAP_SIDES,
        top_radius: BALL_PLINTH_CAP_FLARE,
        phase_radians: 0.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    })
    .scale([radius, cap_y1 - cap_y0, radius])
    .translate([centre[0], cap_y0, centre[2]]);
    m.try_add_solid(&mut budget, cap, swatch::OLIVE_DRAB, Look::Flat);

    let [foot_r, wide_r] = BALL_PLINTH_GEM_RADIUS.map(|r| r * width.min(length));
    let [foot_t, wide_t, point_t] = BALL_PLINTH_GEM_T;
    let mut child = Model::new();
    for (t0, t1, r, top) in [
        (foot_t, wide_t, foot_r, wide_r / foot_r),
        (wide_t, point_t, wide_r, 0.0),
    ] {
        let half = prism(PrismSpec {
            sides: BALL_PLINTH_GEM_SIDES,
            top_radius: top,
            phase_radians: core::f32::consts::FRAC_PI_8,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Capped,
        })
        .scale([r, height * (t1 - t0), r])
        .translate([centre[0], y_at(t0), centre[2]]);
        child.add(half, swatch::GREY.lighter(0.15), Look::Flat);
    }
    m.try_add(&mut budget, child);

    // A darker stepped base spreads under the pillar; it is last so a short budget drops it first.
    let step_a = x_at(BALL_PLINTH_STEP[0]);
    let step_b = x_at(BALL_PLINTH_STEP[1]);
    if let Ok(step) = Box3::try_new(
        [step_a.min(step_b), y_at(0.0), z_at(BALL_PLINTH_STEP[0])],
        [
            step_a.max(step_b),
            y_at(BALL_PLINTH_STEP_T),
            z_at(BALL_PLINTH_STEP[1]),
        ],
    ) {
        m.try_add_solid(
            &mut budget,
            taper_box([0.0; 4], true).fit_box(step),
            swatch::GREY.darker(0.25),
            Look::Flat,
        );
    }
}

/// The chequered bunker base, dark pit, green turret and barrel.
fn tank() -> BuildingParams {
    let tan = Colour::hex(0xa0_8850);
    let cream = Colour::hex(0xd8_b878);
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
    use crate::testing::{CheckOpts, check_recipe, corners_in, recipe_case};

    #[test]
    fn monument_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("tank", r#"{ kind = "tank" }"#),
            recipe_case("ball-plinth", r#"{ kind = "ball_plinth" }"#),
        ];
        check_recipe::<Monument>(
            &cases,
            &[(348, 0), (20, 1), (2500, 1), (14, 0)],
            CheckOpts {
                fit: Monument::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_ball_plinth_collar_flares_under_a_pointed_finial() {
        let size = [2.0, 6.2, 2.0];
        let site = Site {
            size,
            seed: 0,
            budget: 200,
        };
        let mut m = Model::new();
        let params = Params {
            kind: Kind::BallPlinth,
        };
        Monument::build(&params, &site, &mut m);
        let mesh = m.finish_with(size, Monument::FIT);
        let radius = |colour: [u8; 3], high: bool| {
            let points = corners_in(&mesh, Colour(colour));
            let pick = |a: f32, b: f32| if high { a.max(b) } else { a.min(b) };
            let start = if high { f32::MIN } else { f32::MAX };
            let level = points.iter().map(|c| c[1]).fold(start, pick);
            points
                .iter()
                .filter(|c| (c[1] - level).abs() < 1e-3)
                .map(|c| c[0].hypot(c[2]))
                .fold(0.0, f32::max)
        };
        let collar = swatch::OLIVE_DRAB.0;
        assert!(radius(collar, true) > 1.4 * radius(collar, false));
        assert!(radius(swatch::GREY.lighter(0.15).0, true) < 1e-3);
    }

    #[test]
    fn monument_design_validates_under_the_masses_cap() {
        check_up_to(&design(), MASSES).unwrap();
    }

    /// Each painted mark a row shows is there at its own budget.
    #[test]
    fn the_rows_lose_no_mark_to_their_budgets() {
        let drawn = |budget| {
            let row = r#"{ kind = "tank" }"#;
            crate::testing::row_mesh::<Monument>(row, [1.62, 1.21, 1.62], 0, budget)
                .triangles
                .len()
        };
        assert_eq!(drawn(2000), drawn(100_000));
    }
}
