//! A plain flat-roofed block (#3458): a square-sided stand-in block whose only
//! extras are a plinth line and panel lines inside its outline, and, with
//! [`super::Feature::EndWall`], a thin pub front at the front end rising to
//! the box's top above a roof at about three quarters of its height. The
//! pub front's outward face carries a wooden door between two warm-lit
//! mullioned windows under a dark fascia band with a tankard pictogram
//! (never lettering), set back behind a paved step with a striped awning
//! over the door and a barrel beside it, all inside the box.
//!
//! The corner shop (#3458) is a long low grey shop of our own massing: a
//! shallow gable roof, ridge along its length, behind a stepped false-front
//! parapet at its front end, a recessed entrance under a sloped awning, one
//! long ribbon window down each side near the front, a simple loading door
//! at the back, and a red pylon sign at one front corner rising to the
//! box's top under a slanted flat cap, its faces carrying an equal-armed
//! white cross.
//!
//! The fenced house (#3458) is a white-walled house under a slate-grey hip
//! roof, ridge along `v`, with a porch roof over its yard door, standing on
//! one side of its lot against the front end, inside a thin hedged fence
//! round the lot's edge with a gate gap and posts on the yard side.

use stunt_core::contracts::{GroundKind, WindowMode};

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::Patch;
use crate::parts::roof::{Roof, roof};
use crate::parts::wall::Plan;
use crate::recipe::Budget;

use crate::parts::front::awning;
use crate::solid::{Solid, facing};

use super::marks::face_rect;

use super::lots::{Face, corners, face_depth, gable, level, painted, solid_block, window};
use super::trim::Placed;
use super::{BuildingParams, Frame, Mass, Trim};

/// One piece of a plain block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// The block alone: walls to the box's top under a level roof.
    Plain,
    /// The block with a thin pub front at its front, rising past the roof.
    EndWall,
    /// A long low grey shop: gabled roof behind a stepped false front, a
    /// recessed entrance, ribbon windows down its sides, and a red corner
    /// pylon sign.
    CornerShop,
    /// A white house under a slate hip roof in a hedged yard.
    FencedHouse,
}

/// Where the main body's roof sits, a share of the box's height.
const ROOF_T: f32 = 0.75;
/// How thick the end wall is, a share of the box's depth from its front.
const END_V: f32 = 0.07;
/// The corner shop's wall top and its gable ridge, shares of its box's height.
const SHOP_WALL_T: f32 = 0.58;
const SHOP_RIDGE_T: f32 = 0.80;
/// How far back the corner shop's front wall stands, a share of its depth:
/// the paved step fills the rest.
const SHOP_STEP_V: f32 = 0.11;
/// The recessed entrance bay: its `u` range and how far back its door stands.
const SHOP_BAY: [f32; 2] = [0.20, 0.44];
const SHOP_REC: f32 = 0.055;
/// The corner pylon sign as `[u, v, t]` ranges, at the `u = 1` front corner,
/// and where its faceted cap starts.
const SHOP_PYLON: [[f32; 2]; 3] = [[0.835, 1.0], [0.0, 0.06], [0.035, 0.84]];
/// The fenced house's hedge: its thickness share of the lot and its height
/// share of the box (about 0.16 m thick and 0.24 m high on an 8 x 2.2 m
/// lot), and the gate gap in its yard-side run, in `v` shares.
const FENCE_T: f32 = 0.02;
const FENCE_H: f32 = 0.11;
const GATE_V: [f32; 2] = [0.33, 0.45];
/// The fenced house's `[u, v]` footprint: about half the lot's width on its
/// `u = 0` side, about three quarters of its length against the front end,
/// clear of the hedge by its own thickness.
const HOUSE_U: [f32; 2] = [0.035, 0.535];
const HOUSE_V: [f32; 2] = [0.035, 0.75];
/// The fenced house's wall top and its hip ridge, shares of its box: the
/// ridge stops short of the top so the chimney stands clearly above it.
const HOUSE_EAVE: f32 = 0.52;
/// The walkway from the yard door to the gate: its span along `v`, and its
/// grey paving.
const WALK_V: [f32; 2] = [0.355, 0.425];
const WALK: Colour = swatch::ROCK;
const HOUSE_RIDGE: f32 = 0.92;

/// A plain block: one mass filling its box, drawn by [`Piece`]. With its
/// pub front it is brick; plain, it stays olive.
pub(super) fn plain_block(f: Frame, end_wall: bool) -> BuildingParams {
    let piece = if end_wall {
        Piece::EndWall
    } else {
        Piece::Plain
    };
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Plain(piece)),
        ..Mass::default()
    };
    let (wall, roof) = if end_wall {
        (swatch::BRICK, swatch::SAND.darker(0.18))
    } else {
        (swatch::OLIVE_DRAB, swatch::SAND.darker(0.18))
    };
    BuildingParams::authored(wall, f.front, vec![mass]).with_roof_colour(roof)
}

/// A corner shop: one grey mass filling its box, drawn by [`Piece::CornerShop`].
pub(super) fn corner_shop(f: Frame) -> BuildingParams {
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Plain(Piece::CornerShop)),
        ..Mass::default()
    };
    BuildingParams::authored(swatch::GREY, f.front, vec![mass])
        .with_roof_colour(swatch::GREY.darker(0.18))
}

/// A fenced house: one white mass filling its lot, drawn by
/// [`Piece::FencedHouse`].
pub(super) fn fenced_house(f: Frame) -> BuildingParams {
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Plain(Piece::FencedHouse)),
        ..Mass::default()
    };
    BuildingParams::authored(swatch::WHITE, f.front, vec![mass])
        .with_roof_colour(swatch::NAVY_GREY.darker(0.08))
}

/// A dark gabled house filling the back end of its lot, its door facing a
/// lawn hedged round the other three sides, with a walkway from the door out
/// through a gap in the hedge (#3737).
pub(super) fn hedged_house(f: Frame) -> BuildingParams {
    // The hedge is half as thick along `v`, the lot's long way, as along `u`.
    const HEDGE_U: f32 = 0.05;
    const HEDGE_V: f32 = 0.025;
    const HOUSE_V: f32 = 0.75;
    const PATH: [f32; 2] = [0.45, 0.55];
    const GAP: [f32; 2] = [0.4, 0.6];
    // Two windows each side of the door.
    const WINDOWS: [[f32; 4]; 4] = [
        [0.07, 0.3, 0.19, 0.65],
        [0.25, 0.3, 0.37, 0.65],
        [0.63, 0.3, 0.75, 0.65],
        [0.81, 0.3, 0.93, 0.65],
    ];
    let flat = |uv: [f32; 4], h: f32, colour: Colour| Mass {
        rect: f.rect(uv),
        h,
        wall: Some(colour),
        roof_colour: Some(colour),
        storeys: Some(0),
        blank: true,
        ..Mass::default()
    };
    let hedge = |uv: [f32; 4]| flat(uv, 0.25, swatch::GREEN.darker(0.45));
    let ground = |uv: [f32; 4], h: f32, colour: Colour| Mass {
        open_ground: true,
        ..flat(uv, h, colour)
    };
    let house = Mass {
        rect: f.rect([0.0, HOUSE_V, 1.0, 1.0]),
        h: 1.0,
        roof: Roof::Gable,
        ridge: Some(f.ridge(true)),
        pitch: Some(0.3),
        storeys: Some(0),
        blank: true,
        openings: &WINDOWS,
        door: Some(swatch::DARK_WOOD.darker(0.3)),
        door_at: Some([0.45, 0.55, 0.65]),
        ..Mass::default()
    };
    let masses = vec![
        house,
        hedge([0.0, 0.0, GAP[0], HEDGE_V]),
        hedge([GAP[1], 0.0, 1.0, HEDGE_V]),
        hedge([0.0, HEDGE_V, HEDGE_U, HOUSE_V]),
        hedge([1.0 - HEDGE_U, HEDGE_V, 1.0, HOUSE_V]),
        ground([HEDGE_U, HEDGE_V, PATH[0], HOUSE_V], 0.02, swatch::GREEN),
        ground(
            [PATH[1], HEDGE_V, 1.0 - HEDGE_U, HOUSE_V],
            0.02,
            swatch::GREEN,
        ),
        ground(
            [PATH[0], 0.0, PATH[1], HOUSE_V],
            0.03,
            swatch::WHITE.darker(0.2),
        ),
    ];
    let mut p = BuildingParams::authored(swatch::DARK_WOOD, f.front, masses)
        .with_roof_colour(swatch::GREY.darker(0.18));
    p.windows = Some(swatch::NAVY_GREY);
    p.fine_plan = true;
    p
}

/// The model of `piece` at `p`, in shares of its box (`u` along the front,
/// `v` back from it, `t` up).
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::Plain => body(&mut out, p, fine, 0.0, 1.0, true),
        Piece::EndWall => {
            body(&mut out, p, fine, 2.0 * END_V, ROOF_T, false);
            end_wall(&mut out, p, fine);
        }
        Piece::CornerShop => shop(&mut out, p, fine),
        Piece::FencedHouse => fenced(&mut out, p, fine),
    }
    out
}

/// Plinth, a mid panel line and (when `fine`) vertical panel seams, as
/// fractions of a wall face.
fn panel_patches(wall: Colour, fine: bool, seams: bool) -> Vec<Patch> {
    let mut patches = vec![Patch::new([0.0, 0.0, 1.0, 0.14], wall.darker(0.2))];
    if fine {
        patches.push(Patch::new([0.0, 0.52, 1.0, 0.56], wall.darker(0.12)));
        if seams {
            for s in [1.0 / 3.0, 2.0 / 3.0] {
                patches.push(Patch::new([s, 0.14, s + 0.015, 0.96], wall.darker(0.12)));
            }
        }
    }
    patches
}

/// The main body behind (or without) the end wall: painted side and back
/// walls from `v0` to the box's back, up to `top`, a level roof there, and
/// the front wall when `front` says the body itself closes the front.
pub(super) fn body(out: &mut Model, p: &Placed, fine: bool, v0: f32, top: f32, front: bool) {
    let shell = [[0.0, 1.0], [v0, 1.0], [0.0, top]];
    for side in [Face::Low, Face::High] {
        painted(
            out,
            p,
            shell,
            side,
            p.wall,
            &panel_patches(p.wall, fine, true),
        );
    }
    painted(
        out,
        p,
        shell,
        Face::Back,
        p.wall,
        &panel_patches(p.wall, fine, false),
    );
    if front {
        painted(
            out,
            p,
            shell,
            Face::Front,
            p.wall,
            &panel_patches(p.wall, fine, true),
        );
    }
    level(out, p, [0.0, 1.0], [v0, 1.0], top, p.roof);
}

/// The thin pub front, set back one panel's thickness behind the box's
/// front edge so its step, awning and barrel stand inside the box: a
/// painted brick face with a central wooden door in a cream frame, a
/// cream-framed window each side, and a dark fascia band trimmed in cream
/// carrying a tankard pictogram as decals; warm glass laid as decals in
/// the window openings (four panes each in the fine form, the cream frame
/// showing between them as mullions) and in the door; its thin sides
/// continue the body's plinth; its back stands over the roof as the
/// parapet's inner face; its top is a level strip.
fn end_wall(out: &mut Model, p: &Placed, fine: bool) {
    // The paved step filling the strip in front of the pub front.
    let step = swatch::SAND.darker(0.12);
    solid_block(out, p, [0.0, 1.0], [0.0, END_V], [0.0, 0.035], step);
    out.ground(GroundKind::Tarmac, |c| c == step.0);

    let shell = [[0.0, 1.0], [END_V, 2.0 * END_V], [0.0, 1.0]];
    let cream = swatch::WALL;
    let fascia = swatch::FOLIAGE_DARK.darker(0.25);
    // The painted face, kept to a few full-width and framed patches so its
    // runs stay few; glass, mullion gaps, door details and the tankard are
    // decals over it, each costing two triangles and none overlapping.
    let patches = vec![
        Patch::new([0.0, 0.0, 1.0, 0.10], p.wall.darker(0.25)),
        Patch::new([0.0, 0.73, 1.0, 0.76], cream),
        Patch::new([0.0, 0.76, 1.0, 0.92], fascia),
        Patch::new([0.0, 0.92, 1.0, 0.95], cream),
        Patch::new([0.06, 0.20, 0.32, 0.62], cream),
        Patch::new([0.68, 0.20, 0.94, 0.62], cream),
        Patch::new([0.40, 0.10, 0.60, 0.62], cream),
        Patch::new([0.42, 0.10, 0.58, 0.62], swatch::DARK_WOOD),
    ];
    painted(out, p, shell, Face::Front, p.wall, &patches);
    if let Some(face) = super::lots::wall_face(p, shell[0], shell[1], shell[2], Face::Front) {
        // Warm glass in each window: four panes in the fine form, one pane
        // in the coarse, the cream frame between the panes as mullions.
        let warm = swatch::GOLD.darker(0.15);
        let glass = |out: &mut Model, [s0, t0, s1, t1]: [f32; 4]| {
            let ring = [[s0, t0], [s1, t0], [s1, t1], [s0, t1]];
            out.try_decal_as(
                &mut Budget(u32::MAX),
                &face,
                0.01,
                &ring,
                warm,
                Look::Windows(WindowMode::Glass),
            );
        };
        for [s0, s1] in [[0.06, 0.32], [0.68, 0.94]] {
            if fine {
                for [x0, x1] in [[s0 + 0.02, s0 + 0.12], [s1 - 0.12, s1 - 0.02]] {
                    for [y0, y1] in [[0.23, 0.40], [0.43, 0.59]] {
                        glass(out, [x0, y0, x1, y1]);
                    }
                }
            } else {
                glass(out, [s0 + 0.02, 0.23, s1 - 0.02, 0.59]);
            }
        }
        // A warm pane in the upper door, and in the fine form a kick plate
        // and a handle, clear of it and of each other.
        glass(out, [0.465, 0.44, 0.535, 0.58]);
        if fine {
            face_rect(
                out,
                &face,
                [0.43, 0.12, 0.57, 0.18],
                swatch::DARK_WOOD.darker(0.25),
            );
            face_rect(out, &face, [0.54, 0.30, 0.555, 0.34], swatch::CHROME);
        }
        // The tankard on the fascia, centred over the door: body and foam
        // one above the other, its handle a C of three bars to one side,
        // no bar overlapping another.
        for rect in [
            [0.475, 0.788, 0.520, 0.885],
            [0.470, 0.885, 0.525, 0.906],
            [0.520, 0.864, 0.542, 0.880],
            [0.520, 0.820, 0.542, 0.840],
            [0.542, 0.820, 0.558, 0.880],
        ] {
            face_rect(out, &face, rect, cream);
        }
        // A red awning over the door, reaching forward over the step
        // without leaving the box.
        let depth = face_depth(p, END_V) * 0.9;
        out.push(awning(
            &face,
            [0.36, 0.64],
            0.71,
            depth,
            depth * 0.45,
            &[swatch::DARK_RED],
            1,
        ));
    }
    // A squat barrel on the step under the left window, inside the box,
    // with a dark hoop in the fine form.
    let (lo, hi) = corners(p, [0.255, 0.345], [0.008, 0.062], [0.035, 0.23]);
    out.add(
        Solid::cylinder(1.0, 1.0, 5).fit(lo, hi),
        swatch::WOOD,
        Look::Flat,
    );
    if fine {
        let (lo, hi) = corners(p, [0.251, 0.349], [0.006, 0.064], [0.14, 0.17]);
        out.add(
            Solid::cylinder(1.0, 1.0, 5).fit(lo, hi),
            swatch::DARK_WOOD.darker(0.3),
            Look::Flat,
        );
    }
    // The thin sides, carrying the plinth line round the corner.
    for side in [Face::Low, Face::High] {
        painted(
            out,
            p,
            shell,
            side,
            p.wall,
            &[Patch::new([0.0, 0.0, 1.0, 0.105], p.wall.darker(0.2))],
        );
    }
    // The back, seen over the roof as the parapet's inner face.
    let mut back = Vec::new();
    if fine {
        back.push(Patch::new([0.0, 0.82, 1.0, 0.85], p.wall.darker(0.3)));
    }
    painted(out, p, shell, Face::Back, p.wall.darker(0.18), &back);
    level(
        out,
        p,
        [0.0, 1.0],
        [END_V, 2.0 * END_V],
        1.0,
        p.roof.darker(0.1),
    );
}

/// The corner shop, of our own massing: grey walls to [`SHOP_WALL_T`] under
/// a shallow gable whose ridge runs along the length, a stepped false-front
/// parapet at the front hiding the gable's end, a recessed glazed entrance
/// under a sloped awning behind a pale green paved step, one long ribbon
/// window down each side near the front, a simple loading door off-centre
/// at the back, and a red pylon at the `u = 1` front corner rising to the
/// box's top under a slanted flat cap, over its step.
fn shop(out: &mut Model, p: &Placed, fine: bool) {
    let shell = [[0.0, 1.0], [SHOP_STEP_V, 1.0], [0.0, SHOP_WALL_T]];
    let plinth = Patch::new([0.0, 0.0, 1.0, 0.1], p.wall.darker(0.25));
    let parapet = Patch::new([0.0, 0.88, 1.0, 1.0], p.wall.darker(0.18));
    let frame = swatch::WHITE;
    let trim = p.wall.darker(0.3);

    // The paved step filling the front of the box, extended into the recess.
    let step = swatch::GREEN.lighter(0.18);
    solid_block(out, p, [0.0, 1.0], [0.0, SHOP_STEP_V], [0.0, 0.035], step);
    level(
        out,
        p,
        SHOP_BAY,
        [SHOP_STEP_V, SHOP_STEP_V + SHOP_REC],
        0.035,
        step,
    );
    out.ground(GroundKind::Tarmac, |c| c == step.0);

    // The front in three bays: plain segments either side of the recessed
    // entrance bay, tied by short return walls.
    let bay_v = [SHOP_STEP_V + SHOP_REC, SHOP_STEP_V + SHOP_REC + 0.04];
    let seg = |u: [f32; 2], v: [f32; 2]| [u, v, [0.0, SHOP_WALL_T]];
    painted(
        out,
        p,
        seg([0.0, SHOP_BAY[0]], shell[1]),
        Face::Front,
        p.wall,
        &[plinth, window([0.25, 0.3, 0.75, 0.68])],
    );
    painted(
        out,
        p,
        seg([SHOP_BAY[1], 1.0], shell[1]),
        Face::Front,
        p.wall,
        &[
            plinth,
            Patch::new([0.1, 0.24, 0.62, 0.72], trim),
            window([0.13, 0.27, 0.59, 0.69]),
        ],
    );
    let mut door = vec![
        plinth,
        Patch::new([0.06, 0.05, 0.94, 0.8], frame),
        Patch::new([0.1, 0.09, 0.48, 0.76], swatch::GLASS),
        Patch::new([0.52, 0.09, 0.9, 0.76], swatch::GLASS),
    ];
    if fine {
        door.push(Patch::new(
            [0.1, 0.09, 0.9, 0.17],
            swatch::GLASS.darker(0.2),
        ));
        door.push(Patch::new([0.46, 0.38, 0.48, 0.46], swatch::CHROME));
        door.push(Patch::new([0.52, 0.38, 0.54, 0.46], swatch::CHROME));
    }
    painted(out, p, seg(SHOP_BAY, bay_v), Face::Front, p.wall, &door);
    for (u, to) in [(SHOP_BAY[0], [0.0, 0.5]), (SHOP_BAY[1], [1.0, 0.5])] {
        let ring = [
            p.at(u, SHOP_STEP_V, 0.0),
            p.at(u, SHOP_STEP_V + SHOP_REC, 0.0),
            p.at(u, SHOP_STEP_V + SHOP_REC, SHOP_WALL_T),
            p.at(u, SHOP_STEP_V, SHOP_WALL_T),
        ];
        out.add(
            facing(&ring, p.toward([0.5, 0.5, 0.0], [to[0], to[1], 0.0])),
            p.wall,
            Look::Flat,
        );
    }
    // The recess's flat ceiling slab, its front band over the door.
    solid_block(
        out,
        p,
        SHOP_BAY,
        [SHOP_STEP_V, SHOP_STEP_V + SHOP_REC],
        [SHOP_WALL_T - 0.05, SHOP_WALL_T],
        p.wall,
    );

    // The long sides: one ribbon window each near the front, plain behind.
    for side in [Face::Low, Face::High] {
        let mut patches = vec![plinth, parapet];
        if fine {
            patches.push(Patch::new([0.03, 0.26, 0.54, 0.72], trim));
        }
        patches.push(window([0.06, 0.3, 0.51, 0.68]));
        if fine {
            for s in [0.21f32, 0.36] {
                patches.push(Patch::new([s, 0.3, s + 0.015, 0.68], trim));
            }
        }
        painted(out, p, shell, side, p.wall, &patches);
    }

    // The back, kept simple: an off-centre loading door and one window.
    let mut back = vec![
        plinth,
        parapet,
        Patch::new([0.26, 0.06, 0.62, 0.8], trim),
        Patch::new([0.28, 0.08, 0.6, 0.78], swatch::GREY.darker(0.3)),
        window([0.72, 0.36, 0.9, 0.6]),
    ];
    if fine {
        back.push(Patch::new(
            [0.28, 0.42, 0.6, 0.45],
            swatch::GREY.darker(0.12),
        ));
    }
    painted(out, p, shell, Face::Back, p.wall, &back);

    // The shallow gable roof, ridge along the length (`v`).
    let gable_colour = p.wall.darker(0.1);
    gable(
        out,
        p,
        [[0.0, 1.0], [SHOP_STEP_V, 1.0], [SHOP_WALL_T, SHOP_RIDGE_T]],
        false,
        p.roof,
        gable_colour,
    );

    // The stepped false-front parapet at the front, rising past the ridge
    // in the middle: a full-width step, a centre step, and a cap.
    let par_v = [0.075, SHOP_STEP_V];
    solid_block(out, p, [0.0, 1.0], par_v, [SHOP_WALL_T, 0.70], gable_colour);
    solid_block(out, p, [0.36, 0.64], par_v, [0.70, 0.84], gable_colour);
    solid_block(out, p, [0.44, 0.56], par_v, [0.84, 0.90], gable_colour);

    // A sloped awning over the recessed entrance, off its ceiling slab.
    let awn_top = SHOP_WALL_T + 0.02;
    let slope = [
        p.at(SHOP_BAY[0] - 0.04, SHOP_STEP_V, awn_top),
        p.at(SHOP_BAY[1] + 0.04, SHOP_STEP_V, awn_top),
        p.at(SHOP_BAY[1] + 0.04, 0.02, awn_top - 0.09),
        p.at(SHOP_BAY[0] - 0.04, 0.02, awn_top - 0.09),
    ];
    let way = p.toward([0.32, 0.5, 0.4], [0.32, 0.0, 0.55]);
    out.add(facing(&slope, way), swatch::WHITE, Look::Flat);
    let lip = [
        p.at(SHOP_BAY[0] - 0.04, 0.02, awn_top - 0.09),
        p.at(SHOP_BAY[1] + 0.04, 0.02, awn_top - 0.09),
        p.at(SHOP_BAY[1] + 0.04, 0.02, awn_top - 0.13),
        p.at(SHOP_BAY[0] - 0.04, 0.02, awn_top - 0.13),
    ];
    let way = p.toward([0.32, 0.5, 0.4], [0.32, 0.0, 0.4]);
    out.add(facing(&lip, way), swatch::RED.darker(0.15), Look::Flat);

    // The corner pylon: a red shaft on the step at the `u = 1` front corner,
    // an equal-armed white cross on its front and outer faces (its arms as
    // long up and across as they are down), and a slanted flat cap rising
    // to the box's top at its front edge.
    let red = swatch::DARK_RED;
    // An equal-armed cross in metres, not in patch shares: the shaft's
    // faces are tall and narrow, so both arms take the same length in
    // metres on each face, worked out from the box's own size.
    let [bw, bh, bl] = p.bounds.size();
    let along_u = if matches!(p.front, crate::space::Side::S | crate::space::Side::N) {
        bw
    } else {
        bl
    };
    let along_v = if matches!(p.front, crate::space::Side::S | crate::space::Side::N) {
        bl
    } else {
        bw
    };
    let shaft_h = (SHOP_PYLON[2][1] - SHOP_PYLON[2][0]) * bh;
    let face_w = |side: Face| {
        let span = match side {
            Face::Front | Face::Back => SHOP_PYLON[0],
            Face::Low | Face::High => SHOP_PYLON[1],
        };
        let metres = if matches!(side, Face::Front | Face::Back) {
            along_u
        } else {
            along_v
        };
        (span[1] - span[0]) * metres
    };
    let narrowest = face_w(Face::Front).min(face_w(Face::High));
    let half = narrowest * 0.4;
    let thick = narrowest * 0.18;
    for side in [Face::Front, Face::High] {
        let w = face_w(side);
        let (ct, cs) = (0.75f32, 0.5f32);
        let mut cross = vec![
            Patch::new(
                [
                    cs - thick / 2.0 / w,
                    ct - half / shaft_h,
                    cs + thick / 2.0 / w,
                    ct + half / shaft_h,
                ],
                frame,
            ),
            Patch::new(
                [
                    cs - half / w,
                    ct - thick / 2.0 / shaft_h,
                    cs + half / w,
                    ct + thick / 2.0 / shaft_h,
                ],
                frame,
            ),
        ];
        if fine {
            cross.push(Patch::new([0.30, 0.34, 0.70, 0.42], frame));
        }
        painted(out, p, SHOP_PYLON, side, red, &cross);
    }
    for side in [Face::Back, Face::Low] {
        painted(out, p, SHOP_PYLON, side, red.darker(0.18), &[]);
    }
    // The slanted flat cap: one plane falling from the box's top at the
    // front edge to near the shaft's top at the back, closed by a front
    // face to the top, two side cheeks and a short back face.
    let (u, v) = (SHOP_PYLON[0], SHOP_PYLON[1]);
    let base = SHOP_PYLON[2][1];
    let cap = red.darker(0.18);
    let up = p.toward([0.9, 0.03, 0.7], [0.9, 0.03, 1.0]);
    out.add(
        facing(
            &[
                p.at(u[0], v[1], base + 0.03),
                p.at(u[1], v[1], base + 0.03),
                p.at(u[1], v[0], 1.0),
                p.at(u[0], v[0], 1.0),
            ],
            up,
        ),
        cap,
        Look::Flat,
    );
    out.add(
        facing(
            &[
                p.at(u[0], v[0], base),
                p.at(u[1], v[0], base),
                p.at(u[1], v[0], 1.0),
                p.at(u[0], v[0], 1.0),
            ],
            p.toward([0.9, 0.0, 0.9], [0.9, -0.1, 0.9]),
        ),
        cap,
        Look::Flat,
    );
    for (uu, lo_side) in [(u[0], true), (u[1], false)] {
        let way = if lo_side {
            p.toward([u[0], 0.03, 0.9], [u[0] - 0.1, 0.03, 0.9])
        } else {
            p.toward([u[1], 0.03, 0.9], [u[1] + 0.1, 0.03, 0.9])
        };
        out.add(
            facing(
                &[
                    p.at(uu, v[0], base),
                    p.at(uu, v[1], base),
                    p.at(uu, v[1], base + 0.03),
                    p.at(uu, v[0], 1.0),
                ],
                way,
            ),
            cap,
            Look::Flat,
        );
    }
    out.add(
        facing(
            &[
                p.at(u[0], v[1], base),
                p.at(u[1], v[1], base),
                p.at(u[1], v[1], base + 0.03),
                p.at(u[0], v[1], base + 0.03),
            ],
            p.toward([0.9, v[1], 0.85], [0.9, v[1] + 0.1, 0.85]),
        ),
        cap,
        Look::Flat,
    );
}

/// A window patch on a house wall, at the heights every window shares so
/// the painted face's grid stays small: the row's triangle budget is tight.
fn house_window(patches: &mut Vec<Patch>, s0: f32, s1: f32) {
    patches.push(window([s0, 0.3, s1, 0.72]));
}

/// One run of the fenced house's hedge along `u` at the `v` edge `edge`:
/// its top and its two vertical faces as single quads. `back` says the edge
/// is the lot's back (`v = 1` side), so the outer face is the other one.
fn hedge_run_u(out: &mut Model, p: &Placed, v: [f32; 2], back: bool, colour: Colour) {
    let (vo, vi) = if back { (v[1], v[0]) } else { (v[0], v[1]) };
    let up = p.toward([0.5, 0.5, 0.0], [0.5, 0.5, 1.0]);
    out.add(
        facing(
            &[
                p.at(0.0, v[0], FENCE_H),
                p.at(1.0, v[0], FENCE_H),
                p.at(1.0, v[1], FENCE_H),
                p.at(0.0, v[1], FENCE_H),
            ],
            up,
        ),
        colour,
        Look::Flat,
    );
    for (vv, out_way) in [
        (vo, if back { 1.0 } else { 0.0 }),
        (vi, if back { 0.0 } else { 1.0 }),
    ] {
        out.add(
            facing(
                &[
                    p.at(0.0, vv, 0.0),
                    p.at(1.0, vv, 0.0),
                    p.at(1.0, vv, FENCE_H),
                    p.at(0.0, vv, FENCE_H),
                ],
                p.toward([0.5, vv, 0.5], [0.5, out_way, 0.5]),
            ),
            colour,
            Look::Flat,
        );
    }
}

/// One run of the hedge along `v` at the `u` edge `u`, between `v` shares:
/// top and two vertical faces. `high` says the edge is the lot's `u = 1`
/// side, so the outer face is its far one.
fn hedge_run_v(out: &mut Model, p: &Placed, u: [f32; 2], v: [f32; 2], high: bool, colour: Colour) {
    let (uo, ui) = if high { (u[1], u[0]) } else { (u[0], u[1]) };
    let up = p.toward([0.5, 0.5, 0.0], [0.5, 0.5, 1.0]);
    out.add(
        facing(
            &[
                p.at(u[0], v[0], FENCE_H),
                p.at(u[1], v[0], FENCE_H),
                p.at(u[1], v[1], FENCE_H),
                p.at(u[0], v[1], FENCE_H),
            ],
            up,
        ),
        colour,
        Look::Flat,
    );
    for (uu, out_way) in [
        (uo, if high { 1.0 } else { 0.0 }),
        (ui, if high { 0.0 } else { 1.0 }),
    ] {
        out.add(
            facing(
                &[
                    p.at(uu, v[0], 0.0),
                    p.at(uu, v[1], 0.0),
                    p.at(uu, v[1], FENCE_H),
                    p.at(uu, v[0], FENCE_H),
                ],
                p.toward([uu, 0.5, 0.5], [out_way, 0.5, 0.5]),
            ),
            colour,
            Look::Flat,
        );
    }
}

/// The fenced house: a thin dark hedge right round the lot's edge reaching
/// its sides, with a gate gap and taller posts on the yard side, and the
/// white house against the front end on the `u = 0` side under a slate hip
/// roof, ridge along `v`. The door is on the long wall facing the yard
/// (`u = 1` of the house) under its own little porch roof, with windows
/// beside it and in both hip ends.
fn fenced(out: &mut Model, p: &Placed, fine: bool) {
    let hedge = swatch::FOLIAGE_DARK.darker(0.08);
    let shell = [HOUSE_U, HOUSE_V, [0.0, HOUSE_EAVE]];

    // The hedge: front and back runs full width, the far side run between
    // them, and the yard-side (`u = 1`) run in two lengths leaving the gate
    // gap, its jambs closed by two taller posts.
    hedge_run_u(out, p, [0.0, FENCE_T], false, hedge);
    hedge_run_u(out, p, [1.0 - FENCE_T, 1.0], true, hedge);
    hedge_run_v(
        out,
        p,
        [0.0, FENCE_T],
        [FENCE_T, 1.0 - FENCE_T],
        false,
        hedge,
    );
    let yard_u = [1.0 - FENCE_T, 1.0];
    hedge_run_v(out, p, yard_u, [FENCE_T, GATE_V[0]], true, hedge);
    hedge_run_v(out, p, yard_u, [GATE_V[1], 1.0 - FENCE_T], true, hedge);
    for v in [
        [GATE_V[0] - 0.017, GATE_V[0] + 0.017],
        [GATE_V[1] - 0.017, GATE_V[1] + 0.017],
    ] {
        solid_block(
            out,
            p,
            [yard_u[0] - 0.008, 1.0],
            v,
            [0.0, FENCE_H + 0.045],
            hedge.darker(0.18),
        );
    }

    // The long wall facing the yard: a green door in a timber frame, a
    // window beside it, and in the fine form a kick plate and a second
    // window. Patch edges are kept to few shared heights and widths, so
    // each painted face stays a small grid.
    let mut yard = vec![
        Patch::new([0.40, 0.0, 0.60, 0.72], swatch::WOOD),
        Patch::new([0.425, 0.0, 0.575, 0.68], swatch::GREEN.darker(0.3)),
    ];
    house_window(&mut yard, 0.14, 0.30);
    if fine {
        yard.push(Patch::new(
            [0.425, 0.0, 0.575, 0.12],
            swatch::GREEN.darker(0.42),
        ));
        house_window(&mut yard, 0.70, 0.86);
    }
    painted(out, p, shell, Face::High, p.wall, &yard);

    // A little porch roof over the yard door: one sloped slate slab off the
    // wall, with a darker lip along its outer edge.
    let (pv0, pv1) = (0.29, 0.49);
    let hu = HOUSE_U[1];
    out.add(
        facing(
            &[
                p.at(hu - 0.02, pv0, 0.42),
                p.at(hu - 0.02, pv1, 0.42),
                p.at(hu + 0.075, pv1, 0.33),
                p.at(hu + 0.075, pv0, 0.33),
            ],
            p.toward([hu, 0.39, 0.3], [hu + 0.1, 0.39, 0.5]),
        ),
        p.roof,
        Look::Flat,
    );
    out.add(
        facing(
            &[
                p.at(hu + 0.075, pv0, 0.33),
                p.at(hu + 0.075, pv1, 0.33),
                p.at(hu + 0.075, pv1, 0.29),
                p.at(hu + 0.075, pv0, 0.29),
            ],
            p.toward([hu, 0.39, 0.3], [hu + 0.1, 0.39, 0.3]),
        ),
        p.roof.darker(0.15),
        Look::Flat,
    );

    // The long wall against the lot's edge.
    let mut edge = Vec::new();
    if fine {
        house_window(&mut edge, 0.14, 0.30);
        house_window(&mut edge, 0.70, 0.86);
    } else {
        house_window(&mut edge, 0.40, 0.60);
    }
    painted(out, p, shell, Face::Low, p.wall, &edge);

    // Both gable ends.
    for face in [Face::Back, Face::Front] {
        let mut patches = Vec::new();
        if fine && matches!(face, Face::Back) {
            house_window(&mut patches, 0.18, 0.38);
            house_window(&mut patches, 0.62, 0.82);
        } else {
            house_window(&mut patches, 0.38, 0.62);
        }
        painted(out, p, shell, face, p.wall, &patches);
    }

    // The slate hip roof, its ridge along `v` stopping at [`HOUSE_RIDGE`].
    let (lo, hi) = corners(p, HOUSE_U, HOUSE_V, [HOUSE_EAVE, HOUSE_RIDGE]);
    let along_x = !matches!(p.front, crate::space::Side::S | crate::space::Side::N);
    if let Ok(bounds) = crate::space::Box3::try_new(lo, hi) {
        let built = roof(
            bounds,
            Roof::Hip,
            Plan::Rect,
            along_x,
            p.front,
            p.roof,
            p.wall.darker(0.05),
            2,
        );
        out.push(built.model);
    }

    // A brick chimney on the ridge at mid-length, standing clearly above
    // it to the box's top.
    solid_block(
        out,
        p,
        [0.26, 0.31],
        [0.36, 0.44],
        [0.55, 1.0],
        swatch::BRICK.darker(0.25),
    );

    // The walkway from the doorstep out through the gate, paved, in the
    // fine form.
    if fine {
        level(out, p, [HOUSE_U[1] + 0.05, 1.0], WALK_V, 0.025, WALK);
        out.ground(GroundKind::Tarmac, |c| c == WALK.0);
    }

    // The doorstep in the yard, in the fine form.
    if fine {
        solid_block(
            out,
            p,
            [HOUSE_U[1], HOUSE_U[1] + 0.05],
            [0.34, 0.44],
            [0.0, 0.035],
            swatch::ROCK.lighter(0.1),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::Building;
    use super::*;
    use crate::model::{FitMode, Model};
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

    const ROW: &str = r#"{ kind = "plain_block", front = "s", features = ["end_wall"] }"#;
    /// The 0x4094 row's box and `(tris, near)` from `shapes.csv`.
    const SIZE: [f32; 3] = [3.66, 1.96, 5.38];
    const ROW_BUDGET: (u32, u32) = (18, 0);

    #[test]
    fn plain_block_fills_its_box_within_the_rows_budget_and_drops_nothing() {
        let fine = draw(
            Piece::EndWall,
            &placed(SIZE, Side::S, swatch::BRICK, swatch::SAND.darker(0.18)),
            true,
        );
        let budget = budget(ROW_BUDGET.0, ROW_BUDGET.1);
        assert!(
            fine.tris() <= budget,
            "fine form {} over row budget {budget}",
            fine.tris()
        );
        let case = RecipeCase {
            label: "0x4094",
            params: toml_row(ROW).try_into().unwrap(),
            toml: ROW,
            flat: false,
        };
        check_rows::<Building>(
            &[(case, &[([4.0, 6.0, 4.0], ROW_BUDGET), (SIZE, ROW_BUDGET)])],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    const SHOP_ROW: &str = r#"{ kind = "corner_shop", front = "n" }"#;
    /// The 0x402B row's box and `(tris, near)` from `shapes.csv`.
    const SHOP_SIZE: [f32; 3] = [3.34, 3.75, 7.51];
    const SHOP_BUDGET: (u32, u32) = (74, 0);

    #[test]
    fn corner_shop_fills_its_box_within_the_rows_budget_and_drops_nothing() {
        let case = RecipeCase {
            label: "0x402B",
            params: toml_row(SHOP_ROW).try_into().unwrap(),
            toml: SHOP_ROW,
            flat: false,
        };
        check_rows::<Building>(
            &[(
                case,
                &[([4.0, 6.0, 4.0], SHOP_BUDGET), (SHOP_SIZE, SHOP_BUDGET)],
            )],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
        // The fine form fits the row's budget whole: nothing is left out at it.
        let placed = placed(SHOP_SIZE, Side::N, swatch::GREY, swatch::GREY.darker(0.1));
        let fine = draw(Piece::CornerShop, &placed, true);
        let budget = budget(SHOP_BUDGET.0, SHOP_BUDGET.1);
        assert!(
            fine.tris() <= budget,
            "fine form {} over row budget {budget}",
            fine.tris()
        );
    }

    const FENCED_ROW: &str = r#"{ kind = "house", features = ["fenced"] }"#;
    /// The 0x06A4 row's box and `(tris, near)` from `shapes.csv`; its far
    /// stand-in 0x06A7 carries `(10, 0)`.
    const FENCED_SIZE: [f32; 3] = [8.0, 2.2, 8.0];
    const FENCED_BUDGET: (u32, u32) = (30, 16);
    const FENCED_FAR_BUDGET: (u32, u32) = (10, 0);

    #[test]
    fn fenced_house_fills_its_box_within_the_rows_budget_and_drops_nothing() {
        let case = |label| RecipeCase {
            label,
            params: toml_row(FENCED_ROW).try_into().unwrap(),
            toml: FENCED_ROW,
            flat: false,
        };
        check_rows::<Building>(
            &[
                (case("0x06A4"), &[(FENCED_SIZE, FENCED_BUDGET)]),
                (case("0x06A7"), &[(FENCED_SIZE, FENCED_FAR_BUDGET)]),
            ],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
        // The fine form fits the near row's budget whole, and the coarse
        // form (the far row's, with the fine marks dropped) the far budget.
        let placed = placed(
            FENCED_SIZE,
            Side::S,
            swatch::WHITE,
            swatch::NAVY_GREY.darker(0.08),
        );
        let fine = draw(Piece::FencedHouse, &placed, true);
        let near = budget(FENCED_BUDGET.0, FENCED_BUDGET.1);
        assert!(
            fine.tris() <= near,
            "fine form {} over row budget {near}",
            fine.tris()
        );
        let coarse = draw(Piece::FencedHouse, &placed, false);
        let far = budget(FENCED_FAR_BUDGET.0, FENCED_FAR_BUDGET.1);
        assert!(
            coarse.tris() <= far,
            "coarse form {} over far budget {far}",
            coarse.tris()
        );
    }

    /// The heights of the upward faces over the middle of a box `len` deep.
    fn middle_tops(model: &Model, len: f32) -> Vec<f32> {
        model
            .solids
            .iter()
            .flat_map(|s| s.solid.faces.iter().map(|f| s.solid.corners(*f)))
            .filter(|c| {
                let z = (c[0][2] + c[1][2] + c[2][2]) / 3.0;
                crate::solid::unit(crate::solid::facet(*c))[1] > 0.99 && z.abs() < 0.25 * len
            })
            .flat_map(|c| c.map(|p| p[1]))
            .collect()
    }

    #[test]
    fn pub_block_has_a_level_roof_below_its_end_wall() {
        let placed = placed(SIZE, Side::S, swatch::BRICK, swatch::SAND);
        let tops = middle_tops(&draw(Piece::EndWall, &placed, true), SIZE[2]);
        let roof = *tops.first().expect("a roof");
        assert!(roof < SIZE[1], "{roof} is not below the end wall");
        assert!(tops.iter().all(|y| (y - roof).abs() < 1e-3), "{tops:?}");
    }
}
