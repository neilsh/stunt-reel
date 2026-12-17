//! Plank decks: separate boards laid side by side across a box.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::solid::Solid;
use crate::space::{Axis, Box3};

/// The triangles one board or the fallback slab costs.
pub const BOARD_TRIS: u32 = 12;

/// The narrowest board drawn, in metres; narrower boards fall back to one slab.
const MIN_BOARD: f32 = 1e-3;

/// A deck filling `bounds` of at most `count` boards running along `along`, `gap` apart across
/// the other horizontal axis, spending at most `max_tris`.
///
/// [`Axis::Y`] reads as the box's longer horizontal side (`x` on a tie). Fewer boards are laid
/// when `max_tris` cannot pay `count` of them ([`BOARD_TRIS`] each), and one slab filling
/// `bounds` is laid instead when only one board fits, `gap` is not positive and finite, or the
/// boards would be under a millimetre wide. `count == 0` or `max_tris` under one board gives an
/// empty model. The outer boards touch the box's sides, so the deck spans `bounds` exactly.
#[must_use]
pub fn planks(
    bounds: Box3,
    along: Axis,
    count: usize,
    gap: f32,
    colour: Colour,
    max_tris: u32,
) -> Model {
    let mut model = Model::new();
    let affordable = usize::try_from(max_tris / BOARD_TRIS).unwrap_or(usize::MAX);
    let n = count.min(affordable);
    if n == 0 {
        return model;
    }
    let along_x = match along {
        Axis::X => true,
        Axis::Z => false,
        Axis::Y => bounds.width() >= bounds.length(),
    };
    let ([x0, y0, z0], [x1, y1, z1]) = (bounds.min(), bounds.max());
    let (lo, hi) = if along_x { (z0, z1) } else { (x0, x1) };
    let width = if gap.is_finite() && gap > 0.0 {
        (hi - lo - gap * (n - 1) as f32) / n as f32
    } else {
        0.0
    };
    if n == 1 || width < MIN_BOARD {
        model.add(Solid::box_(bounds), colour, Look::Flat);
        return model;
    }
    let mut boards = Solid::default();
    for k in 0..n {
        let start = lo + k as f32 * (width + gap);
        let end = if k + 1 == n { hi } else { start + width };
        let (min, max) = if along_x {
            ([x0, y0, start], [x1, y1, end])
        } else {
            ([start, y0, z0], [end, y1, z1])
        };
        if let Ok(board) = Box3::try_new(min, max) {
            boards.append(Solid::box_(board));
        }
    }
    model.add(boards, colour, Look::Flat);
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::assert_closed;

    const WOOD: Colour = Colour([140, 100, 60]);

    fn deck() -> Box3 {
        Box3::from_min_max([0.0, 1.0, 0.0], [6.0, 1.1, 2.0]).expect("a valid box")
    }

    #[test]
    fn boards_span_the_deck_with_gaps() {
        let model = planks(deck(), Axis::X, 8, 0.02, WOOD, 1000);
        assert_eq!(model.tris(), 8 * BOARD_TRIS);
        assert_eq!(model.bounds(), Some(deck()));
        assert_closed(&model);
    }

    #[test]
    fn boards_run_along_the_named_axis() {
        let model = planks(deck(), Axis::Z, 4, 0.05, WOOD, 1000);
        assert_eq!(model.bounds(), Some(deck()));
        let mesh = model.finish_with([1.0; 3], crate::model::FitMode::Exact);
        let (xs, zs) = distinct_corner_coords(&mesh);
        assert_eq!(xs.len(), 8);
        assert_eq!(zs.len(), 2);

        let model = planks(deck(), Axis::X, 4, 0.05, WOOD, 1000);
        assert_eq!(model.bounds(), Some(deck()));
        let mesh = model.finish_with([1.0; 3], crate::model::FitMode::Exact);
        let (xs, zs) = distinct_corner_coords(&mesh);
        assert_eq!(xs.len(), 2);
        assert_eq!(zs.len(), 8);
    }

    fn distinct_corner_coords(
        mesh: &stunt_core::world::OpenModelMesh,
    ) -> (
        std::collections::BTreeSet<u32>,
        std::collections::BTreeSet<u32>,
    ) {
        let mut xs = std::collections::BTreeSet::new();
        let mut zs = std::collections::BTreeSet::new();
        for (corners, _) in &mesh.triangles {
            for p in corners {
                xs.insert(p[0].to_bits());
                zs.insert(p[2].to_bits());
            }
        }
        (xs, zs)
    }

    #[test]
    fn a_short_budget_lays_fewer_boards_then_nothing() {
        assert_eq!(
            planks(deck(), Axis::X, 8, 0.02, WOOD, 50).tris(),
            4 * BOARD_TRIS
        );
        assert_eq!(
            planks(deck(), Axis::X, 8, 0.02, WOOD, 12).tris(),
            BOARD_TRIS
        );
        assert_eq!(planks(deck(), Axis::X, 8, 0.02, WOOD, 11).tris(), 0);
    }

    #[test]
    fn degenerate_decks_fall_back_to_one_slab_or_nothing() {
        assert_eq!(planks(deck(), Axis::X, 0, 0.02, WOOD, 1000).tris(), 0);
        for gap in [0.0, -1.0, f32::NAN, 1.0] {
            let model = planks(deck(), Axis::X, 8, gap, WOOD, 1000);
            assert_eq!(model.tris(), BOARD_TRIS, "gap {gap}");
            assert_eq!(model.bounds(), Some(deck()));
        }
    }

    #[test]
    fn axis_y_runs_along_the_longer_side() {
        let x = planks(deck(), Axis::X, 4, 0.05, WOOD, 1000);
        let y = planks(deck(), Axis::Y, 4, 0.05, WOOD, 1000);
        assert_eq!(x, y);
    }
}
