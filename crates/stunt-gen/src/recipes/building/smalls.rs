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
use crate::solid::{Face as Tri, Solid, facing};
use crate::space::FaceFrame;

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
    // lighter door with a moon and star cut-out, two hinges and a latch.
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
        for t in [0.18, 0.5] {
            leaf.push(Patch::new([0.0, t, 0.15, t + 0.05], swatch::BLACK));
        }
        leaf.push(Patch::new([0.76, 0.4, 0.92, 0.46], swatch::CHROME));
    }
    painted(out, p, [jamb, v, t], Face::Front, door, &leaf);
    if fine {
        moon_and_star(out, p, jamb, v[0] - 0.008, 0.7 * t[1]);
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

/// The moon and star cut through the door: a faceted crescent opening to the latch side with a
/// five-pointed star by its upper horn, just proud of the leaf, between `jamb` at depth `v`
/// with the moon's middle at height `t`.
fn moon_and_star(out: &mut Model, p: &Placed, jamb: [f32; 2], v: f32, t: f32) {
    // The outer and inner edges, in the moon's radius from its middle.
    const OUTER: [[f32; 2]; 7] = [
        [0.6, 0.8],
        [0.0, 1.0],
        [-0.71, 0.71],
        [-1.0, 0.0],
        [-0.71, -0.71],
        [0.0, -1.0],
        [0.6, -0.8],
    ];
    const INNER: [[f32; 2]; 7] = [
        [0.6, 0.8],
        [0.02, 0.68],
        [-0.36, 0.45],
        [-0.5, 0.0],
        [-0.36, -0.45],
        [0.02, -0.68],
        [0.6, -0.8],
    ];
    let (a, b) = (p.at(jamb[0], v, t), p.at(jamb[1], v, t));
    let width = (b[0] - a[0]).hypot(b[2] - a[2]);
    let radius = 0.36 * width;
    let mid = f32::midpoint(jamb[0], jamb[1]);
    // Shares of the box for a metre along the wall and a metre up.
    let along = (jamb[1] - jamb[0]) / width;
    let up = 1.0 / (p.at(mid, v, 1.0)[1] - p.at(mid, v, 0.0)[1]);
    let at = |[x, y]: [f32; 2]| p.at(mid + (x - 0.25) * radius * along, v, t + y * radius * up);
    let front = p.toward([0.5, 0.5, 0.0], [0.5, 0.0, 0.0]);
    let ink = swatch::BLACK;
    for (o, i) in OUTER.windows(2).zip(INNER.windows(2)) {
        let (&[a, b], &[c, d]) = (o, i) else { continue };
        let ring = [at(a), at(b), at(d), at(c)];
        out.add(facing(&ring, front), ink, Look::Flat);
    }
    let centre = [0.62, 0.25];
    let point = |k: u8| {
        let turn = std::f32::consts::TAU * (f32::from(k) / 10.0 + 0.25);
        let r = if k.is_multiple_of(2) { 0.5 } else { 0.21 };
        [centre[0] + r * turn.cos(), centre[1] + r * turn.sin()]
    };
    for k in 0..10u8 {
        let ring = [at(centre), at(point(k)), at(point(k + 1))];
        out.add(facing(&ring, front), ink, Look::Flat);
    }
}

/// The barber pole on the wall beside the door: red, white and blue spiral stripes round an
/// upright cylinder between metal collars, under a small dome, on a bracket at each end.
fn barber_pole(out: &mut Model, p: &Placed, fine: bool) {
    let (u, v) = (0.048, SALON_FRONT - 0.075);
    let [cx, _, cz] = p.at(u, v, 0.0);
    let (left, right) = (p.at(0.0, v, 0.0), p.at(1.0, v, 0.0));
    let radius = 0.03 * (right[0] - left[0]).hypot(right[2] - left[2]);
    let height = |t: f32| p.at(u, v, t)[1];
    let (y0, y1) = (height(0.14), height(0.53));
    let sides: u8 = if fine { 5 } else { 4 };
    let ring = |k: u8, y: f32| {
        let turn = std::f32::consts::TAU * f32::from(k) / f32::from(sides);
        [cx + radius * turn.cos(), y, cz + radius * turn.sin()]
    };

    // The stripes: bands a quarter of a turn's climb tall, running red, white, blue, white.
    let turns = 1.5;
    let band = (y1 - y0) / (4.0 * turns);
    let climb = 4.0 * band / f32::from(sides);
    let inks = [swatch::RED, swatch::WHITE, swatch::BLUE, swatch::WHITE];
    let mut stripes = [Solid::default(), Solid::default(), Solid::default()];
    for j in 0..10u8 {
        let base = y0 + (f32::from(j) - 4.0) * band;
        let [red, white, blue] = &mut stripes;
        let stripe = match j % 4 {
            0 => red,
            2 => blue,
            _ => white,
        };
        for k in 0..sides {
            let low = [base + climb * f32::from(k), base + climb * f32::from(k + 1)];
            let [a, b] = low.map(|y| y.clamp(y0, y1));
            let [d, c] = low.map(|y| (y + band).clamp(y0, y1));
            let [p0, p1, p2, p3] = [ring(k, a), ring(k + 1, b), ring(k + 1, c), ring(k, d)];
            for (tri, tall) in [
                ([p0, p3, p2], c - a > 1e-4 && d - a > 1e-4),
                ([p0, p2, p1], c - b > 1e-4),
            ] {
                if tall {
                    let v = tri.map(|point| vertex(stripe, point));
                    stripe.faces.push(Tri { v, smooth: true });
                }
            }
        }
    }
    for (stripe, ink) in stripes.into_iter().zip(inks.into_iter().take(3)) {
        out.add(stripe, ink, Look::Gouraud);
    }

    // The collars and the dome, a little wider than the glass.
    let metal = swatch::CHROME;
    let wide = radius * 1.3;
    let mut collar = |lo: f32, hi: f32, top: f32| {
        let cut = Solid::cone(1.0, top, 1.0, usize::from(sides))
            .fit([cx - wide, lo, cz - wide], [cx + wide, hi, cz + wide]);
        out.add(cut, metal, Look::Gouraud);
    };
    collar(height(0.09), y0, 1.0);
    collar(y1, height(0.57), 1.0);
    collar(height(0.57), height(0.63), 0.0);
    // The arms back to the wall.
    for t in [[0.1, 0.13], [0.54, 0.56]] {
        level(
            out,
            p,
            [u - 0.008, u + 0.008],
            [v, SALON_FRONT],
            t[1],
            metal,
        );
    }
}

/// The index of `point` in `solid`, adding it if it is new.
fn vertex(solid: &mut Solid, point: [f32; 3]) -> u32 {
    let found = solid
        .verts
        .iter()
        .position(|v| v.iter().zip(point).all(|(a, b)| (a - b).abs() < 1e-5));
    let index = found.unwrap_or_else(|| {
        solid.verts.push(point);
        solid.verts.len() - 1
    });
    u32::try_from(index).unwrap_or(0)
}

/// Open scissors of our own in the middle of `face`: two tapered blades crossing over two
/// six-sided ring handles, just proud of the board.
fn scissors(out: &mut Model, face: &FaceFrame, fine: bool) {
    let [w, h] = face.size();
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    // Half the scissors' height; every point below is in this unit from the face's middle.
    let half = 0.42 * h;
    let normal = face.normal();
    let length = normal.iter().map(|c| c * c).sum::<f32>().sqrt();
    let lift = normal.map(|c| c / length);
    let at = |[x, y]: [f32; 2], proud: f32| {
        let point = face.point_at(0.5 + x * half / w, 0.5 + y * half / h);
        [
            point[0] + lift[0] * proud,
            point[1] + lift[1] * proud,
            point[2] + lift[2] * proud,
        ]
    };
    let ink = swatch::WHITE;
    let mut quad = |ring: [[f32; 2]; 4], proud: f32, colour: Colour| {
        let ring = ring.map(|c| at(c, proud));
        out.add(facing(&ring, normal), colour, Look::Flat);
    };
    for m in [-1.0, 1.0] {
        // A blade from over one handle to the far tip.
        quad(
            [
                [m * 0.55, -0.34],
                [m * 0.28, -0.42],
                [-m * 0.62, 1.0],
                [-m * 0.42, 0.82],
            ],
            0.012,
            ink,
        );
        let sides: u8 = if fine { 6 } else { 4 };
        let spoke = |k: u8, r: f32| {
            let turn = std::f32::consts::TAU * f32::from(k) / f32::from(sides);
            [m * 0.6 + r * turn.cos(), -0.6 + r * turn.sin()]
        };
        for k in 0..sides {
            quad(
                [
                    spoke(k, 0.4),
                    spoke(k + 1, 0.4),
                    spoke(k + 1, 0.22),
                    spoke(k, 0.22),
                ],
                0.012,
                ink,
            );
        }
    }
    // The pivot where the blades cross.
    quad(
        [[0.0, 0.3], [0.09, 0.21], [0.0, 0.12], [-0.09, 0.21]],
        0.018,
        TEAL,
    );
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
        Patch::new([0.11, 0.0, 0.28, 0.74], frame),
        window([0.135, 0.1, 0.255, 0.68]),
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
            [0.1, 0.98],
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
        out.push(paint(&face, TEAL, &[]));
        scissors(out, &face, fine);
    }
    for side in [Face::Back, Face::Low, Face::High] {
        painted(out, p, board, side, TEAL, &[]);
    }
    level(out, p, board[0], board[1], 1.0, TEAL.darker(0.2));

    barber_pole(out, p, fine);
}
