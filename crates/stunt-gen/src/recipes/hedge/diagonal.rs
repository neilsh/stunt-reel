//! A thin clipped hedge from corner to corner of its box, with a bush beside it.

use crate::model::Canopy;
use crate::prelude::*;
use crate::recipes::hedge::{END_TRIS, SEGMENT_TRIS, arm_parts, parts_model};
use crate::recipes::tree::Run;
use crate::solid::ball;

/// The hedge's thickness in metres, at most this share of the box's narrower side.
const THICK_M: f32 = 1.4;
const THICK_SHARE: f32 = 0.06;
/// The hedge's height in metres, at most the box's height.
const HEIGHT_M: f32 = 4.0;
/// The metres of run one segment aims at, so a long run stays coarse but whole.
const SEGMENT_M: f32 = 4.0;
/// The most segments the run takes, so the design fits a tight row budget at any box size.
const MAX_SEGMENTS: f32 = 12.0;
/// The bush's width, as a share of the box's narrower side.
const BUSH_SHARE: f32 = 0.2;
/// The bush's tier: the cheapest ball that still reads round.
const BUSH_TIER: BallTier = BallTier::Ico;

/// Draws the hedge along `run`, and the bush by the side `bush` names.
pub(super) fn build(
    m: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    run: Run,
    bush: Option<Side>,
    site: &Site,
) {
    let size = bounds.size();
    let [width, height, length] = size;
    if width <= 0.0 || height <= 0.0 || length <= 0.0 {
        return;
    }
    let narrow = width.min(length);
    let floor = bounds.min()[1];
    let thick = THICK_M.min(THICK_SHARE * narrow);
    let hedge_height = HEIGHT_M.min(height);
    let run_len = width.hypot(length);
    let centre = [
        bounds.min()[0] + width / 2.0,
        bounds.min()[2] + length / 2.0,
    ];
    let (from, to) = match run {
        Run::Diagonal => (
            [bounds.min()[0], bounds.min()[2]],
            [bounds.max()[0], bounds.max()[2]],
        ),
        Run::Antidiagonal => (
            [bounds.min()[0], bounds.max()[2]],
            [bounds.max()[0], bounds.min()[2]],
        ),
    };
    let dir = [(to[0] - from[0]) / run_len, (to[1] - from[1]) / run_len];

    // The whole run first, coarser if it must, reserving the bush's triangles when one is named.
    let bush_tris = if bush.is_some() { BUSH_TIER.tris() } else { 0 };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 1..=12"
    )]
    let desired = (run_len / SEGMENT_M).ceil().clamp(1.0, MAX_SEGMENTS) as u32;
    let affordable = budget
        .left()
        .saturating_sub(bush_tris)
        .saturating_sub(END_TRIS)
        / SEGMENT_TRIS;
    let mut segments = desired.min(affordable);
    if segments == 0 && budget.left() >= SEGMENT_TRIS + END_TRIS {
        segments = 1;
    }
    if segments > 0 {
        let mut rng = site.rng("leaves");
        let a = [-run_len / 2.0, 0.0, -thick / 2.0];
        let b = [run_len / 2.0, hedge_height, thick / 2.0];
        let (mut verts, faces) = arm_parts(a, b, false, segments, &mut rng);
        // A proper rotation into place, then clipped to the box so the ends reach the corners
        // without a vertex outside it.
        let across = [-dir[1], dir[0]];
        for v in &mut verts {
            let x = centre[0] + dir[0] * v[0] + across[0] * v[2];
            let z = centre[1] + dir[1] * v[0] + across[1] * v[2];
            v[0] = x.clamp(bounds.min()[0], bounds.max()[0]);
            v[1] += floor;
            v[2] = z.clamp(bounds.min()[2], bounds.max()[2]);
        }
        let hedge = parts_model(&verts, faces, &mut rng);
        m.try_add(budget, hedge);
    }

    let Some(side) = bush else {
        return;
    };
    let [u, v] = bush_uv(run, side);
    let bush_centre = [bounds.min()[0] + u * width, bounds.min()[2] + v * length];
    let bush_w = BUSH_SHARE * narrow;
    let lo = [
        bush_centre[0] - bush_w / 2.0,
        floor,
        bush_centre[1] - bush_w / 2.0,
    ];
    let hi = [
        bush_centre[0] + bush_w / 2.0,
        floor + height,
        bush_centre[1] + bush_w / 2.0,
    ];
    let mut rng = site.rng("bush");
    let solid = ball(BUSH_TIER).lumpy(&mut rng, 0.12).fit(lo, hi);
    let half = [bush_w / 2.0, height / 2.0, bush_w / 2.0];
    let dome = Canopy::new([bush_centre[0], floor + half[1], bush_centre[1]], half);
    m.try_add_solid(budget, solid, swatch::FOLIAGE, Look::Canopy(dome));
}

/// The bush centre as shares of the box along `x` (`u`) and `z` (`v`) from the `-x -z` corner.
/// An antidiagonal mirrors `v`; its `n` and `s` entries swap sides under that mirror, so they
/// take each other's entry to stay by the side named.
fn bush_uv(run: Run, side: Side) -> [f32; 2] {
    let table = match side {
        Side::W => [0.14, 0.62],
        Side::E => [0.86, 0.38],
        Side::N => [0.38, 0.86],
        Side::S => [0.62, 0.14],
    };
    match run {
        Run::Diagonal => table,
        Run::Antidiagonal => {
            let base = match side {
                Side::N => [0.62, 0.14],
                Side::S => [0.38, 0.86],
                Side::W | Side::E => table,
            };
            [base[0], 1.0 - base[1]]
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::recipes::hedge::Hedge;
    use crate::testing::row_mesh;
    use stunt_core::world::OpenModelMesh;

    const DIAGONAL_W: &str = r#"{ kind = "diagonal", bush = "w" }"#;
    const ANTIDIAGONAL_N: &str = r#"{ kind = "diagonal", run = "antidiagonal", bush = "n" }"#;

    fn mesh(row: &str, size: [f32; 3], budget: u32) -> OpenModelMesh {
        row_mesh::<Hedge>(row, size, 0, budget)
    }

    /// The distance from `p` to the run's line across `size`, and the nearest corner's name.
    fn line_distance(p: [f32; 3], size: [f32; 3]) -> f32 {
        let [w, _, l] = size;
        let rel = [p[0] + w / 2.0, p[2] + l / 2.0];
        (rel[0] * l - rel[1] * w).abs() / w.hypot(l)
    }

    #[test]
    fn the_hedge_reaches_both_corners_at_every_budget() {
        for size in [[32.0, 4.0, 32.0], [128.0, 5.5, 128.0]] {
            let [w, _, l] = size;
            let corners = [[-w / 2.0, -l / 2.0], [w / 2.0, l / 2.0]];
            for budget in [60, 120, 200] {
                let built = mesh(DIAGONAL_W, size, budget);
                for corner in corners {
                    let reached = built.triangles.iter().any(|(tri, _)| {
                        tri.iter()
                            .any(|p| (p[0] - corner[0]).hypot(p[2] - corner[1]) < 1.0)
                    });
                    assert!(reached, "budget {budget} on {size:?} misses {corner:?}");
                }
                for (tri, _) in &built.triangles {
                    for p in tri {
                        assert!(
                            p[0].abs() <= w / 2.0 + 1e-4 && p[2].abs() <= l / 2.0 + 1e-4,
                            "budget {budget} on {size:?} puts {p:?} outside the box"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_bush_stands_beside_the_hedge_from_budget_120() {
        for size in [[32.0, 4.0, 32.0], [128.0, 5.5, 128.0]] {
            let [w, h, l] = size;
            let centre = [-w / 2.0 + 0.14 * w, h, -l / 2.0 + 0.62 * l];
            for budget in [120, 200] {
                let built = mesh(DIAGONAL_W, size, budget);
                // The bush's vertices are the ones far from the run; their centre is the
                // named spot and their top is the box height.
                let bush: Vec<[f32; 3]> = built
                    .triangles
                    .iter()
                    .flat_map(|(tri, _)| tri.iter().copied())
                    .filter(|p| line_distance(*p, size) > 2.0)
                    .collect();
                assert!(
                    !bush.is_empty(),
                    "budget {budget} on {size:?} draws no bush"
                );
                let n = bush.len() as f32;
                let mid = [0, 1, 2].map(|a| bush.iter().map(|p| p[a]).sum::<f32>() / n);
                assert!(
                    (mid[0] - centre[0]).hypot(mid[2] - centre[2]) < 0.06 * w.min(l),
                    "budget {budget} on {size:?}: bush centre {mid:?}, want {centre:?}"
                );
                let top = bush.iter().map(|p| p[1]).fold(0.0f32, f32::max);
                assert!(
                    (top - h).abs() < 1e-3,
                    "budget {budget} on {size:?}: bush top {top}, box height {h}"
                );
            }
        }
    }

    #[test]
    fn the_hedge_is_thin_and_capped_in_height() {
        let size = [128.0, 5.5, 128.0];
        let bush_centre = [-64.0 + 0.14 * 128.0, -64.0 + 0.62 * 128.0];
        let built = mesh(DIAGONAL_W, size, 200);
        for (tri, _) in &built.triangles {
            for p in tri {
                let far_from_bush =
                    (p[0] - bush_centre[0]).hypot(p[2] - bush_centre[1]) > 0.2 * 128.0;
                if far_from_bush {
                    assert!(
                        line_distance(*p, size) <= 0.7 + 1e-3,
                        "{p:?} is more than 0.7 m from the run"
                    );
                    assert!(p[1] <= 4.0 + 1e-3, "hedge vertex {p:?} above 4 m");
                }
            }
        }
    }

    #[test]
    fn an_antidiagonal_bush_stays_by_its_named_side() {
        let size = [32.0, 4.0, 32.0];
        let [w, _, l] = size;
        for side in ["w", "e", "n", "s"] {
            let row = format!(r#"{{ kind = "diagonal", run = "antidiagonal", bush = "{side}" }}"#);
            let built = mesh(&row, size, 200);
            let bush: Vec<[f32; 3]> = built
                .triangles
                .iter()
                .flat_map(|(tri, _)| tri.iter().copied())
                .filter(|p| {
                    let rel = [p[0] + w / 2.0, p[2] - l / 2.0];
                    // Distance to the antidiagonal, from its (-x, +z) corner.
                    (rel[0] * l + rel[1] * w).abs() / w.hypot(l) > 2.0
                })
                .collect();
            assert!(!bush.is_empty(), "side {side}: no bush vertices");
            let n = bush.len() as f32;
            let centre = [0, 1, 2].map(|a| bush.iter().map(|p| p[a]).sum::<f32>() / n);
            let by_side = match side {
                "w" => centre[0] < -0.25 * w,
                "e" => centre[0] > 0.25 * w,
                "n" => centre[2] > 0.25 * l,
                _ => centre[2] < -0.25 * l,
            };
            assert!(by_side, "side {side}: bush centre {centre:?}");
            for p in &bush {
                let rel = [p[0] + w / 2.0, p[2] - l / 2.0];
                let dist = (rel[0] * l + rel[1] * w).abs() / w.hypot(l);
                assert!(
                    dist > 3.9,
                    "side {side}: bush vertex {p:?} touches the hedge"
                );
            }
        }
        let built = mesh(ANTIDIAGONAL_N, size, 200);
        for corner in [[-w / 2.0, l / 2.0], [w / 2.0, -l / 2.0]] {
            let reached = built.triangles.iter().any(|(tri, _)| {
                tri.iter()
                    .any(|p| (p[0] - corner[0]).hypot(p[2] - corner[1]) < 1.0)
            });
            assert!(reached, "the antidiagonal misses {corner:?}");
        }
    }

    #[test]
    fn the_row_budget_draws_the_same_as_a_huge_budget() {
        for size in [[32.0, 4.0, 32.0], [128.0, 5.5, 128.0]] {
            assert_eq!(
                mesh(DIAGONAL_W, size, 200).triangles.len(),
                mesh(DIAGONAL_W, size, 100_000).triangles.len(),
                "{size:?}: the design grows past its row budget"
            );
        }
    }
}
