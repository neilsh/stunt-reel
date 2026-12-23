//! Authored civic and lodging designs (#3061): a bank, a watermill and a terraced hotel.
//!
//! Each piece is a [`Trim`] drawn over the whole box, in shares of it: `u` along the front, `v`
//! back from it and `t` up. The coarse form (`fine` false) is the same layout with fewer small
//! pieces.

use stunt_core::contracts::GroundKind;

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::{Patch, paint};
use crate::parts::symbol::{Symbol, symbols};
use crate::solid::{Solid, facing, rod};

use super::lots::{Face, gable, level, painted, solid_block, wall_face, window};
use super::trim::{Placed, Trim};
use super::{BuildingParams, Frame, Mass, Streams, pick};

/// One authored civic building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A courthouse front: wings either side of a four-column portico under a clock pediment.
    Bank,
    /// A gabled mill on a stone base with a paddle wheel on one side.
    Watermill,
    /// Three terraces stepping down to the front, pools on the upper two.
    TerraceHotel,
}

/// A bank: brick or stone, by the seed.
pub(super) fn bank(f: Frame, r: &mut Streams) -> BuildingParams {
    let wall = pick(&mut r.tone, &[swatch::BRICK, swatch::WALL]);
    // Browner than `swatch::BRICK`, which the island palette draws red.
    let wall = if wall == swatch::BRICK {
        Colour::hex(0xa5_69_4a) // brick
    } else {
        wall
    };
    whole(f, Piece::Bank, wall, swatch::DARK_WOOD)
}

/// A watermill: timber on stone, its wheel on the `u = 1` side.
pub(super) fn watermill(f: Frame) -> BuildingParams {
    whole(f, Piece::Watermill, swatch::WOOD, swatch::ROOF_BROWN)
}

/// A hotel of three terraces.
pub(super) fn terrace_hotel(f: Frame) -> BuildingParams {
    whole(f, Piece::TerraceHotel, swatch::SAND, swatch::DARK_WOOD)
}

fn whole(f: Frame, piece: Piece, wall: Colour, roof: Colour) -> BuildingParams {
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Civic(piece)),
        ..Mass::default()
    };
    BuildingParams::authored(wall, f.front, vec![mass]).with_roof_colour(roof)
}

/// The model of `piece` at `p`.
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::Bank => bank_front(&mut out, p, fine),
        Piece::Watermill => mill(&mut out, p, fine),
        Piece::TerraceHotel => terraces(&mut out, p, fine),
    }
    out
}

/// Where a wing ends and the portico begins, along `u`.
const PORTICO: [f32; 2] = [0.285, 0.715];
/// The front wall's recess behind the columns, as far back as `v`.
const RECESS: f32 = 0.30;
/// The wings' front wall, set back from the steps.
const WING_FRONT: f32 = 0.14;
/// The top of the basement and of the portico floor.
const FLOOR_T: f32 = 0.14;
/// The top of the wings' walls, where the cornice begins.
const EAVE_T: f32 = 0.68;
/// The columns' centres along `u`: four, tall, on pedestals.
const COLUMNS: [f32; 4] = [0.335, 0.443, 0.557, 0.665];
/// The centres along `u` of the windows in the left wing; the right wing mirrors them.
const WING_WINDOWS: [f32; 2] = [0.07, 0.215];

fn bank_front(out: &mut Model, p: &Placed, fine: bool) {
    let wall = p.wall;
    // Cream stone trim on brick; on the pale stone variant, white so it still reads.
    let trim = if wall.is_light() {
        swatch::WHITE
    } else {
        swatch::WALL
    };
    bank_basement(out, p, fine, trim);
    bank_wings(out, p, fine, trim);
    bank_centre(out, p, fine, trim);
    bank_steps(out, p, fine, trim);
    bank_columns(out, p, fine, trim);
    bank_portico_top(out, p, fine, trim);
}

/// The cream basement under the wings, with its small dark windows.
fn bank_basement(out: &mut Model, p: &Placed, fine: bool, trim: Colour) {
    let base = trim;
    for (u, side) in wing_spans() {
        let cellar = [u, [0.12, 1.0], [0.0, FLOOR_T + 0.005]];
        let mut front = Vec::new();
        for cu in mirrored(WING_WINDOWS, u) {
            let s = (cu - u[0]) / (u[1] - u[0]);
            let half = 0.032 / (u[1] - u[0]);
            front.push(Patch::new([s - half, 0.31, s + half, 0.66], swatch::GLASS));
        }
        painted(out, p, cellar, Face::Front, base, &front);
        let mut side_patches = vec![Patch::new([0.24, 0.31, 0.34, 0.66], swatch::GLASS)];
        if fine {
            side_patches.push(Patch::new([0.55, 0.31, 0.65, 0.66], swatch::GLASS));
        }
        let (outer, inner) = match side {
            Wing::Left => (Face::Low, Face::High),
            Wing::Right => (Face::High, Face::Low),
        };
        painted(out, p, cellar, outer, base, &side_patches);
        painted(out, p, cellar, inner, base, &[]);
        painted(out, p, cellar, Face::Back, base.darker(0.1), &[]);
        // The ledge the basement stands proud by, along the front.
        solid_block(out, p, u, [0.105, 0.17], [0.135, 0.16], trim);
        solid_block(out, p, u, [0.94, 1.0], [0.135, 0.16], trim);
    }
    // The centre's cellar, seen from behind under the recessed wall.
    let cellar = [PORTICO, [RECESS, 1.0], [0.0, FLOOR_T + 0.005]];
    painted(out, p, cellar, Face::Back, base, &[]);
    painted(out, p, cellar, Face::Front, base, &[]);
}

/// Which wing a span is: the left at `u = 0`, the right mirrored.
#[derive(Clone, Copy)]
enum Wing {
    Left,
    Right,
}

/// The two wings' spans along `u`, left first.
fn wing_spans() -> [([f32; 2], Wing); 2] {
    [
        ([0.0, PORTICO[0]], Wing::Left),
        ([PORTICO[1], 1.0], Wing::Right),
    ]
}

/// `centres` mirrored into `span` when it is the right wing.
fn mirrored(centres: [f32; 2], span: [f32; 2]) -> [f32; 2] {
    if span[0] < 0.5 {
        centres
    } else {
        centres.map(|c| 1.0 - c)
    }
}

/// Square-window patches for a face: a cream frame round dark glass at each centre.
fn square_patches(centres: &[f32], t: [f32; 2], half: f32, trim: Colour, fine: bool) -> Vec<Patch> {
    let mut patches = Vec::new();
    for &s in centres {
        patches.push(Patch::new(
            [s - half - 0.03, t[0] - 0.04, s + half + 0.03, t[1] + 0.04],
            trim,
        ));
        patches.push(Patch::new([s - half, t[0], s + half, t[1]], swatch::GLASS));
        if fine {
            patches.push(Patch::new([s - 0.012, t[0], s + 0.012, t[1]], trim));
        }
    }
    patches
}

/// The brick wings: arched windows below, two rows of square windows above, a heavy cornice.
fn bank_wings(out: &mut Model, p: &Placed, fine: bool, trim: Colour) {
    let wall = p.wall;
    for (u, side) in wing_spans() {
        let body = [u, [WING_FRONT, 1.0], [FLOOR_T, EAVE_T]];
        let centres = mirrored(WING_WINDOWS, u);
        let frac = |c: f32| (c - u[0]) / (u[1] - u[0]);
        let face_centres: Vec<f32> = centres.iter().map(|&c| frac(c)).collect();
        // Shares of the body's height: the middle row, and (fine) the small top row.
        let mut front = square_patches(&face_centres, [0.66, 0.80], 0.085, trim, fine);
        front.extend(square_patches(
            &face_centres,
            [0.91, 0.97],
            0.075,
            trim,
            false,
        ));
        painted(out, p, body, Face::Front, wall, &front);
        let (outer, inner) = match side {
            Wing::Left => (Face::Low, Face::High),
            Wing::Right => (Face::High, Face::Low),
        };
        let side_centres = [0.26, 0.56, 0.84];
        let mut side_patches = square_patches(&side_centres, [0.66, 0.80], 0.06, trim, fine);
        // The ground floor on the side: a framed row under the same windows.
        side_patches.extend(square_patches(
            &side_centres,
            [0.14, 0.40],
            0.055,
            trim,
            fine,
        ));
        painted(out, p, body, outer, wall, &side_patches);
        painted(out, p, body, inner, wall, &[]);
        let back_centres = [0.25, 0.5, 0.75];
        painted(
            out,
            p,
            body,
            Face::Back,
            wall,
            &square_patches(&back_centres, [0.66, 0.80], 0.07, trim, fine),
        );
        // Arched ground-floor windows on the front, each under its little pediment.
        for cu in centres {
            arch_window(
                out,
                p,
                cu,
                WING_FRONT - 0.008,
                0.19,
                0.355,
                0.036,
                trim,
                fine,
                true,
            );
        }
        // The heavy cream cornice, and the flat roof set back behind it.
        solid_block(out, p, u, [0.07, 1.0], [EAVE_T, 0.75], trim);
        solid_block(out, p, u, [0.055, 1.0], [0.75, 0.775], trim);
        let inset = [u[0] + 0.015, u[1] - 0.015];
        solid_block(
            out,
            p,
            inset,
            [0.45, 0.98],
            [0.775, 0.788],
            swatch::GREY.darker(0.35),
        );
    }
}

/// The recessed centre behind the columns: the door, and an arched window either side of it.
fn bank_centre(out: &mut Model, p: &Placed, fine: bool, trim: Colour) {
    let wall = p.wall;
    let body = [PORTICO, [RECESS, 1.0], [FLOOR_T, EAVE_T]];
    painted(out, p, body, Face::Front, wall, &[]);
    for side in [Face::Low, Face::High] {
        painted(out, p, body, side, wall, &[]);
    }
    painted(
        out,
        p,
        body,
        Face::Back,
        wall,
        &square_patches(&[0.25, 0.5, 0.75], [0.66, 0.80], 0.055, trim, fine),
    );
    solid_block(
        out,
        p,
        [PORTICO[0] + 0.02, PORTICO[1] - 0.02],
        [0.5, 0.98],
        [EAVE_T, EAVE_T + 0.02],
        swatch::GREY.darker(0.35),
    );
    for cu in [0.389, 0.611] {
        arch_window(
            out,
            p,
            cu,
            RECESS - 0.008,
            0.25,
            0.38,
            0.028,
            trim,
            fine,
            false,
        );
    }
    // The wooden double door in its cream frame, under its own pediment.
    let v = RECESS - 0.01;
    quad(
        out,
        p,
        [
            [0.445, v, FLOOR_T],
            [0.555, v, FLOOR_T],
            [0.555, v, 0.42],
            [0.445, v, 0.42],
        ],
        trim,
    );
    let door_v = v - 0.006;
    quad(
        out,
        p,
        [
            [0.455, door_v, FLOOR_T + 0.005],
            [0.497, door_v, FLOOR_T + 0.005],
            [0.497, door_v, 0.395],
            [0.455, door_v, 0.395],
        ],
        swatch::WOOD,
    );
    quad(
        out,
        p,
        [
            [0.503, door_v, FLOOR_T + 0.005],
            [0.545, door_v, FLOOR_T + 0.005],
            [0.545, door_v, 0.395],
            [0.503, door_v, 0.395],
        ],
        swatch::WOOD,
    );
    quad(
        out,
        p,
        [
            [0.497, door_v - 0.004, FLOOR_T + 0.005],
            [0.503, door_v - 0.004, FLOOR_T + 0.005],
            [0.503, door_v - 0.004, 0.395],
            [0.497, door_v - 0.004, 0.395],
        ],
        swatch::BLACK,
    );
    if fine {
        for cu in [0.476, 0.524] {
            quad(
                out,
                p,
                [
                    [cu - 0.011, door_v - 0.004, 0.31],
                    [cu + 0.011, door_v - 0.004, 0.31],
                    [cu + 0.011, door_v - 0.004, 0.365],
                    [cu - 0.011, door_v - 0.004, 0.365],
                ],
                swatch::GLASS,
            );
        }
    }
    pediment(
        out,
        p,
        [0.435, 0.565],
        [RECESS - 0.075, RECESS + 0.005],
        0.42,
        trim,
        trim,
    );
}

/// Wide steps up between low side blocks to the portico floor.
fn bank_steps(out: &mut Model, p: &Placed, fine: bool, trim: Colour) {
    let stone = trim;
    // The portico floor the columns and door stand on.
    solid_block(
        out,
        p,
        PORTICO,
        [0.14, RECESS + 0.04],
        [0.0, FLOOR_T],
        stone,
    );
    // Low blocks either side of the flight.
    for u in [[PORTICO[0], 0.345], [0.655, PORTICO[1]]] {
        solid_block(out, p, u, [0.0, 0.20], [0.0, FLOOR_T], stone);
        solid_block(out, p, u, [0.0, 0.20], [FLOOR_T, 0.165], trim);
    }
    let steps: u8 = if fine { 4 } else { 2 };
    for k in 0..steps {
        let frac = f32::from(k);
        let n = f32::from(steps);
        let v0 = 0.14 * frac / n;
        let top = FLOOR_T * (frac + 1.0) / n;
        solid_block(
            out,
            p,
            [0.345, 0.655],
            [v0, 0.14 * (frac + 1.0) / n],
            [0.0, top],
            swatch::GREY,
        );
    }
}

/// Four tall round columns on square pedestals, in a row before the recessed wall.
fn bank_columns(out: &mut Model, p: &Placed, fine: bool, trim: Colour) {
    let [u_len, _] = spans(p);
    let facets = if fine { 12 } else { 8 };
    for cu in COLUMNS {
        // Pedestal: a wide foot, a narrower die, and a cap moulding.
        let foot = 0.34 / u_len;
        let die = 0.27 / u_len;
        let depth = |w: f32| w * u_len / v_len(p);
        solid_block(
            out,
            p,
            [cu - foot, cu + foot],
            [0.185 - depth(foot), 0.185 + depth(foot)],
            [FLOOR_T, FLOOR_T + 0.045],
            trim,
        );
        solid_block(
            out,
            p,
            [cu - die, cu + die],
            [0.185 - depth(die), 0.185 + depth(die)],
            [FLOOR_T + 0.045, 0.225],
            trim.darker(0.05),
        );
        solid_block(
            out,
            p,
            [cu - foot, cu + foot],
            [0.185 - depth(foot), 0.185 + depth(foot)],
            [0.225, 0.245],
            trim,
        );
        // The round shaft.
        let half = 0.21 / u_len;
        let (lo, hi) = box_corners(
            p,
            [cu - half, cu + half],
            [0.185 - depth(half), 0.185 + depth(half)],
            [0.245, 0.635],
        );
        let shaft = Solid::cylinder(1.0, 1.0, facets).fit(lo, hi);
        out.add(shaft, trim, Look::Smooth);
        // Capital: a neck ring and a wider abacus under the architrave.
        solid_block(
            out,
            p,
            [cu - die, cu + die],
            [0.185 - depth(die), 0.185 + depth(die)],
            [0.635, 0.655],
            trim,
        );
        solid_block(
            out,
            p,
            [cu - foot, cu + foot],
            [0.185 - depth(foot), 0.185 + depth(foot)],
            [0.655, EAVE_T],
            trim,
        );
    }
}

/// The entablature over the columns, the pediment over it, and the clock in the pediment.
fn bank_portico_top(out: &mut Model, p: &Placed, fine: bool, trim: Colour) {
    solid_block(out, p, [0.275, 0.725], [0.02, 0.34], [EAVE_T, 0.755], trim);
    solid_block(
        out,
        p,
        [0.275, 0.725],
        [0.012, 0.05],
        [EAVE_T - 0.02, EAVE_T + 0.005],
        trim.lighter(0.1),
    );
    solid_block(out, p, [0.265, 0.735], [0.01, 0.36], [0.755, 0.78], trim);
    // The great pediment: its apex is the top of the box.
    prism(
        out,
        p,
        [0.28, 0.72],
        [0.05, 0.40],
        0.78,
        1.0,
        0.5,
        p.wall,
        trim,
    );
    clock(out, p, fine);
    // A small window each side of the clock.
    for cu in [0.41, 0.59] {
        square_window(out, p, cu, 0.038, [0.815, 0.86], 0.020, trim, false);
    }
}

/// The clock: a round white face in a dark rim, its hands at 10:04.
fn clock(out: &mut Model, p: &Placed, fine: bool) {
    let (cu, ct) = (0.5, 0.875);
    let seg = if fine { 20 } else { 12 };
    disc(out, p, cu, ct, 0.48, 0.048, seg, swatch::BLACK);
    disc(out, p, cu, ct, 0.44, 0.040, seg, swatch::WHITE);
    // Clockwise from twelve: the hour hand at 302 degrees, the minute hand at 24.
    hand(out, p, cu, ct, (-0.848, 0.530), -0.03, 0.27, 0.042, 0.030);
    hand(out, p, cu, ct, (0.407, 0.914), -0.03, 0.355, 0.032, 0.024);
    disc(
        out,
        p,
        cu,
        ct,
        0.045,
        0.030,
        if fine { 10 } else { 8 },
        swatch::BLACK,
    );
}

/// One clock hand (or tick): a tapered strip from `from` to `to` metres along `dir`.
#[expect(
    clippy::too_many_arguments,
    reason = "one share per corner of the hand"
)]
fn hand(
    out: &mut Model,
    p: &Placed,
    cu: f32,
    ct: f32,
    dir: (f32, f32),
    from: f32,
    to: f32,
    half_w: f32,
    tip_w: f32,
) {
    let [u_len, t_len] = spans(p);
    let (dx, dy) = dir;
    let (px, py) = (-dy, dx);
    let at = |along: f32, side: f32| {
        [
            cu + (dx * along + px * side) / u_len,
            0.026,
            ct + (dy * along + py * side) / t_len,
        ]
    };
    quad(
        out,
        p,
        [
            at(from, -half_w),
            at(to, -tip_w),
            at(to, tip_w),
            at(from, half_w),
        ],
        swatch::BLACK,
    );
}

/// A flat disc in the `u`-`t` plane at `v`, `radius` metres across, `seg` sides.
#[expect(
    clippy::too_many_arguments,
    reason = "centre, radius and depth all name the disc"
)]
fn disc(
    out: &mut Model,
    p: &Placed,
    cu: f32,
    ct: f32,
    radius: f32,
    v: f32,
    seg: u8,
    colour: Colour,
) {
    let [u_len, t_len] = spans(p);
    let ring: Vec<[f32; 3]> = (0..seg)
        .map(|k| {
            let a = f32::from(k) * std::f32::consts::TAU / f32::from(seg);
            [
                cu + radius * a.cos() / u_len,
                v,
                ct + radius * a.sin() / t_len,
            ]
        })
        .collect();
    poly(out, p, &ring, colour);
}

/// The metres one share of `u`, `v` and `t` spans in this box.
fn spans(p: &Placed) -> [f32; 2] {
    let along = |d: [f32; 3]| (d.map(|x| x * x).iter().sum::<f32>()).sqrt();
    let zero = p.at(0.0, 0.0, 0.0);
    let sub = |q: [f32; 3]| [q[0] - zero[0], q[1] - zero[1], q[2] - zero[2]];
    [along(sub(p.at(1.0, 0.0, 0.0))), p.bounds.size()[1]]
}

/// The metres one share of `v` spans in this box.
fn v_len(p: &Placed) -> f32 {
    let zero = p.at(0.0, 0.0, 0.0);
    let d = p.at(0.0, 1.0, 0.0);
    [d[0] - zero[0], d[1] - zero[1], d[2] - zero[2]]
        .map(|x| x * x)
        .iter()
        .sum::<f32>()
        .sqrt()
}

/// The low and high world corners of a `u`, `v`, `t` box.
fn box_corners(p: &Placed, u: [f32; 2], v: [f32; 2], t: [f32; 2]) -> ([f32; 3], [f32; 3]) {
    let (a, b) = (p.at(u[0], v[0], t[0]), p.at(u[1], v[1], t[1]));
    (
        [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
        [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
    )
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A flat polygon from `u`/`v`/`t` points, facing the way its corners wind.
fn poly(out: &mut Model, p: &Placed, ring: &[[f32; 3]], colour: Colour) {
    let pts: Vec<[f32; 3]> = ring.iter().map(|[u, v, t]| p.at(*u, *v, *t)).collect();
    let (Some(a), Some(b), Some(c)) = (pts.first(), pts.get(1), pts.get(2)) else {
        return;
    };
    let normal = cross(sub(*b, *a), sub(*c, *a));
    out.add(facing(&pts, normal), colour, Look::Flat);
}

/// A flat quad from four `u`/`v`/`t` corners.
fn quad(out: &mut Model, p: &Placed, ring: [[f32; 3]; 4], colour: Colour) {
    poly(out, p, &ring, colour);
}

/// A triangular pediment: a prism over `u`, from `v`'s front to its back, its base at `base_t`
/// and its apex at `t = 1` of its own rise (a share `rise` of the half-width, in metres).
fn pediment(
    out: &mut Model,
    p: &Placed,
    u: [f32; 2],
    v: [f32; 2],
    base_t: f32,
    front: Colour,
    slope: Colour,
) {
    let [u_len, t_len] = spans(p);
    let mid = f32::midpoint(u[0], u[1]);
    let half_w_m = (u[1] - u[0]) * 0.5 * u_len;
    let apex_t = base_t + half_w_m * 0.42 / t_len;
    prism(out, p, u, v, base_t, apex_t.min(1.0), mid, front, slope);
}

/// The pediment prism itself, apex at `apex_t` (clamped to the box top by the caller for the
/// great pediment, whose apex is the box's top).
#[expect(clippy::too_many_arguments, reason = "one share per edge of the prism")]
fn prism(
    out: &mut Model,
    p: &Placed,
    u: [f32; 2],
    v: [f32; 2],
    base_t: f32,
    apex_t: f32,
    mid: f32,
    front: Colour,
    slope: Colour,
) {
    let apex_t = apex_t.min(1.0);
    let fl = [u[0], v[0], base_t];
    let fr = [u[1], v[0], base_t];
    let fa = [mid, v[0], apex_t];
    let bl = [u[0], v[1], base_t];
    let br = [u[1], v[1], base_t];
    let ba = [mid, v[1], apex_t];
    poly(out, p, &[fl, fr, fa], front);
    poly(out, p, &[br, bl, ba], front);
    poly(out, p, &[fl, bl, ba, fa], slope);
    poly(out, p, &[fa, ba, br, fr], slope);
    poly(out, p, &[fr, br, bl, fl], slope.darker(0.2));
}

/// An arched window on a front wall at `v`, framed in `trim`, pedimented when asked.
#[expect(
    clippy::too_many_arguments,
    reason = "one share per edge of the window"
)]
fn arch_window(
    out: &mut Model,
    p: &Placed,
    cu: f32,
    v: f32,
    t_bottom: f32,
    t_spring: f32,
    half_w: f32,
    trim: Colour,
    fine: bool,
    with_pediment: bool,
) {
    let seg = if fine { 6 } else { 4 };
    let ring = |hw: f32, tb: f32, vv: f32| arch_ring(p, cu, vv, tb, t_spring, hw, seg);
    poly(
        out,
        p,
        &ring(half_w + 0.010, t_bottom - 0.012, v + 0.004),
        trim,
    );
    poly(out, p, &ring(half_w, t_bottom, v), swatch::GLASS);
    if fine {
        let [u_len, t_len] = spans(p);
        let top = t_spring + half_w * u_len / t_len;
        let w = 0.004;
        quad(
            out,
            p,
            [
                [cu - w, v - 0.005, t_bottom + 0.01],
                [cu + w, v - 0.005, t_bottom + 0.01],
                [cu + w, v - 0.005, top - 0.015],
                [cu - w, v - 0.005, top - 0.015],
            ],
            trim,
        );
        let mid_t = f32::midpoint(t_bottom, t_spring);
        quad(
            out,
            p,
            [
                [cu - half_w + 0.004, v - 0.005, mid_t],
                [cu + half_w - 0.004, v - 0.005, mid_t],
                [cu + half_w - 0.004, v - 0.005, mid_t + 0.012],
                [cu - half_w + 0.004, v - 0.005, mid_t + 0.012],
            ],
            trim,
        );
    }
    if with_pediment {
        let [u_len, t_len] = spans(p);
        let top = t_spring + half_w * u_len / t_len;
        let pw = half_w * 1.8;
        let base_t = (top - 0.015).min(0.97);
        let apex_t = base_t + pw * u_len * 0.42 / t_len;
        prism(
            out,
            p,
            [cu - pw, cu + pw],
            [v - 0.035, v + 0.012],
            base_t,
            apex_t.min(1.0),
            cu,
            trim,
            trim,
        );
    }
}

/// The outline of an arched window: straight sides under a semicircular head, in metres.
fn arch_ring(
    p: &Placed,
    cu: f32,
    v: f32,
    t_bottom: f32,
    t_spring: f32,
    half_w: f32,
    seg: u8,
) -> Vec<[f32; 3]> {
    let [u_len, t_len] = spans(p);
    let rise = half_w * u_len / t_len;
    let mut ring = vec![
        [cu - half_w, v, t_bottom],
        [cu + half_w, v, t_bottom],
        [cu + half_w, v, t_spring],
    ];
    for k in 1..seg {
        let a = std::f32::consts::PI * f32::from(k) / f32::from(seg);
        ring.push([cu + half_w * a.cos(), v, t_spring + rise * a.sin()]);
    }
    ring.push([cu - half_w, v, t_spring]);
    ring
}

/// A square window on a front wall at `v`: a cream frame, dark glass, a sill, and (fine) a cross.
#[expect(
    clippy::too_many_arguments,
    reason = "one share per edge of the window"
)]
fn square_window(
    out: &mut Model,
    p: &Placed,
    cu: f32,
    v: f32,
    t: [f32; 2],
    half_w: f32,
    trim: Colour,
    fine: bool,
) {
    quad(
        out,
        p,
        [
            [cu - half_w - 0.008, v + 0.006, t[0] - 0.008],
            [cu + half_w + 0.008, v + 0.006, t[0] - 0.008],
            [cu + half_w + 0.008, v + 0.006, t[1] + 0.008],
            [cu - half_w - 0.008, v + 0.006, t[1] + 0.008],
        ],
        trim,
    );
    quad(
        out,
        p,
        [
            [cu - half_w, v, t[0]],
            [cu + half_w, v, t[0]],
            [cu + half_w, v, t[1]],
            [cu - half_w, v, t[1]],
        ],
        swatch::GLASS,
    );
    quad(
        out,
        p,
        [
            [cu - half_w - 0.014, v - 0.004, t[0] - 0.018],
            [cu + half_w + 0.014, v - 0.004, t[0] - 0.018],
            [cu + half_w + 0.014, v - 0.004, t[0] - 0.006],
            [cu - half_w - 0.014, v - 0.004, t[0] - 0.006],
        ],
        trim,
    );
    if fine {
        quad(
            out,
            p,
            [
                [cu - 0.003, v - 0.004, t[0]],
                [cu + 0.003, v - 0.004, t[0]],
                [cu + 0.003, v - 0.004, t[1]],
                [cu - 0.003, v - 0.004, t[1]],
            ],
            trim,
        );
        let mid_t = f32::midpoint(t[0], t[1]);
        quad(
            out,
            p,
            [
                [cu - half_w, v - 0.004, mid_t - 0.004],
                [cu + half_w, v - 0.004, mid_t - 0.004],
                [cu + half_w, v - 0.004, mid_t + 0.004],
                [cu - half_w, v - 0.004, mid_t + 0.004],
            ],
            trim,
        );
    }
}

/// The share of the box along `u` that the mill's body takes; the wheel stands beyond it.
const MILL_BODY: f32 = 0.74;

fn mill(out: &mut Model, p: &Placed, fine: bool) {
    let (wall, roof) = (p.wall, p.roof);
    let stone = swatch::GREY;
    solid_block(out, p, [0.0, MILL_BODY], [0.14, 1.0], [0.0, 0.17], stone);
    let body = [[0.02, MILL_BODY - 0.02], [0.16, 0.98], [0.17, 0.72]];
    let mut front = vec![
        Patch::new([0.12, 0.0, 0.44, 0.55], swatch::BLACK),
        window([0.62, 0.4, 0.86, 0.68]),
    ];
    if fine {
        front.push(Patch::new([0.0, 0.72, 1.0, 0.76], wall.darker(0.3)));
    }
    painted(out, p, body, Face::Front, wall, &front);
    let loft = [
        window([0.3, 0.35, 0.45, 0.65]),
        window([0.55, 0.35, 0.7, 0.65]),
    ];
    for side in [Face::Low, Face::High] {
        painted(out, p, body, side, wall.darker(0.08), &loft);
    }
    painted(out, p, body, Face::Back, wall.darker(0.16), &[]);
    // The gable faces the front, with a hoist door and beam in it.
    gable(
        out,
        p,
        [[0.0, MILL_BODY], [0.14, 1.0], [0.72, 1.0]],
        false,
        roof,
        wall,
    );
    solid_block(
        out,
        p,
        [0.33, 0.41],
        [0.135, 0.15],
        [0.74, 0.86],
        swatch::BLACK,
    );
    solid_block(out, p, [0.355, 0.385], [0.04, 0.14], [0.87, 0.9], roof);
    // An awning over the door, and four steps up to it.
    solid_block(
        out,
        p,
        [0.08, 0.38],
        [0.05, 0.16],
        [0.46, 0.5],
        swatch::GREEN,
    );
    for (k, v) in [0.0, 0.035, 0.07, 0.105].into_iter().enumerate() {
        let top = 0.043 * (k as f32 + 1.0);
        solid_block(
            out,
            p,
            [0.14, 0.3],
            [v, v + 0.035],
            [0.0, top],
            stone.darker(0.1),
        );
    }
    wheel_on_side(out, p, fine);
    if let Some(face) = wall_face(p, [0.24, 0.5], [0.98, 0.99], [0.3, 0.6], Face::Back) {
        let size = face.size();
        let ink = symbols(Symbol::Crate, 1, swatch::BLACK, [0.0, 0.0, 1.0, 1.0], size);
        out.push(paint(&face, swatch::GOLD, &ink));
    }
}

/// An eight-paddle wheel in the `y`-`z` plane beyond the mill's `u = 1` wall.
fn wheel_on_side(out: &mut Model, p: &Placed, fine: bool) {
    const PADDLES: u8 = 8;
    let size = p.bounds.size();
    let radius = (0.43 * size[1]).min(0.42 * size[2]);
    let hub = p.at(0.87, 0.5, 0.0);
    let axle = [
        hub[0],
        p.at(0.0, 0.0, 0.0)[1] + radius + 0.02 * size[1],
        hub[2],
    ];
    let half = 0.11 * size[0];
    let wood = swatch::OCHRE;
    let at = |k: u8, x: f32, share: f32| {
        let a = f32::from(k) * std::f32::consts::TAU / f32::from(PADDLES);
        let r = radius * share;
        [axle[0] + x, axle[1] + r * a.sin(), axle[2] + r * a.cos()]
    };
    out.add(
        rod(
            at(0, -half - 0.02, 0.0),
            at(0, half + 0.02, 0.0),
            0.08 * radius,
            6,
        ),
        swatch::DARK_WOOD,
        Look::Flat,
    );
    for k in 0..PADDLES {
        for x in [-half, half] {
            out.add(
                rod(at(k, x, 0.0), at(k, x, 0.9), 0.04 * radius, 4),
                wood,
                Look::Flat,
            );
            if fine {
                let rim = rod(at(k, x, 0.82), at(k + 1, x, 0.82), 0.035 * radius, 4);
                out.add(rim, wood, Look::Flat);
            }
        }
        // The paddle: a board across the wheel at the rim.
        let ring = [
            at(k, -half, 0.72),
            at(k, half, 0.72),
            at(k, half, 1.0),
            at(k, -half, 1.0),
        ];
        let a = f32::from(k) * std::f32::consts::TAU / f32::from(PADDLES);
        for way in [1.0, -1.0] {
            out.add(
                facing(&ring, [0.0, way * a.cos(), -way * a.sin()]),
                swatch::DARK_WOOD,
                Look::Flat,
            );
        }
    }
}

/// A terrace: its span along `u`, its span along `v`, its height and its rows of glass.
type Terrace = ([f32; 2], [f32; 2], f32, u8);

const TERRACES: [Terrace; 3] = [
    ([0.0, 1.0], [0.62, 1.0], 1.0, 6),
    ([0.0, 0.78], [0.38, 0.62], 0.62, 4),
    ([0.3, 1.0], [0.16, 0.38], 0.32, 2),
];

fn terraces(out: &mut Model, p: &Placed, fine: bool) {
    let (wall, trim) = (p.wall, p.roof);
    let grass = swatch::OLIVE_DRAB;
    level(out, p, [0.0, 1.0], [0.0, 1.0], 0.008, grass);
    for (u, v, h, rows) in TERRACES {
        let body = [u, v, [0.008, h]];
        // Balcony rows: a dark band under each row of glass.
        let mut patches = Vec::new();
        for r in 0..rows {
            let (lo, step) = (f32::from(r) / f32::from(rows), 1.0 / f32::from(rows));
            patches.push(window([0.05, lo + 0.3 * step, 0.95, lo + 0.82 * step]));
            if fine {
                patches.push(Patch::new([0.0, lo, 1.0, lo + 0.16 * step], trim));
            }
        }
        for face in [Face::Front, Face::Back, Face::Low, Face::High] {
            let shade = match face {
                Face::Front => wall,
                Face::Back => wall.darker(0.14),
                Face::Low | Face::High => wall.darker(0.07),
            };
            painted(out, p, body, face, shade, &patches);
        }
        level(out, p, u, v, h, swatch::GREY);
    }
    // A pool on each of the two lower roofs, behind its front edge.
    for (u, v, t) in [
        ([0.1, 0.45], [0.42, 0.56], 0.622),
        ([0.55, 0.9], [0.2, 0.32], 0.322),
    ] {
        level(out, p, u, v, t, swatch::WATER);
    }
    // The entrance under a canopy, with our bed on its board.
    let porch = [[0.04, 0.26], [0.1, 0.38], [0.008, 0.2]];
    painted(
        out,
        p,
        porch,
        Face::Front,
        wall,
        &[Patch::new([0.3, 0.0, 0.7, 0.75], swatch::BLACK)],
    );
    for side in [Face::Low, Face::High] {
        painted(out, p, porch, side, wall.darker(0.07), &[]);
    }
    solid_block(out, p, [0.02, 0.28], [0.07, 0.38], [0.2, 0.225], trim);
    if let Some(face) = wall_face(p, [0.08, 0.22], [0.07, 0.08], [0.225, 0.3], Face::Front) {
        let size = face.size();
        let ink = symbols(
            Symbol::Bed,
            1,
            swatch::DARK_BLUE,
            [0.0, 0.0, 1.0, 1.0],
            size,
        );
        out.push(paint(&face, swatch::WHITE, &ink));
    }
    out.ground(GroundKind::Water, |c| c == swatch::WATER.0);
}

#[cfg(test)]
mod tests {
    use stunt_core::world::OpenModelMesh;

    use super::super::{Building, KindParams};
    use super::*;
    use crate::recipe::{Recipe as _, Site, budget};
    use crate::testing::{CheckOpts, RecipeCase, check_recipe, toml_row};

    /// A sample row: id, seed, params, box size and `(tris, near)`.
    type Row = (&'static str, u32, &'static str, [f32; 3], (u32, u32));

    const BANK: &str = r#"{ kind = "bank", front = "n" }"#;

    const ROWS: [Row; 4] = [
        ("0x4007", 1, BANK, [8.88, 5.92, 5.92], (381, 0)),
        ("0x4093", 2, BANK, [8.88, 5.92, 5.92], (381, 0)),
        (
            "0x404A",
            1,
            r#"{ kind = "watermill", front = "n" }"#,
            [6.23, 5.0, 5.6],
            (224, 0),
        ),
        (
            "0x4068",
            1,
            r#"{ kind = "terrace_hotel", front = "n" }"#,
            [13.42, 10.78, 16.78],
            (148, 0),
        ),
    ];

    #[test]
    fn civic_rows_fill_their_box_within_budget_and_repeat() {
        let cases = ROWS.map(|(id, _, text, _, _)| RecipeCase {
            label: id,
            params: toml_row(text).try_into().unwrap(),
            toml: text,
            flat: false,
        });
        check_recipe::<Building>(
            &cases,
            &ROWS.map(|r| r.4),
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The row `id`'s triangles as shares of its box: lowest and highest corner and colour.
    fn tris(id: &str) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
        let &(_, seed, text, size, (t, near)) = ROWS.iter().find(|r| r.0 == id).unwrap();
        let p: KindParams = toml_row(text).try_into().unwrap();
        let site = Site {
            size,
            seed,
            budget: budget(t, near),
        };
        let mut m = Model::new();
        Building::build(&p, &site, &mut m);
        let mesh: OpenModelMesh = m.finish_with(size, Building::FIT);
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .map(|((corners, _), colours)| {
                let [a, b, c] =
                    corners.map(|c| [c[0] / size[0] + 0.5, c[1] / size[1], c[2] / size[2] + 0.5]);
                (
                    [0, 1, 2].map(|k| a[k].min(b[k]).min(c[k])),
                    [0, 1, 2].map(|k| a[k].max(b[k]).max(c[k])),
                    colours[0],
                )
            })
            .collect()
    }

    #[test]
    fn the_two_banks_differ_in_paint() {
        let paints = |id| {
            let mut c: Vec<_> = tris(id).iter().map(|t| t.2).collect();
            c.sort_unstable();
            c.dedup();
            c
        };
        assert_ne!(paints("0x4007"), paints("0x4093"));
    }

    #[test]
    fn the_clock_stands_above_the_columns() {
        for id in ["0x4007", "0x4093"] {
            let mesh = tris(id);
            // The white clock face: at the front (`+z` here), straddling the middle, and
            // every part of it above where the columns end.
            let clock: Vec<_> = mesh
                .iter()
                .filter(|t| {
                    t.2 == swatch::WHITE.0
                        && t.1[2] > 0.94
                        && t.0[0] < 0.5
                        && t.1[0] > 0.5
                        && t.1[0] - t.0[0] < 0.16
                })
                .collect();
            assert!(!clock.is_empty(), "{id}: no clock face at the front");
            let lowest = clock.iter().map(|t| t.0[1]).fold(f32::INFINITY, f32::min);
            assert!(
                lowest > EAVE_T,
                "{id}: the clock bottom {lowest} is not above the columns' top {EAVE_T}"
            );
            let highest = clock.iter().map(|t| t.1[1]).fold(0.0, f32::max);
            assert!(highest > 0.9, "{id}: the clock top {highest} is too low");
        }
    }

    #[test]
    fn the_mill_wheel_reaches_the_box_side() {
        let right = tris("0x404A")
            .iter()
            .filter(|t| t.0[0] > MILL_BODY)
            .map(|t| t.1[0])
            .fold(0.0, f32::max);
        assert!(right > 0.95, "the wheel reaches {right}");
    }

    #[test]
    fn the_terraces_step_down_towards_the_front() {
        let mesh = tris("0x4068");
        // The front is `+z`: the roofs get lower towards it.
        let top = |lo: f32, hi: f32| {
            mesh.iter()
                .filter(|t| t.0[2] > lo && t.1[2] < hi)
                .map(|t| t.1[1])
                .fold(0.0, f32::max)
        };
        let [back, middle, front] = [top(0.0, 0.37), top(0.4, 0.61), top(0.65, 0.83)];
        assert!(back > middle && middle > front, "{back} {middle} {front}");
    }
}
