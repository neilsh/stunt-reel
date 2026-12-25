//! A row of trees: overlapping crowns over a shared bare base.

use core::f32::consts::PI;

use super::{Run, Tones};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, ball, prism};

/// A row along `run`, or along the box's longer side, of at most `lobes` main crowns (smaller
/// ones fill between them) over a `bare` share of bare trunk.
pub(super) fn build(
    m: &mut Model,
    b: &mut Budget,
    bounds: Box3,
    t: &Tones,
    bare: f32,
    lobes: u8,
    run: Option<Run>,
) {
    let size = bounds.size();
    let [w, h, l] = size;
    if w <= 0.0 || h <= 0.0 || l <= 0.0 {
        return;
    }
    let y0 = bounds.min()[1];
    let mirror = matches!(run, Some(Run::Antidiagonal));

    // Crown width, the line's end centres and its direction.
    let (crown_width, start, end): (f32, [f32; 2], [f32; 2]) = match run {
        Some(Run::Diagonal | Run::Antidiagonal) => {
            let cw = 0.32 * w.min(l);
            let half = [cw / 2.0, cw / 2.0];
            let first = if mirror {
                [-w / 2.0 + half[0], l / 2.0 - half[1]]
            } else {
                [-w / 2.0 + half[0], -l / 2.0 + half[1]]
            };
            let last = [-first[0], -first[1]];
            (cw, first, last)
        }
        None if w >= l => {
            let cw = l.min(0.9 * h);
            let half = (cw / 2.0).min(w / 2.0);
            (cw, [-w / 2.0 + half, 0.0], [w / 2.0 - half, 0.0])
        }
        None => {
            let cw = w.min(0.9 * h);
            let half = (cw / 2.0).min(l / 2.0);
            (cw, [0.0, -l / 2.0 + half], [0.0, l / 2.0 - half])
        }
    };
    if crown_width <= 0.0 {
        return;
    }
    let half_crown = crown_width / 2.0;
    let span = [end[0] - start[0], end[1] - start[1]];
    let distance = span[0].hypot(span[1]);
    // Across the line, taken so an antidiagonal mirrors a diagonal.
    let direction = if distance > 1e-4 {
        [span[0] / distance, span[1] / distance]
    } else {
        [1.0, 0.0]
    };
    let across = if mirror {
        [-direction[1], direction[0]]
    } else {
        [direction[1], -direction[0]]
    };

    // Crown count: about 0.65 crown widths between centres, `lobes` at most.
    let max_intervals = usize::from(lobes.saturating_sub(1)).max(1);
    let spacing = 0.65 * crown_width;
    let mut intervals = 1usize;
    while intervals < max_intervals && (intervals as f32 + 0.5) * spacing < distance {
        intervals += 1;
    }
    let count = if lobes <= 1 || distance <= 1e-4 {
        1
    } else {
        intervals + 1
    };

    // Each crown's centre and height band, drawn in line order.
    let mut shape = Rng::new(t.seed, "row-shape");
    let mut crowns: Vec<Crown> = Vec::with_capacity(count);
    for k in 0..count {
        let f = if count == 1 {
            0.5
        } else {
            k as f32 / (count - 1) as f32
        };
        let centre = [start[0] + span[0] * f, start[1] + span[1] * f];
        let mut top = shape.range(0.82, 0.98);
        if k == 0 {
            top = top.max(0.88);
        }
        if k + 1 == count && count > 1 {
            top = 1.0;
        }
        if count == 1 {
            top = 1.0;
        }
        let bottom = (bare + shape.range(-0.03, 0.04)).clamp(0.0, (top - 0.25).max(0.0));
        crowns.push(Crown {
            centre,
            bottom,
            top,
        });
    }

    let mut lumps = Rng::new(t.seed, "row-lumps");
    let leaf_colour = |k: usize, t: &Tones| {
        let base = t.leaf(u32::try_from(k).unwrap_or(0));
        if k % 2 == 1 { base.darker(0.2) } else { base }
    };

    // 1 and 2: the end crowns first, then those between.
    let mut order: Vec<usize> = Vec::with_capacity(count);
    order.push(0);
    if count > 1 {
        order.push(count - 1);
        order.extend(1..count - 1);
    }
    for &k in &order {
        let Some(crown) = crowns.get(k) else {
            continue;
        };
        let centre = [
            crown.centre[0],
            y0 + f32::midpoint(crown.bottom, crown.top) * h,
            crown.centre[1],
        ];
        let half = [
            half_crown,
            ((crown.top - crown.bottom) / 2.0 * h).max(1e-3),
            half_crown,
        ];
        let solid = crown_ball(centre, half, BallTier::Ico, &mut lumps, mirror);
        // A trunk's triangles are held back, so a short budget still stands the row.
        if b.left() < BallTier::Ico.tris() + TRUNK_TRIS {
            continue;
        }
        m.try_add_solid(
            b,
            solid,
            leaf_colour(k, t),
            Look::Canopy(Canopy::new(centre, half)),
        );
    }

    // 3: a short tapered trunk under each crown, up into it.
    let mut trunk_phase = Rng::new(t.seed, "row-trunk");
    let trunk_half = 0.09 * crown_width;
    for crown in &crowns {
        let top = y0 + (crown.bottom + 0.35 * (crown.top - crown.bottom)) * h;
        let phase = PI / 4.0 + trunk_phase.range(-0.4, 0.4);
        let centre_build = build_centre(crown.centre, mirror);
        let lo = [
            centre_build[0] - trunk_half,
            y0,
            centre_build[1] - trunk_half,
        ];
        let hi = [
            centre_build[0] + trunk_half,
            top,
            centre_build[1] + trunk_half,
        ];
        let solid = prism(PrismSpec {
            sides: 4,
            top_radius: 0.6,
            phase_radians: phase,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Open,
        })
        .fit(lo, hi);
        let solid = if mirror {
            solid.reflect(Axis::Z)
        } else {
            solid
        };
        m.try_add_solid(b, solid, t.bark(), Look::Flat);
    }

    // 4: one low bare ridge under the whole line.
    if count > 1 && distance > 1e-4 {
        let start_build = build_centre(start, mirror);
        let end_build = build_centre(end, mirror);
        let build_span = [end_build[0] - start_build[0], end_build[1] - start_build[1]];
        let build_len = build_span[0].hypot(build_span[1]);
        if build_len > 1e-4 {
            let build_dir = [build_span[0] / build_len, build_span[1] / build_len];
            let build_across = [build_dir[1], -build_dir[0]];
            let base_half = crown_width / 6.0;
            let top_half = base_half * 0.55;
            let base_top = y0 + 0.07 * h;
            let ring = |centre: [f32; 2]| {
                [
                    [
                        centre[0] - build_across[0] * base_half,
                        y0,
                        centre[1] - build_across[1] * base_half,
                    ],
                    [
                        centre[0] + build_across[0] * base_half,
                        y0,
                        centre[1] + build_across[1] * base_half,
                    ],
                    [
                        centre[0] + build_across[0] * top_half,
                        base_top,
                        centre[1] + build_across[1] * top_half,
                    ],
                    [
                        centre[0] - build_across[0] * top_half,
                        base_top,
                        centre[1] - build_across[1] * top_half,
                    ],
                ]
                .to_vec()
            };
            if let Ok(solid) = Solid::loft(
                &[ring(start_build), ring(end_build)],
                Caps::Both,
                SideShading::Faceted,
            ) {
                let solid = if mirror {
                    solid.reflect(Axis::Z)
                } else {
                    solid
                };
                m.try_add_solid(b, solid, t.bark().darker(0.2), Look::Flat);
            }
        }
    }

    // 5: smaller, lower crowns between neighbours, stepped to alternate sides.
    if count > 1 {
        let mean_height = crowns.iter().map(|c| c.top - c.bottom).sum::<f32>() / count as f32;
        let mut extra_rng = Rng::new(t.seed, "row-extra");
        let extra_width = 0.62 * crown_width;
        let extra_half = extra_width / 2.0;
        for gap in 0..count - 1 {
            let (Some(left), Some(right)) = (crowns.get(gap), crowns.get(gap + 1)) else {
                continue;
            };
            let side = if gap % 2 == 0 { 1.0 } else { -1.0 };
            // A straight row's side crowns touch the box's long faces, so the row is as deep
            // as its box.
            let offset = side
                * match run {
                    None => (w.min(l) / 2.0 - extra_half).max(0.0),
                    Some(_) => 0.30 * crown_width,
                };
            let mid = [
                f32::midpoint(left.centre[0], right.centre[0]),
                f32::midpoint(left.centre[1], right.centre[1]),
            ];
            let lo_x = -w / 2.0 + extra_half;
            let hi_x = w / 2.0 - extra_half;
            let lo_z = -l / 2.0 + extra_half;
            let hi_z = l / 2.0 - extra_half;
            let cx = (mid[0] + across[0] * offset).clamp(lo_x.min(hi_x), lo_x.max(hi_x));
            let cz = (mid[1] + across[1] * offset).clamp(lo_z.min(hi_z), lo_z.max(hi_z));
            let mut bottom = bare + extra_rng.range(0.04, 0.10) * (1.0 - bare);
            let mut top = bottom + mean_height * extra_rng.range(0.55, 0.65);
            if top > 0.9 {
                top = 0.9;
            }
            if top < bottom + 0.15 {
                bottom = (top - 0.15).max(0.0);
            }
            let centre = [cx, y0 + f32::midpoint(bottom, top) * h, cz];
            let half = [extra_half, ((top - bottom) / 2.0 * h).max(1e-3), extra_half];
            let solid = crown_ball(centre, half, BallTier::Ring, &mut lumps, mirror);
            let colour = leaf_colour(50 + gap, t);
            m.try_add_solid(b, solid, colour, Look::Canopy(Canopy::new(centre, half)));
        }
    }
}

/// A trunk's triangles: four sides, open below.
const TRUNK_TRIS: u32 = 10;

/// One crown in line order: its `(x, z)` centre and height band as shares of the box height.
struct Crown {
    centre: [f32; 2],
    bottom: f32,
    top: f32,
}

/// The centre to build at before any mirroring reflection.
fn build_centre(centre: [f32; 2], mirror: bool) -> [f32; 2] {
    if mirror {
        [centre[0], -centre[1]]
    } else {
        centre
    }
}

/// A lumpy ball filling the cell at `centre` with half sizes `half`; built mirrored and
/// reflected back when `mirror`, so an antidiagonal is a diagonal's mirror image.
fn crown_ball(
    centre: [f32; 3],
    half: [f32; 3],
    tier: BallTier,
    lumps: &mut Rng,
    mirror: bool,
) -> Solid {
    let build_z = if mirror { -centre[2] } else { centre[2] };
    let lo = [centre[0] - half[0], centre[1] - half[1], build_z - half[2]];
    let hi = [centre[0] + half[0], centre[1] + half[1], build_z + half[2]];
    let solid = ball(tier).lumpy(lumps, super::LUMP).fit(lo, hi);
    if mirror {
        solid.reflect(Axis::Z)
    } else {
        solid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::build_row;
    use crate::testing::toml_row;

    const DIAGONAL: &str = r##"{ species = "row", leaf = "#4c6a1e", run = "diagonal" }"##;
    const ANTIDIAGONAL: &str = r##"{ species = "row", leaf = "#4c6a1e", run = "antidiagonal" }"##;
    const STRAIGHT: &str = r##"{ species = "row", leaf = "#4c6a1e" }"##;
    const SIZE: [f32; 3] = [10.8, 4.7, 10.9];

    #[test]
    fn budget_367_holds_every_piece() {
        let site = Site {
            size: SIZE,
            seed: 5,
            budget: 367,
        };
        let at_budget = build_row("tree", toml_row(DIAGONAL), &site).unwrap();
        let rich_site = Site {
            budget: 10000,
            ..site
        };
        let rich = build_row("tree", toml_row(DIAGONAL), &rich_site).unwrap();
        assert!(
            at_budget.triangles.len() <= 367,
            "{} triangles over budget 367",
            at_budget.triangles.len()
        );
        assert_eq!(
            at_budget.triangles.len(),
            rich.triangles.len(),
            "every piece already fits at the real budget"
        );
    }

    #[test]
    fn a_diagonal_row_hugs_its_line() {
        let site = Site {
            size: SIZE,
            seed: 5,
            budget: 367,
        };
        let built = build_row("tree", toml_row(DIAGONAL), &site).unwrap();
        let [w, _, l] = SIZE;
        let crown_width = 0.32 * w.min(l);
        let line = [w, l];
        let line_len = line[0].hypot(line[1]);
        let from = [-w / 2.0, -l / 2.0];
        for tri in &built.triangles {
            for p in tri.0 {
                let rel = [p[0] - from[0], p[2] - from[1]];
                let dist = (rel[0] * line[1] - rel[1] * line[0]).abs() / line_len;
                assert!(
                    dist <= crown_width * 1.001,
                    "{p:?} is {dist} from the diagonal, over one crown width {crown_width}"
                );
            }
        }
    }

    #[test]
    fn an_antidiagonal_mirrors_the_diagonal() {
        let build = |row: &str| {
            let site = Site {
                size: SIZE,
                seed: 5,
                budget: 10000,
            };
            build_row("tree", toml_row(row), &site).unwrap()
        };
        let diagonal = build(DIAGONAL);
        let antidiagonal = build(ANTIDIAGONAL);
        let mut mirrored: Vec<[f32; 3]> = diagonal
            .triangles
            .iter()
            .flat_map(|tri| tri.0.iter().map(|p| [p[0], p[1], -p[2]]))
            .collect();
        let mut actual: Vec<[f32; 3]> = antidiagonal
            .triangles
            .iter()
            .flat_map(|tri| tri.0.iter().copied())
            .collect();
        assert_eq!(
            mirrored.len(),
            actual.len(),
            "same pieces on both diagonals"
        );
        let key = |a: &[f32; 3], b: &[f32; 3]| {
            a[0].total_cmp(&b[0])
                .then_with(|| a[1].total_cmp(&b[1]))
                .then_with(|| a[2].total_cmp(&b[2]))
        };
        mirrored.sort_by(key);
        actual.sort_by(key);
        for (want, got) in mirrored.iter().zip(actual.iter()) {
            assert!(
                (want[0] - got[0]).abs() < 1e-3
                    && (want[1] - got[1]).abs() < 1e-3
                    && (want[2] - got[2]).abs() < 1e-3,
                "mirror {want:?} vs {got:?}"
            );
        }
    }

    #[test]
    fn a_straight_row_runs_along_the_longer_side() {
        for size in [
            [9.3, 4.9, 5.4],
            [16.0, 5.0, 2.9],
            [5.4, 4.9, 9.3],
            [2.9, 5.0, 16.0],
        ] {
            let site = Site {
                size,
                seed: 5,
                budget: 700,
            };
            let built = build_row("tree", toml_row(STRAIGHT), &site).unwrap();
            let along_x = size[0] >= size[2];
            let (along, across) = if along_x { (0, 2) } else { (2, 0) };
            let mut lo = [f32::INFINITY, f32::INFINITY];
            let mut hi = [f32::NEG_INFINITY, f32::NEG_INFINITY];
            for tri in &built.triangles {
                for p in tri.0 {
                    if p[1] > 0.5 * size[1] {
                        lo[0] = lo[0].min(p[along]);
                        hi[0] = hi[0].max(p[along]);
                        lo[1] = lo[1].min(p[across]);
                        hi[1] = hi[1].max(p[across]);
                    }
                }
            }
            let along_span = hi[0] - lo[0];
            let across_span = hi[1] - lo[1];
            assert!(
                along_span > across_span,
                "{size:?}: crowns span {along_span} along, {across_span} across"
            );
            assert!(
                (along_span - size[along]).abs() < 0.05 * size[along],
                "{size:?}: crowns reach {along_span} of {} along the longer side",
                size[along]
            );
        }
    }
}
