//! A grass tile crossed by a sand path lined with palms.

use super::Tones;
use crate::prelude::*;
use crate::solid::{ball, taper_sides};

/// How high the ground stands, metres.
const PROUD: f32 = 0.08;

/// The tile, its path along the diagonal from the `-x +z` corner to the `+x -z` corner, and at
/// most `count` palms of `bare` bare trunk on both sides.
pub(super) fn build(m: &mut Model, b: &mut Budget, bounds: Box3, t: &Tones, bare: f32, count: u8) {
    let [w, h, l] = bounds.size();
    if w <= 0.0 || h <= 0.0 || l <= 0.0 {
        return;
    }
    let unit = w.min(l);
    let y0 = bounds.min()[1];
    // The path's direction and the side toward the `+x +z` corner, as unit `[x, z]` vectors.
    let diag = w.hypot(l);
    let along = [w / diag, -l / diag];
    let side_dir = [l / diag, w / diag];
    let half_path = 0.07 * unit;
    let edge = 0.018 * unit;
    let a = [-w / 2.0, l / 2.0];
    let b_pt = [w / 2.0, -l / 2.0];
    let band = |half: f32| {
        [
            [a[0] + half * side_dir[0], a[1] + half * side_dir[1]],
            [b_pt[0] + half * side_dir[0], b_pt[1] + half * side_dir[1]],
            [b_pt[0] - half * side_dir[0], b_pt[1] - half * side_dir[1]],
            [a[0] - half * side_dir[0], a[1] - half * side_dir[1]],
        ]
    };

    // 1. The ground: grass, a dirt-edged sand path corner to corner.
    let mut canvas = Canvas::filled(bounds, swatch::GRASS);
    canvas.paint_convex(&band(half_path + edge), swatch::DIRT);
    canvas.paint_convex(&band(half_path), swatch::SAND);
    let mut ground = canvas.into_model();
    ground.ground_swatches();
    // Proud of y = 0, or the terrain under a placed tile hides it.
    m.try_add(b, ground.apply(Frame::translate([0.0, PROUD, 0.0])));

    // The tile's four sides, down to y = 0; no top, which would fight the ground.
    let mut side = Solid::default();
    for wall in taper_sides([0.0; 4], false).into_iter().take(4) {
        side.append(wall);
    }
    let side = side.fit([-w / 2.0, y0, -l / 2.0], [w / 2.0, PROUD, l / 2.0]);

    // 2. Palms, one per side first, then alternately along the path.
    let total = usize::from(count.max(1));
    let per_side = [total.div_ceil(2), total / 2];
    let mut rng = Rng::new(t.seed, "palm-path");
    let mut plan: Vec<([f32; 2], f32, f32, u32)> = Vec::with_capacity(total);
    for i in 0..per_side[0].max(per_side[1]) {
        for (s, &side) in [1.0f32, -1.0].iter().enumerate() {
            if i >= per_side[s] {
                continue;
            }
            let n_side = per_side[s];
            let f = if n_side == 1 {
                0.5
            } else {
                0.32 + 0.36 * i as f32 / (n_side - 1) as f32
            };
            let f = (f + rng.range(-0.025, 0.025)).clamp(0.24, 0.76);
            let spread = 0.21 * unit * rng.range(0.95, 1.05);
            let centre = [a[0] + f * (b_pt[0] - a[0]), a[1] + f * (b_pt[1] - a[1])];
            let offset = half_path + edge + spread / 2.0 + 0.04 * unit;
            let clamp_axis = |v: f32, size: f32| {
                let lim = (size - spread).max(0.0) / 2.0;
                v.clamp(-lim, lim)
            };
            let pos = [
                clamp_axis(centre[0] + side * offset * side_dir[0], w),
                clamp_axis(centre[1] + side * offset * side_dir[1], l),
            ];
            let frac = if i == 0 && s == 0 {
                1.0
            } else {
                rng.range(0.72, 0.96)
            };
            let k = u32::try_from(plan.len()).unwrap_or(0);
            plan.push((pos, spread, frac, k));
        }
    }
    // A palm's crown stands above its trunk by the same amount at any height, so size the
    // palms' boxes for the tallest to top out at the tile's.
    let tall = plan.first().map_or(h, |&(_, spread, _, seed_k)| {
        let top = one_palm(t, seed_k, spread, h, bare)
            .and_then(|palm| palm.bounds())
            .map_or(h, |found| found.max()[1] - found.min()[1]);
        h + (h - top) / bare.max(0.1)
    });
    let mut side = Some(side);
    for (pos, spread, frac, seed_k) in &plan {
        if *seed_k == 2
            && let Some(side) = side.take()
        {
            m.try_add_solid(b, side, swatch::GRASS.darker(0.3), Look::Flat);
        }
        let Some(tmp) = one_palm(t, *seed_k, *spread, frac * tall, bare) else {
            continue;
        };
        m.try_add(b, tmp.apply(Frame::translate([pos[0], y0, pos[1]])));
    }

    // Too few palms to have added the sides above.
    if let Some(side) = side.take() {
        m.try_add_solid(b, side, swatch::GRASS.darker(0.3), Look::Flat);
    }
    // 3. A bench beside the path on the `+x +z` side, lying along it.
    bench(m, b, w, l, h, y0, along, side_dir, half_path, edge);

    // 4. Low faceted shrubs beside the path.
    shrubs(m, b, t.seed, w, l, y0, a, b_pt, side_dir, half_path, edge);
}

/// Palm number `k` of the tile, `spread` wide in a box `height` tall.
fn one_palm(t: &Tones, k: u32, spread: f32, height: f32, bare: f32) -> Option<Model> {
    let tones = Tones {
        seed: t.seed.wrapping_add(k),
        ..*t
    };
    let sub = Box3::from_size([spread, height, spread]).ok()?;
    let mut palm = Model::new();
    super::palm(
        &mut palm,
        &mut Budget(PALM_BUDGET),
        sub,
        &tones,
        bare,
        FRONDS,
    );
    Some(palm)
}

/// A palm's fixed share, so its build does not grow with the outer budget.
const PALM_BUDGET: u32 = 48;
/// Fronds per palm at [`PALM_BUDGET`].
const FRONDS: u8 = 5;

/// A park bench: two seat planks, a sloped back on two rear supports, and two legs.
#[expect(
    clippy::too_many_arguments,
    reason = "the bench is sized and placed from the box and the path alone"
)]
fn bench(
    m: &mut Model,
    b: &mut Budget,
    w: f32,
    l: f32,
    h: f32,
    y0: f32,
    along: [f32; 2],
    side_dir: [f32; 2],
    half_path: f32,
    edge: f32,
) {
    let unit = w.min(l);
    let len = 0.17 * unit;
    let depth = 0.05 * unit;
    let seat_y = 0.15 * h;
    let seat_t = 0.03 * h;
    let back_len = 0.18 * h;
    let back_t = 0.025 * h;
    let tilt = 18.0f32.to_radians();
    let yaw = tilt_yaw(along);
    let centre = [
        (half_path + edge + depth / 2.0 + 0.015 * unit) * side_dir[0],
        (half_path + edge + depth / 2.0 + 0.015 * unit) * side_dir[1],
    ];
    let place = |m: &mut Model, b: &mut Budget, solid: Solid, local: [f32; 3], colour: Colour| {
        let solid = solid
            .translate(local)
            .yaw(yaw)
            .translate([centre[0], y0, centre[1]]);
        m.try_add_solid(b, solid, colour, Look::Flat);
    };
    // Seat: two planks with a narrow gap, front plank toward the path (`-z` local).
    let plank_d = depth * 0.46;
    let gap = depth * 0.04;
    let half_gap_step = f32::midpoint(plank_d, gap);
    for z in [-half_gap_step, half_gap_step] {
        place(
            m,
            b,
            Solid::cuboid(len, seat_t, plank_d),
            [0.0, seat_y, z],
            swatch::WOOD,
        );
    }
    // Sloped back, leaning away from the path (`+z` local) as it rises.
    let back = Solid::cuboid(len, back_len, back_t)
        .translate([0.0, 0.0, -back_t / 2.0])
        .rotate_deg(Axis::X, tilt.to_degrees());
    place(
        m,
        b,
        back,
        [0.0, seat_y + seat_t, depth / 2.0],
        swatch::WOOD,
    );
    // Two legs and the back's rear supports, one assembly at each end.
    let leg_t = 0.10 * len;
    for x in [-len * 0.38, len * 0.38] {
        place(
            m,
            b,
            Solid::cuboid(leg_t, seat_y, depth * 0.85),
            [x, 0.0, 0.0],
            swatch::DARK_WOOD,
        );
        // Behind the back: in the same slab, the two colours would share its faces.
        let support = Solid::cuboid(leg_t, 0.9 * back_len, back_t)
            .translate([0.0, 0.0, back_t / 2.0])
            .rotate_deg(Axis::X, tilt.to_degrees());
        place(
            m,
            b,
            support,
            [x, seat_y + seat_t, depth / 2.0],
            swatch::DARK_WOOD,
        );
    }
}

/// The yaw that turns local `+x` onto the path direction `along`.
fn tilt_yaw(along: [f32; 2]) -> f32 {
    // `Solid::yaw` sends `+x` to `[cos, 0, -sin]`.
    (-along[1]).atan2(along[0])
}

/// A few lumpy shrubs clear of the path, at path fractions away from the bench.
#[expect(
    clippy::too_many_arguments,
    reason = "the shrubs are placed from the box and the path alone"
)]
fn shrubs(
    m: &mut Model,
    b: &mut Budget,
    seed: u32,
    w: f32,
    l: f32,
    y0: f32,
    a: [f32; 2],
    b_pt: [f32; 2],
    side_dir: [f32; 2],
    half_path: f32,
    edge: f32,
) {
    let unit = w.min(l);
    let mut rng = Rng::new(seed, "shrubs");
    let spots: [(f32, f32); 4] = [(0.30, -1.0), (0.66, -1.0), (0.34, 1.0), (0.72, 1.0)];
    for (k, (f, side)) in spots.iter().enumerate() {
        let r = 0.5 * 0.055 * unit * rng.range(0.85, 1.15);
        let tall = 1.3 * r;
        let offset = half_path + edge + r + 0.012 * unit;
        let centre = [
            a[0] + f * (b_pt[0] - a[0]) + side * offset * side_dir[0],
            a[1] + f * (b_pt[1] - a[1]) + side * offset * side_dir[1],
        ];
        let lim_x = (w / 2.0 - r).max(0.0);
        let lim_z = (l / 2.0 - r).max(0.0);
        let cx = centre[0].clamp(-lim_x, lim_x);
        let cz = centre[1].clamp(-lim_z, lim_z);
        let mut lumps = Rng::new(seed.wrapping_add(u32::try_from(k).unwrap_or(0)), "lumps");
        let solid = ball(BallTier::Ico)
            .lumpy(&mut lumps, 0.12)
            .yaw(rng.range(0.0, core::f32::consts::TAU))
            .fit([cx - r, y0, cz - r], [cx + r, y0 + tall, cz + r]);
        m.try_add_solid(b, solid, swatch::FOLIAGE_DARK, Look::Flat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::{Site, build_row};
    use crate::testing::toml_row;

    const ROW: &str = r##"{ species = "palm_path", leaf = "#4c6a1e", bark = "#8a7a5a" }"##;
    const SIZE: [f32; 3] = [10.87, 3.06, 10.87];

    fn mesh(budget: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 7,
            budget,
        };
        build_row("tree", toml_row(ROW), &site).unwrap()
    }

    /// Signed distance from the path's centreline, whose line runs through the origin.
    fn perp(p: [f32; 3]) -> f32 {
        let d = SIZE[0].hypot(SIZE[2]);
        (SIZE[2] * p[0] + SIZE[0] * p[2]) / d
    }

    /// Projection onto the path direction.
    fn along(p: [f32; 3]) -> f32 {
        let d = SIZE[0].hypot(SIZE[2]);
        (SIZE[0] * p[0] - SIZE[2] * p[2]) / d
    }

    fn centroid(tri: &[[f32; 3]; 3]) -> [f32; 3] {
        [0, 1, 2].map(|a| (tri[0][a] + tri[1][a] + tri[2][a]) / 3.0)
    }

    const HALF_PATH: f32 = 0.07 * 10.87;

    #[test]
    fn budget_660_matches_the_high_budget_count() {
        let low = mesh(660);
        let high = mesh(10_000);
        assert_eq!(low.triangles.len(), high.triangles.len());
    }

    #[test]
    fn tall_faces_stand_on_both_sides_of_the_path() {
        let m = mesh(660);
        let mut pos = false;
        let mut neg = false;
        for (tri, _) in &m.triangles {
            let c = centroid(tri);
            let tall = tri.iter().any(|p| p[1] > 0.75 * SIZE[1]) && c[1] > 0.55 * SIZE[1];
            if tall {
                if perp(c) > HALF_PATH {
                    pos = true;
                } else if perp(c) < -HALF_PATH {
                    neg = true;
                }
            }
        }
        assert!(pos && neg, "tall faces on both sides: {pos} {neg}");
    }

    #[test]
    fn nothing_low_lies_over_the_path() {
        let m = mesh(660);
        for (tri, _) in &m.triangles {
            let c = centroid(tri);
            if (0.1..1.0).contains(&c[1]) {
                assert!(
                    perp(c).abs() >= HALF_PATH - 1e-4,
                    "low face over the path at {c:?}"
                );
            }
        }
    }

    #[test]
    fn one_palm_still_stands_on_a_tile_with_sides() {
        let row = r##"{ species = "palm_path", leaf = "#4c6a1e", lobes = 1 }"##;
        let site = Site {
            size: SIZE,
            seed: 7,
            budget: 660,
        };
        let m = build_row("tree", toml_row(row), &site).unwrap();
        let upright =
            m.triangles.iter().zip(&m.corner_colours).any(|(t, c)| {
                c[0] == swatch::GRASS.darker(0.3).0 && t.0.iter().any(|p| p[1] < 1e-3)
            });
        assert!(upright, "no tile sides");
    }

    #[test]
    fn sand_on_the_ground_runs_along_the_diagonal() {
        let m = mesh(660);
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        let mut found = 0;
        for ((tri, _), colours) in m.triangles.iter().zip(&m.corner_colours) {
            if colours.iter().all(|c| *c == swatch::SAND.0)
                && tri.iter().all(|p| p[1] < 2.0 * PROUD)
            {
                for v in tri {
                    assert!(perp(*v).abs() <= HALF_PATH + 1e-3, "sand off path {v:?}");
                    lo = lo.min(along(*v));
                    hi = hi.max(along(*v));
                }
                found += 1;
            }
        }
        assert!(found > 0, "no sand faces");
        let half_diag = SIZE[0].hypot(SIZE[2]) / 2.0;
        assert!(lo < -0.85 * half_diag && hi > 0.85 * half_diag, "{lo} {hi}");
    }
}
