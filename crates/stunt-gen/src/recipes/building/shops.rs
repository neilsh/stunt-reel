//! Authored shop designs (#2941): a big-box store, an Old West saloon and a roadhouse.
//!
//! Each piece is a [`Trim`] drawn over the whole box, in shares of it: `u` along the front, `v`
//! back from it and `t` up. The coarse form (`fine` false) is the same layout with fewer small
//! pieces.

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::{Patch, paint};
use crate::parts::symbol::{Symbol, symbols};
use crate::solid::{Solid, facing, strip};

use super::lots::{Face, gable, level, painted, shed_roof, solid_block, wall_face, window};
use super::trim::{Placed, Trim};
use super::{BuildingParams, Frame, Mass};

/// One authored shop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A low hall with a red entrance portal and a taller block set back on it.
    BigBox,
    /// A tall gabled bay with a porch, balcony and hat sign, beside a lower wing.
    Saloon,
    /// A gabled hall with a porch and a longhorn head mounted on its gable.
    Roadhouse,
}

/// A big-box store: a glazed front with a red entrance portal, a taller block behind.
pub(super) fn big_box(f: Frame) -> BuildingParams {
    whole(f, Piece::BigBox, swatch::WALL, swatch::DARK_WOOD)
}

/// A saloon: a tall gabled bay with a porch and balcony, and a lower wing projecting beside it.
pub(super) fn saloon(f: Frame) -> BuildingParams {
    whole(f, Piece::Saloon, swatch::WOOD, swatch::DARK_WOOD)
}

/// A roadhouse: a brown gabled hall with a longhorn head on its gable.
pub(super) fn roadhouse(f: Frame) -> BuildingParams {
    whole(f, Piece::Roadhouse, swatch::WOOD, swatch::DARK_WOOD)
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
    let hall = [[0.0, 1.0], [0.0, 0.55], [0.0, 0.55]];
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
        [[0.0, 1.0], [0.0, 0.55], [0.55, 0.72]],
        p.front,
        brown,
        wall,
    );

    // The taller block set back on the hall.
    let upper = [[0.38, 1.0], [0.55, 0.92], [0.0, 0.94]];
    painted(out, p, upper, Face::Front, wall, &[]);
    painted(out, p, upper, Face::Back, wall.darker(0.12), &[]);
    for side in [Face::Low, Face::High] {
        painted(out, p, upper, side, wall, &[]);
    }
    solid_block(out, p, upper[0], upper[1], [0.94, 1.0], brown);
    level(out, p, [0.0, 0.38], [0.55, 1.0], 0.015, swatch::ASPHALT);

    // A thin red stripe along the top, and an entrance portal standing proud of the front with
    // a cart on a square board.
    solid_block(out, p, [0.0, 1.0], [0.0, 0.03], [0.66, 0.74], swatch::RED);
    solid_block(out, p, [0.53, 0.77], [-0.04, 0.08], [0.6, 1.0], swatch::RED);
    for u in [0.53, 0.745] {
        solid_block(
            out,
            p,
            [u, u + 0.025],
            [-0.04, 0.0],
            [0.0, 0.6],
            swatch::RED,
        );
    }
    if let Some(face) = wall_face(p, [0.595, 0.705], [-0.048, 0.0], [0.66, 0.95], Face::Front) {
        let size = face.size();
        let cart = symbols(
            Symbol::Cart,
            1,
            swatch::DARK_RED,
            [0.0, 0.0, 1.0, 1.0],
            size,
        );
        out.push(paint(&face, swatch::WHITE, &cart));
    }
}

/// How far back the saloon's tall bay stands behind its porch posts.
const BAY_BACK: f32 = 0.20;
/// The tall bay's `[u, v, t]` box: its right-hand mass, walls to its eave.
const BAY: [[f32; 2]; 3] = [[0.34, 1.0], [BAY_BACK, 1.0], [0.0, 0.74]];
/// The lower wing's `[u, v, t]` box: it projects past the bay's front, and stops short of the back.
const WING: [[f32; 2]; 3] = [[0.0, 0.36], [0.12, 0.86], [0.0, 0.48]];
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
    let hinge_v = BAY_BACK - 0.004;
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
    // The boardwalk along the whole front, under the porch and before the wing.
    solid_block(out, p, [0.0, 1.0], [0.0, BAY_BACK], [0.0, 0.025], brown);

    // The tall bay: batwing doors centred between windows either side, a door and windows over
    // the balcony. Patch shares are of this bay's front (0.66 wide, 0.74 tall).
    let mut front = vec![
        Patch::new([0.32, 0.0, 0.682, 0.635], swatch::GLASS),
        window([0.106, 0.203, 0.242, 0.568]),
        window([0.75, 0.203, 0.924, 0.568]),
        Patch::new([0.152, 0.757, 0.288, 0.986], brown),
        window([0.424, 0.79, 0.561, 0.986]),
        window([0.727, 0.79, 0.924, 0.986]),
    ];
    if fine {
        // A glazed panel in the balcony door, and a mullion down each ground-floor window.
        front.push(Patch::new([0.19, 0.82, 0.23, 0.96], swatch::WHITE));
        for s in [0.174, 0.837] {
            front.push(Patch::new([s, 0.203, s + 0.01, 0.568], brown));
        }
    }
    painted(out, p, BAY, Face::Front, wall, &front);
    // The doorway's jambs and lintel framing the dark recess (u 0.55..0.79, t 0..0.47).
    for jamb in [
        [[0.542, 0.0], [0.56, 0.0], [0.56, 0.475], [0.542, 0.475]],
        [[0.782, 0.0], [0.8, 0.0], [0.8, 0.475], [0.782, 0.475]],
        [[0.542, 0.462], [0.8, 0.462], [0.8, 0.48], [0.542, 0.48]],
    ] {
        upright(out, p, &jamb, BAY_BACK - 0.008, false, brown);
    }
    batwings(out, p, fine);
    // The bay's outer end: windows up both storeys (one long one when coarse).
    let mut end = vec![];
    if fine {
        end.push(window([0.18, 0.35, 0.38, 0.65]));
        end.push(window([0.58, 0.35, 0.78, 0.65]));
        end.push(window([0.38, 0.68, 0.62, 0.9]));
    } else {
        end.push(window([0.2, 0.4, 0.8, 0.65]));
    }
    painted(out, p, BAY, Face::High, wall, &end);
    painted(
        out,
        p,
        BAY,
        Face::Low,
        wall,
        &[window([0.45, 0.84, 0.75, 0.97])],
    );
    // The back of the bay, with its own door and windows.
    let mut back = vec![
        Patch::new([0.42, 0.0, 0.58, 0.55], swatch::GLASS),
        window([0.12, 0.45, 0.3, 0.75]),
        window([0.7, 0.45, 0.88, 0.75]),
    ];
    if fine {
        back.push(window([0.44, 0.62, 0.56, 0.85]));
    }
    painted(out, p, BAY, Face::Back, wall.darker(0.18), &back);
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
        BAY[0],
        [0.0, BAY_BACK + 0.01],
        [DECK, DECK + 0.05],
        brown,
    );
    solid_block(out, p, BAY[0], [0.01, 0.05], [DECK - 0.06, DECK], trim);
    // Posts at the porch's corners only: a middle post would stand before the batwing doors.
    for u in [0.355, 0.955] {
        solid_block(
            out,
            p,
            [u, u + 0.035],
            [0.015, 0.055],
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

    // Before the wing: a hitching rail on posts, barrels by its corner, and a barrel behind.
    for u in [0.05, 0.17, 0.29] {
        solid_block(out, p, [u, u + 0.025], [0.02, 0.05], [0.025, 0.165], brown);
    }
    solid_block(out, p, [0.035, 0.325], [0.022, 0.052], [0.13, 0.165], brown);
    barrel(out, p, 0.345, 0.09, 0.033, 0.24, fine);
    if fine {
        barrel(out, p, 0.04, 0.09, 0.03, 0.19, fine);
        barrel(out, p, 0.10, 0.93, 0.035, 0.22, fine);
        // A bench on the porch against the wall past the doorway, and a lantern hung from its
        // beam clear of the doors.
        solid_block(out, p, [0.83, 0.96], [0.155, 0.19], [0.10, 0.145], brown);
        for u in [0.855, 0.93] {
            solid_block(out, p, [u, u + 0.025], [0.16, 0.185], [0.025, 0.10], brown);
        }
        solid_block(
            out,
            p,
            [0.885, 0.915],
            [0.03, 0.06],
            [0.40, 0.46],
            swatch::BLACK,
        );
        solid_block(
            out,
            p,
            [0.895, 0.905],
            [0.038, 0.052],
            [0.415, 0.445],
            swatch::YELLOW,
        );
        solid_block(
            out,
            p,
            [0.898, 0.904],
            [0.04, 0.05],
            [0.46, 0.50],
            swatch::BLACK,
        );
    }
}

/// How far back the roadhouse's front stands, behind its porch posts.
const SET_BACK: f32 = 0.08;

fn roadhouse_hall(out: &mut Model, p: &Placed, fine: bool) {
    let (wall, roof) = (p.wall, p.roof);
    let body = [[0.0, 1.0], [SET_BACK, 1.0], [0.0, 0.57]];
    let shade = wall.darker(0.28);
    let grey = swatch::GREY.darker(0.4);
    let mut front = vec![
        // The recess and its double door.
        Patch::new([0.25, 0.0, 0.75, 0.75], shade),
        Patch::new([0.38, 0.0, 0.62, 0.65], grey),
    ];
    if fine {
        front.push(Patch::new([0.495, 0.0, 0.505, 0.65], shade));
        front.push(window([0.06, 0.04, 0.19, 0.5]));
        front.push(window([0.81, 0.04, 0.94, 0.5]));
    }
    painted(out, p, body, Face::Front, wall, &front);
    let slots = [0.08, 0.4, 0.72].map(|u| window([u, 0.45, u + 0.2, 0.65]));
    for side in [Face::Low, Face::High] {
        painted(out, p, body, side, wall.darker(0.1), &slots);
    }
    let back = [Patch::new([0.25, 0.0, 0.75, 0.8], shade)];
    painted(out, p, body, Face::Back, wall.darker(0.16), &back);
    gable(
        out,
        p,
        [[0.0, 1.0], [SET_BACK, 1.0], [0.57, 0.71]],
        false,
        roof,
        wall,
    );
    // The flat cap along the ridge.
    solid_block(out, p, [0.4, 0.6], [SET_BACK, 1.0], [0.685, 0.725], wall);

    // A timber porch over the door, on two posts, with a star board standing on it.
    solid_block(out, p, [0.14, 0.86], [0.0, SET_BACK], [0.4, 0.43], roof);
    for u in [0.15, 0.82] {
        solid_block(out, p, [u, u + 0.03], [0.0, 0.015], [0.0, 0.4], roof);
    }
    if let Some(face) = wall_face(p, [0.2, 0.8], [0.01, 0.03], [0.43, 0.54], Face::Front) {
        let size = face.size();
        let star = symbols(Symbol::Star, 3, swatch::BLACK, [0.0, 0.0, 1.0, 1.0], size);
        out.push(paint(&face, swatch::SIGNAL_ORANGE, &star));
    }
    // A brick chimney near the back of the roof.
    solid_block(
        out,
        p,
        [0.72, 0.84],
        [0.72, 0.82],
        [0.57, 1.0],
        swatch::BRICK,
    );

    // Our own bull's head, mounted on the gable: a block, a snout and two long pale horns.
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
    for (inner, tip) in [(0.43, 0.2), (0.57, 0.8)] {
        let horn = [[inner, 0.645], [tip, 0.735], [inner, 0.685]];
        upright(out, p, &horn, face, false, swatch::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::{Recipe as _, Site, budget};
    use crate::testing::{CheckOpts, RecipeCase, check_recipe, toml_row};
    use stunt_core::world::OpenModelMesh;

    use super::super::{Building, KindParams};

    const ROADHOUSE: &str = r#"{ kind = "roadhouse", front = "n" }"#;
    const SALOON: &str = r#"{ kind = "saloon", front = "n" }"#;

    /// A sample row: id, params, box size and `(tris, near)`.
    type Row = (&'static str, &'static str, [f32; 3], (u32, u32));

    const ROWS: [Row; 3] = [
        (
            "0x06E5",
            r#"{ kind = "big_box", front = "n" }"#,
            [12.0, 3.0, 8.0],
            (50, 1),
        ),
        ("0x4010", ROADHOUSE, [3.6, 4.13, 6.63], (173, 0)),
        ("0x4072", SALOON, [2.44, 1.83, 1.83], (91, 0)),
    ];

    #[test]
    fn shop_rows_fill_their_box_within_budget_and_repeat() {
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

    /// The row `id`'s triangles as shares of its box: each one's lowest and highest corner.
    fn tris(id: &str) -> Vec<([f32; 3], [f32; 3])> {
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
            .map(|(corners, _)| {
                let [a, b, c] =
                    corners.map(|c| [c[0] / size[0] + 0.5, c[1] / size[1], c[2] / size[2] + 0.5]);
                (
                    [0, 1, 2].map(|k| a[k].min(b[k]).min(c[k])),
                    [0, 1, 2].map(|k| a[k].max(b[k]).max(c[k])),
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
                t.0[0] > 0.555 && t.1[0] < 0.78 && t.0[1] > 0.08 && t.1[1] < 0.45 && t.0[2] > 0.75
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
    fn the_roadhouse_horns_spread_wider_than_its_door() {
        // Level with the horn tips, above the eaves.
        let horns: Vec<_> = tris("0x4010")
            .into_iter()
            .filter(|t| t.0[2] > 0.9 && t.0[1] > 0.6 && t.1[1] < 0.75)
            .collect();
        let lo = horns.iter().map(|t| t.0[0]).fold(1.0, f32::min);
        let hi = horns.iter().map(|t| t.1[0]).fold(0.0, f32::max);
        assert!(hi - lo > 0.5, "horns span {lo}..{hi}");
    }
}
