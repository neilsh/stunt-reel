//! Authored civic and lodging designs (#3061): a bank, a watermill, a terraced hotel and six
//! more civic pieces, each a place of its kind in our own massing.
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
    /// A dark-red front slab, taller than the grey gabled body behind it, with a bed board.
    FrontHotel,
    /// A white block with green bands, a blue H board, a low entrance block and a roof pad.
    Hospital,
    /// A red-brick block between stepped parapet gables, barred windows on its long sides.
    Jail,
    /// A pale two-storey inn with a gabled porch and a tall chimney at one end.
    Inn,
    /// A wide low hall under a shallow hip, an offset bay with three gold spires.
    SpiredHall,
    /// A striped tower with a flag over a lower wing with dark bands.
    TowerHotel,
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

/// A front-slab hotel: the slab stands at the front's low-u end, the body behind the high-u half.
pub(super) fn front_hotel(f: Frame) -> BuildingParams {
    whole(f, Piece::FrontHotel, swatch::DARK_RED, swatch::GREEN)
}

/// A hospital: a white block across the back, its entrance block at the front's high-u corner.
pub(super) fn hospital(f: Frame) -> BuildingParams {
    whole(f, Piece::Hospital, swatch::WHITE, swatch::GREY)
}

/// A jail: brick between stepped gables, its door off-centre on the long front.
pub(super) fn jail(f: Frame) -> BuildingParams {
    whole(f, Piece::Jail, swatch::BRICK, swatch::GREEN)
}

/// An inn: a pale block whose low section sits at the high-u end, porch off-centre.
pub(super) fn inn(f: Frame) -> BuildingParams {
    whole(f, Piece::Inn, swatch::WALL, swatch::ROOF_BROWN)
}

/// A spired hall: a wide low hall, its spired bay pushed to the high-u third.
pub(super) fn spired_hall(f: Frame) -> BuildingParams {
    whole(f, Piece::SpiredHall, swatch::SAND, swatch::OLIVE_DRAB)
}

/// A tower hotel: the tower at the back of the low-u half, the wing forward at high u.
pub(super) fn tower_hotel(f: Frame) -> BuildingParams {
    whole(f, Piece::TowerHotel, swatch::WHITE, swatch::GREY)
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
        Piece::FrontHotel => front_hotel_hall(&mut out, p, fine),
        Piece::Hospital => hospital_block(&mut out, p, fine),
        Piece::Jail => jail_block(&mut out, p, fine),
        Piece::Inn => inn_house(&mut out, p, fine),
        Piece::SpiredHall => spired_hall_hall(&mut out, p, fine),
        Piece::TowerHotel => tower_hotel_block(&mut out, p, fine),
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

/// Window patches for one row of `n` across a face: separate panes when fine, one band when not.
fn panes(n: u8, t: [f32; 2], half: f32, fine: bool) -> Vec<Patch> {
    if fine {
        (0..n)
            .map(|k| {
                let c = (f32::from(k) + 0.5) / f32::from(n);
                window([c - half, t[0], c + half, t[1]])
            })
            .collect()
    } else {
        vec![window([0.06, t[0], 0.94, t[1]])]
    }
}

fn front_hotel_hall(out: &mut Model, p: &Placed, fine: bool) {
    let red = swatch::DARK_RED;
    let slate = swatch::NAVY_GREY;
    let slab = [[0.04, 0.54], [0.0, 0.30], [0.0, 0.78]];
    let mut front = Vec::new();
    for t in [[0.20, 0.34], [0.46, 0.60], [0.72, 0.86]] {
        // `t` here is a share of the slab's height.
        front.extend(panes(3, t, 0.075, fine));
    }
    if fine {
        // Cream sills under the lowest row.
        for k in 0..3u8 {
            let c = (f32::from(k) + 0.5) / 3.0;
            front.push(Patch::new([c - 0.10, 0.16, c + 0.10, 0.20], swatch::WALL));
        }
    }
    painted(out, p, slab, Face::Front, red, &front);
    painted(
        out,
        p,
        slab,
        Face::Low,
        red.darker(0.08),
        &panes(2, [0.30, 0.52], 0.10, fine),
    );
    painted(out, p, slab, Face::High, red.darker(0.08), &[]);
    painted(out, p, slab, Face::Back, red.darker(0.14), &[]);
    // The stepped flat parapet: five steps rising to the middle of the slab.
    solid_block(
        out,
        p,
        [0.04, 0.54],
        [0.0, 0.30],
        [0.78, 0.81],
        red.darker(0.18),
    );
    for (u, top) in [
        ([0.04, 0.14], 0.85),
        ([0.14, 0.24], 0.93),
        ([0.24, 0.34], 1.0),
        ([0.34, 0.44], 0.93),
        ([0.44, 0.54], 0.85),
    ] {
        solid_block(out, p, u, [0.0, 0.09], [0.81, top], red);
    }
    // Our bed board across the slab's front, between the lower rows when fine.
    if fine && let Some(face) = wall_face(p, [0.19, 0.39], [-0.03, 0.0], [0.58, 0.71], Face::Front)
    {
        let size = face.size();
        let ink = symbols(
            Symbol::Bed,
            1,
            swatch::DARK_BLUE,
            [0.0, 0.0, 1.0, 1.0],
            size,
        );
        out.push(paint(&face, swatch::WHITE, &ink));
    } else {
        solid_block(
            out,
            p,
            [0.19, 0.39],
            [-0.025, 0.0],
            [0.58, 0.71],
            swatch::WHITE,
        );
    }
    // The slate body behind the slab's high-u half, under a green gable running back.
    let body = [[0.46, 0.98], [0.26, 1.0], [0.0, 0.55]];
    painted(
        out,
        p,
        body,
        Face::Front,
        slate,
        &panes(3, [0.35, 0.62], 0.07, fine),
    );
    painted(
        out,
        p,
        body,
        Face::High,
        slate.darker(0.08),
        &panes(3, [0.35, 0.62], 0.07, fine),
    );
    painted(out, p, body, Face::Low, slate.darker(0.08), &[]);
    painted(
        out,
        p,
        body,
        Face::Back,
        slate.darker(0.16),
        &panes(3, [0.35, 0.62], 0.07, fine),
    );
    gable(
        out,
        p,
        [[0.46, 0.98], [0.26, 1.0], [0.55, 0.82]],
        false,
        swatch::GREEN,
        slate,
    );
    // A low link with the door, joining slab to body along the front.
    let link = [[0.54, 0.78], [0.0, 0.26], [0.0, 0.30]];
    painted(
        out,
        p,
        link,
        Face::Front,
        slate.lighter(0.15),
        &[Patch::new([0.38, 0.0, 0.62, 0.82], swatch::BLACK)],
    );
    painted(out, p, link, Face::High, slate, &[]);
    level(out, p, [0.54, 1.0], [0.0, 0.26], 0.012, swatch::GRASS);
    out.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
}

fn hospital_block(out: &mut Model, p: &Placed, fine: bool) {
    let white = swatch::WHITE;
    let green = swatch::GREEN.darker(0.12);
    let main = [[0.02, 0.98], [0.38, 1.0], [0.0, 0.80]];
    let mut front = panes(4, [0.16, 0.32], 0.06, fine);
    front.extend(panes(4, [0.58, 0.74], 0.06, fine));
    painted(out, p, main, Face::Front, white, &front);
    // Three green bands round the sides and back, mullioned when fine.
    let bands: Vec<Patch> = [[0.16, 0.32], [0.44, 0.60], [0.72, 0.88]]
        .iter()
        .map(|&t| Patch::new([0.04, t[0], 0.96, t[1]], green))
        .collect();
    for face in [Face::Low, Face::High, Face::Back] {
        let mut patches = bands.clone();
        if fine {
            for k in 0..5u8 {
                let s = 0.08 + 0.18 * f32::from(k);
                for t in [[0.10, 0.38], [0.38, 0.66], [0.66, 0.94]] {
                    patches.push(Patch::new([s, t[0], s + 0.015, t[1]], white));
                }
            }
        }
        let tone = if matches!(face, Face::Back) {
            white.darker(0.10)
        } else {
            white.darker(0.05)
        };
        painted(out, p, main, face, tone, &patches);
    }
    level(out, p, main[0], main[1], 0.80, swatch::GREY);
    // The blue H on its white board, across the front's low-u half.
    solid_block(out, p, [0.07, 0.51], [0.345, 0.38], [0.52, 0.80], white);
    if let Some(face) = wall_face(p, [0.07, 0.51], [0.335, 0.345], [0.52, 0.80], Face::Front) {
        let size = face.size();
        if fine {
            let ink = symbols(Symbol::H, 1, swatch::BLUE, [0.05, 0.05, 0.95, 0.95], size);
            out.push(paint(&face, white, &ink));
        } else {
            let ink = vec![
                Patch::new([0.18, 0.12, 0.34, 0.88], swatch::BLUE),
                Patch::new([0.66, 0.12, 0.82, 0.88], swatch::BLUE),
                Patch::new([0.18, 0.42, 0.82, 0.58], swatch::BLUE),
            ];
            out.push(paint(&face, white, &ink));
        }
    }
    // The lower entrance block at the front's high-u corner, green door facing out.
    level(out, p, [0.52, 1.0], [0.0, 0.38], 0.012, swatch::ASPHALT);
    out.ground(GroundKind::Tarmac, |c| c == swatch::ASPHALT.0);
    let entry = [[0.60, 0.97], [0.05, 0.39], [0.0, 0.34]];
    let mut entry_front = vec![Patch::new([0.58, 0.0, 0.84, 0.78], green)];
    if fine {
        entry_front.push(window([0.08, 0.30, 0.42, 0.78]));
        entry_front.push(Patch::new([0.68, 0.30, 0.74, 0.62], swatch::WHITE));
    }
    painted(out, p, entry, Face::Front, white, &entry_front);
    painted(
        out,
        p,
        entry,
        Face::High,
        white.darker(0.06),
        &panes(2, [0.35, 0.70], 0.09, fine),
    );
    painted(out, p, entry, Face::Low, white.darker(0.06), &[]);
    painted(out, p, entry, Face::Back, white.darker(0.12), &[]);
    level(out, p, entry[0], entry[1], 0.34, swatch::GREY.darker(0.1));
    // A blue pad and the lift house on the main roof, at opposite corners.
    level(out, p, [0.07, 0.36], [0.64, 0.92], 0.806, swatch::BLUE);
    solid_block(
        out,
        p,
        [0.68, 0.90],
        [0.68, 0.94],
        [0.80, 1.0],
        white.darker(0.04),
    );
    solid_block(
        out,
        p,
        [0.76, 0.82],
        [0.655, 0.68],
        [0.84, 0.97],
        swatch::GLASS,
    );
    if fine {
        solid_block(
            out,
            p,
            [0.44, 0.56],
            [0.44, 0.56],
            [0.80, 0.88],
            swatch::GREY,
        );
    }
}

fn jail_block(out: &mut Model, p: &Placed, fine: bool) {
    let brick = swatch::BRICK;
    let body = [[0.06, 0.94], [0.12, 0.96], [0.0, 0.60]];
    // Five narrow barred windows on each long side.
    let barred = |patches: &mut Vec<Patch>| {
        for k in 0..5u8 {
            let c = 0.11 + 0.195 * f32::from(k);
            patches.push(if fine {
                window([c - 0.035, 0.38, c + 0.035, 0.74])
            } else {
                Patch::new([c - 0.035, 0.38, c + 0.035, 0.74], swatch::GLASS)
            });
            if fine {
                for d in [-0.012, 0.012] {
                    patches.push(Patch::new(
                        [c + d - 0.006, 0.38, c + d + 0.006, 0.74],
                        swatch::BLACK,
                    ));
                }
            }
        }
    };
    let mut front_patches = Vec::new();
    barred(&mut front_patches);
    front_patches.push(Patch::new([0.68, 0.0, 0.82, 0.44], swatch::BLACK));
    if fine {
        for s in [0.70, 0.74, 0.78] {
            front_patches.push(Patch::new([s, 0.30, s + 0.012, 0.44], swatch::GREY));
        }
    }
    painted(out, p, body, Face::Front, brick, &front_patches);
    let mut back_patches = Vec::new();
    barred(&mut back_patches);
    painted(out, p, body, Face::Back, brick.darker(0.14), &back_patches);
    let end = if fine {
        vec![window([0.35, 0.40, 0.65, 0.72])]
    } else {
        vec![]
    };
    painted(out, p, body, Face::Low, brick.darker(0.07), &end);
    painted(out, p, body, Face::High, brick.darker(0.07), &end);
    gable(
        out,
        p,
        [[0.06, 0.94], [0.10, 0.98], [0.60, 0.80]],
        true,
        swatch::GREEN,
        brick,
    );
    // Stepped parapet gables at both ends, the low-u one reaching the top.
    for (u, top) in [([0.015, 0.075], 1.0f32), ([0.925, 0.985], 0.95)] {
        solid_block(out, p, u, [0.16, 0.92], [0.60, 0.74], brick.darker(0.06));
        solid_block(out, p, u, [0.32, 0.76], [0.74, 0.86], brick);
        solid_block(out, p, u, [0.44, 0.64], [0.86, top], brick.darker(0.06));
    }
    level(out, p, [0.0, 1.0], [0.0, 0.12], 0.012, swatch::ASPHALT);
    out.ground(GroundKind::Tarmac, |c| c == swatch::ASPHALT.0);
    if fine {
        solid_block(
            out,
            p,
            [0.30, 0.48],
            [0.02, 0.05],
            [0.012, 0.16],
            brick.darker(0.2),
        );
    }
}

fn inn_house(out: &mut Model, p: &Placed, fine: bool) {
    let wall = swatch::WALL;
    let brown = swatch::ROOF_BROWN;
    let main = [[0.04, 0.68], [0.22, 1.0], [0.0, 0.58]];
    let rows = |patches: &mut Vec<Patch>| {
        patches.extend(panes(3, [0.18, 0.38], 0.07, fine));
        patches.extend(panes(3, [0.60, 0.82], 0.07, fine));
    };
    let mut front = Vec::new();
    rows(&mut front);
    painted(out, p, main, Face::Front, wall, &front);
    let mut side = Vec::new();
    rows(&mut side);
    painted(out, p, main, Face::Low, wall.darker(0.07), &side);
    painted(
        out,
        p,
        main,
        Face::High,
        wall.darker(0.07),
        &panes(2, [0.20, 0.45], 0.09, fine),
    );
    let mut back = Vec::new();
    rows(&mut back);
    painted(out, p, main, Face::Back, wall.darker(0.14), &back);
    gable(
        out,
        p,
        [[0.04, 0.68], [0.20, 1.0], [0.58, 0.84]],
        true,
        brown,
        wall,
    );
    // The lower section at the high-u end, set back from the front.
    let low = [[0.68, 0.98], [0.40, 1.0], [0.0, 0.40]];
    painted(
        out,
        p,
        low,
        Face::Front,
        wall.darker(0.06),
        &panes(2, [0.30, 0.62], 0.10, fine),
    );
    painted(
        out,
        p,
        low,
        Face::High,
        wall.darker(0.06),
        &panes(2, [0.30, 0.62], 0.10, fine),
    );
    painted(out, p, low, Face::Low, wall.darker(0.06), &[]);
    painted(
        out,
        p,
        low,
        Face::Back,
        wall.darker(0.16),
        &panes(2, [0.30, 0.62], 0.10, fine),
    );
    gable(
        out,
        p,
        [[0.68, 0.98], [0.38, 1.0], [0.40, 0.62]],
        false,
        brown,
        wall,
    );
    // The gabled porch off-centre: two posts, an arched opening, a dark door behind it.
    level(out, p, [0.0, 0.34], [0.0, 0.22], 0.010, swatch::GRASS);
    level(out, p, [0.66, 1.0], [0.0, 0.40], 0.010, swatch::GRASS);
    out.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
    for u in [[0.375, 0.405], [0.595, 0.625]] {
        solid_block(out, p, u, [0.0, 0.03], [0.0, 0.34], swatch::DARK_WOOD);
    }
    gable(
        out,
        p,
        [[0.35, 0.65], [0.0, 0.25], [0.34, 0.52]],
        false,
        brown,
        wall,
    );
    arch_window(out, p, 0.50, 0.0, 0.02, 0.24, 0.075, wall, fine, false);
    solid_block(
        out,
        p,
        [0.44, 0.56],
        [0.19, 0.22],
        [0.0, 0.30],
        swatch::BLACK,
    );
    // The tall dark-red chimney at the low-u end, through the roof to the top.
    solid_block(
        out,
        p,
        [0.07, 0.15],
        [0.56, 0.69],
        [0.40, 1.0],
        swatch::DARK_RED,
    );
    solid_block(
        out,
        p,
        [0.055, 0.165],
        [0.545, 0.705],
        [0.93, 0.97],
        swatch::DARK_RED.darker(0.25),
    );
}

fn spired_hall_hall(out: &mut Model, p: &Placed, fine: bool) {
    let wall = swatch::SAND;
    let hall = [[0.02, 0.98], [0.30, 1.0], [0.0, 0.42]];
    let mut front = panes(6, [0.30, 0.62], 0.045, fine);
    front.push(Patch::new([0.20, 0.0, 0.28, 0.62], swatch::GLASS));
    painted(out, p, hall, Face::Front, wall, &front);
    painted(
        out,
        p,
        hall,
        Face::Low,
        wall.darker(0.07),
        &panes(4, [0.30, 0.62], 0.06, fine),
    );
    painted(
        out,
        p,
        hall,
        Face::High,
        wall.darker(0.07),
        &panes(4, [0.30, 0.62], 0.06, fine),
    );
    painted(
        out,
        p,
        hall,
        Face::Back,
        wall.darker(0.14),
        &panes(6, [0.30, 0.62], 0.045, fine),
    );
    level(out, p, [0.0, 1.0], [0.0, 0.30], 0.010, swatch::ASPHALT);
    out.ground(GroundKind::Tarmac, |c| c == swatch::ASPHALT.0);
    // A shallow hipped roof over the hall.
    {
        let (a, b) = (p.at(0.015, 0.28, 0.44), p.at(0.985, 1.0, 0.64));
        let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        if let Ok(bounds) = crate::space::Box3::try_new(lo, hi) {
            let along_x = matches!(p.front, crate::space::Side::S | crate::space::Side::N);
            let built = crate::parts::roof::roof(
                bounds,
                crate::parts::roof::Roof::Hip,
                crate::parts::wall::Plan::Rect,
                along_x,
                p.front,
                swatch::OLIVE_DRAB,
                wall,
                if fine { 4 } else { 2 },
            );
            out.push(built.model);
        }
    }
    // The pale balcony band projecting along the front, railed when fine.
    solid_block(
        out,
        p,
        [0.02, 0.98],
        [0.22, 0.32],
        [0.34, 0.44],
        swatch::WALL,
    );
    if fine {
        solid_block(
            out,
            p,
            [0.02, 0.98],
            [0.225, 0.245],
            [0.44, 0.50],
            swatch::WALL.darker(0.15),
        );
    }
    // The projecting bay at the high-u third, with three stacked ledges.
    let bay = [[0.56, 0.84], [0.10, 0.34], [0.0, 0.62]];
    let mut bay_front = panes(2, [0.55, 0.78], 0.10, fine);
    bay_front.push(Patch::new([0.38, 0.0, 0.62, 0.52], swatch::GLASS));
    painted(out, p, bay, Face::Front, wall.lighter(0.12), &bay_front);
    painted(
        out,
        p,
        bay,
        Face::Low,
        wall.darker(0.04),
        &panes(1, [0.35, 0.65], 0.18, fine),
    );
    painted(
        out,
        p,
        bay,
        Face::High,
        wall.darker(0.04),
        &panes(1, [0.35, 0.65], 0.18, fine),
    );
    painted(out, p, bay, Face::Back, wall.darker(0.10), &[]);
    for t in [[0.18, 0.22], [0.38, 0.42], [0.58, 0.62]] {
        solid_block(out, p, [0.53, 0.87], [0.06, 0.34], t, swatch::WALL);
    }
    // Three gold spires on the bay, the middle tallest, unevenly spaced.
    let gold = swatch::GOLD;
    for (cu, base_top, tip) in [
        (0.615f32, 0.80f32, 0.94f32),
        (0.705, 0.86, 1.0),
        (0.795, 0.78, 0.90),
    ] {
        solid_block(
            out,
            p,
            [cu - 0.034, cu + 0.034],
            [0.165, 0.275],
            [0.62, base_top],
            wall.darker(0.08),
        );
        let (lo, hi) = box_corners(p, [cu - 0.030, cu + 0.030], [0.18, 0.26], [base_top, tip]);
        let facets = if fine { 8 } else { 5 };
        out.add(
            Solid::cone(1.0, 0.0, 1.0, facets).fit(lo, hi),
            gold,
            Look::Flat,
        );
    }
}

fn tower_hotel_block(out: &mut Model, p: &Placed, fine: bool) {
    let pale = swatch::WALL;
    let green = swatch::GREEN.darker(0.10);
    let tower = [[0.03, 0.47], [0.18, 0.98], [0.0, 0.86]];
    // Vertical green stripes on the pale tower; dark slots in the pale ones when fine.
    let stripes = |patches: &mut Vec<Patch>| {
        for s in [0.14, 0.38, 0.62, 0.86] {
            patches.push(Patch::new([s - 0.09, 0.06, s + 0.09, 0.97], green));
            if fine && s < 0.5 {
                patches.push(window([s + 0.14, 0.30, s + 0.20, 0.72]));
            }
        }
    };
    let mut front = Vec::new();
    stripes(&mut front);
    painted(out, p, tower, Face::Front, pale, &front);
    let mut back = Vec::new();
    stripes(&mut back);
    painted(out, p, tower, Face::Back, pale.darker(0.12), &back);
    let mut low_end = Vec::new();
    stripes(&mut low_end);
    painted(out, p, tower, Face::Low, pale.darker(0.06), &low_end);
    painted(
        out,
        p,
        tower,
        Face::High,
        pale.darker(0.06),
        &stripes_only(),
    );
    level(out, p, tower[0], tower[1], 0.86, swatch::GREY);
    // Door at the tower's foot, facing the front across its podium strip.
    solid_block(
        out,
        p,
        [0.20, 0.30],
        [0.175, 0.185],
        [0.02, 0.22],
        swatch::GLASS,
    );
    // The flag on its pole over the tower roof, the stair house beside it.
    solid_block(
        out,
        p,
        [0.215, 0.24],
        [0.50, 0.53],
        [0.86, 1.0],
        swatch::CHROME,
    );
    quad(
        out,
        p,
        [
            [0.24, 0.515, 0.995],
            [0.42, 0.515, 0.995],
            [0.42, 0.515, 0.895],
            [0.24, 0.515, 0.895],
        ],
        green,
    );
    if fine {
        quad(
            out,
            p,
            [
                [0.24, 0.508, 0.95],
                [0.42, 0.508, 0.95],
                [0.42, 0.508, 0.925],
                [0.24, 0.508, 0.925],
            ],
            swatch::WHITE,
        );
    }
    solid_block(
        out,
        p,
        [0.31, 0.45],
        [0.66, 0.84],
        [0.86, 0.96],
        pale.darker(0.05),
    );
    solid_block(
        out,
        p,
        [0.35, 0.41],
        [0.635, 0.66],
        [0.88, 0.94],
        swatch::GLASS,
    );
    // The wing forward at high u, half the tower's height, with dark bands.
    let wing = [[0.47, 0.98], [0.04, 0.62], [0.0, 0.48]];
    let wing_wall = swatch::GREY.lighter(0.12);
    let mut wing_front = Vec::new();
    wing_front.extend(panes(5, [0.22, 0.44], 0.055, fine));
    wing_front.extend(panes(5, [0.58, 0.80], 0.055, fine));
    painted(out, p, wing, Face::Front, wing_wall, &wing_front);
    let mut wing_end = Vec::new();
    wing_end.extend(panes(2, [0.22, 0.44], 0.10, fine));
    wing_end.extend(panes(2, [0.58, 0.80], 0.10, fine));
    painted(out, p, wing, Face::High, wing_wall.darker(0.07), &wing_end);
    painted(out, p, wing, Face::Low, wing_wall.darker(0.07), &[]);
    painted(
        out,
        p,
        wing,
        Face::Back,
        wing_wall.darker(0.14),
        &panes(4, [0.30, 0.55], 0.06, fine),
    );
    level(out, p, wing[0], wing[1], 0.48, swatch::GREY.darker(0.18));
    level(out, p, [0.58, 0.86], [0.26, 0.54], 0.486, swatch::BLUE);
    level(out, p, [0.03, 0.47], [0.0, 0.18], 0.010, swatch::ASPHALT);
    out.ground(GroundKind::Tarmac, |c| c == swatch::ASPHALT.0);
}

/// Green-only stripes for the tower's inner end.
fn stripes_only() -> Vec<Patch> {
    let green = swatch::GREEN.darker(0.10);
    [0.20, 0.55, 0.85]
        .iter()
        .map(|&s| Patch::new([s - 0.10, 0.06, s + 0.10, 0.97], green))
        .collect()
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

    const ROWS: [Row; 11] = [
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
        (
            "0x040E",
            1038,
            r#"{ kind = "front_hotel", front = "w" }"#,
            [7.82, 6.59, 3.90],
            (232, 1),
        ),
        (
            "0x040A",
            1038,
            r#"{ kind = "front_hotel", front = "w" }"#,
            [5.86, 6.10, 2.92],
            (14, 0),
        ),
        (
            "0x403E",
            16446,
            r#"{ kind = "hospital", front = "n" }"#,
            [6.0, 6.75, 9.0],
            (191, 0),
        ),
        (
            "0x4041",
            16449,
            r#"{ kind = "jail", front = "s" }"#,
            [2.04, 2.29, 3.26],
            (159, 0),
        ),
        (
            "0x4047",
            1,
            r#"{ kind = "inn", front = "n" }"#,
            [2.98, 1.65, 1.89],
            (134, 0),
        ),
        (
            "0x4055",
            1,
            r#"{ kind = "spired_hall", front = "n" }"#,
            [18.32, 8.54, 10.37],
            (180, 0),
        ),
        (
            "0x4057",
            3,
            r#"{ kind = "tower_hotel", front = "n" }"#,
            [14.64, 16.48, 7.32],
            (78, 0),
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

    /// Each new row at its own far budget: drawn, not the barest box fallback.
    #[test]
    fn the_new_rows_fit_their_far_budget_without_the_box_fallback() {
        for &(id, seed, text, size, (t, near)) in &ROWS[4..] {
            let p: KindParams = toml_row(text).try_into().unwrap();
            let site = Site {
                size,
                seed,
                budget: budget(t, near),
            };
            let mut m = Model::new();
            Building::build(&p, &site, &mut m);
            let mesh: OpenModelMesh = m.finish_with(size, Building::FIT);
            let mut colours: Vec<[u8; 3]> = mesh.corner_colours.iter().flatten().copied().collect();
            colours.sort_unstable();
            colours.dedup();
            assert!(
                mesh.triangles.len() > 40 && colours.len() > 4,
                "{id}: {} tris, {} colours at budget {}",
                mesh.triangles.len(),
                colours.len(),
                site.budget
            );
            assert!(
                u32::try_from(mesh.triangles.len()).unwrap_or(u32::MAX) <= site.budget,
                "{id}: over its far budget {}",
                site.budget
            );
        }
    }

    #[test]
    fn the_new_pieces_reach_their_marks() {
        // The front slab stands tall at the front (`-x`): dark red reaching the top.
        let mesh = tris("0x040E");
        assert!(
            mesh.iter()
                .any(|t| t.2 == swatch::DARK_RED.0 && t.1[1] > 0.95 && t.1[0] < 0.25),
            "front_hotel: no tall red slab at the front"
        );
        // The hospital's blue H is high on its front (`+z` here is the back; front `n` is `-z`):
        // blue high up, away from the roof pad's low corner.
        let mesh = tris("0x403E");
        assert!(
            mesh.iter().any(|t| t.2 == swatch::BLUE.0
                && t.1[1] > 0.55
                && t.1[1] < 0.85
                && t.0[2] > 0.6
                && t.1[2] < 0.75),
            "hospital: no blue H board on the front"
        );
        // The inn's chimney is dark red at the low-u (`-x`) end, reaching the top.
        let mesh = tris("0x4047");
        assert!(
            mesh.iter()
                .any(|t| t.2 == swatch::DARK_RED.0 && t.1[1] > 0.95 && t.1[0] < 0.25),
            "inn: no tall chimney at the -x end"
        );
        // Three gold spires, the middle (by x) the tallest.
        let mesh = tris("0x4055");
        let gold: Vec<_> = mesh
            .iter()
            .filter(|t| t.2 == swatch::GOLD.0 && t.1[1] > 0.75)
            .collect();
        assert!(
            gold.len() >= 3,
            "spired_hall: only {} gold spire faces",
            gold.len()
        );
        // The tower hotel's green stripes and flag reach high on the low-u half.
        let mesh = tris("0x4057");
        assert!(
            mesh.iter().any(|t| t.1[1] > 0.95 && t.1[0] < 0.5),
            "tower_hotel: nothing reaches the top on the tower half"
        );
    }
}
