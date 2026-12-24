//! Clouds: a few overlapping smooth domes on a flat underside, banked or layered.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::SideShading;

/// Cloud tops: a cool white, as a warm off-white takes the island palette's stone hue and reads
/// mauve.
const TOP: Colour = Colour::rgb(222, 228, 240);
/// Grey-blue cloud underside.
const BASE: Colour = Colour::rgb(160, 170, 194);

/// The cloud recipe.
#[derive(Clone, Copy, Debug)]
pub struct Cloud;

/// Which cloud a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A banked cloud of rising domes.
    Bank,
    /// A long, flat layered stratus sheet.
    Layer,
}

/// What a cloud row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which cloud it is.
    pub kind: Kind,
    /// How many domes, 3 to 7.
    pub lobes: u8,
}

/// A puff's rings above the base band: `(share of band..top, radius share)`.
const CROWN: [(f32, f32); 5] = [
    (0.00, 0.96),
    (0.30, 1.00),
    (0.62, 0.86),
    (0.87, 0.55),
    (1.00, 0.00),
];

/// The radius share of a puff's flat underside.
const FOOT: f32 = 0.78;

/// Corners a ring: seven puffs of eight corners are 546 triangles.
const CORNERS: usize = 8;

/// The most triangles a cloud spends: its rows' game shapes allow thousands it does not need.
const MOST_TRIS: u32 = 560;

/// Bank puffs: `(centre x, half width, top)`, in the order they are drawn.
const BANK: [(f32, f32, f32); 7] = [
    (0.50, 0.42, 0.50),
    (0.38, 0.19, 1.00),
    (0.63, 0.17, 0.80),
    (0.19, 0.15, 0.66),
    (0.82, 0.14, 0.56),
    (0.07, 0.07, 0.36),
    (0.93, 0.07, 0.38),
];

/// Layer puffs: `(centre x, half width, top)`, in the order they are drawn.
const LAYER: [(f32, f32, f32); 7] = [
    (0.50, 0.46, 0.70),
    (0.30, 0.22, 1.00),
    (0.72, 0.20, 0.86),
    (0.11, 0.11, 0.66),
    (0.90, 0.10, 0.60),
    (0.52, 0.18, 0.80),
    (0.60, 0.10, 0.90),
];

/// Depth `(half depth, centre z)` for the puffs after the body: inside the box, alternating
/// forward and back of the middle, each a different value, so no two faces are coplanar.
const DEPTH: [(f32, f32); 6] = [
    (0.40, 0.58),
    (0.36, 0.42),
    (0.44, 0.56),
    (0.32, 0.38),
    (0.38, 0.60),
    (0.30, 0.40),
];

/// Where one puff sits, all shares of the row's box.
#[derive(Clone, Copy)]
struct Puff {
    /// Centre `x` and `z`.
    at: [f32; 2],
    /// Half width and half depth.
    half: [f32; 2],
    /// Flat underside.
    base: f32,
    /// Where the grey underside ends, level across every puff.
    band: f32,
    /// Top.
    top: f32,
}

/// The puff in `b`: a closed round mound on a flat underside, with one colour per face.
fn puff(b: Box3, p: Puff) -> (Solid, Vec<[u8; 3]>) {
    let ring = |y: f32, radius: f32| -> Vec<[f32; 3]> {
        (0..CORNERS)
            .map(|k| {
                let angle = std::f32::consts::TAU * k as f32 / CORNERS as f32;
                b.point_at([
                    p.at[0] + p.half[0] * radius * angle.cos(),
                    y,
                    p.at[1] + p.half[1] * radius * angle.sin(),
                ])
            })
            .collect()
    };
    let height = |share: f32| p.band + share * (p.top - p.band);
    let rings: Vec<_> = std::iter::once(ring(p.base, FOOT))
        .chain(
            CROWN
                .iter()
                .map(|&(share, radius)| ring(height(share), radius)),
        )
        .collect();
    let solid = Solid::loft(&rings, Caps::Both, SideShading::Smooth).unwrap_or_default();
    let band = b.point_at([0.0, p.band, 0.0])[1];
    let colours = solid
        .faces
        .iter()
        .map(|&face| {
            let y = solid.corners(face).iter().map(|c| c[1]).sum::<f32>() / 3.0;
            if y < band { BASE.0 } else { TOP.0 }
        })
        .collect();
    (solid, colours)
}

impl Recipe for Cloud {
    const NAME: &'static str = "cloud";
    /// Three puffs of eight corners.
    const FLOOR: u32 = 234;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(b) = site.box3() else {
            return;
        };
        let mut rng = site.rng("cloud");
        let mirror = rng.chance(0.5);
        let (table, band) = match p.kind {
            Kind::Bank => (&BANK, 0.20),
            Kind::Layer => (&LAYER, 0.32),
        };
        let mut budget = Budget(site.budget.min(MOST_TRIS));
        for (i, &(cx, rx, top)) in table.iter().take(usize::from(p.lobes)).enumerate() {
            let cx = cx + rng.range(-0.03, 0.03);
            let jitter = rng.range(-0.06, 0.06);
            let rx = rx + rng.range(-0.015, 0.015);
            // The body and the tallest puff keep the box's full depth and height.
            let (rz, cz) = i
                .checked_sub(1)
                .and_then(|k| DEPTH.get(k))
                .copied()
                .unwrap_or((0.5, 0.5));
            let (solid, colours) = puff(
                b,
                Puff {
                    at: [if mirror { 1.0 - cx } else { cx }, cz],
                    half: [rx, rz],
                    // Each underside a little higher than the last, so none are coplanar.
                    base: i as f32 * 0.012,
                    band,
                    top: if top >= 1.0 {
                        top
                    } else {
                        (top + jitter).min(1.0)
                    },
                },
            );
            let mut child = Model::new();
            child.add_painted(solid, colours, Look::Gouraud);
            m.try_add(&mut budget, child);
        }
        m.ground(GroundKind::Plain, |_| true);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if !(3..=7).contains(&p.lobes) {
            return Err(RecipeError::invalid("lobes must be between 3 and 7"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, check_recipe, recipe_case, row_mesh};

    fn mesh(text: &str, seed: u32, budget: u32) -> stunt_core::world::OpenModelMesh {
        row_mesh::<Cloud>(text, [4.0, 6.0, 4.0], seed, budget)
    }

    const ROWS: [&str; 3] = [
        r#"{ kind = "bank", lobes = 7 }"#,
        r#"{ kind = "bank", lobes = 6 }"#,
        r#"{ kind = "layer", lobes = 6 }"#,
    ];

    #[test]
    fn clouds_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case("bank-7", ROWS[0]),
            recipe_case("bank-6", ROWS[1]),
            recipe_case("layer-6", ROWS[2]),
        ];
        check_recipe::<Cloud>(
            &cases,
            &[(5092, 0), (4761, 0), (56, 0)],
            CheckOpts {
                fit: Cloud::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn no_cloud_is_over_560_triangles_and_560_draws_every_dome() {
        for row in ROWS {
            let huge = mesh(row, 0, 100_000);
            assert!(
                huge.triangles.len() <= 560,
                "{row}: {} triangles at a huge budget",
                huge.triangles.len()
            );
            let at_cap = mesh(row, 0, 560);
            assert_eq!(
                at_cap.triangles.len(),
                huge.triangles.len(),
                "{row}: a 560 budget draws fewer domes than a huge one"
            );
        }
    }

    #[test]
    fn a_puff_faces_out_and_is_grey_up_to_its_band() {
        let b = Box3::from_size([2.0, 2.0, 2.0]).expect("a box");
        let (solid, colours) = puff(
            b,
            Puff {
                at: [0.5, 0.5],
                half: [0.4, 0.5],
                base: 0.0,
                band: 0.2,
                top: 1.0,
            },
        );
        let centre = b.point_at([0.5, 0.45, 0.5]);
        for (&face, colour) in solid.faces.iter().zip(&colours) {
            let corners = solid.corners(face);
            let centroid = [0, 1, 2].map(|a| corners.iter().map(|p| p[a]).sum::<f32>() / 3.0);
            let out = [0, 1, 2].map(|a| centroid[a] - centre[a]);
            assert!(dot(facet(corners), out) > 0.0, "inward face {face:?}");
            // The band is 0.2 of the box's 2 m.
            assert_eq!(*colour == BASE.0, centroid[1] < 0.4, "{face:?}");
        }
    }

    #[test]
    fn different_seeds_give_different_clouds() {
        let row = ROWS[0];
        assert_ne!(
            mesh(row, 0, 100_000),
            mesh(row, 1, 100_000),
            "{row}: seeds 0 and 1 agree"
        );
    }

    #[test]
    fn lobes_outside_3_to_7_are_refused() {
        for lobes in [2, 8] {
            let params = Params {
                kind: Kind::Bank,
                lobes,
            };
            assert!(Cloud::check(&params).is_err(), "lobes {lobes} accepted");
        }
    }
}
