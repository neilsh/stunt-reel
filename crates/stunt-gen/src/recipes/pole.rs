//! Pole props (#2341): a four-way traffic light, a signal head, a lantern lamp, a rocket, a globe
//! lamp, a windmill, a street lamp, a utility pole and an air-race pylon (#3086).
//!
//! Each kind builds in the final box orientation from closed boxes, the shared [`post`] part and,
//! where a kind needs them, a ball, a pyramid, a beam, [`cable`]s, rods and lofts (the race
//! pylon's shaft and flag); `features` add the utility pole's transformer, the traffic light's
//! flared foot and the rocket's guy lines.

use serde::Deserialize;

use crate::parts::cable::cable;
use crate::parts::post::post;
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, ball, prism, rod};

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
    /// A small rocket with crossed fins and optional guy lines.
    Rocket,
    /// A globe lamp on a dark pedestal.
    GlobeLamp,
    /// A windmill: a thin tower, a nacelle with a spinner and two red-tipped blades.
    Windmill,
    /// A street lamp with an arm and a night-lit head.
    StreetLamp,
    /// A utility pole with two crossarms and an optional transformer.
    UtilityPole,
    /// A tapered, banded air-race pylon with a ball, a mast and a swallow-tailed flag (#3086).
    RacePylon,
}

/// A feature some pole kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A grey transformer drum hung on the utility pole's `-z` side.
    Transformer,
    /// A three-step flared foot on the traffic light.
    FlaredFoot,
    /// Three guy lines anchoring the rocket to the ground.
    Guys,
}

/// What a pole row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which pole prop it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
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
/// The windmill's grey nacelle.
const WINDMILL_NACELLE: Colour = Colour::rgb(0x9a, 0xa0, 0xa0);
/// The windmill's red spinner.
const WINDMILL_SPINNER: Colour = Colour::rgb(0xb0, 0x20, 0x30);
/// The windmill's pale blades.
const WINDMILL_BLADE: Colour = Colour::rgb(0xf0, 0xf0, 0xf0);
/// The windmill's red blade tips.
const WINDMILL_TIP: Colour = Colour::rgb(0xd0, 0x20, 0x20);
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
/// The rocket's pale body.
const ROCKET_BODY: Colour = Colour::rgb(0xe8, 0xe8, 0xe8);
/// The rocket's red nose cone.
const ROCKET_NOSE: Colour = Colour::rgb(0xc0, 0x20, 0x20);
/// The rocket's dark crossed fins.
const ROCKET_FIN: Colour = Colour::rgb(0x20, 0x20, 0x20);
/// The rocket's grey guy lines.
const ROCKET_GUY: Colour = Colour::rgb(0x40, 0x40, 0x40);

/// The night-lit palette index shared by the globe and street lamp heads.
const LAMP_INDEX: u8 = 218;

impl Recipe for Pole {
    const NAME: &'static str = "pole";
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Stretch;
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
            Kind::Rocket => rocket(bounds, site.detail(), &mut budget, m, guys),
            Kind::GlobeLamp => globe_lamp(bounds, site.detail(), &mut budget, m),
            Kind::Windmill => windmill(bounds, &mut budget, m),
            Kind::StreetLamp => street_lamp(bounds, &mut budget, m),
            Kind::RacePylon => race_pylon(bounds, &mut budget, m),
            Kind::UtilityPole => utility_pole(bounds, &mut budget, m, transformer),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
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
        if p.features.contains(&Feature::Guys) && p.kind != Kind::Rocket {
            return Err(RecipeError::invalid("guy lines are only for a rocket"));
        }
        Ok(())
    }
}

/// The point at the fractional position `f` of `b`.
fn at(b: Box3, f: [f32; 3]) -> [f32; 3] {
    b.point_at(f)
}

/// Adds `child` to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, child: Model) {
    m.try_add(budget, child);
}

/// Adds a closed flat-shaded box from `lo` to `hi` when it has volume and `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    if bounds.width() <= 0.0 || bounds.height() <= 0.0 || bounds.length() <= 0.0 {
        return;
    }
    let mut child = Model::new();
    child.add(Solid::box_(bounds), colour, Look::Flat);
    add(m, budget, child);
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

/// Builds the race pylon into `m`: the banded shaft, ball, flag and mast.
fn race_pylon(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [w, h, l] = b.size();
    let [cx, _, cz] = b.center();
    // One straight taper from the ground, so no level is a step.
    let ring = |y: f32| -> Vec<[f32; 3]> {
        let share = 1.0 - 0.6 * y / 0.62;
        let y = at(b, [0.0, y, 0.0])[1];
        (0..6)
            .map(|k| {
                let (s, c) = (std::f32::consts::FRAC_PI_6 * (2 * k + 1) as f32).sin_cos();
                let rx = 0.5 * w / std::f32::consts::FRAC_PI_6.cos();
                [cx + share * rx * c, y, cz + share * 0.5 * l * s]
            })
            .collect()
    };
    let levels = [0.0f32, 0.07, 0.18, 0.29, 0.40, 0.51, 0.62];
    let colours = [
        PYLON_FOOT,
        PYLON_RED,
        PYLON_WHITE,
        PYLON_RED,
        PYLON_WHITE,
        PYLON_RED,
    ];
    let mut shaft = Model::new();
    for (k, (pair, colour)) in levels.windows(2).zip(colours).enumerate() {
        let &[lo, hi] = pair else { continue };
        let caps = match k {
            0 => Caps::Start,
            5 => Caps::End,
            _ => Caps::Neither,
        };
        if let Ok(band) = Solid::loft(&[ring(lo), ring(hi)], caps, SideShading::Faceted) {
            shaft.add(band, colour, Look::Flat);
        }
    }
    add(m, budget, shaft);
    let r = (0.15 * w).min(0.07 * h);
    let centre = [cx, at(b, [0.0, 0.62, 0.0])[1] + 0.8 * r, cz];
    if let Ok(ball_box) = Box3::try_new(centre.map(|c| c - r), centre.map(|c| c + r)) {
        let mut child = Model::new();
        child.add(
            ball(BallTier::Fine).fit_box(ball_box),
            swatch::YELLOW,
            Look::Flat,
        );
        add(m, budget, child);
    }
    let mut flag = Model::new();
    for (y_out, lap, half, colour) in [
        ([0.985f32, 0.975, 0.98, 0.955], 0.0, 0.010 * w, PYLON_RED),
        ([0.795, 0.785, 0.79, 0.765], 0.002, 0.008 * w, PYLON_WHITE),
    ] {
        // Stations from the hoist to the tail: outer edge x, middle edge x, sideways wave.
        let stations = [
            (0.50f32, 0.50f32, 0.0f32, 0.890f32),
            (0.38, 0.38, 0.05, 0.880),
            (0.27, 0.27, -0.03, 0.885),
            (0.02, 0.15, 0.04, 0.860),
        ];
        let rings: Vec<_> = stations
            .iter()
            .zip(y_out)
            .map(|(&(xo, xm, wave, ym), yo)| {
                let z = cz + wave * w;
                let [xo, yo, _] = at(b, [xo, yo, 0.0]);
                let [xm, ym, _] = at(b, [xm, ym + lap, 0.0]);
                vec![
                    [xm, ym, z - half],
                    [xm, ym, z + half],
                    [xo, yo, z + half],
                    [xo, yo, z - half],
                ]
            })
            .collect();
        if let Ok(half_flag) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            flag.add(half_flag, colour, Look::Flat);
        }
    }
    add(m, budget, flag);
    let mut mast = Model::new();
    mast.add(
        rod(at(b, [0.5, 0.66, 0.5]), at(b, [0.5, 1.0, 0.5]), 0.02 * w, 6),
        STREET_STEEL,
        Look::Flat,
    );
    add(m, budget, mast);
}

/// The race pylon's dark foot.
const PYLON_FOOT: Colour = STREET_BASE;
/// The race pylon's marker red, brighter than `swatch::RED`.
const PYLON_RED: Colour = Colour::rgb(0xd0, 0x20, 0x20);
/// The race pylon's white, short of `swatch::WHITE`, which blooms at dusk.
const PYLON_WHITE: Colour = Colour::rgb(0xd4, 0xd4, 0xd0);

/// Builds the four-way traffic light into `m`, with its three-step flared foot when `flared`.
fn traffic_light(bounds: Box3, budget: &mut Budget, m: &mut Model, flared: bool) {
    let [width, height, length] = bounds.size();
    let min_half = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    if flared {
        for (half_share, y_lo, y_hi) in [
            (0.45f32, 0.0f32, 0.045f32),
            (0.30, 0.04, 0.085),
            (0.18, 0.08, 0.125),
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
    add(
        m,
        budget,
        post([cx, y0, cz], 0.74 * height, 0.10 * min_half, POLE_GREEN),
    );
    let head_y0 = 0.74;
    let head_y1 = 1.0;
    add_box(
        m,
        budget,
        at(bounds, [0.3, head_y0, 0.3]),
        at(bounds, [0.7, head_y1, 0.7]),
        HEAD_DARK,
    );
    for sign in [-1.0f32, 1.0] {
        traffic_light_face(bounds, budget, m, true, sign, (head_y0, head_y1), 0.20);
    }
    for sign in [-1.0f32, 1.0] {
        traffic_light_face(bounds, budget, m, false, sign, (head_y0, head_y1), 0.20);
    }
}

/// Builds the single signal head into `m`, filling its box with four lamp faces.
fn signal_head(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        at(bounds, [0.25, 0.0, 0.25]),
        at(bounds, [0.75, 1.0, 0.75]),
        HEAD_DARK,
    );
    for sign in [-1.0f32, 1.0] {
        traffic_light_face(bounds, budget, m, true, sign, (0.0, 1.0), 0.25);
    }
    for sign in [-1.0f32, 1.0] {
        traffic_light_face(bounds, budget, m, false, sign, (0.0, 1.0), 0.25);
    }
}

/// Builds the lantern lamp into `m`: a stepped base, post, crossbar, lit lantern and pyramid cap.
fn lantern_lamp(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min_side = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let base_half = 0.30 * min_side;
    let base_top = at(bounds, [0.5, 0.04, 0.5])[1];
    add_box(
        m,
        budget,
        [cx - base_half, y0, cz - base_half],
        [cx + base_half, base_top, cz + base_half],
        LANTERN_DARK,
    );
    let step_half = 0.20 * min_side;
    let step_top = at(bounds, [0.5, 0.08, 0.5])[1];
    add_box(
        m,
        budget,
        [cx - step_half, base_top, cz - step_half],
        [cx + step_half, step_top, cz + step_half],
        LANTERN_DARK,
    );
    add(
        m,
        budget,
        post([cx, y0, cz], 0.80 * height, 0.06 * min_side, LANTERN_DARK),
    );
    let bar_half = 0.03 * min_side;
    let bar_lo = at(bounds, [0.25, 0.78, 0.5]);
    let bar_hi = at(bounds, [0.75, 0.80, 0.5]);
    add_box(
        m,
        budget,
        [bar_lo[0], bar_lo[1], cz - bar_half],
        [bar_hi[0], bar_hi[1], cz + bar_half],
        LANTERN_DARK,
    );
    let mut lantern = Model::new();
    for (half_share, y_lo, y_hi) in [
        (0.10f32, 0.82f32, 0.875f32),
        (0.14, 0.87, 0.925),
        (0.18, 0.92, 0.935),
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
    add(m, budget, lantern);
    let cap_half = 0.18 * min_side;
    let cap_top = at(bounds, [0.5, 1.0, 0.5])[1];
    if let Ok(cap_box) = Box3::try_new(
        [
            cx - cap_half,
            at(bounds, [0.5, 0.93, 0.5])[1],
            cz - cap_half,
        ],
        [cx + cap_half, cap_top, cz + cap_half],
    ) {
        let mut child = Model::new();
        child.add(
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
        add(m, budget, child);
    }
}

/// Builds the rocket into `m`, adding its three guy lines when `guys`.
fn rocket(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model, guys: bool) {
    let [width, height, length] = bounds.size();
    let min_side = width.min(length);
    let [cx, _, cz] = at(bounds, [0.5, 0.5, 0.5]);
    let body_half = 0.25 * min_side;
    let body_y0 = at(bounds, [0.5, 0.06, 0.5])[1];
    let body_y1 = at(bounds, [0.5, 0.80, 0.5])[1];
    let body_top = at(bounds, [0.5, 0.805, 0.5])[1];
    add_box(
        m,
        budget,
        [cx - body_half, body_y0, cz - body_half],
        [cx + body_half, body_top, cz + body_half],
        ROCKET_BODY,
    );
    let nose_top = at(bounds, [0.5, 1.0, 0.5])[1];
    if let Ok(nose_box) = Box3::try_new(
        [cx - body_half, body_y1, cz - body_half],
        [cx + body_half, nose_top, cz + body_half],
    ) {
        let mut child = Model::new();
        child.add(
            prism(PrismSpec {
                sides: 4,
                top_radius: 0.0,
                phase_radians: std::f32::consts::FRAC_PI_4,
                side_shading: SideShading::Faceted,
                bottom_cap: BottomCap::Capped,
            })
            .fit_box(nose_box),
            ROCKET_NOSE,
            Look::Flat,
        );
        add(m, budget, child);
    }
    let fin_half = 0.01 * min_side;
    let fin_y0 = at(bounds, [0.5, 0.06, 0.5])[1];
    let fin_y1 = at(bounds, [0.5, 0.25, 0.5])[1];
    add_box(
        m,
        budget,
        [bounds.min()[0], fin_y0, cz - fin_half],
        [bounds.max()[0], fin_y1, cz + fin_half],
        ROCKET_FIN,
    );
    let short_y0 = at(bounds, [0.5, 0.08, 0.5])[1];
    let short_y1 = at(bounds, [0.5, 0.23, 0.5])[1];
    add_box(
        m,
        budget,
        [cx - fin_half, short_y0, bounds.min()[2]],
        [cx + fin_half, short_y1, bounds.max()[2]],
        ROCKET_FIN,
    );
    if guys {
        let start = at(bounds, [0.5, 0.7, 0.5]);
        let half = (0.01 * height).max(0.002);
        for ground in [
            at(bounds, [0.0, 0.0, 0.5]),
            at(bounds, [1.0, 0.0, 0.2]),
            at(bounds, [1.0, 0.0, 0.8]),
        ] {
            add(
                m,
                budget,
                cable(start, ground, 0.0, half, detail, ROCKET_GUY),
            );
        }
    }
}

/// Builds one housing, backing plate and three lamps on a traffic light's face.
///
/// `core` is the face's half extent from the box middle; the housing stands `0.12` proud of it
/// unless capped by the box edge.
fn traffic_light_face(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    along_x: bool,
    sign: f32,
    (y0, y1): (f32, f32),
    core: f32,
) {
    let face = 0.5 + sign * core;
    let depth = 0.12f32.min(0.5 - core);
    let outer = face + sign * depth;
    let plate_outer = outer + sign * 0.02;
    let lamp_outer = plate_outer + sign * 0.02;
    let interval = |a: f32, b: f32| (a.min(b), a.max(b));
    let (h0, h1) = interval(outer, face);
    let (p0, p1) = interval(plate_outer, outer);
    let (l0, l1) = interval(lamp_outer, plate_outer);
    let corner = |axis0: f32, axis1: f32, across0: f32, across1: f32, ylo: f32, yhi: f32| {
        if along_x {
            (
                at(bounds, [axis0, ylo, across0]),
                at(bounds, [axis1, yhi, across1]),
            )
        } else {
            (
                at(bounds, [across0, ylo, axis0]),
                at(bounds, [across1, yhi, axis1]),
            )
        }
    };
    let (lo, hi) = corner(h0, h1, 0.32, 0.68, y0, y1);
    add_box(m, budget, lo, hi, HEAD_DARK);
    let plate_y0 = y0 + 0.02;
    let plate_y1 = y1 - 0.02;
    let (lo, hi) = corner(p0, p1, 0.30, 0.70, plate_y0, plate_y1);
    add_box(m, budget, lo, hi, POLE_GREEN);
    let span = y1 - y0;
    let lamp_h = 0.22 * span;
    for (height, colour) in [(0.80f32, LAMP_RED), (0.55, LAMP_AMBER), (0.30, LAMP_GREEN)] {
        let centre = y0 + height * span;
        let (lo, hi) = corner(
            l0,
            l1,
            0.43,
            0.57,
            centre - lamp_h / 2.0,
            centre + lamp_h / 2.0,
        );
        add_box(m, budget, lo, hi, colour);
    }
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
    add(
        m,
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
    add(m, budget, child);
}

/// Builds the windmill into `m`: a thin tower, a nacelle with a red spinner and two horizontal
/// blades with red tips.
fn windmill(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [_, height, length] = bounds.size();
    let [cx, _, _] = at(bounds, [0.5, 0.0, 0.5]);
    let z_of = |f: f32| at(bounds, [0.5, 0.0, f])[2];
    let x_of = |f: f32| at(bounds, [f, 0.0, 0.5])[0];
    add(
        m,
        budget,
        post(
            at(bounds, [0.5, 0.0, 0.45]),
            0.84 * height,
            0.03 * length,
            WINDMILL_TOWER,
        ),
    );
    let hub_y = at(bounds, [0.5, 0.89, 0.5])[1];
    let nacelle = 0.05 * height;
    add_centred_box(
        m,
        budget,
        [cx, hub_y, f32::midpoint(z_of(0.30), z_of(0.60))],
        [nacelle, nacelle, (z_of(0.60) - z_of(0.30)) / 2.0],
        WINDMILL_NACELLE,
    );
    for (near, far, half) in [(0.22f32, 0.31f32, 0.04f32), (0.14, 0.23, 0.02)] {
        add_centred_box(
            m,
            budget,
            [cx, hub_y, f32::midpoint(z_of(near), z_of(far))],
            [half * height, half * height, (z_of(far) - z_of(near)) / 2.0],
            WINDMILL_SPINNER,
        );
    }
    let blade_z = f32::midpoint(z_of(0.20), z_of(0.26));
    let blade_half = [0.0, 0.006 * height, 0.015 * length];
    for (inner, blade_end, tip_start, outer) in
        [(0.46f32, 0.07f32, 0.05f32, 0.0f32), (0.54, 0.93, 0.95, 1.0)]
    {
        let [cut_a, cut_b] = [x_of(inner), x_of(blade_end)];
        add_centred_box(
            m,
            budget,
            [f32::midpoint(cut_a, cut_b), hub_y, blade_z],
            [(cut_a - cut_b).abs() / 2.0, blade_half[1], blade_half[2]],
            WINDMILL_BLADE,
        );
        let [tip_a, tip_b] = [x_of(tip_start), x_of(outer)];
        add_centred_box(
            m,
            budget,
            [f32::midpoint(tip_a, tip_b), hub_y, blade_z],
            [(tip_a - tip_b).abs() / 2.0, blade_half[1], blade_half[2]],
            WINDMILL_TIP,
        );
    }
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
    add(
        m,
        budget,
        post([px, y0, pz], 0.95 * height, 0.03 * min_side, STREET_STEEL),
    );
    let arm_start = at(bounds, [0.1, 0.93, 0.1]);
    let arm_end = at(bounds, [0.9, 0.99, 0.9]);
    let mut arm = Model::new();
    arm.add(
        Solid::beam(arm_start, arm_end, [0.7, 0.0, -0.7], 0.015 * height),
        STREET_STEEL,
        Look::Flat,
    );
    add(m, budget, arm);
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
    add(m, budget, child);
}

/// Builds the utility pole into `m`, with its transformer when `transformer`.
fn utility_pole(bounds: Box3, budget: &mut Budget, m: &mut Model, transformer: bool) {
    let [width, height, length] = bounds.size();
    let min_half = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let pole_half = 0.18 * min_half;
    add(
        m,
        budget,
        post([cx, y0, cz], height, pole_half, UTILITY_WOOD),
    );
    for arm_y in [0.88f32, 0.80] {
        crossarm(bounds, budget, m, arm_y, 0.8);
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
        let radius = 0.12 * width;
        let box_w = 0.24 * width;
        let y_lo = at(bounds, [0.5, 0.62, 0.5])[1];
        let y_hi = at(bounds, [0.5, 0.74, 0.5])[1];
        let z_half = 0.07 * length;
        let wanted_z = cz - pole_half - radius;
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
    for x_fraction in [0.12f32, 0.5, 0.88] {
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
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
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
    const ROCKET_ROW: &str = r#"{ kind = "rocket", features = ["guys"] }"#;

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

    fn corners_with(mesh: &OpenModelMesh, colour: [u8; 3]) -> Vec<[f32; 3]> {
        let mut out = Vec::new();
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (corner, rgb) in corners.iter().zip(colours) {
                if *rgb == colour {
                    out.push(*corner);
                }
            }
        }
        out
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            case("traffic-light", TRAFFIC_LIGHT_ROW),
            case("street-lamp", STREET_LAMP_ROW),
            case("globe-lamp", GLOBE_LAMP_ROW),
            case("utility-pole", UTILITY_POLE_ROW),
            case("utility-pole-transformer", UTILITY_POLE_TRANSFORMER_ROW),
            case("windmill", WINDMILL_ROW),
            case("traffic-light-flared", TRAFFIC_LIGHT_FLARED_ROW),
            case("signal-head", SIGNAL_HEAD_ROW),
            case("lantern-lamp", LANTERN_LAMP_ROW),
            case("rocket", ROCKET_ROW),
            case("race-pylon", r#"{ kind = "race_pylon" }"#),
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

    #[test]
    fn a_feature_its_kind_does_not_draw_is_rejected() {
        for bad in [
            r#"{ kind = "windmill", features = ["transformer"] }"#,
            r#"{ kind = "globe_lamp", features = ["flared_foot"] }"#,
            r#"{ kind = "traffic_light", features = ["guys"] }"#,
            "{}",
            r#"{ kind = "street_lamp", rise = 1.0 }"#,
        ] {
            let err = check_row(Pole::NAME, row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Pole::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn the_traffic_light_head_faces_four_ways() {
        let size = [1.0, 5.0, 1.0];
        let mesh = build_row(Pole::NAME, row(TRAFFIC_LIGHT_ROW), &site(size, 1800))
            .expect("traffic light builds");
        let red = corners_with(&mesh, [0xd0, 0x20, 0x20]);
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
            row(GLOBE_LAMP_ROW),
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
    fn the_windmill_blades_reach_both_ends_with_red_tips() {
        let size = [3.32, 3.02, 1.13];
        let mesh =
            build_row(Pole::NAME, row(WINDMILL_ROW), &site(size, 760)).expect("windmill builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let tips = corners_with(&mesh, [0xd0, 0x20, 0x20]);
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
            row(UTILITY_POLE_TRANSFORMER_ROW),
            &site(size, 680),
        )
        .expect("utility pole with transformer builds");
        assert!(
            !corners_with(&with, [0x8c, 0x90, 0x94]).is_empty(),
            "transformer geometry"
        );
        let without = build_row(Pole::NAME, row(UTILITY_POLE_ROW), &site(size, 680))
            .expect("plain utility pole builds");
        assert!(
            corners_with(&without, [0x8c, 0x90, 0x94]).is_empty(),
            "a utility pole without the feature has no transformer"
        );
    }

    #[test]
    fn the_utility_pole_has_two_crossarms() {
        let size = [1.42, 4.5, 0.53];
        let mesh = build_row(Pole::NAME, row(UTILITY_POLE_ROW), &site(size, 680))
            .expect("utility pole builds");
        let mut heights: Vec<u32> = corners_with(&mesh, [0x7a, 0x48, 0x34])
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
        let with = build_row(Pole::NAME, row(TRAFFIC_LIGHT_FLARED_ROW), &site(size, 1803))
            .expect("flared traffic light builds");
        let plain = build_row(Pole::NAME, row(TRAFFIC_LIGHT_ROW), &site(size, 1803))
            .expect("plain traffic light builds");
        let (with_lo, with_hi) = mesh_bounds(&with);
        let (plain_lo, plain_hi) = mesh_bounds(&plain);
        let with_green = corners_with(&with, green);
        let plain_green = corners_with(&plain, green);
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
        let mesh = build_row(Pole::NAME, row(SIGNAL_HEAD_ROW), &site(size, 1803))
            .expect("signal head builds");
        let (lo, hi) = mesh_bounds(&mesh);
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
        let red = corners_with(&mesh, [0xd0, 0x20, 0x20]);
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
            row(LANTERN_LAMP_ROW),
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
    fn the_rocket_guys_reach_the_ground() {
        let size = [0.22, 0.40, 0.13];
        let height = size[1];
        let with = build_row(Pole::NAME, row(ROCKET_ROW), &site(size, 400))
            .expect("rocket with guys builds");
        let guy = corners_with(&with, [0x40, 0x40, 0x40]);
        assert!(
            guy.iter().any(|p| p[1] <= 0.01 * height),
            "a guy line reaches the ground: {guy:?}"
        );
        let without = build_row(Pole::NAME, row(r#"{ kind = "rocket" }"#), &site(size, 400))
            .expect("plain rocket builds");
        assert!(
            corners_with(&without, [0x40, 0x40, 0x40]).is_empty(),
            "a rocket without guys has no guy lines"
        );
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
            ("rocket", ROCKET_ROW),
        ] {
            let mesh = build_row(Pole::NAME, row(text), &site(size, 16))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            assert!(
                mesh.triangles.len() <= 16,
                "{label}: {} triangles over a tiny budget",
                mesh.triangles.len()
            );
        }
    }

    /// The race pylon's shaft narrows on one straight line from the full plan to two fifths of
    /// it, and changes colour four times above its foot.
    #[test]
    fn the_race_pylon_tapers_without_a_step() {
        let size = [0.7f32, 1.47, 0.48];
        let mesh = build_row(
            Pole::NAME,
            row(r#"{ kind = "race_pylon" }"#),
            &site(size, 540),
        )
        .expect("race pylon builds");
        let shaft_top = 0.62 * size[1];
        let mut levels: Vec<(f32, f32)> = Vec::new();
        for colour in [PYLON_FOOT, PYLON_RED, PYLON_WHITE] {
            for p in corners_with(&mesh, colour.into()) {
                if p[1] > shaft_top + 1e-3 {
                    continue;
                }
                match levels.iter_mut().find(|(y, _)| (*y - p[1]).abs() < 1e-3) {
                    Some((_, reach)) => *reach = reach.max(p[0].abs()),
                    None => levels.push((p[1], p[0].abs())),
                }
            }
        }
        levels.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(levels.len(), 7, "a foot and five bands: {levels:?}");
        // Each band's colour, from the triangle whose corners lie on its two levels.
        let bands: Vec<[u8; 3]> = levels
            .windows(2)
            .map(|pair| {
                let &[(lo, _), (hi, _)] = pair else {
                    panic!("a pair of levels");
                };
                let on = |p: &[f32; 3], y: f32| (p[1] - y).abs() < 1e-3;
                mesh.triangles
                    .iter()
                    .zip(&mesh.corner_colours)
                    .find(|((t, _), _)| {
                        t.iter().all(|p| on(p, lo) || on(p, hi))
                            && t.iter().any(|p| on(p, lo))
                            && t.iter().any(|p| on(p, hi))
                    })
                    .map(|(_, c)| c[0])
                    .expect("a band triangle")
            })
            .collect();
        let want = [
            PYLON_FOOT,
            PYLON_RED,
            PYLON_WHITE,
            PYLON_RED,
            PYLON_WHITE,
            PYLON_RED,
        ];
        assert_eq!(
            bands,
            want.map(<[u8; 3]>::from),
            "foot, then red and white in turn"
        );
        for &(y, reach) in &levels {
            let want = 0.5 * size[0] * (1.0 - 0.6 * y / shaft_top);
            assert!((reach - want).abs() < 0.005, "at {y}: {reach}, not {want}");
        }
    }
}
