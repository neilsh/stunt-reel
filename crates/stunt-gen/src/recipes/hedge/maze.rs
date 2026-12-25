//! A square hedge maze with a way in.

use crate::prelude::*;
use crate::recipes::hedge::{END_TRIS, SEGMENT_TRIS, arm};
use crate::solid::ball;

/// A wall's thickness, as a share of the box side it crosses.
const THICK_SHARE: f32 = 0.075;
/// The cells across the maze.
const CELLS: f32 = 5.0;
/// The share of the narrower side the centrepiece's ball is wide.
const BALL_SHARE: f32 = 0.055;
/// The share of the narrower side the centrepiece's pedestal is wide.
const PEDESTAL_SHARE: f32 = 0.04;

/// One wall on the maze's grid: the grid line it stands on, the first and last lines it joins,
/// and whether it runs along `z`.
type Wall = (u8, u8, u8, bool);

/// The maze's walls: the outer square first (opposite sides first, so a starved budget still
/// spans the box), its way in on the `-z` side, then the inner runs. The way to the middle
/// crosses to the `-x` side and comes down on it from `+z`; the `+x` side and the far `-x`
/// corner are dead ends.
const WALLS: [Wall; 12] = [
    (0, 0, 3, false),
    (5, 0, 5, false),
    (0, 0, 5, true),
    (5, 0, 5, true),
    (0, 4, 5, false),
    (1, 2, 4, false),
    (4, 1, 3, true),
    (2, 1, 3, true),
    (1, 1, 3, true),
    (4, 0, 2, false),
    (3, 3, 5, true),
    (3, 3, 4, false),
];

/// Where grid line `k` runs, as a share of the box side.
fn line(k: u8) -> f32 {
    THICK_SHARE / 2.0 + f32::from(k) * (1.0 - THICK_SHARE) / CELLS
}

/// Draws the maze filling `bounds`.
pub(super) fn build(m: &mut Model, budget: &mut Budget, bounds: Box3, site: &Site) {
    let size = bounds.size();
    let [width, height, length] = size;
    if width <= 0.0 || height <= 0.0 || length <= 0.0 {
        return;
    }
    let floor = bounds.min()[1];
    let at_x = |share: f32| bounds.min()[0] + share * width;
    let at_z = |share: f32| bounds.min()[2] + share * length;

    let mut rng = site.rng("leaves");
    for &(on, first, last, along_z) in &WALLS {
        // One segment a cell, one only when the budget cannot buy that.
        let cells = u32::from(last - first);
        let segs = if budget.left() >= cells * SEGMENT_TRIS + END_TRIS {
            cells
        } else {
            1
        };
        let (from, to) = (
            line(first) - THICK_SHARE / 2.0,
            line(last) + THICK_SHARE / 2.0,
        );
        let (a, b) = if along_z {
            let (xc, half) = (at_x(line(on)), THICK_SHARE * width / 2.0);
            (
                [xc - half, floor, at_z(from)],
                [xc + half, floor + height, at_z(to)],
            )
        } else {
            let (zc, half) = (at_z(line(on)), THICK_SHARE * length / 2.0);
            (
                [at_x(from), floor, zc - half],
                [at_x(to), floor + height, zc + half],
            )
        };
        m.try_add(budget, arm(a, b, along_z, segs, &mut rng));
    }

    // A clipped ball on a stone pedestal at the middle, drawn once the walls are paid for.
    let narrow = width.min(length);
    let centre = [at_x(0.5), at_z(0.5)];
    let pedestal_w = PEDESTAL_SHARE * narrow;
    m.try_add_box(
        budget,
        [
            centre[0] - pedestal_w / 2.0,
            floor,
            centre[1] - pedestal_w / 2.0,
        ],
        [
            centre[0] + pedestal_w / 2.0,
            floor + 0.25 * height,
            centre[1] + pedestal_w / 2.0,
        ],
        swatch::GREY,
    );
    let ball_w = BALL_SHARE * narrow;
    let mut lump = site.rng("centrepiece");
    let solid = ball(BallTier::Ico).lumpy(&mut lump, 0.06).fit(
        [
            centre[0] - ball_w / 2.0,
            floor + 0.22 * height,
            centre[1] - ball_w / 2.0,
        ],
        [
            centre[0] + ball_w / 2.0,
            floor + 0.72 * height,
            centre[1] + ball_w / 2.0,
        ],
    );
    m.try_add_solid(budget, solid, swatch::GREY, Look::Flat);
}

#[cfg(test)]
mod tests {
    use crate::recipes::hedge::Hedge;
    use crate::testing::row_mesh;

    const MAZE: &str = r#"{ kind = "maze" }"#;
    const SIZE: [f32; 3] = [7.0, 1.0, 7.0];

    /// Whether the cell at `centre` is covered from above within `reach` metres.
    fn covered(centre: [f32; 2], tri: [[f32; 3]; 3], reach: f32) -> bool {
        let point = [centre[0], centre[1]];
        let corners = [0, 1, 2].map(|i| [tri[i][0], tri[i][2]]);
        let dist = (0..3)
            .map(|i| {
                let (a, b) = (corners[i], corners[(i + 1) % 3]);
                let ab = [b[0] - a[0], b[1] - a[1]];
                let t = if ab[0] * ab[0] + ab[1] * ab[1] > 0.0 {
                    (((point[0] - a[0]) * ab[0] + (point[1] - a[1]) * ab[1])
                        / (ab[0] * ab[0] + ab[1] * ab[1]))
                        .clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let near = [a[0] + ab[0] * t, a[1] + ab[1] * t];
                (point[0] - near[0]).hypot(point[1] - near[1])
            })
            .fold(f32::INFINITY, f32::min);
        if dist <= reach {
            return true;
        }
        // Inside the projection, not just near its edges.
        let sign = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
            (a[0] - c[0]) * (b[1] - c[1]) - (b[0] - c[0]) * (a[1] - c[1])
        };
        let d = [
            sign(point, corners[0], corners[1]),
            sign(point, corners[1], corners[2]),
            sign(point, corners[2], corners[0]),
        ];
        let inside = d.iter().all(|&v| v >= 0.0) || d.iter().all(|&v| v <= 0.0);
        inside && dist < f32::INFINITY
    }

    #[test]
    fn a_way_runs_from_outside_to_the_middle() {
        let mesh = row_mesh::<Hedge>(MAZE, SIZE, 0, 710);
        let step = 0.25;
        let reach = 0.18;
        // A grid over the box plus a margin outside it, cells about 0.25 m.
        let (n, origin) = (36usize, -4.5f32);
        let cell = |i: usize, j: usize| {
            [
                origin + (i as f32 + 0.5) * step,
                origin + (j as f32 + 0.5) * step,
            ]
        };
        let mut open: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
        for i in 0..n {
            for j in 0..n {
                let c = cell(i, j);
                if !mesh
                    .triangles
                    .iter()
                    .any(|(tri, _)| covered(c, *tri, reach))
                {
                    open.insert((
                        i32::try_from(i).unwrap_or(i32::MAX),
                        i32::try_from(j).unwrap_or(i32::MAX),
                    ));
                }
            }
        }
        let limit = i32::try_from(n).unwrap_or(i32::MAX);
        let mut seen: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
        let mut stack = vec![(0, 0)];
        seen.insert((0, 0));
        while let Some((i, j)) = stack.pop() {
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = (i + di, j + dj);
                if next.0 < 0 || next.1 < 0 || next.0 >= limit || next.1 >= limit {
                    continue;
                }
                if open.contains(&next) && seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        let near_middle = seen.iter().any(|&(i, j)| {
            let c = cell(
                usize::try_from(i).unwrap_or(0),
                usize::try_from(j).unwrap_or(0),
            );
            c[0].hypot(c[1]) < 0.75
        });
        assert!(near_middle, "no open way from outside to the middle");
    }

    #[test]
    fn the_row_budget_draws_the_same_as_a_huge_budget() {
        assert_eq!(
            row_mesh::<Hedge>(MAZE, SIZE, 0, 710).triangles.len(),
            row_mesh::<Hedge>(MAZE, SIZE, 0, 100_000).triangles.len(),
            "the design grows past its row budget"
        );
    }
}
