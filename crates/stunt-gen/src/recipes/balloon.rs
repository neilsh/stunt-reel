//! Hot-air balloons (#2355): a twelve-gore envelope painted in panels, checks or bands, over a
//! mouth collar, four ropes, a burner and a wicker basket.
//!
//! The envelope's outline and the order of its colours are our own, chosen by eye.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, facing, prism, rod};

/// The balloon recipe.
#[derive(Clone, Copy, Debug)]
pub struct Balloon;

/// A balloon fabric colour.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Paint {
    /// Off-white.
    White,
    /// Olive green.
    Olive,
    /// Coral pink.
    Pink,
    /// Dark red.
    Maroon,
    /// Warm tan.
    Tan,
}

/// What a balloon row says: its pattern and the colour of each of the pattern's roles.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Params {
    /// Upright panels two gores wide, taking turns.
    Panels {
        /// The panels beside the front one.
        first: Paint,
        /// The front (`+z`) panel and every other one from it.
        second: Paint,
    },
    /// A checkerboard of one cell per gore and band.
    Checks {
        /// The colour of half of the cells.
        first: Paint,
        /// The colour of the other half.
        second: Paint,
    },
    /// Level bands taking turns, with a ring of its own colour under the top cap.
    Bands {
        /// The band under the ring and every other one from it.
        first: Paint,
        /// The top cap and the bands between those.
        second: Paint,
        /// The ring under the top cap.
        crown: Paint,
    },
}

/// Coral pink: no swatch is pink; the island palette draws it as a pink-leaning red.
const PINK: Colour = Colour::rgb(236, 96, 130);
/// Maroon: no swatch is as deep as balloon maroon.
const MAROON: Colour = Colour::rgb(124, 34, 52);
/// Tan: the fabric's warm tan, between the wood and dirt swatches.
const TAN: Colour = Colour::rgb(196, 160, 104);

/// The gores around the envelope.
const GORES: u32 = 12;

/// The envelope's rings from crown to mouth, each a radius as a share of the half width and a
/// height as a share of the box.
const RINGS: [(f32, f32); 8] = [
    (0.0, 1.0),
    (0.50, 0.968),
    (0.84, 0.895),
    (1.0, 0.785),
    (0.94, 0.66),
    (0.73, 0.52),
    (0.46, 0.38),
    (0.19, 0.25),
];

impl Paint {
    /// The fabric's colour.
    const fn colour(self) -> Colour {
        match self {
            Self::White => swatch::WHITE,
            Self::Olive => swatch::FOLIAGE_OLIVE,
            Self::Pink => PINK,
            Self::Maroon => MAROON,
            Self::Tan => TAN,
        }
    }
}

impl Params {
    /// The paint of the cell at gore `gore` (from `+x` towards `+z`) and band `band` (from the
    /// crown).
    const fn cell(self, gore: u32, band: u32) -> Paint {
        match self {
            Self::Panels { first, second } => turn(gore / 2, first, second),
            Self::Checks { first, second } => turn(gore + band, first, second),
            Self::Bands {
                first,
                second,
                crown,
            } => match band {
                0 => second,
                1 => crown,
                _ => turn(band, first, second),
            },
        }
    }
}

/// `first` for an even `n`, else `second`.
const fn turn(n: u32, first: Paint, second: Paint) -> Paint {
    if n.is_multiple_of(2) { first } else { second }
}

impl Recipe for Balloon {
    const NAME: &'static str = "balloon";
    /// The envelope and the basket.
    const FLOOR: u32 = 168;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        m.try_add(&mut budget, envelope(*p, bounds));
        m.try_add(
            &mut budget,
            block(
                bounds,
                [-0.12, 0.0, -0.12],
                [0.12, 0.085, 0.12],
                swatch::WOOD,
            ),
        );
        m.try_add(&mut budget, ropes(bounds));
        m.try_add(&mut budget, collar(bounds));
        m.try_add(
            &mut budget,
            block(
                bounds,
                [-0.14, 0.085, -0.14],
                [0.14, 0.102, 0.14],
                swatch::DARK_WOOD,
            ),
        );
        m.try_add(&mut budget, burner(bounds));
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let (Params::Panels { first, second }
        | Params::Checks { first, second }
        | Params::Bands { first, second, .. }) = *p;
        if first == second {
            return Err(RecipeError::invalid(
                "a balloon's first and second colours must differ",
            ));
        }
        Ok(())
    }
}

/// The point at `x` and `z` shares of the half width and length from the middle and `y` share of
/// the height above the floor.
fn at(bounds: Box3, [x, y, z]: [f32; 3]) -> [f32; 3] {
    let centre = bounds.center();
    let size = bounds.size();
    [
        centre[0] + 0.5 * size[0] * x,
        bounds.min()[1] + size[1] * y,
        centre[2] + 0.5 * size[2] * z,
    ]
}

/// The envelope, one flat cell per gore and band.
fn envelope(p: Params, bounds: Box3) -> Model {
    let mut model = Model::new();
    let angle = |gore: f32| std::f32::consts::TAU * gore / GORES as f32;
    let point = |(r, y): (f32, f32), gore: u32| {
        let (sin, cos) = angle(gore as f32).sin_cos();
        at(bounds, [r * cos, y, r * sin])
    };
    for (band, (&top, &low)) in (0..).zip(RINGS.iter().zip(RINGS.iter().skip(1))) {
        for gore in 0..GORES {
            let ring = [
                point(low, gore),
                point(low, gore + 1),
                point(top, gore + 1),
                point(top, gore),
            ];
            let (sin, cos) = angle(gore as f32 + 0.5).sin_cos();
            // The crown's cells face mostly up, the rest mostly outward.
            let out = if band == 0 {
                [0.0, 1.0, 0.0]
            } else {
                [cos, 0.0, sin]
            };
            model.add(facing(&ring, out), p.cell(gore, band).colour(), Look::Flat);
        }
    }
    model
}

/// A closed box between the shares `low` and `high` of `bounds` ([`at`]).
fn block(bounds: Box3, low: [f32; 3], high: [f32; 3], colour: Colour) -> Model {
    let mut model = Model::new();
    if let Ok(b) = Box3::from_min_max(at(bounds, low), at(bounds, high)) {
        model.add(Solid::box_(b), colour, Look::Flat);
    }
    model
}

/// The leather collar around the mouth, its floor the mouth's dark opening.
fn collar(bounds: Box3) -> Model {
    let mut model = Model::new();
    if let Ok(b) = Box3::from_min_max(
        at(bounds, [-0.2, 0.23, -0.2]),
        at(bounds, [0.2, 0.256, 0.2]),
    ) {
        let ring = prism(PrismSpec {
            sides: GORES as usize,
            top_radius: 1.0,
            phase_radians: 0.0,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Capped,
        });
        model.add(ring.fit_box(b), swatch::DARK_WOOD, Look::Flat);
    }
    model
}

/// The four ropes from the basket's rim to the mouth.
fn ropes(bounds: Box3) -> Model {
    let mut model = Model::new();
    let radius = 0.008 * bounds.size()[0];
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let rope = rod(
            at(bounds, [0.11 * x, 0.1, 0.11 * z]),
            at(bounds, [0.125 * x, 0.245, 0.125 * z]),
            radius,
            3,
        );
        model.add(rope, swatch::BLACK, Look::Flat);
    }
    model
}

/// The burner on two crossed struts between the ropes.
fn burner(bounds: Box3) -> Model {
    let mut model = block(
        bounds,
        [-0.07, 0.165, -0.07],
        [0.07, 0.2, 0.07],
        swatch::CHROME,
    );
    let radius = 0.006 * bounds.size()[0];
    for z in [-1.0, 1.0] {
        let strut = rod(
            at(bounds, [-0.118, 0.172, -0.118 * z]),
            at(bounds, [0.118, 0.172, 0.118 * z]),
            radius,
            3,
        );
        model.add(strut, swatch::BLACK, Look::Flat);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case, toml_row};

    const PANELS: &str = r#"{ kind = "panels", first = "olive", second = "pink" }"#;
    const CHECKS: &str = r#"{ kind = "checks", first = "maroon", second = "white" }"#;
    const BANDS: &str = r#"{ kind = "bands", first = "maroon", second = "tan", crown = "pink" }"#;

    /// The envelope's triangles in `paint`, of the full-budget model of `row`.
    fn painted(row: &str, paint: Paint) -> usize {
        let site = Site {
            size: [7.0, 10.0, 7.0],
            seed: 0,
            budget: 1680,
        };
        let mesh = build_row(Balloon::NAME, toml_row(row), &site).expect("row");
        mesh.corner_colours
            .iter()
            .filter(|corners| corners.first() == Some(&paint.colour().0))
            .count()
    }

    #[test]
    fn balloon_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("panels", PANELS),
            recipe_case("checks", CHECKS),
            recipe_case("bands", BANDS),
        ];
        check_recipe::<Balloon>(
            &cases,
            &[(168, 0)],
            CheckOpts {
                fit: Balloon::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn each_pattern_shares_its_cells_among_its_colours() {
        // The top cap is 12 triangles and each of the six bands below it 24.
        assert_eq!(painted(PANELS, Paint::Olive), 78);
        assert_eq!(painted(PANELS, Paint::Pink), 78);
        assert_eq!(painted(CHECKS, Paint::Maroon), 78);
        assert_eq!(painted(CHECKS, Paint::White), 78);
        assert_eq!(painted(BANDS, Paint::Pink), 24);
        assert_eq!(painted(BANDS, Paint::Maroon), 72);
        assert_eq!(painted(BANDS, Paint::Tan), 60);
    }

    #[test]
    fn a_row_without_two_colours_or_with_an_unknown_one_is_refused() {
        for row in [
            r#"{ kind = "checks", first = "white", second = "white" }"#,
            r#"{ kind = "checks", first = "white", second = "purple" }"#,
            r#"{ kind = "panels", first = "white", second = "olive", crown = "pink" }"#,
            r#"{ kind = "bands", first = "white", second = "olive" }"#,
            r#"{ kind = "stripes", first = "white", second = "olive" }"#,
        ] {
            assert!(check_row(Balloon::NAME, toml_row(row)).is_err(), "{row}");
        }
    }
}
