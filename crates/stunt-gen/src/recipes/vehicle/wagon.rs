//! The airship, horse wagon and street sweeper of the vehicle recipe.

use super::{
    Cx, Feature, box_piece, gouraud_loft, night_box_piece, rod_piece, round_piece, stack_piece,
    tapered_piece,
};
use crate::parts::body::{Section, body, cab};
use crate::parts::wheel::{Wheel, axle};
use crate::prelude::*;
use crate::solid::{Caps, SideShading, Solid, facing, rod};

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
    ];
    let mut rim = Solid::default();
    for pair in rings.windows(2) {
        let [near, far] = pair else {
            continue;
        };
        let edges = |ring: &[[f32; 3]]| -> Vec<([f32; 3], [f32; 3])> {
            ring.iter()
                .copied()
                .zip(ring.iter().copied().cycle().skip(1))
                .collect()
        };
        for ((a, b), (c, d)) in edges(near).into_iter().zip(edges(far)) {
            let quad = [a, b, d, c];
            let [x, y, z] = quad.iter().fold([0.0; 3], |[x, y, z], &[px, py, pz]| {
                [x + px / 4.0, y + py / 4.0, z + pz / 4.0]
            });
            // Mostly across the wheel, so the rim's two sides face apart.
            let [cx0, cy0, cz0] = c;
            let out = [(x - cx0) * 1000.0, (y - cy0) * 0.1, (z - cz0) * 0.1];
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
    model.add(spokes, swatch::DARK_WOOD, Look::Flat);
    model
}

/// A thin board through `ring`, seen from both sides: `out` is the way its near face looks.
fn board(ring: [[f32; 3]; 4], out: [f32; 3], colour: Colour) -> Model {
    let length = out.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
    let back = out.map(|v| -v);
    let [dx, dy, dz] = out.map(|v| 0.012 * v / length);
    let behind = ring.map(|[x, y, z]| [x - dx, y - dy, z - dz]);
    let mut solid = facing(&ring, out);
    solid.append(facing(&behind, back));
    let mut model = Model::new();
    model.add(solid, colour, Look::Flat);
    model
}

/// The canvas tilt: an arched shell open at both ends, its end hoops showing.
fn cover(cx: &Cx) -> Vec<Model> {
    // Each ring's [length share at its foot, extra lean at its crown].
    let rings: [[f32; 2]; 5] = [
        [0.03, -0.03],
        [0.16, 0.0],
        [0.29, 0.0],
        [0.42, 0.0],
        [0.55, 0.03],
    ];
    let arch = |[z, lean]: [f32; 2], shrink: f32| -> Vec<[f32; 3]> {
        (0..9u8)
            .map(|k| {
                let angle = std::f32::consts::PI * f32::from(k) / 8.0;
                let rise = angle.sin().max(0.0).powf(0.6);
                cx.pt(
                    0.5 - 0.44 * shrink * angle.cos(),
                    0.50 + 0.50 * shrink * rise,
                    z + lean * rise,
                )
            })
            .collect()
    };
    let lofted: Vec<Vec<[f32; 3]>> = rings.iter().map(|&at| arch(at, 1.0)).collect();
    let mut shell = Model::new();
    if let Ok(solid) = Solid::loft(&lofted, Caps::Neither, SideShading::Faceted) {
        shell.add(solid, cx.trim, Look::Flat);
    }
    // The lining, seen through the open ends.
    for pair in lofted.windows(2) {
        let [near, far] = pair else { continue };
        for (k, (n, f)) in near.windows(2).zip(far.windows(2)).enumerate() {
            let (&[a, b], &[c, d]) = (n, f) else { continue };
            let angle = std::f32::consts::PI * (k as f32 + 0.5) / 8.0;
            let inward = [angle.cos(), -angle.sin(), 0.0];
            shell.add(
                facing(&[a, b, d, c], inward),
                cx.trim.darker(0.25),
                Look::Flat,
            );
        }
    }
    let mut pieces = vec![shell];
    for at in [rings[0], rings[2], rings[4]] {
        let hoop = arch(at, 0.97);
        let mut model = Model::new();
        for pair in hoop.windows(2) {
            let &[p, q] = pair else { continue };
            model.add(rod(p, q, 0.01, 3), swatch::DARK_WOOD, Look::Flat);
        }
        pieces.push(model);
    }
    pieces
}

/// An open wooden wagon on four spoked wheels, with a seat board and a tongue out the front; with
/// `cover`, a canvas tilt on hoops.
pub(super) fn horse_wagon(cx: &Cx) -> Vec<Model> {
    let wood = cx.paint;
    // Under a canvas tilt the body rides low, on smaller wheels, so the tilt stands over it.
    let (floor, rim_y, radius) = if cx.has(Feature::Cover) {
        (0.28, 0.54, 0.27)
    } else {
        (0.52, 0.94, 0.44)
    };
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
    // Flared side boards, then the tail and foot boards.
    for (foot, rim) in [(0.12f32, 0.03f32), (0.88, 0.97)] {
        let quad = [
            cx.pt(foot, floor + 0.04, 0.02),
            cx.pt(foot, floor + 0.04, 0.56),
            cx.pt(rim, rim_y, 0.59),
            cx.pt(rim, rim_y, 0.0),
        ];
        pieces.push(board(quad, [(rim - foot).signum(), -0.2, 0.0], wood));
    }
    for (foot, rim) in [(0.02f32, 0.0f32), (0.56, 0.59)] {
        let quad = [
            cx.pt(0.12, floor + 0.04, foot),
            cx.pt(0.88, floor + 0.04, foot),
            cx.pt(0.95, rim_y - 0.04, rim),
            cx.pt(0.05, rim_y - 0.04, rim),
        ];
        pieces.push(board(
            quad,
            [0.0, 0.0, (rim - foot).signum()],
            wood.darker(0.12),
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
    if cx.has(Feature::Cover) {
        pieces.extend(cover(cx));
    }
    pieces
}

/// A street sweeper: a hopper body, a sloped cab, a gutter brush under each side and a broom
/// roller on two arms at the tail.
pub(super) fn street_sweeper(cx: &Cx) -> Vec<Model> {
    let (paint, trim) = (cx.paint, cx.trim);
    let bristle = swatch::OLIVE_DRAB.darker(0.1);
    let hopper = |at: f32, y: [f32; 3], half: [f32; 3]| Section {
        at,
        y0: y[0],
        belt: y[1],
        y1: y[2],
        bottom: half[0],
        shoulder: half[1],
        top: half[2],
    };
    let mut pieces = vec![
        tapered_piece(
            cx,
            [0.16, 0.84],
            [0.18, 0.32],
            [0.14, 0.98],
            [0.0; 4],
            swatch::BLACK,
        ),
        body(
            cx.b,
            &[
                hopper(0.15, [0.28, 0.55, 0.90], [0.72, 0.80, 0.62]),
                hopper(0.38, [0.24, 0.55, 1.0], [0.74, 0.82, 0.60]),
                hopper(0.63, [0.24, 0.55, 0.92], [0.74, 0.82, 0.62]),
                hopper(0.74, [0.24, 0.50, 0.78], [0.74, 0.80, 0.66]),
            ],
            paint,
        ),
        cab(
            cx.at([0.10, 0.90], [0.30, 0.82], [0.735, 0.985]),
            0.34,
            trim.lighter(0.1),
            swatch::GLASS,
        ),
        tapered_piece(
            cx,
            [0.10, 0.90],
            [0.18, 0.36],
            [0.92, 1.0],
            [0.04, 0.04, 0.0, 0.2],
            trim.darker(0.1),
        ),
    ];
    let narrow = cx.at([0.12, 0.88], [0.0, 1.0], [0.0, 1.0]);
    let wheel = Wheel::for_detail(0.13 * cx.b.height(), 0.12 * narrow.width(), 0.5, cx.detail);
    for z in [0.40, 0.89] {
        pieces.push(axle(narrow, z, wheel, swatch::TYRE, trim));
    }
    // The gutter brushes, their bristles flaring to the ground.
    for (x, side) in [(0.12, 0.30), (0.88, 0.70)] {
        pieces.push(stack_piece(
            cx,
            [x, 0.68],
            &[[0.0, 0.119], [0.14, 0.074]],
            10,
            bristle,
        ));
        pieces.push(stack_piece(
            cx,
            [x, 0.68],
            &[[0.14, 0.079], [0.20, 0.05]],
            10,
            swatch::OCHRE,
        ));
        pieces.push(rod_piece(
            cx,
            [x, 0.19, 0.68],
            [side, 0.32, 0.66],
            0.018,
            6,
            swatch::BLACK,
        ));
    }
    // The rear broom roller on its two arms.
    let [_, height, length] = cx.b.size();
    let radius = 0.14 * height;
    let ring = |x: f32| -> Vec<[f32; 3]> {
        (0..12u8)
            .map(|k| {
                let (s, o) = (std::f32::consts::TAU * f32::from(k) / 12.0).sin_cos();
                cx.pt(x, 0.14 + radius * s / height, 0.07 + radius * o / length)
            })
            .collect()
    };
    pieces.push(gouraud_loft(&[ring(0.10), ring(0.90)], bristle));
    for x in [0.08, 0.92] {
        pieces.push(rod_piece(
            cx,
            [x, 0.14, 0.07],
            [x, 0.40, 0.20],
            0.02,
            6,
            swatch::OCHRE,
        ));
    }
    pieces.push(body(
        cx.at([0.12, 0.88], [0.0, 0.42], [0.0, 1.0]),
        &[
            hopper(0.03, [0.62, 0.68, 0.74], [0.9, 1.0, 0.9]),
            hopper(0.16, [0.72, 0.86, 1.0], [0.9, 1.0, 0.9]),
        ],
        paint.darker(0.15),
    ));
    pieces.push(night_box_piece(
        cx,
        [0.40, 0.60],
        [0.82, 0.90],
        [0.78, 0.84],
        swatch::OCHRE,
    ));
    pieces
}
