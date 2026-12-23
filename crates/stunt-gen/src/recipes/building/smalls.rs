//! Small authored buildings (#3084): a board outhouse and a hair salon.
//!
//! Each piece is a [`Trim`] drawn in its mass's box, in shares of that box: `u` along the front,
//! `v` back from it and `t` up. The coarse form (`fine` false) is the same layout with fewer
//! small pieces.

use super::lots::{Face, face_depth, gable, level, painted, solid_block, wall_face, window};
use super::trim::{Placed, Trim};
use super::{BuildingParams, Frame, Mass};
use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::{Patch, paint};
use crate::parts::front::awning;
use crate::parts::symbol::{Symbol, symbols};
use crate::solid::facing;

/// One small authored building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A narrow board hut with a steep wide-eaved gable.
    Outhouse,
    /// A low cream shop with a striped awning, a scissors board and a barber pole.
    Salon,
}

/// Cream render for the salon's box.
const CREAM: Colour = Colour::rgb(242, 230, 200);
/// Teal paint for the salon's awning and board.
const TEAL: Colour = Colour::rgb(0, 160, 128);

/// An outhouse: a narrow board hut under a steep gable.
pub(super) fn outhouse(f: Frame) -> BuildingParams {
    whole(f, Piece::Outhouse, swatch::WOOD, swatch::ROOF_WOOD)
}

/// A salon: a low cream box with a shopfront, an awning and a pole.
pub(super) fn salon(f: Frame) -> BuildingParams {
    whole(f, Piece::Salon, CREAM, swatch::GREY)
}

fn whole(f: Frame, only: Piece, wall: Colour, roof: Colour) -> BuildingParams {
    BuildingParams::authored(
        wall,
        f.front,
        vec![Mass {
            rect: f.rect([0.0, 0.0, 1.0, 1.0]),
            h: 1.0,
            trim: Some(Trim::Small(only)),
            ..Mass::default()
        }],
    )
    .with_roof_colour(roof)
}

/// The model of `piece` at `p`.
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::Outhouse => hut(&mut out, p, fine),
        Piece::Salon => shop(&mut out, p, fine),
    }
    out
}

/// The outhouse's wall top, a share of its box.
const EAVE: f32 = 0.62;
/// The outhouse's walls, inset from the box on every side so the roof overhangs them.
const SHELL: [[f32; 2]; 3] = [[0.16, 0.84], [0.16, 0.84], [0.0, EAVE]];
/// The outhouse door's sides, shares of its front wall.
const DOOR: [f32; 2] = [0.34, 0.66];

fn hut(out: &mut Model, p: &Placed, fine: bool) {
    let wood = p.wall;
    let dark = wood.darker(0.3);
    let door = wood.lighter(0.35);

    // The front in three panels, so the door's marks do not split the battens beside it: a
    // lighter door with a crescent cut-out, two hinges and a latch.
    let [u, v, t] = SHELL;
    let jamb = [
        u[0] + DOOR[0] * (u[1] - u[0]),
        u[0] + DOOR[1] * (u[1] - u[0]),
    ];
    for panel in [[u[0], jamb[0]], [jamb[1], u[1]]] {
        let mut patches = Vec::new();
        if fine {
            for s in [0.18, 0.62] {
                patches.push(Patch::new([s, 0.0, s + 0.2, 1.0], dark));
            }
        }
        painted(out, p, [panel, v, t], Face::Front, wood, &patches);
    }
    let mut leaf = vec![Patch::new([0.0, 0.88, 1.0, 1.0], wood)];
    if fine {
        for t in [0.18, 0.62] {
            leaf.push(Patch::new([0.0, t, 0.15, t + 0.05], swatch::BLACK));
        }
        leaf.push(Patch::new([0.76, 0.4, 0.92, 0.46], swatch::CHROME));
    }
    painted(out, p, [jamb, v, t], Face::Front, door, &leaf);
    if fine {
        crescent(out, p, jamb, v[0] - 0.008, 0.68 * t[1]);
    }

    // The sides: battens and a small vent slot high up. The back keeps its battens.
    for side in [Face::Low, Face::High] {
        let mut patches = Vec::new();
        if fine {
            for s in [0.08, 0.3, 0.52, 0.74] {
                patches.push(Patch::new([s, 0.0, s + 0.09, 1.0], dark));
            }
            patches.push(Patch::new([0.32, 0.8, 0.68, 0.89], dark.darker(0.3)));
        }
        painted(out, p, SHELL, side, wood, &patches);
    }
    let mut back = Vec::new();
    if fine {
        for s in [0.12, 0.34, 0.56, 0.78] {
            back.push(Patch::new([s, 0.0, s + 0.08, 1.0], dark));
        }
    }
    painted(out, p, SHELL, Face::Back, wood, &back);

    // A plank step at the door.
    solid_block(
        out,
        p,
        [0.34, 0.66],
        [0.02, 0.16],
        [0.0, 0.07],
        door.darker(0.15),
    );
    if fine {
        for v in [0.07, 0.115] {
            solid_block(out, p, [0.34, 0.66], [v, v + 0.015], [0.07, 0.085], dark);
        }
    }

    // A thin grey vent pipe with a cap at a back corner, reaching the top of the box.
    solid_block(
        out,
        p,
        [0.855, 0.895],
        [0.855, 0.895],
        [0.0, 0.93],
        swatch::GREY,
    );
    solid_block(
        out,
        p,
        [0.84, 0.91],
        [0.84, 0.91],
        [0.93, 1.0],
        swatch::GREY.darker(0.25),
    );

    // The steep gable over the whole box, its ridge running front to back.
    gable(
        out,
        p,
        [[0.0, 1.0], [0.0, 1.0], [EAVE, 1.0]],
        false,
        p.roof,
        wood,
    );
}

/// The crescent cut through the door: a faceted moon just proud of the leaf, horns toward
/// the hinges, between `jamb` at depth `v` with its middle at height `t`.
fn crescent(out: &mut Model, p: &Placed, jamb: [f32; 2], v: f32, t: f32) {
    // Outer and inner arcs, as shares of the door's width from its middle and of the box's
    // height from `t`.
    const OUTER: [[f32; 2]; 6] = [
        [-0.04, 0.085],
        [0.12, 0.065],
        [0.22, 0.025],
        [0.22, -0.025],
        [0.12, -0.065],
        [-0.04, -0.085],
    ];
    const INNER: [[f32; 2]; 6] = [
        [-0.04, 0.085],
        [0.04, 0.045],
        [0.08, 0.015],
        [0.08, -0.015],
        [0.04, -0.045],
        [-0.04, -0.085],
    ];
    let mid = f32::midpoint(jamb[0], jamb[1]);
    let width = jamb[1] - jamb[0];
    let at = |[du, dt]: [f32; 2]| p.at(mid + du * 1.35 * width, v, t + dt * 0.72);
    let front = p.toward([0.5, 0.5, 0.0], [0.5, 0.0, 0.0]);
    for (o, i) in OUTER.windows(2).zip(INNER.windows(2)) {
        let (&[a, b], &[c, d]) = (o, i) else { continue };
        let ring = [at(a), at(b), at(d), at(c)];
        out.add(facing(&ring, front), swatch::BLACK, Look::Flat);
    }
}

/// The salon's walls' top, a share of its box; the board above it reaches the box's top.
const SALON_EAVE: f32 = 0.68;
/// The salon's front wall, set back from the box's front by the awning's depth.
const SALON_FRONT: f32 = 0.18;

fn shop(out: &mut Model, p: &Placed, fine: bool) {
    let shell = [[0.0, 1.0], [SALON_FRONT, 1.0], [0.0, SALON_EAVE]];
    let frame = swatch::WHITE;

    // The front: a glazed door at the low-`u` end, then two wide display windows.
    let front = vec![
        Patch::new([0.03, 0.0, 0.23, 0.74], frame),
        window([0.06, 0.1, 0.2, 0.68]),
        Patch::new([0.3, 0.14, 0.6, 0.7], frame),
        window([0.32, 0.16, 0.58, 0.68]),
        Patch::new([0.6, 0.14, 0.91, 0.7], frame),
        window([0.62, 0.16, 0.89, 0.68]),
        Patch::new([0.0, 0.0, 1.0, 0.06], TEAL),
    ];
    painted(out, p, shell, Face::Front, p.wall, &front);
    for side in [Face::Low, Face::High, Face::Back] {
        let mut patches = vec![Patch::new([0.0, 0.0, 1.0, 0.06], TEAL)];
        if fine {
            patches.push(window([0.3, 0.3, 0.7, 0.66]));
        } else {
            patches.push(window([0.15, 0.3, 0.85, 0.66]));
        }
        painted(out, p, shell, side, p.wall, &patches);
    }

    // The flat roof, at the walls' top.
    level(out, p, [0.0, 1.0], [SALON_FRONT, 1.0], SALON_EAVE, p.roof);

    // The teal and white striped awning along the front, hung below the board.
    if let Some(face) = wall_face(p, shell[0], shell[1], shell[2], Face::Front) {
        let depth = face_depth(p, SALON_FRONT);
        out.push(awning(
            &face,
            [0.03, 0.97],
            0.84,
            depth * 0.95,
            depth * 0.5,
            &[TEAL, swatch::WHITE],
            if fine { 5 } else { 3 },
        ));
    }

    // The teal board along the front wall's top, reaching the box's top, with a
    // scissors symbol of our own on its front. No words anywhere.
    let board = [
        [0.04, 0.96],
        [SALON_FRONT - 0.015, SALON_FRONT + 0.035],
        [SALON_EAVE, 1.0],
    ];
    if let Some(face) = wall_face(p, board[0], board[1], board[2], Face::Front) {
        let patches = symbols(
            Symbol::Scissors,
            1,
            swatch::WHITE,
            [0.3, 0.08, 0.7, 0.94],
            face.size(),
        );
        out.push(paint(&face, TEAL, &patches));
    }
    for side in [Face::Back, Face::Low, Face::High] {
        painted(out, p, board, side, TEAL, &[]);
    }
    level(out, p, board[0], board[1], 1.0, TEAL.darker(0.2));

    // The barber pole beside the door: a white post whose front carries red, white and
    // blue bands between dark caps.
    let pole = ([0.235, 0.28], [0.06, 0.13]);
    let top = SALON_EAVE * 0.62;
    solid_block(out, p, pole.0, pole.1, [0.0, top], swatch::WHITE);
    let bands: &[Colour] = &[swatch::BLUE, swatch::WHITE, swatch::RED];
    let n: u8 = if fine { 6 } else { 3 };
    let mut patches = vec![Patch::new([0.0, 0.0, 1.0, 0.07], swatch::BLACK)];
    for k in 0..n {
        let ink = bands
            .get(usize::from(k % 3))
            .copied()
            .unwrap_or(swatch::WHITE);
        let t0 = 0.07 + 0.86 * f32::from(k) / f32::from(n);
        let t1 = 0.07 + 0.86 * f32::from(k + 1) / f32::from(n);
        patches.push(Patch::new([0.0, t0, 1.0, t1], ink));
    }
    patches.push(Patch::new([0.0, 0.93, 1.0, 1.0], swatch::BLACK));
    let face_box = [
        [pole.0[0], pole.0[1]],
        [pole.1[0] - 0.004, pole.1[1]],
        [0.0, top],
    ];
    painted(out, p, face_box, Face::Front, swatch::WHITE, &patches);
}
