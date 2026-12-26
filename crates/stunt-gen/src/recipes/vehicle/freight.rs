//! Freight and steam rail stock, and the streetcar, of the vehicle recipe.

use super::rail::bogies;
use super::{
    Cx, Feature, box_piece, night_box_piece, painted, painted_sides, rod_piece, round_piece, shade,
    stack_piece, tapered_piece,
};
use crate::parts::body::{Section, body};
use crate::parts::mark::{On, on_points, rect};
use crate::parts::paint::Paint;
use crate::parts::wheel::{Wheel, axle, bogie};
use crate::prelude::*;
use crate::solid::{Caps, SideShading, Solid, rod};

/// A section with the given bottom, belt and top half-widths about the centre line.
fn section(at: f32, y: [f32; 2], belt: f32, widths: [f32; 3]) -> Section {
    let [bottom, shoulder, top] = widths;
    Section {
        at,
        y0: y[0],
        belt,
        y1: y[1],
        bottom,
        shoulder,
        top,
    }
}

/// A steam engine at the nose with its coupled open tender at the tail.
///
/// Pieces come in budget order: boiler, cab, tender and wheels first, fittings last.
pub(super) fn steam_locomotive(cx: &Cx) -> Vec<Model> {
    let (paint, trim) = (cx.paint, cx.trim);
    let width = cx.b.width();
    // The row trim is the red accent colour; hubs stay grey and the running board dark.
    let hub = swatch::GREY.darker(0.25);
    let mut pieces = vec![round_piece(
        cx,
        [0.5, 0.58],
        [0.27, 0.20],
        &[[0.54, 1.0], [0.89, 1.0]],
        12,
        paint,
    )];
    // The smokebox: the boiler's front end in a lighter matte black, ending in a flat face.
    pieces.push(round_piece(
        cx,
        [0.5, 0.58],
        [0.27, 0.20],
        &[[0.885, 1.0], [0.915, 0.72], [0.922, 0.45]],
        12,
        swatch::BLACK.lighter(0.18),
    ));
    // Thin gold bands ring the boiler, standing just proud of its surface.
    for z in [0.605, 0.715] {
        pieces.push(round_piece(
            cx,
            [0.5, 0.58],
            [0.27, 0.20],
            &[[z, 1.03], [z + 0.011, 1.03]],
            12,
            swatch::GOLD,
        ));
    }
    // A small red number disc stands proud of the centre of the smokebox face.
    pieces.push(rod_piece(
        cx,
        [0.5, 0.58, 0.916],
        [0.5, 0.58, 0.94],
        0.055 * width,
        6,
        trim,
    ));

    // The cab: a body with chamfered sides, open side windows and a curved five-facet roof.
    let shell = cx.at([0.10, 0.90], [0.22, 0.86], [0.37, 0.55]);
    let widths = [0.86, 1.0, 0.90];
    let mut windows = body(
        shell,
        &[
            section(0.0, [0.0, 1.0], 0.53, widths),
            section(1.0, [0.0, 1.0], 0.53, widths),
        ],
        paint,
    );
    let r = 0.01 * width;
    // Each side pane lies just proud of the leaning upper side, in a slightly larger red frame
    // that sits between the pane and the cab side so a red border shows round the glass.
    for side in [-1.0f32, 1.0] {
        let lean = |rise: f32, z: f32, proud: f32| {
            let half = 0.40 * (1.0 - 0.10 * rise);
            cx.pt(0.5 + side * (half + proud), 0.56 + 0.30 * rise, z)
        };
        for [near, far] in [[0.388, 0.453], [0.467, 0.532]] {
            let frame = [
                lean(0.07, near - 0.010, 0.002),
                lean(0.07, far + 0.010, 0.002),
                lean(0.91, far + 0.010, 0.002),
                lean(0.91, near - 0.010, 0.002),
            ];
            on_points(&frame, [side, 0.1, 0.0], r, trim).lay(&mut windows, &mut Budget(u32::MAX));
            let quad = [
                lean(0.12, near, 0.004),
                lean(0.12, far, 0.004),
                lean(0.86, far, 0.004),
                lean(0.86, near, 0.004),
            ];
            on_points(&quad, [side, 0.1, 0.0], r, swatch::GLASS)
                .lay(&mut windows, &mut Budget(u32::MAX));
        }
    }
    for (z, out) in [(0.369, -1.0f32), (0.551, 1.0)] {
        let frame = [
            cx.pt(0.24, 0.59, z - out * 0.0005),
            cx.pt(0.76, 0.59, z - out * 0.0005),
            cx.pt(0.76, 0.82, z - out * 0.0005),
            cx.pt(0.24, 0.82, z - out * 0.0005),
        ];
        on_points(&frame, [0.0, 0.0, out], r, trim).lay(&mut windows, &mut Budget(u32::MAX));
        let quad = [
            cx.pt(0.26, 0.61, z),
            cx.pt(0.74, 0.61, z),
            cx.pt(0.74, 0.80, z),
            cx.pt(0.26, 0.80, z),
        ];
        on_points(&quad, [0.0, 0.0, out], r, swatch::GLASS)
            .lay(&mut windows, &mut Budget(u32::MAX));
    }
    pieces.push(windows);
    let mut roof = Model::new();
    let arch = [
        [-1.0f32, 0.86],
        [-0.72, 0.95],
        [-0.28, 1.0],
        [0.28, 1.0],
        [0.72, 0.95],
        [1.0, 0.86],
    ];
    let ring = |z: f32| -> Vec<[f32; 3]> {
        arch.iter()
            .map(|&[x, y]| cx.pt(0.5 + 0.42 * x, y, z))
            .collect()
    };
    if let Ok(solid) = Solid::loft(&[ring(0.36), ring(0.56)], Caps::Both, SideShading::Faceted) {
        roof.add(solid, paint.lighter(0.12), Look::Flat);
    }
    pieces.push(roof);
    // A thin red line runs along each lower edge of the cab roof, just proud of it.
    for x in [[0.074, 0.094], [0.906, 0.926]] {
        pieces.push(box_piece(cx, x, [0.845, 0.878], [0.362, 0.558], trim));
    }

    // The tender: sides flared at the top, open over a faceted heap of coal.
    pieces.push(body(
        cx.at([0.12, 0.88], [0.22, 0.62], [0.0, 0.32]),
        &[
            section(0.0, [0.0, 1.0], 0.6, [0.82, 0.92, 1.0]),
            section(1.0, [0.0, 1.0], 0.6, [0.82, 0.92, 1.0]),
        ],
        paint,
    ));
    // A thin red line runs along the tender's top edge on each side.
    for x in [[0.098, 0.132], [0.868, 0.902]] {
        pieces.push(box_piece(cx, x, [0.602, 0.634], [0.004, 0.316], trim));
    }
    let coal = swatch::BLACK.darker(0.2);
    pieces.push(body(
        cx.at([0.18, 0.82], [0.60, 0.76], [0.03, 0.29]),
        &[
            section(0.0, [0.0, 0.2], 0.1, [1.0, 1.0, 0.8]),
            section(0.3, [0.0, 1.0], 0.3, [1.0, 0.95, 0.3]),
            section(0.55, [0.0, 0.6], 0.25, [1.0, 0.95, 0.5]),
            section(0.8, [0.0, 0.9], 0.3, [1.0, 0.95, 0.25]),
            section(1.0, [0.0, 0.2], 0.1, [1.0, 1.0, 0.8]),
        ],
        coal,
    ));
    pieces.push(box_piece(
        cx,
        [0.46, 0.54],
        [0.26, 0.30],
        [0.31, 0.38],
        swatch::BLACK,
    ));

    let inner = cx.narrowed([0.08, 0.92]);
    let driver = inner.wheel(0.15, 0.10, 0.45);
    for z in [0.585, 0.677, 0.769] {
        pieces.push(axle(inner.b, z, driver, swatch::TYRE, hub));
    }
    let small = cx.narrowed([0.12, 0.88]);
    let pony = small.wheel(0.08, 0.10, 0.45);
    for z in [0.45, 0.87] {
        pieces.push(axle(small.b, z, pony, swatch::TYRE, hub));
    }
    for z in [[0.02, 0.14], [0.18, 0.30]] {
        let under = cx.at([0.14, 0.86], [0.0, 0.22], z);
        pieces.push(bogie(
            under,
            cx.wheel(0.08, 0.10, 0.45),
            swatch::BLACK,
            swatch::TYRE,
            hub,
        ));
    }

    // Running board, pilot wedge and the frame under the boiler.
    pieces.push(box_piece(
        cx,
        [0.14, 0.86],
        [0.34, 0.39],
        [0.53, 0.93],
        swatch::BLACK.lighter(0.15),
    ));
    // Frame and skirts down to the wheel tops, so no wheel hangs in open air below its body.
    pieces.push(box_piece(
        cx,
        [0.18, 0.82],
        [0.15, 0.42],
        [0.53, 0.90],
        swatch::BLACK,
    ));
    pieces.push(box_piece(
        cx,
        [0.17, 0.83],
        [0.13, 0.26],
        [0.36, 0.55],
        swatch::BLACK,
    ));
    pieces.push(box_piece(
        cx,
        [0.18, 0.82],
        [0.11, 0.26],
        [0.01, 0.31],
        swatch::BLACK,
    ));
    pieces.push(body(
        cx.at([0.18, 0.82], [0.04, 0.34], [0.92, 1.0]),
        &[
            section(0.0, [0.0, 1.0], 0.5, [1.0, 1.0, 0.8]),
            section(1.0, [0.0, 0.3], 0.15, [0.3, 0.3, 0.2]),
        ],
        trim,
    ));
    // Black slats lie just proud of the pilot's sloping top face, which falls from y 0.34 at
    // z 0.92 to y 0.13 at z 1.0.
    let slope_y = |z: f32| 0.34 - 2.625 * (z - 0.92) + 0.012;
    for (x, z_end) in [(0.42f32, 0.972f32), (0.5, 0.99), (0.58, 0.972)] {
        pieces.push(rod_piece(
            cx,
            [x, slope_y(0.938), 0.938],
            [x, slope_y(z_end), z_end],
            0.011 * width,
            4,
            swatch::BLACK,
        ));
    }

    pieces.push(stack_piece(
        cx,
        [0.5, 0.83],
        &[[0.74, 0.07], [0.90, 0.08], [0.96, 0.13], [1.0, 0.13]],
        10,
        paint,
    ));
    // A thin dark-red rim rings the chimney just below its top.
    pieces.push(stack_piece(
        cx,
        [0.5, 0.83],
        &[[0.962, 0.137], [0.998, 0.137]],
        10,
        swatch::DARK_RED,
    ));
    // Both boiler domes: a red drum carrying a black domed cap.
    for z in [0.64, 0.755] {
        pieces.push(stack_piece(
            cx,
            [0.5, z],
            &[[0.72, 0.12], [0.845, 0.118]],
            8,
            trim,
        ));
        pieces.push(stack_piece(
            cx,
            [0.5, z],
            &[[0.84, 0.128], [0.89, 0.11], [0.93, 0.045]],
            8,
            paint,
        ));
    }
    for x in [0.07, 0.93] {
        pieces.push(rod_piece(
            cx,
            [x, 0.15, 0.58],
            [x, 0.15, 0.78],
            0.018 * width,
            6,
            swatch::CHROME,
        ));
    }
    pieces.push(night_box_piece(
        cx,
        [0.43, 0.57],
        [0.62, 0.72],
        [0.915, 0.94],
        swatch::WHITE,
    ));
    pieces
}

/// A faceted loft through `rings`, empty when the loft refuses them.
fn faceted_loft(rings: &[Vec<[f32; 3]>], colour: Colour) -> Model {
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(rings, Caps::Both, SideShading::Faceted) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// A short tall streetcar: angled ends with windows, skirt and waist bands, a raised round roof,
/// a trolley pole and a head lamp.
pub(super) fn streetcar(cx: &Cx) -> Vec<Model> {
    let ends = |b: Box3, colour: Colour| {
        let ring = |at: f32, half: f32| section(at, [0.0, 1.0], 0.5, [half; 3]);
        body(
            b,
            &[
                ring(0.0, 0.55),
                ring(0.10, 1.0),
                ring(0.90, 1.0),
                ring(1.0, 0.55),
            ],
            colour,
        )
    };
    let roof = {
        let ring = |z: f32, scale: f32| -> Vec<[f32; 3]> {
            [
                [-1.0f32, 0.0],
                [1.0, 0.0],
                [0.86, 0.55],
                [0.45, 1.0],
                [-0.45, 1.0],
                [-0.86, 0.55],
            ]
            .map(|[x, y]| cx.pt(0.5 + 0.40 * scale * x, 0.78 + 0.13 * scale * y, z))
            .to_vec()
        };
        faceted_loft(
            &[
                ring(0.06, 0.62),
                ring(0.13, 1.0),
                ring(0.87, 1.0),
                ring(0.94, 0.62),
            ],
            swatch::BLACK.lighter(0.1),
        )
    };
    let mut shell = ends(cx.at([0.02, 0.98], [0.16, 0.78], [0.004, 0.996]), cx.paint);
    // Skirt and waist bands: two sides, two ends and four angled corners each.
    // Body rings: half .55 of .48 at the ends, whole from a tenth in.
    let (z0, z1) = (0.004f32, 0.996f32);
    let c = |x: f32, y: f32, z: f32| cx.pt(x, y, z);
    for y in [[0.16, 0.22], [0.37, 0.40]] {
        painted_sides(
            &mut shell,
            cx,
            [0.02, 0.98],
            [z0 + 0.0992, z1 - 0.0992],
            y,
            cx.trim,
        );
        for on in [On::Front(z1), On::Back(z0)] {
            painted(&mut shell, cx, on, 0.002, &rect([0.236, 0.764], y), cx.trim);
        }
        for side in [-1.0f32, 1.0] {
            for (end, out) in [(z1, 1.0f32), (z0, -1.0)] {
                let q = [
                    (0.264, 0.0, y[0]),
                    (0.48, 0.0992, y[0]),
                    (0.48, 0.0992, y[1]),
                    (0.264, 0.0, y[1]),
                ]
                .map(|(h, back, level)| c(0.5 + side * h, level, end - out * back));
                on_points(&q, [side, 0.0, out], 0.005 * cx.b.width(), cx.trim)
                    .lay(&mut shell, &mut Budget(u32::MAX));
            }
        }
    }
    for z in [0.17, 0.31, 0.45, 0.59, 0.73] {
        painted_sides(
            &mut shell,
            cx,
            [0.02, 0.98],
            [z, z + 0.10],
            [0.45, 0.68],
            swatch::GLASS,
        );
    }
    // A wide window on each end, with a narrow one on each angled corner beside it.
    for (end, out) in [(0.996f32, 1.0f32), (0.004, -1.0)] {
        let on = if out > 0.0 {
            On::Front(end)
        } else {
            On::Back(end)
        };
        painted(
            &mut shell,
            cx,
            on,
            0.002,
            &rect([0.36, 0.64], [0.45, 0.70]),
            swatch::GLASS,
        );
        for side in [-1.0f32, 1.0] {
            // `u` runs from the end face's edge to the body side.
            let at = |u: f32, y: f32| {
                cx.pt(
                    0.5 + side * (0.264 + u * 0.216 + 0.004),
                    y,
                    end - out * (u * 0.0992 - 0.003),
                )
            };
            let ring = [at(0.2, 0.45), at(0.8, 0.45), at(0.8, 0.70), at(0.2, 0.70)];
            on_points(&ring, [side, 0.0, out], 0.01 * cx.b.width(), swatch::GLASS)
                .lay(&mut shell, &mut Budget(u32::MAX));
        }
    }
    let mut pieces = vec![shell, roof];
    let wheel = cx.wheel(0.09, 0.14, 0.4);
    for z in [[0.10, 0.34], [0.66, 0.90]] {
        pieces.push(bogie(
            cx.at([0.12, 0.88], [0.0, 0.20], z),
            wheel,
            swatch::BLACK,
            swatch::TYRE,
            swatch::CHROME,
        ));
    }
    let mut lamp = Model::new();
    lamp.add(
        rod(
            cx.pt(0.5, 0.32, 0.996),
            cx.pt(0.5, 0.32, 1.006),
            0.04 * cx.b.height(),
            8,
        ),
        swatch::WHITE,
        Look::NightLit,
    );
    pieces.push(lamp);
    // The trolley pole trails back from its base on the roof.
    let thin = 0.014 * cx.b.width();
    pieces.push(box_piece(
        cx,
        [0.42, 0.58],
        [0.90, 0.93],
        [0.56, 0.66],
        swatch::GREY,
    ));
    pieces.push(rod_piece(
        cx,
        [0.5, 0.92, 0.61],
        [0.5, 1.0, 0.12],
        thin,
        4,
        swatch::GREY,
    ));
    pieces
}

/// A domed round tank with straps, a middle dome with a railed walkway and side ladders, on a
/// tapered frame and two bogies.
pub(super) fn tank_car(cx: &Cx) -> Vec<Model> {
    let tank = |stations: &[[f32; 2]], swell: f32, colour: Colour| {
        round_piece(
            cx,
            [0.5, 0.62],
            [0.38 * swell, 0.33 * swell],
            stations,
            12,
            colour,
        )
    };
    let mut pieces = vec![tank(
        &[
            [0.02, 0.55],
            [0.05, 0.92],
            [0.10, 1.0],
            [0.90, 1.0],
            [0.95, 0.92],
            [0.98, 0.55],
        ],
        1.0,
        cx.paint,
    )];
    // The bed spans the box, so the drawing box does not grow round the tank and it stays round.
    pieces.push(tapered_piece(
        cx,
        [0.0, 1.0],
        [0.20, 0.30],
        [0.01, 0.99],
        [0.1, 0.1, 0.03, 0.03],
        swatch::GREY.darker(0.35),
    ));
    pieces.extend(bogies(cx));
    pieces.push(box_piece(
        cx,
        [0.40, 0.60],
        [0.12, 0.21],
        [0.04, 0.96],
        swatch::BLACK,
    ));
    for z in [0.20, 0.50, 0.80] {
        pieces.push(tank(
            &[[z, 1.0], [z + 0.015, 1.0]],
            1.02,
            shade(cx.paint, 0.2),
        ));
    }
    pieces.push(box_piece(
        cx,
        [0.32, 0.68],
        [0.94, 0.955],
        [0.30, 0.70],
        swatch::GREY,
    ));
    pieces.push(stack_piece(
        cx,
        [0.5, 0.50],
        &[[0.93, 0.17], [1.01, 0.17], [1.05, 0.08]],
        10,
        cx.paint,
    ));
    let thin = 0.012 * cx.b.width();
    for x in [0.32, 0.68] {
        pieces.push(rod_piece(
            cx,
            [x, 1.02, 0.30],
            [x, 1.02, 0.70],
            thin,
            4,
            swatch::GREY,
        ));
        for z in [0.30, 0.70] {
            pieces.push(rod_piece(
                cx,
                [x, 0.95, z],
                [x, 1.02, z],
                thin,
                4,
                swatch::GREY,
            ));
        }
    }
    // A ladder up each side to the walkway.
    for x in [0.10, 0.90] {
        for z in [0.45, 0.55] {
            pieces.push(rod_piece(
                cx,
                [x, 0.28, z],
                [x, 0.82, z],
                thin,
                4,
                swatch::GREY,
            ));
        }
        for y in [0.40, 0.52, 0.64, 0.76] {
            pieces.push(rod_piece(
                cx,
                [x, y, 0.45],
                [x, y, 0.55],
                thin,
                4,
                swatch::GREY,
            ));
        }
    }
    pieces
}

/// A flat plank deck on a fish-belly underframe and two bogies; with `logs`, a low deck under a
/// stack of twelve round logs held by stakes.
pub(super) fn flat_car(cx: &Cx) -> Vec<Model> {
    let logs = cx.has(Feature::Logs);
    // Without a load the deck is the top of the box; under logs it sits low.
    let (ends, belly, top, deck_top, radius) = if logs {
        (0.17, 0.08, 0.27, 0.36, 0.09)
    } else {
        (0.40, 0.20, 0.75, 1.0, 0.18)
    };
    let rail = |at: f32, y0: f32| section(at, [y0, top], f32::midpoint(y0, top), [1.0; 3]);
    let mut pieces = vec![body(
        cx.at([0.22, 0.78], [0.0, 1.0], [0.01, 0.99]),
        &[
            rail(0.0, ends),
            rail(0.33, belly),
            rail(0.67, belly),
            rail(1.0, ends),
        ],
        cx.paint,
    )];
    let mut deck = tapered_piece(
        cx,
        [0.0, 1.0],
        [top, deck_top],
        [0.0, 1.0],
        [0.03; 4],
        cx.trim,
    );
    // Six plank lines along a bare deck; logs would hide them.
    for k in (1..=6).filter(|_| !logs) {
        let x = k as f32 / 7.0;
        painted(
            &mut deck,
            cx,
            On::Top(deck_top),
            0.02,
            &rect([x - 0.006, x + 0.006], [0.04, 0.96]),
            cx.trim.darker(0.3),
        );
    }
    pieces.push(deck);
    let [width, height, _] = cx.b.size();
    let wheel = Wheel::for_detail(radius * height, 0.10 * width, 0.4, cx.detail);
    for z in [[0.04, 0.30], [0.70, 0.96]] {
        pieces.push(bogie(
            cx.at([0.08, 0.92], [0.0, 2.6 * radius], z),
            wheel,
            swatch::BLACK,
            swatch::TYRE,
            swatch::CHROME,
        ));
    }
    if logs {
        // Rows of five, four and three logs, each log resting in the groove below it.
        let r = (1.0 - deck_top) * height / (2.0 + 2.0 * 3f32.sqrt());
        let mut shades = [swatch::WOOD, swatch::DARK_WOOD, Paint::Brown.colour()]
            .into_iter()
            .cycle();
        for (row, count) in [5u8, 4, 3].into_iter().enumerate() {
            let y = deck_top
                + r * ((std::f32::consts::PI / 8.0).cos() + 3f32.sqrt() * row as f32) / height;
            for k in 0..count {
                let x = 0.5 + (f32::from(k) - f32::from(count - 1) / 2.0) * 2.0 * r / width;
                pieces.push(round_piece(
                    cx,
                    [x, y],
                    [r / width, r / height],
                    &[[0.03, 1.0], [0.97, 1.0]],
                    8,
                    shades.next().unwrap_or(swatch::WOOD),
                ));
            }
        }
        for z in [0.10, 0.37, 0.60, 0.87] {
            for x in [[0.02, 0.06], [0.94, 0.98]] {
                pieces.push(box_piece(cx, x, [deck_top, 0.86], [z, z + 0.03], cx.paint));
            }
        }
    }
    pieces
}

/// A low-sided open wagon with leaning walls, outside ribs and a heaped dark load.
pub(super) fn gondola_car(cx: &Cx) -> Vec<Model> {
    let dark = shade(cx.paint, 0.2);
    let mut pieces = bogies(cx);
    pieces.push(box_piece(
        cx,
        [0.40, 0.60],
        [0.12, 0.23],
        [0.04, 0.96],
        swatch::BLACK,
    ));
    pieces.push(box_piece(
        cx,
        [0.16, 0.84],
        [0.22, 0.30],
        [0.02, 0.98],
        cx.paint,
    ));
    // Side walls lean out by 0.06, with both faces drawn.
    for (foot, lean, thick) in [(0.16f32, -0.06f32, 0.04f32), (0.84, 0.06, -0.04)] {
        let ring = |z: f32| {
            [
                [foot, 0.24],
                [foot + thick, 0.24],
                [foot + lean + thick, 0.62],
                [foot + lean, 0.62],
            ]
            .map(|[x, y]| cx.pt(x, y, z))
            .to_vec()
        };
        pieces.push(faceted_loft(&[ring(0.02), ring(0.98)], cx.paint));
    }
    for z in [[0.02, 0.04], [0.96, 0.98]] {
        let ring = |z: f32| {
            [[0.16, 0.24], [0.84, 0.24], [0.90, 0.62], [0.10, 0.62]]
                .map(|[x, y]| cx.pt(x, y, z))
                .to_vec()
        };
        pieces.push(faceted_loft(&[ring(z[0]), ring(z[1])], cx.paint));
    }
    for i in 0..6 {
        let z = 0.10 + 0.16 * i as f32;
        for (foot, lean) in [(0.155f32, -0.06f32), (0.845, 0.06)] {
            pieces.push(rod_piece(
                cx,
                [foot, 0.24, z],
                [foot + lean, 0.62, z],
                0.018 * cx.b.width(),
                4,
                dark,
            ));
        }
    }
    // The load meets the walls at 0.55 and ridges to the top, falling away at both ends.
    let heap = |at: f32, y1: f32| Section {
        at,
        y0: 0.30,
        belt: 0.55f32.min(y1),
        y1,
        bottom: 0.88,
        shoulder: 0.96,
        top: 0.18,
    };
    pieces.push(body(
        cx.at([0.12, 0.88], [0.0, 1.0], [0.04, 0.96]),
        &[
            heap(0.0, 0.56),
            heap(0.2, 1.0),
            heap(0.5, 0.90),
            heap(0.8, 1.0),
            heap(1.0, 0.56),
        ],
        swatch::BLACK,
    ));
    pieces
}
