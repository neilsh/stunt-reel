//! Half a flat-topped hill with a road climbing its south flank.
//!
//! The west edge (`p = 0`) is cut flat where the next tile continues the hill. The road
//! climbs the low-`q` flank from the ground at the east (`p = 1`) to the plateau at the
//! west edge, and below it an earth bank falls to `q = 0`.

use crate::parts::rock::{surface, tones};
use crate::prelude::*;
use crate::solid::{BallTier, Face, ball, dot, facet, facing};

/// Olive rough grass of the hill; local, as no swatch is this olive, and picked by eye on the sheet.
const OLIVE: Colour = Colour::hex(0x58_6a_1e);
/// Earth brown of the bank below the road; local and picked by eye to read apart from the olive.
const EARTH: Colour = Colour::hex(0x6e_5e_36);

/// Centres of the white-grey dashes along the road, as `p` shares.
const DASH_CENTRES: [f32; 5] = [0.14, 0.30, 0.46, 0.60, 0.78];

/// The road's high-`q` edge as `[p, q, h]` stations.
const ROAD_UP: [[f32; 3]; 3] = [[0.0, 0.250, 1.0], [0.75, 0.040, 0.0], [1.0, 0.0, 0.0]];
/// The road's low-`q` edge as `[p, q, h]` stations; heights follow `max(0, 1 - p / 0.75)`.
const ROAD_LOW: [[f32; 3]; 3] = [[0.0, 0.180, 1.0], [0.75, 0.0, 0.0], [1.0, 0.0, 0.0]];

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
fn road_solid(b: Box3) -> Solid {
    let lift = lift_share(b);
    let mut solid = Solid::default();
    let mut prev: Option<[[f32; 3]; 2]> = None;
    for p in [0.0, 0.75, 1.0] {
        let [uq, uh] = along(&ROAD_UP, p);
        let [lq, lh] = along(&ROAD_LOW, p);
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
fn dash_solid(b: Box3, centre_p: f32) -> Solid {
    let lift = lift_share(b);
    let corner = |p: f32, side: f32| {
        let [uq, uh] = along(&ROAD_UP, p);
        let [lq, lh] = along(&ROAD_LOW, p);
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

/// Half a flat-topped olive hill in a 60 × 8 × 60 m box, drawn whole within 200
/// triangles: the plateau at `h = 1` over `p` 0..0.26, `q` 0.25..0.75, falling north to
/// `q = 1`, east to a point at `p = 0.75, q = 0.50` and south to the road edge
/// `A-H-I`; its west face cut flat at `p = 0`. A road ribbon climbs its low-`q` flank
/// from `[1, 0, 0]` to the plateau, over an earth bank down to `q = 0`, with five
/// centre dashes, three bushes on the north and east slopes and a boulder at the foot
/// of the north slope.
pub(super) fn draw(site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    // A B C D E F G H I J, as [p, q, h].
    #[rustfmt::skip]
    let points: [[f32; 3]; 10] = [
        [0.00, 0.250, 1.0], [0.24, 0.36, 1.0], [0.26, 0.74, 1.0], [0.00, 0.75, 1.0],
        [0.00, 1.00, 0.0], [0.50, 1.00, 0.0], [0.75, 0.50, 0.0],
        [0.50, 0.11, 0.333], [0.70, 0.054, 0.067], [0.45, 0.78, 0.45],
    ];
    // Plateau A-B-C-D; north slope D-C-F-E; east slope fanned about J over the quad
    // B-C-F-G; south slope toward the road fanned about H. Together they cover the
    // polygon A-H-I-G-F-E-D without overlap.
    #[rustfmt::skip]
    let tris: [[usize; 3]; 11] = [
        [0, 1, 2], [0, 2, 3],
        [3, 2, 5], [3, 5, 4],
        [1, 2, 9], [2, 5, 9], [5, 6, 9], [6, 1, 9],
        [7, 0, 1], [7, 1, 6], [7, 6, 8],
    ];
    // On a tile edge (A, D, E at p = 0; E, F at q = 1) or on the road (A, H, I).
    let fixed = [0usize, 3, 4, 5, 7, 8];
    let mut rng = site.rng("half-peak-hill");
    let hill = surface(b, &points, &tris, 1, &fixed, &mut rng);
    let colours = tones(&hill, OLIVE, &mut rng);
    let mut child = Model::new();
    child.add_painted(hill, colours, Look::Flat);
    m.try_add(budget, child);
    let shades = [OLIVE.darker(0.09).0, OLIVE.0, OLIVE.lighter(0.06).0];
    m.ground(GroundKind::Grass, |c| shades.contains(&c));

    m.try_add_solid(budget, road_solid(b), swatch::ROAD, Look::Flat);
    m.ground(GroundKind::Tarmac, |c| c == swatch::ROAD.0);

    // The earth bank: from the road's low edge down to q = 0, its west end closed at p = 0.
    let mut bank = Solid::default();
    bank.append(facing(
        &[
            at(b, 0.0, 0.0, 0.0),
            at(b, 0.75, 0.0, 0.0),
            at(b, 0.0, 0.180, 1.0),
        ],
        [0.0, 0.2, -1.0],
    ));
    bank.append(facing(
        &[
            at(b, 0.0, 0.0, 0.0),
            at(b, 0.0, 0.250, 0.0),
            at(b, 0.0, 0.250, 1.0),
            at(b, 0.0, 0.180, 1.0),
        ],
        [1.0, 0.0, 0.0],
    ));
    m.try_add_solid(budget, bank, EARTH, Look::Flat);

    for centre in DASH_CENTRES {
        m.try_add_solid(budget, dash_solid(b, centre), swatch::ROAD_DASH, Look::Flat);
    }

    let [_pa, pb, _pc, pd, pe, pf, pg, _ph, _pi, pj] = points;
    for (tri, [p, q]) in [
        ([pd, pf, pe], [0.18, 0.90]),
        ([pg, pb, pj], [0.52, 0.60]),
        ([pf, pg, pj], [0.55, 0.75]),
    ] {
        let h = height_on(tri, p, q);
        m.try_add_solid(
            budget,
            blob(b, p, q, h, [1.0, 0.75, 1.0]),
            swatch::FOLIAGE_DARK,
            Look::Flat,
        );
    }
    let h = height_on([pd, pf, pe], 0.35, 0.96);
    m.try_add_solid(
        budget,
        blob(b, 0.35, 0.96, h, [1.4, 0.9, 1.2]),
        swatch::ROCK,
        Look::Flat,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(budget: u32) -> Model {
        let site = Site {
            size: [60.0, 8.0, 60.0],
            seed: 7,
            budget,
        };
        let b = site.box3().expect("a 60x8x60 box");
        let mut m = Model::new();
        draw(&site, b, &mut site.budget(), &mut m);
        m
    }

    #[test]
    fn road_and_dashes_face_upward() {
        let b = Box3::from_size([60.0, 8.0, 60.0]).expect("a 60x8x60 box");
        let mut solids = vec![road_solid(b)];
        solids.extend(DASH_CENTRES.iter().map(|&p| dash_solid(b, p)));
        for solid in &solids {
            assert!(!solid.faces.is_empty(), "a road or dash solid");
            for face in &solid.faces {
                let n = facet(solid.corners(*face));
                assert!(n[1] > 0.0, "decal faces up: {n:?}");
            }
        }
    }

    #[test]
    fn whole_at_200_and_the_same_at_2000() {
        let at_200 = drawn(200);
        let at_2000 = drawn(2000);
        assert!(at_200.tris() > 0, "something drawn");
        assert!(at_200.tris() <= 200, "within budget: {}", at_200.tris());
        assert_eq!(
            at_200.tris(),
            at_2000.tris(),
            "the same whole piece at either budget"
        );
        let bounds = at_200.bounds().expect("drawn bounds");
        let (lo, hi) = (bounds.min(), bounds.max());
        for axis in 0..3 {
            assert!(
                (lo[axis] - [-30.0, 0.0, -30.0][axis]).abs() < 1e-3,
                "lo axis {axis}: {lo:?}"
            );
            assert!(
                (hi[axis] - [30.0, 8.0, 30.0][axis]).abs() < 1e-3,
                "hi axis {axis}: {hi:?}"
            );
        }
    }
}
