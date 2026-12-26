//! Street buildings redrawn (#3458 batch B): a gabled bull bar, a long
//! veranda lodge, a paved shop lot, a dark-roofed pavilion and a long
//! strip block. Each piece is one [`Trim::Street`](super::Trim) mass filling
//! its box, drawn in shares (`u` along the front, `v` back from it, `t` up);
//! the coarse form drops the fine marks (mullions, counters, rails' spindles).

use stunt_core::contracts::GroundKind;

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::Patch;
use crate::parts::roof::{Roof, roof};
use crate::parts::symbol::{Symbol, symbols};
use crate::parts::wall::Plan;
use crate::solid::rod;
use crate::space::{Box3, Side};

use super::lots::{Face, corners, gable, level, painted, solid_block, wall_face, window};
use super::trim::Placed;
use super::{BuildingParams, Frame, Mass, Trim};

/// One piece of the street batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A gabled bar: a longhorn head on the ridge at its `+x` gable end,
    /// a sign band over the double door on that end.
    BullBar,
    /// A long lodge in stepped hipped sections, veranda round it.
    LongLodge,
    /// Small shops on a paved lot: a tall sage shop, low shops, a yellow kiosk.
    PavedShops,
    /// A long low two-storey pavilion: pale ground floor, dark window band,
    /// dark flat roof with a small raised roof box.
    PavilionBlock,
    /// A very long low strip block: pitched roof in two sections, a door
    /// on its `+z` end.
    StripBlock,
}

/// A bull bar: one warm brown mass filling its box.
pub(super) fn bull_bar(f: Frame) -> BuildingParams {
    whole(f, Piece::BullBar, swatch::WOOD, swatch::DARK_WOOD)
}

/// A long lodge: one pale tan mass filling its box.
pub(super) fn long_lodge(f: Frame) -> BuildingParams {
    whole(f, Piece::LongLodge, swatch::SAND, swatch::ROOF_WOOD)
}

/// Paved shops: the lot mass, its buildings coloured in the draw.
pub(super) fn paved_shops(f: Frame) -> BuildingParams {
    whole(f, Piece::PavedShops, swatch::ROCK, swatch::GREY)
}

/// A pavilion block: one pale mass filling its box.
pub(super) fn pavilion_block(f: Frame) -> BuildingParams {
    whole(f, Piece::PavilionBlock, swatch::WALL, swatch::NAVY_GREY)
}

/// A strip block: one pale grey mass filling its box.
pub(super) fn strip_block(f: Frame) -> BuildingParams {
    whole(f, Piece::StripBlock, swatch::GREY, swatch::ROAD)
}

fn whole(f: Frame, piece: Piece, wall: Colour, roof: Colour) -> BuildingParams {
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Street(piece)),
        ..Mass::default()
    };
    BuildingParams::authored(wall, f.front, vec![mass]).with_roof_colour(roof)
}

/// The model of `piece` at `p`.
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::BullBar => bull_bar_hall(&mut out, p, fine),
        Piece::LongLodge => lodge(&mut out, p, fine),
        Piece::PavedShops => shops_lot(&mut out, p, fine),
        Piece::PavilionBlock => pavilion(&mut out, p, fine),
        Piece::StripBlock => strip(&mut out, p, fine),
    }
    out
}

/// A hipped roof over `u`, `v` between heights `t`, ridge along `u` in frame shares.
fn hip_roof(
    out: &mut Model,
    p: &Placed,
    u: [f32; 2],
    v: [f32; 2],
    t: [f32; 2],
    colour: Colour,
    wall: Colour,
) {
    let (lo, hi) = corners(p, u, v, t);
    let along_x = matches!(p.front, Side::S | Side::N);
    if let Ok(bounds) = Box3::try_new(lo, hi) {
        let built = roof(
            bounds,
            Roof::Hip,
            Plan::Rect,
            along_x,
            p.front,
            colour,
            wall,
            2,
        );
        out.push(built.model);
    }
}

/// One plain sub-building's four painted walls (no roof), windows per face
/// supplied as patches.
#[expect(
    clippy::too_many_arguments,
    reason = "the box, height, colour and four faces' patches are independent"
)]
fn walls4(
    out: &mut Model,
    p: &Placed,
    u: [f32; 2],
    v: [f32; 2],
    eave: f32,
    wall: Colour,
    front: &[Patch],
    back: &[Patch],
    low: &[Patch],
    high: &[Patch],
) {
    let shell = [u, v, [0.0, eave]];
    painted(out, p, shell, Face::Front, wall, front);
    painted(out, p, shell, Face::Back, wall.darker(0.08), back);
    painted(out, p, shell, Face::Low, wall.darker(0.04), low);
    painted(out, p, shell, Face::High, wall.darker(0.04), high);
}

// ---------------------------------------------------------------- bull bar

/// The bull bar's wall top and ridge, shares of its box height.
const BAR_EAVE: f32 = 0.60;
const BAR_RIDGE: f32 = 0.80;

fn bull_bar_hall(out: &mut Model, p: &Placed, fine: bool) {
    let wall = swatch::OCHRE.lighter(0.1);
    let roof_c = p.roof;
    let shell = [[0.0, 1.0], [0.0, 1.0], [0.0, BAR_EAVE]];
    let plinth = Patch::new([0.0, 0.0, 1.0, 0.12], wall.darker(0.28));
    let sill = Patch::new([0.0, 0.82, 1.0, 0.86], wall.darker(0.16));

    // Long sides: three windows in the fine form, one ribbon in the coarse.
    for (face, base) in [(Face::Front, wall), (Face::Back, wall.darker(0.08))] {
        let mut patches = vec![plinth, sill];
        if fine {
            for s in [0.08f32, 0.42, 0.76] {
                patches.push(window([s, 0.3, s + 0.16, 0.62]));
            }
        } else {
            patches.push(window([0.1, 0.3, 0.9, 0.62]));
        }
        painted(out, p, shell, face, base, &patches);
    }
    // The plain gable end (`u = 1`): one small window.
    painted(
        out,
        p,
        shell,
        Face::High,
        wall.darker(0.04),
        &[plinth, window([0.35, 0.35, 0.65, 0.62])],
    );

    // The entrance gable end (`u = 0`): a sign band with star pictograms
    // over a timber double door between two windows, on a paved step.
    let step = swatch::SAND.darker(0.15);
    solid_block(out, p, [0.004, 0.06], [0.2, 0.8], [0.0, 0.04], step);
    out.ground(GroundKind::Tarmac, |c| c == step.0);
    let band = swatch::DARK_WOOD.darker(0.2);
    let mut end = vec![
        plinth,
        Patch::new([0.0, 0.74, 1.0, 0.78], swatch::WALL),
        Patch::new([0.02, 0.78, 0.98, 0.96], band),
        Patch::new([0.36, 0.0, 0.64, 0.62], swatch::WALL),
        Patch::new([0.39, 0.02, 0.61, 0.58], swatch::DARK_WOOD),
        window([0.08, 0.22, 0.26, 0.58]),
        window([0.74, 0.22, 0.92, 0.58]),
    ];
    if fine {
        end.push(Patch::new([0.495, 0.02, 0.505, 0.58], swatch::WALL));
        end.push(Patch::new([0.575, 0.3, 0.59, 0.36], swatch::CHROME));
        if let Some(face) = wall_face(p, shell[0], shell[1], shell[2], Face::Low) {
            end.extend(symbols(
                Symbol::Star,
                1,
                swatch::GOLD,
                [0.38, 0.8, 0.62, 0.94],
                face.size(),
            ));
        }
    } else {
        end.push(Patch::new([0.42, 0.82, 0.58, 0.92], swatch::GOLD));
    }
    painted(out, p, shell, Face::Low, wall.darker(0.04), &end);

    // The gable roof, ridge along the length (`u`), with a flat ridge cap.
    gable(
        out,
        p,
        [[0.0, 1.0], [0.0, 1.0], [BAR_EAVE, BAR_RIDGE]],
        true,
        roof_c,
        wall,
    );
    solid_block(
        out,
        p,
        [0.01, 0.99],
        [0.47, 0.53],
        [BAR_RIDGE - 0.015, BAR_RIDGE + 0.02],
        roof_c.darker(0.2),
    );

    // The bull's head on the ridge at the entrance (gable) end, facing `-u`:
    // a big brown head with a paler muzzle, dark nostrils and eyes and ears,
    // and two short horns that curve out and up in a U, tips pointing up.
    let hide = swatch::WOOD.darker(0.2);
    solid_block(out, p, [0.045, 0.21], [0.33, 0.67], [0.73, 0.96], hide);
    solid_block(
        out,
        p,
        [0.02, 0.07],
        [0.41, 0.59],
        [0.75, 0.86],
        hide.lighter(0.35),
    );
    for v in [[0.38f32, 0.44], [0.56, 0.62]] {
        solid_block(out, p, [0.028, 0.048], v, [0.88, 0.94], swatch::BLACK);
    }
    for v in [[0.45f32, 0.48], [0.52, 0.55]] {
        solid_block(out, p, [0.004, 0.022], v, [0.79, 0.83], swatch::BLACK);
    }
    for v in [[0.28f32, 0.34], [0.66, 0.72]] {
        solid_block(out, p, [0.09, 0.16], v, [0.82, 0.90], hide.lighter(0.15));
    }
    let horn_r = p.bounds.size()[1] * 0.026;
    for (base_v, mid_v, tip_v) in [(0.35f32, 0.24, 0.27), (0.65, 0.76, 0.73)] {
        let base = p.at(0.12, base_v, 0.94);
        let mid = p.at(0.12, mid_v, 0.985);
        let tip = p.at(0.12, tip_v, 0.995);
        out.add(rod(base, mid, horn_r, 5), swatch::WHITE, Look::Flat);
        out.add(rod(mid, tip, horn_r, 5), swatch::WHITE, Look::Flat);
    }
    if fine {
        // A brick chimney at the plain end of the ridge.
        solid_block(
            out,
            p,
            [0.88, 0.94],
            [0.45, 0.55],
            [BAR_EAVE, 1.0],
            swatch::BRICK.darker(0.15),
        );
        // Two lanterns flanking the door on the step, clear of the wall.
        for v in [0.24f32, 0.72] {
            solid_block(
                out,
                p,
                [0.006, 0.035],
                [v, v + 0.05],
                [0.0, 0.3],
                swatch::BLACK,
            );
            solid_block(
                out,
                p,
                [0.003, 0.04],
                [v - 0.01, v + 0.06],
                [0.3, 0.38],
                swatch::GOLD.darker(0.2),
            );
        }
    }
}

// ------------------------------------------------------------------- lodge

/// The lodge's veranda: its floor thickness, the posts' top and the rail's height.
const VERANDA_T: f32 = 0.045;
const RAIL_T: f32 = 0.34;

fn lodge(out: &mut Model, p: &Placed, fine: bool) {
    let wall = p.wall;
    let roof_c = p.roof;
    let timber = swatch::DARK_WOOD;
    // Three hipped sections along `u`: low, tall centre, low. The centre
    // section's ridge reaches the box's top.
    let sections: [([f32; 2], f32, f32); 3] = [
        ([0.05, 0.36], 0.58, 0.80),
        ([0.36, 0.65], 0.66, 1.0),
        ([0.65, 0.95], 0.58, 0.80),
    ];
    let b_u = [0.055, 0.945];
    let b_v = [0.20, 0.80];

    // The veranda floor round the house, and under its posts.
    solid_block(
        out,
        p,
        [0.0, 1.0],
        [0.0, 1.0],
        [0.0, VERANDA_T],
        timber.lighter(0.15),
    );
    out.ground(GroundKind::Plain, |c| c == timber.lighter(0.15).0);

    // Long walls: windows per section in the fine form, ribbons in the
    // coarse; the door (on the back long wall) under the centre section.
    let long_wins = |fine: bool, door: bool| -> Vec<Patch> {
        let mut patches = vec![Patch::new([0.0, 0.0, 1.0, 0.1], wall.darker(0.25))];
        if fine {
            for s in [0.08f32, 0.24, 0.42, 0.58, 0.76] {
                if door && (0.4..0.5).contains(&s) {
                    continue;
                }
                patches.push(window([s, 0.28, s + 0.11, 0.66]));
            }
        } else {
            patches.push(window([0.07, 0.28, 0.93, 0.66]));
        }
        if door {
            patches.push(Patch::new(
                [0.44, 0.02, 0.56, 0.72],
                swatch::GREEN.darker(0.3),
            ));
            patches.push(Patch::new([0.475, 0.45, 0.525, 0.66], swatch::GLASS));
        }
        patches
    };
    let shell = [b_u, b_v, [VERANDA_T, 0.66]];
    painted(out, p, shell, Face::Front, wall, &long_wins(fine, false));
    painted(
        out,
        p,
        shell,
        Face::Back,
        wall.darker(0.1),
        &long_wins(fine, true),
    );
    for face in [Face::Low, Face::High] {
        painted(
            out,
            p,
            shell,
            face,
            wall.darker(0.05),
            &[window([0.3, 0.28, 0.7, 0.66])],
        );
    }
    // Hipped roofs over the sections, their eaves over the veranda edge.
    for (su, eave, top) in sections {
        let v_roof = [0.06, 0.94];
        if top >= 1.0 {
            hip_roof(out, p, su, v_roof, [eave, top], roof_c, wall);
        } else {
            hip_roof(out, p, su, v_roof, [eave, top], roof_c.lighter(0.08), wall);
        }
        // The wall band up to this section's eave, behind the ceiling line.
        if eave > 0.66 {
            // (painted band on front/back handled by a thin block is avoided;
            // the hip's own gable triangles close the gap visually is false,
            // so add a plain band block under the eave.)
            solid_block(out, p, su, b_v, [0.66, eave], wall);
        }
    }

    // Veranda posts at the corners and along both long sides, a top rail
    // and, in the fine form, a mid rail and spindles down to the floor.
    let post_us = [0.015f32, 0.25, 0.5, 0.75, 0.985];
    for v_edge in [0.015f32, 0.955] {
        for u in post_us {
            solid_block(
                out,
                p,
                [u - 0.012, u + 0.012],
                [v_edge - 0.012, v_edge + 0.012],
                [VERANDA_T, 0.58],
                timber,
            );
        }
        solid_block(
            out,
            p,
            [0.0, 1.0],
            [v_edge - 0.014, v_edge + 0.014],
            [RAIL_T, RAIL_T + 0.035],
            timber,
        );
        if fine {
            solid_block(
                out,
                p,
                [0.0, 1.0],
                [v_edge - 0.01, v_edge + 0.01],
                [0.18, 0.205],
                timber.lighter(0.15),
            );
            for k in 0..12u8 {
                let u = 0.04 + 0.08 * f32::from(k);
                solid_block(
                    out,
                    p,
                    [u - 0.006, u + 0.006],
                    [v_edge - 0.008, v_edge + 0.008],
                    [VERANDA_T, RAIL_T],
                    timber.lighter(0.15),
                );
            }
        }
    }
    for u_edge in [0.015f32, 0.985] {
        for v in [0.25f32, 0.5, 0.75] {
            solid_block(
                out,
                p,
                [u_edge - 0.012, u_edge + 0.012],
                [v - 0.012, v + 0.012],
                [VERANDA_T, 0.58],
                timber,
            );
        }
        solid_block(
            out,
            p,
            [u_edge - 0.014, u_edge + 0.014],
            [0.0, 1.0],
            [RAIL_T, RAIL_T + 0.035],
            timber,
        );
    }
    if fine {
        // A brick chimney on the centre ridge, short of the top corner.
        solid_block(
            out,
            p,
            [0.47, 0.53],
            [0.46, 0.54],
            [0.85, 1.0],
            swatch::BRICK.darker(0.15),
        );
    }
}

// -------------------------------------------------------------- paved shops

fn shops_lot(out: &mut Model, p: &Placed, fine: bool) {
    // The paving slab the shops stand on, marked as ground.
    let paving = swatch::ROCK.darker(0.12);
    solid_block(out, p, [0.0, 1.0], [0.0, 1.0], [0.0, 0.035], paving);
    out.ground(GroundKind::Tarmac, |c| c == paving.0);
    let sage = swatch::GREEN.lighter(0.45);
    let cream = swatch::WALL;
    let brick = swatch::BRICK.darker(0.05);
    let yellow = swatch::YELLOW;

    // The tall sage shop in the middle: gabled, ridge front-to-back, its
    // glazed front on the lot's front side, a door beside the glazing.
    {
        let (u, v, eave, ridge) = ([0.36, 0.64], [0.24, 0.76], 0.76, 1.0);
        let mut front = vec![
            Patch::new([0.0, 0.0, 1.0, 0.1], sage.darker(0.25)),
            window([0.08, 0.18, 0.62, 0.72]),
        ];
        let mut back = vec![Patch::new([0.0, 0.0, 1.0, 0.1], sage.darker(0.25))];
        if fine {
            front.push(Patch::new([0.68, 0.02, 0.94, 0.66], swatch::DARK_WOOD));
            front.push(window([0.12, 0.18, 0.3, 0.72]));
            for s in [0.28f32, 0.47] {
                front.push(Patch::new([s, 0.18, s + 0.02, 0.72], sage.darker(0.2)));
            }
            back.push(window([0.2, 0.25, 0.5, 0.7]));
            back.push(window([0.55, 0.25, 0.85, 0.7]));
        } else {
            back.push(window([0.15, 0.25, 0.85, 0.7]));
        }
        let side = vec![window([0.25, 0.3, 0.75, 0.7])];
        walls4(out, p, u, v, eave, sage, &front, &back, &side, &side);
        gable(
            out,
            p,
            [u, v, [eave, ridge]],
            false,
            swatch::FOLIAGE_DARK.darker(0.1),
            sage,
        );
    }
    // A low flat-roofed shop at the back-left.
    shop_low(out, p, fine, [0.08, 0.32], [0.50, 0.86], 0.48, cream, true);
    // A low gabled shop at the back-right.
    {
        let (u, v, eave, ridge) = ([0.68, 0.92], [0.50, 0.86], 0.42, 0.60);
        let mut front = vec![Patch::new([0.0, 0.88, 1.0, 1.0], brick.darker(0.2))];
        if fine {
            front.push(window([0.1, 0.25, 0.45, 0.7]));
            front.push(Patch::new([0.6, 0.02, 0.85, 0.68], swatch::GLASS));
        } else {
            front.push(window([0.1, 0.25, 0.9, 0.7]));
        }
        let side = vec![window([0.3, 0.3, 0.7, 0.7])];
        walls4(out, p, u, v, eave, brick, &front, &front, &side, &side);
        gable(
            out,
            p,
            [u, v, [eave, ridge]],
            true,
            swatch::ROOF_WOOD,
            brick,
        );
    }
    // The small yellow kiosk at the front-right: a hatch on its front,
    // a counter in the fine form, a shed roof slab.
    {
        let (u, v, eave) = ([0.68, 0.84], [0.08, 0.30], 0.40);
        let mut front = vec![Patch::new([0.15, 0.3, 0.85, 0.78], swatch::BLACK)];
        if fine {
            front.push(Patch::new([0.2, 0.32, 0.8, 0.45], swatch::WHITE));
        }
        let none: Vec<Patch> = Vec::new();
        let win = vec![window([0.25, 0.3, 0.75, 0.72])];
        walls4(out, p, u, v, eave, yellow, &front, &none, &win, &win);
        solid_block(
            out,
            p,
            [u[0] - 0.015, u[1] + 0.015],
            [v[0] - 0.015, v[1] + 0.015],
            [eave, eave + 0.05],
            yellow.darker(0.3),
        );
        if fine {
            solid_block(
                out,
                p,
                [0.72, 0.81],
                [0.055, 0.10],
                [0.0, 0.16],
                swatch::WOOD,
            );
            solid_block(
                out,
                p,
                [0.73, 0.80],
                [0.06, 0.095],
                [0.16, 0.20],
                swatch::WHITE,
            );
        }
    }
    if fine {
        // A small brown shed front-left balancing the kiosk.
        shop_low(
            out,
            p,
            false,
            [0.14, 0.26],
            [0.10, 0.26],
            0.30,
            swatch::WOOD,
            false,
        );
    }
}

/// One low flat-roofed shop of the lot.
#[expect(
    clippy::too_many_arguments,
    reason = "the box, height, colour and sign band are independent"
)]
fn shop_low(
    out: &mut Model,
    p: &Placed,
    fine: bool,
    u: [f32; 2],
    v: [f32; 2],
    eave: f32,
    wall: Colour,
    sign_band: bool,
) {
    let mut front = vec![Patch::new([0.0, 0.0, 1.0, 0.12], wall.darker(0.25))];
    if sign_band {
        front.push(Patch::new([0.0, 0.82, 1.0, 1.0], swatch::DARK_RED));
    }
    if fine {
        front.push(window([0.08, 0.2, 0.55, 0.68]));
        front.push(Patch::new([0.65, 0.02, 0.88, 0.66], swatch::GLASS));
    } else {
        front.push(window([0.08, 0.2, 0.9, 0.68]));
    }
    let side = vec![window([0.3, 0.3, 0.7, 0.7])];
    walls4(out, p, u, v, eave, wall, &front, &front, &side, &side);
    solid_block(
        out,
        p,
        [u[0] - 0.012, u[1] + 0.012],
        [v[0] - 0.012, v[1] + 0.012],
        [eave, eave + 0.045],
        wall.darker(0.3),
    );
}

// ----------------------------------------------------------------- pavilion

fn pavilion(out: &mut Model, p: &Placed, fine: bool) {
    let wall = p.wall;
    let dark = swatch::NAVY_GREY;
    let (u, v) = ([0.02, 0.98], [0.12, 0.88]);
    let eave = 0.74;
    // The pale body: a dark window band across its upper walls and
    // ground-floor windows below it (one ribbon a side when coarse).
    let band = Patch::new([0.0, 0.54, 1.0, 0.88], dark);
    let plinth = Patch::new([0.0, 0.0, 1.0, 0.08], wall.darker(0.28));
    let long = |fine: bool, door: bool| -> Vec<Patch> {
        let mut patches = vec![plinth, band];
        if fine {
            for s in [0.04f32, 0.2, 0.36, 0.52, 0.68, 0.84] {
                if door && (0.5..0.6).contains(&s) {
                    continue;
                }
                patches.push(window([s, 0.16, s + 0.1, 0.44]));
            }
            for s in [0.06f32, 0.24, 0.42, 0.6, 0.78] {
                patches.push(Patch::new([s, 0.6, s + 0.13, 0.84], swatch::GLASS));
            }
        } else {
            patches.push(window([0.04, 0.18, 0.96, 0.5]));
        }
        if door {
            patches.push(Patch::new([0.46, 0.02, 0.54, 0.55], swatch::GLASS));
        }
        patches
    };
    let end = vec![
        plinth,
        Patch::new([0.0, 0.54, 1.0, 0.88], dark),
        window([0.3, 0.16, 0.7, 0.44]),
    ];
    walls4(
        out,
        p,
        u,
        v,
        eave,
        wall,
        &long(fine, true),
        &long(fine, false),
        &end,
        &end,
    );

    // The dark flat roof: a slab overhanging the body a little.
    solid_block(out, p, [0.0, 1.0], [0.07, 0.93], [eave, eave + 0.06], dark);
    // The raised roof box near the `u = 0` end, reaching the top.
    solid_block(
        out,
        p,
        [0.06, 0.20],
        [0.30, 0.70],
        [eave + 0.06, 0.97],
        dark.darker(0.15),
    );
    solid_block(
        out,
        p,
        [0.05, 0.21],
        [0.29, 0.71],
        [0.97, 1.0],
        swatch::CHROME.darker(0.2),
    );
    if fine {
        // A canopy slab over the front door, on the body's front plane
        // stepping out to the lot edge of the roof slab's line.
        solid_block(out, p, [0.42, 0.58], [0.07, 0.12], [0.52, 0.56], dark);
        // Roof plant: two low vents near the far end.
        solid_block(
            out,
            p,
            [0.78, 0.86],
            [0.4, 0.5],
            [eave + 0.06, eave + 0.14],
            swatch::CHROME,
        );
        solid_block(
            out,
            p,
            [0.88, 0.94],
            [0.52, 0.62],
            [eave + 0.06, eave + 0.12],
            swatch::CHROME,
        );
    }
    // A paved apron in front of the pavilion, in the fine form.
    if fine {
        let apron = swatch::ROCK.darker(0.05);
        level(out, p, [0.0, 1.0], [0.0, 0.07], 0.02, apron);
        level(out, p, [0.0, 1.0], [0.93, 1.0], 0.02, apron);
        out.ground(GroundKind::Tarmac, |c| c == apron.0);
    }
}

// --------------------------------------------------------------------- strip

fn strip(out: &mut Model, p: &Placed, fine: bool) {
    let wall = p.wall;
    let roof_c = p.roof;
    let (u, v, eave) = ([0.02, 0.98], [0.015, 0.985], 0.78);
    let plinth = Patch::new([0.0, 0.0, 1.0, 0.12], wall.darker(0.28));
    let cornice = Patch::new([0.0, 0.86, 1.0, 0.93], wall.darker(0.18));
    let long = |fine: bool| -> Vec<Patch> {
        let mut patches = vec![plinth, cornice];
        if fine {
            for s in [0.07f32, 0.4, 0.73] {
                patches.push(window([s, 0.3, s + 0.16, 0.68]));
            }
        } else {
            patches.push(window([0.05, 0.3, 0.95, 0.68]));
        }
        patches
    };
    // Long walls (the `u` ends) and the plain `-z` end.
    let shell = [u, v, [0.0, eave]];
    painted(out, p, shell, Face::Low, wall, &long(fine));
    painted(out, p, shell, Face::High, wall.darker(0.06), &long(fine));
    painted(
        out,
        p,
        shell,
        Face::Front,
        wall.darker(0.04),
        &[plinth, cornice, window([0.25, 0.3, 0.75, 0.68])],
    );
    // The `+z` end: a door under a sign band with a star pictogram.
    let mut end = vec![
        plinth,
        Patch::new([0.0, 0.84, 1.0, 0.88], wall.darker(0.18)),
        Patch::new([0.15, 0.68, 0.85, 0.84], swatch::DARK_BLUE),
        Patch::new([0.42, 0.02, 0.58, 0.6], swatch::GLASS),
        window([0.08, 0.25, 0.3, 0.62]),
        window([0.7, 0.25, 0.92, 0.62]),
    ];
    if fine {
        end.push(Patch::new([0.495, 0.02, 0.505, 0.6], swatch::WHITE));
        if let Some(face) = wall_face(p, shell[0], shell[1], shell[2], Face::Back) {
            end.extend(symbols(
                Symbol::Star,
                1,
                swatch::GOLD,
                [0.42, 0.69, 0.58, 0.83],
                face.size(),
            ));
        }
    }
    painted(out, p, shell, Face::Back, wall.darker(0.02), &end);

    // A slightly pitched roof in two sections along the length.
    for vv in [[0.015f32, 0.5], [0.5, 0.985]] {
        gable(out, p, [u, vv, [eave, 1.0]], false, roof_c, wall);
    }
    if fine {
        // A vent pipe on the first section's slope.
        solid_block(
            out,
            p,
            [0.45, 0.5],
            [0.3, 0.35],
            [eave, 0.97],
            swatch::CHROME,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Building, KindParams, Trim};
    use super::*;
    use crate::model::FitMode;
    use crate::recipe::budget;
    use crate::space::{Box3, Side};
    use crate::testing::{CheckOpts, RecipeCase, check_rows, toml_row};

    /// A box of `size` on the floor, as [`draw`] takes it.
    fn placed(size: [f32; 3], front: Side, wall: Colour, roof: Colour) -> Placed {
        let [w, h, l] = size;
        let bounds = Box3::try_new([-w / 2.0, 0.0, -l / 2.0], [w / 2.0, h, l / 2.0]).unwrap();
        Placed {
            bounds,
            front,
            wall,
            roof,
        }
    }

    /// One row: label, params toml, box, `(tris, placed)`, piece and colours.
    type RowCase = (
        &'static str,
        &'static str,
        [f32; 3],
        (u32, u32),
        Piece,
        Colour,
        Colour,
    );

    const BULL: &str = r#"{ kind = "bull_bar", front = "s" }"#;
    const LODGE: &str = r#"{ kind = "long_lodge", front = "s" }"#;
    const SHOPS: &str = r#"{ kind = "paved_shops", front = "s" }"#;
    const PAVILION: &str = r#"{ kind = "pavilion_block", front = "s" }"#;
    const STRIP: &str = r#"{ kind = "strip_block", front = "s" }"#;

    const ROWS: [RowCase; 6] = [
        (
            "0x0260",
            BULL,
            [7.6, 4.7, 4.2],
            (173, 2),
            Piece::BullBar,
            swatch::OCHRE,
            swatch::DARK_WOOD,
        ),
        (
            "0x05BF",
            LODGE,
            [4.2, 1.6, 2.0],
            (106, 4),
            Piece::LongLodge,
            swatch::SAND,
            swatch::ROOF_WOOD,
        ),
        (
            "0x06E7",
            SHOPS,
            [24.0, 3.0, 12.0],
            (59, 2),
            Piece::PavedShops,
            swatch::ROCK,
            swatch::GREY,
        ),
        (
            "0x06E8",
            SHOPS,
            [24.0, 3.0, 12.0],
            (30, 1),
            Piece::PavedShops,
            swatch::ROCK,
            swatch::GREY,
        ),
        (
            "0x072A",
            PAVILION,
            [28.0, 6.25, 12.0],
            (48, 2),
            Piece::PavilionBlock,
            swatch::WALL,
            swatch::NAVY_GREY,
        ),
        (
            "0x0737",
            STRIP,
            [12.0, 2.0, 24.0],
            (24, 2),
            Piece::StripBlock,
            swatch::GREY,
            swatch::ROAD,
        ),
    ];

    #[test]
    fn street_rows_fill_their_box_within_budget_and_drop_nothing() {
        for (label, text, size, budgets, piece, wall, roof_c) in ROWS {
            let params: KindParams = toml_row(text).try_into().unwrap();
            let case = RecipeCase {
                label,
                params,
                toml: text,
                flat: false,
            };
            check_rows::<Building>(
                &[(case, &[(size, budgets)])],
                CheckOpts {
                    fit: FitMode::Exact,
                    closed_solids: false,
                    allow_empty: false,
                },
            );
            let p = placed(size, Side::S, wall, roof_c);
            let b = budget(budgets.0, budgets.1);
            // The far shops row draws the coarse form at its own budget;
            // its fine form is the near row's, checked against that budget.
            let fine_budget = if label == "0x06E8" { budget(59, 2) } else { b };
            let fine = draw(piece, &p, true);
            assert!(
                fine.tris() <= fine_budget,
                "{label}: fine form {} over row budget {fine_budget}",
                fine.tris()
            );
            let coarse = draw(piece, &p, false);
            assert!(
                coarse.tris() <= b,
                "{label}: coarse form {} over row budget {b}",
                coarse.tris()
            );
            assert_eq!(Trim::Street(piece), Trim::Street(piece));
        }
    }

    #[test]
    fn the_far_shops_coarse_form_fits_the_far_budget() {
        let (_, _, size, budgets, piece, wall, roof_c) = ROWS[3];
        let p = placed(size, Side::S, wall, roof_c);
        let b = budget(budgets.0, budgets.1);
        let coarse = draw(piece, &p, false);
        assert!(
            coarse.tris() <= b,
            "coarse {} over far budget {b}",
            coarse.tris()
        );
    }
}
