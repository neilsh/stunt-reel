//! The crag recipe: a field boulder, a sloping surface beside a water strip, and a
//! triangular bank beside a road.

use serde::Deserialize;

use crate::parts::rock::{Rock, prism, rock, surface, tones};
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
    /// A sloping broken surface with one full-height point, about 16 × 4 × 16 m.
    Ledge,
    /// A sloping broken triangular mass beside a road, about 32 × 8 × 32 m.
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

/// The ledge surface's points `[p, q, height]`, chosen by eye: boundary points `W0`–`W4` at
/// height 0, then `S`, `E`, `M`, `N` inside at heights 0.34, 0.42, 1.0 and 0.48.
const LEDGE_POINTS: &[[f32; 3]] = &[
    [0.16, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [1.0, 0.52, 0.0],
    [0.76, 0.80, 0.0],
    [0.05, 0.98, 0.0],
    [0.34, 0.24, 0.34],
    [0.84, 0.24, 0.42],
    [0.62, 0.46, 1.0],
    [0.36, 0.70, 0.48],
];

/// The ledge surface's triangulation over [`LEDGE_POINTS`], in point indices.
const LEDGE_TRIS: &[[usize; 3]] = &[
    [0, 1, 5],
    [1, 6, 5],
    [1, 2, 6],
    [2, 7, 6],
    [6, 7, 5],
    [2, 3, 7],
    [3, 8, 7],
    [3, 4, 8],
    [4, 5, 8],
    [5, 7, 8],
    [0, 5, 4],
];

/// The water strip's outline, chosen by eye: the part of the box along `p = 0` that the
/// surface's footprint leaves open.
const WATER_OUTLINE: &[[f32; 2]] = &[[0.0, 0.0], [0.16, 0.0], [0.05, 0.98], [0.0, 1.0]];

/// A ledge stone at the waterline near `q = 0.10`, chosen by eye: 5 corners inside the
/// footprint, height 0.34.
const LEDGE_STONE_1: Rock<'_> = Rock {
    outline: &[
        [0.17, 0.05],
        [0.28, 0.07],
        [0.30, 0.13],
        [0.24, 0.16],
        [0.16, 0.13],
    ],
    peak: [0.23, 0.10],
    height: 0.34,
    foot: 0.0,
};

/// A ledge stone at the waterline near `q = 0.45`, chosen by eye: 5 corners inside the
/// footprint, height 0.26.
const LEDGE_STONE_2: Rock<'_> = Rock {
    outline: &[
        [0.18, 0.40],
        [0.29, 0.42],
        [0.30, 0.49],
        [0.25, 0.52],
        [0.17, 0.48],
    ],
    peak: [0.24, 0.46],
    height: 0.26,
    foot: 0.0,
};

/// A ledge stone at the waterline near `q = 0.72`, chosen by eye: 5 corners inside the
/// footprint, height 0.22.
const LEDGE_STONE_3: Rock<'_> = Rock {
    outline: &[
        [0.16, 0.67],
        [0.27, 0.69],
        [0.28, 0.77],
        [0.22, 0.80],
        [0.15, 0.75],
    ],
    peak: [0.21, 0.73],
    height: 0.22,
    foot: 0.0,
};

/// The wedge surface's points `[p, q, height]`, chosen by eye: corners `A` and `C` at height
/// 0, `B` at height 1.0; `M` inside at 0.92; `R` on `B`–`C`'s edge at 0.62, `S` on `A`–`B`'s
/// at 0.38 and `T` on `A`–`C`'s at 0.10.
const WEDGE_POINTS: &[[f32; 3]] = &[
    [0.02, 0.23, 0.0],
    [1.0, 0.0, 1.0],
    [1.0, 1.0, 0.0],
    [0.56, 0.46, 0.92],
    [1.0, 0.48, 0.62],
    [0.55, 0.106, 0.38],
    [0.55, 0.646, 0.10],
];

/// The wedge surface's triangulation over [`WEDGE_POINTS`], in point indices.
const WEDGE_TRIS: &[[usize; 3]] = &[
    [0, 5, 3],
    [0, 3, 6],
    [5, 1, 3],
    [1, 4, 3],
    [4, 2, 3],
    [2, 6, 3],
];

/// A loose wedge stone near the toe `A`, chosen by eye: 4 corners inside the footprint
/// triangle, height 0.30.
const WEDGE_STONE_1: Rock<'_> = Rock {
    outline: &[[0.16, 0.24], [0.28, 0.22], [0.30, 0.30], [0.18, 0.30]],
    peak: [0.23, 0.24],
    height: 0.30,
    foot: 0.0,
};

/// The other loose wedge stone, nearer the toe `A`, chosen by eye: 4 corners inside the
/// footprint triangle, height 0.22.
const WEDGE_STONE_2: Rock<'_> = Rock {
    outline: &[[0.08, 0.25], [0.14, 0.23], [0.15, 0.29], [0.09, 0.28]],
    peak: [0.115, 0.26],
    height: 0.22,
    foot: 0.0,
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
        let base = match p.stone {
            Stone::Brown => BROWN_STONE,
            Stone::Grey => swatch::ROCK.darker(0.22),
        };
        match p.kind {
            Kind::Boulder => boulder(site, bounds, base, &mut budget, m),
            Kind::Ledge => ledge(site, &p.features, bounds, base, &mut budget, m),
            Kind::Wedge => wedge(site, bounds, base, &mut budget, m),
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

/// One painted stone of `r` in `b`, jittered from the piece's own stream `stream`, added to
/// `m` when `budget` can pay for it.
fn stone(
    site: &Site,
    b: Box3,
    r: &Rock<'_>,
    stream: &str,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut rng = site.rng(stream);
    let solid = rock(b, r, &mut rng);
    let mut child = Model::new();
    child.add_painted(solid.clone(), tones(&solid, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
}

/// A boulder: a main stone with a smaller stone leaning into it and a low flat stone in front.
///
/// Outlines, peaks and heights are picked by eye; together their feet reach every side of the
/// box (`p = 0` and `p = 1` by the main and leaning stones, `q = 0` by the low stone and
/// `q = 1` by the main stone).
fn boulder(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    stone(site, bounds, &BOULDER_MAIN, "boulder-main", base, budget, m);
    stone(site, bounds, &BOULDER_LEAN, "boulder-lean", base, budget, m);
    stone(site, bounds, &BOULDER_LOW, "boulder-low", base, budget, m);
}

/// A ledge: one broken surface rising to its full-height point `M`, with the water strip
/// along `p = 0` when the row asks for it and three small stones at the waterline.
///
/// The surface's boundary points are at height 0 and `M` at height 1.0 (see
/// [`LEDGE_POINTS`]); the stones stand on the floor inside the footprint, at heights 0.34,
/// 0.26 and 0.22 from south to north.
fn ledge(
    site: &Site,
    features: &[Feature],
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    if features.contains(&Feature::Water) {
        let mut child = Model::new();
        child.add(
            prism(bounds, WATER_OUTLINE, 0.0, 0.04),
            swatch::WATER,
            Look::Flat,
        );
        m.try_add(budget, child);
        m.ground(GroundKind::Water, |c| c == swatch::WATER.0);
    }
    let mut rng = site.rng("ledge-surface");
    let surf = surface(bounds, LEDGE_POINTS, LEDGE_TRIS, 1, &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    stone(
        site,
        bounds,
        &LEDGE_STONE_1,
        "ledge-stone-1",
        base,
        budget,
        m,
    );
    stone(
        site,
        bounds,
        &LEDGE_STONE_2,
        "ledge-stone-2",
        base,
        budget,
        m,
    );
    stone(
        site,
        bounds,
        &LEDGE_STONE_3,
        "ledge-stone-3",
        base,
        budget,
        m,
    );
}

/// A wedge: one broken surface over the footprint triangle `A`–`B`–`C`, reaching height 1.0
/// at `B` and 0 at `A` and `C`, with two loose stones near the toe at `A`.
///
/// The surface's other points sit on the triangle's edges or inside it (see
/// [`WEDGE_POINTS`]); the stones stand on the floor inside the triangle, at heights 0.30
/// and 0.22.
fn wedge(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng("wedge-surface");
    let surf = surface(bounds, WEDGE_POINTS, WEDGE_TRIS, 2, &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    stone(
        site,
        bounds,
        &WEDGE_STONE_1,
        "wedge-stone-1",
        base,
        budget,
        m,
    );
    stone(
        site,
        bounds,
        &WEDGE_STONE_2,
        "wedge-stone-2",
        base,
        budget,
        m,
    );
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
        assert!(WEDGE_POINTS.len() > 2);
        let plan = |i: usize| {
            let p = WEDGE_POINTS[i];
            [p[0], p[1]]
        };
        let (a, b, c) = (plan(0), plan(1), plan(2));
        let inside = |[p, q]: [f32; 2]| {
            let cross = |[ex, ey]: [f32; 2], [sx, sy]: [f32; 2]| {
                (ex - sx) * (q - sy) - (ey - sy) * (p - sx)
            };
            cross(b, a) >= -1e-6 && cross(c, b) >= -1e-6 && cross(a, c) >= -1e-6
        };
        let unit = Box3::try_new([0.0; 3], [1.0; 3]).expect("a box");
        let pieces = [
            surface(
                unit,
                WEDGE_POINTS,
                WEDGE_TRIS,
                2,
                &mut Rng::new(0, "wedge-surface"),
            ),
            rock(unit, &WEDGE_STONE_1, &mut Rng::new(0, "wedge-stone-1")),
            rock(unit, &WEDGE_STONE_2, &mut Rng::new(0, "wedge-stone-2")),
        ];
        for piece in &pieces {
            for [x, _, z] in &piece.verts {
                let point = [1.0 - x, *z];
                assert!(inside(point), "corner {point:?} is outside");
            }
        }
    }

    #[test]
    fn the_wedge_surface_reaches_full_height_at_b() {
        let unit = Box3::try_new([0.0; 3], [1.0; 3]).expect("a box");
        let solid = surface(
            unit,
            WEDGE_POINTS,
            WEDGE_TRIS,
            2,
            &mut Rng::new(0, "wedge-surface"),
        );
        assert!(
            solid
                .verts
                .iter()
                .any(|&[x, y, z]| x == 0.0 && z == 0.0 && (y - 1.0).abs() < 1e-6),
            "no corner at B ([1, 0] plan) at full height"
        );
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

    /// Asserts that every upward-facing triangle of each rock piece points away from that
    /// piece's own centroid, skipping the first `skip` triangles (water and surface pieces)
    /// and taking `params`' rock pieces in build order with `counts` triangles each.
    fn upward_faces_point_outward(params: &Params, size: [f32; 3], skip: usize, counts: &[usize]) {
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
            skip + counts.iter().sum::<usize>(),
            "every piece is drawn"
        );
        let (_, mut rest) = mesh.triangles.split_at(skip);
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
        let count_box = |size: [f32; 3]| {
            Box3::try_new(
                [-size[0] / 2.0, 0.0, -size[2] / 2.0],
                [size[0] / 2.0, size[1], size[2] / 2.0],
            )
            .expect("a box")
        };
        let rock_tris =
            |b: Box3, r: &Rock<'_>, stream: &str| rock(b, r, &mut Rng::new(0, stream)).faces.len();
        let boulder_box = count_box([1.2, 0.6, 1.2]);
        let boulder_counts = [
            rock_tris(boulder_box, &BOULDER_MAIN, "boulder-main"),
            rock_tris(boulder_box, &BOULDER_LEAN, "boulder-lean"),
            rock_tris(boulder_box, &BOULDER_LOW, "boulder-low"),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Boulder,
                stone: Stone::Grey,
                features: Vec::new(),
            },
            [1.2, 0.6, 1.2],
            0,
            &boulder_counts,
        );
        let ledge_box = count_box([16.0, 4.0, 16.0]);
        let ledge_skip = prism(ledge_box, WATER_OUTLINE, 0.0, 0.04).faces.len()
            + surface(
                ledge_box,
                LEDGE_POINTS,
                LEDGE_TRIS,
                1,
                &mut Rng::new(0, "ledge-surface"),
            )
            .faces
            .len();
        let ledge_counts = [
            rock_tris(ledge_box, &LEDGE_STONE_1, "ledge-stone-1"),
            rock_tris(ledge_box, &LEDGE_STONE_2, "ledge-stone-2"),
            rock_tris(ledge_box, &LEDGE_STONE_3, "ledge-stone-3"),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Ledge,
                stone: Stone::Grey,
                features: vec![Feature::Water],
            },
            [16.0, 4.0, 16.0],
            ledge_skip,
            &ledge_counts,
        );
        let wedge_box = count_box([32.0, 8.0, 32.0]);
        let wedge_skip = surface(
            wedge_box,
            WEDGE_POINTS,
            WEDGE_TRIS,
            2,
            &mut Rng::new(0, "wedge-surface"),
        )
        .faces
        .len();
        let wedge_counts = [
            rock_tris(wedge_box, &WEDGE_STONE_1, "wedge-stone-1"),
            rock_tris(wedge_box, &WEDGE_STONE_2, "wedge-stone-2"),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Wedge,
                stone: Stone::Grey,
                features: Vec::new(),
            },
            [32.0, 8.0, 32.0],
            wedge_skip,
            &wedge_counts,
        );
    }
}
