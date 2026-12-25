//! Hills with a road up one flank: the half peak, the two wedges and the full peak.
//!
//! Each is a [`Plan`] of surface points over the box, a road ribbon between two edges and an
//! earth bank beside it.

use crate::parts::rock::{surface, tones};
use crate::prelude::*;
use crate::solid::{BallTier, Face, ball, dot, facet, facing};

/// Olive rough grass of the hill; local, as no swatch is this olive, and picked by eye on the sheet.
const OLIVE: Colour = Colour::hex(0x58_6a_1e);
/// Earth brown of the bank below the road; local and picked by eye to read apart from the olive.
const EARTH: Colour = Colour::hex(0x6e_5e_36);

/// One hill with a road, in plan shares `[p, q]` and height shares `h`.
pub(super) struct Plan {
    /// The stream that jitters and tones the hill.
    stream: &'static str,
    /// The surface points as `[p, q, h]`.
    points: &'static [[f32; 3]],
    /// The surface triangles over `points`.
    tris: &'static [[usize; 3]],
    /// Points on a tile edge or the road, which never jitter.
    fixed: &'static [usize],
    /// The road's low-`q` edge as `[p, q, h]` stations, ascending in `p`.
    road_low: [[f32; 3]; 3],
    /// The road's high-`q` edge, at the same `p` stations.
    road_up: [[f32; 3]; 3],
    /// The earth bank and end cap faces, each with the direction it faces.
    bank: &'static [(&'static [[f32; 3]], [f32; 3])],
    /// The `p` shares of the road's centre dashes.
    dashes: &'static [f32],
    /// Bushes, each a surface triangle and the `[p, q]` on it.
    bushes: &'static [([usize; 3], [f32; 2])],
    /// The boulder, placed like a bush.
    boulder: ([usize; 3], [f32; 2]),
}

/// The half hill: a plateau over `p` 0..0.26 cut flat at `p = 0`, falling to a point at
/// `p = 0.75`, with the road climbing its low-`q` flank toward `p = 0`.
#[rustfmt::skip]
pub(super) const HALF_PEAK: Plan = Plan {
    stream: "half-peak-hill",
    points: &[
        [0.00, 0.250, 1.0], [0.24, 0.36, 1.0], [0.26, 0.74, 1.0], [0.00, 0.75, 1.0],
        [0.00, 1.00, 0.0], [0.50, 1.00, 0.0], [0.75, 0.50, 0.0],
        [0.50, 0.11, 0.333], [0.70, 0.054, 0.067], [0.45, 0.78, 0.45],
    ],
    tris: &[
        [0, 1, 2], [0, 2, 3],
        [3, 2, 5], [3, 5, 4],
        [1, 2, 9], [2, 5, 9], [5, 6, 9], [6, 1, 9],
        [7, 0, 1], [7, 1, 6], [7, 6, 8],
    ],
    fixed: &[0, 3, 4, 5, 7, 8],
    road_low: [[0.0, 0.180, 1.0], [0.75, 0.0, 0.0], [1.0, 0.0, 0.0]],
    road_up: [[0.0, 0.250, 1.0], [0.75, 0.040, 0.0], [1.0, 0.0, 0.0]],
    bank: &[
        (&[[0.0, 0.0, 0.0], [0.75, 0.0, 0.0], [0.0, 0.180, 1.0]], [0.0, 0.2, -1.0]),
        (
            &[[0.0, 0.0, 0.0], [0.0, 0.250, 0.0], [0.0, 0.250, 1.0], [0.0, 0.180, 1.0]],
            [1.0, 0.0, 0.0],
        ),
    ],
    dashes: &[0.14, 0.30, 0.46, 0.60, 0.78],
    bushes: &[([3, 5, 4], [0.18, 0.90]), ([6, 1, 9], [0.52, 0.60]), ([5, 6, 9], [0.55, 0.75])],
    boulder: ([3, 5, 4], [0.35, 0.96]),
};

/// A wedge pointed toward `p = 0`, high along `p = 1`, with the road on its low-`q` side.
#[rustfmt::skip]
pub(super) const WEDGE: Plan = Plan {
    stream: "wedge-hill",
    points: &[
        [1.00, 0.252, 1.0], [1.00, 1.00, 1.0], [0.75, 1.00, 1.0], [0.50, 0.50, 1.0],
        [0.50, 0.067, 0.0], [0.00, 0.50, 0.0],
    ],
    tris: &[[5, 3, 2], [3, 2, 1], [3, 1, 0], [3, 0, 4], [5, 3, 4]],
    fixed: &[0, 1, 2, 4, 5],
    road_low: [[0.0, 0.0, 0.0], [0.50, 0.007, 0.0], [1.0, 0.188, 1.0]],
    road_up: [[0.0, 0.012, 0.0], [0.50, 0.067, 0.0], [1.0, 0.252, 1.0]],
    bank: &[
        (&[[0.50, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.188, 1.0]], [0.0, 0.2, -1.0]),
        (
            &[[1.0, 0.0, 0.0], [1.0, 0.252, 0.0], [1.0, 0.252, 1.0], [1.0, 0.188, 1.0]],
            [-1.0, 0.0, 0.0],
        ),
    ],
    dashes: &[0.22, 0.40, 0.58, 0.74, 0.90],
    bushes: &[([5, 3, 2], [0.45, 0.66]), ([3, 0, 4], [0.66, 0.33]), ([5, 3, 4], [0.30, 0.40])],
    boulder: ([5, 3, 4], [0.22, 0.45]),
};

/// The other wedge: the mirror layout with the road on its high-`q` side and the point at
/// `p = 0.25`.
#[rustfmt::skip]
pub(super) const WEDGE_FAR: Plan = Plan {
    stream: "wedge-far-hill",
    points: &[
        [1.00, 0.748, 1.0], [1.00, 0.248, 1.0], [1.00, 0.04, 1.0], [0.98, 0.0, 1.0],
        [0.745, 0.50, 1.0], [0.50, 0.0, 0.0], [0.50, 0.936, 0.0], [0.25, 0.50, 0.0],
    ],
    tris: &[
        [7, 6, 4], [6, 0, 4], [4, 0, 1], [4, 1, 5], [7, 4, 5], [1, 2, 5], [2, 3, 5],
    ],
    fixed: &[0, 1, 2, 3, 5, 6, 7],
    road_low: [[0.0, 0.995, 0.0], [0.50, 0.936, 0.0], [1.0, 0.748, 1.0]],
    road_up: [[0.0, 1.0, 0.0], [0.50, 1.0, 0.0], [1.0, 0.812, 1.0]],
    bank: &[
        (&[[0.50, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.812, 1.0]], [0.0, 0.2, 1.0]),
        (
            &[[1.0, 1.0, 0.0], [1.0, 0.748, 0.0], [1.0, 0.748, 1.0], [1.0, 0.812, 1.0]],
            [-1.0, 0.0, 0.0],
        ),
    ],
    dashes: &[0.22, 0.40, 0.58, 0.74, 0.90],
    bushes: &[([7, 6, 4], [0.50, 0.66]), ([4, 1, 5], [0.72, 0.22]), ([7, 4, 5], [0.52, 0.52])],
    boulder: ([7, 4, 5], [0.42, 0.34]),
};

/// The full peak: a summit at `[0.25, 0.5]` over a shoulder at half height, cut at `p = 0`,
/// with the road on its high-`q` side climbing toward `p = 0`.
#[rustfmt::skip]
pub(super) const PEAK: Plan = Plan {
    stream: "peak-hill",
    points: &[
        [0.00, 0.748, 0.5], [0.50, 0.936, 0.0], [0.25, 0.50, 1.0], [0.50, 0.50, 0.5],
        [1.00, 0.75, 0.0], [1.00, 0.50, 0.0], [0.748, 0.0, 0.0], [0.00, 0.25, 0.5],
        [0.02, 0.0, 0.0], [0.00, 0.04, 0.5],
    ],
    tris: &[
        [0, 1, 2], [2, 1, 3], [1, 4, 3], [3, 4, 5], [3, 5, 6],
        [0, 2, 7], [2, 3, 7], [3, 6, 7], [7, 6, 8], [7, 8, 9],
    ],
    fixed: &[0, 1, 4, 5, 6, 7, 8, 9],
    road_low: [[0.0, 0.748, 0.5], [0.50, 0.936, 0.0], [1.0, 0.995, 0.0]],
    road_up: [[0.0, 0.810, 0.5], [0.50, 1.0, 0.0], [1.0, 1.0, 0.0]],
    bank: &[
        (&[[0.0, 1.0, 0.0], [0.50, 1.0, 0.0], [0.0, 0.810, 0.5]], [0.0, 0.3, 1.0]),
        (
            &[[0.0, 1.0, 0.0], [0.0, 0.748, 0.0], [0.0, 0.748, 0.5], [0.0, 0.810, 0.5]],
            [1.0, 0.0, 0.0],
        ),
    ],
    dashes: &[0.10, 0.26, 0.42, 0.60, 0.78],
    bushes: &[([1, 4, 3], [0.74, 0.72]), ([3, 5, 6], [0.78, 0.42]), ([3, 6, 7], [0.42, 0.22])],
    boulder: ([7, 6, 8], [0.30, 0.10]),
};

/// The point at plan shares `[p, q]` and height share `h` in box `b`.
fn at(b: Box3, p: f32, q: f32, h: f32) -> [f32; 3] {
    b.point_at([1.0 - p, h, q])
}

/// `0.08` metres as a share of the box height, so decals laid on a surface sit proud of it.
fn lift_share(b: Box3) -> f32 {
    let height = b.height();
    if height > 0.0 { 0.08 / height } else { 0.01 }
}

/// `h` lifted by `lift` shares, never past the top of the box.
fn lifted(h: f32, lift: f32) -> f32 {
    (h + lift).min(1.0)
}

/// The `[q, h]` on the `[p, q, h]` polyline `stations` at `p`, clamped to its ends.
fn along(stations: &[[f32; 3]], p: f32) -> [f32; 2] {
    for pair in stations.windows(2) {
        let (Some(&[p0, q0, h0]), Some(&[p1, q1, h1])) = (pair.first(), pair.get(1)) else {
            continue;
        };
        if p <= p1 {
            let t = if p1 > p0 {
                ((p - p0) / (p1 - p0)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return [q0 + (q1 - q0) * t, h0 + (h1 - h0) * t];
        }
    }
    stations
        .last()
        .map_or([0.0, 0.0], |&last| [last[1], last[2]])
}

/// Pushes one upward-wound triangle onto `solid`, skipping it when it has no area.
fn push_up(solid: &mut Solid, mut tri: [[f32; 3]; 3]) {
    let n = facet(tri);
    if dot(n, n) < 1e-12 {
        return;
    }
    if n[1] < 0.0 {
        tri.swap(1, 2);
    }
    let base = u32::try_from(solid.verts.len()).unwrap_or(u32::MAX);
    solid.verts.extend(tri);
    solid.faces.push(Face {
        v: [base, base + 1, base + 2],
        smooth: false,
    });
}

/// Pushes the quad `a b c d` onto `solid` as two upward-wound triangles.
fn push_quad(solid: &mut Solid, a: [f32; 3], b_: [f32; 3], c: [f32; 3], d: [f32; 3]) {
    push_up(solid, [a, b_, c]);
    push_up(solid, [a, c, d]);
}

/// The road ribbon between its two edges, lifted up to `0.08` m clear, never past the box top.
fn road_solid(b: Box3, plan: &Plan) -> Solid {
    let lift = lift_share(b);
    let mut solid = Solid::default();
    let mut prev: Option<[[f32; 3]; 2]> = None;
    for &[p, ..] in &plan.road_up {
        let [uq, uh] = along(&plan.road_up, p);
        let [lq, lh] = along(&plan.road_low, p);
        let up = at(b, p, uq, lifted(uh, lift));
        let low = at(b, p, lq, lifted(lh, lift));
        if let Some([prev_up, prev_low]) = prev {
            push_quad(&mut solid, prev_up, up, low, prev_low);
        }
        prev = Some([up, low]);
    }
    solid
}

/// One centre dash on the road at `centre_p`, clear of the road surface and following its slope.
fn dash_solid(b: Box3, plan: &Plan, centre_p: f32) -> Solid {
    let lift = lift_share(b);
    let corner = |p: f32, side: f32| {
        let [uq, uh] = along(&plan.road_up, p);
        let [lq, lh] = along(&plan.road_low, p);
        let q = f32::midpoint(uq, lq) + side;
        let h = lifted(f32::midpoint(uh, lh), 2.0 * lift);
        at(b, p, q.clamp(0.0, 1.0), h)
    };
    let mut solid = Solid::default();
    push_quad(
        &mut solid,
        corner(centre_p - 0.018, -0.003),
        corner(centre_p + 0.018, -0.003),
        corner(centre_p + 0.018, 0.003),
        corner(centre_p - 0.018, 0.003),
    );
    solid
}

/// The height share of the plan triangle `tri` (its `[p, q, h]` corners) at `[p, q]`.
fn height_on(tri: [[f32; 3]; 3], p: f32, q: f32) -> f32 {
    let [[p0, q0, h0], [p1, q1, h1], [p2, q2, h2]] = tri;
    let denom = (q1 - q2) * (p0 - p2) + (p2 - p1) * (q0 - q2);
    if denom.abs() < 1e-12 {
        return h0;
    }
    let w0 = ((q1 - q2) * (p - p2) + (p2 - p1) * (q - q2)) / denom;
    let w1 = ((q2 - q0) * (p - p2) + (p0 - p2) * (q - q2)) / denom;
    w0 * h0 + w1 * h1 + (1.0 - w0 - w1) * h2
}

/// A faceted blob of half sizes `radii` (metres) centred on the surface point `[p, q]`
/// of height share `h`.
fn blob(b: Box3, p: f32, q: f32, h: f32, radii: [f32; 3]) -> Solid {
    let centre = at(b, p, q, h);
    let lo = [
        centre[0] - radii[0],
        centre[1] - radii[1],
        centre[2] - radii[2],
    ];
    let hi = [
        centre[0] + radii[0],
        centre[1] + radii[1],
        centre[2] + radii[2],
    ];
    ball(BallTier::Ring).fit(lo, hi)
}

/// Draws `plan`'s hill, road, bank, dashes, bushes and boulder, whole within 200 triangles.
pub(super) fn draw(site: &Site, b: Box3, plan: &Plan, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng(plan.stream);
    let hill = surface(b, plan.points, plan.tris, 1, plan.fixed, &mut rng);
    let colours = tones(&hill, OLIVE, &mut rng);
    let mut child = Model::new();
    child.add_painted(hill, colours, Look::Flat);
    m.try_add(budget, child);
    let shades = [OLIVE.darker(0.09).0, OLIVE.0, OLIVE.lighter(0.06).0];
    m.ground(GroundKind::Grass, |c| shades.contains(&c));

    m.try_add_solid(budget, road_solid(b, plan), swatch::ROAD, Look::Flat);
    m.ground(GroundKind::Tarmac, |c| c == swatch::ROAD.0);

    let mut bank = Solid::default();
    for &(face, out) in plan.bank {
        let corners: Vec<[f32; 3]> = face.iter().map(|&[p, q, h]| at(b, p, q, h)).collect();
        bank.append(facing(&corners, out));
    }
    m.try_add_solid(budget, bank, EARTH, Look::Flat);

    for &centre in plan.dashes {
        m.try_add_solid(
            budget,
            dash_solid(b, plan, centre),
            swatch::ROAD_DASH,
            Look::Flat,
        );
    }

    let s = super::fit_scale(b, [60.0, 60.0]);
    let surface_height = |tri: [usize; 3], [p, q]: [f32; 2]| {
        let corners = tri.map(|i| plan.points.get(i).copied().unwrap_or_default());
        height_on(corners, p, q)
    };
    for &(tri, [p, q]) in plan.bushes {
        let h = surface_height(tri, [p, q]);
        m.try_add_solid(
            budget,
            blob(b, p, q, h, [s, 0.75 * s, s]),
            swatch::FOLIAGE_DARK,
            Look::Flat,
        );
    }
    let (tri, [p, q]) = plan.boulder;
    let h = surface_height(tri, [p, q]);
    m.try_add_solid(
        budget,
        blob(b, p, q, h, [1.4 * s, 0.9 * s, 1.2 * s]),
        swatch::ROCK,
        Look::Flat,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLANS: [(&str, &Plan, f32); 4] = [
        ("half peak", &HALF_PEAK, 8.0),
        ("wedge", &WEDGE, 8.0),
        ("far wedge", &WEDGE_FAR, 8.0),
        ("peak", &PEAK, 16.0),
    ];

    fn drawn(plan: &Plan, height: f32, budget: u32) -> Model {
        let site = Site {
            size: [60.0, height, 60.0],
            seed: 7,
            budget,
        };
        let b = site.box3().expect("a box");
        let mut m = Model::new();
        draw(&site, b, plan, &mut site.budget(), &mut m);
        m
    }

    #[test]
    fn road_and_dashes_face_upward() {
        for (name, plan, height) in PLANS {
            let b = Box3::from_size([60.0, height, 60.0]).expect("a box");
            let mut solids = vec![road_solid(b, plan)];
            solids.extend(plan.dashes.iter().map(|&p| dash_solid(b, plan, p)));
            for solid in &solids {
                assert!(!solid.faces.is_empty(), "{name}: a road or dash solid");
                for face in &solid.faces {
                    let n = facet(solid.corners(*face));
                    assert!(n[1] > 0.0, "{name}: decal faces up: {n:?}");
                }
            }
        }
    }

    #[test]
    fn whole_at_200_and_the_same_at_2000() {
        for (name, plan, height) in PLANS {
            let at_200 = drawn(plan, height, 200);
            let at_2000 = drawn(plan, height, 2000);
            assert!(at_200.tris() <= 200, "{name}: {} tris", at_200.tris());
            assert_eq!(at_200.tris(), at_2000.tris(), "{name}: whole at 200");
            let bounds = at_200.bounds().expect("drawn bounds");
            let (lo, hi) = (bounds.min(), bounds.max());
            for axis in 0..3 {
                assert!(
                    (lo[axis] - [-30.0, 0.0, -30.0][axis]).abs() < 1e-3,
                    "{name}: lo axis {axis}: {lo:?}"
                );
                assert!(
                    (hi[axis] - [30.0, height, 30.0][axis]).abs() < 1e-3,
                    "{name}: hi axis {axis}: {hi:?}"
                );
            }
        }
    }
}
