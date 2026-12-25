//! Authored lot designs (#2819): a pharmacy with a tall sign, a gas station's forecourt and
//! store, a works yard of three sheds, a packed industrial block, a row of buildings with a loading ramp, a
//! control tower's apron and a news-stand.
//!
//! Each piece is a [`Trim`] drawn in its mass's box, in shares of that box: `u` along the front,
//! `v` back from it and `t` up. The coarse form (`fine` false) is the same layout with fewer
//! small pieces.

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::{Patch, paint};
use crate::parts::front::awning;
use crate::parts::roof::{Roof, roof};
use crate::parts::sawtooth::sawtooth_roof;
use crate::parts::symbol::{Symbol, symbols};
use crate::parts::wall::{Plan, facing as face_toward, footprint, walls};
use crate::solid::{Solid, facing};
use crate::space::{Axis, Box3, FaceFrame, Side};
use stunt_core::contracts::WindowMode;

use super::marks::{face_marks, ground_rect, upright_decal};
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
    /// A low-rise industrial block: unlike buildings, a tank and a stack packed on one lot.
    Industry,
    /// Three joined buildings on the `u = 1` half and a loading ramp on the open lot beside them.
    RampHall,
    /// An asphalt apron with a control tower at the back and a low building at the front.
    TowerYard,
    /// An open-fronted news-stand under a striped awning, its shelves stocked.
    Newsstand,
    /// Only the canopy of a far gas station: a slab and a shallow gable on four corner legs.
    Canopy,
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
/// A box lower than half its shorter side holds only a canopy.
pub(super) fn gas_station(f: Frame, site: &crate::recipe::Site) -> BuildingParams {
    let [w, h, l] = site.size;
    if h < 0.5 * w.min(l) {
        return lot(
            f,
            swatch::WHITE,
            swatch::RED,
            vec![piece(f, Piece::Canopy, [0.0, 0.0, 1.0, 1.0], 1.0)],
        );
    }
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

/// A low-rise industrial block.
pub(super) fn industrial_block(f: Frame) -> BuildingParams {
    whole(f, Piece::Industry, swatch::BRICK, swatch::GREY)
}

/// Three joined buildings and a loading ramp on their lot.
pub(super) fn ramp_hall(f: Frame) -> BuildingParams {
    whole(f, Piece::RampHall, swatch::BRICK, swatch::GREY)
}

/// A control tower and a low building on asphalt.
pub(super) fn tower_yard(f: Frame) -> BuildingParams {
    whole(f, Piece::TowerYard, swatch::WALL, swatch::GREY)
}

/// A news-stand open to its front.
pub(super) fn newsstand(f: Frame) -> BuildingParams {
    whole(f, Piece::Newsstand, swatch::GREEN, swatch::WALL)
}

fn whole(f: Frame, only: Piece, wall: Colour, roof: Colour) -> BuildingParams {
    lot(
        f,
        wall,
        roof,
        vec![piece(f, only, [0.0, 0.0, 1.0, 1.0], 1.0)],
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
        Piece::Industry => industry(&mut out, p, fine),
        Piece::RampHall => ramped_hall(&mut out, p, fine),
        Piece::TowerYard => apron(&mut out, p, fine),
        Piece::Newsstand => news_stand(&mut out, p, fine),
        Piece::Canopy => canopy(&mut out, p, fine),
    }
    out
}

/// A side of the piece as its front faces it.
#[derive(Clone, Copy, Debug)]
pub(super) enum Face {
    Front,
    Back,
    /// At `u = 0`.
    Low,
    /// At `u = 1`.
    High,
}

/// The upright wall on `face` of the box `u`, `v`, `t`.
pub(super) fn wall_face(
    p: &Placed,
    u: [f32; 2],
    v: [f32; 2],
    t: [f32; 2],
    face: Face,
) -> Option<FaceFrame> {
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
pub(super) fn painted(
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
pub(super) fn level(out: &mut Model, p: &Placed, u: [f32; 2], v: [f32; 2], t: f32, colour: Colour) {
    let ring = [
        p.at(u[0], v[0], t),
        p.at(u[1], v[0], t),
        p.at(u[1], v[1], t),
        p.at(u[0], v[1], t),
    ];
    out.add(facing(&ring, [0.0, 1.0, 0.0]), colour, Look::Flat);
}

pub(super) fn solid_block(
    out: &mut Model,
    p: &Placed,
    u: [f32; 2],
    v: [f32; 2],
    t: [f32; 2],
    colour: Colour,
) {
    out.add(p.block(u, v, t), colour, Look::Flat);
}

/// A gable roof over the box, its ridge along `u` or else along `v`.
pub(super) fn gable(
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

/// A shed roof over the box, falling to the `low` side; whether the box could hold one.
pub(super) fn shed_roof(
    out: &mut Model,
    p: &Placed,
    [u, v, t]: [[f32; 2]; 3],
    low: Side,
    roof_colour: Colour,
    gable_colour: Colour,
) -> bool {
    let (a, b) = (p.at(u[0], v[0], t[0]), p.at(u[1], v[1], t[1]));
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return false;
    };
    let ridge_x = matches!(low, Side::S | Side::N);
    let built = roof(
        bounds,
        Roof::Shed,
        Plan::Rect,
        ridge_x,
        low,
        roof_colour,
        gable_colour,
        2,
    );
    out.push(built.model);
    true
}

/// A window `[s0, t0, s1, t1]` of a wall.
pub(super) const fn window(rect: [f32; 4]) -> Patch {
    Patch::new(rect, PANE).with_window(WindowMode::Glass)
}

/// A far gas station's canopy alone: a red slab with a white edge stripe under a shallow red
/// gable on four corner legs, filling its box.
fn canopy(out: &mut Model, p: &Placed, _fine: bool) {
    let (u, v) = ([0.0, 1.0], [0.0, 1.0]);
    for u in [[0.0, 0.04], [0.96, 1.0]] {
        for v in [[0.0, 0.04], [0.96, 1.0]] {
            solid_block(out, p, u, v, [0.0, 0.45], swatch::RED);
        }
    }
    solid_block(out, p, u, v, [0.45, 0.62], swatch::RED);
    solid_block(out, p, u, v, [0.62, 0.7], swatch::WHITE);
    gable(out, p, [u, v, [0.7, 1.0]], true, swatch::RED, swatch::RED);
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
pub(super) fn face_depth(p: &Placed, share: f32) -> f32 {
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
        solid_block(out, p, [0.05, 0.76], [0.3, 0.68], [0.0, 0.07], island);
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
            let ring = [
                [screen[0], 0.24],
                [screen[1], 0.24],
                [screen[1], 0.36],
                [screen[0], 0.36],
            ];
            for (vv, back) in [(v[0], false), (v[1], true)] {
                upright_decal(out, p, vv, back, &ring, swatch::WHITE);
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
            [0.0, 0.8],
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
        [0.0, 0.62],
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
    let shell = [[0.02, 0.98], v, [0.0, 0.76]];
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
    let under = Frame { front: p.front }.back();
    let top = [[0.0, 1.0], [v[0] - 0.06, v[1]], [0.76, 1.0]];
    if shed_roof(out, p, top, under, swatch::ROOF_BROWN, p.wall) {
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
        ground_rect(out, p, 0.4, [0.368, 0.382], [v, v + 0.07], paint);
    }
    for k in 0..4u8 {
        let u = 0.44 + 0.14 * f32::from(k);
        ground_rect(out, p, 0.4, [u, u + 0.07], [0.618, 0.632], paint);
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

/// The walls of a shed over its box up to `end` in `u`: window bands round it and big doors on
/// `doors`.
fn shed_walls(out: &mut Model, p: &Placed, fine: bool, s: &Shed, doors: &[Face], end: f32) {
    let shell = [[0.0, end], [0.0, 1.0], [0.0, s.eave]];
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
    shed_walls(out, p, fine, s, doors, 1.0);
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
    // The gear's wall stands a hair back, so the sign keeps the plane of the box's end.
    shed_walls(
        out,
        p,
        fine,
        &s,
        &[Face::Low, Face::High, Face::Front],
        0.999,
    );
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

/// The box over `u`, `v` and `t` as its low and high corners.
pub(super) fn corners(p: &Placed, u: [f32; 2], v: [f32; 2], t: [f32; 2]) -> ([f32; 3], [f32; 3]) {
    let (a, b) = (p.at(u[0], v[0], t[0]), p.at(u[1], v[1], t[1]));
    (
        [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
        [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
    )
}

/// What stands on one plot of the industrial block.
#[derive(Clone, Copy, Debug)]
enum Top {
    /// A level roof with plant on it.
    Flat,
    /// A ridge along `u`, or else along `v`.
    Gable(bool),
    /// North-light bays.
    Sawtooth(u8),
    /// One slope, high at the front.
    Mono,
    /// A half-round vault.
    Barrel,
}

/// One building of the block: its `[u0, v0, u1, v1]`, walls' top, roof's top, roof and colours.
struct Plot {
    rect: [f32; 4],
    eave: f32,
    ridge: f32,
    top: Top,
    wall: Colour,
    roof: Colour,
}

const fn plot(
    rect: [f32; 4],
    [eave, ridge]: [f32; 2],
    top: Top,
    wall: Colour,
    roof: Colour,
) -> Plot {
    Plot {
        rect,
        eave,
        ridge,
        top,
        wall,
        roof,
    }
}

const PLOTS: [Plot; 11] = [
    plot(
        [0.02, 0.02, 0.34, 0.29],
        [0.56, 0.56],
        Top::Flat,
        swatch::BRICK,
        swatch::GREY,
    ),
    plot(
        [0.38, 0.02, 0.61, 0.31],
        [0.36, 0.6],
        Top::Gable(false),
        swatch::WALL,
        swatch::ROOF_BROWN,
    ),
    plot(
        [0.65, 0.02, 0.98, 0.27],
        [0.34, 0.54],
        Top::Sawtooth(4),
        swatch::OCHRE,
        swatch::NAVY_GREY,
    ),
    plot(
        [0.02, 0.34, 0.31, 0.64],
        [0.42, 0.64],
        Top::Sawtooth(3),
        swatch::CHROME,
        swatch::DARK_RED,
    ),
    plot(
        [0.51, 0.36, 0.72, 0.63],
        [0.78, 0.78],
        Top::Flat,
        swatch::WALL,
        swatch::ASPHALT,
    ),
    plot(
        [0.76, 0.32, 0.98, 0.64],
        [0.36, 0.56],
        Top::Mono,
        swatch::GREEN,
        swatch::CHROME,
    ),
    plot(
        [0.02, 0.69, 0.29, 0.98],
        [0.28, 0.6],
        Top::Barrel,
        swatch::OCHRE,
        swatch::CHROME,
    ),
    plot(
        [0.33, 0.7, 0.55, 0.98],
        [0.5, 0.5],
        Top::Flat,
        swatch::DIRT,
        swatch::DARK_WOOD,
    ),
    plot(
        [0.66, 0.69, 0.98, 0.82],
        [0.34, 0.52],
        Top::Gable(true),
        swatch::BRICK,
        swatch::GREY,
    ),
    plot(
        [0.66, 0.85, 0.98, 0.98],
        [0.42, 0.62],
        Top::Gable(true),
        swatch::WALL,
        swatch::ROOF_WOOD,
    ),
    plot(
        [0.36, 0.52, 0.47, 0.64],
        [0.3, 0.3],
        Top::Flat,
        swatch::WALL,
        swatch::RED,
    ),
];

/// Upright cylinders in the yard: middle, `u` and `v` half-widths, and top.
const TANKS: [([f32; 2], f32, f32); 2] = [([0.385, 0.41], 0.05, 0.6), ([0.45, 0.47], 0.04, 0.44)];
/// The stack's middle.
const STACK: [f32; 2] = [0.605, 0.76];

fn industry(out: &mut Model, p: &Placed, fine: bool) {
    level(out, p, [0.0, 1.0], [0.0, 1.0], 0.012, swatch::ROAD);
    for b in &PLOTS {
        building(out, p, fine, b);
    }
    let facets = if fine { 8 } else { 5 };
    for ([u, v], half, top) in TANKS {
        let (us, vs) = ([u - half, u + half], [v - half, v + half]);
        let (lo, hi) = corners(p, us, vs, [0.012, top]);
        let drum = Solid::cylinder(1.0, 1.0, facets).fit(lo, hi);
        out.add(drum, swatch::WHITE, Look::Gouraud);
        let (lo, hi) = corners(p, us, vs, [top, top + 0.09]);
        let cap = Solid::cone(1.0, 0.0, 1.0, facets).fit(lo, hi);
        out.add(cap, swatch::CHROME, Look::Gouraud);
    }
    let [u, v] = STACK;
    for (t, half, colour) in [
        ([0.012, 0.86], [0.033, 0.027], swatch::BRICK),
        ([0.86, 1.0], [0.027, 0.027], swatch::WHITE),
    ] {
        let us = [u - half[0], u + half[0]];
        let (lo, hi) = corners(p, us, [v - half[0], v + half[0]], t);
        let shaft = Solid::cone(half[0], half[1], 1.0, facets).fit(lo, hi);
        out.add(shaft, colour, Look::Gouraud);
    }
}

/// One building of the block; `fine` adds its windows, door and roof plant.
fn building(out: &mut Model, p: &Placed, fine: bool, b: &Plot) {
    let [u0, v0, u1, v1] = b.rect;
    let (u, v) = ([u0, u1], [v0, v1]);
    let shell = [u, v, [0.0, b.eave]];
    for side in [Face::Front, Face::Back, Face::Low, Face::High] {
        let mut patches = Vec::new();
        if fine {
            for k in 0..3u8 {
                let s = 0.09 + 0.3 * f32::from(k);
                patches.push(window([s, 0.55, s + 0.22, 0.8]));
            }
            if matches!(side, Face::Front | Face::High) {
                patches.push(Patch::new([0.39, 0.0, 0.61, 0.42], swatch::NAVY_GREY));
            }
        }
        painted(out, p, shell, side, b.wall, &patches);
    }
    let over = [u, v, [b.eave, b.ridge]];
    match b.top {
        Top::Flat => {
            level(out, p, u, v, b.eave, b.roof);
            if fine {
                let (w, l) = (u1 - u0, v1 - v0);
                for [a, c] in [[0.15, 0.2], [0.58, 0.55]] {
                    let us = [u0 + a * w, u0 + (a + 0.24) * w];
                    let vs = [v0 + c * l, v0 + (c + 0.22) * l];
                    solid_block(out, p, us, vs, [b.eave, b.eave + 0.07], swatch::CHROME);
                }
            }
        }
        Top::Gable(along_u) => gable(out, p, over, along_u, b.roof, b.wall),
        Top::Sawtooth(bays) => sawtooth_bays(out, p, over, bays, b.roof, b.wall),
        Top::Mono => covering(out, p, over, Roof::Shed, p.front, b.roof, b.wall),
        Top::Barrel => covering(out, p, over, Roof::Barrel, p.front, b.roof, b.wall),
    }
}

/// A shed or barrel roof over the box, a shed's high edge on `high`.
fn covering(
    out: &mut Model,
    p: &Placed,
    [u, v, t]: [[f32; 2]; 3],
    kind: Roof,
    high: Side,
    roof_colour: Colour,
    wall: Colour,
) {
    let (lo, hi) = corners(p, u, v, t);
    if let Ok(bounds) = Box3::try_new(lo, hi) {
        let back = Frame { front: high }.back();
        let built = roof(bounds, kind, Plan::Rect, true, back, roof_colour, wall, 4);
        out.push(built.model);
    }
}

/// North-light bays over the box, with their end triangles closed in `wall`.
fn sawtooth_bays(
    out: &mut Model,
    p: &Placed,
    [u, v, t]: [[f32; 2]; 3],
    bays: u8,
    roof_colour: Colour,
    wall: Colour,
) {
    let (lo, hi) = corners(p, u, v, t);
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    out.push(sawtooth_roof(bounds, bays, Axis::X, PANE, roof_colour));
    let pitch = (hi[2] - lo[2]) / f32::from(bays);
    for k in 0..bays {
        let z = lo[2] + pitch * f32::from(k);
        for (x, way) in [(lo[0], -1.0), (hi[0], 1.0)] {
            let ring = [[x, lo[1], z], [x, lo[1], z + pitch], [x, hi[1], z + pitch]];
            out.add(facing(&ring, [way, 0.0, 0.0]), wall, Look::Flat);
        }
    }
}

/// The link's and the tall hall's roof heights.
const LINK_ROOF: f32 = 0.42;
const HALL_ROOF: f32 = 0.92;
/// Where the link and then the gabled building start, along `v`.
const LINK_V: f32 = 0.45;
const GABLED_V: f32 = 0.74;
/// The link's lot-side wall, set back from its neighbours'.
const LINK_U: f32 = 0.56;
/// The loading ramp's foot and its two sides.
const RAMP_FOOT: f32 = 0.25;
const RAMP_V: [f32; 2] = [0.57, 0.67];

/// Rows of `n` windows over `t` on a wall; one long window in the coarse form.
fn window_row(patches: &mut Vec<Patch>, fine: bool, n: u8, [t0, t1]: [f32; 2]) {
    if fine {
        let w = 0.92 / f32::from(n);
        for k in 0..n {
            let s = 0.04 + w * f32::from(k);
            patches.push(window([s + 0.2 * w, t0, s + 0.8 * w, t1]));
        }
    } else {
        patches.push(window([0.1, t0, 0.9, t1]));
    }
}

fn ramped_hall(out: &mut Model, p: &Placed, fine: bool) {
    level(out, p, [0.0, 0.5], [0.0, 1.0], 0.012, swatch::ASPHALT);
    level(
        out,
        p,
        [0.5, LINK_U],
        [LINK_V, GABLED_V],
        0.012,
        swatch::ASPHALT,
    );
    tall_hall(out, p, fine);
    link(out, p, fine);
    gabled_end(out, p, fine);
    loading_ramp(out, p);
}

/// The tall flat-roofed hall at the south end.
fn tall_hall(out: &mut Model, p: &Placed, fine: bool) {
    let (u, v) = ([0.5, 1.0], [0.0, LINK_V]);
    let shell = [u, v, [0.0, HALL_ROOF]];
    for side in [Face::Front, Face::Back, Face::Low, Face::High] {
        let mut patches = Vec::new();
        window_row(&mut patches, fine, 3, [0.68, 0.82]);
        if matches!(side, Face::Front | Face::Low) {
            patches.push(Patch::new([0.33, 0.0, 0.67, 0.4], swatch::NAVY_GREY));
        }
        painted(out, p, shell, side, p.wall, &patches);
    }
    level(out, p, u, v, HALL_ROOF, p.roof);
    let (t, coping) = ([HALL_ROOF, 1.0], p.wall.darker(0.2));
    solid_block(out, p, [0.97, 1.0], v, t, coping);
    solid_block(out, p, [0.5, 0.53], v, t, coping);
    solid_block(out, p, [0.53, 0.97], [0.0, 0.015], t, coping);
    solid_block(out, p, [0.53, 0.97], [LINK_V - 0.015, LINK_V], t, coping);
    solid_block(
        out,
        p,
        [0.66, 0.86],
        [0.1, 0.24],
        [HALL_ROOF, 0.99],
        swatch::CHROME,
    );
}

/// The low flat-roofed link between the two taller buildings.
fn link(out: &mut Model, p: &Placed, fine: bool) {
    let (u, v) = ([LINK_U, 0.97], [LINK_V, GABLED_V]);
    let shell = [u, v, [0.0, LINK_ROOF]];
    for side in [Face::Low, Face::High] {
        let mut patches = vec![Patch::new([0.0, 0.88, 1.0, 1.0], swatch::DARK_WOOD)];
        window_row(&mut patches, fine, 3, [0.45, 0.7]);
        painted(out, p, shell, side, swatch::OCHRE, &patches);
    }
    level(out, p, u, v, LINK_ROOF, swatch::ROOF_WOOD);
}

/// The gabled building at the north end, its ridge running east to west.
fn gabled_end(out: &mut Model, p: &Placed, fine: bool) {
    let (u, v, eave) = ([0.5, 1.0], [GABLED_V, 1.0], 0.56);
    for side in [Face::Front, Face::Back, Face::Low, Face::High] {
        let mut patches = Vec::new();
        window_row(&mut patches, fine, 2, [0.58, 0.8]);
        if matches!(side, Face::Low) {
            patches.push(Patch::new([0.35, 0.0, 0.65, 0.42], swatch::ROOF_BROWN));
        }
        painted(out, p, [u, v, [0.0, eave]], side, swatch::WALL, &patches);
    }
    gable(
        out,
        p,
        [u, v, [eave, 0.86]],
        true,
        swatch::ROOF_BROWN,
        swatch::WALL,
    );
}

/// The short solid ramp from the lot up to the link's roof.
fn loading_ramp(out: &mut Model, p: &Placed) {
    let [v0, v1] = RAMP_V;
    let (foot, head) = (0.012, LINK_ROOF);
    let slope = [
        p.at(RAMP_FOOT, v0, foot),
        p.at(LINK_U, v0, head),
        p.at(LINK_U, v1, head),
        p.at(RAMP_FOOT, v1, foot),
    ];
    out.add(
        facing(&slope, [0.0, 1.0, 0.0]),
        swatch::DARK_WOOD,
        Look::Flat,
    );
    for (v, way) in [(v0, 0.0), (v1, 1.0)] {
        let side = [
            p.at(RAMP_FOOT, v, foot),
            p.at(LINK_U, v, 0.0),
            p.at(LINK_U, v, head),
        ];
        let face = p.toward([0.5, 0.5, 0.0], [0.5, way, 0.0]);
        out.add(facing(&side, face), swatch::OCHRE, Look::Flat);
    }
}

/// The control tower's middle.
const TOWER: [f32; 2] = [0.5, 0.91];

fn apron(out: &mut Model, p: &Placed, fine: bool) {
    level(out, p, [0.0, 1.0], [0.0, 1.0], 0.008, swatch::ASPHALT);

    // The low building, south-east.
    let (u, v) = ([0.03, 0.48], [0.03, 0.56]);
    let shell = [u, v, [0.0, 0.4]];
    for side in [Face::Front, Face::Back, Face::Low, Face::High] {
        let long = matches!(side, Face::Low | Face::High);
        let mut patches = vec![Patch::new([0.0, 0.86, 1.0, 1.0], swatch::RED)];
        if fine {
            let n: u8 = if long { 8 } else { 3 };
            for k in 0..n {
                let w = 0.92 / f32::from(n);
                let s = 0.04 + w * f32::from(k);
                patches.push(window([s + 0.15 * w, 0.36, s + 0.85 * w, 0.68]));
            }
        } else {
            patches.push(window([0.06, 0.36, 0.94, 0.68]));
        }
        if matches!(side, Face::Back | Face::High) {
            patches.push(Patch::new([0.42, 0.0, 0.58, 0.3], swatch::NAVY_GREY));
        }
        painted(out, p, shell, side, p.wall, &patches);
    }
    level(out, p, u, v, 0.4, p.roof);
    for (vs, top) in [
        ([0.1, 0.19], 0.48),
        ([0.27, 0.32], 0.45),
        ([0.4, 0.5], 0.47),
    ] {
        solid_block(out, p, [0.14, 0.34], vs, [0.4, top], swatch::CHROME);
    }

    // The tower at the north end: a tapered shaft, a flared glass cab, a cap and a mast.
    let facets = if fine { 8 } else { 6 };
    let ring = |half: f32, t: [f32; 2]| {
        let [w, _, l] = p.bounds.size();
        let half_v = half * w / l;
        corners(
            p,
            [TOWER[0] - half, TOWER[0] + half],
            [TOWER[1] - half_v, TOWER[1] + half_v],
            t,
        )
    };
    let parts = [
        (0.075, [1.0, 0.72], [0.008, 0.66], swatch::WALL),
        (0.105, [0.64, 1.0], [0.66, 0.71], swatch::CHROME),
        (0.1, [0.78, 1.0], [0.71, 0.83], swatch::GLASS),
        (0.11, [1.0, 0.45], [0.83, 0.89], swatch::RED),
        (0.012, [1.0, 0.5], [0.89, 1.0], swatch::WHITE),
    ];
    for (half, [r0, r1], t, colour) in parts {
        let (lo, hi) = ring(half, t);
        let part = Solid::cone(r0, r1, 1.0, facets).fit(lo, hi);
        out.add(part, colour, Look::Gouraud);
    }
    if fine {
        // Taxi lines: from the building north, then across to the tower's foot.
        for k in 0..6u8 {
            let v = 0.59 + 0.045 * f32::from(k);
            ground_rect(out, p, 0.008, [0.25, 0.27], [v, v + 0.028], swatch::GOLD);
        }
        ground_rect(out, p, 0.008, [0.25, 0.4], [0.865, 0.875], swatch::GOLD);
        for k in 0..9u8 {
            let v = 0.05 + 0.095 * f32::from(k);
            ground_rect(out, p, 0.008, [0.72, 0.745], [v, v + 0.055], swatch::WHITE);
        }
    }
}

/// An upright quad facing the front, `v` back from it.
fn front_quad(out: &mut Model, p: &Placed, u: [f32; 2], v: f32, t: [f32; 2], colour: Colour) {
    let ring = [
        p.at(u[0], v, t[0]),
        p.at(u[1], v, t[0]),
        p.at(u[1], v, t[1]),
        p.at(u[0], v, t[1]),
    ];
    let way = p.toward([0.5, 0.5, 0.0], [0.5, 0.0, 0.0]);
    out.add(facing(&ring, way), colour, Look::Flat);
}

/// The goods' colours.
const GOODS: [Colour; 9] = [
    swatch::RED,
    swatch::YELLOW,
    swatch::GREEN,
    swatch::BLUE,
    swatch::WHITE,
    swatch::BRICK,
    swatch::GOLD,
    swatch::DARK_BLUE,
    swatch::WOOD,
];
/// The goods' widths and heights, each a share of its slot and of its shelf.
const SIZES: [[f32; 2]; 7] = [
    [0.8, 0.7],
    [0.55, 0.95],
    [0.9, 0.5],
    [0.7, 0.85],
    [0.45, 0.65],
    [0.85, 0.9],
    [0.6, 0.45],
];

/// A shelf's goods: `n` unlike ones over `u`, standing on `t` and at most `height` tall.
#[derive(Clone, Copy, Debug)]
struct Stock {
    u: [f32; 2],
    t: f32,
    height: f32,
    n: u8,
}

/// Draws `stock` at `v`; `row` shifts which goods it gets.
fn goods(out: &mut Model, p: &Placed, v: f32, stock: Stock, row: u8) {
    let Stock { u, t, height, n } = stock;
    let slot = (u[1] - u[0]) / f32::from(n);
    let first = 4 * usize::from(row);
    let colours = GOODS.iter().cycle().skip(first * 2 + usize::from(row));
    let sizes = SIZES.iter().cycle().skip(first * 3);
    for ((k, &colour), &[w, h]) in (0..n).zip(colours.step_by(2)).zip(sizes.step_by(3)) {
        let at = u[0] + slot * f32::from(k);
        front_quad(out, p, [at, at + slot * w], v, [t, t + height * h], colour);
    }
}

/// The news-stand's open front: where its booth begins.
const BOOTH: f32 = 0.34;

fn news_stand(out: &mut Model, p: &Placed, fine: bool) {
    let wall = p.wall.darker(0.3);
    let (head, top) = (0.76, 1.0);
    solid_block(out, p, [0.0, 1.0], [0.25, 1.0], [0.0, 0.03], swatch::GREY);
    solid_block(out, p, [0.0, 1.0], [0.9, 1.0], [0.03, head], wall);
    for u in [[0.0, 0.04], [0.96, 1.0]] {
        solid_block(out, p, u, [BOOTH, 0.9], [0.03, head], wall);
    }
    // The head board over the opening, with marks of our own, and its pale roof.
    let board = [[0.0, 1.0], [BOOTH, 1.0], [head, top]];
    let cap = top - 0.03;
    let behind = [BOOTH, 1.0];
    solid_block(out, p, board[0], behind, [head, cap], swatch::DARK_RED);
    solid_block(out, p, board[0], behind, [cap, top], swatch::WALL);
    if let Some(face) = wall_face(p, board[0], board[1], board[2], Face::Front) {
        let mut patches = Vec::new();
        for k in 0..5u8 {
            let s = 0.1 + 0.18 * f32::from(k);
            let rect = [s, 0.3, s + 0.08, 0.92];
            if fine {
                let mark = if k % 2 == 0 {
                    Symbol::Star
                } else {
                    Symbol::Cup
                };
                patches.extend(symbols(mark, 1, swatch::GOLD, rect, face.size()));
            } else {
                patches.push(Patch::new(rect, swatch::GOLD));
            }
        }
        face_marks(out, &face, swatch::DARK_RED, &patches);
        out.push(awning(
            &face,
            [0.0, 1.0],
            0.16,
            face_depth(p, BOOTH),
            0.2,
            &[swatch::RED, swatch::WHITE],
            if fine { 9 } else { 5 },
        ));
    }

    // Three stocked shelves on the back wall.
    let n: u8 = if fine { 14 } else { 7 };
    for (row, t) in (0u8..).zip([0.27, 0.44, 0.61]) {
        solid_block(
            out,
            p,
            [0.04, 0.96],
            [0.8, 0.9],
            [t - 0.025, t],
            swatch::WOOD,
        );
        let stock = Stock {
            u: [0.06, 0.95],
            t,
            height: 0.13,
            n,
        };
        goods(out, p, 0.82, stock, row);
    }
    // Sloped racks of papers either side of the counter.
    let way = p.toward([0.5, 0.5, 0.0], [0.5, 0.0, 1.0]);
    for u in [[0.05, 0.38], [0.62, 0.95]] {
        let rack = |u: [f32; 2], s: [f32; 2], lift: f32| {
            let at = |s: f32| (0.12 + 0.3 * s, 0.05 + 0.19 * s + lift);
            let ((v0, t0), (v1, t1)) = (at(s[0]), at(s[1]));
            [
                p.at(u[0], v0, t0),
                p.at(u[1], v0, t0),
                p.at(u[1], v1, t1),
                p.at(u[0], v1, t1),
            ]
        };
        out.add(
            facing(&rack(u, [0.0, 1.0], 0.0), way),
            swatch::DARK_WOOD,
            Look::Flat,
        );
        let n: u8 = if fine { 4 } else { 2 };
        let slot = (u[1] - u[0]) / f32::from(n);
        for (row, s) in [[0.08, 0.46], [0.54, 0.92]].into_iter().enumerate() {
            let colours = GOODS.iter().cycle().skip(row * 3 + 1).step_by(2);
            for (k, &colour) in (0..n).zip(colours) {
                let at = u[0] + slot * f32::from(k);
                let sheet = rack([at + 0.15 * slot, at + 0.85 * slot], s, 0.006);
                out.add(facing(&sheet, way), colour, Look::Flat);
            }
        }
        solid_block(out, p, u, [0.42, 0.45], [0.03, 0.24], swatch::DARK_WOOD);
    }
    // The counter between them, with a stack of papers and jars.
    solid_block(out, p, [0.4, 0.6], [0.28, 0.46], [0.03, 0.2], swatch::WOOD);
    solid_block(
        out,
        p,
        [0.42, 0.49],
        [0.3, 0.42],
        [0.2, 0.24],
        swatch::WHITE,
    );
    let jars = Stock {
        u: [0.5, 0.59],
        t: 0.2,
        height: 0.07,
        n: 3,
    };
    goods(out, p, 0.36, jars, 3);
}

#[cfg(test)]
mod tests {
    use super::super::{Building, KindParams};
    use super::*;
    use crate::recipe::{Recipe as _, Site, budget};
    use crate::testing::{CheckOpts, RecipeCase, check_recipe, check_rows, toml_row};
    use stunt_core::world::OpenModelMesh;

    const PHARMACY: &str = r#"{ kind = "pharmacy", front = "n" }"#;
    const GAS_STATION: &str = r#"{ kind = "gas_station", front = "w" }"#;
    const WORKS_YARD: &str = r#"{ kind = "works_yard" }"#;

    const INDUSTRY: &str = r#"{ kind = "industrial_block", front = "s" }"#;
    const RAMP_HALL: &str = r#"{ kind = "ramp_hall", front = "s" }"#;
    const TOWER_YARD: &str = r#"{ kind = "tower_yard", front = "s" }"#;
    const NEWSSTAND: &str = r#"{ kind = "shopfront", front = "n", features = ["open_front"] }"#;

    /// A row's id, params, box and `(tris, near)`.
    type Row = (&'static str, &'static str, [f32; 3], (u32, u32));

    const ROWS: [Row; 11] = [
        ("0x0359", PHARMACY, [2.0, 3.0, 4.0], (14, 0)),
        ("0x035A", PHARMACY, [1.96, 2.19, 4.39], (74, 1)),
        ("0x03CD", GAS_STATION, [3.66, 1.46, 2.44], (90, 1)),
        ("0x06FA", WORKS_YARD, [12.0, 3.0, 12.0], (78, 1)),
        ("0x06FB", WORKS_YARD, [12.0, 3.0, 12.0], (39, 0)),
        ("0x02C7", INDUSTRY, [36.09, 3.0, 36.09], (44, 0)),
        ("0x02D6", INDUSTRY, [36.09, 4.0, 36.09], (158, 35)),
        ("0x06FE", RAMP_HALL, [8.0, 3.0, 12.0], (54, 1)),
        ("0x06FF", RAMP_HALL, [8.0, 3.0, 12.0], (36, 0)),
        ("0x4085", TOWER_YARD, [32.22, 9.27, 54.69], (66, 0)),
        ("0x404C", NEWSSTAND, [3.2, 1.5, 0.86], (235, 0)),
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
        // These suit only their own rows' boxes, not made-up ones.
        let true_size = ["0x4085"];
        let case = |id, text| RecipeCase {
            label: id,
            params: toml_row(text).try_into().unwrap(),
            toml: text,
            flat: false,
        };
        let opts = CheckOpts {
            fit: Building::FIT,
            closed_solids: false,
            allow_empty: false,
        };
        let made_up: Vec<Row> = ROWS
            .into_iter()
            .filter(|r| !true_size.contains(&r.0))
            .collect();
        check_recipe::<Building>(
            &made_up
                .iter()
                .map(|&(id, text, _, _)| case(id, text))
                .collect::<Vec<_>>(),
            &made_up.iter().map(|r| r.3).collect::<Vec<_>>(),
            opts,
        );
        for (id, text, size, budgets) in ROWS.into_iter().filter(|r| true_size.contains(&r.0)) {
            check_rows::<Building>(&[(case(id, text), &[(size, budgets)])], opts);
        }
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

    /// Whether `t` lies over the plan `[u0, v0, u1, v1]`.
    fn within(t: &Tri, [u0, v0, u1, v1]: [f32; 4]) -> bool {
        let e = 1e-3;
        t.0[0] >= u0 - e && t.1[0] <= u1 + e && t.0[2] >= v0 - e && t.1[2] <= v1 + e
    }

    /// The triangles of `mesh` that reach above the ground features.
    fn roofs(mesh: &[Tri]) -> impl Iterator<Item = &Tri> {
        mesh.iter().filter(|t| t.1[1] > 0.2)
    }

    /// A grid over the plan is mostly built on, at many heights, in many colours.
    #[test]
    fn the_industrial_block_is_packed_with_unlike_buildings() {
        for id in ["0x02C7", "0x02D6"] {
            let mesh = tris(id);
            let cells: Vec<[f32; 2]> = (0..20)
                .flat_map(|i| (0..20).map(move |j| [i, j]))
                .map(|c: [u8; 2]| c.map(|k| (f32::from(k) + 0.5) / 20.0))
                .collect();
            let built = cells
                .iter()
                .filter(|c| {
                    roofs(&mesh).any(|t| {
                        t.0[0] <= c[0] && t.1[0] >= c[0] && t.0[2] <= c[1] && t.1[2] >= c[1]
                    })
                })
                .count();
            assert!(built > 260, "{id}: only {built} of 400 cells are built on");
            let mut heights: Vec<u8> = Vec::new();
            let mut colours: Vec<[u8; 3]> = Vec::new();
            for t in roofs(&mesh) {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "0..=20"
                )]
                heights.push((t.1[1] * 20.0).round() as u8);
                colours.push(t.2);
            }
            heights.sort_unstable();
            heights.dedup();
            colours.sort_unstable();
            colours.dedup();
            assert!(heights.len() >= 6, "{id}: {heights:?}");
            assert!(colours.len() >= 8, "{id}: {colours:?}");
        }
    }

    /// `+x` is west and `+z` north.
    #[test]
    fn three_joined_buildings_of_unlike_heights_and_colours_line_the_west_half() {
        for id in ["0x06FE", "0x06FF"] {
            let mesh = tris(id);
            let walls = [
                (swatch::BRICK, [0.0, LINK_V], [HALL_ROOF, HALL_ROOF]),
                (swatch::OCHRE, [LINK_V, GABLED_V], [0.36, LINK_ROOF]),
                (swatch::WALL, [GABLED_V, 1.0], [0.5, 0.9]),
            ];
            for (wall, [v0, v1], [lo, hi]) in walls {
                let own: Vec<&Tri> = mesh
                    .iter()
                    .filter(|t| t.2 == wall.0 && t.0[0] >= 0.5 - 1e-3)
                    .collect();
                assert!(!own.is_empty(), "{id}: no {wall:?} building");
                let from = own.iter().map(|t| t.0[2]).fold(1.0, f32::min);
                let to = own.iter().map(|t| t.1[2]).fold(0.0, f32::max);
                let top = own.iter().map(|t| t.1[1]).fold(0.0, f32::max);
                assert!(
                    (from - v0).abs() < 0.02 && (to - v1).abs() < 0.02,
                    "{id} {wall:?}: {from}..{to}"
                );
                assert!(
                    (lo - 0.01..=hi + 0.01).contains(&top),
                    "{id} {wall:?}: {top}"
                );
            }
            let ridge = mesh
                .iter()
                .any(|t| t.2 == swatch::ROOF_BROWN.0 && t.1[1] > 0.8 && t.0[2] >= GABLED_V - 0.01);
            assert!(ridge, "{id}: no gable at the north end");
        }
    }

    /// The ramp climbs west across the lot, north of its middle, to the link's roof.
    #[test]
    fn a_short_ramp_climbs_from_the_lot_to_the_links_roof() {
        for id in ["0x06FE", "0x06FF"] {
            let mesh = tris(id);
            let slope: Vec<&Tri> = mesh
                .iter()
                .filter(|t| t.2 == swatch::DARK_WOOD.0 && t.0[0] < 0.5)
                .collect();
            assert!(!slope.is_empty(), "{id}: no ramp");
            let plan = [0.2, 0.5, LINK_U, 0.7];
            assert!(slope.iter().all(|t| within(t, plan)), "{id}");
            let foot = slope.iter().any(|t| t.0[0] < 0.26 && t.0[1] < 0.02);
            let head = slope
                .iter()
                .any(|t| t.1[0] > LINK_U - 0.01 && (t.1[1] - LINK_ROOF).abs() < 0.01);
            assert!(foot && head, "{id}: it climbs the wrong way");
            let stray = mesh
                .iter()
                .find(|t| t.1[1] > 0.05 && t.0[0] < 0.49 && !within(t, plan));
            assert!(stray.is_none(), "{id}: {stray:?} stands on the lot");
        }
    }

    /// `+x` is west and `+z` north.
    #[test]
    fn the_tower_stands_north_of_a_low_south_east_building_on_asphalt() {
        let mesh = tris("0x4085");
        let (tower, low): (Vec<&Tri>, Vec<&Tri>) = mesh
            .iter()
            .filter(|t| t.1[1] > 0.05)
            .partition(|t| t.0[2] > 0.8);
        assert!(tower.iter().any(|t| t.1[1] > 0.99), "no tower");
        assert!(!low.is_empty(), "no building");
        let stray = low
            .iter()
            .find(|t| !within(t, [0.0, 0.0, 0.5, 0.6]) || t.1[1] > 0.55);
        assert!(stray.is_none(), "{stray:?}");
        let asphalt: f32 = mesh
            .iter()
            .filter(|t| t.1[1] < 0.02 && t.2 == swatch::ASPHALT.0)
            .map(|t| (t.1[0] - t.0[0]) * (t.1[2] - t.0[2]) / 2.0)
            .sum();
        assert!((asphalt - 1.0).abs() < 0.01, "{asphalt}");
    }

    /// The front is `+z`.
    #[test]
    fn the_news_stand_opens_to_a_striped_awning_over_stocked_shelves() {
        let mesh = tris("0x404C");
        for ink in [swatch::RED, swatch::WHITE] {
            assert!(
                mesh.iter()
                    .any(|t| t.2 == ink.0 && t.1[2] > 0.99 && t.0[1] > 0.5),
                "no awning stripe reaches the front"
            );
        }
        let shut = mesh
            .iter()
            // Wide faces only: the booth's side walls are thin.
            .find(|t| {
                t.0[2] > 0.5 && t.1[0] - t.0[0] > 0.2 && t.0[1] < 0.2 && t.1[1] > 0.6
            });
        assert!(shut.is_none(), "{shut:?} closes the front");
        let mut colours: Vec<[u8; 3]> = mesh
            .iter()
            .filter(|t| t.0[2] > 0.13 && t.1[2] < 0.25 && t.0[1] > 0.2 && t.1[1] < 0.76)
            .map(|t| t.2)
            .collect();
        colours.sort_unstable();
        colours.dedup();
        assert!(colours.len() >= 8, "{colours:?}");
    }
}
