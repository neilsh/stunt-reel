//! Bridge structures (#2331): decks, ramps, trestle bents, piers, abutments and portals.
//!
//! Each kind builds in the final box orientation, `x` across the width, `y` up the height and `z`
//! along the length, except `half_arch`, `road_span`, `twin_beam` and `mound_span`, which run
//! along `x`: the truss deck runs along `z` with two Warren truss panels either side of the
//! slab, the pillar pair stands two separate posts on footings at the `z` ends, and the rope
//! footbridge hangs separate boards on a sagging curve between four corner posts with two hand
//! ropes. The remaining kinds are plank decks, sloping ramp decks, an approach ramp on a two-leg
//! bent, a braced span, a trestle bent, an open deck on two thin end walls, a pier block, a gate
//! pier over a road ledge, an arched pier portal, a humped footbridge and an arched two-leg
//! trestle bent. The newer kinds add post, pier and trestle ramps, a bowstring deck and a cable
//! span. The towers and the viaduct are in `bridge_towers`. A row names its kind, and a tower
//! kind also names its features.

use serde::Deserialize;

use super::{
    bridge_approach, bridge_arched, bridge_cable, bridge_gate, bridge_half_arch, bridge_long_truss,
    bridge_mound_span, bridge_overpass, bridge_portal, bridge_road_span, bridge_towers,
    bridge_twin_beam,
};
use crate::parts::cable::{cable, sag_curve};
use crate::parts::curved_band::curved_band;
use crate::parts::mark::{On, mark, rect};
use crate::parts::planks::{BOARD_TRIS, planks};
use crate::parts::post::{post, post_row};
use crate::parts::ramp::ramp;
use crate::parts::truss::{Pattern, truss};
use crate::prelude::*;
use crate::profile::Profile;
use crate::solid::{Caps, taper_box};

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
    /// A flat brown wooden deck of boards running the full length.
    PlankDeck,
    /// A thin grey ramp deck sloping up along `z` with a light centre strip.
    RampDeck,
    /// One 2 m climb of a long road ramp: a sloping deck on a two-leg pier at its high end.
    Approach,
    /// A deck on two legs with four olive knee braces splaying out to the deck underside.
    BracedSpan,
    /// A two-leg trestle bent under a wide cap.
    TrestleBent,
    /// A road deck with balustrades on one thin arched wall at each `z` end, open between.
    PierWall,
    /// A pink-brown block pillar with a darker cap course and a grey top slab.
    PierBlock,
    /// A battered pier under a gabled, pointed-arch gate, with a short road ledge on its `-z` side.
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
    /// A grey A-frame pylon with crossbeams; `deck` and `stays` add to it.
    PylonFrame,
    /// An olive tower wall on a solid tapered base, opened high up.
    TowerWall,
    /// A grey viaduct section along `z`: a thin deck on many posts and splayed braces.
    Viaduct,
    /// Half a main cable: a sagging strand rising to the `+z` end.
    Cable,
    /// A stone tunnel mouth facing `+z`: an arch in a leaning face between two wing walls.
    ArchedPortal,
    /// Half a braced steel arch over a deck chord along `x`, rising to the `+x` end.
    HalfArch,
    /// A level road deck along `x` with a lattice side rail on each `z` edge.
    RoadSpan,
    /// A stone gatehouse with a pointed passage along `z` and battlements.
    GateArch,
    /// A road overpass along `z` between two end piers.
    Overpass,
    /// Two lattice girders along `x`, joined by cross ties.
    TwinBeam,
    /// A road bridge along `x` between two grassed mounds, under a bow arch.
    MoundSpan,
    /// A long, flat truss bridge along `z` with two humps, seen from far off.
    LongTruss,
}

/// A feature a tower kind adds.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A road stub through a pylon.
    Deck,
    /// Four stay cables from a pylon's head.
    Stays,
    /// The near tower wall, whose tie beam carries a peaked gable.
    TwinArches,
    /// A far tower wall: the piers and tie alone.
    Window,
    /// The farthest tower wall, drawn as `window` is.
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
const DECK_X0: f32 = 0.013;
const DECK_X1: f32 = 0.987;
const DECK_TOP: f32 = 0.274;
/// Truss deck lane strip extents, as shares of width, height and length.
const LANE_X0: f32 = 0.456;
const LANE_X1: f32 = 0.544;
const LANE_Z0: f32 = 0.031;
const LANE_Z1: f32 = 0.969;
/// How far from the deck's top, as a share of height, the lane strip may be laid.
const LANE_REACH: f32 = 1e-3;
/// Truss panel `x` centres, as shares of width, and member half-thickness as a share of width.
const PANEL_X0: f32 = 0.010_96;
const PANEL_X1: f32 = 0.989_04;
const PANEL_HALF: f32 = 0.010_96;
/// Truss lower and upper chord heights, as shares of height.
const PANEL_LOWER: f32 = 0.274;
const PANEL_UPPER: f32 = 0.912;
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
const ROPE_POST_X0: f32 = 0.065;
const ROPE_POST_X1: f32 = 0.935;
const ROPE_POST_HALF: f32 = 0.065;
/// The posts' height, where the hand ropes are tied, as a share of height.
const ROPE_TOP: f32 = 0.983;
/// Rope footbridge deck station span, as shares of length.
const ROPE_DECK_Z0: f32 = 0.05;
const ROPE_DECK_Z1: f32 = 0.95;
/// Rope footbridge deck level and sag, as shares of height.
const ROPE_DECK_LEVEL: f32 = 0.344;
const ROPE_DECK_SAG: f32 = 0.246;
/// Rope footbridge deck board count, and the fewest stations kept when the budget is short.
const ROPE_STATIONS: usize = 10;
const ROPE_MIN_STATIONS: usize = 3;
/// Rope footbridge board extents, as shares of width, height and station spacing.
const ROPE_BOARD_WIDTH: f32 = 0.87;
const ROPE_BOARD_THICK: f32 = 0.059;
const ROPE_BOARD_LENGTH: f32 = 0.60;
/// Rope hand rope sag and half-thickness, as shares of height and width.
const ROPE_CABLE_SAG: f32 = 0.197;
const ROPE_CABLE_HALF: f32 = 0.02;

/// The blue of the grey bridge's arches and rails.
const STEEL_BLUE: Colour = Colour::rgb(60, 90, 170);
const STRIPE: Colour = Colour::rgb(205, 205, 195);
const PLANK: Colour = Colour::rgb(140, 100, 60);
const OLIVE: Colour = Colour::rgb(110, 110, 60);
const PINK_BROWN: Colour = Colour::rgb(176, 130, 120);
const PINK_BROWN_CAP: Colour = Colour::rgb(150, 108, 100);

/// How far behind another piece's face a face of a second colour is set, in metres, so the two
/// never share a plane.
pub(super) const SEAT: f32 = 0.002;

/// The shared ramp part's greatest slab thickness, in metres.
const RAMP_PART_THICK: f32 = 0.1;

/// Plank deck board count and gap, the gap as a share of width.
const PLANK_COUNT: usize = 8;
const PLANK_GAP: f32 = 0.03;

/// Ramp deck centre stripe width, as a share of width, and how near the deck's top it is laid,
/// in metres.
const RAMP_STRIPE_WIDTH: f32 = 0.08;
const RAMP_STRIPE_REACH: f32 = 0.005;

/// Braced span deck, legs and knee brace extents, as shares of the box.
const SPAN_DECK_BOTTOM: f32 = 0.861;
const SPAN_DECK_TOP: f32 = 1.0;
const SPAN_LEG_Z0: f32 = 0.20;
const SPAN_LEG_Z1: f32 = 0.80;
const SPAN_LEG_HALF: f32 = 0.10;
const SPAN_BRACE_START: f32 = 0.417;
const SPAN_BRACE_REACH: f32 = 0.38;
const SPAN_BRACE_HALF: f32 = 0.02;

/// Trestle bent cap, legs and feet extents, as shares of the box.
const TRESTLE_CAP_BOTTOM: f32 = 0.88;
const TRESTLE_CAP_Z0: f32 = 0.062;
const TRESTLE_CAP_Z1: f32 = 0.938;
const TRESTLE_LEG_Z0: f32 = 0.125;
const TRESTLE_LEG_Z1: f32 = 0.875;
const TRESTLE_LEG_HALF: f32 = 0.14;
/// How much longer than wide a trestle leg's section is.
const TRESTLE_LEG_DEEPEN: f32 = 1.25;
const TRESTLE_FOOT_HALF_W: f32 = 0.42;
const TRESTLE_FOOT_TOP: f32 = 0.08;
const TRESTLE_FOOT_HALF_D: f32 = 0.125;

/// The open deck's end walls: their length, wall top and end post width, then the arch through
/// each wall, as shares of the box.
const WALL_DEPTH: f32 = 0.03;
const WALL_TOP: f32 = 0.845;
const WALL_POST: f32 = 0.13;
const WALL_ARCH_WIDTH: f32 = 0.56;
const WALL_ARCH_SPRING: f32 = 0.45;
const WALL_ARCH_CROWN: f32 = 0.70;
/// The open deck's slab, road, edge beam and parapet, as `p` and height shares.
const DECK_SLAB_P: [f32; 2] = [0.11, 0.89];
const DECK_SLAB_T: [f32; 2] = [0.84, 0.915];
const DECK_ROAD_P: [f32; 2] = [0.26, 0.74];
const DECK_BEAM_P: [f32; 2] = [0.085, 0.13];
const DECK_BEAM_T: [f32; 2] = [0.825, 0.92];
const DECK_RAIL_P: [f32; 2] = [0.135, 0.17];
const DECK_RAIL_T: [f32; 2] = [0.955, 0.975];
/// The balusters along each parapet.
const DECK_RAIL_POSTS: u8 = 4;
/// The braces from each end wall up to the deck: their reach along the length and foot height.
const DECK_BRACE_REACH: f32 = 0.11;
const DECK_BRACE_FOOT: f32 = 0.56;

/// Pier block courses, as shares of height, and upper-course insets as shares of width/length.
const BLOCK_TOP: f32 = 0.85;
const BLOCK_CAP_TOP: f32 = 0.93;
const BLOCK_CAP_INSET: f32 = 0.04;
const BLOCK_DECK_INSET: f32 = 0.08;

/// The gate pier's road level, gate depth, arch springing, arch apex and eaves, as shares of the
/// box.
const GATE_ROAD_T: f32 = 0.66;
const GATE_Z: [f32; 2] = [0.52, 0.97];
const GATE_SPRING_T: f32 = 0.81;
const GATE_CROWN_T: f32 = 0.89;
const GATE_EAVES_T: f32 = 0.925;

/// The five newer kinds' ramp, post, truss and rib shares.
const POST_RAMP_DECK_T: f32 = 1.0;
const POST_RAMP_POSTS_P: [f32; 2] = [0.06, 0.94];
const POST_RAMP_POSTS_Q: [f32; 4] = [0.25, 0.50, 0.75, 0.98];
const POST_RAMP_POST_HALF: f32 = 0.03;

const PIER_RAMP_DECK_T: f32 = 0.495;
const PIER_RAMP_DECK_WIDTH: f32 = 0.98;
const PIER_RAMP_WALL_P: [f32; 2] = [0.059, 0.941];
const PIER_RAMP_WALL_Q: [f32; 2] = [0.30, 0.75];
const PIER_RAMP_WALL_HALF_Q: f32 = 0.01;
const PIER_RAMP_PORTAL_P: [f32; 2] = [0.029, 0.971];
const PIER_RAMP_PORTAL_T: [f32; 2] = [0.653, 0.99];
const PIER_RAMP_POST_HALF: f32 = 0.029;
const PIER_RAMP_CAP_HALF: f32 = 0.02;

const TRESTLE_RAMP_DECK_T: f32 = 0.593;
/// The height share of the deck's low end and of the legs' feet: a leaning leg's lowest corner
/// is then on the floor.
const TRESTLE_RAMP_FOOT_T: f32 = 0.011_532;
const TRESTLE_RAMP_DECK_WIDTH: f32 = 0.50;
const TRESTLE_RAMP_Q: [f32; 2] = [0.30, 0.75];
const TRESTLE_RAMP_LEG_P: [f32; 2] = [0.02, 0.98];
/// The trestle's flat top spans these `p` shares (a truncated A-frame).
const TRESTLE_RAMP_TOP_P: [f32; 2] = [0.42, 0.58];
const TRESTLE_RAMP_APEX_RISE: f32 = 0.388;
const TRESTLE_RAMP_APEX_T: f32 = 0.98;
const TRESTLE_RAMP_BEAM_HALF: f32 = 0.02;

const BOWSTRING_DECK_Q: [f32; 2] = [0.0, 0.952];
const BOWSTRING_DECK_T: [f32; 2] = [0.296, 0.355];
const BOWSTRING_LEG_P: [f32; 2] = [0.02, 0.98];
const BOWSTRING_LEG_Q: [f32; 2] = [0.024, 0.929];
const BOWSTRING_LEG_HALF: f32 = 0.02;
const BOWSTRING_TRUSS_Q: f32 = 0.976;
const BOWSTRING_TRUSS_P_T: [[f32; 2]; 6] = [
    [0.02, 0.355],
    [0.16, 0.730],
    [0.36, 0.987],
    [0.64, 0.987],
    [0.84, 0.730],
    [0.98, 0.355],
];
const BOWSTRING_MEMBER_HALF: f32 = 0.02;
/// How much deeper in `z` than across the panel the bowstring's members are.
const BOWSTRING_MEMBER_DEEPEN: f32 = 1.19;

const CABLE_SPAN_DECK_Q: [f32; 2] = [0.0, 0.992];
const CABLE_SPAN_DECK_T: [f32; 2] = [0.0, 0.101];
const CABLE_SPAN_RIB_Q: f32 = 0.959;
/// The hangers' foot, as a share of the box height: midway into the deck slab.
const CABLE_SPAN_HANGER_BOTTOM_T: f32 = 0.051;
/// The arch rib's `(p, t)` points, rising from both deck ends to a crown.
const CABLE_SPAN_RIB_P_T: [[f32; 2]; 7] = [
    [0.01, 0.101],
    [0.13, 0.466],
    [0.29, 0.811],
    [0.50, 0.983],
    [0.71, 0.811],
    [0.87, 0.466],
    [0.99, 0.101],
];
const CABLE_SPAN_MEMBER_HALF: f32 = 0.025;
/// How much deeper in `z` than across the panel the cable span's members are.
const CABLE_SPAN_MEMBER_DEEPEN: f32 = 1.65;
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
            Kind::PlankDeck => plank_deck(bounds, &mut budget, m),
            Kind::RampDeck => ramp_deck(bounds, &mut budget, m),
            Kind::Approach => bridge_approach::approach(bounds, &mut budget, m),
            Kind::BracedSpan => braced_span(bounds, site.detail(), &mut budget, m),
            Kind::TrestleBent => trestle_bent(bounds, &mut budget, m),
            Kind::PierWall => pier_wall(bounds, &mut budget, m),
            Kind::PierBlock => pier_block(bounds, &mut budget, m),
            Kind::Abutment => abutment(bounds, &mut budget, m),
            Kind::Portal => portal(bounds, site.detail(), &mut budget, m),
            Kind::Footbridge => bridge_arched::footbridge(bounds, site.detail(), &mut budget, m),
            Kind::PierBent => bridge_arched::pier_bent(bounds, site.detail(), &mut budget, m),
            Kind::PostRamp => post_ramp(bounds, &mut budget, m),
            Kind::PierRamp => pier_ramp(bounds, &mut budget, m),
            Kind::TrestleRamp => trestle_ramp(bounds, &mut budget, m),
            Kind::Bowstring => bowstring(bounds, &mut budget, m),
            Kind::CableSpan => cable_span(bounds, &mut budget, m),
            Kind::PylonFrame => bridge_towers::pylon_frame(
                bounds,
                p.features.contains(&Feature::Deck),
                p.features.contains(&Feature::Stays),
                &mut budget,
                m,
            ),
            Kind::TowerWall => {
                if let Some(&opening) = p.features.iter().find(|f| f.opens_a_wall()) {
                    bridge_towers::tower_wall(bounds, opening, &mut budget, m);
                }
            }
            Kind::Viaduct => bridge_towers::viaduct(bounds, &mut budget, m),
            Kind::Cable => bridge_cable::cable(bounds, &mut budget, m),
            Kind::ArchedPortal => bridge_portal::arched_portal(bounds, &mut budget, m),
            Kind::HalfArch => bridge_half_arch::half_arch(bounds, &mut budget, m),
            Kind::RoadSpan => bridge_road_span::road_span(bounds, &mut budget, m),
            Kind::GateArch => bridge_gate::gate_arch(bounds, &mut budget, m),
            Kind::Overpass => bridge_overpass::overpass(bounds, &mut budget, m),
            Kind::TwinBeam => bridge_twin_beam::twin_beam(bounds, &mut budget, m),
            Kind::MoundSpan => bridge_mound_span::mound_span(bounds, &mut budget, m),
            Kind::LongTruss => bridge_long_truss::long_truss(bounds, &mut budget, m),
        }
        // Each piece in the road grey is a road deck, or the slab one rests on.
        m.ground(GroundKind::Tarmac, |c| c == swatch::ROAD.0);
        // Level faces of the blue steelwork are paint, not water.
        m.ground(GroundKind::Plain, |c| c == STEEL_BLUE.0);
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
    if !foot.has_volume() {
        return false;
    }
    m.try_add_solid(
        budget,
        taper_box([0.0; 4], true).fit_box(foot),
        colour,
        Look::Flat,
    )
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

/// Adds a ramp deck stretching from its underside at `q = 0`, height share `t[0]`, to its top
/// at `q = 1`, height share `t[1]`, its width `width_share` of the box width.
fn add_ramp_deck(
    m: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    width_share: f32,
    t: [f32; 2],
    colour: Colour,
) -> bool {
    let from = [
        frame_x(bounds, 0.5),
        frame_y(bounds, t[0]),
        frame_z(bounds, 0.0),
    ];
    let to = [
        frame_x(bounds, 0.5),
        frame_y(bounds, t[1]),
        frame_z(bounds, 1.0),
    ];
    m.try_add(budget, ramp(from, to, bounds.width() * width_share, colour))
}

/// Builds the truss deck: slab, the two side truss panels, then the optional lane strip.
fn truss_deck(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let (lo, hi) = sub_box(bounds, [DECK_X0, DECK_X1], [0.0, DECK_TOP], [0.0, 1.0]);
    let slab = m.try_add_box(budget, lo, hi, swatch::ROAD);

    let [width, height, _] = bounds.size();
    let min = bounds.min();
    let max = bounds.max();
    let left_x = min[0] + width * PANEL_X0;
    let right_x = min[0] + width * PANEL_X1;
    let lower_y = min[1] + height * PANEL_LOWER;
    let upper_y = min[1] + height * PANEL_UPPER;
    let half = width * PANEL_HALF;
    // In from each end by the members' half, so the end posts' outer faces are on the box.
    let [z0, z1] = [min[2] + half, max[2] - half];
    let build_panel = |x: f32, bays: usize| {
        truss(
            [[x, lower_y, z0], [x, lower_y, z1]],
            [[x, upper_y, z0], [x, upper_y, z1]],
            bays,
            Pattern::Warren,
            half,
            LATTICE,
        )
    };
    let chosen = (0..=PANEL_BAYS).rev().find_map(|bays| {
        let left = build_panel(left_x, bays);
        let right = build_panel(right_x, bays);
        (left.tris() + right.tris() <= budget.left()).then_some((left, right))
    });
    if let Some((left, right)) = chosen {
        m.try_add(budget, left);
        m.try_add(budget, right);
    } else {
        m.try_add(budget, build_panel(left_x, 0));
        m.try_add(budget, build_panel(right_x, 0));
    }

    let lane = rect([LANE_X0, LANE_X1], [LANE_Z0, LANE_Z1]);
    if slab {
        mark(bounds, On::Top(DECK_TOP), LANE_REACH, &lane, LANE).lay(m, budget);
    }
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
        m.try_add_box(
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
            let child = post([x, min[1], z], height * ROPE_TOP, post_half, ROPE);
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
        if !m.try_add_box(budget, lo, hi, BOARD) {
            break;
        }
    }

    let sag = height * ROPE_CABLE_SAG;
    let cable_half = width * ROPE_CABLE_HALF;
    let rope_y = min[1] + height * ROPE_TOP;
    for x in post_x {
        let child = cable(
            [x, rope_y, post_z[0]],
            [x, rope_y, post_z[1]],
            sag,
            cable_half,
            detail,
            ROPE,
        );
        m.try_add(budget, child);
    }
}

/// Builds the plank deck: separate boards running the full length.
fn plank_deck(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let gap = bounds.width() * PLANK_GAP;
    let deck = planks(bounds, Axis::Z, PLANK_COUNT, gap, PLANK, budget.left());
    m.try_add(budget, deck);
}

/// End points of a ramp deck's slab.
#[derive(Clone, Copy, Debug)]
struct RampDeckPoints {
    base_from: [f32; 3],
    base_to: [f32; 3],
}

/// The pure end points of a ramp deck inside `bounds`.
fn ramp_deck_points(bounds: Box3) -> RampDeckPoints {
    let min = bounds.min();
    let max = bounds.max();
    let cx = bounds.center()[0];
    RampDeckPoints {
        base_from: [cx, min[1], min[2]],
        base_to: [cx, max[1], max[2]],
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

/// The top face of a ramp deck's slab, a strip `width` across down its middle.
fn ramp_deck_stripe(bounds: Box3, width: f32) -> FaceFrame {
    let points = ramp_deck_points(bounds);
    let [x, from_y, from_z] = points.base_from;
    let [_, to_y, to_z] = points.base_to;
    let low_top = from_y + RAMP_PART_THICK.min(to_y - from_y);
    FaceFrame {
        o: [x - width / 2.0, to_y, to_z],
        u: [width, 0.0, 0.0],
        v: [0.0, low_top - to_y, from_z - to_z],
    }
}

/// Builds the ramp deck: the thin sloping slab, then its light centre strip painted on it.
fn ramp_deck(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let points = ramp_deck_points(bounds);
    let width = bounds.width();
    if !m.try_add(
        budget,
        ramp(points.base_from, points.base_to, width, swatch::ROAD),
    ) {
        return;
    }
    m.try_decal(
        budget,
        &ramp_deck_stripe(bounds, width * RAMP_STRIPE_WIDTH),
        RAMP_STRIPE_REACH,
        &rect([0.0, 1.0], [0.0, 1.0]),
        STRIPE,
    );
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
    if !m.try_add_box(budget, lo, hi, swatch::ROAD) {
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
    if !m.try_add_box(budget, lo, hi, PINK_BROWN_CAP) {
        return;
    }
    let z_at = |share: f32| min[2] + length * share;
    let half = width.min(length) * TRESTLE_LEG_HALF;
    let deep = (half * TRESTLE_LEG_DEEPEN).min(length * TRESTLE_FOOT_HALF_D * 0.99);
    let mut legs = Model::new();
    for share in [TRESTLE_LEG_Z0, TRESTLE_LEG_Z1] {
        let z = z_at(share);
        let lo = [cx - half, min[1], z - deep];
        let hi = [cx + half, min[1] + height * TRESTLE_CAP_BOTTOM, z + deep];
        if let Ok(leg) = Box3::try_new(lo, hi) {
            legs.add(Solid::box_(leg), PINK_BROWN, Look::Flat);
        }
    }
    m.try_add(budget, legs);
    for share in [TRESTLE_LEG_Z0, TRESTLE_LEG_Z1] {
        let z = z_at(share);
        m.try_add_box(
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

/// Builds the open deck: its slab, road and edge beams, the two arched end walls with their end
/// posts, the balustrades, then the braces.
fn pier_wall(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let mirrored = |[a, b]: [f32; 2]| [[a, b], [1.0 - b, 1.0 - a]];
    // The road reaches the box's ends; the slab under it stops a hair short of them.
    let slab_inset = SEAT / 2.0 / bounds.length();
    let z = [slab_inset, 1.0 - slab_inset];
    if !add_e(m, budget, bounds, DECK_SLAB_P, z, DECK_SLAB_T, swatch::WALL) {
        return;
    }
    let road_t = [DECK_SLAB_T[1] - 0.008, DECK_SLAB_T[1] + 0.01];
    add_e(
        m,
        budget,
        bounds,
        DECK_ROAD_P,
        [0.0, 1.0],
        road_t,
        swatch::ROAD,
    );
    for p in mirrored(DECK_BEAM_P) {
        add_e(
            m,
            budget,
            bounds,
            p,
            [0.001, 0.999],
            DECK_BEAM_T,
            PINK_BROWN_CAP,
        );
    }
    let [width, height, length] = bounds.size();
    // Each end wall stands a hair inside the slab's end, and its posts a hair inside the wall,
    // so no two of them show in one plane.
    let depth = length * WALL_DEPTH - 2.0 * SEAT;
    let post_inset = 2.0 * SEAT / length;
    for q in mirrored([0.0, WALL_DEPTH]) {
        if let Ok(wall) = Solid::arch_opening(
            width * 0.98,
            height * WALL_TOP,
            width * WALL_ARCH_WIDTH,
            height * WALL_ARCH_CROWN,
            height * WALL_ARCH_SPRING,
            depth,
            4,
        ) {
            let foot = [
                bounds.center()[0],
                bounds.min()[1],
                frame_z(bounds, q[0]) + length * WALL_DEPTH / 2.0,
            ];
            m.try_add_solid(budget, wall.at(foot), PINK_BROWN, Look::Flat);
        }
        for p in mirrored([0.0, WALL_POST]) {
            let t = [WALL_TOP - 0.01, 1.0];
            let q = [q[0] + post_inset, q[1] - post_inset];
            add_e(m, budget, bounds, p, q, t, PINK_BROWN_CAP);
        }
    }
    for p in mirrored(DECK_RAIL_P) {
        add_e(
            m,
            budget,
            bounds,
            p,
            [0.02, 0.98],
            DECK_RAIL_T,
            swatch::WALL,
        );
        for i in 0..DECK_RAIL_POSTS {
            let q = 0.1 + 0.8 * f32::from(i) / f32::from(DECK_RAIL_POSTS - 1);
            let t = [DECK_SLAB_T[1] - 0.005, DECK_RAIL_T[0] + 0.005];
            let inset = [p[0] + 0.005, p[1] - 0.005];
            add_e(
                m,
                budget,
                bounds,
                inset,
                [q - 0.01, q + 0.01],
                t,
                swatch::WALL,
            );
        }
    }
    let ends = [
        [WALL_DEPTH - 0.005, DECK_BRACE_REACH],
        [1.0 - WALL_DEPTH + 0.005, 1.0 - DECK_BRACE_REACH],
    ];
    for [foot_q, head_q] in ends {
        for p in [0.2, 0.8] {
            let x = frame_x(bounds, p);
            let from = [x, frame_y(bounds, DECK_BRACE_FOOT), frame_z(bounds, foot_q)];
            let to = [
                x,
                frame_y(bounds, DECK_SLAB_T[0] + 0.01),
                frame_z(bounds, head_q),
            ];
            m.try_add_solid(
                budget,
                Solid::beam(from, to, [1.0, 0.0, 0.0], width * 0.025),
                PINK_BROWN_CAP,
                Look::Flat,
            );
        }
    }
}

/// Builds the pier block: the block, its darker cap course, then the grey top slab.
fn pier_block(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let (lo, hi) = sub_box(bounds, [0.0, 1.0], [0.0, BLOCK_TOP], [0.0, 1.0]);
    if !m.try_add_box(budget, lo, hi, PINK_BROWN) {
        return;
    }
    let cap_x = [BLOCK_CAP_INSET, 1.0 - BLOCK_CAP_INSET];
    let (lo, hi) = sub_box(bounds, cap_x, [BLOCK_TOP, BLOCK_CAP_TOP], cap_x);
    m.try_add_box(budget, lo, hi, PINK_BROWN_CAP);
    let deck_x = [BLOCK_DECK_INSET, 1.0 - BLOCK_DECK_INSET];
    let (lo, hi) = sub_box(bounds, deck_x, [BLOCK_CAP_TOP, 1.0], deck_x);
    m.try_add_box(budget, lo, hi, swatch::ROAD);
}

/// Builds the gate pier: the battered pier, the pointed gate over it, its gabled roof, the road
/// ledge, then the courses, buttresses and slit windows.
fn abutment(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let (lo, hi) = sub_box(bounds, [0.02, 0.98], [0.0, GATE_ROAD_T], [0.0, 1.0]);
    let Ok(foot) = Box3::try_new(lo, hi) else {
        return;
    };
    let mut pier = Model::new();
    let batter = [0.03, 0.03, 0.06, 0.06];
    pier.add(
        taper_box(batter, true).fit_box(foot),
        PINK_BROWN,
        Look::Flat,
    );
    if !m.try_add(budget, pier) {
        return;
    }
    let base = GATE_ROAD_T - 0.003;
    let depth = length * (GATE_Z[1] - GATE_Z[0]);
    // Two chords make the crown a point.
    if let Ok(gate) = Solid::arch_opening(
        width * 0.86,
        height * (GATE_EAVES_T - base),
        width * 0.5,
        height * (GATE_CROWN_T - base),
        height * (GATE_SPRING_T - base),
        depth,
        2,
    ) {
        let foot = [
            bounds.center()[0],
            frame_y(bounds, base),
            frame_z(bounds, GATE_Z[0]) + depth / 2.0,
        ];
        m.try_add_solid(budget, gate.at(foot), PINK_BROWN, Look::Flat);
    }
    let eaves = frame_y(bounds, GATE_EAVES_T - 0.004);
    let (near, far) = (frame_z(bounds, 0.48), frame_z(bounds, 1.0));
    let gable = [
        [eaves, near],
        [eaves, far],
        [frame_y(bounds, 1.0), f32::midpoint(near, far)],
    ];
    let (x0, x1) = (frame_x(bounds, 0.96), frame_x(bounds, 0.04));
    if let Ok(profile) = Profile::poly(&gable)
        && let Ok(roof) = Solid::extrude(&profile, Axis::X, x0..x1, Caps::Both)
    {
        m.try_add_solid(budget, roof, swatch::ROOF_BROWN, Look::Flat);
    }
    let road_t = [GATE_ROAD_T - 0.006, GATE_ROAD_T + 0.012];
    add_e(
        m,
        budget,
        bounds,
        [0.25, 0.75],
        [0.0, 1.0],
        road_t,
        swatch::ROAD,
    );
    for p in [[0.07, 0.25], [0.75, 0.93]] {
        let kerb = [GATE_ROAD_T - 0.004, GATE_ROAD_T + 0.04];
        for q in [0.05, 0.2, 0.35] {
            add_e(m, budget, bounds, p, [q, q + 0.09], kerb, swatch::WALL);
        }
    }
    let course = [GATE_ROAD_T - 0.035, GATE_ROAD_T - 0.01];
    add_e(
        m,
        budget,
        bounds,
        [0.0, 1.0],
        [0.005, 0.995],
        course,
        swatch::WALL,
    );
    for p in [[0.0, 0.12], [0.88, 1.0]] {
        add_e(m, budget, bounds, p, [0.0, 1.0], [0.0, 0.2], PINK_BROWN_CAP);
    }
    // Slit windows painted on both leaning end faces of the pier.
    for on in [On::Back(0.04), On::Front(0.96)] {
        for [a, b] in [[0.3, 0.36], [0.64, 0.7]] {
            let slit = rect([a, b], [0.34, 0.5]);
            mark(bounds, on, 0.03, &slit, swatch::GLASS).lay(m, budget);
        }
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
    // The legs' outer faces stand a hair behind the cap's.
    m.try_add_box(
        budget,
        [leg_x0, min[1], min[2] + SEAT],
        [leg_x1, leg_top, min[2] + leg_depth],
        PINK_BROWN,
    );
    m.try_add_box(
        budget,
        [leg_x0, min[1], max[2] - leg_depth],
        [leg_x1, leg_top, max[2] - SEAT],
        PINK_BROWN,
    );
    let (cap_lo, cap_hi) = sub_box(bounds, [0.0, 1.0], [PORTAL_CAP_BOTTOM, 1.0], [0.0, 1.0]);
    m.try_add_box(budget, cap_lo, cap_hi, PINK_BROWN_CAP);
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
    if !add_ramp_deck(
        m,
        budget,
        bounds,
        1.0,
        [0.0, POST_RAMP_DECK_T],
        swatch::ROAD,
    ) {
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
    if !add_ramp_deck(
        m,
        budget,
        bounds,
        PIER_RAMP_DECK_WIDTH,
        [0.0, PIER_RAMP_DECK_T],
        swatch::ROAD,
    ) {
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
        [TRESTLE_RAMP_FOOT_T, TRESTLE_RAMP_DECK_T],
        swatch::ROAD,
    ) {
        return;
    }
    let [width, height, _] = bounds.size();
    let base_y = frame_y(bounds, TRESTLE_RAMP_FOOT_T);
    let rise_t = TRESTLE_RAMP_DECK_T - TRESTLE_RAMP_FOOT_T;
    let beam_half = width * TRESTLE_RAMP_BEAM_HALF;
    for (index, q) in TRESTLE_RAMP_Q.into_iter().enumerate() {
        let z = frame_z(bounds, q);
        let deck_y = base_y + ramp_top_at(height, rise_t, q);
        let deck_t = TRESTLE_RAMP_FOOT_T + ramp_top_at(height, rise_t, q) / height;
        // The far trestle reaches the top of the box; the near one stands a set share above
        // the deck.
        let apex_t = if index + 1 == TRESTLE_RAMP_Q.len() {
            TRESTLE_RAMP_APEX_T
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
        swatch::ROAD,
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
    let across = [0.0, 0.0, BOWSTRING_MEMBER_DEEPEN];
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
        swatch::ROAD,
    ) {
        return;
    }
    let z = frame_z(bounds, CABLE_SPAN_RIB_Q);
    let half = bounds.length() * CABLE_SPAN_MEMBER_HALF;
    let across = [0.0, 0.0, CABLE_SPAN_MEMBER_DEEPEN];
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
        let bottom = [
            frame_x(bounds, p),
            frame_y(bounds, CABLE_SPAN_HANGER_BOTTOM_T),
            z,
        ];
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
    use crate::testing::{
        CheckOpts, RowSite, check_recipe, check_rows, recipe_case, row_mesh, toml_row,
    };
    use std::collections::BTreeMap;
    use stunt_core::world::OpenModelMesh;

    const TRUSS_DECK_ROW: &str = r#"{ kind = "truss_deck" }"#;
    const PILLAR_PAIR_ROW: &str = r#"{ kind = "pillar_pair" }"#;
    const ROPE_FOOTBRIDGE_ROW: &str = r#"{ kind = "rope_footbridge" }"#;
    const PLANK_DECK_ROW: &str = r#"{ kind = "plank_deck" }"#;
    const RAMP_DECK_ROW: &str = r#"{ kind = "ramp_deck" }"#;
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
    const CABLE_ROW: &str = r#"{ kind = "cable" }"#;
    const ARCHED_PORTAL_ROW: &str = r#"{ kind = "arched_portal" }"#;
    const PYLON_DECK_ROW: &str = r#"{ kind = "pylon_frame", features = ["deck"] }"#;
    const WINDOW_WALL_ROW: &str = r#"{ kind = "tower_wall", features = ["window"] }"#;
    const NOTCH_WALL_ROW: &str = r#"{ kind = "tower_wall", features = ["notch"] }"#;

    const HALF_ARCH_ROW: &str = r#"{ kind = "half_arch" }"#;
    const ROAD_SPAN_ROW: &str = r#"{ kind = "road_span" }"#;
    const GATE_ARCH_ROW: &str = r#"{ kind = "gate_arch" }"#;
    const OVERPASS_ROW: &str = r#"{ kind = "overpass" }"#;
    const TWIN_BEAM_ROW: &str = r#"{ kind = "twin_beam" }"#;
    const MOUND_SPAN_ROW: &str = r#"{ kind = "mound_span" }"#;
    const LONG_TRUSS_ROW: &str = r#"{ kind = "long_truss" }"#;

    const ALL_ROWS: [&str; 34] = [
        HALF_ARCH_ROW,
        ROAD_SPAN_ROW,
        GATE_ARCH_ROW,
        OVERPASS_ROW,
        TWIN_BEAM_ROW,
        MOUND_SPAN_ROW,
        LONG_TRUSS_ROW,
        CABLE_ROW,
        ARCHED_PORTAL_ROW,
        TRUSS_DECK_ROW,
        PILLAR_PAIR_ROW,
        ROPE_FOOTBRIDGE_ROW,
        PLANK_DECK_ROW,
        RAMP_DECK_ROW,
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
        PYLON_ROW,
        TOWER_WALL_ROW,
        VIADUCT_ROW,
        PYLON_DECK_ROW,
        WINDOW_WALL_ROW,
        NOTCH_WALL_ROW,
    ];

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
            recipe_case("truss-deck", TRUSS_DECK_ROW),
            recipe_case("rope-footbridge", ROPE_FOOTBRIDGE_ROW),
            recipe_case("plank-deck", PLANK_DECK_ROW),
            recipe_case("ramp-deck", RAMP_DECK_ROW),
            recipe_case("approach", APPROACH_ROW),
            recipe_case("trestle-bent", TRESTLE_BENT_ROW),
            recipe_case("pier-block", PIER_BLOCK_ROW),
            recipe_case("abutment", ABUTMENT_ROW),
            recipe_case("portal", PORTAL_ROW),
            recipe_case("footbridge", FOOTBRIDGE_ROW),
            recipe_case("pier-bent", PIER_BENT_ROW),
            recipe_case("pylon", PYLON_ROW),
            recipe_case("tower-wall", TOWER_WALL_ROW),
            recipe_case("viaduct", VIADUCT_ROW),
            recipe_case("pylon-deck", PYLON_DECK_ROW),
            recipe_case("window-wall", WINDOW_WALL_ROW),
            recipe_case("notch-wall", NOTCH_WALL_ROW),
            recipe_case("cable", CABLE_ROW),
            recipe_case("half-arch", HALF_ARCH_ROW),
            recipe_case("road-span", ROAD_SPAN_ROW),
            recipe_case("gate-arch", GATE_ARCH_ROW),
            recipe_case("overpass", OVERPASS_ROW),
            recipe_case("mound-span", MOUND_SPAN_ROW),
            recipe_case("long-truss", LONG_TRUSS_ROW),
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
                (32, 4),
                (32, 2),
            ],
            CheckOpts {
                fit: Bridge::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
        // Its bore ends in a one-sided sheet; `bridge_portal` checks the solids are closed.
        check_recipe::<Bridge>(
            &[recipe_case("arched-portal", ARCHED_PORTAL_ROW)],
            &[(52, 0)],
            CheckOpts {
                fit: Bridge::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The kinds that draw at their rows' own proportions, each in its rows' boxes and budgets.
    #[test]
    fn true_size_kinds_fill_their_rows_boxes_with_closed_outward_solids() {
        let cases: [(_, &[RowSite]); 9] = [
            (
                recipe_case("pillar-pair", PILLAR_PAIR_ROW),
                &[([1.0, 8.0, 18.0], (20, 2)), ([1.0, 8.0, 18.0], (8, 2))],
            ),
            (
                recipe_case("braced-span", BRACED_SPAN_ROW),
                &[([8.0, 8.0, 64.0], (4, 1)), ([8.0, 8.5, 32.0], (52, 1))],
            ),
            (
                recipe_case("pier-wall", PIER_WALL_ROW),
                &[([16.0, 22.5, 48.0], (36, 1))],
            ),
            (
                recipe_case("post-ramp", POST_RAMP_ROW),
                &[
                    ([8.0, 8.0, 120.0], (36, 2)),
                    ([8.0, 8.0, 120.0], (4, 2)),
                    ([8.0, 8.0, 120.0], (0, 2)),
                ],
            ),
            (
                recipe_case("pier-ramp", PIER_RAMP_ROW),
                &[([8.0, 16.0, 132.0], (12, 1)), ([8.0, 16.0, 132.0], (0, 1))],
            ),
            (
                recipe_case("trestle-ramp", TRESTLE_RAMP_ROW),
                &[
                    ([16.0, 16.0, 144.0], (12, 1)),
                    ([16.0, 16.0, 144.0], (0, 1)),
                ],
            ),
            (
                recipe_case("bowstring", BOWSTRING_ROW),
                &[([64.0, 12.0, 8.0], (20, 1))],
            ),
            (
                recipe_case("cable-span", CABLE_SPAN_ROW),
                &[([128.0, 12.0, 8.0], (0, 1))],
            ),
            (
                recipe_case("twin-beam", TWIN_BEAM_ROW),
                &[([56.0, 4.0, 8.0], (34, 4)), ([56.0, 4.0, 8.0], (48, 4))],
            ),
        ];
        check_rows::<Bridge>(
            &cases,
            CheckOpts {
                fit: Bridge::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// Whether `mesh` has a corner of `colour` within a millimetre of each end of `size` along
    /// `axis`.
    fn reaches_both_ends(mesh: &OpenModelMesh, colour: Colour, axis: usize, size: f32) -> bool {
        let at = crate::testing::corners_in(mesh, colour);
        [-0.5, 0.5]
            .iter()
            .all(|end| at.iter().any(|p| (p[axis] - end * size).abs() <= 1e-3))
    }

    #[test]
    fn the_pylon_and_tower_wall_decks_are_tarmac() {
        for (row, size, (tris, placed)) in [
            (PYLON_DECK_ROW, [16.0, 19.0, 8.0], (18, 1)),
            (TOWER_WALL_ROW, [12.0, 16.0, 2.0], (112, 2)),
        ] {
            let tris_budget = budget(tris, placed);
            let mesh = build_row(Bridge::NAME, toml_row(row), &site(size, tris_budget))
                .expect("row builds");
            let slots: Vec<GroundKind> = mesh.materials.slots().map(|m| m.ground).collect();
            assert!(
                (0..mesh.triangles.len()).any(|i| {
                    slots[usize::from(mesh.material_slot(i))] == GroundKind::Tarmac
                        && mesh.corner_colours[i] == [swatch::ROAD.0; 3]
                }),
                "{row} has no road tarmac"
            );
        }
    }

    /// A row, its box, its `(tris, placed)`, the axis its road runs along and the road's colour.
    type Case = (&'static str, [f32; 3], (u32, u32), usize, Colour);

    /// A road, or a main cable, runs on into its neighbour, so it reaches both ends of its box.
    #[test]
    fn decks_and_cables_reach_the_ends_of_their_boxes() {
        const X: usize = 0;
        const Z: usize = 2;
        let viaduct_deck = Colour::hex(0x56_50_50);
        let cases: [Case; 22] = [
            (TRUSS_DECK_ROW, [8.0, 1.0, 8.0], (10, 40), Z, swatch::ROAD),
            (RAMP_DECK_ROW, [8.0, 8.0, 32.0], (4, 4), Z, swatch::ROAD),
            (APPROACH_ROW, [8.0, 2.0, 30.0], (30, 2), Z, swatch::ROAD),
            (APPROACH_ROW, [9.0, 8.0, 30.0], (34, 2), Z, swatch::ROAD),
            (BRACED_SPAN_ROW, [8.0, 8.0, 64.0], (4, 1), Z, swatch::ROAD),
            (PIER_WALL_ROW, [16.0, 22.5, 48.0], (36, 1), Z, swatch::ROAD),
            (OVERPASS_ROW, [16.0, 32.5, 64.0], (650, 1), Z, swatch::ROAD),
            (POST_RAMP_ROW, [8.0, 8.0, 120.0], (36, 2), Z, swatch::ROAD),
            (PIER_RAMP_ROW, [8.0, 16.0, 132.0], (12, 1), Z, swatch::ROAD),
            (
                TRESTLE_RAMP_ROW,
                [16.0, 16.0, 144.0],
                (12, 1),
                Z,
                swatch::ROAD,
            ),
            (BOWSTRING_ROW, [64.0, 12.0, 8.0], (20, 1), X, swatch::ROAD),
            (CABLE_SPAN_ROW, [128.0, 12.0, 8.0], (0, 1), X, swatch::ROAD),
            (PYLON_DECK_ROW, [16.0, 19.0, 8.0], (18, 1), Z, swatch::ROAD),
            (TOWER_WALL_ROW, [12.0, 16.0, 2.0], (112, 2), Z, swatch::ROAD),
            (VIADUCT_ROW, [4.02, 6.9, 17.24], (92, 0), Z, viaduct_deck),
            (ROAD_SPAN_ROW, [8.0, 1.0, 8.0], (10, 8), X, swatch::ROAD),
            (ROAD_SPAN_ROW, [32.0, 0.1, 8.0], (6, 2), X, swatch::ROAD),
            (ABUTMENT_ROW, [16.0, 31.9, 8.0], (64, 1), Z, swatch::ROAD),
            (FOOTBRIDGE_ROW, [1.0, 2.0, 10.0], (16, 1), Z, FOOTBRIDGE),
            (PLANK_DECK_ROW, [8.0, 0.38, 16.0], (12, 0), Z, PLANK),
            (CABLE_ROW, [0.1, 8.1, 32.0], (32, 4), Z, swatch::CHROME),
            (
                MOUND_SPAN_ROW,
                [128.0, 12.0, 32.0],
                (22, 1),
                X,
                swatch::ROAD,
            ),
        ];
        for (row, size, (tris, placed), axis, colour) in cases {
            let tris_budget = budget(tris, placed);
            let mesh = build_row(Bridge::NAME, toml_row(row), &site(size, tris_budget))
                .expect("row builds");
            assert!(
                reaches_both_ends(&mesh, colour, axis, size[axis]),
                "{row} at {size:?} stops short along axis {axis}"
            );
        }
    }

    #[test]
    fn kind_is_the_only_required_parameter() {
        for text in ALL_ROWS {
            check_row(Bridge::NAME, toml_row(text)).unwrap_or_else(|err| panic!("{text}: {err}"));
        }
        for bad in [
            "{}",
            r#"{ kind = "arch" }"#,
            r#"{ kind = "truss_deck", bays = 4 }"#,
            r#"{ kind = "footbridge", rise = 1.0 }"#,
        ] {
            let err = check_row(Bridge::NAME, toml_row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Bridge::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn rope_footbridge_has_separate_short_boards_with_distinct_centres() {
        let size = [0.5, 0.6, 3.0];
        let mesh = build_row(
            Bridge::NAME,
            toml_row(ROPE_FOOTBRIDGE_ROW),
            &site(size, 2000),
        )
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
        let mesh = build_row(Bridge::NAME, toml_row(PILLAR_PAIR_ROW), &site(size, 2000))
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
        let mesh = build_row(Bridge::NAME, toml_row(TRUSS_DECK_ROW), &site(size, 200))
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
        let mesh = build_row(Bridge::NAME, toml_row(PLANK_DECK_ROW), &site(size, 200))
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
            toml_row(BRACED_SPAN_ROW),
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
        assert!(points.base_to[2] > points.base_from[2]);
        let mesh = build_row(
            Bridge::NAME,
            toml_row(RAMP_DECK_ROW),
            &site(bounds.size(), 2000),
        )
        .expect("ramp deck builds");
        let painted = &mesh.triangles[mesh.triangles.len() - mesh.decals..];
        assert!(!painted.is_empty(), "the stripe is painted on");
        let half = bounds.width() * RAMP_STRIPE_WIDTH / 2.0;
        assert!(
            painted
                .iter()
                .flat_map(|(tri, _)| tri)
                .all(|p| p[0].abs() <= half + 1e-4),
            "stripe narrower than the slab"
        );
    }

    #[test]
    fn ramps_rise_along_their_length() {
        for (label, text, size) in [
            ("post-ramp", POST_RAMP_ROW, [8.0f32, 8.0, 120.0]),
            ("pier-ramp", PIER_RAMP_ROW, [8.0, 16.0, 132.0]),
            ("trestle-ramp", TRESTLE_RAMP_ROW, [16.0, 16.0, 144.0]),
        ] {
            let mesh = build_row(Bridge::NAME, toml_row(text), &site(size, 2000))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            let deck_colour = swatch::ROAD.0;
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
        let mesh = build_row(Bridge::NAME, toml_row(BOWSTRING_ROW), &site(size, 200))
            .expect("bowstring builds");
        assert!(mesh.triangles.len() <= 200, "within its budget");
        let truss_colour = BOWSTRING_TRUSS.0;
        let deck_colour = swatch::ROAD.0;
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
            let mesh = build_row(Bridge::NAME, toml_row(text), &site(size, budget))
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
        let mesh = build_row(Bridge::NAME, toml_row(FOOTBRIDGE_ROW), &site(size, 440))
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
        let mesh = build_row(Bridge::NAME, toml_row(PIER_BENT_ROW), &site(size, 1740))
            .expect("bent builds");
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
        row_mesh::<Bridge>(text, size, 0, 1500)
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
            let params: Params = toml_row(text).try_into().expect("params");
            let count = |mut left: Budget| {
                let before = left.left();
                let mut m = Model::new();
                let b = Box3::try_new([0.0; 3], size).expect("box");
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
                        bridge_towers::tower_wall(b, opening, &mut left, &mut m);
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
    fn the_pier_wall_is_open_under_its_deck() {
        let size = [16.0, 22.5, 48.0];
        let mesh = built(PIER_WALL_ROW, size);
        let across = |y: f32, z: f32| segment_hits(&mesh, [-9.0, y, z], [9.0, y, z]);
        for z in [-17.0, -7.1, 0.3, 13.0, 17.0] {
            for y in [2.0, 10.0, 17.0] {
                assert!(!across(y, z), "blocked at y {y}, z {z}");
            }
        }
        assert!(
            across(10.0, -23.5) && across(10.0, 23.5),
            "an end wall is missing"
        );
        assert!(
            segment_hits(&mesh, [0.3, 23.0, 0.3], [0.3, 17.0, 0.3]),
            "no deck"
        );
    }

    #[test]
    fn the_abutment_arch_is_open_at_road_level() {
        let size = [16.0, 31.88, 8.0];
        let mesh = built(ABUTMENT_ROW, size);
        let along = |x: f32, y: f32| segment_hits(&mesh, [x, y, -5.0], [x, y, 5.0]);
        for x in [-3.0, -0.3, 0.3, 3.0] {
            assert!(!along(x, 23.0), "the gate is blocked at x {x}");
        }
        assert!(along(-6.0, 26.0) && along(6.0, 26.0), "a jamb is missing");
        assert!(along(0.3, 29.5), "the arch has no head");
        assert!(along(0.3, 10.0), "the pier is open");
        assert!(
            segment_hits(&mesh, [1.3, 24.0, -2.0], [1.3, 20.0, -2.0]),
            "no road ledge"
        );
    }

    #[test]
    fn the_bridge_piers_drop_no_piece_at_their_rows_budgets() {
        for (text, size, tris) in [
            (PIER_WALL_ROW, [16.0, 22.5, 48.0], 36),
            (ABUTMENT_ROW, [16.0, 31.88, 8.0], 64),
        ] {
            let count = |budget| {
                build_row(Bridge::NAME, toml_row(text), &site(size, budget))
                    .expect("builds")
                    .triangles
                    .len()
            };
            assert_eq!(count(budget(tris, 1)), count(100_000), "{text}");
        }
    }

    #[test]
    fn the_far_walls_are_piers_and_a_tie_over_an_open_road() {
        let size = [12.0, 16.0, 2.0];
        for row in [WINDOW_WALL_ROW, NOTCH_WALL_ROW] {
            let mesh = built(row, size);
            let through = |x: f32, y: f32| segment_hits(&mesh, [x, y, -2.0], [x, y, 2.0]);
            for x in [-4.0, 0.0, 4.0] {
                assert!(!through(x, 13.0), "{row}: the road is blocked at x {x}");
                assert!(!through(x, 14.6), "{row}: a gable stands at x {x}");
            }
            assert!(through(0.0, 13.7), "{row}: no tie");
            for x in [-4.83, 4.83] {
                assert!(through(x, 15.2), "{row}: no pinnacle at x {x}");
            }
        }
    }

    #[test]
    fn the_twin_piers_are_open_between_them_under_the_tie() {
        let size = [12.0, 16.0, 2.0];
        let mesh = built(TOWER_WALL_ROW, size);
        let through = |x: f32, y: f32| segment_hits(&mesh, [x, y, -2.0], [x, y, 2.0]);
        // No pier stands in the middle: the road stays clear between the edge piers.
        for x in [-4.0, -2.6, -0.5, 0.0, 0.5, 2.6, 4.0] {
            for y in [8.05, 11.0, 13.3] {
                assert!(!through(x, y), "the road is blocked at x {x}, y {y}");
            }
        }
        for x in [-2.6, 2.6] {
            assert!(
                segment_hits(&mesh, [x, 8.1, -0.98], [x, 7.9, -0.98]),
                "no road at the wall's face"
            );
            assert!(
                segment_hits(&mesh, [x, 8.1, 0.0], [x, 7.9, 0.0]),
                "no road under the tie"
            );
            // The tie beam crosses above the road, with open triangles under the rafters.
            assert!(through(x, 13.7), "no tie beam at x {x}");
            assert!(!through(x, 14.2), "the gable triangle at x {x} is blocked");
            assert!(through(x, 14.6), "no rafter at x {x}");
            assert!(!through(x, 15.6), "a flat cap closes the gable at x {x}");
        }
        // The king post rises from the tie to the rafters' meeting.
        assert!(through(0.0, 14.6), "no king post at the centre");
        // Each edge pier carries a pinnacle reaching the top of the box.
        for x in [-4.83, 4.83] {
            assert!(through(x, 14.0), "no pier under the pinnacle at x {x}");
            assert!(through(x, 15.2), "no pinnacle at x {x}");
        }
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
    #[expect(
        clippy::assertions_on_constants,
        reason = "the span shares are the geometry under test"
    )]
    fn the_cable_span_rib_overlaps_the_deck_edge_and_hangers_enter_it() {
        let rib = [
            CABLE_SPAN_RIB_Q - CABLE_SPAN_MEMBER_HALF,
            CABLE_SPAN_RIB_Q + CABLE_SPAN_MEMBER_HALF,
        ];
        let overlap = rib[1].min(CABLE_SPAN_DECK_Q[1]) - rib[0].max(CABLE_SPAN_DECK_Q[0]);
        assert!(
            overlap > 0.0,
            "rib z {rib:?} misses deck {CABLE_SPAN_DECK_Q:?}"
        );
        assert!(
            CABLE_SPAN_HANGER_BOTTOM_T < CABLE_SPAN_DECK_T[1]
                && CABLE_SPAN_HANGER_BOTTOM_T > CABLE_SPAN_DECK_T[0],
            "hanger foot {} is not inside the deck {}..{}",
            CABLE_SPAN_HANGER_BOTTOM_T,
            CABLE_SPAN_DECK_T[0],
            CABLE_SPAN_DECK_T[1]
        );
    }

    #[test]
    fn the_sample_rows_draw_whole_at_their_own_budgets() {
        for (text, size, tris, placed) in [
            (CABLE_ROW, [0.1, 8.1, 32.0], 32, 4),
            (APPROACH_ROW, [8.0, 6.0, 30.0], 32, 2),
            (APPROACH_ROW, [9.0, 8.0, 30.0], 34, 2),
            (ARCHED_PORTAL_ROW, [4.4, 1.96, 1.22], 52, 0),
        ] {
            let own = budget(tris, placed);
            let drawn = |budget| {
                build_row(Bridge::NAME, toml_row(text), &site(size, budget))
                    .expect("a row builds")
                    .triangles
                    .len()
            };
            assert_eq!(drawn(own), drawn(100_000), "{text} at {own}");
        }
    }

    #[test]
    fn a_far_cable_keeps_its_hangers_and_drops_every_collar() {
        let size = [0.1, 8.0, 32.0];
        let built = |budget| {
            build_row(Bridge::NAME, toml_row(CABLE_ROW), &site(size, budget)).expect("a row builds")
        };
        let (near, far) = (built(320), built(budget(12, 8)));
        assert_eq!(near.lamps.len(), 4);
        assert_eq!(far.lamps, near.lamps);
        // Five collars of 20 triangles each.
        assert_eq!(near.triangles.len() - far.triangles.len(), 100);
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
            assert!(check_row(Bridge::NAME, toml_row(bad)).is_err(), "{bad}");
        }
    }
}
