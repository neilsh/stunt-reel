//! The airship, horse wagon and street sweeper of the vehicle recipe.

use super::{
    Cx, Feature, box_piece, gouraud_loft, night_box_piece, rod_piece, round_piece, stack_piece,
    tapered_piece,
};
use crate::parts::body::cab;
use stunt_core::sod::ROLL_OPERAND;

use crate::model::Joint;
use crate::parts::paint::Paint;
use crate::parts::wheel::Wheel;
use crate::prelude::*;
use crate::solid::{Caps, Solid, facing, rod};

/// The envelope's `[length share, radius share]` stations from tail to nose.
const ENVELOPE: [[f32; 2]; 8] = [
    [0.0, 0.04],
    [0.06, 0.30],
    [0.20, 0.74],
    [0.33, 1.0],
    [0.66, 1.0],
    [0.84, 0.76],
    [0.95, 0.40],
    [1.0, 0.0],
];

/// A flat tail fin: `points` are shares of the local box in the plane of `axis`, `thick` shares
/// about `level` across it.
fn fin(cx: &Cx, axis: Axis, level: f32, points: &[[f32; 2]], colour: Colour) -> Model {
    let mut model = Model::new();
    let [x0, y0, z0] = cx.b.min();
    let [w, h, l] = cx.b.size();
    // A horizontal fin's outline is (x, z); an upright one's is (y, z).
    let flat = matches!(axis, Axis::Y);
    let metres: Vec<[f32; 2]> = points
        .iter()
        .map(|&[across, along]| {
            let across = if flat {
                x0 + across * w
            } else {
                y0 + across * h
            };
            [across, z0 + along * l]
        })
        .collect();
    let (mid, thick) = if flat {
        (y0 + level * h, 0.03 * h)
    } else {
        (x0 + level * w, 0.02 * w)
    };
    let Ok(profile) = Profile::poly(&metres) else {
        return model;
    };
    let range = mid - thick / 2.0..mid + thick / 2.0;
    if let Ok(solid) = Solid::extrude(&profile, axis, range, Caps::Both) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// A white-or-grey elongated airship: a round envelope with pointed ends, three tail fins and two
/// thin rings, with nothing hung under it.
pub(super) fn airship(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let sides = if cx.detail.facets <= 4 { 8 } else { 16 };
    let centre = [0.5, 0.43];
    let half = [0.40, 0.43];
    let mut pieces = vec![round_piece(cx, centre, half, &ENVELOPE, sides, paint)];
    let fin_colour = paint.darker(0.08);
    for tip in [0.0, 1.0] {
        let root = 0.5 + (tip - 0.5) * 0.30;
        pieces.push(fin(
            cx,
            Axis::Y,
            0.435,
            &[[tip, 0.0], [tip, 0.12], [root, 0.24], [root, 0.03]],
            fin_colour,
        ));
    }
    pieces.push(fin(
        cx,
        Axis::X,
        0.5,
        &[[1.0, 0.0], [1.0, 0.11], [0.62, 0.22], [0.62, 0.03]],
        fin_colour,
    ));
    for z in [0.33, 0.66] {
        pieces.push(round_piece(
            cx,
            centre,
            half.map(|r| r * 1.012),
            &[[z - 0.006, 1.0], [z + 0.006, 1.0]],
            sides,
            paint.darker(0.15),
        ));
    }
    pieces
}

/// A wooden wagon wheel at shares `(x, z)`: an eight-sided tyre rim and four spokes.
fn spoked_wheel(cx: &Cx, x: f32, z: f32, radius: f32) -> Model {
    let base = cx.pt(x, 0.0, z);
    // The rim's lowest corners stand on the floor.
    let c = [
        base[0],
        base[1] + radius * (std::f32::consts::PI / 8.0).cos(),
        base[2],
    ];
    let ring = |r: f32, x: f32| -> Vec<[f32; 3]> {
        (0..8u8)
            .map(|k| {
                let (s, o) = (std::f32::consts::TAU * (f32::from(k) + 0.5) / 8.0).sin_cos();
                [x, c[1] + r * s, c[2] + r * o]
            })
            .collect()
    };
    let (x0, x1) = (c[0] - 0.012, c[0] + 0.012);
    let rings = [
        ring(0.80 * radius, x0),
        ring(radius, x0),
        ring(radius, x1),
        ring(0.80 * radius, x1),
        // Closing band: the rim's inner face, back to the first ring.
        ring(0.80 * radius, x0),
    ];
    let mut rim = Solid::default();
    for (band, pair) in rings.windows(2).enumerate() {
        let [near, far] = pair else {
            continue;
        };
        let edges = |ring: &[[f32; 3]]| -> Vec<([f32; 3], [f32; 3])> {
            ring.iter()
                .copied()
                .zip(ring.iter().copied().cycle().skip(1))
                .collect()
        };
        for ((a, b), (e, d)) in edges(near).into_iter().zip(edges(far)) {
            let quad = [a, b, d, e];
            let [x, y, z] = quad.iter().fold([0.0; 3], |[x, y, z], &[px, py, pz]| {
                [x + px / 4.0, y + py / 4.0, z + pz / 4.0]
            });
            // Mostly across the wheel, so the rim's two sides face apart; the closing
            // inner band faces the hub instead.
            let [cx0, cy0, cz0] = c;
            let radial = if band == 3 { -0.1 } else { 0.1 };
            let out = [(x - cx0) * 1000.0, (y - cy0) * radial, (z - cz0) * radial];
            rim.append(facing(&quad, out));
        }
    }
    let mut spokes = Solid::default();
    for k in 0u8..2 {
        let (s, o) = (std::f32::consts::FRAC_PI_2 * f32::from(k)).sin_cos();
        let r = 0.86 * radius;
        spokes.append(rod(
            [c[0], c[1] - r * s, c[2] - r * o],
            [c[0], c[1] + r * s, c[2] + r * o],
            0.009,
            3,
        ));
    }
    let mut model = Model::new();
    model.add(rim, swatch::TYRE, Look::Flat);
    turn_spokes(&mut model, c, spokes);
    model
}

/// Adds `spokes` to `wheel`, turning about its centre `c` inside the still rim, whose flat sides
/// would make it bob. They are paler than the rim and body so that the turning shows.
fn turn_spokes(wheel: &mut Model, c: [f32; 3], spokes: Solid) {
    let mut turning = Model::new();
    turning.add(spokes, swatch::WOOD, Look::Flat);
    let joint = Joint {
        pivot: c,
        axis: [1.0, 0.0, 0.0],
        operand: ROLL_OPERAND,
    };
    let added = wheel.add_joint(joint, turning).map(|_| ());
    debug_assert!(added.is_ok(), "a wagon wheel's joint: {added:?}");
}

/// A thin board through `ring`, seen from both sides: `out` is the way its near face looks.
///
/// The top rim is always closed; `close_ends` also closes the two side edges, which
/// only the ladder rails do: closing the wagon bed boards' corners too would take
/// 0x412C over its triangle budget.
fn board(ring: [[f32; 3]; 4], out: [f32; 3], colour: Colour, close_ends: bool) -> Model {
    let length = out.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
    let back = out.map(|v| -v);
    let [dx, dy, dz] = out.map(|v| 0.012 * v / length);
    let behind = ring.map(|[x, y, z]| [x - dx, y - dy, z - dz]);
    let mut solid = facing(&ring, out);
    solid.append(facing(&behind, back));
    // Close the top edge (ring edge 2) and, with `close_ends`, the side edges (1 and 3). The bottom stays
    // open: closing it would duplicate the next plank's bottom edge where planks stack.
    let centre = ring.iter().fold([0.0; 3], |[x, y, z], &[px, py, pz]| {
        [x + px / 4.0, y + py / 4.0, z + pz / 4.0]
    });
    let [a, b, c, d] = ring;
    let [e, f, g, h] = behind;
    for (quad, rim) in [
        ([b, c, g, f], close_ends),
        ([c, d, h, g], true),
        ([d, a, e, h], close_ends),
    ] {
        if !rim {
            continue;
        }
        let mid = quad.iter().fold([0.0; 3], |[x, y, z], &[px, py, pz]| {
            [x + px / 4.0, y + py / 4.0, z + pz / 4.0]
        });
        let hint = [mid[0] - centre[0], mid[1] - centre[1], mid[2] - centre[2]];
        solid.append(facing(&quad, hint));
    }
    let mut model = Model::new();
    model.add(solid, colour, Look::Flat);
    model
}

/// A covered-wagon wheel: a ten-sided rim with a dark tread, eight spokes and a hub that
/// sticks out past the rim on the outer face, its lowest rim corners on the floor.
fn covered_wheel(cx: &Cx, x: f32, z: f32, radius_share: f32) -> Model {
    let radius = radius_share * cx.b.height();
    let base = cx.pt(x, 0.0, z);
    let ctr = [
        base[0],
        base[1] + radius * (std::f32::consts::PI / 10.0).cos(),
        base[2],
    ];
    let half = 0.065 * radius;
    let ring = |r: f32, off: f32| -> Vec<[f32; 3]> {
        (0..10u8)
            .map(|k| {
                let (s, o) = (std::f32::consts::TAU * (f32::from(k) + 0.5) / 10.0).sin_cos();
                [ctr[0] + off, ctr[1] + r * s, ctr[2] + r * o]
            })
            .collect()
    };
    let rings = [
        ring(0.80 * radius, -half),
        ring(radius, -half),
        ring(radius, half),
        ring(0.80 * radius, half),
        // Closing band: the rim's inner face, back to the first ring.
        ring(0.80 * radius, -half),
    ];
    let edges = |ring: &[[f32; 3]]| -> Vec<([f32; 3], [f32; 3])> {
        ring.iter()
            .copied()
            .zip(ring.iter().copied().cycle().skip(1))
            .collect()
    };
    let dark = swatch::DARK_WOOD.darker(0.15);
    let mut tread = Solid::default();
    let mut sides = Solid::default();
    for (band, pair) in rings.windows(2).enumerate() {
        let [near, far] = pair else { continue };
        for ((a, b), (e, d)) in edges(near).into_iter().zip(edges(far)) {
            let quad = [a, b, d, e];
            let mid = quad.iter().fold([0.0; 3], |[x, y, z], &[px, py, pz]| {
                [x + px / 4.0, y + py / 4.0, z + pz / 4.0]
            });
            // Mostly across the wheel, so the rim's sides face apart and its tread faces out;
            // the closing inner band faces the hub instead.
            let radial = if band == 3 { -0.1 } else { 0.1 };
            let out = [
                (mid[0] - ctr[0]) * 1000.0,
                (mid[1] - ctr[1]) * radial,
                (mid[2] - ctr[2]) * radial,
            ];
            if band == 1 {
                tread.append(facing(&quad, out));
            } else {
                sides.append(facing(&quad, out));
            }
        }
    }
    let hub_r = 0.19 * radius;
    let mut spokes = Solid::default();
    for k in 0..8u8 {
        let (s, o) = (std::f32::consts::TAU * (f32::from(k) + 0.5) / 8.0).sin_cos();
        let at = |r: f32| [ctr[0], ctr[1] + r * s, ctr[2] + r * o];
        spokes.append(rod(at(0.55 * hub_r), at(0.82 * radius), 0.048 * radius, 3));
    }
    let outward = if x < 0.5 { -1.0 } else { 1.0 };
    spokes.append(rod(
        [ctr[0] - outward * 0.9 * half, ctr[1], ctr[2]],
        [ctr[0] + outward * 2.0 * half, ctr[1], ctr[2]],
        hub_r,
        6,
    ));
    let mut model = Model::new();
    model.add(tread, swatch::TYRE, Look::Flat);
    model.add(sides, dark, Look::Flat);
    turn_spokes(&mut model, ctr, spokes);
    model
}

/// The covered wagon's own plank colour, a greyed brown no paint or swatch names; the island
/// draws it on its warm stone anchor.
const WEATHERED: Colour = Colour::rgb(100, 72, 66);

/// The covered wagon: a deep plank body raked out at both ends under a scalloped canvas tilt
/// on five hoops, big rear wheels, a tail ladder and the tongue out the front. The body is
/// [`WEATHERED`] whatever the row's paint.
fn covered_wagon(cx: &Cx) -> Vec<Model> {
    let wood = WEATHERED;
    let (y_foot, y_rim) = (0.24, 0.53);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let mut pieces = vec![box_piece(
        cx,
        [0.15, 0.85],
        [0.20, 0.27],
        [0.05, 0.57],
        wood,
    )];
    // Side planks flaring out and raked out at the ends; the bottom plank keeps the base shade.
    for (side, x_foot) in [(-1.0f32, 0.14f32), (1.0, 0.86)] {
        for (i, &(lo, hi)) in [(y_foot, 0.337), (0.337, 0.433), (0.433, y_rim)]
            .iter()
            .enumerate()
        {
            let (t0, t1) = (
                (lo - y_foot) / (y_rim - y_foot),
                (hi - y_foot) / (y_rim - y_foot),
            );
            let shade = match i {
                0 => wood,
                1 => wood.lighter(0.06),
                _ => wood.lighter(0.12),
            };
            let at = |t: f32| {
                let x = if side < 0.0 {
                    lerp(x_foot, 0.05, t)
                } else {
                    lerp(x_foot, 0.95, t)
                };
                (x, lerp(0.065, 0.005, t), lerp(0.565, 0.595, t))
            };
            let (x0, z00, z01) = at(t0);
            let (x1, z10, z11) = at(t1);
            let quad = [
                cx.pt(x0, lo, z00),
                cx.pt(x0, lo, z01),
                cx.pt(x1, hi, z11),
                cx.pt(x1, hi, z10),
            ];
            pieces.push(board(quad, [side, 0.0, 0.0], shade, false));
        }
    }
    // Tail and front boards, likewise raked out toward their rim.
    for (fwd, (z_foot, z_rim)) in [(-1.0f32, (0.065f32, 0.005f32)), (1.0, (0.565, 0.595))] {
        for (i, &(lo, hi)) in [(y_foot, 0.385), (0.385, y_rim)].iter().enumerate() {
            let (t0, t1) = (
                (lo - y_foot) / (y_rim - y_foot),
                (hi - y_foot) / (y_rim - y_foot),
            );
            let shade = if i == 0 { wood } else { wood.lighter(0.08) };
            let quad = [
                cx.pt(lerp(0.14, 0.05, t0), lo, lerp(z_foot, z_rim, t0)),
                cx.pt(lerp(0.86, 0.95, t0), lo, lerp(z_foot, z_rim, t0)),
                cx.pt(lerp(0.86, 0.95, t1), hi, lerp(z_foot, z_rim, t1)),
                cx.pt(lerp(0.14, 0.05, t1), hi, lerp(z_foot, z_rim, t1)),
            ];
            pieces.push(board(quad, [0.0, 0.0, fwd], shade, false));
        }
    }
    pieces.push(box_piece(
        cx,
        [0.12, 0.88],
        [0.45, 0.51],
        [0.43, 0.53],
        wood.lighter(0.2),
    ));
    // Axles to the wheels outside the body, the rear pair the larger.
    for (z, r_share) in [(0.13f32, 0.30f32), (0.48, 0.23)] {
        let cy = r_share * (std::f32::consts::PI / 10.0).cos();
        pieces.push(rod_piece(
            cx,
            [0.03, cy, z],
            [0.97, cy, z],
            0.018,
            4,
            swatch::DARK_WOOD.darker(0.1),
        ));
    }
    for x in [0.03, 0.97] {
        pieces.push(covered_wheel(cx, x, 0.13, 0.30));
        pieces.push(covered_wheel(cx, x, 0.48, 0.23));
    }
    // The tongue, with its crossbar for the harness.
    pieces.push(rod_piece(
        cx,
        [0.5, 0.24, 0.52],
        [0.5, 0.14, 1.0],
        0.016,
        4,
        swatch::DARK_WOOD,
    ));
    pieces.push(rod_piece(
        cx,
        [0.28, 0.177, 0.82],
        [0.72, 0.177, 0.82],
        0.012,
        3,
        swatch::DARK_WOOD,
    ));
    // Canvas stations [z, width scale, hem y, crown y, crown lean]: draped over five hoops, it
    // humps at each, creases between them, and sags toward the middle.
    let stations: [[f32; 5]; 11] = [
        [0.020, 1.04, 0.545, 1.000, -0.018],
        [0.045, 1.10, 0.550, 1.000, -0.014],
        [0.090, 0.97, 0.590, 0.915, -0.006],
        [0.160, 1.08, 0.545, 0.955, 0.0],
        [0.230, 0.96, 0.585, 0.880, 0.0],
        [0.300, 1.08, 0.545, 0.935, 0.0],
        [0.370, 0.96, 0.585, 0.880, 0.0],
        [0.440, 1.08, 0.545, 0.955, 0.0],
        [0.510, 0.97, 0.590, 0.915, 0.006],
        [0.555, 1.10, 0.550, 1.000, 0.014],
        [0.580, 1.04, 0.545, 1.000, 0.018],
    ];
    let arch = |st: [f32; 5]| -> Vec<[f32; 3]> {
        let [z, scale, hem, top, lean] = st;
        (0..=8u8)
            .map(|k| {
                let (s, c) = (std::f32::consts::PI * f32::from(k) / 8.0).sin_cos();
                let rise = s.max(0.0).powf(0.6);
                cx.pt(
                    0.5 - 0.42 * scale * c,
                    hem + (top - hem) * rise,
                    z + lean * rise,
                )
            })
            .collect()
    };
    let rings: Vec<Vec<[f32; 3]>> = stations.iter().map(|&st| arch(st)).collect();
    let mut outer = Model::new();
    let mut lining = Model::new();
    for (i, pair) in rings.windows(2).enumerate() {
        let [near, far] = pair else { continue };
        let (Some(&a_st), Some(&b_st)) = (stations.get(i), stations.get(i + 1)) else {
            continue;
        };
        let centre = cx.pt(
            0.5,
            f32::midpoint(a_st[2], b_st[2]),
            f32::midpoint(a_st[0], b_st[0]),
        );
        for k in 0..8usize {
            let (Some(&a), Some(&b), Some(&c), Some(&d)) =
                (near.get(k), near.get(k + 1), far.get(k + 1), far.get(k))
            else {
                continue;
            };
            let quad = [a, b, c, d];
            let mid = quad.iter().fold([0.0; 3], |[x, y, z], &[px, py, pz]| {
                [x + px / 4.0, y + py / 4.0, z + pz / 4.0]
            });
            let out = [mid[0] - centre[0], mid[1] - centre[1], 0.0];
            outer.add(facing(&quad, out), cx.trim, Look::Flat);
            lining.add(
                facing(&quad, out.map(|v| -v)),
                cx.trim.darker(0.4),
                Look::Flat,
            );
        }
    }
    pieces.push(outer);
    pieces.push(lining);
    // A darker rolled edge around each open end.
    let mut hoops = Model::new();
    for &idx in &[0usize, 10] {
        let Some(&st) = stations.get(idx) else {
            continue;
        };
        let near = arch([
            st[0] - 0.007,
            st[1] * 1.025,
            st[2] - 0.003,
            st[3] + 0.005,
            st[4],
        ]);
        let far = arch([
            st[0] + 0.007,
            st[1] * 1.025,
            st[2] - 0.003,
            st[3] + 0.005,
            st[4],
        ]);
        let centre = cx.pt(0.5, st[2], st[0]);
        for k in 0..8usize {
            let (Some(&a), Some(&b), Some(&c), Some(&d)) =
                (near.get(k), near.get(k + 1), far.get(k + 1), far.get(k))
            else {
                continue;
            };
            let quad = [a, b, c, d];
            let mid = quad.iter().fold([0.0; 3], |[x, y, z], &[px, py, pz]| {
                [x + px / 4.0, y + py / 4.0, z + pz / 4.0]
            });
            hoops.add(
                facing(&quad, [mid[0] - centre[0], mid[1] - centre[1], 0.0]),
                cx.trim.darker(0.18),
                Look::Flat,
            );
        }
    }
    pieces.push(hoops);
    // Zigzag lacing from the canvas hem at each hoop down to the body side between hoops.
    for &(hem_x, body_x) in &[(0.035f32, 0.04f32), (0.965, 0.96)] {
        let mut chain: Vec<[f32; 3]> = Vec::new();
        for z in [0.02f32, 0.16, 0.30, 0.44, 0.58] {
            chain.push(cx.pt(hem_x, 0.545, z));
            if z < 0.58 {
                chain.push(cx.pt(body_x, 0.45, z + 0.07));
            }
        }
        let mut solid = Solid::default();
        for pair in chain.windows(2) {
            let &[p, q] = pair else { continue };
            solid.append(rod(p, q, 0.007, 3));
        }
        let mut model = Model::new();
        model.add(solid, swatch::SAND.darker(0.1), Look::Flat);
        pieces.push(model);
    }
    // A short ladder leaning back from the tail floor to the ground, inside the box at the tail.
    let ladder_col = swatch::OCHRE.lighter(0.08);
    let mut ladder = Model::new();
    for x in [0.32f32, 0.68] {
        let quad = [
            cx.pt(x, 0.0, 0.0),
            cx.pt(x, 0.0, 0.036),
            cx.pt(x, 0.275, 0.068),
            cx.pt(x, 0.275, 0.032),
        ];
        ladder.push(board(quad, [1.0, 0.0, 0.0], ladder_col, true));
    }
    for (y, zc) in [(0.07f32, 0.026f32), (0.14, 0.034), (0.21, 0.042)] {
        ladder.push(rod_piece(
            cx,
            [0.32, y, zc],
            [0.68, y, zc],
            0.009,
            4,
            ladder_col,
        ));
    }
    pieces.push(ladder);
    pieces
}

/// A horse wagon: the covered wagon under `Feature::Cover`, else the open wooden wagon.
pub(super) fn horse_wagon(cx: &Cx) -> Vec<Model> {
    if cx.has(Feature::Cover) {
        return covered_wagon(cx);
    }
    let wood = cx.paint;
    let (floor, rim_y, radius) = (0.52, 0.94, 0.44);
    let mut pieces = vec![box_piece(
        cx,
        [0.12, 0.88],
        [floor, floor + 0.06],
        [0.02, 0.56],
        wood.darker(0.1),
    )];
    for z in [0.11, 0.46] {
        for x in [0.02, 0.98] {
            pieces.push(spoked_wheel(cx, x, z, radius * cx.b.height()));
        }
    }
    // Flared side boards, then the tail and foot boards. Their feet sit just below the
    // floor box, so no board face meets a floor face along a shared edge line.
    for (foot, rim) in [(0.12f32, 0.03f32), (0.88, 0.97)] {
        let quad = [
            cx.pt(foot, floor - 0.02, 0.02),
            cx.pt(foot, floor - 0.02, 0.56),
            cx.pt(rim, rim_y, 0.59),
            cx.pt(rim, rim_y, 0.0),
        ];
        pieces.push(board(quad, [(rim - foot).signum(), -0.2, 0.0], wood, false));
    }
    for (foot, rim) in [(0.02f32, 0.0f32), (0.56, 0.59)] {
        let quad = [
            cx.pt(0.12, floor - 0.02, foot),
            cx.pt(0.88, floor - 0.02, foot),
            cx.pt(0.95, rim_y - 0.04, rim),
            cx.pt(0.05, rim_y - 0.04, rim),
        ];
        pieces.push(board(
            quad,
            [0.0, 0.0, (rim - foot).signum()],
            wood.darker(0.12),
            false,
        ));
    }
    pieces.push(box_piece(
        cx,
        [0.06, 0.94],
        [rim_y - 0.04, rim_y + 0.04],
        [0.40, 0.49],
        wood.lighter(0.15),
    ));
    // The tongue, with its crossbar for the harness.
    pieces.push(rod_piece(
        cx,
        [0.5, floor, 0.50],
        [0.5, floor - 0.10, 1.0],
        0.016,
        4,
        swatch::DARK_WOOD,
    ));
    pieces.push(rod_piece(
        cx,
        [0.28, floor - 0.06, 0.82],
        [0.72, floor - 0.06, 0.82],
        0.012,
        3,
        swatch::DARK_WOOD,
    ));
    pieces
}

/// A street sweeper: a round debris tank behind an upright cab, disc brooms ahead of the
/// front corners and a broom roller between the axles.
pub(super) fn street_sweeper(cx: &Cx) -> Vec<Model> {
    let (paint, trim) = (cx.paint, cx.trim);
    let bristle = swatch::DARK_WOOD;
    let mut pieces = vec![
        tapered_piece(
            cx,
            [0.18, 0.82],
            [0.16, 0.31],
            [0.03, 0.88],
            [0.0; 4],
            swatch::BLACK,
        ),
        // The tank, domed at both ends, with two hoops round it.
        round_piece(
            cx,
            [0.5, 0.59],
            [0.40, 0.30],
            &[
                [0.0, 0.55],
                [0.04, 0.88],
                [0.10, 1.0],
                [0.50, 1.0],
                [0.56, 0.80],
            ],
            10,
            paint,
        ),
    ];
    for z in [0.17, 0.40] {
        pieces.push(round_piece(
            cx,
            [0.5, 0.59],
            [0.42, 0.315],
            &[[z, 1.0], [z + 0.03, 1.0]],
            10,
            Paint::Slate.colour(),
        ));
    }
    pieces.push(cab(
        cx.at([0.12, 0.88], [0.28, 0.91], [0.60, 0.90]),
        0.12,
        trim,
        swatch::GLASS,
    ));
    // The exhaust fan's cowl on the tank.
    pieces.push(tapered_piece(
        cx,
        [0.30, 0.70],
        [0.84, 0.97],
        [0.20, 0.36],
        [0.2, 0.2, 0.15, 0.15],
        Paint::Slate.colour(),
    ));
    let narrow = cx.at([0.10, 0.90], [0.0, 1.0], [0.0, 1.0]);
    let wheel = Wheel::for_detail(0.14 * cx.b.height(), 0.12 * narrow.width(), 0.5, cx.detail);
    for z in [0.20, 0.70] {
        pieces.push(cx.road_axle(narrow, z, wheel, trim));
    }
    // The broom roller between the axles.
    let [_, height, length] = cx.b.size();
    let radius = 0.13 * height;
    let ring = |x: f32| -> Vec<[f32; 3]> {
        (0..12u8)
            .map(|k| {
                let (s, o) = (std::f32::consts::TAU * f32::from(k) / 12.0).sin_cos();
                cx.pt(x, 0.13 + radius * s / height, 0.44 + radius * o / length)
            })
            .collect()
    };
    pieces.push(gouraud_loft(&[ring(0.14), ring(0.86)], bristle));
    for x in [0.16, 0.84] {
        pieces.push(rod_piece(
            cx,
            [x, 0.13, 0.44],
            [x, 0.24, 0.44],
            0.02,
            6,
            swatch::OCHRE,
        ));
    }
    // The disc brooms, each on an arm from the chassis.
    for (x, inner) in [(0.14, 0.26), (0.86, 0.74)] {
        pieces.push(stack_piece(
            cx,
            [x, 0.924],
            &[[0.0, 0.14], [0.10, 0.085]],
            10,
            bristle,
        ));
        pieces.push(stack_piece(
            cx,
            [x, 0.924],
            &[[0.10, 0.09], [0.16, 0.05]],
            10,
            swatch::OCHRE,
        ));
        pieces.push(rod_piece(
            cx,
            [x, 0.15, 0.924],
            [inner, 0.24, 0.86],
            0.018,
            6,
            swatch::BLACK,
        ));
    }
    // The rear bumper with its tail lamps, and the head lamps on the cab front.
    pieces.push(box_piece(
        cx,
        [0.16, 0.84],
        [0.18, 0.30],
        [0.01, 0.05],
        swatch::BLACK,
    ));
    for x in [[0.18, 0.30], [0.70, 0.82]] {
        pieces.push(box_piece(cx, x, [0.21, 0.27], [0.0, 0.012], swatch::RED));
    }
    cx.shine(&mut pieces, &[paint, trim], swatch::GLASS);
    for x in [[0.18, 0.30], [0.70, 0.82]] {
        pieces.push(night_box_piece(
            cx,
            x,
            [0.31, 0.37],
            [0.895, 0.91],
            swatch::WHITE,
        ));
    }
    pieces.push(night_box_piece(
        cx,
        [0.40, 0.60],
        [0.91, 1.0],
        [0.68, 0.76],
        swatch::OCHRE,
    ));
    pieces
}
