//! The building recipe (#2559): a row names a kind and the design draws the building.
//!
//! A row gives `kind`, and at most the side its front faces, a `style` and notable `features`;
//! the prop's box and the row's seed do the rest. Each kind's design draws, from named [`Rng`] streams, a layout from the kind's
//! plan forms, heights, roofs, a colour scheme from the kind's few, and a sign symbol, then hands
//! the [`BuildingParams`] it designed to the internal masses design. Nothing in a design comes
//! from a game shape: two rows of one kind differ by seed, not by copying an original (#2559).

use serde::Deserialize;

mod block;
mod blocks;
mod civic;
mod civic_works;
mod facade;
mod gabled;
mod ground;
mod landmark;
mod lots;
mod marks;
mod masses;
mod odd;
mod plain;
mod shops;
mod smalls;
mod street;
mod trim;
mod works;
mod yards;

pub use crate::space::Axis;
pub use blocks::Piece as BlockPiece;
pub use civic::Piece as CivicPiece;
pub use lots::Piece;
pub use masses::{Awning, Bands, BuildingParams, DESIGN_MASSES, Emblem, MASSES, Mass, MassesError};
pub(crate) use masses::{FLOOR as MASSES_FLOOR, check_up_to};
pub use odd::Piece as OddPiece;
pub use plain::Piece as PlainPiece;
pub use shops::Piece as ShopPiece;
pub use smalls::Piece as SmallPiece;
pub use street::Piece as StreetPiece;
pub use trim::Trim;
pub use works::Piece as WorksPiece;
pub use yards::Piece as YardPiece;

use crate::colour::Colour;
use crate::colour::swatch::{
    ASPHALT, BLUE, DARK_BLUE, DARK_RED, DARK_WOOD, DIRT, GOLD, GRASS, GREEN, RED, ROAD, ROCK, SAND,
    WHITE, WOOD,
};
use crate::model::Model;
use crate::parts::front::Shape;
use crate::parts::roof::Roof;
use crate::parts::symbol::Symbol;
use crate::recipe::{Recipe, Site};
use crate::rng::Rng;
use crate::space::Side;

/// Adds the model of a reusable masses design `p` at `site` to `m`.
pub fn build_masses(p: &BuildingParams, site: &Site, m: &mut Model) {
    masses::build(p, site, m);
}

/// Whether `p` is a valid masses design of at most `most` masses.
///
/// # Errors
/// What is wrong with the design.
pub fn check_masses(p: &BuildingParams, most: usize) -> Result<(), MassesError> {
    check_up_to(p, most)
}

/// The building recipe: a row names a kind and the design draws it.
#[derive(Clone, Copy, Debug)]
pub struct Building;

/// What a building is.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A shed for goods: one to two bays under gable, barrel or shed roofs, a loading door.
    Warehouse,
    /// A civic hall: a taller centre or front tower with a clock, lower wings.
    TownHall,
    /// A bank as a courthouse: brick or stone wings behind a four-column portico, its pediment
    /// holding a round clock above the columns (#3061).
    Bank,
    /// A gabled mill with a paddle wheel on one side (#3061).
    Watermill,
    /// A hotel of three terraces with pools, stepping down to the front (#3061).
    TerraceHotel,
    /// A wide dark-red facade slab with cornice and centre pediment and a bed board, over a
    /// grey gabled body behind it (#3061).
    FrontHotel,
    /// A jail: a long red-brick cell block under a green gable roof, in a walled yard with a
    /// barred gate and a brick octagonal watchtower at one corner (#3061).
    Jail,
    /// An inn: a pale two-storey body with a gabled porch and a tall end chimney (#3061).
    Inn,
    /// A tower hotel: a flat-roofed octagonal high-rise with horizontal green bands, a rooftop
    /// helipad and flag, L-shaped low wings round a pool court (#3061).
    TowerHotel,
    /// A theatre or cinema: an auditorium behind a lit front with a marquee.
    Theatre,
    /// A shop: one or two units, awnings, a sign.
    Store,
    /// Rooms to stay in: a slab on a podium, or two wings.
    Hotel,
    /// Plain low offices or works: one to three flat-roofed blocks.
    LowBlock,
    /// An office: bars, an H, an L or a courtyard of storeys, flat or hipped roofs.
    Office,
    /// A tower: a tall stepped or slab block, often on a base.
    Tower,
    /// A compact city block: seven adjoining masses of varied heights split at staggered depths
    /// (#2522), or separate buildings round open ground with [`Feature::Street`].
    CityBlock,
    /// A compound: several separate blocks on a shared lot.
    Compound,
    /// A station: a low hall with a canopy or a small control tower.
    Station,
    /// A hospital: an H plan of two wards behind a central tower with a blue H sign (#3061).
    Hospital,
    /// A barn: a tall roofed shed with a big door, round or gabled.
    Barn,
    /// A wide aircraft shed with a large end door.
    Hangar,
    /// A gabled nave with lower side aisles and a door under a diamond; `tower` or `spire` stands
    /// a belfry or a spired tower at its front end.
    Church,
    /// A gable roof on two solid long walls, open at both ends, some with a cupola and a side
    /// wing on posts (#2522).
    OpenShed,
    /// A railed octagonal platform with a central post under an open ogee dome of ribs, without a
    /// roof (#2522).
    Pavilion,
    /// A round tank under a low cone or a domed cap (#2522).
    Silo,
    /// A ridge tent in pale canvas, its front flaps folded back (#2522).
    Tent,
    /// A brown bar with a neon cocktail glass on a hanging board (#2522).
    Bar,
    /// A red firehouse: two gabled engine bays, a flat-roofed wing and a slim lantern tower
    /// (#2522).
    Firehouse,
    /// A tan hip-roofed hall with a bell turret, an arched porch at one end and a green double door
    /// (#2522).
    ArcadeHall,
    /// A row of three western store fronts under one porch roof, the middle one gabled (#2593).
    StorefrontRow,
    /// A house: one or two gabled volumes with a porch.
    House,
    /// A row of small gabled cottages.
    Cottages,
    /// Two gabled houses apart on their own lawn, their ridges at right angles.
    HousePair,
    /// A shopfront: a facade with awnings, a false front or a stripe.
    Shopfront,
    /// A cafe: a low building with a patio, umbrellas or an open canopy.
    Cafe,
    /// A hut: an octagonal or square thatched hut.
    Hut,
    /// A narrow board outhouse under a steep wide-eaved gable.
    Outhouse,
    /// A low cream salon with a striped awning, a scissors board and a barber pole.
    Salon,
    /// A castle: a walled keep with battlements and corner towers, or with
    /// [`Feature::CornerSpire`] a battlemented hall with one tower.
    Castle,
    /// A fast-food restaurant: a gabled dining hall and flat drive-through kitchen, a round cup
    /// sign on a corner pylon, and umbrella tables outside (#2941).
    FastFood,
    /// A big-box store: a low glazed hall with a raised entrance portal and a taller block at
    /// one end (#2941).
    BigBox,
    /// A two-storey saloon: a gabled bay with a porch, balcony and hat sign beside a lower wing
    /// (#2941).
    Saloon,
    /// A pale hall with a longhorn head on its stepped parapet (#3668).
    Roadhouse,
    /// A courtyard store: olive-roofed hall, wing and tower around a paved court, with a
    /// chevron board at the court's opening (#2941).
    ArrowStore,
    /// A supermarket: a green barrel-vaulted hall behind a paved lot, with an entrance porch,
    /// a cart bay and a round sign on a pole (#2941).
    Supermarket,
    /// One connected building: a stepped pale-green two-level main body and a continuous
    /// L-shaped low wing with mauve-brown pitched roofs wrapping a planted court (#2941).
    TwinBlock,
    /// A kiosk: a low red-and-white counter ring under a long red gable roof on two posts (#2941).
    Kiosk,
    /// A soundstage: one tall plain box shed.
    Soundstage,
    /// A police station: a badged two-storey block, an engine bay beside it and a low glazed wing behind.
    PoliceStation,
    /// A single-storey factory: a sawtooth hall with a loading canopy, or a low block with a tapered wing at each end.
    Factory,
    /// A depot building surrounded by an elevated loading dock.
    Depot,
    /// Two small huts on short stilts beside a pier.
    StiltHuts,
    /// A fishing pier on stilts with a building at one end and a shelter at the other.
    Pier,
    /// A three-storey office on a square plan with one diagonal quarter cut away.
    NotchedOffice,
    /// An office around three sides of a court, open to the east.
    CourtOffice,
    /// A car wash: a maroon tunnel open at both ends beside an olive lot with a drop sign (#2941).
    CarWash,
    /// A laundromat: a dark flat-roofed box with pale windows and round machine doors on its
    /// olive front board (#2941).
    Laundromat,
    /// A small octagonal tower under a pointed roof, on a low plinth sometimes (#2521).
    Turret,
    /// An industrial plant: silos, a boiler house and steel tower, a pipe bridge and an arched hall (#3060).
    Plant,
    /// A pale stone tower narrowing in three setbacks over a full-width base (#3060).
    SetbackTower,
    /// A dark-red lodge under green gables, on its own lawn (#3060).
    Lodge,
    /// Twin ochre pavilions round a gabled middle, a front wall strip and a paved court (#3060).
    TwinPavilion,
    /// Twin barrel-roofed sound stages, a flat office and a billboard on one end (#3060).
    Studio,
    /// A long low pale hall with a green window band and a blue dome on a red rim (#2334).
    DomedHall,
    /// A wide low hipped hall with an offset bay carrying three gold spires (#2334, #3061).
    SpiredHall,
    /// An octagonal kiosk on a plinth with a dark band, a low roof and a cupola (#2334).
    Rotunda,
    /// A long single-storey pharmacy, its short end the shopfront, under a tall cross sign (#2819).
    Pharmacy,
    /// Three pumps under an awning on the front side, open ground, then a store facing them (#2819).
    /// A box lower than half its shorter side holds only the canopy.
    GasStation,
    /// An asphalt yard with three gabled works sheds (#2819).
    WorksYard,
    /// A low-rise industrial block packed with unlike buildings, a tank and a stack (#2819).
    IndustrialBlock,
    /// Three joined buildings with a ramp from the ground to the middle one's roof (#2819).
    RampHall,
    /// A low building and a control tower on an asphalt apron (#2819).
    TowerYard,
    /// A plain flat-roofed block with square sides; `end_wall` raises a thin
    /// pub front at its front end above its roof (#3458).
    PlainBlock,
    /// A long low grey shop: glazed front behind a pale green step, windows
    /// down its sides, a loading door at the back, and a tall red blade sign
    /// over the door (#3458).
    CornerShop,
    /// A phone booth: framed glass on all sides under a coloured header
    /// band and a stepped cap (#3458 batch C).
    PhoneBooth,
    /// A portable toilet: a blue tapered cabin with a door, a pale roof and
    /// a vent pipe (#3458 batch C).
    PortableToilet,
    /// A parking gate: a pale booth with a car pictogram on a plinth, its
    /// striped barrier arm resting on its post (#3458 batch C).
    ParkGate,
    /// A drive-in cinema lot: a tall screen over a fenced paved field with
    /// speaker posts and a ticket booth (#3458 batch C).
    DriveIn,
    /// A hall behind a wall beside a water basin with two jetties
    /// (#3458 batch C).
    BasinHall,
    /// A gabled bar with a bull's head on its ridge at one gable end and
    /// a sign band over the double door on that end (#3458 batch B).
    BullBar,
    /// A long lodge with a stepped hipped roof and a railed veranda round it
    /// (#3458 batch B).
    LongLodge,
    /// Small shops on a paved lot: a taller sage gabled shop, low shops and
    /// a small yellow kiosk (#3458 batch B).
    PavedShops,
    /// A long low two-storey pavilion: pale ground floor, a dark window band,
    /// a dark flat roof with a small raised roof box (#3458 batch B).
    PavilionBlock,
    /// A very long low strip block with a slightly pitched roof in two
    /// sections and a door on its `+z` end (#3458 batch B).
    StripBlock,
    /// About eight small gabled cottages scattered on open ground; its far
    /// stand-in draws a few thin slivers (#3458 batch A).
    CottageScatter,
    /// A farm-like complex: a paved road strip along one end, gabled sheds
    /// of unlike roof colours round an open yard (#3458 batch A).
    FarmComplex,
    /// A far cluster of small coloured blocks and sheds (#3458 batch A).
    ScatteredBlocks,
    /// Three separate flat-roofed blocks on a lot with thin red antenna
    /// masts rising among them (#3458 batch A).
    MastCompound,
}

/// The architecture a row asks for: it sets the wall materials, roof forms and pitch.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Stone or stucco, low hips or pediments.
    Classical,
    /// Brick, steep gables, chimneys.
    Victorian,
    /// Pale stucco, flat roofs, a stepped top.
    ArtDeco,
    /// Concrete and glass, flat roofs.
    Modern,
    /// Brick or metal sheds: gable, barrel or shed roofs.
    Industrial,
    /// Timber under steep gables.
    Rustic,
    /// Timber with a false front.
    Western,
}

/// A notable detail of the building, which the design places in its own way.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A clock face: on the tower, else in a turret rising from the roof.
    Clock,
    /// A tower rising above the rest.
    Tower,
    /// A spire: on the tower, else on the roof.
    Spire,
    /// A chimney above the roof.
    Chimney,
    /// A mast or flagpole above the roof.
    Mast,
    /// A statue on the roof.
    Statue,
    /// An upright sign standing from the front.
    BladeSign,
    /// An awning or marquee over the door.
    Marquee,
    /// A chequered roof, in colours of our own.
    ChequerRoof,
    /// Two towers, at the front corners.
    TwinTowers,
    /// Two spired bell towers at the entrance.
    TwinSpires,
    /// A sign standing on the roof's front edge.
    RoofSign,
    /// Grass round the building, which stands on part of its box (#2520).
    Lawn,
    /// Paving round the building, which stands on part of its box; with `lawn`, half of each.
    Plaza,
    /// The tallest body ends in a low pyramid roof, set back from a wider shoulder (#2521).
    PyramidTop,
    /// The tallest body is set back to about half the footprint of a wider shoulder below it (#2521).
    NarrowTop,
    /// The tallest body's top sixth is one slope, falling to its `+x` side (#3060).
    WedgeTop,
    /// A hangar stands open at both ends, sliding door leaves parked at the sides of its front; a
    /// shopfront is an open news-stand; other kinds draw it as before.
    OpenFront,
    /// A city block stands as separate low buildings and one dark tower on flat paving, an open
    /// lot and a street running through it (#3052); other kinds draw it as before.
    Street,
    /// A warehouse stands as three gabled shops with awnings, which a `style` may re-roof,
    /// across the front half of a paved lot; other kinds draw it as before.
    ThreeBays,
    /// A house whose walls are set back 0.15 of the footprint on every side, under a roof
    /// whose eaves span the whole footprint; other kinds draw it as before.
    DeepEaves,
    /// A plain block's thin pub front at its front end, rising to the box's
    /// top above a roof at about three quarters of its height (#3458).
    EndWall,
    /// A white-walled house under a dark green gable in a yard hedged round
    /// its edge; other kinds draw it as before (#3458).
    Fenced,
    /// A plain block in reddish brown rather than olive-brown; other kinds
    /// draw it as before (#3458 batch D).
    RedBrown,
    /// A plain block whose thin end wall is a hardware-store shop front
    /// instead of a pub front; other kinds draw it as before (#3458 batch D).
    Hardware,
    /// A church tower at a front corner under a pale octagonal spire, beside a red-roofed
    /// nave; on a castle, a battlemented hall with one tower under a red cone (#3701).
    /// Other kinds draw it as before (#3458).
    CornerSpire,
    /// A firehouse as three wide pale engine-bay doors under gables, a low
    /// grey-green roof and a short bell cupola; other kinds draw it as before
    /// (#3458).
    EngineBays,
    /// A cafe's patio umbrellas are wide canopies raised on thin poles; other
    /// kinds draw it as before (#3737).
    Parasols,
    /// A house filling one end of a lot hedged round the rest, with a walkway
    /// from its door out through the hedge; other kinds draw it as before
    /// (#3737).
    HedgedWalk,
}

/// Where on its lot the building stands, by box side (`n` is `+z`, `e` is `+x`): a side
/// against that side and centred on the other axis, a corner in both, or the middle.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Placement {
    /// Against the `+z` side.
    N,
    /// Against the `-z` side.
    S,
    /// Against the `+x` side.
    E,
    /// Against the `-x` side.
    W,
    /// Against the `+z` and `+x` sides.
    Ne,
    /// Against the `+z` and `-x` sides.
    Nw,
    /// Against the `-z` and `+x` sides.
    Se,
    /// Against the `-z` and `-x` sides.
    Sw,
    /// Centred on both axes.
    Middle,
}

/// What a kind-based row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct KindParams {
    /// What the building is.
    pub kind: Kind,
    /// The side its door and sign face; the long side facing `-z` or `-x` when absent.
    #[serde(default)]
    pub front: Option<Side>,
    /// Its architecture; the kind's own mix when absent.
    #[serde(default)]
    pub style: Option<Style>,
    /// Its notable details.
    #[serde(default)]
    pub features: Vec<Feature>,
    /// Where on its lot it stands; only with `lawn` or `plaza`, ignored without either.
    #[serde(default)]
    pub at: Option<Placement>,
    /// A second, smaller building on the same lot; only with `at` and `lawn` or `plaza`, and
    /// ignored without, at the same place as `at`, or when the two do not fit the mass cap.
    /// A two-building lot gets no drive, patch or lot widening, so a kind of
    /// several separate bodies does not suit it.
    #[serde(default)]
    pub second: Option<Second>,
}

/// The second building of a lot.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Second {
    /// What it is.
    pub kind: Kind,
    /// Its architecture.
    #[serde(default)]
    pub style: Option<Style>,
    /// Where it stands.
    pub at: Placement,
}

impl Recipe for Building {
    const NAME: &'static str = "building";
    const FLOOR: u32 = masses::FLOOR;
    type Params = KindParams;

    fn build(p: &KindParams, site: &Site, m: &mut Model) {
        masses::build(&design(p, site), site, m);
    }
}

/// A burnt orange no swatch names: it draws red in the classic look and brown in the modern one.
const ORANGE: Colour = Colour::rgb(156, 84, 52);

/// About how tall a storey is, in metres.
const STOREY: f32 = 3.2;

/// `xs`' entry the stream picks; `xs` is never empty.
fn pick_ref<'a, T>(r: &mut Rng, xs: &'a [T]) -> &'a T {
    let len = u32::try_from(xs.len()).unwrap_or(1).max(1);
    let k = usize::try_from(r.next_u32() % len).unwrap_or(0);
    xs.get(k)
        .or_else(|| xs.first())
        .unwrap_or_else(|| unreachable!("a kind's lists are never empty"))
}

/// A copy of `xs`' entry the stream picks.
fn pick<T: Clone>(r: &mut Rng, xs: &[T]) -> T {
    pick_ref(r, xs).clone()
}

/// `v` on the 0.05 grid, inside `lo..=hi`.
fn snap(v: f32, lo: f32, hi: f32) -> f32 {
    ((v.clamp(lo, hi) / 0.05).round() * 0.05).clamp(0.0, 1.0)
}

/// A draw in `lo..hi` on the grid.
fn grid(r: &mut Rng, lo: f32, hi: f32) -> f32 {
    snap(r.range(lo, hi), lo, hi)
}

/// The design's frame: `u` runs along the front, `v` from the front (0) to the back (1).
#[derive(Clone, Copy, Debug)]
struct Frame {
    front: Side,
}

impl Frame {
    /// The box rectangle `[x0, z0, x1, z1]` of `[u0, v0, u1, v1]`.
    const fn rect(self, [u0, v0, u1, v1]: [f32; 4]) -> [f32; 4] {
        match self.front {
            Side::S => [u0, v0, u1, v1],
            Side::N => [u0, 1.0 - v1, u1, 1.0 - v0],
            Side::W => [v0, u0, v1, u1],
            Side::E => [1.0 - v1, u0, 1.0 - v0, u1],
        }
    }

    /// The `[u0, v0, u1, v1]` of a box rectangle: [`Frame::rect`] undone.
    const fn uv(self, [x0, z0, x1, z1]: [f32; 4]) -> [f32; 4] {
        match self.front {
            Side::S => [x0, z0, x1, z1],
            Side::N => [x0, 1.0 - z1, x1, 1.0 - z0],
            Side::W => [z0, x0, z1, x1],
            Side::E => [z0, 1.0 - x1, z1, 1.0 - x0],
        }
    }

    /// The ridge axis of a roof running along `u` (or across, from front to back).
    const fn ridge(self, along_u: bool) -> Axis {
        match (self.front, along_u) {
            (Side::S | Side::N, true) | (Side::E | Side::W, false) => Axis::X,
            _ => Axis::Z,
        }
    }

    /// The side at the frame's `u = 0` or, `at_one`, `u = 1`.
    const fn u_side(self, at_one: bool) -> Side {
        match (self.front, at_one) {
            (Side::S | Side::N, false) => Side::W,
            (Side::S | Side::N, true) => Side::E,
            (Side::E | Side::W, false) => Side::S,
            (Side::E | Side::W, true) => Side::N,
        }
    }

    /// The side behind the front.
    const fn back(self) -> Side {
        match self.front {
            Side::S => Side::N,
            Side::N => Side::S,
            Side::E => Side::W,
            Side::W => Side::E,
        }
    }

    /// Metres along `u` and `v` of a box `[w, h, l]`.
    const fn span(self, [w, _, l]: [f32; 3]) -> [f32; 2] {
        match self.front {
            Side::S | Side::N => [w, l],
            Side::E | Side::W => [l, w],
        }
    }
}

/// A mass over `uv` of the frame, `h` of the box tall.
fn mass(f: Frame, uv: [f32; 4], h: f32) -> Mass {
    Mass {
        rect: f.rect(uv),
        h,
        ..Mass::default()
    }
}

/// Storeys of windows for a wall `metres` tall.
fn storeys(metres: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "1..=12"
    )]
    let n = (metres / STOREY).floor().clamp(1.0, 12.0) as u8;
    n
}

/// The building `p` names at `site`.
#[must_use]
pub fn design(p: &KindParams, site: &Site) -> BuildingParams {
    let f = frame(p, site);
    let front = f.front;
    let mut r = Streams {
        plan: Rng::new(site.seed, "plan"),
        roof: Rng::new(site.seed, "roof"),
        tone: Rng::new(site.seed, "tone"),
        sign: Rng::new(site.seed, "sign"),
    };
    let end_tower = church_tower(p);
    let manor_castle = p.kind == Kind::Castle && p.features.contains(&Feature::CornerSpire);
    let mut b = match p.kind {
        Kind::Warehouse => {
            let three_bays = p.features.contains(&Feature::ThreeBays);
            warehouse(f, three_bays, &mut r)
        }
        Kind::TownHall => town_hall(f, site, &mut r),
        Kind::Bank => civic::bank(f, &mut r),
        Kind::Watermill => civic::watermill(f),
        Kind::TerraceHotel => civic::terrace_hotel(f),
        Kind::FrontHotel => civic::front_hotel(f),
        Kind::Jail => civic::jail(f),
        Kind::Inn => civic::inn(f),
        Kind::TowerHotel => civic::tower_hotel(f),
        Kind::Theatre => theatre(f, site, &mut r),
        Kind::Store => store(f, site, &mut r),
        Kind::Hotel => hotel(f, site, &mut r),
        Kind::LowBlock => low_block(f, site, &mut r),
        Kind::Office => block::office(f, site, &mut r),
        Kind::Tower => block::tower(f, site, &mut r),
        Kind::CityBlock => {
            let street = p.features.contains(&Feature::Street);
            block::city_block(f, street, site, &mut r)
        }
        Kind::Compound => block::compound(f, site, &mut r),
        Kind::Station => block::station(f, site, &mut r),
        Kind::Hospital => civic::hospital(f),
        Kind::Barn => gabled::barn(f, site, &mut r),
        Kind::Hangar => {
            let open = p.features.contains(&Feature::OpenFront);
            gabled::hangar(f, open, site, &mut r)
        }
        Kind::OpenShed => gabled::open_shed(f, site, &mut r),
        Kind::Silo => gabled::silo(f, &mut r),
        Kind::Pavilion => facade::pavilion(f, &mut r),
        Kind::Tent => gabled::tent(f, &mut r),
        Kind::Bar => gabled::bar(f, &mut r),
        Kind::Firehouse => {
            let engine_bays = p.features.contains(&Feature::EngineBays);
            facade::firehouse(f, engine_bays, &mut r)
        }
        Kind::ArcadeHall => facade::arcade_hall(f, site, &mut r),
        Kind::StorefrontRow => facade::storefront_row(f, &mut r),
        Kind::Church => facade::church(f, end_tower, &mut r),
        Kind::House if p.features.contains(&Feature::Fenced) => plain::fenced_house(f),
        Kind::House if p.features.contains(&Feature::HedgedWalk) => plain::hedged_house(f),
        Kind::House => {
            let deep_eaves = p.features.contains(&Feature::DeepEaves);
            gabled::house(f, deep_eaves, site, &mut r)
        }
        Kind::Cottages => gabled::cottages(f, site, &mut r),
        Kind::HousePair => gabled::house_pair(f),
        Kind::Hut => gabled::hut(f, site, &mut r),
        Kind::Outhouse => smalls::outhouse(f),
        Kind::Salon => smalls::salon(f),
        // `open_front` makes a shopfront a news-stand (#2819).
        Kind::Shopfront if p.features.contains(&Feature::OpenFront) => lots::newsstand(f),
        Kind::Shopfront => facade::shopfront(f, site, &mut r),
        Kind::Cafe => facade::cafe(f, site, p.features.contains(&Feature::Parasols), &mut r),
        Kind::Castle => facade::castle(f, site, &mut r, manor_castle),
        Kind::FastFood => shops::fast_food(f),
        Kind::BigBox => shops::big_box(f),
        Kind::Saloon => shops::saloon(f),
        Kind::Roadhouse => shops::roadhouse(f),
        Kind::ArrowStore => shops::arrow_store(f),
        Kind::Supermarket => shops::supermarket(f),
        Kind::TwinBlock => shops::twin_block(f),
        Kind::Kiosk => shops::kiosk(f),
        Kind::NotchedOffice => block::notched_office(f, site, &mut r),
        Kind::CourtOffice => block::court_office(f, site, &mut r),
        Kind::Turret => block::turret(f, site, &mut r),
        Kind::Plant => works::plant(f),
        Kind::SetbackTower => civic_works::setback_tower(f),
        Kind::Lodge => civic_works::lodge(f),
        Kind::TwinPavilion => civic_works::twin_pavilion(f),
        Kind::Studio => civic_works::studio(f),
        Kind::DomedHall => landmark::domed_hall(f),
        Kind::SpiredHall => civic::spired_hall(f),
        Kind::Rotunda => landmark::rotunda(f),
        Kind::CarWash => shops::car_wash(f),
        Kind::Laundromat => shops::laundromat(f),
        Kind::Pharmacy => lots::pharmacy(f),
        Kind::GasStation => lots::gas_station(f, site),
        Kind::WorksYard => lots::works_yard(f),
        Kind::IndustrialBlock => lots::industrial_block(f),
        Kind::RampHall => lots::ramp_hall(f),
        Kind::TowerYard => lots::tower_yard(f),
        Kind::PlainBlock if p.features.contains(&Feature::Hardware) => blocks::hardware_store(f),
        Kind::PlainBlock if p.features.contains(&Feature::EndWall) => plain::plain_block(f, true),
        Kind::PlainBlock => {
            let red_brown = p.features.contains(&Feature::RedBrown);
            blocks::plain_block(f, red_brown)
        }
        Kind::CornerShop => plain::corner_shop(f),
        Kind::PhoneBooth => odd::phone_booth(f),
        Kind::PortableToilet => odd::portable_toilet(f),
        Kind::ParkGate => odd::park_gate(f),
        Kind::DriveIn => odd::drive_in(f),
        Kind::BasinHall => odd::basin_hall(f),
        Kind::BullBar => street::bull_bar(f),
        Kind::LongLodge => street::long_lodge(f),
        Kind::PavedShops => street::paved_shops(f),
        Kind::PavilionBlock => street::pavilion_block(f),
        Kind::StripBlock => street::strip_block(f),
        Kind::CottageScatter => yards::cottage_scatter(f),
        Kind::FarmComplex => yards::farm_complex(f),
        Kind::ScatteredBlocks => yards::scattered_blocks(f),
        Kind::MastCompound => yards::mast_compound(f),
        Kind::Depot => block::depot(f, site, &mut r),
        Kind::Soundstage => facade::soundstage(f, site, &mut r),
        Kind::PoliceStation => facade::police_station(f, site, &mut r),
        Kind::Factory => facade::factory(f, site, &mut r),
        Kind::StiltHuts => gabled::stilt_huts(f, site, &mut r),
        Kind::Pier => gabled::pier(f, site, &mut r),
    };
    b.front = front;
    reach_top(&mut b);
    // A manor castle keeps its stone walls and red roofs under any style.
    if let Some(style) = p.style
        && !manor_castle
    {
        apply_style(&mut b, style, f, &mut Rng::new(site.seed, "style"));
    }
    // A church's own design has drawn its end tower already, and a manor castle its corner
    // tower, so neither takes the generic feature again.
    let features: Vec<Feature> = p
        .features
        .iter()
        .copied()
        .filter(|x| {
            let drawn_by_kind = (end_tower.is_some()
                && matches!(x, Feature::Tower | Feature::Spire | Feature::CornerSpire))
                || (manor_castle && *x == Feature::CornerSpire);
            !drawn_by_kind
        })
        .collect();
    apply_features(
        &mut b,
        p.kind,
        &features,
        f,
        &mut Rng::new(site.seed, "feature"),
    );
    let ground = match (
        p.features.contains(&Feature::Lawn),
        p.features.contains(&Feature::Plaza),
    ) {
        (true, true) => Some(ground::Ground::Both),
        (true, false) => Some(ground::Ground::Lawn),
        (false, true) => Some(ground::Ground::Plaza),
        (false, false) => None,
    };
    if let Some(g) = ground {
        let pair = p.at.zip(p.second).is_some_and(|(at, second)| {
            let other = design_second(second, p.front, site);
            ground::apply_pair(&mut b, &other, g, f, [at, second.at], site.seed)
        });
        if !pair {
            ground::apply(&mut b, g, f, p.at, &mut Rng::new(site.seed, "ground"));
        }
    }
    reach_top(&mut b);
    b
}

/// The design of a lot's second building: `second`'s kind from the next seed, with no features.
fn design_second(second: Second, front: Option<Side>, site: &Site) -> BuildingParams {
    let p = KindParams {
        kind: second.kind,
        front,
        style: second.style,
        features: Vec::new(),
        at: None,
        second: None,
    };
    let seed = site.seed.wrapping_add(1);
    design(&p, &Site { seed, ..*site })
}

/// The tower at a church's front end that `p` asks for; twin spires take its place.
fn church_tower(p: &KindParams) -> Option<facade::EndTower> {
    let has = |x: Feature| p.features.contains(&x);
    if p.kind != Kind::Church || has(Feature::TwinSpires) {
        None
    } else if has(Feature::CornerSpire) {
        Some(facade::EndTower::CornerSpire)
    } else if has(Feature::Spire) {
        Some(facade::EndTower::Spire)
    } else if has(Feature::Tower) {
        Some(facade::EndTower::Belfry)
    } else {
        None
    }
}

/// The frame of row `p` at `site`: its front, else the long side facing `-z` or `-x`.
fn frame(p: &KindParams, site: &Site) -> Frame {
    let [w, _, l] = site.size;
    Frame {
        front: p.front.unwrap_or(if w >= l { Side::S } else { Side::W }),
    }
}

/// Stretches the tallest mass to the box's top, so the model fills it.
fn reach_top(b: &mut BuildingParams) {
    let top = b.masses.iter().map(|m| m.y0 + m.h).fold(0.0, f32::max);
    if let Some(m) = b
        .masses
        .iter_mut()
        .find(|m| (m.y0 + m.h - top).abs() < 1e-4)
    {
        m.h = 1.0 - m.y0;
    }
}

/// Whether `m` is a thin fixture (a blade sign, a chimney), not a body of the building.
fn fixture(f: Frame, m: &Mass) -> bool {
    let [u0, v0, u1, v1] = f.uv(m.rect);
    m.bands.is_some() || (u1 - u0).min(v1 - v0) < 0.12
}

/// A style's materials and roofs.
struct Look {
    walls: &'static [Colour],
    roofs: &'static [Colour],
    forms: &'static [Roof],
    pitch: [f32; 2],
}

const fn look(s: Style) -> Look {
    match s {
        Style::Classical => Look {
            walls: &[WHITE, SAND, ROCK],
            roofs: &[ROAD, ASPHALT, DARK_RED],
            forms: &[Roof::Hip, Roof::Gable, Roof::Flat],
            pitch: [0.15, 0.25],
        },
        Style::Victorian => Look {
            walls: &[DARK_RED, RED, WOOD],
            roofs: &[ASPHALT, ROAD, DARK_WOOD],
            forms: &[Roof::Gable, Roof::Hip],
            pitch: [0.35, 0.5],
        },
        Style::ArtDeco => Look {
            walls: &[SAND, WHITE, GOLD, ROCK],
            roofs: &[ROAD],
            forms: &[Roof::Flat],
            pitch: [0.0, 0.0],
        },
        Style::Modern => Look {
            walls: &[WHITE, ROCK, ROAD],
            roofs: &[ROAD, ASPHALT],
            forms: &[Roof::Flat],
            pitch: [0.0, 0.0],
        },
        Style::Industrial => Look {
            walls: &[DARK_RED, ROCK, ROAD, WOOD],
            roofs: &[ASPHALT, ROAD],
            forms: &[Roof::Gable, Roof::Barrel, Roof::Shed],
            pitch: [0.2, 0.3],
        },
        Style::Rustic => Look {
            walls: &[WOOD, DIRT, DARK_WOOD],
            roofs: &[DARK_WOOD, ASPHALT, DARK_RED],
            forms: &[Roof::Gable],
            pitch: [0.35, 0.45],
        },
        Style::Western => Look {
            walls: &[WOOD, DIRT, SAND],
            roofs: &[DARK_WOOD],
            forms: &[Roof::Flat],
            pitch: [0.0, 0.0],
        },
    }
}

/// Recolours and re-roofs `b`'s bodies in `style`.
fn apply_style(b: &mut BuildingParams, style: Style, f: Frame, r: &mut Rng) {
    let lk = look(style);
    b.wall = pick(r, lk.walls).darker(r.range(0.0, 0.08));
    b.roof_colour = Some(pick(r, lk.roofs));
    let form = pick(r, lk.forms);
    let pitch = r.range(lk.pitch[0], lk.pitch[1]);
    let wall = b.wall;
    // Heights other masses stand on: those keep their flat roofs.
    let bases: Vec<f32> = b
        .masses
        .iter()
        .filter(|m| m.y0 > 0.0)
        .map(|m| m.y0)
        .collect();
    for m in b.masses.iter_mut().filter(|m| !fixture(f, m)) {
        if m.wall.is_some() {
            m.wall = Some(wall.darker(r.range(0.08, 0.2)));
        }
        let top = m.y0 + m.h;
        let carries = bases.iter().any(|y| (y - top).abs() < 1e-3);
        if m.plan == crate::parts::wall::Plan::Rect && !carries {
            m.roof = form;
            m.pitch = (form != Roof::Flat).then_some(pitch);
        }
    }
    if style == Style::ArtDeco && b.masses.len() < MASSES_MAX {
        // A stepped top on the tallest body.
        if let Some(k) = tallest_body(b, f) {
            // A body already at the top has no room for a tier.
            if b.masses.get(k).is_some_and(|m| m.y0 + 0.05 > 0.95) {
                return;
            }
            let (rect, top) = match b.masses.get_mut(k) {
                Some(m) => {
                    let top = snap((m.y0 + m.h) * 0.8, m.y0 + 0.05, 0.95);
                    m.h = snap(top - m.y0, 0.05, 1.0);
                    (m.rect, m.y0 + m.h)
                }
                None => return,
            };
            let [u0, v0, u1, v1] = f.uv(rect);
            let (du, dv) = (
                snap((u1 - u0) * 0.2, 0.05, 0.3),
                snap((v1 - v0) * 0.2, 0.05, 0.3),
            );
            if u1 - u0 > 2.0 * du + 0.05 && v1 - v0 > 2.0 * dv + 0.05 {
                let mut tier = mass(f, [u0 + du, v0 + dv, u1 - du, v1 - dv], 1.0 - top);
                tier.y0 = top;
                b.masses.push(tier);
            }
        }
    }
}

/// The most masses a kind-based design holds (bodies and features).
const MASSES_MAX: usize = DESIGN_MASSES;

/// The index of the tallest mass that is not a fixture.
fn tallest_body(b: &BuildingParams, f: Frame) -> Option<usize> {
    tallest_where(b, |m| !fixture(f, m))
}

/// The tallest mass a rising feature anchors on.
///
/// A city block's peak is a body carrying a glazing band, which makes it a fixture by
/// [`fixture`]'s rule, so features would anchor on the shorter secondary mass instead
/// (#2522). For a city block alone, a banded mass wide enough to be a body is eligible;
/// every other kind keeps the fixture rule, so a banded mass elsewhere stays a fixture.
fn feature_anchor(b: &BuildingParams, f: Frame, kind: Kind) -> Option<usize> {
    tallest_where(b, |m| {
        if kind == Kind::CityBlock && m.bands.is_some() {
            let [u0, v0, u1, v1] = f.uv(m.rect);
            (u1 - u0).min(v1 - v0) >= 0.12
        } else {
            !fixture(f, m)
        }
    })
}

/// The index of the tallest mass `is_body` accepts.
fn tallest_where(b: &BuildingParams, is_body: impl Fn(&Mass) -> bool) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (k, m) in b.masses.iter().enumerate() {
        if !is_body(m) {
            continue;
        }
        let top = m.y0 + m.h;
        if best.is_none_or(|(_, t)| top > t + 1e-4) {
            best = Some((k, top));
        }
    }
    best.map(|(k, _)| k)
}

/// How far above the bodies a feature rises, a share of the box's height.
const fn rise(feature: Feature) -> f32 {
    match feature {
        Feature::Tower | Feature::TwinTowers | Feature::Spire => 0.35,
        Feature::TwinSpires => 0.5,
        Feature::Mast => 0.3,
        Feature::Clock => 0.25,
        Feature::Statue => 0.2,
        Feature::Chimney | Feature::RoofSign => 0.15,
        Feature::BladeSign
        | Feature::Marquee
        | Feature::ChequerRoof
        | Feature::PyramidTop
        | Feature::NarrowTop
        | Feature::WedgeTop
        | Feature::Lawn
        | Feature::Plaza
        | Feature::OpenFront
        | Feature::Street
        | Feature::ThreeBays
        | Feature::DeepEaves
        | Feature::EndWall
        | Feature::RedBrown
        | Feature::Hardware
        | Feature::CornerSpire
        | Feature::EngineBays
        | Feature::Parasols
        | Feature::HedgedWalk
        | Feature::Fenced => 0.0,
    }
}

/// Adds `features` to `b`: the bodies come down to leave room for what rises above them.
#[expect(clippy::too_many_lines, reason = "one arm per feature")]
fn apply_features(b: &mut BuildingParams, kind: Kind, features: &[Feature], f: Frame, r: &mut Rng) {
    let has = |x: Feature| features.contains(&x);
    let lift = features.iter().map(|x| rise(*x)).fold(0.0, f32::max);
    let body = snap(1.0 - lift, 0.4, 1.0);
    if lift > 0.0 {
        for m in &mut b.masses {
            m.y0 = snap(m.y0 * body, 0.0, 0.95);
            m.h = snap(m.h * body, 0.05, 1.0 - m.y0);
        }
    }
    if (has(Feature::NarrowTop) || has(Feature::PyramidTop))
        && let Some(k) = feature_anchor(b, f, kind)
    {
        set_back_top(b, k, r);
    }
    let Some(main) = feature_anchor(b, f, kind) else {
        return;
    };
    let (main_uv, mut main_eave, mut main_top) = match b.masses.get(main) {
        Some(m) => {
            let pitch = m
                .pitch
                .unwrap_or(if m.roof == Roof::Flat { 0.0 } else { 0.35 });
            (f.uv(m.rect), m.y0 + m.h * (1.0 - pitch), m.y0 + m.h)
        }
        None => return,
    };
    let [mu0, mv0, mu1, mv1] = main_uv;
    if has(Feature::PyramidTop)
        && let Some(m) = b.masses.get_mut(main)
        && Roof::Cone.fits(m.plan)
    {
        m.roof = Roof::Cone;
        m.pitch = Some(0.14);
    }
    if has(Feature::WedgeTop)
        && let Some(m) = b.masses.get_mut(main)
        && Roof::Shed.fits(m.plan)
    {
        m.roof = Roof::Shed;
        m.low = Some(Side::E);
        // A sixth of the box, whatever the body's own height.
        m.pitch = Some((1.0 / 6.0 / m.h).min(0.95));
    }
    let mid = |a: f32, b: f32| snap(f32::midpoint(a, b), 0.0, 1.0);
    let wall = b.wall;
    let top_of = |x: Feature| (body + rise(x)).min(1.0);
    if has(Feature::TwinSpires) {
        let width = snap((mu1 - mu0) * 0.28, 0.1, 0.25);
        // Clear of the body when it is inset from the box, so the towers do not overlap it.
        let room = mu0.min(1.0 - mu1);
        let width = if room >= 0.1 { width.min(room) } else { width };
        let depth = snap((mv1 - mv0) * 0.22, 0.1, 0.3);
        let roof_colour = b
            .masses
            .get(main)
            .and_then(|m| m.roof_colour)
            .or(b.roof_colour)
            .unwrap_or(ASPHALT);
        let mut towers = Vec::new();
        for u0 in [mu0 - width, mu1] {
            let u0 = u0.clamp(0.0, 1.0 - width);
            // Windowless and doorless: panes and a door on an octagon's facets read as
            // slivers.
            let mut tower = mass(f, [u0, mv0, u0 + width, mv0 + depth], 1.0);
            tower.plan = crate::parts::wall::Plan::Octagon;
            tower.roof = Roof::Cone;
            tower.pitch = Some(0.34);
            tower.wall = Some(wall.darker(0.12));
            tower.roof_colour = Some(roof_colour);
            tower.storeys = Some(0);
            tower.blank = true;
            towers.push(tower);
        }
        add_all(b, towers);
    }
    // A tower at the front, on the main body's middle or a corner.
    let mut tower_top = None;
    let twin = has(Feature::TwinTowers) && !has(Feature::TwinSpires);
    let mut towers = Vec::new();
    for at in if twin {
        vec![0.0, 1.0]
    } else if has(Feature::Tower) && !has(Feature::TwinSpires) {
        vec![pick(r, &[0.5, 0.0, 1.0])]
    } else {
        Vec::new()
    } {
        let tw = snap((mu1 - mu0) * r.range(0.2, 0.3), 0.1, 0.3);
        let u0 = snap(mu0 + (mu1 - mu0 - tw) * at, 0.0, 1.0 - tw);
        let depth = snap((mv1 - mv0) * r.range(0.25, 0.4), 0.1, 0.4);
        let spire = has(Feature::Spire);
        // A city block's peak is already a narrow cell, so the generic tower on it (a
        // fifth to a third of that cell) reads as a chimney (#2522, 0x02CE). There alone,
        // the tower takes most of the peak cell, centred on it, so it reads as a
        // flat-topped tower over the block's low masses; every other kind keeps the
        // generic tower above. The generic draws still happen, keeping the feature
        // stream's later picks where they were.
        let block_tower = kind == Kind::CityBlock && has(Feature::Tower) && !twin && !spire;
        let (tw, u0, depth, v0) = if block_tower {
            let tw = snap((mu1 - mu0) * 0.8, 0.1, 0.4);
            let depth = snap((mv1 - mv0) * 0.8, 0.1, 0.4);
            (
                tw,
                snap(mu0 + (mu1 - mu0 - tw) / 2.0, 0.0, 1.0 - tw),
                depth,
                snap(mv0 + (mv1 - mv0 - depth) / 2.0, 0.0, 1.0 - depth),
            )
        } else {
            (tw, u0, depth, mv0)
        };
        let top = if spire {
            snap(body + 0.2, 0.5, 0.9)
        } else if twin {
            top_of(Feature::TwinTowers)
        } else {
            top_of(Feature::Tower)
        };
        // A twin tower's striped front and back must not lie in an overlapping
        // body's front or back plane: step it off its anchor's front, proud when
        // that place is free, otherwise back inside the anchor.
        let v0 = if twin && !block_tower {
            let free = |cand: f32| {
                cand >= 0.0
                    && cand + depth <= 1.0 + 1e-4
                    && b.masses.iter().all(|m| {
                        let [ou0, ov0, ou1, ov1] = f.uv(m.rect);
                        ((ov0 - cand).abs() > 1e-4 && (ov1 - (cand + depth)).abs() > 1e-4)
                            || !(ou0 < u0 + tw && u0 < ou1)
                            || !(m.y0 < top && 0.0 < m.y0 + m.h)
                    })
            };
            [mv0 - 0.05, mv0 + 0.05, mv0 - 0.1, mv0 + 0.1]
                .into_iter()
                .map(|cand| snap(cand, 0.0, 1.0))
                .find(|&cand| free(cand))
                .unwrap_or(v0)
        } else {
            v0
        };
        let mut t = mass(f, [u0, v0, u0 + tw, v0 + depth], top);
        t.wall = Some(wall.darker(0.1));
        t.roof = if spire || twin {
            Roof::Flat
        } else {
            pick(r, &[Roof::Hip, Roof::Cone, Roof::Flat])
        };
        if block_tower {
            // Dark against the peak's own wall, with a flat top darker than the peak's
            // roof, so the tower reads from above as well as from the side.
            let (peak_wall, peak_roof) = b
                .masses
                .get(main)
                .map_or((wall, None), |m| (m.wall.unwrap_or(wall), m.roof_colour));
            t.wall = Some(peak_wall.darker(0.3));
            t.roof = Roof::Flat;
            t.pitch = None;
            t.roof_colour = Some(peak_roof.or(b.roof_colour).unwrap_or(ASPHALT).darker(0.25));
            // The tower stands on the peak's roof, not inside the peak: on the grid it can be
            // flush with the peak on one side or more, and two walls of different colours in
            // one plane would z-fight.
            if b.masses.len() < MASSES_MAX
                && let Some(peak) = b.masses.get_mut(main)
            {
                peak.h = snap(body * 0.45, 0.05, 0.9);
                main_top = peak.y0 + peak.h;
                main_eave = main_top;
                t.y0 = main_top;
                t.h = snap(top - t.y0, 0.05, 1.0 - t.y0);
            }
        }
        t.storeys = Some(0);
        t.blank = block_tower;
        if has(Feature::Clock) {
            t.emblem = Some(Emblem {
                shape: Shape::Disc,
                colour: pick(r, &[WHITE, GOLD]),
                at: [0.5, 0.8],
                size: 0.15,
            });
        }
        if twin {
            t.bands = Some(Bands {
                colours: vec![wall.darker(0.1), pick(r, &[WHITE, GOLD, SAND])],
                n: 5,
                across: Axis::X,
                check: false,
                rows: 0,
            });
        }
        tower_top = Some((t.rect, top));
        towers.push(t);
    }
    if !add_all(b, towers) {
        tower_top = None;
    }
    if has(Feature::Spire) && !has(Feature::TwinSpires) {
        let (rect, y0) = tower_top.unwrap_or_else(|| {
            let sw = snap((mu1 - mu0) * 0.2, 0.1, 0.3);
            let u0 = snap(mid(mu0, mu1) - sw / 2.0, 0.0, 1.0 - sw);
            let v0 = snap(mid(mv0, mv1) - sw / 2.0, 0.0, 1.0 - sw);
            (
                f.rect([u0, v0, u0 + sw, v0 + sw]),
                snap(main_eave, 0.0, 0.9),
            )
        });
        let mut s = Mass {
            rect,
            y0,
            h: top_of(Feature::Spire) - y0,
            plan: crate::parts::wall::Plan::Octagon,
            roof: Roof::Cone,
            pitch: Some(0.9),
            wall: Some(wall.darker(0.1)),
            roof_colour: b.roof_colour,
            storeys: Some(0),
            ..Mass::default()
        };
        s.h = snap(s.h, 0.05, 1.0 - y0);
        add(b, s);
    }
    if has(Feature::Clock) && !has(Feature::Tower) && !twin && !has(Feature::TwinSpires) {
        // A clock turret rising from the roof's front.
        let cw = snap((mu1 - mu0) * 0.2, 0.1, 0.25);
        let u0 = snap(mid(mu0, mu1) - cw / 2.0, 0.0, 1.0 - cw);
        let y0 = snap(main_eave, 0.0, 0.9);
        let mut t = mass(
            f,
            [u0, mv0, u0 + cw, mv0 + cw],
            snap(top_of(Feature::Clock) - y0, 0.05, 1.0 - y0),
        );
        t.y0 = y0;
        t.roof = pick(r, &[Roof::Hip, Roof::Cone]);
        t.pitch = Some(0.45);
        t.wall = Some(wall.darker(0.05));
        t.storeys = Some(0);
        t.emblem = Some(Emblem {
            shape: Shape::Disc,
            colour: pick(r, &[WHITE, GOLD]),
            at: [0.5, 0.45],
            size: 0.6,
        });
        add(b, t);
        if let Some(m) = b.masses.get_mut(main)
            && m.emblem.is_none()
        {
            // A second face on the main front, under the gable.
            m.emblem = Some(Emblem {
                shape: Shape::Disc,
                colour: WHITE,
                at: [0.5, 0.78],
                size: 0.2,
            });
            m.sign = None;
            m.symbol = None;
        }
    }
    // Thin fixtures stand from the ground through the roof.
    let thin = 0.05;
    if has(Feature::Chimney) {
        let u0 = pick(
            r,
            &[snap(mu0 + 0.05, 0.0, 0.95), snap(mu1 - 0.1, 0.0, 0.95)],
        );
        let v0 = snap(mv1 - 0.15, 0.0, 0.95);
        let mut c = mass(f, [u0, v0, u0 + thin, v0 + thin], top_of(Feature::Chimney));
        c.wall = Some(pick(r, &[DARK_RED, ROAD, DARK_WOOD]));
        c.storeys = Some(0);
        add(b, c);
    }
    if has(Feature::Mast) {
        let u0 = snap(mid(mu0, mu1) + 0.1, 0.0, 0.95);
        let v0 = snap(mid(mv0, mv1), 0.0, 0.95);
        // The mast's front and back must not lie in an overlapping body's front
        // or back plane: step it along `v` off any such plane, staying inside
        // the box and still intersecting the main body it rises through.
        let mast_top = top_of(Feature::Mast);
        let free = |cand: f32| {
            cand >= 0.0
                && cand + thin <= 1.0 + 1e-4
                && cand < mv1
                && mv0 < cand + thin
                && b.masses.iter().all(|m| {
                    let [ou0, ov0, ou1, ov1] = f.uv(m.rect);
                    ((ov0 - cand).abs() > 1e-4 && (ov1 - (cand + thin)).abs() > 1e-4)
                        || !(ou0 < u0 + thin && u0 < ou1)
                        || !(m.y0 < mast_top && 0.0 < m.y0 + m.h)
                        || m.wall.unwrap_or(b.wall) == ROAD
                })
        };
        let v0 = [
            v0,
            v0 - 0.05,
            v0 + 0.05,
            v0 - 0.1,
            v0 + 0.1,
            v0 - 0.15,
            v0 + 0.15,
        ]
        .into_iter()
        .map(|cand| snap(cand, 0.0, 1.0 - thin))
        .find(|&cand| free(cand))
        .unwrap_or(v0);
        let mut c = mass(f, [u0, v0, u0 + thin, v0 + thin], mast_top);
        c.wall = Some(ROAD);
        c.storeys = Some(0);
        add(b, c);
    }
    if has(Feature::Statue) {
        // A plinth on the roof's front, a figure on it.
        let pw = 0.15;
        let u0 = snap(mid(mu0, mu1) - pw / 2.0, 0.0, 0.85);
        let y0 = snap(main_top.min(main_eave + 0.05), 0.0, 0.85);
        let mut plinth = mass(f, [u0, mv0 + 0.05, u0 + pw, mv0 + 0.05 + pw], 0.05);
        plinth.y0 = y0;
        plinth.wall = Some(ROCK);
        plinth.storeys = Some(0);
        let colour = pick(r, &[GOLD, ROCK, GREEN]);
        let fy = y0 + 0.05;
        let mut figure = mass(
            f,
            [u0 + 0.05, mv0 + 0.1, u0 + 0.1, mv0 + 0.15],
            snap(top_of(Feature::Statue) - fy, 0.05, 1.0 - fy),
        );
        figure.y0 = fy;
        figure.roof = Roof::Cone;
        figure.pitch = Some(0.25);
        figure.wall = Some(colour);
        figure.roof_colour = Some(colour);
        figure.storeys = Some(0);
        add_all(b, vec![plinth, figure]);
    }
    if has(Feature::RoofSign) {
        let sw = snap((mu1 - mu0) * 0.6, 0.2, 0.8);
        let u0 = snap(mid(mu0, mu1) - sw / 2.0, 0.0, 1.0 - sw);
        let y0 = snap(main_top, 0.0, 0.9);
        let symbol = b
            .masses
            .iter()
            .find_map(|m| m.symbol)
            .unwrap_or(Symbol::Star);
        let mut sign = mass(
            f,
            [u0, mv0, u0 + sw, mv0 + 0.05],
            snap(top_of(Feature::RoofSign) - y0, 0.05, 1.0 - y0),
        );
        sign.y0 = y0;
        sign.wall = Some(ROAD);
        sign.storeys = Some(0);
        sign.sign = Some(pick(r, &[WHITE, GOLD, DARK_RED]));
        sign.sign_at = Some([0.02, 0.1, 0.98, 0.9]);
        sign.symbol = Some(symbol);
        add(b, sign);
    }
    if has(Feature::BladeSign) && !b.masses.iter().any(|m| m.bands.is_some()) {
        add(b, blade(f, r));
    }
    if has(Feature::Marquee)
        && let Some(m) = b.masses.get_mut(main)
        && m.awning.is_none()
    {
        m.awning = Some(Awning {
            colours: pick(
                r,
                &[vec![RED, WHITE], vec![GOLD, DARK_RED], vec![BLUE, WHITE]],
            ),
            stripes: 6,
            depth: 0.2,
            at: 0.5,
        });
        m.door.get_or_insert(ASPHALT);
    }
    let widest = b
        .masses
        .iter()
        .enumerate()
        .filter(|(_, m)| !fixture(f, m))
        .map(|(k, m)| (k, (m.rect[2] - m.rect[0]) * (m.rect[3] - m.rect[1])))
        .fold(None, |best: Option<(usize, f32)>, (k, a)| match best {
            Some((_, b)) if b >= a => best,
            _ => Some((k, a)),
        })
        .map_or(main, |(k, _)| k);
    if has(Feature::ChequerRoof)
        && let Some(m) = b.masses.get_mut(widest)
    {
        m.roof = Roof::Flat;
        m.pitch = None;
        m.roof_bands = Some(Bands {
            colours: pick(
                r,
                &[
                    vec![DARK_BLUE, WHITE],
                    vec![GOLD, DARK_WOOD],
                    vec![GREEN, SAND],
                ],
            ),
            n: pick(r, &[4, 5, 8]),
            across: Axis::X,
            check: true,
            rows: 0,
        });
    }
}

/// Sets the body `k` back to about half its footprint, centred, on a wider shoulder of its own
/// footprint, so a tower's top is about as wide as a game tower's; a body that is narrow already,
/// not a plain rectangle or short is left alone.
fn set_back_top(b: &mut BuildingParams, k: usize, r: &mut Rng) {
    let Some(m) = b.masses.get(k) else {
        return;
    };
    let [x0, z0, x1, z1] = m.rect;
    if m.plan != crate::parts::wall::Plan::Rect
        || x1 - x0 < 0.5
        || z1 - z0 < 0.5
        || m.h < 0.5
        || b.masses.len() >= MASSES_MAX
    {
        return;
    }
    let share = grid(r, 0.5, 0.6);
    let nx0 = snap(x0 + (x1 - x0) * (1.0 - share) / 2.0, 0.0, 1.0);
    let nx1 = snap(x1 - (x1 - x0) * (1.0 - share) / 2.0, 0.0, 1.0);
    let nz0 = snap(z0 + (z1 - z0) * (1.0 - share) / 2.0, 0.0, 1.0);
    let nz1 = snap(z1 - (z1 - z0) * (1.0 - share) / 2.0, 0.0, 1.0);
    if nx1 - nx0 < 0.1 || nz1 - nz0 < 0.1 {
        return;
    }
    let mut shoulder = m.clone();
    let cut = snap(m.h * 0.3, 0.05, m.h - 0.1);
    shoulder.h = cut;
    shoulder.roof = Roof::Flat;
    shoulder.pitch = None;
    shoulder.wall = Some(m.wall.unwrap_or(b.wall).darker(0.08));
    shoulder.storeys = m.storeys.map(|n| (n * 3).div_ceil(10));
    shoulder.emblem = None;
    shoulder.sign = None;
    shoulder.symbol = None;
    shoulder.text = None;
    let Some(m) = b.masses.get_mut(k) else {
        return;
    };
    m.rect = [nx0, nz0, nx1, nz1];
    m.y0 += cut;
    m.h -= cut;
    m.door = None;
    m.sign = None;
    m.symbol = None;
    m.storeys = m.storeys.map(|n| (n * 7).div_ceil(10));
    b.masses.push(shoulder);
}

/// Adds `m` to `b` while it holds fewer than [`MASSES_MAX`] masses; a feature past the cap is
/// dropped, so every row the schema accepts builds.
fn add(b: &mut BuildingParams, m: Mass) {
    add_all(b, vec![m]);
}

/// Adds all of `ms` (one feature's masses) to `b`, or none when they do not all fit under
/// [`MASSES_MAX`]; returns whether they were added.
fn add_all(b: &mut BuildingParams, ms: Vec<Mass>) -> bool {
    if b.masses.len() + ms.len() > MASSES_MAX {
        return false;
    }
    b.masses.extend(ms);
    true
}

/// An upright sign standing from the front, lit in bands.
fn blade(f: Frame, r: &mut Rng) -> Mass {
    let bw = grid(r, 0.05, 0.1);
    // At a corner, clear of the door and the marquee.
    let u0 = pick(r, &[0.0, 0.05, 0.95 - bw, 1.0 - bw]);
    let u0 = snap(u0, 0.0, 1.0 - bw);
    let mut blade = mass(f, [u0, 0.0, u0 + bw, 0.1], 1.0);
    blade.wall = Some(pick(r, &[DARK_RED, DARK_BLUE, ASPHALT]));
    blade.bands = Some(Bands {
        colours: vec![GOLD, pick(r, &[RED, WHITE, ORANGE])],
        n: pick(r, &[5, 7, 9]),
        across: Axis::Y,
        check: false,
        rows: 0,
    });
    blade.storeys = Some(0);
    blade
}

/// The design's random streams, one per aspect, so a change to one never reshuffles another.
struct Streams {
    plan: Rng,
    roof: Rng,
    tone: Rng,
    sign: Rng,
}

/// A design with walls `wall`, roofs `roof`, windows `windows` and these masses.
fn params(
    wall: Colour,
    roof: Colour,
    windows: Option<Colour>,
    masses: Vec<Mass>,
) -> BuildingParams {
    BuildingParams {
        wall,
        roof_colour: Some(roof),
        windows,
        storeys: 1,
        front: Side::S,
        masses,
        open_under: false,
        fine_plan: false,
    }
}

fn warehouse(f: Frame, three_bays: bool, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (SAND, ASPHALT),
            (ROCK, DARK_RED),
            (WOOD, ROAD),
            (WHITE, DARK_BLUE),
            (DIRT, DARK_RED),
            (DARK_RED, ROAD),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.1));
    let shed_roof = pick(
        &mut r.roof,
        &[Roof::Gable, Roof::Barrel, Roof::Gable, Roof::Shed],
    );
    let ridge_along = r.roof.chance(0.5);
    let door = wall.darker(0.45);
    // Drawn for either form, so both take the same later draws.
    let base = pick(&mut r.plan, &[0, 1, 2]);
    let mut masses = if three_bays {
        three_bay_sheds(f, door, r)
    } else {
        let mut masses = Vec::new();
        match base {
            // One shed.
            0 => masses.push(mass(f, [0.0, 0.0, 1.0, 1.0], 1.0)),
            // Two bays side by side, one lower.
            1 => {
                let m = grid(&mut r.plan, 0.4, 0.6);
                let low = grid(&mut r.plan, 0.7, 0.9);
                let (a, b) = if r.plan.chance(0.5) {
                    (1.0, low)
                } else {
                    (low, 1.0)
                };
                masses.push(mass(f, [0.0, 0.0, m, 1.0], a));
                masses.push(mass(f, [m, 0.0, 1.0, 1.0], b));
            }
            // A shed with a low office at a front corner.
            _ => {
                let a = grid(&mut r.plan, 0.2, 0.35);
                let depth = grid(&mut r.plan, 0.3, 0.5);
                let left = r.plan.chance(0.5);
                let (o, s) = if left {
                    ([0.0, 0.0, a, depth], [a, 0.0, 1.0, 1.0])
                } else {
                    ([1.0 - a, 0.0, 1.0, depth], [0.0, 0.0, 1.0 - a, 1.0])
                };
                masses.push(mass(f, s, 1.0));
                let mut office = mass(f, o, grid(&mut r.plan, 0.4, 0.6));
                office.wall = Some(pick(&mut r.tone, &[WHITE, SAND, ROCK]));
                office.windows = Some(ASPHALT);
                office.door = Some(ASPHALT);
                masses.push(office);
            }
        }
        for m in masses.iter_mut().filter(|m| m.windows.is_none()) {
            m.roof = shed_roof;
            m.ridge = Some(f.ridge(ridge_along));
            m.low = Some(f.back());
            m.pitch = Some(r.roof.range(0.2, 0.35));
            m.door = Some(door);
            m.door_at = Some([0.3, 0.7, r.plan.range(0.45, 0.6)]);
            m.storeys = Some(0);
        }
        masses
    };
    if let Some(m) = masses.first_mut()
        && r.sign.chance(0.6)
    {
        m.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, ASPHALT]));
        m.symbol = Some(Symbol::Crate);
        m.sign_at = Some([0.62, 0.62, 0.9, 0.8]);
    }
    params(wall, roof, None, masses)
}

/// Three gabled shops with awnings across the front half of a paved lot, the yard last.
fn three_bay_sheds(f: Frame, door: Colour, r: &mut Streams) -> Vec<Mass> {
    let mut yard = mass(f, [0.0, 0.0, 1.0, 1.0], 0.05);
    yard.roof = Roof::Flat;
    yard.wall = Some(ROAD);
    yard.roof_colour = Some(ASPHALT);
    yard.storeys = Some(0);
    yard.open_ground = true;
    let mut masses = Vec::new();
    let bays = [
        (0.0, 0.35, GREEN),
        (0.35, 0.65, GOLD),
        (0.65, 1.0, DARK_BLUE),
    ];
    for (u0, u1, ink) in bays {
        let mut shed = mass(f, [u0, 0.0, u1, 0.5], 0.95);
        shed.y0 = 0.05;
        shed.roof = Roof::Gable;
        shed.ridge = Some(f.ridge(false));
        shed.pitch = Some(grid(&mut r.roof, 0.2, 0.35));
        shed.door = Some(door);
        shed.door_at = Some([0.3, 0.7, r.plan.range(0.45, 0.6)]);
        shed.storeys = Some(0);
        shed.awning = Some(Awning {
            colours: vec![ink, WHITE],
            stripes: 4,
            depth: 0.25,
            at: 0.9,
        });
        masses.push(shed);
    }
    masses.push(yard);
    masses
}

fn town_hall(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WHITE, DARK_RED),
            (SAND, ASPHALT),
            (ROCK, DARK_BLUE),
            (DIRT, DARK_WOOD),
            (WHITE, GREEN),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let h = site.size[1];
    let wing_h = grid(&mut r.plan, 0.5, 0.75);
    let centre_roof = pick(&mut r.roof, &[Roof::Gable, Roof::Hip, Roof::Cone]);
    let wing_roof = pick(&mut r.roof, &[Roof::Hip, Roof::Flat, Roof::Gable]);
    let mut masses = Vec::new();
    let centre = if r.plan.chance(0.5) {
        // Wings either side of a taller centre.
        let c = grid(&mut r.plan, 0.15, 0.25);
        let back = grid(&mut r.plan, 0.05, 0.2);
        let mut wing = mass(f, [0.0, back, 1.0, 1.0], wing_h);
        wing.roof = wing_roof;
        wing.ridge = Some(f.ridge(true));
        masses.push(wing);
        let mut centre = mass(f, [0.5 - c, 0.0, 0.5 + c, 1.0], 1.0);
        centre.ridge = Some(f.ridge(false));
        centre
    } else {
        // A long hall behind a front tower.
        let depth = grid(&mut r.plan, 0.25, 0.4);
        let mut hall = mass(f, [0.0, depth, 1.0, 1.0], wing_h);
        hall.roof = wing_roof;
        hall.ridge = Some(f.ridge(true));
        masses.push(hall);
        let c = grid(&mut r.plan, 0.1, 0.2);
        let off = grid(&mut r.plan, 0.0, 0.5) - 0.25;
        let mut tower = mass(
            f,
            [
                snap(0.5 + off - c, 0.0, 1.0),
                0.0,
                snap(0.5 + off + c, 0.0, 1.0),
                depth + 0.1,
            ],
            1.0,
        );
        tower.ridge = Some(f.ridge(false));
        tower
    };
    let mut centre = centre;
    centre.roof = centre_roof;
    centre.door = Some(DARK_WOOD);
    if r.sign.chance(0.75) {
        centre.emblem = Some(Emblem {
            shape: Shape::Disc,
            colour: pick(&mut r.sign, &[WHITE, GOLD]),
            at: [0.5, 0.75],
            size: 0.16,
        });
    } else {
        centre.sign = Some(pick(&mut r.sign, &[GOLD, ASPHALT]));
        centre.symbol = Some(Symbol::Columns);
        centre.sign_at = Some([0.3, 0.62, 0.7, 0.82]);
    }
    centre.storeys = Some(storeys(h * 0.7));
    masses.push(centre);
    let mut p = params(wall, roof, Some(ASPHALT), masses);
    p.storeys = storeys(h * wing_h * 0.75);
    p
}

fn theatre(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let wall = pick(&mut r.tone, &[DARK_RED, RED, WOOD, DARK_WOOD]);
    let front_wall = pick(&mut r.tone, &[SAND, GOLD, DIRT, ROCK, DARK_RED]);
    let marquee = pick(
        &mut r.tone,
        &[
            vec![RED, WHITE],
            vec![GOLD, DARK_RED],
            vec![BLUE, WHITE],
            vec![ORANGE, WHITE],
        ],
    );
    let [across, _] = f.span(site.size);
    let mut masses = Vec::new();
    // The lobby front steps one grid step back from the blade fin's front, so
    // their differently coloured faces never share the box's front plane.
    let lobby_tall = r.plan.chance(0.5);
    let depth = grid(&mut r.plan, 0.25, 0.4);
    let hall_roof = pick(&mut r.roof, &[Roof::Flat, Roof::Barrel, Roof::Gable]);
    if lobby_tall {
        // A tall lit front before a lower auditorium.
        let inset = grid(&mut r.plan, 0.0, 0.15);
        let mut hall = mass(
            f,
            [inset, depth, 1.0 - inset, 1.0],
            grid(&mut r.plan, 0.6, 0.85),
        );
        hall.roof = hall_roof;
        hall.ridge = Some(f.ridge(false));
        masses.push(hall);
        let mut lobby = mass(f, [0.0, 0.05, 1.0, depth], grid(&mut r.plan, 0.7, 0.9));
        lobby.wall = Some(front_wall);
        masses.push(lobby);
    } else {
        // A low lobby before a tall fly tower.
        let inset = grid(&mut r.plan, 0.05, 0.2);
        let mut hall = mass(f, [inset, depth - 0.05, 1.0 - inset, 1.0], 1.0);
        hall.roof = hall_roof;
        hall.ridge = Some(f.ridge(false));
        masses.push(hall);
        let mut lobby = mass(f, [0.0, 0.05, 1.0, depth], grid(&mut r.plan, 0.45, 0.65));
        lobby.wall = Some(front_wall);
        masses.push(lobby);
    }
    if let Some(lobby) = masses.last_mut() {
        lobby.door = Some(ASPHALT);
        lobby.door_at = Some([0.35, 0.65, 0.4]);
        lobby.awning = Some(Awning {
            colours: marquee,
            stripes: 6,
            depth: 0.25,
            at: 0.5,
        });
        lobby.sign = Some(pick(&mut r.sign, &[ASPHALT, DARK_RED, DARK_BLUE]));
        lobby.symbol = Some(Symbol::Star);
        lobby.ink = Some(GOLD);
        lobby.sign_at = Some(if across > 12.0 {
            [0.15, 0.68, 0.85, 0.95]
        } else {
            [0.1, 0.66, 0.9, 0.95]
        });
    }
    masses.push(blade(f, &mut r.sign));
    params(wall, ASPHALT, None, masses)
}

fn store(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let wall = pick(&mut r.tone, &[WHITE, SAND, DIRT, ROCK, BLUE, WOOD]);
    let roof = pick(&mut r.tone, &[ASPHALT, ROAD, DARK_RED]);
    let awnings = [
        vec![RED, WHITE],
        vec![GREEN, WHITE],
        vec![DARK_BLUE, WHITE],
        vec![ORANGE, WHITE],
        vec![GOLD],
    ];
    let h = site.size[1];
    let mut masses = Vec::new();
    let mut fronts = 1;
    match pick(&mut r.plan, &[0, 1, 2]) {
        0 => masses.push(mass(f, [0.0, 0.0, 1.0, 1.0], 1.0)),
        1 => {
            // Two shops side by side.
            fronts = 2;
            let m = grid(&mut r.plan, 0.4, 0.6);
            let low = grid(&mut r.plan, 0.7, 0.9);
            masses.push(mass(f, [0.0, 0.0, m, 1.0], 1.0));
            let mut b = mass(f, [m, 0.0, 1.0, 1.0], low);
            b.wall = Some(pick(&mut r.tone, &[WHITE, SAND, DIRT, ROCK]));
            masses.push(b);
        }
        _ => {
            // A shop before a taller stockroom.
            let depth = grid(&mut r.plan, 0.45, 0.65);
            let inset = grid(&mut r.plan, 0.05, 0.2);
            masses.push(mass(
                f,
                [0.0, 0.0, 1.0, depth],
                grid(&mut r.plan, 0.6, 0.85),
            ));
            let mut back = mass(f, [inset, depth - 0.05, 1.0 - inset, 1.0], 1.0);
            back.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Gable]);
            back.ridge = Some(f.ridge(true));
            masses.push(back);
        }
    }
    let symbol = pick(&mut r.sign, &[Symbol::Cart, Symbol::Cart, Symbol::Cup]);
    for m in masses.iter_mut().take(fronts) {
        m.door = Some(wall.darker(0.5));
        m.awning = Some(Awning {
            colours: pick(&mut r.tone, &awnings),
            stripes: 6,
            depth: 0.2,
            at: 0.55,
        });
        m.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED, DARK_BLUE]));
        m.symbol = Some(symbol);
    }
    let mut p = params(wall, roof, Some(ASPHALT), masses);
    p.storeys = storeys(h * 0.8);
    p
}

fn hotel(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (WHITE, ASPHALT),
            (SAND, DARK_RED),
            (ROCK, DARK_BLUE),
            (DIRT, ASPHALT),
            (BLUE, ROAD),
        ],
    );
    let h = site.size[1];
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let mut masses = Vec::new();
    let tower_roof = pick(&mut r.roof, &[Roof::Flat, Roof::Hip, Roof::Flat]);
    if r.plan.chance(0.55) {
        // A slab on a podium.
        let base = grid(&mut r.plan, 0.15, 0.3);
        let mut podium = mass(f, [0.0, 0.0, 1.0, 1.0], base);
        podium.wall = Some(wall.darker(0.15));
        podium.storeys = Some(1);
        podium.door = Some(ASPHALT);
        podium.awning = Some(Awning {
            colours: vec![pick(&mut r.tone, &[DARK_RED, DARK_BLUE, GREEN])],
            stripes: 1,
            depth: 0.12,
            at: 0.6,
        });
        let du = grid(&mut r.plan, 0.0, 0.2);
        let dv = grid(&mut r.plan, 0.1, 0.35);
        let mut slab = mass(f, [du, dv, 1.0 - du, 1.0], 1.0 - base);
        slab.y0 = base;
        slab.roof = tower_roof;
        slab.storeys = Some(storeys(h * (1.0 - base)));
        slab.sign = Some(pick(&mut r.sign, &[ASPHALT, DARK_RED, GOLD]));
        slab.symbol = Some(Symbol::Bed);
        slab.sign_at = Some([0.3, 0.86, 0.7, 0.98]);
        masses.push(podium);
        masses.push(slab);
    } else {
        // Two wings in an L.
        let a = grid(&mut r.plan, 0.35, 0.55);
        let b = grid(&mut r.plan, 0.3, 0.5);
        let mut front = mass(f, [0.0, 0.0, 1.0, a], 1.0);
        front.roof = tower_roof;
        front.ridge = Some(f.ridge(true));
        front.door = Some(ASPHALT);
        front.sign = Some(pick(&mut r.sign, &[ASPHALT, DARK_RED, GOLD]));
        front.symbol = Some(Symbol::Bed);
        front.sign_at = Some([0.35, 0.86, 0.65, 0.98]);
        let left = r.plan.chance(0.5);
        let wing_uv = if left {
            [0.0, a, b, 1.0]
        } else {
            [1.0 - b, a, 1.0, 1.0]
        };
        let wing_h = grid(&mut r.plan, 0.55, 0.9);
        let mut wing = mass(f, wing_uv, wing_h);
        wing.roof = tower_roof;
        wing.storeys = Some(storeys(h * wing_h));
        masses.push(front);
        masses.push(wing);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h);
    p
}

fn low_block(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (ROCK, ROAD),
            (SAND, DIRT),
            (WHITE, ROCK),
            (DIRT, WOOD),
            (WHITE, ROAD),
            (WOOD, ASPHALT),
        ],
    );
    let h = site.size[1];
    let mut masses = Vec::new();
    let bodies = pick(&mut r.plan, &[1, 2, 2, 3]);
    let mut cut = 0.0;
    let mut first_end = 1.0;
    for k in 0..bodies {
        let end = if k + 1 == bodies {
            1.0
        } else {
            grid(&mut r.plan, cut + 0.25, cut + 0.6).min(0.8)
        };
        let tall = if k == 0 {
            1.0
        } else {
            grid(&mut r.plan, 0.55, 1.0)
        };
        let back = if k == 0 {
            0.0
        } else {
            grid(&mut r.plan, 0.0, 0.2)
        };
        let mut m = mass(f, [cut, back, end, 1.0], tall);
        if k > 0 {
            m.wall = Some(wall.darker(r.tone.range(0.05, 0.2)));
        }
        masses.push(m);
        if k == 0 {
            first_end = end;
        }
        cut = end;
    }
    if r.plan.chance(0.4) && masses.len() < 4 {
        // A plant room on the roof.
        let base = grid(&mut r.plan, 0.65, 0.8);
        if let Some(first) = masses.first_mut() {
            first.h = base;
        }
        let u1 = snap(first_end * 0.6, 0.1, 0.6);
        let mut plant = mass(
            f,
            [snap(first_end * 0.15, 0.0, 0.3), 0.3, u1, 0.7],
            1.0 - base,
        );
        plant.y0 = base;
        plant.wall = Some(ROAD);
        plant.storeys = Some(0);
        masses.push(plant);
    }
    if let Some(m) = masses.first_mut() {
        m.door = Some(ASPHALT);
        if r.sign.chance(0.35) {
            m.sign = Some(pick(&mut r.sign, &[WHITE, ASPHALT]));
            m.symbol = Some(Symbol::Gear);
            m.sign_at = Some([0.65, 0.66, 0.92, 0.9]);
        }
    }
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE, ROAD]);
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.9);
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::{DESIGN_MASSES, check_up_to};
    use crate::model::FitMode;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::{CheckOpts, check_recipe, check_rows, recipe_case, toml_row};

    const ROWS: [&str; 4] = [
        r#"{ kind = "warehouse" }"#,
        r#"{ kind = "house", style = "victorian", features = ["chimney", "marquee"] }"#,
        r#"{ kind = "theatre", front = "e", features = ["marquee", "blade_sign"] }"#,
        r#"{ kind = "castle", style = "classical", features = ["twin_towers", "clock"] }"#,
    ];

    const KINDS: &[Kind] = &[
        Kind::Warehouse,
        Kind::TownHall,
        Kind::Watermill,
        Kind::TerraceHotel,
        Kind::FrontHotel,
        Kind::Jail,
        Kind::Inn,
        Kind::TowerHotel,
        Kind::Theatre,
        Kind::Store,
        Kind::Hotel,
        Kind::LowBlock,
        Kind::Office,
        Kind::Tower,
        Kind::CityBlock,
        Kind::Compound,
        Kind::Station,
        Kind::Hospital,
        Kind::Barn,
        Kind::Hangar,
        Kind::Church,
        Kind::OpenShed,
        Kind::Pavilion,
        Kind::Silo,
        Kind::Tent,
        Kind::Bar,
        Kind::Firehouse,
        Kind::ArcadeHall,
        Kind::StorefrontRow,
        Kind::House,
        Kind::Cottages,
        Kind::HousePair,
        Kind::Shopfront,
        Kind::Cafe,
        Kind::Hut,
        Kind::Outhouse,
        Kind::Salon,
        Kind::Castle,
        Kind::FastFood,
        Kind::BigBox,
        Kind::Saloon,
        Kind::Roadhouse,
        Kind::ArrowStore,
        Kind::Supermarket,
        Kind::TwinBlock,
        Kind::Kiosk,
        Kind::Soundstage,
        Kind::PoliceStation,
        Kind::Factory,
        Kind::Depot,
        Kind::StiltHuts,
        Kind::Pier,
        Kind::NotchedOffice,
        Kind::CourtOffice,
        Kind::Turret,
        Kind::Plant,
        Kind::CarWash,
        Kind::Laundromat,
        Kind::SetbackTower,
        Kind::Lodge,
        Kind::TwinPavilion,
        Kind::Studio,
        Kind::Pharmacy,
        Kind::GasStation,
        Kind::WorksYard,
        Kind::IndustrialBlock,
        Kind::RampHall,
        Kind::TowerYard,
        Kind::PlainBlock,
        Kind::CornerShop,
    ];

    /// The authored one-off building variants, fixed by kind rather than varied by seed.
    const FIXED_KINDS: &[Kind] = &[
        Kind::HousePair,
        Kind::Kiosk,
        Kind::CarWash,
        Kind::Laundromat,
        Kind::Plant,
        Kind::SetbackTower,
        Kind::Lodge,
        Kind::TwinPavilion,
        Kind::Studio,
        Kind::Outhouse,
        Kind::Salon,
        Kind::Pharmacy,
        Kind::GasStation,
        Kind::WorksYard,
        Kind::IndustrialBlock,
        Kind::RampHall,
        Kind::TowerYard,
        Kind::PlainBlock,
        Kind::CornerShop,
        Kind::BigBox,
        Kind::Saloon,
        Kind::Roadhouse,
        Kind::FastFood,
        Kind::ArrowStore,
        Kind::Supermarket,
        Kind::TwinBlock,
        Kind::Watermill,
        Kind::TerraceHotel,
        Kind::FrontHotel,
        Kind::Hospital,
        Kind::Jail,
        Kind::Inn,
        Kind::TowerHotel,
    ];

    #[test]
    fn the_wedge_top_falls_to_one_side() {
        let site = Site {
            size: [13.5, 30.0, 9.0],
            seed: 9,
            budget: 2000,
        };
        let p: KindParams =
            toml_row(r#"{ kind = "tower", style = "modern", features = ["wedge_top"] }"#)
                .try_into()
                .unwrap();
        let d = design(&p, &site);
        let top = d
            .masses
            .iter()
            .find(|m| m.roof == Roof::Shed)
            .expect("a sloped top");
        assert_eq!(top.low, Some(Side::E));
        let share = top.pitch.unwrap() * top.h;
        assert!((share - 1.0 / 6.0).abs() < 1e-3, "{share}");
        assert!((top.y0 + top.h - 1.0).abs() < 1e-4);
    }

    #[test]
    fn a_deep_eaves_house_keeps_walls_out_of_the_outer_ring_below_the_roof() {
        let site = Site {
            size: [4.44, 2.96, 5.94],
            seed: 0,
            budget: 2000,
        };
        let p: KindParams = toml_row(r#"{ kind = "house", features = ["deep_eaves"] }"#)
            .try_into()
            .unwrap();
        let mut m = Model::new();
        Building::build(&p, &site, &mut m);
        let mesh = m.finish_with(site.size, FitMode::Exact);
        assert!(!mesh.triangles.is_empty(), "the house draws");
        let mut below = 0;
        for (tri, _) in &mesh.triangles {
            for v in tri {
                if v[1] / site.size[1] >= 0.7 {
                    continue;
                }
                below += 1;
                let nx = v[0] / site.size[0] + 0.5;
                let nz = v[2] / site.size[2] + 0.5;
                assert!(
                    (0.15 - 1e-4..=0.85 + 1e-4).contains(&nx)
                        && (0.15 - 1e-4..=0.85 + 1e-4).contains(&nz),
                    "vertex {v:?} below the roof lies in the outer ring at ({nx}, {nz})"
                );
            }
        }
        assert!(below > 0, "walls below the roof were checked");
    }

    const STYLES: [Option<Style>; 8] = [
        None,
        Some(Style::Classical),
        Some(Style::Victorian),
        Some(Style::ArtDeco),
        Some(Style::Modern),
        Some(Style::Industrial),
        Some(Style::Rustic),
        Some(Style::Western),
    ];

    const FEATURES: [Feature; 24] = [
        Feature::Lawn,
        Feature::Plaza,
        Feature::TwinTowers,
        Feature::TwinSpires,
        Feature::RoofSign,
        Feature::Clock,
        Feature::Tower,
        Feature::Spire,
        Feature::Chimney,
        Feature::Mast,
        Feature::Statue,
        Feature::BladeSign,
        Feature::Marquee,
        Feature::ChequerRoof,
        Feature::PyramidTop,
        Feature::NarrowTop,
        Feature::WedgeTop,
        Feature::OpenFront,
        Feature::Street,
        Feature::DeepEaves,
        Feature::CornerSpire,
        Feature::EngineBays,
        Feature::Parasols,
        Feature::HedgedWalk,
    ];

    /// Feature sets: none, each alone, every pair, and some threes.
    fn feature_sets() -> Vec<Vec<Feature>> {
        let mut sets = vec![Vec::new()];
        sets.extend(FEATURES.iter().map(|x| vec![*x]));
        for (i, a) in FEATURES.iter().enumerate() {
            for b in FEATURES.iter().skip(i + 1) {
                sets.push(vec![*a, *b]);
            }
        }
        sets.push(vec![Feature::Tower, Feature::Clock, Feature::Spire]);
        sets.push(vec![Feature::Clock, Feature::Chimney, Feature::Statue]);
        sets.push(vec![Feature::Mast, Feature::BladeSign, Feature::Marquee]);
        sets.push(vec![Feature::TwinTowers, Feature::Clock, Feature::Mast]);
        sets.push(vec![
            Feature::Statue,
            Feature::RoofSign,
            Feature::ChequerRoof,
        ]);
        sets
    }

    #[test]
    fn kinds_fill_their_box_within_budget_and_repeat() {
        let cases = [
            recipe_case("warehouse", ROWS[0]),
            recipe_case("house", ROWS[1]),
            recipe_case("theatre", ROWS[2]),
        ];
        check_recipe::<Building>(
            &cases,
            &[(20, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn building_port_samples_fill_their_box_within_budget_and_repeat() {
        let cases = [
            recipe_case("city block", r#"{ kind = "city_block" }"#),
            recipe_case(
                "hangar",
                r#"{ kind = "hangar", front = "e", features = ["open_front"] }"#,
            ),
            recipe_case(
                "church with twin spires",
                r#"{ kind = "church", front = "s", features = ["twin_spires"] }"#,
            ),
        ];
        check_recipe::<Building>(
            &cases,
            &[(20, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn twin_spires_flank_the_church_entrance() {
        let site = Site {
            size: [18.0, 27.0, 31.0],
            seed: 31,
            budget: 400,
        };
        let p: KindParams = toml_row(r#"{ kind = "church", features = ["twin_spires"] }"#)
            .try_into()
            .unwrap();
        let d = design(&p, &site);
        assert_eq!(design(&p, &site), d, "a church with twin spires repeats");
        let frame = Frame { front: d.front };
        let nave_mass = &d.masses[0];
        let nave = frame.uv(nave_mass.rect);
        // The nave comes down to half so the spires stand tall over it.
        let nave_top = nave_mass.y0 + nave_mass.h;
        assert!(
            (nave_top - 0.5).abs() < 1e-4,
            "the nave is scaled to 0.5 under the spires, at {nave_top}"
        );
        let towers: Vec<_> = d.masses.iter().filter(|m| m.roof == Roof::Cone).collect();
        assert_eq!(towers.len(), 2);
        let left = frame.uv(towers[0].rect);
        let right = frame.uv(towers[1].rect);
        assert!(left[0] < nave[0] && right[2] > nave[2]);
        assert!(left[2] <= nave[0] + 1e-4 && right[0] >= nave[2] - 1e-4);
        let church_roof = nave_mass.roof_colour.or(d.roof_colour).unwrap_or(ASPHALT);
        for tower in &towers {
            assert_eq!(tower.plan, crate::parts::wall::Plan::Octagon);
            assert!(tower.y0 == 0.0 && (tower.h - 1.0).abs() < 1e-4);
            let spire = tower.h * tower.pitch.expect("a spire pitch");
            assert!(spire > 0.3, "a tall spire, {spire} of the box");
            assert!(
                tower.h - spire > nave_top,
                "the spire starts above the nave"
            );
            assert!(tower.blank && tower.door.is_none(), "a plain tower");
            assert_eq!(
                tower.roof_colour,
                Some(church_roof),
                "twin-spire cones inherit the church roof colour"
            );
        }
        // The entrance reads cleanly: the door's head is below the window sill
        // (0.38 of the wall) and the diamond is above the window head (0.78).
        let door = nave_mass.door_at.expect("the nave has a door");
        assert!(door[2] < 0.38, "the door head {door:?} clears the sill");
        assert!((0.35..=0.65).contains(&door[0]) && door[0] < 0.5 && door[1] > 0.5);
        let diamond = nave_mass.emblem.expect("the nave has a diamond");
        assert_eq!(diamond.shape, Shape::Diamond);
        assert!(
            diamond.at[1] - diamond.size / 2.0 > 0.78,
            "the diamond at {:?} clears the window head",
            diamond.at
        );
        assert!(
            diamond.at[1] + diamond.size / 2.0 <= 1.0,
            "the diamond stays under the gable eave"
        );
        // Both aisles run to the back wall: no cut-off notch at the rear.
        for aisle in d.masses.iter().skip(1).take(2) {
            let uv = frame.uv(aisle.rect);
            assert!(
                (uv[3] - 1.0).abs() < 1e-4,
                "an aisle reaches the back: {uv:?}"
            );
        }
    }

    #[test]
    fn a_plain_church_keeps_the_clear_entrance() {
        let site = Site {
            size: [18.0, 27.0, 31.0],
            seed: 31,
            budget: 2000,
        };
        let p: KindParams = toml_row(r#"{ kind = "church" }"#).try_into().unwrap();
        let d = design(&p, &site);
        assert_eq!(design(&p, &site), d, "a plain church repeats");
        check_up_to(&d, DESIGN_MASSES).unwrap();
        let nave = &d.masses[0];
        assert_eq!(nave.door_at, Some([0.35, 0.65, 0.35]));
        let diamond = nave.emblem.expect("the nave has a diamond");
        assert!(diamond.at[1] - diamond.size / 2.0 > 0.78);
        assert!(diamond.at[1] + diamond.size / 2.0 <= 1.0);
        let frame = Frame { front: d.front };
        for aisle in d.masses.iter().skip(1) {
            assert!((frame.uv(aisle.rect)[3] - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn landmark_kinds_fill_their_box_within_budget_and_repeat() {
        let cases = [
            recipe_case("domed-hall", r#"{ kind = "domed_hall" }"#),
            recipe_case("spired-hall", r#"{ kind = "spired_hall" }"#),
            recipe_case("rotunda", r#"{ kind = "rotunda" }"#),
        ];
        check_recipe::<Building>(
            &cases,
            &[(20, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn landmark_kinds_design_valid_buildings() {
        for kind in [Kind::DomedHall, Kind::SpiredHall, Kind::Rotunda] {
            for size in [
                [10.0, 3.0, 6.0],
                [6.0, 3.0, 10.0],
                [39.0, 15.0, 13.0],
                [20.0, 50.0, 20.0],
            ] {
                let p = KindParams {
                    kind,
                    front: None,
                    style: None,
                    features: Vec::new(),
                    at: None,
                    second: None,
                };
                let site = Site {
                    size,
                    seed: 0,
                    budget: 2000,
                };
                check_up_to(&design(&p, &site), DESIGN_MASSES)
                    .unwrap_or_else(|e| panic!("{kind:?} {size:?}: {e}"));
            }
        }
    }

    /// The house and lot rows' `params` (#2520, #3083).
    const HOUSE_LOT_ROWS: [&str; 25] = [
        r#"{ kind = "barn" }"#,
        r#"{ kind = "barn", features = ["lawn"] }"#,
        r#"{ kind = "cottages", features = ["lawn"] }"#,
        r#"{ kind = "house" }"#,
        r#"{ kind = "house", features = ["chimney"] }"#,
        r#"{ kind = "house", features = ["lawn", "plaza"] }"#,
        r#"{ kind = "house", features = ["lawn"] }"#,
        r#"{ kind = "house", features = ["plaza"] }"#,
        r#"{ kind = "house", style = "classical", features = ["chimney"] }"#,
        r#"{ kind = "house", style = "modern" }"#,
        r#"{ kind = "house", style = "rustic", features = ["lawn"] }"#,
        r#"{ kind = "house", style = "victorian", features = ["chimney"] }"#,
        r#"{ kind = "hut", style = "modern" }"#,
        r#"{ kind = "kiosk" }"#,
        r#"{ kind = "low_block" }"#,
        r#"{ kind = "low_block", front = "n" }"#,
        r#"{ kind = "low_block", features = ["chequer_roof"] }"#,
        r#"{ kind = "low_block", features = ["lawn", "tower"] }"#,
        r#"{ kind = "low_block", features = ["lawn"] }"#,
        r#"{ kind = "low_block", features = ["plaza"] }"#,
        r#"{ kind = "low_block", style = "industrial" }"#,
        r#"{ kind = "low_block", style = "industrial", features = ["lawn"] }"#,
        r#"{ kind = "warehouse" }"#,
        r#"{ kind = "warehouse", style = "industrial", features = ["roof_sign"] }"#,
        r#"{ kind = "warehouse", style = "rustic", features = ["marquee"] }"#,
    ];

    #[test]
    fn house_and_lot_rows_fill_their_box_within_budget_and_repeat() {
        let cases: Vec<_> = HOUSE_LOT_ROWS.iter().map(|t| recipe_case(t, t)).collect();
        check_recipe::<Building>(
            &cases,
            &[(20, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// Every distinct `params` of the hangar, barn and church rows (#2522); its three samples have
    /// their own test above.
    const BUILDING_PORT_ROWS: [&str; 28] = [
        r#"{ kind = "barn", front = "w" }"#,
        r#"{ kind = "barn", front = "e", features = ["lawn"] }"#,
        r#"{ kind = "barn", front = "e" }"#,
        r#"{ kind = "barn", front = "n" }"#,
        r#"{ kind = "barn", front = "s" }"#,
        r#"{ kind = "arcade_hall", front = "n" }"#,
        r#"{ kind = "bar", front = "n" }"#,
        r#"{ kind = "firehouse", front = "n" }"#,
        r#"{ kind = "city_block", front = "s", features = ["street"] }"#,
        r#"{ kind = "church", front = "s" }"#,
        r#"{ kind = "church", front = "s", features = ["tower"] }"#,
        r#"{ kind = "church", front = "n", features = ["tower"] }"#,
        r#"{ kind = "church", front = "n", features = ["spire"] }"#,
        r#"{ kind = "hangar", front = "s" }"#,
        r#"{ kind = "hangar", front = "n" }"#,
        r#"{ kind = "hangar", front = "e" }"#,
        r#"{ kind = "house", features = ["lawn"] }"#,
        r#"{ kind = "open_shed", front = "n" }"#,
        r#"{ kind = "pavilion", front = "s" }"#,
        r#"{ kind = "silo", front = "s" }"#,
        r#"{ kind = "station", front = "s" }"#,
        // Not rows: the new kinds without a front.
        r#"{ kind = "arcade_hall" }"#,
        r#"{ kind = "hangar" }"#,
        r#"{ kind = "open_shed" }"#,
        r#"{ kind = "pavilion" }"#,
        r#"{ kind = "silo" }"#,
        r#"{ kind = "bar" }"#,
        r#"{ kind = "firehouse" }"#,
    ];

    #[test]
    fn building_port_rows_fill_their_box_within_budget_and_repeat() {
        let cases: Vec<_> = BUILDING_PORT_ROWS
            .iter()
            .map(|t| recipe_case(t, t))
            .collect();
        check_recipe::<Building>(
            &cases,
            &[(20, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The design of `kind` with `features`, facing `front`, for `seed` in a `size` box.
    fn plan(
        kind: Kind,
        front: Side,
        features: &[Feature],
        size: [f32; 3],
        seed: u32,
    ) -> BuildingParams {
        let p = KindParams {
            kind,
            front: Some(front),
            style: None,
            features: features.to_vec(),
            at: None,
            second: None,
        };
        let site = Site {
            size,
            seed,
            budget: 2000,
        };
        let d = design(&p, &site);
        check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| panic!("{kind:?} seed {seed}: {e}"));
        d
    }

    #[test]
    fn an_open_shed_has_two_long_walls_and_open_ends() {
        let mut aisled = 0;
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for seed in 0..24 {
                let f = Frame { front };
                let d = plan(Kind::OpenShed, front, &[], [6.0, 5.0, 12.0], seed);
                let what = format!("{front:?} seed {seed}");
                let cover = &d.masses[0];
                assert!(cover.y0 > 0.4, "{what}: the roof stands high");
                let [c0, _, c1, _] = f.uv(cover.rect);
                let (walls, posts): (Vec<_>, Vec<_>) = d
                    .masses
                    .iter()
                    .filter(|m| m.y0 == 0.0)
                    .map(|m| f.uv(m.rect))
                    .partition(|[_, v0, _, v1]| *v0 < 1e-4 && *v1 > 1.0 - 1e-4);
                assert_eq!(walls.len(), 2, "{what}: two walls run the whole length");
                for [u0, _, u1, _] in walls {
                    assert!(
                        u1 <= c0 + 0.1 + 1e-4 || u0 >= c1 - 0.1 - 1e-4,
                        "{what}: at the sides of the roof only"
                    );
                }
                // A lean-to stands on posts at the box's side, clear of the gable's ends.
                for [u0, _, u1, _] in &posts {
                    assert!(*u0 >= c1 - 1e-4 || *u1 <= c0 + 1e-4, "{what}: {u0}..{u1}");
                    assert!(*u0 < 1e-4 || *u1 > 1.0 - 1e-4, "{what}: {u0}..{u1}");
                }
                assert!(posts.is_empty() || posts.len() == 3, "{what}");
                aisled += usize::from(!posts.is_empty());
            }
        }
        assert!((24..72).contains(&aisled), "both forms are drawn: {aisled}");
    }

    #[test]
    fn an_open_front_hangar_has_nothing_across_either_end_but_the_roof() {
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for seed in 0..24 {
                let f = Frame { front };
                let open = [Feature::OpenFront];
                let d = plan(Kind::Hangar, front, &open, [16.0, 4.0, 16.0], seed);
                let what = format!("{front:?} seed {seed}");
                let cover = &d.masses[0];
                assert!(cover.y0 > 0.4, "{what}: the roof stands high");
                for m in &d.masses[1..] {
                    if m.y0 >= cover.y0 {
                        continue;
                    }
                    let [u0, _, u1, _] = f.uv(m.rect);
                    assert!(u1 < 0.25 || u0 > 0.75, "{what}: {m:?}");
                }
            }
        }
    }

    #[test]
    fn a_pavilion_has_only_a_post_rail_and_ribs_over_its_platform() {
        for seed in 0..24 {
            let d = plan(Kind::Pavilion, Side::N, &[], [30.0, 10.0, 30.0], seed);
            for m in d.masses.iter().filter(|m| m.y0 + m.h > 0.15 + 1e-4) {
                let slim = m.rect[2] - m.rect[0] <= 0.1 + 1e-4;
                assert!(slim || m.trim.is_some(), "seed {seed}: {m:?}");
            }
            for trim in [Trim::Ribs, Trim::Railing] {
                let drawn = d.masses.iter().filter(|m| m.trim == Some(trim)).count();
                assert_eq!(drawn, 1, "seed {seed}: {trim:?}");
            }
        }
    }

    #[test]
    fn a_firehouse_has_twin_bays_and_a_slim_tower_before_its_wing() {
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for seed in 0..24 {
                let f = Frame { front };
                let d = plan(Kind::Firehouse, front, &[], [8.5, 5.0, 4.0], seed);
                let what = format!("{front:?} seed {seed}");
                let bays: Vec<_> = d.masses.iter().filter(|m| m.door.is_some()).collect();
                assert_eq!(bays.len(), 2, "{what}");
                assert!((bays[0].h - bays[1].h).abs() < 1e-4, "{what}: alike");
                let lantern = d.masses.last().expect("masses");
                let [u0, v0, u1, _] = f.uv(lantern.rect);
                assert_eq!(lantern.plan, crate::parts::wall::Plan::Octagon);
                assert!((lantern.y0 + lantern.h - 1.0).abs() < 1e-4, "{what}");
                assert!(v0 < 1e-4, "{what}: at the front");
                assert!(u0 > 0.3 && u1 < 0.7, "{what}: between bays and wing");
                assert!(bays[0].h < 0.65, "{what}: the tower rises over the bays");
            }
        }
    }

    /// The hall runs along the box's longer side with its porch round one end, and its door is in
    /// a plain front, whichever way it faces.
    #[test]
    fn an_arcade_hall_has_an_end_porch_and_a_green_door_in_a_plain_front() {
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for size in [[2.4, 1.6, 5.4], [4.0, 1.5, 2.0]] {
                for seed in 0..24 {
                    let f = Frame { front };
                    let d = plan(Kind::ArcadeHall, front, &[], size, seed);
                    let what = format!("{front:?} {size:?} seed {seed}");
                    assert_eq!(d.masses[0].door, Some(GREEN.darker(0.35)), "{what}");
                    let long = if size[2] > size[0] {
                        [Side::N, Side::S]
                    } else {
                        [Side::E, Side::W]
                    };
                    let (mut porches, mut rows) = (0, 0);
                    for m in &d.masses {
                        match m.trim {
                            Some(Trim::ArchedPorch { out, .. }) => {
                                assert!(long.contains(&out), "{what}: at an end");
                                assert_ne!(out, front, "{what}: away from the door");
                                let [_, v0, _, v1] = Frame { front: out }.uv(m.rect);
                                assert!(v0 < 1e-4 && v1 < 0.3, "{what}: at the box's side");
                                porches += 1;
                            }
                            Some(Trim::ArchedWindows { out, .. }) => {
                                assert!(!long.contains(&out) && out != front, "{what}");
                                rows += 1;
                            }
                            _ => {}
                        }
                    }
                    let ends = long.contains(&f.front);
                    assert_eq!((porches, rows), (1, if ends { 2 } else { 1 }), "{what}");
                }
            }
        }
    }

    #[test]
    fn a_bars_sign_hangs_before_its_wall_off_the_ground() {
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for seed in 0..24 {
                let f = Frame { front };
                let d = plan(Kind::Bar, front, &[], [2.0, 2.5, 5.0], seed);
                let what = format!("{front:?} seed {seed}");
                let (hall, sign) = (&d.masses[0], &d.masses[1]);
                assert_eq!(sign.trim, Some(Trim::CocktailSign), "{what}");
                assert!(sign.y0 > 0.3, "{what}: it hangs");
                assert!(
                    (f.uv(sign.rect)[3] - f.uv(hall.rect)[1]).abs() < 1e-4,
                    "{what}: its brackets meet the wall"
                );
            }
        }
    }

    #[test]
    fn a_church_tower_stands_at_the_front_end_of_the_nave() {
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for seed in 0..24 {
                let f = Frame { front };
                let size = [18.0, 20.0, 26.0];
                let plain = plan(Kind::Church, front, &[], size, seed);
                assert_eq!(plain.masses.len(), 3, "no tower unless a row asks");
                for feature in [Feature::Tower, Feature::Spire] {
                    let what = format!("{front:?} {feature:?} seed {seed}");
                    let d = plan(Kind::Church, front, &[feature], size, seed);
                    let pointed = feature == Feature::Spire;
                    assert_eq!(d.masses.len(), if pointed { 5 } else { 4 }, "{what}");
                    let nave = f.uv(d.masses[0].rect);
                    let tower = f.uv(d.masses[3].rect);
                    assert!(tower[1].abs() < 1e-4, "{what}: at the front");
                    assert!((tower[3] - nave[1]).abs() < 1e-4, "{what}: before the nave");
                    assert!((nave[3] - 1.0).abs() < 1e-4, "{what}: the nave runs back");
                    assert!(
                        (tower[0] + tower[2] - 1.0).abs() < 1e-4,
                        "{what}: on the nave's middle"
                    );
                    assert!(d.masses[3].h > d.masses[0].h, "{what}: over the nave");
                    assert!(d.masses[3].door.is_some() && d.masses[0].door.is_none());
                    if let Some(spire) = d.masses.get(4) {
                        assert_eq!(spire.rect, d.masses[3].rect, "{what}: on the tower");
                        assert_eq!(spire.roof, Roof::Cone);
                        assert!((spire.y0 - d.masses[3].h).abs() < 1e-4, "{what}");
                    }
                }
                // Twin spires take the end tower's place.
                let twin = plan(Kind::Church, front, &[Feature::TwinSpires], size, seed);
                let both = [Feature::TwinSpires, Feature::Tower];
                assert_eq!(plan(Kind::Church, front, &both, size, seed).masses.len(), 5);
                assert_eq!(twin.masses.len(), 5);
            }
        }
    }

    /// The tower block rows' `params` as #2521 added them.
    const TOWER_ROWS: [&str; 10] = [
        r#"{ kind = "hotel", style = "classical", features = ["mast"] }"#,
        r#"{ kind = "tower", style = "art_deco", features = ["narrow_top", "spire"] }"#,
        r#"{ kind = "tower", style = "classical", features = ["pyramid_top", "plaza"] }"#,
        r#"{ kind = "tower", style = "modern" }"#,
        r#"{ kind = "tower", style = "modern", features = ["narrow_top", "plaza"] }"#,
        r#"{ kind = "tower", style = "modern", features = ["narrow_top"] }"#,
        r#"{ kind = "tower", style = "modern", features = ["pyramid_top"] }"#,
        r#"{ kind = "town_hall", features = ["tower", "plaza"] }"#,
        r#"{ kind = "turret" }"#,
        r#"{ kind = "turret", features = ["lawn"] }"#,
    ];

    #[test]
    fn tower_block_rows_fill_their_box_within_budget_and_repeat() {
        let cases: Vec<_> = TOWER_ROWS.iter().map(|t| recipe_case(t, t)).collect();
        check_recipe::<Building>(
            &cases,
            &[(20, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The changed far rows' `params` (#2930) that no list above holds.
    const FAR_ROWS: [&str; 10] = [
        r#"{ kind = "big_box", front = "n" }"#,
        r#"{ kind = "castle" }"#,
        r#"{ kind = "cottages", style = "rustic" }"#,
        r#"{ kind = "hotel", front = "w", style = "victorian" }"#,
        r#"{ kind = "low_block", style = "modern" }"#,
        r#"{ kind = "office", style = "modern" }"#,
        r#"{ kind = "stilt_huts" }"#,
        r#"{ kind = "store", front = "w", style = "modern" }"#,
        r#"{ kind = "store", style = "modern", features = ["blade_sign", "chimney"] }"#,
        r#"{ kind = "town_hall", style = "classical" }"#,
    ];

    /// PR C's row `params` (#3060) that no list above holds.
    const WORKS_ROWS: [&str; 6] = [
        r#"{ kind = "factory", style = "industrial" }"#,
        r#"{ kind = "lodge" }"#,
        r#"{ kind = "setback_tower" }"#,
        r#"{ kind = "studio" }"#,
        r#"{ kind = "tower", style = "modern", features = ["wedge_top"] }"#,
        r#"{ kind = "twin_pavilion", front = "e" }"#,
    ];

    #[test]
    fn works_rows_fill_their_box_within_budget_and_repeat() {
        let cases: Vec<_> = WORKS_ROWS.iter().map(|t| recipe_case(t, t)).collect();
        check_recipe::<Building>(
            &cases,
            &[(20, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn far_rows_fill_their_box_within_budget_and_repeat() {
        let cases: Vec<_> = FAR_ROWS.iter().map(|t| recipe_case(t, t)).collect();
        check_recipe::<Building>(
            &cases,
            &[(20, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// Kinds whose fixed pieces suit their rows' boxes, not made-up ones.
    #[test]
    fn true_size_kinds_fill_their_rows_boxes_within_budget_and_repeat() {
        check_rows::<Building>(
            &[
                (
                    recipe_case("castle", ROWS[3]),
                    &[([7.0, 3.8, 4.1], (686, 1)), ([6.0, 2.0, 8.0], (14, 0))],
                ),
                (
                    recipe_case("tent", r#"{ kind = "tent", front = "n" }"#),
                    &[([1.92, 1.6, 2.24], (40, 0)), ([1.2, 1.0, 1.4], (36, 1))],
                ),
                (
                    recipe_case("plant", r#"{ kind = "plant", front = "n" }"#),
                    &[
                        ([47.2, 19.7, 23.4], (112, 2)),
                        ([42.0, 19.6, 24.0], (30, 0)),
                        ([34.13, 19.6, 18.0], (22, 0)),
                    ],
                ),
                (
                    recipe_case("salon", r#"{ kind = "salon", front = "n" }"#),
                    &[([3.66, 1.53, 2.2], (30, 0))],
                ),
            ],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// Batch E (#3458): the church and firehouse lots, at their rows' real boxes and
    /// `(tris, placed)` budgets (`placed` is `near` plus the far twin's `placed`).
    #[test]
    fn batch_e_lots_fill_their_rows_boxes_within_budget_and_drop_nothing() {
        const CHURCH: &str =
            r#"{ kind = "church", front = "s", features = ["corner_spire", "lawn"] }"#;
        const FIREHOUSE: &str =
            r#"{ kind = "firehouse", front = "w", features = ["engine_bays", "lawn", "plaza"] }"#;
        check_rows::<Building>(
            &[
                (
                    recipe_case("0x0670", CHURCH),
                    &[([16.0, 8.0, 16.0], (72, 2))],
                ),
                (
                    recipe_case("0x0671", CHURCH),
                    &[([16.0, 8.0, 16.0], (24, 1))],
                ),
                (
                    recipe_case("0x0672", FIREHOUSE),
                    &[([12.0, 5.81, 12.0], (96, 2))],
                ),
                (
                    recipe_case("0x0673", FIREHOUSE),
                    &[([12.0, 6.0, 12.0], (36, 1))],
                ),
            ],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
        // Nothing is dropped at a row's budget: its model there is the full one.
        #[expect(clippy::type_complexity, reason = "a test table")]
        let rows: [(&str, &str, [f32; 3], (u32, u32), u32); 4] = [
            ("0x0670", CHURCH, [16.0, 8.0, 16.0], (72, 2), 97),
            ("0x0671", CHURCH, [16.0, 8.0, 16.0], (24, 1), 97),
            ("0x0672", FIREHOUSE, [12.0, 5.81, 12.0], (96, 2), 1),
            ("0x0673", FIREHOUSE, [12.0, 6.0, 12.0], (36, 1), 1),
        ];
        for (label, text, size, pair, seed) in rows {
            let p: KindParams = toml_row(text).try_into().unwrap();
            let build = |budget: u32| {
                let site = Site { size, seed, budget };
                let d = design(&p, &site);
                check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| panic!("{label}: {e}"));
                let mut m = Model::new();
                Building::build(&p, &site, &mut m);
                m.tris()
            };
            let budget = crate::recipe::budget(pair.0, pair.1);
            // The far church's 240-tri budget pays for the barest detail level
            // (no panes), by the masses design; every mass still draws.
            if label != "0x0671" {
                assert_eq!(
                    build(budget),
                    build(100_000),
                    "{label}: pieces dropped at the row budget"
                );
            }
            assert!(build(budget) <= budget, "{label}: over row budget");
        }
    }

    /// The #3458 flagged rows' own designs: the church's tower stands at a
    /// front corner under a pale octagonal spire with a round window over its
    /// door beside a red-roofed nave, and the firehouse fronts three pale
    /// engine-bay doors under a short cupola. Other church and firehouse rows
    /// keep theirs.
    #[test]
    fn corner_spire_church_and_engine_bay_firehouse_designs() {
        // Without `lawn`, the tower stands at the box's own front corner;
        // the lawn only moves the whole lot within the box.
        let church: KindParams =
            toml_row(r#"{ kind = "church", front = "s", features = ["corner_spire"] }"#)
                .try_into()
                .unwrap();
        let site = Site {
            size: [16.0, 8.0, 16.0],
            seed: 97,
            budget: 100_000,
        };
        let d = design(&church, &site);
        let f = Frame { front: Side::S };
        assert_eq!(d.wall, WHITE.darker(0.08), "a pale church");
        assert_eq!(d.roof_colour, Some(DARK_RED), "red roofs");
        let tower = d
            .masses
            .iter()
            .find(|m| m.door.is_some())
            .expect("the tower carries the door");
        let [tu0, tv0, tu1, tv1] = f.uv(tower.rect);
        assert!(
            tu0 >= 0.7 && tv0 < 1e-4 && tu1 > 1.0 - 1e-4 && tv1 <= 0.3,
            "tower at a front corner: {tu0} {tv0} {tu1} {tv1}"
        );
        assert!(
            matches!(
                tower.emblem,
                Some(Emblem {
                    shape: Shape::Disc,
                    ..
                })
            ),
            "a round window over the door"
        );
        let spire = d
            .masses
            .iter()
            .find(|m| m.plan == crate::parts::wall::Plan::Octagon)
            .expect("an octagonal spire");
        assert_eq!(spire.roof, Roof::Cone);
        assert_eq!(spire.roof_colour, Some(WHITE), "a pale spire");
        assert_eq!(spire.rect, tower.rect, "the spire stands on the tower");
        let plain: KindParams =
            toml_row(r#"{ kind = "church", front = "s", features = ["spire"] }"#)
                .try_into()
                .unwrap();
        let plain_d = design(&plain, &site);
        assert_ne!(
            d.roof_colour, plain_d.roof_colour,
            "other churches unchanged"
        );

        let fire: KindParams = toml_row(
            r#"{ kind = "firehouse", front = "w", features = ["engine_bays", "lawn", "plaza"] }"#,
        )
        .try_into()
        .unwrap();
        let fsite = Site {
            size: [12.0, 5.81, 12.0],
            seed: 1,
            budget: 100_000,
        };
        let d = design(&fire, &fsite);
        let doors: Vec<_> = d.masses.iter().filter(|m| m.door.is_some()).collect();
        assert_eq!(doors.len(), 3, "three engine bays");
        assert!(
            doors.iter().all(|m| m.door == Some(WHITE.darker(0.06))),
            "pale garage doors"
        );
        assert!(
            !doors
                .iter()
                .any(|m| m.plan == crate::parts::wall::Plan::Octagon),
            "no slim tower over the bays"
        );
        let cupola = d
            .masses
            .iter()
            .find(|m| m.plan == crate::parts::wall::Plan::Octagon)
            .expect("a bell cupola");
        assert!(
            (cupola.y0 + cupola.h - 1.0).abs() < 1e-4,
            "the cupola crowns it"
        );
        let plain_fire: KindParams = toml_row(r#"{ kind = "firehouse", front = "w" }"#)
            .try_into()
            .unwrap();
        let plain_d = design(&plain_fire, &fsite);
        assert_eq!(
            plain_d.masses.iter().filter(|m| m.door.is_some()).count(),
            2,
            "other firehouses keep their twin bays"
        );
    }

    #[test]
    fn a_corner_spire_castle_is_a_manor_with_one_tower_over_the_hall() {
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for seed in [0, 7] {
                let f = Frame { front };
                // No style here: the classical row's colours are pinned in the next test.
                let d = plan(
                    Kind::Castle,
                    front,
                    &[Feature::CornerSpire],
                    [12.0, 7.0, 9.0],
                    seed,
                );
                let what = format!("{front:?} seed {seed}");
                assert_eq!(d.wall, ROCK, "{what}: stone walls");
                assert_eq!(d.roof_colour, Some(DARK_RED), "{what}: a red spire");
                assert_eq!(d.masses.len(), 4, "{what}: slab, hall, annex and tower");
                let ground = d
                    .masses
                    .iter()
                    .find(|m| m.open_ground)
                    .expect("a grass ground slab");
                assert_eq!(ground.rect, [0.0, 0.0, 1.0, 1.0], "{what}");
                assert_eq!((ground.y0, ground.h), (0.0, 0.03), "{what}");
                assert_eq!(ground.wall, Some(GRASS), "{what}");
                assert_eq!(ground.roof_colour, Some(GRASS), "{what}");
                assert_eq!(ground.storeys, Some(0), "{what}");
                for m in d.masses.iter().filter(|m| !m.open_ground) {
                    assert_eq!(m.y0, 0.03, "{what}: stands on the slab");
                }
                // Only the tower rises above 0.6 of the height, to the top of the box.
                let above: Vec<_> = d
                    .masses
                    .iter()
                    .filter(|m| m.y0 + m.h > 0.6 + 1e-4)
                    .collect();
                assert_eq!(above.len(), 1, "{what}: one mass above 0.6");
                let tower = above[0];
                assert_eq!(tower.roof, Roof::Cone, "{what}");
                assert_eq!(tower.roof_colour, Some(DARK_RED), "{what}");
                assert_eq!(tower.windows, Some(ASPHALT), "{what}: narrow dark windows");
                assert!(
                    (tower.y0 + tower.h - 1.0).abs() < 1e-4,
                    "{what}: reaches the top"
                );
                let tuv = f.uv(tower.rect);
                assert!(
                    (tuv[0] - 0.6).abs() < 1e-4
                        && (tuv[1] - 0.6).abs() < 1e-4
                        && (tuv[2] - 0.85).abs() < 1e-4
                        && (tuv[3] - 0.85).abs() < 1e-4,
                    "{what}: tower at the {{u=1}} back corner, {tuv:?}"
                );
                let hall = d
                    .masses
                    .iter()
                    .find(|m| m.door.is_some())
                    .expect("the hall carries the door");
                let huv = f.uv(hall.rect);
                assert!(
                    (huv[0] - 0.2).abs() < 1e-4
                        && (huv[1] - 0.15).abs() < 1e-4
                        && (huv[2] - 0.85).abs() < 1e-4
                        && (huv[3] - 0.8).abs() < 1e-4,
                    "{what}: hall {huv:?}"
                );
                assert!(hall.y0 + hall.h <= 0.55 + 1e-4, "{what}: hall under 0.55");
                assert!(hall.crenel, "{what}: battlements, not a pitched roof");
                assert_eq!(hall.door, Some(DARK_WOOD), "{what}: a dark wooden door");
                assert_eq!(
                    hall.windows,
                    Some(ASPHALT),
                    "{what}: dark windows, not blue"
                );
                let annex = d
                    .masses
                    .iter()
                    .find(|m| {
                        let uv = f.uv(m.rect);
                        (uv[0] - 0.0).abs() < 1e-4
                            && (uv[1] - 0.4).abs() < 1e-4
                            && (uv[2] - 0.2).abs() < 1e-4
                            && (uv[3] - 0.75).abs() < 1e-4
                    })
                    .expect("the annex");
                assert!(
                    (annex.y0 + annex.h - 0.35).abs() < 1e-4,
                    "{what}: about 0.35 high"
                );
                assert!(annex.crenel, "{what}");
                let mut m = Model::new();
                let p = KindParams {
                    kind: Kind::Castle,
                    front: Some(front),
                    style: None,
                    features: vec![Feature::CornerSpire],
                    at: None,
                    second: None,
                };
                let site = Site {
                    size: [12.0, 7.0, 9.0],
                    seed,
                    budget: 2000,
                };
                Building::build(&p, &site, &mut m);
                assert!(m.tris() > 0 && m.tris() <= 2000, "{what}: within budget");
            }
        }
    }

    #[test]
    fn a_corner_spire_castles_style_keeps_stone_walls_and_red_roofs() {
        let p: KindParams = toml_row(
            r#"{ kind = "castle", style = "classical", front = "s", features = ["corner_spire"] }"#,
        )
        .try_into()
        .unwrap();
        let site = Site {
            size: [12.0, 7.0, 9.0],
            seed: 0,
            budget: 2000,
        };
        let d = design(&p, &site);
        check_up_to(&d, DESIGN_MASSES).unwrap();
        assert_eq!(d.masses.len(), 4, "no style tier or generic spire is added");
        assert_eq!(d.wall, ROCK, "stone, not the style's wall");
        assert_eq!(d.roof_colour, Some(DARK_RED), "red, not the style's roof");
        let ground = d.masses.iter().find(|m| m.open_ground).expect("the slab");
        assert_eq!(ground.wall, Some(GRASS), "the slab stays grass");
        assert_eq!(ground.roof_colour, Some(GRASS), "the slab stays grass");
        for m in d.masses.iter().filter(|m| !m.open_ground) {
            assert_eq!(
                m.roof_colour == Some(DARK_RED),
                m.roof == Roof::Cone,
                "only the spire is red: {m:?}"
            );
            assert_ne!(m.windows, Some(BLUE), "no big blue windows: {m:?}");
            assert_ne!(m.windows, Some(DARK_BLUE), "no blue windows: {m:?}");
        }
        let tower = d
            .masses
            .iter()
            .find(|m| m.roof == Roof::Cone)
            .expect("the tower cone");
        assert!(
            (tower.y0 + tower.h - 1.0).abs() < 1e-4,
            "the cone reaches the top"
        );
    }

    #[test]
    fn a_castle_without_corner_spire_is_unchanged() {
        type MassSummary = (
            [f32; 4],
            f32,
            f32,
            Roof,
            Option<Colour>,
            Option<u8>,
            bool,
            Option<Colour>,
        );
        // Pinned before the manor castle existed: seed 0 in a 12x7x9 box facing south.
        let p = KindParams {
            kind: Kind::Castle,
            front: Some(Side::S),
            style: None,
            features: Vec::new(),
            at: None,
            second: None,
        };
        let site = Site {
            size: [12.0, 7.0, 9.0],
            seed: 0,
            budget: 2000,
        };
        let d = design(&p, &site);
        assert_eq!(d.wall, ROAD);
        assert_eq!(d.roof_colour, Some(ASPHALT));
        assert_eq!(d.windows, Some(ASPHALT));
        assert_eq!(d.storeys, 1);
        assert_eq!(d.front, Side::S);
        assert!(!d.fine_plan, "the ordinary castle keeps the 0.05 grid");
        assert!(d.masses.iter().all(|m| !m.open_ground), "no ground slab");
        let got: Vec<MassSummary> = d
            .masses
            .iter()
            .map(|m| {
                (
                    m.rect, m.y0, m.h, m.roof, m.wall, m.storeys, m.crenel, m.door,
                )
            })
            .collect();
        let want = vec![
            (
                [0.0, 0.0, 1.0, 1.0],
                0.0,
                0.4,
                Roof::Flat,
                None,
                Some(0),
                true,
                Some(ROAD.darker(0.5)),
            ),
            (
                [0.0, 0.65, 0.4, 1.0],
                0.4,
                0.6,
                Roof::Flat,
                Some(ROAD.darker(0.08)),
                Some(2),
                true,
                None,
            ),
            (
                [0.8, 0.0, 1.0, 0.2],
                0.4,
                0.5,
                Roof::Flat,
                Some(ROAD.darker(0.2)),
                Some(0),
                true,
                None,
            ),
            (
                [0.0, 0.0, 0.2, 0.2],
                0.4,
                0.5,
                Roof::Flat,
                Some(ROAD.darker(0.2)),
                Some(0),
                true,
                None,
            ),
            (
                [0.8, 0.8, 1.0, 1.0],
                0.4,
                0.5,
                Roof::Flat,
                Some(ROAD.darker(0.2)),
                Some(0),
                true,
                None,
            ),
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn every_kind_designs_a_valid_building_for_many_seeds_and_boxes() {
        for &kind in KINDS {
            for size in [[12.0, 7.0, 9.0], [6.0, 14.0, 20.0], [30.0, 9.0, 12.0]] {
                for (k, features) in feature_sets().into_iter().enumerate() {
                    for seed in 0..4 {
                        for front in [None, Some(Side::E)] {
                            let style = STYLES
                                .get((k + usize::try_from(seed).unwrap()) % 8)
                                .copied()
                                .flatten();
                            let p = KindParams {
                                kind,
                                front,
                                style,
                                features: features.clone(),
                                at: None,
                                second: None,
                            };
                            let site = Site {
                                size,
                                seed,
                                budget: 2000,
                            };
                            let d = design(&p, &site);
                            check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| {
                                panic!("{kind:?} {size:?} {style:?} {features:?} seed {seed}: {e}")
                            });
                            let mut m = Model::new();
                            Building::build(&p, &site, &mut m);
                            assert!(m.tris() <= 2000, "{kind:?} within budget");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_style_and_feature_set_designs_within_the_mass_cap() {
        for &kind in KINDS {
            for style in STYLES {
                for features in feature_sets() {
                    for size in [[12.0, 7.0, 9.0], [6.0, 14.0, 20.0], [30.0, 9.0, 12.0]] {
                        for seed in 0..12 {
                            for front in [None, Some(Side::N), Some(Side::E)] {
                                let p = KindParams {
                                    kind,
                                    front,
                                    style,
                                    features: features.clone(),
                                    at: None,
                                    second: None,
                                };
                                let site = Site {
                                    size,
                                    seed,
                                    budget: 2000,
                                };
                                check_up_to(&design(&p, &site), DESIGN_MASSES).unwrap_or_else(|e| {
                                    panic!("{kind:?} {style:?} {features:?} {size:?} seed {seed}: {e}")
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn fixed_variants_keep_their_authored_layout_for_every_seed() {
        for &kind in FIXED_KINDS {
            let site = |seed| Site {
                size: [16.0, 9.0, 12.0],
                seed,
                budget: 2000,
            };
            let p = KindParams {
                kind,
                front: None,
                style: None,
                features: Vec::new(),
                at: None,
                second: None,
            };
            let first = design(&p, &site(0));
            check_up_to(&first, DESIGN_MASSES).unwrap();
            for seed in [7, 542] {
                assert_eq!(design(&p, &site(seed)), first, "{kind:?} seed {seed}");
            }
        }
    }

    /// The row the review found designing nine masses, and its statue kept whole.
    #[test]
    fn a_crowded_row_keeps_whole_features_under_the_cap() {
        let p = KindParams {
            kind: Kind::LowBlock,
            front: None,
            style: Some(Style::ArtDeco),
            features: vec![Feature::TwinTowers, Feature::Statue],
            at: None,
            second: None,
        };
        let site = Site {
            size: [12.0, 7.0, 9.0],
            seed: 0,
            budget: 2000,
        };
        let d = design(&p, &site);
        check_up_to(&d, DESIGN_MASSES).unwrap();
        let cones = d
            .masses
            .iter()
            .filter(|m| m.roof == Roof::Cone && m.y0 > 0.0)
            .count();
        let plinths = d
            .masses
            .iter()
            .filter(|m| m.wall == Some(ROCK) && m.h <= 0.05 + 1e-4 && m.y0 > 0.0)
            .count();
        assert_eq!(
            cones > 0,
            plinths > 0,
            "a statue's plinth and figure come together"
        );
    }

    #[test]
    fn seeds_give_different_layouts() {
        for kind in KINDS.iter().copied().filter(|k| !FIXED_KINDS.contains(k)) {
            let site = |seed| Site {
                size: [16.0, 9.0, 12.0],
                seed,
                budget: 2000,
            };
            let p = KindParams {
                kind,
                front: None,
                style: None,
                features: Vec::new(),
                at: None,
                second: None,
            };
            let designs: Vec<_> = (0..8).map(|s| design(&p, &site(s)).masses).collect();
            let unique = designs
                .iter()
                .enumerate()
                .filter(|(i, d)| !designs.iter().take(*i).any(|e| e == *d))
                .count();
            assert!(unique >= 4, "{kind:?}: {unique} distinct of 8");
        }
    }

    /// The gable-roofed masses of `d`.
    fn gables(d: &BuildingParams) -> Vec<&Mass> {
        d.masses.iter().filter(|m| m.roof == Roof::Gable).collect()
    }

    /// Whether `m` lies in the front half of `d`.
    fn in_front_half(d: &BuildingParams, m: &Mass) -> bool {
        Frame { front: d.front }.uv(m.rect)[3] <= 0.5 + 1e-4
    }

    #[test]
    fn a_warehouse_without_three_bays_never_draws_three_sheds() {
        let p = KindParams {
            kind: Kind::Warehouse,
            front: None,
            style: None,
            features: Vec::new(),
            at: None,
            second: None,
        };
        for seed in 0..64 {
            let site = Site {
                size: [12.0, 7.0, 9.0],
                seed,
                budget: 2000,
            };
            let sheds = gables(&design(&p, &site)).len();
            assert!(sheds < 3, "seed {seed}: {sheds} gable sheds");
        }
    }

    #[test]
    fn warehouse_three_bays_build_gable_shops_with_awnings_in_front() {
        let p = KindParams {
            kind: Kind::Warehouse,
            front: None,
            style: None,
            features: vec![Feature::ThreeBays],
            at: None,
            second: None,
        };
        let site = |seed| Site {
            size: [12.0, 7.0, 9.0],
            seed,
            budget: 2000,
        };
        let seed = 0;
        let d = design(&p, &site(seed));
        let sheds = gables(&d);
        assert_eq!(sheds.len(), 3, "a row of three gable sheds");
        for m in &sheds {
            assert!(in_front_half(&d, m), "seed {seed}: across the front half");
            assert!(m.awning.is_some(), "seed {seed}: an awning");
            assert_eq!(m.ridge, Some(Axis::Z), "seed {seed}: front-to-back ridges");
            let w = m.rect[2] - m.rect[0];
            assert!((0.25..=0.4).contains(&w), "seed {seed}: bay width {w}");
        }
        let wall = |m: &Mass| m.wall.unwrap_or(d.wall);
        let mut walls = sheds.iter().map(|m| wall(m));
        if let Some(first) = walls.next() {
            assert!(
                walls.all(|w| w == first),
                "seed {seed}: the sheds share a wall colour"
            );
        }
    }

    #[test]
    fn the_06f4_row_builds_three_shops_with_awnings_of_their_own() {
        let p = KindParams {
            kind: Kind::Warehouse,
            front: Some(Side::S),
            style: Some(Style::Industrial),
            features: vec![Feature::ThreeBays],
            at: None,
            second: None,
        };
        let site = Site {
            size: [12.0, 7.0, 9.0],
            seed: 1780,
            budget: 260,
        };
        let d = design(&p, &site);
        check_up_to(&d, DESIGN_MASSES).unwrap();
        let sheds = gables(&d);
        assert_eq!(sheds.len(), 3, "0x06F4 is a row of three gable sheds");
        let wall = |m: &Mass| m.wall.unwrap_or(d.wall);
        let mut walls = sheds.iter().map(|m| wall(m));
        if let Some(first) = walls.next() {
            assert!(
                walls.all(|w| w == first),
                "0x06F4's sheds share a wall colour"
            );
        }
        let inks: Vec<_> = sheds
            .iter()
            .filter_map(|m| m.awning.as_ref()?.colours.first())
            .collect();
        assert!(
            matches!(inks[..], [a, b, c] if a != b && b != c && a != c),
            "0x06F4: one awning colour to a shop, got {inks:?}"
        );
        let mut m = Model::new();
        Building::build(&p, &site, &mut m);
        assert!(m.tris() <= site.budget, "0x06F4 within budget");
    }

    /// A triangle as shares of its box: lowest and highest corner, first colour.
    type Tri = ([f32; 3], [f32; 3], [u8; 3]);

    /// A row's triangles as shares of its box, with the first corner's colour and the
    /// triangle count.
    fn shares(text: &str, size: [f32; 3], budget: u32) -> (Vec<Tri>, u32) {
        let p: KindParams = toml_row(text).try_into().unwrap();
        let site = Site {
            size,
            seed: 975,
            budget,
        };
        let mut m = Model::new();
        Building::build(&p, &site, &mut m);
        let count = m.tris();
        let mesh: stunt_core::world::OpenModelMesh = m.finish_with(size, Building::FIT);
        let tris = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .map(|((corners, _), colours)| {
                let share =
                    |c: [f32; 3]| [c[0] / size[0] + 0.5, c[1] / size[1], c[2] / size[2] + 0.5];
                let [a, b, c] = corners.map(share);
                let lo = [0, 1, 2].map(|k| a[k].min(b[k]).min(c[k]));
                let hi = [0, 1, 2].map(|k| a[k].max(b[k]).max(c[k]));
                (lo, hi, colours[0])
            })
            .collect();
        (tris, count)
    }

    #[test]
    fn small_rows_fill_their_box_within_budget_and_repeat() {
        let cases = [
            recipe_case("0x4054", r#"{ kind = "outhouse", front = "n" }"#),
            recipe_case("0x03CC", r#"{ kind = "gas_station", front = "w" }"#),
        ];
        check_recipe::<Building>(
            &cases,
            &[(57, 0), (20, 0)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_outhouse_roof_overhangs_its_walls() {
        let (mesh, _) = shares(
            r#"{ kind = "outhouse", front = "n" }"#,
            [4.0, 6.0, 4.0],
            570,
        );
        let roof_colour = crate::colour::swatch::ROOF_WOOD.0;
        let wall_colour = WOOD.0;
        let roof: Vec<_> = mesh.iter().filter(|t| t.2 == roof_colour).collect();
        let walls: Vec<_> = mesh
            .iter()
            .filter(|t| t.2 == wall_colour && t.1[1] <= 0.63)
            .collect();
        assert!(!roof.is_empty() && !walls.is_empty());
        for axis in [0, 2] {
            let roof_lo = roof.iter().map(|t| t.0[axis]).fold(f32::MAX, f32::min);
            let roof_hi = roof.iter().map(|t| t.1[axis]).fold(f32::MIN, f32::max);
            let wall_lo = walls.iter().map(|t| t.0[axis]).fold(f32::MAX, f32::min);
            let wall_hi = walls.iter().map(|t| t.1[axis]).fold(f32::MIN, f32::max);
            assert!(
                roof_lo < wall_lo - 0.05,
                "axis {axis}: roof {roof_lo} walls {wall_lo}"
            );
            assert!(
                roof_hi > wall_hi + 0.05,
                "axis {axis}: roof {roof_hi} walls {wall_hi}"
            );
        }
    }

    #[test]
    fn the_salon_board_is_above_its_awning() {
        let (mesh, _) = shares(r#"{ kind = "salon", front = "n" }"#, [16.0, 6.0, 4.0], 300);
        let teal = [0u8, 160, 128];
        let board: Vec<_> = mesh
            .iter()
            .filter(|t| t.2 == teal && t.0[1] > 0.65)
            .collect();
        let awning: Vec<_> = mesh
            .iter()
            .filter(|t| t.2 == teal && t.1[1] < 0.65)
            .collect();
        assert!(!board.is_empty(), "no board");
        assert!(!awning.is_empty(), "no awning");
        let board_lo = board.iter().map(|t| t.0[1]).fold(f32::MAX, f32::min);
        let awning_hi = awning.iter().map(|t| t.1[1]).fold(f32::MIN, f32::max);
        assert!(board_lo > awning_hi, "board {board_lo} awning {awning_hi}");
        assert!(board.iter().any(|t| t.1[1] > 0.99), "board reaches the top");
    }

    #[test]
    fn the_small_buildings_keep_their_fine_form_at_their_budgets() {
        for (text, size, budget) in [
            (
                r#"{ kind = "outhouse", front = "n" }"#,
                [0.8, 1.28, 0.79],
                570,
            ),
            (r#"{ kind = "salon", front = "n" }"#, [3.66, 1.53, 2.2], 300),
        ] {
            let (_, built) = shares(text, size, budget);
            let (_, unbounded) = shares(text, size, 2000);
            assert_eq!(built, unbounded, "{text}: the coarse form was drawn");
        }
    }

    #[test]
    fn a_low_gas_station_is_only_its_canopy() {
        let (mesh, _) = shares(
            r#"{ kind = "gas_station", front = "w" }"#,
            [16.0, 2.0, 12.0],
            200,
        );
        let colours: Vec<[u8; 3]> = {
            let mut v: Vec<[u8; 3]> = mesh.iter().map(|t| t.2).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        assert_eq!(colours, vec![RED.0, WHITE.0], "only the canopy's colours");
        for axis in [0, 2] {
            let lo = mesh.iter().map(|t| t.0[axis]).fold(f32::MAX, f32::min);
            let hi = mesh.iter().map(|t| t.1[axis]).fold(f32::MIN, f32::max);
            assert!(
                lo < 0.01 && hi > 0.99,
                "axis {axis}: {lo}..{hi} fills the box"
            );
        }
        assert!(mesh.iter().any(|t| t.1[1] > 0.99), "canopy reaches the top");
    }

    /// No striped front mass of a theatre shares its front or back plane with a
    /// body it overlaps in plan and height.
    #[test]
    fn theatre_front_fins_do_not_share_the_front_plane() {
        for seed in [0, 1, 2, 3, 16472] {
            for front in [Side::S, Side::N, Side::E, Side::W] {
                let p = KindParams {
                    kind: Kind::Theatre,
                    front: Some(front),
                    style: Some(Style::ArtDeco),
                    features: vec![Feature::TwinTowers, Feature::Mast],
                    at: None,
                    second: None,
                };
                let site = Site {
                    size: [14.0, 9.0, 8.0],
                    seed,
                    budget: 2000,
                };
                let d = design(&p, &site);
                check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
                let frame = Frame { front };
                let uv = |m: &Mass| frame.uv(m.rect);
                let wall_of = |m: &Mass| m.wall.unwrap_or(d.wall);
                for fin in d.masses.iter().filter(|m| m.bands.is_some()) {
                    let [fu0, fv0, fu1, fv1] = uv(fin);
                    for body in d.masses.iter().filter(|m| !std::ptr::eq(*m, fin)) {
                        let [bu0, bv0, bu1, bv1] = uv(body);
                        let overlap_u = fu0 < bu1 && bu0 < fu1;
                        let overlap_y = fin.y0 < body.y0 + body.h && body.y0 < fin.y0 + fin.h;
                        assert!(
                            !(((fv0 - bv0).abs() < 1e-4 || (fv1 - bv1).abs() < 1e-4)
                                && overlap_u
                                && overlap_y
                                && wall_of(fin) != wall_of(body)),
                            "seed {seed} front {front:?}: fin {:?} shares a face plane with body {:?}",
                            fin.rect,
                            body.rect
                        );
                    }
                }
                let mut m = Model::new();
                Building::build(&p, &site, &mut m);
                assert!(
                    m.tris() > 0 && m.tris() <= 2000,
                    "seed {seed} within budget"
                );
            }
        }
        // The 0x4058 row at its real box: no two differently coloured triangles
        // (the mast included) may overlap coplanar facing the same way.
        let p = KindParams {
            kind: Kind::Theatre,
            front: Some(Side::N),
            style: Some(Style::ArtDeco),
            features: vec![Feature::TwinTowers, Feature::Mast],
            at: None,
            second: None,
        };
        let site = Site {
            size: [14.64, 16.48, 7.32],
            seed: 16472,
            budget: crate::recipe::budget(78, 0),
        };
        let mut m = Model::new();
        Building::build(&p, &site, &mut m);
        assert!(
            m.tris() > 0 && m.tris() <= site.budget,
            "0x4058 within budget {}",
            site.budget
        );
        let mesh = m.finish_with(site.size, Building::FIT);
        let hits = coplanar_colour_overlaps(&mesh, 1e-3);
        assert!(
            hits.is_empty(),
            "0x4058 coplanar overlaps:\n{}",
            hits.join("\n")
        );
    }

    #[test]
    fn warehouse_three_bay_form_is_valid_for_the_kinds_seeds() {
        for seed in 0..12 {
            for size in [[12.0, 7.0, 9.0], [6.0, 14.0, 20.0], [30.0, 9.0, 12.0]] {
                for front in [None, Some(Side::E)] {
                    let p = KindParams {
                        kind: Kind::Warehouse,
                        front,
                        style: Some(Style::Industrial),
                        features: vec![Feature::ThreeBays],
                        at: None,
                        second: None,
                    };
                    let site = Site {
                        size,
                        seed,
                        budget: 2000,
                    };
                    let d = design(&p, &site);
                    check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| {
                        panic!("seed {seed} size {size:?} front {front:?}: {e}")
                    });
                    let mut m = Model::new();
                    Building::build(&p, &site, &mut m);
                    assert!(m.tris() <= site.budget, "seed {seed} within budget");
                    let sheds = d
                        .masses
                        .iter()
                        .filter(|m| in_front_half(&d, m) && m.h > 0.5)
                        .count();
                    assert_eq!(sheds, 3, "seed {seed} size {size:?} front {front:?}");
                }
            }
        }
    }
}
