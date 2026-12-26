//! Authored shop, food and roadside designs (#2941), one per `Piece`.
//!
//! Each piece is a [`Trim`] drawn over the whole box, in shares of it: `u` along the front, `v`
//! back from it and `t` up. The coarse form (`fine` false) is the same layout with fewer small
//! pieces.

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::Patch;
use crate::parts::symbol::{Symbol, symbols};
use crate::solid::{Solid, facing, strip};
use stunt_core::contracts::GroundKind;

use super::lots::{Face, gable, level, painted, shed_roof, solid_block, wall_face, window};
use super::marks::{face_marks, face_rect, front_decal, ground_rect, upright_decal};
use super::trim::{Placed, Trim};
use super::{BuildingParams, Frame, Mass};

/// One authored shop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A low hall with a red entrance portal and a taller block set back on it.
    BigBox,
    /// A tall gabled bay with a porch, balcony and hat sign, beside a lower wing.
    Saloon,
    /// A hall with a porch and a longhorn head mounted on its stepped parapet.
    Roadhouse,
    /// A fast-food restaurant: gabled hall, flat kitchen, pylon sign and umbrella tables.
    FastFood,
    /// A courtyard store with a tower and a chevron board.
    ArrowStore,
    /// A supermarket under a barrel vault, with a porch, cart bay and round sign.
    Supermarket,
    /// A stepped pale-green main body and a continuous L-shaped low wing around a court.
    TwinBlock,
    /// A kiosk: a red-and-white counter ring under a long red gable roof.
    Kiosk,
    /// A car wash: a maroon tunnel open at both ends beside an olive lot.
    CarWash,
    /// A laundromat: a dark box with round machine doors on an olive front board.
    Laundromat,
}

/// A big-box store: a glazed front with a red entrance portal, a taller block behind.
pub(super) fn big_box(f: Frame) -> BuildingParams {
    whole(f, Piece::BigBox, swatch::WALL, swatch::DARK_WOOD)
}

/// A saloon: a tall gabled bay with a porch and balcony, and a lower wing projecting beside it.
pub(super) fn saloon(f: Frame) -> BuildingParams {
    whole(f, Piece::Saloon, swatch::WOOD, swatch::DARK_WOOD)
}

/// A roadhouse: a pale clapboard hall with a stepped western parapet and a longhorn head.
pub(super) fn roadhouse(f: Frame) -> BuildingParams {
    whole(
        f,
        Piece::Roadhouse,
        swatch::WALL.darker(0.08),
        swatch::ROOF_BROWN,
    )
}

/// An arrow store: a courtyard of olive-roofed masses around a paved court, a tall tower at
/// one front corner and a red chevron board at the court's opening.
pub(super) fn arrow_store(f: Frame) -> BuildingParams {
    whole(f, Piece::ArrowStore, swatch::WHITE, swatch::OLIVE_DRAB)
}

/// A fast-food restaurant: a gabled dining hall and a flat drive-through kitchen, a round cup
/// sign on a tall corner pylon, and tables with umbrellas outside.
pub(super) fn fast_food(f: Frame) -> BuildingParams {
    whole(f, Piece::FastFood, swatch::WHITE, swatch::RED)
}

/// A supermarket: a green barrel vault over the back hall, an entrance porch and cart bay on
/// the lot in front, and a round cart sign on a pole at the lot's corner.
pub(super) fn supermarket(f: Frame) -> BuildingParams {
    whole(f, Piece::Supermarket, swatch::WHITE, swatch::GREEN)
}

/// A twin block: one connected building — a stepped pale-green two-level main body across the
/// back and a continuous L-shaped low wing with mauve-brown pitched roofs wrapping a planted
/// court.
pub(super) fn twin_block(f: Frame) -> BuildingParams {
    whole(
        f,
        Piece::TwinBlock,
        swatch::GREEN.lighter(0.4),
        swatch::ROOF_BROWN,
    )
}

/// A kiosk: a low square counter ring in red and white blocks, two dark posts and a long red
/// gable roof overhanging it.
pub(super) fn kiosk(f: Frame) -> BuildingParams {
    whole(f, Piece::Kiosk, swatch::WHITE, swatch::RED)
}

/// A car wash: a maroon tunnel along the front-to-back axis on the low-u half, open at both
/// ends with olive brush rolls inside, an olive lot beside it and a drop sign on a pylon.
pub(super) fn car_wash(f: Frame) -> BuildingParams {
    whole(f, Piece::CarWash, swatch::DARK_RED, swatch::GREY)
}

/// A laundromat: a dark flat-roofed box with wide pale windows, a glazed door and three round
/// machine doors on an olive board across its front.
pub(super) fn laundromat(f: Frame) -> BuildingParams {
    whole(f, Piece::Laundromat, swatch::NAVY_GREY, swatch::GREY)
}

fn whole(f: Frame, piece: Piece, wall: Colour, roof: Colour) -> BuildingParams {
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Shop(piece)),
        ..Mass::default()
    };
    BuildingParams::authored(wall, f.front, vec![mass]).with_roof_colour(roof)
}

/// The model of `piece` at `p`.
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::BigBox => store_hall(&mut out, p, fine),
        Piece::Saloon => saloon_front(&mut out, p, fine),
        Piece::Roadhouse => roadhouse_hall(&mut out, p, fine),
        Piece::FastFood => fast_food_hall(&mut out, p, fine),
        Piece::ArrowStore => arrow_store_hall(&mut out, p, fine),
        Piece::Supermarket => supermarket_hall(&mut out, p, fine),
        Piece::TwinBlock => twin_block_hall(&mut out, p, fine),
        Piece::Kiosk => kiosk_counter(&mut out, p, fine),
        Piece::CarWash => car_wash_tunnel(&mut out, p, fine),
        Piece::Laundromat => laundromat_box(&mut out, p, fine),
    }
    out
}

/// A flat polygon of `[u, t]` points standing at depth `v`, facing the front or `back`.
fn upright(out: &mut Model, p: &Placed, points: &[[f32; 2]], v: f32, back: bool, colour: Colour) {
    let ring: Vec<_> = points.iter().map(|&[u, t]| p.at(u, v, t)).collect();
    let way = if back { 1.0 } else { 0.0 };
    let toward = p.toward([0.5, 0.5, 0.0], [0.5, way, 0.0]);
    out.add(facing(&ring, toward), colour, Look::Flat);
}

fn store_hall(out: &mut Model, p: &Placed, fine: bool) {
    let (brown, wall) = (p.roof, p.wall);
    // The low hall over the front, open on its front face to the glazing.
    let hall = [[0.0, 1.0], [0.046, 0.571], [0.0, 0.55]];
    let posts = [0.27, 0.4, 0.53, 0.735, 0.86, 0.985];
    let mut front = vec![
        window([0.27, 0.06, 0.55, 0.62]),
        Patch::new([0.58, 0.0, 0.72, 0.66], swatch::GREY.darker(0.4)),
        window([0.735, 0.06, 0.985, 0.62]),
    ];
    if fine {
        front.extend(
            posts
                .iter()
                .map(|&u| Patch::new([u, 0.0, u + 0.015, 0.66], swatch::WHITE)),
        );
    }
    painted(out, p, hall, Face::Front, wall, &front);
    for side in [Face::Low, Face::High] {
        painted(out, p, hall, side, wall, &[]);
    }
    painted(out, p, hall, Face::Back, wall.darker(0.12), &[]);
    // Its roof falls to the front.
    shed_roof(
        out,
        p,
        [[0.0, 1.0], [0.046, 0.571], [0.55, 0.72]],
        p.front,
        brown,
        wall,
    );

    // The taller block set back on the hall.
    let upper = [[0.38, 1.0], [0.571, 0.924], [0.0, 0.94]];
    painted(out, p, upper, Face::Front, wall, &[]);
    painted(out, p, upper, Face::Back, wall.darker(0.12), &[]);
    for side in [Face::Low, Face::High] {
        painted(out, p, upper, side, wall, &[]);
    }
    solid_block(out, p, upper[0], upper[1], [0.94, 1.0], brown);
    level(out, p, [0.0, 0.38], [0.571, 1.0], 0.015, swatch::ASPHALT);
    out.ground(GroundKind::Tarmac, |c| c == swatch::ASPHALT.0);

    // A thin red stripe along the top, and an entrance portal standing proud of the front with
    // a cart on a square board.
    solid_block(
        out,
        p,
        [0.0, 1.0],
        [0.046, 0.074],
        [0.66, 0.74],
        swatch::RED,
    );
    solid_block(
        out,
        p,
        [0.53, 0.77],
        [0.008, 0.122],
        [0.6, 1.0],
        swatch::RED,
    );
    for u in [0.53, 0.745] {
        solid_block(
            out,
            p,
            [u, u + 0.025],
            [0.008, 0.046],
            [0.0, 0.6],
            swatch::RED,
        );
    }
    if let Some(face) = wall_face(p, [0.595, 0.705], [0.008, 0.046], [0.66, 0.95], Face::Front) {
        let cart = symbols(
            Symbol::Cart,
            1,
            swatch::DARK_RED,
            [0.0, 0.0, 1.0, 1.0],
            face.size(),
        );
        face_marks(out, &face, swatch::WHITE, &cart);
    }
}

/// How far back the saloon's upper storey stands behind its porch posts: it stays forward,
/// over the porch, carrying the balcony and the hat sign.
const BAY_BACK: f32 = 0.20;
/// How far back the ground-floor front walls stand, of both the tall bay and the low wing:
/// the porch in front of them is open and deep enough for a standing actor.
const GROUND_BACK: f32 = 0.36;
/// The tall bay's upper `[u, v, t]` box: its right-hand mass, from the porch roof to its eave.
const BAY: [[f32; 2]; 3] = [[0.34, 1.0], [BAY_BACK, 1.0], [0.52, 0.74]];
/// The tall bay's ground-floor `[u, v, t]` box, set back behind the open porch.
const GROUND_BAY: [[f32; 2]; 3] = [[0.34, 1.0], [GROUND_BACK, 1.0], [0.0, 0.52]];
/// The lower wing's `[u, v, t]` box: its front set back a hair behind the bay's, which it
/// overlaps, and it stops short of the back.
const WING: [[f32; 2]; 3] = [[0.0, 0.36], [GROUND_BACK + 0.001, 0.86], [0.0, 0.48]];
/// The porch roof over the bay's front, which is also the balcony's floor, and the bay's eave.
const DECK: f32 = 0.52;
const EAVE: f32 = 0.74;

/// A tapered barrel standing at `[u, v]`, `half` wide in `u`, up to `top`.
fn barrel(out: &mut Model, p: &Placed, u: f32, v: f32, half: f32, top: f32, fine: bool) {
    let half_v = half * 0.8;
    let (a, b) = (
        p.at(u - half, v - half_v, 0.02),
        p.at(u + half, v + half_v, top),
    );
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    let facets = if fine { 8 } else { 6 };
    out.add(
        Solid::cylinder(1.0, 1.0, facets).fit(lo, hi),
        swatch::WOOD,
        Look::Flat,
    );
    if fine {
        // A dark hoop round the staves.
        let t = 0.45;
        let (a, b) = (
            p.at(u - half * 1.02, v - half_v * 1.02, t * top),
            p.at(u + half * 1.02, v + half_v * 1.02, t * top + 0.025),
        );
        let (lo, hi) = (
            [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
            [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
        );
        out.add(
            Solid::cylinder(1.0, 1.0, facets).fit(lo, hi),
            swatch::DARK_WOOD,
            Look::Flat,
        );
    }
}

/// A batwing leaf's top edge, `[s, t]` from hinge (`s` 0) to free edge (`s` 1): highest at the
/// hinge, dipping and curving down toward the middle.
const LEAF_TOP: [[f32; 2]; 5] = [
    [0.0, 0.435],
    [0.3, 0.425],
    [0.6, 0.40],
    [0.85, 0.37],
    [1.0, 0.35],
];
/// A batwing leaf's bottom edge, `[s, t]`: clear of the ground, rising a little to the free edge.
const LEAF_BOT: [[f32; 2]; 2] = [[0.0, 0.135], [1.0, 0.16]];

/// The `t` of edge `points` at `s`, straight between its corners.
fn leaf_at(points: &[[f32; 2]], s: f32) -> f32 {
    for w in points.windows(2) {
        let [[s0, t0], [s1, t1]] = *w else { continue };
        if s <= s1 {
            return t0 + (t1 - t0) * (s - s0) / (s1 - s0);
        }
    }
    points.last().map_or(0.0, |&[_s, t]| t)
}

/// The saloon's batwing doors: two red leaves hinged at the jambs of the tall bay's doorway
/// (`u` 0.56 and 0.78), swung ajar so the free edges stand proud of the wall and part in the
/// middle, covering only the doorway's middle height. `fine` adds louvred slats tilted out from
/// each leaf; the coarse form keeps one slat band a leaf.
fn batwings(out: &mut Model, p: &Placed, fine: bool) {
    let hinge_v = GROUND_BACK - 0.004;
    let width = 0.115;
    let leaves: [(f32, f32, f32); 2] = [(0.56, 1.0, 0.42), (0.78, -1.0, 0.22)];
    for (hinge_u, dir, rot) in leaves {
        let (sinr, cosr) = rot.sin_cos();
        let at = |s: f32, t: f32, d: f32| {
            let u = hinge_u + dir * (s * width * cosr + d * sinr);
            let v = hinge_v - s * width * sinr - d * cosr;
            p.at(u, v, t)
        };
        let ss = [0.0, 0.3, 0.6, 0.85, 1.0];
        let lower: Vec<_> = ss
            .iter()
            .map(|&s| at(s, leaf_at(&LEAF_BOT, s), 0.0))
            .collect();
        let upper: Vec<_> = ss
            .iter()
            .map(|&s| at(s, leaf_at(&LEAF_TOP, s), 0.0))
            .collect();
        out.add(strip(&lower, &upper), swatch::RED, Look::Flat);
        let normal = p.toward(
            [hinge_u, hinge_v, 0.3],
            [hinge_u + dir * sinr, hinge_v - cosr, 0.3],
        );
        // Louvre bands at level heights (inside the leaf at every `s`), not scaled to its
        // dipping top, so they read horizontal in the front view.
        let bands: &[f32] = if fine {
            &[0.20, 0.24, 0.28, 0.32]
        } else {
            &[0.26]
        };
        for &t in bands {
            // A louvre blade: its top edge on the leaf, its foot kicked out from the face.
            let blade = [
                at(0.08, t + 0.009, 0.006),
                at(0.92, t + 0.009, 0.006),
                at(0.92, t - 0.009, 0.017),
                at(0.08, t - 0.009, 0.017),
            ];
            out.add(facing(&blade, normal), swatch::DARK_WOOD, Look::Flat);
        }
    }
}

fn saloon_front(out: &mut Model, p: &Placed, fine: bool) {
    let (brown, trim) = (swatch::DARK_WOOD, swatch::DARK_WOOD);
    let wall = p.wall;
    // The boardwalk along the whole front, under the porch and before the wing, reaching the
    // set-back ground-floor walls.
    solid_block(out, p, [0.0, 1.0], [0.0, GROUND_BACK], [0.0, 0.025], brown);

    // The tall bay's ground floor, set back behind the open porch: batwing doors centred
    // between windows either side. Patch shares are of this floor's front (0.66 wide, 0.52
    // tall).
    let mut front = vec![
        Patch::new([0.32, 0.0, 0.682, 0.904], swatch::GLASS),
        window([0.106, 0.289, 0.242, 0.808]),
        window([0.75, 0.289, 0.924, 0.808]),
    ];
    if fine {
        // A mullion down each ground-floor window.
        for s in [0.174, 0.837] {
            front.push(Patch::new([s, 0.289, s + 0.01, 0.808], brown));
        }
    }
    painted(out, p, GROUND_BAY, Face::Front, wall, &front);
    // The doorway's jambs and lintel framing the dark recess (u 0.55..0.79, t 0..0.47).
    for jamb in [
        [[0.542, 0.0], [0.56, 0.0], [0.56, 0.475], [0.542, 0.475]],
        [[0.782, 0.0], [0.8, 0.0], [0.8, 0.475], [0.782, 0.475]],
        [[0.542, 0.462], [0.8, 0.462], [0.8, 0.48], [0.542, 0.48]],
    ] {
        upright(out, p, &jamb, GROUND_BACK - 0.008, false, brown);
    }
    batwings(out, p, fine);
    // The upper storey stays forward over the porch: a door and windows over the balcony.
    // Patch shares are of the upper front (0.66 wide, 0.22 tall).
    let mut upper_front = vec![
        Patch::new([0.152, 0.0, 0.288, 0.954], brown),
        window([0.424, 0.295, 0.561, 0.954]),
        window([0.727, 0.295, 0.924, 0.954]),
    ];
    if fine {
        // A glazed panel in the balcony door.
        upper_front.push(Patch::new([0.19, 0.395, 0.23, 0.864], swatch::WHITE));
    }
    painted(out, p, BAY, Face::Front, wall, &upper_front);
    // The bay's outer end: windows up both storeys (one long one when coarse).
    let mut ground_end = vec![];
    if fine {
        ground_end.push(window([0.15, 0.5, 0.38, 0.925]));
        ground_end.push(window([0.55, 0.5, 0.78, 0.925]));
    } else {
        ground_end.push(window([0.2, 0.5, 0.8, 0.9]));
    }
    painted(out, p, GROUND_BAY, Face::High, wall, &ground_end);
    let mut upper_end = vec![];
    if fine {
        upper_end.push(window([0.38, 0.02, 0.62, 0.66]));
    } else {
        upper_end.push(window([0.4, 0.1, 0.65, 0.6]));
    }
    painted(out, p, BAY, Face::High, wall, &upper_end);
    painted(out, p, GROUND_BAY, Face::Low, wall, &[]);
    painted(
        out,
        p,
        BAY,
        Face::Low,
        wall,
        &[window([0.45, 0.463, 0.75, 0.9])],
    );
    // The back of the bay, with its own door and windows on each floor.
    let ground_back = vec![
        Patch::new([0.42, 0.0, 0.58, 0.783], swatch::GLASS),
        window([0.12, 0.35, 0.3, 0.75]),
        window([0.7, 0.35, 0.88, 0.75]),
    ];
    painted(
        out,
        p,
        GROUND_BAY,
        Face::Back,
        wall.darker(0.18),
        &ground_back,
    );
    let mut upper_back = vec![
        window([0.12, 0.25, 0.3, 0.75]),
        window([0.7, 0.25, 0.88, 0.75]),
    ];
    if fine {
        upper_back.push(window([0.44, 0.3, 0.56, 0.75]));
    }
    painted(out, p, BAY, Face::Back, wall.darker(0.18), &upper_back);
    // Its gable rises to the box top, ridge front to back.
    gable(out, p, [BAY[0], BAY[1], [EAVE, 1.0]], false, trim, wall);

    // The lower wing projecting past the bay: a big window and a side door in its front,
    // windows along its outer end, and a shed roof climbing to the back.
    let wing_wall = swatch::OCHRE;
    let mut wing_front = vec![
        window([0.139, 0.354, 0.639, 0.792]),
        Patch::new([0.75, 0.0, 0.917, 0.708], brown),
    ];
    if fine {
        wing_front.push(Patch::new([0.381, 0.354, 0.395, 0.792], brown));
        wing_front.push(Patch::new([0.139, 0.56, 0.639, 0.585], brown));
        wing_front.push(Patch::new([0.82, 0.45, 0.85, 0.65], swatch::WHITE));
    }
    painted(out, p, WING, Face::Front, wing_wall, &wing_front);
    let mut wing_end = vec![];
    if fine {
        wing_end.push(window([0.15, 0.35, 0.4, 0.75]));
        wing_end.push(window([0.55, 0.35, 0.8, 0.75]));
        for s in [0.27, 0.67] {
            wing_end.push(Patch::new([s, 0.35, s + 0.015, 0.75], brown));
        }
    } else {
        wing_end.push(window([0.2, 0.4, 0.75, 0.7]));
    }
    painted(out, p, WING, Face::Low, wing_wall, &wing_end);
    painted(out, p, WING, Face::High, wing_wall, &[]);
    let wing_back = vec![window([0.3, 0.4, 0.7, 0.75])];
    painted(out, p, WING, Face::Back, wing_wall.darker(0.15), &wing_back);
    shed_roof(
        out,
        p,
        [WING[0], WING[1], [0.48, 0.62]],
        p.front,
        swatch::ROOF_WOOD,
        wing_wall,
    );

    // The porch over the bay's front on posts, its roof serving as the balcony floor, with a
    // railing round the balcony's open edges.
    solid_block(
        out,
        p,
        // A hair inside the bay's end walls, which cover part of it.
        [BAY[0][0] + 0.001, BAY[0][1] - 0.001],
        [0.0, GROUND_BACK + 0.01],
        [DECK, DECK + 0.05],
        brown,
    );
    solid_block(out, p, BAY[0], [0.0, 0.018], [DECK - 0.06, DECK], trim);
    // Thin posts at the porch's very front corners only: a middle post would stand before the
    // batwing doors, and nothing else stands in the open porch.
    for u in [0.355, 0.955] {
        solid_block(
            out,
            p,
            [u, u + 0.035],
            [0.0, 0.018],
            [0.025, DECK - 0.06],
            brown,
        );
    }
    let rail = swatch::WALL;
    solid_block(out, p, [0.345, 0.995], [0.005, 0.035], [0.66, 0.695], rail);
    solid_block(
        out,
        p,
        [0.965, 0.995],
        [0.005, BAY_BACK],
        [0.66, 0.695],
        rail,
    );
    solid_block(
        out,
        p,
        [0.345, 0.375],
        [0.005, BAY_BACK],
        [0.66, 0.695],
        rail,
    );
    if fine {
        // Balusters as flat quads: two triangles each, on the front and both open ends.
        let front_way = p.toward([0.5, 0.5, 0.0], [0.5, 0.0, 0.0]);
        for k in 0..9u8 {
            let u = 0.39 + 0.07 * f32::from(k);
            let quad = [
                p.at(u, 0.02, DECK + 0.05),
                p.at(u + 0.014, 0.02, DECK + 0.05),
                p.at(u + 0.014, 0.02, 0.66),
                p.at(u, 0.02, 0.66),
            ];
            out.add(facing(&quad, front_way), rail, Look::Flat);
        }
        for (u, uu) in [(0.977, 1.0), (0.35, 0.0)] {
            let way = p.toward([0.5, 0.5, 0.0], [uu, 0.5, 0.0]);
            for v in [0.06, 0.12, 0.18] {
                let quad = [
                    p.at(u, v, DECK + 0.05),
                    p.at(u, v + 0.014, DECK + 0.05),
                    p.at(u, v + 0.014, 0.66),
                    p.at(u, v, 0.66),
                ];
                out.add(facing(&quad, way), rail, Look::Flat);
            }
        }
    }

    // The hat sign: a wood-carved plaque standing proud of the gable's front. A scalloped,
    // chamfered board of horizontal planks with seam and grain lines, a raised border with
    // nails, and the hat carved in relief on it: layered facets at stepping depths, a lighter
    // top, darker shadow edges and creases, and a carved band, all in wood tones. The hat
    // stays the darkest shape on the board so it reads from far off. Layers sit a few
    // millimetres apart so nothing fights for the same plane (`v` runs back from the front).
    // Only named swatches: derived shades (and some warm hexes) snap to olive or salmon.
    let plank_light = swatch::WOOD;
    let seam = swatch::ROOF_WOOD;
    let hat_main = swatch::ROOF_WOOD;
    let hat_shadow = swatch::ROOF_WOOD;
    // The board's shaped face, with scallop bumps and pointed ears peeking out from behind its
    // edges, over a smaller backing block that gives it thickness in the round.
    let board = [
        [0.455, 0.985],
        [0.905, 0.985],
        [0.93, 0.95],
        [0.93, 0.75],
        [0.905, 0.715],
        [0.455, 0.715],
        [0.43, 0.75],
        [0.43, 0.95],
    ];
    upright(out, p, &board, 0.172, false, swatch::ROOF_WOOD);
    for centre in [0.515, 0.635, 0.755, 0.875] {
        let bump_top = [
            [centre - 0.055, 0.982],
            [centre - 0.04, 0.997],
            [centre + 0.04, 0.997],
            [centre + 0.055, 0.982],
        ];
        upright(out, p, &bump_top, 0.1728, false, swatch::ROOF_WOOD);
        let bump_bot = [
            [centre - 0.055, 0.718],
            [centre - 0.04, 0.703],
            [centre + 0.04, 0.703],
            [centre + 0.055, 0.718],
        ];
        upright(out, p, &bump_bot, 0.1728, false, swatch::ROOF_WOOD);
    }
    for ear in [
        [[0.928, 0.835], [0.94, 0.855], [0.928, 0.875]],
        [[0.432, 0.835], [0.42, 0.855], [0.432, 0.875]],
    ] {
        upright(out, p, &ear, 0.1728, false, swatch::ROOF_WOOD);
    }
    solid_block(
        out,
        p,
        [0.45, 0.91],
        [0.173, BAY_BACK],
        [0.73, 0.97],
        swatch::ROOF_WOOD,
    );
    // Horizontal planks over the board, their ends angled to follow its chamfers, with a dark
    // seam line between each pair.
    let planks: [([[f32; 2]; 4], Colour); 3] = [
        (
            [
                [0.452, 0.738],
                [0.908, 0.738],
                [0.916, 0.812],
                [0.444, 0.812],
            ],
            swatch::SAND,
        ),
        (
            [
                [0.442, 0.818],
                [0.918, 0.818],
                [0.918, 0.896],
                [0.442, 0.896],
            ],
            swatch::SAND,
        ),
        (
            [
                [0.446, 0.902],
                [0.914, 0.902],
                [0.904, 0.968],
                [0.456, 0.968],
            ],
            swatch::SAND,
        ),
    ];
    for (plank, tone) in planks {
        upright(out, p, &plank, 0.168, false, tone);
    }
    for [t0, t1] in [[0.812, 0.818], [0.896, 0.902]] {
        let seam_line = [[0.442, t0], [0.918, t0], [0.918, t1], [0.442, t1]];
        upright(out, p, &seam_line, 0.1665, false, seam);
    }
    // The raised border round the plaque.
    let border = swatch::DARK_WOOD;
    solid_block(out, p, [0.45, 0.91], [0.158, 0.174], [0.962, 0.978], border);
    solid_block(out, p, [0.45, 0.91], [0.158, 0.174], [0.728, 0.744], border);
    solid_block(
        out,
        p,
        [0.45, 0.466],
        [0.158, 0.174],
        [0.728, 0.978],
        border,
    );
    solid_block(
        out,
        p,
        [0.894, 0.91],
        [0.158, 0.174],
        [0.728, 0.978],
        border,
    );

    let tips_x = [0.47, 0.575, 0.68, 0.785, 0.89];
    let tips_top = [0.85, 0.828, 0.812, 0.828, 0.85];
    let tips_bot = [0.808, 0.79, 0.775, 0.79, 0.808];
    for (((&x0, &x1), (&t0, &t1)), (&b0, &b1)) in tips_x
        .iter()
        .zip(tips_x.iter().skip(1))
        .zip(tips_top.iter().zip(tips_top.iter().skip(1)))
        .zip(tips_bot.iter().zip(tips_bot.iter().skip(1)))
    {
        // The brim as one dark carved band, with a lit strip along its top edge catching
        // the light; kept solid so it reads at a distance.
        let seg = [[x0, t0], [x1, t1], [x1, b1], [x0, b0]];
        upright(out, p, &seg, 0.16, false, hat_shadow);
        let lit = [[x0, t0], [x1, t1], [x1, t1 - 0.006], [x0, t0 - 0.006]];
        upright(out, p, &lit, 0.1593, false, plank_light);
    }
    // The crown: a tall shape with a creased top, its left facet lit, its right in shade.
    let crown = [
        [0.59, 0.815],
        [0.605, 0.95],
        [0.655, 0.95],
        [0.68, 0.925],
        [0.705, 0.95],
        [0.755, 0.95],
        [0.77, 0.815],
    ];
    upright(out, p, &crown, 0.1605, false, hat_main);
    let facet_lit = [
        [0.592, 0.845],
        [0.607, 0.948],
        [0.652, 0.948],
        [0.668, 0.928],
        [0.662, 0.845],
    ];
    upright(out, p, &facet_lit, 0.157, false, swatch::DARK_WOOD);
    let facet_shade = [
        [0.712, 0.845],
        [0.708, 0.948],
        [0.753, 0.948],
        [0.768, 0.845],
    ];
    upright(out, p, &facet_shade, 0.157, false, hat_main);
    // The carved band round the crown's foot: deep stained wood, lit along its top edge and
    // shadowed along its foot.
    let band = [
        [0.585, 0.808],
        [0.775, 0.808],
        [0.772, 0.846],
        [0.588, 0.846],
    ];
    upright(out, p, &band, 0.1555, false, swatch::DARK_RED);
    let band_lit = [
        [0.585, 0.841],
        [0.775, 0.841],
        [0.775, 0.846],
        [0.585, 0.846],
    ];
    upright(out, p, &band_lit, 0.1548, false, swatch::SAND);
    if fine {
        // Creases running down from the crown's dent, grain strokes in the planks clear of
        // the hat, the band's buckle, and nails through the border.
        for crease in [
            [[0.672, 0.922], [0.684, 0.93], [0.652, 0.88], [0.64, 0.872]],
            [[0.688, 0.922], [0.696, 0.93], [0.72, 0.872], [0.732, 0.88]],
        ] {
            upright(out, p, &crease, 0.1545, false, hat_shadow);
        }
        let grains: [[f32; 3]; 4] = [
            [0.47, 0.54, 0.76],
            [0.83, 0.9, 0.755],
            [0.475, 0.56, 0.94],
            [0.805, 0.885, 0.935],
        ];
        for [x0, x1, t] in grains {
            let grain = [[x0, t], [x1, t], [x1, t + 0.008], [x0, t + 0.008]];
            upright(out, p, &grain, 0.166, false, seam);
        }
        let buckle = [[0.667, 0.82], [0.693, 0.82], [0.693, 0.842], [0.667, 0.842]];
        upright(out, p, &buckle, 0.1542, false, swatch::DESERT);
        let buckle_hole = [
            [0.673, 0.827],
            [0.687, 0.827],
            [0.687, 0.835],
            [0.673, 0.835],
        ];
        upright(out, p, &buckle_hole, 0.1538, false, hat_shadow);
        for (u, t) in [
            (0.458, 0.97),
            (0.68, 0.97),
            (0.902, 0.97),
            (0.458, 0.736),
            (0.68, 0.736),
            (0.902, 0.736),
        ] {
            let nail = [
                [u - 0.006, t - 0.006],
                [u + 0.006, t - 0.006],
                [u + 0.006, t + 0.006],
                [u - 0.006, t + 0.006],
            ];
            upright(out, p, &nail, 0.155, false, swatch::CHROME);
        }
    }

    // A brick chimney through the bay roof near the back.
    solid_block(
        out,
        p,
        [0.78, 0.88],
        [0.72, 0.82],
        [0.80, 0.97],
        swatch::GREY.darker(0.35),
    );

    // Before the wing, at its low-u end clear of the porch: a hitching rail on posts, barrels
    // by its corner, and a barrel behind.
    for u in [0.04, 0.15, 0.26] {
        solid_block(out, p, [u, u + 0.025], [0.02, 0.05], [0.025, 0.165], brown);
    }
    solid_block(out, p, [0.03, 0.295], [0.022, 0.052], [0.13, 0.165], brown);
    barrel(out, p, 0.26, 0.315, 0.033, 0.24, fine);
    if fine {
        barrel(out, p, 0.04, 0.09, 0.03, 0.19, fine);
        barrel(out, p, 0.10, 0.93, 0.035, 0.22, fine);
        // A bench on the porch against the back wall past the doorway, and a lantern hung
        // from the porch roof against the same wall, clear of the doors and the open porch.
        solid_block(out, p, [0.83, 0.96], [0.315, 0.355], [0.10, 0.145], brown);
        for u in [0.855, 0.93] {
            solid_block(out, p, [u, u + 0.025], [0.32, 0.35], [0.025, 0.10], brown);
        }
        solid_block(
            out,
            p,
            [0.885, 0.915],
            [0.315, 0.345],
            [0.40, 0.46],
            swatch::BLACK,
        );
        solid_block(
            out,
            p,
            [0.895, 0.905],
            [0.323, 0.337],
            [0.415, 0.445],
            swatch::YELLOW,
        );
        solid_block(
            out,
            p,
            [0.898, 0.904],
            [0.328, 0.34],
            [0.46, 0.52],
            swatch::BLACK,
        );
    }
}

/// How far back the roadhouse's front stands, behind its porch posts.
const SET_BACK: f32 = 0.10;

fn roadhouse_hall(out: &mut Model, p: &Placed, fine: bool) {
    let (wall, roof) = (p.wall, p.roof);
    let body = [[0.06, 0.94], [SET_BACK, 0.98], [0.0, 0.55]];
    let shade = wall.darker(0.32);
    let trim = swatch::DARK_WOOD;
    let grey = swatch::GREY.darker(0.42);
    let mut front = vec![
        // Dark recess and double saloon doors.
        Patch::new([0.26, 0.0, 0.74, 0.74], shade),
        Patch::new([0.38, 0.0, 0.62, 0.64], grey),
    ];
    if fine {
        front.push(Patch::new([0.495, 0.0, 0.505, 0.64], shade));
        front.push(window([0.07, 0.08, 0.21, 0.52]));
        front.push(window([0.79, 0.08, 0.93, 0.52]));
    }
    painted(out, p, body, Face::Front, wall, &front);
    let slots = [0.10, 0.42, 0.74].map(|u| window([u, 0.42, u + 0.18, 0.64]));
    for side in [Face::Low, Face::High] {
        painted(out, p, body, side, wall.darker(0.10), &slots);
    }
    let back = [Patch::new([0.28, 0.0, 0.72, 0.78], shade)];
    painted(out, p, body, Face::Back, wall.darker(0.18), &back);
    gable(
        out,
        p,
        [[0.06, 0.94], [SET_BACK + 0.05, 0.98], [0.55, 0.70]],
        false,
        roof,
        wall,
    );

    // Three-tier western false-front parapet facade rising above the gabled hall.
    solid_block(
        out,
        p,
        [0.06, 0.94],
        [SET_BACK, SET_BACK + 0.05],
        [0.55, 0.69],
        wall,
    );
    solid_block(
        out,
        p,
        [0.18, 0.82],
        [SET_BACK, SET_BACK + 0.05],
        [0.69, 0.77],
        wall,
    );
    solid_block(
        out,
        p,
        [0.30, 0.70],
        [SET_BACK, SET_BACK + 0.05],
        [0.77, 0.83],
        trim,
    );
    // Coping caps along the parapet steps.
    solid_block(
        out,
        p,
        [0.05, 0.95],
        [SET_BACK - 0.01, SET_BACK + 0.06],
        [0.68, 0.705],
        trim,
    );
    solid_block(
        out,
        p,
        [0.17, 0.83],
        [SET_BACK - 0.01, SET_BACK + 0.06],
        [0.76, 0.785],
        trim,
    );

    // Deeper sloped shed-roof porch across the full hall width on four posts with low side rails.
    shed_roof(
        out,
        p,
        [[0.04, 0.96], [0.0, SET_BACK], [0.38, 0.48]],
        p.front,
        roof,
        trim,
    );
    for u in [0.06, 0.28, 0.69, 0.91] {
        solid_block(out, p, [u, u + 0.03], [0.0, 0.025], [0.0, 0.39], trim);
    }
    for [u0, u1] in [[0.09, 0.28], [0.72, 0.91]] {
        solid_block(out, p, [u0, u1], [0.0, 0.02], [0.16, 0.19], trim);
    }

    // Tall vertical projecting blade sign on the front-low corner in deep blue with a star emblem.
    solid_block(
        out,
        p,
        [0.0, 0.06],
        [0.02, 0.12],
        [0.46, 0.82],
        swatch::DARK_BLUE,
    );
    if let Some(face) = wall_face(p, [0.0, 0.06], [0.02, 0.12], [0.46, 0.82], Face::Front) {
        let size = face.size();
        for patch in symbols(
            Symbol::Star,
            1,
            swatch::YELLOW,
            [0.08, 0.25, 0.92, 0.75],
            size,
        ) {
            if let Some(ink) = patch.ink {
                face_rect(out, &face, patch.rect, ink);
            }
        }
    }

    // Tapered exterior brick chimney rising up the opposite (+u / High) side wall to the box top.
    solid_block(
        out,
        p,
        [0.94, 1.0],
        [0.54, 0.72],
        [0.0, 0.46],
        swatch::BRICK,
    );
    solid_block(
        out,
        p,
        [0.94, 0.99],
        [0.57, 0.69],
        [0.46, 0.96],
        swatch::BRICK,
    );
    solid_block(out, p, [0.93, 1.0], [0.555, 0.705], [0.96, 1.0], trim);

    // Our own bull's head, mounted boldly on the stepped parapet with wide pale horns.
    let hide = swatch::DARK_WOOD.darker(0.2);
    let face = SET_BACK - 0.035;
    solid_block(out, p, [0.43, 0.57], [face, SET_BACK], [0.59, 0.69], hide);
    solid_block(
        out,
        p,
        [0.46, 0.54],
        [face - 0.02, face],
        [0.56, 0.62],
        roof.lighter(0.4),
    );
    for (inner, tip) in [(0.43, 0.16), (0.57, 0.84)] {
        let horn = [[inner, 0.645], [tip, 0.735], [inner, 0.685]];
        upright(out, p, &horn, face, false, swatch::WHITE);
    }
}

/// A quad of `[u, v, t]` points, seen from `to` looking from `from`.
fn quad(
    out: &mut Model,
    p: &Placed,
    points: &[[f32; 3]],
    from: [f32; 3],
    to: [f32; 3],
    colour: Colour,
) {
    let ring: Vec<_> = points.iter().map(|&[u, v, t]| p.at(u, v, t)).collect();
    out.add(facing(&ring, p.toward(from, to)), colour, Look::Flat);
}

/// A hipped roof over `u`, `v`: eaves at `eave`, a ridge along `u` at `v = mid` rising to `top`,
/// the ridge running over `ridge_u`.
#[expect(
    clippy::too_many_arguments,
    reason = "the footprint, heights and ridge are independent"
)]
fn hip(
    out: &mut Model,
    p: &Placed,
    u: [f32; 2],
    v: [f32; 2],
    eave: f32,
    top: f32,
    mid: f32,
    ridge_u: [f32; 2],
    colour: Colour,
) {
    let cu = f32::midpoint(u[0], u[1]);
    let a = [u[0], v[0], eave];
    let b = [u[1], v[0], eave];
    let c = [u[1], v[1], eave];
    let d = [u[0], v[1], eave];
    let r0 = [ridge_u[0], mid, top];
    let r1 = [ridge_u[1], mid, top];
    // Each face looks from the roof's centre through its own centroid: a direction along the
    // slope itself (ridge to eave) lies in the face's plane and leaves its winding to chance.
    let centre = [cu, mid, f32::midpoint(eave, top)];
    let centroid = |pts: &[[f32; 3]]| -> [f32; 3] {
        let n = f32::from(u8::try_from(pts.len()).unwrap_or(4));
        [
            pts.iter().map(|q| q[0]).sum::<f32>() / n,
            pts.iter().map(|q| q[1]).sum::<f32>() / n,
            pts.iter().map(|q| q[2]).sum::<f32>() / n,
        ]
    };
    let faces: [&[[f32; 3]]; 4] = [&[a, b, r1, r0], &[c, d, r0, r1], &[d, a, r0], &[b, c, r1]];
    for face in faces {
        quad(out, p, face, centre, centroid(face), colour);
    }
    // The eaves' underside, in shade.
    let ring = [a, b, c, d].map(|[uu, vv, tt]| p.at(uu, vv, tt));
    out.add(
        facing(&ring, [0.0, -1.0, 0.0]),
        colour.darker(0.3),
        Look::Flat,
    );
}

/// The walls of one wing-like box, windows on `front` and the `u` ends (deep ones when fine).
#[expect(
    clippy::too_many_arguments,
    reason = "the box, height, colour and door are independent"
)]
fn wing_walls(
    out: &mut Model,
    p: &Placed,
    u: [f32; 2],
    v: [f32; 2],
    top: f32,
    wall: Colour,
    fine: bool,
    door: bool,
) {
    let mut front = vec![window([0.18, 0.25, 0.82, 0.75])];
    if door {
        front.push(Patch::new([0.42, 0.0, 0.58, 0.62], swatch::GLASS));
    }
    if fine {
        front.push(Patch::new([0.49, 0.25, 0.51, 0.75], wall.darker(0.3)));
    }
    painted(out, p, [u, v, [0.0, top]], Face::Front, wall, &front);
    let mut back = vec![window([0.25, 0.3, 0.75, 0.7])];
    if fine {
        back.push(window([0.62, 0.32, 0.78, 0.68]));
    }
    painted(
        out,
        p,
        [u, v, [0.0, top]],
        Face::Back,
        wall.darker(0.14),
        &back,
    );
    for side in [Face::Low, Face::High] {
        let patches = if fine {
            vec![
                window([0.2, 0.35, 0.42, 0.65]),
                window([0.58, 0.35, 0.8, 0.65]),
            ]
        } else {
            vec![window([0.25, 0.35, 0.75, 0.65])]
        };
        painted(
            out,
            p,
            [u, v, [0.0, top]],
            side,
            wall.darker(0.07),
            &patches,
        );
    }
}

/// A symbol's cells mapped onto a round sign centred at `[cu, tc]` of radius `rt` (a share of
/// the height), standing at depth `v` facing the front or `back`.
#[expect(
    clippy::too_many_arguments,
    reason = "the sign's centre, radius, depth and symbol are independent"
)]
fn sign_symbol(
    out: &mut Model,
    p: &Placed,
    symbol: Symbol,
    ink: Colour,
    cu: f32,
    tc: f32,
    rt: f32,
    v: f32,
    back: bool,
) {
    let [w, h, l] = p.bounds.size();
    let span_u = match p.front {
        crate::space::Side::S | crate::space::Side::N => w,
        crate::space::Side::E | crate::space::Side::W => l,
    };
    let ru = rt * h / span_u.max(1e-6);
    let patches = symbols(
        symbol,
        1,
        ink,
        [0.2, 0.15, 0.8, 0.85],
        [2.0 * ru * span_u, 2.0 * rt * h],
    );
    for patch in patches {
        let [s0, t0, s1, t1] = patch.rect;
        let cell = [
            [cu + (2.0 * s0 - 1.0) * ru, tc + (2.0 * t0 - 1.0) * rt],
            [cu + (2.0 * s1 - 1.0) * ru, tc + (2.0 * t0 - 1.0) * rt],
            [cu + (2.0 * s1 - 1.0) * ru, tc + (2.0 * t1 - 1.0) * rt],
            [cu + (2.0 * s0 - 1.0) * ru, tc + (2.0 * t1 - 1.0) * rt],
        ];
        upright_decal(out, p, v, back, &cell, patch.ink.unwrap_or(ink));
    }
}

fn arrow_store_hall(out: &mut Model, p: &Placed, fine: bool) {
    let wall = swatch::WHITE;
    let olive = swatch::OLIVE_DRAB;
    let eave = 0.42;
    // A courtyard plan, not an H: a long hall across the back, a wing projecting forward at the
    // low-u end, and a tall tower at the front high-u corner linked back to the hall, so the
    // court between them is enclosed on three sides.
    let hall = [[0.0, 1.0], [0.576, 1.0]];
    wing_walls(out, p, hall[0], hall[1], eave, wall, fine, true);
    gable(out, p, [hall[0], hall[1], [eave, 0.58]], true, olive, wall);
    let wing = [[0.0, 0.367], [0.078, 0.576]];
    wing_walls(out, p, wing[0], wing[1], eave, wall, fine, false);
    gable(out, p, [wing[0], wing[1], [eave, 0.58]], false, olive, wall);
    // The tower: the tall mass, under a short-ridged olive hip reaching the box top.
    let tower = [[0.722, 1.0], [0.078, 0.396]];
    wing_walls(out, p, tower[0], tower[1], 0.78, wall, fine, false);
    hip(
        out,
        p,
        tower[0],
        tower[1],
        0.78,
        1.0,
        0.237,
        [0.789, 0.933],
        olive.darker(0.12),
    );
    // The low link from the tower back to the hall, plain walls with a flat olive roof.
    solid_block(
        out,
        p,
        [0.722, 1.0],
        [0.396, 0.576],
        [0.0, 0.3],
        wall.darker(0.08),
    );
    level(
        out,
        p,
        [0.722, 1.0],
        [0.396, 0.576],
        0.305,
        olive.darker(0.1),
    );
    // The court between them, paved, with crates and a barrel when fine.
    level(
        out,
        p,
        [0.367, 0.722],
        [0.078, 0.576],
        0.02,
        swatch::GREY.darker(0.2),
    );
    out.ground(GroundKind::Tarmac, |c| c == swatch::GREY.darker(0.2).0);
    if fine {
        solid_block(
            out,
            p,
            [0.433, 0.533],
            [0.142, 0.237],
            [0.02, 0.2],
            swatch::WOOD,
        );
        solid_block(
            out,
            p,
            [0.567, 0.656],
            [0.396, 0.481],
            [0.02, 0.16],
            swatch::WOOD,
        );
        barrel(out, p, 0.633, 0.206, 0.039, 0.22, fine);
    }
    // The red board with a yellow chevron on two posts at the court's front opening.
    for u in [0.45, 0.617] {
        solid_block(
            out,
            p,
            [u, u + 0.028],
            [0.01, 0.052],
            [0.0, 0.54],
            swatch::DARK_WOOD,
        );
    }
    solid_block(
        out,
        p,
        [0.389, 0.711],
        [0.004, 0.047],
        [0.54, 0.84],
        swatch::RED,
    );
    // Two convex halves of the chevron, painted on both faces of the board.
    let chevron = [
        [[0.456, 0.6], [0.633, 0.69], [0.561, 0.69], [0.456, 0.655]],
        [[0.561, 0.69], [0.633, 0.69], [0.456, 0.78], [0.456, 0.725]],
    ];
    for half in &chevron {
        upright_decal(out, p, 0.004, false, half, swatch::YELLOW);
        upright_decal(out, p, 0.047, true, half, swatch::YELLOW);
    }
    if fine {
        for t in [0.555, 0.81] {
            solid_block(
                out,
                p,
                [0.4, 0.7],
                [0.001, 0.05],
                [t, t + 0.018],
                swatch::YELLOW,
            );
        }
    }
}

fn fast_food_hall(out: &mut Model, p: &Placed, fine: bool) {
    // Paving over the lot, a darker drive lane in front of and beside the kitchen.
    level(
        out,
        p,
        [0.0, 1.0],
        [0.0, 1.0],
        0.015,
        swatch::GREY.darker(0.2),
    );
    ground_rect(out, p, 0.015, [0.6, 1.0], [0.0, 0.2], swatch::ASPHALT);
    ground_rect(out, p, 0.015, [0.86, 1.0], [0.2, 0.68], swatch::ASPHALT);
    out.ground(GroundKind::Tarmac, |c| {
        c == swatch::GREY.darker(0.2).0 || c == swatch::ASPHALT.0
    });
    if fine {
        for u in [0.66, 0.78, 0.9] {
            ground_rect(out, p, 0.015, [u, u + 0.05], [0.08, 0.11], swatch::WHITE);
        }
    }
    // The dining hall at the back-left: white walls, a glazed front, a red gable over it with
    // its ridge running front to back.
    let hall = [[0.06, 0.58], [0.32, 0.96], [0.0, 0.48]];
    let mut hall_front = vec![
        window([0.08, 0.2, 0.92, 0.75]),
        Patch::new([0.44, 0.0, 0.56, 0.62], swatch::GLASS),
    ];
    if fine {
        hall_front.push(Patch::new([0.495, 0.2, 0.505, 0.75], swatch::WHITE));
    }
    painted(out, p, hall, Face::Front, swatch::WHITE, &hall_front);
    for side in [Face::Low, Face::High] {
        painted(
            out,
            p,
            hall,
            side,
            swatch::WHITE.darker(0.05),
            &[window([0.25, 0.3, 0.75, 0.7])],
        );
    }
    painted(
        out,
        p,
        hall,
        Face::Back,
        swatch::WHITE.darker(0.1),
        &[window([0.2, 0.3, 0.8, 0.65])],
    );
    gable(
        out,
        p,
        [hall[0], hall[1], [0.48, 0.72]],
        false,
        swatch::RED,
        swatch::WHITE,
    );
    // The flat-roofed kitchen forward on the right, with a drive-through hatch on its front
    // and a serving canopy on posts over the lane beside it.
    let kitchen = [[0.6, 0.86], [0.2, 0.68], [0.0, 0.52]];
    let mut grub_front = vec![Patch::new([0.2, 0.08, 0.85, 0.62], swatch::GLASS)];
    if fine {
        grub_front.push(window([0.68, 0.08, 0.92, 0.62]));
    }
    painted(
        out,
        p,
        kitchen,
        Face::Front,
        swatch::WHITE.darker(0.04),
        &grub_front,
    );
    painted(
        out,
        p,
        kitchen,
        Face::High,
        swatch::WHITE.darker(0.08),
        &[window([0.3, 0.25, 0.7, 0.65])],
    );
    painted(out, p, kitchen, Face::Low, swatch::WHITE.darker(0.08), &[]);
    painted(
        out,
        p,
        kitchen,
        Face::Back,
        swatch::WHITE.darker(0.12),
        &[window([0.25, 0.3, 0.75, 0.65])],
    );
    level(
        out,
        p,
        kitchen[0],
        kitchen[1],
        0.52,
        swatch::GREY.darker(0.25),
    );
    solid_block(
        out,
        p,
        kitchen[0],
        [0.2, 0.23],
        [0.52, 0.57],
        swatch::WHITE.darker(0.1),
    );
    solid_block(
        out,
        p,
        [0.83, 0.86],
        kitchen[1],
        [0.52, 0.57],
        swatch::WHITE.darker(0.1),
    );
    // The serving canopy over the side lane, on two posts at its outer corners.
    solid_block(
        out,
        p,
        [0.86, 0.995],
        [0.28, 0.6],
        [0.36, 0.41],
        swatch::RED,
    );
    for v in [0.31, 0.54] {
        solid_block(
            out,
            p,
            [0.965, 0.99],
            [v, v + 0.03],
            [0.02, 0.36],
            swatch::GREY.darker(0.3),
        );
    }
    // Outdoor tables with umbrellas on the forecourt before the hall, when fine: the coarse
    // form keeps the hall, kitchen and pylon and drops the furniture.
    let settings: &[(f32, f32)] = if fine {
        &[(0.24, 0.15), (0.42, 0.15)]
    } else {
        &[]
    };
    let facets = if fine { 8 } else { 6 };
    for &(cu, cv) in settings {
        level(
            out,
            p,
            [cu - 0.045, cu + 0.045],
            [cv - 0.04, cv + 0.04],
            0.19,
            swatch::WHITE,
        );
        solid_block(
            out,
            p,
            [cu - 0.01, cu + 0.01],
            [cv - 0.01, cv + 0.01],
            [0.02, 0.42],
            swatch::GREY.darker(0.3),
        );
        let (a, b) = (
            p.at(cu - 0.075, cv - 0.055, 0.38),
            p.at(cu + 0.075, cv + 0.055, 0.5),
        );
        let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        out.add(
            Solid::cone(1.0, 0.0, 1.0, facets).fit(lo, hi),
            swatch::RED,
            Look::Flat,
        );
    }
    // The tall corner pylon at the front-left: a red post carrying a round yellow sign with
    // our cup on both faces, reaching the top of the box.
    solid_block(out, p, [0.045, 0.115], [0.03, 0.1], [0.0, 0.7], swatch::RED);
    let sides = if fine { 12 } else { 8 };
    disc(out, p, 0.08, 0.845, 0.155, 0.025, swatch::YELLOW, sides);
    // The sign's back, a plain disc facing the other way.
    {
        let [w, h, l] = p.bounds.size();
        let span_u = match p.front {
            crate::space::Side::S | crate::space::Side::N => w,
            crate::space::Side::E | crate::space::Side::W => l,
        };
        let ru = 0.155 * h / span_u.max(1e-6);
        let mut ring = Vec::new();
        for k in 0..sides {
            let a = 2.0 * core::f32::consts::PI * f32::from(k) / f32::from(sides);
            ring.push(p.at(0.08 + ru * a.cos(), 0.105, 0.845 + 0.155 * a.sin()));
        }
        let toward = p.toward([0.5, 0.0, 0.5], [0.5, 1.0, 0.5]);
        out.add(
            facing(&ring, toward),
            swatch::YELLOW.darker(0.12),
            Look::Flat,
        );
    }
    if fine {
        // Our cup as a few silhouette polygons on both faces of the disc: a tapered body, a
        // handle blob and a saucer bar. (Symbol cells would cost more than the row can pay.)
        let [w, h, l] = p.bounds.size();
        let span_u = match p.front {
            crate::space::Side::S | crate::space::Side::N => w,
            crate::space::Side::E | crate::space::Side::W => l,
        };
        let ru = 0.155 * h / span_u.max(1e-6);
        let cup: [[f32; 2]; 4] = [[-0.38, -0.28], [0.28, -0.28], [0.18, 0.32], [-0.28, 0.32]];
        let handle: [[f32; 2]; 4] = [[0.3, 0.24], [0.52, 0.2], [0.54, -0.08], [0.32, -0.14]];
        let saucer: [[f32; 2]; 4] = [[-0.42, -0.42], [0.42, -0.42], [0.36, -0.3], [-0.36, -0.3]];
        for (v, back) in [(0.025f32, false), (0.105, true)] {
            for part in [&cup, &handle, &saucer] {
                let pts: Vec<[f32; 2]> = part
                    .iter()
                    .map(|&[s, tt]| [0.08 + s * ru, 0.845 + tt * 0.155])
                    .collect();
                upright_decal(out, p, v, back, &pts, swatch::DARK_RED);
            }
        }
    } else {
        let spot = disc_ring(p, 0.08, 0.845, 0.06, 8);
        front_decal(out, p, 0.025, &spot, swatch::RED);
    }
}

/// A barrel-vault roof over the box, its ridge along the world's z axis.
#[expect(
    clippy::too_many_arguments,
    reason = "the vault's footprint, rise, colours and chords are independent"
)]
fn barrel_vault(
    out: &mut Model,
    p: &Placed,
    u: [f32; 2],
    v: [f32; 2],
    t: [f32; 2],
    colour: Colour,
    wall: Colour,
    facets: usize,
) {
    let (a, b) = (p.at(u[0], v[0], t[0]), p.at(u[1], v[1], t[1]));
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    if let Ok(bounds) = crate::space::Box3::try_new(lo, hi) {
        let built = crate::parts::roof::roof(
            bounds,
            crate::parts::roof::Roof::Barrel,
            crate::parts::wall::Plan::Rect,
            false,
            p.front,
            colour,
            wall,
            facets,
        );
        out.push(built.model);
    }
}

fn supermarket_hall(out: &mut Model, p: &Placed, fine: bool) {
    // The paved lot over the front part, under the porch and cart bay.
    solid_block(
        out,
        p,
        [0.0, 1.0],
        [0.0, 0.38],
        [0.0, 0.03],
        swatch::GREY.darker(0.12),
    );
    out.ground(GroundKind::Tarmac, |c| c == swatch::GREY.darker(0.12).0);
    if fine {
        for u in [0.08, 0.2] {
            ground_rect(out, p, 0.03, [u, u + 0.08], [0.06, 0.09], swatch::WHITE);
        }
        for u in [0.7, 0.82] {
            ground_rect(out, p, 0.03, [u, u + 0.08], [0.34, 0.37], swatch::WHITE);
        }
    }
    // The hall over the back: pale walls, a glazed strip under the vault's front eave, and a
    // green barrel vault over the whole of it.
    let shell = [[0.04, 0.96], [0.38, 0.98], [0.0, 0.5]];
    let mut front = vec![window([0.05, 0.5, 0.95, 0.85])];
    if fine {
        for s in [0.27, 0.49, 0.71] {
            front.push(Patch::new([s, 0.5, s + 0.02, 0.85], swatch::WHITE));
        }
        front.push(Patch::new([0.44, 0.0, 0.56, 0.45], swatch::GLASS));
    }
    painted(out, p, shell, Face::Front, swatch::WHITE, &front);
    painted(
        out,
        p,
        shell,
        Face::Back,
        swatch::WHITE.darker(0.14),
        &[window([0.1, 0.4, 0.9, 0.7])],
    );
    for side in [Face::Low, Face::High] {
        let patches = if fine {
            vec![
                window([0.15, 0.5, 0.4, 0.85]),
                window([0.6, 0.5, 0.85, 0.85]),
            ]
        } else {
            vec![window([0.2, 0.5, 0.8, 0.85])]
        };
        painted(out, p, shell, side, swatch::WHITE.darker(0.06), &patches);
    }
    barrel_vault(
        out,
        p,
        [0.02, 0.98],
        [0.36, 1.0],
        [0.5, 0.8],
        swatch::GREEN,
        swatch::WHITE,
        if fine { 6 } else { 4 },
    );
    // The entrance porch projecting from the hall's front onto the lot: glazed walls under a
    // shed roof falling to the front, with a step at its door.
    let porch = [[0.38, 0.62], [0.18, 0.38], [0.0, 0.42]];
    let mut porch_front = vec![window([0.1, 0.15, 0.9, 0.8])];
    if fine {
        porch_front.push(Patch::new([0.48, 0.15, 0.52, 0.8], swatch::WHITE));
        porch_front.push(Patch::new([0.42, 0.0, 0.58, 0.55], swatch::GLASS));
    }
    painted(out, p, porch, Face::Front, swatch::WHITE, &porch_front);
    for side in [Face::Low, Face::High] {
        painted(
            out,
            p,
            porch,
            side,
            swatch::WHITE.darker(0.06),
            &[window([0.2, 0.2, 0.8, 0.75])],
        );
    }
    shed_roof(
        out,
        p,
        [porch[0], porch[1], [0.42, 0.54]],
        p.front,
        swatch::GREEN.darker(0.15),
        swatch::WHITE,
    );
    solid_block(
        out,
        p,
        [0.4, 0.6],
        [0.1, 0.18],
        [0.0, 0.06],
        swatch::GREY.darker(0.2),
    );
    // The cart bay beside the porch: a low chrome curb on three sides, carts inside when fine.
    for (u, v) in [
        ([0.68, 0.9], [0.29, 0.32]),
        ([0.68, 0.71], [0.1, 0.32]),
        ([0.87, 0.9], [0.1, 0.32]),
    ] {
        solid_block(out, p, u, v, [0.03, 0.17], swatch::CHROME);
    }
    if fine {
        for u in [0.73, 0.81] {
            solid_block(
                out,
                p,
                [u, u + 0.06],
                [0.16, 0.25],
                [0.06, 0.24],
                swatch::GREY.darker(0.3),
            );
            solid_block(
                out,
                p,
                [u + 0.01, u + 0.05],
                [0.13, 0.16],
                [0.24, 0.3],
                swatch::GREY.darker(0.4),
            );
        }
    }
    // The round sign on its pole at the lot's front-south corner: green rim, white face, and
    // our cart in the middle when fine.
    solid_block(
        out,
        p,
        [0.07, 0.11],
        [0.05, 0.09],
        [0.03, 0.62],
        swatch::GREY.darker(0.2),
    );
    let sides = if fine { 12 } else { 8 };
    disc(out, p, 0.09, 0.81, 0.19, 0.045, swatch::GREEN, sides);
    let face = disc_ring(p, 0.09, 0.81, 0.145, sides);
    front_decal(out, p, 0.045, &face, swatch::WHITE);
    if fine {
        sign_symbol(
            out,
            p,
            Symbol::Cart,
            swatch::GREEN,
            0.09,
            0.81,
            0.19,
            0.045,
            false,
        );
    } else {
        let spot = disc_ring(p, 0.09, 0.81, 0.055, 8);
        front_decal(out, p, 0.045, &spot, swatch::GREEN);
    }
}

fn twin_block_hall(out: &mut Model, p: &Placed, fine: bool) {
    let pale = swatch::GREEN.lighter(0.4);
    // Mauve-brown, muted: the brighter brick shade read as plain red in the renders.
    let mauve = swatch::BRICK.darker(0.35);
    // Paving over the whole lot. Coarse, a level quad is paving enough and saves the
    // triangles the far row cannot pay.
    if fine {
        solid_block(
            out,
            p,
            [0.0, 1.0],
            [0.0, 1.0],
            [0.0, 0.025],
            swatch::GREY.darker(0.18),
        );
    } else {
        level(
            out,
            p,
            [0.0, 1.0],
            [0.0, 1.0],
            0.025,
            swatch::GREY.darker(0.18),
        );
    }
    out.ground(GroundKind::Tarmac, |c| c == swatch::GREY.darker(0.18).0);
    // One connected building. The main body is the pale-green two-level block across the
    // back, its upper level offset back and in from the lower one's front, with a small
    // penthouse on its roof reaching the box top.
    let lower = [[0.06, 0.64], [0.5, 0.96], [0.0, 0.44]];
    let mut lower_front = vec![
        window([0.45, 0.3, 0.62, 0.7]),
        Patch::new([0.71, 0.0, 0.81, 0.68], swatch::GLASS),
    ];
    if fine {
        lower_front.push(Patch::new([0.755, 0.0, 0.765, 0.68], swatch::WHITE));
        lower_front.push(Patch::new([0.53, 0.3, 0.545, 0.7], pale.darker(0.3)));
    }
    painted(out, p, lower, Face::Front, pale, &lower_front);
    for side in [Face::Low, Face::High] {
        painted(
            out,
            p,
            lower,
            side,
            pale.darker(0.08),
            &[window([0.3, 0.3, 0.7, 0.7])],
        );
    }
    let lower_back: &[Patch] = if fine {
        &[
            window([0.15, 0.3, 0.45, 0.7]),
            window([0.55, 0.3, 0.85, 0.7]),
        ]
    } else {
        &[]
    };
    painted(out, p, lower, Face::Back, pale.darker(0.14), lower_back);
    level(out, p, lower[0], lower[1], 0.44, pale.darker(0.1));
    let upper = [[0.14, 0.54], [0.64, 0.96], [0.44, 0.82]];
    let mut upper_front = vec![window([0.08, 0.25, 0.92, 0.75])];
    if fine {
        for s in [0.3, 0.5, 0.7] {
            upper_front.push(Patch::new([s, 0.25, s + 0.015, 0.75], pale.darker(0.3)));
        }
    }
    painted(out, p, upper, Face::Front, pale, &upper_front);
    let upper_side: &[Patch] = if fine {
        &[window([0.25, 0.3, 0.75, 0.7])]
    } else {
        &[]
    };
    for side in [Face::Low, Face::High] {
        painted(out, p, upper, side, pale.darker(0.07), upper_side);
    }
    let upper_back: &[Patch] = if fine {
        &[window([0.2, 0.3, 0.8, 0.7])]
    } else {
        &[]
    };
    painted(out, p, upper, Face::Back, pale.darker(0.14), upper_back);
    level(out, p, upper[0], upper[1], 0.82, swatch::GREY.darker(0.2));
    if fine {
        solid_block(out, p, upper[0], upper[1], [0.82, 0.86], pale.darker(0.22));
    }
    // The penthouse on the upper roof, part of the same body, reaching the box top.
    solid_block(
        out,
        p,
        [0.28, 0.42],
        [0.74, 0.9],
        [0.82, 1.0],
        pale.darker(0.12),
    );
    // The glazed entrance in the lower front, facing the court, under a blue canopy sloped
    // out over the path with a bright fascia along its outer edge.
    solid_block(
        out,
        p,
        [0.42, 0.6],
        [0.415, 0.505],
        [0.3, 0.345],
        swatch::DARK_BLUE,
    );
    quad(
        out,
        p,
        &[
            [0.42, 0.505, 0.44],
            [0.6, 0.505, 0.44],
            [0.6, 0.415, 0.345],
            [0.42, 0.415, 0.345],
        ],
        [0.51, 0.5, 0.44],
        [0.51, 0.415, 0.345],
        swatch::BLUE,
    );
    quad(
        out,
        p,
        &[
            [0.42, 0.415, 0.27],
            [0.6, 0.415, 0.27],
            [0.6, 0.415, 0.3],
            [0.42, 0.415, 0.3],
        ],
        [0.51, 0.415, 0.285],
        [0.51, 0.405, 0.285],
        swatch::BLUE,
    );
    // One continuous low wing joined to the main body's front-left: an arm running forward
    // from the main block, turning east along the front, wrapping the planted court between
    // them on its west and south sides. Pitched mauve-brown roofs over both arms.
    let wing_wall = pale.darker(0.18);
    let arm_fwd = [[0.06, 0.3], [0.14, 0.5]];
    wing_walls(out, p, arm_fwd[0], arm_fwd[1], 0.32, wing_wall, fine, false);
    gable(
        out,
        p,
        [arm_fwd[0], arm_fwd[1], [0.32, 0.46]],
        false,
        mauve,
        wing_wall,
    );
    let arm_front = [[0.06, 0.78], [0.08, 0.26]];
    wing_walls(
        out,
        p,
        // A hair inside the other arm's outer wall, which covers part of it.
        [arm_front[0][0] + 0.001, arm_front[0][1]],
        arm_front[1],
        0.32,
        wing_wall,
        fine,
        false,
    );
    gable(
        out,
        p,
        [arm_front[0], arm_front[1], [0.32, 0.46]],
        true,
        mauve,
        wing_wall,
    );
    // The planted court the wing wraps, crossed by the path from the entrance.
    level(out, p, [0.32, 0.62], [0.28, 0.48], 0.04, swatch::GRASS);
    out.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
    level(
        out,
        p,
        [0.44, 0.58],
        [0.26, 0.5],
        0.045,
        swatch::GREY.darker(0.1),
    );
    out.ground(GroundKind::Tarmac, |c| c == swatch::GREY.darker(0.1).0);
    if fine {
        for u in [[0.34, 0.39], [0.55, 0.6]] {
            solid_block(out, p, u, [0.3, 0.36], [0.04, 0.17], swatch::FOLIAGE_DARK);
        }
        let (a, b) = (p.at(0.35, 0.4, 0.04), p.at(0.41, 0.46, 0.28));
        let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        out.add(
            Solid::cone(1.0, 0.45, 1.0, 6).fit(lo, hi),
            swatch::FOLIAGE,
            Look::Flat,
        );
    }
}

fn kiosk_counter(out: &mut Model, p: &Placed, fine: bool) {
    // A paved pad under the counter and posts.
    solid_block(
        out,
        p,
        [0.065, 0.935],
        [0.029, 0.971],
        [0.0, 0.03],
        swatch::GREY.darker(0.15),
    );
    out.ground(GroundKind::Tarmac, |c| c == swatch::GREY.darker(0.15).0);
    // The low square counter ring: red and white blocks all round, a pale rim on top, and a
    // dark floor inside the ring.
    let mut block = |u: [f32; 2], v: [f32; 2], red: bool| {
        solid_block(
            out,
            p,
            u,
            v,
            [0.03, 0.36],
            if red { swatch::RED } else { swatch::WHITE },
        );
    };
    for k in 0..5u8 {
        let u0 = 0.283 + 0.0868 * f32::from(k);
        block([u0, u0 + 0.0868], [0.206, 0.324], k % 2 == 0);
        block([u0, u0 + 0.0868], [0.676, 0.794], k % 2 == 1);
    }
    for k in 0..3u8 {
        let v0 = 0.324 + 0.1173 * f32::from(k);
        block([0.283, 0.37], [v0, v0 + 0.1173], k % 2 == 1);
        block([0.63, 0.717], [v0, v0 + 0.1173], k % 2 == 0);
    }
    for (u, v) in [
        ([0.261, 0.739], [0.176, 0.353]),
        ([0.261, 0.739], [0.647, 0.824]),
        ([0.261, 0.391], [0.353, 0.647]),
        ([0.609, 0.739], [0.353, 0.647]),
    ] {
        solid_block(out, p, u, v, [0.36, 0.4], swatch::WHITE);
    }
    level(out, p, [0.37, 0.63], [0.324, 0.676], 0.05, swatch::GLASS);
    if fine {
        // Goods on the front rim, and a crate inside the ring.
        for (u, colour) in [
            (0.337, swatch::GOLD),
            (0.478, swatch::RED),
            (0.62, swatch::GREEN),
        ] {
            solid_block(out, p, [u, u + 0.065], [0.235, 0.324], [0.4, 0.48], colour);
        }
        solid_block(
            out,
            p,
            [0.435, 0.565],
            [0.412, 0.588],
            [0.05, 0.28],
            swatch::WOOD,
        );
    }
    // Two dark posts near the roof's ends, at the counter's middle depth.
    for u in [0.098, 0.87] {
        solid_block(
            out,
            p,
            [u, u + 0.043],
            [0.441, 0.559],
            [0.03, 0.7],
            swatch::DARK_WOOD,
        );
    }
    // The long red gable roof, its eaves overhanging the counter on every side.
    gable(
        out,
        p,
        [[0.0, 1.0], [0.0, 1.0], [0.7, 1.0]],
        true,
        swatch::RED,
        swatch::RED.darker(0.15),
    );
    if fine {
        solid_block(
            out,
            p,
            [0.174, 0.826],
            [0.463, 0.537],
            [0.95, 1.0],
            swatch::DARK_RED,
        );
        // A lamp hung under the front eave.
        solid_block(
            out,
            p,
            [0.467, 0.533],
            [0.029, 0.118],
            [0.61, 0.68],
            swatch::YELLOW,
        );
        solid_block(
            out,
            p,
            [0.457, 0.543],
            [0.015, 0.132],
            [0.68, 0.7],
            swatch::DARK_WOOD,
        );
    }
}

/// One upright olive brush roll at `[u, v]`, `half` wide in `u`, up to `top`.
fn brush_roll(out: &mut Model, p: &Placed, u: f32, v: f32, half: f32, top: f32, fine: bool) {
    let [w, _, l] = p.bounds.size();
    let half_v = half * w / l.max(1e-6);
    let facets = if fine { 8 } else { 6 };
    let mut roll = |uu: [f32; 2], vv: [f32; 2], t: [f32; 2], colour: Colour| {
        let (a, b) = (p.at(uu[0], vv[0], t[0]), p.at(uu[1], vv[1], t[1]));
        let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        out.add(
            Solid::cylinder(1.0, 1.0, facets).fit(lo, hi),
            colour,
            Look::Flat,
        );
    };
    roll(
        [u - half, u + half],
        [v - half_v, v + half_v],
        [0.045, top],
        swatch::OLIVE_DRAB,
    );
    if fine {
        roll(
            [u - half * 1.04, u + half * 1.04],
            [v - half_v * 1.04, v + half_v * 1.04],
            [top * 0.45, top * 0.55],
            swatch::OLIVE_DRAB.darker(0.25),
        );
    }
}

fn car_wash_tunnel(out: &mut Model, p: &Placed, fine: bool) {
    let maroon = swatch::DARK_RED.darker(0.3);
    // The olive lot under everything, with a dark wet strip through the tunnel.
    solid_block(
        out,
        p,
        [0.0, 1.0],
        [0.0, 1.0],
        [0.0, 0.025],
        swatch::OLIVE_DRAB.darker(0.1),
    );
    solid_block(
        out,
        p,
        [0.02, 0.48],
        [0.0, 1.0],
        [0.025, 0.045],
        swatch::ASPHALT,
    );
    out.ground(GroundKind::Tarmac, |c| {
        c == swatch::OLIVE_DRAB.darker(0.1).0 || c == swatch::ASPHALT.0
    });
    if fine {
        // Bay lines on the lot.
        for u in [0.58, 0.73, 0.88] {
            ground_rect(out, p, 0.025, [u, u + 0.015], [0.15, 0.85], swatch::WHITE);
        }
        ground_rect(out, p, 0.025, [0.55, 0.92], [0.5, 0.515], swatch::WHITE);
    }
    // The tunnel's maroon side walls: solid blocks, ends left open, a white stripe outside each.
    for u in [[0.02, 0.075], [0.425, 0.48]] {
        solid_block(out, p, u, [0.03, 0.97], [0.045, 0.55], maroon);
    }
    for (u, face) in [([0.02, 0.075], Face::Low), ([0.425, 0.48], Face::High)] {
        if let Some(wall) = wall_face(p, u, [0.03, 0.97], [0.045, 0.55], face) {
            face_rect(out, &wall, [0.096, 0.624, 0.904, 0.782], swatch::WHITE);
        }
    }
    // The grey gable roof over the tunnel: two slopes and their undersides, no end walls, so
    // the tunnel stays open at both ends under a ridge cap.
    let centre = [0.25, 0.5, 0.45];
    for (eave_u, sign) in [(0.01f32, -1.0f32), (0.49f32, 1.0f32)] {
        let pts = [
            [eave_u, 0.0, 0.55],
            [eave_u, 1.0, 0.55],
            [0.25, 1.0, 0.78],
            [0.25, 0.0, 0.78],
        ];
        let mid_u = f32::midpoint(eave_u, 0.25);
        quad(out, p, &pts, centre, [mid_u, 0.5, 0.665], swatch::GREY);
        quad(
            out,
            p,
            &pts,
            [mid_u, 0.5, 0.77],
            [mid_u + sign * 0.05, 0.5, 0.45],
            swatch::GREY.darker(0.3),
        );
        solid_block(
            out,
            p,
            if sign < 0.0 {
                [0.005, 0.03]
            } else {
                [0.47, 0.495]
            },
            [0.0, 1.0],
            [0.53, 0.57],
            swatch::GREY.darker(0.15),
        );
    }
    solid_block(
        out,
        p,
        [0.23, 0.27],
        [0.0, 1.0],
        [0.76, 0.8],
        swatch::GREY.darker(0.2),
    );
    // Inside each opening: a gantry bar across the tunnel and olive brush rolls hanging to the
    // floor either side of its middle.
    for v in [0.08f32, 0.92] {
        solid_block(
            out,
            p,
            [0.075, 0.425],
            [v - 0.025, v + 0.025],
            [0.58, 0.64],
            swatch::CHROME,
        );
        for u in [0.17, 0.33] {
            brush_roll(out, p, u, v, 0.045, 0.58, fine);
        }
    }
    // The grey pylon at the lot's outer front corner, with the white board, its red triangle
    // of bars and a water drop inside it.
    solid_block(
        out,
        p,
        [0.88, 0.94],
        [0.045, 0.085],
        [0.0, 0.62],
        swatch::GREY.darker(0.2),
    );
    solid_block(
        out,
        p,
        [0.845, 0.975],
        [0.025, 0.1],
        [0.0, 0.05],
        swatch::GREY.darker(0.35),
    );
    let board = [[0.79, 0.99], [0.035, 0.075], [0.62, 1.0]];
    solid_block(out, p, board[0], board[1], board[2], swatch::WHITE);
    for (face, v, back) in [(Face::Front, 0.035, false), (Face::Back, 0.075, true)] {
        if let Some(face_frame) = wall_face(p, board[0], board[1], board[2], face) {
            let patches = symbols(
                Symbol::Drop,
                1,
                swatch::DARK_BLUE,
                [0.2, 0.1, 0.8, 0.9],
                face_frame.size(),
            );
            for patch in patches {
                let [s0, t0, s1, t1] = patch.rect;
                let cell = [
                    [
                        board[0][0] + (board[0][1] - board[0][0]) * s0,
                        board[2][0] + (board[2][1] - board[2][0]) * t0,
                    ],
                    [
                        board[0][0] + (board[0][1] - board[0][0]) * s1,
                        board[2][0] + (board[2][1] - board[2][0]) * t0,
                    ],
                    [
                        board[0][0] + (board[0][1] - board[0][0]) * s1,
                        board[2][0] + (board[2][1] - board[2][0]) * t1,
                    ],
                    [
                        board[0][0] + (board[0][1] - board[0][0]) * s0,
                        board[2][0] + (board[2][1] - board[2][0]) * t1,
                    ],
                ];
                let ink = patch.ink.unwrap_or(swatch::DARK_BLUE);
                upright_decal(out, p, v, back, &cell, ink);
            }
        }
        let bars: [[[f32; 2]; 4]; 3] = [
            [
                [0.822, 0.662],
                [0.958, 0.662],
                [0.958, 0.692],
                [0.822, 0.692],
            ],
            [
                [0.822, 0.662],
                [0.888, 0.948],
                [0.913, 0.922],
                [0.85, 0.662],
            ],
            [
                [0.958, 0.662],
                [0.892, 0.948],
                [0.867, 0.922],
                [0.93, 0.662],
            ],
        ];
        for bar in &bars {
            upright_decal(out, p, v, back, bar, swatch::RED);
        }
    }
}

/// A flat round disc (machine door or sign face) of radius `rt` (a share of the height) at `[cu, tc]` on the front face
/// plane `v`: `sides` chords round it, round in metres whatever the box.
#[expect(
    clippy::too_many_arguments,
    reason = "the disc's centre, radius, depth, colour and chords are independent"
)]
fn disc(out: &mut Model, p: &Placed, cu: f32, tc: f32, rt: f32, v: f32, colour: Colour, sides: u8) {
    let ring: Vec<[f32; 3]> = disc_ring(p, cu, tc, rt, sides)
        .into_iter()
        .map(|[u, t]| p.at(u, v, t))
        .collect();
    let toward = p.toward([0.5, 1.0, 0.5], [0.5, 0.0, 0.5]);
    out.add(facing(&ring, toward), colour, Look::Flat);
}

/// The corners, in `(u, t)`, of a round front-facing disc.
fn disc_ring(p: &Placed, cu: f32, tc: f32, rt: f32, sides: u8) -> Vec<[f32; 2]> {
    let [w, h, l] = p.bounds.size();
    let span_u = match p.front {
        crate::space::Side::S | crate::space::Side::N => w,
        crate::space::Side::E | crate::space::Side::W => l,
    };
    let ru = rt * h / span_u.max(1e-6);
    (0..sides)
        .map(|k| {
            let a = 2.0 * core::f32::consts::PI * f32::from(k) / f32::from(sides);
            [cu + ru * a.cos(), tc + rt * a.sin()]
        })
        .collect()
}

fn laundromat_box(out: &mut Model, p: &Placed, fine: bool) {
    let dark = swatch::NAVY_GREY;
    // The dark box: two wide pale windows and a glazed door at the front, windows round it.
    let shell = [[0.01, 0.99], [0.053, 1.0], [0.0, 0.64]];
    let mut front = vec![
        window([0.07, 0.22, 0.36, 0.78]),
        window([0.64, 0.22, 0.93, 0.78]),
        Patch::new([0.44, 0.0, 0.56, 0.72], swatch::GLASS),
    ];
    if fine {
        front.push(Patch::new([0.495, 0.0, 0.505, 0.72], swatch::WHITE));
        for s0 in [0.07, 0.64] {
            front.push(Patch::new([s0, 0.48, s0 + 0.29, 0.515], swatch::WHITE));
        }
    }
    painted(out, p, shell, Face::Front, dark, &front);
    for side in [Face::Low, Face::High] {
        painted(
            out,
            p,
            shell,
            side,
            dark.darker(0.07),
            &[window([0.25, 0.3, 0.75, 0.75])],
        );
    }
    let mut back = vec![window([0.15, 0.3, 0.5, 0.75])];
    if fine {
        back.push(Patch::new([0.68, 0.0, 0.82, 0.65], swatch::GLASS));
    }
    painted(out, p, shell, Face::Back, dark.darker(0.14), &back);
    // The flat roof behind a rim, with a vent box when fine.
    level(out, p, shell[0], shell[1], 0.64, swatch::GREY.darker(0.25));
    solid_block(
        out,
        p,
        shell[0],
        [0.968, 1.0],
        [0.64, 0.71],
        dark.darker(0.15),
    );
    for u in [[0.01, 0.042], [0.958, 0.99]] {
        solid_block(out, p, u, shell[1], [0.64, 0.71], dark.darker(0.15));
    }
    if fine {
        solid_block(
            out,
            p,
            [0.688, 0.854],
            [0.553, 0.734],
            [0.64, 0.76],
            swatch::CHROME,
        );
        solid_block(
            out,
            p,
            [0.667, 0.875],
            [0.532, 0.755],
            [0.76, 0.79],
            swatch::GREY.darker(0.3),
        );
    }
    // The olive parapet board across the whole front, carrying three round machine doors:
    // pale rims, dark glass inside, a hub when fine.
    solid_block(
        out,
        p,
        [0.0, 1.0],
        [0.005, 0.064],
        [0.64, 1.0],
        swatch::OLIVE_DRAB,
    );
    let sides = if fine { 12 } else { 8 };
    for cu in [0.208, 0.5, 0.792] {
        // The door's rim is a disc standing off the board, a touch wider than round (#3587);
        // its glass and hub are painted on it.
        let widen = |ring: Vec<[f32; 2]>| -> Vec<[f32; 2]> {
            ring.into_iter()
                .map(|[u, t]| [cu + (u - cu) / 0.96, t])
                .collect()
        };
        let rim: Vec<[f32; 3]> = widen(disc_ring(p, cu, 0.82, 0.125, sides))
            .into_iter()
            .map(|[u, t]| p.at(u, 0.0, t))
            .collect();
        let toward = p.toward([0.5, 1.0, 0.5], [0.5, 0.0, 0.5]);
        out.add(facing(&rim, toward), swatch::CHROME, Look::Flat);
        if fine {
            let glass = widen(disc_ring(p, cu, 0.82, 0.085, sides));
            front_decal(out, p, 0.0, &glass, swatch::GLASS);
            let hub = widen(disc_ring(p, cu, 0.82, 0.035, 8));
            front_decal(out, p, 0.0, &hub, swatch::GREY.darker(0.3));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::{Recipe as _, Site, budget};
    use crate::testing::{CheckOpts, RecipeCase, check_recipe, check_rows, toml_row};
    use stunt_core::world::OpenModelMesh;

    use super::super::{Building, KindParams};

    const ROADHOUSE: &str = r#"{ kind = "roadhouse", front = "n" }"#;
    const SALOON: &str = r#"{ kind = "saloon", front = "n" }"#;

    /// A sample row: id, params, box size and `(tris, near)`.
    type Row = (&'static str, &'static str, [f32; 3], (u32, u32));

    const ARROW_STORE: &str = r#"{ kind = "arrow_store", front = "n" }"#;
    const FAST_FOOD: &str = r#"{ kind = "fast_food", front = "s" }"#;
    const SUPERMARKET: &str = r#"{ kind = "supermarket", front = "w" }"#;
    const TWIN_BLOCK: &str = r#"{ kind = "twin_block", front = "s" }"#;

    const KIOSK: &str = r#"{ kind = "kiosk" }"#;
    const CAR_WASH: &str = r#"{ kind = "car_wash", front = "n" }"#;
    const LAUNDROMAT: &str = r#"{ kind = "laundromat", front = "s" }"#;

    const ROWS: [Row; 15] = [
        (
            "0x06E5",
            r#"{ kind = "big_box", front = "n" }"#,
            [12.0, 3.0, 8.0],
            (50, 1),
        ),
        ("0x4010", ROADHOUSE, [3.6, 4.13, 6.63], (173, 0)),
        ("0x4072", SALOON, [2.44, 1.83, 1.83], (91, 0)),
        ("0x06BB", ARROW_STORE, [12.0, 4.0, 8.0], (52, 1)),
        ("0x06E3", FAST_FOOD, [8.0, 4.0, 8.0], (28, 1)),
        ("0x06ED", SUPERMARKET, [8.0, 3.0, 8.0], (59, 1)),
        ("0x06EB", TWIN_BLOCK, [12.0, 3.0, 12.0], (43, 2)),
        ("0x075B", KIOSK, [3.42, 1.09, 1.56], (186, 1)),
        ("0x4014", CAR_WASH, [4.0, 2.37, 4.66], (157, 0)),
        ("0x4097", LAUNDROMAT, [4.0, 1.4, 2.0], (20, 0)),
        // The far rows of the shops above, at their own shapes.csv budgets: each far shape is
        // poorer than its near twin, so these draw the coarse form.
        ("0x06BC", ARROW_STORE, [12.0, 4.0, 8.0], (28, 0)),
        ("0x06E4", FAST_FOOD, [8.0, 4.0, 8.0], (12, 0)),
        (
            "0x06E6",
            r#"{ kind = "big_box", front = "n" }"#,
            [12.0, 3.0, 8.0],
            (21, 0),
        ),
        ("0x06EC", TWIN_BLOCK, [12.0, 3.0, 12.0], (23, 0)),
        ("0x06EE", SUPERMARKET, [8.0, 3.0, 8.0], (16, 0)),
    ];

    #[test]
    fn shop_rows_fill_their_box_within_budget_and_repeat() {
        // These suit only their own rows' boxes, not made-up ones.
        let true_size = ["0x06E3", "0x06E4", "0x06ED", "0x06EE", "0x4014"];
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

    /// The row `id`'s triangles as shares of its box: each one's lowest and highest corner
    /// and its first corner's colour.
    fn tris(id: &str) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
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
    fn the_saloon_gable_rises_above_the_balcony_over_the_tall_bay_only() {
        let mesh = tris("0x4072");
        let top = mesh.iter().map(|t| t.1[1]).fold(0.0, f32::max);
        assert!(top > 0.99, "the gable reaches the box top: {top}");
        // Only the tall bay (the right-hand mass) rises above the balcony rail.
        assert!(
            mesh.iter().filter(|t| t.1[1] > 0.75).all(|t| t.0[0] > 0.33),
            "the low wing stays below the balcony: {:?}",
            mesh.iter()
                .filter(|t| t.1[1] > 0.75 && t.0[0] <= 0.33)
                .count()
        );
        // The hat sign stands near the gable's front, well above the rail.
        assert!(
            mesh.iter()
                .any(|t| t.1[1] > 0.9 && t.0[2] > 0.75 && t.0[0] > 0.4),
            "no sign reaches up the gable front"
        );
    }

    #[test]
    fn the_saloon_doors_are_batwings_ajar_in_a_tall_opening() {
        // tris() gives shares of the box: `x` along the front, `y` up, `z` toward the front.
        let mesh = tris("0x4072");
        let doors: Vec<_> = mesh
            .iter()
            .filter(|t| {
                t.0[0] > 0.555
                    && t.1[0] < 0.78
                    && t.0[1] > 0.08
                    && t.1[1] < 0.45
                    && t.0[2] > 0.6
                    && t.1[2] < 0.72
            })
            .collect();
        assert!(!doors.is_empty(), "no doors in the doorway band");
        let (bot, top) = (
            doors.iter().map(|t| t.0[1]).fold(f32::MAX, f32::min),
            doors.iter().map(|t| t.1[1]).fold(0.0, f32::max),
        );
        // Open gaps below the knees and above the shoulders of the opening.
        assert!(bot > 0.1 && top < 0.46, "doors span {bot}..{top}");
        // The leaves swing ajar: they stand well proud of the wall plane behind most of them.
        let (z0, z1) = (
            doors.iter().map(|t| t.0[2]).fold(f32::MAX, f32::min),
            doors.iter().map(|t| t.1[2]).fold(0.0, f32::max),
        );
        assert!(z1 - z0 > 0.04, "doors lie flat: z {z0}..{z1}");
        // Tops dip toward the middle: a leaf near either jamb reaches higher than one centred.
        let hinge_top = doors
            .iter()
            .filter(|t| t.1[0] < 0.62 || t.0[0] > 0.72)
            .map(|t| t.1[1])
            .fold(0.0, f32::max);
        let mid_top = doors
            .iter()
            .filter(|t| t.0[0] > 0.64 && t.1[0] < 0.71)
            .map(|t| t.1[1])
            .fold(0.0, f32::max);
        assert!(
            hinge_top > mid_top + 0.03,
            "tops do not dip: jamb {hinge_top}, middle {mid_top}"
        );
    }

    #[test]
    fn the_saloon_porch_is_open_before_the_set_back_walls() {
        // tris() gives shares of the box: `x` along the front (`u`), `y` up (`t`), `z` toward
        // the front, so `v` back from the front is `1 - z`. The ground-floor walls of both
        // wings stand at `v` 0.36; the porch before them must hold nothing but the thin front
        // posts and pieces against the back wall (the batwing doors, bench and lantern).
        let mesh = tris("0x4072");
        // A piece of the back wall itself on each wing, at `v` 0.36 (`z` 0.64).
        for wing in [(0.05, 0.3), (0.4, 0.9)] {
            assert!(
                mesh.iter().any(|t| {
                    t.0[0] > wing.0
                        && t.1[0] < wing.1
                        && t.0[1] < 0.4
                        && t.0[2] < 0.66
                        && t.1[2] > 0.62
                }),
                "no ground-floor front wall at v 0.36 in u {}..{}",
                wing.0,
                wing.1
            );
        }
        // The open porch: `u` 0.3..0.97, above the boardwalk and below the porch roof
        // (`t` 0.06..0.46), `v` 0.02..0.34 (`z` 0.66..0.98). A triangle reaching the back-wall
        // strip (`v` at least 0.29, `z` at most 0.71 throughout) is against the wall; the
        // posts at the very front (`v` at most 0.02) stand outside the box.
        let offenders: Vec<_> = mesh
            .iter()
            .filter(|t| {
                t.1[0] > 0.3
                    && t.0[0] < 0.97
                    && t.1[1] > 0.06
                    && t.0[1] < 0.46
                    && t.1[2] > 0.66
                    && t.0[2] < 0.98
                    && t.1[2] > 0.71
            })
            .collect();
        assert!(
            offenders.is_empty(),
            "solid in the open porch: {:?}",
            offenders.iter().map(|t| (t.0, t.1)).collect::<Vec<_>>()
        );
    }

    #[test]
    fn the_roadhouse_horns_spread_wider_than_its_door() {
        // The horns alone are white and stand proud of the front; the parapet coping is not.
        let horns: Vec<_> = tris("0x4010")
            .into_iter()
            .filter(|t| t.2 == swatch::WHITE.0 && t.0[2] > 0.9 && t.0[1] > 0.6)
            .collect();
        let lo = horns.iter().map(|t| t.0[0]).fold(1.0, f32::min);
        let hi = horns.iter().map(|t| t.1[0]).fold(0.0, f32::max);
        assert!(hi - lo > 0.5, "horns span {lo}..{hi}");
    }

    #[test]
    fn the_fast_food_has_a_gabled_hall_a_flat_kitchen_and_a_corner_pylon() {
        // Front `s`: x is along the front, z back from it, y up, in shares of the box.
        let mesh = tris("0x06E3");
        // The round sign on its pylon reaches the box top at the front-left corner.
        let pylon = mesh
            .iter()
            .any(|t| t.1[1] > 0.99 && t.0[0] < 0.2 && t.0[2] < 0.2);
        assert!(
            pylon,
            "no pylon sign reaching the top at the front-left corner"
        );
        // The dining hall's red gable rises over its eaves on the left part.
        let gable = mesh.iter().any(|t| {
            t.2 == swatch::RED.0
                && t.0[1] >= 0.44
                && t.1[1] > 0.6
                && t.1[1] <= 0.75
                && t.0[0] < 0.58
        });
        assert!(gable, "no gabled dining hall");
        // The kitchen's flat roof sits lower, on the right part.
        let flat = mesh.iter().any(|t| {
            t.2 == swatch::GREY.darker(0.25).0 && (t.1[1] - 0.52).abs() < 0.03 && t.0[0] > 0.58
        });
        assert!(flat, "no flat kitchen roof");
        // Umbrella canopies stand on the forecourt before the hall.
        let umbrella = mesh.iter().any(|t| {
            t.2 == swatch::RED.0
                && t.0[1] < 0.45
                && t.1[1] <= 0.52
                && t.0[2] < 0.28
                && t.0[0] > 0.1
                && t.1[0] < 0.55
        });
        assert!(umbrella, "no umbrella tables before the hall");
    }

    #[test]
    fn the_supermarket_vaults_behind_a_projecting_porch() {
        // Front `w` faces -x: x shares are back from the front, z shares along it.
        let mesh = tris("0x06ED");
        // The green barrel vault rises over the back hall.
        let vault = mesh
            .iter()
            .any(|t| t.2 == swatch::GREEN.0 && t.1[1] > 0.62 && t.0[0] > 0.3);
        assert!(vault, "no barrel vault over the hall");
        // The entrance porch projects from the hall onto the lot, mid-front.
        let porch = mesh
            .iter()
            .any(|t| t.1[0] < 0.39 && t.1[1] > 0.48 && t.0[2] > 0.35 && t.1[2] < 0.65);
        assert!(porch, "no porch projecting onto the lot");
        // The round sign reaches the top at the lot's front-south corner.
        let sign = mesh
            .iter()
            .any(|t| t.1[1] > 0.95 && t.1[2] < 0.3 && t.1[0] < 0.2);
        assert!(sign, "no round sign at the front-south corner");
        // The lot itself stays low paving away from porch, bay and sign.
        let paved = mesh.iter().any(|t| {
            t.1[1] <= 0.04 && t.0[0] < 0.2 && t.1[0] > 0.05 && t.0[2] > 0.65 && t.1[2] < 0.85
        });
        assert!(paved, "no low paving on the lot");
    }

    #[test]
    fn the_arrow_store_tower_rises_over_an_enclosed_court() {
        // Front `n` faces +z: x is along the front, z toward it, y up.
        let mesh = tris("0x06BB");
        // The tower reaches the box top at the front high-x corner.
        let tower = mesh
            .iter()
            .any(|t| t.1[1] > 0.99 && t.0[0] > 0.65 && t.1[2] > 0.6);
        assert!(tower, "no tower reaching the top at the front corner");
        // Olive roofs cover the hall and wing at mid height.
        let roofs = mesh
            .iter()
            .any(|t| t.2 == swatch::OLIVE_DRAB.0 && t.1[1] > 0.5 && t.1[1] < 0.65);
        assert!(roofs, "no olive roofs at mid height");
        // The red chevron board stands at the court's front opening.
        let board = mesh.iter().any(|t| {
            t.2 == swatch::RED.0 && t.1[1] > 0.8 && t.0[0] > 0.35 && t.1[0] < 0.75 && t.0[2] > 0.9
        });
        assert!(board, "no chevron board at the court's opening");
    }

    #[test]
    fn the_twin_block_is_one_building_wrapping_a_court() {
        // Front `s`: x is along the front, z back from it, y up, in shares of the box.
        let mesh = tris("0x06EB");
        // One stepped main body across the back: its penthouse reaches the box top, and the
        // pale upper storey stands across the back-left.
        let top = mesh
            .iter()
            .any(|t| t.1[1] > 0.99 && t.0[0] > 0.2 && t.1[0] < 0.55 && t.0[2] > 0.65);
        assert!(top, "no penthouse reaching the top over the back block");
        let pale = swatch::GREEN.lighter(0.4).0;
        let upper = mesh
            .iter()
            .any(|t| t.2 == pale && t.1[1] > 0.75 && t.0[2] > 0.6 && t.0[0] < 0.6);
        assert!(upper, "no pale upper storey across the back");
        // One continuous mauve-brown pitched wing: its roofs run along the forward arm on
        // the west and along the front arm reaching east, joined at the corner between.
        let mauve = swatch::BRICK.darker(0.35).0;
        let fwd = mesh
            .iter()
            .any(|t| t.2 == mauve && t.1[1] > 0.4 && t.1[1] <= 0.5 && t.0[0] < 0.3 && t.1[2] > 0.4);
        assert!(fwd, "no mauve roof over the forward wing arm");
        let front = mesh.iter().any(|t| {
            t.2 == mauve && t.1[1] > 0.4 && t.1[1] <= 0.5 && t.1[0] > 0.55 && t.0[2] < 0.3
        });
        assert!(front, "no mauve roof over the front wing arm");
        // The blue entrance canopy sits on the main front, over the court.
        let canopy = mesh.iter().any(|t| {
            t.2 == swatch::BLUE.0
                && t.0[0] > 0.35
                && t.1[0] < 0.65
                && t.0[1] > 0.2
                && t.1[1] < 0.5
                && t.0[2] > 0.35
                && t.1[2] < 0.55
        });
        assert!(canopy, "no blue canopy over the entrance");
        // Grass planting lies in the court the wing wraps.
        let grass = mesh
            .iter()
            .any(|t| t.2 == swatch::GRASS.0 && t.1[1] <= 0.06 && t.0[0] > 0.25 && t.1[0] < 0.7);
        assert!(grass, "no planted court");
    }

    #[test]
    fn far_shop_rows_do_not_fall_back_to_a_single_box() {
        // A building too poor for its coarse form falls back to one box of ten triangles in
        // the wall colour; none of the far shops may come to that.
        for id in ["0x06BC", "0x06E4", "0x06E6", "0x06EC", "0x06EE"] {
            let mesh = tris(id);
            assert!(
                mesh.len() > 10,
                "{id}: fell back to a box ({} tris)",
                mesh.len()
            );
            let mut colours: Vec<[u8; 3]> = mesh.iter().map(|t| t.2).collect();
            colours.sort_unstable();
            colours.dedup();
            assert!(
                colours.len() > 1,
                "{id}: a single colour, like a fallback box"
            );
        }
    }

    #[test]
    fn the_car_wash_is_open_at_both_ends() {
        // Front `n`: x is along the front, z toward it. A ray along z through the tunnel's
        // middle (x share 0.25, a quarter up) must hit nothing: no end walls, no roof at that
        // height, and the brush rolls stand either side of it.
        let mesh = tris("0x4014");
        let hit = mesh
            .iter()
            .find(|t| t.0[0] <= 0.25 && t.1[0] >= 0.25 && t.0[1] <= 0.25 && t.1[1] >= 0.25);
        assert!(hit.is_none(), "the tunnel middle is blocked: {hit:?}");
        // The tunnel walls and brush rolls are there to be seen through the openings.
        let wall = mesh
            .iter()
            .any(|t| t.1[0] < 0.1 && t.1[1] > 0.4 && t.1[1] < 0.6);
        assert!(wall, "no tunnel side wall");
        let rolls = mesh
            .iter()
            .filter(|t| t.0[0] > 0.1 && t.1[0] < 0.4 && t.1[1] > 0.4 && t.1[1] < 0.65)
            .count();
        assert!(rolls > 0, "no brush rolls inside the openings");
    }
}
