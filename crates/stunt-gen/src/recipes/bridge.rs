//! Bridge structures (#2331): decks, ramps, trestle bents, piers, abutments and portals.
//!
//! Each kind builds in the final box orientation, `x` across the width, `y` up the height and `z`
//! along the length: the truss deck runs along `z` with two Warren truss panels either side of the
//! slab, the pillar pair stands two separate posts on footings at the `z` ends, and the rope
//! footbridge hangs separate boards on a sagging curve between four corner posts with two hand
//! ropes. The remaining kinds are flat road and plank decks, sloping ramp decks, a peaked plank
//! ramp, an approach ramp on a two-leg bent, a braced span, a trestle bent, a notched pier wall,
//! a pier block, a stepped abutment with an arch opening, an arched pier portal, a humped
//! footbridge and an arched two-leg trestle bent. The newer kinds add post, pier and trestle
//! ramps, a bowstring deck and a cable span. The towers and the viaduct are in `bridge_towers`.
//! A row names its kind, and a tower kind also names its features.

use serde::Deserialize;

use super::{bridge_arched, bridge_towers};
use crate::parts::cable::{cable, sag_curve};
use crate::parts::curved_band::curved_band;
use crate::parts::planks::{BOARD_TRIS, planks};
use crate::parts::post::{post, post_row};
use crate::parts::railing::{Railing, railing};
use crate::parts::ramp::ramp;
use crate::parts::truss::{Pattern, truss};
use crate::prelude::*;
use crate::solid::taper_box;

/// The bridge recipe.
#[derive(Clone, Copy, Debug)]
pub struct Bridge;

/// Which bridge structure a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A road deck along `z` between two Warren lattice truss side panels.
    TrussDeck,
    /// A light-grey pair of end posts, each standing on a wider footing block.
    PillarPair,
    /// A brown plank footbridge sagging between four corner posts with two hand ropes.
    RopeFootbridge,
    /// A flat grey road deck with a light centre stripe and thin edge rails.
    RoadDeck,
    /// A flat brown wooden deck of boards running the full length.
    PlankDeck,
    /// A thin grey ramp deck sloping up along `z` with a light centre strip.
    RampDeck,
    /// A thin brown plank ramp rising to a mid-length peak and falling again.
    PeakedRamp,
    /// A sloping road deck running up to a two-leg bent with a cap beam at the high end.
    Approach,
    /// A deck on two legs with four olive knee braces splaying out to the deck underside.
    BracedSpan,
    /// A two-leg trestle bent under a wide cap.
    TrestleBent,
    /// A pink-brown wall panel with raised end blocks, a notched top and pilaster strips.
    PierWall,
    /// A pink-brown block pillar with a darker cap course and a grey top slab.
    PierBlock,
    /// A pinkish stepped abutment with two side piers and an arch opening.
    Abutment,
    /// A pinkish arched pier portal: two legs, an arch band and a cap.
    Portal,
    /// A humped footbridge: one curved deck band grounded at both approaches.
    Footbridge,
    /// A two-leg trestle bent: a narrower arch band under a cap, legs, feet and end blocks.
    PierBent,
    /// A grey ramp to full height on four pairs of posts.
    PostRamp,
    /// A grey ramp to half height over two olive walls, each carrying a portal frame.
    PierRamp,
    /// A narrower grey ramp to 0.60 of the height through two A-frame trestles.
    TrestleRamp,
    /// A long level deck on four corner legs under an arched bowstring truss on one side.
    Bowstring,
    /// A long level deck under a symmetric tied arch rib on one side, like the half-arch span.
    CableSpan,
    /// A bare grey-brown deck with maroon edges along `z`, filling its box.
    Strip,
    /// A grey A-frame pylon with crossbeams; `deck` and `stays` add to it.
    PylonFrame,
    /// An olive tower wall on a solid tapered base, opened high up.
    TowerWall,
    /// A grey viaduct section along `z`: a thin deck on many posts and splayed braces.
    Viaduct,
}

/// A feature a tower kind adds.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A road stub through a pylon.
    Deck,
    /// Four stay cables from a pylon's head.
    Stays,
    /// Two pointed openings in a tower wall.
    TwinArches,
    /// One square window in a tower wall.
    Window,
    /// A wide notch down to the road in a tower wall, leaving a horn at each end.
    Notch,
}

impl Feature {
    /// Whether it says how a tower wall is opened.
    fn opens_a_wall(self) -> bool {
        matches!(self, Self::TwinArches | Self::Window | Self::Notch)
    }
}

/// What a bridge row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which bridge structure it is.
    pub kind: Kind,
    /// The features of a pylon or a tower wall; a tower wall names its opening.
    #[serde(default)]
    pub features: Vec<Feature>,
}

/// The truss deck's grey road slab.
const DECK: Colour = Colour::rgb(126, 108, 108);
/// The truss deck's light centre lane strip.
const LANE: Colour = Colour::rgb(200, 200, 190);
/// The truss deck's ochre lattice trusses.
const LATTICE: Colour = Colour::rgb(190, 150, 60);
/// The pillar pair's light-grey posts and footings.
const PILLAR: Colour = Colour::rgb(170, 148, 146);
/// The rope footbridge's brown deck boards.
const BOARD: Colour = Colour::rgb(150, 110, 60);
/// The rope footbridge's darker posts and hand ropes.
const ROPE: Colour = Colour::rgb(110, 80, 45);

/// Truss deck slab extents, as shares of width, height and length.
const DECK_X0: f32 = 0.06;
const DECK_X1: f32 = 0.94;
const DECK_TOP: f32 = 0.30;
/// Truss deck lane strip extents, as shares of width, height and length.
const LANE_X0: f32 = 0.46;
const LANE_X1: f32 = 0.54;
const LANE_TOP: f32 = 0.34;
const LANE_Z0: f32 = 0.02;
const LANE_Z1: f32 = 0.98;
/// Truss panel `x` centres, as shares of width, and member half-thickness as a share of width.
const PANEL_X0: f32 = 0.06;
const PANEL_X1: f32 = 0.94;
const PANEL_HALF: f32 = 0.012;
/// Truss lower and upper chord heights, as shares of height.
const PANEL_LOWER: f32 = 0.30;
const PANEL_UPPER: f32 = 1.0;
/// Truss bays attempted before reducing for the budget, down to the chords-and-ends floor.
const PANEL_BAYS: usize = 4;

/// Pillar post `z` centres, as shares of length.
const PILLAR_Z0: f32 = 0.10;
const PILLAR_Z1: f32 = 0.90;
/// Pillar post base and height, as shares of height.
const PILLAR_BASE: f32 = 0.08;
const PILLAR_HEIGHT: f32 = 0.92;
/// Pillar post half-width, as a share of width.
const PILLAR_HALF: f32 = 0.40;
/// Pillar footing extents, as shares of width, height and length.
const FOOT_HALF_W: f32 = 0.50;
const FOOT_TOP: f32 = 0.08;
const FOOT_HALF_D: f32 = 0.10;

/// Rope footbridge post `x` centres, as shares of width, and post half-width, as a share of width.
const ROPE_POST_X0: f32 = 0.10;
const ROPE_POST_X1: f32 = 0.90;
const ROPE_POST_HALF: f32 = 0.06;
/// Rope footbridge deck station span, as shares of length.
const ROPE_DECK_Z0: f32 = 0.05;
const ROPE_DECK_Z1: f32 = 0.95;
/// Rope footbridge deck level and sag, as shares of height.
const ROPE_DECK_LEVEL: f32 = 0.35;
const ROPE_DECK_SAG: f32 = 0.25;
/// Rope footbridge deck board count, and the fewest stations kept when the budget is short.
const ROPE_STATIONS: usize = 10;
const ROPE_MIN_STATIONS: usize = 3;
/// Rope footbridge board extents, as shares of width, height and station spacing.
const ROPE_BOARD_WIDTH: f32 = 0.80;
const ROPE_BOARD_THICK: f32 = 0.06;
const ROPE_BOARD_LENGTH: f32 = 0.60;
/// Rope hand rope sag and half-thickness, as shares of height and width.
const ROPE_CABLE_SAG: f32 = 0.20;
const ROPE_CABLE_HALF: f32 = 0.02;

/// The new deck and stone colours.
const ROAD_GREY: Colour = Colour::rgb(124, 124, 124);
const STRIPE: Colour = Colour::rgb(205, 205, 195);
const RAIL: Colour = Colour::rgb(88, 88, 88);
const KERB: Colour = Colour::rgb(104, 104, 104);
const PLANK: Colour = Colour::rgb(140, 100, 60);
const CROSS_BOARD: Colour = Colour::rgb(158, 116, 72);
const OLIVE: Colour = Colour::rgb(110, 110, 60);
const PINK_BROWN: Colour = Colour::rgb(176, 130, 120);
const PINK_BROWN_CAP: Colour = Colour::rgb(150, 108, 100);

/// The strip's grey-brown middle and maroon edges, picked by eye for 0x0293 and 0x0294; a
/// greyer middle takes the island palette's blue-grey.
const STRIP: Colour = Colour::rgb(128, 104, 92);
const STRIP_EDGE: Colour = Colour::rgb(112, 24, 40);
/// Each strip edge's width, as a share of width.
const STRIP_EDGE_WIDTH: f32 = 0.1;
/// How far the strip's middle sits inside its edges above and below, as a share of height, so
/// the three closed solids share no edge.
const STRIP_INSET: f32 = 0.02;

/// The shared ramp part's greatest slab thickness, in metres.
const RAMP_PART_THICK: f32 = 0.1;

/// Road deck slab, stripe and edge rail extents, as shares of width, height and length.
const ROAD_SLAB_TOP: f32 = 0.50;
const ROAD_STRIPE_X0: f32 = 0.46;
const ROAD_STRIPE_X1: f32 = 0.54;
const ROAD_STRIPE_TOP: f32 = 0.54;
const ROAD_RAIL_X0: f32 = 0.04;
const ROAD_RAIL_X1: f32 = 0.96;
const ROAD_RAIL_HEIGHT: f32 = 0.50;
const ROAD_RAIL_SPACING: f32 = 0.50;
const ROAD_RAIL_POST_HALF: f32 = 0.015;
const ROAD_RAIL_RAIL_HALF: f32 = 0.012;

/// Plank deck board count and gap, the gap as a share of width.
const PLANK_COUNT: usize = 8;
const PLANK_GAP: f32 = 0.03;

/// Ramp deck centre stripe width and raise, as shares of width and height.
const RAMP_STRIPE_WIDTH: f32 = 0.08;
const RAMP_RAISE: f32 = 0.005;

/// Peaked ramp mid-peak share of length, and cross board extents as shares of the box.
const PEAK_MID: f32 = 0.50;
const PEAK_OVERLAP: f32 = 0.01;
const PEAK_BOARD_Z: [f32; 3] = [0.25, 0.50, 0.75];
const PEAK_BOARD_X0: f32 = 0.04;
const PEAK_BOARD_X1: f32 = 0.96;
const PEAK_BOARD_HALF_L: f32 = 0.02;
const PEAK_BOARD_HEIGHT: f32 = 0.04;

/// Approach cap, legs and kerb extents, as shares of the box.
const APPROACH_CAP_X0: f32 = 0.08;
const APPROACH_CAP_X1: f32 = 0.92;
const APPROACH_CAP_BOTTOM: f32 = 0.92;
const APPROACH_CAP_TOP: f32 = 0.98;
const APPROACH_LEG_X0: f32 = 0.15;
const APPROACH_LEG_X1: f32 = 0.85;
const APPROACH_LEG_Z: f32 = 0.88;
const APPROACH_LEG_HALF: f32 = 0.05;
const APPROACH_CAP_HALF_Z: f32 = 0.06;
const APPROACH_KERB_WIDTH: f32 = 0.05;
const APPROACH_KERB_OVERLAP: f32 = 0.01;

/// Braced span deck, legs and knee brace extents, as shares of the box.
const SPAN_DECK_BOTTOM: f32 = 0.62;
const SPAN_DECK_TOP: f32 = 0.72;
const SPAN_LEG_Z0: f32 = 0.20;
const SPAN_LEG_Z1: f32 = 0.80;
const SPAN_LEG_HALF: f32 = 0.10;
const SPAN_BRACE_START: f32 = 0.30;
const SPAN_BRACE_REACH: f32 = 0.38;
const SPAN_BRACE_HALF: f32 = 0.02;

/// Trestle bent cap, legs and feet extents, as shares of the box.
const TRESTLE_CAP_BOTTOM: f32 = 0.88;
const TRESTLE_CAP_Z0: f32 = 0.15;
const TRESTLE_CAP_Z1: f32 = 0.85;
const TRESTLE_LEG_Z0: f32 = 0.20;
const TRESTLE_LEG_Z1: f32 = 0.80;
const TRESTLE_LEG_HALF: f32 = 0.14;
const TRESTLE_FOOT_HALF_W: f32 = 0.42;
const TRESTLE_FOOT_TOP: f32 = 0.08;
const TRESTLE_FOOT_HALF_D: f32 = 0.10;

/// Pier wall slab, end blocks, deck and pilaster extents, as shares of the box.
const WALL_TOP: f32 = 0.85;
const WALL_X0: f32 = 0.04;
const WALL_X1: f32 = 0.96;
const WALL_BLOCK_Z0: f32 = 0.15;
const WALL_BLOCK_Z1: f32 = 0.85;
const WALL_OVERLAP: f32 = 0.01;
const WALL_DECK_TOP: f32 = 0.88;
const WALL_PILASTER_Z: [f32; 3] = [0.18, 0.50, 0.82];
const WALL_PILASTER_HALF_Z: f32 = 0.05;
const WALL_PILASTER_DEPTH: f32 = 0.05;

/// Pier block courses, as shares of height, and upper-course insets as shares of width/length.
const BLOCK_TOP: f32 = 0.85;
const BLOCK_CAP_TOP: f32 = 0.93;
const BLOCK_CAP_INSET: f32 = 0.04;
const BLOCK_DECK_INSET: f32 = 0.08;

/// Abutment arch, side piers and stepped courses, as shares of the box.
const ABUT_ARCH_TOP: f32 = 0.36;
const ABUT_ARCH_THICK: f32 = 0.08;
const ABUT_ARCH_Z0: f32 = 0.18;
const ABUT_ARCH_Z1: f32 = 0.82;
const ABUT_PIER_TOP: f32 = 0.38;
const ABUT_PIER_Z: [f32; 2] = [0.0, 0.78];
const ABUT_PIER_WIDTH: f32 = 0.22;
const ABUT_STEP_Z0: [f32; 3] = [0.0, 0.10, 0.20];
const ABUT_STEP_Z1: [f32; 3] = [1.0, 0.90, 0.80];
const ABUT_STEP_TOPS: [f32; 3] = [0.56, 0.78, 1.0];
const ABUT_STEP_BOTTOM: f32 = 0.34;

/// The five newer kinds' ramp, post, truss and rib shares.
const POST_RAMP_DECK_T: f32 = 1.0;
const POST_RAMP_POSTS_P: [f32; 2] = [0.06, 0.94];
const POST_RAMP_POSTS_Q: [f32; 4] = [0.25, 0.50, 0.75, 0.98];
const POST_RAMP_POST_HALF: f32 = 0.03;

const PIER_RAMP_DECK_T: f32 = 0.50;
const PIER_RAMP_WALL_P: [f32; 2] = [0.05, 0.95];
const PIER_RAMP_WALL_Q: [f32; 2] = [0.30, 0.75];
const PIER_RAMP_WALL_HALF_Q: f32 = 0.01;
const PIER_RAMP_PORTAL_P: [f32; 2] = [0.02, 0.98];
const PIER_RAMP_PORTAL_T: [f32; 2] = [0.66, 1.0];
const PIER_RAMP_POST_HALF: f32 = 0.03;
const PIER_RAMP_CAP_HALF: f32 = 0.02;

const TRESTLE_RAMP_DECK_T: f32 = 0.60;
const TRESTLE_RAMP_DECK_WIDTH: f32 = 0.50;
const TRESTLE_RAMP_Q: [f32; 2] = [0.30, 0.75];
const TRESTLE_RAMP_LEG_P: [f32; 2] = [0.02, 0.98];
/// The trestle's flat top spans these `p` shares (a truncated A-frame).
const TRESTLE_RAMP_TOP_P: [f32; 2] = [0.42, 0.58];
const TRESTLE_RAMP_APEX_RISE: f32 = 0.40;
const TRESTLE_RAMP_BEAM_HALF: f32 = 0.02;

const BOWSTRING_DECK_Q: [f32; 2] = [0.10, 0.90];
const BOWSTRING_DECK_T: [f32; 2] = [0.30, 0.36];
const BOWSTRING_LEG_P: [f32; 2] = [0.02, 0.98];
const BOWSTRING_LEG_Q: [f32; 2] = [0.12, 0.88];
const BOWSTRING_LEG_HALF: f32 = 0.02;
const BOWSTRING_TRUSS_Q: f32 = 0.92;
const BOWSTRING_TRUSS_P_T: [[f32; 2]; 6] = [
    [0.02, 0.36],
    [0.16, 0.74],
    [0.36, 1.0],
    [0.64, 1.0],
    [0.84, 0.74],
    [0.98, 0.36],
];
const BOWSTRING_MEMBER_HALF: f32 = 0.02;

const CABLE_SPAN_DECK_Q: [f32; 2] = [0.20, 0.80];
const CABLE_SPAN_DECK_T: [f32; 2] = [0.0, 0.10];
const CABLE_SPAN_RIB_Q: f32 = 0.90;
/// The arch rib's `(p, t)` points, rising from both deck ends to a crown.
const CABLE_SPAN_RIB_P_T: [[f32; 2]; 7] = [
    [0.01, 0.10],
    [0.13, 0.46],
    [0.29, 0.80],
    [0.50, 0.97],
    [0.71, 0.80],
    [0.87, 0.46],
    [0.99, 0.10],
];
const CABLE_SPAN_MEMBER_HALF: f32 = 0.025;
/// The hangers between the rib and the deck stand at these `p` shares.
const CABLE_SPAN_HANGER_P: [f32; 4] = [0.21, 0.39, 0.61, 0.79];
/// The bowstring truss's paint: unmarked blue fails the level-water gate on level faces, so grey.
const BOWSTRING_TRUSS: Colour = swatch::GREY;

/// Portal legs, cap and arch extents, as shares of the box.
const PORTAL_LEG_X0: f32 = 0.12;
const PORTAL_LEG_X1: f32 = 0.88;
const PORTAL_ARCH_X0: f32 = 0.14;
const PORTAL_ARCH_X1: f32 = 0.86;
const PORTAL_LEG_Z: f32 = 0.20;
const PORTAL_LEG_TOP: f32 = 0.86;
const PORTAL_CAP_BOTTOM: f32 = 0.82;
const PORTAL_ARCH_TOP: f32 = 0.84;
const PORTAL_ARCH_THICK: f32 = 0.10;
const PORTAL_ARCH_Z0: f32 = 0.16;
const PORTAL_ARCH_Z1: f32 = 0.84;

impl Recipe for Bridge {
    const NAME: &'static str = "bridge";
    /// The smallest budget `check_recipe` accepts for every kind: the arched pier bent's
    /// lowest-detail closed assembly needs 120; the other kinds' first child is a single closed
    /// solid, so lower budgets would not add outline geometry.
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::TrussDeck => truss_deck(bounds, &mut budget, m),
            Kind::PillarPair => pillar_pair(bounds, &mut budget, m),
            Kind::RopeFootbridge => rope_footbridge(bounds, site.detail(), &mut budget, m),
            Kind::RoadDeck => road_deck(bounds, &mut budget, m),
            Kind::PlankDeck => plank_deck(bounds, &mut budget, m),
            Kind::RampDeck => ramp_deck(bounds, &mut budget, m),
            Kind::PeakedRamp => peaked_ramp(bounds, &mut budget, m),
            Kind::Approach => approach(bounds, &mut budget, m),
            Kind::BracedSpan => braced_span(bounds, site.detail(), &mut budget, m),
            Kind::TrestleBent => trestle_bent(bounds, &mut budget, m),
            Kind::PierWall => pier_wall(bounds, &mut budget, m),
            Kind::PierBlock => pier_block(bounds, &mut budget, m),
            Kind::Abutment => abutment(bounds, site.detail(), &mut budget, m),
            Kind::Portal => portal(bounds, site.detail(), &mut budget, m),
            Kind::Footbridge => bridge_arched::footbridge(bounds, site.detail(), &mut budget, m),
            Kind::PierBent => bridge_arched::pier_bent(bounds, site.detail(), &mut budget, m),
            Kind::PostRamp => post_ramp(bounds, &mut budget, m),
            Kind::PierRamp => pier_ramp(bounds, &mut budget, m),
            Kind::TrestleRamp => trestle_ramp(bounds, &mut budget, m),
            Kind::Bowstring => bowstring(bounds, &mut budget, m),
            Kind::CableSpan => cable_span(bounds, &mut budget, m),
            Kind::Strip => strip(bounds, &mut budget, m),
            Kind::PylonFrame => bridge_towers::pylon_frame(
                bounds,
                p.features.contains(&Feature::Deck),
                p.features.contains(&Feature::Stays),
                &mut budget,
                m,
            ),
            Kind::TowerWall => {
                if let Some(&opening) = p.features.iter().find(|f| f.opens_a_wall()) {
                    bridge_towers::tower_wall(bounds, opening, site.detail(), &mut budget, m);
                }
            }
            Kind::Viaduct => bridge_towers::viaduct(bounds, &mut budget, m),
        }
        // Each piece in these greys is a road deck, or the slab one rests on.
        m.ground(GroundKind::Tarmac, |c| c == ROAD_GREY.0 || c == DECK.0);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        for feature in &p.features {
            let kind = match feature {
                Feature::Deck | Feature::Stays => Kind::PylonFrame,
                Feature::TwinArches | Feature::Window | Feature::Notch => Kind::TowerWall,
            };
            if p.kind != kind {
                return Err(RecipeError::invalid(
                    "a bridge feature is on the wrong kind",
                ));
            }
        }
        let openings = p.features.iter().filter(|f| f.opens_a_wall()).count();
        if p.kind == Kind::TowerWall && openings != 1 {
            return Err(RecipeError::invalid("a tower_wall names one opening"));
        }
        Ok(())
    }
}

/// Adds a closed flat-shaded box from `lo` to `hi` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) -> bool {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return false;
    };
    let mut child = Model::new();
    child.add(Solid::box_(bounds), colour, Look::Flat);
    m.try_add(budget, child)
}

/// A box inside `bounds` between normalized fractions `x`, `y` and `z`.
fn sub_box(bounds: Box3, x: [f32; 2], y: [f32; 2], z: [f32; 2]) -> ([f32; 3], [f32; 3]) {
    let lo = bounds.point_at([x[0], y[0], z[0]]);
    let hi = bounds.point_at([x[1], y[1], z[1]]);
    (lo, hi)
}

/// The `x` coordinate of top-view share `p` inside `bounds` (`p = 0` is `+x`).
fn frame_x(bounds: Box3, p: f32) -> f32 {
    bounds.max()[0] - bounds.width() * p
}

/// The `z` coordinate of top-view share `q` inside `bounds`.
fn frame_z(bounds: Box3, q: f32) -> f32 {
    bounds.min()[2] + bounds.length() * q
}

/// The `y` coordinate of height share `t` inside `bounds`.
fn frame_y(bounds: Box3, t: f32) -> f32 {
    bounds.min()[1] + bounds.height() * t
}

/// Adds a flat-topped **E** piece over the top-view shares `p` and `q`, from height share
/// `t[0]` to `t[1]`.
fn add_e(
    m: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    p: [f32; 2],
    q: [f32; 2],
    t: [f32; 2],
    colour: Colour,
) -> bool {
    let xa = frame_x(bounds, p[0]);
    let xb = frame_x(bounds, p[1]);
    let (x0, x1) = (xa.min(xb), xa.max(xb));
    let (z0, z1) = (frame_z(bounds, q[0]), frame_z(bounds, q[1]));
    let (y0, y1) = (frame_y(bounds, t[0]), frame_y(bounds, t[1]));
    let Ok(foot) = Box3::try_new([x0, y0, z0], [x1, y1, z1]) else {
        return false;
    };
    if foot.width() <= 0.0 || foot.height() <= 0.0 || foot.length() <= 0.0 {
        return false;
    }
    let mut child = Model::new();
    child.add(taper_box([0.0; 4], true).fit_box(foot), colour, Look::Flat);
    m.try_add(budget, child)
}

/// The underside height of a `ramp` rising `rise_t` of the box height from ground at `q = 0`
/// to `q = 1`, at `q`, in metres above the floor.
fn ramp_underside(height: f32, rise_t: f32, q: f32) -> f32 {
    let rise = height * rise_t;
    if rise <= RAMP_PART_THICK {
        0.0
    } else {
        (rise - RAMP_PART_THICK) * q
    }
}

/// The top height of that ramp at `q`, in metres above the floor.
fn ramp_top_at(height: f32, rise_t: f32, q: f32) -> f32 {
    let rise = height * rise_t;
    if rise <= RAMP_PART_THICK {
        rise
    } else {
        RAMP_PART_THICK + (rise - RAMP_PART_THICK) * q
    }
}

/// Adds a ramp deck stretching from `q = 0` at the floor to `q = 1` at `t_deck`, its width
/// `width_share` of the box width.
fn add_ramp_deck(
    m: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    width_share: f32,
    t_deck: f32,
    colour: Colour,
) -> bool {
    let from = [
        frame_x(bounds, 0.5),
        frame_y(bounds, 0.0),
        frame_z(bounds, 0.0),
    ];
    let to = [
        frame_x(bounds, 0.5),
        frame_y(bounds, t_deck),
        frame_z(bounds, 1.0),
    ];
    m.try_add(budget, ramp(from, to, bounds.width() * width_share, colour))
}

/// Builds the strip: the middle, then its two full-height edges.
fn strip(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let middle = [STRIP_INSET, 1.0 - STRIP_INSET];
    for (x, y, colour) in [
        ([STRIP_EDGE_WIDTH, 1.0 - STRIP_EDGE_WIDTH], middle, STRIP),
        ([0.0, STRIP_EDGE_WIDTH], [0.0, 1.0], STRIP_EDGE),
        ([1.0 - STRIP_EDGE_WIDTH, 1.0], [0.0, 1.0], STRIP_EDGE),
    ] {
        let (lo, hi) = sub_box(bounds, x, y, [0.0, 1.0]);
        add_box(m, budget, lo, hi, colour);
    }
}

/// Builds the truss deck: slab, the two side truss panels, then the optional lane strip.
fn truss_deck(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let (lo, hi) = sub_box(bounds, [DECK_X0, DECK_X1], [0.0, DECK_TOP], [0.0, 1.0]);
    add_box(m, budget, lo, hi, DECK);

    let [width, height, _] = bounds.size();
    let min = bounds.min();
    let max = bounds.max();
    let left_x = min[0] + width * PANEL_X0;
    let right_x = min[0] + width * PANEL_X1;
    let lower_y = min[1] + height * PANEL_LOWER;
    let upper_y = min[1] + height * PANEL_UPPER;
    let half = width * PANEL_HALF;
    let build_panel = |x: f32, bays: usize| {
        truss(
            [[x, lower_y, min[2]], [x, lower_y, max[2]]],
            [[x, upper_y, min[2]], [x, upper_y, max[2]]],
            bays,
            Pattern::Warren,
            half,
            LATTICE,
        )
    };
    let mut chosen = None;
    for bays in (0..=PANEL_BAYS).rev() {
        let left = build_panel(left_x, bays);
        let right = build_panel(right_x, bays);
        if left.tris() + right.tris() <= budget.left() {
            chosen = Some((left, right));
            break;
        }
    }
    if let Some((left, right)) = chosen {
        m.try_add(budget, left);
        m.try_add(budget, right);
    } else {
        m.try_add(budget, build_panel(left_x, 0));
        m.try_add(budget, build_panel(right_x, 0));
    }

    let (lo, hi) = sub_box(
        bounds,
        [LANE_X0, LANE_X1],
        [DECK_TOP, LANE_TOP],
        [LANE_Z0, LANE_Z1],
    );
    add_box(m, budget, lo, hi, LANE);
}

/// Builds the pillar pair: two posts on the `z` ends, then a footing under each.
fn pillar_pair(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min = bounds.min();
    let centre = bounds.center();
    let base_y = min[1] + height * PILLAR_BASE;
    let post_height = height * PILLAR_HEIGHT;
    let z_at = |share: f32| min[2] + length * share;
    let posts = post_row(
        [centre[0], base_y, z_at(PILLAR_Z0)],
        [centre[0], base_y, z_at(PILLAR_Z1)],
        2,
        post_height,
        width * PILLAR_HALF,
        PILLAR,
    );
    m.try_add(budget, posts);
    for share in [PILLAR_Z0, PILLAR_Z1] {
        let z = z_at(share);
        add_box(
            m,
            budget,
            [
                centre[0] - width * FOOT_HALF_W,
                min[1],
                z - length * FOOT_HALF_D,
            ],
            [
                centre[0] + width * FOOT_HALF_W,
                min[1] + height * FOOT_TOP,
                z + length * FOOT_HALF_D,
            ],
            PILLAR,
        );
    }
}

/// Builds the rope footbridge: corner posts, sagging deck boards, then the hand ropes.
fn rope_footbridge(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min = bounds.min();
    let max = bounds.max();
    let centre = bounds.center();
    let post_half = width * ROPE_POST_HALF;
    let post_x = [min[0] + width * ROPE_POST_X0, min[0] + width * ROPE_POST_X1];
    let post_z = [min[2] + post_half, max[2] - post_half];
    for x in post_x {
        for z in post_z {
            let child = post([x, min[1], z], height, post_half, ROPE);
            m.try_add(budget, child);
        }
    }

    let deck_y = min[1] + height * ROPE_DECK_LEVEL;
    let a = [centre[0], deck_y, min[2] + length * ROPE_DECK_Z0];
    let b = [centre[0], deck_y, min[2] + length * ROPE_DECK_Z1];
    let affordable = usize::try_from(budget.left() / BOARD_TRIS).unwrap_or(usize::MAX);
    let count = ROPE_STATIONS.min(affordable.max(ROPE_MIN_STATIONS));
    let stations = sag_curve(a, b, height * ROPE_DECK_SAG, count - 1);
    let spacing = (b[2] - a[2]) / (count - 1) as f32;
    let board_len = ROPE_BOARD_LENGTH * spacing;
    let board_half_w = width * ROPE_BOARD_WIDTH * 0.5;
    let board_half_h = height * ROPE_BOARD_THICK * 0.5;
    for p in stations {
        let lo = [
            p[0] - board_half_w,
            p[1] - board_half_h,
            p[2] - board_len * 0.5,
        ];
        let hi = [
            p[0] + board_half_w,
            p[1] + board_half_h,
            p[2] + board_len * 0.5,
        ];
        if !add_box(m, budget, lo, hi, BOARD) {
            break;
        }
    }

    let sag = height * ROPE_CABLE_SAG;
    let cable_half = width * ROPE_CABLE_HALF;
    for x in post_x {
        let child = cable(
            [x, max[1], post_z[0]],
            [x, max[1], post_z[1]],
            sag,
            cable_half,
            detail,
            ROPE,
        );
        m.try_add(budget, child);
    }
}

/// Slab, stripe and edge rail path points of a road deck.
#[derive(Clone, Copy, Debug)]
struct RoadDeckLayout {
    slab: Box3,
    stripe: Box3,
    edges: [[[f32; 3]; 2]; 2],
}

/// The pure layout of a road deck inside `bounds`.
fn road_deck_layout(bounds: Box3) -> RoadDeckLayout {
    let box_of = |x: [f32; 2], y: [f32; 2], z: [f32; 2]| {
        let (lo, hi) = sub_box(bounds, x, y, z);
        Box3::try_new(lo, hi).unwrap_or(bounds)
    };
    let slab = box_of([0.0, 1.0], [0.0, ROAD_SLAB_TOP], [0.0, 1.0]);
    let stripe = box_of(
        [ROAD_STRIPE_X0, ROAD_STRIPE_X1],
        [ROAD_SLAB_TOP, ROAD_STRIPE_TOP],
        [0.0, 1.0],
    );
    let min = bounds.min();
    let max = bounds.max();
    let y = min[1] + bounds.height() * ROAD_SLAB_TOP;
    let x0 = min[0] + bounds.width() * ROAD_RAIL_X0;
    let x1 = min[0] + bounds.width() * ROAD_RAIL_X1;
    RoadDeckLayout {
        slab,
        stripe,
        edges: [
            [[x0, y, min[2]], [x0, y, max[2]]],
            [[x1, y, min[2]], [x1, y, max[2]]],
        ],
    }
}

/// Builds the road deck: slab, light stripe, then the two optional edge rails.
fn road_deck(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let layout = road_deck_layout(bounds);
    if !add_box(m, budget, layout.slab.min(), layout.slab.max(), ROAD_GREY) {
        return;
    }
    add_box(m, budget, layout.stripe.min(), layout.stripe.max(), STRIPE);
    let [width, height, length] = bounds.size();
    let spec = Railing {
        height: height * ROAD_RAIL_HEIGHT,
        post_spacing: length * ROAD_RAIL_SPACING,
        rails: 1,
        post_half: width * ROAD_RAIL_POST_HALF,
        rail_half: width * ROAD_RAIL_RAIL_HALF,
    };
    let left = layout.edges[0];
    let right = layout.edges[1];
    let mut rails = railing(Path::new(&left), spec, RAIL);
    rails.push(railing(Path::new(&right), spec, RAIL));
    m.try_add(budget, rails);
}

/// Builds the plank deck: separate boards running the full length.
fn plank_deck(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let gap = bounds.width() * PLANK_GAP;
    let deck = planks(bounds, Axis::Z, PLANK_COUNT, gap, PLANK, budget.left());
    m.try_add(budget, deck);
}

/// End points of a ramp deck's base slab and raised centre stripe.
#[derive(Clone, Copy, Debug)]
struct RampDeckPoints {
    base_from: [f32; 3],
    base_to: [f32; 3],
    stripe_from: [f32; 3],
    stripe_to: [f32; 3],
}

/// The pure end points of a ramp deck inside `bounds`.
fn ramp_deck_points(bounds: Box3) -> RampDeckPoints {
    let min = bounds.min();
    let max = bounds.max();
    let cx = bounds.center()[0];
    let raise = bounds.height() * RAMP_RAISE;
    RampDeckPoints {
        base_from: [cx, min[1], min[2]],
        base_to: [cx, max[1] - raise, max[2]],
        stripe_from: [cx, min[1] + raise, min[2]],
        stripe_to: [cx, max[1], max[2]],
    }
}

/// The pure top heights of a ramp deck's base slab at its low and high ends.
#[cfg(test)]
fn ramp_deck_top_heights(bounds: Box3) -> [f32; 2] {
    let points = ramp_deck_points(bounds);
    let rise = points.base_to[1] - points.base_from[1];
    let thick = RAMP_PART_THICK.min(rise);
    [points.base_from[1] + thick, points.base_to[1]]
}

/// Builds the ramp deck: the thin sloping slab, then its light centre strip.
fn ramp_deck(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let points = ramp_deck_points(bounds);
    let width = bounds.width();
    if !m.try_add(
        budget,
        ramp(points.base_from, points.base_to, width, ROAD_GREY),
    ) {
        return;
    }
    m.try_add(
        budget,
        ramp(
            points.stripe_from,
            points.stripe_to,
            width * RAMP_STRIPE_WIDTH,
            STRIPE,
        ),
    );
}

/// End points of a peaked ramp's two sloping slabs.
#[derive(Clone, Copy, Debug)]
struct PeakedRampPoints {
    left_from: [f32; 3],
    left_to: [f32; 3],
    right_from: [f32; 3],
    right_to: [f32; 3],
}

/// The pure end points of a peaked ramp inside `bounds`.
fn peaked_ramp_points(bounds: Box3) -> PeakedRampPoints {
    let min = bounds.min();
    let max = bounds.max();
    let cx = bounds.center()[0];
    let mid_z = min[2] + bounds.length() * PEAK_MID;
    let overlap = bounds.length() * PEAK_OVERLAP / 2.0;
    PeakedRampPoints {
        left_from: [cx, min[1], min[2]],
        left_to: [cx, max[1], mid_z + overlap],
        right_from: [cx, min[1], max[2]],
        right_to: [cx, max[1], mid_z - overlap],
    }
}

/// The pure walking-surface height of a peaked ramp at `z`.
fn peaked_ramp_top(bounds: Box3, z: f32) -> f32 {
    let min = bounds.min();
    let max = bounds.max();
    let mid_z = min[2] + bounds.length() * PEAK_MID;
    let half = mid_z - min[2];
    let t = if half <= 0.0 {
        1.0
    } else {
        (1.0 - (z - mid_z).abs() / half).clamp(0.0, 1.0)
    };
    let thick = RAMP_PART_THICK.min(bounds.height());
    let low_top = min[1] + thick;
    low_top + (max[1] - low_top) * t
}

/// Builds the peaked ramp: two slabs meeting at the mid peak, then three cross boards.
fn peaked_ramp(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let points = peaked_ramp_points(bounds);
    let width = bounds.width();
    if !m.try_add(budget, ramp(points.left_from, points.left_to, width, PLANK)) {
        return;
    }
    m.try_add(
        budget,
        ramp(points.right_from, points.right_to, width, PLANK),
    );
    let min = bounds.min();
    let max = bounds.max();
    let [box_width, height, length] = bounds.size();
    for share in PEAK_BOARD_Z {
        let z = min[2] + length * share;
        let board_height = height * PEAK_BOARD_HEIGHT;
        let top = (peaked_ramp_top(bounds, z) + board_height).min(max[1]);
        let lo = [
            min[0] + box_width * PEAK_BOARD_X0,
            top - board_height,
            z - length * PEAK_BOARD_HALF_L,
        ];
        let hi = [
            min[0] + box_width * PEAK_BOARD_X1,
            top,
            z + length * PEAK_BOARD_HALF_L,
        ];
        add_box(m, budget, lo, hi, CROSS_BOARD);
    }
}

/// The pure slope end points of an approach road.
fn approach_slope(bounds: Box3) -> ([f32; 3], [f32; 3]) {
    let min = bounds.min();
    let max = bounds.max();
    let cx = bounds.center()[0];
    ([cx, min[1], min[2]], [cx, max[1], max[2]])
}

/// The pure ground base points of an approach's two legs.
fn approach_leg_bases(bounds: Box3) -> [[f32; 3]; 2] {
    let min = bounds.min();
    let x_at = |share: f32| min[0] + bounds.width() * share;
    let z = min[2] + bounds.length() * APPROACH_LEG_Z;
    [
        [x_at(APPROACH_LEG_X0), min[1], z],
        [x_at(APPROACH_LEG_X1), min[1], z],
    ]
}

/// The pure cap beam box across an approach's high end.
fn approach_cap_bounds(bounds: Box3) -> Box3 {
    let min = bounds.min();
    let z0 = min[2] + bounds.length() * (APPROACH_LEG_Z - APPROACH_CAP_HALF_Z);
    let z1 = min[2] + bounds.length() * (APPROACH_LEG_Z + APPROACH_CAP_HALF_Z);
    let lo = [
        min[0] + bounds.width() * APPROACH_CAP_X0,
        min[1] + bounds.height() * APPROACH_CAP_BOTTOM,
        z0,
    ];
    let hi = [
        min[0] + bounds.width() * APPROACH_CAP_X1,
        min[1] + bounds.height() * APPROACH_CAP_TOP,
        z1,
    ];
    Box3::try_new(lo, hi).unwrap_or(bounds)
}

/// The pure `x` centres of an approach's two edge kerbs.
fn approach_kerb_centres(bounds: Box3) -> [f32; 2] {
    let min = bounds.min();
    let width = bounds.width();
    [
        min[0] + width * APPROACH_KERB_WIDTH / 2.0,
        min[0] + width * (1.0 - APPROACH_KERB_WIDTH / 2.0),
    ]
}

/// Builds the approach: sloping road, two legs and cap beam at the high end, then kerbs.
fn approach(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let (from, to) = approach_slope(bounds);
    let [width, height, length] = bounds.size();
    let road_width = width * (1.0 - 2.0 * (APPROACH_KERB_WIDTH - APPROACH_KERB_OVERLAP));
    if !m.try_add(budget, ramp(from, to, road_width, ROAD_GREY)) {
        return;
    }
    let bases = approach_leg_bases(bounds);
    let legs = post_row(
        bases[0],
        bases[1],
        2,
        height * APPROACH_CAP_BOTTOM,
        width.min(length) * APPROACH_LEG_HALF,
        PINK_BROWN,
    );
    m.try_add(budget, legs);
    let cap = approach_cap_bounds(bounds);
    add_box(m, budget, cap.min(), cap.max(), PINK_BROWN_CAP);
    for cx in approach_kerb_centres(bounds) {
        m.try_add(
            budget,
            ramp(
                [cx, from[1], from[2]],
                [cx, to[1], to[2]],
                width * APPROACH_KERB_WIDTH,
                KERB,
            ),
        );
    }
}

/// The pure end points of the four knee braces of a braced span.
fn braced_span_braces(bounds: Box3) -> Vec<([f32; 3], [f32; 3])> {
    let [width, height, length] = bounds.size();
    let min = bounds.min();
    let cx = bounds.center()[0];
    let half = width * SPAN_LEG_HALF;
    let start_y = min[1] + height * SPAN_BRACE_START;
    let deck_y = min[1] + height * SPAN_DECK_BOTTOM;
    let reach = width * SPAN_BRACE_REACH;
    let mut braces = Vec::with_capacity(4);
    for share in [SPAN_LEG_Z0, SPAN_LEG_Z1] {
        let z = min[2] + length * share;
        for sign in [-1.0f32, 1.0] {
            let a = [cx + sign * half, start_y, z];
            let b = [cx + sign * reach, deck_y, z];
            braces.push((a, b));
        }
    }
    braces
}

/// Builds the braced span: deck slab, two legs, then the four olive knee braces.
fn braced_span(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min = bounds.min();
    let cx = bounds.center()[0];
    let (lo, hi) = sub_box(
        bounds,
        [0.0, 1.0],
        [SPAN_DECK_BOTTOM, SPAN_DECK_TOP],
        [0.0, 1.0],
    );
    if !add_box(m, budget, lo, hi, ROAD_GREY) {
        return;
    }
    let z0 = min[2] + length * SPAN_LEG_Z0;
    let z1 = min[2] + length * SPAN_LEG_Z1;
    let legs = post_row(
        [cx, min[1], z0],
        [cx, min[1], z1],
        2,
        height * SPAN_DECK_BOTTOM,
        width * SPAN_LEG_HALF,
        PINK_BROWN,
    );
    m.try_add(budget, legs);
    let brace_half = width * SPAN_BRACE_HALF;
    for (a, b) in braced_span_braces(bounds) {
        m.try_add(budget, cable(a, b, 0.0, brace_half, detail, OLIVE));
    }
}

/// Builds the trestle bent: cap, two legs down to the ground, then a foot block each.
fn trestle_bent(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min = bounds.min();
    let cx = bounds.center()[0];
    let (lo, hi) = sub_box(
        bounds,
        [0.0, 1.0],
        [TRESTLE_CAP_BOTTOM, 1.0],
        [TRESTLE_CAP_Z0, TRESTLE_CAP_Z1],
    );
    if !add_box(m, budget, lo, hi, PINK_BROWN_CAP) {
        return;
    }
    let z_at = |share: f32| min[2] + length * share;
    let legs = post_row(
        [cx, min[1], z_at(TRESTLE_LEG_Z0)],
        [cx, min[1], z_at(TRESTLE_LEG_Z1)],
        2,
        height * TRESTLE_CAP_BOTTOM,
        width.min(length) * TRESTLE_LEG_HALF,
        PINK_BROWN,
    );
    m.try_add(budget, legs);
    for share in [TRESTLE_LEG_Z0, TRESTLE_LEG_Z1] {
        let z = z_at(share);
        add_box(
            m,
            budget,
            [
                cx - width * TRESTLE_FOOT_HALF_W,
                min[1],
                z - length * TRESTLE_FOOT_HALF_D,
            ],
            [
                cx + width * TRESTLE_FOOT_HALF_W,
                min[1] + height * TRESTLE_FOOT_TOP,
                z + length * TRESTLE_FOOT_HALF_D,
            ],
            PINK_BROWN,
        );
    }
}

/// Builds the pier wall: wall slab, raised end blocks, notch deck, then pilasters.
fn pier_wall(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min = bounds.min();
    let max = bounds.max();
    let (lo, hi) = sub_box(bounds, [WALL_X0, WALL_X1], [0.0, WALL_TOP], [0.0, 1.0]);
    if !add_box(m, budget, lo, hi, PINK_BROWN) {
        return;
    }
    let wall_top = min[1] + height * WALL_TOP;
    for (z0, z1) in [(0.0, WALL_BLOCK_Z0), (WALL_BLOCK_Z1, 1.0)] {
        add_box(
            m,
            budget,
            [min[0], wall_top, min[2] + length * z0],
            [max[0], max[1], min[2] + length * z1],
            PINK_BROWN_CAP,
        );
    }
    add_box(
        m,
        budget,
        [
            min[0],
            wall_top,
            min[2] + length * (WALL_BLOCK_Z0 - WALL_OVERLAP),
        ],
        [
            max[0],
            min[1] + height * WALL_DECK_TOP,
            min[2] + length * (WALL_BLOCK_Z1 + WALL_OVERLAP),
        ],
        ROAD_GREY,
    );
    let y1 = wall_top;
    let depth = width * WALL_PILASTER_DEPTH;
    for share in WALL_PILASTER_Z {
        let z = min[2] + length * share;
        let z0 = z - length * WALL_PILASTER_HALF_Z;
        let z1 = z + length * WALL_PILASTER_HALF_Z;
        add_box(
            m,
            budget,
            [min[0], min[1], z0],
            [min[0] + depth, y1, z1],
            PINK_BROWN_CAP,
        );
        add_box(
            m,
            budget,
            [max[0] - depth, min[1], z0],
            [max[0], y1, z1],
            PINK_BROWN_CAP,
        );
    }
}

/// Builds the pier block: the block, its darker cap course, then the grey top slab.
fn pier_block(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let (lo, hi) = sub_box(bounds, [0.0, 1.0], [0.0, BLOCK_TOP], [0.0, 1.0]);
    if !add_box(m, budget, lo, hi, PINK_BROWN) {
        return;
    }
    let cap_x = [BLOCK_CAP_INSET, 1.0 - BLOCK_CAP_INSET];
    let (lo, hi) = sub_box(bounds, cap_x, [BLOCK_TOP, BLOCK_CAP_TOP], cap_x);
    add_box(m, budget, lo, hi, PINK_BROWN_CAP);
    let deck_x = [BLOCK_DECK_INSET, 1.0 - BLOCK_DECK_INSET];
    let (lo, hi) = sub_box(bounds, deck_x, [BLOCK_CAP_TOP, 1.0], deck_x);
    add_box(m, budget, lo, hi, ROAD_GREY);
}

/// The three stepped courses of an abutment and their colours.
fn abutment_steps(bounds: Box3) -> [(Box3, Colour); 3] {
    let [z0_a, z0_b, z0_c] = ABUT_STEP_Z0;
    let [z1_a, z1_b, z1_c] = ABUT_STEP_Z1;
    let [top_a, top_b, top_c] = ABUT_STEP_TOPS;
    let step = |y0: f32, y1: f32, z0: f32, z1: f32, colour: Colour| {
        let (lo, hi) = sub_box(bounds, [0.0, 1.0], [y0, y1], [z0, z1]);
        (Box3::try_new(lo, hi).unwrap_or(bounds), colour)
    };
    [
        step(ABUT_STEP_BOTTOM, top_a, z0_a, z1_a, PINK_BROWN),
        step(top_a, top_b, z0_b, z1_b, PINK_BROWN),
        step(top_b, top_c, z0_c, z1_c, PINK_BROWN_CAP),
    ]
}

/// Builds the abutment: three stepped courses, two side piers, then the arch band.
fn abutment(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [_width, height, length] = bounds.size();
    let min = bounds.min();
    let max = bounds.max();
    for (step, colour) in abutment_steps(bounds) {
        add_box(m, budget, step.min(), step.max(), colour);
    }
    for z0 in ABUT_PIER_Z {
        let z1 = z0 + ABUT_PIER_WIDTH;
        add_box(
            m,
            budget,
            [min[0], min[1], min[2] + length * z0],
            [
                max[0],
                min[1] + height * ABUT_PIER_TOP,
                min[2] + length * z1,
            ],
            PINK_BROWN,
        );
    }
    let (lo, hi) = sub_box(
        bounds,
        [0.0, 1.0],
        [0.0, ABUT_ARCH_TOP],
        [ABUT_ARCH_Z0, ABUT_ARCH_Z1],
    );
    if let Ok(arch) = Box3::try_new(lo, hi) {
        let thickness = height * ABUT_ARCH_THICK;
        let rise = arch.height() - thickness;
        m.try_add(
            budget,
            curved_band(arch, rise, thickness, detail, PINK_BROWN),
        );
    }
}

/// Builds the portal: two legs, the cap, then the arch band between the legs.
fn portal(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let min = bounds.min();
    let max = bounds.max();
    let height = bounds.height();
    let length = bounds.length();
    let leg_top = min[1] + height * PORTAL_LEG_TOP;
    let leg_depth = length * PORTAL_LEG_Z;
    let leg_x0 = min[0] + bounds.width() * PORTAL_LEG_X0;
    let leg_x1 = min[0] + bounds.width() * PORTAL_LEG_X1;
    add_box(
        m,
        budget,
        [leg_x0, min[1], min[2]],
        [leg_x1, leg_top, min[2] + leg_depth],
        PINK_BROWN,
    );
    add_box(
        m,
        budget,
        [leg_x0, min[1], max[2] - leg_depth],
        [leg_x1, leg_top, max[2]],
        PINK_BROWN,
    );
    let (cap_lo, cap_hi) = sub_box(bounds, [0.0, 1.0], [PORTAL_CAP_BOTTOM, 1.0], [0.0, 1.0]);
    add_box(m, budget, cap_lo, cap_hi, PINK_BROWN_CAP);
    let (lo, hi) = sub_box(
        bounds,
        [PORTAL_ARCH_X0, PORTAL_ARCH_X1],
        [0.0, PORTAL_ARCH_TOP],
        [PORTAL_ARCH_Z0, PORTAL_ARCH_Z1],
    );
    if let Ok(arch) = Box3::try_new(lo, hi) {
        let thickness = height * PORTAL_ARCH_THICK;
        let rise = arch.height() - thickness;
        m.try_add(
            budget,
            curved_band(arch, rise, thickness, detail, PINK_BROWN),
        );
    }
}

/// Builds the post ramp: the full-width ramp deck, then four pairs of posts under it.
fn post_ramp(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    if !add_ramp_deck(m, budget, bounds, 1.0, POST_RAMP_DECK_T, DECK) {
        return;
    }
    let [width, height, _] = bounds.size();
    let half = width * POST_RAMP_POST_HALF;
    let base_y = bounds.min()[1];
    for q in POST_RAMP_POSTS_Q {
        let post_height = ramp_underside(height, POST_RAMP_DECK_T, q);
        if post_height <= 0.0 {
            continue;
        }
        let z = frame_z(bounds, q);
        let mut pair = Model::new();
        for p in POST_RAMP_POSTS_P {
            pair.push(post(
                [frame_x(bounds, p), base_y, z],
                post_height,
                half,
                PILLAR,
            ));
        }
        m.try_add(budget, pair);
    }
}

/// Builds the pier ramp: the ramp deck, two olive pier walls under it, then portal frames.
fn pier_ramp(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    if !add_ramp_deck(m, budget, bounds, 1.0, PIER_RAMP_DECK_T, DECK) {
        return;
    }
    let [width, height, _] = bounds.size();
    let base_y = bounds.min()[1];
    for q in PIER_RAMP_WALL_Q {
        let under_t = ramp_underside(height, PIER_RAMP_DECK_T, q) / height;
        add_e(
            m,
            budget,
            bounds,
            PIER_RAMP_WALL_P,
            [q - PIER_RAMP_WALL_HALF_Q, q + PIER_RAMP_WALL_HALF_Q],
            [0.0, under_t],
            swatch::OLIVE_DRAB,
        );
    }
    let post_half = width * PIER_RAMP_POST_HALF;
    let cap_half = width * PIER_RAMP_CAP_HALF;
    for (&q, &top_t) in PIER_RAMP_WALL_Q.iter().zip(PIER_RAMP_PORTAL_T.iter()) {
        let z = frame_z(bounds, q);
        let deck_top = base_y + ramp_top_at(height, PIER_RAMP_DECK_T, q);
        let top_y = frame_y(bounds, top_t);
        let post_height = top_y - deck_top;
        if post_height <= 0.0 {
            continue;
        }
        let mut portal = Model::new();
        for p in PIER_RAMP_PORTAL_P {
            portal.push(post(
                [frame_x(bounds, p), deck_top, z],
                post_height,
                post_half,
                PILLAR,
            ));
        }
        let a = [frame_x(bounds, PIER_RAMP_PORTAL_P[0]), top_y, z];
        let b = [frame_x(bounds, PIER_RAMP_PORTAL_P[1]), top_y, z];
        portal.add(
            Solid::beam(a, b, [0.0, 0.0, 1.0], cap_half),
            PILLAR,
            Look::Flat,
        );
        m.try_add(budget, portal);
    }
}

/// Builds the trestle ramp: the narrower ramp deck, then an A-frame trestle at each `q`.
fn trestle_ramp(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    if !add_ramp_deck(
        m,
        budget,
        bounds,
        TRESTLE_RAMP_DECK_WIDTH,
        TRESTLE_RAMP_DECK_T,
        DECK,
    ) {
        return;
    }
    let [width, height, _] = bounds.size();
    let base_y = bounds.min()[1];
    let beam_half = width * TRESTLE_RAMP_BEAM_HALF;
    for (index, q) in TRESTLE_RAMP_Q.into_iter().enumerate() {
        let z = frame_z(bounds, q);
        let deck_y = base_y + ramp_top_at(height, TRESTLE_RAMP_DECK_T, q);
        let deck_t = ramp_top_at(height, TRESTLE_RAMP_DECK_T, q) / height;
        // The far trestle reaches the top of the box; the near one stands 0.40 above the deck.
        let apex_t = if index + 1 == TRESTLE_RAMP_Q.len() {
            1.0
        } else {
            deck_t + TRESTLE_RAMP_APEX_RISE
        };
        let apex_y = frame_y(bounds, apex_t);
        let apex_left = [frame_x(bounds, TRESTLE_RAMP_TOP_P[0]), apex_y, z];
        let apex_right = [frame_x(bounds, TRESTLE_RAMP_TOP_P[1]), apex_y, z];
        let ground_left = [frame_x(bounds, TRESTLE_RAMP_LEG_P[0]), base_y, z];
        let ground_right = [frame_x(bounds, TRESTLE_RAMP_LEG_P[1]), base_y, z];
        let mut trestle = Model::new();
        for (base, apex) in [(ground_left, apex_left), (ground_right, apex_right)] {
            trestle.add(
                Solid::beam(base, apex, [0.0, 0.0, 1.0], beam_half),
                PILLAR,
                Look::Flat,
            );
        }
        trestle.add(
            Solid::beam(apex_left, apex_right, [0.0, 0.0, 1.0], beam_half),
            PILLAR,
            Look::Flat,
        );
        let rise = apex_y - base_y;
        let tie_share = if rise > 0.0 {
            (deck_y - base_y) / rise
        } else {
            0.5
        };
        let tie_left = [
            ground_left[0] + (apex_left[0] - ground_left[0]) * tie_share,
            deck_y,
            z,
        ];
        let tie_right = [
            ground_right[0] + (apex_right[0] - ground_right[0]) * tie_share,
            deck_y,
            z,
        ];
        trestle.add(
            Solid::beam(tie_left, tie_right, [0.0, 0.0, 1.0], beam_half),
            PILLAR,
            Look::Flat,
        );
        m.try_add(budget, trestle);
    }
}

/// Builds the bowstring: the level deck on four corner legs, then its bowstring truss.
fn bowstring(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    if !add_e(
        m,
        budget,
        bounds,
        [0.0, 1.0],
        BOWSTRING_DECK_Q,
        BOWSTRING_DECK_T,
        DECK,
    ) {
        return;
    }
    let height = bounds.height();
    let length = bounds.length();
    let base_y = bounds.min()[1];
    let leg_half = length * BOWSTRING_LEG_HALF;
    let leg_height = height * BOWSTRING_DECK_T[0];
    let mut legs = Model::new();
    for p in BOWSTRING_LEG_P {
        for q in BOWSTRING_LEG_Q {
            legs.push(post(
                [frame_x(bounds, p), base_y, frame_z(bounds, q)],
                leg_height,
                leg_half,
                PILLAR,
            ));
        }
    }
    if !m.try_add(budget, legs) {
        return;
    }
    let z = frame_z(bounds, BOWSTRING_TRUSS_Q);
    let deck_top_t = BOWSTRING_DECK_T[1];
    let half = length * BOWSTRING_MEMBER_HALF;
    let across = [0.0, 0.0, 1.0];
    let mut truss = Model::new();
    for pair in BOWSTRING_TRUSS_P_T.windows(2) {
        let [a, b] = pair else {
            continue;
        };
        let a = [frame_x(bounds, a[0]), frame_y(bounds, a[1]), z];
        let b = [frame_x(bounds, b[0]), frame_y(bounds, b[1]), z];
        truss.add(Solid::beam(a, b, across, half), BOWSTRING_TRUSS, Look::Flat);
    }
    for &[p, t] in BOWSTRING_TRUSS_P_T
        .get(1..BOWSTRING_TRUSS_P_T.len() - 1)
        .unwrap_or_default()
    {
        let top = [frame_x(bounds, p), frame_y(bounds, t), z];
        let bottom = [frame_x(bounds, p), frame_y(bounds, deck_top_t), z];
        truss.add(
            Solid::beam(top, bottom, across, half),
            BOWSTRING_TRUSS,
            Look::Flat,
        );
    }
    m.try_add(budget, truss);
}

/// Builds the cable span: a level deck under a symmetric arch rib with hangers.
fn cable_span(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    if !add_e(
        m,
        budget,
        bounds,
        [0.0, 1.0],
        CABLE_SPAN_DECK_Q,
        CABLE_SPAN_DECK_T,
        DECK,
    ) {
        return;
    }
    let z = frame_z(bounds, CABLE_SPAN_RIB_Q);
    let half = bounds.length() * CABLE_SPAN_MEMBER_HALF;
    let across = [0.0, 0.0, 1.0];
    let mut rib = Model::new();
    for pair in CABLE_SPAN_RIB_P_T.windows(2) {
        let [a, b] = pair else {
            continue;
        };
        let a = [frame_x(bounds, a[0]), frame_y(bounds, a[1]), z];
        let b = [frame_x(bounds, b[0]), frame_y(bounds, b[1]), z];
        rib.add(Solid::beam(a, b, across, half), BOWSTRING_TRUSS, Look::Flat);
    }
    for p in CABLE_SPAN_HANGER_P {
        let t = rib_height(p);
        let top = [frame_x(bounds, p), frame_y(bounds, t), z];
        let bottom = [frame_x(bounds, p), frame_y(bounds, CABLE_SPAN_DECK_T[1]), z];
        rib.add(
            Solid::beam(top, bottom, across, half),
            BOWSTRING_TRUSS,
            Look::Flat,
        );
    }
    m.try_add(budget, rib);
}

/// The height share of the cable span's rib at the `p` share along it.
fn rib_height(p: f32) -> f32 {
    for pair in CABLE_SPAN_RIB_P_T.windows(2) {
        let [a, b] = pair else {
            continue;
        };
        if p >= a[0] && p <= b[0] {
            let span = b[0] - a[0];
            return a[1] + (b[1] - a[1]) * (p - a[0]) / span;
        }
    }
    CABLE_SPAN_DECK_T[1]
}

#[cfg(test)]
mod tests {
    use super::super::bridge_arched::{
        BENT, BENT_BAND_DEPTH, BENT_BAND_WIDTH, BENT_CAP_H, BENT_CROWN_OVERLAP, BENT_FOOT_H,
        BENT_LEG_DEPTH, BENT_LEG_WIDTH, BENT_LEG_Z, FOOTBRIDGE, FOOTBRIDGE_DEPTH, bent_band,
        bent_band_bounds, footbridge_band,
    };
    use super::*;
    use crate::solid::{cross, dot, facet};
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use std::collections::BTreeMap;
    use stunt_core::world::OpenModelMesh;

    const TRUSS_DECK_ROW: &str = r#"{ kind = "truss_deck" }"#;
    const PILLAR_PAIR_ROW: &str = r#"{ kind = "pillar_pair" }"#;
    const ROPE_FOOTBRIDGE_ROW: &str = r#"{ kind = "rope_footbridge" }"#;
    const ROAD_DECK_ROW: &str = r#"{ kind = "road_deck" }"#;
    const PLANK_DECK_ROW: &str = r#"{ kind = "plank_deck" }"#;
    const RAMP_DECK_ROW: &str = r#"{ kind = "ramp_deck" }"#;
    const PEAKED_RAMP_ROW: &str = r#"{ kind = "peaked_ramp" }"#;
    const APPROACH_ROW: &str = r#"{ kind = "approach" }"#;
    const BRACED_SPAN_ROW: &str = r#"{ kind = "braced_span" }"#;
    const TRESTLE_BENT_ROW: &str = r#"{ kind = "trestle_bent" }"#;
    const PIER_WALL_ROW: &str = r#"{ kind = "pier_wall" }"#;
    const PIER_BLOCK_ROW: &str = r#"{ kind = "pier_block" }"#;
    const ABUTMENT_ROW: &str = r#"{ kind = "abutment" }"#;
    const PORTAL_ROW: &str = r#"{ kind = "portal" }"#;
    const FOOTBRIDGE_ROW: &str = r#"{ kind = "footbridge" }"#;
    const PIER_BENT_ROW: &str = r#"{ kind = "pier_bent" }"#;
    const POST_RAMP_ROW: &str = r#"{ kind = "post_ramp" }"#;
    const PIER_RAMP_ROW: &str = r#"{ kind = "pier_ramp" }"#;
    const TRESTLE_RAMP_ROW: &str = r#"{ kind = "trestle_ramp" }"#;
    const BOWSTRING_ROW: &str = r#"{ kind = "bowstring" }"#;
    const CABLE_SPAN_ROW: &str = r#"{ kind = "cable_span" }"#;
    const PYLON_ROW: &str = r#"{ kind = "pylon_frame", features = ["deck", "stays"] }"#;
    const TOWER_WALL_ROW: &str = r#"{ kind = "tower_wall", features = ["twin_arches"] }"#;
    const VIADUCT_ROW: &str = r#"{ kind = "viaduct" }"#;
    const PYLON_DECK_ROW: &str = r#"{ kind = "pylon_frame", features = ["deck"] }"#;
    const WINDOW_WALL_ROW: &str = r#"{ kind = "tower_wall", features = ["window"] }"#;
    const NOTCH_WALL_ROW: &str = r#"{ kind = "tower_wall", features = ["notch"] }"#;

    const STRIP_ROW: &str = r#"{ kind = "strip" }"#;

    const ALL_ROWS: [&str; 28] = [
        TRUSS_DECK_ROW,
        PILLAR_PAIR_ROW,
        ROPE_FOOTBRIDGE_ROW,
        ROAD_DECK_ROW,
        PLANK_DECK_ROW,
        RAMP_DECK_ROW,
        PEAKED_RAMP_ROW,
        APPROACH_ROW,
        BRACED_SPAN_ROW,
        TRESTLE_BENT_ROW,
        PIER_WALL_ROW,
        PIER_BLOCK_ROW,
        ABUTMENT_ROW,
        PORTAL_ROW,
        FOOTBRIDGE_ROW,
        PIER_BENT_ROW,
        POST_RAMP_ROW,
        PIER_RAMP_ROW,
        TRESTLE_RAMP_ROW,
        BOWSTRING_ROW,
        CABLE_SPAN_ROW,
        STRIP_ROW,
        PYLON_ROW,
        TOWER_WALL_ROW,
        VIADUCT_ROW,
        PYLON_DECK_ROW,
        WINDOW_WALL_ROW,
        NOTCH_WALL_ROW,
    ];

    fn row(text: &str) -> toml::Value {
        let doc: toml::Value = toml::from_str(&format!("p = {text}")).expect("TOML row");
        doc.get("p").cloned().expect("row value")
    }

    fn case(label: &'static str, text: &'static str) -> RecipeCase<'static, Params> {
        let params: Params = row(text).try_into().expect("params");
        RecipeCase {
            label,
            params,
            toml: text,
            flat: false,
        }
    }

    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    fn mesh_bounds(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(p[axis]);
                    hi[axis] = hi[axis].max(p[axis]);
                }
            }
        }
        (lo, hi)
    }

    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn closed_and_outward(mesh: &OpenModelMesh) -> bool {
        if mesh.triangles.is_empty() {
            return false;
        }
        let bits = |p: [f32; 3]| p.map(|v| if v.abs() > 0.0 { v.to_bits() } else { 0 });
        let mut edges = Vec::with_capacity(mesh.triangles.len() * 3);
        let mut volume = 0.0f32;
        for (corners, _) in &mesh.triangles {
            let normal = facet(*corners);
            assert!(dot(normal, normal) > 1e-12, "degenerate triangle");
            let [a, b, c] = *corners;
            volume += dot(a, cross(b, c)) / 6.0;
            let v = corners.map(bits);
            edges.extend([(v[0], v[1]), (v[1], v[2]), (v[2], v[0])]);
        }
        edges.sort_unstable();
        let unique = edges.windows(2).all(|pair| pair.first() != pair.last());
        unique
            && edges
                .iter()
                .all(|&(a, b)| edges.binary_search(&(b, a)).is_ok())
            && volume > 0.0
    }

    fn segment_hits(mesh: &OpenModelMesh, start: [f32; 3], end: [f32; 3]) -> bool {
        let dir = sub(end, start);
        for (corners, _) in &mesh.triangles {
            let [a, b, c] = *corners;
            let e1 = sub(b, a);
            let e2 = sub(c, a);
            let h = cross(dir, e2);
            let det = dot(e1, h);
            if det.abs() < 1e-9 {
                continue;
            }
            let inv = 1.0 / det;
            let s = sub(start, a);
            let u = inv * dot(s, h);
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = cross(s, e1);
            let v = inv * dot(dir, q);
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let t = inv * dot(e2, q);
            if (0.0..=1.0).contains(&t) {
                return true;
            }
        }
        false
    }

    /// One connected triangle component of a finished mesh.
    struct Component {
        lo: [f32; 3],
        hi: [f32; 3],
    }

    impl Component {
        fn size(&self) -> [f32; 3] {
            [0, 1, 2].map(|a| self.hi[a] - self.lo[a])
        }

        fn centre(&self) -> [f32; 3] {
            [0, 1, 2].map(|a| f32::midpoint(self.lo[a], self.hi[a]))
        }
    }

    fn components(mesh: &OpenModelMesh) -> Vec<Component> {
        fn find(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let n = mesh.triangles.len();
        let mut parent: Vec<usize> = (0..n).collect();
        let mut owners: BTreeMap<[u32; 3], usize> = BTreeMap::new();
        for (i, (corners, _)) in mesh.triangles.iter().enumerate() {
            for p in corners {
                let key = p.map(|v| if v.abs() > 0.0 { v.to_bits() } else { 0 });
                if let Some(&other) = owners.get(&key) {
                    let a = find(&mut parent, i);
                    let b = find(&mut parent, other);
                    if a != b {
                        parent[b] = a;
                    }
                } else {
                    owners.insert(key, i);
                }
            }
        }
        let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in 0..n {
            let root = find(&mut parent, i);
            groups.entry(root).or_default().push(i);
        }
        groups
            .into_values()
            .map(|triangles| {
                let mut lo = [f32::INFINITY; 3];
                let mut hi = [f32::NEG_INFINITY; 3];
                for &i in &triangles {
                    if let Some((corners, _)) = mesh.triangles.get(i) {
                        for p in corners {
                            for (axis, value) in p.iter().enumerate() {
                                lo[axis] = lo[axis].min(*value);
                                hi[axis] = hi[axis].max(*value);
                            }
                        }
                    }
                }
                Component { lo, hi }
            })
            .collect()
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            case("truss-deck", TRUSS_DECK_ROW),
            case("pillar-pair", PILLAR_PAIR_ROW),
            case("rope-footbridge", ROPE_FOOTBRIDGE_ROW),
            case("road-deck", ROAD_DECK_ROW),
            case("plank-deck", PLANK_DECK_ROW),
            case("ramp-deck", RAMP_DECK_ROW),
            case("peaked-ramp", PEAKED_RAMP_ROW),
            case("approach", APPROACH_ROW),
            case("braced-span", BRACED_SPAN_ROW),
            case("trestle-bent", TRESTLE_BENT_ROW),
            case("pier-wall", PIER_WALL_ROW),
            case("pier-block", PIER_BLOCK_ROW),
            case("abutment", ABUTMENT_ROW),
            case("portal", PORTAL_ROW),
            case("footbridge", FOOTBRIDGE_ROW),
            case("pier-bent", PIER_BENT_ROW),
            case("post-ramp", POST_RAMP_ROW),
            case("pier-ramp", PIER_RAMP_ROW),
            case("trestle-ramp", TRESTLE_RAMP_ROW),
            case("bowstring", BOWSTRING_ROW),
            case("cable-span", CABLE_SPAN_ROW),
            case("strip", STRIP_ROW),
            case("pylon", PYLON_ROW),
            case("tower-wall", TOWER_WALL_ROW),
            case("viaduct", VIADUCT_ROW),
            case("pylon-deck", PYLON_DECK_ROW),
            case("window-wall", WINDOW_WALL_ROW),
            case("notch-wall", NOTCH_WALL_ROW),
        ];
        check_recipe::<Bridge>(
            &cases,
            &[
                (12, 40),
                (20, 2),
                (68, 0),
                (10, 0),
                (34, 2),
                (4, 0),
                (4, 0),
                (36, 1),
                (52, 1),
                (32, 1),
                (64, 1),
                (16, 0),
                (46, 0),
                (60, 1),
                (20, 2),
                (12, 0),
                (44, 1),
                (174, 1),
                (36, 0),
                (12, 0),
                (12, 0),
                (20, 0),
                (36, 0),
                (112, 2),
                (145, 2),
                (92, 0),
                (18, 0),
                (30, 0),
                (12, 0),
            ],
            CheckOpts {
                fit: Bridge::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn kind_is_the_only_required_parameter() {
        for text in ALL_ROWS {
            check_row(Bridge::NAME, row(text)).unwrap_or_else(|err| panic!("{text}: {err}"));
        }
        for bad in [
            "{}",
            r#"{ kind = "arch" }"#,
            r#"{ kind = "truss_deck", bays = 4 }"#,
            r#"{ kind = "footbridge", rise = 1.0 }"#,
        ] {
            let err = check_row(Bridge::NAME, row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Bridge::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn rope_footbridge_has_separate_short_boards_with_distinct_centres() {
        let size = [0.5, 0.6, 3.0];
        let mesh = build_row(Bridge::NAME, row(ROPE_FOOTBRIDGE_ROW), &site(size, 2000))
            .expect("rope footbridge builds");
        let boards: Vec<Component> = components(&mesh)
            .into_iter()
            .filter(|c| c.size()[0] > size[0] * 0.5)
            .collect();
        let mut zs: Vec<f32> = boards.iter().map(|c| c.centre()[2]).collect();
        zs.sort_by(f32::total_cmp);
        assert!(boards.len() >= 6, "boards: {}", boards.len());
        for board in &boards {
            assert!(
                board.size()[2] <= size[2] * 0.2,
                "board z length {} over 0.2 of {}",
                board.size()[2],
                size[2]
            );
        }
        zs.dedup_by(|a, b| (*a - *b).abs() < size[2] * 1e-3);
        assert!(zs.len() >= 6, "distinct board z centres: {}", zs.len());
        assert!(
            !boards.iter().any(|b| b.size()[2] > size[2] * 0.2),
            "no full-width slab spans the deck"
        );
    }

    #[test]
    fn pillar_pair_has_two_disjoint_posts_at_the_z_ends() {
        let size = [1.0, 8.0, 18.0];
        let mesh = build_row(Bridge::NAME, row(PILLAR_PAIR_ROW), &site(size, 2000))
            .expect("pillar pair builds");
        let posts: Vec<Component> = components(&mesh)
            .into_iter()
            .filter(|c| c.size()[1] > size[1] * 0.5)
            .collect();
        assert_eq!(posts.len(), 2, "two posts");
        let mut zs: Vec<f32> = posts
            .iter()
            .map(|c| (c.centre()[2] + size[2] / 2.0) / size[2])
            .collect();
        zs.sort_by(f32::total_cmp);
        for (got, want) in zs.iter().zip([PILLAR_Z0, PILLAR_Z1]) {
            assert!((got - want).abs() < 1e-3, "post z share {got} != {want}");
        }
        let mut ranges: Vec<(f32, f32)> = posts
            .iter()
            .map(|c| {
                (
                    (c.lo[2] + size[2] / 2.0) / size[2],
                    (c.hi[2] + size[2] / 2.0) / size[2],
                )
            })
            .collect();
        ranges.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(
            ranges[0].1 < ranges[1].0,
            "posts disjoint: {}..{} and {}..{}",
            ranges[0].0,
            ranges[0].1,
            ranges[1].0,
            ranges[1].1
        );
    }

    #[test]
    fn truss_deck_stays_within_budget_with_lattice_along_z() {
        let size = [8.0, 1.0, 8.0];
        let mesh = build_row(Bridge::NAME, row(TRUSS_DECK_ROW), &site(size, 200))
            .expect("truss deck builds");
        assert!(
            mesh.triangles.len() <= 200,
            "within budget: {}",
            mesh.triangles.len()
        );
        let ochre = LATTICE.0;
        let mut points = Vec::new();
        for (i, (corners, _)) in mesh.triangles.iter().enumerate() {
            if mesh.corner_colours.get(i) == Some(&[ochre; 3]) {
                points.extend_from_slice(corners);
            }
        }
        assert!(!points.is_empty(), "ochre lattice present");
        let z_lo = points.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min);
        let z_hi = points
            .iter()
            .map(|p| p[2])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            z_lo <= -size[2] / 2.0 + 1e-3 && z_hi >= size[2] / 2.0 - 1e-3,
            "lattice spans z: {z_lo}..{z_hi}"
        );
        let x_limit = size[0] * 0.4;
        assert!(
            points.iter().all(|p| p[0].abs() >= x_limit),
            "lattice stays near the two sides"
        );
        let x_lo = points.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
        let x_hi = points
            .iter()
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            x_lo <= -x_limit && x_hi >= x_limit,
            "both side panels present: {x_lo}..{x_hi}"
        );
    }

    #[test]
    fn plank_deck_has_separate_boards_spanning_the_full_length() {
        let size = [4.0, 0.5, 8.0];
        let mesh = build_row(Bridge::NAME, row(PLANK_DECK_ROW), &site(size, 200))
            .expect("plank deck builds");
        let boards = components(&mesh);
        assert!(boards.len() >= 6, "boards: {}", boards.len());
        let min_z = -size[2] / 2.0;
        let max_z = size[2] / 2.0;
        let mut z_lo = f32::INFINITY;
        let mut z_hi = f32::NEG_INFINITY;
        for board in &boards {
            assert!(
                (board.lo[2] - min_z).abs() < size[2] * 1e-3
                    && (board.hi[2] - max_z).abs() < size[2] * 1e-3,
                "board z range {:?}..{:?} spans {min_z}..{max_z}",
                board.lo,
                board.hi
            );
            z_lo = z_lo.min(board.lo[2]);
            z_hi = z_hi.max(board.hi[2]);
        }
        assert!(
            z_lo <= min_z + size[2] * 1e-3 && z_hi >= max_z - size[2] * 1e-3,
            "boards together span z: {z_lo}..{z_hi}"
        );
    }

    #[test]
    fn braced_span_braces_reach_from_each_leg_to_the_deck_underside() {
        let bounds = Box3::from_size([4.0, 6.0, 8.0]).expect("a box");
        let [width, height, length] = bounds.size();
        let min = bounds.min();
        let max = bounds.max();
        let cx = bounds.center()[0];
        let half = width * SPAN_LEG_HALF;
        let deck_y = min[1] + height * SPAN_DECK_BOTTOM;
        let braces = braced_span_braces(bounds);
        assert_eq!(braces.len(), 4, "four knee braces");
        for (a, b) in braces {
            assert!(
                a[1] >= min[1] && a[1] <= deck_y,
                "brace start y {} is on the leg",
                a[1]
            );
            assert!(
                ((a[0] - cx).abs() - half).abs() < 1e-4,
                "brace start x {} is on a leg side",
                a[0]
            );
            let on_leg = [SPAN_LEG_Z0, SPAN_LEG_Z1].iter().any(|share| {
                let z = min[2] + length * *share;
                (a[2] - z).abs() <= half + 1e-4
            });
            assert!(on_leg, "brace start z {} is over a leg", a[2]);
            assert!(
                (b[1] - deck_y).abs() < 1e-4,
                "brace end y {} is on the deck underside",
                b[1]
            );
            assert!(
                b[0] >= min[0] && b[0] <= max[0] && b[2] >= min[2] && b[2] <= max[2],
                "brace end {b:?} is under the deck footprint"
            );
        }
        let mesh = build_row(
            Bridge::NAME,
            row(BRACED_SPAN_ROW),
            &site([4.0, 6.0, 8.0], 520),
        )
        .expect("braced span builds");
        let olive = OLIVE.0;
        let olive_tris = mesh
            .triangles
            .iter()
            .enumerate()
            .filter(|(i, _)| mesh.corner_colours.get(*i) == Some(&[olive; 3]))
            .count();
        assert_eq!(olive_tris, 4 * 12, "four straight olive braces in the mesh");
    }

    #[test]
    fn road_deck_is_flat_with_a_centre_stripe_and_edge_rails() {
        let size = [4.0, 1.0, 8.0];
        let bounds = Box3::from_size(size).expect("a box");
        let layout = road_deck_layout(bounds);
        assert!(layout.slab.min()[1].abs() < 1e-5, "slab on the floor");
        assert!(
            (layout.slab.max()[1] - size[1] * ROAD_SLAB_TOP).abs() < 1e-5,
            "slab flat at {}",
            layout.slab.max()[1]
        );
        assert!(
            (layout.stripe.min()[1] - layout.slab.max()[1]).abs() < 1e-5,
            "stripe sits on the slab top"
        );
        assert!(
            layout.stripe.max()[1] > layout.stripe.min()[1]
                && layout.stripe.max()[1] <= bounds.max()[1] + 1e-5
        );
        assert!(
            (layout.stripe.min()[0] - (bounds.min()[0] + size[0] * ROAD_STRIPE_X0)).abs() < 1e-5
                && (layout.stripe.max()[0] - (bounds.min()[0] + size[0] * ROAD_STRIPE_X1)).abs()
                    < 1e-5,
            "stripe x range {:?}..{:?}",
            layout.stripe.min(),
            layout.stripe.max()
        );
        let top = layout.slab.max()[1];
        for edge in layout.edges {
            for point in edge {
                assert!((point[1] - top).abs() < 1e-5, "rail base on slab top");
            }
            assert!(
                (edge[0][2] - bounds.min()[2]).abs() < 1e-5
                    && (edge[1][2] - bounds.max()[2]).abs() < 1e-5,
                "rail runs the full length"
            );
        }
        assert!(
            layout.edges[0][0][0] < layout.edges[1][0][0],
            "rails on opposite long edges"
        );
    }

    #[test]
    fn ramp_deck_slopes_up_along_z_with_a_narrow_centre_stripe() {
        let bounds = Box3::from_size([4.0, 6.0, 10.0]).expect("a box");
        let points = ramp_deck_points(bounds);
        let heights = ramp_deck_top_heights(bounds);
        assert!(
            heights[0] < heights[1],
            "ramp top height at z=0 {} against z=end {}",
            heights[0],
            heights[1]
        );
        assert!(points.stripe_to[2] > points.stripe_from[2]);
        let base = ramp(points.base_from, points.base_to, bounds.width(), ROAD_GREY);
        let stripe = ramp(
            points.stripe_from,
            points.stripe_to,
            bounds.width() * RAMP_STRIPE_WIDTH,
            STRIPE,
        );
        let base_bounds = base.bounds().expect("base ramp");
        let stripe_bounds = stripe.bounds().expect("stripe ramp");
        assert!(
            stripe_bounds.size()[0] < base_bounds.size()[0],
            "stripe narrower than the slab"
        );
        assert!(
            stripe_bounds.max()[1] > base_bounds.max()[1],
            "stripe stands proud of the slab"
        );
    }

    #[test]
    fn approach_rises_to_a_two_leg_bent_with_a_cross_cap_and_kerbs() {
        let size = [6.0, 6.0, 12.0];
        let bounds = Box3::from_size(size).expect("a box");
        let (from, to) = approach_slope(bounds);
        assert!(to[1] > from[1], "road rises in y");
        assert!(to[2] > from[2], "road rises along z");
        assert!((to[2] - bounds.max()[2]).abs() < 1e-5, "high end at z end");
        let bases = approach_leg_bases(bounds);
        for (base, share) in bases.iter().zip([APPROACH_LEG_X0, APPROACH_LEG_X1]) {
            let x_share = (base[0] - bounds.min()[0]) / size[0];
            assert!((x_share - share).abs() < 1e-5, "leg x share {x_share}");
            assert!((base[1] - bounds.min()[1]).abs() < 1e-5, "leg on ground");
            assert!(base[2] > bounds.center()[2], "leg at the high end");
        }
        let cap = approach_cap_bounds(bounds);
        assert!(
            cap.min()[0] <= bases[0][0] && cap.max()[0] >= bases[1][0],
            "cap spans both legs across x"
        );
        assert!(
            cap.min()[1] > bounds.min()[1] && cap.max()[1] > cap.min()[1],
            "cap beam off the ground"
        );
        assert!(
            cap.min()[2] <= bases[0][2] && cap.max()[2] >= bases[0][2],
            "cap over the high-end legs"
        );
        let kerbs = approach_kerb_centres(bounds);
        assert!(kerbs[0] < bounds.center()[0] && kerbs[1] > bounds.center()[0]);
        let kerb_half = size[0] * APPROACH_KERB_WIDTH / 2.0;
        assert!(
            (kerbs[0] - kerb_half - bounds.min()[0]).abs() < 1e-4
                && (kerbs[1] + kerb_half - bounds.max()[0]).abs() < 1e-4,
            "kerbs sit on the outer edges"
        );
        let road_half = size[0] * (1.0 - 2.0 * (APPROACH_KERB_WIDTH - APPROACH_KERB_OVERLAP)) / 2.0;
        assert!(
            kerbs[0] + kerb_half >= bounds.center()[0] - road_half - 1e-4
                && kerbs[1] - kerb_half <= bounds.center()[0] + road_half + 1e-4,
            "kerbs and road overlap without a gap"
        );
    }

    #[test]
    fn peaked_ramp_rises_to_a_mid_peak_and_falls() {
        let bounds = Box3::from_size([2.0, 4.0, 12.0]).expect("a box");
        let points = peaked_ramp_points(bounds);
        let mid_z = bounds.center()[2];
        assert!(
            points.left_to[2] >= mid_z
                && points.right_to[2] <= mid_z
                && (points.left_to[2] - points.right_to[2]).abs() < bounds.length() * 0.05,
            "both slabs meet around the mid peak"
        );
        assert!(
            points.left_from[1] < points.left_to[1] && points.left_from[2] < points.left_to[2],
            "left slab rises up +z to the peak"
        );
        assert!(
            points.right_from[1] < points.right_to[1] && points.right_from[2] > points.right_to[2],
            "right slab rises up -z to the peak"
        );
        let low = peaked_ramp_top(bounds, bounds.min()[2]);
        let peak = peaked_ramp_top(bounds, mid_z);
        let high = peaked_ramp_top(bounds, bounds.max()[2]);
        assert!(
            peak > low && peak > high,
            "peak {peak} over ends {low}, {high}"
        );
        assert!((low - high).abs() < 1e-4, "both ends at the same height");
        assert!(PEAK_BOARD_Z.is_sorted_by(|a, b| a < b));
    }

    #[test]
    fn ramps_rise_along_their_length() {
        for (label, text, size) in [
            ("post-ramp", POST_RAMP_ROW, [8.0f32, 8.0, 120.0]),
            ("pier-ramp", PIER_RAMP_ROW, [8.0, 16.0, 132.0]),
            ("trestle-ramp", TRESTLE_RAMP_ROW, [16.0, 16.0, 144.0]),
        ] {
            let mesh = build_row(Bridge::NAME, row(text), &site(size, 2000))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            let deck_colour = DECK.0;
            let mut points = Vec::new();
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                if mesh.corner_colours.get(index) == Some(&[deck_colour; 3]) {
                    points.extend_from_slice(corners);
                }
            }
            assert!(!points.is_empty(), "{label}: deck present");
            let max_y = points.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            let min_y = points.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
            let min_z = -size[2] / 2.0;
            let max_z = size[2] / 2.0;
            let tol = size[2] * 1e-3;
            let top_z_min = points
                .iter()
                .filter(|p| (p[1] - max_y).abs() <= 1e-3)
                .map(|p| p[2])
                .fold(f32::INFINITY, f32::min);
            let low_z_max = points
                .iter()
                .filter(|p| (p[1] - min_y).abs() <= 1e-3)
                .map(|p| p[2])
                .fold(f32::MIN, f32::max);
            assert!(
                top_z_min >= min_z + 0.9 * size[2] - tol,
                "{label}: highest deck corner at z {top_z_min} is outside the last tenth of {min_z}..{max_z}"
            );
            assert!(
                low_z_max <= min_z + 0.1 * size[2] + tol,
                "{label}: lowest deck corner at z {low_z_max} is outside the first tenth of {min_z}..{max_z}"
            );
        }
    }

    #[test]
    fn bowstring_arches() {
        let size = [64.0f32, 12.0, 8.0];
        let mesh = build_row(Bridge::NAME, row(BOWSTRING_ROW), &site(size, 200))
            .expect("bowstring builds");
        assert!(mesh.triangles.len() <= 200, "within its budget");
        let truss_colour = BOWSTRING_TRUSS.0;
        let deck_colour = DECK.0;
        let half_width = size[0] / 2.0;
        let mut truss = Vec::new();
        let mut deck = Vec::new();
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let Some(colours) = mesh.corner_colours.get(index) else {
                continue;
            };
            if colours.iter().all(|c| *c == truss_colour) {
                truss.extend_from_slice(corners);
            }
            if colours.iter().all(|c| *c == deck_colour) {
                deck.extend_from_slice(corners);
            }
        }
        assert!(!truss.is_empty(), "truss present");
        assert!(!deck.is_empty(), "deck present");
        let p_share = |p: [f32; 3]| (half_width - p[0]) / size[0];
        let max_y = truss.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        for p in truss.iter().filter(|p| (p[1] - max_y).abs() <= 1e-3) {
            let share = p_share(*p);
            assert!(
                (0.3..=0.7).contains(&share),
                "truss highest corner at p {share} is outside 0.3..=0.7"
            );
        }
        let min_y = truss.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let low: Vec<f32> = truss
            .iter()
            .filter(|p| (p[1] - min_y).abs() <= 1e-3)
            .map(|p| p_share(*p))
            .collect();
        assert!(
            low.iter().any(|p| *p < 0.1) && low.iter().any(|p| *p > 0.9),
            "truss lowest corners are at the deck ends: {low:?}"
        );
        assert!(
            truss
                .iter()
                .filter(|p| (0.1..=0.9).contains(&p_share(**p)))
                .all(|p| (p[1] - min_y).abs() > 1e-3),
            "no truss corner between the ends sits as low as the chord ends"
        );
        let deck_max_y = deck.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        let deck_min_y = deck.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        assert!(deck_max_y > deck_min_y, "deck has thickness");
        assert!(
            deck.iter()
                .all(|p| (p[1] - deck_max_y).abs() <= 1e-3 || (p[1] - deck_min_y).abs() <= 1e-3),
            "deck is a level slab"
        );
    }

    #[test]
    fn folded_output_matches_the_pinned_arched_recipe_mesh() {
        let cases = [
            (
                "footbridge",
                FOOTBRIDGE_ROW,
                [1.0, 2.0, 10.0],
                2000,
                100,
                [-0.5, 0.0, -5.0],
                [0.5, 2.0, 5.0],
            ),
            (
                "footbridge",
                FOOTBRIDGE_ROW,
                [1.0, 2.0, 10.0],
                150,
                36,
                [-0.5, 0.0, -5.0],
                [0.5, 2.0, 5.0],
            ),
            (
                "pier-bent",
                PIER_BENT_ROW,
                [3.0, 10.3, 12.0],
                2000,
                184,
                [-1.5, 0.0, -6.0],
                [1.5, 10.3, 6.0],
            ),
            (
                "pier-bent",
                PIER_BENT_ROW,
                [3.0, 10.3, 12.0],
                150,
                120,
                [-1.5, 0.0, -6.0],
                [1.5, 10.3, 6.0],
            ),
        ];
        let round = |v: [f32; 3]| v.map(|x| (x * 1e4).round() / 1e4);
        for (label, text, size, budget, want_tris, want_lo, want_hi) in cases {
            let mesh = build_row(Bridge::NAME, row(text), &site(size, budget))
                .unwrap_or_else(|err| panic!("{label} budget {budget}: {err}"));
            let (lo, hi) = mesh_bounds(&mesh);
            let what = format!("{label} budget {budget}");
            assert_eq!(mesh.triangles.len(), want_tris, "{what}: triangle count");
            assert_eq!(round(lo), want_lo, "{what}: lower bounds");
            assert_eq!(round(hi), want_hi, "{what}: upper bounds");
        }
    }

    #[test]
    fn footbridge_grounds_at_both_approaches_with_a_clear_underpass() {
        let size = [1.0, 2.0, 10.0];
        let mesh = build_row(Bridge::NAME, row(FOOTBRIDGE_ROW), &site(size, 440))
            .expect("footbridge builds");
        assert!(mesh.triangles.len() <= 440, "within budget");
        assert!(mesh.keep_orientation, "kept orientation");
        assert_eq!(mesh.yaw_quarters, 0, "yaw 0");
        let (lo, hi) = mesh_bounds(&mesh);
        for (axis, want_lo, want_hi) in [(0, -0.5, 0.5), (1, 0.0, 2.0), (2, -5.0, 5.0)] {
            assert!(
                (lo[axis] - want_lo).abs() < 1e-4 && (hi[axis] - want_hi).abs() < 1e-4,
                "axis {axis}: {lo:?}..{hi:?}"
            );
        }
        assert!(closed_and_outward(&mesh), "closed and outward");
        let verts = || mesh.triangles.iter().flat_map(|(t, _)| t.iter().copied());
        for end in [-5.0f32, 5.0] {
            let foot_min = verts()
                .filter(|p| (p[2] - end).abs() < 1e-3)
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            assert!(foot_min.abs() <= 1e-4, "approach at z {end}: {foot_min}");
        }
        let top_at = |z: f32| {
            verts()
                .filter(|p| (p[2] - z).abs() < 1e-3)
                .map(|p| p[1])
                .fold(f32::MIN, f32::max)
        };
        assert!(top_at(0.0) > top_at(4.9) + 0.5, "humped walking surface");
        assert!(
            !segment_hits(&mesh, [0.0, 0.02, 0.0], [0.0, 1.65, 0.0]),
            "open under the crown"
        );
    }

    #[test]
    fn pier_bent_has_two_grounded_supports_a_connected_crown_and_open_between_legs() {
        let size = [3.0, 10.3, 12.0];
        let mesh =
            build_row(Bridge::NAME, row(PIER_BENT_ROW), &site(size, 1740)).expect("bent builds");
        assert!(mesh.triangles.len() <= 1740, "within budget");
        assert!(mesh.keep_orientation, "kept orientation");
        assert_eq!(mesh.yaw_quarters, 0, "yaw 0");
        let (lo, hi) = mesh_bounds(&mesh);
        for (axis, want_lo, want_hi) in [(0, -1.5, 1.5), (1, 0.0, 10.3), (2, -6.0, 6.0)] {
            assert!(
                (lo[axis] - want_lo).abs() < 1e-4 && (hi[axis] - want_hi).abs() < 1e-4,
                "axis {axis}: {lo:?}..{hi:?}"
            );
        }
        assert!(closed_and_outward(&mesh), "closed and outward");
        let verts = || mesh.triangles.iter().flat_map(|(t, _)| t.iter().copied());
        for (lo_z, hi_z) in [(-6.0f32, -2.5f32), (2.5, 6.0)] {
            let support_min = verts()
                .filter(|p| p[2] >= lo_z && p[2] <= hi_z)
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            assert!(
                support_min.abs() <= 1e-4,
                "support {lo_z}..{hi_z}: {support_min}"
            );
        }
        let leg_inner = size[2] * (BENT_LEG_Z - BENT_LEG_DEPTH / 2.0);
        assert!(
            !segment_hits(&mesh, [0.0, 0.05, 0.0], [0.0, 8.45, 0.0]),
            "open under the arch crown"
        );
        assert!(
            !segment_hits(
                &mesh,
                [0.0, size[1] * BENT_FOOT_H + 0.2, -(leg_inner - 0.5)],
                [0.0, size[1] * BENT_FOOT_H + 0.2, leg_inner - 0.5]
            ),
            "open between the legs"
        );
        let cap_base = size[1] * (1.0 - BENT_CAP_H);
        let band_top = cap_base + size[1] * BENT_CROWN_OVERLAP;
        let band_half_w = size[0] * BENT_BAND_WIDTH / 2.0;
        let crown_contact = verts().any(|p| {
            (p[0].abs() - band_half_w).abs() < 1e-3
                && (p[1] - band_top).abs() < 1e-3
                && p[2].abs() < 1e-3
        });
        assert!(crown_contact, "band crown reaches the cap at mid-span");
        assert!(
            band_top > cap_base,
            "the arch crown overlaps the cap: {band_top} vs {cap_base}"
        );
        let foot_h = size[1] * BENT_FOOT_H;
        let leg_offset = size[2] * BENT_LEG_Z;
        for sign in [-1.0f32, 1.0] {
            let leg_z = sign * leg_offset;
            assert!(
                verts().any(|p| {
                    (p[1] - foot_h).abs() < 1e-4
                        && (p[2] - leg_z).abs() < size[2] * BENT_LEG_DEPTH / 2.0
                        && p[0].abs() <= size[0] * BENT_LEG_WIDTH / 2.0
                }),
                "leg {sign} meets its foot at y {foot_h}"
            );
            assert!(
                verts().any(|p| {
                    (p[1] - cap_base).abs() < 1e-4
                        && (p[2] - leg_z).abs() < size[2] * BENT_LEG_DEPTH / 2.0
                        && p[0].abs() <= size[0] * BENT_LEG_WIDTH / 2.0
                }),
                "leg {sign} meets the cap at y {cap_base}"
            );
        }
    }

    #[test]
    fn both_kinds_use_the_curved_band_part() {
        let bounds = Box3::from_size([4.0, 6.0, 4.0]).expect("a box");
        let detail = Detail::from_budget(440);
        let footbridge_band = footbridge_band(bounds, detail);
        let footbridge_size = footbridge_band.bounds().expect("band").size();
        let mut footbridge = Model::new();
        Bridge::build(
            &Params {
                kind: Kind::Footbridge,
                features: Vec::new(),
            },
            &site([4.0, 6.0, 4.0], 440),
            &mut footbridge,
        );
        let direct = footbridge.finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        let shared = footbridge_band.finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        assert_eq!(
            direct, shared,
            "footbridge uses the shared curved_band helper"
        );
        let direct_band = curved_band(
            bounds,
            bounds.height() * (1.0 - FOOTBRIDGE_DEPTH),
            bounds.height() * FOOTBRIDGE_DEPTH,
            detail,
            FOOTBRIDGE,
        )
        .finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        assert_eq!(
            direct, direct_band,
            "footbridge matches curved_band directly"
        );

        let bent_band = bent_band(bounds, detail);
        let bent_size = bent_band.bounds().expect("band").size();
        let mut bent = Model::new();
        Bridge::build(
            &Params {
                kind: Kind::PierBent,
                features: Vec::new(),
            },
            &site([4.0, 6.0, 4.0], 440),
            &mut bent,
        );
        let total = bent.finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        let band = bent_band.finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        let direct_bent_box = bent_band_bounds(bounds);
        let direct_bent_band = curved_band(
            direct_bent_box,
            direct_bent_box.height() - bounds.height() * BENT_BAND_DEPTH,
            bounds.height() * BENT_BAND_DEPTH,
            detail,
            BENT,
        )
        .finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        assert_eq!(
            band, direct_bent_band,
            "bent arch matches curved_band directly"
        );
        assert_eq!(
            total.triangles[..band.triangles.len()],
            band.triangles[..],
            "bent starts with the shared curved_band helper"
        );
        assert_eq!(
            total.corner_colours[..band.triangles.len()],
            band.corner_colours[..]
        );
        assert_eq!(
            total.corner_normals[..band.triangles.len()],
            band.corner_normals[..]
        );
        assert!(
            (0..3).any(|axis| (bent_size[axis] - footbridge_size[axis]).abs() > 0.5),
            "the two kinds give the helper distinct bounds: {footbridge_size:?} vs {bent_size:?}"
        );
    }

    #[test]
    fn lower_budgets_stay_closed_within_budget() {
        for kind in [Kind::Footbridge, Kind::PierBent] {
            for size in [[1.0, 2.0, 10.0], [3.0, 10.3, 12.0]] {
                for budget in [Bridge::FLOOR, 200, 440, 1740, 2000] {
                    let params = Params {
                        kind,
                        features: Vec::new(),
                    };
                    let site = site(size, budget);
                    let mut m = Model::new();
                    Bridge::build(&params, &site, &mut m);
                    let mesh = m.finish_with(size, FitMode::Stretch);
                    assert!(
                        u32::try_from(mesh.triangles.len()).expect("fits") <= budget,
                        "{kind:?} {size:?} budget {budget}"
                    );
                    assert!(closed_and_outward(&mesh), "{kind:?} {budget}");
                }
            }
        }
    }

    fn built(text: &'static str, size: [f32; 3]) -> OpenModelMesh {
        let params: Params = row(text).try_into().expect("params");
        let mut m = Model::new();
        Bridge::build(&params, &site(size, 1500), &mut m);
        m.finish_with(size, FitMode::Stretch)
    }

    #[test]
    fn the_tower_kinds_drop_no_piece_at_their_rows_budgets() {
        for (text, size, tris, near) in [
            (PYLON_ROW, [16.0, 19.06, 8.0], 145, 2),
            (PYLON_ROW, [16.0, 19.0, 8.0], 70, 0),
            (PYLON_ROW, [16.0, 19.0, 8.0], 32, 0),
            (PYLON_DECK_ROW, [16.0, 19.0, 8.0], 18, 0),
            (TOWER_WALL_ROW, [11.98, 15.98, 2.0], 112, 2),
            (TOWER_WALL_ROW, [12.0, 16.0, 2.0], 72, 0),
            (WINDOW_WALL_ROW, [12.0, 16.0, 2.0], 30, 0),
            (NOTCH_WALL_ROW, [12.0, 16.0, 2.0], 12, 0),
            (VIADUCT_ROW, [4.02, 6.9, 17.24], 92, 0),
        ] {
            let params: Params = row(text).try_into().expect("params");
            let count = |mut left: Budget| {
                let before = left.left();
                let mut m = Model::new();
                let b = Box3::try_new([0.0; 3], size).expect("box");
                let detail = Detail::from_budget(budget(tris, near));
                let has = |f| params.features.contains(&f);
                match params.kind {
                    Kind::PylonFrame => bridge_towers::pylon_frame(
                        b,
                        has(Feature::Deck),
                        has(Feature::Stays),
                        &mut left,
                        &mut m,
                    ),
                    Kind::TowerWall => {
                        let opening = params.features[0];
                        bridge_towers::tower_wall(b, opening, detail, &mut left, &mut m);
                    }
                    _ => bridge_towers::viaduct(b, &mut left, &mut m),
                }
                assert_eq!(before - left.left(), m.tris(), "{text}");
                m.tris()
            };
            let at = |budget| site(size, budget).budget();
            assert_eq!(count(at(budget(tris, near))), count(at(100_000)), "{text}");
        }
    }

    #[test]
    fn the_far_walls_open_as_their_shapes_do() {
        let size = [12.0, 16.0, 2.0];
        let through =
            |mesh: &OpenModelMesh, x: f32, y: f32| segment_hits(mesh, [x, y, -2.0], [x, y, 2.0]);
        let window = built(WINDOW_WALL_ROW, size);
        for x in [-4.0, 0.0, 4.0] {
            assert!(!through(&window, x, 11.0), "the window is blocked at x {x}");
        }
        assert!(through(&window, 0.0, 14.6), "the window has no lintel");
        let notch = built(NOTCH_WALL_ROW, size);
        for y in [8.3, 11.0, 14.6, 15.8] {
            assert!(!through(&notch, 0.0, y), "the notch is blocked at y {y}");
        }
        for x in [-5.3, 5.3] {
            assert!(through(&notch, x, 15.8), "no horn at x {x}");
        }
    }

    #[test]
    fn the_twin_arches_are_open_down_to_the_road() {
        let size = [12.0, 16.0, 2.0];
        let mesh = built(TOWER_WALL_ROW, size);
        let through = |x: f32, y: f32| segment_hits(&mesh, [x, y, -2.0], [x, y, 2.0]);
        for x in [-4.0, -2.6, -0.5, 0.5, 2.6, 4.0] {
            assert!(!through(x, 8.05), "a sill or pier blocks the road at x {x}");
        }
        for x in [-2.6, 2.6] {
            assert!(!through(x, 11.0), "the opening at x {x} is blocked");
            assert!(
                segment_hits(&mesh, [x, 8.1, -0.98], [x, 7.9, -0.98]),
                "no road at the wall's face"
            );
            assert!(
                segment_hits(&mesh, [x, 8.1, 0.0], [x, 7.9, 0.0]),
                "no road under the arch"
            );
        }
        assert!(
            through(0.05, 11.0),
            "the pier between the openings is missing"
        );
    }

    #[test]
    fn the_tower_walls_ends_are_solid() {
        let mesh = built(TOWER_WALL_ROW, [12.0, 16.0, 2.0]);
        let end = |y: f32| segment_hits(&mesh, [-7.0, y, 0.01], [-5.4, y, 0.01]);
        assert!(end(1.0) && end(4.0) && end(7.0), "a slot runs up the end");
    }

    #[test]
    fn the_pylons_stays_meet_the_next_spans_and_clear_the_road() {
        let size = [16.0, 19.06, 8.0];
        let mesh = built(PYLON_ROW, size);
        // No piece crosses the traffic: the road is clear up to 4.5 m, but for the legs' lean.
        for x in [-3.0, -2.0, 0.0, 2.0, 3.0] {
            for y in [8.3, 10.0, 12.5] {
                assert!(
                    !segment_hits(&mesh, [x, y, -4.1], [x, y, 4.1]),
                    "the road is blocked at x {x}, y {y}"
                );
            }
        }
        // The adjoining cables start 16 m up over both road edges.
        for x in [-4.0f32, 4.0] {
            for z in [-3.98, 3.98] {
                assert!(
                    segment_hits(&mesh, [x, 16.3, z], [x, 15.7, z]),
                    "no stay end at x {x}, z {z}"
                );
            }
        }
        // The road ends level with the adjoining decks and no wider than them.
        assert!(segment_hits(&mesh, [2.0, 8.1, 3.9], [2.0, 7.9, 3.9]));
        assert!(!segment_hits(&mesh, [4.3, 9.0, 3.9], [4.3, 7.0, 3.9]));
    }

    #[test]
    fn the_viaduct_is_open_between_its_posts() {
        let size = [4.0, 6.9, 17.2];
        let mesh = built(VIADUCT_ROW, size);
        let across = |z: f32| segment_hits(&mesh, [-3.0, 2.0, z], [3.0, 2.0, z]);
        assert!(!across(0.0), "the middle span is blocked");
        assert!(across(-6.0) && across(6.0), "a long post is missing");
    }

    #[test]
    fn the_viaducts_braces_stand_on_the_ground_inside_its_posts() {
        let size = [4.0, 6.9, 17.2];
        let mesh = built(VIADUCT_ROW, size);
        // A brace's corners at ground level, told from a post's by their x.
        let feet: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| *corners)
            .filter(|p| p[1] < 0.01 && (p[0].abs() - 1.968).abs() < 0.005)
            .collect();
        assert!(!feet.is_empty(), "no brace reaches the ground");
        for foot in feet {
            let along = foot[2].abs() - 0.35 * size[2];
            assert!(along.abs() <= 0.025 * size[2], "a foot is outside its post");
        }
    }

    #[test]
    fn a_bridge_feature_belongs_to_its_kind() {
        for bad in [
            r#"{ kind = "viaduct", features = ["deck"] }"#,
            r#"{ kind = "pylon_frame", features = ["twin_arches"] }"#,
            r#"{ kind = "tower_wall" }"#,
            r#"{ kind = "tower_wall", features = ["window", "notch"] }"#,
            r#"{ kind = "pylon_frame", features = ["window"] }"#,
        ] {
            assert!(check_row(Bridge::NAME, row(bad)).is_err(), "{bad}");
        }
    }
}
