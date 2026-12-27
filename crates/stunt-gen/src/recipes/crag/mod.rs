//! The crag recipe: boulders, rock banks (ledges, wedges and ridges, some turf-topped or
//! beside water), bored tunnel mountains, standing spires and a distant army camp.

mod banks;
mod bored;
mod boulder;
mod camp;
mod spires;

use serde::Deserialize;

use crate::parts::rock::{Rock, prism, rock, tones};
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
    /// Standing rock spires by layout, from a snow-capped mountain to scattered spikes.
    Spires,
    /// A ridge by layout: a turf-topped wall, a turf-crested fin, or a bare spine.
    Ridge,
    /// A broken rock mountain with a passage through it, straight or bent.
    Bored,
    /// A distant army camp: a hangar, parked vehicles, pads, tents and truck columns.
    FarCamp,
}

/// A named layout of pieces for its kind; each kind has its own layouts.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// A tall mountain with shoulders, snow-capped when the row asks for snow.
    Capped,
    /// A tall leaning summit with one shoulder.
    Horn,
    /// One flat-topped mesa.
    Mesa,
    /// Four small spires standing apart.
    ScatterA,
    /// Three small spires standing apart.
    ScatterB,
    /// Two spires and a pebble standing apart.
    ScatterC,
    /// A tall west shard with smaller rocks north-east and south.
    Shards,
    /// Two masses east and west with a small south-west stone.
    Twin,
    /// A tall east blade with two smaller rocks.
    Blades,
    /// A tall west rock with two small east rocks.
    Jagged,
    /// A central massif with small outlying rocks.
    Cluster,
    /// The boulder layout: one wide low stone and one small stone beside it.
    Slab,
    /// The wedge layout with a flat turf top and stone faces falling from it.
    TurfEnd,
    /// The wedge layout with a turf top falling to a west point and a south-west corner.
    TurfBank,
    /// The wedge layout as a raised turf plateau on rock walls.
    Plateau,
    /// The ridge layout: a jagged cliff line with a turf strip along its top edge.
    Wall,
    /// The ridge layout: a thin crooked rock fin with a narrow turf crest.
    Strip,
    /// The ridge layout: a bare rocky spine at full height along one edge.
    Spine,
    /// The ledge layout: a triangle of rock pointed toward `q = 0`, water along both sides.
    Vee,
    /// The ledge layout: wide water, an L-shaped masonry sea wall and rock behind it.
    SeaWall,
    /// The ledge layout: a broad low mound rock slope.
    Slope,
    /// The wedge layout: a rock spur rising along its length with a masonry abutment.
    Spur,
    /// The wedge layout: a fin rising from the ground at one end to full height at the other.
    Fin,
    /// The wedge layout: a large sloping mass and a small one apart from it.
    Pair,
    /// The bored layout: a straight passage through the whole box along `q`.
    Straight,
    /// The bored layout: a passage entering at `q = 0` and bending out through the
    /// diagonal face.
    Portal,
}

impl Layout {
    /// The layout's `snake_case` name, for piece stream names.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Capped => "capped",
            Self::Horn => "horn",
            Self::Mesa => "mesa",
            Self::ScatterA => "scatter_a",
            Self::ScatterB => "scatter_b",
            Self::ScatterC => "scatter_c",
            Self::Shards => "shards",
            Self::Twin => "twin",
            Self::Blades => "blades",
            Self::Jagged => "jagged",
            Self::Cluster => "cluster",
            Self::Slab => "slab",
            Self::TurfEnd => "turf_end",
            Self::TurfBank => "turf_bank",
            Self::Plateau => "plateau",
            Self::Wall => "wall",
            Self::Strip => "strip",
            Self::Spine => "spine",
            Self::Vee => "vee",
            Self::SeaWall => "sea_wall",
            Self::Slope => "slope",
            Self::Spur => "spur",
            Self::Fin => "fin",
            Self::Pair => "pair",
            Self::Straight => "straight",
            Self::Portal => "portal",
        }
    }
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
    /// Snow on the upper faces of a spires layout.
    Snow,
    /// Turf over the crag's top (a turf wedge's top, a ridge wall's strip).
    Turf,
    /// The narrow turf crest of a ridge fin.
    Strip,
}

/// What a crag row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which crag it is.
    pub kind: Kind,
    /// The layout its kind draws; `None` draws the kind's sample design.
    #[serde(default)]
    pub layout: Option<Layout>,
    /// The stone it is made of.
    pub stone: Stone,
    /// Features it carries.
    #[serde(default)]
    pub features: Vec<Feature>,
}

/// Brown stone shares the tunnel mouth's olive-brown rock so flanking spires match the hill
/// and every shade snaps to the island palette's dark-olive anchor.
pub(super) const BROWN_STONE: Colour = super::grounds::MOUTH_ROCK;

/// The base colour of `stone`.
pub(super) fn base_colour(stone: Stone) -> Colour {
    match stone {
        Stone::Brown => BROWN_STONE,
        Stone::Grey => swatch::ROCK.darker(0.22),
    }
}

impl Recipe for Crag {
    const NAME: &'static str = "crag";
    /// Every layout draws whole at 200 triangles; the largest rows come close to it.
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let base = base_colour(p.stone);
        match p.kind {
            Kind::Boulder => {
                if p.layout == Some(Layout::Slab) {
                    boulder::slab_boulder(site, bounds, base, &mut budget, m);
                } else {
                    boulder::sample(site, bounds, base, &mut budget, m);
                }
            }
            Kind::Ledge => match p.layout {
                Some(Layout::Vee) => banks::vee(site, &p.features, bounds, base, &mut budget, m),
                Some(Layout::SeaWall) => {
                    banks::sea_wall(site, &p.features, bounds, base, &mut budget, m);
                }
                Some(Layout::Slope) => banks::slope(site, bounds, base, &mut budget, m),
                _ => banks::ledge(site, &p.features, bounds, base, &mut budget, m),
            },
            Kind::Wedge => match p.layout {
                Some(Layout::TurfEnd) => banks::turf_end(site, bounds, base, &mut budget, m),
                Some(Layout::TurfBank) => banks::turf_bank(site, bounds, base, &mut budget, m),
                Some(Layout::Plateau) => banks::plateau(site, bounds, base, &mut budget, m),
                Some(Layout::Spur) => banks::spur(site, bounds, base, &mut budget, m),
                Some(Layout::Fin) => banks::fin(site, bounds, base, &mut budget, m),
                Some(Layout::Pair) => banks::pair(site, bounds, base, &mut budget, m),
                _ => banks::wedge(site, bounds, base, &mut budget, m),
            },
            Kind::Ridge => match p.layout {
                Some(Layout::Wall) => banks::ridge_wall(site, bounds, base, &mut budget, m),
                Some(Layout::Strip) => banks::ridge_strip(site, bounds, base, &mut budget, m),
                Some(Layout::Spine) => banks::ridge_spine(site, bounds, base, &mut budget, m),
                _ => {}
            },
            Kind::Bored => match p.layout {
                Some(Layout::Straight) => bored::straight(site, bounds, base, &mut budget, m),
                Some(Layout::Portal) => bored::portal(site, bounds, base, &mut budget, m),
                _ => {}
            },
            Kind::FarCamp => camp::camp(site, bounds, &mut budget, m),
            Kind::Spires => {
                if let Some(layout) = p.layout {
                    spires::build(
                        layout,
                        p.features.contains(&Feature::Snow),
                        site,
                        bounds,
                        base,
                        &mut budget,
                        m,
                    );
                }
            }
        }
        m.ground(GroundKind::Grass, |c| c == banks::turf().0);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let layout_ok = matches!(
            (p.kind, p.layout),
            (Kind::Boulder, None | Some(Layout::Slab))
                | (
                    Kind::Ledge,
                    None | Some(Layout::Vee | Layout::SeaWall | Layout::Slope)
                )
                | (
                    Kind::Wedge,
                    None | Some(
                        Layout::TurfEnd
                            | Layout::TurfBank
                            | Layout::Plateau
                            | Layout::Spur
                            | Layout::Fin
                            | Layout::Pair
                    )
                )
                | (
                    Kind::Ridge,
                    Some(Layout::Wall | Layout::Strip | Layout::Spine)
                )
                | (Kind::Bored, Some(Layout::Straight | Layout::Portal))
                | (Kind::FarCamp, None)
                | (
                    Kind::Spires,
                    Some(
                        Layout::Capped
                            | Layout::Horn
                            | Layout::Mesa
                            | Layout::ScatterA
                            | Layout::ScatterB
                            | Layout::ScatterC
                            | Layout::Shards
                            | Layout::Twin
                            | Layout::Blades
                            | Layout::Jagged
                            | Layout::Cluster
                    )
                )
        );
        if !layout_ok {
            return Err(RecipeError::invalid(
                "this layout is not available for this kind",
            ));
        }
        let allowed: &[Feature] = match (p.kind, p.layout) {
            (Kind::Ledge, None | Some(Layout::Vee | Layout::SeaWall)) => &[Feature::Water],
            (Kind::Wedge, Some(Layout::TurfEnd | Layout::TurfBank | Layout::Plateau))
            | (Kind::Ridge, Some(Layout::Wall)) => &[Feature::Turf],
            (Kind::Ridge, Some(Layout::Strip)) => &[Feature::Strip],
            (Kind::Spires, Some(Layout::Capped)) => &[Feature::Snow],
            _ => &[],
        };
        if p.features.iter().any(|f| !allowed.contains(f)) {
            return Err(RecipeError::invalid(
                "this feature is not available for this kind and layout",
            ));
        }
        // These layouts always paint their turf, so the row says so.
        let required = match (p.kind, p.layout) {
            (Kind::Wedge, Some(Layout::TurfEnd | Layout::TurfBank | Layout::Plateau))
            | (Kind::Ridge, Some(Layout::Wall)) => Some(Feature::Turf),
            (Kind::Ridge, Some(Layout::Strip)) => Some(Feature::Strip),
            _ => None,
        };
        if required.is_some_and(|f| !p.features.contains(&f)) {
            return Err(RecipeError::invalid(
                "this layout needs its turf or strip feature",
            ));
        }
        Ok(())
    }
}

/// One painted stone of `r` in `b`, jittered from the piece's own stream `stream`, added to
/// `m` when `budget` can pay for it.
pub(super) fn stone(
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

/// Masonry: brown dressed stone, picked by eye; its tones stay one hue apart from the grey rock.
pub(super) const MASONRY: Colour = Colour::hex(0xa0_78_60);

/// One masonry block: a prism over `outline` from `span[0]` to `span[1]`, painted in
/// masonry tones from its own stream `stream`, added when `budget` can pay for it.
pub(super) fn masonry(
    site: &Site,
    b: Box3,
    stream: &str,
    outline: &[[f32; 2]],
    span: [f32; 2],
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut rng = site.rng(stream);
    let solid = prism(b, outline, span[0], span[1]);
    let mut child = Model::new();
    child.add_painted(solid.clone(), tones(&solid, MASONRY, &mut rng), Look::Flat);
    m.try_add(budget, child);
}

/// A lighter coping slab over a masonry block's top, from `foot` to `top`.
pub(super) fn coping(
    b: Box3,
    outline: &[[f32; 2]],
    foot: f32,
    top: f32,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut child = Model::new();
    child.add(
        prism(b, outline, foot, top),
        MASONRY.lighter(0.12),
        Look::Flat,
    );
    m.try_add(budget, child);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::rock::{prism, surface};
    use crate::solid::{dot, facet};
    use crate::testing::row_mesh;

    /// Every spires layout, in row order.
    const SPIRES_LAYOUTS: [Layout; 11] = [
        Layout::Capped,
        Layout::Horn,
        Layout::Mesa,
        Layout::ScatterA,
        Layout::ScatterB,
        Layout::ScatterC,
        Layout::Shards,
        Layout::Twin,
        Layout::Blades,
        Layout::Jagged,
        Layout::Cluster,
    ];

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

    /// One parameter set per kind and layout, with the size its rows use.
    fn every_design() -> Vec<(Params, [f32; 3])> {
        let mut designs = vec![
            (
                Params {
                    kind: Kind::Boulder,
                    layout: None,
                    stone: Stone::Grey,
                    features: Vec::new(),
                },
                [1.2, 0.6, 1.2],
            ),
            (
                Params {
                    kind: Kind::Boulder,
                    layout: Some(Layout::Slab),
                    stone: Stone::Grey,
                    features: Vec::new(),
                },
                [1.2, 0.6, 1.2],
            ),
            (
                Params {
                    kind: Kind::Ledge,
                    layout: None,
                    stone: Stone::Grey,
                    features: vec![Feature::Water],
                },
                [16.0, 4.0, 16.0],
            ),
            (
                Params {
                    kind: Kind::Wedge,
                    layout: None,
                    stone: Stone::Grey,
                    features: Vec::new(),
                },
                [32.0, 8.0, 32.0],
            ),
        ];
        for (layout, features) in [
            (Layout::TurfEnd, vec![Feature::Turf]),
            (Layout::TurfBank, vec![Feature::Turf]),
            (Layout::Plateau, vec![Feature::Turf]),
            (Layout::Spur, Vec::new()),
            (Layout::Fin, Vec::new()),
            (Layout::Pair, Vec::new()),
        ] {
            designs.push((
                Params {
                    kind: Kind::Wedge,
                    layout: Some(layout),
                    stone: Stone::Grey,
                    features,
                },
                [32.0, 8.0, 32.0],
            ));
        }
        for (layout, features) in [
            (Layout::Wall, vec![Feature::Turf]),
            (Layout::Strip, vec![Feature::Strip]),
            (Layout::Spine, Vec::new()),
        ] {
            let stone = if layout == Layout::Spine {
                Stone::Brown
            } else {
                Stone::Grey
            };
            designs.push((
                Params {
                    kind: Kind::Ridge,
                    layout: Some(layout),
                    stone,
                    features,
                },
                [32.0, 8.0, 32.0],
            ));
        }
        for (layout, features) in [
            (Layout::Vee, vec![Feature::Water]),
            (Layout::SeaWall, vec![Feature::Water]),
            (Layout::Slope, Vec::new()),
        ] {
            designs.push((
                Params {
                    kind: Kind::Ledge,
                    layout: Some(layout),
                    stone: Stone::Grey,
                    features,
                },
                [16.0, 4.0, 16.0],
            ));
        }
        for (kind, layout) in [
            (Kind::Bored, Some(Layout::Straight)),
            (Kind::Bored, Some(Layout::Portal)),
            (Kind::FarCamp, None),
        ] {
            designs.push((
                Params {
                    kind,
                    layout,
                    stone: Stone::Grey,
                    features: Vec::new(),
                },
                [16.0, 8.0, 16.0],
            ));
        }
        for layout in SPIRES_LAYOUTS {
            let (stone, features) = if layout == Layout::Capped {
                (Stone::Brown, vec![Feature::Snow])
            } else {
                (Stone::Grey, Vec::new())
            };
            designs.push((
                Params {
                    kind: Kind::Spires,
                    layout: Some(layout),
                    stone,
                    features,
                },
                [16.0, 8.0, 16.0],
            ));
        }
        designs
    }

    #[test]
    fn every_layout_costs_the_same_at_a_large_budget() {
        for (params, size) in every_design() {
            assert_eq!(
                tris(&params, size, 200),
                tris(&params, size, 2000),
                "no piece of {:?} {:?} is silently dropped",
                params.kind,
                params.layout
            );
            assert!(
                tris(&params, size, 2000) <= 200,
                "{:?} {:?} draws over 200 triangles",
                params.kind,
                params.layout
            );
        }
    }

    #[test]
    fn a_layout_its_kind_does_not_have_is_refused() {
        for (kind, layout) in [
            (Kind::Boulder, Layout::Capped),
            (Kind::Boulder, Layout::Mesa),
            (Kind::Ledge, Layout::Slab),
            (Kind::Wedge, Layout::Twin),
            (Kind::Spires, Layout::Slab),
            (Kind::FarCamp, Layout::Slab),
            (Kind::Bored, Layout::Slab),
            (Kind::Ridge, Layout::Straight),
        ] {
            let params = Params {
                kind,
                layout: Some(layout),
                stone: Stone::Grey,
                features: Vec::new(),
            };
            let err = Crag::check(&params).unwrap_err();
            assert!(err.to_string().contains("layout"), "{err}");
        }
        let spires_without_layout = Params {
            kind: Kind::Spires,
            layout: None,
            stone: Stone::Grey,
            features: Vec::new(),
        };
        assert!(Crag::check(&spires_without_layout).is_err());
    }

    #[test]
    fn a_turf_or_strip_layout_without_its_feature_is_refused() {
        for row in [
            r#"{ kind = "wedge", layout = "turf_end", stone = "grey" }"#,
            r#"{ kind = "wedge", layout = "turf_bank", stone = "grey" }"#,
            r#"{ kind = "wedge", layout = "plateau", stone = "grey" }"#,
            r#"{ kind = "ridge", layout = "wall", stone = "grey" }"#,
            r#"{ kind = "ridge", layout = "strip", stone = "grey" }"#,
        ] {
            let err = check_row("crag", crate::testing::toml_row(row)).unwrap_err();
            assert!(err.to_string().contains("feature"), "{err}");
        }
    }

    #[test]
    fn a_feature_its_layout_does_not_use_is_refused() {
        for row in [
            r#"{ kind = "ledge", stone = "grey", features = ["snow"] }"#,
            r#"{ kind = "wedge", stone = "grey", features = ["water"] }"#,
            r#"{ kind = "wedge", layout = "turf_end", stone = "grey", features = ["strip"] }"#,
            r#"{ kind = "ridge", layout = "wall", stone = "grey", features = ["strip"] }"#,
            r#"{ kind = "spires", layout = "horn", stone = "brown", features = ["snow"] }"#,
            r#"{ kind = "boulder", stone = "grey", features = ["turf"] }"#,
        ] {
            let err = check_row("crag", crate::testing::toml_row(row)).unwrap_err();
            assert!(err.to_string().contains("crag"), "{err}");
        }
        for row in [
            r#"{ kind = "wedge", layout = "turf_end", stone = "grey", features = ["turf"] }"#,
            r#"{ kind = "ridge", layout = "strip", stone = "grey", features = ["strip"] }"#,
            r#"{ kind = "ledge", layout = "vee", stone = "grey", features = ["water"] }"#,
            r#"{ kind = "spires", layout = "capped", stone = "brown", features = ["snow"] }"#,
        ] {
            check_row("crag", crate::testing::toml_row(row)).unwrap();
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
    fn upward_faces_of_every_closed_rock_point_outward() {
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
            rock_tris(boulder_box, &boulder::BOULDER_MAIN, "boulder-main"),
            rock_tris(boulder_box, &boulder::BOULDER_LEAN, "boulder-lean"),
            rock_tris(boulder_box, &boulder::BOULDER_LOW, "boulder-low"),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Boulder,
                layout: None,
                stone: Stone::Grey,
                features: Vec::new(),
            },
            [1.2, 0.6, 1.2],
            0,
            &boulder_counts,
        );
        let slab_counts = [
            rock_tris(boulder_box, &boulder::SLAB_MAIN, "boulder-slab-main"),
            rock_tris(boulder_box, &boulder::SLAB_SMALL, "boulder-slab-small"),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Boulder,
                layout: Some(Layout::Slab),
                stone: Stone::Grey,
                features: Vec::new(),
            },
            [1.2, 0.6, 1.2],
            0,
            &slab_counts,
        );
        let ledge_box = count_box([16.0, 4.0, 16.0]);
        let ledge_skip = prism(ledge_box, banks::WATER_OUTLINE, 0.0, 0.04)
            .faces
            .len()
            + surface(
                ledge_box,
                banks::LEDGE_POINTS,
                banks::LEDGE_TRIS,
                1,
                &[],
                &mut Rng::new(0, "ledge-surface"),
            )
            .faces
            .len();
        let ledge_counts = [
            rock_tris(ledge_box, &banks::LEDGE_STONE_1, "ledge-stone-1"),
            rock_tris(ledge_box, &banks::LEDGE_STONE_2, "ledge-stone-2"),
            rock_tris(ledge_box, &banks::LEDGE_STONE_3, "ledge-stone-3"),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Ledge,
                layout: None,
                stone: Stone::Grey,
                features: vec![Feature::Water],
            },
            [16.0, 4.0, 16.0],
            ledge_skip,
            &ledge_counts,
        );
        let vee_skip = prism(
            ledge_box,
            &[[0.0, 1.0], [0.05, 1.0], [0.52, 0.05], [0.5, 0.0]],
            0.0,
            0.04,
        )
        .faces
        .len()
            + prism(
                ledge_box,
                &[[1.0, 0.75], [1.0, 0.67], [0.53, 0.02], [0.5, 0.03]],
                0.0,
                0.04,
            )
            .faces
            .len()
            + surface(
                ledge_box,
                banks::VEE_POINTS,
                banks::VEE_TRIS,
                2,
                &[],
                &mut Rng::new(0, "ledge-vee-surface"),
            )
            .faces
            .len();
        upward_faces_point_outward(
            &Params {
                kind: Kind::Ledge,
                layout: Some(Layout::Vee),
                stone: Stone::Grey,
                features: vec![Feature::Water],
            },
            [16.0, 4.0, 16.0],
            vee_skip,
            &[rock_tris(ledge_box, &banks::VEE_STONE, "ledge-vee-stone")],
        );
        let sea_skip = prism(ledge_box, banks::SEA_WATER_OUTLINE, 0.0, 0.04)
            .faces
            .len()
            + surface(
                ledge_box,
                banks::SEA_WALL_POINTS,
                banks::SEA_WALL_TRIS,
                1,
                &[],
                &mut Rng::new(0, "ledge-sea-wall-surface"),
            )
            .faces
            .len();
        let sea_counts = [
            prism(ledge_box, banks::SEA_WALL_SOUTH, 0.0, 1.0)
                .faces
                .len(),
            prism(ledge_box, banks::SEA_WALL_SOUTH, 0.93, 1.0)
                .faces
                .len(),
            prism(ledge_box, banks::SEA_WALL_EAST, 0.0, 1.0).faces.len(),
            prism(ledge_box, banks::SEA_WALL_EAST, 0.93, 1.0)
                .faces
                .len(),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Ledge,
                layout: Some(Layout::SeaWall),
                stone: Stone::Grey,
                features: vec![Feature::Water],
            },
            [16.0, 4.0, 16.0],
            sea_skip,
            &sea_counts,
        );
        let spur_box = count_box([32.0, 8.0, 32.0]);
        let spur_skip = surface(
            spur_box,
            banks::SPUR_POINTS,
            banks::SPUR_TRIS,
            1,
            &[],
            &mut Rng::new(0, "wedge-spur-surface"),
        )
        .faces
        .len();
        let spur_counts = [
            prism(spur_box, banks::ABUTMENT_OUTLINE, 0.0, 0.45)
                .faces
                .len(),
            prism(spur_box, banks::ABUTMENT_OUTLINE, 0.38, 0.45)
                .faces
                .len(),
        ];
        upward_faces_point_outward(
            &Params {
                kind: Kind::Wedge,
                layout: Some(Layout::Spur),
                stone: Stone::Grey,
                features: Vec::new(),
            },
            [32.0, 8.0, 32.0],
            spur_skip,
            &spur_counts,
        );
        let spires_box = count_box([16.0, 8.0, 16.0]);
        for layout in SPIRES_LAYOUTS {
            let counts: Vec<usize> = spires::pieces(layout)
                .iter()
                .map(|r| rock_tris(spires_box, r, "spires-count"))
                .collect();
            let (stone, features) = if layout == Layout::Capped {
                (Stone::Brown, vec![Feature::Snow])
            } else {
                (Stone::Grey, Vec::new())
            };
            upward_faces_point_outward(
                &Params {
                    kind: Kind::Spires,
                    layout: Some(layout),
                    stone,
                    features,
                },
                [16.0, 8.0, 16.0],
                0,
                &counts,
            );
        }
    }

    /// Asserts that `solid` is wound consistently: no two faces run the same edge the same
    /// way, so each wall faces out if its surface faces up. Returns the number of faces.
    fn wound_consistently(solid: &Solid) -> usize {
        let key = |c: [f32; 3]| c.map(|v| (v * 1000.0).round().to_bits());
        let mut seen = std::collections::HashSet::new();
        for face in &solid.faces {
            let [a, b, c] = solid.corners(*face);
            for (from, to) in [(a, b), (b, c), (c, a)] {
                assert!(
                    seen.insert((key(from), key(to))),
                    "edge {from:?} to {to:?} is run twice the same way"
                );
            }
        }
        solid.faces.len()
    }

    #[test]
    fn every_surface_is_wound_consistently() {
        type SurfaceCase<'a> = (&'a str, &'a [[f32; 3]], &'a [[usize; 3]], u32, &'a [usize]);
        let b = Box3::try_new([-16.0, 0.0, -16.0], [16.0, 8.0, 16.0]).expect("a box");
        let surfaces: Vec<SurfaceCase<'_>> = vec![
            ("ledge", banks::LEDGE_POINTS, banks::LEDGE_TRIS, 1, &[]),
            ("wedge", banks::WEDGE_POINTS, banks::WEDGE_TRIS, 2, &[]),
            (
                "turf-end",
                banks::TURF_END_POINTS,
                banks::TURF_END_TRIS,
                2,
                &[2, 3, 6],
            ),
            (
                "turf-bank",
                banks::TURF_BANK_POINTS,
                banks::TURF_BANK_TRIS,
                1,
                &[2, 3, 4, 5, 8, 9],
            ),
            (
                "ridge-wall",
                banks::RIDGE_WALL_POINTS,
                banks::RIDGE_WALL_TRIS,
                2,
                &[3, 4, 6, 7, 8],
            ),
            (
                "ridge-strip",
                banks::RIDGE_STRIP_POINTS,
                banks::RIDGE_STRIP_TRIS,
                1,
                &[4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            ),
            (
                "ridge-spine",
                banks::RIDGE_SPINE_POINTS,
                banks::RIDGE_SPINE_TRIS,
                1,
                &[],
            ),
            ("vee", banks::VEE_POINTS, banks::VEE_TRIS, 2, &[]),
            (
                "sea-wall",
                banks::SEA_WALL_POINTS,
                banks::SEA_WALL_TRIS,
                1,
                &[],
            ),
            ("spur", banks::SPUR_POINTS, banks::SPUR_TRIS, 1, &[]),
            ("slope", banks::SLOPE_POINTS, banks::SLOPE_TRIS, 1, &[]),
            ("fin", banks::FIN_POINTS, banks::FIN_TRIS, 1, &[]),
            (
                "pair-main",
                banks::PAIR_MAIN_POINTS,
                banks::PAIR_MAIN_TRIS,
                1,
                &[],
            ),
            (
                "pair-small",
                banks::PAIR_SMALL_POINTS,
                banks::PAIR_SMALL_TRIS,
                1,
                &[],
            ),
            (
                "bored-straight-west",
                bored::STRAIGHT_WEST_POINTS,
                bored::STRAIGHT_WEST_TRIS,
                1,
                &[],
            ),
            (
                "bored-straight-east",
                bored::STRAIGHT_EAST_POINTS,
                bored::STRAIGHT_EAST_TRIS,
                1,
                &[],
            ),
            (
                "bored-portal-west",
                bored::PORTAL_WEST_POINTS,
                bored::PORTAL_WEST_TRIS,
                1,
                &[],
            ),
            (
                "bored-portal-east",
                bored::PORTAL_EAST_POINTS,
                bored::PORTAL_EAST_TRIS,
                1,
                &[],
            ),
        ];
        let mut total = 0;
        for (name, points, tris, levels, fixed) in surfaces {
            let solid = surface(b, points, tris, levels, fixed, &mut Rng::new(0, name));
            total += wound_consistently(&solid);
        }
        assert!(total > 0);
    }

    /// Every row of the committed pack, built in a 64 x 32 x 64 m box, has no two differently
    /// coloured faces sharing a plane where they overlap.
    #[test]
    fn no_faces_of_different_colours_share_a_plane() {
        use crate::test_overlap::coplanar_colour_overlaps;
        let pack = include_str!("../../../../../data/open/packs/stunt-gen/crag.toml");
        let mut hits = Vec::new();
        for row in pack.split("[[recipe]]").skip(1) {
            let id = row
                .split("id = ")
                .nth(1)
                .and_then(|v| v.get(..6))
                .unwrap_or_default();
            let params = row
                .lines()
                .find_map(|l| l.strip_prefix("params = "))
                .unwrap_or_default();
            let mesh = row_mesh::<Crag>(params, [64.0, 32.0, 64.0], 1, 2000);
            let found = coplanar_colour_overlaps(&mesh, 0.05);
            if !found.is_empty() {
                hits.push(format!("{id}: {} {}", found.len(), found[0]));
            }
        }
        assert!(hits.is_empty(), "{hits:#?}");
    }
}
