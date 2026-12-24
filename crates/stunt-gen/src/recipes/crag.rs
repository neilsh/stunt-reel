//! The crag recipe: rock crags, a field boulder, two low rock shelves split by a water inlet
//! and a low triangular bank beside a road.

use serde::Deserialize;

use crate::parts::rock::{Rock, rock, slab, tones};
use crate::prelude::*;

/// The crag recipe.
#[derive(Clone, Copy, Debug)]
pub struct Crag;

/// Which crag a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A field stone of three stones, about 1.2 × 0.6 × 1.2 m.
    Boulder,
    /// Two low rock shelves split by a water inlet, about 16 × 4 × 16 m.
    Ledge,
    /// A low triangular bank beside a road, about 32 × 8 × 32 m.
    Wedge,
}

/// The stone a crag is made of.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stone {
    /// Brown stone.
    Brown,
    /// Grey stone.
    Grey,
}

/// A feature a crag may carry.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Water at the crag's foot.
    Water,
    /// Turf over the crag; refused for now.
    Turf,
    /// A strip across the crag; refused for now.
    Strip,
}

/// What a crag row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which crag it is.
    pub kind: Kind,
    /// The stone it is made of.
    pub stone: Stone,
    /// Features it carries.
    #[serde(default)]
    pub features: Vec<Feature>,
}

/// Brown stone: no swatch is rock brown, so the hex is picked by eye.
const BROWN_STONE: Colour = Colour::hex(0x9c_7e_58);

/// The boulder's main stone, chosen by eye: 7 corners over most of the box, the full height.
const BOULDER_MAIN: Rock<'_> = Rock {
    outline: &[
        [0.25, 0.12],
        [0.75, 0.32],
        [0.85, 0.70],
        [0.58, 0.97],
        [0.30, 1.00],
        [0.08, 0.75],
        [0.00, 0.35],
    ],
    peak: [0.42, 0.62],
    height: 1.0,
    foot: 0.0,
};

/// The boulder's smaller stone leaning into the main one, chosen by eye: 5 corners at the
/// `p = 1` side, just over half height.
const BOULDER_LEAN: Rock<'_> = Rock {
    outline: &[
        [0.70, 0.25],
        [1.00, 0.38],
        [0.96, 0.62],
        [0.78, 0.70],
        [0.62, 0.48],
    ],
    peak: [0.80, 0.48],
    height: 0.55,
    foot: 0.0,
};

/// The boulder's low flat stone in front, chosen by eye: 5 corners at the `q = 0` side, under
/// a third of the height.
const BOULDER_LOW: Rock<'_> = Rock {
    outline: &[
        [0.38, 0.00],
        [0.66, 0.04],
        [0.72, 0.18],
        [0.58, 0.30],
        [0.34, 0.24],
    ],
    peak: [0.51, 0.15],
    height: 0.3,
    foot: 0.0,
};

/// The ledge's south shelf outline, chosen by eye: it keeps the `q = 0` side and the `p = 1`
/// side from `q = 0` to 0.52, and its top edge dents in where the inlet runs; past the
/// inlet's head it shares a seam with the north shelf.
const SOUTH_SHELF_OUTLINE: &[[f32; 2]] = &[
    [0.16, 0.0],
    [1.0, 0.0],
    [1.0, 0.52],
    [0.70, 0.475],
    [0.12, 0.34],
];

/// The ledge's north shelf outline, chosen by eye: the shelf past the inlet, reaching the
/// `q = 1` corner.
const NORTH_SHELF_OUTLINE: &[[f32; 2]] = &[
    [0.09, 0.54],
    [0.70, 0.475],
    [1.0, 0.52],
    [0.86, 0.70],
    [0.54, 0.93],
    [0.05, 0.98],
];

/// The water strip's outline, chosen by eye: the part of the box the shelves leave open.
const WATER_OUTLINE: &[[f32; 2]] = &[[0.0, 0.0], [0.16, 0.0], [0.05, 0.98], [0.0, 1.0]];

/// The water inlet's outline, chosen by eye: a narrow run from the strip between the shelves.
const INLET_OUTLINE: &[[f32; 2]] = &[[0.05, 0.32], [0.74, 0.475], [0.05, 0.56]];

/// The ledge's main crag on the south shelf, chosen by eye: 5 corners inside that shelf, the
/// full height.
const LEDGE_MAIN: Rock<'_> = Rock {
    outline: &[
        [0.50, 0.06],
        [0.86, 0.05],
        [0.98, 0.18],
        [0.84, 0.40],
        [0.52, 0.30],
    ],
    peak: [0.72, 0.20],
    height: 1.0,
    foot: 0.08,
};

/// The ledge's second crag on the north shelf, chosen by eye: 5 corners inside that shelf,
/// seven tenths high.
const LEDGE_SECOND: Rock<'_> = Rock {
    outline: &[
        [0.28, 0.60],
        [0.56, 0.62],
        [0.64, 0.74],
        [0.42, 0.86],
        [0.24, 0.72],
    ],
    peak: [0.40, 0.74],
    height: 0.70,
    foot: 0.08,
};

/// A fallen stone on the south shelf near its water side, chosen by eye: 4 corners.
const FALLEN_ONE: Rock<'_> = Rock {
    outline: &[[0.20, 0.08], [0.31, 0.11], [0.30, 0.20], [0.20, 0.19]],
    peak: [0.25, 0.14],
    height: 0.46,
    foot: 0.08,
};

/// A fallen stone sitting in the inlet, chosen by eye: 4 corners, standing on the box floor.
const FALLEN_TWO: Rock<'_> = Rock {
    outline: &[[0.23, 0.41], [0.31, 0.44], [0.29, 0.50], [0.22, 0.47]],
    peak: [0.26, 0.45],
    height: 0.30,
    foot: 0.0,
};

/// The wedge's footprint triangle, chosen by eye: the point `A`, and the road side `B`–`C` at
/// `p = 1`, which its pieces meet along the full length.
const WEDGE_OUTLINE: &[[f32; 2]] = &[[0.02, 0.23], [1.0, 0.0], [1.0, 1.0]];

/// The wedge's middle ridge crag, chosen by eye: 6 corners, the full height, its peak pushed
/// toward the road so the summits do not line up.
const WEDGE_MIDDLE: Rock<'_> = Rock {
    outline: &[
        [0.48, 0.36],
        [0.80, 0.32],
        [1.00, 0.42],
        [1.00, 0.70],
        [0.80, 0.68],
        [0.54, 0.52],
    ],
    peak: [0.74, 0.44],
    height: 1.0,
    foot: 0.08,
};

/// The wedge's south ridge crag, chosen by eye: 6 corners at the `q = 0` end, its peak pushed
/// toward the road and down.
const WEDGE_SOUTH: Rock<'_> = Rock {
    outline: &[
        [0.58, 0.14],
        [0.84, 0.06],
        [1.00, 0.10],
        [1.00, 0.38],
        [0.76, 0.36],
        [0.60, 0.28],
    ],
    peak: [0.82, 0.18],
    height: 0.72,
    foot: 0.08,
};

/// The wedge's north ridge crag, chosen by eye: 6 corners at the `q = 1` end, its peak pushed
/// toward the road and up.
const WEDGE_NORTH: Rock<'_> = Rock {
    outline: &[
        [0.76, 0.64],
        [0.92, 0.66],
        [1.00, 0.78],
        [1.00, 0.96],
        [0.90, 0.88],
        [0.78, 0.78],
    ],
    peak: [0.90, 0.76],
    height: 0.60,
    foot: 0.08,
};

/// A scree stone toward the wedge's point, chosen by eye: 5 corners, the taller of the two.
const WEDGE_SCREE_ONE: Rock<'_> = Rock {
    outline: &[
        [0.30, 0.24],
        [0.42, 0.22],
        [0.46, 0.30],
        [0.40, 0.36],
        [0.31, 0.33],
    ],
    peak: [0.38, 0.29],
    height: 0.44,
    foot: 0.08,
};

/// The other scree stone, nearer the point, chosen by eye: 5 corners, the lower of the two.
const WEDGE_SCREE_TWO: Rock<'_> = Rock {
    outline: &[
        [0.14, 0.24],
        [0.22, 0.22],
        [0.24, 0.28],
        [0.20, 0.33],
        [0.15, 0.32],
    ],
    peak: [0.19, 0.28],
    height: 0.34,
    foot: 0.08,
};

impl Recipe for Crag {
    const NAME: &'static str = "crag";
    const FLOOR: u32 = 120;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let mut rng = site.rng("rock");
        let base = match p.stone {
            Stone::Brown => BROWN_STONE,
            Stone::Grey => swatch::ROCK.darker(0.22),
        };
        match p.kind {
            Kind::Boulder => boulder(bounds, base, &mut rng, &mut budget, m),
            Kind::Ledge => ledge(&p.features, bounds, base, &mut rng, &mut budget, m),
            Kind::Wedge => wedge(bounds, base, &mut rng, &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Turf) || p.features.contains(&Feature::Strip) {
            return Err(RecipeError::invalid(
                "turf and strip features are not drawn yet",
            ));
        }
        Ok(())
    }
}

/// One painted stone of `r` in `b`, added to `m` when `budget` can pay for it.
fn stone(b: Box3, r: &Rock<'_>, base: Colour, rng: &mut Rng, budget: &mut Budget, m: &mut Model) {
    let solid = rock(b, r, rng);
    let mut child = Model::new();
    child.add_painted(solid.clone(), tones(&solid, base, rng), Look::Flat);
    m.try_add(budget, child);
}

/// A boulder: a main stone with a smaller stone leaning into it and a low flat stone in front.
///
/// Outlines, peaks and heights are picked by eye; together their feet reach every side of the
/// box (`p = 0` and `p = 1` by the main and leaning stones, `q = 0` by the low stone and
/// `q = 1` by the main stone).
fn boulder(bounds: Box3, base: Colour, rng: &mut Rng, budget: &mut Budget, m: &mut Model) {
    stone(bounds, &BOULDER_MAIN, base, rng, budget, m);
    stone(bounds, &BOULDER_LEAN, base, rng, budget, m);
    stone(bounds, &BOULDER_LOW, base, rng, budget, m);
}

/// A ledge: two low shelves split by a narrow water inlet running in from the water strip,
/// a crag on each shelf and a fallen stone on the south shelf and one sitting in the inlet.
///
/// Outlines, peaks and heights are picked by eye; crags and the south fallen stone stand on
/// their shelf at a foot share of 0.08, below the dips in its uneven top, and the inlet
/// stone stands on the floor. The inlet's top (0.03) sits below the strip's (0.04) where
/// they meet, so their faces never flicker against each other.
fn ledge(
    features: &[Feature],
    bounds: Box3,
    base: Colour,
    rng: &mut Rng,
    budget: &mut Budget,
    m: &mut Model,
) {
    if features.contains(&Feature::Water) {
        let mut child = Model::new();
        child.add(
            slab(bounds, WATER_OUTLINE, 0.0, 0.04, 0.0, true, rng),
            swatch::WATER,
            Look::Flat,
        );
        m.try_add(budget, child);
        let mut child = Model::new();
        child.add(
            slab(bounds, INLET_OUTLINE, 0.0, 0.03, 0.0, true, rng),
            swatch::WATER,
            Look::Flat,
        );
        m.try_add(budget, child);
        m.ground(GroundKind::Water, |c| c == swatch::WATER.0);
    }
    let shelf = slab(bounds, SOUTH_SHELF_OUTLINE, 0.0, 0.28, 0.04, false, rng);
    let mut child = Model::new();
    child.add_painted(shelf.clone(), tones(&shelf, base, rng), Look::Flat);
    m.try_add(budget, child);
    let shelf = slab(bounds, NORTH_SHELF_OUTLINE, 0.0, 0.24, 0.04, false, rng);
    let mut child = Model::new();
    child.add_painted(shelf.clone(), tones(&shelf, base, rng), Look::Flat);
    m.try_add(budget, child);
    stone(bounds, &LEDGE_MAIN, base, rng, budget, m);
    stone(bounds, &LEDGE_SECOND, base, rng, budget, m);
    stone(bounds, &FALLEN_ONE, base, rng, budget, m);
    stone(bounds, &FALLEN_TWO, base, rng, budget, m);
}

/// A wedge: a low triangular bank whose sawtooth ridge of three crags runs along the road
/// side (`p = 1`, met along its full length), with scree toward the point.
///
/// Outlines, peaks and heights are picked by eye; every corner of every piece lies inside the
/// footprint triangle, and the crags and scree stand on the shelf at a foot share of 0.08,
/// below the dips in its uneven top (0.22 at most).
fn wedge(bounds: Box3, base: Colour, rng: &mut Rng, budget: &mut Budget, m: &mut Model) {
    let shelf = slab(bounds, WEDGE_OUTLINE, 0.0, 0.22, 0.0, false, rng);
    let mut child = Model::new();
    child.add_painted(shelf.clone(), tones(&shelf, base, rng), Look::Flat);
    m.try_add(budget, child);
    stone(bounds, &WEDGE_MIDDLE, base, rng, budget, m);
    stone(bounds, &WEDGE_SOUTH, base, rng, budget, m);
    stone(bounds, &WEDGE_NORTH, base, rng, budget, m);
    stone(bounds, &WEDGE_SCREE_ONE, base, rng, budget, m);
    stone(bounds, &WEDGE_SCREE_TWO, base, rng, budget, m);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn boulder_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "boulder",
            r#"{ kind = "boulder", stone = "grey" }"#,
        )];
        check_recipe::<Crag>(
            &cases,
            &[(16, 0)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn ledge_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "ledge",
            r#"{ kind = "ledge", stone = "grey", features = ["water"] }"#,
        )];
        check_recipe::<Crag>(
            &cases,
            &[(10, 5)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn wedge_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "wedge",
            r#"{ kind = "wedge", stone = "grey" }"#,
        )];
        check_recipe::<Crag>(
            &cases,
            &[(5, 1)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn every_wedge_corner_lies_inside_its_triangle() {
        assert!(WEDGE_OUTLINE.len() > 2);
        let [a, b, c] = [WEDGE_OUTLINE[0], WEDGE_OUTLINE[1], WEDGE_OUTLINE[2]];
        let inside = |[p, q]: [f32; 2]| {
            let cross = |[ex, ey]: [f32; 2], [sx, sy]: [f32; 2]| {
                (ex - sx) * (q - sy) - (ey - sy) * (p - sx)
            };
            cross(b, a) >= -1e-6 && cross(c, b) >= -1e-6 && cross(a, c) >= -1e-6
        };
        let unit = Box3::try_new([0.0; 3], [1.0; 3]).expect("a box");
        let mut rng = Rng::new(0, "rock");
        let shelf = slab(unit, WEDGE_OUTLINE, 0.0, 0.22, 0.0, false, &mut rng);
        let pieces = [
            shelf,
            rock(unit, &WEDGE_MIDDLE, &mut rng),
            rock(unit, &WEDGE_SOUTH, &mut rng),
            rock(unit, &WEDGE_NORTH, &mut rng),
            rock(unit, &WEDGE_SCREE_ONE, &mut rng),
            rock(unit, &WEDGE_SCREE_TWO, &mut rng),
        ];
        for piece in &pieces {
            for [x, _, z] in &piece.verts {
                let point = [1.0 - x, *z];
                assert!(inside(point), "corner {point:?} is outside");
            }
        }
    }

    #[test]
    fn turf_and_strip_features_are_refused_for_now() {
        for feature in ["turf", "strip"] {
            let row = format!(r#"{{ kind = "ledge", stone = "grey", features = ["{feature}"] }}"#);
            let err = check_row("crag", crate::testing::toml_row(&row)).unwrap_err();
            assert!(err.to_string().contains("crag"), "{err}");
        }
    }

    /// The triangles `params` builds at `size` and `budget`, with seed 0.
    fn tris(params: &Params, size: [f32; 3], budget: u32) -> u32 {
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mut m = Model::new();
        Crag::build(params, &site, &mut m);
        m.tris()
    }

    #[test]
    fn every_kind_costs_the_same_at_a_large_budget() {
        let cases = [
            (
                Params {
                    kind: Kind::Boulder,
                    stone: Stone::Grey,
                    features: Vec::new(),
                },
                [1.2, 0.6, 1.2],
            ),
            (
                Params {
                    kind: Kind::Ledge,
                    stone: Stone::Grey,
                    features: vec![Feature::Water],
                },
                [16.0, 4.0, 16.0],
            ),
            (
                Params {
                    kind: Kind::Wedge,
                    stone: Stone::Grey,
                    features: Vec::new(),
                },
                [32.0, 8.0, 32.0],
            ),
        ];
        for (params, size) in &cases {
            assert_eq!(
                tris(params, *size, 200),
                tris(params, *size, 2000),
                "no piece of {:?} is silently dropped",
                params.kind
            );
        }
    }

    /// Asserts that every upward-facing triangle of each piece points away from that piece's
    /// own centroid, taking `params`' pieces in build order with `counts` triangles each.
    fn upward_faces_point_outward(params: &Params, size: [f32; 3], counts: &[usize]) {
        let site = Site {
            size,
            seed: 0,
            budget: 2000,
        };
        let mut m = Model::new();
        Crag::build(params, &site, &mut m);
        let mesh = m.finish_with(size, Crag::FIT);
        assert_eq!(
            mesh.triangles.len(),
            counts.iter().sum::<usize>(),
            "every piece is drawn"
        );
        let mut rest = &*mesh.triangles;
        for &count in counts {
            let (piece, tail) = rest.split_at(count);
            rest = tail;
            let n = (piece.len() * 3).max(1) as f32;
            let centroid = piece.iter().flat_map(|(corners, _)| corners.iter()).fold(
                [0.0; 3],
                |sum, corner| {
                    [
                        sum[0] + corner[0] / n,
                        sum[1] + corner[1] / n,
                        sum[2] + corner[2] / n,
                    ]
                },
            );
            let mut upward = 0;
            for (corners, _) in piece {
                let normal = facet(*corners);
                if normal[1] <= 0.0 {
                    continue;
                }
                upward += 1;
                let centre = [
                    (corners[0][0] + corners[1][0] + corners[2][0]) / 3.0,
                    (corners[0][1] + corners[1][1] + corners[2][1]) / 3.0,
                    (corners[0][2] + corners[1][2] + corners[2][2]) / 3.0,
                ];
                let away = [
                    centre[0] - centroid[0],
                    centre[1] - centroid[1],
                    centre[2] - centroid[2],
                ];
                assert!(
                    dot(normal, away) > 0.0,
                    "upward face {corners:?} winds inward"
                );
            }
            assert!(upward > 0, "each piece has an upward face");
        }
    }

    #[test]
    fn upward_faces_of_every_kind_point_outward() {
        // Counts are taken in each kind's own box: the loft drops near-degenerate triangles
        // by absolute area, so a unit box can count the shelf's bottom fan differently.
        let count_box = |size: [f32; 3]| {
            Box3::try_new(
                [-size[0] / 2.0, 0.0, -size[2] / 2.0],
                [size[0] / 2.0, size[1], size[2] / 2.0],
            )
            .expect("a box")
        };
        let mut rng = Rng::new(0, "rock");
        let rock_tris = |b: Box3, r: &Rock<'_>, rng: &mut Rng| rock(b, r, rng).faces.len();
        let boulder_box = count_box([1.2, 0.6, 1.2]);
        let boulder_counts = [
            rock_tris(boulder_box, &BOULDER_MAIN, &mut rng),
            rock_tris(boulder_box, &BOULDER_LEAN, &mut rng),
            rock_tris(boulder_box, &BOULDER_LOW, &mut rng),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Boulder,
                stone: Stone::Grey,
                features: Vec::new(),
            },
            [1.2, 0.6, 1.2],
            &boulder_counts,
        );
        let ledge_box = count_box([16.0, 4.0, 16.0]);
        let ledge_counts = [
            slab(ledge_box, WATER_OUTLINE, 0.0, 0.04, 0.0, true, &mut rng)
                .faces
                .len(),
            slab(ledge_box, INLET_OUTLINE, 0.0, 0.03, 0.0, true, &mut rng)
                .faces
                .len(),
            slab(
                ledge_box,
                SOUTH_SHELF_OUTLINE,
                0.0,
                0.28,
                0.04,
                false,
                &mut rng,
            )
            .faces
            .len(),
            slab(
                ledge_box,
                NORTH_SHELF_OUTLINE,
                0.0,
                0.24,
                0.04,
                false,
                &mut rng,
            )
            .faces
            .len(),
            rock_tris(ledge_box, &LEDGE_MAIN, &mut rng),
            rock_tris(ledge_box, &LEDGE_SECOND, &mut rng),
            rock_tris(ledge_box, &FALLEN_ONE, &mut rng),
            rock_tris(ledge_box, &FALLEN_TWO, &mut rng),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Ledge,
                stone: Stone::Grey,
                features: vec![Feature::Water],
            },
            [16.0, 4.0, 16.0],
            &ledge_counts,
        );
        let wedge_box = count_box([32.0, 8.0, 32.0]);
        let wedge_counts = [
            slab(wedge_box, WEDGE_OUTLINE, 0.0, 0.22, 0.0, false, &mut rng)
                .faces
                .len(),
            rock_tris(wedge_box, &WEDGE_MIDDLE, &mut rng),
            rock_tris(wedge_box, &WEDGE_SOUTH, &mut rng),
            rock_tris(wedge_box, &WEDGE_NORTH, &mut rng),
            rock_tris(wedge_box, &WEDGE_SCREE_ONE, &mut rng),
            rock_tris(wedge_box, &WEDGE_SCREE_TWO, &mut rng),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Wedge,
                stone: Stone::Grey,
                features: Vec::new(),
            },
            [32.0, 8.0, 32.0],
            &wedge_counts,
        );
    }
}
