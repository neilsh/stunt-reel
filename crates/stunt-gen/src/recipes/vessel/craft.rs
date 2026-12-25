//! Small working craft: a minesweeper and a landing craft.

use super::Params;
use super::common::{
    at, box_piece, cut_ring, face_frame, knob, lofted, rods_piece, sec, share_box, taper_piece,
    together, trim_colour,
};
use crate::parts::body::{self, Section};
use crate::parts::mark::{On, mark, rect};
use crate::parts::truss::{self, Pattern};
use crate::prelude::*;
use crate::solid::{dot, facet, facing};

/// A short beamy minesweeper: a blue-banded bridge, a lattice mast and a crane arm that swings
/// a float out to starboard (`-x`).
pub(super) fn minesweeper(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let grey = p.paint.colour();
    let blue = trim_colour(p, swatch::BLUE);
    // The hull keeps to port; the boom swings out to starboard.
    let (x0, x1) = (0.412, 1.0);
    let Some(ship) = share_box(b, x0, x1, 0.0, 1.0, 0.0, 1.0) else {
        return;
    };
    let across = |a: f32| x0 + a * (x1 - x0);
    let hull = |y0: f32, belt: f32, y1: f32, w: f32| -> [Section; 5] {
        [
            sec(0.0, y0, belt, y1, 0.70 * w, 0.88 * w, 0.92 * w),
            sec(0.104, y0, belt, y1, 0.80 * w, 0.96 * w, w),
            sec(0.625, y0, belt, y1, 0.74 * w, 0.96 * w, w),
            sec(0.875, y0, belt, y1 + 0.02, 0.34 * w, 0.56 * w, 0.66 * w),
            sec(1.0, y1 - 0.01, y1, y1 + 0.03, 0.0, 0.02, 0.04),
        ]
    };
    built.try_add(
        budget,
        body::body(ship, &hull(0.0, 0.07, 0.13, 0.90), swatch::BLACK),
    );
    let mut upper = body::body(ship, &hull(0.13, 0.22, 0.29, 1.0), grey);
    // The blue transom, painted on the stern cap.
    let transom = [
        [across(0.14), 0.15],
        [across(0.86), 0.15],
        [across(0.88), 0.27],
        [across(0.12), 0.27],
    ];
    mark(b, On::Back(0.0), 0.002, &transom, blue).lay(&mut upper, &mut Budget(u32::MAX));
    built.try_add(budget, upper);
    let block = |[a0, a1]: [f32; 2], [y0, y1]: [f32; 2], [z0, z1]: [f32; 2], insets, colour| {
        taper_piece(b, across(a0), across(a1), y0, y1, z0, z1, insets, colour)
    };
    let mut house = together([
        block(
            [0.14, 0.86],
            [0.28, 0.42],
            [0.188, 0.458],
            [0.08, 0.08, 0.06, 0.0],
            grey.darker(0.12),
        ),
        block(
            [0.10, 0.90],
            [0.28, 0.46],
            [0.417, 0.688],
            [0.06, 0.06, 0.0, 0.18],
            grey,
        ),
        block(
            [0.16, 0.84],
            [0.46, 0.52],
            [0.427, 0.625],
            [0.0; 4],
            swatch::GLASS,
        ),
        block(
            [0.12, 0.88],
            [0.52, 0.58],
            [0.406, 0.646],
            [0.10, 0.10, 0.08, 0.08],
            grey.lighter(0.25),
        ),
    ]);
    // The stripe under the roof, painted along the bridge glass.
    for side in [On::Left(across(0.16)), On::Right(across(0.84))] {
        let stripe = rect([0.427, 0.625], [0.46, 0.50]);
        mark(b, side, 0.002, &stripe, blue).lay(&mut house, &mut Budget(u32::MAX));
    }
    built.try_add(budget, house);
    let steel = swatch::NAVY_GREY;
    let mid = across(0.5);
    if let Some(mast) = share_box(b, mid - 0.071, mid + 0.071, 0.56, 0.90, 0.427, 0.51) {
        built.try_add(
            budget,
            truss::lattice_tower(mast, 0.35, 2, Pattern::Cross, 0.00912 * b.width(), steel),
        );
    }
    built.try_add(
        budget,
        together([
            rods_piece(
                &[(at(b, mid, 0.88, 0.469), at(b, mid, 1.0, 0.469))],
                0.0811,
                steel,
            ),
            box_piece(
                b,
                mid - 0.101,
                mid + 0.101,
                0.91,
                0.94,
                0.458,
                0.479,
                steel.darker(0.3),
            ),
        ]),
    );
    // The crane: a post, a cranked arm and the float on its wire.
    let foot = across(0.12);
    let arm = swatch::OCHRE;
    built.try_add(
        budget,
        together([
            taper_piece(
                b,
                foot - 0.071,
                foot + 0.071,
                0.29,
                0.44,
                0.063,
                0.125,
                [0.3; 4],
                steel,
            ),
            rods_piece(
                &[
                    (at(b, foot, 0.42, 0.094), at(b, 0.311, 0.70, 0.094)),
                    (at(b, 0.311, 0.70, 0.094), at(b, 0.057, 0.72, 0.094)),
                ],
                0.182,
                arm,
            ),
            rods_piece(
                &[(at(b, 0.057, 0.72, 0.094), at(b, 0.057, 0.34, 0.094))],
                0.0507,
                swatch::BLACK,
            ),
        ]),
    );
    built.try_add(budget, knob(b, [0.062, 0.31, 0.094], 0.71, swatch::BLACK));
    // A gun tub on the foredeck.
    let tub = [across(0.32), across(0.68), 0.729, 0.833];
    built.try_add(
        budget,
        lofted(
            &[
                cut_ring(b, tub, 0.29, [0.0, 0.0]),
                cut_ring(b, tub, 0.36, [0.12, 0.12]),
            ],
            grey.darker(0.2),
        ),
    );
}

/// One flat quad through share points of `b`, facing away from the share point `inside`.
fn panel(b: Box3, corners: [[f32; 3]; 4], inside: [f32; 3], colour: Colour) -> Model {
    let points = corners.map(|[x, y, z]| at(b, x, y, z));
    let [a, c, d, _] = points;
    let normal = facet([a, c, d]);
    let [ix, iy, iz] = at(b, inside[0], inside[1], inside[2]);
    let toward = dot(normal, [ix - a[0], iy - a[1], iz - a[2]]);
    let normal = if toward > 0.0 {
        normal.map(|v| -v)
    } else {
        normal
    };
    let mut model = Model::new();
    model.add(facing(&points, normal), colour, Look::Flat);
    model
}

/// A long low landing craft: an open well, a raked bow ramp and a cabin to starboard at the
/// stern.
pub(super) fn landing_craft(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let rail = 0.66;
    // Plan corners `(x, z)`, stern starboard first: the keel, the gunwale and the well.
    let keel = [[0.075, 0.0], [0.925, 0.0], [0.925, 0.86], [0.075, 0.86]];
    let top = [[0.02, 0.0], [0.98, 0.0], [0.98, 0.985], [0.02, 0.985]];
    let well = [[0.14, 0.05], [0.86, 0.05], [0.86, 0.93], [0.14, 0.93]];
    let p3 = |[x, z]: [f32; 2], y: f32| [x, y, z];
    let middle = [0.5, 0.33, 0.45];
    // The raked bow's line, in plan z at a given height.
    let slope = |y: f32| 0.864 + (0.99 - 0.864) * y / rail;
    // The bow panel's own line, a hair inboard: nothing in the well reaches past it.
    let hull_bow = |y: f32| 0.859 + (0.984 - 0.859) * y / rail;
    let mut shell = Model::new();
    let mut inside = Model::new();
    let next = |ring: [[f32; 2]; 4], i: usize| ring.get((i + 1) % 4).copied().unwrap_or_default();
    for (i, ((k0, t0), w0)) in keel.into_iter().zip(top).zip(well).enumerate() {
        let (k1, t1, w1) = (next(keel, i), next(top, i), next(well, i));
        shell.push(panel(
            b,
            [p3(k0, 0.0), p3(k1, 0.0), p3(t1, rail), p3(t0, rail)],
            middle,
            paint,
        ));
        // The gunwale between the outer side and the well.
        shell.push(panel(
            b,
            [p3(t0, rail), p3(t1, rail), p3(w1, rail), p3(w0, rail)],
            middle,
            paint.lighter(0.1),
        ));
        // The well's walls face inward, away from a point outboard of them. The bow
        // wall (i == 2) is skipped: the ramp slab's inner face closes the well
        // there, and the flat wall would poke through the raked bow. The side
        // walls' bow ends and the floor are trimmed to the bow's slope for the same reason.
        if i != 2 {
            let outboard = [w0[0] + w1[0] - 0.5, 0.4, w0[1] + w1[1] - 0.49];
            let bow_end = |w: [f32; 2], y: f32| {
                if w[1] > 0.9 && i != 0 {
                    [w[0], y, hull_bow(y)]
                } else {
                    p3(w, y)
                }
            };
            inside.push(panel(
                b,
                [
                    bow_end(w0, 0.16),
                    bow_end(w1, 0.16),
                    bow_end(w1, rail),
                    bow_end(w0, rail),
                ],
                outboard,
                paint.darker(0.3),
            ));
        }
    }
    shell.push(panel(b, keel.map(|k| p3(k, 0.0)), middle, swatch::BLACK));
    inside.push(panel(
        b,
        well.map(|[x, z]| [x, 0.16, z.min(hull_bow(0.16))]),
        [0.5, 0.0, 0.5],
        paint.darker(0.45),
    ));
    // A red boot painted along each side.
    let side = |y: f32| 0.075 - (0.075 - 0.02) * y / rail;
    for (x, out) in [(0.0, -1.0), (1.0, 1.0)] {
        let x = |y: f32| (x - side(y)).abs();
        // Along the side, running so that the frame faces out of it.
        let (from, along) = if out < 0.0 {
            (0.0, 0.89)
        } else {
            (0.89, -0.89)
        };
        let frame = face_frame(
            b,
            [x(0.0), 0.0, from],
            [x(0.0), 0.0, from + along],
            [x(0.17), 0.17, from],
        );
        // The boot is longer at its head, as the bow rakes forward.
        let share = |z: f32| (z - from) / along;
        let ring = [
            [share(0.0), 0.0],
            [share(0.86), 0.0],
            [share(0.89), 1.0],
            [share(0.0), 1.0],
        ];
        shell.try_decal(&mut Budget(u32::MAX), &frame, 0.01, &ring, swatch::DARK_RED);
    }
    built.try_add(budget, shell);
    built.try_add(budget, inside);
    // The ramp lies on the raked bow, black bars painted across it.
    // A closed slab on the raked bow, not a flat plate: its outer face is the same
    // plate a hair proud of the shell, and its inner face stands well inboard of
    // the shell, so from the well and from above the face that shows is the ramp's
    // own, facing in, never the shell's outward face behind it.
    // A hair into the well's side walls and just below the gunwale, so no gap shows
    // beside it and no edge face shares a plane with a wall or the gunwale panel.
    let (x0, x1, y0, y1) = (0.139, 0.861, 0.10, rail - 0.01);
    let outer = [
        [x0, y0, slope(y0) + 0.004],
        [x1, y0, slope(y0) + 0.004],
        [x1, y1, slope(y1) + 0.004],
        [x0, y1, slope(y1) + 0.004],
    ];
    let inner = outer.map(|[x, y, z]| [x, y, z - 0.054]);
    let mut ramp = Model::new();
    let mut quad = |corners: [[f32; 3]; 4], out: [f32; 3]| {
        let points = corners.map(|[x, y, z]| at(b, x, y, z));
        ramp.add(facing(&points, out), paint.darker(0.2), Look::Flat);
    };
    quad(outer, [0.0, -1.0, 1.0]);
    quad(inner, [0.0, 1.0, -1.0]);
    quad([outer[0], outer[1], inner[1], inner[0]], [0.0, -1.0, 0.0]);
    quad([outer[2], outer[3], inner[3], inner[2]], [0.0, 1.0, 0.0]);
    quad([outer[3], outer[0], inner[0], inner[3]], [-1.0, 0.0, 0.0]);
    quad([outer[1], outer[2], inner[2], inner[1]], [1.0, 0.0, 0.0]);
    for y in [0.18, 0.30, 0.42, 0.54] {
        let frame = face_frame(
            b,
            [0.0, y, slope(y) + 0.004],
            [1.0, y, slope(y) + 0.004],
            [0.0, y + 0.035, slope(y + 0.035) + 0.004],
        );
        let bar = rect([0.16, 0.84], [0.0, 1.0]);
        ramp.try_decal(&mut Budget(u32::MAX), &frame, 0.002, &bar, swatch::BLACK);
    }
    built.try_add(budget, ramp);
    let mut cabin = taper_piece(
        b,
        0.02,
        0.48,
        rail,
        0.90,
        0.02,
        0.28,
        [0.12, 0.12, 0.08, 0.3],
        paint.lighter(0.1),
    );
    // The window, painted on the cabin's sloped front.
    let frame = face_frame(
        b,
        [0.12, 0.73, 0.2573],
        [0.38, 0.73, 0.2573],
        [0.12, 0.84, 0.2215],
    );
    let pane = rect([0.0, 1.0], [0.0, 1.0]);
    cabin.try_decal(&mut Budget(u32::MAX), &frame, 0.01, &pane, swatch::GLASS);
    built.try_add(budget, cabin);
    built.try_add(
        budget,
        together(
            [[0.0, 0.03], [0.97, 1.0]]
                .map(|[x0, x1]| box_piece(b, x0, x1, 0.52, 0.62, 0.02, 0.90, swatch::BLACK)),
        ),
    );
    // Tyre fenders under the strake.
    let tyres = [0.06, 0.94].into_iter().flat_map(|x| {
        [0.16, 0.34, 0.52, 0.70].map(|z| knob(b, [x, 0.40, z], 0.06 * b.width(), swatch::TYRE))
    });
    built.try_add(budget, together(tyres));
    // Cargo in the well: two crates and a load under a tarpaulin.
    let cargo = |[x0, x1]: [f32; 2], y: f32, [z0, z1]: [f32; 2], insets, colour| {
        taper_piece(b, x0, x1, 0.16, y, z0, z1, insets, colour)
    };
    built.try_add(
        budget,
        together([
            cargo([0.20, 0.46], 0.62, [0.62, 0.74], [0.0; 4], swatch::WOOD),
            cargo(
                [0.54, 0.78],
                0.52,
                [0.66, 0.82],
                [0.0; 4],
                swatch::DARK_WOOD,
            ),
        ]),
    );
    built.try_add(
        budget,
        cargo(
            [0.22, 0.78],
            0.86,
            [0.34, 0.56],
            [0.22, 0.22, 0.10, 0.10],
            swatch::OLIVE_DRAB,
        ),
    );
    // A short mast with a radar bar on the cabin.
    built.try_add(
        budget,
        together([
            rods_piece(
                &[(at(b, 0.25, 0.88, 0.10), at(b, 0.25, 1.0, 0.10))],
                0.016 * b.width(),
                swatch::BLACK,
            ),
            box_piece(b, 0.14, 0.36, 0.95, 1.0, 0.09, 0.11, swatch::WHITE),
        ]),
    );
}
