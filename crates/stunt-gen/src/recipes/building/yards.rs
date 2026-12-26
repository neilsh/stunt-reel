//! Yard and scatter buildings redrawn (#3458 batch A): a scatter of small
//! gabled cottages, a farm-like shed complex round an open yard, a far
//! cluster of coloured blocks, and three flat-roofed blocks with thin red
//! antenna masts among them. Each piece is one [`Trim::Yards`](super::Trim)
//! mass filling its box, drawn in shares (`u` along the front, `v` back from
//! it, `t` up); the coarse form drops the fine marks and, for the paired far
//! rows, the roofs and windows altogether, leaving flat footprints or thin
//! slivers.

use stunt_core::contracts::{GroundKind, WindowMode};

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::bands::Patch;
use crate::parts::mark;
use crate::recipe::Budget;
use crate::solid::facing;

use super::lots::{Face, gable, painted, solid_block, window};
use super::trim::Placed;
use super::{BuildingParams, Frame, Mass, Trim};

/// One piece of the yard batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// About eight small gabled cottages scattered on open ground; the
    /// coarse form is a few thin sloped slivers.
    CottageScatter,
    /// A farm-like complex: a paved road strip along the front end, gabled
    /// sheds of unlike roof colours round an open yard; the coarse form is
    /// flat low footprints.
    FarmComplex,
    /// A far cluster of small coloured blocks and sheds.
    ScatteredBlocks,
    /// Three separate flat-roofed blocks on a lot, thin red masts rising
    /// among them.
    MastCompound,
}

/// A cottage scatter: one mass filling its box, coloured in the draw.
pub(super) fn cottage_scatter(f: Frame) -> BuildingParams {
    whole(f, Piece::CottageScatter, swatch::WALL, swatch::DARK_RED)
}

/// A farm complex: one mass filling its box, coloured in the draw.
pub(super) fn farm_complex(f: Frame) -> BuildingParams {
    whole(f, Piece::FarmComplex, swatch::DIRT, swatch::ASPHALT)
}

/// Scattered far blocks: one mass filling its box, coloured in the draw.
pub(super) fn scattered_blocks(f: Frame) -> BuildingParams {
    whole(f, Piece::ScatteredBlocks, swatch::GREY, swatch::ASPHALT)
}

/// Mast blocks on a lot: one mass filling its box, coloured in the draw.
pub(super) fn mast_compound(f: Frame) -> BuildingParams {
    whole(f, Piece::MastCompound, swatch::ROCK, swatch::ASPHALT)
}

fn whole(f: Frame, piece: Piece, wall: Colour, roof: Colour) -> BuildingParams {
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Yards(piece)),
        ..Mass::default()
    };
    BuildingParams::authored(wall, f.front, vec![mass]).with_roof_colour(roof)
}

/// The model of `piece` at `p`.
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::CottageScatter => cottages(&mut out, p, fine),
        Piece::FarmComplex => farm(&mut out, p, fine),
        Piece::ScatteredBlocks => cluster(&mut out, p, fine),
        Piece::MastCompound => mast_blocks(&mut out, p, fine),
    }
    out
}

/// Four painted walls of the box `u`, `v` up to `eave` in `wall`.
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

/// One small gabled building: painted walls to `eave`, a gable roof to
/// `ridge` whose ridge runs along `u` when `along_u`, a door on its front in
/// the fine form, and a chimney standing to `top` when `chimney`.
#[expect(
    clippy::too_many_arguments,
    reason = "the box, heights, ridge direction and colours are independent"
)]
fn gabled_shed(
    out: &mut Model,
    p: &Placed,
    fine: bool,
    u: [f32; 2],
    v: [f32; 2],
    eave: f32,
    ridge: f32,
    along_u: bool,
    wall: Colour,
    roof_c: Colour,
    chimney: bool,
) {
    let plinth = Patch::new([0.0, 0.0, 1.0, 0.16], wall.darker(0.28));
    let win = |s0: f32, s1: f32| window([s0, 0.32, s1, 0.78]);
    let mut front = vec![plinth];
    let mut side = vec![plinth, win(0.3, 0.7)];
    if fine {
        front.push(Patch::new([0.58, 0.0, 0.86, 0.74], swatch::DARK_WOOD));
        front.push(win(0.1, 0.42));
        side.push(win(0.12, 0.34));
    } else {
        front.push(win(0.18, 0.82));
    }
    walls4(out, p, u, v, eave, wall, &front, &side, &side, &side);
    gable(out, p, [u, v, [eave, ridge]], along_u, roof_c, wall);
    if fine && chimney {
        // A brick chimney on the ridge, standing clear of it.
        let (cu, cv, top) = if along_u {
            (
                [
                    f32::midpoint(u[0], u[1]) - 0.018,
                    f32::midpoint(u[0], u[1]) + 0.018,
                ],
                [
                    f32::midpoint(v[0], v[1]) - 0.012,
                    f32::midpoint(v[0], v[1]) + 0.012,
                ],
                (ridge + 0.14).min(1.0),
            )
        } else {
            (
                [
                    f32::midpoint(u[0], u[1]) - 0.012,
                    f32::midpoint(u[0], u[1]) + 0.012,
                ],
                [
                    f32::midpoint(v[0], v[1]) - 0.018,
                    f32::midpoint(v[0], v[1]) + 0.018,
                ],
                (ridge + 0.14).min(1.0),
            )
        };
        solid_block(
            out,
            p,
            cu,
            cv,
            [ridge - 0.12, top],
            swatch::BRICK.darker(0.15),
        );
    }
}

// ---------------------------------------------------------- cottage scatter

/// One cottage's `[u0, v0, u1, v1]`, ridge along `v` when `along_u` is false.
type Cottage = ([f32; 2], [f32; 2], bool);

/// Eight cottages scattered over the lot, read by eye from the top view and
/// spread to the box's edges; the tallest ridge reaches the box's top.
const COTTAGES: [Cottage; 8] = [
    ([0.015, 0.145], [0.03, 0.17], false),
    ([0.32, 0.45], [0.015, 0.155], true),
    ([0.86, 0.985], [0.02, 0.16], false),
    ([0.05, 0.18], [0.38, 0.52], true),
    ([0.44, 0.57], [0.40, 0.54], false),
    ([0.78, 0.91], [0.42, 0.56], true),
    ([0.16, 0.29], [0.74, 0.88], false),
    ([0.58, 0.71], [0.85, 0.985], true),
];

/// The cottages' wall and roof colours: our own mix, varied house to house.
const COTTAGE_WALLS: [Colour; 4] = [swatch::WALL, swatch::OCHRE, swatch::BRICK, swatch::SAND];
const COTTAGE_ROOFS: [Colour; 4] = [
    swatch::DARK_RED,
    swatch::NAVY_GREY,
    swatch::ROOF_BROWN,
    swatch::FOLIAGE_DARK,
];

fn cottages(out: &mut Model, p: &Placed, fine: bool) {
    if !fine {
        // The far stand-in: a few thin sloped slivers on low bases, in the
        // positions of the nearest cottages.
        let slivers = [
            (COTTAGES[0], 1.0),
            (COTTAGES[2], 0.85),
            (COTTAGES[4], 0.9),
            (COTTAGES[6], 0.8),
            (COTTAGES[7], 0.88),
        ];
        for ((u, v, _), top) in slivers {
            let wall = COTTAGE_WALLS[0].darker(0.2);
            solid_block(out, p, u, v, [0.0, 0.3], wall);
            let ring = [
                p.at(u[0], v[0], 0.3),
                p.at(u[1], v[0], 0.3),
                p.at(u[1], v[1], top),
                p.at(u[0], v[1], top),
            ];
            let up = p.toward([0.5, 0.5, 0.0], [0.5, 0.5, 1.0]);
            out.add(facing(&ring, up), COTTAGE_ROOFS[0].darker(0.1), Look::Flat);
        }
        return;
    }
    for (k, &(u, v, along_u)) in COTTAGES.iter().enumerate() {
        let wall = COTTAGE_WALLS.get(k % 4).copied().unwrap_or(swatch::WALL);
        let roof_c = COTTAGE_ROOFS
            .get((k + 1) % 4)
            .copied()
            .unwrap_or(swatch::DARK_RED);
        // Eaves and ridges vary a little; the third cottage's is the tallest.
        let (eave, ridge) = if k == 2 {
            (0.72, 1.0)
        } else if k % 2 == 0 {
            (0.58, 0.86)
        } else {
            (0.64, 0.92)
        };
        gabled_shed(
            out,
            p,
            fine,
            u,
            v,
            eave,
            ridge,
            along_u,
            wall,
            roof_c,
            k % 3 == 0,
        );
    }
}

// ------------------------------------------------------------ farm complex

/// The farm's road strip along the front end: its depth share and height.
const ROAD_V: f32 = 0.15;
const ROAD_T: f32 = 0.055;

fn farm(out: &mut Model, p: &Placed, fine: bool) {
    // The open dirt yard the sheds stand on, and the paved road along the
    // front end of the lot.
    let yard = swatch::DIRT.lighter(0.08);
    // Behind the road strip, so the two slabs share no side plane.
    solid_block(out, p, [0.0, 1.0], [ROAD_V, 1.0], [0.0, 0.03], yard);
    out.ground(GroundKind::Sand, |c| c == yard.0);
    let road = swatch::ASPHALT;
    solid_block(out, p, [0.0, 1.0], [0.0, ROAD_V], [0.0, ROAD_T], road);
    out.ground(GroundKind::Tarmac, |c| c == road.0);

    if !fine {
        // The far stand-in: flat low footprints of the sheds and the road.
        solid_block(
            out,
            p,
            [0.06, 0.46],
            [0.30, 0.62],
            [0.0, 0.45],
            swatch::OCHRE.lighter(0.12),
        );
        solid_block(
            out,
            p,
            [0.58, 0.94],
            [0.34, 0.78],
            [0.0, 0.65],
            swatch::WALL,
        );
        solid_block(
            out,
            p,
            [0.16, 0.42],
            [0.74, 0.96],
            [0.0, 1.0],
            swatch::BRICK.lighter(0.18),
        );
        return;
    }
    // Centre dashes down the road.
    for k in 0..6u8 {
        let u0 = 0.04 + 0.16 * f32::from(k);
        let (u1, [v0, v1]) = (u0 + 0.08, [0.062, 0.088]);
        let corners = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        // The farm's own budget counts these when the piece is added.
        mark::quad(
            corners.map(|[u, v]| p.at(u, v, ROAD_T)),
            mark::UP,
            0.005,
            swatch::WHITE,
            &mut Budget(u32::MAX),
            out,
        );
    }
    // The big shed at the back-left, red-brown roof.
    gabled_shed(
        out,
        p,
        fine,
        [0.06, 0.46],
        [0.30, 0.62],
        0.58,
        0.82,
        true,
        swatch::OCHRE.lighter(0.12),
        swatch::DARK_RED,
        false,
    );
    // A crate stack by its door.
    solid_block(
        out,
        p,
        [0.48, 0.54],
        [0.30, 0.36],
        [0.03, 0.16],
        swatch::WOOD,
    );
    solid_block(
        out,
        p,
        [0.49, 0.53],
        [0.31, 0.35],
        [0.16, 0.27],
        swatch::DARK_WOOD,
    );
    // The shed at the back-right, its ridge front-to-back, slate roof.
    gabled_shed(
        out,
        p,
        fine,
        [0.58, 0.94],
        [0.34, 0.78],
        0.50,
        0.72,
        false,
        swatch::WALL,
        swatch::NAVY_GREY,
        true,
    );
    // The small shed at the back, dark green roof reaching the box's top.
    gabled_shed(
        out,
        p,
        fine,
        [0.16, 0.42],
        [0.74, 0.96],
        0.68,
        1.0,
        true,
        swatch::BRICK.lighter(0.18),
        swatch::FOLIAGE_DARK.darker(0.1),
        false,
    );
}

// --------------------------------------------------------- scattered blocks

/// One block of the far cluster: `[u0, v0, u1, v1]`, its wall colour, and
/// whether it carries a gable roof.
type Block = ([f32; 2], [f32; 2], Colour, bool);

const CLUSTER: [Block; 10] = [
    ([0.02, 0.14], [0.05, 0.20], swatch::RED, false),
    ([0.22, 0.34], [0.02, 0.16], swatch::GREEN, true),
    ([0.48, 0.60], [0.10, 0.24], swatch::WHITE, false),
    ([0.74, 0.88], [0.04, 0.20], swatch::BRICK, false),
    ([0.06, 0.20], [0.42, 0.58], swatch::OCHRE, true),
    ([0.38, 0.50], [0.40, 0.54], swatch::DARK_BLUE, false),
    ([0.66, 0.80], [0.44, 0.60], swatch::YELLOW, false),
    ([0.12, 0.26], [0.76, 0.92], swatch::WALL, false),
    ([0.44, 0.58], [0.72, 0.88], swatch::DARK_RED, true),
    ([0.78, 0.98], [0.78, 0.98], swatch::GREY, true),
];

fn cluster(out: &mut Model, p: &Placed, fine: bool) {
    for (k, &(u, v, wall, gabled)) in CLUSTER.iter().enumerate() {
        // Heights vary; the last block's ridge reaches the box's top.
        let top: f32 = [0.5, 0.55, 0.6, 0.65, 0.7]
            .get(k % 5)
            .copied()
            .unwrap_or(0.7);
        if gabled {
            let ridge = if k == 9 { 1.0 } else { (top + 0.22).min(0.95) };
            let eave = (ridge - 0.22).max(0.3);
            gabled_shed(
                out,
                p,
                fine,
                u,
                v,
                eave,
                ridge,
                k % 2 == 0,
                wall,
                wall.darker(0.3),
                k == 2,
            );
        } else {
            solid_block(out, p, u, v, [0.0, top], wall);
        }
    }
}

// ------------------------------------------------------------ mast compound

fn mast_blocks(out: &mut Model, p: &Placed, fine: bool) {
    // The paved lot the blocks stand on.
    let lot = swatch::ASPHALT.lighter(0.08);
    solid_block(out, p, [0.0, 1.0], [0.0, 1.0], [0.0, 0.025], lot);
    out.ground(GroundKind::Tarmac, |c| c == lot.0);

    // Three flat-roofed blocks of unlike heights, with a low link between
    // the two at the back.
    let blocks: [([f32; 2], [f32; 2], f32, Colour); 3] = [
        ([0.04, 0.28], [0.08, 0.44], 0.60, swatch::ROCK),
        ([0.40, 0.64], [0.52, 0.88], 0.74, swatch::GREY.darker(0.08)),
        ([0.72, 0.96], [0.06, 0.40], 0.52, swatch::WALL),
    ];
    for &(u, v, top, wall) in &blocks {
        out.add(
            p.block(u, v, [0.0, top]),
            wall,
            Look::Windows(WindowMode::Grid),
        );
        // A flat roof slab overhanging the walls a little.
        let (ou, ov) = ([u[0] - 0.008, u[1] + 0.008], [v[0] - 0.008, v[1] + 0.008]);
        solid_block(out, p, ou, ov, [top, top + 0.055], wall.darker(0.3));
    }
    solid_block(
        out,
        p,
        [0.30, 0.40],
        [0.60, 0.72],
        [0.0, 0.30],
        swatch::SAND.darker(0.1),
    );

    // Thin red antenna masts rising among the blocks to the box's top.
    for &[u, v] in &[[0.335, 0.30], [0.68, 0.48], [0.52, 0.945]] {
        solid_block(
            out,
            p,
            [u - 0.004, u + 0.004],
            [v - 0.004, v + 0.004],
            [0.0, 1.0],
            swatch::RED,
        );
        if fine {
            // A crossarm near the top of each mast.
            solid_block(
                out,
                p,
                [u - 0.02, u + 0.02],
                [v - 0.003, v + 0.003],
                [0.80, 0.84],
                swatch::DARK_RED,
            );
        }
    }
    if fine {
        // A roof box on the tallest block.
        solid_block(
            out,
            p,
            [0.46, 0.52],
            [0.60, 0.68],
            [0.795, 0.87],
            swatch::CHROME,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Building, KindParams};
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

    const COTTAGES_ROW: &str = r#"{ kind = "cottage_scatter", front = "s" }"#;
    /// The rows' boxes and `(tris, placed)` from `shapes.csv` and
    /// `far-shapes.csv` (`placed` is `near` plus the far row's own there).
    const COTTAGE_SIZE: [f32; 3] = [0.95, 0.18, 1.24];
    const COTTAGE_BUDGET: (u32, u32) = (126, 6);
    const COTTAGE_FAR_SIZE: [f32; 3] = [5.0, 0.3, 6.0];
    const COTTAGE_FAR_BUDGET: (u32, u32) = (24, 1);

    const FARM_ROW: &str = r#"{ kind = "farm_complex", front = "s" }"#;
    const FARM_SIZE: [f32; 3] = [12.0, 2.5, 12.0];
    const FARM_BUDGET: (u32, u32) = (53, 3);
    const FARM_FAR_SIZE: [f32; 3] = [12.0, 1.0, 12.0];
    const FARM_FAR_BUDGET: (u32, u32) = (25, 3);

    const CLUSTER_ROW: &str = r#"{ kind = "scattered_blocks", front = "s" }"#;
    const CLUSTER_SIZE: [f32; 3] = [54.0, 10.0, 46.5];
    const CLUSTER_BUDGET: (u32, u32) = (36, 1);

    const MAST_ROW: &str = r#"{ kind = "mast_compound", front = "s" }"#;
    const MAST_SIZE: [f32; 3] = [64.0, 32.11, 35.0];
    const MAST_BUDGET: (u32, u32) = (8, 2);

    /// One row: label, params toml, box, `(tris, placed)`, piece, and the
    /// `(tris, placed)` the fine form is checked against.
    type RowCase = (
        &'static str,
        &'static str,
        [f32; 3],
        (u32, u32),
        Piece,
        (u32, u32),
    );

    const ROWS: [RowCase; 6] = [
        (
            "0x03E1",
            COTTAGES_ROW,
            COTTAGE_SIZE,
            COTTAGE_BUDGET,
            Piece::CottageScatter,
            COTTAGE_BUDGET,
        ),
        (
            "0x03E2",
            COTTAGES_ROW,
            COTTAGE_FAR_SIZE,
            COTTAGE_FAR_BUDGET,
            Piece::CottageScatter,
            COTTAGE_BUDGET,
        ),
        (
            "0x03FB",
            FARM_ROW,
            FARM_SIZE,
            FARM_BUDGET,
            Piece::FarmComplex,
            FARM_BUDGET,
        ),
        (
            "0x03FC",
            FARM_ROW,
            FARM_FAR_SIZE,
            FARM_FAR_BUDGET,
            Piece::FarmComplex,
            FARM_BUDGET,
        ),
        (
            "0x036F",
            CLUSTER_ROW,
            CLUSTER_SIZE,
            CLUSTER_BUDGET,
            Piece::ScatteredBlocks,
            CLUSTER_BUDGET,
        ),
        (
            "0x05A0",
            MAST_ROW,
            MAST_SIZE,
            MAST_BUDGET,
            Piece::MastCompound,
            MAST_BUDGET,
        ),
    ];

    #[test]
    fn yard_rows_fill_their_box_within_budget_and_drop_nothing() {
        for (label, text, size, budgets, piece, fine_budgets) in ROWS {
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
            let p = placed(size, Side::S, swatch::WALL, swatch::ASPHALT);
            let fine = draw(piece, &p, true);
            let fine_budget = budget(fine_budgets.0, fine_budgets.1);
            assert!(
                fine.tris() <= fine_budget,
                "{label}: fine form {} over budget {fine_budget}",
                fine.tris()
            );
            let coarse = draw(piece, &p, false);
            let own = budget(budgets.0, budgets.1);
            assert!(
                coarse.tris() <= own,
                "{label}: coarse form {} over row budget {own}",
                coarse.tris()
            );
        }
    }

    #[test]
    fn the_far_rows_draw_their_coarse_form() {
        // Each paired far row's budget cannot pay for its near row's fine
        // form, so the slivers and flat footprints are what it draws.
        for (label, _, size, budgets, piece, _fine_budgets) in [ROWS[1], ROWS[3]] {
            let p = placed(size, Side::S, swatch::WALL, swatch::ASPHALT);
            let fine = draw(piece, &p, true).tris();
            let own = budget(budgets.0, budgets.1);
            assert!(
                fine > own,
                "{label}: fine form {fine} fits its far budget {own}",
            );
        }
    }
}
