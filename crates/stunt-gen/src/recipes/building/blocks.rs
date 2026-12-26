//! Stand-in blocks and a hardware store (#3458, batch D): plain square-sided
//! blocks whose only extras are a plinth and panel lines inside their outline,
//! with the roof level at the box's top, and a hardware store built like the
//! pub block in [`super::plain`] — a level roof at about three quarters of the
//! height behind a thin end wall rising to the box's top — whose outward face
//! is our own shop front: a wooden door between two display windows under a
//! navy fascia band carrying a hammer and a saw pictogram (never lettering),
//! with a wide sloped awning over the shopfront and crates on its step.

use stunt_core::contracts::GroundKind;

#[cfg(test)]
use crate::colour::Colour;
use crate::colour::swatch;
use crate::model::{Look, Model};
use crate::parts::bands::Patch;
use crate::parts::front::awning;
use crate::recipe::Budget;
use stunt_core::contracts::WindowMode;

use super::lots::{Face, face_depth, level, painted, solid_block, wall_face};
use super::marks::face_rect;
use super::plain;
use super::trim::Placed;
use super::{BuildingParams, Frame, Mass, Trim};

/// One piece of a stand-in block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// The block alone: square walls to the box's top under a level roof.
    Plain,
    /// The block with a thin hardware-store front at its front end.
    Hardware,
}

/// How thick the hardware end wall is, a share of the box's depth from its front.
const END_V: f32 = 0.07;
/// Where the hardware block's roof sits, a share of the box's height.
const ROOF_T: f32 = 0.75;

/// A plain stand-in block: one mass filling its box, olive-brown by default
/// or reddish brown with `red_brown`.
pub(super) fn plain_block(f: Frame, red_brown: bool) -> BuildingParams {
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Block(Piece::Plain)),
        ..Mass::default()
    };
    let (wall, roof) = if red_brown {
        let wall = swatch::WOOD.darker(0.22);
        (wall, wall.darker(0.18))
    } else {
        (swatch::OLIVE_DRAB, swatch::SAND.darker(0.18))
    };
    BuildingParams::authored(wall, f.front, vec![mass]).with_roof_colour(roof)
}

/// A hardware store: one grey mass filling its box, drawn by [`Piece::Hardware`].
pub(super) fn hardware_store(f: Frame) -> BuildingParams {
    let mass = Mass {
        rect: f.rect([0.0, 0.0, 1.0, 1.0]),
        h: 1.0,
        trim: Some(Trim::Block(Piece::Hardware)),
        ..Mass::default()
    };
    BuildingParams::authored(swatch::ROCK.darker(0.22), f.front, vec![mass])
        .with_roof_colour(swatch::NAVY_GREY.darker(0.08))
}

/// The model of `piece` at `p`, in shares of its box (`u` along the front,
/// `v` back from it, `t` up).
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::Plain => plain::body(&mut out, p, fine, 0.0, 1.0, true),
        Piece::Hardware => {
            plain::body(&mut out, p, fine, 2.0 * END_V, ROOF_T, false);
            hardware_front(&mut out, p, fine);
        }
    }
    out
}

/// The hardware shop front, set back one panel's thickness behind the box's
/// front edge so its step, awning and crates stand inside the box: a painted
/// grey face with a central wooden door in a cream frame between two
/// cream-framed shop windows and a navy fascia band trimmed in cream carrying
/// hammer and saw pictograms as decals; in the fine form the windows show
/// goods on a shelf (tins and a bucket in one, tools in the other), the door
/// has a warm pane, a kick plate and a handle, and crates stand on the step
/// beside the door.
fn hardware_front(out: &mut Model, p: &Placed, fine: bool) {
    let step = swatch::SAND.darker(0.12);
    solid_block(out, p, [0.0, 1.0], [0.0, END_V], [0.0, 0.035], step);
    out.ground(GroundKind::Tarmac, |c| c == step.0);

    let shell = [[0.0, 1.0], [END_V, 2.0 * END_V], [0.0, 1.0]];
    let cream = swatch::WALL;
    let fascia = swatch::DARK_BLUE.darker(0.15);
    let patches = vec![
        Patch::new([0.0, 0.0, 1.0, 0.10], p.wall.darker(0.25)),
        Patch::new([0.0, 0.72, 1.0, 0.755], cream),
        Patch::new([0.0, 0.755, 1.0, 0.915], fascia),
        Patch::new([0.0, 0.915, 1.0, 0.94], cream),
        Patch::new([0.06, 0.20, 0.34, 0.62], cream),
        Patch::new([0.66, 0.20, 0.94, 0.62], cream),
        Patch::new([0.41, 0.10, 0.59, 0.64], cream),
        Patch::new([0.43, 0.10, 0.57, 0.64], swatch::DARK_WOOD),
    ];
    // The window glass and (in the fine form) the goods are decals over the
    // cream frames below, so the painted grid stays as coarse as the pub's.
    painted(out, p, shell, Face::Front, p.wall, &patches);

    if let Some(face) = wall_face(p, shell[0], shell[1], shell[2], Face::Front) {
        if fine {
            // A lit pane in the upper door and a handle beside it.
            let ring = [[0.465, 0.44], [0.535, 0.44], [0.535, 0.58], [0.465, 0.58]];
            out.try_decal_as(
                &mut Budget(u32::MAX),
                &face,
                0.01,
                &ring,
                swatch::GOLD.darker(0.15),
                Look::Windows(WindowMode::Glass),
            );
            face_rect(out, &face, [0.54, 0.30, 0.555, 0.34], swatch::CHROME);
            face_rect(
                out,
                &face,
                [0.44, 0.12, 0.56, 0.18],
                swatch::DARK_WOOD.darker(0.25),
            );
            // Warm glass in the upper half of each display window, goods on
            // a dark shelf in the lower half: tins in the left window, a
            // bucket and a tool in the right, none overlapping another.
            for [s0, s1] in [[0.09, 0.31], [0.69, 0.91]] {
                face_rect(out, &face, [s0, 0.23, s1, 0.26], swatch::DARK_WOOD);
                let ring = [[s0, 0.42], [s1, 0.42], [s1, 0.59], [s0, 0.59]];
                out.try_decal_as(
                    &mut Budget(u32::MAX),
                    &face,
                    0.01,
                    &ring,
                    swatch::GOLD.darker(0.15),
                    Look::Windows(WindowMode::Glass),
                );
            }
            for (rect, ink) in [
                ([0.11, 0.26, 0.19, 0.38], swatch::RED),
                ([0.22, 0.26, 0.30, 0.38], swatch::GOLD),
                ([0.71, 0.26, 0.79, 0.38], swatch::CHROME),
                ([0.82, 0.26, 0.90, 0.36], swatch::DARK_RED),
            ] {
                face_rect(out, &face, rect, ink);
            }
        } else {
            for [s0, s1] in [[0.09, 0.31], [0.69, 0.91]] {
                let ring = [[s0, 0.23], [s1, 0.23], [s1, 0.59], [s0, 0.59]];
                out.try_decal_as(
                    &mut Budget(u32::MAX),
                    &face,
                    0.01,
                    &ring,
                    swatch::GOLD.darker(0.15),
                    Look::Windows(WindowMode::Glass),
                );
            }
        }
        // Hammer and saw on the fascia, centred over the door: the hammer's
        // head and claw above its handle, the saw's blade beside a grip with
        // the fascia showing through its hand hole, no bar overlapping another.
        for rect in [
            [0.420, 0.860, 0.490, 0.900],
            [0.490, 0.870, 0.520, 0.900],
            [0.445, 0.775, 0.470, 0.860],
            [0.540, 0.830, 0.615, 0.875],
        ] {
            face_rect(out, &face, rect, cream);
        }
        face_rect(out, &face, [0.615, 0.815, 0.650, 0.895], cream);
        face_rect(out, &face, [0.628, 0.840, 0.640, 0.870], fascia);
        // A wide sloped awning over the whole shopfront, reaching forward
        // over the step without leaving the box.
        let depth = face_depth(p, END_V) * 0.9;
        out.push(awning(
            &face,
            [0.04, 0.96],
            0.68,
            depth,
            depth * 0.45,
            &[fascia],
            1,
        ));
    }

    // Crates stacked on the step beside the door, in the fine form.
    if fine {
        solid_block(
            out,
            p,
            [0.29, 0.375],
            [0.008, 0.062],
            [0.035, 0.20],
            swatch::WOOD,
        );
        solid_block(
            out,
            p,
            [0.305, 0.365],
            [0.014, 0.056],
            [0.20, 0.32],
            swatch::DARK_WOOD,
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

    const OLIVE_ROW: &str = r#"{ kind = "plain_block", front = "s" }"#;
    /// The 0x3F26 row's box and `(tris, near)` from `shapes.csv`.
    const OLIVE_SIZE: [f32; 3] = [0.42, 0.22, 0.22];
    const OLIVE_BUDGET: (u32, u32) = (12, 0);

    const RED_ROW: &str = r#"{ kind = "plain_block", front = "s", features = ["red_brown"] }"#;
    /// The 0x05A3 row's box and `(tris, near)` from `shapes.csv`, with its
    /// `placed` in `far-shapes.csv`.
    const RED_SIZE: [f32; 3] = [2.0, 1.9, 4.0];
    const RED_BUDGET: (u32, u32) = (14, 3);

    const HARDWARE_ROW: &str = r#"{ kind = "plain_block", front = "s", features = ["hardware"] }"#;
    /// The 0x4096 row's box and `(tris, near)` from `shapes.csv`.
    const HARDWARE_SIZE: [f32; 3] = [4.56, 1.94, 3.58];
    const HARDWARE_BUDGET: (u32, u32) = (22, 0);

    #[test]
    fn plain_blocks_fill_their_box_within_the_rows_budget_and_drop_nothing() {
        let case = |label, toml| RecipeCase {
            label,
            params: toml_row(toml).try_into().unwrap(),
            toml,
            flat: false,
        };
        check_rows::<Building>(
            &[
                (case("0x3F26", OLIVE_ROW), &[(OLIVE_SIZE, OLIVE_BUDGET)]),
                (case("0x05A3", RED_ROW), &[(RED_SIZE, RED_BUDGET)]),
            ],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
        // Each fine form fits its row's budget whole, and the far stand-in's
        // coarse form (fine marks dropped) fits too.
        for (piece, size, wall, pair) in [
            (Piece::Plain, OLIVE_SIZE, swatch::OLIVE_DRAB, OLIVE_BUDGET),
            (
                Piece::Plain,
                RED_SIZE,
                swatch::WOOD.darker(0.22),
                RED_BUDGET,
            ),
        ] {
            let placed = placed(size, Side::S, wall, swatch::SAND.darker(0.18));
            let limit = budget(pair.0, pair.1);
            for fine in [true, false] {
                let model = draw(piece, &placed, fine);
                assert!(
                    model.tris() <= limit,
                    "fine={fine} form {} over row budget {limit} at {size:?}",
                    model.tris()
                );
            }
        }
    }

    #[test]
    fn hardware_store_fills_its_box_within_the_rows_budget_and_drops_nothing() {
        let case = RecipeCase {
            label: "0x4096",
            params: toml_row(HARDWARE_ROW).try_into().unwrap(),
            toml: HARDWARE_ROW,
            flat: false,
        };
        check_rows::<Building>(
            &[(case, &[(HARDWARE_SIZE, HARDWARE_BUDGET)])],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
        let placed = placed(
            HARDWARE_SIZE,
            Side::S,
            swatch::ROCK.darker(0.22),
            swatch::NAVY_GREY.darker(0.08),
        );
        let limit = budget(HARDWARE_BUDGET.0, HARDWARE_BUDGET.1);
        for fine in [true, false] {
            let model = draw(Piece::Hardware, &placed, fine);
            assert!(
                model.tris() <= limit,
                "fine={fine} form {} over row budget {limit}",
                model.tris()
            );
        }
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
    fn plain_blocks_are_level_at_their_box_height() {
        for size in [OLIVE_SIZE, RED_SIZE] {
            let placed = placed(size, Side::S, swatch::OLIVE_DRAB, swatch::SAND);
            let tops = middle_tops(&draw(Piece::Plain, &placed, true), size[2]);
            assert!(!tops.is_empty());
            assert!(tops.iter().all(|y| (y - size[1]).abs() < 1e-3), "{tops:?}");
        }
    }

    #[test]
    fn hardware_store_has_a_level_roof_below_its_end_wall() {
        let placed = placed(HARDWARE_SIZE, Side::S, swatch::ROCK, swatch::NAVY_GREY);
        let tops = middle_tops(&draw(Piece::Hardware, &placed, true), HARDWARE_SIZE[2]);
        let roof = ROOF_T * HARDWARE_SIZE[1];
        assert!(!tops.is_empty());
        assert!(tops.iter().all(|y| (y - roof).abs() < 1e-3), "{tops:?}");
    }
}
