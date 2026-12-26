//! Rail kinds of the vehicle recipe: freight cars, a coach, a caboose and a diesel.

use super::{Cx, Feature, box_piece, painted, painted_sides, rod_piece, shade, tapered_piece};
use crate::parts::body::{Section, body};
use crate::parts::mark::{On, mark, on_points, rect, roundel};
use crate::parts::wheel::{axle, bogie};
use crate::prelude::*;
use crate::solid::{Caps, SideShading, Solid};

/// Two two-axle bogies under a rail car, as black-framed small wheels.
pub(super) fn bogies(cx: &Cx) -> Vec<Model> {
    let wheel = cx.wheel(0.09, 0.14, 0.4);
    vec![
        bogie(
            cx.at([0.10, 0.90], [0.0, 0.26], [0.04, 0.30]),
            wheel,
            swatch::BLACK,
            swatch::TYRE,
            swatch::CHROME,
        ),
        bogie(
            cx.at([0.10, 0.90], [0.0, 0.26], [0.70, 0.96]),
            wheel,
            swatch::BLACK,
            swatch::TYRE,
            swatch::CHROME,
        ),
    ]
}

/// A freight box car on two bogies: plain, ribbed, doored, or opened over a missile.
pub(super) fn box_car(cx: &Cx) -> Vec<Model> {
    if cx.has(Feature::Missile) {
        return missile_car(cx);
    }
    let mut pieces = box_car_body(cx);
    let roof = if cx.has(Feature::RoundRoof) {
        arch_roof(cx, [0.03, 0.97])
    } else {
        tapered_piece(
            cx,
            [0.12, 0.88],
            [0.88, 0.97],
            [0.03, 0.97],
            [0.3, 0.3, 0.0, 0.0],
            shade(cx.paint, 0.15),
        )
    };
    pieces.insert(2, roof);
    pieces
}

/// Walls bulging to the belt line, chamfered at both ends, from `y` 0.22 to 0.84.
fn bevelled_walls(cx: &Cx, z: [f32; 2]) -> Model {
    let ring = |at: f32, half: f32| Section {
        at,
        y0: 0.0,
        belt: 0.5,
        y1: 1.0,
        bottom: half,
        shoulder: half + 0.02,
        top: half,
    };
    body(
        cx.at([0.0, 1.0], [0.22, 0.84], z),
        &[
            ring(0.0, 0.66),
            ring(0.03, 0.76),
            ring(0.97, 0.76),
            ring(1.0, 0.66),
        ],
        cx.paint,
    )
}

/// A roof of five facets over the bevelled walls, in the trim or a darker paint.
fn arch_roof(cx: &Cx, z: [f32; 2]) -> Model {
    let colour = if cx.has_trim {
        cx.trim
    } else {
        shade(cx.paint, 0.2)
    };
    let ring = |z: f32| {
        [
            [0.10, 0.84],
            [0.90, 0.84],
            [0.84, 0.93],
            [0.64, 0.99],
            [0.36, 0.99],
            [0.16, 0.93],
        ]
        .map(|[x, y]| cx.pt(x, y, z))
        .to_vec()
    };
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(&[ring(z[0]), ring(z[1])], Caps::Both, SideShading::Faceted) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// How far a round-roofed car's side details move out to clear its bulging walls.
fn proud(cx: &Cx) -> f32 {
    if cx.has(Feature::RoundRoof) {
        0.012
    } else {
        0.0
    }
}

/// A box car's underframe, walls, bogies, door and ribs, without a roof.
fn box_car_body(cx: &Cx) -> Vec<Model> {
    let mut walls = if cx.has(Feature::RoundRoof) {
        bevelled_walls(cx, [0.03, 0.97])
    } else {
        box_piece(cx, [0.12, 0.88], [0.22, 0.88], [0.03, 0.97], cx.paint)
    };
    let out = proud(cx);
    if cx.has(Feature::Door) {
        let c = shade(cx.paint, 0.12);
        painted_sides(
            &mut walls,
            cx,
            [0.12 - out / 2.0, 0.88 + out / 2.0],
            [0.40, 0.60],
            [0.28, 0.80],
            c,
        );
    }
    if cx.has(Feature::Missile) {
        painted(
            &mut walls,
            cx,
            On::Top(0.88),
            0.005,
            &rect([0.15, 0.85], [0.045, 0.955]),
            swatch::BLACK,
        );
    }
    let mut pieces = vec![
        box_piece(cx, [0.22, 0.78], [0.14, 0.22], [0.02, 0.98], swatch::BLACK),
        walls,
    ];
    pieces.extend(bogies(cx));
    if cx.has(Feature::Ribs) {
        // Ribs stop under a round roof's lower eaves.
        let rib_top = if cx.has(Feature::RoundRoof) {
            0.82
        } else {
            0.86
        };
        for i in 0..8 {
            let z = 0.09 + i as f32 * 0.102;
            for x in [[0.116 - out, 0.120 - out], [0.880 + out, 0.884 + out]] {
                pieces.push(box_piece(
                    cx,
                    x,
                    [0.26, rib_top],
                    [z, z + 0.03],
                    shade(cx.paint, 0.2),
                ));
            }
        }
    }
    pieces
}

/// The plain box car with its roof doors swung open over a missile.
fn missile_car(cx: &Cx) -> Vec<Model> {
    // The open doors widen the row's box, so the car keeps the plain box car's width inside it.
    let car = cx.narrowed([0.08, 0.92]);
    let mut pieces = box_car_body(&car);
    let round = |at: f32| Section {
        at,
        y0: 0.0,
        belt: 0.5,
        y1: 1.0,
        bottom: 0.42,
        shoulder: 1.0,
        top: 0.42,
    };
    let point = Section {
        at: 1.0,
        y0: 0.44,
        belt: 0.5,
        y1: 0.56,
        bottom: 0.08,
        shoulder: 0.15,
        top: 0.08,
    };
    pieces.push(body(
        cx.at([0.36, 0.64], [0.73, 0.97], [0.08, 0.78]),
        &[round(0.0), round(1.0)],
        swatch::CHROME,
    ));
    pieces.push(body(
        cx.at([0.36, 0.64], [0.73, 0.97], [0.78, 0.94]),
        &[round(0.0), point],
        swatch::RED,
    ));
    for x in [[0.30, 0.36], [0.64, 0.70]] {
        pieces.push(box_piece(cx, x, [0.88, 0.905], [0.08, 0.20], swatch::RED));
    }
    for (hinge, tip) in [(0.18, 0.0), (0.82, 1.0)] {
        let ring = |z: f32| {
            [[hinge, 0.875], [tip, 0.94], [tip, 0.97], [hinge, 0.905]]
                .map(|[x, y]| cx.pt(x, y, z))
                .to_vec()
        };
        let mut door = Model::new();
        if let Ok(solid) = Solid::loft(&[ring(0.04), ring(0.96)], Caps::Both, SideShading::Faceted)
        {
            door.add(solid, shade(cx.paint, 0.15), Look::Flat);
        }
        pieces.push(door);
    }
    pieces
}

/// A wooden caboose with an overhanging roof, an off-centre cupola and railed end platforms.
pub(super) fn caboose(cx: &Cx) -> Vec<Model> {
    let glass = if cx.has_trim { cx.trim } else { swatch::GLASS };
    let dark = shade(cx.paint, 0.2);
    let mut walls = box_piece(cx, [0.14, 0.86], [0.20, 0.68], [0.09, 0.91], cx.paint);
    // The end doors.
    for on in [On::Back(0.09), On::Front(0.91)] {
        painted(
            &mut walls,
            cx,
            on,
            0.002,
            &rect([0.40, 0.60], [0.22, 0.60]),
            dark,
        );
    }
    let mut pieces = vec![
        box_piece(
            cx,
            [0.22, 0.78],
            [0.14, 0.20],
            [0.012, 0.988],
            swatch::BLACK,
        ),
        walls,
        box_piece(cx, [0.08, 0.92], [0.68, 0.73], [0.02, 0.98], dark),
        box_piece(cx, [0.20, 0.80], [0.73, 0.91], [0.60, 0.84], cx.paint),
        tapered_piece(
            cx,
            [0.14, 0.86],
            [0.91, 0.95],
            [0.56, 0.88],
            [0.15, 0.15, 0.0, 0.0],
            dark,
        ),
    ];
    pieces.extend(bogies(cx));
    // Green window frames with a pane painted on each, under a small awning.
    for z in [0.20, 0.34, 0.66, 0.80] {
        for (frame, pane, awning) in [
            ([0.128, 0.14], [0.122, 0.128], [0.09, 0.14]),
            ([0.86, 0.872], [0.872, 0.878], [0.86, 0.91]),
        ] {
            let mut f = box_piece(
                cx,
                frame,
                [0.38, 0.57],
                [z - 0.045, z + 0.045],
                swatch::GREEN,
            );
            let on = if pane[0] < 0.5 {
                On::Left(pane[1])
            } else {
                On::Right(pane[0])
            };
            painted(
                &mut f,
                cx,
                on,
                0.005,
                &rect([z - 0.03, z + 0.03], [0.405, 0.545]),
                glass,
            );
            pieces.push(f);
            pieces.push(box_piece(
                cx,
                awning,
                [0.58, 0.61],
                [z - 0.055, z + 0.055],
                dark,
            ));
        }
    }
    for (frame, pane) in [
        ([0.188, 0.20], [0.182, 0.188]),
        ([0.80, 0.812], [0.812, 0.818]),
    ] {
        let mut f = box_piece(cx, frame, [0.76, 0.89], [0.63, 0.81], swatch::GREEN);
        let on = if pane[0] < 0.5 {
            On::Left(pane[1])
        } else {
            On::Right(pane[0])
        };
        painted(
            &mut f,
            cx,
            on,
            0.005,
            &rect([0.645, 0.795], [0.78, 0.87]),
            glass,
        );
        pieces.push(f);
    }
    for (frame, pane) in [
        ([0.594, 0.60], [0.590, 0.594]),
        ([0.84, 0.846], [0.846, 0.850]),
    ] {
        let mut f = box_piece(cx, [0.30, 0.70], [0.76, 0.89], frame, swatch::GREEN);
        let on = if pane[0] < 0.7 {
            On::Back(pane[1])
        } else {
            On::Front(pane[0])
        };
        painted(
            &mut f,
            cx,
            on,
            0.002,
            &rect([0.34, 0.66], [0.78, 0.87]),
            glass,
        );
        pieces.push(f);
    }
    // Black roof walks either side of the cupola.
    for x in [[0.28, 0.42], [0.58, 0.72]] {
        for z in [[0.03, 0.55], [0.89, 0.97]] {
            pieces.push(box_piece(cx, x, [0.73, 0.75], z, swatch::BLACK));
        }
    }
    // Platform steps, gold railings and the curved grab rails.
    for x in [[0.14, 0.26], [0.74, 0.86]] {
        for z in [[0.0, 0.07], [0.93, 1.0]] {
            pieces.push(box_piece(cx, x, [0.08, 0.12], z, cx.paint));
            // Top below the underframe top (y 0.20) it overlaps, so the faces share no plane.
            pieces.push(box_piece(cx, x, [0.12, 0.19], z, dark));
        }
    }
    let thin = 0.014 * cx.b.width();
    for z in [0.012, 0.988] {
        for x in [0.20, 0.50, 0.80] {
            pieces.push(rod_piece(
                cx,
                [x, 0.20, z],
                [x, 0.44, z],
                thin,
                4,
                swatch::GOLD,
            ));
        }
        pieces.push(rod_piece(
            cx,
            [0.19, 0.44, z],
            [0.81, 0.44, z],
            thin,
            4,
            swatch::GOLD,
        ));
    }
    for x in [0.125, 0.875] {
        for (corner, foot) in [(0.10, 0.17), (0.90, 0.83)] {
            pieces.push(rod_piece(
                cx,
                [x, 0.50, corner],
                [x, 0.23, foot],
                thin,
                4,
                swatch::GOLD,
            ));
        }
    }
    pieces.push(box_piece(
        cx,
        [0.36, 0.64],
        [0.05, 0.14],
        [0.42, 0.58],
        swatch::BLACK,
    ));
    if cx.has(Feature::Stack) {
        for (y, radius) in [([0.73, 0.98], 0.025), ([0.98, 1.0], 0.04)] {
            pieces.push(rod_piece(
                cx,
                [0.66, y[0], 0.48],
                [0.66, y[1], 0.48],
                radius * cx.b.width(),
                6,
                swatch::BLACK,
            ));
        }
    }
    pieces
}

/// A passenger coach with a glass window band, two doors and coupler stubs.
pub(super) fn coach(cx: &Cx) -> Vec<Model> {
    let round = cx.has(Feature::RoundRoof);
    let mut pieces = vec![box_piece(
        cx,
        [0.22, 0.78],
        [0.14, 0.22],
        [0.02, 0.98],
        swatch::BLACK,
    )];
    let mut walls = if round {
        bevelled_walls(cx, [0.02, 0.98])
    } else {
        box_piece(cx, [0.12, 0.88], [0.22, 0.86], [0.02, 0.98], cx.paint)
    };
    let out = proud(cx);
    let x = [0.12 - out / 2.0, 0.88 + out / 2.0];
    for i in 0..9 {
        let z = 0.08 + i as f32 * 0.10;
        painted_sides(
            &mut walls,
            cx,
            x,
            [z, z + 0.06],
            [0.52, 0.74],
            swatch::GLASS,
        );
    }
    for z in [[0.12, 0.20], [0.80, 0.88]] {
        painted_sides(&mut walls, cx, x, z, [0.26, 0.76], shade(cx.paint, 0.12));
        painted_sides(
            &mut walls,
            cx,
            x,
            [z[0] + 0.015, z[1] - 0.015],
            [0.52, 0.70],
            swatch::GLASS,
        );
    }
    if !round {
        painted_sides(&mut walls, cx, x, [0.04, 0.96], [0.76, 0.80], cx.trim);
    }
    if cx.has(Feature::Star) {
        let [_, height, length] = cx.b.size();
        let radius = 0.11 * height;
        let at = |k: usize| {
            let (s, c) = (std::f32::consts::TAU * k as f32 / 10.0).sin_cos();
            let r = if k.is_multiple_of(2) {
                radius
            } else {
                0.4 * radius
            };
            [0.5 + r * s / length, 0.39 + r * c / height]
        };
        for k in 0..5 {
            let ring = [[0.5, 0.39], at(2 * k + 9), at(2 * k), at(2 * k + 1)];
            for on in [On::Left(x[0]), On::Right(x[1])] {
                painted(&mut walls, cx, on, 0.02, &ring, swatch::RED);
            }
        }
    }
    pieces.push(walls);
    pieces.push(if round {
        arch_roof(cx, [0.02, 0.98])
    } else {
        tapered_piece(
            cx,
            [0.12, 0.88],
            [0.86, 0.92],
            [0.02, 0.98],
            [0.22, 0.22, 0.0, 0.0],
            cx.paint,
        )
    });
    pieces.extend(bogies(cx));
    for z in [[0.0, 0.02], [0.98, 1.0]] {
        pieces.push(box_piece(cx, [0.45, 0.55], [0.22, 0.30], z, swatch::BLACK));
    }
    pieces
}

/// A three-axle truck: a frame slab and three axles over `z`, standing on the floor.
fn three_axle_truck(cx: &Cx, z: [f32; 2]) -> Model {
    let b = cx.at([0.10, 0.90], [0.0, 0.24], z);
    let wheel = cx.wheel(0.09, 0.12, 0.35);
    let mut model = box_piece(cx, [0.20, 0.80], [0.08, 0.16], z, swatch::BLACK);
    for at in [0.18, 0.5, 0.82] {
        model.push(axle(b, at, wheel, swatch::TYRE, swatch::CHROME));
    }
    model
}

/// A round roof fan on the centreline at length share `z`.
fn roof_fan(cx: &Cx, z: f32, y: [f32; 2]) -> Model {
    let radius = 0.13 * cx.b.width();
    let ring = |height: f32| {
        (0..10)
            .map(|k| {
                let (s, c) = (std::f32::consts::TAU * k as f32 / 10.0).sin_cos();
                cx.pt(
                    0.5 + radius * c / cx.b.width(),
                    height,
                    z + radius * s / cx.b.length(),
                )
            })
            .collect::<Vec<_>>()
    };
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(&[ring(y[0]), ring(y[1])], Caps::Both, SideShading::Smooth) {
        model.add(solid, swatch::BLACK, Look::Smooth);
    }
    model
}

/// A streamlined cab diesel with a blunt bulldog nose, in one lofted hull on two three-axle
/// trucks, with a trim side band that dips toward a trim V on the nose; a wedge cab turns it into
/// a passenger diesel.
pub(super) fn locomotive(cx: &Cx) -> Vec<Model> {
    if cx.has(Feature::WedgeCab) {
        return wedge_cab_diesel(cx);
    }
    let band = if cx.has_trim { cx.trim } else { cx.paint };
    let mut pieces = vec![
        box_piece(cx, [0.18, 0.82], [0.14, 0.24], [0.02, 0.98], swatch::BLACK),
        bulldog_hull(cx, band),
        three_axle_truck(cx, [0.05, 0.33]),
        three_axle_truck(cx, [0.67, 0.95]),
        // Fuel tank, snow plow under the nose, and a pilot and coupler at the tail.
        box_piece(
            cx,
            [0.28, 0.72],
            [0.04, 0.15],
            [0.38, 0.62],
            swatch::NAVY_GREY,
        ),
        tapered_piece(
            cx,
            [0.14, 0.86],
            [0.04, 0.22],
            [0.94, 1.0],
            [0.0, 0.0, 0.0, 0.5],
            swatch::BLACK,
        ),
        box_piece(cx, [0.20, 0.80], [0.10, 0.22], [0.0, 0.04], swatch::BLACK),
        box_piece(cx, [0.40, 0.60], [0.03, 0.10], [0.0, 0.05], swatch::BLACK),
    ];
    for z in [0.16, 0.30, 0.44] {
        pieces.push(roof_fan(cx, z, [0.95, 0.995]));
    }
    pieces
}

/// The locomotive's body, painted with its windows, portholes, headlight and `band`.
fn bulldog_hull(cx: &Cx, band: Colour) -> Model {
    // Stations `(z, roof, bottom, shoulder, top)`, widths as shares of the hull's half. Each side
    // wall rounds over into the flat of the roof, so the light rolls across it.
    let rings: Vec<Vec<[f32; 3]>> = [
        (0.0, 0.83, 0.90, 0.94, 0.52),
        (0.06, 0.957, 0.96, 1.0, 0.70),
        (0.55, 0.957, 0.96, 1.0, 0.70),
        (0.68, 1.0, 0.97, 1.0, 0.72),
        (0.76, 0.87, 0.96, 1.0, 0.64),
        (0.88, 0.84, 0.95, 0.985, 0.56),
        (0.96, 0.80, 0.93, 0.95, 0.48),
        (1.0, 0.77, 0.90, 0.92, 0.42),
    ]
    .iter()
    .map(
        |&(z, roof, bottom, shoulder, top): &(f32, f32, f32, f32, f32)| {
            let (b, s, t) = (0.4 * bottom, 0.4 * shoulder, 0.4 * top);
            let eave = roof - 0.24;
            // A quarter round from the wall's top to the roof, as `[half width, y]`.
            let arc = [0.0f32, 30.0, 60.0, 90.0].map(|degrees| {
                let (sin, cos) = degrees.to_radians().sin_cos();
                [t + (s - t) * cos, eave + (roof - eave) * sin]
            });
            let right = arc.iter().map(|&[half, y]| [0.5 + half, y, z]);
            let left = arc.iter().rev().map(|&[half, y]| [0.5 - half, y, z]);
            [[0.5 - b, 0.22, z], [0.5 + b, 0.22, z]]
                .into_iter()
                .chain(right)
                .chain(left)
                .map(|p| cx.pt(p[0], p[1], p[2]))
                .collect()
        },
    )
    .collect();
    let mut hull = Model::new();
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Smooth) {
        hull.add(solid, cx.paint, Look::Smooth);
    }
    // The side band runs level to the nose joint, then drops toward the nose; the nose V is a
    // separate mark.
    let half = [0.05 * cx.b.height() / cx.b.length(), 0.05];
    for on in [On::Left(0.10), On::Right(0.90)] {
        painted(
            &mut hull,
            cx,
            on,
            0.04,
            &rect([0.03, 0.68], [0.35, 0.44]),
            band,
        );
        let nose = [[0.68, 0.35], [0.97, 0.26], [0.97, 0.34], [0.68, 0.44]];
        painted(&mut hull, cx, on, 0.05, &nose, band);
        for z in [0.14, 0.26, 0.38, 0.50] {
            painted(
                &mut hull,
                cx,
                on,
                0.05,
                &roundel([z, 0.66], half),
                swatch::GLASS,
            );
        }
        painted(
            &mut hull,
            cx,
            on,
            0.07,
            &rect([0.54, 0.66], [0.70, 0.82]),
            swatch::GLASS,
        );
    }
    for arm in [
        [[0.20, 0.38], [0.50, 0.25], [0.50, 0.31], [0.20, 0.44]],
        [[0.50, 0.25], [0.80, 0.38], [0.80, 0.44], [0.50, 0.31]],
    ] {
        painted(&mut hull, cx, On::Front(1.0), 0.01, &arm, band);
    }
    mark(
        cx.b,
        On::Front(1.0),
        0.01,
        &rect([0.425, 0.575], [0.58, 0.67]),
        swatch::WHITE,
    )
    .with_look(Look::NightLit)
    .lay(&mut hull, &mut Budget(u32::MAX));
    // Windscreens on the roof slope between stations `z` 0.68 and 0.76.
    let slope = |z: f32| 1.0 - (z - 0.68) * (0.13 / 0.08);
    for [x0, x1] in [[0.29, 0.47], [0.53, 0.71]] {
        let pane = [
            cx.pt(x0, slope(0.755), 0.755),
            cx.pt(x1, slope(0.755), 0.755),
            cx.pt(x1, slope(0.695), 0.695),
            cx.pt(x0, slope(0.695), 0.695),
        ];
        on_points(&pane, [0.0, 1.0, 1.3], 0.02 * cx.b.height(), swatch::GLASS)
            .lay(&mut hull, &mut Budget(u32::MAX));
    }
    hull
}

/// A passenger diesel with a sloped wedge cab: the hull in paint, the cab and roof sweep in trim,
/// a thin red stripe and two two-axle trucks.
fn wedge_cab_diesel(cx: &Cx) -> Vec<Model> {
    let section = |at: f32, y0: f32, y1: f32, half: f32| Section {
        at,
        y0,
        belt: f32::midpoint(y0, y1).max(y1 - 0.10),
        y1,
        bottom: half,
        shoulder: half,
        top: half * 0.76,
    };
    let hull = |sections: &[Section], colour: Colour| {
        body(
            cx.at([0.12, 0.88], [0.0, 1.0], [0.0, 1.0]),
            sections,
            colour,
        )
    };
    let streamlined = cx.has(Feature::Streamlined);
    let cab_paint = if streamlined { cx.paint } else { cx.trim };
    // The cab's lower edge falls toward the nose; the hull fills the space beneath it.
    let mut lower = hull(
        &[
            section(0.02, 0.22, 0.90, 1.0),
            section(0.56, 0.22, 0.90, 1.0),
            section(0.57, 0.22, 0.84, 1.0),
            section(0.72, 0.22, 0.52, 1.0),
            section(0.90, 0.22, 0.52, 1.0),
            section(0.985, 0.22, 0.46, 0.80),
        ],
        cx.paint,
    );
    let mut upper = hull(
        &[
            section(0.57, 0.84, 0.90, 1.0),
            section(0.72, 0.52, 0.90, 1.0),
            section(0.80, 0.52, 0.90, 1.0),
            section(0.90, 0.52, 0.72, 1.0),
            section(0.985, 0.46, 0.53, 0.80),
        ],
        cab_paint,
    );
    if !streamlined {
        painted_sides(
            &mut lower,
            cx,
            [0.12, 0.88],
            [0.03, 0.90],
            [0.255, 0.315],
            swatch::RED,
        );
    }
    painted(
        &mut lower,
        cx,
        On::Front(0.985),
        0.002,
        &rect([0.20, 0.80], [0.255, 0.315]),
        swatch::RED,
    );
    // Two windscreens lying on the cab slope: glass, or trim on the streamlined cab.
    let slope = |x: f32, z: f32| cx.pt(x, 0.90 - 1.8 * (z - 0.80), z);
    let (screens, colour) = if streamlined {
        ([[0.225, 0.485], [0.515, 0.775]], cx.trim)
    } else {
        ([[0.25, 0.47], [0.53, 0.75]], swatch::GLASS)
    };
    for [l, r] in screens {
        let quad = [
            slope(l, 0.89),
            slope(r, 0.89),
            slope(r, 0.81),
            slope(l, 0.81),
        ];
        on_points(&quad, [0.0, 1.0, 0.0], 0.005 * cx.b.height(), colour)
            .lay(&mut upper, &mut Budget(u32::MAX));
    }
    let sides = [0.12, 0.88];
    if streamlined {
        painted_sides(&mut upper, cx, sides, [0.68, 0.82], [0.64, 0.74], cx.trim);
        painted_sides(&mut lower, cx, sides, [0.04, 0.70], [0.32, 0.42], cx.trim);
        // The stripe narrows toward the nose, and stays on the upright wall.
        painted_sides(&mut lower, cx, sides, [0.70, 0.90], [0.34, 0.42], cx.trim);
        for on in [On::Left(0.12), On::Right(0.88)] {
            for z in [0.10, 0.21, 0.32, 0.43, 0.54] {
                let half = [0.07 * cx.b.height() / cx.b.length(), 0.07];
                painted(
                    &mut lower,
                    cx,
                    on,
                    0.02,
                    &roundel([z, 0.68], half),
                    swatch::GLASS,
                );
            }
        }
    } else {
        painted_sides(
            &mut upper,
            cx,
            sides,
            [0.74, 0.80],
            [0.64, 0.76],
            swatch::GLASS,
        );
        for z in [0.10, 0.18, 0.26, 0.34] {
            painted_sides(
                &mut lower,
                cx,
                sides,
                [z, z + 0.06],
                [0.66, 0.80],
                swatch::GREY,
            );
        }
    }
    let mut pieces = vec![
        lower,
        upper,
        box_piece(cx, [0.18, 0.82], [0.14, 0.22], [0.02, 0.98], swatch::BLACK),
    ];
    let wheel = cx.wheel(0.09, 0.12, 0.35);
    for z in [[0.07, 0.29], [0.67, 0.89]] {
        pieces.push(bogie(
            cx.at([0.10, 0.90], [0.0, 0.24], z),
            wheel,
            swatch::BLACK,
            swatch::TYRE,
            swatch::CHROME,
        ));
    }
    // Fuel tank between the trucks and the pilot under the nose.
    pieces.push(box_piece(
        cx,
        [0.24, 0.76],
        [0.05, 0.16],
        [0.36, 0.60],
        swatch::GREY,
    ));
    pieces.push(box_piece(
        cx,
        [0.20, 0.80],
        [0.08, 0.22],
        [0.97, 1.0],
        swatch::BLACK,
    ));
    if streamlined {
        // Three round roof fans.
        for z in [0.10, 0.22, 0.34] {
            pieces.push(rod_piece(
                cx,
                [0.5, 0.89, z],
                [0.5, 0.94, z],
                0.2 * cx.b.width(),
                10,
                swatch::BLACK,
            ));
        }
    } else {
        pieces.push(box_piece(
            cx,
            [0.34, 0.66],
            [0.88, 0.93],
            [0.14, 0.40],
            swatch::GREY,
        ));
    }
    for x in [[0.43, 0.49], [0.51, 0.57]] {
        pieces.push(box_piece(cx, x, [0.40, 0.45], [0.975, 1.0], swatch::WHITE));
    }
    for x in [[0.27, 0.32], [0.68, 0.73]] {
        pieces.push(box_piece(cx, x, [0.32, 0.37], [0.975, 1.0], swatch::WHITE));
        pieces.push(box_piece(cx, x, [0.42, 0.46], [0.975, 1.0], swatch::RED));
    }
    pieces
}
