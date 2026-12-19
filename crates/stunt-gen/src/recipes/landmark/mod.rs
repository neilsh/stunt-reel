//! Landmarks (#2802): one kind per real place.
//!
//! Each kind builds in the box's own orientation from closed solids placed by shares of the box.

mod figures;
mod islands;
mod monuments;
mod skyline;
mod structures;
mod towers;

use core::f32::consts::{FRAC_PI_4, TAU};

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism};

/// The landmark recipe.
#[derive(Clone, Copy, Debug)]
pub struct Landmark;

/// Which landmark a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The Bulldog Cafe: a takeout café that opened in 1928 at 1153 West Washington Boulevard, Los
    /// Angeles, built as a seated bulldog (programmatic architecture), with a pipe in its jaws.
    /// The shape follows the replica now at the Idle Hour café, North Hollywood (Wikimedia Commons
    /// `Idle bulldog.jpg`): an arched glazed doorway in the chest between splayed paws, dark brow
    /// patches, a drooping mouth, pointed ears, and the pipe at the jaw.
    /// The proportions fitted to the box, the colours and the lack of lettering are our choice.
    BulldogCafe,
    /// Devils Tower, the laccolith in Wyoming: a flat-topped mass of fluted near-vertical
    /// columns that tapers a little toward the top, on a pale skirt of fallen boulders ringed by
    /// pines, its top thinly grassed.
    DevilsTower,
    /// A moai, one of the Easter Island statues: a tall head of volcanic tuff with a heavy brow, a
    /// long nose, thin lips and a jutting chin on a torso block, arms bent to the belly, under a
    /// red scoria topknot (pukao).
    Moai,
    /// The Statue of Liberty on Liberty Island, New York Harbor: an eleven-pointed granite star
    /// (Fort Wood) under a stepped foundation and a 27 m granite pedestal, carrying the 46 m
    /// copper-green robed figure with the torch raised in her right hand, the tablet on her left
    /// arm and a diadem of seven rays.
    StatueOfLiberty,
    /// The Great Sphinx of Giza, carved from the plateau's limestone: a 73 m recumbent lion with a
    /// human head in the nemes headdress, the forepaws stretched out in front, in a sunken
    /// sandy enclosure.
    GreatSphinx,
    /// El Castillo, the Temple of Kukulcán at Chichén Itzá: a 30 m stepped limestone pyramid of
    /// nine tiers with a staircase up the middle of each of its four sides (the north one flanked
    /// by serpent balustrades) and a square temple on top.
    ElCastillo,
    /// Alcatraz, the island prison in San Francisco Bay: a long steep-cliffed rock carrying the
    /// cell house along its crest, the lighthouse on the south summit and the dock and outbuildings.
    Alcatraz,
    /// The Gateway Arch in St. Louis, Missouri: a 192 m weighted-catenary arch of stainless steel,
    /// an equilateral triangle in section that tapers from 16.5 m a side at the foot to 5.2 m at
    /// the top, with its legs set 192 m apart along the Mississippi's bank.
    GatewayArch,
    /// The Arc de Triomphe on the Place Charles de Gaulle, Paris: a 50 m limestone arch, 45 m wide
    /// and 22 m deep, with a 29 m great arch open toward the Champs-Élysées and a 19 m arch
    /// through each pier at right angles, under a frieze, a cornice and an attic of 30 shields.
    ArcDeTriomphe,
    /// One of the three great pyramids of Giza, limestone steps where the casing has gone: Khufu's
    /// (plain, 139 m), Khafre's (`cap`, the smooth casing kept at the top) or Menkaure's (`granite`,
    /// the smooth dark granite casing kept at the foot, the smallest).
    GizaPyramid,
    /// Randy's Donuts in Inglewood, California (1952): a drive-in donut shop under a giant donut
    /// about 10 m (32 ft) across standing on its roof, a cream building with a glazed front and an awning.
    RandysDonuts,
    /// The World Trade Center: the two Twin Towers of lower Manhattan, silver pinstriped
    /// squares with flat roofs on one plaza, the north tower alone carrying an antenna.
    WorldTradeCenter,
    /// The Transamerica Pyramid, San Francisco: a slender white four-sided pyramid with two
    /// vertical wings high on opposite faces and a spire, on an exoskeleton of A-shaped trusses.
    TransamericaPyramid,
    /// Coit Tower, San Francisco: a fluted cream concrete column with an open arched loggia at
    /// the top, on Telegraph Hill.
    CoitTower,
    /// The Empire State Building, New York: a stepped limestone Art Deco tower with a lantern,
    /// a mooring mast and an antenna.
    EmpireState,
    /// The Chrysler Building, New York: a pale brick shaft with setbacks under a stainless-steel
    /// crown of terraced arches and a needle spire.
    ChryslerBuilding,
    /// Big Ben, the clock tower of the Palace of Westminster, London: a honey-stone shaft, a
    /// clock stage, a belfry and a pyramid roof.
    BigBen,
    /// The Eiffel Tower, Paris: four curved lattice legs joined by arches and platforms, rising
    /// to one slender spire.
    EiffelTower,
    /// Los Angeles City Hall: a wide white podium under a stepped tower with a pyramid roof and a
    /// beacon.
    LaCityHall,
}

/// A feature some landmark kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Alcatraz seen from afar: the rock, the cell house and the lighthouse only.
    Far,
    /// A Giza pyramid with its smooth limestone casing kept at the top (Khafre's).
    Cap,
    /// A Giza pyramid with its smooth granite casing kept at the foot (Menkaure's).
    Granite,
    /// Coit Tower on Telegraph Hill, a tan-and-green hill with trees.
    Hill,
}

/// What a landmark row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which landmark it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
}

impl Recipe for Landmark {
    const NAME: &'static str = "landmark";
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::BulldogCafe => figures::bulldog_cafe(bounds, &mut budget, m),
            Kind::DevilsTower => figures::devils_tower(bounds, &mut budget, m),
            Kind::Moai => figures::moai(bounds, &mut budget, m),
            Kind::StatueOfLiberty => monuments::statue_of_liberty(bounds, &mut budget, m),
            Kind::GreatSphinx => monuments::great_sphinx(bounds, &mut budget, m),
            Kind::ElCastillo => monuments::el_castillo(bounds, &mut budget, m),
            Kind::WorldTradeCenter => towers::world_trade_center(bounds, &mut budget, m),
            Kind::TransamericaPyramid => towers::transamerica_pyramid(bounds, &mut budget, m),
            Kind::CoitTower => {
                towers::coit_tower(bounds, p.features.contains(&Feature::Hill), &mut budget, m);
            }
            Kind::EmpireState => skyline::empire_state(bounds, &mut budget, m),
            Kind::ChryslerBuilding => skyline::chrysler_building(bounds, &mut budget, m),
            Kind::BigBen => skyline::big_ben(bounds, &mut budget, m),
            Kind::EiffelTower => skyline::eiffel_tower(bounds, &mut budget, m),
            Kind::LaCityHall => skyline::la_city_hall(bounds, &mut budget, m),
            Kind::Alcatraz => {
                islands::alcatraz(bounds, p.features.contains(&Feature::Far), &mut budget, m);
            }
            Kind::GatewayArch => structures::gateway_arch(bounds, &mut budget, m),
            Kind::ArcDeTriomphe => structures::arc_de_triomphe(bounds, &mut budget, m),
            Kind::GizaPyramid => structures::giza_pyramid(
                bounds,
                p.features.contains(&Feature::Cap),
                p.features.contains(&Feature::Granite),
                &mut budget,
                m,
            ),
            Kind::RandysDonuts => structures::randys_donuts(bounds, &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Far) && p.kind != Kind::Alcatraz {
            return Err(RecipeError::invalid("far is only for Alcatraz"));
        }
        let casing = [Feature::Cap, Feature::Granite];
        if p.features.iter().any(|f| casing.contains(f)) && p.kind != Kind::GizaPyramid {
            return Err(RecipeError::invalid("cap and granite are only for Giza"));
        }
        if p.features.contains(&Feature::Cap) && p.features.contains(&Feature::Granite) {
            return Err(RecipeError::invalid("a pyramid keeps one casing"));
        }
        if p.features.contains(&Feature::Hill) && p.kind != Kind::CoitTower {
            return Err(RecipeError::invalid("hill is only for Coit Tower"));
        }
        Ok(())
    }
}

/// The box spanning the shares `lo`..`hi` of `b` when it has volume.
pub(super) fn part(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Option<Box3> {
    let piece = Box3::try_new(b.point_at(lo), b.point_at(hi)).ok()?;
    (piece.size().iter().all(|&extent| extent > 0.0)).then_some(piece)
}

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay for it.
pub(super) fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    let mut child = Model::new();
    child.add(solid, colour, Look::Flat);
    m.try_add(budget, child);
}

/// Adds a closed box over the shares `lo` to `hi` of `b` when `budget` can pay for it.
pub(super) fn add_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    if let Some(piece) = part(b, lo, hi) {
        add(m, budget, Solid::box_(piece), colour);
    }
}

/// Adds the polygon `points` (`[x, z]` shares of `b`), scaled about its own centre by
/// `scale[0]` at the share `y[0]` of the height and by `scale[1]` at `y[1]`, as a closed solid
/// when `budget` can pay.
pub(super) fn add_tier(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    points: &[[f32; 2]],
    y: [f32; 2],
    scale: [f32; 2],
    colour: Colour,
) {
    let (lo, hi) = points
        .iter()
        .fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| {
            (
                [lo[0].min(p[0]), lo[1].min(p[1])],
                [hi[0].max(p[0]), hi[1].max(p[1])],
            )
        });
    let [cx, y0, cz] = b.point_at([
        f32::midpoint(lo[0], hi[0]),
        y[0],
        f32::midpoint(lo[1], hi[1]),
    ]);
    let y1 = b.point_at([0.0, y[1], 0.0])[1];
    let outline: Vec<[f32; 2]> = points
        .iter()
        .map(|&[x, z]| {
            let p = b.point_at([x, 0.0, z]);
            [p[0], p[2]]
        })
        .collect();
    if let Ok(profile) = Profile::poly(&outline)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Y, y0..y1, Caps::Both)
    {
        let tapered = solid.map(|[x, py, z]| {
            let t = (py - y0) / (y1 - y0);
            let k = scale[0] + (scale[1] - scale[0]) * t;
            [cx + (x - cx) * k, py, cz + (z - cz) * k]
        });
        add(m, budget, tapered, colour);
    }
}

/// An ellipse of `sides` corners about the share `at` (`x`, `z`) with half extents `half`.
pub(super) fn ellipse(at: [f32; 2], half: [f32; 2], sides: usize) -> Vec<[f32; 2]> {
    (0..sides)
        .map(|k| {
            let a = TAU * k as f32 / sides as f32;
            [at[0] + half[0] * a.cos(), at[1] + half[1] * a.sin()]
        })
        .collect()
}

/// An upright `sides`-sided prism at the share `at` (`x`, `z`) of `b`, from the height share
/// `y[0]` to `y[1]`, `r` metres in radius at its foot and `top` times that at its head.
pub(super) fn upright(b: Box3, at: [f32; 2], y: [f32; 2], r: f32, top: f32, sides: usize) -> Solid {
    let spec = PrismSpec {
        sides,
        top_radius: top,
        phase_radians: FRAC_PI_4,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    };
    let foot = b.point_at([at[0], y[0], at[1]]);
    let height = (y[1] - y[0]) * b.height();
    prism(spec).scale([r, height, r]).translate(foot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case, toml_row};

    const PARAMS: &str = r#"{ kind = "bulldog_cafe" }"#;
    const TOWER: &str = r#"{ kind = "devils_tower" }"#;
    const MOAI: &str = r#"{ kind = "moai" }"#;
    const LIBERTY: &str = r#"{ kind = "statue_of_liberty" }"#;
    const SPHINX: &str = r#"{ kind = "great_sphinx" }"#;
    const CASTILLO: &str = r#"{ kind = "el_castillo" }"#;
    const LIBERTY_SIZE: [f32; 3] = [9.98, 40.84, 12.93];
    const SPHINX_SIZE: [f32; 3] = [19.54, 17.09, 35.16];
    const CASTILLO_SIZE: [f32; 3] = [14.64, 9.76, 14.64];
    const ARCH: &str = r#"{ kind = "gateway_arch" }"#;
    const ARC: &str = r#"{ kind = "arc_de_triomphe" }"#;
    const KHUFU: &str = r#"{ kind = "giza_pyramid" }"#;
    const KHAFRE: &str = r#"{ kind = "giza_pyramid", features = ["cap"] }"#;
    const MENKAURE: &str = r#"{ kind = "giza_pyramid", features = ["granite"] }"#;
    const RANDYS: &str = r#"{ kind = "randys_donuts" }"#;
    const ARCH_SIZE: [f32; 3] = [29.2, 28.29, 3.9];
    const ARC_SIZE: [f32; 3] = [9.7, 10.31, 4.85];
    const KHUFU_SIZE: [f32; 3] = [62.5, 37.5, 62.5];
    const RANDYS_SIZE: [f32; 3] = [2.92, 2.44, 2.92];
    const ALCATRAZ: &str = r#"{ kind = "alcatraz" }"#;
    const FAR: &str = r#"{ kind = "alcatraz", features = ["far"] }"#;
    const ALCATRAZ_SIZE: [f32; 3] = [43.3, 16.87, 88.7];
    const WTC: &str = r#"{ kind = "world_trade_center" }"#;
    const WTC_SIZE: [f32; 3] = [46.9, 139.2, 15.6];
    const PYRAMID: &str = r#"{ kind = "transamerica_pyramid" }"#;
    const PYRAMID_SIZE: [f32; 3] = [20.2, 49.8, 20.2];
    const COIT: &str = r#"{ kind = "coit_tower", features = ["hill"] }"#;
    const COIT_SIZE: [f32; 3] = [33.0, 33.7, 26.9];
    const EMPIRE: &str = r#"{ kind = "empire_state" }"#;
    const EMPIRE_SIZE: [f32; 3] = [27.6, 119.3, 22.1];
    const CHRYSLER: &str = r#"{ kind = "chrysler_building" }"#;
    const CHRYSLER_SIZE: [f32; 3] = [14.1, 103.0, 14.1];
    const BEN: &str = r#"{ kind = "big_ben" }"#;
    const BEN_SIZE: [f32; 3] = [2.4, 12.84, 2.4];
    const EIFFEL: &str = r#"{ kind = "eiffel_tower" }"#;
    const EIFFEL_SIZE: [f32; 3] = [31.2, 64.5, 31.2];
    const HALL: &str = r#"{ kind = "la_city_hall" }"#;
    const HALL_SIZE: [f32; 3] = [23.3, 36.05, 17.5];
    const COIT_BARE: &str = r#"{ kind = "coit_tower" }"#;
    const SIZE: [f32; 3] = [3.9, 4.88, 7.81];
    const TOWER_SIZE: [f32; 3] = [96.7, 93.8, 85.9];
    const MOAI_SIZE: [f32; 3] = [0.22, 1.22, 0.44];

    #[test]
    fn landmark_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("bulldog_cafe", PARAMS),
            recipe_case("devils_tower", TOWER),
            recipe_case("moai", MOAI),
            recipe_case("statue_of_liberty", LIBERTY),
            recipe_case("great_sphinx", SPHINX),
            recipe_case("el_castillo", CASTILLO),
            recipe_case("gateway_arch", ARCH),
            recipe_case("arc_de_triomphe", ARC),
            recipe_case("khufu", KHUFU),
            recipe_case("khafre", KHAFRE),
            recipe_case("menkaure", MENKAURE),
            recipe_case("randys_donuts", RANDYS),
            recipe_case("alcatraz", ALCATRAZ),
            recipe_case("alcatraz_far", FAR),
            recipe_case("alcatraz_far_thin", FAR),
            recipe_case("alcatraz_big", ALCATRAZ),
            recipe_case("world_trade_center", WTC),
            recipe_case("transamerica_pyramid", PYRAMID),
            recipe_case("coit_tower", COIT),
            recipe_case("coit_tower_bare", COIT_BARE),
            recipe_case("empire_state", EMPIRE),
            recipe_case("chrysler_building", CHRYSLER),
            recipe_case("big_ben", BEN),
            recipe_case("eiffel_tower", EIFFEL),
            recipe_case("la_city_hall", HALL),
        ];
        check_recipe::<Landmark>(
            &cases,
            &[
                (182, 0),
                (56, 0),
                (44, 0),
                (261, 0),
                (104, 0),
                (138, 0),
                (71, 0),
                (48, 0),
                (4, 0),
                (4, 0),
                (4, 0),
                (128, 0),
                (274, 1),
                (89, 0),
                (36, 0),
                (274, 0),
            ],
            CheckOpts {
                fit: Landmark::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The mesh of the bulldog café row in the `SIZE` box at seed 1 and a full budget.
    fn mesh() -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 1,
            budget: 2000,
        };
        build_row("landmark", toml_row(PARAMS), &site).unwrap()
    }

    #[test]
    fn the_bulldog_faces_plus_z() {
        let mesh = mesh();
        let head: Vec<f32> = mesh
            .triangles
            .iter()
            .map(|(corners, _)| {
                let centroid = [0, 1, 2]
                    .map(|axis| corners.iter().map(|corner| corner[axis]).sum::<f32>() / 3.0);
                (centroid[1], centroid[2])
            })
            .filter(|(y, _)| *y > 0.6 * SIZE[1])
            .map(|(_, z)| z)
            .collect();
        #[expect(clippy::cast_precision_loss, reason = "a few hundred triangles")]
        let mean = head.iter().sum::<f32>() / head.len() as f32;
        // The mesh is centred on `z = 0`: a head toward `+z` sits a quarter length ahead.
        assert!(
            mean >= 0.25 * SIZE[2],
            "head triangles average z {mean} in a {SIZE:?} box"
        );
    }

    #[test]
    fn the_bulldog_has_a_pipe_in_its_jaw() {
        let mesh = mesh();
        let face = SIZE[2] / 2.0;
        let found =
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| {
                    colours.iter().all(|colour| *colour == swatch::WOOD.0)
                        && corners.iter().any(|corner| {
                            (corner[2] - face).abs() <= 1e-3
                                && (0.55 * SIZE[1]..=0.80 * SIZE[1]).contains(&corner[1])
                        })
                });
        assert!(
            found,
            "no wood corner on the +z face in the jaw's height band"
        );
    }

    #[test]
    fn the_bulldog_has_an_arched_door_in_its_chest() {
        let mesh = mesh();
        let top = 0.4 * SIZE[1];
        let found =
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| {
                    colours.iter().all(|colour| *colour == swatch::GREEN.0)
                        && corners.iter().all(|corner| corner[1] < top)
                });
        assert!(found, "no green door triangle below 0.4 of the height");
    }

    /// The widest reach from the axis of the triangles' corners whose height is in `lo..hi` of `h`.
    fn reach(mesh: &stunt_core::world::OpenModelMesh, h: f32, lo: f32, hi: f32) -> f32 {
        mesh.triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .filter(|c| (lo * h..hi * h).contains(&c[1]))
            .map(|c| c[0].hypot(c[2]))
            .fold(0.0, f32::max)
    }

    #[test]
    fn devils_tower_tapers_and_stands_on_a_wider_skirt() {
        let site = Site {
            size: TOWER_SIZE,
            seed: 1,
            budget: 560,
        };
        let mesh = build_row("landmark", toml_row(TOWER), &site).unwrap();
        let h = TOWER_SIZE[1];
        let foot = reach(&mesh, h, 0.0, 0.05);
        let top = reach(&mesh, h, 0.95, 1.01);
        assert!(top < 0.7 * foot, "top {top} against foot {foot}");
        let waist = reach(&mesh, h, 0.45, 0.55);
        assert!(waist < 0.9 * foot, "waist {waist} against foot {foot}");
    }

    #[test]
    fn the_moai_nose_juts_from_the_middle_of_its_face() {
        let site = Site {
            size: MOAI_SIZE,
            seed: 1,
            budget: 440,
        };
        let mesh = build_row("landmark", toml_row(MOAI), &site).unwrap();
        let h = MOAI_SIZE[1];
        let tip = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .max_by(|a, b| a[2].total_cmp(&b[2]))
            .unwrap();
        assert!(
            (0.5 * h..0.7 * h).contains(&tip[1]),
            "front-most corner at height {} of {h}",
            tip[1]
        );
    }

    /// The mesh of `row` in a box of `size` at seed 1 and a full budget.
    fn mesh_of(row: &str, size: [f32; 3], budget: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size,
            seed: 1,
            budget,
        };
        build_row("landmark", toml_row(row), &site).unwrap()
    }

    /// The mesh of an Alcatraz row in the `ALCATRAZ_SIZE` box at seed 1 and `budget`.
    fn alcatraz(row: &str, budget: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: ALCATRAZ_SIZE,
            seed: 1,
            budget,
        };
        build_row("landmark", toml_row(row), &site).unwrap()
    }

    /// Every corner of `mesh`.
    fn corners(mesh: &stunt_core::world::OpenModelMesh) -> impl Iterator<Item = [f32; 3]> + '_ {
        mesh.triangles.iter().flat_map(|(t, _)| t.iter().copied())
    }

    #[test]
    fn liberty_faces_along_x_and_raises_the_torch_above_the_crown() {
        let mesh = mesh_of(LIBERTY, LIBERTY_SIZE, 2610);
        let [w, h, l] = LIBERTY_SIZE;
        let top = corners(&mesh).max_by(|a, b| a[1].total_cmp(&b[1])).unwrap();
        // Facing along `x`, her torch arm reaches out along `z`.
        assert!(
            top[2] > 0.15 * l && top[0].abs() < 0.1 * w,
            "torch tip {top:?} is not off the axis along z"
        );
        let crown = corners(&mesh)
            .filter(|c| c[2].abs() < 0.1 * l)
            .map(|c| c[1])
            .fold(0.0, f32::max);
        assert!(
            top[1] > crown + 0.08 * h,
            "torch {} over crown {crown}",
            top[1]
        );
    }

    #[test]
    fn liberty_stands_on_a_star_wider_than_her_pedestal() {
        let mesh = mesh_of(LIBERTY, LIBERTY_SIZE, 2610);
        let [w, h, _] = LIBERTY_SIZE;
        let reach = |lo: f32, hi: f32| {
            corners(&mesh)
                .filter(|c| (lo * h..hi * h).contains(&c[1]))
                .map(|c| c[0].abs())
                .fold(0.0, f32::max)
        };
        assert!(
            reach(0.0, 0.03) > 0.45 * w,
            "star reach {}",
            reach(0.0, 0.03)
        );
        assert!(
            reach(0.2, 0.3) < 0.36 * w,
            "pedestal reach {}",
            reach(0.2, 0.3)
        );
    }

    #[test]
    fn the_sphinx_faces_plus_z_with_forepaws_stretched_out() {
        let mesh = mesh_of(SPHINX, SPHINX_SIZE, 1040);
        let [_, h, l] = SPHINX_SIZE;
        let head: Vec<f32> = corners(&mesh)
            .filter(|c| c[1] > 0.8 * h)
            .map(|c| c[2])
            .collect();
        #[expect(clippy::cast_precision_loss, reason = "a few hundred corners")]
        let mean = head.iter().sum::<f32>() / head.len() as f32;
        assert!(mean > 0.02 * l, "head averages z {mean} of a {l} m box");
        let front = corners(&mesh).max_by(|a, b| a[2].total_cmp(&b[2])).unwrap();
        assert!(
            front[1] < 0.25 * h,
            "front-most corner at height {} of {h}",
            front[1]
        );
    }

    #[test]
    fn el_castillo_steps_in_nine_tiers_with_a_dark_temple_door() {
        let mesh = mesh_of(CASTILLO, CASTILLO_SIZE, 1380);
        let [w, h, _] = CASTILLO_SIZE;
        let reach = |lo: f32, hi: f32| {
            corners(&mesh)
                .filter(|c| (lo * h..hi * h).contains(&c[1]))
                .map(|c| c[0].abs())
                .fold(0.0, f32::max)
        };
        assert!(reach(0.0, 0.05) > 0.49 * w);
        assert!(
            reach(0.45, 0.5) < 0.36 * w,
            "mid reach {}",
            reach(0.45, 0.5)
        );
        assert!(
            reach(0.85, 0.95) < 0.2 * w,
            "temple reach {}",
            reach(0.85, 0.95)
        );
        let door = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .any(|((t, _), colours)| {
                colours.iter().all(|c| c.iter().all(|&v| v < 100))
                    && t.iter().all(|c| (0.8 * h..0.9 * h).contains(&c[1]))
            });
        assert!(door, "no dark doorway between 0.8 and 0.9 of the height");
    }

    #[test]
    fn the_arch_is_as_wide_as_it_is_tall_and_open_underneath() {
        let mesh = mesh_of(ARCH, ARCH_SIZE, 710);
        let [w, h, _] = ARCH_SIZE;
        let reach = |lo: f32, hi: f32| {
            corners(&mesh)
                .filter(|c| (lo * h..hi * h).contains(&c[1]))
                .map(|c| c[0].abs())
                .fold(0.0, f32::max)
        };
        assert!(
            reach(0.0, 0.05) > 0.45 * w,
            "foot reach {}",
            reach(0.0, 0.05)
        );
        // Between the legs, at mid height, nothing stands within a fifth of the axis.
        let middle = corners(&mesh).any(|c| c[0].abs() < 0.2 * w && c[1] < 0.5 * h);
        assert!(!middle, "something stands between the legs");
        let crown = corners(&mesh).map(|c| c[1]).fold(0.0, f32::max);
        assert!(crown > 0.97 * h, "crown at {crown} of {h}");
    }

    #[test]
    fn the_arc_de_triomphe_has_a_great_arch_through_z_and_lower_arches_through_x() {
        let mesh = mesh_of(ARC, ARC_SIZE, 480);
        let [w, h, l] = ARC_SIZE;
        // Down the axis through the middle of the box no corner stands low and near the axis in x.
        let blocked =
            corners(&mesh).any(|c| c[0].abs() < 0.1 * w && (0.02 * h..0.4 * h).contains(&c[1]));
        assert!(!blocked, "the great arch is blocked");
        // The lower arch runs through each pier along x, so its passage holds no corner.
        let plugged = corners(&mesh).any(|c| {
            (0.2 * w..0.45 * w).contains(&c[0].abs())
                && c[2].abs() < 0.15 * l
                && (0.03 * h..0.25 * h).contains(&c[1])
        });
        assert!(!plugged, "a lower arch is plugged");
    }

    #[test]
    fn the_giza_pyramids_differ_by_their_casing() {
        let h = KHUFU_SIZE[1];
        let by_colour = |row: &str| {
            let mesh = mesh_of(row, KHUFU_SIZE, 200);
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .map(|((t, _), colours)| {
                    let y = t.iter().map(|c| c[1]).sum::<f32>() / 3.0;
                    (y, colours[0])
                })
                .collect::<Vec<_>>()
        };
        let khufu = by_colour(KHUFU);
        let first = khufu[0].1;
        assert!(
            khufu.iter().all(|(_, c)| *c == first),
            "Khufu's is one stone"
        );
        let khafre = by_colour(KHAFRE);
        assert!(
            khafre.iter().any(|(y, c)| *y > 0.8 * h && *c != first),
            "Khafre keeps a smooth cap"
        );
        let menkaure = by_colour(MENKAURE);
        assert!(
            menkaure.iter().any(|(y, c)| *y < 0.15 * h && *c != first),
            "Menkaure keeps a dark foot"
        );
    }

    #[test]
    fn randys_donut_stands_on_the_roof() {
        let mesh = mesh_of(RANDYS, RANDYS_SIZE, 1280);
        let [w, h, l] = RANDYS_SIZE;
        // The donut's tan corners all lie above the building and span a ring in x.
        let wood = |mesh: &stunt_core::world::OpenModelMesh| {
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.iter().all(|c| *c == swatch::WOOD.0))
                .flat_map(|((t, _), _)| t.iter().copied())
                .collect::<Vec<_>>()
        };
        let ring = wood(&mesh);
        assert!(!ring.is_empty(), "no donut");
        assert!(ring.iter().all(|c| c[1] > 0.4 * h), "donut below the roof");
        let (lo, hi) = ring.iter().fold((f32::MAX, f32::MIN), |(lo, hi), c| {
            (lo.min(c[0]), hi.max(c[0]))
        });
        assert!(hi - lo > 0.35 * w, "donut {lo}..{hi} of {w}");
        let depth = ring.iter().map(|c| c[2].abs()).fold(0.0, f32::max);
        assert!(depth < 0.1 * l, "donut deep {depth} of {l}");
    }

    #[test]
    fn the_alcatraz_lighthouse_is_the_highest_point_at_the_south_end() {
        let mesh = alcatraz(ALCATRAZ, 2000);
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        // Centred on the box, the light stands at the `+z` end.
        assert!(
            top[2] > 0.1 * ALCATRAZ_SIZE[2],
            "highest point z {}",
            top[2]
        );
    }

    #[test]
    fn alcatraz_far_has_no_outbuildings() {
        let full = alcatraz(ALCATRAZ, 2000);
        let far = alcatraz(FAR, 2000);
        assert!(far.triangles.len() < full.triangles.len() / 2);
        let brown = |mesh: &stunt_core::world::OpenModelMesh| {
            mesh.corner_colours
                .iter()
                .any(|colours| colours.iter().all(|c| *c == swatch::ROOF_WOOD.0))
        };
        assert!(brown(&full), "the full island has no water tower");
        assert!(!brown(&far), "the far island draws the water tower");
    }

    /// The mesh of `row` in a box of `size` at seed 1 within `budget` triangles.
    fn built(row: &str, size: [f32; 3], budget: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size,
            seed: 1,
            budget,
        };
        build_row("landmark", toml_row(row), &site).unwrap()
    }

    /// The triangles' corners whose height is in `lo..hi` of `h`.
    fn corners_between(
        mesh: &stunt_core::world::OpenModelMesh,
        h: f32,
        lo: f32,
        hi: f32,
    ) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .flat_map(|(t, _)| t.iter().copied())
            .filter(|c| (lo * h..hi * h).contains(&c[1]))
            .collect()
    }

    #[test]
    fn the_wtc_antenna_is_on_one_tower() {
        let mesh = built(WTC, WTC_SIZE, 660);
        let top = corners_between(&mesh, WTC_SIZE[1], 0.92, 1.01);
        assert!(!top.is_empty(), "no antenna");
        assert!(
            top.iter().all(|c| c[0] > 0.0),
            "an antenna corner on the -x tower"
        );
        let wide = corners_between(&mesh, WTC_SIZE[1], 0.85, 0.87);
        assert!(
            wide.iter().any(|c| c[0] < -0.3 * WTC_SIZE[0])
                && wide.iter().any(|c| c[0] > 0.3 * WTC_SIZE[0])
        );
    }

    #[test]
    fn the_pyramid_has_wings_on_two_faces_and_a_spire_on_top() {
        let mesh = built(PYRAMID, PYRAMID_SIZE, 1440);
        let h = PYRAMID_SIZE[1];
        let band = corners_between(&mesh, h, 0.72, 0.74);
        let reach = |axis: usize| band.iter().map(|c| c[axis].abs()).fold(0.0, f32::max);
        assert!(
            reach(0) > 1.2 * reach(2),
            "wings: x reach {} z reach {}",
            reach(0),
            reach(2)
        );
        let tip = corners_between(&mesh, h, 0.97, 1.01);
        assert!(
            tip.iter().all(|c| c[0].abs() < 0.05 * PYRAMID_SIZE[0]),
            "the spire is off centre"
        );
    }

    #[test]
    fn coit_tower_is_a_column_on_a_wider_hill() {
        let mesh = built(COIT, COIT_SIZE, 1540);
        let h = COIT_SIZE[1];
        let reach = |lo: f32, hi: f32| {
            corners_between(&mesh, h, lo, hi)
                .iter()
                .map(|c| c[0].hypot(c[2]))
                .fold(0.0, f32::max)
        };
        assert!(
            reach(0.0, 0.05) > 2.5 * reach(0.75, 0.81),
            "the hill is not wider than the column"
        );
        assert!(
            reach(0.95, 1.01) < reach(0.75, 0.81),
            "the cupola is not narrower than the shaft"
        );
    }

    /// The farthest `c[axis]` from the axis among corners in the height band `lo..hi` of `size`.
    fn span(mesh: &stunt_core::world::OpenModelMesh, size: [f32; 3], lo: f32, hi: f32) -> f32 {
        corners_between(mesh, size[1], lo, hi)
            .iter()
            .map(|c| c[0].abs().max(c[2].abs()))
            .fold(0.0, f32::max)
    }

    #[test]
    fn the_stepped_towers_narrow_toward_their_crowns() {
        for (row, size, budget, low, high) in [
            (EMPIRE, EMPIRE_SIZE, 2000, 0.3, 0.9),
            (CHRYSLER, CHRYSLER_SIZE, 2000, 0.3, 0.9),
            (HALL, HALL_SIZE, 2000, 0.3, 0.9),
            (BEN, BEN_SIZE, 2000, 0.3, 0.95),
        ] {
            let mesh = built(row, size, budget);
            let (foot, head) = (span(&mesh, size, 0.0, 0.05), span(&mesh, size, high, 1.01));
            assert!(foot > 1.8 * head, "{row}: foot {foot} head {head}");
            assert!(
                span(&mesh, size, low, low + 0.05) < foot,
                "{row}: the shaft is as wide as the foot"
            );
        }
    }

    #[test]
    fn the_eiffel_tower_stands_on_four_splayed_legs() {
        let mesh = built(EIFFEL, EIFFEL_SIZE, 1160);
        let (foot, mid) = (
            span(&mesh, EIFFEL_SIZE, 0.0, 0.05),
            span(&mesh, EIFFEL_SIZE, 0.5, 0.6),
        );
        assert!(foot > 4.0 * mid, "foot {foot} mid {mid}");
        let centre = corners_between(&mesh, EIFFEL_SIZE[1], 0.0, 0.03)
            .iter()
            .any(|c| c[0].abs() < 0.2 * EIFFEL_SIZE[0] && c[2].abs() < 0.2 * EIFFEL_SIZE[2]);
        assert!(!centre, "the ground between the legs is open");
    }

    #[test]
    fn the_bare_coit_tower_has_no_hill() {
        let mesh = built(COIT_BARE, [7.32, 27.8, 7.32], 1200);
        let foot = span(&mesh, [7.32, 27.8, 7.32], 0.0, 0.05);
        let shaft = span(&mesh, [7.32, 27.8, 7.32], 0.75, 0.81);
        assert!(
            foot > 1.15 * shaft && foot < 1.7 * shaft,
            "foot {foot} shaft {shaft}"
        );
    }
}
