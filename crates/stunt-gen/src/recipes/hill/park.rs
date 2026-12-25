//! A square of park: grass banks with trees, a marked sports square and a paved rim.

use crate::parts::rock::{prism, surface};
use crate::prelude::*;

/// The box height the brief's metre heights are shares of.
const DESIGN_H: f32 = 7.94;
/// Flat lawn grass (#3f6d27); local, picked by eye like the two bank greens.
const LAWN: Colour = Colour::hex(0x3f_6d_27);
/// Grass of the west bank, lighter so its facets read apart.
const WEST_BANK: Colour = Colour::hex(0x52_78_2a);
/// Grass of the south bank, darker than the lawn.
const SOUTH_BANK: Colour = Colour::hex(0x30_56_1c);
/// Grey paving (#a89890) for the rim; local, the island palette draws it the blue-grey of our roads.
const PAVE: Colour = Colour::hex(0xa8_98_90);
/// Pale-yellow parking stripes (#d8c070) on the paving.
const STRIPE: Colour = Colour::hex(0xd8_c0_70);
/// Brown dirt (#8a6a48) of the sports square.
const DIRT_SQUARE: Colour = Colour::hex(0x8a_6a_48);
/// Pale tan (#b89a6a) of the footpath.
const PATH: Colour = Colour::hex(0xb8_9a_6a);
/// Red-brown (#9a4030) blooms at the middle of the flower bed.
const BLOOM: Colour = Colour::hex(0x9a_40_30);
/// Dark blue (#1f3f7a) of the goal frame, not pure black.
const GOAL_BLUE: Colour = Colour::hex(0x1f_3f_7a);
/// The flat lawn height in metres, lifted clear of the terrain under it.
const FLAT_M: f32 = 0.08;

/// The point at plan shares `[p, q]` and height share `h` in box `b`.
fn at(b: Box3, p: f32, q: f32, h: f32) -> [f32; 3] {
    b.point_at([1.0 - p, h, q])
}

/// `metres` at the design height as a share of the box height.
fn share(metres: f32) -> f32 {
    metres / DESIGN_H
}

/// Linear interpolation over `[x, y]` breakpoints sorted by `x`, clamped at the ends.
fn interp(points: &[[f32; 2]], x: f32) -> f32 {
    let mut prev = points.first().copied().unwrap_or([0.0, 0.0]);
    for &next in points.iter().skip(1) {
        if x <= next[0] {
            let t = if next[0] > prev[0] {
                ((x - prev[0]) / (next[0] - prev[0])).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return prev[1] + (next[1] - prev[1]) * t;
        }
        prev = next;
    }
    prev[1]
}

/// The bank height in metres at a cross-bank share: 0 on the outer foot at 0, the ridge at
/// 0.17, then down the lawn slope to the flat at 0.83.
fn bank(cross: f32, ridge_m: f32) -> f32 {
    if cross < 0.17 {
        ridge_m * (cross / 0.17)
    } else if cross < 0.83 {
        FLAT_M + (ridge_m - FLAT_M) * ((0.83 - cross) / 0.66)
    } else {
        FLAT_M
    }
}

/// The ground height share at `[p, q]`: the higher of the west bank (ridge at `p = 0.17`,
/// its height varying with `q`) and the south bank (ridge at `q = 0.17`, its height varying
/// with `p`), over the flat lawn.
fn ground_share(p: f32, q: f32) -> f32 {
    let west_ridge = interp(
        &[[0.17, 2.3], [0.34, 1.8], [0.6, 1.3], [0.95, 1.2]],
        q.clamp(0.0, 1.0),
    );
    let south_ridge = interp(
        &[
            [0.17, 2.3],
            [0.36, 1.6],
            [0.6, 1.0],
            [0.83, 0.6],
            [0.95, 0.3],
        ],
        p.clamp(0.0, 1.0),
    );
    let h_m = bank(p, west_ridge).max(bank(q, south_ridge));
    (h_m / DESIGN_H).clamp(0.0, 1.0)
}

/// The plan ring of the rectangle `p0..p1` by `q0..q1`.
fn rect([p0, q0, p1, q1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[p0, q0], [p1, q0], [p1, q1], [p0, q1]]
}

/// The grass ground: a fixed grid over the banks and lawn, reaching every box side and the
/// h = 0 foot at the low corner, each bank face in its own green.
fn grass(b: Box3, site: &Site) -> Model {
    // Symmetric and the same both ways, so both plan diagonals run through nodes and the
    // bank colours meet on straight edges.
    const P: &[f32] = &[
        0.0, 0.08, 0.17, 0.28, 0.36, 0.5, 0.64, 0.72, 0.83, 0.92, 1.0,
    ];
    const Q: &[f32] = P;
    let mut points: Vec<[f32; 3]> = Vec::new();
    for &q in Q {
        for &p in P {
            points.push([p, q, ground_share(p, q)]);
        }
    }
    let fixed: Vec<usize> = (0..points.len()).collect();
    let cols = P.len();
    let mut tris: Vec<[usize; 3]> = Vec::new();
    for r in 0..Q.len() - 1 {
        for c in 0..cols - 1 {
            let (a, bq, cq, d) = (
                r * cols + c,
                r * cols + c + 1,
                (r + 1) * cols + c + 1,
                (r + 1) * cols + c,
            );
            if r + c == cols - 2 {
                // Split along q = 1 - p.
                tris.push([a, bq, d]);
                tris.push([bq, cq, d]);
            } else {
                tris.push([a, bq, cq]);
                tris.push([a, cq, d]);
            }
        }
    }
    let mut rng = site.rng("park-grass");
    let solid = surface(b, &points, &tris, 0, &fixed, &mut rng);
    let mut child = Model::new();
    // One green per bank face, so the slopes read apart; walls take their slope's green.
    let colours: Vec<[u8; 3]> = solid
        .faces
        .iter()
        .map(|&face| {
            let corners = solid.corners(face);
            let mean = |a: usize| corners.iter().filter_map(|c| c.get(a)).sum::<f32>() / 3.0;
            let p = 0.5 - mean(0) / b.width().max(f32::MIN_POSITIVE);
            let q = 0.5 + mean(2) / b.length().max(f32::MIN_POSITIVE);
            // The west bank's outer face and the triangle of its inner face are the light
            // green, the south bank's outer face the dark one, and the rest is lawn.
            if q < 0.17 && q < p {
                SOUTH_BANK.0
            } else if p < 0.17 || (p < 0.5 && q > p && q < 1.0 - p) {
                WEST_BANK.0
            } else {
                LAWN.0
            }
        })
        .collect();
    child.add_painted(solid, colours, Look::Flat);
    child
}

/// A conifer at `[p, q]` standing on the ground: a brown trunk and three dark-green cones,
/// its tip at height share `tip_share`, its base cone `radius_m * fit_scale` wide.
fn conifer(
    b: Box3,
    p: f32,
    q: f32,
    tip_share: f32,
    radius_m: f32,
    budget: &mut Budget,
    m: &mut Model,
) {
    let s = super::fit_scale(b, [29.0, 29.0]);
    let base = at(b, p, q, ground_share(p, q));
    let tip_y = b.min()[1] + tip_share.clamp(0.0, 1.0) * b.height();
    let total = (tip_y - base[1]).max(0.05 * b.height());
    let radius = (radius_m * s).max(1e-4);
    let trunk =
        Solid::cylinder(radius * 0.14, total * 0.25, 5).translate([base[0], base[1], base[2]]);
    m.try_add_solid(budget, trunk, swatch::TRUNK, Look::Flat);
    for (bottom, top, shrink) in [(0.15, 0.55, 1.0), (0.4, 0.8, 0.72), (0.65, 1.0, 0.45)] {
        let cone = Solid::cone(radius * shrink, 0.0, total * (top - bottom), 5).translate([
            base[0],
            base[1] + total * bottom,
            base[2],
        ]);
        m.try_add_solid(budget, cone, swatch::FOLIAGE_DARK, Look::Flat);
    }
}

/// A long low grey bench over plan rectangle `p0..p1` by `q0..q1`, its top
/// `height_m` (design metres) above the highest ground under it.
fn bench(b: Box3, rect: [f32; 4], height_m: f32, budget: &mut Budget, m: &mut Model) {
    let [p0, q0, p1, q1] = rect;
    let ground_m = [
        ground_share(p0, q0),
        ground_share(p1, q0),
        ground_share(p0, q1),
        ground_share(p1, q1),
        ground_share(f32::midpoint(p0, p1), f32::midpoint(q0, q1)),
    ]
    .into_iter()
    .fold(0.0, f32::max);
    let top = (ground_m + share(height_m)).min(1.0);
    let solid = prism(
        b,
        &[[p0, q0], [p1, q0], [p1, q1], [p0, q1]],
        share(FLAT_M),
        top,
    );
    m.try_add_solid(budget, solid, swatch::GREY.darker(0.15), Look::Flat);
}

/// The park: L-shaped grass banks along the low-`p` and low-`q` sides over a flat lawn, a
/// paved rim along the top and right edges with parking stripes, a round dirt play
/// circle with a goal, a footpath, a flower bed, two benches, and conifers, the tallest reaching the box top.
pub(super) fn draw(site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    // A. Ground.
    let grass_child = grass(b, site);
    if !m.try_add(budget, grass_child) {
        return;
    }
    let shades = [LAWN.0, WEST_BANK.0, SOUTH_BANK.0];
    m.ground(GroundKind::Grass, |c| shades.contains(&c));

    // B. Paved rim: top strip full width, right strip below it down to the bank at q = 0.17.
    for strip in [[0.17, 0.835, 1.0, 1.0], [0.83, 0.17, 1.0, 0.835]] {
        super::mark(b, &rect(strip), PAVE, budget, m);
    }
    m.ground(GroundKind::Tarmac, |c| c == PAVE.0);
    for i in 0..5 {
        let p = 0.22 + 0.14 * i as f32;
        let stripe = [
            [p + 0.02, 0.87],
            [p + 0.032, 0.87],
            [p + 0.032, 0.97],
            [p + 0.02, 0.97],
        ];
        super::mark(b, &stripe, STRIPE, budget, m);
    }
    for i in 0..4 {
        let q = 0.25 + 0.15 * i as f32;
        let stripe = [[0.86, q], [0.97, q], [0.97, q + 0.012], [0.86, q + 0.012]];
        super::mark(b, &stripe, STRIPE, budget, m);
    }

    // C. A sandy path across the lawn, a flower bed, and a round dirt play circle with white
    // marks and a dark-blue goal.
    let path = [[0.22, 0.28], [0.28, 0.22], [0.71, 0.65], [0.65, 0.71]];
    super::mark(b, &path, PATH, budget, m);
    for (radius, colour) in [(0.085, swatch::YELLOW), (0.05, BLOOM)] {
        let bed = super::octagon([0.64, 0.36], [radius, radius], 0.0);
        super::mark(b, &bed, colour, budget, m);
    }
    for (radius, colour) in [
        (0.095, DIRT_SQUARE),
        (0.05, swatch::WHITE),
        (0.035, DIRT_SQUARE),
    ] {
        let circle = super::octagon([0.73, 0.735], [radius, radius], 0.0);
        super::mark(b, &circle, colour, budget, m);
    }
    m.ground(GroundKind::Sand, |c| c == DIRT_SQUARE.0 || c == PATH.0);
    let goal_top = (ground_share(0.75, 0.83) + share(0.9)).min(1.0);
    for p in [0.71, 0.79] {
        let solid = prism(
            b,
            &[
                [p - 0.006, 0.822],
                [p + 0.006, 0.822],
                [p + 0.006, 0.838],
                [p - 0.006, 0.838],
            ],
            ground_share(p, 0.83),
            goal_top,
        );
        m.try_add_solid(budget, solid, GOAL_BLUE, Look::Flat);
    }
    let bar_h = 0.14 * b.height() / DESIGN_H;
    let mid = at(b, 0.75, 0.83, 0.0);
    let bar = Solid::cuboid(0.08 * b.width(), bar_h.max(1e-4), 0.016 * b.length()).translate([
        mid[0],
        b.min()[1] + goal_top * b.height() - bar_h,
        mid[2],
    ]);
    m.try_add_solid(budget, bar, GOAL_BLUE, Look::Flat);
    // Paint, so the blue frame is not taken for water.
    m.ground(GroundKind::Plain, |c| c == GOAL_BLUE.0);

    // D. Benches.
    bench(b, [0.48, 0.805, 0.66, 0.835], 0.45, budget, m);
    bench(b, [0.795, 0.48, 0.825, 0.68], 0.45, budget, m);

    // E. Conifers, tallest first: its tip is exactly the box top.
    conifer(b, 0.2, 0.2, 1.0, 1.3, budget, m);
    conifer(b, 0.2, 0.34, share(5.0), 1.0, budget, m);
    conifer(b, 0.12, 0.55, share(3.0), 0.8, budget, m);
    conifer(b, 0.56, 0.17, share(2.8), 0.8, budget, m);
    conifer(b, 0.08, 0.75, share(1.9), 0.6, budget, m);
    conifer(b, 0.45, 0.1, share(1.8), 0.6, budget, m);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(budget: u32) -> Model {
        let site = Site {
            size: [29.3, 7.94, 29.3],
            seed: 7,
            budget,
        };
        let b = site.box3().expect("a box");
        let mut m = Model::new();
        draw(&site, b, &mut Budget(budget), &mut m);
        m
    }

    #[test]
    fn whole_at_2000_matches_4000_and_fills_the_box() {
        let at_2000 = build(2000);
        let at_4000 = build(4000);
        assert_eq!(at_2000.tris(), at_4000.tris(), "tris at 2000 vs 4000");
        assert!(
            (400..=800).contains(&at_2000.tris()),
            "tris {} outside the aim of 400 to 800",
            at_2000.tris()
        );
        let site = Site {
            size: [29.3, 7.94, 29.3],
            seed: 7,
            budget: 2000,
        };
        let b = site.box3().expect("a box");
        let bounds = at_2000.bounds().expect("bounds");
        for axis in 0..3 {
            assert!(
                (bounds.min()[axis] - b.min()[axis]).abs() < 1e-4,
                "axis {axis} min {} vs {}",
                bounds.min()[axis],
                b.min()[axis]
            );
            assert!(
                (bounds.max()[axis] - b.max()[axis]).abs() < 1e-4,
                "axis {axis} max {} vs {}",
                bounds.max()[axis],
                b.max()[axis]
            );
        }
    }
}
