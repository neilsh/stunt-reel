//! Authored shop designs (#2941): a big-box store, an Old West saloon and a roadhouse.
//!
//! Each piece is a [`Trim`] drawn over the whole box, in shares of it: `u` along the front, `v`
//! back from it and `t` up. The coarse form (`fine` false) is the same layout with fewer small
//! pieces.

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::{Patch, paint};
use crate::parts::symbol::{Symbol, symbols};
use crate::solid::facing;

use super::lots::{Face, gable, level, painted, shed_roof, solid_block, wall_face, window};
use super::trim::{Placed, Trim};
use super::{BuildingParams, Frame, Mass};

/// One authored shop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A low hall with a red entrance portal and a taller block set back on it.
    BigBox,
    /// A porch and swing doors under a curved false front.
    Saloon,
    /// A gabled hall with a porch and a longhorn head mounted on its gable.
    Roadhouse,
}

/// A big-box store: a glazed front with a red entrance portal, a taller block behind.
pub(super) fn big_box(f: Frame) -> BuildingParams {
    whole(f, Piece::BigBox, swatch::WALL, swatch::DARK_WOOD)
}

/// A saloon: a boarded front with a porch and a curved false front.
pub(super) fn saloon(f: Frame) -> BuildingParams {
    whole(f, Piece::Saloon, swatch::OCHRE, swatch::GOLD)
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

/// How far back the saloon's wall stands behind its porch posts.
const PORCH: f32 = 0.33;

/// The stepped false front above the porch roof: each tier's width and its bottom and top.
const TIERS: [([f32; 2], [f32; 2]); 3] = [
    ([0.0, 1.0], [0.68, 0.8]),
    ([0.14, 0.86], [0.8, 0.91]),
    ([0.34, 0.66], [0.91, 1.0]),
];

fn saloon_front(out: &mut Model, p: &Placed, fine: bool) {
    let (sand, trim) = (p.wall, p.roof);
    let brown = swatch::DARK_WOOD;
    let body = [[0.0, 1.0], [PORCH, 1.0], [0.0, 0.62]];
    let mut front = vec![
        Patch::new([0.46, 0.0, 0.72, 0.8], brown),
        window([0.1, 0.32, 0.36, 0.68]),
    ];
    if fine {
        // Two slatted leaves of the swing doors, and the window's frame and bars.
        front.push(Patch::new([0.485, 0.18, 0.58, 0.64], trim));
        front.push(Patch::new([0.6, 0.18, 0.695, 0.64], trim));
        for u in [0.53, 0.645] {
            front.push(Patch::new([u, 0.24, u + 0.01, 0.58], brown));
        }
        front.push(Patch::new([0.225, 0.32, 0.235, 0.68], brown));
        front.push(Patch::new([0.1, 0.5, 0.36, 0.52], brown));
    }
    painted(out, p, body, Face::Front, sand, &front);
    for side in [Face::Low, Face::High] {
        painted(out, p, body, side, sand, &[]);
    }
    painted(out, p, body, Face::Back, sand.darker(0.3), &[]);
    // The porch roof, carried on two square posts.
    solid_block(
        out,
        p,
        [0.0, 1.0],
        [0.0, 1.0],
        [0.62, 0.68],
        swatch::ROOF_WOOD,
    );
    for u in [0.0, 0.39, 0.95] {
        solid_block(out, p, [u, u + 0.05], [0.0, 0.07], [0.0, 0.62], trim);
    }
    for (u, t) in TIERS {
        solid_block(out, p, u, [0.0, 0.05], t, sand);
        solid_block(out, p, u, [0.0, 0.07], [t[1] - 0.025, t[1]], trim);
    }
    if let Some(face) = wall_face(p, [0.4, 0.6], [-0.006, 0.0], [0.7, 0.89], Face::Front) {
        let size = face.size();
        let cup = symbols(Symbol::Cup, 1, swatch::DARK_RED, [0.0, 0.0, 1.0, 1.0], size);
        out.push(paint(&face, swatch::WHITE, &cup));
    }
    level(out, p, [0.0, 1.0], [0.0, PORCH], 0.012, sand.lighter(0.15));
    if fine {
        // A bench against the wall, a barrel by the post and a board hung from the porch.
        solid_block(out, p, [0.74, 0.92], [0.19, 0.31], [0.09, 0.13], brown);
        solid_block(out, p, [0.74, 0.92], [0.29, 0.32], [0.13, 0.24], brown);
        for u in [0.76, 0.87] {
            solid_block(out, p, [u, u + 0.03], [0.2, 0.3], [0.012, 0.09], brown);
        }
        solid_block(
            out,
            p,
            [0.12, 0.23],
            [0.14, 0.26],
            [0.012, 0.21],
            swatch::WOOD,
        );
        solid_block(out, p, [0.2, 0.42], [0.03, 0.05], [0.5, 0.59], brown);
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
    fn the_saloon_front_rises_above_the_porch_roof() {
        let mesh = tris("0x4072");
        let top = mesh.iter().map(|t| t.1[1]).fold(0.0, f32::max);
        assert!(top > 0.99, "the false front reaches the box top: {top}");
        // Only the front slice stands above the porch roof's level.
        assert!(
            mesh.iter().filter(|t| t.1[1] > 0.7).all(|t| t.0[2] > 0.85),
            "nothing behind the false front rises above it"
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
