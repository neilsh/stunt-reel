//! Landmarks (#2802): one kind per real place.
//!
//! Each kind builds in the box's own orientation from closed solids placed by shares of the box.

mod civic;
mod complexes;
mod figures;
mod halls;
mod islands;
mod skyline;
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
    /// Alcatraz, the island prison in San Francisco Bay: a long steep-cliffed rock carrying the
    /// cell house along its crest, the lighthouse on the south summit and the dock and outbuildings.
    Alcatraz,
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
    /// The United Nations Secretariat, New York (completed 1952): a 154 m, 39-storey slab whose
    /// broad east and west faces are a blue-green glass curtain wall and whose narrow ends are
    /// blank white Vermont marble, with dark louvred grille bands at the mechanical floors and a
    /// rooftop penthouse.
    UnSecretariat,
    /// The United Nations General Assembly building, New York (1952, Wallace Harrison and Max
    /// Abramovitz): a long low white-marble hall on a trapezoid plan wide at its glass entrance
    /// front and narrowing toward the rear, its long walls curving in, under a flat roof carrying
    /// one shallow dome over the Assembly Hall, on the plaza by the East River.
    UnGeneralAssembly,
    /// The Sydney Opera House, Bennelong Point (opened 1973, Jørn Utzon): two main halls side by
    /// side, each a nest of tall white tiled shells (the highest about 67 m) leaning toward the
    /// harbour front with a smaller set of shells facing back, glass walls closing their open
    /// mouths, and a smaller third group of shells at the front beside them, all on a broad
    /// granite podium with a wide flight of steps.
    SydneyOperaHouse,
    /// The Pentagon, Arlington, Virginia (completed 1943, George Bergstrom): the world's largest
    /// low-rise office building, five concentric pentagonal rings (A to E) of five storeys with
    /// light courts between them, joined by ten radial corridors, round a pentagonal courtyard
    /// with a small central plaza; Indiana limestone walls under flat slate-grey roofs.
    Pentagon,
    /// The Taj Mahal, Agra (1632-1653, built for Shah Jahan): a white marble mausoleum on a
    /// square plinth, its square body with chamfered corners carrying a bulbous central dome on
    /// a drum between four small domed chhatris, a tall pointed arch (iwan) in the middle of
    /// each face, and a slender minaret at each plinth corner; the red sandstone mosque and its
    /// twin, the jawab, flank the platform.
    TajMahal,
    /// Tower Bridge, London (opened 1894, Horace Jones and John Wolfe Barry): two Gothic
    /// Revival towers about 65 m high, clad in granite and Portland stone with a turret at each
    /// corner and a steep slate roof, joined at the top by high-level walkways, the bascule
    /// roadway passing between them and a suspension side span running out from each tower to
    /// the shore; the ironwork is painted blue and white.
    TowerBridge,
    /// Union Station, Los Angeles (opened 1939, John and Donald Parkinson): the last of the
    /// great American railway terminals, in Mission Revival and Streamline Moderne with
    /// Spanish Colonial touches: long low halls of cream stucco under red clay-tile roofs, a
    /// tall clock tower at one end, a taller waiting room in the middle and an arcaded
    /// loggia of round arches along the patio front.
    UnionStation,
    /// The White House, Washington (built 1792-1800, James Hoban): a two-storey sandstone
    /// mansion painted white on a raised basement, its long front of tall windows under a
    /// balustraded roof, the north portico of six Ionic columns under a triangular pediment,
    /// the curved south portico, and the lower East and West Wings, on lawns.
    WhiteHouse,
    /// The Los Angeles Memorial Coliseum (opened 1923, John and Donald Parkinson; the Olympic
    /// stadium of 1932 and 1984): a huge elliptical bowl of tiered concrete seating sunk into
    /// the ground round an oval running track and grass field, its outer wall of arched bays,
    /// and at the east end the peristyle, a colonnade of round arches carrying the Olympic
    /// torch.
    LaColiseum,
    /// The Parthenon, Athens (447-432 BC, Iktinos and Kallikrates): a Doric temple of Pentelic
    /// marble on a three-step base, a peristyle of 8 columns across each end and 17 along
    /// each side round the inner cella, under a low-pitched gabled roof with a triangular
    /// pediment at each end.
    Parthenon,
}

/// A feature some landmark kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Alcatraz seen from afar: the rock, the cell house and the lighthouse only.
    Far,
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
            Kind::UnSecretariat => halls::un_secretariat(bounds, &mut budget, m),
            Kind::UnGeneralAssembly => halls::un_general_assembly(bounds, &mut budget, m),
            Kind::SydneyOperaHouse => halls::sydney_opera_house(bounds, &mut budget, m),
            Kind::Pentagon => complexes::pentagon(bounds, &mut budget, m),
            Kind::TajMahal => complexes::taj_mahal(bounds, &mut budget, m),
            Kind::TowerBridge => complexes::tower_bridge(bounds, &mut budget, m),
            Kind::UnionStation => civic::union_station(bounds, &mut budget, m),
            Kind::WhiteHouse => civic::white_house(bounds, &mut budget, m),
            Kind::LaColiseum => civic::la_coliseum(bounds, &mut budget, m),
            Kind::Parthenon => civic::parthenon(bounds, &mut budget, m),
            Kind::Alcatraz => {
                islands::alcatraz(bounds, p.features.contains(&Feature::Far), &mut budget, m);
            }
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Far) && p.kind != Kind::Alcatraz {
            return Err(RecipeError::invalid("far is only for Alcatraz"));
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
    const SECRETARIAT: &str = r#"{ kind = "un_secretariat" }"#;
    const SECRETARIAT_SIZE: [f32; 3] = [32.0, 48.4, 8.0];
    const ASSEMBLY: &str = r#"{ kind = "un_general_assembly" }"#;
    const ASSEMBLY_SIZE: [f32; 3] = [32.0, 7.5, 16.0];
    const OPERA: &str = r#"{ kind = "sydney_opera_house" }"#;
    const OPERA_SIZE: [f32; 3] = [14.64, 9.77, 14.64];
    const PENTAGON: &str = r#"{ kind = "pentagon" }"#;
    const PENTAGON_SIZE: [f32; 3] = [48.0, 4.0, 48.0];
    const TAJ: &str = r#"{ kind = "taj_mahal" }"#;
    const TAJ_SIZE: [f32; 3] = [14.64, 10.7, 8.78];
    const TOWER_BRIDGE: &str = r#"{ kind = "tower_bridge" }"#;
    const TOWER_BRIDGE_SIZE: [f32; 3] = [3.0, 8.0, 18.0];
    const UNION_STATION: &str = r#"{ kind = "union_station" }"#;
    const UNION_STATION_SIZE: [f32; 3] = [39.06, 14.65, 13.42];
    const WHITE_HOUSE: &str = r#"{ kind = "white_house" }"#;
    const WHITE_HOUSE_SIZE: [f32; 3] = [1.84, 0.98, 0.86];
    const LA_COLISEUM: &str = r#"{ kind = "la_coliseum" }"#;
    const LA_COLISEUM_SIZE: [f32; 3] = [82.04, 21.48, 156.24];
    const PARTHENON: &str = r#"{ kind = "parthenon" }"#;
    const PARTHENON_SIZE: [f32; 3] = [4.88, 3.9, 4.88];
    const SIZE: [f32; 3] = [3.9, 4.88, 7.81];
    const TOWER_SIZE: [f32; 3] = [96.7, 93.8, 85.9];
    const MOAI_SIZE: [f32; 3] = [0.22, 1.22, 0.44];

    #[test]
    fn landmark_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("bulldog_cafe", PARAMS),
            recipe_case("devils_tower", TOWER),
            recipe_case("moai", MOAI),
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
            recipe_case("un_secretariat", SECRETARIAT),
            recipe_case("un_general_assembly", ASSEMBLY),
            recipe_case("sydney_opera_house", OPERA),
            recipe_case("pentagon", PENTAGON),
            recipe_case("taj_mahal", TAJ),
            recipe_case("tower_bridge", TOWER_BRIDGE),
            recipe_case("union_station", UNION_STATION),
            recipe_case("white_house", WHITE_HOUSE),
            recipe_case("la_coliseum", LA_COLISEUM),
            recipe_case("parthenon", PARTHENON),
        ];
        check_recipe::<Landmark>(
            &cases,
            &[
                (182, 0),
                (56, 0),
                (44, 0),
                (274, 1),
                (89, 0),
                (36, 0),
                (274, 0),
                (54, 2),
                (41, 2),
                (146, 0),
                (32, 0),
                (53, 0),
                (101, 0),
                (267, 0),
                (168, 0),
                (156, 0),
                (195, 0),
                (130, 0),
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

    /// The mesh of an Alcatraz row in the `ALCATRAZ_SIZE` box at seed 1 and `budget`.
    fn alcatraz(row: &str, budget: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: ALCATRAZ_SIZE,
            seed: 1,
            budget,
        };
        build_row("landmark", toml_row(row), &site).unwrap()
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

    #[test]
    fn the_secretariat_has_glass_broad_faces_and_stone_ends() {
        let mesh = built(SECRETARIAT, SECRETARIAT_SIZE, 540);
        let half_w = 0.5 * SECRETARIAT_SIZE[0];
        let depth = SECRETARIAT_SIZE[2];
        let marble = swatch::WHITE.0;
        let glass = [Colour::hex(0x5f_9e_a0).0, Colour::hex(0x3c_6c_70).0];
        let stone_end =
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| {
                    colours.iter().all(|colour| *colour == marble)
                        && corners.iter().all(|c| c[0].abs() >= 0.995 * half_w)
                });
        assert!(stone_end, "no blank marble end face");
        let glass_at_end =
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| {
                    colours.iter().any(|colour| glass.contains(colour))
                        && corners.iter().all(|c| c[0].abs() >= 0.99 * half_w)
                });
        assert!(!glass_at_end, "glass reaches an end face");
        let broad_glass =
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| {
                    colours.iter().all(|colour| *colour == glass[0])
                        && corners.iter().all(|c| c[2].abs() >= 0.45 * depth)
                });
        assert!(broad_glass, "no recessed glass on a broad face");
    }

    #[test]
    fn the_assembly_narrows_from_its_front_and_carries_one_dome() {
        let mesh = built(ASSEMBLY, ASSEMBLY_SIZE, 1460);
        let [w, h, d] = ASSEMBLY_SIZE;
        // Above the plaza top, so the plaza slab itself does not widen both ends.
        let band = corners_between(&mesh, h, 0.1, 0.5);
        let extent = |front: bool| {
            let mut zs = band
                .iter()
                .filter(|c| {
                    if front {
                        c[0] < -0.4 * w
                    } else {
                        c[0] > 0.4 * w
                    }
                })
                .map(|c| c[2]);
            let lo = zs.next().unwrap_or(0.0);
            let hi = zs.fold(lo, f32::max);
            let lo = band
                .iter()
                .filter(|c| {
                    if front {
                        c[0] < -0.4 * w
                    } else {
                        c[0] > 0.4 * w
                    }
                })
                .map(|c| c[2])
                .fold(hi, f32::min);
            hi - lo
        };
        assert!(
            extent(true) > extent(false),
            "front extent {} rear extent {}",
            extent(true),
            extent(false)
        );
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        assert!(
            top[0].abs() < 0.35 * w && top[2].abs() < 0.15 * d && top[0] < 0.0,
            "highest corner {top:?} is not the front-side dome"
        );
    }

    #[test]
    fn the_opera_shells_rise_in_the_rear_and_fall_toward_the_front() {
        let mesh = built(OPERA, OPERA_SIZE, 320);
        let [_, h, d] = OPERA_SIZE;
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        assert!(
            top[2] < 0.0,
            "highest corner {top:?} is not in the rear half"
        );
        let high = corners_between(&mesh, h, 0.8, 1.01);
        assert!(!high.is_empty(), "no corner above 0.8 of the height");
        assert!(
            high.iter().all(|c| c[2] < -0.15 * d),
            "a high corner stands toward the front: {high:?}"
        );
    }

    #[test]
    fn the_pentagon_has_five_rings_and_an_open_courtyard() {
        let mesh = built(PENTAGON, PENTAGON_SIZE, 530);
        let [w, h, _] = PENTAGON_SIZE;
        // The pentagon centroid in world `x` (its `z` is centred).
        let centre_x = (0.4472 - 0.5) * w;
        let radius = |c: &[f32; 3]| (c[0] - centre_x).hypot(c[2]);
        let high: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter().copied())
            .filter(|c| c[1] > 0.5 * h)
            .collect();
        let farthest = high.iter().map(&radius).fold(0.0, f32::max);
        let nearest = high.iter().map(&radius).fold(f32::MAX, f32::min);
        assert!(
            nearest >= 0.28 * farthest,
            "nearest high corner {nearest} against farthest {farthest}: no open courtyard"
        );
        let limestone = Colour::hex(0xb8_ac_94);
        let wall_colours = [limestone.0, limestone.darker(0.14).0];
        let mut radii: Vec<f32> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .flat_map(|((t, _), colours)| {
                t.iter()
                    .zip(colours.iter())
                    .filter(|(c, colour)| c[1] > 0.5 * h && wall_colours.contains(colour))
                    .map(|(c, _)| radius(c))
                    .collect::<Vec<f32>>()
            })
            .collect();
        radii.sort_by(f32::total_cmp);
        let tolerance = 0.015 * farthest;
        // A new cluster starts past a gap over the tolerance.
        let mut clusters = 0u32;
        let mut previous: Option<f32> = None;
        for &r in &radii {
            if previous.is_none_or(|p| r - p > tolerance) {
                clusters += 1;
            }
            previous = Some(r);
        }
        assert!(
            clusters >= 8,
            "limestone wall radii fall into {clusters} clusters, not five rings"
        );
    }

    #[test]
    fn the_taj_mahal_has_a_dome_four_minarets_and_flanking_halls() {
        let mesh = built(TAJ, TAJ_SIZE, 1010);
        let [w, h, d] = TAJ_SIZE;
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        assert!(
            top[0].abs() < 0.05 * w && top[2].abs() < 0.05 * d,
            "highest corner {top:?} is not the central dome"
        );
        // A minaret shaft spans the height band at 0.4H in each plinth-corner quadrant.
        for sx in [-1.0f32, 1.0] {
            for sz in [-1.0f32, 1.0] {
                let found = mesh.triangles.iter().any(|(t, _)| {
                    let spans = t.iter().map(|c| c[1]).fold(f32::MAX, f32::min) < 0.4 * h
                        && t.iter().map(|c| c[1]).fold(0.0, f32::max) > 0.4 * h;
                    spans
                        && t.iter()
                            .any(|c| sx * c[0] > 0.27 * w && sz * c[2] > 0.4 * d && c[1] > 0.35 * h)
                });
                assert!(found, "no minaret in quadrant ({sx}, {sz}) at 0.4H");
            }
        }
        let sandstone = Colour::hex(0xa0_50_3c).0;
        for sx in [-1.0f32, 1.0] {
            let hall = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((t, _), colours)| {
                    colours.iter().all(|colour| *colour == sandstone)
                        && t.iter().any(|c| sx * c[0] > 0.45 * w)
                });
            assert!(
                hall,
                "no sandstone flanking hall on side {sx} at the platform ends"
            );
        }
    }

    #[test]
    fn tower_bridge_has_two_towers_with_the_road_between_them() {
        let mesh = built(TOWER_BRIDGE, TOWER_BRIDGE_SIZE, 2000);
        let [w, h, l] = TOWER_BRIDGE_SIZE;
        let high = corners_between(&mesh, h, 0.8, 1.01);
        assert!(!high.is_empty(), "no corner above 0.8 of the height");
        assert!(
            high.iter().all(|c| c[2].abs() >= 0.15 * l),
            "a high corner between the towers: {high:?}"
        );
        let stone = Colour::hex(0xa4_9c_8c).0;
        let leg = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .any(|((t, _), colours)| {
                colours.iter().all(|colour| *colour == stone)
                    && t.iter().all(|c| c[1] < 0.45 * h && c[0].abs() < 0.2 * w)
            });
        assert!(
            !leg,
            "a stone leg triangle crosses the roadway below the walkways"
        );
        let iron_blue = Colour::hex(0x4a_72_b0).0;
        let walkway = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .any(|((t, _), colours)| {
                colours.contains(&iron_blue)
                    && t.iter()
                        .any(|c| c[2].abs() < 0.2 * l && (0.55 * h..0.75 * h).contains(&c[1]))
            });
        assert!(
            walkway,
            "no blue girder corner between the towers at walkway height"
        );
    }

    /// The top corners of the triangles spanning height share `share` of `h`: for a column,
    /// its head ring, which sits clear of the neighbouring columns.
    fn spanning_tops(mesh: &stunt_core::world::OpenModelMesh, h: f32, share: f32) -> Vec<[f32; 3]> {
        let y = share * h;
        mesh.triangles
            .iter()
            .flat_map(|(t, _)| {
                let lo = t.iter().map(|c| c[1]).fold(f32::MAX, f32::min);
                let hi = t.iter().map(|c| c[1]).fold(f32::MIN, f32::max);
                if lo < y && hi > y {
                    t.iter().copied().filter(|c| c[1] > y).collect::<Vec<_>>()
                } else {
                    Vec::new()
                }
            })
            .collect()
    }

    /// The top corners of the triangles spanning height share `share` of `h` whose centroid
    /// lies beyond `threshold` on `axis`: whole columns past a line, not a slice of them.
    fn spanning_tops_beyond(
        mesh: &stunt_core::world::OpenModelMesh,
        h: f32,
        share: f32,
        axis: usize,
        threshold: f32,
    ) -> Vec<[f32; 3]> {
        let y = share * h;
        mesh.triangles
            .iter()
            .flat_map(|(t, _)| {
                let lo = t.iter().map(|c| c[1]).fold(f32::MAX, f32::min);
                let hi = t.iter().map(|c| c[1]).fold(f32::MIN, f32::max);
                let centroid = t.iter().map(|c| c[axis]).sum::<f32>() / 3.0;
                if lo < y && hi > y && centroid > threshold {
                    t.iter().copied().filter(|c| c[1] > y).collect::<Vec<_>>()
                } else {
                    Vec::new()
                }
            })
            .collect()
    }

    /// How many clusters the sorted `values` fall into, a new one starting past a gap over
    /// `tolerance` from the previous value.
    fn clusters(values: &mut [f32], tolerance: f32) -> usize {
        values.sort_by(f32::total_cmp);
        let mut count = 0usize;
        let mut previous: Option<f32> = None;
        for &value in values.iter() {
            if previous.is_none_or(|p| value - p > tolerance) {
                count += 1;
            }
            previous = Some(value);
        }
        count
    }

    #[test]
    fn the_clock_tower_is_the_tallest_and_stands_at_the_plus_x_end() {
        let mesh = built(UNION_STATION, UNION_STATION_SIZE, 1680);
        let [w, h, _] = UNION_STATION_SIZE;
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        assert!(
            top[0] > 0.3 * w,
            "highest corner {top:?} is not toward the +x end"
        );
        let waiting_room = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .any(|c| c[1] > 0.5 * h && c[0] < 0.0);
        assert!(
            waiting_room,
            "no corner above 0.5H toward -x for the waiting room's roof"
        );
    }

    #[test]
    fn the_white_house_has_six_columns_under_a_pediment_on_the_front() {
        let mesh = built(WHITE_HOUSE, WHITE_HOUSE_SIZE, 1560);
        let [w, h, d] = WHITE_HOUSE_SIZE;
        // The mesh is centred on its box, so the portico columns at share 0.80 sit at
        // 0.30 * D; 0.25 * D keeps them and leaves the main block's front wall behind.
        let mut xs: Vec<f32> = spanning_tops(&mesh, h, 0.3)
            .iter()
            .filter(|c| c[2] > 0.25 * d)
            .map(|c| c[0])
            .collect();
        assert_eq!(
            clusters(&mut xs, 0.02 * w),
            6,
            "front column x values fall into wrong clusters: {xs:?}"
        );
        let pediment = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .any(|c| c[1] > 0.6 * h && c[2] > 0.1 * d);
        assert!(pediment, "no pediment corner above 0.6H on the front");
    }

    #[test]
    fn the_coliseum_is_an_open_bowl_with_the_peristyle_at_one_end() {
        let mesh = built(LA_COLISEUM, LA_COLISEUM_SIZE, 1950);
        let [w, h, l] = LA_COLISEUM_SIZE;
        let radius =
            |c: &[f32; 3]| ((c[0] / (0.5 * w)).powi(2) + (c[2] / (0.5 * l)).powi(2)).sqrt();
        let inner = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .any(|c| c[1] > 0.3 * h && radius(c) < 0.30);
        assert!(!inner, "a corner above 0.3H stands over the open field");
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        assert!(
            top[2] < -0.4 * l,
            "highest corner {top:?} is not at the peristyle end"
        );
    }

    #[test]
    fn the_parthenon_has_eight_columns_across_each_end_and_seventeen_along_each_side() {
        let mesh = built(PARTHENON, PARTHENON_SIZE, 1300);
        let [w, h, d] = PARTHENON_SIZE;
        let mut xs: Vec<f32> = spanning_tops_beyond(&mesh, h, 0.4, 2, 0.4 * d)
            .iter()
            .map(|c| c[0])
            .collect();
        assert_eq!(
            clusters(&mut xs, 0.02 * w),
            8,
            "end column x values fall into wrong clusters: {xs:?}"
        );
        let mut zs: Vec<f32> = spanning_tops_beyond(&mesh, h, 0.4, 0, 0.4 * w)
            .iter()
            .map(|c| c[2])
            .collect();
        assert_eq!(
            clusters(&mut zs, 0.01 * d),
            17,
            "side column z values fall into wrong clusters: {zs:?}"
        );
    }
}
