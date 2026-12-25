//! A golf hole over a low mound: fairway, raised green, bunker and flag.

use crate::parts::rock::prism;
use crate::prelude::*;
use crate::solid::{facet, facing};

/// The height profile along `q`: `[q, h]` shares, the flat 0.016 being the 0.08 m ground lift.
const PROFILE: &[[f32; 2]] = &[
    [0.00, 0.50],
    [0.08, 0.76],
    [0.20, 1.00],
    [0.30, 1.00],
    [0.42, 0.62],
    [0.52, 0.22],
    [0.60, 0.016],
    [0.70, 0.016],
    [0.80, 0.016],
    [0.90, 0.016],
    [1.00, 0.016],
];

/// The lift in metres that keeps a flat marking clear of the fairway under it.
const DECAL_LIFT: f32 = 0.08;

/// Dark mown fairway green (#27501a); local, darker than the grass swatches so the markings show.
const FAIRWAY_A: Colour = Colour::hex(0x27_50_1a);
/// Slightly lighter mown fairway green (#2c581d), so alternate bands read as mowing stripes.
const FAIRWAY_B: Colour = Colour::hex(0x2c_58_1d);
/// Light putting-surface green (#4a8a30), picked by eye to stand out from the fairway.
const PUTTING_GREEN: Colour = Colour::hex(0x4a_8a_30);
/// Dark cup interior (#20261c), not pure black, so it reads as a hole in grass.
const CUP_DARK: Colour = Colour::hex(0x20_26_1c);

/// The point at plan shares `[p, q]` and height share `h` in box `b`.
fn at(b: Box3, p: f32, q: f32, h: f32) -> [f32; 3] {
    b.point_at([1.0 - p, h, q])
}

/// The profile height share at `q`, linearly interpolated between breakpoints.
fn profile_at(q: f32) -> f32 {
    let q = q.clamp(0.0, 1.0);
    for pair in PROFILE.windows(2) {
        let (Some(&[q0, h0]), Some(&[q1, h1])) = (pair.first(), pair.get(1)) else {
            continue;
        };
        if q <= q1 {
            let t = if q1 > q0 { (q - q0) / (q1 - q0) } else { 0.0 };
            return h0 + (h1 - h0) * t.clamp(0.0, 1.0);
        }
    }
    PROFILE.last().map_or(0.016, |&[_q, h]| h)
}

/// The height share `metres` above the profile at `q`, never leaving the box.
fn draped(b: Box3, q: f32, metres: f32) -> f32 {
    let lift = if b.height() > 0.0 {
        metres / b.height()
    } else {
        0.0
    };
    (profile_at(q) + lift).min(1.0)
}

/// Pushes one upward-wound triangle of `corners` onto `solid`, dropping zero-area faces.
fn push_up(solid: &mut Solid, corners: [[f32; 3]; 3]) {
    let n = facet(corners);
    if n[0] * n[0] + n[1] * n[1] + n[2] * n[2] < 1e-12 {
        return;
    }
    let mut tri = corners;
    if n[1] < 0.0 {
        tri.swap(1, 2);
    }
    let base = u32::try_from(solid.verts.len()).unwrap_or(u32::MAX);
    solid.verts.extend(tri);
    solid.faces.push(crate::solid::Face {
        v: [base, base + 1, base + 2],
        smooth: false,
    });
}

/// The `[p0, p1]` interval where `polygon` crosses the horizontal `q` line.
fn row_interval(polygon: &[[f32; 2]], q: f32, centre_p: f32) -> [f32; 2] {
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    let edges = polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .take(polygon.len());
    for (&[p1, q1], &[p2, q2]) in edges {
        if (q1 <= q && q < q2) || (q2 <= q && q < q1) {
            let t = (q - q1) / (q2 - q1);
            let p = p1 + (p2 - p1) * t;
            lo = lo.min(p);
            hi = hi.max(p);
        }
    }
    if lo.is_finite() && hi.is_finite() {
        return [lo, hi];
    }
    for &[p, vq] in polygon {
        if (vq - q).abs() < 1e-6 {
            lo = lo.min(p);
            hi = hi.max(p);
        }
    }
    if lo.is_finite() && hi.is_finite() {
        [lo, hi]
    } else {
        [centre_p, centre_p]
    }
}

/// A flat patch over `polygon` (plan shares, in order) draped 0.08 m above the profile.
///
/// Rows are taken at every polygon vertex `q` and every profile breakpoint inside the
/// polygon, so no triangle spans a bend in the profile; within a row band both the
/// profile and this patch are linear in `q`, so the patch follows the ground.
fn draped_patch(b: Box3, centre: [f32; 2], polygon: &[[f32; 2]]) -> Solid {
    let (mut q_lo, mut q_hi) = (f32::INFINITY, f32::NEG_INFINITY);
    for &[_, q] in polygon {
        q_lo = q_lo.min(q);
        q_hi = q_hi.max(q);
    }
    let mut rows: Vec<f32> = polygon.iter().map(|&[_, q]| q).collect();
    rows.extend(
        PROFILE
            .iter()
            .map(|&[q, _]| q)
            .filter(|&q| q > q_lo && q < q_hi),
    );
    rows.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    rows.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let grid: Vec<[[f32; 3]; 3]> = rows
        .iter()
        .map(|&q| {
            let [p_lo, p_hi] = row_interval(polygon, q, centre[0]);
            let h = draped(b, q, DECAL_LIFT);
            [
                at(b, p_lo, q, h),
                at(b, centre[0].clamp(p_lo, p_hi), q, h),
                at(b, p_hi, q, h),
            ]
        })
        .collect();
    let mut solid = Solid::default();
    for pair in grid.windows(2) {
        let (Some(&lo), Some(&hi)) = (pair.first(), pair.get(1)) else {
            continue;
        };
        for col in 0..2 {
            let (Some(&a), Some(&bb), Some(&c), Some(&d)) =
                (lo.get(col), lo.get(col + 1), hi.get(col + 1), hi.get(col))
            else {
                continue;
            };
            push_up(&mut solid, [a, bb, c]);
            push_up(&mut solid, [a, c, d]);
        }
    }
    solid
}

/// The putting surface: a scaled octagon about `[0.5, 0.24]`, radii 0.36 in `p`, 0.07 in `q`.
fn putting_green(b: Box3) -> Solid {
    let centre = [0.5, 0.24];
    let polygon: Vec<[f32; 2]> = (0..8)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 8.0 + std::f32::consts::FRAC_PI_4;
            let (sin, cos) = angle.sin_cos();
            [centre[0] + 0.36 * cos, centre[1] + 0.07 * sin]
        })
        .collect();
    draped_patch(b, centre, &polygon)
}

/// The bunker patch: a hexagon about `[0.24, 0.565]`, 0.48 wide in `p`, 0.085 long in `q`,
/// touching the `p = 0` side at its west vertex.
fn bunker_patch(b: Box3) -> Solid {
    let centre = [0.24, 0.565];
    let polygon: Vec<[f32; 2]> = (0..6)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 6.0;
            let (sin, cos) = angle.sin_cos();
            [centre[0] + 0.24 * cos, centre[1] + 0.0425 * sin]
        })
        .collect();
    draped_patch(b, centre, &polygon)
}

/// A slightly raised rim band around the bunker hexagon, scaled out from its centre.
fn bunker_rim(b: Box3) -> Solid {
    let centre = [0.24, 0.565];
    let inner: Vec<[f32; 2]> = (0..6)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 6.0;
            let (sin, cos) = angle.sin_cos();
            [centre[0] + 0.24 * cos, centre[1] + 0.0425 * sin]
        })
        .collect();
    let outer: Vec<[f32; 2]> = inner
        .iter()
        .map(|&[p, q]| {
            [
                (centre[0] + (p - centre[0]) * 1.18).clamp(0.0, 1.0),
                (centre[1] + (q - centre[1]) * 1.35).clamp(0.0, 1.0),
            ]
        })
        .collect();
    let mut solid = Solid::default();
    for k in 0..inner.len() {
        let k1 = (k + 1) % inner.len();
        let (Some(&[ip, iq]), Some(&[ip1, iq1]), Some(&[op, oq]), Some(&[op1, oq1])) =
            (inner.get(k), inner.get(k1), outer.get(k), outer.get(k1))
        else {
            continue;
        };
        let a = at(b, ip, iq, draped(b, iq, DECAL_LIFT));
        let bb = at(b, ip1, iq1, draped(b, iq1, DECAL_LIFT));
        // Where an outward point clamps onto its inner one (the p = 0 vertex), keep the
        // same height so the band degenerates there instead of standing vertical.
        let clamped =
            |ip: f32, iq: f32, op: f32, oq: f32| (op - ip).abs() < 1e-6 && (oq - iq).abs() < 1e-6;
        let c = at(
            b,
            op1,
            oq1,
            draped(
                b,
                oq1,
                if clamped(ip1, iq1, op1, oq1) {
                    DECAL_LIFT
                } else {
                    0.13
                },
            ),
        );
        let d = at(
            b,
            op,
            oq,
            draped(
                b,
                oq,
                if clamped(ip, iq, op, oq) {
                    DECAL_LIFT
                } else {
                    0.13
                },
            ),
        );
        push_up(&mut solid, [a, bb, c]);
        push_up(&mut solid, [a, c, d]);
    }
    solid
}

/// The small putting surface around the flag, 0.02 m under the cup.
fn flag_green(b: Box3) -> Solid {
    let centre = [0.72, 0.65];
    let polygon: Vec<[f32; 2]> = (0..8)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 8.0 + std::f32::consts::FRAC_PI_8;
            let (sin, cos) = angle.sin_cos();
            [centre[0] + 0.22 * cos, centre[1] + 0.052 * sin]
        })
        .collect();
    draped_patch(b, centre, &polygon).translate([0.0, -0.02, 0.0])
}

/// The dark cup disc at `[p, q]`: an 8-sided fan of radius `radius_m`, 0.08 m above ground.
fn cup_disc(b: Box3, p: f32, q: f32, radius_m: f32) -> Solid {
    let size = b.size();
    let (dp, dq) = (
        if size.first().copied().unwrap_or(0.0) > 0.0 {
            radius_m / size[0]
        } else {
            0.0
        },
        if size.get(2).copied().unwrap_or(0.0) > 0.0 {
            radius_m / size[2]
        } else {
            0.0
        },
    );
    let centre = at(b, p, q, draped(b, q, DECAL_LIFT));
    let rim: Vec<[f32; 3]> = (0..8)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 8.0;
            let (sin, cos) = angle.sin_cos();
            let (rp, rq) = (p + dp * cos, q + dq * sin);
            at(b, rp, rq, draped(b, rq, DECAL_LIFT))
        })
        .collect();
    let mut solid = Solid::default();
    for k in 0..rim.len() {
        let k1 = (k + 1) % rim.len();
        if let (Some(&a), Some(&bb)) = (rim.get(k), rim.get(k1)) {
            push_up(&mut solid, [centre, a, bb]);
        }
    }
    solid
}

/// The fairway over the profile: mown bands, one per profile step, in two alternating greens,
/// with walls down to the ground along both long sides and the low-`q` end.
fn fairway(b: Box3) -> Model {
    let mut m = Model::new();
    // The ground stops one lift short of the top, so the putting surface lies on the crest.
    let crest = 1.0 - DECAL_LIFT / b.height().max(DECAL_LIFT);
    for (band, pair) in PROFILE.windows(2).enumerate() {
        let (Some(&[q0, h0]), Some(&[q1, h1])) = (pair.first(), pair.get(1)) else {
            continue;
        };
        let mut solid = Solid::default();
        let (h0, h1) = (h0.min(crest), h1.min(crest));
        let (a, c) = (at(b, 0.0, q0, h0), at(b, 1.0, q1, h1));
        let (bb, d) = (at(b, 1.0, q0, h0), at(b, 0.0, q1, h1));
        push_up(&mut solid, [a, bb, c]);
        push_up(&mut solid, [a, c, d]);
        for (p, out) in [(0.0, [1.0, 0.0, 0.0]), (1.0, [-1.0, 0.0, 0.0])] {
            let wall = [
                at(b, p, q0, 0.0),
                at(b, p, q1, 0.0),
                at(b, p, q1, h1),
                at(b, p, q0, h0),
            ];
            solid.append(facing(&wall, out));
        }
        if band == 0 {
            let end = [
                at(b, 0.0, q0, 0.0),
                at(b, 1.0, q0, 0.0),
                at(b, 1.0, q0, h0),
                at(b, 0.0, q0, h0),
            ];
            solid.append(facing(&end, [0.0, 0.0, -1.0]));
        }
        let colour = if band % 2 == 0 { FAIRWAY_A } else { FAIRWAY_B };
        m.add(solid, colour, Look::Flat);
    }
    m
}

/// A golf hole on the long strip: a full-width mound at the low-`q` end with the putting
/// surface on its crest, flat mown fairway beyond, a sand bunker touching the `p = 0` side,
/// and a cup, pin and yellow flag on the flat part; tee markers and rough tufts if paid for.
pub(super) fn draw(b: Box3, budget: &mut Budget, m: &mut Model) {
    m.try_add(budget, fairway(b));
    m.ground(GroundKind::Grass, |c| c == FAIRWAY_A.0 || c == FAIRWAY_B.0);

    let mut child = Model::new();
    child.add(putting_green(b), PUTTING_GREEN, Look::Flat);
    m.try_add(budget, child);
    m.ground(GroundKind::Grass, |c| c == PUTTING_GREEN.0);

    let mut child = Model::new();
    child.add(bunker_patch(b), swatch::SAND, Look::Flat);
    m.try_add(budget, child);
    m.ground(GroundKind::Sand, |c| c == swatch::SAND.0);

    let rim_colour = swatch::SAND.darker(0.18);
    let mut child = Model::new();
    child.add(bunker_rim(b), rim_colour, Look::Flat);
    m.try_add(budget, child);
    m.ground(GroundKind::Sand, |c| c == rim_colour.0);

    let (cup_p, cup_q) = (0.72, 0.65);
    let mut child = Model::new();
    child.add(flag_green(b), PUTTING_GREEN, Look::Flat);
    m.try_add(budget, child);
    m.ground(GroundKind::Grass, |c| c == PUTTING_GREEN.0);

    let mut child = Model::new();
    child.add(cup_disc(b, cup_p, cup_q, 1.0), CUP_DARK, Look::Flat);
    m.try_add(budget, child);

    // The pin stands on the profile at the cup, rising 4.4 m through the disc.
    let base = at(b, cup_p, cup_q, profile_at(cup_q));
    let pin = Solid::cylinder(0.22, 4.4, 4).translate(base);
    m.try_add_solid(budget, pin, swatch::WHITE, Look::Flat);

    let top = base[1] + 4.4;
    let hoist_top = [base[0], top - 0.05, base[2]];
    let hoist_bottom = [base[0], top - 2.1, base[2]];
    let fly = [base[0] + 3.4, top - 1.05, base[2]];
    let flag = facing(&[hoist_top, hoist_bottom, fly], [0.0, 0.0, 1.0]).two_sided();
    m.try_add_solid(budget, flag, swatch::YELLOW, Look::Flat);

    // Two small white tee markers on the mound near q = 0.04.
    for &p in &[0.38, 0.62] {
        let foot = draped(b, 0.04, 0.0);
        let top_h = foot
            + if b.height() > 0.0 {
                0.22 / b.height()
            } else {
                0.0
            };
        let outline = [
            [p - 0.012, 0.036],
            [p + 0.012, 0.036],
            [p + 0.012, 0.044],
            [p - 0.012, 0.044],
        ];
        m.try_add_solid(
            budget,
            prism(b, &outline, foot, top_h.min(1.0)),
            swatch::WHITE,
            Look::Flat,
        );
    }

    // Short rough-grass tufts along the p = 1 edge of the flat part.
    for &(p, q, radius, height) in &[
        (0.94, 0.70, 0.18, 0.34),
        (0.97, 0.79, 0.16, 0.30),
        (0.93, 0.88, 0.20, 0.40),
        (0.96, 0.96, 0.17, 0.36),
    ] {
        let tuft = Solid::cone(radius, 0.0, height, 4).translate(at(b, p, q, profile_at(q)));
        m.try_add_solid(budget, tuft, swatch::FOLIAGE_DARK, Look::Flat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(budget: u32) -> Model {
        let site = Site {
            size: [20.0, 5.0, 75.0],
            seed: 7,
            budget,
        };
        let b = site.box3().expect("a box");
        let mut m = Model::new();
        draw(b, &mut Budget(budget), &mut m);
        m
    }

    #[test]
    fn flat_decals_face_upward() {
        let site = Site {
            size: [20.0, 5.0, 75.0],
            seed: 7,
            budget: 470,
        };
        let b = site.box3().expect("a box");
        for (name, solid) in [
            ("putting", putting_green(b)),
            ("bunker", bunker_patch(b)),
            ("rim", bunker_rim(b)),
            ("flag green", flag_green(b)),
            ("cup", cup_disc(b, 0.72, 0.65, 0.9)),
        ] {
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
    }

    #[test]
    fn whole_at_470_matches_the_count_at_2000_and_fills_the_box() {
        let at_470 = build(470);
        let at_2000 = build(2000);
        assert_eq!(at_470.tris(), at_2000.tris(), "tris at 470 vs 2000");
        assert!(at_470.tris() <= 470, "tris {} over budget", at_470.tris());
        assert!(at_470.tris() > 0, "nothing drawn");
        let site = Site {
            size: [20.0, 5.0, 75.0],
            seed: 7,
            budget: 470,
        };
        let b = site.box3().expect("a box");
        let bounds = at_470.bounds().expect("bounds");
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
