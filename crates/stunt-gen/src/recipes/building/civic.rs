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
use crate::solid::{facing, rod};

use super::lots::{Face, gable, level, painted, solid_block, wall_face, window};
use super::trim::{Placed, Trim};
use super::{BuildingParams, Frame, Mass, Streams, pick};

/// One authored civic building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A columned front under a flat slab with a clock turret.
    Bank,
    /// A gabled mill on a stone base with a paddle wheel on one side.
    Watermill,
    /// Three terraces stepping down to the front, pools on the upper two.
    TerraceHotel,
}

/// A bank: brick or stone, by the seed.
pub(super) fn bank(f: Frame, r: &mut Streams) -> BuildingParams {
    let wall = pick(&mut r.tone, &[swatch::BRICK, swatch::WALL]);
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

fn bank_front(out: &mut Model, p: &Placed, fine: bool) {
    let (wall, roof) = (p.wall, p.roof);
    let stone = swatch::GREY;
    // Two steps up to the hall, which stands back behind its columns.
    solid_block(
        out,
        p,
        [0.0, 1.0],
        [0.0, 1.0],
        [0.0, 0.05],
        stone.darker(0.25),
    );
    solid_block(out, p, [0.04, 0.96], [0.06, 1.0], [0.05, 0.09], stone);
    let body = [[0.07, 0.93], [0.2, 0.96], [0.09, 0.68]];
    let mut front = vec![
        Patch::new([0.42, 0.0, 0.58, 0.6], swatch::GREEN.darker(0.3)),
        window([0.08, 0.2, 0.24, 0.72]),
        window([0.76, 0.2, 0.92, 0.72]),
    ];
    if fine {
        front.push(Patch::new([0.495, 0.0, 0.505, 0.6], wall.darker(0.4)));
    }
    painted(out, p, body, Face::Front, wall, &front);
    let slots = [0.12, 0.42, 0.72].map(|u| window([u, 0.25, u + 0.16, 0.7]));
    for side in [Face::Low, Face::High, Face::Back] {
        painted(out, p, body, side, wall.darker(0.14), &slots);
    }
    // Six slim columns along the front.
    for u in [0.03, 0.2, 0.34, 0.62, 0.76, 0.93] {
        solid_block(out, p, [u, u + 0.04], [0.07, 0.15], [0.09, 0.68], stone);
    }
    // The roof slab, a low attic on it.
    solid_block(out, p, [0.0, 1.0], [0.04, 1.0], [0.68, 0.76], roof);
    solid_block(out, p, [0.16, 0.84], [0.4, 0.92], [0.76, 0.86], wall);
    // A square clock turret over the door, under its own cap.
    let turret = [[0.39, 0.61], [0.08, 0.3], [0.76, 0.96]];
    for face in [Face::Front, Face::Back, Face::Low, Face::High] {
        painted(out, p, turret, face, wall, &[]);
    }
    solid_block(out, p, [0.37, 0.63], [0.06, 0.32], [0.96, 1.0], roof);
    if let Some(face) = wall_face(p, [0.44, 0.56], [0.07, 0.1], [0.79, 0.93], Face::Front) {
        let dial = [
            Patch::new([0.46, 0.45, 0.54, 0.9], swatch::BLACK),
            Patch::new([0.46, 0.45, 0.8, 0.55], swatch::BLACK),
        ];
        out.push(paint(&face, swatch::WHITE, &dial));
    }
    if let Some(face) = wall_face(p, [0.42, 0.58], [0.18, 0.25], [0.48, 0.65], Face::Front) {
        let size = face.size();
        let ink = symbols(
            Symbol::Columns,
            1,
            swatch::DARK_BLUE,
            [0.0, 0.0, 1.0, 1.0],
            size,
        );
        out.push(paint(&face, swatch::WHITE, &ink));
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
