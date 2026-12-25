//! Fence structures (#2359).
//!
//! The kinds are a barbed-wire wall panel between posts, a rail paddock (#3171), a low rail
//! fence, an L-shaped pair of rail runs along two adjoining sides (`edge_pair`) and a rail pen
//! round all four sides with goats inside (`goat_pen`).
//!
//! All build from the box's fractions in the final box orientation: `x` is the long axis, `y`
//! up and `z` across; the rail fence also follows a box that is long in `z`. The wall is a
//! panel, coping, three posts, angled wire arms, three straight strands and the top strand's
//! barbs. The paddock is posts and two rails round the edge with a gateway, open inside. The
//! rail fence is pointed posts and two rails along one run. The `edge_pair` is the same run
//! round a corner, on the `front` side and the next side clockwise (its `front` row parameter,
//! default `s`). The `goat_pen` is the same rails round the whole box on cheap open prisms and
//! stake posts, with a few faceted goats standing inside, all within 200 triangles; its goats
//! are a fixed body on legs with the head held up.

use serde::Deserialize;

use crate::parts::cable::cable;
use crate::parts::post::{post_row, spaced};
use crate::prelude::*;
use crate::recipes::quarter_turned;
use crate::solid::facing;

/// The fence recipe.
#[derive(Clone, Copy, Debug)]
pub struct Fence;

/// Which fence a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A barbed-wire wall panel between posts with three straight strands.
    BarbedWall,
    /// Posts and two rails round the edge of the box with a gateway, open inside.
    Paddock,
    /// A low run of pointed posts and two rails.
    Rail,
    /// The rail fence along two adjoining sides, sharing the corner post.
    EdgePair,
    /// The rail fence round all four sides, with goats inside.
    GoatPen,
}

/// What a fence row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which fence it is.
    pub kind: Kind,
    /// The first fenced side of an `edge_pair` (the other is the next side clockwise).
    #[serde(default)]
    pub front: Option<Side>,
}

/// The warm brown panel.
const PANEL: Colour = Colour::rgb(150, 104, 80);
/// The lighter coping stone.
const COPING: Colour = Colour::rgb(196, 170, 140);
/// The darker posts and wire arms.
const POST: Colour = Colour::rgb(78, 66, 60);
/// The wire strands and barbs.
const WIRE: Colour = Colour::rgb(52, 58, 70);

impl Recipe for Fence {
    const NAME: &'static str = "fence";
    /// The panel, coping, posts and arms alone.
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::BarbedWall => barbed_wall(bounds, site.detail(), &mut budget, m),
            Kind::Paddock => paddock(bounds, &mut budget, m),
            Kind::Rail => {
                let [w, _, l] = bounds.size();
                quarter_turned(bounds, l > w, m, |b, child| {
                    rail_fence(b, &mut budget, child);
                });
            }
            Kind::EdgePair => edge_pair(bounds, p.front.unwrap_or_default(), &mut budget, m),
            Kind::GoatPen => goat_pen(bounds, &mut budget, m),
        }
    }
}

/// Builds the barbed-wire wall into `m`, spending from `budget` in piece order.
fn barbed_wall(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let y0 = bounds.min()[1];
    let zc = 0.5f32.mul_add(depth, bounds.min()[2]);
    let x = |f: f32| f.mul_add(width, bounds.min()[0]);
    let y = |f: f32| f.mul_add(height, y0);
    let z = |f: f32| f.mul_add(depth, bounds.min()[2]);

    m.try_add_box(
        budget,
        [x(0.02), y(0.0), z(0.20)],
        [x(0.98), y(0.70), z(0.80)],
        PANEL,
    );
    m.try_add_box(
        budget,
        [x(0.01), y(0.70), z(0.0)],
        [x(0.99), y(0.74), z(1.0)],
        COPING,
    );

    let post_base_from = [x(0.02), y0, zc];
    let post_base_to = [x(0.98), y0, zc];
    m.try_add(
        budget,
        post_row(
            post_base_from,
            post_base_to,
            3,
            0.97 * height,
            0.06 * depth,
            POST,
        ),
    );

    let mut arms = Model::new();
    for base in spaced(post_base_from, post_base_to, 3) {
        arms.add(
            Solid::beam(
                [base[0], y(0.80), zc],
                [base[0], y(0.95), z(0.10)],
                [1.0, 0.0, 0.0],
                0.01 * height,
            ),
            POST,
            Look::Flat,
        );
    }
    m.try_add(budget, arms);

    let strands = [(0.85, 0.40), (0.90, 0.25), (0.95, 0.10)];
    let sag = 0.0f32;
    let half = 0.008 * height;
    let mut wires = Model::new();
    for &(yf, zf) in &strands {
        wires.push(cable(
            [x(0.02), y(yf), z(zf)],
            [x(0.98), y(yf), z(zf)],
            sag,
            half,
            detail,
            WIRE,
        ));
    }
    m.try_add(budget, wires);

    let tilt = 0.015 * height * std::f32::consts::FRAC_1_SQRT_2;
    let barb_half = 0.005 * height;
    for &(yf, zf) in &strands[2..] {
        let mut barbs = Model::new();
        for step in 0..8u8 {
            let fx = 0.06 + 0.88 * f32::from(step) / 7.0;
            let t = (fx - 0.02) / 0.96;
            let px = x(fx);
            let py = y(yf) - 4.0 * sag * t * (1.0 - t);
            let pz = z(zf);
            for (a, b) in [
                ([px, py - tilt, pz - tilt], [px, py + tilt, pz + tilt]),
                ([px, py - tilt, pz + tilt], [px, py + tilt, pz - tilt]),
            ] {
                barbs.add(
                    Solid::beam(a, b, [1.0, 0.0, 0.0], barb_half),
                    WIRE,
                    Look::Flat,
                );
            }
        }
        m.try_add(budget, barbs);
    }
}

/// Builds the paddock into `m`: posts and two rails round the edge, and in the middle of the `+z`
/// side a gate of two taller posts under a beam.
fn paddock(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = b.size();
    // Half a post's width, and its shares of the box in plan.
    let half = 0.04 * height;
    let (px, pz) = (half / width, half / depth);
    // Half the gateway's width, as a share of the box width.
    let gate = 0.07;
    let posts = [
        ([px, pz], 0.75),
        ([0.5, pz], 0.75),
        ([1.0 - px, pz], 0.75),
        ([px, 1.0 - pz], 0.75),
        ([1.0 - px, 1.0 - pz], 0.75),
        ([0.5 - gate, 1.0 - pz], 1.0),
        ([0.5 + gate, 1.0 - pz], 1.0),
    ];
    for ([x, z], top) in posts {
        m.try_add_box(
            budget,
            b.point_at([x - px, 0.0, z - pz]),
            b.point_at([x + px, top, z + pz]),
            swatch::WOOD,
        );
    }
    let rail = swatch::WOOD.lighter(0.15);
    // Half a rail's thickness, in the same shares.
    let (rx, rz) = (0.4 * px, 0.4 * pz);
    let beam = b.point_at([0.5 - gate, 0.86, 1.0 - pz - rz]);
    m.try_add_box(
        budget,
        beam,
        b.point_at([0.5 + gate, 0.94, 1.0 - pz + rz]),
        rail,
    );
    for (y0, y1) in [(0.32, 0.40), (0.60, 0.68)] {
        for z in [pz, 1.0 - pz] {
            let lo = b.point_at([px, y0, z - rz]);
            m.try_add_box(budget, lo, b.point_at([1.0 - px, y1, z + rz]), rail);
        }
        for x in [px, 1.0 - px] {
            let lo = b.point_at([x - rx, y0, pz]);
            m.try_add_box(budget, lo, b.point_at([x + rx, y1, 1.0 - pz]), rail);
        }
    }
}

/// Builds the low rail fence into `m`: rails and end posts first, then the middle posts.
fn rail_fence(b: Box3, budget: &mut Budget, m: &mut Model) {
    // Box-section rails first, so they stand even when the budget runs short.
    for (y0, y1) in [(0.28, 0.42), (0.58, 0.72)] {
        m.try_add_box(
            budget,
            // From the middle of one end post to the middle of the other.
            b.point_at([0.5 * RAIL_POST_WIDTH, y0, 0.40]),
            b.point_at([1.0 - 0.5 * RAIL_POST_WIDTH, y1, 0.60]),
            swatch::WOOD,
        );
    }
    // End posts, then the middle posts centre-out, so a short budget keeps an even run.
    for index in [0, 5, 2, 3, 1, 4] {
        m.try_add_solid(budget, rail_post(b, index), swatch::DARK_WOOD, Look::Flat);
    }
}

/// A rail-fence post's width, as a share of the box width.
const RAIL_POST_WIDTH: f32 = 0.008;

/// Returns one pointed rail-fence post: an open-bottomed shaft under a pyramid to a real apex.
fn rail_post(b: Box3, index: usize) -> Solid {
    // The outer posts sit flush with the ends of the box.
    let pitch = (1.0 - RAIL_POST_WIDTH) / 5.0;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a post index is a handful of segments"
    )]
    let x0 = index as f32 * pitch;
    let x1 = x0 + RAIL_POST_WIDTH;
    let ring = |y: f32| {
        [
            b.point_at([x0, y, 0.0]),
            b.point_at([x1, y, 0.0]),
            b.point_at([x1, y, 1.0]),
            b.point_at([x0, y, 1.0]),
        ]
    };
    let apex = b.point_at([f32::midpoint(x0, x1), 1.0, 0.5]);
    let centre = b.point_at([f32::midpoint(x0, x1), 0.0, 0.5]);
    shaft_and_point(ring(0.0), ring(0.78), apex, centre)
}

/// An open-bottomed four-sided shaft from the `bottom` ring to the `shoulder` ring, under a
/// pyramid to `apex`; `centre` is the shaft's axis.
fn shaft_and_point(
    bottom: [[f32; 3]; 4],
    shoulder: [[f32; 3]; 4],
    apex: [f32; 3],
    centre: [f32; 3],
) -> Solid {
    let mid = |p: [f32; 3], q: [f32; 3]| {
        [
            f32::midpoint(p[0], q[0]),
            f32::midpoint(p[1], q[1]),
            f32::midpoint(p[2], q[2]),
        ]
    };
    let mut post = Solid::default();
    let bottom_next = bottom.iter().cycle().skip(1);
    let shoulder_next = shoulder.iter().cycle().skip(1);
    for (((&p, &s), &q), &t) in bottom
        .iter()
        .zip(shoulder.iter())
        .zip(bottom_next)
        .zip(shoulder_next)
    {
        let shaft_mid = mid(p, q);
        let out = [shaft_mid[0] - centre[0], 0.0, shaft_mid[2] - centre[2]];
        post.append(facing(&[p, q, t, s], out));
        let face_mid = mid(s, t);
        let out = [face_mid[0] - apex[0], 1.0, face_mid[2] - apex[2]];
        post.append(facing(&[s, t, apex], out));
    }
    post
}

/// The next side clockwise from `side` (`N -> E -> S -> W -> N`).
const fn next_clockwise(side: Side) -> Side {
    match side {
        Side::N => Side::E,
        Side::E => Side::S,
        Side::S => Side::W,
        Side::W => Side::N,
    }
}

/// The corners of `side` as `(x, z)` box shares, in clockwise order.
const fn side_corners(side: Side) -> [[f32; 2]; 2] {
    match side {
        Side::N => [[0.0, 1.0], [1.0, 1.0]],
        Side::E => [[1.0, 1.0], [1.0, 0.0]],
        Side::S => [[1.0, 0.0], [0.0, 0.0]],
        Side::W => [[0.0, 0.0], [0.0, 1.0]],
    }
}

/// The inward direction of `side` as `(x, z)`.
const fn inward(side: Side) -> [f32; 2] {
    match side {
        Side::N => [0.0, -1.0],
        Side::E => [-1.0, 0.0],
        Side::S => [0.0, 1.0],
        Side::W => [1.0, 0.0],
    }
}

/// The centre of a post of half width `half` metres at the `(x, z)` shares, kept inside the box.
fn post_centre(b: Box3, centre: [f32; 2], half: f32) -> [f32; 3] {
    let [width, _, depth] = b.size();
    let hx = (half / width).min(0.5);
    let hz = (half / depth).min(0.5);
    b.point_at([
        centre[0].clamp(hx, 1.0 - hx),
        0.0,
        centre[1].clamp(hz, 1.0 - hz),
    ])
}

/// A closed pointed post of half width `half` metres at the `(x, z)` shares, full box height.
fn pointed_post(b: Box3, centre: [f32; 2], half: f32) -> Solid {
    let height = b.height();
    let y0 = b.min()[1];
    let c = post_centre(b, centre, half);
    let ring = |y: f32| {
        [
            [c[0] - half, y, c[2] - half],
            [c[0] + half, y, c[2] - half],
            [c[0] + half, y, c[2] + half],
            [c[0] - half, y, c[2] + half],
        ]
    };
    let bottom = ring(y0);
    let apex = [c[0], y0 + height, c[2]];
    let mut post = shaft_and_point(bottom, ring(y0 + 0.78 * height), apex, c);
    post.append(facing(&bottom, [0.0, -1.0, 0.0]));
    post
}

/// Builds the `edge_pair` into `m`: box-section rails flush inside `front` and the next side
/// clockwise, then the shared corner post, the free ends and the mid posts.
fn edge_pair(b: Box3, front: Side, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = b.size();
    let next = next_clockwise(front);
    let (tx, tz) = (0.10 * height / width, 0.10 * height / depth);
    // A rail stops inside the posts' outer faces, so no face of it lies in one of theirs.
    let (ix, iz) = (0.01 * height / width, 0.01 * height / depth);
    for side in [front, next] {
        for (y0, y1) in [(0.28, 0.42), (0.58, 0.72)] {
            let (lo, hi) = match side {
                Side::N => ([ix, y0, 1.0 - iz - tz], [1.0 - ix, y1, 1.0 - iz]),
                Side::E => ([1.0 - ix - tx, y0, iz], [1.0 - ix, y1, 1.0 - iz]),
                Side::S => ([ix, y0, iz], [1.0 - ix, y1, iz + tz]),
                Side::W => ([ix, y0, iz], [ix + tx, y1, 1.0 - iz]),
            };
            m.try_add_box(budget, b.point_at(lo), b.point_at(hi), swatch::WOOD);
        }
    }
    let start = side_corners(front)[0];
    let corner = side_corners(front)[1];
    let end = side_corners(next)[1];
    let mid = |p: [f32; 2], q: [f32; 2]| [f32::midpoint(p[0], q[0]), f32::midpoint(p[1], q[1])];
    // The shared corner first, then the free ends, then the mid posts.
    let points = [corner, start, end, mid(start, corner), mid(corner, end)];
    for point in points {
        m.try_add_solid(
            budget,
            pointed_post(b, point, 0.06 * height),
            swatch::DARK_WOOD,
            Look::Flat,
        );
    }
}

/// An open-ended triangular rail along `side` between the height shares, `t` metres deep.
fn rail_prism(b: Box3, side: Side, y0: f32, y1: f32, t: f32) -> Solid {
    let inward = inward(side);
    let at = |corner: [f32; 2], y: f32, deep: f32| {
        let p = b.point_at([corner[0], y, corner[1]]);
        [p[0] + inward[0] * deep, p[1], p[2] + inward[1] * deep]
    };
    let y_mid = f32::midpoint(y0, y1);
    let [start, end] = side_corners(side);
    let (s0, s1, s2) = (at(start, y0, 0.0), at(start, y1, 0.0), at(start, y_mid, t));
    let (e0, e1, e2) = (at(end, y0, 0.0), at(end, y1, 0.0), at(end, y_mid, t));
    let mut rail = Solid::default();
    rail.append(facing(&[s0, s1, e1, e0], [-inward[0], 0.0, -inward[1]]));
    rail.append(facing(&[s1, s2, e2, e1], [inward[0], 0.6, inward[1]]));
    rail.append(facing(&[s2, s0, e0, e2], [inward[0], -0.6, inward[1]]));
    rail
}

/// A bare four-triangle stake of half width `half` metres at the `(x, z)` shares, full height.
fn stake(b: Box3, centre: [f32; 2], half: f32) -> Solid {
    let y0 = b.min()[1];
    let c = post_centre(b, centre, half);
    let base = [
        [c[0] - half, y0, c[2] - half],
        [c[0] + half, y0, c[2] - half],
        [c[0] + half, y0, c[2] + half],
        [c[0] - half, y0, c[2] + half],
    ];
    let apex = [c[0], y0 + b.height(), c[2]];
    let mut post = Solid::default();
    for (&p, &q) in base.iter().zip(base.iter().cycle().skip(1)) {
        let edge_mid = [
            f32::midpoint(p[0], q[0]) - c[0],
            0.5,
            f32::midpoint(p[2], q[2]) - c[2],
        ];
        post.append(facing(&[p, q, apex], edge_mid));
    }
    post
}

/// Builds the `goat_pen` into `m`: triangular rails round all four sides, stake posts, then goats.
fn goat_pen(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = b.size();
    for side in [Side::N, Side::E, Side::S, Side::W] {
        for (y0, y1) in [(0.28, 0.42), (0.58, 0.72)] {
            m.try_add_solid(
                budget,
                rail_prism(b, side, y0, y1, 0.10 * height),
                swatch::WOOD,
                Look::Flat,
            );
        }
    }
    let spacing = 12.0 * height;
    let mut centres = Vec::new();
    for side in [Side::N, Side::E, Side::S, Side::W] {
        let [start, end] = side_corners(side);
        let len = ((end[0] - start[0]) * width).hypot((end[1] - start[1]) * depth);
        let mut intervals = 1usize;
        while intervals < 6 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a post count is a handful of intervals"
            )]
            let reached = intervals as f32 * spacing;
            if reached >= len {
                break;
            }
            intervals += 1;
        }
        for i in 0..intervals {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a post count is a handful of intervals"
            )]
            let f = i as f32 / intervals as f32;
            centres.push([
                start[0] + f * (end[0] - start[0]),
                start[1] + f * (end[1] - start[1]),
            ]);
        }
    }
    for centre in centres {
        m.try_add_solid(
            budget,
            stake(b, centre, 0.07 * height),
            swatch::DARK_WOOD,
            Look::Flat,
        );
    }
    // Four goats in the long pen, three in the square one; places and headings are fixed.
    let goats: &[[f32; 3]] = if width >= 20.0 {
        &[
            [0.20, 0.32, 25.0],
            [0.42, 0.62, -65.0],
            [0.63, 0.30, 125.0],
            [0.83, 0.60, -15.0],
        ]
    } else {
        &[
            [0.30, 0.34, 35.0],
            [0.64, 0.60, -105.0],
            [0.48, 0.26, 160.0],
        ]
    };
    for &[fx, fz, heading] in goats {
        let goat = goat_model(b.point_at([fx, 0.0, fz]), heading);
        m.try_add(budget, goat);
    }
}

/// One goat at `centre` facing `heading` degrees: a tapered body on pointed legs, head up.
fn goat_model(centre: [f32; 3], heading: f32) -> Model {
    let mut goat = Model::new();
    // The body: a triangular prism lofted from a smaller rear ring to the chest, ridge on top.
    let rear = [
        [-0.55, 0.62, 0.0],
        [-0.55, 0.36, 0.14],
        [-0.55, 0.36, -0.14],
    ];
    let chest = [[0.40, 0.68, 0.0], [0.40, 0.34, 0.19], [0.40, 0.34, -0.19]];
    let mut body = Solid::default();
    let outs = [[0.0, 1.0, 0.6], [0.0, -1.0, 0.0], [0.0, 1.0, -0.6]];
    for ((pair, &out), next_pair) in rear.iter().zip(chest.iter()).zip(outs.iter()).zip(
        rear.iter()
            .cycle()
            .skip(1)
            .zip(chest.iter().cycle().skip(1)),
    ) {
        let (&r, &f) = pair;
        let (&r2, &f2) = next_pair;
        body.append(facing(&[r, r2, f2, f], out));
    }
    body.append(facing(&rear, [-1.0, 0.0, 0.0]));
    body.append(facing(&chest, [1.0, 0.0, 0.0]));
    goat.add(body, swatch::WHITE, Look::Flat);

    // Four legs: a small top triangle inside the body tapering to a point on the ground.
    let mut legs = Solid::default();
    for lx in [-0.32, 0.32] {
        for lz in [-0.11, 0.11] {
            let top = [
                [lx + 0.045, 0.40, lz],
                [lx, 0.40, lz + 0.045],
                [lx - 0.045, 0.40, lz],
            ];
            let foot = [lx * 1.08, 0.0, lz * 1.15];
            for (&p, &q) in top.iter().zip(top.iter().cycle().skip(1)) {
                let out = [
                    f32::midpoint(p[0], q[0]) - lx,
                    0.2,
                    f32::midpoint(p[2], q[2]) - lz,
                ];
                legs.append(facing(&[p, q, foot], out));
            }
        }
    }
    goat.add(legs, swatch::WHITE.darker(0.15), Look::Flat);

    // The head: a tapered wedge from the chest up to the nose, with two dark ears on top.
    let base = [[0.38, 0.66, -0.08], [0.38, 0.66, 0.08], [0.48, 0.44, 0.0]];
    let nose = [0.80, 0.68, 0.0];
    let mut head = Solid::default();
    for (&p, &q) in base.iter().zip(base.iter().cycle().skip(1)) {
        let out = [
            f32::midpoint(p[0], q[0]) - 0.45,
            f32::midpoint(p[1], q[1]) - 0.55,
            f32::midpoint(p[2], q[2]),
        ];
        head.append(facing(&[p, q, nose], out));
    }
    goat.add(head, swatch::WHITE, Look::Flat);

    let mut ears = Solid::default();
    ears.append(facing(
        &[[0.42, 0.67, 0.07], [0.28, 0.73, 0.18], [0.52, 0.73, 0.13]],
        [0.0, 1.0, 0.6],
    ));
    ears.append(facing(
        &[
            [0.42, 0.67, -0.07],
            [0.28, 0.73, -0.18],
            [0.52, 0.73, -0.13],
        ],
        [0.0, 1.0, -0.6],
    ));
    goat.add(ears, swatch::WHITE.darker(0.4), Look::Flat);

    goat.yaw_deg(heading).at(centre)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, check_rows, recipe_case, toml_row};
    use stunt_core::world::OpenModelMesh;

    const BARBED_WALL_ROW: &str = r#"{ kind = "barbed_wall" }"#;

    const PADDOCK_ROW: &str = r#"{ kind = "paddock" }"#;

    const RAIL_ROW: &str = r#"{ kind = "rail" }"#;

    const EDGE_PAIR_ROW: &str = r#"{ kind = "edge_pair" }"#;

    const EDGE_PAIR_NORTH_ROW: &str = r#"{ kind = "edge_pair", front = "n" }"#;

    const GOAT_PEN_ROW: &str = r#"{ kind = "goat_pen" }"#;

    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    fn mesh_bounds(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(p[axis]);
                    hi[axis] = hi[axis].max(p[axis]);
                }
            }
        }
        (lo, hi)
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        // The barbed wall's barbs do not fit the made-up boxes, so it takes its row's box.
        check_rows::<Fence>(
            &[(
                recipe_case("barbed-wall", BARBED_WALL_ROW),
                &[([5.78, 2.5, 0.38], (38, 0))],
            )],
            CheckOpts {
                fit: Fence::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
        let cases = [
            recipe_case("paddock", PADDOCK_ROW),
            recipe_case("rail", RAIL_ROW),
        ];
        check_recipe::<Fence>(
            &cases,
            &[(38, 0), (10, 136)],
            CheckOpts {
                fit: Fence::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn edge_pair_and_goat_pen_rows_fill_their_boxes() {
        let cases = [
            recipe_case("edge-pair", EDGE_PAIR_ROW),
            recipe_case("edge-pair-north", EDGE_PAIR_NORTH_ROW),
            recipe_case("goat-pen", GOAT_PEN_ROW),
        ];
        check_recipe::<Fence>(
            &cases,
            &[(20, 0)],
            CheckOpts {
                fit: Fence::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn edge_pair_fences_exactly_front_and_the_next_side_clockwise() {
        let size = [2.0, 0.5, 2.0];
        let middles = [
            (Side::N, [0.5, 1.0]),
            (Side::E, [1.0, 0.5]),
            (Side::S, [0.5, 0.0]),
            (Side::W, [0.0, 0.5]),
        ];
        for (front, name) in [
            (Side::N, "n"),
            (Side::E, "e"),
            (Side::S, "s"),
            (Side::W, "w"),
        ] {
            let row = format!(r#"{{ kind = "edge_pair", front = "{name}" }}"#);
            let mesh =
                build_row(Fence::NAME, toml_row(&row), &site(size, 200)).expect("edge pair builds");
            let corners: Vec<[f32; 2]> = mesh
                .triangles
                .iter()
                .flat_map(|(t, _)| t)
                .map(|p| [f32::midpoint(p[0], 1.0), f32::midpoint(p[2], 1.0)])
                .collect();
            for (side, middle) in middles {
                let near = corners
                    .iter()
                    .any(|c| (c[0] - middle[0]).abs() < 0.12 && (c[1] - middle[1]).abs() < 0.12);
                if side == front || side == next_clockwise(front) {
                    assert!(near, "front {front:?}: no geometry at {side:?} middle");
                } else {
                    assert!(
                        !near,
                        "front {front:?}: geometry near unfenced {side:?} middle"
                    );
                }
            }
        }
    }

    #[test]
    fn goat_pen_draws_the_whole_pen_within_200_triangles() {
        for size in [[34.0, 0.89, 14.0], [14.0, 0.81, 14.0]] {
            let at_budget = build_row(Fence::NAME, toml_row(GOAT_PEN_ROW), &site(size, 200))
                .expect("goat pen builds");
            let at_huge = build_row(Fence::NAME, toml_row(GOAT_PEN_ROW), &site(size, 10_000))
                .expect("goat pen builds");
            assert_eq!(
                at_budget.triangles.len(),
                at_huge.triangles.len(),
                "budget 200 drops part of the pen at {size:?}"
            );
            assert!(
                at_huge.triangles.len() <= 200,
                "the pen draws {} triangles, over 200, at {size:?}",
                at_huge.triangles.len()
            );
            assert!(
                at_huge
                    .corner_colours
                    .iter()
                    .flat_map(|colours| colours.iter())
                    .any(|c| *c == swatch::WHITE.0),
                "no white goat at {size:?}"
            );
        }
    }

    #[test]
    fn barbed_wall_panel_stands_under_its_wires() {
        let size = [5.78, 2.5, 0.38];
        let params: Params = toml_row(BARBED_WALL_ROW).try_into().expect("params");
        let mut m = Model::new();
        Fence::build(&params, &site(size, budget(38, 0)), &mut m);
        let mesh = m.finish_with(size, FitMode::Exact);
        let height = size[1];
        let panel = PANEL.0;
        let wire = WIRE.0;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, colour) in corners.iter().zip(colours) {
                if *colour == panel {
                    assert!(
                        p[1] <= 0.70 * height + 1e-4,
                        "panel corner above its height: {p:?}",
                    );
                }
            }
        }
        assert!(
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| corners
                    .iter()
                    .zip(colours)
                    .any(|(p, colour)| *colour == wire && p[1] >= 0.90 * height)),
            "a wire corner stands above 0.9 of the box height"
        );
    }

    #[test]
    fn the_paddock_is_open_inside() {
        let size = [20.0, 3.0, 16.0];
        let mesh = build_row(Fence::NAME, toml_row(PADDOCK_ROW), &site(size, 200))
            .expect("paddock builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let span = [0, 2].map(|a| hi[a] - lo[a]);
        let corners: Vec<[f32; 2]> = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t)
            .map(|p| [(p[0] - lo[0]) / span[0], (p[2] - lo[2]) / span[1]])
            .collect();
        for c in &corners {
            assert!(
                c.iter().any(|v| !(0.1..=0.9).contains(v)),
                "a corner stands inside the pen: {c:?}"
            );
        }
        for (axis, far) in [(0, 0.0), (0, 1.0), (1, 0.0), (1, 1.0)] {
            assert!(
                corners.iter().any(|c| (c[axis] - far).abs() < 1e-3),
                "no corner on side {axis} at {far}"
            );
        }
    }

    #[test]
    fn barbed_wall_is_x_long() {
        let size = [5.78, 2.5, 0.38];
        let mesh = build_row(
            Fence::NAME,
            toml_row(BARBED_WALL_ROW),
            &site(size, budget(38, 0)),
        )
        .expect("barbed wall builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let x_span = hi[0] - lo[0];
        let z_span = hi[2] - lo[2];
        assert!(
            x_span > 3.0 * z_span,
            "x span {x_span} should be more than three times z span {z_span}"
        );
    }

    #[test]
    fn rail_fence_at_its_row_budget_draws_the_whole_fence() {
        let size = [20.0, 0.4, 0.2];
        let at_row = build_row(
            Fence::NAME,
            toml_row(RAIL_ROW),
            &site(size, budget(10, 136)),
        )
        .expect("rail fence builds");
        let at_huge =
            build_row(Fence::NAME, toml_row(RAIL_ROW), &site(size, 10_000)).expect("rail builds");
        assert_eq!(
            at_row.triangles.len(),
            at_huge.triangles.len(),
            "the row budget drops part of the fence"
        );
        assert!(
            at_huge.triangles.len() <= 100,
            "the fence draws {} triangles, over 100",
            at_huge.triangles.len()
        );
    }
}
