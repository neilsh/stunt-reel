//! Special kinds of the vehicle recipe: racers, a motorcycle and cart, a circus wagon and a saucer.

use super::{Cx, Feature, box_piece, rod_piece, shade, tapered_piece};
use crate::parts::body::{Section, body};
use crate::parts::paint::Paint;
use crate::parts::wheel::{axle, wheel};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, ball, prism};
use crate::space::Side;

/// A ball piece fitted to the share ranges.
fn ball_piece(cx: &Cx, x: [f32; 2], y: [f32; 2], z: [f32; 2], colour: Colour) -> Model {
    let mut model = Model::new();
    model.add(
        ball(BallTier::Ico).fit_box(cx.at(x, y, z)),
        colour,
        Look::Flat,
    );
    model
}

/// A top-fuel dragster: a needle body, slicks, thin front wheels, a front wing and an open engine.
///
/// `Wing` adds the tall rear wing on struts; without it the tail carries a low spoiler.
pub(super) fn dragster(cx: &Cx) -> Vec<Model> {
    let section = |at: f32, y0: f32, y1: f32, half: f32| Section {
        at,
        y0,
        belt: f32::midpoint(y0, y1),
        y1,
        bottom: half * 0.7,
        shoulder: half,
        top: half * 0.5,
    };
    let wing = if cx.has_trim { cx.trim } else { cx.paint };
    let rod_radius = 0.012 * cx.b.width();
    let mut pieces = vec![body(
        cx.at([0.38, 0.62], [0.0, 1.0], [0.34, 0.97]),
        &[
            section(0.0, 0.14, 0.46, 1.0),
            section(0.30, 0.14, 0.40, 0.75),
            section(1.0, 0.09, 0.15, 0.20),
        ],
        cx.paint,
    )];
    // The chassis under the engine, between the slicks.
    pieces.push(box_piece(
        cx,
        [0.42, 0.58],
        [0.14, 0.30],
        [0.08, 0.36],
        swatch::BLACK,
    ));
    pieces.push(axle(
        cx.b,
        0.18,
        cx.wheel(0.30, 0.22, 0.35),
        swatch::TYRE,
        swatch::GREY,
    ));
    let front = cx.wheel(0.16, 0.035, 0.70);
    for (x, side) in [(0.24, Side::W), (0.76, Side::E)] {
        let mut centre = cx.pt(x, 0.0, 0.86);
        centre[1] += front.drop();
        pieces.push(wheel(centre, front, side, swatch::TYRE, swatch::CHROME));
    }
    let hub_height = front.drop() / cx.b.size()[1];
    pieces.push(rod_piece(
        cx,
        [0.24, hub_height, 0.86],
        [0.76, hub_height, 0.86],
        rod_radius,
        4,
        swatch::CHROME,
    ));
    // Front wing under the tip of the nose.
    pieces.push(box_piece(cx, [0.26, 0.74], [0.06, 0.10], [0.94, 1.0], wing));
    for x in [[0.25, 0.27], [0.73, 0.75]] {
        pieces.push(box_piece(cx, x, [0.05, 0.16], [0.93, 1.0], wing));
    }
    if cx.has(Feature::Wing) {
        for x in [0.43, 0.57] {
            for foot in [0.14, 0.30] {
                pieces.push(rod_piece(
                    cx,
                    [x, 0.28, foot],
                    [x, 0.92, 0.05],
                    rod_radius,
                    4,
                    swatch::BLACK,
                ));
            }
        }
        pieces.push(box_piece(cx, [0.20, 0.80], [0.90, 0.96], [0.0, 0.12], wing));
        for x in [[0.18, 0.21], [0.79, 0.82]] {
            pieces.push(box_piece(cx, x, [0.82, 1.0], [0.0, 0.13], wing));
        }
    } else {
        for x in [0.43, 0.57] {
            pieces.push(rod_piece(
                cx,
                [x, 0.28, 0.12],
                [x, 0.56, 0.05],
                rod_radius,
                4,
                swatch::BLACK,
            ));
        }
        pieces.push(box_piece(
            cx,
            [0.32, 0.68],
            [0.55, 0.59],
            [0.01, 0.10],
            wing,
        ));
    }
    // Engine block, intake scoop and the exhaust pipes swept up and back.
    pieces.push(box_piece(
        cx,
        [0.41, 0.59],
        [0.30, 0.50],
        [0.22, 0.34],
        swatch::CHROME,
    ));
    pieces.push(tapered_piece(
        cx,
        [0.45, 0.55],
        [0.50, 0.66],
        [0.24, 0.33],
        [0.0, 0.0, 0.0, 0.4],
        swatch::BLACK,
    ));
    for (from, to) in [(0.41, 0.31), (0.59, 0.69)] {
        for z in [0.24, 0.28, 0.32] {
            pieces.push(rod_piece(
                cx,
                [from, 0.36, z],
                [to, 0.52, z - 0.04],
                rod_radius,
                4,
                swatch::GREY,
            ));
        }
    }
    // Driver, canopy screen and roll hoop.
    pieces.push(tapered_piece(
        cx,
        [0.45, 0.55],
        [0.44, 0.54],
        [0.40, 0.50],
        [0.2, 0.2, 0.1, 0.6],
        swatch::GLASS,
    ));
    pieces.push(ball_piece(
        cx,
        [0.465, 0.535],
        [0.45, 0.57],
        [0.355, 0.40],
        Paint::Tan.colour(),
    ));
    for x in [0.42, 0.58] {
        pieces.push(rod_piece(
            cx,
            [x, 0.40, 0.36],
            [x, 0.64, 0.355],
            rod_radius,
            4,
            swatch::BLACK,
        ));
    }
    pieces.push(rod_piece(
        cx,
        [0.42, 0.64, 0.355],
        [0.58, 0.64, 0.355],
        rod_radius,
        4,
        swatch::BLACK,
    ));
    pieces
}

/// An open-wheel formula car with exposed wheels and front and rear wings.
pub(super) fn formula(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        tapered_piece(
            cx,
            [0.38, 0.62],
            [0.18, 0.34],
            [0.10, 0.90],
            [0.08, 0.08, 0.0, 0.35],
            cx.paint,
        ),
        box_piece(
            cx,
            [0.20, 0.38],
            [0.16, 0.30],
            [0.30, 0.60],
            shade(cx.paint, 0.12),
        ),
        box_piece(
            cx,
            [0.62, 0.80],
            [0.16, 0.30],
            [0.30, 0.60],
            shade(cx.paint, 0.12),
        ),
    ];
    pieces.push(axle(
        cx.b,
        0.22,
        cx.wheel(0.20, 0.20, 0.42),
        swatch::TYRE,
        swatch::CHROME,
    ));
    pieces.push(axle(
        cx.b,
        0.78,
        cx.wheel(0.15, 0.16, 0.42),
        swatch::TYRE,
        swatch::CHROME,
    ));
    pieces.push(box_piece(
        cx,
        [0.42, 0.58],
        [0.30, 0.42],
        [0.35, 0.55],
        shade(cx.paint, 0.12),
    ));
    pieces.push(box_piece(
        cx,
        [0.45, 0.55],
        [0.42, 0.68],
        [0.30, 0.40],
        shade(cx.paint, 0.12),
    ));
    pieces.push(ball_piece(
        cx,
        [0.455, 0.545],
        [0.42, 0.54],
        [0.42, 0.51],
        Paint::Tan.colour(),
    ));
    pieces.push(box_piece(
        cx,
        [0.46, 0.54],
        [0.46, 0.50],
        [0.50, 0.53],
        swatch::GLASS,
    ));
    pieces.push(tapered_piece(
        cx,
        [0.44, 0.56],
        [0.22, 0.34],
        [0.82, 1.0],
        [0.3, 0.3, 0.0, 0.5],
        cx.trim,
    ));
    pieces.push(box_piece(
        cx,
        [0.18, 0.82],
        [0.10, 0.14],
        [0.92, 1.0],
        cx.trim,
    ));
    let wing_y = if cx.has(Feature::HighWing) {
        [0.70, 0.74]
    } else {
        [0.50, 0.54]
    };
    for x in [0.38, 0.62] {
        pieces.push(rod_piece(
            cx,
            [x, 0.34, 0.05],
            [x, wing_y[0], 0.05],
            0.012 * cx.b.width(),
            6,
            swatch::BLACK,
        ));
    }
    pieces.push(box_piece(cx, [0.22, 0.78], wing_y, [0.0, 0.10], cx.trim));
    pieces
}

/// A low chopper motorcycle, optionally ridden.
pub(super) fn motorcycle(cx: &Cx) -> Vec<Model> {
    let [x_lo, y_min, z_lo] = cx.b.min();
    let [_w, _h, length] = cx.b.size();
    let wheel_spec = cx.wheel(0.20, 0.06, 0.40);
    let centre_y = y_min + wheel_spec.drop();
    let centre_x = f32::midpoint(x_lo, cx.b.max()[0]);
    let wheel_at = |z_share: f32| {
        wheel(
            [centre_x, centre_y, z_lo + z_share * length],
            wheel_spec,
            Side::E,
            swatch::TYRE,
            swatch::CHROME,
        )
    };
    let mut pieces = vec![wheel_at(0.15), wheel_at(0.85)];
    pieces.push(rod_piece(
        cx,
        [0.50, 0.20, 0.15],
        [0.50, 0.30, 0.50],
        0.015 * cx.b.width(),
        6,
        swatch::BLACK,
    ));
    pieces.push(rod_piece(
        cx,
        [0.50, 0.30, 0.50],
        [0.50, 0.62, 0.70],
        0.015 * cx.b.width(),
        6,
        swatch::BLACK,
    ));
    pieces.push(box_piece(
        cx,
        [0.44, 0.56],
        [0.20, 0.40],
        [0.40, 0.60],
        swatch::BLACK,
    ));
    pieces.push(tapered_piece(
        cx,
        [0.38, 0.62],
        [0.40, 0.52],
        [0.50, 0.68],
        [0.2, 0.2, 0.2, 0.2],
        cx.paint,
    ));
    pieces.push(box_piece(
        cx,
        [0.42, 0.58],
        [0.42, 0.46],
        [0.28, 0.48],
        swatch::BLACK,
    ));
    for x in [0.44, 0.56] {
        pieces.push(rod_piece(
            cx,
            [x, 0.20, 0.85],
            [x, 0.70, 0.72],
            0.010 * cx.b.width(),
            6,
            swatch::CHROME,
        ));
    }
    pieces.push(rod_piece(
        cx,
        [0.30, 0.72, 0.72],
        [0.70, 0.72, 0.72],
        0.010 * cx.b.width(),
        6,
        swatch::BLACK,
    ));
    pieces.push(box_piece(
        cx,
        [0.47, 0.53],
        [0.38, 0.44],
        [0.24, 0.28],
        swatch::RED,
    ));
    if cx.has(Feature::Rider) {
        pieces.push(body(
            cx.at([0.40, 0.60], [0.46, 0.72], [0.32, 0.52]),
            &[
                Section {
                    at: 0.0,
                    y0: 0.10,
                    belt: 0.45,
                    y1: 0.80,
                    bottom: 0.5,
                    shoulder: 0.5,
                    top: 0.5,
                },
                Section {
                    at: 1.0,
                    y0: 0.55,
                    belt: 0.80,
                    y1: 1.0,
                    bottom: 0.5,
                    shoulder: 0.5,
                    top: 0.5,
                },
            ],
            Paint::Olive.colour(),
        ));
        pieces.push(ball_piece(
            cx,
            [0.43, 0.57],
            [0.72, 0.86],
            [0.45, 0.59],
            Paint::Tan.colour(),
        ));
        for x in [0.42, 0.58] {
            let bar_x = if x < 0.5 { 0.32 } else { 0.68 };
            pieces.push(rod_piece(
                cx,
                [x, 0.68, 0.50],
                [bar_x, 0.72, 0.72],
                0.012 * cx.b.width(),
                6,
                Paint::Olive.colour(),
            ));
            let peg_x = if x < 0.5 { 0.38 } else { 0.62 };
            pieces.push(rod_piece(
                cx,
                [x, 0.50, 0.35],
                [peg_x, 0.32, 0.50],
                0.012 * cx.b.width(),
                6,
                Paint::Olive.colour(),
            ));
        }
    }
    pieces
}

/// A platform cart: a thin deck on four small wheels, with a push handle at its tail.
pub(super) fn cart(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(
            cx,
            [0.10, 0.90],
            [0.10, 0.15],
            [0.03, 0.98],
            shade(cx.paint, 0.20),
        ),
        box_piece(cx, [0.10, 0.90], [0.15, 0.19], [0.03, 0.98], cx.paint),
    ];
    let wheel_spec = cx.wheel(0.07, 0.06, 0.40);
    for z in [0.14, 0.86] {
        pieces.push(axle(cx.b, z, wheel_spec, swatch::TYRE, swatch::BLACK));
    }
    let radius = 0.018 * cx.b.width();
    let grip = Paint::Grey.colour();
    for x in [0.16, 0.84] {
        pieces.push(rod_piece(
            cx,
            [x, 0.19, 0.07],
            [x, 0.97, 0.02],
            radius,
            6,
            grip,
        ));
    }
    pieces.push(rod_piece(
        cx,
        [0.16, 0.97, 0.02],
        [0.84, 0.97, 0.02],
        radius,
        6,
        grip,
    ));
    pieces
}

/// A circus cage wagon: red bands and a peaked canopy, open between its black bars.
pub(super) fn cage_wagon(cx: &Cx) -> Vec<Model> {
    let mut pieces = vec![
        box_piece(cx, [0.08, 0.92], [0.10, 0.18], [0.06, 0.94], swatch::BLACK),
        box_piece(cx, [0.08, 0.92], [0.18, 0.34], [0.06, 0.94], cx.paint),
        box_piece(cx, [0.08, 0.92], [0.74, 0.84], [0.06, 0.94], cx.paint),
    ];
    let wheel_spec = cx.wheel(0.16, 0.10, 0.42);
    for z in [0.18, 0.82] {
        pieces.push(axle(
            cx.b,
            z,
            wheel_spec,
            swatch::TYRE,
            Paint::Sage.colour(),
        ));
    }
    for i in 0..9 {
        let z = 0.06 + i as f32 * 0.10625;
        for x in [[0.08, 0.11], [0.89, 0.92]] {
            pieces.push(box_piece(cx, x, [0.34, 0.74], [z, z + 0.03], swatch::BLACK));
        }
    }
    for x in [0.35, 0.62] {
        for z in [[0.06, 0.08], [0.92, 0.94]] {
            pieces.push(box_piece(cx, [x, x + 0.03], [0.34, 0.74], z, swatch::BLACK));
        }
    }
    pieces.push(tapered_piece(
        cx,
        [0.08, 0.92],
        [0.84, 0.98],
        [0.06, 0.94],
        [0.5, 0.5, 0.0, 0.0],
        cx.paint,
    ));
    pieces.push(box_piece(
        cx,
        [0.46, 0.54],
        [0.87, 0.95],
        [0.935, 0.945],
        cx.trim,
    ));
    pieces
}

/// A twelve-sided saucer disc with a dome, standing on its lower disc; no wheels.
///
/// With `fins` the hull narrows to the middle of the box so the tip fins and guns reach the box edges.
pub(super) fn saucer(cx: &Cx) -> Vec<Model> {
    let finned = cx.has(Feature::Fins);
    let dodecagon = |top_radius: f32| PrismSpec {
        sides: if finned { 16 } else { 12 },
        top_radius,
        phase_radians: std::f32::consts::PI / 12.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    };
    let (hx, hz) = if finned {
        ([0.14, 0.86], [0.06, 0.78])
    } else {
        ([0.0, 1.0], [0.0, 1.0])
    };
    let lerp = |r: [f32; 2], t: f32| r[0] + (r[1] - r[0]) * t;
    // Shares of the hull's own extent turned into shares of the box.
    let sx = |t: f32| lerp(hx, t);
    let sz = |t: f32| lerp(hz, t);
    let mut disc = Model::new();
    disc.add(
        prism(dodecagon(0.85)).fit_box(cx.at(hx, [0.0, 0.14], hz)),
        shade(cx.paint, 0.25),
        Look::Flat,
    );
    let mut pieces = vec![disc];
    if finned {
        let mut rim = Model::new();
        rim.add(
            prism(dodecagon(1.0)).fit_box(cx.at(hx, [0.13, 0.16], hz)),
            swatch::CHROME,
            Look::Flat,
        );
        pieces.push(rim);
    }
    let mut hull = Model::new();
    hull.add(
        prism(dodecagon(0.70)).fit_box(cx.at(
            [sx(0.10), sx(0.90)],
            [0.14, 0.30],
            [sz(0.10), sz(0.90)],
        )),
        cx.paint,
        Look::Flat,
    );
    pieces.push(hull);
    if cx.has(Feature::Pilot) {
        pieces.push(tapered_piece(
            cx,
            [sx(0.30), sx(0.70)],
            [0.30, 0.38],
            [sz(0.30), sz(0.70)],
            [0.1, 0.1, 0.1, 0.1],
            cx.paint.lighter(0.10),
        ));
    } else {
        pieces.push(tapered_piece(
            cx,
            [sx(0.34), sx(0.66)],
            [0.30, 0.50],
            [sz(0.34), sz(0.66)],
            [0.3, 0.3, 0.3, 0.3],
            cx.paint.lighter(0.10),
        ));
    }
    let (cxm, czm) = (sx(0.5), sz(0.5));
    let dx = 0.04 * (hx[1] - hx[0]) / 1.0;
    let dz = 0.04 * (hz[1] - hz[0]) / 1.0;
    let blob = |w: f32| ([cxm - w * dx, cxm + w * dx], [czm - w * dz, czm + w * dz]);
    if cx.has(Feature::Pilot) {
        let green = Paint::Green.colour();
        let at = |r: f32| ([cxm - r, cxm + r], [czm - r, czm + r]);
        let (rx, rz) = at(0.075);
        pieces.push(ball_piece(cx, rx, [0.36, 0.56], rz, green));
        let (rx, rz) = at(0.055);
        pieces.push(ball_piece(cx, rx, [0.54, 0.68], rz, green));
        pieces.push(box_piece(
            cx,
            [cxm - 0.04, cxm + 0.04],
            [0.60, 0.63],
            [czm + 0.04, czm + 0.06],
            swatch::BLACK,
        ));
        pieces.push(tapered_piece(
            cx,
            [cxm - 0.10, cxm + 0.10],
            [0.36, 0.62],
            [czm - 0.16, czm - 0.10],
            [0.2, 0.2, 0.0, 0.0],
            cx.paint.darker(0.1),
        ));
        for x in [cxm - 0.03, cxm + 0.03] {
            pieces.push(rod_piece(
                cx,
                [x, 0.66, czm],
                [x, 0.76, czm],
                0.008 * cx.b.width(),
                5,
                green,
            ));
        }
    } else if !cx.has(Feature::Lights) {
        let (bx, bz) = blob(1.0);
        pieces.push(ball_piece(cx, bx, [0.46, 0.62], bz, swatch::GLASS));
    }
    if cx.has(Feature::Lights) {
        let yellow = Paint::Yellow.colour();
        let (bx, bz) = blob(1.1);
        pieces.push(ball_piece(cx, bx, [0.46, 0.60], bz, yellow));
        for k in 0..8u8 {
            let a = f32::from(k) * std::f32::consts::FRAC_PI_4;
            let (x, z) = (0.5 + 0.43 * a.cos(), 0.5 + 0.43 * a.sin());
            pieces.push(ball_piece(
                cx,
                [x - 0.03, x + 0.03],
                [0.08, 0.17],
                [z - 0.03, z + 0.03],
                yellow,
            ));
        }
    }
    if finned {
        // Stub wings with upright swept tip fins, twin guns forward and twin thrusters aft.
        for (wing, tip) in [
            ([0.0, sx(0.10)], [0.0, 0.05]),
            ([sx(0.90), 1.0], [0.95, 1.0]),
        ] {
            pieces.push(box_piece(
                cx,
                wing,
                [0.07, 0.12],
                [sz(0.34), sz(0.58)],
                cx.paint.darker(0.1),
            ));
            pieces.push(tapered_piece(
                cx,
                tip,
                [0.07, 0.56],
                [sz(0.22), sz(0.62)],
                [0.0, 0.0, 0.0, 0.7],
                cx.trim,
            ));
        }
        for x in [0.34, 0.66] {
            pieces.push(rod_piece(
                cx,
                [x, 0.20, sz(0.72)],
                [x, 0.20, 1.0],
                0.012 * cx.b.width(),
                6,
                swatch::RED,
            ));
        }
        for x in [[0.34, 0.44], [0.56, 0.66]] {
            pieces.push(box_piece(
                cx,
                x,
                [0.10, 0.22],
                [0.0, sz(0.16)],
                swatch::CHROME,
            ));
        }
    }
    pieces
}
