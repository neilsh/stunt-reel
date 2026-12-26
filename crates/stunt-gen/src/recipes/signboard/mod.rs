//! Signboard props.
//!
//! A scoreboard, a framed notice board (#2341), a gantry (#2353), a ferry sign (#2869), an
//! airport sign and an emergency call box (#3086), a give-way sign (#2949), a road sign, a
//! street-name sign, a highway board and a road barricade (#3448), and the marker signs
//! (#3449): roadside boards, blade signs, targets, logo and braced boards, hands and totem poles.
//!
//! Each kind builds from closed flat-shaded solids in the final box orientation;
//! the scoreboard's `pennants` feature adds three masts with flags above the board, and its `lit`
//! feature makes the board and its bars and grid glow at night.

use serde::Deserialize;
use stunt_core::contracts::{Activation, EmissiveMaterial};

use crate::parts::mark::{On, mark, rect};
use crate::parts::post::post;
use crate::prelude::*;
use crate::profile::Profile;
use crate::solid::{SideShading, rod, taper_box};
use crate::space::FaceFrame;

mod arrow_blade;
mod braced_board;
mod hand;
mod logo_board;
#[cfg(test)]
mod marker_tests;
mod roadside;
mod target;
mod totem;

/// The signboard recipe.
#[derive(Clone, Copy, Debug)]
pub struct Signboard;

/// Which signboard prop a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A green scoreboard on two tall legs.
    Scoreboard,
    /// A framed notice board on three tall legs.
    Notice,
    /// A road-sign gantry: a post on a footing at each end, a beam between them and a sign board
    /// hung over the road.
    Gantry,
    /// A green board on two posts with an aeroplane and an up arrow (#3086).
    AirportSign,
    /// A two-faced sign on one footed white post: a car ferry pictogram on `-z`, a framed blue
    /// panel on `+z`.
    Ferry,
    /// An emergency call box: a tapered full-height pillar with a hooded beacon and handset face.
    CallBox,
    /// A thin post under a flat warm triangle with its point down.
    YieldSign,
    /// A road sign: a shaped plate with a pictogram or word bars on a post, its face looking `+z`
    /// unless `front` turns it.
    RoadSign,
    /// Two street-name blades at right angles meeting at one post.
    StreetName,
    /// A chamfer-cornered highway board on two legs, its lettered face looking toward `front`.
    HighwayBoard,
    /// A weighted trestle road barricade with a chevron plank, offset stop octagon and top beacon.
    Barricade,
    /// A board for a roadside business or warning, its `style` saying which.
    RoadsideBoard,
    /// A tall blade sign with pictograms, its `style` saying which.
    ArrowBlade,
    /// A ringed target braced from behind, its face looking `+z`.
    Target,
    /// A thin board or cut-out that carries a mark.
    LogoBoard,
    /// A wide framed board on the ground with a leaning brace behind each end and two lamps.
    BracedBoard,
    /// A giant cuffed hand, its `style` saying the pose, its fingers toward `front`.
    Hand,
    /// A carved totem pole with two pairs of wings, its features toward `+z`.
    Totem,
}

/// Which variant of its kind a hand, totem, board, blade or target is.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// A hand with its forefinger stretched out.
    Point,
    /// A fist with its thumb standing up.
    Thumb,
    /// A totem with a long upper pair of wings and a short lower pair.
    Paired,
    /// A totem with a long pair of wings and a small pale pair near the top.
    Crowned,
    /// A roadside board with a cup and word bars, on two posts.
    Cafe,
    /// A bar's blade with a cocktail glass on top, on one post.
    Bar,
    /// A toxic warning board with a skull, braced from behind.
    Hazard,
    /// A motel's blade with a boomerang, a starburst, a bed and a key.
    Bed,
    /// A diner's round plate sign with a chef's hat, cutlery and chevrons.
    Fork,
    /// A filling station's roundel over a price board.
    Pump,
    /// A hotel's domed board on two posts, crossed by a banner.
    Inn,
    /// A flat bull's-eye board with a wedge behind it.
    Bullseye,
    /// A round archery target on two legs, with arrows in it.
    Archery,
    /// A tall board with a company mark.
    Mark,
    /// A pharmacy's cut-out mortar and pestle.
    Pharmacy,
    /// A plain grey panel.
    Panel,
    /// A braced board with a panel of pale bars.
    Notice,
    /// A braced empty frame with torn scraps.
    Torn,
}

impl Style {
    /// The kind of prop that draws this style.
    const fn kind(self) -> Kind {
        match self {
            Self::Point | Self::Thumb => Kind::Hand,
            Self::Paired | Self::Crowned => Kind::Totem,
            Self::Cafe | Self::Bar | Self::Hazard => Kind::RoadsideBoard,
            Self::Bed | Self::Fork | Self::Pump | Self::Inn => Kind::ArrowBlade,
            Self::Bullseye | Self::Archery => Kind::Target,
            Self::Mark | Self::Pharmacy | Self::Panel => Kind::LogoBoard,
            Self::Notice | Self::Torn => Kind::BracedBoard,
        }
    }
}

/// The colour scheme of a totem.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Scheme {
    /// Warm cedar with blue paint.
    Tan,
    /// Pale sage wood.
    Sage,
    /// Dark moss-green wood.
    Moss,
    /// Red-painted wood.
    Crimson,
}

/// The shape of a road sign's plate.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Plate {
    /// A regular octagon.
    Octagon,
    /// A diamond warning plate.
    Diamond,
    /// A square regulatory plate with cut corners.
    Square,
    /// A round regulatory plate.
    Circle,
    /// A shield-shaped route plate.
    Shield,
    /// A dome-topped route plate.
    Dome,
    /// A route marker plate.
    RouteMarker,
}

/// The pictogram a road sign's face carries.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Pictogram {
    /// Upright white bars standing for words.
    Words,
    /// Three blocks of uneven width standing for a number.
    Number,
    /// A winding-road arrow.
    Wiggle,
    /// A merging-traffic arrow.
    Merge,
    /// A bend-left arrow.
    BendLeft,
    /// A turn-right arrow over a word bar.
    TurnRight,
    /// A red disc with a white bar.
    NoEntry,
    /// A no U-turn disc, arrow and slash.
    NoUturn,
    /// A bus pictogram under a header panel.
    Bus,
}

/// A feature some signboard kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Three masts with coloured pennants above the scoreboard.
    Pennants,
    /// The scoreboard's board glows green at night in the modern look, and its bars and grid warm
    /// white.
    Lit,
}

/// What a signboard row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which signboard prop it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
    /// The side a call box's telephone housing faces; absent means `w`. A highway board's
    /// lettered face looks this way and a hand's fingers point this way, and both require it. A
    /// road sign looks this way, `w` or `e`, or `+z` when absent.
    #[serde(default)]
    pub front: Option<Side>,
    /// A road sign's plate shape; required for a road sign and rejected elsewhere.
    #[serde(default)]
    pub plate: Option<Plate>,
    /// A road sign's pictogram; required for a road sign and rejected elsewhere.
    #[serde(default)]
    pub symbol: Option<Pictogram>,
    /// The variant of a hand, totem, roadside board, blade, target, logo board or braced board;
    /// required for those and rejected elsewhere.
    #[serde(default)]
    pub style: Option<Style>,
    /// A totem's colour scheme; required for a totem and rejected elsewhere.
    #[serde(default)]
    pub colours: Option<Scheme>,
}

/// The scoreboard's green legs.
const SCORE_LEG: Colour = Colour::rgb(0x50, 0x6a, 0x5c);
/// The scoreboard's dark green board.
const SCORE_BOARD: Colour = Colour::rgb(0x44, 0x60, 0x50);
/// The light a lit scoreboard's board adds at night, dim enough that its bars stand out.
const SCORE_GLOW: [u8; 3] = [0x10, 0x50, 0x2c];
/// The light a lit scoreboard's bars and grid add at night.
const FIGURE_GLOW: [u8; 3] = [0xd0, 0xc0, 0x80];
/// The scoreboard's white bars and grid.
const SCORE_WHITE: Colour = Colour::rgb(0xf0, 0xf0, 0xf0);
/// The pennants' grey masts.
const PENNANT_MAST: Colour = Colour::rgb(0x8c, 0x8c, 0x8c);
/// The first mast's red pennant.
const PENNANT_RED: Colour = Colour::rgb(0xd0, 0x30, 0x30);
/// The second mast's green pennant.
const PENNANT_GREEN: Colour = Colour::rgb(0x38, 0x90, 0x48);
/// The third mast's gold pennant.
const PENNANT_GOLD: Colour = Colour::rgb(0xd8, 0xa0, 0x40);
/// The notice board's grey legs.
const NOTICE_LEG: Colour = Colour::rgb(0x8c, 0x8c, 0x8c);
/// The notice board's dark red frame.
const NOTICE_FRAME: Colour = Colour::rgb(0x84, 0x30, 0x38);
/// The notice board's off-white panel.
const NOTICE_PANEL: Colour = Colour::rgb(0xf4, 0xf4, 0xf0);
/// The notice board's grey bars.
const NOTICE_BAR: Colour = Colour::rgb(0x9a, 0x9a, 0x9a);
/// The gantry's concrete footings.
const GANTRY_FOOTING: Colour = swatch::GREY;
/// The gantry's steel posts.
const GANTRY_POST: Colour = Colour::rgb(0x8c, 0x90, 0x94);
/// The gantry's darker steel beam and walkway.
const GANTRY_BEAM: Colour = swatch::NAVY_GREY;
/// The gantry board's highway green, bluer than the scoreboard's.
const GANTRY_GREEN: Colour = Colour::rgb(0x1c, 0x6a, 0x48);
/// The airport sign's green, lighter than the gantry's, whose classic snap is an olive.
const AIRPORT_GREEN: Colour = Colour::rgb(0x3a, 0x78, 0x3c);
/// The gantry board's off-white border, short of the white that blooms at dusk in the modern look.
const GANTRY_BORDER: Colour = Colour::rgb(0xc4, 0xc8, 0xcc);

/// The ferry sign's white painted post and crossbar.
const FERRY_POST: Colour = Colour::rgb(0xd8, 0xdc, 0xe0);
/// The ferry sign's concrete footing.
const FERRY_FOOTING: Colour = swatch::CONCRETE;
/// The ferry sign's pale taupe face.
const FERRY_FACE: Colour = Colour::rgb(0xac, 0x94, 0x88);
/// The ferry sign's blue back, which the pictogram's hull and windows repeat.
const FERRY_BACK: Colour = swatch::DARK_BLUE;
/// The ferry pictogram's white cabin.
const FERRY_CABIN: Colour = swatch::WHITE;
/// The ferry pictogram's car.
const FERRY_CAR: Colour = swatch::BLACK;
/// The ferry pictogram's red funnel.
const FERRY_FUNNEL: Colour = swatch::RED;
/// The ferry pictogram's pale blue wave.
const FERRY_WAVE: Colour = swatch::BLUE;
/// The call box's pale handset symbols and door housing.
const CALL_PALE: Colour = swatch::WALL;
/// The call box door's dark face, a blue-black short of `swatch::BLACK`.
const CALL_RECESS: Colour = Colour::rgb(0x2c, 0x30, 0x34);
/// The bare metal of the signs' posts and plate backs and the barricade's posts.
const SIGN_METAL: Colour = swatch::CHROME;
/// The dark fittings and bases of the road and street signs, the barricade and the call box.
const SIGN_BRACKET: Colour = swatch::NAVY_GREY;
/// The road and street signs' and the highway board's concrete footings.
const SIGN_FOOTING: Colour = swatch::CONCRETE;
/// The stop face of the road sign and the barricade.
const STOP_FACE: Colour = swatch::DARK_RED;
/// The white of the signs' rims, faces, bars and pictograms and the barricade's stripes.
const SIGN_WHITE: Colour = swatch::WHITE;
/// The street-name blades.
const STREET_BLADE: Colour = swatch::DARK_BLUE;
/// The street-name blades' word bars.
const STREET_WHITE: Colour = swatch::WHITE;

impl Recipe for Signboard {
    const NAME: &'static str = "signboard";
    const FLOOR: u32 = 60;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Scoreboard => scoreboard(bounds, &mut budget, m, &p.features),
            Kind::Notice => notice(bounds, &mut budget, m),
            Kind::Gantry => gantry(bounds, &mut budget, m),
            Kind::AirportSign => airport_sign(bounds, &mut budget, m),
            Kind::Ferry => ferry(bounds, &mut budget, m),
            Kind::CallBox => call_box(bounds, &mut budget, m, p.front.unwrap_or(Side::W)),
            Kind::YieldSign => yield_sign(bounds, &mut budget, m),
            Kind::RoadSign => turned_road_sign(
                bounds,
                &mut budget,
                m,
                (
                    p.plate.unwrap_or(Plate::Octagon),
                    p.symbol.unwrap_or(Pictogram::Words),
                ),
                p.front,
            ),
            Kind::StreetName => street_name(bounds, &mut budget, m),
            Kind::HighwayBoard => {
                highway_board(bounds, &mut budget, m, p.front.unwrap_or(Side::W));
            }
            Kind::Barricade => barricade(bounds, &mut budget, m),
            Kind::RoadsideBoard => {
                roadside::build(bounds, &mut budget, m, p.style.unwrap_or(Style::Cafe));
            }
            Kind::ArrowBlade => {
                arrow_blade::build(bounds, &mut budget, m, p.style.unwrap_or(Style::Bed));
            }
            Kind::Target => {
                target::build(bounds, &mut budget, m, p.style.unwrap_or(Style::Bullseye));
            }
            Kind::LogoBoard => {
                logo_board::build(bounds, &mut budget, m, p.style.unwrap_or(Style::Panel));
            }
            Kind::BracedBoard => {
                braced_board::build(bounds, &mut budget, m, p.style.unwrap_or(Style::Notice));
            }
            Kind::Hand => hand::build(
                bounds,
                &mut budget,
                m,
                p.front.unwrap_or(Side::E),
                p.style.unwrap_or(Style::Point),
            ),
            Kind::Totem => totem::build(
                bounds,
                &mut budget,
                m,
                p.colours.unwrap_or(Scheme::Tan),
                p.style.unwrap_or(Style::Paired),
            ),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if !p.features.is_empty() && p.kind != Kind::Scoreboard {
            return Err(RecipeError::invalid(
                "pennants and lit are only for a scoreboard",
            ));
        }
        if p.plate.is_some() && p.kind != Kind::RoadSign {
            return Err(RecipeError::invalid("plate is only for a road sign"));
        }
        if p.kind == Kind::RoadSign && p.plate.is_none() {
            return Err(RecipeError::invalid("a road sign needs a plate"));
        }
        if p.symbol.is_some() && p.kind != Kind::RoadSign {
            return Err(RecipeError::invalid("symbol is only for a road sign"));
        }
        if p.kind == Kind::RoadSign && p.symbol.is_none() {
            return Err(RecipeError::invalid("a road sign needs a symbol"));
        }
        if p.kind == Kind::RoadSign {
            let pair = (p.plate, p.symbol);
            let allowed = matches!(
                pair,
                (Some(Plate::Octagon), Some(Pictogram::Words))
                    | (
                        Some(Plate::Diamond),
                        Some(
                            Pictogram::Wiggle
                                | Pictogram::Merge
                                | Pictogram::BendLeft
                                | Pictogram::Bus
                        )
                    )
                    | (Some(Plate::Square), Some(Pictogram::TurnRight))
                    | (
                        Some(Plate::Circle),
                        Some(Pictogram::NoEntry | Pictogram::NoUturn)
                    )
                    | (
                        Some(Plate::Shield | Plate::Dome | Plate::RouteMarker),
                        Some(Pictogram::Number)
                    )
            );
            if !allowed {
                return Err(RecipeError::invalid(
                    "that plate and symbol do not go together",
                ));
            }
        }
        let styled = matches!(
            p.kind,
            Kind::Hand
                | Kind::Totem
                | Kind::RoadsideBoard
                | Kind::ArrowBlade
                | Kind::Target
                | Kind::LogoBoard
                | Kind::BracedBoard
        );
        if styled && p.style.is_none() {
            return Err(RecipeError::invalid("that kind needs a style"));
        }
        if p.style.is_some_and(|style| style.kind() != p.kind) {
            return Err(RecipeError::invalid("that style is not for that kind"));
        }
        if p.colours.is_some() != (p.kind == Kind::Totem) {
            return Err(RecipeError::invalid(
                "colours are for a totem, which needs them",
            ));
        }
        match p.kind {
            Kind::CallBox => {
                if matches!(p.front, Some(Side::N | Side::S)) {
                    return Err(RecipeError::invalid("front must be w or e for a call box"));
                }
            }
            Kind::HighwayBoard | Kind::Hand => match p.front {
                Some(Side::E | Side::W) => {}
                Some(Side::N | Side::S) => {
                    return Err(RecipeError::invalid(
                        "front must be w or e for a highway board or a hand",
                    ));
                }
                None => {
                    return Err(RecipeError::invalid(
                        "a highway board or hand needs a front",
                    ));
                }
            },
            Kind::RoadSign => {
                if matches!(p.front, Some(Side::N | Side::S)) {
                    return Err(RecipeError::invalid("front must be w or e for a road sign"));
                }
            }
            _ => {
                if p.front.is_some() {
                    return Err(RecipeError::invalid(
                        "front is only for a call box, a highway board, a road sign or a hand",
                    ));
                }
            }
        }
        Ok(())
    }
}

/// A budget no row comes near to using up.
const SPARE: u32 = 2000;

/// Paints `outline`, in `(x, y)` box shares, on the faces at the `z` share `z` that look towards
/// `+z` when `north`, else `-z`, as decals.
fn paint_z(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    outline: &[[f32; 2]],
    z: f32,
    north: bool,
    colour: Colour,
) {
    let [w, h, _] = bounds.size();
    let s = |x: f32| if north { x } else { 1.0 - x };
    let frame = FaceFrame {
        o: bounds.point_at([s(0.0), 0.0, z]),
        u: [if north { w } else { -w }, 0.0, 0.0],
        v: [0.0, h, 0.0],
    };
    let ring: Vec<[f32; 2]> = outline.iter().map(|&[x, y]| [s(x), y]).collect();
    // A decal's ring must be convex, so a mark goes down one triangle at a time.
    let pieces = Profile::poly(&ring).and_then(|p| p.triangle_points());
    debug_assert!(pieces.is_ok(), "a mark's outline: {outline:?}");
    for piece in pieces.into_iter().flatten() {
        // Its face may be dropped for budget; with plenty to spare the mark is misplaced.
        let required = budget.left() >= SPARE;
        m.try_decal_on_any(budget, &frame, 0.002, &piece, colour, required);
    }
}

/// Paints `outline` as decals on the face of `bounds` that `on` names, its points in the box
/// shares [`mark`] takes for that side, in `look` or the face's own. The face must be in `m`.
fn paint_face(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    on: On,
    outline: &[[f32; 2]],
    colour: Colour,
    look: Option<Look>,
) {
    let [w, h, l] = bounds.size();
    let across = match on {
        On::Top(_) => h,
        On::Left(_) | On::Right(_) => w,
        On::Front(_) | On::Back(_) => l,
    };
    // A decal's ring must be convex, so a mark goes down one triangle at a time.
    let pieces = Profile::poly(outline).and_then(|p| p.triangle_points());
    debug_assert!(pieces.is_ok(), "a mark's outline: {outline:?}");
    for piece in pieces.into_iter().flatten() {
        let flat = mark(bounds, on, 0.002 / across, &piece, colour);
        if let Some(look) = look {
            flat.with_look(look).lay(m, budget);
        } else {
            // Its face may be dropped for budget; with plenty to spare the mark is misplaced.
            let required = budget.left() >= SPARE;
            let (frame, ring) = (&flat.frame, &flat.ring);
            m.try_decal_on_any(budget, frame, flat.reach, ring, colour, required);
        }
    }
}

/// The point at the fractional position `f` of `b`.
fn at(b: Box3, f: [f32; 3]) -> [f32; 3] {
    b.point_at(f)
}

/// Adds a closed flat-shaded box from `lo` to `hi` when it has volume and `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    add_box_as(m, budget, [lo, hi], colour, Look::Flat);
}

/// [`add_box`] from `lo` to `hi` in `look`.
fn add_box_as(
    m: &mut Model,
    budget: &mut Budget,
    [lo, hi]: [[f32; 3]; 2],
    colour: Colour,
    look: Look,
) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    if !bounds.has_volume() {
        return;
    }
    m.try_add_solid(budget, Solid::box_(bounds), colour, look);
}

/// Builds the scoreboard into `m` with its `features`.
fn scoreboard(bounds: Box3, budget: &mut Budget, m: &mut Model, features: &[Feature]) {
    let [width, height, _] = bounds.size();
    for x in [0.237f32, 0.763] {
        m.try_add(
            budget,
            post(
                at(bounds, [x, 0.0, 0.5]),
                0.62 * height,
                0.02 * width,
                SCORE_LEG,
            ),
        );
    }
    let look = |glow| {
        if features.contains(&Feature::Lit) {
            Look::Emissive(EmissiveMaterial::night(glow))
        } else {
            Look::Flat
        }
    };
    let mut board = Model::new();
    if let Ok(face) = Box3::try_new(at(bounds, [0.0, 0.62, 0.35]), at(bounds, [1.0, 0.86, 0.65])) {
        board.add(Solid::box_(face), SCORE_BOARD, look(SCORE_GLOW));
    }
    if m.try_add(budget, board) {
        let mut figure = |x: [f32; 2], y: [f32; 2]| {
            paint_face(
                bounds,
                budget,
                m,
                On::Front(0.65),
                &rect(x, y),
                SCORE_WHITE,
                Some(look(FIGURE_GLOW)),
            );
        };
        for y in [0.80f32, 0.74, 0.68] {
            figure([0.105, 0.632], [y, y + 0.03]);
        }
        for x in [0.711f32, 0.842] {
            for y in [0.80f32, 0.74, 0.68] {
                figure([x, x + 0.053], [y, y + 0.02]);
            }
        }
    }
    if features.contains(&Feature::Pennants) {
        for x in [0.171f32, 0.5, 0.829] {
            let base = at(bounds, [x, 0.86, 0.5]);
            let top = at(bounds, [x, 0.98, 0.5]);
            m.try_add(
                budget,
                post(base, top[1] - base[1], 0.005 * width, PENNANT_MAST),
            );
        }
        for (x, colour) in [
            (0.171f32, PENNANT_RED),
            (0.5, PENNANT_GREEN),
            (0.829, PENNANT_GOLD),
        ] {
            let Ok(pennant_box) = Box3::try_new(
                at(bounds, [x, 0.93, 0.49]),
                at(bounds, [x + 0.158, 0.98, 0.51]),
            ) else {
                continue;
            };
            m.try_add_solid(
                budget,
                taper_box([0.0, 1.0, 0.0, 0.0], true).fit_box(pennant_box),
                colour,
                Look::Flat,
            );
        }
    }
}

/// Builds the road-sign gantry into `m`, spanning `x`: footings, posts, the beam, the board and
/// both its faces, then the walkway ledge under it.
fn gantry(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let mut part = |lo: [f32; 3], hi: [f32; 3], colour| {
        add_box(m, budget, at(bounds, lo), at(bounds, hi), colour);
    };
    for [x0, x1] in [[0.0f32, 0.12], [0.88, 1.0]] {
        part([x0, 0.0, 0.0], [x1, 0.07, 1.0], GANTRY_FOOTING);
    }
    for [x0, x1] in [[0.025f32, 0.095], [0.905, 0.975]] {
        part([x0, 0.07, 0.2], [x1, 0.89, 0.8], GANTRY_POST);
    }
    part([0.0, 0.88, 0.18], [1.0, 1.0, 0.82], GANTRY_BEAM);
    part([0.23, 0.66, 0.42], [0.77, 0.89, 0.58], GANTRY_BORDER);
    part([0.095, 0.62, 0.3], [0.905, 0.645, 0.7], GANTRY_BEAM);
    for on in [On::Front(0.58), On::Back(0.42)] {
        let face = rect([0.245, 0.755], [0.685, 0.855]);
        paint_face(bounds, budget, m, on, &face, GANTRY_GREEN, None);
    }
}

/// An aeroplane seen from above, nose up, within one unit of its middle; typed by hand.
const AEROPLANE: [[f32; 2]; 20] = [
    [0.0, 1.0],
    [0.08, 0.92],
    [0.12, 0.78],
    [0.12, 0.28],
    [0.95, -0.14],
    [0.95, -0.32],
    [0.12, -0.08],
    [0.09, -0.60],
    [0.40, -0.82],
    [0.40, -0.98],
    [0.0, -0.87],
    [-0.40, -0.98],
    [-0.40, -0.82],
    [-0.09, -0.60],
    [-0.12, -0.08],
    [-0.95, -0.32],
    [-0.95, -0.14],
    [-0.12, 0.28],
    [-0.12, 0.78],
    [-0.08, 0.92],
];
/// An arrow pointing up, within one unit of its middle.
const UP_ARROW: [[f32; 2]; 7] = [
    [0.0, 1.0],
    [0.72, 0.20],
    [0.24, 0.20],
    [0.24, -1.0],
    [-0.24, -1.0],
    [-0.24, 0.20],
    [-0.72, 0.20],
];

/// Builds the airport sign into `m`: the board, posts, aeroplane, arrow and back stiffeners.
fn airport_sign(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [w, h, _] = b.size();
    let mut part = |lo: [f32; 3], hi: [f32; 3], colour| {
        add_box(m, budget, at(b, lo), at(b, hi), colour);
    };
    part([0.0, 0.36, 0.36], [1.0, 1.0, 1.0], GANTRY_BORDER);
    for [x0, x1] in [[0.13f32, 0.17], [0.83, 0.87]] {
        part([x0, 0.0, 0.10], [x1, 0.93, 0.38], GANTRY_POST);
    }
    for on in [On::Front(1.0), On::Back(0.36)] {
        let face = rect([0.02, 0.98], [0.39, 0.97]);
        paint_face(b, budget, m, on, &face, AIRPORT_GREEN, None);
    }
    let reach = 0.23 * h;
    for (x, outline) in [(0.30f32, &AEROPLANE[..]), (0.72, &UP_ARROW[..])] {
        let shares: Vec<_> = outline
            .iter()
            .map(|&[dx, dy]| [x + dx * reach / w, 0.68 + dy * reach / h])
            .collect();
        paint_face(b, budget, m, On::Front(1.0), &shares, GANTRY_BORDER, None);
    }
    for y in [0.50f32, 0.82] {
        add_box(
            m,
            budget,
            at(b, [0.06, y, 0.20]),
            at(b, [0.94, y + 0.05, 0.38]),
            GANTRY_POST,
        );
    }
    for x in [0.15f32, 0.85] {
        let Ok(foot) = Box3::try_new(at(b, [x - 0.05, 0.0, 0.0]), at(b, [x + 0.05, 0.06, 0.48]))
        else {
            continue;
        };
        m.try_add_solid(
            budget,
            taper_box([0.2, 0.2, 0.15, 0.15], true).fit_box(foot),
            GANTRY_FOOTING,
            Look::Flat,
        );
    }
}

/// A closed flat-shaded solid whose `[x, y]` outline, in box shares, runs from `z[0]` to `z[1]`.
fn slab(bounds: Box3, outline: &[[f32; 2]], z: [f32; 2], colour: Colour) -> Model {
    let mut child = Model::new();
    if let Some(solid) = Solid::plate(bounds, Axis::Z, outline, z) {
        child.add(solid, colour, Look::Flat);
    }
    child
}

/// Builds the ferry sign into `m`: the post and its footing, the taupe face, the blue panel
/// framed by it, then the car ferry
/// pictogram on the face (hull, cabin, funnel, car, wave, windows) and the bar under the board.
fn ferry(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let mut post = Model::new();
    if let Ok(shaft) = Box3::try_new(at(bounds, [0.43, 0.0, 0.35]), at(bounds, [0.57, 1.0, 1.0])) {
        post.add(
            taper_box([0.2, 0.2, 0.2, 0.2], true).fit_box(shaft),
            FERRY_POST,
            Look::Flat,
        );
    }
    m.try_add(budget, post);
    add_box(
        m,
        budget,
        at(bounds, [0.30, 0.0, 0.10]),
        at(bounds, [0.70, 0.07, 1.0]),
        FERRY_FOOTING,
    );
    add_box(
        m,
        budget,
        at(bounds, [0.0, 0.66, 0.0]),
        at(bounds, [1.0, 0.90, 0.40]),
        FERRY_FACE,
    );
    let panel = rect([0.10, 0.90], [0.695, 0.865]);
    paint_face(bounds, budget, m, On::Front(0.40), &panel, FERRY_BACK, None);
    let hull = [[0.23, 0.715], [0.77, 0.715], [0.86, 0.768], [0.14, 0.768]];
    let cabin = rect([0.58, 0.80], [0.76, 0.825]);
    let funnel = [[0.64, 0.815], [0.725, 0.815], [0.75, 0.868], [0.665, 0.868]];
    // A car on the open deck, its wheels the two notches below the body.
    let car = [
        [0.20, 0.782],
        [0.235, 0.762],
        [0.29, 0.762],
        [0.315, 0.782],
        [0.40, 0.782],
        [0.425, 0.762],
        [0.48, 0.762],
        [0.505, 0.782],
        [0.505, 0.806],
        [0.43, 0.838],
        [0.30, 0.838],
        [0.20, 0.806],
    ];
    let wave = [
        [0.16, 0.694],
        [0.33, 0.712],
        [0.50, 0.694],
        [0.67, 0.712],
        [0.84, 0.694],
        [0.84, 0.678],
        [0.67, 0.696],
        [0.50, 0.678],
        [0.33, 0.696],
        [0.16, 0.678],
    ];
    let windows = [
        rect([0.61, 0.68], [0.780, 0.808]),
        rect([0.70, 0.77], [0.780, 0.808]),
    ];
    for (outline, colour) in [
        (&hull[..], FERRY_BACK),
        (&cabin[..], FERRY_CABIN),
        (&funnel[..], FERRY_FUNNEL),
        (&car[..], FERRY_CAR),
        (&wave[..], FERRY_WAVE),
        (&windows[0][..], FERRY_BACK),
        (&windows[1][..], FERRY_BACK),
    ] {
        paint_face(bounds, budget, m, On::Back(0.0), outline, colour, None);
    }
    add_box(
        m,
        budget,
        at(bounds, [0.12, 0.625, 0.20]),
        at(bounds, [0.88, 0.650, 0.60]),
        FERRY_POST,
    );
    m.ground(GroundKind::Plain, |c| {
        c == FERRY_BACK.0 || c == FERRY_WAVE.0
    });
}

/// A telephone handset seen from the side, its two cups joined by an arched handle:
/// `[across, along]`, cups toward `+across`, earpiece at `+along`; typed by hand.
const HANDSET: [[f32; 2]; 12] = [
    [-0.20, 1.00],
    [-0.55, 0.45],
    [-0.55, -0.45],
    [-0.20, -1.00],
    [0.31, -0.90],
    [0.31, -0.52],
    [-0.13, -0.45],
    [-0.27, -0.20],
    [-0.27, 0.20],
    [-0.13, 0.45],
    [0.31, 0.52],
    [0.31, 0.90],
];

/// A [`HANDSET`] outline centred at the `y`/`z` fractions, its length turned `angle_deg` from
/// `+z` toward `+y`, in the `(z, y)` box shares of a mark on an `x` face.
fn handset(bounds: Box3, centre: [f32; 2], half_length: f32, angle_deg: f32) -> Vec<[f32; 2]> {
    let c = at(bounds, [0.5, centre[0], centre[1]]);
    let [_, y0, z0] = bounds.min();
    let [_, height, length] = bounds.size();
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    HANDSET
        .iter()
        .map(|&[across, along]| {
            let dz = (along * cos - across * sin) * half_length;
            let dy = (along * sin + across * cos) * half_length;
            [(c[2] + dz - z0) / length, (c[1] + dy - y0) / height]
        })
        .collect()
}

/// Builds the emergency call box into `m`: a chamfered plinth, a tapered full-height kiosk
/// pillar, a sloped hooded beacon cap, flat blue handset panels on both sides and a projecting
/// handset door with a rain hood on `front`.
fn call_box(bounds: Box3, budget: &mut Budget, m: &mut Model, front: Side) {
    let size = bounds.size();
    let east = front == Side::E;
    // Chamfered plinth base spanning the full footprint.
    if let Ok(plinth) = Box3::try_new(at(bounds, [0.0, 0.0, 0.0]), at(bounds, [1.0, 0.09, 1.0])) {
        m.try_add_solid(
            budget,
            taper_box([0.14, 0.14, 0.08, 0.08], true).fit_box(plinth),
            SIGN_BRACKET,
            Look::Flat,
        );
    }
    // Tapered full-height kiosk column: straight in `x` for flush panels, tapered in `z`.
    let x_col = [0.16f32, 0.84];
    let col_lo = vec![
        at(bounds, [x_col[0], 0.07, 0.06]),
        at(bounds, [x_col[1], 0.07, 0.06]),
        at(bounds, [x_col[1], 0.07, 0.94]),
        at(bounds, [x_col[0], 0.07, 0.94]),
    ];
    let col_hi = vec![
        at(bounds, [x_col[0], 0.88, 0.14]),
        at(bounds, [x_col[1], 0.88, 0.14]),
        at(bounds, [x_col[1], 0.88, 0.86]),
        at(bounds, [x_col[0], 0.88, 0.86]),
    ];
    if let Ok(column) = Solid::loft(&[col_lo, col_hi], Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, column, GANTRY_POST, Look::Flat);
    }
    // Sloped hooded cap higher on the `front` side, with a small glowing amber beacon tucked under it.
    let (hi_x, lo_x) = if east {
        (0.96f32, 0.04f32)
    } else {
        (0.04, 0.96)
    };
    let roof = [[lo_x, 0.92], [hi_x, 1.00], [hi_x, 0.92], [lo_x, 0.85]];
    if let Some(hood) = Solid::plate(bounds, Axis::Z, &roof, [0.06, 0.94]) {
        m.try_add_solid(budget, hood, SIGN_BRACKET, Look::Flat);
    }
    let beacon_x = if east { [0.56f32, 0.90] } else { [0.10, 0.44] };
    if let Ok(beacon) = Box3::try_new(
        at(bounds, [beacon_x[0], 0.86, 0.30]),
        at(bounds, [beacon_x[1], 0.94, 0.70]),
    ) {
        m.try_add_solid(
            budget,
            Solid::box_(beacon),
            swatch::SIGNAL_ORANGE,
            Look::Emissive(EmissiveMaterial {
                strength: 0.6,
                activation: Activation::Always,
                ..EmissiveMaterial::night(swatch::SIGNAL_ORANGE.0)
            }),
        );
    }
    // Integrated upper blue handset panel flat on both vertical sides of the column.
    let upper_handset = handset(bounds, [0.71, 0.5], 0.32 * size[2], 45.0);
    for on in [On::Left(x_col[0]), On::Right(x_col[1])] {
        let panel = rect([0.22, 0.78], [0.58, 0.83]);
        paint_face(bounds, budget, m, on, &panel, swatch::DARK_BLUE, None);
        paint_face(bounds, budget, m, on, &upper_handset, CALL_PALE, None);
    }
    // Lower projecting handset door housing and angled rain hood, on `front` only.
    let (door_x, face) = if east {
        ([0.74f32, 0.98], On::Right(0.98))
    } else {
        ([0.02, 0.26], On::Left(0.02))
    };
    add_box(
        m,
        budget,
        at(bounds, [door_x[0], 0.22, 0.20]),
        at(bounds, [door_x[1], 0.52, 0.80]),
        CALL_PALE,
    );
    let visor = if east {
        [[0.70f32, 0.56], [1.0, 0.53], [1.0, 0.49], [0.70, 0.51]]
    } else {
        [[0.30, 0.56], [0.0, 0.53], [0.0, 0.49], [0.30, 0.51]]
    };
    if let Some(rain) = Solid::plate(bounds, Axis::Z, &visor, [0.16, 0.84]) {
        m.try_add_solid(budget, rain, SIGN_BRACKET, Look::Flat);
    }
    // Dark door face and inner handset, painted on the front side.
    let recess = rect([0.28, 0.72], [0.26, 0.48]);
    paint_face(bounds, budget, m, face, &recess, CALL_RECESS, None);
    let inside = handset(bounds, [0.37, 0.50], 0.30 * size[2], 90.0);
    paint_face(bounds, budget, m, face, &inside, CALL_PALE, None);
    // Its level blue, pale and orange faces are paint, not water.
    m.ground(GroundKind::Plain, |c| {
        [
            swatch::DARK_BLUE.0,
            CALL_PALE.0,
            GANTRY_POST.0,
            swatch::SIGNAL_ORANGE.0,
        ]
        .contains(&c)
    });
}

/// Builds the notice board into `m`.
fn notice(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, _] = bounds.size();
    for x in [0.125f32, 0.5, 0.875] {
        m.try_add(
            budget,
            post(
                at(bounds, [x, 0.0, 0.5]),
                0.80 * height,
                0.02 * width,
                NOTICE_LEG,
            ),
        );
    }
    add_box(
        m,
        budget,
        at(bounds, [0.0, 0.78, 0.42]),
        at(bounds, [1.0, 1.0, 0.58]),
        NOTICE_FRAME,
    );
    let face = On::Front(0.58);
    let panel = rect([0.0375, 0.9625], [0.81, 0.97]);
    paint_face(bounds, budget, m, face, &panel, NOTICE_PANEL, None);
    for y in [[0.86f32, 0.88], [0.91, 0.93]] {
        let bar = rect([0.125, 0.875], y);
        paint_face(bounds, budget, m, face, &bar, NOTICE_BAR, None);
    }
}

/// The give-way sign's grey post.
const YIELD_POST: Colour = swatch::CHROME;
/// The give-way sign's face.
const YIELD_FACE: Colour = swatch::SIGNAL_ORANGE;

/// Builds the give-way sign into `m`: the post, then the triangle across the box's long side `z`.
fn yield_sign(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        at(bounds, [0.1, 0.0, 0.47]),
        at(bounds, [0.9, 0.75, 0.53]),
        YIELD_POST,
    );
    // The `(y, z)` corners of the triangle, its point down on the post.
    let corners = [[0.73, 0.5], [1.0, 0.0], [1.0, 1.0]];
    if let Some(solid) = Solid::plate(bounds, Axis::X, &corners, [0.0, 1.0]) {
        m.try_add_solid(budget, solid, YIELD_FACE, Look::Flat);
    }
}

/// Adds a tapered footing from `lo` to `hi` in `colour`, insets like the airport sign's foot.
fn add_footing(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    let Ok(foot) = Box3::try_new(at(bounds, lo), at(bounds, hi)) else {
        return;
    };
    m.try_add_solid(
        budget,
        taper_box([0.2, 0.2, 0.15, 0.15], true).fit_box(foot),
        colour,
        Look::Flat,
    );
}

/// [`road_sign`] turned to look `front` (`w` or `e`), or `+z` when absent.
fn turned_road_sign(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    (plate, symbol): (Plate, Pictogram),
    front: Option<Side>,
) {
    let Some(side @ (Side::W | Side::E)) = front else {
        road_sign(bounds, budget, m, plate, symbol);
        return;
    };
    let [width, height, length] = bounds.size();
    let Ok(local) = Box3::try_new([0.0; 3], [length, height, width]) else {
        return;
    };
    let mut sign = Model::new();
    road_sign(local, budget, &mut sign, plate, symbol);
    // A quarter turn about `y`, never a mirror, so faces keep their winding.
    m.push(sign.warp(|p| {
        let (u, v, w) = (p[0] / length, p[1] / height, p[2] / width);
        let (x, z) = if side == Side::E {
            (w, 1.0 - u)
        } else {
            (1.0 - w, u)
        };
        bounds.point_at([x, v, z])
    }));
}

/// Builds the road sign into `m`: the post behind the plate, the octagonal rim, face and back,
/// the bracket, the word bars, and the footing.
///
/// The plate's shares make a regular octagon only in a box about three times as tall as wide, as
/// 0x3D50's is.
fn road_sign(bounds: Box3, budget: &mut Budget, m: &mut Model, plate: Plate, symbol: Pictogram) {
    if plate != Plate::Octagon {
        new_road_sign(bounds, budget, m, plate, symbol);
        return;
    }
    let size = bounds.size();
    m.try_add_solid(
        budget,
        rod(
            at(bounds, [0.5, 0.0, 0.27]),
            at(bounds, [0.5, 0.79, 0.27]),
            0.25 * size[2],
            6,
        ),
        SIGN_METAL,
        Look::Flat,
    );
    // A regular octagon centred on the plate's centre, shrunk by `scale` about it: half width
    // and height, and the corner cut of 0.293 of each.
    let octagon = |scale: f32| -> Vec<[f32; 2]> {
        let (cx, cy) = (0.5f32, 0.835f32);
        let (hw, hh) = (0.5 * scale, 0.165 * scale);
        let (cutx, cuty) = (0.293 * scale, 0.293 * 0.33 * scale);
        vec![
            [cx - hw + cutx, cy - hh],
            [cx + hw - cutx, cy - hh],
            [cx + hw, cy - hh + cuty],
            [cx + hw, cy + hh - cuty],
            [cx + hw - cutx, cy + hh],
            [cx - hw + cutx, cy + hh],
            [cx - hw, cy + hh - cuty],
            [cx - hw, cy - hh + cuty],
        ]
    };
    m.try_add(budget, slab(bounds, &octagon(1.0), [0.55, 1.0], SIGN_WHITE));
    let face = On::Front(1.0);
    paint_face(bounds, budget, m, face, &octagon(0.86), STOP_FACE, None);
    m.try_add(
        budget,
        slab(bounds, &octagon(0.9), [0.47, 0.60], SIGN_METAL),
    );
    add_box(
        m,
        budget,
        at(bounds, [0.36, 0.76, 0.22]),
        at(bounds, [0.64, 0.80, 0.50]),
        SIGN_BRACKET,
    );
    // Four blocks of uneven width, so they read as a word.
    for [x0, x1] in [[0.21f32, 0.34], [0.38, 0.46], [0.50, 0.65], [0.69, 0.79]] {
        let bar = rect([x0, x1], [0.795, 0.875]);
        paint_face(bounds, budget, m, face, &bar, SIGN_WHITE, None);
    }
    add_footing(
        bounds,
        budget,
        m,
        [0.36, 0.0, 0.0],
        [0.64, 0.04, 0.62],
        SIGN_FOOTING,
    );
}

/// A diamond plate outline in plate coordinates.
const DIAMOND_OUTLINE: [[f32; 2]; 4] = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];
/// A cut-corner square plate outline in plate coordinates.
const SQUARE_OUTLINE: [[f32; 2]; 8] = [
    [-0.85, -1.0],
    [0.85, -1.0],
    [1.0, -0.85],
    [1.0, 0.85],
    [0.85, 1.0],
    [-0.85, 1.0],
    [-1.0, 0.85],
    [-1.0, -0.85],
];
/// A round plate outline in plate coordinates, a 16-gon reaching all four sides.
const CIRCLE_OUTLINE: [[f32; 2]; 16] = [
    [1.0, 0.0],
    [0.9239, 0.3827],
    [
        std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
    ],
    [0.3827, 0.9239],
    [0.0, 1.0],
    [-0.3827, 0.9239],
    [
        -std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
    ],
    [-0.9239, 0.3827],
    [-1.0, 0.0],
    [-0.9239, -0.3827],
    [
        -std::f32::consts::FRAC_1_SQRT_2,
        -std::f32::consts::FRAC_1_SQRT_2,
    ],
    [-0.3827, -0.9239],
    [0.0, -1.0],
    [0.3827, -0.9239],
    [
        std::f32::consts::FRAC_1_SQRT_2,
        -std::f32::consts::FRAC_1_SQRT_2,
    ],
    [0.9239, -0.3827],
];
/// A shield plate outline in plate coordinates.
const SHIELD_OUTLINE: [[f32; 2]; 9] = [
    [0.0, -1.0],
    [0.7, -0.6],
    [1.0, 0.1],
    [1.0, 0.8],
    [0.8, 1.0],
    [-0.8, 1.0],
    [-1.0, 0.8],
    [-1.0, 0.1],
    [-0.7, -0.6],
];
/// A dome plate outline in plate coordinates.
const DOME_OUTLINE: [[f32; 2]; 10] = [
    [-0.8, -1.0],
    [0.8, -1.0],
    [1.0, -0.7],
    [1.0, 0.2],
    [0.7, 0.7],
    [0.3, 1.0],
    [-0.3, 1.0],
    [-0.7, 0.7],
    [-1.0, 0.2],
    [-1.0, -0.7],
];
/// A route-marker plate outline in plate coordinates.
const ROUTE_OUTLINE: [[f32; 2]; 7] = [
    [0.0, -1.0],
    [0.8, -0.6],
    [1.0, 0.2],
    [0.8, 1.0],
    [-0.8, 1.0],
    [-1.0, 0.2],
    [-0.8, -0.6],
];

/// How plate coordinates map into box shares: `x` spans the box, `y` spans the plate.
#[derive(Clone, Copy)]
struct PlateMap {
    centre_y: f32,
    half_h: f32,
}

impl PlateMap {
    fn pt(self, [u, v]: [f32; 2]) -> [f32; 2] {
        [0.5 + 0.5 * u, self.centre_y + self.half_h * v]
    }

    fn outline(self, outline: &[[f32; 2]], scale: f32) -> Vec<[f32; 2]> {
        outline
            .iter()
            .map(|&[u, v]| self.pt([u * scale, v * scale]))
            .collect()
    }
}

/// The plate's height as a share of the box width, capped at half the box height.
fn plate_height(plate: Plate, size: [f32; 3]) -> f32 {
    let aspect = match plate {
        Plate::Octagon | Plate::Diamond | Plate::Square | Plate::Circle => 1.0,
        Plate::Shield => 0.9,
        Plate::Dome => 0.85,
        Plate::RouteMarker => 0.65,
    };
    if size[1] > 0.0 {
        (aspect * size[0] / size[1]).min(0.5)
    } else {
        0.5
    }
}

fn plate_outline(plate: Plate) -> &'static [[f32; 2]] {
    match plate {
        Plate::Octagon | Plate::Diamond => &DIAMOND_OUTLINE,
        Plate::Square => &SQUARE_OUTLINE,
        Plate::Circle => &CIRCLE_OUTLINE,
        Plate::Shield => &SHIELD_OUTLINE,
        Plate::Dome => &DOME_OUTLINE,
        Plate::RouteMarker => &ROUTE_OUTLINE,
    }
}

fn rim_face(plate: Plate, symbol: Pictogram) -> (Colour, Colour) {
    match (plate, symbol) {
        (Plate::Diamond, Pictogram::Bus) | (Plate::Shield, _) => (SIGN_WHITE, swatch::DARK_BLUE),
        (Plate::Diamond, _) => (swatch::BLACK, swatch::YELLOW),
        (Plate::Circle, Pictogram::NoEntry) => (swatch::RED, swatch::RED),
        (Plate::Circle, Pictogram::NoUturn) => (SIGN_WHITE, SIGN_WHITE),
        (Plate::Dome, _) => (SIGN_WHITE, swatch::GREEN),
        _ => (swatch::BLACK, SIGN_WHITE),
    }
}

/// Paints one pictogram mark, in plate coordinates, on the plate's front.
fn add_mark(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    outline: &[[f32; 2]],
    map: PlateMap,
    colour: Colour,
) {
    let placed: Vec<[f32; 2]> = outline.iter().map(|&uv| map.pt(uv)).collect();
    paint_face(bounds, budget, m, On::Front(1.0), &placed, colour, None);
}

/// Paints one rectangular pictogram mark, in plate coordinates.
fn add_mark_quad(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    (u, v): ([f32; 2], [f32; 2]),
    map: PlateMap,
    colour: Colour,
) {
    add_mark(bounds, budget, m, &rect(u, v), map, colour);
}

/// A regular 12-gon in plate coordinates, a vertex at the top.
fn disc(centre: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    (0..12)
        .map(|i| {
            let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::FRAC_PI_6;
            let (sin, cos) = a.sin_cos();
            [centre[0] + radius * cos, centre[1] + radius * sin]
        })
        .collect()
}

fn add_wiggle(bounds: Box3, budget: &mut Budget, m: &mut Model, map: PlateMap) {
    // The stem, slant, top bar and head as one outline, so no two pieces share an edge.
    let outline = [
        [-0.25, -0.6],
        [-0.07, -0.6],
        [-0.07, -0.2],
        [0.21, 0.15],
        [0.21, 0.3],
        [0.32, 0.3],
        [0.12, 0.62],
        [-0.08, 0.3],
        [0.03, 0.3],
        [0.03, 0.15],
        [-0.25, -0.2],
    ];
    add_mark(bounds, budget, m, &outline, map, swatch::BLACK);
}

fn add_merge(bounds: Box3, budget: &mut Budget, m: &mut Model, map: PlateMap) {
    let ink = swatch::BLACK;
    add_mark_quad(bounds, budget, m, ([-0.1, 0.1], [-0.6, 0.25]), map, ink);
    add_mark(
        bounds,
        budget,
        m,
        &[[-0.3, 0.25], [0.3, 0.25], [0.0, 0.65]],
        map,
        ink,
    );
    add_mark(
        bounds,
        budget,
        m,
        &[[0.26, -0.55], [0.44, -0.55], [0.1, 0.0], [0.1, -0.27]],
        map,
        ink,
    );
}

fn add_bend_left(bounds: Box3, budget: &mut Budget, m: &mut Model, map: PlateMap) {
    // Stem, arm and head as one outline, so no two pieces share a corner edge.
    let outline = [
        [0.1, -0.6],
        [0.3, -0.6],
        [0.3, 0.35],
        [-0.2, 0.35],
        [-0.2, 0.48],
        [-0.55, 0.25],
        [-0.2, 0.02],
        [-0.2, 0.15],
        [0.1, 0.15],
    ];
    add_mark(bounds, budget, m, &outline, map, swatch::BLACK);
}

fn add_turn_right(bounds: Box3, budget: &mut Budget, m: &mut Model, map: PlateMap) {
    // Stem, arm and head as one outline, so no two pieces share a corner edge.
    let outline = [
        [-0.45, -0.4],
        [-0.22, -0.4],
        [-0.22, 0.2],
        [0.15, 0.2],
        [0.15, 0.05],
        [0.62, 0.315],
        [0.15, 0.58],
        [0.15, 0.43],
        [-0.45, 0.43],
    ];
    add_mark(bounds, budget, m, &outline, map, swatch::BLACK);
    add_mark_quad(
        bounds,
        budget,
        m,
        ([-0.55, 0.55], [-0.72, -0.56]),
        map,
        swatch::BLACK,
    );
}

/// The single white bar across a red plate.
fn add_no_entry(bounds: Box3, budget: &mut Budget, m: &mut Model, map: PlateMap) {
    let bar = ([-0.8, 0.8], [-0.17, 0.17]);
    add_mark_quad(bounds, budget, m, bar, map, SIGN_WHITE);
}

fn add_no_uturn(bounds: Box3, budget: &mut Budget, m: &mut Model, map: PlateMap) {
    add_mark(bounds, budget, m, &disc([0.0, 0.0], 0.72), map, swatch::RED);
    add_mark(bounds, budget, m, &disc([0.0, 0.0], 0.56), map, SIGN_WHITE);
    // The U-turn arrow (both legs, the top bar and the head) as one outline, so no
    // two pieces share a corner edge.
    let arrow = [
        [-0.28, -0.34],
        [-0.12, -0.34],
        [-0.12, 0.16],
        [0.12, 0.16],
        [0.12, -0.04],
        [0.0, -0.04],
        [0.2, -0.36],
        [0.4, -0.04],
        [0.28, -0.04],
        [0.28, 0.32],
        [-0.28, 0.32],
    ];
    add_mark(bounds, budget, m, &arrow, map, swatch::BLACK);
    add_mark(
        bounds,
        budget,
        m,
        &[[-0.52, 0.40], [-0.40, 0.52], [0.52, -0.40], [0.40, -0.52]],
        map,
        swatch::RED,
    );
}

fn add_number(bounds: Box3, budget: &mut Budget, m: &mut Model, plate: Plate, map: PlateMap) {
    if plate == Plate::Shield {
        add_mark(
            bounds,
            budget,
            m,
            &[
                [-0.83, 0.45],
                [0.83, 0.45],
                [0.83, 0.66],
                [0.66, 0.83],
                [-0.66, 0.83],
                [-0.83, 0.66],
            ],
            map,
            swatch::RED,
        );
    }
    let ink = if plate == Plate::RouteMarker {
        swatch::BLACK
    } else {
        SIGN_WHITE
    };
    for u in [[-0.55f32, -0.3], [-0.16, 0.04], [0.18, 0.55]] {
        add_mark_quad(bounds, budget, m, (u, [-0.4, 0.25]), map, ink);
    }
    if plate == Plate::RouteMarker {
        add_mark_quad(bounds, budget, m, ([-0.55, 0.55], [0.42, 0.56]), map, ink);
    }
}

fn add_bus(bounds: Box3, budget: &mut Budget, m: &mut Model, map: PlateMap, h: f32) {
    add_mark(
        bounds,
        budget,
        m,
        &[
            [-0.45, -0.22],
            [0.45, -0.22],
            [0.45, 0.2],
            [0.35, 0.32],
            [-0.45, 0.32],
        ],
        map,
        SIGN_WHITE,
    );
    for u in [[-0.35f32, -0.05], [0.05, 0.35]] {
        add_mark_quad(bounds, budget, m, (u, [0.04, 0.2]), map, swatch::DARK_BLUE);
    }
    for u in [[-0.32f32, -0.14], [0.14, 0.32]] {
        add_mark_quad(bounds, budget, m, (u, [-0.34, -0.22]), map, swatch::BLACK);
    }
    let header_lo = 1.0 - 0.3 * h;
    add_box(
        m,
        budget,
        at(bounds, [0.1, header_lo, 0.55]),
        at(bounds, [0.9, 1.0, 1.0]),
        swatch::DARK_BLUE,
    );
    for x in [[0.2f32, 0.55], [0.62, 0.8]] {
        let bar = rect(x, [header_lo + 0.09 * h, 1.0 - 0.09 * h]);
        paint_face(bounds, budget, m, On::Front(1.0), &bar, SIGN_WHITE, None);
    }
}

fn add_pictogram(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    plate: Plate,
    symbol: Pictogram,
    map: PlateMap,
    h: f32,
) {
    match symbol {
        Pictogram::Wiggle => add_wiggle(bounds, budget, m, map),
        Pictogram::Merge => add_merge(bounds, budget, m, map),
        Pictogram::BendLeft => add_bend_left(bounds, budget, m, map),
        Pictogram::TurnRight => add_turn_right(bounds, budget, m, map),
        Pictogram::NoEntry => add_no_entry(bounds, budget, m, map),
        Pictogram::NoUturn => add_no_uturn(bounds, budget, m, map),
        Pictogram::Number => add_number(bounds, budget, m, plate, map),
        Pictogram::Bus => add_bus(bounds, budget, m, map, h),
        Pictogram::Words => {}
    }
}

/// Builds a non-octagon road sign: post, rim, face, back, bracket, pictogram and footing.
fn new_road_sign(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    plate: Plate,
    symbol: Pictogram,
) {
    let size = bounds.size();
    let h = plate_height(plate, size);
    let bus = symbol == Pictogram::Bus;
    let map = if bus {
        PlateMap {
            centre_y: 1.0 - 0.8 * h,
            half_h: 0.5 * h,
        }
    } else {
        PlateMap {
            centre_y: 1.0 - 0.5 * h,
            half_h: 0.5 * h,
        }
    };
    let mid = if bus { 1.0 - 0.65 * h } else { 1.0 - 0.5 * h };
    let radius = (0.25 * size[2]).min(0.05 * size[0]);
    m.try_add_solid(
        budget,
        rod(
            at(bounds, [0.5, 0.0, 0.27]),
            at(bounds, [0.5, mid + 0.01, 0.27]),
            radius,
            6,
        ),
        SIGN_METAL,
        Look::Flat,
    );
    let outline = plate_outline(plate);
    let (rim, face) = rim_face(plate, symbol);
    m.try_add(
        budget,
        slab(bounds, &map.outline(outline, 1.0), [0.55, 1.0], rim),
    );
    let inner = map.outline(outline, 0.84);
    paint_face(bounds, budget, m, On::Front(1.0), &inner, face, None);
    m.try_add(
        budget,
        slab(bounds, &map.outline(outline, 0.9), [0.47, 0.60], SIGN_METAL),
    );
    let bracket_top = mid + 0.02;
    add_box(
        m,
        budget,
        at(bounds, [0.36, bracket_top - 0.04, 0.22]),
        at(bounds, [0.64, bracket_top, 0.50]),
        SIGN_BRACKET,
    );
    add_pictogram(bounds, budget, m, plate, symbol, map, h);
    add_footing(
        bounds,
        budget,
        m,
        [0.36, 0.0, 0.0],
        [0.64, 0.04, 0.62],
        SIGN_FOOTING,
    );
    m.ground(GroundKind::Plain, |c| {
        c == swatch::DARK_BLUE.0 || c == swatch::GREEN.0
    });
}

/// Adds one striped rail: four slanted pieces across `x`, square-cut at the ends.
fn add_rail(bounds: Box3, budget: &mut Budget, m: &mut Model, y: [f32; 2], z: [f32; 2]) {
    let segments = [[0.0f32, 0.25], [0.25, 0.5], [0.5, 0.75], [0.75, 1.0]];
    for (i, [lo, hi]) in segments.into_iter().enumerate() {
        let top_lo = if i == 0 { 0.0 } else { lo + 0.1 };
        let top_hi = if i == 3 { 1.0 } else { hi + 0.1 };
        let outline = [[lo, y[0]], [hi, y[0]], [top_hi, y[1]], [top_lo, y[1]]];
        let colour = if i % 2 == 0 {
            swatch::SIGNAL_ORANGE
        } else {
            SIGN_WHITE
        };
        // Stagger each piece a hair in `z` so neighbours share no edge exactly.
        let dz = i as f32 * 0.002;
        m.try_add(
            budget,
            slab(bounds, &outline, [z[0] + dz, z[1] + dz], colour),
        );
    }
}

/// Builds the barricade: weighted sled feet, vertical trestle posts, a single broad chevron
/// plank with top and bottom trims, an offset stop octagon and a centred hooded beacon.
fn barricade(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let size = bounds.size();
    // Weighted horizontal sled feet spanning the full depth.
    for x in [[0.03f32, 0.21], [0.79, 0.97]] {
        if let Ok(foot) = Box3::try_new(at(bounds, [x[0], 0.0, 0.0]), at(bounds, [x[1], 0.11, 1.0]))
        {
            m.try_add_solid(
                budget,
                taper_box([0.10, 0.10, 0.08, 0.08], true).fit_box(foot),
                SIGN_BRACKET,
                Look::Flat,
            );
        }
    }
    // Upright vertical trestle posts and a top crossbar holding the centred beacon.
    for x in [[0.08f32, 0.16], [0.84, 0.92]] {
        add_box(
            m,
            budget,
            at(bounds, [x[0], 0.09, 0.43]),
            at(bounds, [x[1], 0.78, 0.57]),
            SIGN_METAL,
        );
    }
    add_box(
        m,
        budget,
        at(bounds, [0.06, 0.71, 0.42]),
        at(bounds, [0.94, 0.78, 0.58]),
        SIGN_BRACKET,
    );
    // One broad chevron plank board with dark top and bottom trims spanning the full width.
    add_rail(bounds, budget, m, [0.22, 0.52], [0.46, 0.54]);
    for y in [[0.18f32, 0.22], [0.52, 0.56]] {
        add_box(
            m,
            budget,
            at(bounds, [0.0, y[0], 0.445]),
            at(bounds, [1.0, y[1], 0.555]),
            SIGN_BRACKET,
        );
    }
    // Offset stop octagon mounted on its own short vertical post on the left side.
    let (cx, cy, hw, hh) = (0.28f32, 0.62f32, 0.20f32, 0.17f32);
    let (cutx, cuty) = (0.293 * hw, 0.293 * hh);
    let octagon = [
        [cx - hw + cutx, cy - hh],
        [cx + hw - cutx, cy - hh],
        [cx + hw, cy - hh + cuty],
        [cx + hw, cy + hh - cuty],
        [cx + hw - cutx, cy + hh],
        [cx - hw + cutx, cy + hh],
        [cx - hw, cy + hh - cuty],
        [cx - hw, cy - hh + cuty],
    ];
    add_box(
        m,
        budget,
        at(bounds, [cx - 0.025, 0.50, 0.52]),
        at(bounds, [cx + 0.025, 0.68, 0.58]),
        SIGN_METAL,
    );
    m.try_add(budget, slab(bounds, &octagon, [0.57, 0.65], STOP_FACE));
    let bar = rect([cx - 0.12, cx + 0.12], [cy - 0.035, cy + 0.035]);
    paint_face(bounds, budget, m, On::Front(0.65), &bar, SIGN_WHITE, None);
    // Centred hooded amber dome beacon on top of the crossbar.
    m.try_add_solid(
        budget,
        rod(
            at(bounds, [0.50, 0.77, 0.50]),
            at(bounds, [0.50, 0.83, 0.50]),
            0.095 * size[0],
            8,
        ),
        SIGN_BRACKET,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        rod(
            at(bounds, [0.50, 0.82, 0.50]),
            at(bounds, [0.50, 0.95, 0.50]),
            0.075 * size[0],
            8,
        ),
        swatch::SIGNAL_ORANGE,
        Look::Emissive(EmissiveMaterial {
            strength: 0.5,
            activation: Activation::Always,
            ..EmissiveMaterial::night(swatch::SIGNAL_ORANGE.0)
        }),
    );
    if let Ok(cap) = Box3::try_new(
        at(bounds, [0.40, 0.94, 0.40]),
        at(bounds, [0.60, 1.0, 0.60]),
    ) {
        m.try_add_solid(
            budget,
            taper_box([0.22, 0.22, 0.22, 0.22], true).fit_box(cap),
            SIGN_BRACKET,
            Look::Flat,
        );
    }
    m.ground(GroundKind::Plain, |c| {
        c == swatch::SIGNAL_ORANGE.0 || c == SIGN_WHITE.0
    });
}

/// Builds the street-name sign into `m`: the post, an L of two point-cornered blades meeting at it
/// with two word bars on both faces of each, collars, a cap and the footing.
fn street_name(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let size = bounds.size();
    m.try_add_solid(
        budget,
        rod(
            at(bounds, [0.14, 0.0, 0.14]),
            at(bounds, [0.14, 0.97, 0.14]),
            0.07 * size[0],
            8,
        ),
        SIGN_METAL,
        Look::Flat,
    );
    // Blade A along +x from the post, blade B toward +z from it, one below the other, each with
    // its far corners cut. Blade A's outline is `(x, y)`, blade B's `(y, z)`.
    let blade_a = [
        [0.14, 0.895],
        [0.96, 0.895],
        [1.0, 0.915],
        [1.0, 0.965],
        [0.96, 0.985],
        [0.14, 0.985],
    ];
    let blade_b = [
        [0.795, 0.14],
        [0.885, 0.14],
        [0.885, 0.96],
        [0.865, 1.0],
        [0.815, 1.0],
        [0.795, 0.96],
    ];
    m.try_add(budget, slab(bounds, &blade_a, [0.115, 0.165], STREET_BLADE));
    if let Some(solid) = Solid::plate(bounds, Axis::X, &blade_b, [0.115, 0.165]) {
        m.try_add_solid(budget, solid, STREET_BLADE, Look::Flat);
    }
    // Two word bars of different lengths on both faces of each blade.
    for on in [On::Front(0.165), On::Back(0.115)] {
        for x in [[0.30f32, 0.60], [0.67, 0.89]] {
            let bar = rect(x, [0.928, 0.952]);
            paint_face(bounds, budget, m, on, &bar, STREET_WHITE, None);
        }
    }
    for on in [On::Right(0.165), On::Left(0.115)] {
        for z in [[0.33f32, 0.51], [0.575, 0.89]] {
            let bar = rect(z, [0.828, 0.852]);
            paint_face(bounds, budget, m, on, &bar, STREET_WHITE, None);
        }
    }
    // A collar at each blade where it meets the post.
    for y in [[0.925f32, 0.955], [0.825, 0.855]] {
        add_box(
            m,
            budget,
            at(bounds, [0.05, y[0], 0.05]),
            at(bounds, [0.23, y[1], 0.23]),
            SIGN_BRACKET,
        );
    }
    if let Ok(cap) = Box3::try_new(
        at(bounds, [0.06, 0.97, 0.06]),
        at(bounds, [0.22, 1.0, 0.22]),
    ) {
        m.try_add_solid(
            budget,
            taper_box([0.45, 0.45, 0.45, 0.45], true).fit_box(cap),
            SIGN_BRACKET,
            Look::Flat,
        );
    }
    add_footing(
        bounds,
        budget,
        m,
        [0.0, 0.0, 0.0],
        [0.28, 0.04, 0.28],
        SIGN_FOOTING,
    );
    m.ground(GroundKind::Plain, |c| c == STREET_BLADE.0);
}

/// A chamfer-cornered rectangle in the `(y, z)` plane: `y` from `y0` to `y1`, `z` from `z0` to
/// `z1`, corners cut by `cham_y` along `y` and `cham_z` along `z`.
fn board_outline(y0: f32, y1: f32, z0: f32, z1: f32, cham_y: f32, cham_z: f32) -> Vec<[f32; 2]> {
    vec![
        [y0, z0 + cham_z],
        [y0, z1 - cham_z],
        [y0 + cham_y, z1],
        [y1 - cham_y, z1],
        [y1, z1 - cham_z],
        [y1, z0 + cham_z],
        [y1 - cham_y, z0],
        [y0 + cham_y, z0],
    ]
}

/// Adds the board's pale rim, its back face in bare metal.
fn add_backed_rim(bounds: Box3, budget: &mut Budget, m: &mut Model, east: bool) {
    let outline = board_outline(0.45, 1.0, 0.0, 1.0, 0.055, 0.04);
    let x = if east { [0.429, 1.0] } else { [0.0, 0.571] };
    let Some(solid) = Solid::plate(bounds, Axis::X, &outline, x) else {
        return;
    };
    let back = if east { -1.0 } else { 1.0 };
    let colours = solid
        .faces
        .iter()
        .map(|&face| {
            if crate::solid::unit(crate::solid::facet(solid.corners(face)))[0] * back > 0.5 {
                SIGN_METAL.0
            } else {
                GANTRY_BORDER.0
            }
        })
        .collect();
    let mut child = Model::new();
    child.add_painted(solid, colours, Look::Flat);
    m.try_add(budget, child);
}

/// Builds the highway board into `m` for `front` east: two legs, the chamfer-cornered rim and
/// metal back, then a green face, pale word bars and an up arrow painted on it, cross bracing
/// between the legs and a footing under each. For west every `x` share is mirrored, and the
/// bars and arrow are mirrored in `z` too, so the bars still start on the viewer's left.
fn highway_board(bounds: Box3, budget: &mut Budget, m: &mut Model, front: Side) {
    let east = front == Side::E;
    let size = bounds.size();
    let fx = |s: f32| if east { s } else { 1.0 - s };
    let fz = |s: f32| if east { s } else { 1.0 - s };
    let mut part = |lo: [f32; 3], hi: [f32; 3], colour: Colour| {
        let (x0, x1) = (fx(lo[0]), fx(hi[0]));
        add_box(
            m,
            budget,
            at(bounds, [x0.min(x1), lo[1], lo[2]]),
            at(bounds, [x0.max(x1), hi[1], hi[2]]),
            colour,
        );
    };
    for z in [[0.14f32, 0.18], [0.82, 0.86]] {
        part([0.071, 0.0, z[0]], [0.643, 0.62, z[1]], SIGN_METAL);
    }
    add_backed_rim(bounds, budget, m, east);
    let on = if east { On::Right(1.0) } else { On::Left(0.0) };
    // Marks take `(z, y)` shares.
    let face: Vec<[f32; 2]> = board_outline(0.48, 0.97, 0.012, 0.988, 0.049, 0.039)
        .iter()
        .map(|&[y, z]| [z, y])
        .collect();
    paint_face(bounds, budget, m, on, &face, AIRPORT_GREEN, None);
    // Word bars start at the viewer's left, which is `+z` for east; `fz` mirrors them for west.
    for (y, z) in [(0.80f32, [0.38f32, 0.90]), (0.68, [0.52, 0.90])] {
        let (z0, z1) = (fz(z[0]), fz(z[1]));
        let bar = rect([z0.min(z1), z0.max(z1)], [y, y + 0.06]);
        paint_face(bounds, budget, m, on, &bar, GANTRY_BORDER, None);
    }
    // The up arrow on the viewer's right, undistorted: its `z` half-width comes from metres.
    if size[2] > 0.0 {
        let centre_z = fz(0.19);
        let reach = 0.15 * size[1];
        let outline: Vec<[f32; 2]> = UP_ARROW
            .iter()
            .map(|&[dx, dy]| [centre_z + dx * reach / size[2], 0.73 + dy * reach / size[1]])
            .collect();
        paint_face(bounds, budget, m, on, &outline, GANTRY_BORDER, None);
    }
    for (a, b) in [
        ([0.16f32, 0.08], [0.84, 0.42]),
        ([0.84, 0.08], [0.16, 0.42]),
    ] {
        m.try_add_solid(
            budget,
            rod(
                at(bounds, [fx(0.357), a[1], a[0]]),
                at(bounds, [fx(0.357), b[1], b[0]]),
                (0.008 * size[2]).min(0.15 * size[0]),
                4,
            ),
            GANTRY_POST,
            Look::Flat,
        );
    }
    for zc in [0.16f32, 0.84] {
        let (x0, x1) = (fx(0.0), fx(0.714));
        if let Ok(foot) = Box3::try_new(
            at(bounds, [x0.min(x1), 0.0, zc - 0.07]),
            at(bounds, [x0.max(x1), 0.05, zc + 0.07]),
        ) {
            m.try_add_solid(
                budget,
                taper_box([0.2, 0.2, 0.2, 0.2], true).fit_box(foot),
                SIGN_FOOTING,
                Look::Flat,
            );
        }
    }
    m.ground(GroundKind::Plain, |c| c == AIRPORT_GREEN.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        CheckOpts, RowSite, check_recipe, check_rows, corners_in, recipe_case, row_mesh, toml_row,
    };
    use stunt_core::world::OpenModelMesh;

    const SCOREBOARD_ROW: &str = r#"{ kind = "scoreboard", features = ["pennants"] }"#;
    const NOTICE_ROW: &str = r#"{ kind = "notice" }"#;
    const SCOREBOARD_PLAIN_ROW: &str = r#"{ kind = "scoreboard" }"#;
    const GANTRY_ROW: &str = r#"{ kind = "gantry" }"#;
    const FERRY_ROW: &str = r#"{ kind = "ferry" }"#;
    const YIELD_ROW: &str = r#"{ kind = "yield_sign" }"#;
    const ROAD_ROW: &str = r#"{ kind = "road_sign", plate = "octagon", symbol = "words" }"#;
    const ROAD_E_ROW: &str =
        r#"{ kind = "road_sign", plate = "dome", symbol = "number", front = "e" }"#;
    const ROAD_W_ROW: &str =
        r#"{ kind = "road_sign", plate = "dome", symbol = "number", front = "w" }"#;
    const STREET_ROW: &str = r#"{ kind = "street_name" }"#;
    const HIGHWAY_E_ROW: &str = r#"{ kind = "highway_board", front = "e" }"#;
    const HIGHWAY_W_ROW: &str = r#"{ kind = "highway_board", front = "w" }"#;

    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    #[test]
    fn a_turned_road_sign_shows_its_face_on_the_side_it_looks() {
        let size = [0.07, 0.92, 0.28];
        for (row, side) in [(ROAD_E_ROW, 1.0), (ROAD_W_ROW, -1.0)] {
            let mesh = row_mesh::<Signboard>(row, size, 0, 340);
            let face = corners_in(&mesh, swatch::GREEN);
            assert!(!face.is_empty(), "{row}");
            // The far side of the box from its post.
            assert!(face.iter().all(|p| side * p[0] > 0.0), "{row}: {face:?}");
        }
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            recipe_case("scoreboard-pennants", SCOREBOARD_ROW),
            recipe_case("notice", NOTICE_ROW),
            recipe_case("gantry", GANTRY_ROW),
            recipe_case("airport-sign", r#"{ kind = "airport_sign" }"#),
            recipe_case("ferry", FERRY_ROW),
            recipe_case("yield-sign", YIELD_ROW),
            recipe_case(
                "highway-board",
                r#"{ kind = "highway_board", front = "e" }"#,
            ),
            recipe_case(
                "highway-board",
                r#"{ kind = "highway_board", front = "w" }"#,
            ),
        ];
        check_recipe::<Signboard>(
            &cases,
            &[
                (56, 0),
                (56, 0),
                (24, 8),
                (65, 0),
                (14, 1),
                (28, 0),
                (28, 0),
                (30, 1),
                (12, 8),
                (12, 8),
                (38, 0),
                (30, 0),
                (22, 0),
                (29, 0),
                (33, 0),
                (150, 0),
                (73, 0),
                (47, 0),
                (130, 0),
                (24, 0),
                (29, 0),
                (56, 0),
                (32, 0),
                (11, 0),
                (38, 0),
            ],
            CheckOpts {
                fit: Signboard::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// The kinds that draw at true size, each in its own rows' boxes at their budgets.
    #[test]
    fn true_size_rows_fill_their_boxes_with_closed_outward_solids() {
        let cases: [(_, &[RowSite]); 18] = [
            (
                recipe_case("street-name", STREET_ROW),
                &[([0.52, 1.30, 0.52], (30, 0))],
            ),
            (
                recipe_case("call-box", r#"{ kind = "call_box", front = "w" }"#),
                &[([0.06, 0.98, 0.20], (28, 12))],
            ),
            (
                recipe_case("call-box-east", r#"{ kind = "call_box", front = "e" }"#),
                &[([0.06, 0.98, 0.20], (28, 12))],
            ),
            (
                recipe_case("barricade", r#"{ kind = "barricade" }"#),
                &[([0.36, 0.32, 0.36], (38, 0))],
            ),
            (
                recipe_case("octagon", ROAD_ROW),
                &[([0.40, 1.22, 0.08], (38, 0))],
            ),
            (
                recipe_case("route-east", ROAD_E_ROW),
                &[([0.07, 0.92, 0.28], (34, 12))],
            ),
            (
                recipe_case("route-west", ROAD_W_ROW),
                &[([0.07, 0.92, 0.28], (34, 12))],
            ),
            (
                recipe_case(
                    "bus",
                    r#"{ kind = "road_sign", plate = "diamond", symbol = "bus" }"#,
                ),
                &[([0.46, 1.57, 0.10], (22, 0))],
            ),
            (
                recipe_case(
                    "wiggle-small",
                    r#"{ kind = "road_sign", plate = "diamond", symbol = "wiggle" }"#,
                ),
                &[([0.22, 0.58, 0.03], (29, 0))],
            ),
            (
                recipe_case(
                    "wiggle",
                    r#"{ kind = "road_sign", plate = "diamond", symbol = "wiggle" }"#,
                ),
                &[([0.36, 1.10, 0.10], (33, 0))],
            ),
            (
                recipe_case(
                    "no-entry",
                    r#"{ kind = "road_sign", plate = "circle", symbol = "no_entry" }"#,
                ),
                &[([0.30, 0.80, 0.04], (150, 0))],
            ),
            (
                recipe_case(
                    "shield",
                    r#"{ kind = "road_sign", plate = "shield", symbol = "number" }"#,
                ),
                &[([0.54, 1.22, 0.09], (73, 0))],
            ),
            (
                recipe_case(
                    "dome",
                    r#"{ kind = "road_sign", plate = "dome", symbol = "number" }"#,
                ),
                &[([0.36, 1.22, 0.09], (47, 0))],
            ),
            (
                recipe_case(
                    "route-marker",
                    r#"{ kind = "road_sign", plate = "route_marker", symbol = "number" }"#,
                ),
                &[([0.48, 1.22, 0.09], (130, 0))],
            ),
            (
                recipe_case(
                    "merge",
                    r#"{ kind = "road_sign", plate = "diamond", symbol = "merge" }"#,
                ),
                &[([0.42, 1.14, 0.06], (29, 0))],
            ),
            (
                recipe_case(
                    "no-uturn",
                    r#"{ kind = "road_sign", plate = "circle", symbol = "no_uturn" }"#,
                ),
                &[([0.46, 1.24, 0.08], (56, 0))],
            ),
            (
                recipe_case(
                    "turn-right",
                    r#"{ kind = "road_sign", plate = "square", symbol = "turn_right" }"#,
                ),
                &[([0.22, 0.58, 0.03], (32, 0))],
            ),
            (
                recipe_case(
                    "bend-left",
                    r#"{ kind = "road_sign", plate = "diamond", symbol = "bend_left" }"#,
                ),
                &[([0.36, 1.10, 0.10], (11, 0))],
            ),
        ];
        check_rows::<Signboard>(
            &cases,
            CheckOpts {
                fit: Signboard::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn a_feature_its_kind_does_not_draw_is_rejected() {
        for bad in [
            r#"{ kind = "notice", features = ["pennants"] }"#,
            r#"{ kind = "notice", features = ["lit"] }"#,
            r#"{ kind = "ferry", features = ["lit"] }"#,
            "{}",
            r#"{ kind = "notice", rise = 1.0 }"#,
        ] {
            let err = check_row(Signboard::NAME, toml_row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Signboard::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn the_give_way_sign_points_down() {
        let size = [0.06, 4.0, 1.0];
        let mesh =
            build_row(Signboard::NAME, toml_row(YIELD_ROW), &site(size, 300)).expect("sign builds");
        let corners = corners_in(&mesh, YIELD_FACE);
        let low = corners.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let high = corners
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let widest = |y: f32| {
            corners
                .iter()
                .filter(|p| (p[1] - y).abs() < 1e-3)
                .map(|p| p[2].abs())
                .fold(0.0, f32::max)
        };
        assert!(widest(low) < 0.01 * size[2], "a point at the bottom");
        assert!(widest(high) > 0.45 * size[2], "a flat edge at the top");
    }

    #[test]
    fn the_board_stands_on_its_legs() {
        for (label, text, size, colour, floor) in [
            (
                "scoreboard",
                SCOREBOARD_ROW,
                [8.3f32, 18.3, 1.46],
                [0x44, 0x60, 0x50],
                0.6f32,
            ),
            (
                "notice",
                NOTICE_ROW,
                [7.8f32, 19.5, 2.9],
                [0x84, 0x30, 0x38],
                0.75f32,
            ),
        ] {
            let mesh = build_row(Signboard::NAME, toml_row(text), &site(size, 3000))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            let corners = corners_in(&mesh, Colour(colour));
            assert!(!corners.is_empty(), "{label}: board corners");
            let lowest = corners.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
            assert!(
                lowest >= floor * size[1],
                "{label}: board corner at {lowest} below {}",
                floor * size[1]
            );
        }
    }

    /// The gantry's board hangs between its posts, under the beam and clear of the road.
    #[test]
    fn the_gantry_board_hangs_between_its_posts() {
        let size = [10.66, 4.69, 2.14];
        let mesh = build_row(Signboard::NAME, toml_row(GANTRY_ROW), &site(size, 240))
            .expect("gantry builds");
        let board = corners_in(&mesh, GANTRY_GREEN);
        assert!(!board.is_empty(), "board corners");
        let posts = corners_in(&mesh, GANTRY_FOOTING);
        assert!(
            posts.iter().any(|p| p[0] < -0.4 * size[0])
                && posts.iter().any(|p| p[0] > 0.4 * size[0]),
            "a footing at each end"
        );
        for p in &board {
            assert!(p[0].abs() < 0.3 * size[0], "board between the posts: {p:?}");
            assert!(
                p[1] > 0.55 * size[1] && p[1] < 0.9 * size[1],
                "board height: {p:?}"
            );
        }
    }

    /// Seen from behind, the airport sign shows its green board, border and steel and no mark.
    #[test]
    fn the_airport_sign_back_is_plain() {
        let size = [3.3, 2.2, 0.27];
        let mesh = build_row(
            Signboard::NAME,
            toml_row(r#"{ kind = "airport_sign" }"#),
            &site(size, 650),
        )
        .expect("airport sign builds");
        // The border's own corners lie on the box's sides; every other pale corner is a mark's.
        let pale = corners_in(&mesh, GANTRY_BORDER);
        let marks: Vec<_> = pale
            .iter()
            .filter(|p| p[0].abs() < 0.49 * size[0])
            .collect();
        assert!(
            marks.iter().any(|p| p[0] < 0.0),
            "the aeroplane is on the left"
        );
        assert!(
            marks.iter().any(|p| p[0] > 0.0),
            "the arrow is on the right"
        );
        assert!(marks.iter().all(|p| p[2] > 0.0), "pale marks in front only");
        let steel = corners_in(&mesh, GANTRY_POST);
        assert!(
            steel.iter().any(|p| p[2] < 0.0 && p[1] > 0.8 * size[1]),
            "posts and stiffeners stand behind the board"
        );
    }

    #[test]
    fn the_pennants_stand_above_the_board() {
        let size = [8.3, 18.3, 1.46];
        let with = build_row(Signboard::NAME, toml_row(SCOREBOARD_ROW), &site(size, 3000))
            .expect("scoreboard with pennants builds");
        let red = corners_in(&with, Colour([0xd0, 0x30, 0x30]));
        assert!(!red.is_empty(), "red pennant corners");
        assert!(
            red.iter().any(|p| p[1] > 0.86 * size[1]),
            "red pennant above 0.86 of the box height: {red:?}"
        );
        let without = build_row(
            Signboard::NAME,
            toml_row(SCOREBOARD_PLAIN_ROW),
            &site(size, 3000),
        )
        .expect("plain scoreboard builds");
        assert!(
            corners_in(&without, Colour([0xd0, 0x30, 0x30])).is_empty(),
            "a scoreboard without pennants has no pennant geometry"
        );
    }

    /// The ferry pictogram stands proud of the face on `-z` only, and its level blue faces are
    /// painted ground, not water.
    #[test]
    fn the_ferry_is_on_the_back_face_and_is_not_water() {
        let size = [0.46, 0.80, 0.04];
        let mesh =
            build_row(Signboard::NAME, toml_row(FERRY_ROW), &site(size, 200)).expect("ferry");
        let cabin = corners_in(&mesh, FERRY_CABIN);
        assert!(!cabin.is_empty(), "cabin corners");
        assert!(cabin.iter().all(|p| p[2] < 0.0), "cabin on -z");
        let funnel = corners_in(&mesh, FERRY_FUNNEL);
        assert!(funnel.iter().all(|p| p[2] < 0.0), "funnel on -z");
        assert!(!funnel.is_empty(), "the funnel fits the row's budget");
        let car = corners_in(&mesh, FERRY_CAR);
        assert!(!car.is_empty(), "the car fits the row's budget");
        assert!(car.iter().all(|p| p[2] < 0.0), "car on -z");
        let footing = corners_in(&mesh, FERRY_FOOTING);
        assert!(!footing.is_empty(), "the footing fits the row's budget");
        for (index, colours) in mesh.corner_colours.iter().enumerate() {
            if colours[0] == FERRY_BACK.0 || colours[0] == FERRY_WAVE.0 {
                let slot = usize::from(mesh.material_slot(index));
                let ground = mesh.materials.slots().nth(slot).map(|m| m.ground);
                let level = crate::solid::unit(crate::solid::facet(mesh.triangles[index].0))[1];
                assert!(
                    level.abs() <= crate::model::UPRIGHT_COS || ground == Some(GroundKind::Plain),
                    "triangle {index} would draw as water"
                );
            }
        }
    }

    #[test]
    fn the_call_box_faces_the_side_its_row_names() {
        let size = [0.06f32, 0.98, 0.20];
        let build = |front| {
            build_row(
                Signboard::NAME,
                toml_row(&format!(r#"{{ kind = "call_box", front = "{front}" }}"#)),
                &site(size, 280),
            )
            .expect("call box builds")
        };
        let west = build("w");
        let east = build("e");
        // The housing is the pale work below the board; the board's pale rim sits above it.
        let housing = |mesh: &OpenModelMesh| -> Vec<[f32; 3]> {
            corners_in(mesh, CALL_PALE)
                .into_iter()
                .filter(|p| p[1] < 0.62 * size[1])
                .collect()
        };
        let (hw, he) = (housing(&west), housing(&east));
        assert!(!hw.is_empty() && !he.is_empty(), "housing corners");
        assert!(
            hw.iter().all(|p| p[0] < 0.2 * size[0]),
            "west housing on -x: {hw:?}"
        );
        assert!(
            hw.iter().any(|p| p[0] < -0.3 * size[0]),
            "west housing reaches -x: {hw:?}"
        );
        assert!(
            he.iter().all(|p| p[0] > -0.2 * size[0]),
            "east housing on +x: {he:?}"
        );
        assert!(
            he.iter().any(|p| p[0] > 0.3 * size[0]),
            "east housing reaches +x: {he:?}"
        );
        assert_eq!(
            west.triangles.len(),
            east.triangles.len(),
            "mirror twins in x"
        );
        for mesh in [&west, &east] {
            let pale = corners_in(mesh, CALL_PALE)
                .into_iter()
                .filter(|p| p[1] > 0.71 * size[1] && p[1] < 0.92 * size[1])
                .collect::<Vec<_>>();
            assert!(
                pale.iter().any(|p| p[0] < -0.325 * size[0]),
                "handset on the -x board face"
            );
            assert!(
                pale.iter().any(|p| p[0] > 0.325 * size[0]),
                "handset on the +x board face"
            );
        }
        let err = check_row(
            Signboard::NAME,
            toml_row(r#"{ kind = "ferry", front = "w" }"#),
        )
        .expect_err("front on a ferry");
        assert!(err.to_string().contains(Signboard::NAME), "{err}");
    }

    /// `lit` makes the board and its figures, and nothing else, glow at night, and changes no
    /// colour or corner.
    #[test]
    fn a_lit_scoreboard_glows_only_on_its_board_and_figures() {
        let size = [8.3, 18.3, 1.46];
        let build =
            |text| build_row(Signboard::NAME, toml_row(text), &site(size, 3000)).expect(text);
        let plain = build(SCOREBOARD_ROW);
        let lit = build(r#"{ kind = "scoreboard", features = ["pennants", "lit"] }"#);
        assert_eq!(lit.triangles, plain.triangles);
        assert_eq!(lit.corner_colours, plain.corner_colours);
        assert!(plain.materials.is_empty());
        let mut glowing = [0, 0];
        for (index, colours) in lit.corner_colours.iter().enumerate() {
            let want = match colours[0] {
                [0x44, 0x60, 0x50] => {
                    glowing[0] += 1;
                    EmissiveMaterial::night(SCORE_GLOW)
                }
                [0xf0, 0xf0, 0xf0] => {
                    glowing[1] += 1;
                    EmissiveMaterial::night(FIGURE_GLOW)
                }
                _ => EmissiveMaterial::default(),
            };
            let slot = usize::from(lit.material_slot(index));
            assert_eq!(lit.materials.slots().nth(slot), Some(&want), "{index}");
        }
        assert_eq!(
            glowing,
            [12, 9 * 2],
            "a board's six sides and nine painted figures"
        );
    }

    #[test]
    fn the_new_params_are_rejected_on_the_wrong_kind() {
        for bad in [
            r#"{ kind = "notice", plate = "octagon" }"#,
            r#"{ kind = "street_name", plate = "octagon" }"#,
            r#"{ kind = "highway_board", front = "e", plate = "octagon" }"#,
            r#"{ kind = "notice", symbol = "words" }"#,
            r#"{ kind = "street_name", symbol = "words" }"#,
            r#"{ kind = "road_sign", symbol = "words" }"#,
            r#"{ kind = "road_sign", plate = "octagon" }"#,
            r#"{ kind = "road_sign", plate = "octagon", symbol = "words", front = "n" }"#,
            r#"{ kind = "street_name", front = "w" }"#,
            r#"{ kind = "highway_board", front = "n" }"#,
            r#"{ kind = "highway_board" }"#,
            r#"{ kind = "road_sign", plate = "diamond", symbol = "number" }"#,
            r#"{ kind = "road_sign", plate = "square", symbol = "words" }"#,
            r#"{ kind = "road_sign", plate = "octagon", symbol = "number" }"#,
            r#"{ kind = "road_sign", plate = "shield", symbol = "words" }"#,
            r#"{ kind = "road_sign", plate = "dome", symbol = "wiggle" }"#,
            r#"{ kind = "road_sign", plate = "route_marker", symbol = "bus" }"#,
            r#"{ kind = "barricade", plate = "diamond" }"#,
            r#"{ kind = "barricade", symbol = "bus" }"#,
            r#"{ kind = "barricade", front = "e" }"#,
        ] {
            let err = check_row(Signboard::NAME, toml_row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Signboard::NAME), "{bad}: {err}");
        }
    }

    /// Each new kind draws every piece at its own budget, not only at a huge one.
    #[test]
    fn the_new_kinds_fit_their_own_budgets() {
        for (label, row, size, own) in [
            (
                "highway_board",
                HIGHWAY_E_ROW,
                [0.1f32, 3.0, 4.0],
                budget(12, 8),
            ),
            (
                "road_sign_east",
                ROAD_E_ROW,
                [0.07f32, 0.92, 0.28],
                budget(34, 12),
            ),
            (
                "road_sign_west",
                ROAD_W_ROW,
                [0.07f32, 0.92, 0.28],
                budget(34, 12),
            ),
            ("road_sign", ROAD_ROW, [1.2, 1.0, 0.25], budget(38, 0)),
            ("street_name", STREET_ROW, [3.0, 3.0, 3.0], budget(30, 0)),
            (
                "road_sign_bus",
                r#"{ kind = "road_sign", plate = "diamond", symbol = "bus" }"#,
                [0.46f32, 1.57, 0.1],
                budget(22, 0),
            ),
            (
                "road_sign_wiggle",
                r#"{ kind = "road_sign", plate = "diamond", symbol = "wiggle" }"#,
                [0.22f32, 0.58, 0.1],
                budget(29, 0),
            ),
            (
                "road_sign_merge",
                r#"{ kind = "road_sign", plate = "diamond", symbol = "merge" }"#,
                [0.22f32, 0.58, 0.1],
                budget(29, 0),
            ),
            (
                "road_sign_bend_left",
                r#"{ kind = "road_sign", plate = "diamond", symbol = "bend_left" }"#,
                [0.22f32, 0.58, 0.1],
                budget(11, 0),
            ),
            (
                "road_sign_turn_right",
                r#"{ kind = "road_sign", plate = "square", symbol = "turn_right" }"#,
                [0.30f32, 0.80, 0.1],
                budget(32, 0),
            ),
            (
                "road_sign_no_entry",
                r#"{ kind = "road_sign", plate = "circle", symbol = "no_entry" }"#,
                [0.30f32, 0.80, 0.1],
                budget(150, 0),
            ),
            (
                "road_sign_no_uturn",
                r#"{ kind = "road_sign", plate = "circle", symbol = "no_uturn" }"#,
                [0.30f32, 0.80, 0.1],
                budget(56, 0),
            ),
            (
                "road_sign_shield_number",
                r#"{ kind = "road_sign", plate = "shield", symbol = "number" }"#,
                [0.54f32, 1.22, 0.09],
                budget(68, 0),
            ),
            (
                "road_sign_dome_number",
                r#"{ kind = "road_sign", plate = "dome", symbol = "number" }"#,
                [0.54f32, 1.22, 0.09],
                budget(24, 0),
            ),
            (
                "road_sign_route_number",
                r#"{ kind = "road_sign", plate = "route_marker", symbol = "number" }"#,
                [0.40f32, 1.0, 0.09],
                budget(50, 0),
            ),
            (
                "barricade",
                r#"{ kind = "barricade" }"#,
                [0.36f32, 0.32, 0.36],
                budget(38, 0),
            ),
        ] {
            let huge = build_row(Signboard::NAME, toml_row(row), &site(size, 100_000))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            let at_own = build_row(Signboard::NAME, toml_row(row), &site(size, own))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            assert!(!huge.triangles.is_empty(), "{label}: empty");
            assert_eq!(
                at_own.triangles.len(),
                huge.triangles.len(),
                "{label}: a piece dropped at its own budget {own}"
            );
        }
    }

    #[test]
    fn the_road_sign_face_is_on_the_front_of_the_post_only() {
        let size = [1.2f32, 1.0, 0.25];
        let mesh = build_row(
            Signboard::NAME,
            toml_row(ROAD_ROW),
            &site(size, budget(38, 0)),
        )
        .expect("road sign builds");
        // Just past the post's centreline, which is at 0.27 of the depth.
        let post_z = -0.2 * size[2];
        let face = corners_in(&mesh, STOP_FACE);
        assert!(!face.is_empty(), "stop face corners");
        assert!(
            face.iter().all(|p| p[2] > post_z),
            "face only on +z of the post: {face:?}"
        );
        let white = corners_in(&mesh, SIGN_WHITE);
        assert!(!white.is_empty(), "rim and bar corners");
        assert!(
            white.iter().all(|p| p[2] > post_z),
            "no white bars on the back: {white:?}"
        );
    }

    /// The slash is painted after the arrow it crosses, so it lies over it.
    #[test]
    fn the_no_uturn_slash_lies_over_the_arrow() {
        let mesh = build_row(
            Signboard::NAME,
            toml_row(r#"{ kind = "road_sign", plate = "circle", symbol = "no_uturn" }"#),
            &site([0.30f32, 0.80, 0.1], budget(56, 0)),
        )
        .expect("no U-turn sign builds");
        let last = |colour: Colour| {
            mesh.corner_colours
                .iter()
                .rposition(|c| c[0] == colour.0)
                .expect("that colour is drawn")
        };
        assert!(last(swatch::RED) > last(swatch::BLACK));
    }

    /// A pictogram is paint: the sign draws it as decals, not as solids.
    #[test]
    fn a_road_signs_pictogram_is_decals_on_the_plate() {
        let size = [0.54f32, 1.22, 0.09];
        let row = r#"{ kind = "road_sign", plate = "shield", symbol = "number" }"#;
        let mesh = row_mesh::<Signboard>(row, size, 0, budget(73, 0));
        let faces = mesh.triangles.len() - mesh.decals;
        assert!(mesh.decals > 0);
        for colour in [swatch::RED, swatch::DARK_BLUE] {
            let all = mesh.corner_colours.iter().enumerate();
            for (index, _) in all.filter(|(_, c)| c[0] == colour.0) {
                assert!(index >= faces, "{colour:?} is a raised face");
            }
        }
    }

    #[test]
    fn the_street_name_blades_form_an_l_at_the_post() {
        let size = [3.0f32, 3.0, 3.0];
        let mesh = build_row(
            Signboard::NAME,
            toml_row(STREET_ROW),
            &site(size, budget(30, 0)),
        )
        .expect("street name builds");
        let post = corners_in(&mesh, SIGN_METAL);
        assert!(!post.is_empty(), "post corners");
        let centre = |axis: usize| {
            let lo = post.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
            let hi = post
                .iter()
                .map(|p| p[axis])
                .fold(f32::NEG_INFINITY, f32::max);
            f32::midpoint(lo, hi)
        };
        let (post_x, post_z) = (centre(0), centre(2));
        let blue = corners_in(&mesh, STREET_BLADE);
        assert!(!blue.is_empty(), "blade corners");
        let hi_x = blue.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
        let hi_z = blue.iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
        assert!(
            (hi_x - size[0] / 2.0).abs() < 1e-3 * size[0],
            "a blade reaches the +x end: {hi_x}"
        );
        assert!(
            (hi_z - size[2] / 2.0).abs() < 1e-3 * size[2],
            "a blade reaches the +z end: {hi_z}"
        );
        // Blade B is centred on the post, so its near edge sits a little past the centreline;
        // nothing blue reaches far past it, where the other two arms would be.
        assert!(
            blue.iter().all(|p| p[0] >= post_x - 0.06 * size[0]),
            "no blue toward -x of the post: post_x {post_x}, blue {blue:?}"
        );
        assert!(
            blue.iter().all(|p| p[2] >= post_z - 0.06 * size[2]),
            "no blue toward -z of the post: post_z {post_z}, blue {blue:?}"
        );
    }

    #[test]
    fn the_highway_braces_stay_within_the_legs() {
        let size = [0.1f32, 3.0, 4.0];
        let mesh = build_row(
            Signboard::NAME,
            toml_row(HIGHWAY_E_ROW),
            &site(size, budget(12, 8)),
        )
        .expect("highway board builds");
        let reach = |colour| {
            let corners = corners_in(&mesh, colour);
            assert!(!corners.is_empty(), "{colour:?} corners");
            let lo = corners.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
            let hi = corners
                .iter()
                .map(|p| p[0])
                .fold(f32::NEG_INFINITY, f32::max);
            (lo, hi)
        };
        let ((brace_lo, brace_hi), (leg_lo, leg_hi)) = (reach(GANTRY_POST), reach(SIGN_METAL));
        assert!(
            brace_lo > leg_lo && brace_hi < leg_hi,
            "braces {brace_lo}..{brace_hi} outside legs {leg_lo}..{leg_hi}"
        );
    }

    #[test]
    fn the_highway_board_faces_the_side_its_row_names() {
        let size = [0.3f32, 2.0, 4.0];
        let build = |row: &str| {
            build_row(Signboard::NAME, toml_row(row), &site(size, budget(12, 8)))
                .expect("highway board builds")
        };
        let (east, west) = (build(HIGHWAY_E_ROW), build(HIGHWAY_W_ROW));
        assert_eq!(east.triangles.len(), west.triangles.len(), "mirror twins");
        let mid_x = |mesh: &OpenModelMesh| {
            let face = corners_in(mesh, AIRPORT_GREEN);
            assert!(!face.is_empty(), "green face corners");
            let lo = face.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
            let hi = face.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
            (lo, hi)
        };
        let (e_lo, e_hi) = mid_x(&east);
        let (w_lo, w_hi) = mid_x(&west);
        assert!(e_lo > 0.0, "east face on +x: {e_lo}..{e_hi}");
        assert!(w_hi < 0.0, "west face on -x: {w_lo}..{w_hi}");
        assert!(
            (e_lo + e_hi + w_lo + w_hi).abs() < 1e-3 * size[0],
            "x mirror images: e {e_lo}..{e_hi}, w {w_lo}..{w_hi}"
        );
    }
}
