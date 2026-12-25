//! Landmarks (#2802): one kind per real place, or per kind of landmark structure (#3466).
//!
//! Each kind builds in the box's own orientation from closed solids placed by shares of the box.

mod bandstand;
mod civic;
mod complexes;
mod farstands;
mod figures;
mod gate;
mod halls;
mod islands;
mod monuments;
mod observatory;
mod skyline;
mod stadiums;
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
    /// A mourning angel of our own design, in the classic cemetery pose: a white stone figure
    /// with its face in its hands and wings spread behind, on a plinth and a small lawn.
    MourningAngel,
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
    /// The United Nations Secretariat, New York (completed 1950): a 154 m, 39-storey slab whose
    /// broad east and west faces are a blue-green glass curtain wall and whose narrow ends are
    /// blank white Vermont marble, with dark louvred grille bands at the mechanical floors and a
    /// rooftop penthouse.
    UnSecretariat,
    /// The United Nations General Assembly building, New York (1952, Wallace Harrison and Max
    /// Abramovitz): a long low white-marble hall on a trapezoid plan wide at its glass entrance
    /// front and narrowing toward the rear, its long walls curving in, under a flat roof carrying
    /// one shallow dome over the Assembly Hall, on the plaza by the East River.
    UnGeneralAssembly,
    /// The United Nations headquarters as one lot (#3060): the Secretariat slab, the General
    /// Assembly hall and a low banded block joined to the slab.
    UnHeadquarters,
    /// The Sydney Opera House, Bennelong Point (opened 1973, Jørn Utzon): two main halls side by
    /// side, each a nest of tall white tiled shells (the highest about 67 m) leaning toward the
    /// harbour front with a smaller set of shells facing back, glass walls closing their open
    /// mouths, and a smaller third group of shells at the front beside them, all on a broad
    /// granite podium with a wide flight of steps.
    SydneyOperaHouse,
    /// The Pentagon, Arlington, Virginia (completed 1943, George Bergstrom): one of the world's
    /// largest office buildings, five concentric pentagonal rings (A to E) of five storeys with
    /// light courts between them, joined by radial corridors, round a pentagonal courtyard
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
    /// balustraded roof, the north portico of four Ionic columns across under a triangular pediment,
    /// the curved south portico, and the lower East and West Wings, on lawns.
    WhiteHouse,
    /// The Los Angeles Memorial Coliseum (opened 1923, John and Donald Parkinson; the Olympic
    /// stadium of 1932 and 1984): a huge elliptical bowl of tiered concrete seating sunk into
    /// the ground round an oval running track and grass field, its outer wall, and at the
    /// east end the peristyle, a colonnade of round arches carrying the Olympic
    /// torch.
    LaColiseum,
    /// The Parthenon, Athens (447-432 BC, Iktinos and Kallikrates): a Doric temple of Pentelic
    /// marble on a three-step base, a peristyle of 8 columns across each end and 17 along
    /// each side round the inner cella, under a low-pitched gabled roof with a triangular
    /// pediment at each end.
    Parthenon,
    /// Dodger Stadium, Chavez Ravine, Los Angeles (opened 1962, Emil Praeger): tiered decks
    /// curving round home plate and out along both foul lines, an elevator tower behind home,
    /// and outfield pavilions in left and right field under wavy roofs, each with a
    /// hexagonal scoreboard above; the seats in the 1962 colours of yellow, light orange,
    /// turquoise and sky blue.
    /// Which level takes which colour, and the dimensions fitted to the box, are our choice.
    DodgerStadium,
    /// The Rose Bowl, Pasadena (opened 1922, Myron Hunt): built as a horseshoe open at the south
    /// end, closed into one continuous bowl by the south stands in 1928, its field running nearly
    /// north-south, the press box (the Terry Donahue Pavilion) over the west sideline, the main
    /// entrance at the south end and red seat backs.
    /// The field runs along `z`, south toward `+z`, and the entrance sign is left blank.
    RoseBowl,
    /// An octagonal bandstand of our own: a stepped deck with front steps, slim posts, a railing
    /// and a flared octagonal roof with a finial.
    Bandstand,
    /// An open gateway of our own under two tiers of hipped roofs with upturned eaves, with no
    /// lettering.
    PagodaGate,
    /// An observatory: a round drum under a smooth dome with an open slit, a telescope showing.
    Observatory,
    /// A tall round tower under a smooth dome with an open slit, the observatory's sibling.
    DomeTower,
    /// Four small ball plinths at the corners of the box, seen from afar in place of the
    /// monuments they stand for.
    FourLegs,
    /// A bare octagonal roof, seen from afar in place of a hut.
    HipRoof,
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
    const FIT: FitMode = FitMode::Exact;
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
            Kind::MourningAngel => monuments::mourning_angel(bounds, &mut budget, m),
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
            Kind::UnSecretariat => halls::un_secretariat(bounds, &mut budget, m),
            Kind::UnGeneralAssembly => halls::un_general_assembly(bounds, &mut budget, m),
            Kind::UnHeadquarters => halls::un_headquarters(bounds, &mut budget, m),
            Kind::SydneyOperaHouse => halls::sydney_opera_house(bounds, &mut budget, m),
            Kind::Pentagon => complexes::pentagon(bounds, &mut budget, m),
            Kind::TajMahal => complexes::taj_mahal(bounds, &mut budget, m),
            Kind::TowerBridge => complexes::tower_bridge(bounds, &mut budget, m),
            Kind::UnionStation => civic::union_station(bounds, &mut budget, m),
            Kind::WhiteHouse => civic::white_house(bounds, &mut budget, m),
            Kind::LaColiseum => civic::la_coliseum(bounds, &mut budget, m),
            Kind::Parthenon => civic::parthenon(bounds, &mut budget, m),
            Kind::DodgerStadium => stadiums::dodger_stadium(bounds, &mut budget, m),
            Kind::RoseBowl => stadiums::rose_bowl(bounds, &mut budget, m),
            Kind::Bandstand => bandstand::bandstand(bounds, &mut budget, m),
            Kind::PagodaGate => gate::pagoda_gate(bounds, &mut budget, m),
            Kind::Observatory => observatory::observatory(bounds, &mut budget, m),
            Kind::DomeTower => observatory::dome_tower(bounds, &mut budget, m),
            Kind::FourLegs => farstands::four_legs(bounds, &mut budget, m),
            Kind::HipRoof => farstands::hip_roof(bounds, &mut budget, m),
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
    let piece = b.part(lo, hi)?;
    piece.has_volume().then_some(piece)
}

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay for it.
pub(super) fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) -> bool {
    m.try_add_solid(budget, solid, colour, Look::Flat)
}

/// Adds a closed box over the shares `lo` to `hi` of `b` when `budget` can pay for it.
pub(super) fn add_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) -> bool {
    part(b, lo, hi).is_some_and(|piece| add(m, budget, Solid::box_(piece), colour))
}

/// Adds the polygon `points` (`[x, z]` shares of `b`), scaled about its own centre by
/// `scale[0]` at the share `y[0]` of the height and by `scale[1]` at `y[1]`, as a closed solid
/// when `budget` can pay.
pub(super) fn add_outline_tier(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    points: &[[f32; 2]],
    y: [f32; 2],
    scale: [f32; 2],
    colour: Colour,
) -> bool {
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
        return add(m, budget, tapered, colour);
    }
    false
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

/// The closed loop of 24 world points round the share centre of `b` with half extents
/// `half` (`x`, `z` shares) at height share `y`, first point repeated.
pub(super) fn loop_at(b: Box3, half: [f32; 2], y: f32) -> Vec<[f32; 3]> {
    let n = 24;
    (0..=n)
        .map(|k| {
            #[expect(clippy::cast_precision_loss, reason = "a few dozen loop points")]
            let a = TAU * k as f32 / n as f32;
            b.point_at([0.5 + half[0] * a.cos(), y, 0.5 + half[1] * a.sin()])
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
    use crate::budget;
    use crate::colour::LIGHTHOUSE_SHAFT_GLOW;
    use crate::testing::{
        CheckOpts, RecipeCase, RowSite, check_recipe, check_rows, materials_in, recipe_case,
        row_mesh, toml_row,
    };
    use stunt_core::contracts::EmissiveMaterial;

    const PARAMS: &str = r#"{ kind = "bulldog_cafe" }"#;
    const TOWER: &str = r#"{ kind = "devils_tower" }"#;
    const MOAI: &str = r#"{ kind = "moai" }"#;
    const MOURNING_ANGEL: &str = r#"{ kind = "mourning_angel" }"#;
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
    const SECRETARIAT: &str = r#"{ kind = "un_secretariat" }"#;
    const SECRETARIAT_SIZE: [f32; 3] = [32.0, 48.4, 8.0];
    const HQ: &str = r#"{ kind = "un_headquarters" }"#;
    const HQ_SIZE: [f32; 3] = [64.0, 50.0, 44.0];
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
    const DODGER: &str = r#"{ kind = "dodger_stadium" }"#;
    const DODGER_SIZE: [f32; 3] = [59.82, 12.08, 46.44];
    const ROSE_BOWL: &str = r#"{ kind = "rose_bowl" }"#;
    const ROSE_BOWL_SIZE: [f32; 3] = [156.25, 39.06, 148.44];
    const BANDSTAND: &str = r#"{ kind = "bandstand" }"#;
    const GATE: &str = r#"{ kind = "pagoda_gate" }"#;
    const OBSERVATORY: &str = r#"{ kind = "observatory" }"#;
    const DOME_TOWER: &str = r#"{ kind = "dome_tower" }"#;
    const FOUR_LEGS: &str = r#"{ kind = "four_legs" }"#;
    const HIP_ROOF: &str = r#"{ kind = "hip_roof" }"#;
    const SIZE: [f32; 3] = [3.9, 4.88, 7.81];
    const TOWER_SIZE: [f32; 3] = [96.7, 93.8, 85.9];
    const MOAI_SIZE: [f32; 3] = [0.22, 1.22, 0.44];

    #[test]
    fn landmark_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("moai", MOAI),
            recipe_case("mourning_angel", MOURNING_ANGEL),
            recipe_case("great_sphinx", SPHINX),
            recipe_case("el_castillo", CASTILLO),
            recipe_case("gateway_arch", ARCH),
            recipe_case("arc_de_triomphe", ARC),
            recipe_case("randys_donuts", RANDYS),
            recipe_case("world_trade_center", WTC),
            recipe_case("empire_state", EMPIRE),
            recipe_case("la_city_hall", HALL),
            recipe_case("un_secretariat", SECRETARIAT),
            recipe_case("sydney_opera_house", OPERA),
            recipe_case("pentagon", PENTAGON),
            recipe_case("tower_bridge", TOWER_BRIDGE),
            recipe_case("union_station", UNION_STATION),
            recipe_case("white_house", WHITE_HOUSE),
            recipe_case("parthenon", PARTHENON),
            recipe_case("bandstand", BANDSTAND),
            recipe_case("pagoda_gate", GATE),
            recipe_case("observatory", OBSERVATORY),
            recipe_case("dome_tower", DOME_TOWER),
            recipe_case("four_legs", FOUR_LEGS),
            recipe_case("hip_roof", HIP_ROOF),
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
                (330, 0),
                (155, 0),
                (172, 0),
                (225, 0),
                (58, 0),
                (14, 0),
                (450, 0),
                (38, 1),
                (7, 1),
                (79, 0),
                (260, 0),
                (242, 0),
                (20, 8),
                (6, 4),
            ],
            CheckOpts {
                fit: Landmark::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );

        // These reach a side of their box only at its true proportions, so each is checked in its
        // own rows' boxes at their budgets.
        let at = |size: [f32; 3], tris: u32, placed: u32| (size, (tris, placed));
        let sized: &[(RecipeCase<'_, Params>, &[RowSite])] = &[
            (
                recipe_case("dodger_stadium", DODGER),
                &[at(DODGER_SIZE, 330, 0)],
            ),
            (
                recipe_case("bulldog_cafe", PARAMS),
                &[at([3.9, 4.88, 7.81], 182, 0)],
            ),
            (
                recipe_case("devils_tower", TOWER),
                &[at([96.68, 93.76, 85.94], 56, 0)],
            ),
            (
                recipe_case("statue_of_liberty", LIBERTY),
                &[at([9.98, 40.84, 12.92], 261, 0)],
            ),
            (recipe_case("khufu", KHUFU), &[at([62.5, 37.5, 62.5], 4, 0)]),
            (
                recipe_case("khafre", KHAFRE),
                &[at([57.16, 40.0, 57.16], 4, 0)],
            ),
            (
                recipe_case("menkaure", MENKAURE),
                &[at([43.14, 25.88, 43.14], 4, 0)],
            ),
            (
                recipe_case("alcatraz", ALCATRAZ),
                &[
                    at([43.3, 16.9, 88.8], 274, 1),
                    at([107.32, 43.82, 215.91], 274, 0),
                ],
            ),
            (
                recipe_case("alcatraz_far", FAR),
                &[
                    at([45.02, 21.06, 84.76], 169, 1),
                    at([37.32, 21.06, 84.76], 89, 1),
                    at([29.61, 21.06, 84.76], 36, 1),
                    at([0.1, 15.65, 61.64], 8, 1),
                ],
            ),
            (
                recipe_case("transamerica_pyramid", PYRAMID),
                &[at([20.24, 49.81, 20.24], 144, 0)],
            ),
            (
                recipe_case("coit_tower", COIT),
                &[at([32.96, 33.69, 26.86], 154, 0)],
            ),
            (
                recipe_case("coit_tower_bare", COIT_BARE),
                &[at([7.32, 27.82, 7.32], 120, 0)],
            ),
            (
                recipe_case("chrysler_building", CHRYSLER),
                &[at([14.08, 102.99, 14.08], 415, 0)],
            ),
            (
                recipe_case("big_ben", BEN),
                &[at([2.4, 12.84, 2.4], 1116, 0)],
            ),
            (
                recipe_case("eiffel_tower", EIFFEL),
                &[at([31.24, 64.46, 31.24], 116, 0)],
            ),
            (
                recipe_case("un_general_assembly", ASSEMBLY),
                &[at([32.0, 7.5, 16.0], 41, 2), at([32.0, 7.5, 16.0], 146, 2)],
            ),
            (
                recipe_case("taj_mahal", TAJ),
                &[at([14.64, 10.74, 8.78], 101, 0)],
            ),
            (
                recipe_case("la_coliseum", LA_COLISEUM),
                &[at([82.04, 21.48, 156.24], 195, 0)],
            ),
            (
                recipe_case("rose_bowl", ROSE_BOWL),
                &[
                    at([156.24, 39.06, 148.44], 155, 0),
                    at([156.26, 39.06, 148.44], 172, 0),
                ],
            ),
            (
                recipe_case("un_headquarters", HQ),
                &[
                    at([64.0, 50.0, 44.0], 225, 2),
                    at([64.0, 50.0, 44.0], 58, 2),
                    at([64.0, 50.0, 44.0], 14, 2),
                ],
            ),
        ];
        check_rows::<Landmark>(
            sized,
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

    /// Even at the floor budget all three UN buildings stand, the slab tallest.
    #[test]
    fn un_headquarters_slab_is_its_tallest_part() {
        const SIZE: [f32; 3] = HQ_SIZE;
        for budget in [Landmark::FLOOR, 2000] {
            let site = Site {
                size: SIZE,
                seed: 1,
                budget,
            };
            let mesh = build_row(
                "landmark",
                toml_row(r#"{ kind = "un_headquarters" }"#),
                &site,
            )
            .unwrap();
            // The highest point over a part of the lot, as shares of its width and depth.
            let top = |[u0, u1]: [f32; 2], [v0, v1]: [f32; 2]| {
                mesh.triangles
                    .iter()
                    .flat_map(|(corners, _)| corners.iter())
                    .filter(|c| {
                        let (u, v) = (c[0] / SIZE[0] + 0.5, c[2] / SIZE[2] + 0.5);
                        u > u0 && u < u1 && v > v0 && v < v1
                    })
                    .map(|c| c[1])
                    .fold(0.0, f32::max)
            };
            let slab = top([0.49, 1.01], [0.37, 0.56]);
            let hall = top([-0.01, 0.51], [0.61, 1.01]);
            let low = top([0.24, 0.76], [-0.01, 0.28]);
            assert!(slab > 0.95 * SIZE[1], "{budget}: {slab}");
            assert!(hall > 0.0 && hall < 0.2 * SIZE[1], "{budget}: {hall}");
            assert!(low > 0.0 && low < 0.2 * SIZE[1], "{budget}: {low}");
            assert!(u32::try_from(mesh.triangles.len()).unwrap() <= budget);
        }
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
        row_mesh::<Landmark>(row, size, 1, budget)
    }

    /// The mesh of an Alcatraz row in the `ALCATRAZ_SIZE` box at seed 1 and `budget`.
    fn alcatraz(row: &str, budget: u32) -> stunt_core::world::OpenModelMesh {
        row_mesh::<Landmark>(row, ALCATRAZ_SIZE, 1, budget)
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

    /// The nearest triangle of `mesh` on the ray from `eye` along `dir`: its distance in lengths of
    /// `dir`, and whether its front faces the eye. Back faces count only with `backs`, since the
    /// renderer draws none.
    fn first_hit(
        mesh: &stunt_core::world::OpenModelMesh,
        eye: [f32; 3],
        dir: [f32; 3],
        backs: bool,
    ) -> Option<(f32, bool)> {
        use crate::solid::{cross, dot, facet};
        let sub = |p: [f32; 3], q: [f32; 3]| [0, 1, 2].map(|k| p[k] - q[k]);
        mesh.triangles
            .iter()
            .filter_map(|&([a, b, c], _)| {
                let normal = facet([a, b, c]);
                let slope = dot(normal, dir);
                if slope.abs() < 1e-9 || (slope > 0.0 && !backs) {
                    return None;
                }
                let t = dot(normal, sub(a, eye)) / slope;
                let p = [0, 1, 2].map(|k| eye[k] + t * dir[k]);
                let inside = [[a, b], [b, c], [c, a]]
                    .iter()
                    .all(|&[q, r]| dot(cross(sub(r, q), sub(p, q)), normal) >= 0.0);
                (t > 1e-4 && inside).then_some((t, slope < 0.0))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The point at the shares `at` of a mesh's box of `size`.
    fn spot(size: [f32; 3], [x, y, z]: [f32; 3]) -> [f32; 3] {
        [(x - 0.5) * size[0], y * size[1], (z - 0.5) * size[2]]
    }

    /// The unit direction `yaw` degrees from `+z` toward `+x`, `pitch` degrees up.
    fn toward(yaw: f32, pitch: f32) -> [f32; 3] {
        let ((s, c), (up, level)) = (yaw.to_radians().sin_cos(), pitch.to_radians().sin_cos());
        [s * level, up, c * level]
    }

    /// A grid of directions `yaw` and `pitch` degrees either side of a middle one.
    fn fan([yaw, pitch]: [f32; 2], [dy, dp]: [f32; 2]) -> impl Iterator<Item = [f32; 3]> {
        (-10i8..=10).flat_map(move |i| {
            (-10i8..=10).map(move |k| {
                toward(
                    yaw + dy * f32::from(i) / 10.0,
                    pitch + dp * f32::from(k) / 10.0,
                )
            })
        })
    }

    #[test]
    fn the_sphinx_hides_nothing_from_the_cameras_films_put_in_it() {
        let mesh = mesh_of(SPHINX, SPHINX_SIZE, 1040);
        // Straight up from inside the head, wider across the box than along it (END3 11170).
        let up = (-10i8..=10).flat_map(|i| {
            (-10i8..=10).map(move |k| [0.065 * f32::from(i), 1.0, 0.036 * f32::from(k)])
        });
        // Out past the left paw (END3 3230).
        let out = fan([21.0, 10.0], [30.0, 10.0]);
        let views = up
            .map(|dir| ([0.62, 0.64, 0.62], dir))
            .chain(out.map(|dir| ([0.27, 0.09, 0.98], dir)));
        for (at, dir) in views {
            let hit = first_hit(&mesh, spot(SPHINX_SIZE, at), dir, false);
            assert!(hit.is_none(), "{hit:?} from {at:?} along {dir:?}");
        }
        // Along the floor from under it (ULTRA 9750).
        let eye = spot(SPHINX_SIZE, [0.55, -0.13, 0.83]);
        let hits = fan([188.0, 5.0], [30.0, 15.0])
            .filter(|&dir| first_hit(&mesh, eye, dir, false).is_some())
            .count();
        assert!(hits < 25, "{hits} of 441 rays hit it from below");
    }

    #[test]
    fn the_sphinx_shows_no_hole_from_outside() {
        let mesh = mesh_of(SPHINX, SPHINX_SIZE, 1040);
        let middle = spot(SPHINX_SIZE, [0.5, 0.55, 0.6]);
        // Parallel rays a quarter of a metre apart round the head, from 12 sides and 5 degree steps
        // near straight behind, where the headdress is thinnest, at 3 heights.
        let sides = (0..12u16).map(|k| 30 * k).chain((150..=210).step_by(5));
        for (turn, up) in sides.flat_map(|k| [0.0, 15.0, 45.0].map(|up| (k, up))) {
            let yaw = f32::from(turn);
            let (out, right) = (toward(yaw, up), toward(yaw + 90.0, 0.0));
            let above = toward(yaw + 180.0, 90.0 - up);
            for (i, k) in (-48i8..=48).flat_map(|i| (-36i8..=36).map(move |k| (i, k))) {
                let (u, v) = (0.25 * f32::from(i), 0.25 * f32::from(k));
                let eye =
                    [0, 1, 2].map(|a| middle[a] + 60.0 * out[a] + u * right[a] + v * above[a]);
                if eye[1] < 0.0 {
                    continue;
                }
                if let Some((t, front)) = first_hit(&mesh, eye, out.map(|c| -c), true) {
                    let at = [0, 1, 2].map(|a| eye[a] - t * out[a]);
                    assert!(front, "the inside shows at {at:?} from {turn} {up}");
                }
            }
        }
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
    fn the_alcatraz_shaft_glows_at_night() {
        for row in [ALCATRAZ, FAR] {
            let glow = EmissiveMaterial::night(LIGHTHOUSE_SHAFT_GLOW);
            let white = materials_in(&alcatraz(row, 2000), swatch::WHITE);
            assert!(white.iter().any(|(_, _, m)| *m == glow), "{row}");
        }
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
        row_mesh::<Landmark>(row, size, 1, budget)
    }

    #[test]
    fn every_painted_mark_is_still_there_at_its_rows_own_budget() {
        for (row, size, tris, placed) in [
            (ALCATRAZ, [43.3, 16.9, 88.8], 274, 1),
            (ALCATRAZ, [107.32, 43.82, 215.91], 274, 0),
            (DODGER, DODGER_SIZE, 330, 0),
            (GATE, [5.24, 3.58, 2.44], 79, 0),
            (PARAMS, [3.9, 4.88, 7.81], 182, 0),
            (RANDYS, [2.92, 2.44, 2.92], 128, 0),
            (MOAI, [0.22, 1.22, 0.44], 44, 0),
            (CASTILLO, [14.64, 9.76, 14.64], 138, 0),
            (OBSERVATORY, [6.1, 4.88, 6.1], 260, 0),
            (DOME_TOWER, [4.8, 7.99, 4.8], 242, 0),
            (PENTAGON, [48.0, 4.0, 48.0], 53, 0),
            (ROSE_BOWL, [156.24, 39.06, 148.44], 155, 0),
            (TAJ, [14.64, 10.74, 8.78], 101, 0),
            (UNION_STATION, [39.06, 14.65, 13.42], 168, 0),
        ] {
            let at_row = built(row, size, crate::budget(tris, placed)).decals;
            assert!(at_row > 0, "{row} {size:?} shows no mark");
            assert_eq!(at_row, built(row, size, 100_000).decals, "{row} {size:?}");
        }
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
    fn the_eiffel_arch_ends_run_into_the_legs() {
        // Outer leg centre share at the arch ends' height, interpolated on EIFFEL_LEG.
        let leg_at = |y: f32| {
            for pair in skyline::EIFFEL_LEG.windows(2) {
                let [[y0, w0], [y1, w1]] = *pair else {
                    continue;
                };
                if (y0..=y1).contains(&y) {
                    return w0 + (w1 - w0) * (y - y0) / (y1 - y0);
                }
            }
            0.0
        };
        for (s, y) in [skyline::EIFFEL_ARCH[0], skyline::EIFFEL_ARCH[5]] {
            let w = leg_at(y);
            // Leg centre sits at share w from the centre; the arch end at s on a face
            // whose edge is 0.04 from the box side. Tube half-widths sum to 0.03+0.024.
            let (centre, edge) = if s < 0.5 {
                (0.5 - w, 0.04)
            } else {
                (0.5 + w, 0.96)
            };
            let along = (s - centre).abs();
            let across = (edge - centre).abs();
            assert!(
                along.hypot(across) < 0.03 + 0.024,
                "arch end ({s}, {y}) misses leg centre x {centre}, z 0.04"
            );
        }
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
            nearest >= 0.36 * farthest,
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
    fn people_stand_on_top_of_tower_bridges_walkway() {
        let size = [3.0, 7.97, 18.02];
        let mesh = built(TOWER_BRIDGE, size, 1000);
        // Over the middle of the span there is only the walkway and the road: the game's films
        // stand people at 0.63 of the height and up.
        let top = mesh
            .triangles
            .iter()
            .filter(|(t, _)| (t[0][2] + t[1][2] + t[2][2]).abs() < 0.3 * size[2])
            .flat_map(|(t, _)| t.iter().copied())
            .map(|p| p[1] / size[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!((0.6..=0.631).contains(&top), "walkway top at {top}");
        for ((tri, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            let middle = (tri[0][2] + tri[1][2] + tri[2][2]).abs() < 0.3 * size[2];
            if middle && tri.iter().all(|p| (p[1] / size[1] - top).abs() < 1e-3) {
                assert!(
                    colours.iter().all(|c| *c == swatch::ASPHALT.0),
                    "the walkway's deck is not dark: {tri:?}"
                );
            }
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
    fn the_station_leaves_its_trackside_clear() {
        let mesh = built(UNION_STATION, UNION_STATION_SIZE, 1680);
        let [_, h, l] = UNION_STATION_SIZE;
        let over = corners(&mesh).find(|c| c[2] > 0.2 * l && c[1] > 0.01 * h);
        assert!(over.is_none(), "{over:?} stands on the track side");
        // The cameras of TRIP 840 and 1130.
        for (at, yaw, spread) in [
            ([0.27, 0.05, 0.71], 44.0, 30.0),
            ([0.30, 0.06, 0.92], 270.0, 15.0),
        ] {
            let hit = fan([yaw, 5.0], [spread, 5.0])
                .find_map(|dir| first_hit(&mesh, spot(UNION_STATION_SIZE, at), dir, false));
            assert!(hit.is_none(), "{hit:?} from {at:?}");
        }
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
    fn the_white_house_has_four_columns_under_a_pediment_on_the_front() {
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
            4,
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

    #[test]
    fn the_ballpark_rises_behind_home_plate_and_opens_to_the_outfield() {
        let mesh = built(DODGER, DODGER_SIZE, 2000);
        let [w, h, l] = DODGER_SIZE;
        assert!(
            corners(&mesh).any(|c| c[1] > 0.9 * h && c[0].abs() < 0.1 * w && c[2] < -0.4 * l),
            "nothing tall stands behind home plate at -z"
        );
        let over = corners(&mesh).find(|c| c[1] > 0.4 * h && c[0].abs() < 0.08 * w && c[2] > 0.0);
        assert!(over.is_none(), "{over:?} stands over the outfield centre");
    }

    #[test]
    fn the_ballpark_keeps_its_scoreboards_out_of_the_rim_cameras_view() {
        let mesh = built(DODGER, DODGER_SIZE, 2000);
        // The two cameras of ID5 (18300, 18500), each looking across the field.
        for (at, yaw) in [([0.2, 0.83, 1.0], 137.0), ([0.86, 1.0, 1.04], 230.0)] {
            for dir in fan([yaw, -4.0], [15.0, 4.0]) {
                let hit = first_hit(&mesh, spot(DODGER_SIZE, at), dir, false);
                assert!(hit.is_none_or(|(t, _)| t > 20.0), "{hit:?} from {at:?}");
            }
        }
    }

    #[test]
    fn the_ballpark_has_a_scoreboard_over_each_outfield_pavilion() {
        let mesh = built(DODGER, DODGER_SIZE, 2000);
        let [w, h, l] = DODGER_SIZE;
        for side in [-1.0, 1.0] {
            let found =
                corners(&mesh).any(|c| c[1] > 0.95 * h && side * c[0] > 0.1 * w && c[2] > 0.4 * l);
            assert!(found, "no scoreboard on the side {side}");
        }
    }

    #[test]
    fn the_rose_bowl_closes_round_its_field() {
        let mesh = built(ROSE_BOWL, ROSE_BOWL_SIZE, 1550);
        let [w, h, l] = ROSE_BOWL_SIZE;
        let mut sectors = [false; 16];
        for c in corners(&mesh).filter(|c| c[1] > 0.6 * h) {
            let turn = (c[2] / l).atan2(c[0] / w).rem_euclid(TAU) / TAU;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "0..16"
            )]
            let sector = (turn * 16.0) as usize % 16;
            sectors[sector] = true;
        }
        assert_eq!(sectors, [true; 16], "the rim has a gap");
        let over = corners(&mesh)
            .find(|c| c[1] > 0.3 * h && (c[0] / (0.2 * w)).hypot(c[2] / (0.15 * l)) < 1.0);
        assert!(over.is_none(), "{over:?} stands over the field");
    }

    #[test]
    fn the_rose_bowl_has_its_gate_at_plus_z_and_its_press_box_at_minus_x() {
        let mesh = built(ROSE_BOWL, ROSE_BOWL_SIZE, 1550);
        let [w, h, l] = ROSE_BOWL_SIZE;
        let high: Vec<[f32; 3]> = corners(&mesh).filter(|c| c[1] > 0.75 * h).collect();
        assert!(high.iter().any(|c| c[2] > 0.45 * l), "no sign at +z");
        assert!(high.iter().any(|c| c[0] < -0.35 * w), "no press box at -x");
        let stray = high.iter().find(|c| c[2] < -0.4 * l || c[0] > 0.3 * w);
        assert!(stray.is_none(), "{stray:?} is as tall away from both");
    }

    #[test]
    fn the_rose_bowl_field_runs_along_z() {
        let mesh = built(ROSE_BOWL, ROSE_BOWL_SIZE, 1550);
        let [w, _, l] = ROSE_BOWL_SIZE;
        let field: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.iter().all(|c| *c == swatch::GRASS.0))
            .flat_map(|((t, _), _)| t.iter().copied())
            .collect();
        let reach = |axis: usize| field.iter().map(|c| c[axis].abs()).fold(0.0, f32::max);
        let (x, z) = (reach(0) / w, reach(2) / l);
        assert!(z > 1.2 * x, "the field reaches {x} across and {z} along");
    }

    const BANDSTAND_SIZE: [f32; 3] = [4.5, 2.5, 4.88];
    const GATE_SIZE: [f32; 3] = [5.24, 3.58, 2.44];
    const OBSERVATORY_SIZE: [f32; 3] = [6.1, 4.88, 6.1];

    #[test]
    fn the_structure_rows_draw_every_piece_at_their_own_budget() {
        for (row, size, (tris, placed)) in [
            (BANDSTAND, BANDSTAND_SIZE, (38, 1)),
            (GATE, GATE_SIZE, (79, 0)),
            (OBSERVATORY, OBSERVATORY_SIZE, (260, 0)),
            (DOME_TOWER, [4.8, 7.99, 4.8], (242, 0)),
            (FOUR_LEGS, [9.26, 5.63, 9.26], (20, 8)),
            (HIP_ROOF, [2.0, 0.8, 2.0], (6, 4)),
        ] {
            let own = mesh_of(row, size, budget(tris, placed)).triangles.len();
            let huge = mesh_of(row, size, 20_000).triangles.len();
            assert_eq!(own, huge, "{row}: a piece was dropped");
        }
    }

    #[test]
    fn the_observatory_dome_is_one_closed_solid_slit_open_toward_plus_z() {
        for budget in [200, 2000] {
            let mut m = Model::new();
            let site = Site {
                size: OBSERVATORY_SIZE,
                seed: 1,
                budget,
            };
            observatory::slit_dome(
                site.box3().unwrap(),
                0.44,
                1.0,
                0.43,
                &mut site.budget(),
                &mut m,
            );
            let mesh = m.finish_with(site.size, Landmark::FIT);
            let key = |p: [f32; 3]| p.map(f32::to_bits);
            let edges: Vec<_> = mesh
                .triangles
                .iter()
                .flat_map(|&([a, b, c], _)| [(a, b), (b, c), (c, a)])
                .map(|(a, b)| (key(a), key(b)))
                .collect();
            for &(a, b) in &edges {
                let count = |e| edges.iter().filter(|&&x| x == e).count();
                assert_eq!(
                    (count((a, b)), count((b, a))),
                    (1, 1),
                    "budget {budget}: open edge"
                );
            }
            let dark: Vec<_> = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.iter().all(|c| *c == swatch::GLASS.0))
                .collect();
            assert!(!dark.is_empty(), "budget {budget}: no slit");
            for ((corners, _), _) in dark {
                assert!(
                    corners.iter().all(|c| c[2] > -1e-4),
                    "slit behind: {corners:?}"
                );
            }
            let smooth = mesh
                .corner_normals
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.iter().all(|c| *c == observatory::DOME.0))
                .all(|(n, _)| {
                    let bits = n.map(|normal| normal.map(f32::to_bits));
                    bits[0] != bits[1] || bits[1] != bits[2]
                });
            assert!(smooth, "budget {budget}: a faceted dome face");
        }
    }

    #[test]
    fn the_pagoda_gate_is_open_through_its_middle() {
        let mesh = mesh_of(GATE, GATE_SIZE, 790);
        for u in [0.46, 0.5, 0.54] {
            let eye = spot(GATE_SIZE, [u, 0.25, 3.0]);
            let hit = first_hit(&mesh, eye, [0.0, 0.0, -1.0], true);
            assert_eq!(hit, None, "something stands in the passage at {u}");
        }
    }

    #[test]
    fn the_far_bandstand_drops_only_its_rails_and_trim() {
        let size = [4.5, 2.0, 4.5];
        let far = mesh_of(BANDSTAND, size, budget(7, 1));
        let full = mesh_of(BANDSTAND, size, 20_000);
        // Seven three-sided rails, and the trim band's sixteen sides and twelve cap triangles.
        assert_eq!(full.triangles.len() - far.triangles.len(), 7 * 8 + 28);
        let eye = spot(size, [0.5, 0.31, 3.0]);
        let hit = first_hit(&far, eye, [0.0, 0.0, -1.0], true);
        assert!(
            hit.is_none_or(|(t, _)| eye[2] - t > 0.0),
            "a back rail survives the lean build"
        );
    }

    #[test]
    fn the_bandstand_leaves_its_front_bay_unrailed() {
        let mesh = mesh_of(BANDSTAND, BANDSTAND_SIZE, 380);
        let eye = spot(BANDSTAND_SIZE, [0.5, 0.31, 3.0]);
        let (t, _) = first_hit(&mesh, eye, [0.0, 0.0, -1.0], false).expect("the back rail");
        assert!(
            eye[2] - t < 0.0,
            "the front bay is railed at z {}",
            eye[2] - t
        );
    }
}
