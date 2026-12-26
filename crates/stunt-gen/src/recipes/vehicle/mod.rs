//! Vehicles (#2523) built nose `+z` in their local box.
//!
//! A row says what the vehicle is (kind, paint, trim, front and optional features).
//! The recipe decides the rest, in shares of the local box.

mod car;
mod freight;
mod rail;
mod road;
mod special;
mod truck;
mod wagon;

use serde::Deserialize;

use std::cell::RefCell;
use std::rc::Rc;

use crate::parts::body;
use crate::parts::mark::{On, mark, rect};
use crate::parts::paint::Paint;
use crate::parts::wheel::{ROAD_HUB, Wheel, axle, axle_ends, bogie, hole_face, hub_holes, wheel};
use crate::prelude::*;
use crate::solid::{Caps, Round, SideShading, Solid, rod, taper_box};

/// Each road wheel's centre, shape and outer side, shared between a [`Cx`] and its narrowed
/// copies.
type RoadWheels = Rc<RefCell<Vec<([f32; 3], Wheel, Side)>>>;

/// `w` with a hub at least as wide as a road wheel's.
fn road(w: Wheel) -> Wheel {
    Wheel {
        hub: w.hub.max(ROAD_HUB),
        ..w
    }
}

/// The vehicle recipe.
#[derive(Clone, Copy, Debug)]
pub struct Vehicle;

/// Which vehicle a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// An ordinary four-door car.
    Sedan,
    /// A car whose roof continues to its square rear.
    Wagon,
    /// A long car with three side-window bays.
    Limo,
    /// A low, short-roof car.
    Sports,
    /// A low wedge car with a shallow canopy.
    Supercar,
    /// A short-nose passenger or panel van.
    Van,
    /// A tall, square-bodied delivery van.
    StepVan,
    /// A coach-bodied motorhome.
    Motorhome,
    /// An open utility vehicle.
    Jeep,
    /// A service van with a side hatch.
    FoodTruck,
    /// A short-cab vehicle with an open rear bed.
    Pickup,
    /// A long passenger bus with a projecting hood.
    Bus,
    /// A utility truck with a cab and interchangeable cargo body.
    Truck,
    /// A tractor and separate road trailer.
    Semi,
    /// A truck with a cab, a flat deck and a rear boom and hook.
    TowTruck,
    /// A pickup body on huge wheels with a raised frame.
    MonsterTruck,
    /// A farm tractor with oversized rear wheels.
    Tractor,
    /// A tracked dozer with a front blade.
    Dozer,
    /// A wheeled combine harvester.
    Combine,
    /// A wheeled backhoe with a rear digging arm.
    Backhoe,
    /// A freight hood diesel with a raised cab and railed walkways.
    Locomotive,
    /// A passenger coach with a window band and two doors.
    Coach,
    /// A freight box car on two bogies.
    BoxCar,
    /// A caboose with an off-centre cupola and railed end platforms.
    Caboose,
    /// A steam engine with its coupled open tender.
    SteamLocomotive,
    /// An elongated airship with tail fins and no gondola.
    Airship,
    /// A street sweeper with a round tank, front disc brooms and a mid broom roller.
    StreetSweeper,
    /// A short tall streetcar with end windows and a raised roof.
    Streetcar,
    /// A round tank on two bogies.
    TankCar,
    /// A flat wooden deck on two bogies.
    FlatCar,
    /// A low-sided open rail wagon with a heaped load.
    GondolaCar,
    /// A wooden wagon on spoked wheels with a tongue for horses.
    HorseWagon,
    /// A needle-nosed dragster with huge rear wheels.
    Dragster,
    /// An open-wheel formula car.
    Formula,
    /// A cruiser motorcycle.
    Motorcycle,
    /// A platform cart with a push handle at its tail.
    Cart,
    /// A carved circus cage wagon, barred all round.
    CageWagon,
    /// A flying saucer standing on its lower disc.
    Saucer,
    /// A rear-loading garbage truck with a hooped compactor body and an open hopper.
    GarbageTruck,
}

#[cfg(test)]
impl Kind {
    /// Every vehicle kind, for the palette and wheel checks.
    const ALL: [Self; 39] = [
        Self::Sedan,
        Self::Wagon,
        Self::Limo,
        Self::Sports,
        Self::Supercar,
        Self::Van,
        Self::StepVan,
        Self::Motorhome,
        Self::Jeep,
        Self::FoodTruck,
        Self::Pickup,
        Self::Bus,
        Self::Truck,
        Self::Semi,
        Self::TowTruck,
        Self::MonsterTruck,
        Self::Tractor,
        Self::Dozer,
        Self::Combine,
        Self::Backhoe,
        Self::Locomotive,
        Self::Coach,
        Self::BoxCar,
        Self::Caboose,
        Self::SteamLocomotive,
        Self::Airship,
        Self::StreetSweeper,
        Self::Streetcar,
        Self::TankCar,
        Self::FlatCar,
        Self::GondolaCar,
        Self::HorseWagon,
        Self::Dragster,
        Self::Formula,
        Self::Motorcycle,
        Self::Cart,
        Self::CageWagon,
        Self::Saucer,
        Self::GarbageTruck,
    ];
}

/// What an optional vehicle feature is.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Roof lamps.
    LightBar,
    /// A short utility jib mounted in a pickup bed.
    Jib,
    /// Longitudinal or transverse paint bands.
    Stripes,
    /// An unlettered taxi roof sign.
    TaxiSign,
    /// A checker band.
    Checker,
    /// A row of side windows.
    Windows,
    /// A small unlettered postal emblem with pinstripes.
    PostalEmblem,
    /// A small unlettered roof mark.
    RoofMark,
    /// A raised serving hatch.
    Open,
    /// Plants in a pickup bed.
    Plants,
    /// A low, empty pickup deck.
    Flatbed,
    /// An enclosed truck body.
    Box,
    /// Crates on a truck deck.
    Crates,
    /// A canvas-covered truck bed.
    Canvas,
    /// A cement mixer drum.
    Mixer,
    /// A low trailer deck.
    Lowboy,
    /// A round tank behind a truck's cab, in trim.
    Tank,
    /// An orange line and a fire diamond on each side of a truck's tank.
    Hazard,
    /// A wide open bin with a heaped brown load on a truck.
    Tipper,
    /// A low hood with a small cab on its `-x` side, on a tipper.
    HalfCab,
    /// Four plank-sided crates, two by two, on a truck.
    CrateStack,
    /// Bevelled sides and a roof of five facets on a box car or coach.
    RoundRoof,
    /// A small red star on each side of a coach.
    Star,
    /// A wedge-cab diesel in paint, with two trim windscreens and three roof fans.
    Streamlined,
    /// A stack of round logs on a flat car.
    Logs,
    /// A canvas tilt on hoops over a horse wagon, its body weathered brown whatever the paint.
    Cover,
    /// Paired pointed rear fins on a custom coupe.
    RearFins,
    /// A white side panel bearing a red cross.
    Mark,
    /// Vertical ribs proud of a box car's sides.
    Ribs,
    /// A side door panel on a box car.
    Door,
    /// Roof doors swung open over a missile on a box car.
    Missile,
    /// A black stack on a caboose.
    Stack,
    /// A rider on a motorcycle.
    Rider,
    /// A high rear wing on a dragster.
    Wing,
    /// A raised rear wing on a formula car.
    HighWing,
    /// Yellow lamps on a saucer.
    Lights,
    /// An alien pilot seated on top of a saucer.
    Pilot,
    /// Stub wings with upright tip fins, twin guns and twin thrusters on a saucer.
    Fins,
    /// A passenger diesel's sloped wedge cab in trim, on a locomotive.
    WedgeCab,
}

/// What a vehicle row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which vehicle it is.
    pub kind: Kind,
    /// The body paint.
    pub paint: Paint,
    /// The trim paint, when the row gives one; the body paint otherwise.
    #[serde(default)]
    pub trim: Option<Paint>,
    /// The side the nose faces; the longer horizontal side when absent.
    #[serde(default)]
    pub front: Option<Side>,
    /// Optional features, each at most once.
    #[serde(default)]
    pub features: Vec<Feature>,
}

/// The local box and row colours a kind builder works in.
///
/// Shares are of `b`: `x` across, `y` up from its floor and `z` from tail (0) to nose (1).
#[derive(Clone, Debug)]
pub(super) struct Cx {
    /// The box the shares are of: the row's local box, centred in `x` and `z` and standing on
    /// `y = 0`, or for a kind that draws at true size one grown and shifted so that its faces
    /// fill that box.
    pub(super) b: Box3,
    /// The body paint colour.
    pub(super) paint: Colour,
    /// The trim colour, or the paint when the row has no trim.
    pub(super) trim: Colour,
    /// Whether the row gave a trim.
    pub(super) has_trim: bool,
    /// The site's detail tier.
    pub(super) detail: Detail,
    /// Whether the row asks for a light bar.
    pub(super) light_bar: bool,
    /// The optional row features.
    pub(super) features: Vec<Feature>,
    /// The row's `vehicle` draw stream.
    pub(super) rng: Rng,
    /// The row seed, used to distinguish seeded designs.
    pub(super) seed: u32,
    /// The road wheels drawn so far, whose hubs take turning holes once every piece is in.
    pub(super) road_wheels: RoadWheels,
}

impl Cx {
    /// Whether the row is a patrol car: a trim paint and a light bar.
    #[must_use]
    pub(super) fn is_patrol(&self) -> bool {
        self.has_trim && self.light_bar
    }

    /// Whether the row names `feature`.
    #[must_use]
    pub(super) fn has(&self, feature: Feature) -> bool {
        self.features.contains(&feature)
    }

    /// Makes the modern look reflect light off the vehicle's own materials in `pieces`: `glass`,
    /// chrome and gold fittings, and `bodywork`, the colours of its glossy paint.
    ///
    /// An olive row is military and stays matt.
    /// Call it before adding lamps, signs, loads or riders, which can share those colours.
    pub(super) fn shine(&self, pieces: &mut [Model], bodywork: &[Colour], glass: Colour) {
        if self.paint == Paint::Olive.colour() {
            return;
        }
        for piece in pieces {
            piece
                .sheen(Sheen::Paint, |c| bodywork.iter().any(|b| b.0 == c))
                .sheen(Sheen::Glass, |c| c == glass.0)
                .sheen(Sheen::Metal, |c| {
                    c == swatch::CHROME.0 || c == swatch::GOLD.0
                });
        }
    }

    /// The sub-box whose edges are the `x`, `y` and `z` shares of `b`, or `b` itself on error.
    #[must_use]
    pub(super) fn at(&self, x: [f32; 2], y: [f32; 2], z: [f32; 2]) -> Box3 {
        let [w, h, l] = self.b.size();
        let [x0, y0, z0] = self.b.min();
        Box3::from_min_max(
            [x0 + x[0] * w, y0 + y[0] * h, z0 + z[0] * l],
            [x0 + x[1] * w, y0 + y[1] * h, z0 + z[1] * l],
        )
        .unwrap_or(self.b)
    }

    /// This context with its box cut to the `x` shares.
    #[must_use]
    pub(super) fn narrowed(&self, x: [f32; 2]) -> Self {
        Self {
            b: self.at(x, [0.0, 1.0], [0.0, 1.0]),
            features: self.features.clone(),
            rng: self.rng.clone(),
            road_wheels: Rc::clone(&self.road_wheels),
            ..*self
        }
    }

    /// The point at shares `(x, y, z)` of `b`.
    #[must_use]
    pub(super) fn pt(&self, x: f32, y: f32, z: f32) -> [f32; 3] {
        self.b.point_at([x, y, z])
    }

    /// [`axle`] in `b` with wide hubs, whose holes turn as the vehicle drives.
    #[must_use]
    pub(super) fn road_axle(&self, b: Box3, z: f32, w: Wheel, hub: Colour) -> Model {
        let w = road(w);
        self.road_wheels
            .borrow_mut()
            .extend(axle_ends(b, z, w).map(|(centre, side)| (centre, w, side)));
        axle(b, z, w, swatch::TYRE, hub)
    }

    /// [`wheel`] with a wide hub, whose holes turn as the vehicle drives.
    #[must_use]
    pub(super) fn road_wheel(&self, centre: [f32; 3], w: Wheel, outer: Side, hub: Colour) -> Model {
        let w = road(w);
        self.road_wheels.borrow_mut().push((centre, w, outer));
        wheel(centre, w, outer, swatch::TYRE, hub)
    }

    /// [`bogie`] in `b` with wide hubs, whose holes turn as the vehicle drives.
    #[must_use]
    pub(super) fn road_bogie(&self, b: Box3, w: Wheel, frame: Colour, hub: Colour) -> Model {
        let w = road(w);
        for z in [0.25, 0.75] {
            self.road_wheels
                .borrow_mut()
                .extend(axle_ends(b, z, w).map(|(centre, side)| (centre, w, side)));
        }
        bogie(b, w, frame, swatch::TYRE, hub)
    }

    /// `got` widened to hold the holes of the road wheels drawn so far, which stand proud of
    /// their hubs.
    fn with_holes(&self, got: Box3) -> Box3 {
        let (mut lo, mut hi) = (got.min(), got.max());
        for &(centre, w, outer) in self.road_wheels.borrow().iter() {
            let x = hole_face(centre, w, outer);
            lo[0] = lo[0].min(x);
            hi[0] = hi[0].max(x);
        }
        Box3::from_min_max(lo, hi).unwrap_or(got)
    }

    /// A wheel of `radius_share_of_height` of the height and `width_share_of_width` of the width.
    #[must_use]
    pub(super) fn wheel(
        &self,
        radius_share_of_height: f32,
        width_share_of_width: f32,
        hub: f32,
    ) -> Wheel {
        let [w, h, _] = self.b.size();
        Wheel::for_detail(
            radius_share_of_height * h,
            width_share_of_width * w,
            hub,
            self.detail,
        )
    }
}

/// Paints `ring` on the `on` side of the local box, over the faces of `model` within `reach` of
/// it.
///
/// The mark is not budgeted here: the budget that takes `model` pays for it.
pub(super) fn painted(
    model: &mut Model,
    cx: &Cx,
    on: On,
    reach: f32,
    ring: &[[f32; 2]],
    colour: Colour,
) {
    mark(cx.b, on, reach, ring, colour).lay(model, &mut Budget(u32::MAX));
}

/// Paints the same `z` by `y` rectangle on both sides of `model`, whose walls stand at the `x`
/// shares.
pub(super) fn painted_sides(
    model: &mut Model,
    cx: &Cx,
    x: [f32; 2],
    z: [f32; 2],
    y: [f32; 2],
    colour: Colour,
) {
    for on in [On::Left(x[0]), On::Right(x[1])] {
        painted(model, cx, on, 0.02, &rect(z, y), colour);
    }
}

/// `pieces` as one, so that marks can lie across them.
pub(super) fn joined(pieces: impl IntoIterator<Item = Model>) -> Model {
    let mut whole = Model::new();
    for piece in pieces {
        whole.push(piece);
    }
    whole
}

/// A flat box piece at the given shares of the local box.
pub(super) fn box_piece(cx: &Cx, x: [f32; 2], y: [f32; 2], z: [f32; 2], colour: Colour) -> Model {
    let mut model = Model::new();
    model.add(Solid::box_(cx.at(x, y, z)), colour, Look::Flat);
    model
}

/// A night-lit box piece at the given shares of the local box.
pub(super) fn night_box_piece(
    cx: &Cx,
    x: [f32; 2],
    y: [f32; 2],
    z: [f32; 2],
    colour: Colour,
) -> Model {
    let mut model = Model::new();
    model.add(Solid::box_(cx.at(x, y, z)), colour, Look::NightLit);
    model
}

/// A tapered box piece at the given shares, with `taper_box` insets in `[-x, +x, -z, +z]` order.
pub(super) fn tapered_piece(
    cx: &Cx,
    x: [f32; 2],
    y: [f32; 2],
    z: [f32; 2],
    insets: [f32; 4],
    colour: Colour,
) -> Model {
    let mut model = Model::new();
    model.add(
        taper_box(insets, true).fit_box(cx.at(x, y, z)),
        colour,
        Look::Flat,
    );
    model
}

/// A rod piece from share point `a` to share point `b`.
pub(super) fn rod_piece(
    cx: &Cx,
    a: [f32; 3],
    b: [f32; 3],
    radius: f32,
    sides: usize,
    colour: Colour,
) -> Model {
    let mut model = Model::new();
    model.add(
        rod(
            cx.pt(a[0], a[1], a[2]),
            cx.pt(b[0], b[1], b[2]),
            radius,
            sides,
        ),
        colour,
        Look::Flat,
    );
    model
}

/// A Gouraud-shaded round part lying lengthwise about `centre` (width and height shares), of
/// `half` widths and heights, lofted through `[length share, radius share]` stations.
pub(super) fn round_piece(
    cx: &Cx,
    centre: [f32; 2],
    half: [f32; 2],
    stations: &[[f32; 2]],
    sides: usize,
    colour: Colour,
) -> Model {
    let [x, y, _] = cx.pt(centre[0], centre[1], 0.0);
    let round = Round {
        axis: Axis::Z,
        centre: [x, y, 0.0],
        radii: [half[0] * cx.b.width(), half[1] * cx.b.height()],
        sides,
        turn: 0.5,
    };
    let rings: Vec<_> = stations
        .iter()
        .map(|&[z, share]| round.ring(cx.pt(0.0, 0.0, z)[2], share))
        .collect();
    gouraud_loft(&rings, colour)
}

/// A Gouraud-shaded upright round part at `[x, z]` shares, lofted through `[height share,
/// radius share of the width]` stations.
pub(super) fn stack_piece(
    cx: &Cx,
    at: [f32; 2],
    stations: &[[f32; 2]],
    sides: usize,
    colour: Colour,
) -> Model {
    let [x, _, z] = cx.pt(at[0], 0.0, at[1]);
    let round = Round {
        axis: Axis::Y,
        centre: [x, 0.0, z],
        radii: [cx.b.width(); 2],
        sides,
        turn: 0.0,
    };
    let rings: Vec<_> = stations
        .iter()
        .map(|&[y, share]| round.ring(cx.pt(0.0, y, 0.0)[1], share))
        .collect();
    gouraud_loft(&rings, colour)
}

/// The capped, smooth-sided loft of `rings`, empty when the loft refuses them.
fn gouraud_loft(rings: &[Vec<[f32; 3]>], colour: Colour) -> Model {
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(rings, Caps::Both, SideShading::Smooth) {
        model.add(solid, colour, Look::Gouraud);
    }
    model
}

/// White head lamps at the nose and red tail lamps at the tail, both at height shares `y`.
///
/// White head lamps are night-lit; flat red tail lamps keep their colour in film renders.
pub(super) fn lamps(cx: &Cx, y: [f32; 2]) -> Model {
    // Let the outer half of each tail lamp sit behind the rear wall.
    lamps_at(cx, y, 0.02)
}

/// White night-lit head lamps and flat red tail lamps at the supplied rear-edge share.
pub(super) fn lamps_at(cx: &Cx, y: [f32; 2], tail_edge: f32) -> Model {
    lamps_split(cx, y, y, tail_edge)
}

/// As [`lamps_at`], with the head lamps at height shares `head` and the tail lamps at `tail`.
pub(super) fn lamps_split(cx: &Cx, head: [f32; 2], tail: [f32; 2], tail_edge: f32) -> Model {
    let mut model = Model::new();
    for x in [[0.16, 0.30], [0.70, 0.84]] {
        model.push(night_box_piece(cx, x, head, [0.96, 1.0], swatch::WHITE));
        model.push(box_piece(
            cx,
            x,
            tail,
            [tail_edge - 0.018, tail_edge + 0.002],
            swatch::RED,
        ));
    }
    model
}

/// A shaded variant of `paint` for exposed tops: slate for blue/navy paints, whose darker
/// variants snap into the water ramp on level faces, else `paint` darkened by `factor`.
pub(super) fn shade(paint: Colour, factor: f32) -> Colour {
    if paint == Paint::Blue.colour() || paint == Paint::Navy.colour() {
        Paint::Slate.colour()
    } else {
        paint.darker(factor)
    }
}

/// The colour a level face takes instead of `paint`, when `paint` would draw unmarked level
/// faces as water in the modern look: slate, the nearest colour the island palette holds that is not
/// a water blue.
///
/// Only the row's paint and trim are covered; a recipe that darkens or lightens a paint
/// repaints the variant itself, and the water gate catches one that forgets.
fn level_paint(paint: Paint) -> Option<Colour> {
    match paint {
        Paint::Blue | Paint::Navy => Some(Paint::Slate.colour()),
        _ => None,
    }
}

/// `drawing` moved and grown by what `got`, drawn in it, misses of `whole`.
#[expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]
fn regrown(drawing: Box3, got: Box3, whole: Box3) -> Box3 {
    let (mut lo, mut hi) = (drawing.min(), drawing.max());
    for a in 0..3 {
        let k = (whole.max()[a] - whole.min()[a]) / (got.max()[a] - got.min()[a]).max(1e-6);
        let to = |v: f32| whole.min()[a] + (v - got.min()[a]) * k;
        (lo[a], hi[a]) = (to(lo[a]), to(hi[a]));
    }
    Box3::from_min_max(lo, hi).unwrap_or(drawing)
}

impl Recipe for Vehicle {
    const NAME: &'static str = "vehicle";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let (size, frame) = body::heading(site.size, p.front);
        let whole = Box3::from_size(size).unwrap_or_else(|_| Box3::unit());
        let paint = p.paint.colour();
        let mut cx = Cx {
            b: whole,
            paint,
            trim: p.trim.map_or(paint, Paint::colour),
            has_trim: p.trim.is_some(),
            detail: site.detail(),
            light_bar: p.features.contains(&Feature::LightBar),
            features: p.features.clone(),
            rng: site.rng("vehicle"),
            seed: site.seed,
            road_wheels: Rc::default(),
        };
        let draw = |cx: &Cx| match p.kind {
            Kind::Sedan => car::sedan(cx),
            Kind::Wagon => car::wagon(cx),
            Kind::Limo => car::limo(cx),
            Kind::Sports => car::sports(cx),
            Kind::Supercar => car::supercar(cx),
            Kind::Van
            | Kind::StepVan
            | Kind::Motorhome
            | Kind::Jeep
            | Kind::FoodTruck
            | Kind::Pickup
            | Kind::Bus
            | Kind::Combine
            | Kind::Backhoe => road::build(p.kind, cx),
            Kind::Truck => truck::truck(cx),
            Kind::GarbageTruck => truck::garbage_truck(cx),
            Kind::Semi => truck::semi(cx),
            Kind::Tractor => road::tractor(cx),
            Kind::Dozer => road::dozer(cx),
            Kind::TowTruck => truck::tow_truck(cx),
            Kind::MonsterTruck => truck::monster_truck(cx),
            Kind::Locomotive => rail::locomotive(cx),
            Kind::Coach => rail::coach(cx),
            Kind::BoxCar => rail::box_car(cx),
            Kind::Caboose => rail::caboose(cx),
            Kind::SteamLocomotive => freight::steam_locomotive(cx),
            Kind::Airship => wagon::airship(cx),
            Kind::StreetSweeper => wagon::street_sweeper(cx),
            Kind::Streetcar => freight::streetcar(cx),
            Kind::TankCar => freight::tank_car(cx),
            Kind::FlatCar => freight::flat_car(cx),
            Kind::GondolaCar => freight::gondola_car(cx),
            Kind::HorseWagon => wagon::horse_wagon(cx),
            Kind::Dragster => special::dragster(cx),
            Kind::Formula => special::formula(cx),
            Kind::Motorcycle => special::motorcycle(cx),
            Kind::Cart => special::cart(cx),
            Kind::CageWagon => special::cage_wagon(cx),
            Kind::Saucer => special::saucer(cx),
        };
        // Round parts do not grow with every side of the drawing box, so it takes a few
        // passes to settle.
        for _ in 0..4 {
            let (mut budget, mut trial) = (site.budget(), Model::new());
            cx.road_wheels.borrow_mut().clear();
            for piece in draw(&cx) {
                trial.try_add(&mut budget, piece);
            }
            if let Some(got) = trial.face_bounds().map(|got| cx.with_holes(got)) {
                cx.b = regrown(cx.b, got, whole);
            }
        }
        cx.road_wheels.borrow_mut().clear();
        let pieces = draw(&cx);
        let mut budget = site.budget();
        let mut local = Model::new();
        let mut all = true;
        for piece in pieces {
            all &= local.try_add(&mut budget, piece);
        }
        // A mark on a piece the budget left out would have nothing under it.
        if all && p.kind == Kind::Sedan {
            for mark in car::sedan_marks(&cx) {
                mark.lay(&mut local, &mut budget);
            }
        }
        // Last, so that the holes never cost the row a piece or a mark.
        for &(centre, wheel, side) in cx.road_wheels.borrow().iter() {
            hub_holes(&mut local, &mut budget, centre, wheel, side, swatch::TYRE);
        }
        // The postal emblem is navy whatever the row's paints are.
        let emblem = p
            .features
            .contains(&Feature::PostalEmblem)
            .then_some(Paint::Navy);
        for paint in [p.paint, p.trim.unwrap_or(p.paint)]
            .into_iter()
            .chain(emblem)
        {
            if let Some(deck) = level_paint(paint) {
                local = local.recolour_level(paint.colour(), deck);
            }
        }
        m.push(local.apply(frame));
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let allowed: &[Feature] = match p.kind {
            Kind::Sedan => &[
                Feature::LightBar,
                Feature::Stripes,
                Feature::TaxiSign,
                Feature::Checker,
            ],
            Kind::Van => &[
                Feature::Stripes,
                Feature::Windows,
                Feature::PostalEmblem,
                Feature::LightBar,
            ],
            Kind::StepVan => &[Feature::RoofMark],
            Kind::Motorhome | Kind::Bus => &[Feature::Stripes],
            Kind::FoodTruck => &[Feature::Open],
            Kind::Pickup => &[
                Feature::Plants,
                Feature::Flatbed,
                Feature::LightBar,
                Feature::Jib,
            ],
            Kind::Truck => &[
                Feature::LightBar,
                Feature::Box,
                Feature::Flatbed,
                Feature::Crates,
                Feature::Canvas,
                Feature::Mixer,
                Feature::Lowboy,
                Feature::Mark,
                Feature::Tank,
                Feature::Hazard,
                Feature::Tipper,
                Feature::HalfCab,
                Feature::CrateStack,
            ],
            Kind::Sports => &[Feature::RearFins],
            Kind::MonsterTruck | Kind::Wagon => &[Feature::LightBar],
            Kind::Limo
            | Kind::Supercar
            | Kind::Jeep
            | Kind::Semi
            | Kind::TowTruck
            | Kind::Tractor
            | Kind::Dozer
            | Kind::Combine
            | Kind::Backhoe
            | Kind::Cart
            | Kind::CageWagon
            | Kind::SteamLocomotive
            | Kind::Airship
            | Kind::StreetSweeper
            | Kind::Streetcar
            | Kind::TankCar
            | Kind::GondolaCar
            | Kind::GarbageTruck => &[],
            Kind::Coach => &[Feature::RoundRoof, Feature::Star],
            Kind::Locomotive => &[Feature::WedgeCab, Feature::Streamlined],
            Kind::BoxCar => &[
                Feature::Ribs,
                Feature::Door,
                Feature::Missile,
                Feature::RoundRoof,
            ],
            Kind::FlatCar => &[Feature::Logs],
            Kind::HorseWagon => &[Feature::Cover],
            Kind::Caboose => &[Feature::Stack],
            Kind::Dragster => &[Feature::Wing],
            Kind::Formula => &[Feature::HighWing],
            Kind::Motorcycle => &[Feature::Rider],
            Kind::Saucer => &[Feature::Lights, Feature::Pilot, Feature::Fins],
        };
        let mut seen = Vec::new();
        for feature in &p.features {
            if !allowed.contains(feature) {
                return Err(RecipeError::invalid(
                    "a feature does not fit this vehicle kind",
                ));
            }
            if seen.contains(feature) {
                return Err(RecipeError::invalid("a feature cannot repeat"));
            }
            seen.push(*feature);
        }
        for (feature, needs, message) in [
            (Feature::Hazard, Feature::Tank, "hazard marks need a tank"),
            (
                Feature::HalfCab,
                Feature::Tipper,
                "a half cab needs a tipper",
            ),
            (
                Feature::Streamlined,
                Feature::WedgeCab,
                "a streamlined cab needs a wedge cab",
            ),
        ] {
            if p.features.contains(&feature) && !p.features.contains(&needs) {
                return Err(RecipeError::invalid(message));
            }
        }
        if p.features.contains(&Feature::RoundRoof) && p.features.contains(&Feature::Missile) {
            return Err(RecipeError::invalid(
                "an open missile car has no round roof",
            ));
        }
        let loads = [
            Feature::Box,
            Feature::Flatbed,
            Feature::Crates,
            Feature::Canvas,
            Feature::Mixer,
            Feature::Lowboy,
            Feature::Tank,
            Feature::Tipper,
            Feature::CrateStack,
        ];
        if p.features.iter().filter(|f| loads.contains(f)).count() > 1 {
            return Err(RecipeError::invalid("a truck carries one load"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use stunt_core::sod::ROLL_OPERAND;

    use super::*;
    use crate::solid::{facet, unit};
    use crate::testing::{CheckOpts, RecipeCase, RowSite, check_rows, corners_in, recipe_case};
    use stunt_core::contracts::Sheen;
    use stunt_core::world::OpenModelMesh;

    /// A row's parameters from its parts.
    fn row_params(kind: Kind, paint: Paint, trim: Option<Paint>, features: Vec<Feature>) -> Params {
        Params {
            kind,
            paint,
            trim,
            front: None,
            features,
        }
    }

    /// The mesh of `params` built in `size` at `budget`.
    fn mesh_for(params: &Params, size: [f32; 3], budget: u32) -> OpenModelMesh {
        mesh_for_seed(params, size, budget, 0)
    }

    /// The mesh of `params` built with the row `seed`.
    fn mesh_for_seed(params: &Params, size: [f32; 3], budget: u32, seed: u32) -> OpenModelMesh {
        let site = Site { size, seed, budget };
        let mut m = Model::new();
        Vehicle::build(params, &site, &mut m);
        m.finish_with(size, Vehicle::fit(params))
    }

    /// The min and max `y` coordinates carrying `colour` in `mesh`.
    fn colour_y_bounds(mesh: &OpenModelMesh, colour: Colour) -> Option<[f32; 2]> {
        let points = corners_in(mesh, colour);
        let bounds = points
            .iter()
            .fold([f32::INFINITY, f32::NEG_INFINITY], |[lo, hi], p| {
                [lo.min(p[1]), hi.max(p[1])]
            });
        (!points.is_empty()).then_some(bounds)
    }

    /// How many corners of `mesh` carry `colour` in the lowest or highest third of `axis`.
    fn colour_in_third(mesh: &OpenModelMesh, axis: usize, high: bool, colour: Colour) -> usize {
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for (corners, _) in &mesh.triangles {
            for p in corners {
                lo = lo.min(p[axis]);
                hi = hi.max(p[axis]);
            }
        }
        let span = hi - lo;
        let (from, to) = if high {
            (lo + 2.0 * span / 3.0, hi)
        } else {
            (lo, lo + span / 3.0)
        };
        corners_in(mesh, colour)
            .iter()
            .filter(|p| p[axis] >= from && p[axis] <= to)
            .count()
    }

    /// The side-view extent, `[x0, x1, y0, y1, z0, z1]`, of each connected group of tyre
    /// triangles in `mesh`.
    fn tyres(mesh: &OpenModelMesh) -> Vec<[f32; 6]> {
        let key = |p: [f32; 3]| p.map(|c| ((c * 2000.0).round() + 0.0).to_bits());
        let mut groups: Vec<(Vec<[u32; 3]>, [f32; 6])> = Vec::new();
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if colours.first() != Some(&swatch::TYRE.0) {
                continue;
            }
            let mut keys: Vec<[u32; 3]> = corners.iter().map(|&p| key(p)).collect();
            let mut b = [f32::MAX, f32::MIN, f32::MAX, f32::MIN, f32::MAX, f32::MIN];
            for p in corners {
                for (axis, &c) in p.iter().enumerate() {
                    b[2 * axis] = b[2 * axis].min(c);
                    b[2 * axis + 1] = b[2 * axis + 1].max(c);
                }
            }
            let mut i = 0;
            while i < groups.len() {
                if groups[i].0.iter().any(|k| keys.contains(k)) {
                    let (other, o) = groups.swap_remove(i);
                    keys.extend(other);
                    for axis in 0..3 {
                        b[2 * axis] = b[2 * axis].min(o[2 * axis]);
                        b[2 * axis + 1] = b[2 * axis + 1].max(o[2 * axis + 1]);
                    }
                } else {
                    i += 1;
                }
            }
            groups.push((keys, b));
        }
        // The holes on a hub are tyre-coloured but flat, and no tyre is.
        groups
            .into_iter()
            .map(|(_, b)| b)
            .filter(|b| b[1] - b[0] > 1e-4)
            .collect()
    }

    #[test]
    fn no_two_tyres_on_a_side_overlap_in_side_view() {
        for case in row_cases() {
            for &(size, (budget, _)) in row_site(case.label) {
                // The check below runs along z, so the longer side goes there.
                let size = [size[0].min(size[2]), size[1], size[0].max(size[2])];
                let wheels = tyres(&mesh_for(&case.params, size, budget));
                for (i, a) in wheels.iter().enumerate() {
                    for b in &wheels[i + 1..] {
                        if a[1] < b[0] || b[1] < a[0] {
                            continue;
                        }
                        let radius = |w: &[f32; 6]| (w[5] - w[4]) / 2.0;
                        let mid =
                            |w: &[f32; 6]| [f32::midpoint(w[2], w[3]), f32::midpoint(w[4], w[5])];
                        let ([ay, az], [by, bz]) = (mid(a), mid(b));
                        let gap = (ay - by).hypot(az - bz) - radius(a) - radius(b);
                        let least = 0.05 * radius(a).min(radius(b));
                        // A wheel drawn in two groups has one centre.
                        let same = (ay - by).hypot(az - bz) < 0.5 * radius(a);
                        assert!(same || gap >= least, "{}: tyres {gap} m apart", case.label);
                    }
                }
            }
        }
    }

    /// Whether `kind` is a rail or freight car.
    fn is_rail(kind: Kind) -> bool {
        matches!(
            kind,
            Kind::Locomotive
                | Kind::Coach
                | Kind::BoxCar
                | Kind::Caboose
                | Kind::SteamLocomotive
                | Kind::Streetcar
                | Kind::TankCar
                | Kind::FlatCar
                | Kind::GondolaCar
        )
    }

    /// The wheels of a `case` that turn.
    fn turning_wheels(params: &Params) -> usize {
        let has = |f| params.features.contains(&f);
        let truck_axles = if has(Feature::Lowboy) {
            4
        } else if has(Feature::Mixer) || has(Feature::Tank) || has(Feature::Flatbed) {
            3
        } else {
            2
        };
        match params.kind {
            // No wheels, or tracks, or wheels too small or too many-spoked to turn.
            Kind::Airship | Kind::Saucer | Kind::Dozer | Kind::Cart | Kind::CageWagon => 0,
            Kind::Motorcycle => 2,
            Kind::Truck => 2 * truck_axles,
            Kind::GarbageTruck => 6,
            Kind::Semi
            | Kind::Locomotive
            | Kind::Coach
            | Kind::BoxCar
            | Kind::Caboose
            | Kind::Streetcar
            | Kind::TankCar
            | Kind::FlatCar
            | Kind::GondolaCar => 8,
            Kind::SteamLocomotive => 18,
            _ => 4,
        }
    }

    #[test]
    fn every_road_wheel_turns_about_one_axis_inside_a_still_tyre() {
        for case in row_cases() {
            let wheels = match case.label {
                // The bulldog diesel rides on two three-axle trucks.
                "yellow-locomotive" => 12,
                _ => turning_wheels(&case.params),
            };
            // The budget a row placed once gets, not the game shape's own count.
            for &(size, (tris, _)) in row_site(case.label) {
                let mesh = mesh_for(&case.params, size, budget(tris, 0));
                // A row longer in x with no explicit front is turned 90° by `body::heading`.
                let (want_axis, flat_dim) = if size[0] > size[2] && case.params.front.is_none() {
                    ([0.0, 0.0, -1.0], 2)
                } else {
                    ([1.0, 0.0, 0.0], 0)
                };
                let mut marks = std::collections::BTreeMap::new();
                for joint in &mesh.joints {
                    assert_eq!(joint.operand, ROLL_OPERAND, "{}", case.label);
                    assert!(
                        joint
                            .axis
                            .iter()
                            .zip(want_axis)
                            .all(|(a, b)| (a - b).abs() < 1e-5),
                        "{}: axis {:?} != {want_axis:?}",
                        case.label,
                        joint.axis
                    );
                    *marks.entry(joint.pivot.map(f32::to_bits)).or_insert(0) +=
                        joint.triangles.len();
                    // A wagon turns its spokes; any other wheel only the flat holes on its
                    // hub, so neither the tyre nor the hub turns.
                    for i in joint.triangles.clone() {
                        let ((corners, _), colour) = (mesh.triangles[i], mesh.corner_colours[i][0]);
                        let flat = corners
                            .iter()
                            .all(|p| (p[flat_dim] - corners[0][flat_dim]).abs() < 1e-4);
                        assert!(
                            if case.params.kind == Kind::HorseWagon {
                                colour == swatch::WOOD.0
                            } else {
                                colour == swatch::TYRE.0 && flat
                            },
                            "{}: a tyre or hub turns",
                            case.label
                        );
                    }
                }
                assert_eq!(marks.len(), wheels, "{}: turning wheels", case.label);
                // Five holes of two triangles, or more spokes than that.
                assert!(
                    marks.values().all(|&n| n >= 10),
                    "{}: holes missing {marks:?}",
                    case.label
                );
            }
        }
    }

    #[test]
    fn hub_holes_never_cost_a_row_a_piece_or_a_mark() {
        let mut checked = Vec::new();
        for case in row_cases() {
            for &(size, _) in row_site(case.label) {
                // One budget in each detail tier.
                for budget in [299, 999, 2000] {
                    let mesh = mesh_for(&case.params, size, budget);
                    let holes: usize = mesh
                        .joints
                        .iter()
                        .flat_map(|joint| joint.triangles.clone())
                        .filter(|&i| mesh.corner_colours[i][0] == swatch::TYRE.0)
                        .count();
                    let rest = u32::try_from(mesh.triangles.len() - holes).expect("a small model");
                    // With room for everything but the holes, at the same detail.
                    if holes > 0 && Detail::from_budget(rest) == Detail::from_budget(budget) {
                        let tight = mesh_for(&case.params, size, rest);
                        // Holes are all that turn on a road wheel, so none means no joint.
                        if case.params.kind != Kind::HorseWagon {
                            assert!(tight.joints.is_empty(), "{}: a hole first", case.label);
                        }
                        assert_eq!(tight.triangles.len(), rest as usize, "{}", case.label);
                        checked.push(case.params.kind);
                    }
                }
            }
        }
        for kind in [
            Kind::Sedan,
            Kind::Truck,
            Kind::Motorcycle,
            Kind::BoxCar,
            Kind::SteamLocomotive,
        ] {
            assert!(checked.contains(&kind), "no {kind:?} row checked");
        }
    }

    #[test]
    fn a_car_sized_to_its_box_keeps_round_wheels() {
        let params = row_params(Kind::Supercar, Paint::Tan, None, Vec::new());
        let mesh = mesh_for(&params, [0.6, 0.3, 1.1], 2000);
        let tyre = corners_in(&mesh, swatch::TYRE);
        let front: Vec<[f32; 3]> = tyre.into_iter().filter(|p| p[2] > 0.0).collect();
        let span = |k: usize| {
            let values = front.iter().map(|p| p[k]);
            values.clone().fold(f32::MIN, f32::max) - values.fold(f32::MAX, f32::min)
        };
        let ratio = span(2) / span(1);
        assert!((ratio - 1.0).abs() < 0.02, "{ratio}");
    }

    #[test]
    fn a_police_light_bar_stays_raised() {
        let params = row_params(
            Kind::Sedan,
            Paint::White,
            Some(Paint::Black),
            vec![Feature::LightBar],
        );
        let mut mesh = mesh_for(&params, [0.6, 0.6, 1.4], 2000);
        mesh.triangles.truncate(mesh.triangles.len() - mesh.decals);
        mesh.decals = 0;
        assert!(!corners_in(&mesh, swatch::BLUE).is_empty());
    }

    /// The box and budget of each row a case stands for.
    fn row_site(label: &str) -> &'static [RowSite] {
        match label {
            "police-sedan" => &[([0.6, 0.6, 1.4], (2000, 0))],
            "police-wagon" => &[([0.62, 0.53, 1.46], (2000, 0))],
            "race-sedan" => &[([0.8, 0.5, 1.7], (2000, 0))],
            "taxi" => &[([0.5, 0.34, 1.0], (2000, 0))],
            "wagon" => &[([0.8, 0.6, 2.11], (2000, 0))],
            "white-limo" | "black-limo" => &[([0.62, 0.5, 2.5], (2000, 0))],
            "sports-coupe" | "sports-car" => &[([0.6, 0.41, 1.57], (2000, 0))],
            "supercar" => &[([0.6, 0.3, 1.1], (2000, 0))],
            "striped-van-a" | "striped-van-b" | "postal-van" => &[([0.74, 0.78, 2.2], (2000, 0))],
            "blue-minibus" | "brown-minibus" | "panel-van" => &[([0.62, 0.62, 1.43], (2000, 0))],
            "military-van" => &[([0.8, 1.03, 1.56], (2000, 0))],
            "plain-van" => &[([0.8, 0.8, 2.0], (2000, 0))],
            "swat-van" => &[([0.8, 0.92, 1.92], (2000, 0))],
            "tan-pickup-light-bar" => &[([1.0, 0.82, 2.5], (2000, 0))],
            "step-van" => &[([0.76, 1.1, 1.46], (2000, 0))],
            "motorhome" => &[([0.8, 0.77, 2.18], (2000, 0))],
            "jeep" => &[([0.8, 0.8, 1.68], (2000, 0))],
            "closed-food-truck" => &[([0.84, 1.09, 2.08], (2000, 0))],
            "open-food-truck" => &[([1.2, 1.1, 2.1], (2000, 0))],
            "pickup-plants" | "pickup-flatbed" => &[([0.8, 0.95, 2.82], (2000, 0))],
            "school-bus" => &[([0.62, 0.77, 2.14], (2000, 0))],
            "finned-coupe" => &[([0.5, 0.26, 0.94], (2000, 0))],
            "combine" => &[([1.52, 1.25, 2.85], (2000, 0))],
            "farm-tractor" => &[([0.98, 1.17, 2.48], (2481, 0))],
            "dozer" => &[([1.0, 0.78, 1.92], (1600, 0))],
            "backhoe" => &[([0.7, 1.43, 3.3], (2000, 0))],
            "row-0x411c" => &[([1.04, 1.72, 2.5], (2000, 0))],
            "monster-truck" => &[([0.98, 1.07, 1.56], (1814, 0))],
            "tow-truck" => &[([0.8, 0.7, 1.9], (191, 0))],
            "crates-truck" => &[([1.04, 1.1, 2.5], (535, 0))],
            "canvas-truck" => &[([1.22, 1.86, 3.69], (1443, 0))],
            "mixer-truck" => &[([1.06, 1.14, 3.03], (194, 0))],
            "low-flatbed-truck" => &[([0.78, 0.93, 3.05], (2568, 0))],
            "lowboy-truck" => &[([1.0, 1.02, 6.62], (2587, 0))],
            "gas-truck" => &[([0.8, 0.9, 2.8], (1650, 0))],
            "rescue-truck" => &[([0.8, 0.82, 1.71], (116, 0))],
            "marked-truck" => &[([0.7, 0.66, 1.57], (1844, 0))],
            "white-airship" => &[([11.68, 10.51, 35.02], (210, 0))],
            "row-0x4164" => &[([11.72, 10.55, 35.16], (210, 0))],
            "maroon-semi" => &[([0.74, 0.77, 3.28], (344, 0))],
            "red-semi" => &[([0.8, 0.88, 4.15], (385, 0))],
            "cage-wagon" => &[([2.14, 1.72, 0.86], (326, 0))],
            "cart" => &[([0.24, 0.23, 0.53], (526, 0))],
            "maroon-dragster" => &[([0.8, 0.7, 2.0], (1748, 0))],
            "blue-dragster" => &[([0.8, 0.7, 2.0], (1260, 0))],
            "winged-dragster" => &[([0.8, 0.54, 2.06], (1444, 0))],
            "red-dragster" => &[([0.8, 0.54, 2.06], (704, 0))],
            "green-formula" => &[([0.64, 0.44, 1.06], (1262, 0))],
            "indy-formula" => &[([0.96, 0.56, 1.6], (1286, 0))],
            "grey-saucer" => &[([21.7, 5.42, 21.7], (1760, 0))],
            "pilot-saucer" => &[
                ([2.0, 0.51, 1.99], (634, 0)),
                ([4.0, 1.03, 4.0], (634, 0)),
                ([8.0, 2.06, 8.0], (634, 0)),
            ],
            "chopper" => &[([0.33, 0.47, 0.75], (1645, 0))],
            "row-0x3e3a" => &[([0.78, 1.08, 3.05], (2614, 0))],
            "row-0x4119" => &[([1.0, 1.1, 2.4], (554, 0))],
            "row-0x411a" => &[([0.83, 0.81, 2.41], (132, 0))],
            "row-0x4122" => &[([2.02, 1.22, 3.66], (2346, 0))],
            "row-0x412c" => &[([0.66, 0.33, 2.06], (39, 0))],
            "row-0x4138" => &[([0.98, 0.98, 1.56], (1231, 0))],
            "row-0x4159" => &[([1.01, 0.75, 1.87], (879, 0))],
            "row-0x4161" => &[([0.8, 0.95, 2.82], (1154, 0))],
            "row-0x4171" => &[([0.3, 0.32, 0.76], (1648, 0))],
            "steam-engine" => &[([0.94, 1.22, 4.14], (2805, 0))],
            "navy-coach" => &[([0.6, 0.9, 3.1], (2108, 0))],
            "navy-diesel" => &[([0.8, 1.0, 4.0], (2495, 0))],
            "slate-box-car" => &[([0.7, 1.35, 4.2], (1028, 0))],
            "ribbed-box-car" => &[([0.74, 1.02, 3.66], (2024, 0))],
            "khaki-door-box-car" => &[
                ([0.7, 1.35, 4.2], (1030, 0)),
                ([0.74, 1.08, 3.66], (2040, 0)),
            ],
            "slate-door-box-car" => &[([0.7, 1.35, 4.2], (2030, 0))],
            "maroon-caboose-stack" => &[([0.7, 1.67, 4.2], (1084, 0))],
            "maroon-caboose" => &[([0.7, 1.58, 4.2], (1050, 0))],
            "yellow-locomotive" => &[([0.71, 0.7, 2.62], (1640, 0))],
            "red-caboose" => &[([3.4, 1.8, 1.2], (1062, 0))],
            "tan-coach" => &[([2.79, 1.24, 0.94], (1056, 0))],
            "grey-coach" => &[([0.74, 1.22, 3.66], (1056, 0))],
            "olive-box-car" => &[([0.74, 1.22, 3.66], (2028, 0))],
            "missile-box-car" => &[([1.1, 1.22, 3.66], (2188, 0))],
            "row-0x4108" => &[([0.7, 1.35, 4.2], (2050, 0))],
            "row-0x4109" => &[([0.7, 1.35, 4.2], (1026, 0))],
            "row-0x4124" => &[([4.2, 0.33, 0.7], (2034, 0))],
            "row-0x4125" => &[([0.76, 0.23, 2.32], (1516, 0))],
            "row-0x4129" => &[([0.6, 0.7, 1.7], (2074, 0))],
            "row-0x4135" => &[([1.2, 0.8, 3.0], (2207, 0))],
            "row-0x413a" => &[([0.8, 1.4, 3.0], (2052, 0))],
            "row-0x413d" => &[([4.2, 0.95, 0.7], (2046, 0))],
            "row-0x415a" => &[([0.7, 0.82, 3.11], (2088, 0))],
            "row-0x415b" => &[([0.88, 0.68, 2.08], (2074, 0))],
            "row-0x415e" => &[([0.98, 1.34, 2.92], (2600, 0))],
            "row-0x4167" => &[([0.7, 0.94, 3.45], (2455, 0))],
            "row-0x4168" => &[([0.74, 1.01, 3.33], (2087, 0))],
            "row-0x416c" => &[([0.74, 1.26, 3.66], (2028, 0))],
            "garbage-truck" => &[([1.36, 1.72, 2.6], (1973, 0))],
            _ => &[],
        }
    }

    /// Every vehicle row case.
    fn row_cases() -> Vec<RecipeCase<'static, Params>> {
        vec![
            recipe_case(
                "monster-truck",
                r#"{ kind = "monster_truck", paint = "blue", trim = "red", features = ["light_bar"] }"#,
            ),
            recipe_case(
                "police-sedan",
                r#"{ kind = "sedan", paint = "white", trim = "black", features = ["light_bar"] }"#,
            ),
            recipe_case(
                "police-wagon",
                r#"{ kind = "wagon", paint = "white", trim = "black", features = ["light_bar"] }"#,
            ),
            recipe_case(
                "tow-truck",
                r#"{ kind = "tow_truck", paint = "grey", trim = "green" }"#,
            ),
            recipe_case(
                "race-sedan",
                r#"{ kind = "sedan", paint = "white", trim = "red", features = ["stripes"] }"#,
            ),
            recipe_case(
                "taxi",
                r#"{ kind = "sedan", paint = "ochre", features = ["taxi_sign", "checker"] }"#,
            ),
            recipe_case("wagon", r#"{ kind = "wagon", paint = "sage" }"#),
            recipe_case("white-limo", r#"{ kind = "limo", paint = "white" }"#),
            recipe_case("black-limo", r#"{ kind = "limo", paint = "black" }"#),
            recipe_case(
                "sports-coupe",
                r#"{ kind = "sports", paint = "red", trim = "pink" }"#,
            ),
            recipe_case("sports-car", r#"{ kind = "sports", paint = "red" }"#),
            recipe_case("supercar", r#"{ kind = "supercar", paint = "tan" }"#),
            recipe_case(
                "striped-van-a",
                r#"{ kind = "van", paint = "white", trim = "blue", features = ["stripes"] }"#,
            ),
            recipe_case(
                "striped-van-b",
                r#"{ kind = "van", paint = "white", trim = "blue", features = ["stripes"] }"#,
            ),
            recipe_case(
                "blue-minibus",
                r#"{ kind = "van", paint = "blue", features = ["windows"] }"#,
            ),
            recipe_case(
                "brown-minibus",
                r#"{ kind = "van", paint = "brown", features = ["windows"] }"#,
            ),
            recipe_case("panel-van", r#"{ kind = "van", paint = "brown" }"#),
            recipe_case("military-van", r#"{ kind = "van", paint = "olive" }"#),
            recipe_case(
                "swat-van",
                r#"{ kind = "van", paint = "white", trim = "black", features = ["light_bar"] }"#,
            ),
            recipe_case(
                "tan-pickup-light-bar",
                r#"{ kind = "pickup", paint = "tan", features = ["light_bar", "jib"] }"#,
            ),
            recipe_case(
                "step-van",
                r#"{ kind = "step_van", paint = "white", trim = "red", features = ["roof_mark"] }"#,
            ),
            recipe_case(
                "motorhome",
                r#"{ kind = "motorhome", paint = "white", trim = "maroon", features = ["stripes"] }"#,
            ),
            recipe_case("jeep", r#"{ kind = "jeep", paint = "olive" }"#),
            recipe_case(
                "closed-food-truck",
                r#"{ kind = "food_truck", paint = "white" }"#,
            ),
            recipe_case(
                "open-food-truck",
                r#"{ kind = "food_truck", paint = "white", trim = "black", features = ["open"] }"#,
            ),
            recipe_case(
                "pickup-plants",
                r#"{ kind = "pickup", paint = "brown", features = ["plants"] }"#,
            ),
            recipe_case(
                "pickup-flatbed",
                r#"{ kind = "pickup", paint = "brown", features = ["flatbed"] }"#,
            ),
            recipe_case(
                "school-bus",
                r#"{ kind = "bus", paint = "yellow", trim = "black", features = ["stripes"] }"#,
            ),
            recipe_case(
                "rescue-truck",
                r#"{ kind = "truck", paint = "dark_red", features = ["box", "light_bar"] }"#,
            ),
            recipe_case(
                "marked-truck",
                r#"{ kind = "truck", paint = "olive", features = ["box", "mark"] }"#,
            ),
            recipe_case(
                "crates-truck",
                r#"{ kind = "truck", paint = "blue", features = ["crates"] }"#,
            ),
            recipe_case(
                "canvas-truck",
                r#"{ kind = "truck", paint = "brown", trim = "grey", features = ["canvas"] }"#,
            ),
            recipe_case(
                "mixer-truck",
                r#"{ kind = "truck", paint = "green", trim = "grey", features = ["mixer"] }"#,
            ),
            recipe_case(
                "low-flatbed-truck",
                r#"{ kind = "truck", paint = "olive", features = ["flatbed"] }"#,
            ),
            recipe_case(
                "lowboy-truck",
                r#"{ kind = "truck", paint = "olive", features = ["lowboy"] }"#,
            ),
            recipe_case(
                "gas-truck",
                r#"{ kind = "truck", paint = "red", trim = "white", features = ["tank", "hazard"] }"#,
            ),
            recipe_case(
                "steam-engine",
                r#"{ kind = "steam_locomotive", paint = "black", trim = "grey" }"#,
            ),
            recipe_case("white-airship", r#"{ kind = "airship", paint = "white" }"#),
            recipe_case("plain-van", r#"{ kind = "van", paint = "white" }"#),
            recipe_case(
                "postal-van",
                r#"{ kind = "van", paint = "white", trim = "blue", features = ["stripes", "postal_emblem"] }"#,
            ),
            recipe_case(
                "finned-coupe",
                r#"{ kind = "sports", paint = "dark_red", trim = "pink", features = ["rear_fins"] }"#,
            ),
            recipe_case(
                "combine",
                r#"{ kind = "combine", paint = "olive", trim = "grey" }"#,
            ),
            recipe_case("maroon-semi", r#"{ kind = "semi", paint = "maroon" }"#),
            recipe_case(
                "red-semi",
                r#"{ kind = "semi", paint = "red", trim = "tan" }"#,
            ),
            recipe_case("farm-tractor", r#"{ kind = "tractor", paint = "red" }"#),
            recipe_case(
                "dozer",
                r#"{ kind = "dozer", paint = "tan", trim = "grey" }"#,
            ),
            recipe_case("backhoe", r#"{ kind = "backhoe", paint = "ochre" }"#),
            recipe_case(
                "cage-wagon",
                r#"{ kind = "cage_wagon", paint = "red", trim = "white" }"#,
            ),
            recipe_case("cart", r#"{ kind = "cart", paint = "wood" }"#),
            recipe_case("navy-coach", r#"{ kind = "coach", paint = "navy" }"#),
            recipe_case(
                "navy-diesel",
                r#"{ kind = "locomotive", paint = "silver", trim = "navy", features = ["wedge_cab"] }"#,
            ),
            recipe_case("slate-box-car", r#"{ kind = "box_car", paint = "slate" }"#),
            recipe_case(
                "ribbed-box-car",
                r#"{ kind = "box_car", paint = "blue", features = ["ribs"] }"#,
            ),
            recipe_case(
                "khaki-door-box-car",
                r#"{ kind = "box_car", paint = "khaki", features = ["door"] }"#,
            ),
            recipe_case(
                "slate-door-box-car",
                r#"{ kind = "box_car", paint = "slate", features = ["door"] }"#,
            ),
            recipe_case(
                "maroon-caboose-stack",
                r#"{ kind = "caboose", paint = "maroon", features = ["stack"] }"#,
            ),
            recipe_case(
                "maroon-caboose",
                r#"{ kind = "caboose", paint = "maroon" }"#,
            ),
            recipe_case(
                "yellow-locomotive",
                r#"{ kind = "locomotive", paint = "green", trim = "yellow" }"#,
            ),
            recipe_case(
                "maroon-dragster",
                r#"{ kind = "dragster", paint = "maroon" }"#,
            ),
            recipe_case(
                "blue-dragster",
                r#"{ kind = "dragster", paint = "blue", trim = "white" }"#,
            ),
            recipe_case(
                "winged-dragster",
                r#"{ kind = "dragster", paint = "tan", trim = "red", features = ["wing"] }"#,
            ),
            recipe_case(
                "red-dragster",
                r#"{ kind = "dragster", paint = "red", features = ["wing"] }"#,
            ),
            recipe_case("green-formula", r#"{ kind = "formula", paint = "green" }"#),
            recipe_case(
                "indy-formula",
                r#"{ kind = "formula", paint = "blue", trim = "ochre", features = ["high_wing"] }"#,
            ),
            recipe_case(
                "grey-saucer",
                r#"{ kind = "saucer", paint = "grey", features = ["lights"] }"#,
            ),
            recipe_case(
                "red-caboose",
                r#"{ kind = "caboose", paint = "red", trim = "blue" }"#,
            ),
            recipe_case(
                "tan-coach",
                r#"{ kind = "coach", paint = "tan", trim = "brown" }"#,
            ),
            recipe_case(
                "grey-coach",
                r#"{ kind = "coach", paint = "grey", trim = "tan" }"#,
            ),
            recipe_case(
                "olive-box-car",
                r#"{ kind = "box_car", paint = "olive", features = ["ribs"] }"#,
            ),
            recipe_case(
                "missile-box-car",
                r#"{ kind = "box_car", paint = "olive", features = ["ribs", "missile"] }"#,
            ),
            recipe_case(
                "chopper",
                r#"{ kind = "motorcycle", paint = "red", features = ["rider"] }"#,
            ),
            recipe_case(
                "pilot-saucer",
                r#"{ kind = "saucer", paint = "brown", trim = "blue", front = "n", features = ["pilot", "fins"] }"#,
            ),
            recipe_case(
                "row-0x3e3a",
                r#"{ kind = "truck", paint = "olive", features = ["canvas"] }"#,
            ),
            recipe_case(
                "row-0x4108",
                r#"{ kind = "box_car", paint = "brown", features = ["door", "round_roof"] }"#,
            ),
            recipe_case(
                "row-0x4109",
                r#"{ kind = "box_car", paint = "sage", trim = "grey", features = ["round_roof"] }"#,
            ),
            recipe_case(
                "row-0x4119",
                r#"{ kind = "truck", paint = "red", features = ["crate_stack"] }"#,
            ),
            recipe_case(
                "row-0x411a",
                r#"{ kind = "horse_wagon", paint = "wood", trim = "white", features = ["cover"] }"#,
            ),
            recipe_case("row-0x411c", r#"{ kind = "step_van", paint = "brown" }"#),
            recipe_case(
                "row-0x4122",
                r#"{ kind = "truck", paint = "sage", features = ["tipper", "half_cab"] }"#,
            ),
            recipe_case(
                "row-0x4124",
                r#"{ kind = "flat_car", paint = "dark_red", trim = "wood" }"#,
            ),
            recipe_case(
                "row-0x4125",
                r#"{ kind = "flat_car", paint = "wood", trim = "tan" }"#,
            ),
            recipe_case("row-0x4129", r#"{ kind = "tank_car", paint = "dark_red" }"#),
            recipe_case("row-0x412c", r#"{ kind = "horse_wagon", paint = "wood" }"#),
            recipe_case(
                "row-0x4135",
                r#"{ kind = "flat_car", paint = "brown", trim = "wood", features = ["logs"] }"#,
            ),
            recipe_case("row-0x4138", r#"{ kind = "monster_truck", paint = "tan" }"#),
            recipe_case(
                "row-0x413a",
                r#"{ kind = "box_car", paint = "sage", trim = "tan", features = ["door", "round_roof"] }"#,
            ),
            recipe_case("row-0x413d", r#"{ kind = "gondola_car", paint = "brown" }"#),
            recipe_case(
                "row-0x4159",
                r#"{ kind = "street_sweeper", paint = "orange", trim = "white" }"#,
            ),
            recipe_case(
                "row-0x415a",
                r#"{ kind = "coach", paint = "grey", trim = "silver", features = ["round_roof"] }"#,
            ),
            recipe_case("row-0x415b", r#"{ kind = "tank_car", paint = "blue" }"#),
            recipe_case(
                "row-0x415e",
                r#"{ kind = "streetcar", paint = "dark_red", trim = "ochre" }"#,
            ),
            recipe_case(
                "row-0x4161",
                r#"{ kind = "truck", paint = "blue", trim = "white", features = ["tank"] }"#,
            ),
            recipe_case("row-0x4164", r#"{ kind = "airship", paint = "grey" }"#),
            recipe_case(
                "row-0x4167",
                r#"{ kind = "locomotive", paint = "olive", trim = "blue", features = ["wedge_cab", "streamlined"] }"#,
            ),
            recipe_case(
                "row-0x4168",
                r#"{ kind = "coach", paint = "olive", features = ["round_roof", "star"] }"#,
            ),
            recipe_case(
                "row-0x416c",
                r#"{ kind = "box_car", paint = "olive", features = ["round_roof"] }"#,
            ),
            recipe_case("row-0x4171", r#"{ kind = "motorcycle", paint = "olive" }"#),
            recipe_case(
                "garbage-truck",
                r#"{ kind = "garbage_truck", paint = "green", trim = "white" }"#,
            ),
        ]
    }

    #[test]
    fn vehicle_fills_its_box_within_its_budget() {
        let cases: Vec<_> = row_cases()
            .into_iter()
            .map(|case| {
                let sites = row_site(case.label);
                assert!(!sites.is_empty(), "{}: no row box", case.label);
                (case, sites)
            })
            .collect();
        check_rows::<Vehicle>(
            &cases,
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn a_garbage_truck_has_white_head_lamps_and_red_tail_lamps() {
        let params = row_params(
            Kind::GarbageTruck,
            Paint::Green,
            Some(Paint::Grey),
            Vec::new(),
        );
        let mesh = mesh_for(&params, [1.36, 1.72, 2.6], 2000);
        let z_of = |colour: [u8; 3]| -> Vec<f32> {
            corners_in(&mesh, Colour(colour))
                .iter()
                .map(|p| p[2])
                .collect()
        };
        // Mesh z is centred on the 2.6 long box.
        assert!(z_of(swatch::WHITE.0).iter().any(|z| *z > 1.1));
        assert!(z_of(swatch::RED.0).iter().all(|z| *z < -1.0));
        assert!(!z_of(swatch::RED.0).is_empty());
    }

    /// The lamps locate the nose.
    ///
    /// Head lamps are white night-lit boxes at `z` share 1 and tail lamps red ones at share 0.
    /// A grey sedan uses neither colour for its body, so the white corners sit in the nose third
    /// of `z` and the red corners in the tail third.
    #[test]
    fn the_nose_faces_plus_z_in_a_z_long_box() {
        let mesh = mesh_for(
            &row_params(Kind::Sedan, Paint::Grey, None, Vec::new()),
            [2.0, 1.5, 4.5],
            2000,
        );
        let white_tail = colour_in_third(&mesh, 2, false, swatch::WHITE);
        let red_tail = colour_in_third(&mesh, 2, false, swatch::RED);
        let white_nose = colour_in_third(&mesh, 2, true, swatch::WHITE);
        let red_nose = colour_in_third(&mesh, 2, true, swatch::RED);
        assert!(
            red_tail > white_tail,
            "tail third red {red_tail} white {white_tail}"
        );
        assert!(
            white_nose > red_nose,
            "nose third white {white_nose} red {red_nose}"
        );
        assert!(white_nose > 0 && red_tail > 0, "both lamp colours appear");
    }

    #[test]
    fn same_kind_striped_vans_vary_by_row_seed() {
        let params = row_params(
            Kind::Van,
            Paint::White,
            Some(Paint::Blue),
            vec![Feature::Stripes],
        );
        let lower = mesh_for_seed(&params, [2.0, 1.5, 4.0], 2000, 0x4136);
        let upper = mesh_for_seed(&params, [2.0, 1.5, 4.0], 2000, 0x4137);
        assert_ne!(
            colour_y_bounds(&lower, Paint::Blue.colour()),
            colour_y_bounds(&upper, Paint::Blue.colour()),
            "the same-kind van rows have distinct seeded stripe heights"
        );
    }

    /// An east-front row turns the local nose onto `+x`.
    ///
    /// The same lamp colours as [`the_nose_faces_plus_z_in_a_z_long_box`] then sit in the
    /// highest-`x` third (white, nose) and the lowest-`x` third (red, tail).
    #[test]
    fn an_x_long_row_faces_its_front() {
        let mut params = row_params(Kind::Sedan, Paint::Grey, None, Vec::new());
        params.front = Some(Side::E);
        let mesh = mesh_for(&params, [4.5, 1.5, 2.0], 2000);
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
        assert!(
            (hi[0] - lo[0] - 4.5).abs() < 1e-3,
            "x span {}",
            hi[0] - lo[0]
        );
        assert!(
            (hi[2] - lo[2] - 2.0).abs() < 1e-3,
            "z span {}",
            hi[2] - lo[2]
        );
        let white_nose = colour_in_third(&mesh, 0, true, swatch::WHITE);
        let red_tail = colour_in_third(&mesh, 0, false, swatch::RED);
        assert!(white_nose > 0, "white head lamps at +x");
        assert!(red_tail > 0, "red tail lamps at -x");
    }

    /// Every kind, built as one of its rows, stands on the floor, and each wheeled kind's tyres
    /// reach it; the tracked dozer, the saucer and the airship have no wheels. The cart's wheels
    /// are tyre-coloured like the others.
    #[test]
    fn every_wheel_touches_the_ground() {
        let rows = [
            row_params(
                Kind::Sedan,
                Paint::White,
                Some(Paint::Black),
                vec![Feature::LightBar],
            ),
            row_params(
                Kind::Wagon,
                Paint::White,
                Some(Paint::Black),
                vec![Feature::LightBar],
            ),
            row_params(Kind::Limo, Paint::Black, None, Vec::new()),
            row_params(Kind::Sports, Paint::Red, None, Vec::new()),
            row_params(Kind::Supercar, Paint::Tan, None, Vec::new()),
            row_params(Kind::Van, Paint::White, None, Vec::new()),
            row_params(
                Kind::StepVan,
                Paint::White,
                Some(Paint::Red),
                vec![Feature::RoofMark],
            ),
            row_params(
                Kind::Motorhome,
                Paint::White,
                Some(Paint::Maroon),
                vec![Feature::Stripes],
            ),
            row_params(Kind::Jeep, Paint::Olive, None, Vec::new()),
            row_params(
                Kind::FoodTruck,
                Paint::White,
                Some(Paint::Black),
                vec![Feature::Open],
            ),
            row_params(
                Kind::Pickup,
                Paint::Tan,
                None,
                vec![Feature::LightBar, Feature::Jib],
            ),
            row_params(
                Kind::Bus,
                Paint::Yellow,
                Some(Paint::Black),
                vec![Feature::Stripes],
            ),
            row_params(Kind::Truck, Paint::Tan, None, vec![Feature::Box]),
            row_params(
                Kind::GarbageTruck,
                Paint::Tan,
                Some(Paint::Olive),
                Vec::new(),
            ),
            row_params(Kind::Truck, Paint::Olive, None, vec![Feature::Flatbed]),
            row_params(Kind::Truck, Paint::Olive, None, vec![Feature::Lowboy]),
            row_params(Kind::Semi, Paint::Red, Some(Paint::Tan), Vec::new()),
            row_params(Kind::TowTruck, Paint::Grey, Some(Paint::Green), Vec::new()),
            row_params(
                Kind::MonsterTruck,
                Paint::Blue,
                Some(Paint::Red),
                vec![Feature::LightBar],
            ),
            row_params(Kind::Tractor, Paint::Red, None, Vec::new()),
            row_params(Kind::Combine, Paint::Olive, Some(Paint::Grey), Vec::new()),
            row_params(Kind::Backhoe, Paint::Ochre, None, Vec::new()),
            row_params(Kind::Dozer, Paint::Tan, Some(Paint::Grey), Vec::new()),
            row_params(
                Kind::Locomotive,
                Paint::Navy,
                Some(Paint::Red),
                vec![Feature::WedgeCab],
            ),
            row_params(Kind::Coach, Paint::Navy, None, Vec::new()),
            row_params(
                Kind::BoxCar,
                Paint::Blue,
                None,
                vec![Feature::Ribs, Feature::Door, Feature::Missile],
            ),
            row_params(Kind::Caboose, Paint::Maroon, None, vec![Feature::Stack]),
            row_params(
                Kind::SteamLocomotive,
                Paint::Black,
                Some(Paint::Grey),
                Vec::new(),
            ),
            row_params(
                Kind::Truck,
                Paint::Red,
                Some(Paint::White),
                vec![Feature::Tank, Feature::Hazard],
            ),
            row_params(Kind::Dragster, Paint::Maroon, None, vec![Feature::Wing]),
            row_params(Kind::Formula, Paint::Green, None, Vec::new()),
            row_params(Kind::Motorcycle, Paint::Black, None, vec![Feature::Rider]),
            row_params(Kind::Cart, Paint::Wood, None, Vec::new()),
            row_params(Kind::CageWagon, Paint::Red, Some(Paint::White), Vec::new()),
            row_params(Kind::Saucer, Paint::Grey, None, vec![Feature::Lights]),
            row_params(Kind::Airship, Paint::White, None, Vec::new()),
            row_params(
                Kind::StreetSweeper,
                Paint::Tan,
                Some(Paint::Grey),
                Vec::new(),
            ),
            row_params(
                Kind::Streetcar,
                Paint::DarkRed,
                Some(Paint::Ochre),
                Vec::new(),
            ),
            row_params(Kind::TankCar, Paint::DarkRed, None, Vec::new()),
            row_params(
                Kind::FlatCar,
                Paint::Brown,
                Some(Paint::Wood),
                vec![Feature::Logs],
            ),
            row_params(Kind::GondolaCar, Paint::Brown, None, Vec::new()),
            row_params(Kind::HorseWagon, Paint::Wood, None, vec![Feature::Cover]),
        ];
        for params in rows {
            let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 2000);
            let mut lowest = f32::INFINITY;
            let mut tyre_at_floor = false;
            for (colours, (corners, _)) in mesh.corner_colours.iter().zip(&mesh.triangles) {
                for (p, colour) in corners.iter().zip(colours) {
                    lowest = lowest.min(p[1]);
                    if *colour == swatch::TYRE.0 && p[1].abs() < 1e-4 {
                        tyre_at_floor = true;
                    }
                }
            }
            assert!(lowest.abs() < 1e-4, "{:?} lowest y {lowest}", params.kind);
            assert!(
                tyre_at_floor || matches!(params.kind, Kind::Dozer | Kind::Saucer | Kind::Airship),
                "{:?} has tyre vertices on the floor",
                params.kind
            );
        }
    }

    /// Drivers, riders and a taxi sign stay matt though they share a glossy paint.
    #[test]
    fn a_driver_rider_or_taxi_sign_in_the_paints_colour_stays_matt() {
        let black = Some(Paint::Black);
        let rows = [
            (Kind::Dragster, Paint::Tan, black, Vec::new()),
            (Kind::Formula, Paint::Tan, black, Vec::new()),
            (Kind::Motorcycle, Paint::Tan, black, vec![Feature::Rider]),
            (Kind::Sedan, Paint::White, None, vec![Feature::TaxiSign]),
        ];
        for (kind, paint, trim, features) in rows {
            let params = row_params(kind, paint, trim, features);
            let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 4000);
            let slots: Vec<Sheen> = mesh.materials.slots().map(|m| m.sheen).collect();
            // Each face in the paint's colour: its top and its sheen.
            let faces: Vec<(f32, Sheen)> = mesh
                .corner_colours
                .iter()
                .zip(&mesh.triangles)
                .enumerate()
                .filter(|(_, (colours, _))| colours[0] == paint.colour().0)
                .map(|(i, (_, (corners, _)))| {
                    let top = corners.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
                    (top, slots[usize::from(mesh.material_slot(i))])
                })
                .collect();
            let highest = faces.iter().map(|f| f.0).fold(f32::MIN, f32::max);
            assert!(
                faces
                    .iter()
                    .filter(|f| f.0 >= highest - 1e-4)
                    .all(|f| f.1 == Sheen::Matt),
                "{kind:?}: the head or sign shines"
            );
            assert!(
                faces.iter().any(|f| f.1 == Sheen::Paint),
                "{kind:?}: no glossy paint"
            );
        }
    }

    /// A formula car whose trim is the driver's skin colour: its wing shines, the head does not.
    #[test]
    fn a_tan_trimmed_formula_cars_driver_stays_matt() {
        let params = row_params(Kind::Formula, Paint::White, Some(Paint::Tan), Vec::new());
        let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 4000);
        let slots: Vec<Sheen> = mesh.materials.slots().map(|m| m.sheen).collect();
        let tan: Vec<Sheen> = mesh
            .corner_colours
            .iter()
            .enumerate()
            .filter(|(_, colours)| colours[0] == Paint::Tan.colour().0)
            .map(|(i, _)| slots[usize::from(mesh.material_slot(i))])
            .collect();
        assert!(tan.contains(&Sheen::Matt), "the head shines");
        assert!(tan.contains(&Sheen::Paint), "the wing is matt");
    }

    /// Light bars and lamps stay matt on rows whose paint or trim is their colour.
    #[test]
    fn lamps_and_light_bars_in_the_paints_colour_stay_matt() {
        let rows = [
            row_params(Kind::Motorcycle, Paint::White, None, Vec::new()),
            row_params(
                Kind::Sedan,
                Paint::White,
                Some(Paint::Black),
                vec![Feature::LightBar, Feature::Stripes],
            ),
        ];
        for params in rows {
            let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 4000);
            let slots: Vec<_> = mesh.materials.slots().copied().collect();
            let floor_of_bar = 0.92 * 1.5;
            for (i, (corners, paint)) in mesh.triangles.iter().enumerate() {
                let material = slots[usize::from(mesh.material_slot(i))];
                // Palette entries 213 and 214 are the night-lit faces.
                let glows = [213, 214].contains(paint);
                let bar = params.features.contains(&Feature::LightBar)
                    && corners.iter().all(|p| p[1] >= floor_of_bar);
                assert!(
                    material.sheen == Sheen::Matt || !(glows || bar),
                    "{:?}: a lamp or light bar shines",
                    params.kind
                );
            }
        }
    }

    /// The sheen of each face whose first corner is `colour`, with the face's corners.
    fn sheens_of(mesh: &OpenModelMesh, colour: Colour) -> Vec<(Sheen, [[f32; 3]; 3])> {
        let slots: Vec<Sheen> = mesh.materials.slots().map(|m| m.sheen).collect();
        mesh.corner_colours
            .iter()
            .zip(&mesh.triangles)
            .enumerate()
            .filter(|(_, (colours, _))| colours[0] == colour.0)
            .map(|(i, (_, (corners, _)))| (slots[usize::from(mesh.material_slot(i))], *corners))
            .collect()
    }

    /// Every face of `colour` in `mesh` has `sheen`, and there is one.
    fn assert_all(mesh: &OpenModelMesh, colour: Colour, sheen: Sheen, what: &str) {
        let faces = sheens_of(mesh, colour);
        assert!(!faces.is_empty(), "{what}: no face of that colour");
        assert!(
            faces.iter().all(|f| f.0 == sheen),
            "{what}: not all {sheen:?}"
        );
    }

    /// Canvas, a mixer drum, bus rub rails and a van's beacon stay matt on glossy vehicles.
    #[test]
    fn loads_rails_and_beacons_stay_matt() {
        let green = Some(Paint::Green);
        for (kind, features) in [
            (Kind::Truck, vec![Feature::Canvas]),
            (Kind::Truck, vec![Feature::Mixer]),
            (Kind::Bus, Vec::new()),
        ] {
            let params = row_params(kind, Paint::Blue, green, features);
            let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 4000);
            assert_all(&mesh, Paint::Green.colour(), Sheen::Matt, "load or rail");
            assert!(
                !sheens_of(&mesh, Paint::Blue.colour())
                    .iter()
                    .all(|f| f.0 == Sheen::Matt),
                "{kind:?}: no glossy paint"
            );
        }
        let black = Some(Paint::Black);
        let van = row_params(Kind::Van, Paint::White, black, vec![Feature::LightBar]);
        let mesh = mesh_for(&van, [2.0, 1.5, 4.5], 4000);
        assert_all(&mesh, swatch::RED, Sheen::Matt, "beacon and tail lamps");
        assert_all(&mesh, Paint::Ochre.colour(), Sheen::Matt, "beacon");
        assert_all(&mesh, Paint::Slate.colour(), Sheen::Paint, "roof plates");
    }

    /// The half cab's panes are blue and still glass.
    #[test]
    fn a_half_cabs_blue_panes_are_glass() {
        let params = row_params(
            Kind::Truck,
            Paint::Ochre,
            None,
            vec![Feature::Tipper, Feature::HalfCab],
        );
        let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 4000);
        assert_all(&mesh, swatch::BLUE, Sheen::Glass, "half cab panes");
    }

    /// A monster truck's chrome shocks are metal; the chrome of its wheels and axles is matt.
    #[test]
    fn a_monster_trucks_wheels_stay_matt() {
        let params = row_params(
            Kind::MonsterTruck,
            Paint::Blue,
            Some(Paint::Red),
            Vec::new(),
        );
        let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 4000);
        let chrome = sheens_of(&mesh, swatch::CHROME);
        // The shocks end 0.72 out from the middle, short of the hubs' outer faces.
        let outer: Vec<_> = chrome
            .iter()
            .filter(|(_, corners)| corners.iter().any(|p| p[0].abs() > 0.8))
            .collect();
        assert!(!outer.is_empty(), "no hub found");
        assert!(outer.iter().all(|f| f.0 == Sheen::Matt), "a hub shines");
        assert!(
            chrome.iter().any(|f| f.0 == Sheen::Metal),
            "shocks are matt"
        );
    }

    /// The ambulance panel's red ink is a cross: both arms reach the middle, the top is a single
    /// narrow column and the bar spans wider than the upright.
    #[test]
    fn the_ambulance_mark_is_a_red_cross() {
        let params = row_params(
            Kind::Truck,
            Paint::Olive,
            None,
            vec![Feature::Box, Feature::Mark],
        );
        let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 2000);
        let ink: Vec<[f32; 3]> = corners_in(&mesh, swatch::RED)
            .into_iter()
            .filter(|p| p[1] > 0.5)
            .collect();
        let east = ink.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
        let side: Vec<[f32; 3]> = ink
            .into_iter()
            .filter(|p| (p[0] - east).abs() < 1e-3)
            .collect();
        assert!(
            side.len() >= 8,
            "red corners on the east panel: {}",
            side.len()
        );
        let range = |pts: &[&[f32; 3]], axis: usize| {
            let lo = pts.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
            let hi = pts
                .iter()
                .map(|p| p[axis])
                .fold(f32::NEG_INFINITY, f32::max);
            (lo, hi)
        };
        let all: Vec<&[f32; 3]> = side.iter().collect();
        let (y_lo, y_hi) = range(&all, 1);
        let (z_lo, z_hi) = range(&all, 2);
        let (y_mid, z_mid) = (f32::midpoint(y_lo, y_hi), f32::midpoint(z_lo, z_hi));
        let top: Vec<&[f32; 3]> = side
            .iter()
            .filter(|p| p[1] > y_hi - 0.1 * (y_hi - y_lo))
            .collect();
        let (top_lo, top_hi) = range(&top, 2);
        let bar: Vec<&[f32; 3]> = side
            .iter()
            .filter(|p| (p[1] - y_mid).abs() < 0.2 * (y_hi - y_lo))
            .collect();
        let (bar_lo, bar_hi) = range(&bar, 2);
        assert!(
            (top_lo - z_mid).abs() < 0.25 * (z_hi - z_lo)
                && (top_hi - z_mid).abs() < 0.25 * (z_hi - z_lo),
            "the top of the cross is one narrow upright: {top_lo}..{top_hi} of {z_lo}..{z_hi}"
        );
        assert!(
            bar_hi - bar_lo > 0.9 * (z_hi - z_lo),
            "the crossbar spans the cross: {bar_lo}..{bar_hi} of {z_lo}..{z_hi}"
        );
    }

    #[test]
    fn a_tow_truck_boom_rises_toward_the_tail() {
        let params = row_params(Kind::TowTruck, Paint::Grey, Some(Paint::Green), Vec::new());
        let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 2000);
        let boom = Paint::Green.colour().darker(0.2).0;
        let mut highest: Option<[f32; 3]> = None;
        let mut lowest: Option<[f32; 3]> = None;
        for (colours, (corners, _)) in mesh.corner_colours.iter().zip(&mesh.triangles) {
            for (p, colour) in corners.iter().zip(colours) {
                if *colour != boom {
                    continue;
                }
                if highest.is_none_or(|h: [f32; 3]| p[1] > h[1]) {
                    highest = Some(*p);
                }
                if lowest.is_none_or(|l: [f32; 3]| p[1] < l[1]) {
                    lowest = Some(*p);
                }
            }
        }
        let (highest, lowest) = (
            highest.expect("boom vertices"),
            lowest.expect("boom vertices"),
        );
        assert!(
            highest[2] < lowest[2],
            "boom top {highest:?} sits at a lower z than boom foot {lowest:?}"
        );
    }

    #[test]
    fn the_airship_envelope_has_pointed_ends() {
        let size = [4.0f32, 4.0, 12.0];
        let mesh = mesh_for(
            &row_params(Kind::Airship, Paint::White, None, Vec::new()),
            size,
            2000,
        );
        let points = || mesh.triangles.iter().flat_map(|(corners, _)| corners);
        let low = points().map(|p| p[2]).fold(f32::INFINITY, f32::min);
        let nose = points().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
        let envelope = corners_in(&mesh, swatch::WHITE);
        for (end, at) in [("tail", low), ("nose", nose)] {
            let ring: Vec<_> = envelope
                .iter()
                .filter(|p| (p[2] - at).abs() < 1e-3)
                .collect();
            assert!(!ring.is_empty(), "no envelope at the {end}");
            for p in ring {
                let off = (p[0] * p[0] + (p[1] - 0.43 * size[1]).powi(2)).sqrt();
                assert!(off < 0.35 * 0.40 * size[0], "a blunt {end} at {p:?}");
            }
        }
        // Only the envelope and its two rings reach the lowest twentieth, within its ellipse.
        let skin = [swatch::WHITE, swatch::WHITE.darker(0.15)];
        for (colours, (corners, _)) in mesh.corner_colours.iter().zip(&mesh.triangles) {
            for (colour, p) in colours.iter().zip(corners) {
                if p[1] >= 0.05 * size[1] {
                    continue;
                }
                assert!(
                    skin.iter().any(|c| c.0 == *colour),
                    "something hangs below the envelope at {p:?}"
                );
                let x = p[0] / (0.40 * size[0]);
                let y = (p[1] - 0.43 * size[1]) / (0.43 * size[1]);
                assert!(x.hypot(y) <= 1.02, "outside the envelope at {p:?}");
                let z = p[2] / size[2] + 0.5;
                assert!((0.32..=0.67).contains(&z), "below a tapered end at {p:?}");
            }
        }
    }

    #[test]
    fn the_steam_engine_has_a_separate_tender() {
        let size = [1.0, 1.2, 4.0];
        let mesh = mesh_for(
            &row_params(
                Kind::SteamLocomotive,
                Paint::Black,
                Some(Paint::Grey),
                Vec::new(),
            ),
            size,
            2805,
        );
        let z_at = |share: f32| (share - 0.5) * size[2];
        for (corners, _) in &mesh.triangles {
            let low = corners.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min);
            let high = corners
                .iter()
                .map(|p| p[2])
                .fold(f32::NEG_INFINITY, f32::max);
            if low < z_at(0.36) && high > z_at(0.33) {
                for p in corners {
                    assert!(
                        p[0].abs() <= 0.05 * size[0],
                        "more than the coupling joins the tender at {p:?}"
                    );
                }
            }
        }
    }

    /// No level face is water blue in the unsnapped swatches.
    ///
    /// A blue-painted body is itself blue, so its own colour is skipped; the authoritative gate
    /// is the snapped-palette one in `crates/stunt-scene/src/packs/stunt_gen_gates.rs`.
    #[test]
    fn no_level_face_is_water_blue() {
        for paint in Paint::ALL {
            for kind in Kind::ALL {
                let params = row_params(kind, paint, None, Vec::new());
                let mesh = mesh_for(&params, [2.0, 1.5, 4.5], 2000);
                let own = paint.colour().0;
                for (colours, (corners, _)) in mesh.corner_colours.iter().zip(&mesh.triangles) {
                    let normal = unit(facet(*corners));
                    if normal[1] <= 0.9 {
                        continue;
                    }
                    for colour in colours {
                        let blue = (*colour == swatch::BLUE.0 || *colour == swatch::DARK_BLUE.0)
                            && *colour != own;
                        assert!(
                            !blue,
                            "{kind:?} in {:?} has a level water-blue face at {corners:?}",
                            paint.name()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn check_accepts_the_rows_and_refuses_bad_features() {
        for params in [
            row_params(
                Kind::MonsterTruck,
                Paint::Blue,
                Some(Paint::Red),
                vec![Feature::LightBar],
            ),
            row_params(
                Kind::Sedan,
                Paint::White,
                Some(Paint::Black),
                vec![Feature::LightBar],
            ),
            row_params(Kind::TowTruck, Paint::Grey, Some(Paint::Green), Vec::new()),
            row_params(Kind::Sedan, Paint::Red, None, Vec::new()),
        ] {
            Vehicle::check(&params).unwrap_or_else(|err| panic!("{:?}: {err}", params.kind));
        }
        let tow_with_bar = row_params(Kind::TowTruck, Paint::Grey, None, vec![Feature::LightBar]);
        assert!(
            Vehicle::check(&tow_with_bar).is_err(),
            "light bar on a tow truck"
        );
        let repeated = row_params(
            Kind::Sedan,
            Paint::White,
            None,
            vec![Feature::LightBar, Feature::LightBar],
        );
        assert!(Vehicle::check(&repeated).is_err(), "a repeated feature");
        let misplaced = row_params(Kind::Sedan, Paint::White, None, vec![Feature::Plants]);
        assert!(
            Vehicle::check(&misplaced).is_err(),
            "a kind-incompatible feature"
        );
    }

    #[test]
    fn a_wagon_wheels_tread_faces_away_from_its_hub() {
        let mesh = mesh_for(
            &row_params(Kind::HorseWagon, Paint::Wood, None, Vec::new()),
            [2.0, 1.6, 4.0],
            600,
        );
        let tyre: Vec<_> = mesh
            .corner_colours
            .iter()
            .zip(&mesh.triangles)
            .filter(|(colours, _)| colours[0] == swatch::TYRE.0)
            .map(|(_, (corners, _))| *corners)
            .collect();
        assert_eq!(tyre.len() % 4, 0);
        let mut treads = 0;
        let mut inners = 0;
        let (mut inner_max, mut tread_min) = (0.0f32, f32::INFINITY);
        // Four wheels, each built whole before the next.
        for wheel in tyre.chunks(tyre.len() / 4) {
            let corners = wheel.iter().flatten();
            let count = corners.clone().count() as f32;
            let hub = [1, 2].map(|k| corners.clone().map(|p| p[k]).sum::<f32>() / count);
            for [a, b, c] in wheel {
                let u = [0, 1, 2].map(|k| b[k] - a[k]);
                let v = [0, 1, 2].map(|k| c[k] - a[k]);
                let normal = [u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                // The rim's two flat sides have no part of their normal in the wheel's plane.
                if normal[0].hypot(normal[1]) < 1e-6 {
                    continue;
                }
                let out = [a[1] - hub[0], a[2] - hub[1]];
                // Tread faces (at the rim radius) look away from the hub; the rim's inner
                // faces (at four fifths of it) look toward it.
                if normal[0] * out[0] + normal[1] * out[1] > 0.0 {
                    treads += 1;
                    tread_min = tread_min.min(out[0].hypot(out[1]));
                } else {
                    inners += 1;
                    inner_max = inner_max.max(out[0].hypot(out[1]));
                }
            }
        }
        assert_eq!(treads, 4 * 8 * 2);
        assert_eq!(inners, 4 * 8 * 2);
        assert!(inner_max < tread_min, "{inner_max} !< {tread_min}");
    }

    #[test]
    fn a_dragster_has_huge_rear_wheels() {
        let mesh = mesh_for(
            &row_params(Kind::Dragster, Paint::Maroon, None, Vec::new()),
            [1.5, 1.0, 4.5],
            2000,
        );
        let tyres = corners_in(&mesh, swatch::TYRE);
        // Mesh z is centred: the rear (tail) third is z < -0.75, the nose third z > 0.75.
        let rear_top = tyres
            .iter()
            .filter(|p| p[2] < -0.75)
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        let front_top = tyres
            .iter()
            .filter(|p| p[2] > 0.75)
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        assert!(
            rear_top > front_top,
            "rear tyre top {rear_top} over front {front_top}"
        );
    }

    #[test]
    fn a_box_car_has_two_bogies() {
        let mesh = mesh_for(
            &row_params(Kind::BoxCar, Paint::Olive, None, Vec::new()),
            [1.5, 2.0, 6.0],
            2000,
        );
        let mut zs: Vec<f32> = corners_in(&mesh, swatch::TYRE)
            .iter()
            .map(|p| p[2])
            .collect();
        zs.sort_by(f32::total_cmp);
        assert!(!zs.is_empty(), "the car has tyres");
        // Mesh z is centred: a bogie sits at each end, and none under the middle third.
        assert!(zs.iter().all(|z| z.abs() > 1.0), "tyres only at the ends");
        assert!(zs.first().is_some_and(|z| *z < -1.0), "a front bogie");
        assert!(zs.last().is_some_and(|z| *z > 1.0), "a rear bogie");
        let gap = zs.windows(2).map(|w| w[1] - w[0]).fold(0.0f32, f32::max);
        assert!(gap > 2.0, "the two bogies are apart by {gap}");
    }

    #[test]
    fn a_formula_wing_is_higher_with_high_wing() {
        let top_trim = |features: Vec<Feature>| {
            let mesh = mesh_for(
                &row_params(Kind::Formula, Paint::Green, Some(Paint::Red), features),
                [2.0, 1.5, 4.5],
                2000,
            );
            corners_in(&mesh, Paint::Red.colour())
                .iter()
                .map(|p| p[1])
                .fold(0.0f32, f32::max)
        };
        // The fixed airbox (top share .68) sets the stretched height, under the high wing
        // and over the plain wing, so the trim tops stay comparable.
        assert!(top_trim(vec![Feature::HighWing]) > top_trim(Vec::new()));
    }

    #[test]
    fn a_saucer_is_symmetric_about_its_centre() {
        let mesh = mesh_for(
            &row_params(Kind::Saucer, Paint::Grey, None, Vec::new()),
            [4.5, 1.5, 4.5],
            2000,
        );
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
        assert!(lo[1].abs() < 1e-4, "lowest y {}", lo[1]);
        assert!(
            (lo[0] + hi[0]).abs() < 0.01 * 4.5,
            "x centred {}..{}",
            lo[0],
            hi[0]
        );
        assert!(
            (lo[2] + hi[2]).abs() < 0.01 * 4.5,
            "z centred {}..{}",
            lo[2],
            hi[2]
        );
    }

    #[test]
    fn a_cage_wagon_is_open_between_its_bars() {
        let mesh = mesh_for(
            &row_params(Kind::CageWagon, Paint::Red, Some(Paint::White), Vec::new()),
            [2.0, 1.5, 4.5],
            2000,
        );
        // Looking along x: nothing covers a point between two bars, mid-way up the cage.
        let covered = |z: f32, y: f32| {
            mesh.triangles.iter().any(|(t, _)| {
                let side = |a: [f32; 3], b: [f32; 3]| {
                    (b[2] - a[2]) * (y - a[1]) - (b[1] - a[1]) * (z - a[2])
                };
                let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
                s.iter().all(|v| *v > 1e-6) || s.iter().all(|v| *v < -1e-6)
            })
        };
        // Mesh z is centred on the 4.5 long box: the first gap between side bars is at share
        // .152 and the bar after it at .183, and share .72 of the height is mid-cage.
        assert!(!covered(-1.567, 1.08), "the gap between bars is open");
        assert!(covered(-1.425, 1.08), "a bar stands beside the gap");
    }

    #[test]
    fn a_platform_cart_has_its_handle_at_the_tail() {
        let mesh = mesh_for(
            &row_params(Kind::Cart, Paint::Wood, None, Vec::new()),
            [2.0, 2.0, 4.0],
            2000,
        );
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .filter(|p| p[1] > 1.0);
        let mut seen = false;
        for p in top {
            seen = true;
            assert!(
                p[2] < -1.5,
                "only the handle stands high, at the tail: {p:?}"
            );
        }
        assert!(seen, "the handle stands above the deck");
    }

    #[test]
    fn check_rejects_foreign_features() {
        for params in [
            row_params(Kind::Locomotive, Paint::Navy, None, vec![Feature::Ribs]),
            row_params(Kind::Cart, Paint::Wood, None, vec![Feature::Lights]),
            row_params(
                Kind::Saucer,
                Paint::Grey,
                None,
                vec![Feature::Lights, Feature::Lights],
            ),
        ] {
            assert!(
                Vehicle::check(&params).is_err(),
                "{:?} with {:?}",
                params.kind,
                params.features
            );
        }
        Vehicle::check(&row_params(
            Kind::Saucer,
            Paint::Grey,
            None,
            vec![Feature::Lights, Feature::Pilot, Feature::Fins],
        ))
        .unwrap_or_else(|err| panic!("saucer with its own features: {err}"));
        assert_eq!(Kind::ALL.len(), 39);
    }

    #[test]
    fn check_holds_each_new_feature_to_its_kind() {
        let owners = [
            (Feature::Tank, vec![Kind::Truck]),
            (Feature::Hazard, vec![Kind::Truck]),
            (Feature::Tipper, vec![Kind::Truck]),
            (Feature::HalfCab, vec![Kind::Truck]),
            (Feature::CrateStack, vec![Kind::Truck]),
            (Feature::RoundRoof, vec![Kind::BoxCar, Kind::Coach]),
            (Feature::Star, vec![Kind::Coach]),
            (Feature::Streamlined, vec![Kind::Locomotive]),
            (Feature::Logs, vec![Kind::FlatCar]),
            (Feature::Cover, vec![Kind::HorseWagon]),
        ];
        for (feature, kinds) in owners {
            for kind in Kind::ALL.into_iter().filter(|k| !kinds.contains(k)) {
                let params = row_params(kind, Paint::Grey, None, vec![feature]);
                assert!(
                    Vehicle::check(&params).is_err(),
                    "{kind:?} with {feature:?}"
                );
            }
        }
        for (kind, features) in [
            (Kind::Truck, vec![Feature::Hazard]),
            (Kind::Truck, vec![Feature::HalfCab]),
            (Kind::Locomotive, vec![Feature::Streamlined]),
            (Kind::BoxCar, vec![Feature::RoundRoof, Feature::Missile]),
            (Kind::Truck, vec![Feature::Tipper, Feature::CrateStack]),
            (Kind::Truck, vec![Feature::Tank, Feature::Box]),
        ] {
            let params = row_params(kind, Paint::Grey, None, features);
            assert!(
                Vehicle::check(&params).is_err(),
                "{kind:?} with {:?}",
                params.features
            );
        }
        for (kind, features) in [
            (Kind::Truck, vec![Feature::Tipper, Feature::HalfCab]),
            (Kind::Truck, vec![Feature::CrateStack]),
            (Kind::Coach, vec![Feature::RoundRoof, Feature::Star]),
            (
                Kind::Locomotive,
                vec![Feature::WedgeCab, Feature::Streamlined],
            ),
        ] {
            let params = row_params(kind, Paint::Grey, None, features);
            Vehicle::check(&params)
                .unwrap_or_else(|err| panic!("{kind:?} with {:?}: {err}", params.features));
        }
    }

    #[test]
    fn a_tank_car_tank_is_round_in_section() {
        let paint = Paint::DarkRed;
        let mesh = mesh_for(
            &row_params(Kind::TankCar, paint, None, Vec::new()),
            [1.0, 1.0, 2.4],
            2000,
        );
        let points = corners_in(&mesh, paint.colour());
        let widest = points
            .iter()
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max);
        // The ring through the first widest corner found is one full section of the tank.
        let z = points
            .iter()
            .find(|p| p[0] > widest - 1e-4)
            .expect("a tank")[2];
        let mut ring: Vec<[f32; 2]> = Vec::new();
        for p in points.iter().filter(|p| (p[2] - z).abs() < 1e-4) {
            let fresh = !ring
                .iter()
                .any(|[x, y]| (x - p[0]).abs() + (y - p[1]).abs() < 1e-4);
            // The end caps share the ring's z only at the dished ends, never at a full section.
            if fresh {
                ring.push([p[0], p[1]]);
            }
        }
        assert_eq!(ring.len(), 12, "{ring:?}");
        let span = |axis: usize| {
            let values = ring.iter().map(|p| if axis == 0 { p[0] } else { p[1] });
            let lo = values.clone().fold(f32::INFINITY, f32::min);
            let hi = values.fold(f32::NEG_INFINITY, f32::max);
            (f32::midpoint(lo, hi), (hi - lo) / 2.0)
        };
        let ((cx, ex), (cy, ey)) = (span(0), span(1));
        let radii = ring
            .iter()
            .map(|[x, y]| ((x - cx) / ex).hypot((y - cy) / ey));
        let lo = radii.clone().fold(f32::INFINITY, f32::min);
        let hi = radii.fold(f32::NEG_INFINITY, f32::max);
        assert!(hi / lo < 1.02, "radii from {lo} to {hi}");
    }

    #[test]
    fn a_flat_car_deck_is_below_its_logs() {
        let mesh = mesh_for(
            &row_params(
                Kind::FlatCar,
                Paint::DarkRed,
                Some(Paint::Grey),
                vec![Feature::Logs],
            ),
            [1.2, 0.8, 3.0],
            2000,
        );
        let deck_top = corners_in(&mesh, Paint::Grey.colour())
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        for colour in [swatch::WOOD, swatch::DARK_WOOD, Paint::Brown.colour()] {
            let logs = corners_in(&mesh, colour);
            assert!(!logs.is_empty(), "logs in {colour:?}");
            for p in logs {
                assert!(
                    p[1] >= deck_top - 1e-4,
                    "{p:?} under the deck at {deck_top}"
                );
            }
        }
    }

    #[test]
    fn the_half_cab_is_on_the_minus_x_side() {
        let mesh = mesh_for(
            &row_params(
                Kind::Truck,
                Paint::Sage,
                None,
                vec![Feature::Tipper, Feature::HalfCab],
            ),
            [2.0, 1.2, 3.6],
            2000,
        );
        let glass = corners_in(&mesh, swatch::BLUE);
        assert!(!glass.is_empty(), "the cab has glazing");
        assert!(glass.iter().all(|p| p[0] < 0.0), "glazing right of centre");
    }

    /// Whether any triangle of `colour` lying wholly under `ceiling` is shaded across differing
    /// corner normals.
    fn has_smooth_faces(mesh: &OpenModelMesh, colour: Colour, ceiling: f32) -> bool {
        mesh.corner_colours
            .iter()
            .zip(&mesh.corner_normals)
            .zip(&mesh.triangles)
            .any(|((colours, [a, b, c]), (corners, _))| {
                colours == &[colour.0; 3]
                    && corners.iter().all(|p| p[1] <= ceiling)
                    && (a.map(f32::to_bits) != b.map(f32::to_bits)
                        || b.map(f32::to_bits) != c.map(f32::to_bits))
            })
    }

    #[test]
    fn round_vehicle_parts_are_gouraud_shaded() {
        // Each ceiling, a height share, keeps a same-paint dome or chimney out of the check.
        let round = [
            (
                Kind::TankCar,
                Paint::DarkRed,
                Vec::new(),
                Paint::DarkRed.colour(),
                0.85,
            ),
            (
                Kind::SteamLocomotive,
                Paint::Olive,
                Vec::new(),
                Paint::Olive.colour(),
                0.73,
            ),
            (Kind::Airship, Paint::White, Vec::new(), swatch::WHITE, 1.0),
            (
                Kind::FlatCar,
                Paint::DarkRed,
                vec![Feature::Logs],
                swatch::DARK_WOOD,
                1.0,
            ),
        ];
        for (kind, paint, features, colour, ceiling) in round {
            let mesh = mesh_for(
                &row_params(kind, paint, None, features),
                [2.0, 1.5, 4.5],
                2000,
            );
            assert!(
                has_smooth_faces(&mesh, colour, ceiling * 1.5),
                "{kind:?} is faceted"
            );
        }
        let fins = mesh_for(
            &row_params(Kind::Airship, Paint::White, None, Vec::new()),
            [2.0, 1.5, 4.5],
            2000,
        );
        assert!(!has_smooth_faces(&fins, swatch::WHITE.darker(0.08), 1.5));
        let cab = mesh_for(
            &row_params(Kind::Truck, Paint::Red, None, vec![Feature::Tank]),
            [1.0, 1.0, 3.0],
            2000,
        );
        assert!(!has_smooth_faces(&cab, swatch::GLASS, 1.0));
    }

    #[test]
    fn plain_rail_cars_fill_their_box() {
        for kind in [Kind::BoxCar, Kind::Coach] {
            let size = [1.0, 1.5, 4.0];
            let mesh = mesh_for(
                &row_params(kind, Paint::Olive, Some(Paint::Tan), Vec::new()),
                size,
                2000,
            );
            let (lo, hi) = extent(&mesh.triangles);
            for (got, want) in lo.iter().chain(&hi).zip([-0.5, 0.0, -2.0, 0.5, 1.5, 2.0]) {
                assert!((got - want).abs() < 1e-3, "{kind:?}: {lo:?} {hi:?}");
            }
        }
    }

    /// The least and greatest coordinates of `triangles`.
    fn extent(triangles: &[([[f32; 3]; 3], u8)]) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for p in triangles.iter().flat_map(|(corners, _)| corners) {
            for (axis, &c) in p.iter().enumerate() {
                lo[axis] = lo[axis].min(c);
                hi[axis] = hi[axis].max(c);
            }
        }
        (lo, hi)
    }

    /// Films couple rail cars end to end, and the size rule's free 5% would leave a visible gap.
    #[test]
    fn every_rail_row_reaches_both_ends_of_its_box() {
        let mut rows = 0;
        for case in row_cases().iter().filter(|c| is_rail(c.params.kind)) {
            for &(size, (budget, _)) in row_site(case.label) {
                let mesh = mesh_for(&case.params, size, budget);
                // A decal stands off its face, so it does not count.
                let faces = &mesh.triangles[..mesh.triangles.len() - mesh.decals];
                let (lo, hi) = extent(faces);
                // A car lies along the longer side of its box.
                let axis = if size[0] > size[2] { 0 } else { 2 };
                let half = size[axis] / 2.0;
                assert!(
                    (lo[axis] + half).abs() < 1e-3 && (hi[axis] - half).abs() < 1e-3,
                    "{}: {} to {} in {half}",
                    case.label,
                    lo[axis],
                    hi[axis]
                );
                rows += 1;
            }
        }
        assert_eq!(rows, 30);
    }

    /// The area of the decals of `colour` in `mesh`, in square metres.
    fn painted_area(mesh: &OpenModelMesh, colour: Colour) -> f32 {
        let faces = mesh.triangles.len() - mesh.decals;
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .skip(faces)
            .filter(|(_, colours)| colours.first() == Some(&colour.0))
            .map(|(&([a, b, c], _), _)| {
                let [ux, uy, uz]: [f32; 3] = std::array::from_fn(|k| b[k] - a[k]);
                let [vx, vy, vz]: [f32; 3] = std::array::from_fn(|k| c[k] - a[k]);
                let normal = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
                normal.iter().map(|n| n * n).sum::<f32>().sqrt() / 2.0
            })
            .sum()
    }

    /// A mark that reaches too little of its wall is cut away without a word, so each painted
    /// colour is held to the area of its rings.
    ///
    /// The rings are shares of the drawing box `[w, h, l]`, which each row outgrows its own box by.
    #[test]
    fn painted_rail_marks_keep_the_area_of_their_rings() {
        let check =
            |label: &str, expected: &dyn Fn([f32; 3]) -> Vec<(Colour, f32)>, grown: [f32; 3]| {
                let case = row_cases()
                    .into_iter()
                    .find(|c| c.label == label)
                    .expect("a row case");
                let &(size, (budget, _)) = row_site(label).first().expect("a row box");
                let mesh = mesh_for(&case.params, size, budget);
                let drawing = std::array::from_fn(|a| size[a] / grown[a]);
                for (colour, area) in expected(drawing) {
                    let got = painted_area(&mesh, colour);
                    assert!(
                        (got - area).abs() < 0.01 * area,
                        "{label} {colour:?}: {got} of {area}"
                    );
                }
            };
        let trim_grey = Paint::Grey.colour();
        check(
            "steam-engine",
            &|[w, h, l]| {
                // The side panes and their frames lean in with the cab wall.
                let side = |rise: f32| (rise * 0.3 * h).hypot(rise * 0.04 * w);
                vec![
                    (
                        swatch::GLASS,
                        4.0 * 0.065 * l * side(0.74) + 2.0 * 0.48 * w * 0.19 * h,
                    ),
                    (
                        trim_grey,
                        4.0 * 0.085 * l * side(0.84) + 2.0 * 0.52 * w * 0.23 * h,
                    ),
                ]
            },
            [0.896, 1.0, 1.0],
        );
        // The pole's end stands about 14 mm above the box's share of 1, inside the row's height.
        check(
            "row-0x415e",
            &|[w, h, l]| {
                let h = h - 0.0143;
                let corner = (0.216 * w).hypot(0.0992 * l);
                vec![
                    (
                        swatch::GLASS,
                        (10.0 * 0.10 * l * 0.23
                            + 2.0 * 0.28 * w * 0.25
                            + 4.0 * 0.6 * corner * 0.25)
                            * h,
                    ),
                    (
                        Paint::Ochre.colour(),
                        (2.0 * 0.7936 * l + 2.0 * 0.528 * w + 4.0 * corner) * 0.09 * h,
                    ),
                ]
            },
            [0.96, 1.0, 1.002],
        );
        check(
            "row-0x4168",
            &|[_, h, l]| {
                let star = 0.11 * h;
                vec![
                    (
                        swatch::GLASS,
                        18.0 * 0.06 * l * 0.22 * h + 4.0 * 0.05 * l * 0.18 * h,
                    ),
                    (shade(Paint::Olive.colour(), 0.12), 4.0 * 0.08 * l * 0.5 * h),
                    // Twenty triangles of the two five-point stars.
                    (
                        swatch::RED,
                        20.0 * 0.5 * star * 0.4 * star * 36f32.to_radians().sin(),
                    ),
                ]
            },
            [0.8, 0.99, 1.0],
        );
        check(
            "row-0x4167",
            &|[w, h, l]| {
                // The screens on the slope, the cab panel and both parts of the side stripe.
                let screen = 0.26 * w * (0.08 * l).hypot(0.144 * h);
                vec![
                    (
                        Paint::Blue.colour(),
                        2.0 * (0.14 * l * 0.1 * h
                            + 0.66 * l * 0.1 * h
                            + screen
                            + 0.20 * l * 0.08 * h),
                    ),
                    // Ten ten-sided portholes, laid as octagons.
                    (swatch::GLASS, 10.0 * 3.313 * (0.07 * h).powi(2)),
                    (swatch::RED, 0.6 * w * 0.06 * h),
                ]
            },
            [0.8, 0.94, 0.98],
        );
    }

    #[test]
    fn the_streamlined_windscreens_lie_on_the_cab_roof() {
        let params = row_params(
            Kind::Locomotive,
            Paint::Olive,
            Some(Paint::Blue),
            vec![Feature::WedgeCab, Feature::Streamlined],
        );
        let [w, h, l] = [0.7, 0.94, 3.45];
        let mesh = mesh_for(&params, [w, h, l], 2455);
        let mut corners = 0;
        for ((triangle, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, rgb) in triangle.iter().zip(colours) {
                let [x, y, z] = [p[0] / w, p[1] / h, p[2] / l + 0.5];
                // Blue above the side stripes is the windscreen glass.
                if *rgb != Paint::Blue.colour().0 || x.abs() > 0.4 || z < 0.8 || y < 0.7 {
                    continue;
                }
                // The roof fans, at 0.94 of the height, set the fit.
                // The drawing starts at 0.02 of its own length, and fills the box from there.
                let drawn = 0.02 + 0.98 * z;
                let off = y - (0.90 - 1.8 * (drawn - 0.80)) / 0.94;
                assert!((0.0..0.02).contains(&off), "{off} off the roof at {p:?}");
                assert!(x.abs() < 0.36, "over the roof's edge at {p:?}");
                corners += 1;
            }
        }
        assert_eq!(corners, 2 * 2 * 3, "two sheets of two triangles");
    }
}
