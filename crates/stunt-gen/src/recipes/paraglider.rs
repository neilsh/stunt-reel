//! A ram-air paraglider: an arcing eleven-cell canopy over a seated pilot, pilot facing `+z`.

// On the module, as the lint fires inside serde's derive. `RamAir {}` keeps its braces because a
// unit variant of a tagged enum accepts unknown keys.
#![expect(
    clippy::empty_enums,
    reason = "serde's derive for the field-less `RamAir {}`"
)]

use std::f32::consts::TAU;

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{Face, ball, rod};

/// The paraglider recipe.
#[derive(Clone, Copy, Debug)]
pub struct Paraglider;

/// What a paraglider row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Params {
    /// A ram-air canopy.
    RamAir {},
}

/// Span stations: twenty-two segments, two to a cell, eleven cells across.
const SPAN: usize = 22;
/// Cells across the canopy.
const CELLS: usize = 11;

/// The airfoil section, in loop order from the leading edge over the top to the trailing edge
/// and back underneath: `(chord share from the leading edge, height as a share of the section's
/// thickness)`. Rounded nose, curved top, flatter underside, thin trailing edge.
const SECTION: [(f32, f32); 8] = [
    (0.00, 0.40),
    (0.12, 0.88),
    (0.45, 1.00),
    (0.80, 0.55),
    (1.00, 0.15),
    (0.80, 0.05),
    (0.40, 0.00),
    (0.12, 0.12),
];

/// The span share at span segment `i`'s start, `-1` at one tip and `1` at the other.
fn span_share(i: usize) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "a few dozen stations")]
    let s = i as f32 / SPAN as f32;
    2.0 * s - 1.0
}

/// The middle chord as a share of the box depth, for a span about twice the chord.
const CHORD: f32 = 0.62;

/// The canopy's chord at span share `s`, elliptical in planform, narrowing to rounded tips.
fn chord(size: [f32; 3], s: f32) -> f32 {
    CHORD * size[2] * (1.0 - 0.95 * s * s).max(0.0).sqrt()
}

/// The height of the canopy's baseline (the section's underside line) at span share `s`: level
/// in the middle, `0.18` of the box height lower at the tips.
fn baseline(size: [f32; 3], s: f32) -> f32 {
    size[1] * (0.92 - 0.18 * s * s)
}

/// The section's thickness at span share `s`.
fn thickness(size: [f32; 3], s: f32) -> f32 {
    size[1] * 0.08 * (0.30 + 0.70 * chord(size, s) / (CHORD * size[2]))
}

/// The leading edge's depth at span share `s`, swept back a little towards the tips; the middle
/// chord sits centred over the pilot.
fn leading(size: [f32; 3], s: f32) -> f32 {
    0.5 * CHORD * size[2] - 0.08 * size[2] * s * s
}

/// The canopy vertex at span share `s` and section point `j`, in box metres.
fn canopy_point(size: [f32; 3], s: f32, j: usize) -> [f32; 3] {
    let (cf, dy) = SECTION
        .get(j % SECTION.len())
        .copied()
        .unwrap_or((0.0, 0.0));
    let half = 0.5 * size[0];
    [
        s * half,
        baseline(size, s) + dy * thickness(size, s),
        leading(size, s) - cf * chord(size, s),
    ]
}

/// The middle of the section at span share `s`, for outward-face checks in tests.
#[cfg(test)]
fn section_centre(size: [f32; 3], s: f32) -> [f32; 3] {
    let j = 6;
    let p = canopy_point(size, s, j);
    [
        p[0],
        p[1] + 0.4 * thickness(size, s),
        p[2] - 0.15 * chord(size, s),
    ]
}

/// The colour of a canopy face in span segment `i` (cell `i / 2`) and section segment `k`
/// (`0..4` over the top, `4` at the trailing edge, `5..8` underneath).
fn canopy_colour(i: usize, k: usize) -> Colour {
    let cell = i / 2;
    let dist = cell.abs_diff(CELLS / 2);
    if k < 4 {
        // Over the top: a yellow chevron swept forward towards the tips on a dark-blue field,
        // white at the leading and trailing edges, the tip cells all blue.
        let chevron = 2usize.saturating_sub(dist / 2);
        if dist == CELLS / 2 {
            swatch::DARK_BLUE
        } else if k == chevron {
            swatch::YELLOW
        } else if k == 0 || k == 3 {
            swatch::WHITE
        } else {
            swatch::DARK_BLUE
        }
    } else if dist >= 4 {
        // Underneath: white, with blue tips.
        swatch::DARK_BLUE
    } else {
        swatch::WHITE
    }
}

/// The canopy as one closed lofted solid sharing corners across its cells, with a colour a face.
fn canopy(size: [f32; 3]) -> (Solid, Vec<[u8; 3]>) {
    let mut solid = Solid::default();
    for i in 0..=SPAN {
        for j in 0..SECTION.len() {
            solid.verts.push(canopy_point(size, span_share(i), j));
        }
    }
    let index = |i: usize, j: usize| -> u32 {
        #[expect(clippy::cast_possible_truncation, reason = "a few hundred corners")]
        {
            (i * SECTION.len() + j % SECTION.len()) as u32
        }
    };
    let mut colours = Vec::new();
    for i in 0..SPAN {
        for k in 0..SECTION.len() {
            let (a, b, c, d) = (
                index(i, k),
                index(i + 1, k),
                index(i + 1, k + 1),
                index(i, k + 1),
            );
            for face in [[a, b, c], [a, c, d]] {
                solid.faces.push(Face {
                    v: face,
                    smooth: true,
                });
                colours.push(canopy_colour(i, k).0);
            }
        }
    }
    // Tip caps as fans about each tip section's middle.
    for (i, flip) in [(0usize, false), (SPAN, true)] {
        let tip: Vec<[f32; 3]> = (0..SECTION.len())
            .map(|j| canopy_point(size, span_share(i), j))
            .collect();
        let centre = tip.iter().fold([0.0; 3], |acc, p| {
            [acc[0] + p[0], acc[1] + p[1], acc[2] + p[2]]
        });
        let n = SECTION.len() as f32;
        let centre = centre.map(|v| v / n);
        solid.verts.push(centre);
        #[expect(clippy::cast_possible_truncation, reason = "a few hundred corners")]
        let c = (solid.verts.len() - 1) as u32;
        for j in 0..SECTION.len() {
            let (a, b) = (index(i, j), index(i, j + 1));
            let face = if flip { [c, b, a] } else { [c, a, b] };
            solid.faces.push(Face {
                v: face,
                smooth: false,
            });
            colours.push(swatch::DARK_BLUE.0);
        }
    }
    (solid, colours)
}

/// A point in box shares: `x` and `z` as shares of the half extents, `y` as a share of the height.
fn at(size: [f32; 3], x: f32, y: f32, z: f32) -> [f32; 3] {
    [x * 0.5 * size[0], y * size[1], z * 0.5 * size[2]]
}

/// One piece of the pilot or rigging as its own model, for the budget ledger.
fn piece(solid: Solid, colour: Colour, look: Look) -> Model {
    let mut model = Model::new();
    model.add(solid, colour, look);
    model
}

/// The pilot's torso: oval rings leaning back as they rise, lofted smooth.
fn torso(size: [f32; 3]) -> Solid {
    let rings: Vec<Vec<[f32; 3]>> = [
        (0.17f32, 0.105f32, 0.06f32, 0.10f32),
        (0.24, 0.115, 0.01, 0.11),
        (0.30, 0.10, -0.06, 0.09),
    ]
    .into_iter()
    .map(|(y, rx, z, rz)| {
        (0..8)
            .map(|k| {
                #[expect(clippy::cast_precision_loss, reason = "eight corners")]
                let (sin, cos) = (TAU * k as f32 / 8.0).sin_cos();
                at(size, rx * cos, y, z + rz * sin)
            })
            .collect()
    })
    .collect();
    Solid::loft(&rings, Caps::Both, crate::solid::SideShading::Smooth).unwrap_or_default()
}

/// The eleven-cell canopy, its sixteen suspension lines and the seated pilot, in budget order.
fn build_paraglider(size: [f32; 3], budget: &mut Budget, m: &mut Model) {
    // Canopy first.
    let (solid, colours) = canopy(size);
    let mut wing = Model::new();
    wing.add_painted(solid, colours, Look::Gouraud);
    m.try_add(budget, wing);

    // Helmet: a small red ball.
    let helmet = ball(BallTier::Fine)
        .scale([0.075 * size[0], 0.055 * size[1], 0.075 * size[2]])
        .translate(at(size, 0.0, 0.345, -0.10));
    m.try_add(budget, piece(helmet, swatch::RED, Look::Gouraud));

    // Torso, leaning back into the harness seat behind it.
    m.try_add(budget, piece(torso(size), swatch::DARK_BLUE, Look::Gouraud));
    let pack = Solid::cuboid(0.26 * size[0], 0.17 * size[1], 0.16 * size[2])
        .translate(at(size, 0.0, 0.13, -0.26));
    m.try_add(budget, piece(pack, swatch::BLACK, Look::Flat));
    let seat = Solid::cuboid(0.24 * size[0], 0.05 * size[1], 0.30 * size[2])
        .translate(at(size, 0.0, 0.11, -0.02));
    m.try_add(budget, piece(seat, swatch::NAVY_GREY, Look::Flat));

    let limb_r = 0.024 * size[1];
    for side in [-1.0f32, 1.0] {
        // Thigh forward, shin down to the boot, arm raised to its riser.
        let hip = at(size, side * 0.10, 0.17, 0.04);
        let knee = at(size, side * 0.13, 0.16, 0.42);
        let ankle = at(size, side * 0.13, 0.045, 0.38);
        let shoulder = at(size, side * 0.19, 0.285, -0.04);
        let hand = at(size, side * 0.24, 0.34, 0.02);
        for (a, b, colour) in [
            (hip, knee, swatch::NAVY_GREY),
            (knee, ankle, swatch::NAVY_GREY),
            (shoulder, hand, swatch::DARK_BLUE),
        ] {
            m.try_add(budget, piece(rod(a, b, limb_r, 6), colour, Look::Gouraud));
        }
        let boot = Solid::cuboid(0.10 * size[0], 0.045 * size[1], 0.20 * size[2]).translate(at(
            size,
            side * 0.13,
            0.0,
            0.44,
        ));
        m.try_add(budget, piece(boot, swatch::BLACK, Look::Flat));
    }

    // Suspension lines from a riser at each hand to four points under each half of the canopy,
    // front (section point 7) and back (section point 5). The points are on the section at their
    // own span share, within a few centimetres of the loft, not on its corners.
    let line_r = 0.0025 * size[1];
    for side in [-1.0f32, 1.0] {
        let riser = at(size, side * 0.24, 0.35, 0.02);
        for &s in &[0.22f32, 0.48, 0.72, 0.94] {
            for j in [7usize, 5] {
                let top = canopy_point(size, side * s, j);
                m.try_add(
                    budget,
                    piece(rod(riser, top, line_r, 3), swatch::BLACK, Look::Flat),
                );
            }
        }
    }
}

impl Recipe for Paraglider {
    const NAME: &'static str = "paraglider";
    /// The canopy and pilot without every line.
    const FLOOR: u32 = 600;
    /// Exact metres, so the box's depth does not stretch the chord.
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(_p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        build_paraglider(bounds.size(), &mut budget, m);
        // Fabric and clothing: unmarked, the level blue faces would draw as water (#2935).
        m.ground(GroundKind::Plain, |_| true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, check_recipe, recipe_case, toml_row};

    const SIZE: [f32; 3] = [1.8, 2.0, 1.5];

    fn mesh() -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget: 2000,
        };
        build_row(Paraglider::NAME, toml_row(r#"{ kind = "ram_air" }"#), &site)
            .expect("paraglider row")
    }

    #[test]
    fn paraglider_fills_its_box_within_its_budget() {
        let cases = [recipe_case("ram-air", r#"{ kind = "ram_air" }"#)];
        check_recipe::<Paraglider>(
            &cases,
            &[(271, 0)],
            CheckOpts {
                fit: Paraglider::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_canopy_is_smooth_and_facing_out() {
        let mesh = mesh();
        assert!(!mesh.smooth.is_empty(), "some Gouraud triangles");
        assert!(mesh.smooth.len() > 300, "the canopy, {}", mesh.smooth.len());
        let (solid, _) = canopy(SIZE);
        for face in &solid.faces {
            let corners = face.v.map(|i| solid.verts[usize::try_from(i).unwrap()]);
            let centre = [0, 1, 2].map(|a| corners.iter().map(|p| p[a]).sum::<f32>() / 3.0);
            let s = (centre[0] / (0.5 * SIZE[0])).clamp(-1.0, 1.0);
            let out = [
                centre[0] - section_centre(SIZE, s)[0],
                centre[1] - section_centre(SIZE, s)[1],
                centre[2] - section_centre(SIZE, s)[2],
            ];
            assert!(
                dot(facet(corners), out) > 0.0,
                "inward canopy face at {centre:?}"
            );
        }
    }

    #[test]
    fn both_wing_tips_are_lower_than_the_middle() {
        let (solid, _) = canopy(SIZE);
        let middle = solid
            .verts
            .iter()
            .filter(|p| p[0].abs() < 0.01)
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        for tip in [-1.0f32, 1.0] {
            let top = solid
                .verts
                .iter()
                .filter(|p| (p[0] - tip * 0.5 * SIZE[0]).abs() < 0.01)
                .map(|p| p[1])
                .fold(0.0f32, f32::max);
            assert!(
                top < middle - 0.15 * SIZE[1],
                "tip {tip} at {top}, middle at {middle}"
            );
        }
    }
}
