//! Pole props (#2341): lamps, signals, masts, posts, pylons and other tall thin things.
//!
//! The kinds are a four-way traffic light, a signal head, a lantern lamp, a guyed spire, a globe
//! lamp, a windmill, a street lamp, a utility pole, a smokestack, an air-race pylon (#3086), a
//! crossbar post, a `z`-arm lamp (#3465) and a chequered pylon (#3447).
//!
//! Each kind builds in the final box orientation from closed boxes, the shared [`post`] part and,
//! where a kind needs them, a ball, a pyramid, lofts (also the race pylon's banded round post and
//! its neck ring, and the smokestack's open walls), single-sided faces (the smokestack's lip and
//! throat, the chequered pylon's sides), a beam,
//! rods and [`strut`]s; `features` add the utility pole's transformer, the traffic light's flared
//! foot and the spire's guy lines.

use serde::Deserialize;
use stunt_core::contracts::{Activation, EmissiveMaterial};

use crate::parts::cable::strut;
use crate::parts::mark::{On, mark, rect};
use crate::parts::paint::Paint;
use crate::parts::post::{lerp, post};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, Round, SideShading, ball, facing, prism, rod, taper_box};

/// The pole recipe.
#[derive(Clone, Copy, Debug)]
pub struct Pole;

/// Which pole prop a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A four-way traffic light on a green pole.
    TrafficLight,
    /// A single signal head filling its box.
    SignalHead,
    /// A lit lantern on a dark pedestal with a crossbar.
    LanternLamp,
    /// A slim two-stage mast with a blue point, at the box's `+z` end, with optional guy lines.
    Spire,
    /// A globe lamp on a dark pedestal.
    GlobeLamp,
    /// A windmill: a tapering tower, a wedge nacelle with a `+z` spinner and a tail fin, and two
    /// yellow-tipped blades.
    Windmill,
    /// A street lamp with an arm and a night-lit head.
    StreetLamp,
    /// A utility pole with two crossarms and an optional transformer.
    UtilityPole,
    /// A round banded chimney with a flared crown, a gallery and a sloped plinth.
    Smokestack,
    /// A round red-and-white bollard pylon with five horizontal bands and a lit dome lamp on top.
    RacePylon,
    /// A square tapered pylon chequered in two colours, with a plinth, cap, stem and red pennant.
    ChequeredPylon,
    /// A wooden post with a full-width crossbar, knobs at its ends and two braces.
    Crossbar,
    /// A street lamp at the high `z` end, its arm and head reaching to the low `z` end.
    ArmLamp,
}

/// A feature some pole kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A grey transformer drum hung on the utility pole's `-z` side.
    Transformer,
    /// A three-step flared foot on the traffic light.
    FlaredFoot,
    /// Three guy lines anchoring the spire to pegs in the ground.
    Guys,
}

/// An alternative silhouette style for a pole kind.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// A faceted octagonal smokestack on a stepped boiler pedestal with a corbelled mid-collar.
    Octagonal,
}

/// What a pole row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which pole prop it is.
    pub kind: Kind,
    /// Optional silhouette style (only `smokestack` accepts `octagonal`).
    #[serde(default)]
    pub style: Option<Style>,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
    /// The chequer colours; only a chequered pylon takes any, exactly two.
    #[serde(default)]
    pub colours: Vec<Paint>,
}

/// The traffic light's green pole, foot and backing plates.
const POLE_GREEN: Colour = Colour::rgb(0x50, 0x6a, 0x5c);
/// The traffic light's dark head and housings.
const HEAD_DARK: Colour = Colour::rgb(0x1c, 0x1c, 0x1c);
/// The traffic light's top red lamp.
const LAMP_RED: Colour = Colour::rgb(0xd0, 0x20, 0x20);
/// The traffic light's middle amber lamp.
const LAMP_AMBER: Colour = Colour::rgb(0xd8, 0xa0, 0x40);
/// The traffic light's bottom green lamp.
const LAMP_GREEN: Colour = Colour::rgb(0x30, 0xa0, 0x40);
/// The globe lamp's dark base, step, pole and collar.
const GLOBE_DARK: Colour = Colour::rgb(0x20, 0x20, 0x20);
/// The globe lamp's pale globe.
const GLOBE_PALE: Colour = Colour::rgb(0xf4, 0xec, 0xd8);
/// The windmill's grey tower.
const WINDMILL_TOWER: Colour = Colour::rgb(0x8c, 0x90, 0x90);
/// The windmill's white nacelle.
const WINDMILL_NACELLE: Colour = swatch::WHITE;
/// The windmill's yellow spinner and tail fin.
const WINDMILL_SPINNER: Colour = swatch::YELLOW;
/// The windmill's pale blades.
const WINDMILL_BLADE: Colour = Colour::rgb(0xf0, 0xf0, 0xf0);
/// The windmill's yellow blade tips.
const WINDMILL_TIP: Colour = swatch::YELLOW;
/// The street lamp's dark base.
const STREET_BASE: Colour = Colour::rgb(0x5a, 0x5a, 0x5a);
/// The street lamp's steel pole and arm.
const STREET_STEEL: Colour = Colour::rgb(0x8c, 0x90, 0x94);
/// The street lamp's night-lit head.
const STREET_HEAD: Colour = Colour::rgb(0xf0, 0xec, 0xd8);
/// The utility pole's brown pole and step bolts.
const UTILITY_WOOD: Colour = Colour::rgb(0x74, 0x4a, 0x32);
/// The utility pole's brown crossarms.
const UTILITY_ARM: Colour = Colour::rgb(0x7a, 0x48, 0x34);
/// The utility pole's pale insulators.
const UTILITY_INSULATOR: Colour = Colour::rgb(0xe0, 0xe0, 0xd8);
/// The utility pole's grey transformer.
const UTILITY_TRANSFORMER: Colour = Colour::rgb(0x8c, 0x90, 0x94);
/// The lantern lamp's dark base, pole, crossbar and cap.
const LANTERN_DARK: Colour = Colour::rgb(0x3c, 0x4c, 0x44);
/// The lantern lamp's night-lit glow.
const LANTERN_GLOW: Colour = Colour::rgb(0xf0, 0xd8, 0x90);
/// The spire's pale upper mast.
const SPIRE_MAST: Colour = swatch::WHITE;
/// The spire's blue point.
const SPIRE_BLUE: Colour = Colour::hex(0x28_4a80);
/// The spire's grey guy lines.
const SPIRE_GUY: Colour = Colour::rgb(0x40, 0x40, 0x40);
/// The crossbar post's timber.
const CROSSBAR_WOOD: Colour = swatch::WOOD;
/// The crossbar beam's and braces' darker timber.
const CROSSBAR_DARK: Colour = swatch::DARK_WOOD;

/// The night-lit palette index shared by the globe and street lamp heads.
const LAMP_INDEX: u8 = 218;

impl Recipe for Pole {
    const NAME: &'static str = "pole";
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let transformer = p.features.contains(&Feature::Transformer);
        let flared = p.features.contains(&Feature::FlaredFoot);
        let guys = p.features.contains(&Feature::Guys);
        match p.kind {
            Kind::TrafficLight => traffic_light(bounds, &mut budget, m, flared),
            Kind::SignalHead => signal_head(bounds, &mut budget, m),
            Kind::LanternLamp => lantern_lamp(bounds, &mut budget, m),
            Kind::Spire => spire(bounds, &mut budget, m, guys),
            Kind::GlobeLamp => globe_lamp(bounds, site.detail(), &mut budget, m),
            Kind::Windmill => windmill(bounds, &mut budget, m),
            Kind::StreetLamp => street_lamp(bounds, &mut budget, m),
            Kind::RacePylon => race_pylon(bounds, &mut budget, m),
            Kind::UtilityPole => utility_pole(bounds, &mut budget, m, transformer),
            Kind::Smokestack => match p.style {
                Some(Style::Octagonal) => octagonal_smokestack(bounds, &mut budget, m),
                None => smokestack(bounds, &mut budget, m),
            },
            Kind::ChequeredPylon => chequered_pylon(bounds, &p.colours, &mut budget, m),
            Kind::Crossbar => crossbar(bounds, &mut budget, m),
            Kind::ArmLamp => arm_lamp(bounds, &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.style.is_some() && p.kind != Kind::Smokestack {
            return Err(RecipeError::invalid("a style is only for a smokestack"));
        }
        if p.features.contains(&Feature::Transformer) && p.kind != Kind::UtilityPole {
            return Err(RecipeError::invalid(
                "a transformer is only for a utility pole",
            ));
        }
        if p.features.contains(&Feature::FlaredFoot) && p.kind != Kind::TrafficLight {
            return Err(RecipeError::invalid(
                "a flared foot is only for a traffic light",
            ));
        }
        if p.features.contains(&Feature::Guys) && p.kind != Kind::Spire {
            return Err(RecipeError::invalid("guy lines are only for a spire"));
        }
        if p.kind == Kind::ChequeredPylon && p.colours.len() != 2 {
            return Err(RecipeError::invalid(
                "a chequered pylon takes exactly two colours",
            ));
        }
        if p.kind != Kind::ChequeredPylon && !p.colours.is_empty() {
            return Err(RecipeError::invalid("only a chequered pylon takes colours"));
        }
        Ok(())
    }
}

/// The point at the fractional position `f` of `b`.
fn at(b: Box3, f: [f32; 3]) -> [f32; 3] {
    b.point_at(f)
}

/// Adds a closed flat-shaded box from `lo` to `hi` when it has volume and `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    if !bounds.has_volume() {
        return;
    }
    m.try_add_solid(budget, Solid::box_(bounds), colour, Look::Flat);
}

/// Adds a box centred at `centre` with the given half extents when it has volume and fits budget.
fn add_centred_box(
    m: &mut Model,
    budget: &mut Budget,
    centre: [f32; 3],
    half: [f32; 3],
    colour: Colour,
) {
    add_box(
        m,
        budget,
        [
            centre[0] - half[0],
            centre[1] - half[1],
            centre[2] - half[2],
        ],
        [
            centre[0] + half[0],
            centre[1] + half[1],
            centre[2] + half[2],
        ],
        colour,
    );
}

/// Builds the chequered pylon into `m`: a sloped plinth, faces chequered three by three, a
/// pyramid cap, a stem and a red pennant, with a collar and ball when the budget allows.
fn chequered_pylon(b: Box3, colours: &[Paint], budget: &mut Budget, m: &mut Model) {
    let (Some(&first), Some(&second)) = (colours.first(), colours.get(1)) else {
        return;
    };
    let [w, h, l] = b.size();
    if !b.has_volume() {
        return;
    }
    let [cx, y0, cz] = b.bottom_center();
    // The square of `share` of the box's footprint at height share `y`, from `-x +z`.
    let square = |share: f32, y: f32| {
        let (hw, hl, y) = (0.5 * share * w, 0.5 * share * l, y0 + y * h);
        [
            [cx - hw, y, cz + hl],
            [cx + hw, y, cz + hl],
            [cx + hw, y, cz - hl],
            [cx - hw, y, cz - hl],
        ]
    };
    // A square's four edges, facing `+z`, `+x`, `-z` and `-x`.
    let edges = |share: f32, y: f32| {
        let [a, b, c, d] = square(share, y);
        [[a, b], [b, c], [c, d], [d, a]]
    };
    let outward = [
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        [-1.0, 0.0, 0.0],
    ];
    let apex = [cx, y0 + 0.81 * h, cz];
    let mut plinth = Solid::default();
    let mut cap = Solid::default();
    let mut chequer = [Solid::default(), Solid::default()];
    let faces = edges(1.0, 0.0)
        .into_iter()
        .zip(edges(0.86, 0.07))
        .zip(edges(0.34, 0.74))
        .zip(outward);
    for (face, (((foot, shaft), head), out)) in faces.enumerate() {
        let ([f0, f1], [s0, s1], [h0, h1]) = (foot, shaft, head);
        plinth.append(facing(&[f0, f1, s1, s0], out));
        cap.append(facing(&[h0, h1, apex], out));
        // The point `col` cells along the face and `row` cells up the shaft.
        let at = |col: usize, row: usize| {
            let (s, t) = (col as f32 / 3.0, row as f32 / 3.0);
            lerp(lerp(s0, s1, s), lerp(h0, h1, s), t)
        };
        for col in 0..3 {
            for row in 0..3 {
                let cell = [
                    at(col, row),
                    at(col + 1, row),
                    at(col + 1, row + 1),
                    at(col, row + 1),
                ];
                let second_colour = (face * 3 + col + row) % 2;
                // The second colour stands proud: faces that only share an edge would otherwise
                // fight for its pixels.
                let lift = if second_colour == 1 { 0.004 } else { 0.0 };
                if let Some(solid) = chequer.get_mut(second_colour) {
                    let [ox, _, oz] = out;
                    solid.append(facing(&cell, out).translate([ox * lift, 0.0, oz * lift]));
                }
            }
        }
    }
    m.try_add_solid(budget, plinth, swatch::NAVY_GREY, Look::Flat);
    for (solid, paint) in chequer.into_iter().zip([first, second]) {
        m.try_add_solid(budget, solid, paint.colour(), Look::Flat);
    }
    m.try_add_solid(budget, cap, swatch::NAVY_GREY, Look::Flat);
    let stem_r = 0.035 * w.min(l);
    let top = y0 + h;
    m.try_add_solid(
        budget,
        rod(apex, [cx, top, cz], stem_r, 6),
        swatch::CHROME,
        Look::Flat,
    );
    let (x0, x1) = (cx + stem_r, cx + 0.5 * w);
    let (high, low) = (y0 + 0.98 * h, y0 + 0.86 * h);
    let notch = [x1 - 0.2 * (x1 - x0), f32::midpoint(high, low), cz];
    let pennant = facing(
        &[
            notch,
            [x1, low, cz],
            [x0, low, cz],
            [x0, high, cz],
            [x1, high, cz],
        ],
        [0.0, 0.0, 1.0],
    );
    m.try_add_solid(budget, pennant.two_sided(), swatch::RED, Look::Flat);
    let collar = 2.0 * stem_r;
    if let Ok(collar_box) = Box3::try_new(
        [cx - collar, apex[1], cz - collar],
        [cx + collar, apex[1] + 0.025 * h, cz + collar],
    ) {
        m.try_add_solid(budget, Solid::box_(collar_box), swatch::GOLD, Look::Flat);
    }
    let knob = 1.6 * stem_r;
    if let Ok(knob_box) = Box3::try_new(
        [cx - knob, top - 2.0 * knob, cz - knob],
        [cx + knob, top, cz + knob],
    ) {
        m.try_add_solid(
            budget,
            ball(BallTier::Ico).fit_box(knob_box),
            swatch::GOLD,
            Look::Flat,
        );
    }
}

/// Builds the race pylon into `m`: a round red-and-white bollard on a thin dark base plate,
/// with a dark neck ring and a glowing amber dome lamp reaching the top of the box.
fn race_pylon(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [w, _h, l] = b.size();
    let [cx, y0, cz] = b.bottom_center();
    let y = |f: f32| at(b, [0.0, f, 0.0])[1];
    // Round in plan: one radius in `x` and `z`, about 0.80 of the box depth across.
    let post_r = 0.40 * w.min(l);
    let neck_r = 1.08 * post_r;
    // The lamp is narrower than the post, so the neck ring shows round it.
    let lamp_r = 0.65 * post_r;
    // A thin, flat, low dark base plate filling the full footprint.
    let base_top = 0.06f32;
    add_box(
        m,
        budget,
        [b.min()[0], y0, b.min()[2]],
        [b.max()[0], y(base_top), b.max()[2]],
        PYLON_FOOT,
    );
    // One continuous parallel-sided round post in five alternating horizontal bands,
    // red at the bottom and top, each band flat-shaded in colour on smooth sides.
    let bands_top = 0.86f32;
    let bands = 5usize;
    let mut shaft = Model::new();
    for k in 0..bands {
        let lo = base_top + (bands_top - base_top) * k as f32 / bands as f32;
        let hi = base_top + (bands_top - base_top) * (k + 1) as f32 / bands as f32;
        let colour = if k % 2 == 0 {
            swatch::RED
        } else {
            Paint::White.colour()
        };
        let caps = match k {
            0 => Caps::Start,
            n if n + 1 == bands => Caps::End,
            _ => Caps::Neither,
        };
        let rings = [
            ring(12, [cx, y(lo), cz], post_r, Axis::Y),
            ring(12, [cx, y(hi), cz], post_r, Axis::Y),
        ];
        if let Ok(band) = Solid::loft(&rings, caps, SideShading::Smooth) {
            shaft.add(band, colour, Look::Smooth);
        }
    }
    m.try_add(budget, shaft);
    // A short dark neck ring on top of the post.
    let neck_top = 0.91f32;
    let neck_rings = [
        ring(12, [cx, y(bands_top), cz], neck_r, Axis::Y),
        ring(12, [cx, y(neck_top), cz], neck_r, Axis::Y),
    ];
    if let Ok(neck) = Solid::loft(&neck_rings, Caps::Both, SideShading::Smooth) {
        m.try_add_solid(budget, neck, PYLON_FOOT, Look::Smooth);
    }
    // A rounded dome lamp on the neck ring, its top at the top of the box: the ball's centre
    // sits at the neck ring's top, so its lower half is buried in the ring and the post.
    let lamp_centre = neck_top;
    let lamp_lo = y(2.0 * lamp_centre - 1.0);
    if let Ok(lamp_box) = Box3::try_new(
        [cx - lamp_r, lamp_lo, cz - lamp_r],
        [cx + lamp_r, y(1.0), cz + lamp_r],
    ) {
        m.try_add_solid(
            budget,
            ball(BallTier::Fine).fit_box(lamp_box),
            swatch::SIGNAL_ORANGE,
            Look::Emissive(EmissiveMaterial {
                strength: 0.65,
                activation: Activation::Always,
                ..EmissiveMaterial::night(swatch::SIGNAL_ORANGE.0)
            }),
        );
    }
    m.ground(GroundKind::Plain, |c| {
        c == swatch::RED.0 || c == Paint::White.colour().0
    });
}

/// The race pylon's dark base plate and neck ring.
const PYLON_FOOT: Colour = STREET_BASE;

/// Builds the four-way traffic light into `m`, with its three-step flared foot when `flared`.
fn traffic_light(bounds: Box3, budget: &mut Budget, m: &mut Model, flared: bool) {
    let [width, height, length] = bounds.size();
    let min_half = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    if flared {
        for (half_share, y_lo, y_hi) in [
            (0.50f32, 0.0f32, 0.045f32),
            (0.33, 0.04, 0.085),
            (0.20, 0.08, 0.125),
        ] {
            let half = half_share * min_half;
            add_box(
                m,
                budget,
                [cx - half, at(bounds, [0.5, y_lo, 0.5])[1], cz - half],
                [cx + half, at(bounds, [0.5, y_hi, 0.5])[1], cz + half],
                POLE_GREEN,
            );
        }
    } else {
        let foot_half = 0.30 * min_half;
        let foot_top = at(bounds, [0.5, 0.03, 0.5])[1];
        add_box(
            m,
            budget,
            [cx - foot_half, y0, cz - foot_half],
            [cx + foot_half, foot_top, cz + foot_half],
            POLE_GREEN,
        );
    }
    m.try_add(
        budget,
        post([cx, y0, cz], 0.74 * height, 0.10 * min_half, POLE_GREEN),
    );
    // The share of the box the head's core reaches from the middle.
    let core = 0.3125;
    let head = (0.74, 1.0);
    add_box(
        m,
        budget,
        at(bounds, [0.5 - core, head.0, 0.5 - core]),
        at(bounds, [0.5 + core, head.1, 0.5 + core]),
        HEAD_DARK,
    );
    for along_x in [true, false] {
        for sign in [-1.0f32, 1.0] {
            traffic_light_face(bounds, budget, m, along_x, sign, head, (core, 0.3));
        }
    }
}

/// Builds the single signal head into `m`, filling its box with four lamp faces.
fn signal_head(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let (core, half) = (0.338, 0.27);
    add_box(
        m,
        budget,
        at(bounds, [0.5 - core, 0.0, 0.5 - core]),
        at(bounds, [0.5 + core, 1.0, 0.5 + core]),
        HEAD_DARK,
    );
    for along_x in [true, false] {
        for sign in [-1.0f32, 1.0] {
            traffic_light_face(bounds, budget, m, along_x, sign, (0.0, 1.0), (core, half));
        }
    }
}

/// Builds the lantern lamp into `m`: a stepped base, post, crossbar, lit lantern and pyramid cap.
fn lantern_lamp(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min_side = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let base_half = 0.50 * min_side;
    let base_top = at(bounds, [0.5, 0.04, 0.5])[1];
    add_box(
        m,
        budget,
        [cx - base_half, y0, cz - base_half],
        [cx + base_half, base_top, cz + base_half],
        LANTERN_DARK,
    );
    let step_half = 0.333 * min_side;
    let step_top = at(bounds, [0.5, 0.08, 0.5])[1];
    add_box(
        m,
        budget,
        [cx - step_half, base_top, cz - step_half],
        [cx + step_half, step_top, cz + step_half],
        LANTERN_DARK,
    );
    m.try_add(
        budget,
        post([cx, y0, cz], 0.82 * height, 0.06 * min_side, LANTERN_DARK),
    );
    let bar_half = 0.03 * min_side;
    let bar_lo = at(bounds, [0.083, 0.78, 0.5]);
    let bar_hi = at(bounds, [0.917, 0.80, 0.5]);
    add_box(
        m,
        budget,
        [bar_lo[0], bar_lo[1], cz - bar_half],
        [bar_hi[0], bar_hi[1], cz + bar_half],
        LANTERN_DARK,
    );
    let mut lantern = Model::new();
    for (half_share, y_lo, y_hi) in [
        (0.167f32, 0.82f32, 0.875f32),
        (0.233, 0.87, 0.925),
        (0.30, 0.92, 0.935),
    ] {
        let half = half_share * min_side;
        let lo = [cx - half, at(bounds, [0.5, y_lo, 0.5])[1], cz - half];
        let hi = [cx + half, at(bounds, [0.5, y_hi, 0.5])[1], cz + half];
        if let Ok(glow_box) = Box3::try_new(lo, hi) {
            lantern.add(Solid::box_(glow_box), LANTERN_GLOW, Look::NightLit);
        }
    }
    let centre = at(bounds, [0.5, f32::midpoint(0.82, 0.93), 0.5]);
    lantern.lamp(centre, LAMP_INDEX);
    m.try_add(budget, lantern);
    let cap_half = 0.30 * min_side;
    let cap_top = at(bounds, [0.5, 1.0, 0.5])[1];
    if let Ok(cap_box) = Box3::try_new(
        [
            cx - cap_half,
            at(bounds, [0.5, 0.93, 0.5])[1],
            cz - cap_half,
        ],
        [cx + cap_half, cap_top, cz + cap_half],
    ) {
        m.try_add_solid(
            budget,
            prism(PrismSpec {
                sides: 4,
                top_radius: 0.0,
                phase_radians: std::f32::consts::FRAC_PI_4,
                side_shading: SideShading::Faceted,
                bottom_cap: BottomCap::Capped,
            })
            .fit_box(cap_box),
            LANTERN_DARK,
            Look::Flat,
        );
    }
}

/// A six-sided prism of half width `half` at `(x, z)` from `y0` to `y1`.
fn hexagon(x: f32, z: f32, half: f32, y0: f32, y1: f32, top_radius: f32) -> Solid {
    prism(PrismSpec {
        sides: 6,
        top_radius,
        phase_radians: 0.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    })
    .fit([x - half, y0, z - half], [x + half, y1, z + half])
}

/// Builds the spire into `m`, near the box's `+z` end, adding its guy lines and pegs when `guys`.
fn spire(bounds: Box3, budget: &mut Budget, m: &mut Model, guys: bool) {
    let [width, height, length] = bounds.size();
    let side = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.85]);
    let y = |f: f32| at(bounds, [0.5, f, 0.5])[1];
    let solid = |solid: Solid, colour: Colour| {
        let mut child = Model::new();
        child.add(solid, colour, Look::Flat);
        child
    };
    let stages = [
        (0.15, y0, y(0.38), 0.11 / 0.15, swatch::NAVY_GREY),
        (0.075, y(0.38), y(0.74), 0.055 / 0.075, SPIRE_MAST),
    ];
    for (half, low, high, taper, colour) in stages {
        m.try_add(
            budget,
            solid(hexagon(cx, cz, half * side, low, high, taper), colour),
        );
    }
    let mut point = solid(
        hexagon(cx, cz, 0.10 * side, y(0.74), y(1.0), 0.0),
        SPIRE_BLUE,
    );
    point.ground(GroundKind::Plain, |c| c == SPIRE_BLUE.0);
    m.try_add(budget, point);
    if guys {
        let peg = 0.012 * height;
        let [x0, _, z0] = bounds.min();
        let [x1, ..] = bounds.max();
        let pegs = [[x0 + peg, cz], [x1 - peg, cz], [cx, z0 + peg]];
        for [px, pz] in pegs {
            m.try_add(
                budget,
                strut(
                    [cx, y(0.70), cz],
                    [px, y(0.008), pz],
                    0.005 * height,
                    SPIRE_GUY,
                ),
            );
        }
        for [px, pz] in pegs {
            add_box(
                m,
                budget,
                [px - peg, y0, pz - peg],
                [px + peg, y(0.02), pz + peg],
                swatch::NAVY_GREY,
            );
        }
    }
    m.try_add(
        budget,
        solid(
            hexagon(cx, cz, 0.11 * side, y(0.69), y(0.74), 1.0),
            swatch::NAVY_GREY,
        ),
    );
}

/// Builds one housing on a traffic light's face, out to the box's side, and paints its backing
/// plate and three lamps on it.
///
/// `core` is how far the head's middle block reaches from the box's middle and `half` the
/// housing's half width, both in box shares.
fn traffic_light_face(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    along_x: bool,
    sign: f32,
    (y0, y1): (f32, f32),
    (core, half): (f32, f32),
) {
    let (inner, outer) = (0.5 + sign * core, 0.5 + sign * 0.5);
    let (near, far) = (inner.min(outer), inner.max(outer));
    let (lo, hi) = (0.5 - half, 0.5 + half);
    let (min, max) = if along_x {
        ([near, y0, lo], [far, y1, hi])
    } else {
        ([lo, y0, near], [hi, y1, far])
    };
    let Ok(housing) = Box3::try_new(at(bounds, min), at(bounds, max)) else {
        return;
    };
    if !m.try_add_solid(budget, Solid::box_(housing), HEAD_DARK, Look::Flat) {
        return;
    }
    let on = match (along_x, sign > 0.0) {
        (true, true) => On::Right(outer),
        (true, false) => On::Left(outer),
        (false, true) => On::Front(outer),
        (false, false) => On::Back(outer),
    };
    let [w, _, l] = bounds.size();
    let reach = 0.002 / if along_x { w } else { l };
    let plate = rect([lo, hi], [y0 + 0.02, y1 - 0.02]);
    mark(bounds, on, reach, &plate, POLE_GREEN).lay(m, budget);
    let span = y1 - y0;
    let lamp_h = 0.22 * span;
    // The lamps are as wide as 0.35 of the housing.
    let across = [0.5 - 0.35 * half, 0.5 + 0.35 * half];
    for (height, colour) in [(0.80f32, LAMP_RED), (0.55, LAMP_AMBER), (0.30, LAMP_GREEN)] {
        let centre = y0 + height * span;
        let lamp = rect(across, [centre - lamp_h / 2.0, centre + lamp_h / 2.0]);
        mark(bounds, on, reach, &lamp, colour).lay(m, budget);
    }
}

/// The corners of a level ten-sided ring at height share `y`, `r` a share of the half-width.
fn stack_ring(b: Box3, y: f32, r: f32) -> Vec<[f32; 3]> {
    Round {
        axis: Axis::Y,
        centre: at(b, [0.5, y, 0.5]),
        radii: [0.5 * b.width(), 0.5 * b.length()],
        sides: 10,
        turn: 0.5,
    }
    .ring(0.0, r)
}

/// The consecutive corner pairs round the closed `ring`.
fn edges(ring: &[[f32; 3]]) -> impl Iterator<Item = ([f32; 3], [f32; 3])> {
    ring.iter()
        .copied()
        .zip(ring.iter().copied().cycle().skip(1))
}

/// Adds the open, smooth-shaded wall between two rings.
fn stack_wall(
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: (f32, f32),
    hi: (f32, f32),
    colour: Colour,
) {
    let rings = [stack_ring(b, lo.0, lo.1), stack_ring(b, hi.0, hi.1)];
    let Ok(solid) = Solid::loft(&rings, Caps::Neither, SideShading::Smooth) else {
        return;
    };
    m.try_add_solid(budget, solid, colour, Look::Gouraud);
}

/// A round brick-red chimney with two pale bands, a dark flared crown, a gallery and a plinth.
fn smokestack(b: Box3, budget: &mut Budget, m: &mut Model) {
    let band = swatch::WALL.lighter(0.30);
    let dark = swatch::GREY.darker(0.45);
    for (lo, hi, colour) in [
        ((0.13, 0.62), (0.56, 0.47), swatch::BRICK),
        ((0.56, 0.47), (0.64, 0.45), band),
        ((0.64, 0.45), (0.72, 0.435), swatch::BRICK),
        ((0.72, 0.435), (0.80, 0.42), band),
        ((0.80, 0.42), (0.93, 0.40), swatch::BRICK),
    ] {
        stack_wall(b, budget, m, lo, hi, colour);
    }
    if let Ok(plinth) = Box3::from_min_max(b.min(), at(b, [1.0, 0.13, 1.0])) {
        m.try_add_solid(
            budget,
            taper_box([0.17; 4], true).fit_box(plinth),
            swatch::GREY.darker(0.15),
            Look::Flat,
        );
    }
    // The crown is three separate walls, so smooth normals do not blur its edges.
    stack_wall(b, budget, m, (0.93, 0.40), (0.955, 0.56), dark);
    stack_wall(b, budget, m, (0.955, 0.56), (1.0, 0.56), dark);
    let (outer, inner) = (stack_ring(b, 1.0, 0.56), stack_ring(b, 1.0, 0.44));
    let floor = stack_ring(b, 0.985, 0.42);
    let centre = at(b, [0.5, 0.985, 0.5]);
    let mut lip_solid = Solid::default();
    let mut throat_solid = Solid::default();
    for (((o0, o1), (i0, i1)), (f0, f1)) in edges(&outer).zip(edges(&inner)).zip(edges(&floor)) {
        lip_solid.append(facing(&[o0, o1, i1, i0], [0.0, 1.0, 0.0]));
        let inward = [centre[0] - i0[0], 0.0, centre[2] - i0[2]];
        throat_solid.append(facing(&[i0, i1, f1, f0], inward));
    }
    throat_solid.append(facing(&floor, [0.0, 1.0, 0.0]));
    m.try_add_solid(budget, lip_solid, dark, Look::Flat);
    m.try_add_solid(budget, throat_solid, swatch::BLACK, Look::Flat);
    let gallery = [stack_ring(b, 0.525, 0.70), stack_ring(b, 0.535, 0.70)];
    if let Ok(solid) = Solid::loft(&gallery, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, solid, dark, Look::Flat);
    }
    m.ground(GroundKind::Plain, |_| true);
}

/// The corners of a level eight-sided ring at height share `y`, `r` a share of the half-width.
fn octagon_ring(b: Box3, y: f32, r: f32) -> Vec<[f32; 3]> {
    Round {
        axis: Axis::Y,
        centre: at(b, [0.5, y, 0.5]),
        radii: [0.5 * b.width(), 0.5 * b.length()],
        sides: 8,
        turn: 0.5,
    }
    .ring(0.0, r)
}

/// A faceted octagonal brick smokestack (`0x4098`) on a taller stepped boiler pedestal, with a
/// corbelled brick mid-collar, iron tension hoops, soot-darkened upper shaft, and spark-arrestor
/// hood reaching the top of its box.
fn octagonal_smokestack(b: Box3, budget: &mut Budget, m: &mut Model) {
    let stone = swatch::WALL.darker(0.28);
    let band = swatch::OCHRE;
    let soot = swatch::GREY.darker(0.55);
    let iron = swatch::BLACK.lighter(0.10);
    let facet =
        |lo: (f32, f32), hi: (f32, f32), colour: Colour, m: &mut Model, budget: &mut Budget| {
            let rings = [octagon_ring(b, lo.0, lo.1), octagon_ring(b, hi.0, hi.1)];
            if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
                m.try_add_solid(budget, solid, colour, Look::Flat);
            }
        };
    // 1. Stepped square boiler pedestal (0.0..0.24) with dark cleanout panels.
    add_box(
        m,
        budget,
        at(b, [0.0, 0.0, 0.0]),
        at(b, [1.0, 0.05, 1.0]),
        soot,
    );
    // The panels are paint, on the four walls of the pedestal's middle step.
    if let Ok(step) = Box3::try_new(at(b, [0.06, 0.05, 0.06]), at(b, [0.94, 0.19, 0.94]))
        && m.try_add_solid(budget, Solid::box_(step), stone, Look::Flat)
    {
        // x 0.34 to 0.66 and y 0.06 to 0.16 of the box, in shares of the step.
        let panel = rect([7.0 / 22.0, 15.0 / 22.0], [1.0 / 14.0, 11.0 / 14.0]);
        for side in [On::Front(1.0), On::Back(0.0), On::Left(0.0), On::Right(1.0)] {
            mark(step, side, 0.01, &panel, iron).lay(m, budget);
        }
    }
    add_box(
        m,
        budget,
        at(b, [0.12, 0.19, 0.12]),
        at(b, [0.88, 0.23, 0.88]),
        soot,
    );
    // 2. Faceted octagonal tapered brick shaft with bold lower ochre band, corbelled mid-collar,
    // iron tension hoops, and soot-darkened upper quarter.
    for (lo, hi, colour) in [
        ((0.23, 0.64), (0.31, 0.60), swatch::BRICK),
        ((0.31, 0.60), (0.38, 0.56), band),
        ((0.38, 0.56), (0.48, 0.52), swatch::BRICK),
        ((0.48, 0.52), (0.50, 0.66), swatch::BRICK.darker(0.18)),
        ((0.50, 0.66), (0.52, 0.66), soot),
        ((0.52, 0.66), (0.54, 0.50), swatch::BRICK.darker(0.18)),
        ((0.54, 0.50), (0.63, 0.46), swatch::BRICK),
        ((0.63, 0.46), (0.645, 0.49), iron),
        ((0.645, 0.46), (0.74, 0.42), swatch::BRICK),
        ((0.74, 0.42), (0.755, 0.45), iron),
        ((0.755, 0.42), (0.89, 0.38), soot),
    ] {
        facet(lo, hi, colour, m, budget);
    }
    // 3. Stepped corbelled brick crown and spark-arrestor hood reaching y = 1.0.
    facet(
        (0.89, 0.38),
        (0.915, 0.54),
        swatch::BRICK.darker(0.20),
        m,
        budget,
    );
    facet((0.915, 0.54), (0.945, 0.58), soot, m, budget);
    for (x, z) in [(0.30, 0.30), (0.70, 0.30), (0.30, 0.70), (0.70, 0.70)] {
        add_box(
            m,
            budget,
            at(b, [x - 0.03, 0.945, z - 0.03]),
            at(b, [x + 0.03, 0.985, z + 0.03]),
            iron,
        );
    }
    facet((0.985, 0.52), (1.0, 0.42), iron, m, budget);
    m.ground(GroundKind::Plain, |_| true);
}

/// Builds the globe lamp into `m`.
fn globe_lamp(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min_half = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let base_half = 0.50 * min_half;
    add_box(
        m,
        budget,
        [cx - base_half, y0, cz - base_half],
        [
            cx + base_half,
            at(bounds, [0.5, 0.04, 0.5])[1],
            cz + base_half,
        ],
        GLOBE_DARK,
    );
    let step_half = 0.32 * min_half;
    add_box(
        m,
        budget,
        [
            cx - step_half,
            at(bounds, [0.5, 0.04, 0.5])[1],
            cz - step_half,
        ],
        [
            cx + step_half,
            at(bounds, [0.5, 0.08, 0.5])[1],
            cz + step_half,
        ],
        GLOBE_DARK,
    );
    m.try_add(
        budget,
        post([cx, y0, cz], 0.86 * height, 0.06 * min_half, GLOBE_DARK),
    );
    let collar_half = 0.12 * min_half;
    add_box(
        m,
        budget,
        [
            cx - collar_half,
            at(bounds, [0.5, 0.86, 0.5])[1],
            cz - collar_half,
        ],
        [
            cx + collar_half,
            at(bounds, [0.5, 0.88, 0.5])[1],
            cz + collar_half,
        ],
        GLOBE_DARK,
    );
    let radius = 0.22 * width;
    let centre_y = at(bounds, [0.5, 0.93, 0.5])[1].min(bounds.max()[1] - radius);
    let centre = [cx, centre_y, cz];
    let Ok(globe_box) = Box3::try_new(
        [cx - radius, centre_y - radius, cz - radius],
        [cx + radius, centre_y + radius, cz + radius],
    ) else {
        return;
    };
    let mut child = Model::new();
    child.add(
        ball(detail.ball_tier).fit_box(globe_box),
        GLOBE_PALE,
        Look::NightLit,
    );
    child.lamp(centre, LAMP_INDEX);
    m.try_add(budget, child);
}

/// A ring of `sides` corners of circumradius `r` about `centre`, in the plane normal to `axis`
/// (`y` or `z`), its first corner half a side round from `+x`.
fn ring(sides: usize, centre: [f32; 3], r: f32, axis: Axis) -> Vec<[f32; 3]> {
    Round {
        axis,
        centre,
        radii: [r; 2],
        sides,
        turn: 0.5,
    }
    .ring(0.0, 1.0)
}

/// Adds the closed faceted loft through `rings` when `budget` can pay it.
fn add_loft(m: &mut Model, budget: &mut Budget, rings: &[Vec<[f32; 3]>], colour: Colour) {
    let Ok(solid) = Solid::loft(rings, Caps::Both, SideShading::Faceted) else {
        return;
    };
    m.try_add_solid(budget, solid, colour, Look::Flat);
}

/// Builds the windmill into `m`: a tapering tower, a wedge nacelle facing `+z`, two horizontal
/// blades with yellow tips, a spinner, a tail fin and a foot.
fn windmill(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [_, height, length] = bounds.size();
    let [cx, y0, tower_z] = at(bounds, [0.5, 0.0, 0.40]);
    let y = |f: f32| y0 + f * height;
    let z_of = |f: f32| at(bounds, [0.5, 0.0, f])[2];
    let x_of = |f: f32| at(bounds, [f, 0.0, 0.5])[0];
    let tower = [(0.0, 0.025), (0.42, 0.019), (0.44, 0.014), (0.90, 0.010)]
        .map(|(f, r)| ring(6, [cx, y(f), tower_z], r * height, Axis::Y));
    add_loft(m, budget, &tower, WINDMILL_TOWER);
    let nacelle = [
        (0.0, 0.950, 0.024),
        (0.20, 0.935, 0.044),
        (0.66, 0.93, 0.054),
    ]
    .map(|(z, f, r)| ring(8, [cx, y(f), z_of(z)], r * height, Axis::Z));
    add_loft(m, budget, &nacelle, WINDMILL_NACELLE);
    let hub_y = y(0.93);
    let blade_z = z_of(0.74);
    let mut blades = Model::new();
    let mut tips = Model::new();
    for (inner, blade_end, tip_start, outer) in [
        (0.46f32, 0.07f32, 0.075f32, 0.0f32),
        (0.54, 0.93, 0.925, 1.0),
    ] {
        for (model, a, b, half_y, half_z, colour) in [
            (
                &mut blades,
                inner,
                blade_end,
                0.006 * height,
                0.015 * length,
                WINDMILL_BLADE,
            ),
            (
                &mut tips,
                tip_start,
                outer,
                0.0075 * height,
                0.019 * length,
                WINDMILL_TIP,
            ),
        ] {
            let (a, b) = (x_of(a), x_of(b));
            if let Ok(part) = Box3::try_new(
                [a.min(b), hub_y - half_y, blade_z - half_z],
                [a.max(b), hub_y + half_y, blade_z + half_z],
            ) {
                model.add(Solid::box_(part), colour, Look::Flat);
            }
        }
    }
    m.try_add(budget, blades);
    m.try_add(budget, tips);
    // A tail fin standing on the back of the nacelle.
    let outline = [
        [y(0.955), z_of(0.0)],
        [y(1.0), z_of(0.0)],
        [y(1.0), z_of(0.08)],
        [y(0.955), z_of(0.22)],
    ];
    if let Ok(profile) = Profile::poly(&outline)
        && let Ok(solid) = Solid::extrude(
            &profile,
            Axis::X,
            cx - 0.004 * height..cx + 0.004 * height,
            Caps::Both,
        )
    {
        m.try_add_solid(budget, solid, WINDMILL_SPINNER, Look::Flat);
    }
    let spinner = [(0.64, 0.045), (0.70, 0.058), (0.79, 0.048), (1.0, 0.0)]
        .map(|(z, r)| ring(8, [cx, hub_y, z_of(z)], r * height, Axis::Z));
    add_loft(m, budget, &spinner, WINDMILL_SPINNER);
    let foot = 0.040 * height;
    m.try_add_solid(
        budget,
        prism(PrismSpec {
            sides: 8,
            top_radius: 0.8,
            phase_radians: std::f32::consts::PI / 8.0,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Capped,
        })
        .fit(
            [cx - foot, y0, tower_z - foot],
            [cx + foot, y(0.02), tower_z + foot],
        ),
        STREET_BASE,
        Look::Flat,
    );
}

/// Builds the street lamp into `m`: the pole stands at one corner and its arm runs diagonally to
/// the opposite one, so the model fills the box it is stretched to.
fn street_lamp(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min_side = width.min(length);
    let [px, y0, pz] = at(bounds, [0.1, 0.0, 0.1]);
    let base_half = 0.08 * min_side;
    add_box(
        m,
        budget,
        [px - base_half, y0, pz - base_half],
        [
            px + base_half,
            at(bounds, [0.1, 0.05, 0.1])[1],
            pz + base_half,
        ],
        STREET_BASE,
    );
    m.try_add(
        budget,
        post([px, y0, pz], 0.95 * height, 0.03 * min_side, STREET_STEEL),
    );
    let arm_start = at(bounds, [0.1, 0.93, 0.1]);
    let arm_end = at(bounds, [0.9, 0.99, 0.9]);
    m.try_add_solid(
        budget,
        Solid::beam(arm_start, arm_end, [0.7, 0.0, -0.7], 0.015 * height),
        STREET_STEEL,
        Look::Flat,
    );
    let [head_x, _, head_z] = at(bounds, [0.9, 0.0, 0.9]);
    let head_half = 0.07 * min_side;
    let head_h = 0.04 * height;
    let head_y = at(bounds, [0.5, 0.985, 0.5])[1].min(bounds.max()[1] - head_h / 2.0);
    let Ok(head_box) = Box3::try_new(
        [
            head_x - head_half,
            head_y - head_h / 2.0,
            head_z - head_half,
        ],
        [
            (head_x + head_half).min(bounds.max()[0]),
            head_y + head_h / 2.0,
            (head_z + head_half).min(bounds.max()[2]),
        ],
    ) else {
        return;
    };
    let mut child = Model::new();
    child.add(Solid::box_(head_box), STREET_HEAD, Look::NightLit);
    child.lamp([head_x, head_y, head_z], LAMP_INDEX);
    m.try_add(budget, child);
}

/// Builds the crossbar post into `m`: a six-sided post in the middle of the box at full height,
/// a beam along `x` spanning the whole width just under the top, a knob standing on
/// each end of the beam, and two diagonal braces from the post up to the beam.
fn crossbar(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, _, length] = bounds.size();
    let min_side = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let y = |f: f32| at(bounds, [0.5, f, 0.5])[1];
    m.try_add_solid(
        budget,
        hexagon(cx, cz, 0.5 * min_side, y0, y(1.0), 1.0),
        CROSSBAR_WOOD,
        Look::Flat,
    );
    add_box(
        m,
        budget,
        at(bounds, [0.0, 0.895, 0.15]),
        at(bounds, [1.0, 0.93, 0.85]),
        CROSSBAR_DARK,
    );
    let knob_half = 0.30 * length;
    for kx in [bounds.min()[0] + knob_half, bounds.max()[0] - knob_half] {
        m.try_add_solid(
            budget,
            hexagon(kx, cz, knob_half, y(0.93), y(0.98), 1.0),
            UTILITY_INSULATOR,
            Look::Flat,
        );
    }
    // The braces start at slightly different heights, so their end rings share no edge.
    let brace_r = 0.15 * min_side;
    for (end_x, start_y) in [
        (at(bounds, [0.22, 0.0, 0.5])[0], 0.54f32),
        (at(bounds, [0.78, 0.0, 0.5])[0], 0.56),
    ] {
        m.try_add_solid(
            budget,
            rod([cx, y(start_y), cz], [end_x, y(0.9), cz], brace_r, 6),
            CROSSBAR_DARK,
            Look::Flat,
        );
    }
}

/// Builds the arm lamp into `m`: a tapered steel post on a dark foot plate at the high `z` end,
/// a two-segment arm up-and-over then level along `z`, and a flat night-lit head filling the box
/// width at the low `z` end.
fn arm_lamp(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min_side = width.min(length);
    let [px, y0, _] = at(bounds, [0.5, 0.0, 0.5]);
    let y = |f: f32| at(bounds, [0.5, f, 0.5])[1];
    let post_half = 0.30 * min_side;
    let pz = bounds.max()[2] - post_half;
    let foot_half = 0.40 * min_side;
    add_box(
        m,
        budget,
        [px - foot_half, y0, pz - foot_half],
        [px + foot_half, y(0.04), bounds.max()[2]],
        STREET_BASE,
    );
    m.try_add_solid(
        budget,
        hexagon(px, pz, post_half, y0, y(0.90), 0.55),
        STREET_STEEL,
        Look::Flat,
    );
    let start = [px, y(0.88), pz];
    let bend = at(bounds, [0.5, 0.97, 0.55]);
    let end = at(bounds, [0.5, 0.97, 0.15]);
    // One loft through the bend, so the two segments meet without a shared cap edge.
    let arm_r = 0.015 * height;
    let arm_points = [start, bend, end];
    let mut dirs: Vec<[f32; 3]> = arm_points
        .windows(2)
        .map(|pair| match pair {
            [a, b] => [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            _ => [0.0, 0.0, -1.0],
        })
        .collect();
    match dirs.last().copied() {
        Some(last) => dirs.push(last),
        None => dirs.push([0.0, 0.0, -1.0]),
    }
    let arm_rings: Vec<Vec<[f32; 3]>> = arm_points
        .iter()
        .zip(&dirs)
        .map(|(p, dir)| {
            let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
            let w = [dir[0] / len, dir[1] / len, dir[2] / len];
            let u_raw = [-w[2], 0.0, w[0]];
            let ulen = (u_raw[0] * u_raw[0] + u_raw[2] * u_raw[2]).sqrt();
            let u = [u_raw[0] / ulen, 0.0, u_raw[2] / ulen];
            let v = [
                w[1] * u[2] - w[2] * u[1],
                w[2] * u[0] - w[0] * u[2],
                w[0] * u[1] - w[1] * u[0],
            ];
            (0..6)
                .map(|k| {
                    let t = std::f32::consts::TAU * k as f32 / 6.0;
                    let (sin, cos) = t.sin_cos();
                    [
                        p[0] + arm_r * (cos * u[0] + sin * v[0]),
                        p[1] + arm_r * (cos * u[1] + sin * v[1]),
                        p[2] + arm_r * (cos * u[2] + sin * v[2]),
                    ]
                })
                .collect()
        })
        .collect();
    add_loft(m, budget, &arm_rings, STREET_STEEL);
    if let Ok(head_box) = Box3::try_new(at(bounds, [0.0, 0.93, 0.0]), at(bounds, [1.0, 1.0, 0.30]))
    {
        let mut child = Model::new();
        child.add(Solid::box_(head_box), STREET_HEAD, Look::NightLit);
        child.lamp(at(bounds, [0.5, 0.965, 0.15]), LAMP_INDEX);
        m.try_add(budget, child);
    }
}

/// Builds the utility pole into `m`, with its transformer when `transformer`.
fn utility_pole(bounds: Box3, budget: &mut Budget, m: &mut Model, transformer: bool) {
    let [width, height, length] = bounds.size();
    let min_half = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let pole_half = 0.18 * min_half;
    m.try_add(budget, post([cx, y0, cz], height, pole_half, UTILITY_WOOD));
    for arm_y in [0.88f32, 0.80] {
        crossarm(bounds, budget, m, arm_y, 1.0);
    }
    let bolt_w = 0.04 * width;
    let bolt_d = 0.03 * width;
    let bolt_h = 0.02 * height;
    let z_face = cz - pole_half;
    let z_lo = (z_face - bolt_d).max(bounds.min()[2]);
    let z_hi = z_face.min(bounds.max()[2]);
    for bolt_y in [0.30f32, 0.43, 0.57, 0.70] {
        let y_lo = at(bounds, [0.5, bolt_y, 0.5])[1];
        add_box(
            m,
            budget,
            [cx - bolt_w / 2.0, y_lo, z_lo],
            [cx + bolt_w / 2.0, y_lo + bolt_h, z_hi],
            UTILITY_WOOD,
        );
    }
    if transformer {
        let box_w = 0.24 * width;
        let y_lo = at(bounds, [0.5, 0.62, 0.5])[1];
        let y_hi = at(bounds, [0.5, 0.74, 0.5])[1];
        let z_half = 0.07 * length;
        // Sunk half a pole radius into the post, so the drum touches it.
        let wanted_z = cz - 0.5 * pole_half - z_half;
        let z_min = bounds.min()[2] + z_half;
        let z_max = bounds.max()[2] - z_half;
        let z_centre = if z_min <= z_max {
            wanted_z.clamp(z_min, z_max)
        } else {
            cz
        };
        add_box(
            m,
            budget,
            [cx - box_w / 2.0, y_lo, z_centre - z_half],
            [cx + box_w / 2.0, y_hi, z_centre + z_half],
            UTILITY_TRANSFORMER,
        );
        // The transformer hangs off one face, so the whole pole is centred in its box.
        m.seat();
    }
}

/// Adds one utility-pole crossarm of full width share `length_share` at bottom fraction `y`, with
/// its three insulators standing on top.
fn crossarm(bounds: Box3, budget: &mut Budget, m: &mut Model, y: f32, length_share: f32) {
    let [width, height, length] = bounds.size();
    let [cx, _, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let half_x = 0.5 * length_share * width;
    let arm_h = 0.03 * height;
    let arm_d = 0.05 * length;
    let y_lo = at(bounds, [0.5, y, 0.5])[1];
    add_box(
        m,
        budget,
        [cx - half_x, y_lo, cz - arm_d / 2.0],
        [cx + half_x, y_lo + arm_h, cz + arm_d / 2.0],
        UTILITY_ARM,
    );
    let side = 0.03 * height;
    let arm_top = y_lo + arm_h;
    for x_fraction in [0.08f32, 0.5, 0.92] {
        let x = at(bounds, [x_fraction, 0.0, 0.5])[0];
        add_centred_box(
            m,
            budget,
            [x, arm_top + side / 2.0, cz],
            [side / 2.0; 3],
            UTILITY_INSULATOR,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::facet;
    use crate::testing::{
        CheckOpts, RowSite, check_recipe, check_rows, corners_in, recipe_case, toml_row,
    };
    use stunt_core::world::{OpenModelMesh, is_night_face};

    const TRAFFIC_LIGHT_ROW: &str = r#"{ kind = "traffic_light" }"#;
    const STREET_LAMP_ROW: &str = r#"{ kind = "street_lamp" }"#;
    const GLOBE_LAMP_ROW: &str = r#"{ kind = "globe_lamp" }"#;
    const UTILITY_POLE_ROW: &str = r#"{ kind = "utility_pole" }"#;
    const UTILITY_POLE_TRANSFORMER_ROW: &str =
        r#"{ kind = "utility_pole", features = ["transformer"] }"#;
    const WINDMILL_ROW: &str = r#"{ kind = "windmill" }"#;
    const TRAFFIC_LIGHT_FLARED_ROW: &str =
        r#"{ kind = "traffic_light", features = ["flared_foot"] }"#;
    const SIGNAL_HEAD_ROW: &str = r#"{ kind = "signal_head" }"#;
    const LANTERN_LAMP_ROW: &str = r#"{ kind = "lantern_lamp" }"#;
    const SPIRE_ROW: &str = r#"{ kind = "spire", features = ["guys"] }"#;
    const CROSSBAR_ROW: &str = r#"{ kind = "crossbar" }"#;
    const ARM_LAMP_ROW: &str = r#"{ kind = "arm_lamp" }"#;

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

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            recipe_case("traffic-light", TRAFFIC_LIGHT_ROW),
            recipe_case("street-lamp", STREET_LAMP_ROW),
            recipe_case("utility-pole", UTILITY_POLE_ROW),
            recipe_case("utility-pole-transformer", UTILITY_POLE_TRANSFORMER_ROW),
            recipe_case("windmill", WINDMILL_ROW),
            recipe_case("traffic-light-flared", TRAFFIC_LIGHT_FLARED_ROW),
            recipe_case("signal-head", SIGNAL_HEAD_ROW),
            recipe_case("lantern-lamp", LANTERN_LAMP_ROW),
            recipe_case("spire", SPIRE_ROW),
            recipe_case("race-pylon", r#"{ kind = "race_pylon" }"#),
            recipe_case("arm-lamp", ARM_LAMP_ROW),
        ];
        check_recipe::<Pole>(
            &cases,
            &[
                (1803, 0),
                (102, 0),
                (80, 0),
                (58, 0),
                (68, 0),
                (76, 0),
                (1811, 0),
                (1787, 0),
                (140, 0),
                (14, 0),
            ],
            CheckOpts {
                fit: Pole::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// The kinds that draw at true size, each in its own rows' boxes at their budgets.
    #[test]
    fn true_size_rows_fill_their_boxes_with_closed_outward_solids() {
        let cases: [(_, &[RowSite]); 2] = [
            (
                recipe_case("globe-lamp", GLOBE_LAMP_ROW),
                &[([0.36, 1.50, 0.36], (80, 0))],
            ),
            (
                recipe_case("crossbar", CROSSBAR_ROW),
                &[
                    ([2.62, 4.50, 0.32], (56, 48)),
                    ([2.25, 4.50, 0.04], (0, 48)),
                ],
            ),
        ];
        check_rows::<Pole>(
            &cases,
            CheckOpts {
                fit: Pole::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_smokestack_row_fills_its_box() {
        check_recipe::<Pole>(
            &[recipe_case("smokestack", r#"{ kind = "smokestack" }"#)],
            &[(6, 0), (26, 0), (54, 8), (84, 0)],
            CheckOpts {
                fit: Pole::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_octagonal_smokestack_is_banded_low_and_reaches_the_top() {
        let size = [4.0, 30.0, 4.0];
        let row = r#"{ kind = "smokestack", style = "octagonal" }"#;
        check_recipe::<Pole>(
            &[recipe_case("smokestack-octagonal", row)],
            &[(84, 0)],
            CheckOpts {
                fit: Pole::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
        let mesh = build_row(Pole::NAME, toml_row(row), &site(size, 840)).expect("it builds");
        assert!(mesh.triangles.len() <= 840);
        let (lo, hi) = mesh_bounds(&mesh);
        assert!(lo[1].abs() < 1e-3 && (hi[1] - size[1]).abs() < 1e-3);
        let band = corners_in(&mesh, swatch::OCHRE);
        assert!(!band.is_empty());
        assert!(
            band.iter().all(|p| p[1] < 0.5 * size[1]),
            "the band sits low"
        );
    }

    #[test]
    fn a_smokestack_fills_its_box_within_budget_and_is_banded() {
        let size = [4.0, 30.0, 4.0];
        let mesh = build_row(
            Pole::NAME,
            toml_row(r#"{ kind = "smokestack" }"#),
            &site(size, 840),
        )
        .expect("smokestack builds");
        assert!(mesh.triangles.len() <= 840);
        let (lo, hi) = mesh_bounds(&mesh);
        assert!(lo[1].abs() < 1e-3 && (hi[1] - size[1]).abs() < 1e-3);
        assert!(
            (hi[0] - lo[0] - size[0]).abs() < 1e-3,
            "plinth spans the box"
        );
        assert!(!corners_in(&mesh, swatch::BRICK).is_empty());
        let bands = corners_in(&mesh, swatch::WALL.lighter(0.30));
        assert!(bands.iter().all(|p| p[1] > 0.5 * size[1]), "bands sit high");
        assert!(!bands.is_empty());
    }

    #[test]
    fn a_feature_its_kind_does_not_draw_is_rejected() {
        for bad in [
            r#"{ kind = "windmill", style = "octagonal" }"#,
            r#"{ kind = "windmill", features = ["transformer"] }"#,
            r#"{ kind = "globe_lamp", features = ["flared_foot"] }"#,
            r#"{ kind = "traffic_light", features = ["guys"] }"#,
            "{}",
            r#"{ kind = "rocket" }"#,
            r#"{ kind = "street_lamp", rise = 1.0 }"#,
        ] {
            let err = check_row(Pole::NAME, toml_row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Pole::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn the_traffic_light_head_faces_four_ways() {
        let size = [1.0, 5.0, 1.0];
        let mesh = build_row(Pole::NAME, toml_row(TRAFFIC_LIGHT_ROW), &site(size, 1800))
            .expect("traffic light builds");
        let red = corners_in(&mesh, Colour([0xd0, 0x20, 0x20]));
        assert!(!red.is_empty(), "red lamp corners");
        let (lo, hi) = mesh_bounds(&mesh);
        assert!(
            red.iter().any(|p| p[0] < lo[0] + 0.15 * size[0]),
            "-x head red lamp: {red:?}"
        );
        assert!(
            red.iter().any(|p| p[0] > hi[0] - 0.15 * size[0]),
            "+x head red lamp: {red:?}"
        );
        assert!(
            red.iter().any(|p| p[2] < lo[2] + 0.15 * size[2]),
            "-z head red lamp: {red:?}"
        );
        assert!(
            red.iter().any(|p| p[2] > hi[2] - 0.15 * size[2]),
            "+z head red lamp: {red:?}"
        );
    }

    #[test]
    fn the_globe_is_lit() {
        let mesh = build_row(
            Pole::NAME,
            toml_row(GLOBE_LAMP_ROW),
            &site([0.36, 1.5, 0.36], 800),
        )
        .expect("globe lamp builds");
        assert!(
            mesh.triangles
                .iter()
                .any(|(_, paint)| is_night_face(*paint)),
            "a night-lit globe face"
        );
        assert!(!mesh.lamps.is_empty(), "a globe lamp");
        assert!(
            mesh.lamps.iter().any(|&(_, index)| index == LAMP_INDEX),
            "lamp palette index {LAMP_INDEX}"
        );
    }

    #[test]
    fn the_windmill_blades_reach_both_ends_with_coloured_tips() {
        let size = [3.32, 3.02, 1.13];
        let mesh = build_row(Pole::NAME, toml_row(WINDMILL_ROW), &site(size, 760))
            .expect("windmill builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let tips = corners_in(&mesh, WINDMILL_TIP);
        assert!(
            tips.iter().any(|p| p[0] <= lo[0] + 0.02 * size[0]),
            "tip at -x end: {tips:?}"
        );
        assert!(
            tips.iter().any(|p| p[0] >= hi[0] - 0.02 * size[0]),
            "tip at +x end: {tips:?}"
        );
    }

    #[test]
    fn a_transformer_hangs_only_where_asked() {
        let size = [1.42, 4.5, 0.53];
        let with = build_row(
            Pole::NAME,
            toml_row(UTILITY_POLE_TRANSFORMER_ROW),
            &site(size, 680),
        )
        .expect("utility pole with transformer builds");
        assert!(
            !corners_in(&with, Colour([0x8c, 0x90, 0x94])).is_empty(),
            "transformer geometry"
        );
        let without = build_row(Pole::NAME, toml_row(UTILITY_POLE_ROW), &site(size, 680))
            .expect("plain utility pole builds");
        assert!(
            corners_in(&without, Colour([0x8c, 0x90, 0x94])).is_empty(),
            "a utility pole without the feature has no transformer"
        );
    }

    #[test]
    fn the_utility_pole_has_two_crossarms() {
        let size = [1.42, 4.5, 0.53];
        let mesh = build_row(Pole::NAME, toml_row(UTILITY_POLE_ROW), &site(size, 680))
            .expect("utility pole builds");
        let mut heights: Vec<u32> = corners_in(&mesh, Colour([0x7a, 0x48, 0x34]))
            .into_iter()
            .filter(|p| p[1] > 0.8 * size[1])
            .map(|p| (p[1] * 1000.0).round().to_bits())
            .collect();
        heights.sort_unstable();
        heights.dedup();
        assert!(
            heights.len() >= 2,
            "two crossarm heights above 0.8 of the box: {heights:?}"
        );
    }

    #[test]
    fn the_flared_foot_is_wider_than_the_plain_one() {
        let size = [0.3, 1.5, 0.3];
        let width = size[0];
        let height = size[1];
        let green = [0x50, 0x6a, 0x5c];
        let with = build_row(
            Pole::NAME,
            toml_row(TRAFFIC_LIGHT_FLARED_ROW),
            &site(size, 1803),
        )
        .expect("flared traffic light builds");
        let plain = build_row(Pole::NAME, toml_row(TRAFFIC_LIGHT_ROW), &site(size, 1803))
            .expect("plain traffic light builds");
        let (with_lo, with_hi) = mesh_bounds(&with);
        let (plain_lo, plain_hi) = mesh_bounds(&plain);
        let with_green = corners_in(&with, Colour(green));
        let plain_green = corners_in(&plain, Colour(green));
        let at_edge = |p: &[f32; 3], lo: [f32; 3], hi: [f32; 3]| {
            (p[0] - lo[0]).abs() <= 0.02 * width || (hi[0] - p[0]).abs() <= 0.02 * width
        };
        assert!(
            with_green
                .iter()
                .any(|p| p[1] < 0.15 * height && at_edge(p, with_lo, with_hi)),
            "a flared foot corner at the box edge below 0.15 height: {with_green:?}"
        );
        assert!(
            !plain_green
                .iter()
                .any(|p| p[1] < 0.15 * height && at_edge(p, plain_lo, plain_hi)),
            "a plain traffic light has no green corner at the box edge below 0.15 height: \
             {plain_green:?}"
        );
        let wide = |corners: &[[f32; 3]]| {
            corners
                .iter()
                .filter(|p| p[1] < 0.15 * height && p[0].abs() >= 0.40 * width)
                .count()
        };
        assert!(
            wide(&with_green) >= wide(&plain_green),
            "the flared foot is at least as wide as the plain one"
        );
        assert!(
            with_green
                .iter()
                .any(|p| p[1] < 0.15 * height && p[0].abs() >= 0.44 * width),
            "a flared foot corner reaches 0.44 of the width: {with_green:?}"
        );
    }

    #[test]
    fn the_signal_head_fills_its_box() {
        let size = [0.3, 0.3, 0.3];
        let mesh = build_row(Pole::NAME, toml_row(SIGNAL_HEAD_ROW), &site(size, 1803))
            .expect("signal head builds");
        let (lo, hi) = crate::fit::face_bounds(&mesh);
        for axis in 0..3 {
            let want_lo = if axis == 1 { 0.0 } else { -size[axis] / 2.0 };
            let want_hi = if axis == 1 { size[1] } else { size[axis] / 2.0 };
            assert!(
                (lo[axis] - want_lo).abs() <= 1e-3,
                "signal head axis {axis} low {} vs {want_lo}",
                lo[axis]
            );
            assert!(
                (hi[axis] - want_hi).abs() <= 1e-3,
                "signal head axis {axis} high {} vs {want_hi}",
                hi[axis]
            );
        }
        let red = corners_in(&mesh, Colour([0xd0, 0x20, 0x20]));
        assert!(!red.is_empty(), "red lamp corners");
        assert!(
            red.iter().any(|p| p[0] < lo[0] + 0.15 * size[0]),
            "-x head red lamp: {red:?}"
        );
        assert!(
            red.iter().any(|p| p[0] > hi[0] - 0.15 * size[0]),
            "+x head red lamp: {red:?}"
        );
        assert!(
            red.iter().any(|p| p[2] < lo[2] + 0.15 * size[2]),
            "-z head red lamp: {red:?}"
        );
        assert!(
            red.iter().any(|p| p[2] > hi[2] - 0.15 * size[2]),
            "+z head red lamp: {red:?}"
        );
    }

    #[test]
    fn the_lantern_is_lit() {
        let mesh = build_row(
            Pole::NAME,
            toml_row(LANTERN_LAMP_ROW),
            &site([0.3, 1.59, 0.3], 1400),
        )
        .expect("lantern lamp builds");
        assert!(
            mesh.triangles
                .iter()
                .any(|(_, paint)| is_night_face(*paint)),
            "a night-lit lantern face"
        );
        assert!(
            mesh.lamps.iter().any(|&(_, index)| index == 218),
            "lamp palette index 218"
        );
    }

    #[test]
    fn the_spire_guys_reach_the_ground() {
        let size = [0.22, 0.40, 0.13];
        let height = size[1];
        let with =
            build_row(Pole::NAME, toml_row(SPIRE_ROW), &site(size, 200)).expect("spire builds");
        let guy = corners_in(&with, SPIRE_GUY);
        assert!(
            guy.iter().any(|p| p[1] <= 0.02 * height),
            "a guy line reaches the ground: {guy:?}"
        );
        let without = build_row(
            Pole::NAME,
            toml_row(r#"{ kind = "spire" }"#),
            &site(size, 200),
        )
        .expect("plain spire builds");
        assert!(
            corners_in(&without, SPIRE_GUY).is_empty(),
            "a spire without guys has no guy lines"
        );
    }

    #[test]
    fn the_spire_has_a_blue_point_over_a_pale_mast() {
        let size = [0.22, 0.40, 0.13];
        let mesh =
            build_row(Pole::NAME, toml_row(SPIRE_ROW), &site(size, 200)).expect("spire builds");
        let blue = corners_in(&mesh, SPIRE_BLUE);
        assert!(!blue.is_empty());
        assert!(blue.iter().all(|p| p[1] > 0.73 * size[1]));
        assert!(blue.iter().any(|p| p[2] > 0.0));
        let mast = corners_in(&mesh, SPIRE_MAST);
        assert!(!mast.is_empty(), "the upper mast is painted");
    }

    #[test]
    fn the_windmill_nose_points_to_plus_z() {
        let size = [3.32, 3.02, 1.13];
        let mesh = build_row(Pole::NAME, toml_row(WINDMILL_ROW), &site(size, 760))
            .expect("windmill builds");
        let (_, hi) = mesh_bounds(&mesh);
        let spinner = corners_in(&mesh, WINDMILL_SPINNER);
        // The tail fin shares the colour, above the blades at the back.
        assert!(
            spinner.iter().all(|p| p[2] > 0.0 || p[1] > 0.93 * size[1]),
            "{spinner:?}"
        );
        assert!(spinner.iter().any(|p| p[2] >= hi[2] - 1e-4));
    }

    #[test]
    fn the_windmill_tower_tapers() {
        let size = [3.32, 3.02, 1.13];
        let mesh = build_row(Pole::NAME, toml_row(WINDMILL_ROW), &site(size, 760))
            .expect("windmill builds");
        let tower = corners_in(&mesh, WINDMILL_TOWER);
        let width = |low: bool| {
            let xs = tower
                .iter()
                .filter(|p| {
                    if low {
                        p[1] < 0.05 * size[1]
                    } else {
                        p[1] > 0.8 * size[1]
                    }
                })
                .map(|p| p[0]);
            xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min)
        };
        assert!(width(true) > 2.0 * width(false));
    }

    #[test]
    fn a_tiny_budget_still_builds_within_budget() {
        let size = [1.0, 3.0, 1.0];
        for (label, text) in [
            ("traffic-light", TRAFFIC_LIGHT_ROW),
            ("globe-lamp", GLOBE_LAMP_ROW),
            ("windmill", WINDMILL_ROW),
            ("street-lamp", STREET_LAMP_ROW),
            ("utility-pole", UTILITY_POLE_ROW),
            ("utility-transformer", UTILITY_POLE_TRANSFORMER_ROW),
            ("traffic-light-flared", TRAFFIC_LIGHT_FLARED_ROW),
            ("signal-head", SIGNAL_HEAD_ROW),
            ("lantern-lamp", LANTERN_LAMP_ROW),
            ("spire", SPIRE_ROW),
        ] {
            let mesh = build_row(Pole::NAME, toml_row(text), &site(size, 16))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            assert!(
                mesh.triangles.len() <= 16,
                "{label}: {} triangles over a tiny budget",
                mesh.triangles.len()
            );
        }
    }

    /// The race pylon is a round bollard: parallel-sided, five alternating red-and-white
    /// horizontal bands from the bottom, crowned with an always-lit amber dome lamp.
    #[test]
    fn the_race_pylon_is_a_round_banded_bollard_with_a_lit_dome() {
        let size = [0.7f32, 1.47, 0.48];
        let mesh = build_row(
            Pole::NAME,
            toml_row(r#"{ kind = "race_pylon" }"#),
            &site(size, 540),
        )
        .expect("race pylon builds");
        assert!(mesh.triangles.len() <= 540, "{}", mesh.triangles.len());
        let (lo, hi) = mesh_bounds(&mesh);
        for axis in 0..3 {
            assert!(
                (hi[axis] - lo[axis] - size[axis]).abs() < 1e-3,
                "axis {axis} fills {} of {}: {lo:?}..{hi:?}",
                hi[axis] - lo[axis],
                size[axis]
            );
        }
        let white = Paint::White.colour();
        let (base_top, bands_top) = (0.06f32, 0.86f32);
        // Every band's colour, bottom to top, and no triangle of the other colour in it.
        for k in 0..5 {
            let want = if k % 2 == 0 { swatch::RED } else { white };
            let other = if k % 2 == 0 { white } else { swatch::RED };
            let (band_lo, band_hi) = (
                (base_top + (bands_top - base_top) * k as f32 / 5.0) * size[1],
                (base_top + (bands_top - base_top) * (k + 1) as f32 / 5.0) * size[1],
            );
            let in_band = |colour: Colour| {
                mesh.triangles
                    .iter()
                    .zip(&mesh.corner_colours)
                    .filter(|(_, colours)| colours.iter().all(|&rgb| Colour(rgb) == colour))
                    .filter(|((corners, _), _)| {
                        corners
                            .iter()
                            .all(|p| p[1] >= band_lo - 1e-3 && p[1] <= band_hi + 1e-3)
                    })
                    .count()
            };
            assert!(in_band(want) > 0, "band {k} has its colour {want:?}");
            assert_eq!(in_band(other), 0, "band {k} has none of {other:?}");
        }
        // Parallel-sided and round: every band corner sits one post radius (0.40 of the
        // smaller footprint side) from the axis, at the bottom as at the top, all round.
        let post_r = 0.40 * size[0].min(size[2]);
        let stripe_corners: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| {
                colours
                    .iter()
                    .all(|&rgb| Colour(rgb) == swatch::RED || Colour(rgb) == white)
            })
            .flat_map(|((corners, _), _)| corners.iter().copied())
            .filter(|p| p[1] >= base_top * size[1] - 1e-3 && p[1] <= bands_top * size[1] + 1e-3)
            .collect();
        assert!(!stripe_corners.is_empty(), "band corners");
        for p in &stripe_corners {
            let radius = (p[0] * p[0] + p[2] * p[2]).sqrt();
            assert!(
                (radius - post_r).abs() < 0.002,
                "corner {p:?} at radius {radius}, want {post_r}"
            );
        }
        let radius_at = |low: bool| {
            stripe_corners
                .iter()
                .filter(|p| {
                    if low {
                        p[1] < 0.25 * size[1]
                    } else {
                        p[1] > 0.60 * size[1]
                    }
                })
                .map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt())
                .fold(f32::INFINITY, f32::min)
        };
        assert!(
            (radius_at(true) - radius_at(false)).abs() < 0.002,
            "post radius low {} vs high {} (parallel-sided)",
            radius_at(true),
            radius_at(false)
        );
        // A level ring of the post has twelve corners round the axis.
        let ring_y = (base_top + (bands_top - base_top) / 5.0) * size[1];
        let mut ring_corners: Vec<[f32; 3]> = stripe_corners
            .iter()
            .filter(|p| (p[1] - ring_y).abs() < 1e-3)
            .copied()
            .collect();
        ring_corners.sort_by(|a, b| a[0].total_cmp(&b[0]));
        ring_corners.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-3 && (a[2] - b[2]).abs() < 1e-3);
        assert_eq!(
            ring_corners.len(),
            12,
            "twelve-sided post: {ring_corners:?}"
        );
        let lit = crate::testing::materials_in(&mesh, swatch::SIGNAL_ORANGE);
        assert!(
            lit.iter().any(|(t, _, mat)| {
                mat.activation == Activation::Always && t.iter().all(|p| p[1] >= 0.80 * size[1])
            }),
            "top dome lamp glows always"
        );
    }

    #[test]
    fn the_chequered_pylon_row_fills_its_box() {
        check_recipe::<Pole>(
            &[
                recipe_case(
                    "chequered-pylon",
                    r#"{ kind = "chequered_pylon", colours = ["dark_red", "black"] }"#,
                ),
                recipe_case(
                    "chequered-pylon-white",
                    r#"{ kind = "chequered_pylon", colours = ["white", "black"] }"#,
                ),
            ],
            &[(48, 0)],
            CheckOpts {
                fit: Pole::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_pylon_is_chequered_on_every_face_at_the_floor() {
        let size = [2.0f32, 4.0, 2.0];
        let mesh = build_row(
            Pole::NAME,
            toml_row(r#"{ kind = "chequered_pylon", colours = ["dark_red", "black"] }"#),
            &site(size, Pole::FLOOR),
        )
        .expect("chequered pylon builds");
        let area = |colour: Colour, face: usize| -> f32 {
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, rgb)| rgb.iter().all(|&rgb| Colour(rgb) == colour))
                .map(|((tri, _), _)| {
                    let n = facet(*tri);
                    let (x, z) = (n[0], n[2]);
                    let side = match (x.abs() > z.abs(), x > 0.0, z > 0.0) {
                        (false, _, true) => 0,
                        (true, true, _) => 1,
                        (false, _, false) => 2,
                        (true, false, _) => 3,
                    };
                    if side == face {
                        crate::solid::dot(n, n).sqrt() / 2.0
                    } else {
                        0.0
                    }
                })
                .sum()
        };
        for face in 0..4 {
            let red = area(Paint::DarkRed.colour(), face);
            let black = area(Paint::Black.colour(), face);
            assert!(red > 0.0 && black > 0.0, "face {face}: {red}, {black}");
            // Five cells of one colour and four of the other, the cells shrinking upward.
            assert!(
                red.max(black) < 1.6 * red.min(black),
                "face {face}: {red}, {black}"
            );
        }
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(tri, _)| tri.iter().map(|p| p[1]))
            .fold(0.0f32, f32::max);
        assert!(
            (top - size[1]).abs() < 0.01,
            "the stem reaches the top: {top}"
        );
    }

    #[test]
    fn chequer_colours_are_only_for_the_pylon() {
        for bad in [
            r#"{ kind = "chequered_pylon" }"#,
            r#"{ kind = "chequered_pylon", colours = ["red"] }"#,
            r#"{ kind = "chequered_pylon", colours = ["red", "white", "black"] }"#,
            r#"{ kind = "race_pylon", colours = ["red", "white"] }"#,
        ] {
            let err = check_row(Pole::NAME, toml_row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Pole::NAME), "{bad}: {err}");
        }
    }

    /// The arm lamp's head hangs at the low `z` end, its post stands at the high `z` end, and
    /// it has exactly one lamp.
    #[test]
    fn the_arm_lamp_post_and_head_are_at_opposite_ends() {
        let size = [0.2f32, 3.06, 0.95];
        let mesh = build_row(Pole::NAME, toml_row(ARM_LAMP_ROW), &site(size, 200))
            .expect("arm lamp builds");
        assert_eq!(mesh.lamps.len(), 1, "one lamp");
        assert_eq!(mesh.lamps[0].1, LAMP_INDEX, "lamp palette index");
        let head = corners_in(&mesh, STREET_HEAD);
        assert!(!head.is_empty(), "a head");
        assert!(head.iter().all(|p| p[2] < 0.0), "head at low z: {head:?}");
        let post_low = corners_in(&mesh, STREET_STEEL)
            .into_iter()
            .filter(|p| p[1] < 0.5 * size[1])
            .collect::<Vec<_>>();
        assert!(!post_low.is_empty(), "a post");
        assert!(
            post_low.iter().all(|p| p[2] > 0.3),
            "post at high z: {post_low:?}"
        );
    }

    /// The new kinds lose nothing at a budget of 200: the mesh is the mesh at 100000.
    #[test]
    fn the_new_pole_kinds_fit_200_triangles() {
        for (row, size) in [
            (CROSSBAR_ROW, [2.6f32, 4.5, 0.32]),
            (CROSSBAR_ROW, [2.25, 4.5, 0.1]),
            (ARM_LAMP_ROW, [0.2, 3.06, 0.95]),
            (ARM_LAMP_ROW, [0.1, 3.0, 1.0]),
        ] {
            let at_200 =
                build_row(Pole::NAME, toml_row(row), &site(size, 200)).expect("new kind builds");
            assert!(
                at_200.triangles.len() <= 200,
                "{row} {size:?}: {} triangles over 200",
                at_200.triangles.len()
            );
            let at_full = build_row(Pole::NAME, toml_row(row), &site(size, 100_000))
                .expect("new kind builds");
            assert_eq!(at_200, at_full, "{row} {size:?}: budget dropped pieces");
        }
    }
}
