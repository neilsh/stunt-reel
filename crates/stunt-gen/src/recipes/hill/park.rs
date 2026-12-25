//! A square of park: grass banks with trees, a marked sports square and a paved rim.

use crate::parts::rock::{prism, surface};
use crate::prelude::*;
use crate::solid::facing;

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

/// The ground share at `[p, q]` raised by `metres` of design height, never above the top.
fn raised(p: f32, q: f32, metres: f32) -> f32 {
    (ground_share(p, q) + share(metres)).min(1.0)
}

/// A draped patch over `p0..p1` by `q0..q1`, `lift` design metres above the ground, in an
/// `cols` by `rows` grid of upward quads.
fn rect_patch(b: Box3, rect: [f32; 4], cols: usize, rows: usize, lift: f32) -> Solid {
    let [p0, q0, p1, q1] = rect;
    let mut solid = Solid::default();
    for r in 0..rows {
        for c in 0..cols {
            let cell = |fp: f32, fq: f32| {
                let (p, q) = (p0 + (p1 - p0) * fp, q0 + (q1 - q0) * fq);
                at(b, p, q, raised(p, q, lift))
            };
            let (fp0, fp1) = (c as f32 / cols as f32, (c + 1) as f32 / cols as f32);
            let (fq0, fq1) = (r as f32 / rows as f32, (r + 1) as f32 / rows as f32);
            let quad = [
                cell(fp0, fq0),
                cell(fp1, fq0),
                cell(fp1, fq1),
                cell(fp0, fq1),
            ];
            solid.append(facing(&quad, [0.0, 1.0, 0.0]));
        }
    }
    solid
}

/// A small pale-yellow diagonal parking stripe: the parallelogram through `corners` (plan
/// shares), draped over the paving.
fn stripe(b: Box3, corners: &[[f32; 2]; 4]) -> Solid {
    let quad: Vec<[f32; 3]> = corners
        .iter()
        .map(|&[p, q]| at(b, p, q, raised(p, q, 0.16)))
        .collect();
    facing(&quad, [0.0, 1.0, 0.0])
}

/// A small white disc of plan radius `r` about `[p, q]`, draped over the sports square.
fn spot(b: Box3, p: f32, q: f32, r: f32) -> Solid {
    let centre = at(b, p, q, raised(p, q, 0.16));
    let mut solid = Solid::default();
    for k in 0..8 {
        let a0 = std::f32::consts::TAU * k as f32 / 8.0;
        let a1 = std::f32::consts::TAU * (k + 1) as f32 / 8.0;
        let rim = |a: f32| {
            let (rp, rq) = (p + r * a.cos(), q + r * a.sin());
            at(b, rp, rq, raised(rp, rq, 0.16))
        };
        solid.append(facing(&[centre, rim(a0), rim(a1)], [0.0, 1.0, 0.0]));
    }
    solid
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
/// paved rim along the top and right edges with parking stripes, a marked dirt sports
/// square with a goal, two benches, and conifers, the tallest reaching the box top.
pub(super) fn draw(site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    // A. Ground.
    let grass_child = grass(b, site);
    m.try_add(budget, grass_child);
    let shades = [LAWN.0, WEST_BANK.0, SOUTH_BANK.0];
    m.ground(GroundKind::Grass, |c| shades.contains(&c));

    // B. Paved rim: top strip full width, right strip below it down to the bank at q = 0.17.
    for solid in [
        rect_patch(b, [0.17, 0.835, 1.0, 1.0], 8, 2, 0.08),
        rect_patch(b, [0.83, 0.17, 1.0, 0.835], 2, 6, 0.08),
    ] {
        let mut child = Model::new();
        child.add(solid, PAVE, Look::Flat);
        m.try_add(budget, child);
    }
    m.ground(GroundKind::Tarmac, |c| c == PAVE.0);
    for i in 0..5 {
        let p = 0.24 + 0.15 * i as f32;
        let mut child = Model::new();
        child.add(
            stripe(
                b,
                &[
                    [p, 0.87],
                    [p + 0.01, 0.87],
                    [p + 0.045, 0.97],
                    [p + 0.035, 0.97],
                ],
            ),
            STRIPE,
            Look::Flat,
        );
        m.try_add(budget, child);
    }
    for i in 0..4 {
        let q = 0.25 + 0.15 * i as f32;
        let mut child = Model::new();
        child.add(
            stripe(
                b,
                &[
                    [0.86, q],
                    [0.97, q + 0.035],
                    [0.97, q + 0.046],
                    [0.86, q + 0.011],
                ],
            ),
            STRIPE,
            Look::Flat,
        );
        m.try_add(budget, child);
    }

    // C. Sports square: dirt, white corner marks and centre spot, dark-blue goal.
    let mut child = Model::new();
    child.add(
        rect_patch(b, [0.66, 0.66, 0.83, 0.835], 4, 4, 0.08),
        DIRT_SQUARE,
        Look::Flat,
    );
    m.try_add(budget, child);
    m.ground(GroundKind::Sand, |c| c == DIRT_SQUARE.0);
    for &(p, q) in &[(0.675, 0.675), (0.815, 0.675), (0.675, 0.82), (0.815, 0.82)] {
        let mut child = Model::new();
        child.add(
            rect_patch(b, [p - 0.015, q - 0.015, p + 0.015, q + 0.015], 1, 1, 0.16),
            swatch::WHITE,
            Look::Flat,
        );
        m.try_add(budget, child);
    }
    let mut child = Model::new();
    child.add(spot(b, 0.745, 0.7475, 0.012), swatch::WHITE, Look::Flat);
    m.try_add(budget, child);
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
    use crate::solid::facet;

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

    fn assert_upward(name: &str, solid: &Solid) {
        assert!(!solid.faces.is_empty(), "{name}: a decal with no faces");
        for face in &solid.faces {
            let n = facet(solid.corners(*face));
            assert!(
                n[1] > 0.0,
                "{name}: decal face normal {n:?} is not upward: {:?}",
                solid.corners(*face)
            );
        }
    }

    #[test]
    fn flat_decals_face_upward() {
        let site = Site {
            size: [29.3, 7.94, 29.3],
            seed: 7,
            budget: 2000,
        };
        let b = site.box3().expect("a box");
        assert_upward(
            "top rim",
            &rect_patch(b, [0.0, 0.835, 1.0, 1.0], 8, 2, 0.08),
        );
        assert_upward(
            "right rim",
            &rect_patch(b, [0.83, 0.17, 1.0, 0.835], 2, 6, 0.08),
        );
        assert_upward(
            "sports square",
            &rect_patch(b, [0.66, 0.66, 0.83, 0.835], 4, 4, 0.08),
        );
        assert_upward(
            "corner mark",
            &rect_patch(b, [0.66, 0.66, 0.69, 0.69], 1, 1, 0.16),
        );
        assert_upward("centre spot", &spot(b, 0.745, 0.7475, 0.012));
        assert_upward(
            "stripe",
            &stripe(
                b,
                &[[0.2, 0.86], [0.225, 0.86], [0.26, 0.98], [0.235, 0.98]],
            ),
        );
    }

    #[test]
    fn whole_at_2000_matches_4000_and_fills_the_box() {
        let at_2000 = build(2000);
        let at_4000 = build(4000);
        assert_eq!(at_2000.tris(), at_4000.tris(), "tris at 2000 vs 4000");
        assert!(
            (400..=700).contains(&at_2000.tris()),
            "tris {} outside the aim of 400 to 700",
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
