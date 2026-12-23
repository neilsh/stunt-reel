//! Signboard props: a scoreboard, a framed notice board (#2341), a gantry (#2353), a ferry sign
//! (#2869), an airport sign and an emergency call box (#3086), a give-way sign (#2949).
//!
//! Each kind builds from closed flat-shaded solids in the final box orientation;
//! the scoreboard's `pennants` feature adds three masts with flags above the board, and its `lit`
//! feature makes the board and its bars and grid glow at night.

use serde::Deserialize;
use stunt_core::contracts::EmissiveMaterial;

use crate::parts::post::post;
use crate::prelude::*;
use crate::solid::{rod, taper_box};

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
    /// An emergency call box: a blue telephone board on one round post.
    CallBox,
    /// A thin post under a flat warm triangle with its point down.
    YieldSign,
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
    /// The side a call box's telephone housing faces; absent means `w`.
    #[serde(default)]
    pub front: Option<Side>,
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
/// The call box's pale rim, symbol and housing.
const CALL_PALE: Colour = swatch::WALL;
/// The call box housing's dark recess, a blue-black short of `swatch::BLACK`.
const CALL_RECESS: Colour = Colour::rgb(0x2c, 0x30, 0x34);

impl Recipe for Signboard {
    const NAME: &'static str = "signboard";
    const FLOOR: u32 = 60;
    const FIT: FitMode = FitMode::Stretch;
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
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if !p.features.is_empty() && p.kind != Kind::Scoreboard {
            return Err(RecipeError::invalid(
                "pennants and lit are only for a scoreboard",
            ));
        }
        if p.front.is_some() && p.kind != Kind::CallBox {
            return Err(RecipeError::invalid("front is only for a call box"));
        }
        if matches!(p.front, Some(Side::N | Side::S)) {
            return Err(RecipeError::invalid("front must be w or e for a call box"));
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
    if bounds.width() <= 0.0 || bounds.height() <= 0.0 || bounds.length() <= 0.0 {
        return;
    }
    let mut child = Model::new();
    child.add(Solid::box_(bounds), colour, look);
    add(m, budget, child);
}

/// Adds a flat-shaded rectangular face slab on the `+z` face of a board from `z0` to `z1`.
fn add_slab(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    x: [f32; 2],
    y: [f32; 2],
    z: [f32; 2],
    colour: Colour,
) {
    add_box(
        m,
        budget,
        at(bounds, [x[0], y[0], z[0]]),
        at(bounds, [x[1], y[1], z[1]]),
        colour,
    );
}

/// Builds the scoreboard into `m` with its `features`.
fn scoreboard(bounds: Box3, budget: &mut Budget, m: &mut Model, features: &[Feature]) {
    let [width, height, _] = bounds.size();
    for x in [0.3f32, 0.7] {
        add(
            m,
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
    add_box_as(
        m,
        budget,
        [
            at(bounds, [0.12, 0.62, 0.35]),
            at(bounds, [0.88, 0.86, 0.65]),
        ],
        SCORE_BOARD,
        look(SCORE_GLOW),
    );
    let mut figure = |x: [f32; 2], y: [f32; 2]| {
        add_box_as(
            m,
            budget,
            [
                at(bounds, [x[0], y[0], 0.64]),
                at(bounds, [x[1], y[1], 0.665]),
            ],
            SCORE_WHITE,
            look(FIGURE_GLOW),
        );
    };
    for y in [0.80f32, 0.74, 0.68] {
        figure([0.20, 0.60], [y, y + 0.03]);
    }
    for x in [0.66f32, 0.76] {
        for y in [0.80f32, 0.74, 0.68] {
            figure([x, x + 0.04], [y, y + 0.02]);
        }
    }
    if features.contains(&Feature::Pennants) {
        for x in [0.25f32, 0.5, 0.75] {
            let base = at(bounds, [x, 0.86, 0.5]);
            let top = at(bounds, [x, 0.98, 0.5]);
            add(
                m,
                budget,
                post(base, top[1] - base[1], 0.005 * width, PENNANT_MAST),
            );
        }
        for (x, colour) in [
            (0.25f32, PENNANT_RED),
            (0.5, PENNANT_GREEN),
            (0.75, PENNANT_GOLD),
        ] {
            let Ok(pennant_box) = Box3::try_new(
                at(bounds, [x, 0.93, 0.49]),
                at(bounds, [x + 0.12, 0.98, 0.51]),
            ) else {
                continue;
            };
            let mut child = Model::new();
            child.add(
                taper_box([0.0, 1.0, 0.0, 0.0], true).fit_box(pennant_box),
                colour,
                Look::Flat,
            );
            add(m, budget, child);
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
    for z in [[0.575f32, 0.62], [0.38, 0.425]] {
        part([0.245, 0.685, z[0]], [0.755, 0.855, z[1]], GANTRY_GREEN);
    }
    part([0.095, 0.62, 0.3], [0.905, 0.645, 0.7], GANTRY_BEAM);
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
    part([0.0, 0.36, 0.46], [1.0, 1.0, 0.62], GANTRY_BORDER);
    part([0.02, 0.39, 0.60], [0.98, 0.97, 0.70], AIRPORT_GREEN);
    part([0.02, 0.39, 0.36], [0.98, 0.97, 0.48], AIRPORT_GREEN);
    for [x0, x1] in [[0.13f32, 0.17], [0.83, 0.87]] {
        part([x0, 0.0, 0.10], [x1, 0.93, 0.38], GANTRY_POST);
    }
    let reach = 0.23 * h;
    for (x, outline) in [(0.30f32, &AEROPLANE[..]), (0.72, &UP_ARROW[..])] {
        let shares: Vec<_> = outline
            .iter()
            .map(|&[dx, dy]| [x + dx * reach / w, 0.68 + dy * reach / h])
            .collect();
        add(m, budget, slab(b, &shares, [0.68, 1.0], GANTRY_BORDER));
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
        let mut child = Model::new();
        child.add(
            taper_box([0.2, 0.2, 0.15, 0.15], true).fit_box(foot),
            GANTRY_FOOTING,
            Look::Flat,
        );
        add(m, budget, child);
    }
}

/// A closed flat-shaded solid whose `[x, y]` outline, in box shares, runs from `z[0]` to `z[1]`.
fn slab(bounds: Box3, outline: &[[f32; 2]], z: [f32; 2], colour: Colour) -> Model {
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[x, y]| {
            let p = at(bounds, [x, y, 0.0]);
            [p[0], p[1]]
        })
        .collect();
    let (z0, z1) = (
        at(bounds, [0.0, 0.0, z[0]])[2],
        at(bounds, [0.0, 0.0, z[1]])[2],
    );
    let mut child = Model::new();
    let Ok(profile) = Profile::poly(&points) else {
        return child;
    };
    if let Ok(solid) = Solid::extrude(&profile, Axis::Z, z0..z1, Caps::Both) {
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
    add(m, budget, post);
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
        at(bounds, [0.0, 0.66, 0.15]),
        at(bounds, [1.0, 0.90, 0.32]),
        FERRY_FACE,
    );
    add_box(
        m,
        budget,
        at(bounds, [0.10, 0.695, 0.30]),
        at(bounds, [0.90, 0.865, 0.45]),
        FERRY_BACK,
    );
    let hull = [[0.23, 0.715], [0.77, 0.715], [0.86, 0.768], [0.14, 0.768]];
    add(m, budget, slab(bounds, &hull, [0.0, 0.17], FERRY_BACK));
    add_box(
        m,
        budget,
        at(bounds, [0.58, 0.76, 0.02]),
        at(bounds, [0.80, 0.825, 0.17]),
        FERRY_CABIN,
    );
    let funnel = [[0.64, 0.815], [0.725, 0.815], [0.75, 0.868], [0.665, 0.868]];
    add(m, budget, slab(bounds, &funnel, [0.03, 0.17], FERRY_FUNNEL));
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
    add(m, budget, slab(bounds, &car, [0.02, 0.17], FERRY_CAR));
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
    add(m, budget, slab(bounds, &wave, [0.04, 0.17], FERRY_WAVE));
    for x in [[0.61f32, 0.68], [0.70, 0.77]] {
        add_box(
            m,
            budget,
            at(bounds, [x[0], 0.780, 0.0]),
            at(bounds, [x[1], 0.808, 0.03]),
            FERRY_BACK,
        );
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
/// `+z` toward `+y`, extruded along `x` over `x` fractions.
fn handset(
    bounds: Box3,
    centre: [f32; 2],
    half_length: f32,
    angle_deg: f32,
    x: [f32; 2],
    colour: Colour,
) -> Model {
    let c = at(bounds, [0.5, centre[0], centre[1]]);
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    let points: Vec<[f32; 2]> = HANDSET
        .iter()
        .map(|&[across, along]| {
            let dz = (along * cos - across * sin) * half_length;
            let dy = (along * sin + across * cos) * half_length;
            [c[1] + dy, c[2] + dz]
        })
        .collect();
    let (x0, x1) = (
        at(bounds, [x[0], 0.0, 0.0])[0],
        at(bounds, [x[1], 0.0, 0.0])[0],
    );
    let mut child = Model::new();
    let Ok(profile) = Profile::poly(&points) else {
        return child;
    };
    if let Ok(solid) = Solid::extrude(&profile, Axis::X, x0..x1, Caps::Both) {
        child.add(solid, colour, Look::Flat);
    }
    child
}

/// Builds the emergency call box into `m`: the round post on its foot, the blue board under its
/// peaked cap with a handset on both faces, then the housing on `front`.
fn call_box(bounds: Box3, budget: &mut Budget, m: &mut Model, front: Side) {
    let size = bounds.size();
    let east = front == Side::E;
    add_box(
        m,
        budget,
        at(bounds, [0.0, 0.0, 0.30]),
        at(bounds, [1.0, 0.07, 0.70]),
        SCORE_LEG,
    );
    let mut post_model = Model::new();
    post_model.add(
        rod(
            at(bounds, [0.5, 0.03, 0.5]),
            at(bounds, [0.5, 0.72, 0.5]),
            0.09 * size[2],
            6,
        ),
        SCORE_LEG,
        Look::Flat,
    );
    add(m, budget, post_model);
    add_box(
        m,
        budget,
        at(bounds, [0.18, 0.68, 0.08]),
        at(bounds, [0.82, 0.95, 0.92]),
        CALL_PALE,
    );
    for x in [[0.12f32, 0.24], [0.76, 0.88]] {
        add_box(
            m,
            budget,
            at(bounds, [x[0], 0.70, 0.16]),
            at(bounds, [x[1], 0.93, 0.84]),
            swatch::DARK_BLUE,
        );
    }
    if let Ok(cap) = Box3::try_new(at(bounds, [0.04, 0.94, 0.0]), at(bounds, [0.96, 1.0, 1.0])) {
        let mut child = Model::new();
        child.add(
            taper_box([0.0, 0.0, 0.3, 0.3], true).fit_box(cap),
            GANTRY_POST,
            Look::Flat,
        );
        add(m, budget, child);
    }
    let half_length = 0.36 * size[2];
    for x in [[0.10f32, 0.20], [0.80, 0.90]] {
        add(
            m,
            budget,
            handset(bounds, [0.815, 0.5], half_length, 45.0, x, CALL_PALE),
        );
    }
    // The housing, its rounded hood, dark recess and handset, on the front side only.
    let (hx, rx, kx) = if east {
        ([0.48f32, 0.94], [0.90, 0.98], [0.95f32, 1.0])
    } else {
        ([0.06, 0.52], [0.02, 0.10], [0.0, 0.05])
    };
    add_box(
        m,
        budget,
        at(bounds, [hx[0], 0.30, 0.18]),
        at(bounds, [hx[1], 0.53, 0.82]),
        CALL_PALE,
    );
    let arch: Vec<[f32; 2]> = [
        [0.52, 0.14],
        [0.56, 0.17],
        [0.595, 0.30],
        [0.61, 0.50],
        [0.595, 0.70],
        [0.56, 0.83],
        [0.52, 0.86],
    ]
    .iter()
    .map(|&[y, z]| {
        let p = at(bounds, [0.0, y, z]);
        [p[1], p[2]]
    })
    .collect();
    let hood = if east { [0.46, 1.0] } else { [0.0, 0.54] };
    if let Ok(profile) = Profile::poly(&arch) {
        let (x0, x1) = (
            at(bounds, [hood[0], 0.0, 0.0])[0],
            at(bounds, [hood[1], 0.0, 0.0])[0],
        );
        if let Ok(solid) = Solid::extrude(&profile, Axis::X, x0..x1, Caps::Both) {
            let mut child = Model::new();
            child.add(solid, GANTRY_POST, Look::Flat);
            add(m, budget, child);
        }
    }
    add_box(
        m,
        budget,
        at(bounds, [rx[0], 0.33, 0.27]),
        at(bounds, [rx[1], 0.50, 0.73]),
        CALL_RECESS,
    );
    add(
        m,
        budget,
        handset(bounds, [0.415, 0.46], 0.36 * size[2], 90.0, kx, CALL_PALE),
    );
    // Its level blue and pale faces are paint, not water.
    m.ground(GroundKind::Plain, |c| {
        [swatch::DARK_BLUE.0, CALL_PALE.0, GANTRY_POST.0].contains(&c)
    });
}

/// Builds the notice board into `m`.
fn notice(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, _] = bounds.size();
    for x in [0.2f32, 0.5, 0.8] {
        add(
            m,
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
        at(bounds, [0.1, 0.78, 0.42]),
        at(bounds, [0.9, 1.0, 0.58]),
        NOTICE_FRAME,
    );
    add_slab(
        bounds,
        budget,
        m,
        [0.13, 0.87],
        [0.81, 0.97],
        [0.57, 0.595],
        NOTICE_PANEL,
    );
    for y in [[0.86f32, 0.88], [0.91, 0.93]] {
        add_slab(
            bounds,
            budget,
            m,
            [0.20, 0.80],
            y,
            [0.590, 0.605],
            NOTICE_BAR,
        );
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
        at(bounds, [0.0, 0.0, 0.47]),
        at(bounds, [1.0, 0.75, 0.53]),
        YIELD_POST,
    );
    // The `(y, z)` corners of the triangle, its point down on the post.
    let corners = [[0.73, 0.5], [1.0, 0.0], [1.0, 1.0]].map(|[y, z]| {
        let point = at(bounds, [0.0, y, z]);
        [point[1], point[2]]
    });
    let [lo, hi] = [0.0, 1.0].map(|x| at(bounds, [x, 0.0, 0.0])[0]);
    if let Ok(profile) = Profile::poly(&corners)
        && let Ok(solid) = Solid::extrude(&profile, Axis::X, lo..hi, Caps::Both)
    {
        let mut child = Model::new();
        child.add(solid, YIELD_FACE, Look::Flat);
        add(m, budget, child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use stunt_core::world::OpenModelMesh;

    const SCOREBOARD_ROW: &str = r#"{ kind = "scoreboard", features = ["pennants"] }"#;
    const NOTICE_ROW: &str = r#"{ kind = "notice" }"#;
    const SCOREBOARD_PLAIN_ROW: &str = r#"{ kind = "scoreboard" }"#;
    const GANTRY_ROW: &str = r#"{ kind = "gantry" }"#;
    const FERRY_ROW: &str = r#"{ kind = "ferry" }"#;
    const YIELD_ROW: &str = r#"{ kind = "yield_sign" }"#;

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
            case("scoreboard-pennants", SCOREBOARD_ROW),
            case("notice", NOTICE_ROW),
            case("gantry", GANTRY_ROW),
            case("airport-sign", r#"{ kind = "airport_sign" }"#),
            case("ferry", FERRY_ROW),
            case("call-box", r#"{ kind = "call_box", front = "w" }"#),
            case("call-box", r#"{ kind = "call_box", front = "e" }"#),
            case("yield-sign", YIELD_ROW),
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
            ],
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
            let err = check_row(Signboard::NAME, row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Signboard::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn the_give_way_sign_points_down() {
        let size = [0.06, 4.0, 1.0];
        let mesh =
            build_row(Signboard::NAME, row(YIELD_ROW), &site(size, 300)).expect("sign builds");
        let corners = corners_with(&mesh, YIELD_FACE.into());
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
            let mesh = build_row(Signboard::NAME, row(text), &site(size, 3000))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            let corners = corners_with(&mesh, colour);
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
        let mesh =
            build_row(Signboard::NAME, row(GANTRY_ROW), &site(size, 240)).expect("gantry builds");
        let board = corners_with(&mesh, GANTRY_GREEN.into());
        assert!(!board.is_empty(), "board corners");
        let posts = corners_with(&mesh, GANTRY_FOOTING.into());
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
            row(r#"{ kind = "airport_sign" }"#),
            &site(size, 650),
        )
        .expect("airport sign builds");
        // The border's own corners lie on the box's sides; every other pale corner is a mark's.
        let pale = corners_with(&mesh, GANTRY_BORDER.into());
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
        let steel = corners_with(&mesh, GANTRY_POST.into());
        assert!(
            steel.iter().any(|p| p[2] < 0.0 && p[1] > 0.8 * size[1]),
            "posts and stiffeners stand behind the board"
        );
    }

    #[test]
    fn the_pennants_stand_above_the_board() {
        let size = [8.3, 18.3, 1.46];
        let with = build_row(Signboard::NAME, row(SCOREBOARD_ROW), &site(size, 3000))
            .expect("scoreboard with pennants builds");
        let red = corners_with(&with, [0xd0, 0x30, 0x30]);
        assert!(!red.is_empty(), "red pennant corners");
        assert!(
            red.iter().any(|p| p[1] > 0.86 * size[1]),
            "red pennant above 0.86 of the box height: {red:?}"
        );
        let without = build_row(
            Signboard::NAME,
            row(SCOREBOARD_PLAIN_ROW),
            &site(size, 3000),
        )
        .expect("plain scoreboard builds");
        assert!(
            corners_with(&without, [0xd0, 0x30, 0x30]).is_empty(),
            "a scoreboard without pennants has no pennant geometry"
        );
    }

    /// The ferry pictogram stands proud of the face on `-z` only, and its level blue faces are
    /// painted ground, not water.
    #[test]
    fn the_ferry_is_on_the_back_face_and_is_not_water() {
        let size = [0.46, 0.80, 0.04];
        let mesh = build_row(Signboard::NAME, row(FERRY_ROW), &site(size, 200)).expect("ferry");
        let cabin = corners_with(&mesh, FERRY_CABIN.into());
        assert!(!cabin.is_empty(), "cabin corners");
        assert!(cabin.iter().all(|p| p[2] < 0.0), "cabin on -z");
        let funnel = corners_with(&mesh, FERRY_FUNNEL.into());
        assert!(funnel.iter().all(|p| p[2] < 0.0), "funnel on -z");
        assert!(!funnel.is_empty(), "the funnel fits the row's budget");
        let car = corners_with(&mesh, FERRY_CAR.into());
        assert!(!car.is_empty(), "the car fits the row's budget");
        assert!(car.iter().all(|p| p[2] < 0.0), "car on -z");
        let footing = corners_with(&mesh, FERRY_FOOTING.into());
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
                row(&format!(r#"{{ kind = "call_box", front = "{front}" }}"#)),
                &site(size, 280),
            )
            .expect("call box builds")
        };
        let west = build("w");
        let east = build("e");
        // The housing is the pale work below the board; the board's pale rim sits above it.
        let housing = |mesh: &OpenModelMesh| -> Vec<[f32; 3]> {
            corners_with(mesh, CALL_PALE.into())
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
            let pale = corners_with(mesh, CALL_PALE.into())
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
        let err = check_row(Signboard::NAME, row(r#"{ kind = "ferry", front = "w" }"#))
            .expect_err("front on a ferry");
        assert!(err.to_string().contains(Signboard::NAME), "{err}");
    }

    /// `lit` makes the board and its figures, and nothing else, glow at night, and changes no
    /// colour or corner.
    #[test]
    fn a_lit_scoreboard_glows_only_on_its_board_and_figures() {
        let size = [8.3, 18.3, 1.46];
        let build = |text| build_row(Signboard::NAME, row(text), &site(size, 3000)).expect(text);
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
            [12, 9 * 12],
            "a board and nine figures, six sides each"
        );
    }
}
