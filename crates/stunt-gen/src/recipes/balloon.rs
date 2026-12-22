//! Hot-air balloons (#2355): a shaded envelope in one of eight patterns of our own, over a mouth
//! collar, four ropes, a burner and a wicker basket.
//!
//! The envelope's outline, the patterns and the order of their colours are our own, chosen by eye.

// On the module, as the lint fires inside serde's derive. `Rainbow {}` keeps its braces because a
// unit variant of a tagged enum accepts unknown keys.
#![expect(
    clippy::empty_enums,
    reason = "serde's derive for the field-less `Rainbow {}`"
)]

use std::f32::consts::{PI, TAU};

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{BottomCap, Face, PrismSpec, SideShading, prism, rod};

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
    /// Signal red.
    Red,
    /// School-bus yellow.
    Yellow,
    /// Orange.
    Orange,
    /// Leaf green.
    Green,
    /// Royal blue.
    Blue,
    /// Violet.
    Violet,
}

/// What a balloon row says: its pattern and the colour of each of the pattern's roles.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Params {
    /// Six broad gores twisting from crown to mouth.
    Swirl {
        /// The front gore and every other one from it.
        first: Paint,
        /// The gores between those.
        second: Paint,
    },
    /// A lattice of large diamonds.
    Harlequin {
        /// The colour of half of the diamonds.
        first: Paint,
        /// The colour of the other half.
        second: Paint,
    },
    /// Level bands bent into six zigzags.
    Chevron {
        /// The band under the cap and every other one from it.
        first: Paint,
        /// The bands between those.
        second: Paint,
        /// The top cap.
        trim: Paint,
    },
    /// An eight-pointed sun hanging from the crown.
    Sunburst {
        /// The sun's points.
        first: Paint,
        /// The sky around them.
        second: Paint,
        /// The crown's middle.
        trim: Paint,
    },
    /// Level bands rippling in four waves.
    Waves {
        /// The second band from the crown and every third one from it.
        first: Paint,
        /// The third band from the crown and every third one from it.
        second: Paint,
        /// The top cap and every third band from it.
        trim: Paint,
    },
    /// Three staggered rows of five round dots.
    Dots {
        /// The ground.
        first: Paint,
        /// The dots.
        second: Paint,
    },
    /// Twelve upright gores in two colours by turns.
    Stripes {
        /// The front gore and every other one from it.
        first: Paint,
        /// The gores between those.
        second: Paint,
    },
    /// Twelve upright gores running red, orange, yellow, green, blue and violet from left to
    /// right, twice round.
    Rainbow {},
}

/// Coral pink: no swatch is pink; the island palette draws it as a pink-leaning red.
const PINK: Colour = Colour::rgb(236, 96, 130);
/// Maroon: no swatch is as deep as balloon maroon.
const MAROON: Colour = Colour::rgb(124, 34, 52);
/// Tan: the fabric's warm tan, between the wood and dirt swatches.
const TAN: Colour = Colour::rgb(196, 160, 104);
/// Orange: no swatch is orange.
const ORANGE: Colour = Colour::rgb(240, 140, 50);
/// Violet: no swatch is violet; deep enough to take the island palette's one violet entry.
const VIOLET: Colour = Colour::rgb(96, 60, 138);

/// The envelope's profile from crown to mouth, each a radius as a share of the half width and a
/// height as a share of the box.
const PROFILE: [(f32, f32); 8] = [
    (0.0, 1.0),
    (0.50, 0.968),
    (0.84, 0.895),
    (1.0, 0.785),
    (0.94, 0.66),
    (0.73, 0.52),
    (0.46, 0.38),
    (0.19, 0.25),
];

/// The half width over the height of the box the profile was drawn for.
const ASPECT: f32 = 0.35;

/// The columns and rows of the envelope a row with too small a budget for its pattern draws.
const COARSE: (u32, u32) = (12, 7);

impl Paint {
    /// The fabric's colour.
    const fn colour(self) -> Colour {
        match self {
            Self::White => swatch::WHITE,
            Self::Olive => swatch::FOLIAGE_OLIVE,
            Self::Pink => PINK,
            Self::Maroon => MAROON,
            Self::Tan => TAN,
            Self::Red => swatch::RED,
            Self::Yellow => swatch::YELLOW,
            Self::Orange => ORANGE,
            Self::Green => swatch::GREEN,
            Self::Blue => swatch::DARK_BLUE,
            Self::Violet => VIOLET,
        }
    }
}

/// `first` for an even `n`, else `second`.
const fn turn(n: i32, first: Paint, second: Paint) -> Paint {
    if n.rem_euclid(2) == 0 { first } else { second }
}

/// The whole part of `v`, towards minus infinity.
#[expect(
    clippy::cast_possible_truncation,
    reason = "grid coordinates are a few dozen"
)]
fn whole(v: f32) -> i32 {
    v.floor() as i32
}

/// The dot of [`Params::Dots`] nearest column `x` and row `y`, as the offset from its middle.
fn dot_offset(x: f32, y: f32) -> (f32, f32) {
    // Rows of dots four high, one apart, from row 2; the middle row is staggered.
    let row = whole((y - 1.5) / 5.0).clamp(0, 2);
    let shift = if row == 1 { 3.0 } else { 0.0 };
    (
        (x - shift).rem_euclid(6.0) - 3.0,
        y - (4.0 + 5.0 * row as f32),
    )
}

impl Params {
    /// The pattern's columns around and rows from crown to mouth.
    const fn grid(self) -> (u32, u32) {
        match self {
            Self::Swirl { .. } | Self::Chevron { .. } | Self::Stripes { .. } | Self::Rainbow {} => {
                (24, 14)
            }
            Self::Harlequin { .. } => (24, 16),
            Self::Sunburst { .. } | Self::Waves { .. } => (32, 14),
            Self::Dots { .. } => (30, 17),
        }
    }

    /// The share of the way from crown to mouth of the grid point at column `c` and row `k`.
    fn depth(self, c: u32, k: u32) -> f32 {
        let (_, rows) = self.grid();
        let level = k as f32 / rows as f32;
        // Bent rows flatten towards the crown and the mouth.
        let ease = (k.min(rows - k) as f32 / 2.0).min(1.0);
        match self {
            Self::Chevron { .. } => {
                let tooth = [-1.0, 0.0, 1.0, 0.0];
                level + 0.07 * ease * tooth.get((c % 4) as usize).copied().unwrap_or(0.0)
            }
            Self::Waves { .. } => level + 0.05 * ease * (TAU * c as f32 / 8.0).sin(),
            Self::Sunburst { .. } => {
                // Eight rows down to the sun's edge, six from there to the mouth.
                let edge = match c % 4 {
                    0 => 0.76,
                    2 => 0.30,
                    _ => 0.53,
                };
                if k <= 8 {
                    edge * k as f32 / 8.0
                } else {
                    edge + (1.0 - edge) * (k - 8) as f32 / 6.0
                }
            }
            _ => level,
        }
    }

    /// How far round, in radians, the pattern has turned at depth `v`.
    fn twist(self, v: f32) -> f32 {
        match self {
            Self::Swirl { .. } => PI * v,
            _ => 0.0,
        }
    }

    /// Whether the cell at column `c` and row `k` splits from its top at `c` to its bottom at
    /// `c + 1`, so the pattern's slanting edges run along the split.
    fn split_down(self, c: u32, k: u32) -> bool {
        match self {
            Self::Dots { .. } => {
                let (x, y) = dot_offset(c as f32 + 0.5, k as f32 + 0.5);
                (x < 0.0) != (y < 0.0)
            }
            _ => (c + k).is_multiple_of(2),
        }
    }

    /// The paint at column `x` and row `y` of the pattern's grid.
    fn paint(self, x: f32, y: f32) -> Paint {
        match self {
            Self::Swirl { first, second } => turn(whole(x / 4.0), first, second),
            Self::Harlequin { first, second } => {
                turn(whole((x + y) / 4.0) + whole((x - y) / 4.0), first, second)
            }
            Self::Chevron {
                first,
                second,
                trim,
            } => match whole(y / 2.0) {
                0 => trim,
                band => turn(band - 1, first, second),
            },
            Self::Sunburst {
                first,
                second,
                trim,
            } => match whole(y) {
                0..=2 => trim,
                3..=7 => first,
                _ => second,
            },
            Self::Waves {
                first,
                second,
                trim,
            } => match whole(y / 2.0) % 3 {
                0 => trim,
                1 => first,
                _ => second,
            },
            Self::Stripes { first, second } => turn(whole(x / 2.0), first, second),
            // Gores count up from right to left as seen from the front, so count back from red.
            Self::Rainbow {} => match (-1 - whole(x / 2.0)).rem_euclid(6) {
                0 => Paint::Red,
                1 => Paint::Orange,
                2 => Paint::Yellow,
                3 => Paint::Green,
                4 => Paint::Blue,
                _ => Paint::Violet,
            },
            Self::Dots { first, second } => {
                let (x, y) = dot_offset(x, y);
                if x.abs() < 2.0 && y.abs() < 2.0 && x.abs() + y.abs() < 3.0 {
                    second
                } else {
                    first
                }
            }
        }
    }
}

impl Recipe for Balloon {
    const NAME: &'static str = "balloon";
    /// The coarse envelope and the basket.
    const FLOOR: u32 = 168;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        // The pattern's envelope leaves room for the rigging below it.
        let fine = envelope(*p, bounds, p.grid());
        let envelope = if fine.tris() + RIGGING <= site.budget {
            fine
        } else {
            envelope(*p, bounds, COARSE)
        };
        m.try_add(&mut budget, envelope);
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
        let (first, second, trim) = match *p {
            Params::Rainbow {} => return Ok(()),
            Params::Swirl { first, second }
            | Params::Harlequin { first, second }
            | Params::Dots { first, second }
            | Params::Stripes { first, second } => (first, second, None),
            Params::Chevron {
                first,
                second,
                trim,
            }
            | Params::Sunburst {
                first,
                second,
                trim,
            }
            | Params::Waves {
                first,
                second,
                trim,
            } => (first, second, Some(trim)),
        };
        if first == second || trim == Some(second) || trim == Some(first) {
            return Err(RecipeError::invalid("a balloon's colours must differ"));
        }
        Ok(())
    }
}

/// The triangles of the basket, ropes, collar and burner.
const RIGGING: u32 = 128;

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

/// The profile's radius and height at share `v` of its length from crown to mouth.
fn profile(v: f32) -> (f32, f32) {
    let segments = || PROFILE.iter().zip(PROFILE.iter().skip(1));
    let length =
        |(&(r0, y0), &(r1, y1)): (&(f32, f32), &(f32, f32))| ((r1 - r0) * ASPECT).hypot(y1 - y0);
    let mut left = v.clamp(0.0, 1.0) * segments().map(length).sum::<f32>();
    for (from, to) in segments() {
        let span = length((from, to));
        if left <= span {
            let t = left / span;
            return (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
        }
        left -= span;
    }
    let [.., mouth] = PROFILE;
    mouth
}

/// The envelope of `p` on a grid of `columns` by `rows` sharing its corners, so it shades round
/// across the pattern's colour changes.
fn envelope(p: Params, bounds: Box3, (columns, rows): (u32, u32)) -> Model {
    let (full_columns, full_rows) = p.grid();
    // A coarse grid samples the pattern, unbent and unsplit, at its own cells.
    let fine = (columns, rows) == (full_columns, full_rows);
    let (across, down) = (
        full_columns as f32 / columns as f32,
        full_rows as f32 / rows as f32,
    );
    let mut solid = Solid::default();
    solid.verts.push(at(bounds, [0.0, 1.0, 0.0]));
    for k in 1..=rows {
        for c in 0..columns {
            let v = if fine {
                p.depth(c, k)
            } else {
                k as f32 / rows as f32
            };
            let (r, y) = profile(v);
            let (sin, cos) = (TAU * c as f32 / columns as f32 + p.twist(v)).sin_cos();
            solid.verts.push(at(bounds, [r * cos, y, r * sin]));
        }
    }
    let index = |c: u32, k: u32| {
        if k == 0 {
            0
        } else {
            1 + (k - 1) * columns + c % columns
        }
    };
    let mut colours = Vec::new();
    for k in 0..rows {
        for c in 0..columns {
            // Corners as (column, row) steps from the cell's top at `c`.
            let halves: [[(u32, u32); 3]; 2] = if !fine || p.split_down(c, k) {
                [[(0, 0), (1, 0), (1, 1)], [(0, 0), (1, 1), (0, 1)]]
            } else {
                [[(0, 0), (1, 0), (0, 1)], [(1, 0), (1, 1), (0, 1)]]
            };
            for half in halves {
                // The crown is one point, so a half with two corners there has no area.
                if k == 0 && half.iter().filter(|(_, row)| *row == 0).count() == 2 {
                    continue;
                }
                let (x, y) = half.iter().fold((0.0, 0.0), |(x, y), &(dx, dy)| {
                    (x + (c + dx) as f32 / 3.0, y + (k + dy) as f32 / 3.0)
                });
                solid.faces.push(Face {
                    v: half.map(|(dx, dy)| index(c + dx, k + dy)),
                    smooth: true,
                });
                colours.push(p.paint(x * across, y * down).colour().0);
            }
        }
    }
    let mut model = Model::new();
    model.add_painted(solid, colours, Look::Gouraud);
    // Fabric: without the mark, a level blue face at the crown would draw as water (#2935).
    model.ground(GroundKind::Plain, |_| true);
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
            sides: 12,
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
    use crate::model::UPRIGHT_COS;
    use crate::solid::{dot, facet, unit};
    use crate::testing::{CheckOpts, check_recipe, recipe_case, toml_row};

    const ROWS: [(&str, &str); 8] = [
        (
            "swirl",
            r#"{ kind = "swirl", first = "olive", second = "pink" }"#,
        ),
        (
            "harlequin",
            r#"{ kind = "harlequin", first = "maroon", second = "white" }"#,
        ),
        (
            "chevron",
            r#"{ kind = "chevron", first = "maroon", second = "tan", trim = "pink" }"#,
        ),
        (
            "sunburst",
            r#"{ kind = "sunburst", first = "yellow", second = "red", trim = "white" }"#,
        ),
        (
            "waves",
            r#"{ kind = "waves", first = "olive", second = "white", trim = "tan" }"#,
        ),
        (
            "dots",
            r#"{ kind = "dots", first = "red", second = "white" }"#,
        ),
        (
            "stripes",
            r#"{ kind = "stripes", first = "red", second = "white" }"#,
        ),
        ("rainbow", r#"{ kind = "rainbow" }"#),
    ];

    fn mesh(row: &str, budget: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: [7.0, 10.0, 7.0],
            seed: 0,
            budget,
        };
        build_row(Balloon::NAME, toml_row(row), &site).expect("row")
    }

    #[test]
    fn balloon_fills_its_box_within_its_budget() {
        let cases = ROWS.map(|(label, row)| recipe_case(label, row));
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
    fn each_pattern_draws_every_colour_on_a_shaded_envelope_facing_out() {
        for (label, row) in ROWS {
            let mesh = mesh(row, 1680);
            let envelope = mesh.smooth.len();
            assert!(envelope > 500, "{label}: the fine envelope, {envelope}");
            assert_eq!(mesh.triangles.len(), envelope + RIGGING as usize, "{label}");
            let painted: std::collections::HashSet<_> = mesh
                .smooth
                .iter()
                .filter_map(|s| mesh.corner_colours.get(s.triangle))
                .map(|corners| corners[0])
                .collect();
            let want = match label {
                "rainbow" => 6,
                _ if row.contains("trim") => 3,
                _ => 2,
            };
            assert_eq!(painted.len(), want, "{label}");
            for s in &mesh.smooth {
                let (corners, _) = mesh.triangles[s.triangle];
                let middle = [0, 2].map(|a| corners.iter().map(|p| p[a]).sum::<f32>());
                let normal = facet(corners);
                let out = dot(normal, [middle[0], 0.0, middle[1]]);
                assert!(out > 0.0 || normal[1] > 0.0, "{label}: inward face");
            }
        }
    }

    #[test]
    fn stripes_stand_upright_in_twelve_gores_of_the_rows_colours_in_order() {
        use Paint::{Blue, Green, Orange, Red, Violet, White, Yellow};
        for (row, order) in [
            (ROWS[6].1, [Red, White].repeat(6)),
            (
                ROWS[7].1,
                [Violet, Blue, Green, Yellow, Orange, Red].repeat(2),
            ),
        ] {
            // Both the fine envelope and the coarse one.
            for budget in [1680, 200] {
                let mesh = mesh(row, budget);
                for s in &mesh.smooth {
                    let (corners, _) = mesh.triangles[s.triangle];
                    let [x, z] = [0, 2].map(|a| corners.iter().map(|p| p[a]).sum::<f32>());
                    let turns = (z.atan2(x) / TAU).rem_euclid(1.0);
                    let gore = whole(turns * 12.0).rem_euclid(12);
                    let want = order[usize::try_from(gore).unwrap()].colour().0;
                    assert_eq!(mesh.corner_colours[s.triangle], [want; 3], "{row} {gore}");
                }
            }
        }
    }

    #[test]
    fn no_face_of_the_envelope_draws_a_ground_pattern_or_water() {
        let mesh = mesh(ROWS[7].1, 1680);
        let grounds: Vec<GroundKind> = mesh.materials.slots().map(|m| m.ground).collect();
        let mut level = 0;
        for s in &mesh.smooth {
            if unit(facet(mesh.triangles[s.triangle].0))[1].abs() <= UPRIGHT_COS {
                continue;
            }
            level += 1;
            let slot = usize::from(mesh.material_slot(s.triangle));
            assert_eq!(grounds[slot], GroundKind::Plain, "face {}", s.triangle);
        }
        assert!(level > 0);
    }

    #[test]
    fn a_small_budget_draws_the_coarse_envelope() {
        for (label, row) in ROWS {
            assert_eq!(mesh(row, 200).smooth.len(), 156, "{label}");
        }
    }

    #[test]
    fn a_row_with_a_repeated_or_unknown_colour_or_kind_is_refused() {
        for row in [
            r#"{ kind = "swirl", first = "white", second = "white" }"#,
            r#"{ kind = "swirl", first = "white", second = "purple" }"#,
            r#"{ kind = "dots", first = "white", second = "olive", trim = "pink" }"#,
            r#"{ kind = "waves", first = "white", second = "olive" }"#,
            r#"{ kind = "chevron", first = "white", second = "olive", trim = "olive" }"#,
            r#"{ kind = "checks", first = "white", second = "olive" }"#,
            r#"{ kind = "stripes", first = "red", second = "red" }"#,
            r#"{ kind = "rainbow", first = "red" }"#,
        ] {
            assert!(check_row(Balloon::NAME, toml_row(row)).is_err(), "{row}");
        }
    }
}
