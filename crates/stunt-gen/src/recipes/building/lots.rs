//! Authored lot designs (#2819): a pharmacy with a tall sign, a gas station's forecourt and
//! store, and a works yard of three sheds.
//!
//! Each piece is a [`Trim`] drawn in its mass's box, in shares of that box: `u` along the front,
//! `v` back from it and `t` up. The coarse form (`fine` false) is the same layout with fewer
//! small pieces.

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::{Patch, paint};
use crate::parts::front::awning;
use crate::parts::roof::{Roof, roof};
use crate::parts::symbol::{Symbol, symbols};
use crate::parts::wall::{Plan, facing as face_toward, footprint, walls};
use crate::solid::facing;
use crate::space::{Box3, FaceFrame, Side};
use stunt_core::contracts::WindowMode;

use super::trim::{Placed, Trim};
use super::{BuildingParams, Frame, Mass};

/// One piece of a lot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A long flat-roofed shop with its paved step and a tall sign over the door.
    Pharmacy,
    /// Three pumps on an island under a shallow awning, and a pole sign.
    Forecourt,
    /// A convenience store facing the forecourt.
    Store,
    /// An asphalt yard with its lane lines.
    Yard,
    /// The two-storey twin-gabled works shed.
    MainShed,
    /// The two-storey gabled shed.
    NorthShed,
    /// The one-storey gabled shed.
    EastShed,
}

/// Window glass on an upright wall.
const PANE: Colour = Colour::hex(0xa8_c4_d4);

/// A pharmacy: one long shop whose short end is the shopfront.
pub(super) fn pharmacy(f: Frame) -> BuildingParams {
    lot(
        f,
        swatch::WALL,
        swatch::GREY,
        vec![piece(f, Piece::Pharmacy, [0.0, 0.0, 1.0, 1.0], 1.0)],
    )
}

/// A gas station: pumps under an awning on the front side, then open ground, then the store.
pub(super) fn gas_station(f: Frame) -> BuildingParams {
    lot(
        f,
        swatch::WHITE,
        swatch::RED,
        vec![
            piece(f, Piece::Forecourt, [0.0, 0.0, 1.0, 0.55], 1.0),
            piece(f, Piece::Store, [0.0, 0.55, 1.0, 1.0], 0.75),
        ],
    )
}

/// A works yard: a large shed in one quarter, two smaller sheds behind it, asphalt between.
pub(super) fn works_yard(f: Frame) -> BuildingParams {
    lot(
        f,
        swatch::WALL,
        swatch::GREY,
        vec![
            piece(f, Piece::Yard, [0.0, 0.0, 1.0, 1.0], 0.05),
            piece(f, Piece::MainShed, [0.5, 0.0, 1.0, 0.5], 1.0),
            piece(f, Piece::NorthShed, [0.5, 0.75, 1.0, 1.0], 0.95),
            piece(f, Piece::EastShed, [0.0, 0.5, 0.25, 1.0], 0.65),
        ],
    )
}

fn lot(f: Frame, wall: Colour, roof: Colour, masses: Vec<Mass>) -> BuildingParams {
    BuildingParams::authored(wall, f.front, masses).with_roof_colour(roof)
}

fn piece(f: Frame, piece: Piece, uv: [f32; 4], h: f32) -> Mass {
    Mass {
        rect: f.rect(uv),
        h,
        trim: Some(Trim::Lot(piece)),
        ..Mass::default()
    }
}

/// The model of `piece` at `p`.
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::Pharmacy => pharmacy_shop(&mut out, p, fine),
        Piece::Forecourt => forecourt(&mut out, p, fine),
        Piece::Store => store(&mut out, p, fine),
        Piece::Yard => yard(&mut out, p, fine),
        Piece::MainShed => main_shed(&mut out, p, fine),
        Piece::NorthShed => shed(&mut out, p, fine, &NORTH),
        Piece::EastShed => shed(&mut out, p, fine, &EAST),
    }
    out
}

/// A side of the piece as its front faces it.
#[derive(Clone, Copy, Debug)]
enum Face {
    Front,
    Back,
    /// At `u = 0`.
    Low,
    /// At `u = 1`.
    High,
}

/// The upright wall on `face` of the box `u`, `v`, `t`.
fn wall_face(p: &Placed, u: [f32; 2], v: [f32; 2], t: [f32; 2], face: Face) -> Option<FaceFrame> {
    let frame = Frame { front: p.front };
    let side = match face {
        Face::Front => p.front,
        Face::Back => frame.back(),
        Face::Low => frame.u_side(false),
        Face::High => frame.u_side(true),
    };
    let (a, b) = (p.at(u[0], v[0], t[0]), p.at(u[1], v[1], t[1]));
    let rect = [
        a[0].min(b[0]),
        a[2].min(b[2]),
        a[0].max(b[0]),
        a[2].max(b[2]),
    ];
    let faces = walls(&footprint(Plan::Rect, rect), a[1], b[1]);
    let k = face_toward(&faces, side)?;
    faces.get(k).copied()
}

/// Paints `face` of the box in `base` with `patches`.
fn painted(
    out: &mut Model,
    p: &Placed,
    [u, v, t]: [[f32; 2]; 3],
    face: Face,
    base: Colour,
    patches: &[Patch],
) {
    if let Some(f) = wall_face(p, u, v, t, face) {
        out.push(paint(&f, base, patches));
    }
}

/// A level quad over `u`, `v` at height `t`.
fn level(out: &mut Model, p: &Placed, u: [f32; 2], v: [f32; 2], t: f32, colour: Colour) {
    let ring = [
        p.at(u[0], v[0], t),
        p.at(u[1], v[0], t),
        p.at(u[1], v[1], t),
        p.at(u[0], v[1], t),
    ];
    out.add(facing(&ring, [0.0, 1.0, 0.0]), colour, Look::Flat);
}

fn solid_block(out: &mut Model, p: &Placed, u: [f32; 2], v: [f32; 2], t: [f32; 2], colour: Colour) {
    out.add(p.block(u, v, t), colour, Look::Flat);
}

/// A gable roof over the box, its ridge along `u` or else along `v`.
fn gable(
    out: &mut Model,
    p: &Placed,
    [u, v, t]: [[f32; 2]; 3],
    along_u: bool,
    roof_colour: Colour,
    gable_colour: Colour,
) {
    let (a, b) = (p.at(u[0], v[0], t[0]), p.at(u[1], v[1], t[1]));
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    let along_x = matches!(p.front, Side::S | Side::N) == along_u;
    if let Ok(bounds) = Box3::try_new(lo, hi) {
        let built = roof(
            bounds,
            Roof::Gable,
            Plan::Rect,
            along_x,
            p.front,
            roof_colour,
            gable_colour,
            2,
        );
        out.push(built.model);
    }
}

/// A window `[s0, t0, s1, t1]` of a wall.
const fn window(rect: [f32; 4]) -> Patch {
    Patch::new(rect, PANE).with_window(WindowMode::Glass)
}

/// The white board and green cross of a pharmacy's sign, with stripes of our own below.
fn cross_board(out: &mut Model, face: &FaceFrame, fine: bool) {
    let size = face.size();
    let green = swatch::GREEN.darker(0.15);
    let mut patches = Vec::new();
    let cross = [0.1, 0.42, 0.9, 0.95];
    if fine {
        patches.push(Patch::new([0.08, 0.4, 0.92, 0.96], swatch::WHITE));
        patches.extend(symbols(Symbol::Cross, 1, green, cross, size));
        patches.push(Patch::new([0.0, 0.24, 1.0, 0.31], swatch::WHITE));
        patches.push(Patch::new([0.0, 0.1, 1.0, 0.17], swatch::WHITE));
        out.push(paint(face, green, &patches));
    } else {
        patches.extend(symbols(Symbol::Cross, 1, green, cross, size));
        out.push(paint(face, swatch::WHITE, &patches));
    }
}

/// The pharmacy's plan: how far back the facade stands behind the step.
const FACADE: f32 = 0.11;

fn pharmacy_shop(out: &mut Model, p: &Placed, fine: bool) {
    let green = swatch::GREEN.darker(0.15);
    let paving = swatch::SAND.darker(0.12);
    let shell = [[0.0, 1.0], [FACADE, 1.0], [0.0, 0.62]];
    let parapet = Patch::new([0.0, 0.87, 1.0, 1.0], green);

    // The paved plaza and the step at the door.
    solid_block(out, p, [0.0, 1.0], [0.0, FACADE], [0.0, 0.025], paving);
    if fine {
        solid_block(
            out,
            p,
            [0.28, 0.72],
            [0.065, FACADE],
            [0.025, 0.05],
            swatch::WHITE,
        );
    }

    // The front: a glazed double door between two display windows.
    let mut front = vec![
        parapet,
        Patch::new([0.33, 0.0, 0.67, 0.6], swatch::WHITE),
        window([0.36, 0.05, 0.485, 0.56]),
        window([0.515, 0.05, 0.64, 0.56]),
        window([0.05, 0.12, 0.27, 0.56]),
        window([0.73, 0.12, 0.95, 0.56]),
    ];
    if fine {
        front.push(Patch::new([0.465, 0.24, 0.48, 0.34], swatch::GLASS));
        front.push(Patch::new([0.52, 0.24, 0.535, 0.34], swatch::GLASS));
    }
    painted(out, p, shell, Face::Front, p.wall, &front);
    for side in [Face::Low, Face::High] {
        let mut patches = vec![parapet];
        if fine {
            for k in 0..3u8 {
                let s = 0.12 + 0.3 * f32::from(k);
                patches.push(window([s, 0.24, s + 0.16, 0.66]));
            }
        } else {
            patches.push(window([0.12, 0.24, 0.88, 0.66]));
        }
        painted(out, p, shell, side, p.wall, &patches);
    }
    let mut back = vec![parapet];
    if fine {
        back.push(Patch::new([0.3, 0.0, 0.7, 0.62], swatch::GREY));
        back.push(Patch::new([0.495, 0.0, 0.505, 0.62], swatch::GLASS));
    }
    painted(out, p, shell, Face::Back, p.wall, &back);

    // The flat roof behind its parapet.
    let (roof_t, rim) = (0.56, 0.05);
    if fine {
        let (u, v) = ([rim, 1.0 - rim], [FACADE + 0.025, 0.975]);
        level(out, p, u, v, roof_t, p.roof);
        let coping = swatch::WHITE;
        let top = 0.62;
        level(out, p, [0.0, 1.0], [FACADE, v[0]], top, coping);
        level(out, p, [0.0, 1.0], [v[1], 1.0], top, coping);
        level(out, p, [0.0, u[0]], v, top, coping);
        level(out, p, [u[1], 1.0], v, top, coping);
        // The parapet's inner faces.
        let mut inner = Model::new();
        for (a, b, toward) in [
            ([u[0], v[0]], [u[1], v[0]], [0.5, 1.0]),
            ([u[0], v[1]], [u[1], v[1]], [0.5, 0.0]),
            ([u[0], v[0]], [u[0], v[1]], [1.0, 0.5]),
            ([u[1], v[0]], [u[1], v[1]], [0.0, 0.5]),
        ] {
            let ring = [
                p.at(a[0], a[1], roof_t),
                p.at(b[0], b[1], roof_t),
                p.at(b[0], b[1], top),
                p.at(a[0], a[1], top),
            ];
            let out_way = p.toward([0.5, 0.5, 0.0], [toward[0], toward[1], 0.0]);
            inner.add(facing(&ring, out_way), p.wall.darker(0.2), Look::Flat);
        }
        out.push(inner);
    } else {
        level(out, p, [0.0, 1.0], [FACADE, 1.0], 0.62, p.roof);
    }

    // Our own striped awning over the shopfront.
    if let Some(face) = wall_face(p, shell[0], shell[1], shell[2], Face::Front) {
        let depth = face_depth(p, FACADE - 0.025);
        out.push(awning(
            &face,
            [0.02, 0.98],
            0.73,
            depth,
            depth * 0.45,
            &[green, swatch::WHITE],
            if fine { 7 } else { 1 },
        ));
    }

    // The tall sign over the door.
    let sign = [[0.39, 0.61], [0.025, 0.21], [0.5, 1.0]];
    for side in [Face::Front, Face::Back, Face::Low, Face::High] {
        if let Some(face) = wall_face(p, sign[0], sign[1], sign[2], side) {
            cross_board(out, &face, fine);
        }
    }
    level(out, p, sign[0], sign[1], 1.0, green);
}

/// `share` of the box's depth, in metres.
fn face_depth(p: &Placed, share: f32) -> f32 {
    let (a, b) = (p.at(0.0, 0.0, 0.0), p.at(0.0, share, 0.0));
    (b[0] - a[0]).abs() + (b[2] - a[2]).abs()
}

/// Where the pumps stand along the forecourt, and half a pump's width.
const PUMPS: [f32; 3] = [0.18, 0.4, 0.62];
const PUMP_HALF: f32 = 0.055;

fn forecourt(out: &mut Model, p: &Placed, fine: bool) {
    // The piece is 0.55 of the lot's depth.
    let asphalt = swatch::ASPHALT;
    level(out, p, [0.0, 1.0], [0.0, 1.0], 0.012, asphalt);
    if fine {
        let island = swatch::CHROME.lighter(0.2);
        solid_block(out, p, [0.05, 0.76], [0.3, 0.68], [0.012, 0.07], island);
    }
    for u in PUMPS {
        let us = [u - PUMP_HALF, u + PUMP_HALF];
        let v = [0.37, 0.61];
        solid_block(
            out,
            p,
            us,
            v,
            [0.07, if fine { 0.4 } else { 0.5 }],
            swatch::RED,
        );
        if fine {
            solid_block(out, p, us, v, [0.4, 0.5], swatch::WHITE);
            let screen = [u - 0.035, u + 0.035];
            for (vv, way) in [(v[0] - 0.004, 0.0), (v[1] + 0.004, 1.0)] {
                let ring = [
                    p.at(screen[0], vv, 0.24),
                    p.at(screen[1], vv, 0.24),
                    p.at(screen[1], vv, 0.36),
                    p.at(screen[0], vv, 0.36),
                ];
                let toward = p.toward([0.5, 0.5, 0.0], [0.5, way, 0.0]);
                out.add(facing(&ring, toward), swatch::WHITE, Look::Flat);
            }
            let hose = [u + PUMP_HALF, u + PUMP_HALF + 0.02];
            solid_block(out, p, hose, [0.44, 0.54], [0.14, 0.34], swatch::BLACK);
        }
    }
    for u in [0.02, 0.75] {
        solid_block(
            out,
            p,
            [u, u + 0.03],
            [0.46, 0.53],
            [0.012, 0.8],
            swatch::CHROME,
        );
    }
    // The awning: a red fascia under a shallow pale gable.
    let (u, v) = ([0.0, 0.8], [0.04, 0.96]);
    solid_block(out, p, u, v, [0.79, 0.87], swatch::RED);
    gable(
        out,
        p,
        [u, v, [0.87, 0.98]],
        true,
        swatch::WALL,
        swatch::RED,
    );

    // The pole sign, with a pump of our own on every face.
    solid_block(
        out,
        p,
        [0.9, 0.93],
        [0.15, 0.22],
        [0.012, 0.62],
        swatch::CHROME,
    );
    let sign = [[0.83, 1.0], [0.04, 0.34], [0.6, 1.0]];
    for side in [Face::Front, Face::Back, Face::Low, Face::High] {
        if let Some(face) = wall_face(p, sign[0], sign[1], sign[2], side) {
            pump_board(out, &face, fine);
        }
    }
    level(out, p, sign[0], sign[1], 1.0, swatch::RED);
}

/// A white sign board with a red fuel pump.
fn pump_board(out: &mut Model, face: &FaceFrame, fine: bool) {
    if !fine {
        let patches = [Patch::new([0.3, 0.2, 0.7, 0.8], swatch::RED.darker(0.2))];
        out.push(paint(face, swatch::WHITE, &patches));
        return;
    }
    let patches = symbols(
        Symbol::Pump,
        1,
        swatch::RED.darker(0.2),
        [0.0, 0.0, 1.0, 1.0],
        face.size(),
    );
    out.push(paint(face, swatch::WHITE, &patches));
}

fn store(out: &mut Model, p: &Placed, fine: bool) {
    // The piece is the back 0.45 of the lot, 0.75 of its height; its first third is open.
    let asphalt = swatch::ASPHALT;
    level(out, p, [0.0, 1.0], [0.0, 1.0], 0.016, asphalt);
    let v = [0.33, 1.0];
    let shell = [[0.02, 0.98], v, [0.016, 0.76]];
    let fascia = Patch::new([0.0, 0.84, 1.0, 1.0], swatch::RED);
    let frame = swatch::GREY.darker(0.4);
    let mut front = vec![
        fascia,
        window([0.09, 0.0, 0.25, 0.7]),
        window([0.375, 0.2, 0.935, 0.73]),
    ];
    if fine {
        front.insert(1, Patch::new([0.07, 0.0, 0.27, 0.74], frame));
        front.insert(3, Patch::new([0.36, 0.17, 0.95, 0.76], frame));
        front.push(Patch::new([0.555, 0.2, 0.57, 0.73], frame));
        front.push(Patch::new([0.745, 0.2, 0.76, 0.73], frame));
        front.push(Patch::new([0.215, 0.3, 0.235, 0.44], swatch::WHITE));
    }
    painted(out, p, shell, Face::Front, p.wall, &front);
    for side in [Face::Low, Face::High] {
        let mut patches = vec![fascia];
        if fine {
            patches.push(window([0.3, 0.3, 0.7, 0.68]));
        }
        painted(out, p, shell, side, p.wall.darker(0.06), &patches);
    }
    let mut back = vec![fascia];
    if fine {
        back.push(window([0.1, 0.36, 0.3, 0.68]));
        back.push(window([0.7, 0.36, 0.9, 0.68]));
    }
    painted(out, p, shell, Face::Back, p.wall.darker(0.12), &back);
    // A shed roof rising to the front.
    let (a, b) = (p.at(0.0, v[0] - 0.06, 0.76), p.at(1.0, v[1], 1.0));
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    if let Ok(bounds) = Box3::try_new(lo, hi) {
        let back = Frame { front: p.front }.back();
        let built = roof(
            bounds,
            Roof::Shed,
            Plan::Rect,
            true,
            back,
            swatch::ROOF_BROWN,
            p.wall,
            2,
        );
        out.push(built.model);
        // The overhang's underside.
        let ring = [
            p.at(0.0, v[0] - 0.06, 0.76),
            p.at(1.0, v[0] - 0.06, 0.76),
            p.at(1.0, v[0], 0.76),
            p.at(0.0, v[0], 0.76),
        ];
        out.add(
            facing(&ring, [0.0, -1.0, 0.0]),
            p.wall.darker(0.25),
            Look::Flat,
        );
    }
}

fn yard(out: &mut Model, p: &Placed, fine: bool) {
    // The mass is one grid step tall; the asphalt is the lower part of it.
    solid_block(out, p, [0.0, 1.0], [0.0, 1.0], [0.0, 0.4], swatch::ASPHALT);
    if !fine {
        return;
    }
    // Dashes down the middle of each path.
    let paint = swatch::GOLD;
    for k in 0..7u8 {
        let v = 0.04 + 0.14 * f32::from(k);
        level(out, p, [0.368, 0.382], [v, v + 0.07], 0.5, paint);
    }
    for k in 0..4u8 {
        let u = 0.44 + 0.14 * f32::from(k);
        level(out, p, [u, u + 0.07], [0.618, 0.632], 0.5, paint);
    }
}

/// A gabled works shed's look.
struct Shed {
    wall: Colour,
    roof: Colour,
    gable: Colour,
    door: Colour,
    /// Its walls' top, a share of its box.
    eave: f32,
    /// Rows of window band.
    levels: u8,
    /// Whether the ridge runs along `u`, else along `v`.
    along_u: bool,
}

const NORTH: Shed = Shed {
    wall: swatch::OCHRE,
    roof: swatch::FOLIAGE_DARK,
    gable: swatch::WALL,
    door: swatch::NAVY_GREY,
    eave: 0.7,
    levels: 2,
    along_u: true,
};

const EAST: Shed = Shed {
    wall: swatch::WALL,
    roof: swatch::ROOF_BROWN,
    gable: swatch::GREEN,
    door: swatch::NAVY_GREY,
    eave: 0.66,
    levels: 1,
    along_u: false,
};

/// The top of a shed's big doors, a share of its walls.
const DOOR_TOP: f32 = 0.56;

/// The walls of a shed over its box: window bands round it and big doors on `doors`.
fn shed_walls(out: &mut Model, p: &Placed, fine: bool, s: &Shed, doors: &[Face]) {
    let shell = [[0.0, 1.0], [0.0, 1.0], [0.0, s.eave]];
    let bands: &[[f32; 2]] = if s.levels > 1 {
        &[[0.2, 0.38], [0.68, 0.86]]
    } else {
        &[[0.62, 0.82]]
    };
    for side in [Face::Front, Face::Back, Face::Low, Face::High] {
        let mut patches = Vec::new();
        let long =
            wall_face(p, shell[0], shell[1], shell[2], side).is_some_and(|f| f.size()[0] > 4.0);
        let door = doors.iter().any(|d| *d as u8 == side as u8);
        // A wall with big doors keeps only its windows over them.
        for &[t0, t1] in bands.iter().filter(|b| !door || b[0] > DOOR_TOP) {
            if fine {
                let n: u8 = if long { 4 } else { 2 };
                for k in 0..n {
                    let w = 0.88 / f32::from(n);
                    let s0 = 0.06 + w * f32::from(k);
                    patches.push(window([s0 + w * 0.15, t0, s0 + w * 0.85, t1]));
                }
            } else {
                patches.push(window([0.08, t0, 0.92, t1]));
            }
        }
        if door {
            let spans: &[[f32; 2]] = if long && fine {
                &[[0.1, 0.42], [0.58, 0.9]]
            } else {
                &[[0.24, 0.76]]
            };
            for &[s0, s1] in spans {
                patches.push(Patch::new([s0, 0.0, s1, DOOR_TOP], s.door));
                if fine {
                    // The roller door's slats.
                    for t in [0.16, 0.34] {
                        patches.push(Patch::new([s0, t, s1, t + 0.03], swatch::GREY));
                    }
                }
            }
        }
        painted(out, p, shell, side, s.wall, &patches);
    }
}

fn shed(out: &mut Model, p: &Placed, fine: bool, s: &Shed) {
    // Doors face the paths.
    let doors: &[Face] = if s.along_u {
        &[Face::Low, Face::Front, Face::High]
    } else {
        &[Face::High]
    };
    shed_walls(out, p, fine, s, doors);
    gable(
        out,
        p,
        [[0.0, 1.0], [0.0, 1.0], [s.eave, 1.0]],
        s.along_u,
        s.roof,
        s.gable,
    );
}

/// The main shed: brick walls under two ridges, a gear of our own on the far end.
fn main_shed(out: &mut Model, p: &Placed, fine: bool) {
    let s = Shed {
        wall: swatch::BRICK,
        roof: swatch::GREY,
        gable: swatch::GOLD,
        door: swatch::NAVY_GREY,
        eave: 0.68,
        levels: 2,
        along_u: true,
    };
    shed_walls(out, p, fine, &s, &[Face::Low, Face::High, Face::Front]);
    for v in [[0.0, 0.5], [0.5, 1.0]] {
        // Short of the box's end, so the gear stands proud of the gable.
        gable(
            out,
            p,
            [[0.0, 0.995], v, [s.eave, 1.0]],
            true,
            s.roof,
            s.gable,
        );
    }
    if fine && let Some(f) = wall_face(p, [0.0, 1.0], [0.36, 0.64], [0.6, 0.82], Face::High) {
        let patches = symbols(
            Symbol::Gear,
            1,
            swatch::NAVY_GREY,
            [0.0, 0.0, 1.0, 1.0],
            f.size(),
        );
        out.push(paint(&f, swatch::WHITE, &patches));
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Building, KindParams};
    use super::*;
    use crate::recipe::{Recipe as _, Site, budget};
    use crate::testing::{CheckOpts, RecipeCase, check_recipe, toml_row};
    use stunt_core::world::OpenModelMesh;

    const PHARMACY: &str = r#"{ kind = "pharmacy", front = "n" }"#;
    const GAS_STATION: &str = r#"{ kind = "gas_station", front = "w" }"#;
    const WORKS_YARD: &str = r#"{ kind = "works_yard" }"#;

    /// A row's id, params, box and `(tris, near)`.
    type Row = (&'static str, &'static str, [f32; 3], (u32, u32));

    const ROWS: [Row; 5] = [
        ("0x0359", PHARMACY, [2.0, 3.0, 4.0], (14, 0)),
        ("0x035A", PHARMACY, [1.96, 2.19, 4.39], (74, 1)),
        ("0x03CD", GAS_STATION, [3.66, 1.46, 2.44], (90, 1)),
        ("0x06FA", WORKS_YARD, [12.0, 3.0, 12.0], (78, 1)),
        ("0x06FB", WORKS_YARD, [12.0, 3.0, 12.0], (39, 0)),
    ];

    /// A triangle's lowest and highest corner and its first corner's colour.
    type Tri = ([f32; 3], [f32; 3], [u8; 3]);

    /// The row `id`'s triangles, each as shares of its box from the low corner.
    fn tris(id: &str) -> Vec<Tri> {
        let &(_, text, size, (t, near)) = ROWS.iter().find(|r| r.0 == id).unwrap();
        let p: KindParams = toml_row(text).try_into().unwrap();
        let site = Site {
            size,
            seed: 1,
            budget: budget(t, near),
        };
        let mut m = Model::new();
        Building::build(&p, &site, &mut m);
        let mesh: OpenModelMesh = m.finish_with(size, Building::FIT);
        mesh.triangles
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
            .collect()
    }

    #[test]
    fn lot_rows_fill_their_box_within_budget_and_repeat() {
        let cases = ROWS.map(|(id, text, _, _)| RecipeCase {
            label: id,
            params: toml_row(text).try_into().unwrap(),
            toml: text,
            flat: false,
        });
        check_recipe::<Building>(
            &cases,
            &ROWS.map(|r| r.3),
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_pharmacy_sign_rises_above_the_roof_at_the_front() {
        for id in ["0x0359", "0x035A"] {
            let high: Vec<Tri> = tris(id).into_iter().filter(|t| t.1[1] > 0.66).collect();
            assert!(high.iter().any(|t| t.1[1] > 0.99), "{id}: no sign");
            // The front is `+z`.
            assert!(high.iter().all(|t| t.0[2] > 0.75), "{id}: {high:?}");
            let green = swatch::GREEN.darker(0.15).0;
            assert!(high.iter().any(|t| t.2 == green), "{id}: no cross");
        }
    }

    /// The front is `-x`: pumps and awning, open ground, then the store.
    #[test]
    fn open_ground_parts_the_gas_stations_store_from_its_pumps() {
        let mesh = tris("0x03CD");
        let raised: Vec<&Tri> = mesh.iter().filter(|t| t.1[1] > 0.05).collect();
        let bridge = raised.iter().find(|t| t.0[0] < 0.66 && t.1[0] > 0.54);
        assert!(bridge.is_none(), "{bridge:?}");
        assert!(raised.iter().any(|t| t.1[0] <= 0.54), "no forecourt");
        assert!(raised.iter().any(|t| t.0[0] >= 0.66), "no store");
    }

    #[test]
    fn three_pumps_stand_apart_under_the_awning() {
        let mesh = tris("0x03CD");
        let mut spans: Vec<[f32; 2]> = mesh
            .iter()
            .filter(|t| t.2 == swatch::RED.0 && t.1[1] < 0.55 && t.1[0] < 0.5)
            .map(|t| [t.0[2], t.1[2]])
            .collect();
        spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut pumps: Vec<[f32; 2]> = Vec::new();
        for [a, b] in spans {
            match pumps.last_mut() {
                Some(last) if a <= last[1] + 0.01 => last[1] = last[1].max(b),
                _ => pumps.push([a, b]),
            }
        }
        assert_eq!(pumps.len(), 3, "{pumps:?}");
        for [a, b] in pumps {
            let z = f32::midpoint(a, b);
            let covered = mesh.iter().any(|t| {
                t.0[1] > 0.75 && t.0[2] <= z && t.1[2] >= z && t.0[0] < 0.27 && t.1[0] > 0.27
            });
            assert!(covered, "no awning over the pump at {z}");
        }
    }

    #[test]
    fn the_works_yard_has_three_sheds_apart_with_paths_between() {
        /// Each shed's `[u0, v0, u1, v1]` (`u` is `+x`, west; `v` is `+z`, north) and least and
        /// most height: south-west, north of it, and the east side of the north-east.
        const SHEDS: [([f32; 4], [f32; 2]); 3] = [
            ([0.5, 0.0, 1.0, 0.5], [0.9, 1.0]),
            ([0.5, 0.75, 1.0, 1.0], [0.85, 1.0]),
            ([0.0, 0.5, 0.25, 1.0], [0.55, 0.7]),
        ];
        for id in ["0x06FA", "0x06FB"] {
            let mesh = tris(id);
            let raised: Vec<&Tri> = mesh.iter().filter(|t| t.1[1] > 0.05).collect();
            let inside = |t: &Tri, [u0, v0, u1, v1]: [f32; 4]| {
                let e = 1e-3;
                t.0[0] >= u0 - e && t.1[0] <= u1 + e && t.0[2] >= v0 - e && t.1[2] <= v1 + e
            };
            let stray = raised
                .iter()
                .find(|t| !SHEDS.iter().any(|(r, _)| inside(t, *r)));
            assert!(stray.is_none(), "{id}: {stray:?} is on a path");
            for (rect, [lo, hi]) in SHEDS {
                let top = raised
                    .iter()
                    .filter(|t| inside(t, rect))
                    .map(|t| t.1[1])
                    .fold(0.0, f32::max);
                assert!((lo..=hi + 1e-3).contains(&top), "{id} {rect:?}: {top}");
            }
        }
    }
}
