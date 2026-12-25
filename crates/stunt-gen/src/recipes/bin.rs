//! The bin recipe (#2576): a tan trash can, a red drum, a grey street bin and a green wheeled skip.
//!
//! The can has a domed lid, a swing flap and a crate sign; the drum a dark foot, two ribs and a gear
//! plate on both `z` sides; the street bin a sloped hood (#2362, #3062).

use serde::Deserialize;

use crate::parts::bands;
use crate::parts::mark::rect;
use crate::parts::symbol::{Symbol, symbols};
use crate::prelude::*;
use crate::recipes::building::MASSES_FLOOR;
use crate::solid::{Round, SideShading, taper_box};

/// The bin recipe.
#[derive(Clone, Copy, Debug)]
pub struct Bin;

/// Which bin a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A small octagonal tan bin with a domed lid, a swing flap and a crate sign.
    TrashCan,
    /// A red drum on a dark foot, with two ribs and a gear plate on both `z` sides.
    Drum,
    /// A grey street bin with a sloped hood and a dark opening facing `+z`.
    HoodedBin,
    /// A wheeled skip with a sloped two-leaf lid.
    Dumpster,
}

/// What a bin row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which bin it is.
    pub kind: Kind,
    /// The side a trash can's sign faces; `+z` when absent.
    #[serde(default)]
    pub front: Option<Side>,
}

impl Recipe for Bin {
    const NAME: &'static str = "bin";
    const FIT: FitMode = FitMode::Exact;
    const FLOOR: u32 = MASSES_FLOOR;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        match p.kind {
            Kind::TrashCan => trash_can(p.front.unwrap_or(Side::N), site, m),
            Kind::Drum => drum(site, m),
            Kind::HoodedBin => hooded_bin(site, m),
            Kind::Dumpster => dumpster(site, m),
        }
    }

    fn check(_: &Params) -> Result<(), RecipeError> {
        Ok(())
    }
}

/// A level `sides`-gon whose flat sides at share 1 stand the half extents `half` (`[x, z]`)
/// from the axis, a flat side facing `+z`.
fn round(sides: usize, half: [f32; 2]) -> Round {
    let reach = 1.0 / (std::f32::consts::PI / sides as f32).cos();
    Round {
        axis: Axis::Y,
        centre: [0.0; 3],
        radii: half.map(|h| reach * h),
        sides,
        turn: 0.5,
    }
}

/// One loft of a round body: its `(y share, radius share)` rings in a box `height` tall of half
/// extents `half`.
fn turned(
    sides: usize,
    half: [f32; 2],
    height: f32,
    profile: &[(f32, f32)],
    caps: Caps,
    shading: SideShading,
) -> Option<Solid> {
    let stations: Vec<_> = profile.iter().map(|&(y, r)| [y * height, r]).collect();
    Solid::revolve(round(sides, half), &stations, caps, shading).ok()
}

/// `patches` on `base` painted on the face `frame` lies on, as [`bands::paint`] would fill it.
fn paint_on(
    m: &mut Model,
    budget: &mut Budget,
    frame: &FaceFrame,
    base: Colour,
    patches: &[bands::Patch],
) {
    for ([s0, t0, s1, t1], ink, _) in bands::runs(base, patches) {
        if let Some(ink) = ink {
            m.try_decal(budget, frame, REACH, &rect([s0, s1], [t0, t1]), ink);
        }
    }
}

/// How far a mark's frame may stand from the face it paints, metres.
const REACH: f32 = 1e-3;

/// A model of the one solid `solid`, or an empty one.
fn single(solid: Option<Solid>, colour: Colour, look: Look) -> Model {
    let mut model = Model::new();
    if let Some(solid) = solid {
        model.add(solid, colour, look);
    }
    model
}

/// Fills `m`'s box with a ten-triangle tapered box when nothing else fitted the budget.
fn fallback(bounds: Box3, budget: &mut Budget, colour: Colour, m: &mut Model) {
    if m.bounds().is_none() {
        let solid = taper_box([0.0; 4], false).fit_box(bounds);
        m.try_add(budget, single(Some(solid), colour, Look::Flat));
    }
}

/// A red drum on a dark foot: two ribs, a sunk grey lid with two bungs and a gear plate on both `z`
/// sides.
fn drum(site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else {
        return;
    };
    let mut budget = site.budget();
    let [width, height, length] = bounds.size();
    let half = [width / 2.0, length / 2.0];
    let foot = turned(
        12,
        half,
        height,
        &[(0.0, 1.0), (0.03, 1.0), (0.045, 0.90), (0.285, 0.90)],
        Caps::Start,
        SideShading::Faceted,
    );
    m.try_add(&mut budget, single(foot, swatch::NAVY_GREY, Look::Flat));
    let body = turned(
        12,
        half,
        height,
        &[
            (0.285, 0.90),
            (0.31, 1.0),
            (0.335, 0.90),
            (0.665, 0.90),
            (0.69, 1.0),
            (0.715, 0.90),
            (0.955, 0.90),
        ],
        Caps::Neither,
        SideShading::Faceted,
    );
    m.try_add(&mut budget, single(body, swatch::RED, Look::Flat));
    let lid = turned(
        12,
        half,
        height,
        &[
            (0.955, 0.90),
            (0.97, 1.0),
            (1.0, 1.0),
            (1.0, 0.90),
            (0.96, 0.90),
        ],
        Caps::End,
        SideShading::Faceted,
    );
    m.try_add(&mut budget, single(lid, swatch::GREY, Look::Flat));
    // Two bungs off the lid's centre, at `(x, z)` shares of the half extents.
    for ([x, z], r) in [([0.40, 0.20], 0.14), ([-0.35, -0.35], 0.08)] {
        let rings: Vec<Vec<[f32; 3]>> = [0.96, 0.99]
            .into_iter()
            .map(|y| {
                round(8, half)
                    .ring(y * height, r)
                    .into_iter()
                    .map(|p| [p[0] + x * half[0], p[1], p[2] + z * half[1]])
                    .collect()
            })
            .collect();
        let bung = Solid::loft(&rings, Caps::End, SideShading::Faceted).ok();
        m.try_add(&mut budget, single(bung, swatch::NAVY_GREY, Look::Flat));
    }
    for (face, z, proud) in [
        (BoxFace::N, [0.88, 0.995], 0.995),
        (BoxFace::S, [0.005, 0.12], 0.005),
    ] {
        let Ok(plate) = Box3::try_new(
            bounds.point_at([0.26, 0.38, z[0]]),
            bounds.point_at([0.74, 0.62, z[1]]),
        ) else {
            continue;
        };
        let mut child = single(Some(Solid::box_(plate)), swatch::SAND, Look::Flat);
        let mut frame = plate.face_frame(face);
        frame.o[2] = bounds.point_at([0.0, 0.0, proud])[2];
        let gear = symbols(
            Symbol::Gear,
            1,
            swatch::DARK_RED,
            [0.0, 0.0, 1.0, 1.0],
            frame.size(),
        );
        paint_on(
            &mut child,
            &mut Budget(u32::MAX),
            &frame,
            swatch::SAND,
            &gear,
        );
        m.try_add(&mut budget, child);
    }
    // Below the body's triangles, a recognisable box still fills the site at the floor.
    fallback(bounds, &mut budget, swatch::RED, m);
}

/// The trash can's tan body.
const CAN_BODY: Colour = Colour::hex(0xd8_bc7c);
/// The trash can's domed olive lid.
const CAN_DOME: Colour = Colour::hex(0x7c_7048);
/// The trash can's rim and foot band.
const CAN_RIM: Colour = Colour::hex(0x5c_5434);
/// The trash can's sign board.
const CAN_SIGN: Colour = Colour::hex(0xb8_9c68);
/// The mark on the trash can's sign.
const CAN_INK: Colour = Colour::hex(0x4c_4030);

/// The body's `(y share, radius share)` at its foot and shoulder.
const CAN_WALL: [(f32, f32); 2] = [(0.0, 0.86), (0.70, 0.97)];
/// The dome's `(y share, radius share)` at its foot and first ring, which carry the flap.
const CAN_FLAP: [(f32, f32); 2] = [(0.75, 0.96), (0.90, 0.80)];

/// An octagonal tan bin with a domed lid, its swing flap, push bar and crate sign facing `front`.
fn trash_can(front: Side, site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else {
        return;
    };
    let mut budget = site.budget();
    let [width, height, length] = bounds.size();
    // Drawn facing `+z` in a box with `x` and `z` swapped for a side front, then turned.
    let (width, length, turn) = match front {
        Side::N => (width, length, 0.0),
        Side::E => (length, width, 90.0),
        Side::S => (width, length, 180.0),
        Side::W => (length, width, 270.0),
    };
    let half = [width / 2.0, length / 2.0];
    let mut can = Model::new();
    let body = turned(
        8,
        half,
        height,
        &CAN_WALL,
        Caps::Start,
        SideShading::Faceted,
    );
    let walled = can.try_add(&mut budget, single(body, CAN_BODY, Look::Flat));
    let dome = turned(
        8,
        half,
        height,
        &[CAN_FLAP[0], CAN_FLAP[1], (0.97, 0.50), (1.0, 0.0)],
        Caps::Neither,
        SideShading::Smooth,
    );
    let domed = can.try_add(&mut budget, single(dome, CAN_DOME, Look::Gouraud));
    let rim = turned(
        8,
        half,
        height,
        &[(0.69, 1.0), (0.75, 1.0)],
        Caps::End,
        SideShading::Faceted,
    );
    can.try_add(&mut budget, single(rim, CAN_RIM, Look::Flat));
    if domed {
        swing_flap(half, height, &mut budget, &mut can);
    }
    if walled {
        crate_sign(half, height, &mut budget, &mut can);
    }
    let bar = Box3::try_new(
        [-0.24 * half[0], 0.765 * height, 0.92 * half[1]],
        [0.24 * half[0], 0.785 * height, half[1]],
    );
    can.try_add(
        &mut budget,
        single(bar.ok().map(Solid::box_), swatch::CHROME, Look::Flat),
    );
    let foot = turned(
        8,
        half,
        height,
        &[(0.0, 0.90), (0.05, 0.90)],
        Caps::End,
        SideShading::Faceted,
    );
    can.try_add(&mut budget, single(foot, CAN_RIM, Look::Flat));
    let Ok(own) = Box3::from_size([width, height, length]) else {
        return;
    };
    fallback(own, &mut budget, CAN_BODY, &mut can);
    m.push(can.yaw_deg(turn));
}

/// The dark flap painted on the dome's `+z` facet.
fn swing_flap(half: [f32; 2], height: f32, budget: &mut Budget, can: &mut Model) {
    let [(y0, r0), (y1, r1)] = CAN_FLAP;
    // The facet's half width per unit radius, inset 12% each side.
    let reach = (std::f32::consts::PI / 8.0).tan() * half[0] * 0.76;
    // The flap's foot and top, as half width, height and depth.
    let edge = |t: f32| {
        let r = r0 + t * (r1 - r0);
        [reach * r, (y0 + t * (y1 - y0)) * height, r * half[1]]
    };
    let ([w0, low, near], [w1, high, far]) = (edge(0.15), edge(0.85));
    let frame = FaceFrame {
        o: [-w0, low, near],
        u: [2.0 * w0, 0.0, 0.0],
        v: [0.0, high - low, far - near],
    };
    let inset = 0.5 - 0.5 * w1 / w0;
    let ring = [[0.0, 0.0], [1.0, 0.0], [1.0 - inset, 1.0], [inset, 1.0]];
    can.try_decal(budget, &frame, REACH, &ring, swatch::BLACK);
}

/// The crate sign painted on the body's `+z` side, following its taper.
fn crate_sign(half: [f32; 2], height: f32, budget: &mut Budget, can: &mut Model) {
    let [(y0, r0), (y1, r1)] = CAN_WALL;
    let z = |y: f32| (r0 + (y - y0) / (y1 - y0) * (r1 - r0)) * half[1];
    let (lo, hi) = (0.38, 0.605);
    let frame = FaceFrame {
        o: [-0.32 * half[0], lo * height, z(lo)],
        u: [0.64 * half[0], 0.0, 0.0],
        v: [0.0, (hi - lo) * height, z(hi) - z(lo)],
    };
    let mark = symbols(
        Symbol::Crate,
        1,
        CAN_INK,
        [0.0, 0.0, 1.0, 1.0],
        frame.size(),
    );
    paint_on(can, budget, &frame, CAN_SIGN, &mark);
}

/// A grey street bin: a square body on a dark plinth under a collar and a sloped hood with a
/// dark opening on its `+z` slope.
fn hooded_bin(site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else {
        return;
    };
    let mut budget = site.budget();
    let size = bounds.size();
    let at = |x: f32, y: f32, z: f32| [x * size[0], y * size[1], z * size[2]];
    let block = |lo: [f32; 3], hi: [f32; 3], colour: Colour| {
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new(at(lo[0], lo[1], lo[2]), at(hi[0], hi[1], hi[2])) {
            model.add(Solid::box_(b), colour, Look::Flat);
        }
        model
    };
    // A slice of the hood from `x[0]` to `x[1]`, its side outline given as `[y, z]` shares.
    let slice = |x: [f32; 2], outline: &[[f32; 2]], colour: Colour| {
        let mut model = Model::new();
        let points: Vec<[f32; 2]> = outline
            .iter()
            .map(|&[y, z]| [y * size[1], z * size[2]])
            .collect();
        if let Ok(profile) = Profile::poly(&points)
            && let Ok(solid) = Solid::extrude(
                &profile,
                Axis::X,
                x[0] * size[0]..x[1] * size[0],
                Caps::Both,
            )
        {
            model.add(solid, colour, Look::Flat);
        }
        model
    };

    let walled = m.try_add(
        &mut budget,
        block([-0.46, 0.05, -0.46], [0.46, 0.66, 0.46], swatch::GREY),
    );
    m.try_add(
        &mut budget,
        block([-0.5, 0.0, -0.5], [0.5, 0.05, 0.5], swatch::NAVY_GREY),
    );
    // The cheeks stand proud of the middle's sloped front, which holds the dark opening.
    let outline = |lip: f32| {
        [
            [0.70, -0.48],
            [0.90, -0.48],
            [1.00, -0.22],
            [0.96, 0.08],
            [0.90, 0.30 + lip],
            [0.70, 0.48 + lip],
        ]
    };
    let mut hood = slice([-0.48, -0.36], &outline(0.02), swatch::CHROME);
    hood.push(slice([-0.36, 0.36], &outline(0.0), swatch::CHROME));
    hood.push(slice([0.36, 0.48], &outline(0.02), swatch::CHROME));
    if m.try_add(&mut budget, hood) {
        // The opening, painted up the middle's slope from `y` 0.73 to 0.87.
        let slope = |y: f32| 0.48 - (y - 0.70) * 0.9;
        let frame = FaceFrame {
            o: at(-0.36, 0.73, slope(0.73)),
            u: [0.72 * size[0], 0.0, 0.0],
            v: at(0.0, 0.87 - 0.73, slope(0.87) - slope(0.73)),
        };
        let whole = rect([0.0, 1.0], [0.0, 1.0]);
        m.try_decal(&mut budget, &frame, REACH, &whole, swatch::BLACK);
    }
    m.try_add(
        &mut budget,
        block([-0.5, 0.66, -0.5], [0.5, 0.70, 0.5], swatch::NAVY_GREY),
    );
    // The green panel, painted on the body's front.
    if walled {
        let frame = FaceFrame {
            o: at(-0.24, 0.30, 0.46),
            u: [0.48 * size[0], 0.0, 0.0],
            v: [0.0, 0.22 * size[1], 0.0],
        };
        let whole = rect([0.0, 1.0], [0.0, 1.0]);
        m.try_decal(&mut budget, &frame, REACH, &whole, swatch::GREEN);
    }
    let mut handles = block([-0.5, 0.54, -0.18], [-0.46, 0.58, 0.18], swatch::NAVY_GREY);
    handles.push(block(
        [0.46, 0.54, -0.18],
        [0.5, 0.58, 0.18],
        swatch::NAVY_GREY,
    ));
    m.try_add(&mut budget, handles);
    // Below one box's triangles, the drum's ten-triangle fallback still fills the box.
    if m.bounds().is_none() {
        m.try_add_solid(
            &mut budget,
            taper_box([0.0; 4], false).fit_box(bounds),
            swatch::GREY,
            Look::Flat,
        );
    }
}

/// A green wheeled skip: a tapered body on castors under a rim band and a sloped two-leaf lid,
/// higher at the back (`-z`), with front ribs, side lifting pockets and a rear push bar.
fn dumpster(site: &Site, m: &mut Model) {
    let Ok(b) = site.box3() else {
        return;
    };
    let mut budget = site.budget();
    let height = b.height();
    let at = |s: [f32; 3]| b.point_at(s);
    let body_col = swatch::GREEN.darker(0.28);
    let dark_col = swatch::GREEN.darker(0.48);
    let rim_col = swatch::GREEN.darker(0.12);
    // A chamfered rectangle ring at height share `y`, corners cut by share `c`.
    let ring = |y: f32, x0: f32, x1: f32, z0: f32, z1: f32, c: f32| {
        [
            [x0 + c, y, z0],
            [x1 - c, y, z0],
            [x1, y, z0 + c],
            [x1, y, z1 - c],
            [x1 - c, y, z1],
            [x0 + c, y, z1],
            [x0, y, z1 - c],
            [x0, y, z0 + c],
        ]
        .map(at)
        .to_vec()
    };
    // A chamfered-rectangle loft through `rings` of `[y, x0, x1, z0, z1]`.
    let loft = |rings: &[[f32; 5]], c: f32| {
        let rings: Vec<_> = rings
            .iter()
            .map(|&[y, x0, x1, z0, z1]| ring(y, x0, x1, z0, z1, c))
            .collect();
        Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
    };
    // An extrusion along `x` between shares `x0` and `x1` of a `[y, z]` share outline.
    let extrude_x = |x0: f32, x1: f32, outline: &[[f32; 2]]| {
        let points: Vec<[f32; 2]> = outline
            .iter()
            .map(|&[y, z]| {
                let p = at([0.0, y, z]);
                [p[1], p[2]]
            })
            .collect();
        let profile = Profile::poly(&points).ok()?;
        Solid::extrude(
            &profile,
            Axis::X,
            at([x0, 0.0, 0.0])[0]..at([x1, 0.0, 0.0])[0],
            Caps::Both,
        )
        .ok()
    };
    // A smooth tube along `x` at `[y, z]` shares, radius `r` metres.
    let tube_x = |x0: f32, x1: f32, y: f32, z: f32, r: f32, sides: usize| {
        let c = at([0.0, y, z]);
        let rings: Vec<Vec<[f32; 3]>> = [x0, x1]
            .iter()
            .map(|&x| {
                (0..sides)
                    .map(|k| {
                        let t = std::f32::consts::TAU * k as f32 / sides as f32;
                        let (s, co) = t.sin_cos();
                        [at([x, 0.0, 0.0])[0], c[1] + r * s, c[2] + r * co]
                    })
                    .collect()
            })
            .collect();
        Solid::loft(&rings, Caps::Both, SideShading::Smooth).ok()
    };
    let box_at = |lo: [f32; 3], hi: [f32; 3]| Box3::try_new(at(lo), at(hi)).ok().map(Solid::box_);

    // The tapered body first, so even a small budget fills the box once the rim and one
    // castor are in: bottom inset, a mid facet break, then the top under the rim.
    if let Some(body) = loft(
        &[
            [0.14, 0.14, 0.86, 0.16, 0.84],
            [0.47, 0.09, 0.91, 0.11, 0.89],
            [0.80, 0.04, 0.96, 0.06, 0.94],
        ],
        0.07,
    ) {
        m.try_add_solid(&mut budget, body, body_col, Look::Flat);
    }
    // The rim band round the top, reaching every side of the box.
    if let Some(rim) = loft(
        &[[0.76, 0.0, 1.0, 0.0, 1.0], [0.86, 0.0, 1.0, 0.0, 1.0]],
        0.06,
    ) {
        m.try_add_solid(&mut budget, rim, rim_col, Look::Flat);
    }
    // The sloped lid leaves, higher at the back, with a dark gap between them.
    let back_leaf = [[0.84, 0.02], [1.0, 0.02], [0.945, 0.48], [0.84, 0.48]];
    if let Some(leaf) = extrude_x(0.04, 0.96, &back_leaf) {
        m.try_add_solid(&mut budget, leaf, body_col, Look::Flat);
    }
    let front_leaf = [[0.84, 0.98], [0.885, 0.98], [0.940, 0.52], [0.84, 0.52]];
    if let Some(leaf) = extrude_x(0.04, 0.96, &front_leaf) {
        m.try_add_solid(&mut budget, leaf, body_col, Look::Flat);
    }
    if let Some(gap) = box_at([0.045, 0.84, 0.475], [0.955, 0.925, 0.525]) {
        m.try_add_solid(&mut budget, gap, swatch::BLACK, Look::Flat);
    }
    // Four castors: a black wheel under a dark fork block that overlaps the body's foot.
    let wheel_r = 0.075 * height;
    for cx in [0.15, 0.85] {
        for cz in [0.16, 0.84] {
            let c = at([cx, 0.075, cz]);
            let sides = 8;
            let rings: Vec<Vec<[f32; 3]>> = [cx - 0.045, cx + 0.045]
                .iter()
                .map(|&x| {
                    (0..sides)
                        .map(|k| {
                            let t = std::f32::consts::TAU * k as f32 / sides as f32;
                            let (s, co) = t.sin_cos();
                            [
                                at([x, 0.0, 0.0])[0],
                                c[1] + wheel_r * s,
                                c[2] + wheel_r * co,
                            ]
                        })
                        .collect()
                })
                .collect();
            if let Ok(wheel) = Solid::loft(&rings, Caps::Both, SideShading::Smooth) {
                m.try_add_solid(&mut budget, wheel, swatch::TYRE, Look::Gouraud);
            }
            if let Some(fork) = box_at(
                [cx - 0.062, 0.09, cz - 0.065],
                [cx + 0.062, 0.19, cz + 0.065],
            ) {
                m.try_add_solid(&mut budget, fork, swatch::NAVY_GREY, Look::Flat);
            }
        }
    }
    // Two vertical ribs on the front, following the body's taper and standing proud of it.
    let rib = [[0.22, 0.845], [0.74, 0.915], [0.74, 0.960], [0.22, 0.890]];
    for x in [0.26, 0.65] {
        if let Some(rib) = extrude_x(x, x + 0.09, &rib) {
            m.try_add_solid(&mut budget, rib, dark_col, Look::Flat);
        }
    }
    // Lifting pockets on both sides: a dark slot over a protruding lip bar.
    for side in [0.0f32, 1.0] {
        let (inner, outer, lip): (f32, f32, f32) = if side < 0.5 {
            (0.13, 0.085, 0.075)
        } else {
            (0.87, 0.915, 0.925)
        };
        let (lo, hi) = (inner.min(outer), inner.max(outer));
        if let Some(slot) = box_at([lo, 0.435, 0.28], [hi, 0.495, 0.72]) {
            m.try_add_solid(&mut budget, slot, swatch::BLACK, Look::Flat);
        }
        let (lo, hi) = (inner.min(lip), inner.max(lip));
        if let Some(lip) = box_at([lo, 0.37, 0.24], [hi, 0.435, 0.76]) {
            m.try_add_solid(&mut budget, lip, dark_col, Look::Flat);
        }
    }
    // The push bar across the back, on arms running into the body's back face.
    if let Some(bar) = tube_x(0.16, 0.84, 0.70, 0.055, 0.017, 10) {
        m.try_add_solid(&mut budget, bar, dark_col, Look::Gouraud);
    }
    for x in [0.17, 0.80] {
        if let Some(arm) = box_at([x, 0.665, 0.04], [x + 0.035, 0.735, 0.14]) {
            m.try_add_solid(&mut budget, arm, dark_col, Look::Flat);
        }
    }
    fallback(b, &mut budget, body_col, m);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, corners_in, recipe_case, row_mesh};
    use stunt_core::world::OpenModelMesh;

    #[test]
    fn bin_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("trash-can", r#"{ kind = "trash_can", front = "n" }"#),
            recipe_case("trash-can-default-front", r#"{ kind = "trash_can" }"#),
        ];
        check_recipe::<Bin>(
            &cases,
            &[(50, 0), (20, 1), (2500, 1)],
            CheckOpts {
                fit: Bin::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn drum_fills_its_box_within_its_budget() {
        let cases = [recipe_case("drum", r#"{ kind = "drum" }"#)];
        check_recipe::<Bin>(
            &cases,
            &[(210, 0), (2500, 1)],
            CheckOpts {
                fit: Bin::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    fn drum_mesh(size: [f32; 3]) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget: 2500,
        };
        let mut m = Model::new();
        Bin::build(
            &Params {
                kind: Kind::Drum,
                front: None,
            },
            &site,
            &mut m,
        );
        m.finish_with(size, Bin::FIT)
    }

    #[test]
    fn the_drum_stands_on_a_dark_foot() {
        let size = [2.0, 2.0, 2.0];
        let mesh = drum_mesh(size);
        let foot = corners_in(&mesh, swatch::NAVY_GREY);
        let low = foot
            .iter()
            .filter(|p| p[1] <= 0.285 * size[1] + 1e-4)
            .count();
        let bungs = foot
            .iter()
            .filter(|p| p[1] >= 0.96 * size[1] - 1e-4)
            .count();
        assert!(low > 0, "the foot is painted");
        assert!(bungs > 0, "the lid has bungs");
        assert_eq!(low + bungs, foot.len(), "nothing dark between foot and lid");
        assert!(
            corners_in(&mesh, swatch::RED)
                .iter()
                .all(|p| p[1] >= 0.285 * size[1] - 1e-4)
        );
    }

    #[test]
    fn hooded_bin_fills_its_box_within_its_budget() {
        let cases = [recipe_case("hooded-bin", r#"{ kind = "hooded_bin" }"#)];
        check_recipe::<Bin>(
            &cases,
            &[(33, 0)],
            CheckOpts {
                fit: Bin::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_hooded_bin_opens_on_plus_z_under_a_sloped_hood() {
        let size = [0.32, 0.56, 0.32];
        let site = Site {
            size,
            seed: 0,
            budget: budget(33, 0),
        };
        let mut m = Model::new();
        Bin::build(
            &Params {
                kind: Kind::HoodedBin,
                front: None,
            },
            &site,
            &mut m,
        );
        let mesh = m.finish_with(size, Bin::FIT);
        let opening = corners_in(&mesh, swatch::BLACK);
        assert!(!opening.is_empty());
        assert!(opening.iter().all(|p| p[2] > 0.0 && p[1] > 0.7 * size[1]));
        let hood = corners_in(&mesh, swatch::CHROME);
        let front_top = hood
            .iter()
            .filter(|p| p[2] > 0.37 * size[2])
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        assert!(front_top < 0.92 * size[1], "the hood slopes down to +z");
    }

    fn mesh(kind: Kind, front: Option<Side>, size: [f32; 3]) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget: 2000,
        };
        let mut m = Model::new();
        Bin::build(&Params { kind, front }, &site, &mut m);
        m.finish_with(size, FitMode::Exact)
    }

    #[test]
    fn the_drum_has_two_ribs() {
        let size = [2.0, 2.0, 2.0];
        let red = corners_in(&mesh(Kind::Drum, None, size), swatch::RED);
        for rib in [0.31, 0.69] {
            assert!(
                red.iter()
                    .any(|p| (p[1] / size[1] - rib).abs() < 1e-4 && (p[0].abs() > 0.99)),
                "a rib reaches the side at {rib}"
            );
        }
    }

    #[test]
    fn the_drum_shows_its_gear_front_and_back() {
        let sand = corners_in(&mesh(Kind::Drum, None, [2.0, 2.0, 2.0]), swatch::SAND);
        assert!(sand.iter().any(|p| p[2] > 0.98), "{sand:?}");
        assert!(sand.iter().any(|p| p[2] < -0.98), "{sand:?}");
    }

    #[test]
    fn the_trash_can_flap_faces_its_front() {
        let size = [2.0, 2.0, 2.0];
        for (front, axis, sign) in [
            (Side::N, 2, 1.0),
            (Side::E, 0, 1.0),
            (Side::S, 2, -1.0),
            (Side::W, 0, -1.0),
        ] {
            let flap = corners_in(&mesh(Kind::TrashCan, Some(front), size), swatch::BLACK);
            assert!(!flap.is_empty());
            assert!(
                flap.iter()
                    .all(|p| sign * p[axis] > 0.5 && p[1] > 0.7 * size[1]),
                "{front:?}: {flap:?}"
            );
        }
    }

    #[test]
    fn dumpster_fills_its_box_within_its_budget() {
        let cases = [recipe_case("dumpster", r#"{ kind = "dumpster" }"#)];
        check_recipe::<Bin>(
            &cases,
            &[(42, 0)],
            CheckOpts {
                fit: Bin::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_dumpster_drops_nothing_at_its_budget() {
        let row = r#"{ kind = "dumpster" }"#;
        let size = [0.84, 0.66, 0.66];
        let at_budget = row_mesh::<Bin>(row, size, 0, 420);
        let at_full = row_mesh::<Bin>(row, size, 0, 100_000);
        assert_eq!(
            at_budget.triangles.len(),
            at_full.triangles.len(),
            "nothing may be dropped at the row's budget of 420"
        );
        assert!(at_budget.triangles.len() <= 420);
    }

    #[test]
    fn the_dumpster_lid_rises_to_the_back_over_castors_and_front_ribs() {
        let size = [0.84, 0.66, 0.66];
        let mesh = row_mesh::<Bin>(r#"{ kind = "dumpster" }"#, size, 0, 420);
        let body = corners_in(&mesh, swatch::GREEN.darker(0.28));
        let back_top = body
            .iter()
            .filter(|p| p[2] < -0.25)
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        let front_top = body
            .iter()
            .filter(|p| p[2] > 0.25)
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        assert!(
            back_top > 0.64,
            "the lid reaches the top at the back: {back_top}"
        );
        assert!(
            front_top < 0.60,
            "the lid slopes down to the front: {front_top}"
        );
        let tyres = corners_in(&mesh, swatch::TYRE);
        assert!(
            tyres.iter().any(|p| p[1] < 0.01),
            "a castor touches the floor"
        );
        let dark = corners_in(&mesh, swatch::GREEN.darker(0.48));
        assert!(
            dark.iter()
                .any(|p| p[2] > 0.27 && p[1] > 0.15 && p[1] < 0.5),
            "a front rib stands on +z"
        );
        assert!(
            dark.iter()
                .any(|p| p[2] < -0.27 && p[1] > 0.4 && p[1] < 0.5),
            "the push bar stands at the back"
        );
    }

    #[test]
    fn the_trash_can_lid_is_domed() {
        let size = [2.0, 2.0, 2.0];
        let dome = corners_in(&mesh(Kind::TrashCan, None, size), CAN_DOME);
        let width = |y: f32| {
            dome.iter()
                .filter(|p| (p[1] - y * size[1]).abs() < 1e-4)
                .map(|p| p[0].abs())
                .fold(0.0f32, f32::max)
        };
        assert!(width(0.75) > width(0.90) && width(0.90) > width(0.97));
    }

    /// Each painted mark a row shows is there at its own budget.
    #[test]
    fn the_rows_lose_no_mark_to_their_budgets() {
        for (row, size, budget) in [
            (r#"{ kind = "drum" }"#, [0.24, 0.48, 0.24], 2000),
            (r#"{ kind = "hooded_bin" }"#, [0.32, 0.56, 0.32], 330),
            (
                r#"{ kind = "trash_can", front = "n" }"#,
                [0.28, 0.4, 0.28],
                500,
            ),
        ] {
            let drawn = |budget| row_mesh::<Bin>(row, size, 0, budget).triangles.len();
            assert_eq!(
                drawn(budget),
                drawn(100_000),
                "{row} in {size:?} at {budget}"
            );
        }
    }
}
