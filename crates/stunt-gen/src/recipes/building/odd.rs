//! Odd small buildings and lots (#3458, batch C): a red framed-glass phone
//! booth, a blue portable toilet, a parking-gate booth with a barrier arm, a
//! drive-in cinema lot and a hall beside a walled water basin. Each is our
//! own massing in shares of its box (`u` along the front, `v` back from it,
//! `t` up); signs carry pictograms only, never lettering.

use stunt_core::contracts::GroundKind;

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::Patch;
use crate::recipe::Budget;
use crate::solid::{Solid, facing, taper_box};

use super::lots::{Face, corners, gable, level, painted, solid_block, wall_face, window};
use super::marks::{face_rect, ground_rect};
use super::trim::Placed;
use super::{BuildingParams, Frame, Mass, Trim};

/// One piece of the batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Red framed glass on all sides, on a plinth under a handset header
    /// band and a stepped domed cap.
    PhoneBooth,
    /// A blue tapered cabin with a door, a pale roof and a vent pipe.
    PortableToilet,
    /// A pale green gate booth on a paved island, its striped arm resting
    /// horizontally on a post.
    ParkGate,
    /// A tall screen over a low fenced paved field with speaker posts and a
    /// ticket booth.
    DriveIn,
    /// A hall behind a wall beside a water basin with two jetties.
    BasinHall,
}

fn whole(f: Frame, piece: Piece, wall: Colour, roof: Colour) -> BuildingParams {
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Odd(piece)),
        ..Mass::default()
    };
    BuildingParams::authored(wall, f.front, vec![mass]).with_roof_colour(roof)
}

/// A phone booth: one mass filling its box.
pub(super) fn phone_booth(f: Frame) -> BuildingParams {
    whole(f, Piece::PhoneBooth, swatch::RED, swatch::DARK_RED)
}

/// A portable toilet: one mass filling its box.
pub(super) fn portable_toilet(f: Frame) -> BuildingParams {
    whole(
        f,
        Piece::PortableToilet,
        swatch::BLUE.darker(0.35),
        swatch::WALL,
    )
}

/// A parking gate: one mass filling its box.
pub(super) fn park_gate(f: Frame) -> BuildingParams {
    whole(
        f,
        Piece::ParkGate,
        Colour::rgb(118, 158, 118),
        swatch::GREY.darker(0.18),
    )
}

/// A drive-in cinema lot: one mass filling its box.
pub(super) fn drive_in(f: Frame) -> BuildingParams {
    whole(f, Piece::DriveIn, swatch::GREY, swatch::NAVY_GREY)
}

/// A basin hall: one mass filling its box.
pub(super) fn basin_hall(f: Frame) -> BuildingParams {
    whole(
        f,
        Piece::BasinHall,
        swatch::WOOD.darker(0.30),
        swatch::GREY.darker(0.25),
    )
}

/// The model of `piece` at `p`, in shares of its box.
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::PhoneBooth => phone(&mut out, p, fine),
        Piece::PortableToilet => toilet(&mut out, p, fine),
        Piece::ParkGate => gate(&mut out, p, fine),
        Piece::DriveIn => drive_in_lot(&mut out, p, fine),
        Piece::BasinHall => basin(&mut out, p, fine),
    }
    out
}

/// The corners of a flat octagon disc centred at (`s`, `t`) in face shares.
fn disc(s: f32, t: f32, rs: f32, rt: f32) -> [[f32; 2]; 8] {
    let c = core::f32::consts::FRAC_1_SQRT_2;
    [
        [s + rs, t],
        [s + rs * c, t + rt * c],
        [s, t + rt],
        [s - rs * c, t + rt * c],
        [s - rs, t],
        [s - rs * c, t - rt * c],
        [s, t - rt],
        [s + rs * c, t - rt * c],
    ]
}

/// The phone booth: a red booth on a plinth filling its box, its
/// walls a narrow grid of four rows of panes (two columns, three on the
/// fine form's sides away from the door) over a dark kick plate, a door
/// handle by the front's centre stile in the fine form, a darker red
/// header band carrying a white handset pictogram front and back, and a
/// shallow stepped cap — an overhanging eave, then two shrinking tiers —
/// reaching the box's top.
fn phone(out: &mut Model, p: &Placed, fine: bool) {
    let frame = p.wall;
    // The plinth: one full-width dark step under the inset walls.
    solid_block(
        out,
        p,
        [0.0, 1.0],
        [0.0, 1.0],
        [0.0, 0.08],
        swatch::NAVY_GREY.darker(0.30),
    );
    // The glazed walls, inset from the plinth's edge.
    let shell = [[0.06, 0.94], [0.06, 0.94], [0.08, 0.76]];
    let rows: [[f32; 2]; 4] = [
        [0.14, 0.306],
        [0.351, 0.517],
        [0.562, 0.728],
        [0.773, 0.939],
    ];
    for side in [Face::Front, Face::Back, Face::Low, Face::High] {
        // Three columns on the fine form's plain faces; the front door and
        // the coarse form keep two. The gaps between panes are the red frame.
        let cols: &[[f32; 2]] = if fine && !matches!(side, Face::Front) {
            &[[0.18, 0.367], [0.407, 0.593], [0.633, 0.82]]
        } else {
            &[[0.18, 0.48], [0.52, 0.82]]
        };
        let mut patches = vec![Patch::new([0.0, 0.0, 1.0, 0.10], frame.darker(0.25))];
        for t in rows {
            for c in cols {
                patches.push(window([c[0], t[0], c[1], t[1]]));
            }
        }
        painted(out, p, shell, side, frame, &patches);
    }
    if fine {
        // The door's handle, a decal beside the front's centre stile.
        if let Some(face) = wall_face(p, shell[0], shell[1], shell[2], Face::Front) {
            face_rect(out, &face, [0.505, 0.42, 0.535, 0.52], swatch::CHROME);
        }
    }
    // The darker red header band round all sides, inset like the walls.
    let band = [[0.06, 0.94], [0.06, 0.94], [0.76, 0.88]];
    let header = frame.darker(0.18);
    for side in [Face::Front, Face::Back, Face::Low, Face::High] {
        painted(out, p, band, side, header, &[]);
    }
    // A white handset pictogram centred on the header, front and back: a
    // top bar, two drops and two wider feet, rects that touch, never overlap.
    for side in [Face::Front, Face::Back] {
        if let Some(face) = wall_face(p, band[0], band[1], band[2], side) {
            for rect in [
                [0.37, 0.64, 0.63, 0.83],
                [0.37, 0.40, 0.45, 0.64],
                [0.55, 0.40, 0.63, 0.64],
                [0.32, 0.18, 0.46, 0.40],
                [0.54, 0.18, 0.68, 0.40],
            ] {
                face_rect(out, &face, rect, swatch::WHITE);
            }
        }
    }
    // The shallow stepped cap: a full-width eave slab overhanging the
    // walls, then two shrinking tiers to the box's top.
    solid_block(out, p, [0.0, 1.0], [0.0, 1.0], [0.88, 0.92], p.roof);
    solid_block(
        out,
        p,
        [0.10, 0.90],
        [0.10, 0.90],
        [0.92, 0.96],
        p.roof.darker(0.10),
    );
    solid_block(
        out,
        p,
        [0.24, 0.76],
        [0.24, 0.76],
        [0.96, 1.0],
        p.roof.darker(0.20),
    );
}

/// The portable toilet: a blue tapered cabin on a dark skid, a sloped door
/// on its front slant with slits and a handle, a pale roof slab overhanging
/// the taper, and a vent pipe rising through the roof to the box's top.
fn toilet(out: &mut Model, p: &Placed, fine: bool) {
    let cabin = swatch::BLUE.darker(0.35);
    // The skid the cabin stands on, nearly filling the box.
    solid_block(
        out,
        p,
        [0.01, 0.99],
        [0.01, 0.99],
        [0.0, 0.05],
        cabin.darker(0.35),
    );
    // The tapered cabin, wide at the foot and narrower at the top.
    let (lo, hi) = corners(p, [0.03, 0.97], [0.04, 0.96], [0.03, 0.80]);
    out.add(
        taper_box([0.14, 0.14, 0.12, 0.12], false).fit(lo, hi),
        cabin,
        Look::Flat,
    );
    // The door, a quad on the front slant (the `v` share moves back as `t`
    // rises by the taper), stepped just proud of the cabin's face.
    let door_v = |t: f32| 0.04 - 0.008 + 0.12 * 0.92 * ((t - 0.03) / 0.77);
    let quad = |u: [f32; 2], t: [f32; 2], proud: f32| {
        [
            p.at(u[0], door_v(t[0]) - proud, t[0]),
            p.at(u[1], door_v(t[0]) - proud, t[0]),
            p.at(u[1], door_v(t[1]) - proud, t[1]),
            p.at(u[0], door_v(t[1]) - proud, t[1]),
        ]
    };
    let way = p.toward([0.5, 0.2, 0.3], [0.5, -0.8, 0.45]);
    out.add(
        facing(&quad([0.34, 0.66], [0.07, 0.66], 0.0), way),
        cabin.lighter(0.18),
        Look::Flat,
    );
    out.add(
        facing(&quad([0.60, 0.645], [0.30, 0.36], 0.012), way),
        swatch::CHROME,
        Look::Flat,
    );
    if fine {
        for t in [[0.50, 0.54], [0.57, 0.61]] {
            out.add(
                facing(&quad([0.40, 0.60], t, 0.006), way),
                cabin.darker(0.3),
                Look::Flat,
            );
        }
    }
    // The pale roof slab over the taper's top, its underside inside the
    // cabin so no two faces share a plane.
    solid_block(out, p, [0.13, 0.87], [0.15, 0.85], [0.79, 0.88], p.roof);
    // The vent pipe through the roof to the box's top.
    let (lo, hi) = corners(p, [0.61, 0.72], [0.30, 0.41], [0.82, 1.0]);
    out.add(
        Solid::cylinder(1.0, 1.0, 6).fit(lo, hi),
        swatch::GREY.darker(0.15),
        Look::Flat,
    );
    if fine {
        let (lo, hi) = corners(p, [0.59, 0.74], [0.28, 0.43], [0.88, 0.93]);
        out.add(
            Solid::cylinder(1.0, 1.0, 6).fit(lo, hi),
            swatch::GREY.darker(0.3),
            Look::Flat,
        );
    }
}

/// Where the gate booth stands, `[u, v]`, and its wall top.
const BOOTH_U: [f32; 2] = [0.06, 0.44];
const BOOTH_V: [f32; 2] = [0.36, 0.90];
const BOOTH_TOP: f32 = 0.89;

/// The parking gate: a paved island filling the box, a muted sage booth on
/// it at the back-left with a windowed front under a blue sign board
/// carrying a white car pictogram, a flat roof slab to the box's top, and a
/// striped barrier arm resting horizontally on its post beside the booth.
fn gate(out: &mut Model, p: &Placed, fine: bool) {
    // The paved island.
    let island = swatch::ROCK.darker(0.12);
    solid_block(out, p, [0.01, 0.99], [0.01, 0.99], [0.0, 0.05], island);
    out.ground(GroundKind::Tarmac, |c| c == island.0);

    // The booth's walls from the island top to under its roof slab.
    let shell = [BOOTH_U, BOOTH_V, [0.05, BOOTH_TOP]];
    let front_patches = vec![
        Patch::new([0.10, 0.60, 0.90, 0.94], swatch::BLUE.darker(0.18)),
        window([0.18, 0.14, 0.82, 0.50]),
    ];
    painted(out, p, shell, Face::Front, p.wall, &front_patches);
    // A white car pictogram on the blue sign board: cabin, body and two
    // wheels are rects that touch but never overlap.
    if let Some(face) = wall_face(p, shell[0], shell[1], shell[2], Face::Front) {
        let ink = swatch::WHITE;
        for rect in [
            [0.36, 0.82, 0.64, 0.92],
            [0.24, 0.70, 0.76, 0.80],
            [0.30, 0.63, 0.40, 0.685],
            [0.60, 0.63, 0.70, 0.685],
        ] {
            face_rect(out, &face, rect, ink);
        }
        if fine {
            face_rect(out, &face, [0.78, 0.16, 0.82, 0.30], swatch::CHROME);
        }
    }
    for side in [Face::Low, Face::High] {
        let mut patches = vec![window([0.22, 0.30, 0.78, 0.68])];
        if fine {
            patches.push(Patch::new([0.44, 0.0, 0.56, 0.62], p.wall.darker(0.2)));
        }
        painted(out, p, shell, side, p.wall, &patches);
    }
    let mut back = vec![window([0.30, 0.34, 0.70, 0.66])];
    if fine {
        back.push(Patch::new([0.42, 0.0, 0.58, 0.30], p.wall.darker(0.2)));
    }
    painted(out, p, shell, Face::Back, p.wall, &back);
    // The flat roof slab over the booth, to the box's top, with a darker
    // eave line in the fine form.
    solid_block(
        out,
        p,
        [BOOTH_U[0] - 0.02, BOOTH_U[1] + 0.02],
        [BOOTH_V[0] - 0.02, BOOTH_V[1] + 0.02],
        [BOOTH_TOP, 1.0],
        p.roof,
    );

    // The barrier post on the island, with a red cap and (in the fine form)
    // a warning light on top.
    solid_block(
        out,
        p,
        [0.78, 0.87],
        [0.52, 0.68],
        [0.05, 0.60],
        swatch::WHITE,
    );
    solid_block(
        out,
        p,
        [0.775, 0.875],
        [0.515, 0.685],
        [0.60, 0.66],
        swatch::RED,
    );
    if fine {
        solid_block(
            out,
            p,
            [0.805, 0.845],
            [0.565, 0.635],
            [0.66, 0.74],
            swatch::RED,
        );
    }
    // The striped arm resting on the post, running back to the booth:
    // alternating red and white segments, coarser when not fine.
    let segs: &[[f32; 2]] = if fine {
        &[
            [0.44, 0.55],
            [0.55, 0.66],
            [0.66, 0.77],
            [0.77, 0.88],
            [0.88, 0.96],
        ]
    } else {
        &[[0.44, 0.62], [0.62, 0.80], [0.80, 0.96]]
    };
    for (k, u) in segs.iter().enumerate() {
        let colour = if k % 2 == 0 {
            swatch::RED
        } else {
            swatch::WHITE
        };
        solid_block(out, p, *u, [0.575, 0.625], [0.63, 0.69], colour);
    }
}

/// The screen's `[u, v]` and height span.
const SCREEN_U: [f32; 2] = [0.18, 0.82];
const SCREEN_V: [f32; 2] = [0.84, 0.90];
const SCREEN_T: [f32; 2] = [0.28, 1.0];

/// The drive-in: a paved lot filling the box, a low fence round its edge,
/// a tall screen at the back end showing our own sun-and-hills picture on
/// braced legs, rows of speaker posts over the lot with bay lines, and a
/// small ticket booth at the front-left corner.
fn drive_in_lot(out: &mut Model, p: &Placed, fine: bool) {
    // The paved field.
    let lot = swatch::ASPHALT;
    level(out, p, [0.0, 1.0], [0.0, 1.0], 0.012, lot);
    out.ground(GroundKind::Tarmac, |c| c == lot.0);
    if fine {
        for u in [0.10, 0.32, 0.54, 0.76] {
            ground_rect(out, p, 0.012, [u, u + 0.008], [0.16, 0.78], swatch::WHITE);
        }
    }

    // The low fence round the lot's edge, with taller corner posts.
    let fence = swatch::ROCK.darker(0.15);
    solid_block(out, p, [0.0, 1.0], [0.0, 0.02], [0.0, 0.055], fence);
    solid_block(out, p, [0.0, 1.0], [0.98, 1.0], [0.0, 0.055], fence);
    solid_block(out, p, [0.0, 0.02], [0.02, 0.98], [0.0, 0.055], fence);
    solid_block(out, p, [0.98, 1.0], [0.02, 0.98], [0.0, 0.055], fence);
    if fine {
        for (u, v) in [
            ([0.0, 0.035], [0.0, 0.035]),
            ([0.965, 1.0], [0.0, 0.035]),
            ([0.0, 0.035], [0.965, 1.0]),
            ([0.965, 1.0], [0.965, 1.0]),
        ] {
            solid_block(out, p, u, v, [0.0, 0.09], fence);
        }
    }

    // Speaker posts in two rows over the lot, each with a head turned to
    // the screen; the fine form adds a cap.
    for uc in [0.18, 0.38, 0.58, 0.78] {
        for vc in [0.30, 0.55] {
            solid_block(
                out,
                p,
                [uc - 0.007, uc + 0.007],
                [vc - 0.007, vc + 0.007],
                [0.012, 0.10],
                swatch::GREY.darker(0.25),
            );
            solid_block(
                out,
                p,
                [uc - 0.018, uc + 0.018],
                [vc - 0.010, vc + 0.020],
                [0.10, 0.16],
                swatch::GREY.darker(0.1),
            );
            if fine {
                solid_block(
                    out,
                    p,
                    [uc - 0.020, uc + 0.020],
                    [vc - 0.012, vc + 0.022],
                    [0.16, 0.185],
                    swatch::GREY.darker(0.3),
                );
            }
        }
    }

    // The ticket booth at the front-left corner.
    let booth = [[0.03, 0.19], [0.03, 0.20], [0.0, 0.22]];
    let eave = Patch::new([0.0, 0.82, 1.0, 1.0], swatch::RED.darker(0.1));
    painted(
        out,
        p,
        booth,
        Face::Front,
        swatch::WALL,
        &[eave, window([0.22, 0.28, 0.78, 0.72])],
    );
    for side in [Face::Low, Face::High, Face::Back] {
        let mut patches = vec![eave];
        if fine {
            patches.push(window([0.25, 0.32, 0.75, 0.70]));
        }
        painted(out, p, booth, side, swatch::WALL, &patches);
    }
    solid_block(
        out,
        p,
        [0.02, 0.20],
        [0.02, 0.21],
        [0.22, 0.26],
        swatch::RED.darker(0.25),
    );

    // The screen's legs and braces behind it.
    let leg = swatch::NAVY_GREY;
    for u in [[0.26, 0.33], [0.67, 0.74]] {
        solid_block(out, p, u, [0.90, 0.96], [0.0, SCREEN_T[0]], leg);
        let uc = f32::midpoint(u[0], u[1]);
        let brace = [
            p.at(uc - 0.015, 0.95, 0.24),
            p.at(uc + 0.015, 0.95, 0.24),
            p.at(uc + 0.015, SCREEN_V[1], 0.60),
            p.at(uc - 0.015, SCREEN_V[1], 0.60),
        ];
        let way = p.toward([uc, 0.92, 0.4], [uc, 1.0, 0.55]);
        out.add(facing(&brace, way), leg, Look::Flat);
    }
    solid_block(out, p, SCREEN_U, SCREEN_V, [0.24, SCREEN_T[0]], leg);
    // The screen itself: a painted front showing our sun and hills, plain
    // back and sides, a frame band top and bottom, a level top edge.
    let shell = [SCREEN_U, SCREEN_V, SCREEN_T];
    let sky = swatch::BLUE;
    let frame = swatch::NAVY_GREY;
    let patches = vec![
        Patch::new([0.0, 0.90, 1.0, 1.0], frame),
        Patch::new([0.0, 0.0, 1.0, 0.08], frame),
        Patch::new([0.0, 0.30, 0.05, 0.90], frame),
        Patch::new([0.95, 0.30, 1.0, 0.90], frame),
        Patch::new([0.05, 0.08, 0.48, 0.34], swatch::GREEN.darker(0.12)),
        Patch::new([0.48, 0.08, 0.95, 0.26], swatch::GREEN),
    ];
    painted(out, p, shell, Face::Front, sky, &patches);
    if fine && let Some(face) = wall_face(p, shell[0], shell[1], shell[2], Face::Front) {
        out.try_decal(
            &mut Budget(u32::MAX),
            &face,
            0.01,
            &disc(0.70, 0.68, 0.11, 0.20),
            swatch::GOLD,
        );
    }
    painted(out, p, shell, Face::Back, frame.lighter(0.15), &[]);
    for side in [Face::Low, Face::High] {
        painted(out, p, shell, side, frame, &[]);
    }
    level(out, p, SCREEN_U, SCREEN_V, SCREEN_T[1], frame);
}

/// The hall's `[u, v]` footprint and its wall top.
const HALL_U: [f32; 2] = [0.56, 0.96];
const HALL_V: [f32; 2] = [0.38, 0.96];
const HALL_EAVE: f32 = 0.55;

/// The basin hall: a paved-earth base over the box, a gabled hall at the
/// back-left behind a walled front with a gate gap, a stone wall down its
/// side, and a rimmed water basin beside it with two timber jetties. The
/// basin's level faces are marked [`GroundKind::Water`].
fn basin(out: &mut Model, p: &Placed, fine: bool) {
    // The base ground.
    let base = swatch::ROCK.darker(0.30);
    level(out, p, [0.0, 1.0], [0.0, 1.0], 0.008, base);
    out.ground(GroundKind::Tarmac, |c| c == base.0);

    // The hall: painted walls under a gable roof rising near the box's top,
    // its chimney standing clear to the top.
    let shell = [HALL_U, HALL_V, [0.0, HALL_EAVE]];
    let mut front = vec![
        Patch::new([0.40, 0.0, 0.60, 0.62], swatch::DARK_WOOD),
        window([0.08, 0.38, 0.30, 0.78]),
        window([0.70, 0.38, 0.92, 0.78]),
    ];
    if fine {
        front.push(Patch::new(
            [0.43, 0.62, 0.57, 0.88],
            swatch::GOLD.darker(0.1),
        ));
        front.push(Patch::new([0.545, 0.26, 0.575, 0.34], swatch::CHROME));
    }
    painted(out, p, shell, Face::Front, p.wall, &front);
    for side in [Face::Low, Face::High] {
        let mut patches = Vec::new();
        if fine {
            patches.push(window([0.18, 0.38, 0.42, 0.78]));
            patches.push(window([0.58, 0.38, 0.82, 0.78]));
        } else {
            patches.push(window([0.32, 0.38, 0.68, 0.78]));
        }
        painted(out, p, shell, side, p.wall, &patches);
    }
    let mut back = Vec::new();
    if fine {
        back.push(window([0.30, 0.40, 0.50, 0.76]));
        back.push(window([0.56, 0.40, 0.76, 0.76]));
    }
    painted(out, p, shell, Face::Back, p.wall, &back);
    gable(
        out,
        p,
        [HALL_U, HALL_V, [HALL_EAVE, 0.92]],
        true,
        p.roof,
        p.wall.darker(0.08),
    );
    solid_block(
        out,
        p,
        [0.74, 0.80],
        [0.58, 0.66],
        [0.75, 1.0],
        swatch::BRICK.darker(0.25),
    );
    if fine {
        solid_block(
            out,
            p,
            [0.88, 0.96],
            [0.35, 0.38],
            [0.0, 0.03],
            swatch::ROCK.lighter(0.08),
        );
    }

    // The wall in front of the hall, with a gate gap and taller gate posts.
    let wall = swatch::ROCK.darker(0.18);
    solid_block(out, p, [0.54, 0.76], [0.30, 0.345], [0.0, 0.28], wall);
    solid_block(out, p, [0.84, 0.98], [0.30, 0.345], [0.0, 0.28], wall);
    for u in [[0.745, 0.775], [0.825, 0.855]] {
        solid_block(out, p, u, [0.295, 0.35], [0.0, 0.34], wall.darker(0.15));
    }
    // The long wall down the hall's side, toward the basin.
    solid_block(out, p, [0.49, 0.53], [0.06, 0.98], [0.0, 0.28], wall);

    // The basin: a stone rim round open water, marked as water.
    let rim = swatch::ROCK.darker(0.08);
    solid_block(out, p, [0.03, 0.08], [0.06, 0.94], [0.0, 0.045], rim);
    solid_block(out, p, [0.44, 0.49], [0.06, 0.94], [0.0, 0.045], rim);
    solid_block(out, p, [0.08, 0.44], [0.06, 0.11], [0.0, 0.045], rim);
    solid_block(out, p, [0.08, 0.44], [0.89, 0.94], [0.0, 0.045], rim);
    level(out, p, [0.08, 0.44], [0.11, 0.89], 0.02, swatch::WATER);
    out.ground(GroundKind::Water, |c| c == swatch::WATER.0);

    // Two timber jetties reaching into the basin from its west rim, with
    // mooring posts at their ends in the fine form.
    for v in [[0.30, 0.37], [0.62, 0.69]] {
        solid_block(out, p, [0.24, 0.44], v, [0.0, 0.055], swatch::WOOD);
        if fine {
            for vv in [[v[0] + 0.008, v[0] + 0.028], [v[1] - 0.028, v[1] - 0.008]] {
                solid_block(out, p, [0.245, 0.275], vv, [0.055, 0.13], swatch::DARK_WOOD);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Building;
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

    /// One row: its piece, toml, box and `(tris, placed)` from `shapes.csv`
    /// (plus `placed` in `far-shapes.csv` where a far version replaces it).
    type Row = (
        Piece,
        &'static str,
        &'static str,
        [f32; 3],
        (u32, u32),
        Colour,
        Colour,
    );

    fn rows() -> [Row; 5] {
        [
            (
                Piece::PhoneBooth,
                "0x3F34",
                r#"{ kind = "phone_booth", front = "n" }"#,
                [0.4, 0.8, 0.4],
                (34, 0),
                swatch::RED,
                swatch::DARK_RED,
            ),
            (
                Piece::PortableToilet,
                "0x3F35",
                r#"{ kind = "portable_toilet", front = "n" }"#,
                [0.74, 1.11, 0.74],
                (28, 0),
                swatch::BLUE.darker(0.35),
                swatch::WALL,
            ),
            (
                Piece::ParkGate,
                "0x405A",
                r#"{ kind = "park_gate", front = "n" }"#,
                [1.53, 1.01, 1.1],
                (99, 0),
                Colour::rgb(118, 158, 118),
                swatch::GREY.darker(0.18),
            ),
            (
                Piece::DriveIn,
                "0x402A",
                r#"{ kind = "drive_in", front = "n" }"#,
                [24.32, 14.74, 23.22],
                (372, 0),
                swatch::GREY,
                swatch::NAVY_GREY,
            ),
            (
                // Near 1 in `shapes.csv` plus the far `0x0351` group's placed 1.
                Piece::BasinHall,
                "0x034F",
                r#"{ kind = "basin_hall", front = "n" }"#,
                [40.0, 10.0, 40.0],
                (74, 2),
                swatch::WOOD.darker(0.30),
                swatch::GREY.darker(0.25),
            ),
        ]
    }

    #[test]
    fn odd_rows_fill_their_box_within_the_rows_budget_and_drop_nothing() {
        for (piece, label, toml, size, pair, wall, roof) in rows() {
            let case = RecipeCase {
                label,
                params: toml_row(toml).try_into().unwrap(),
                toml,
                flat: false,
            };
            check_rows::<Building>(
                &[(case, &[(size, pair)])],
                CheckOpts {
                    fit: FitMode::Exact,
                    closed_solids: false,
                    allow_empty: false,
                },
            );
            let limit = budget(pair.0, pair.1);
            let at = placed(size, Side::S, wall, roof);
            for fine in [true, false] {
                let model = draw(piece, &at, fine);
                assert!(
                    model.tris() <= limit,
                    "{label} fine={fine} form {} over row budget {limit}",
                    model.tris()
                );
            }
        }
    }
}
