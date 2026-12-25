//! Special kinds of the vehicle recipe: racers, a motorcycle and cart, a circus wagon and a saucer.

use super::{Cx, Feature, box_piece, night_box_piece, painted, rod_piece, shade, tapered_piece};
use crate::parts::body::{Section, body};
use crate::parts::mark::{On, rect};
use crate::parts::paint::Paint;
use crate::parts::wheel::{Wheel, axle, wheel};
use crate::prelude::*;
use crate::solid::{BottomCap, Caps, PrismSpec, SideShading, Solid, ball, prism, rod};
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
    // Before the driver, whose skin is a car paint.
    cx.shine(&mut pieces, &[cx.paint, wing], swatch::GLASS);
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
    // Before the driver, whose skin is a car paint.
    cx.shine(
        &mut pieces,
        &[cx.paint, shade(cx.paint, 0.12)],
        swatch::GLASS,
    );
    pieces.push(ball_piece(
        cx,
        [0.455, 0.545],
        [0.42, 0.54],
        [0.42, 0.51],
        Paint::Tan.colour(),
    ));
    let past_head = pieces.len();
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
    // Struts from the splitter up into the nose underside (y 0.22).
    for x in [[0.455, 0.475], [0.525, 0.545]] {
        pieces.push(box_piece(cx, x, [0.10, 0.24], [0.94, 0.98], cx.trim));
    }
    let wing_y = if cx.has(Feature::HighWing) {
        [0.70, 0.74]
    } else {
        [0.50, 0.54]
    };
    for x in [0.38, 0.62] {
        // Foot inside the tail body (z from 0.10, top y 0.34), leaning back to the wing.
        pieces.push(rod_piece(
            cx,
            [x, 0.26, 0.14],
            [x, wing_y[0], 0.06],
            0.012 * cx.b.width(),
            6,
            swatch::BLACK,
        ));
    }
    pieces.push(box_piece(cx, [0.22, 0.78], wing_y, [0.0, 0.10], cx.trim));
    if let Some(added) = pieces.get_mut(past_head..) {
        cx.shine(added, &[cx.trim], swatch::GLASS);
    }
    pieces
}

/// A cruiser motorcycle: fat rear tyre, raked chrome forks, a V-twin, a teardrop tank and pipes.
///
/// `Rider` seats a helmeted rider in a leather jacket and jeans.
pub(super) fn motorcycle(cx: &Cx) -> Vec<Model> {
    let [x_lo, y_min, z_lo] = cx.b.min();
    let [width, _, length] = cx.b.size();
    let centre_x = f32::midpoint(x_lo, cx.b.max()[0]);
    let mut pieces = Vec::new();
    for (z_share, tyre_width) in [(0.155, 0.24), (0.85, 0.13)] {
        let spec = cx.wheel(0.22, tyre_width, 0.55);
        let centre = [centre_x, y_min + spec.drop(), z_lo + z_share * length];
        pieces.push(wheel(centre, spec, Side::E, swatch::TYRE, swatch::CHROME));
        // The wheel shows both sides, so the far one gets its hub disc too.
        let mut hub = Model::new();
        let face = centre_x - tyre_width * width / 2.0;
        hub.add(
            rod(
                [face, centre[1], centre[2]],
                [face - 0.03 * spec.radius, centre[1], centre[2]],
                spec.hub * spec.radius,
                spec.sides,
            ),
            swatch::CHROME,
            Look::Flat,
        );
        pieces.push(hub);
    }
    let tube = |a: [f32; 3], b: [f32; 3], radius: f32, colour: Colour| {
        rod_piece(cx, a, b, radius * width, 6, colour)
    };
    // Frame.
    pieces.push(tube(
        [0.5, 0.58, 0.69],
        [0.5, 0.40, 0.34],
        0.035,
        swatch::BLACK,
    ));
    pieces.push(tube(
        [0.5, 0.40, 0.34],
        [0.5, 0.23, 0.155],
        0.035,
        swatch::BLACK,
    ));
    pieces.push(tube(
        [0.5, 0.56, 0.69],
        [0.5, 0.15, 0.62],
        0.035,
        swatch::BLACK,
    ));
    pieces.push(tube(
        [0.5, 0.15, 0.62],
        [0.5, 0.23, 0.155],
        0.035,
        swatch::BLACK,
    ));
    // Engine block, the two chrome cylinders of the V and a pipe down each side.
    pieces.push(box_piece(
        cx,
        [0.36, 0.64],
        [0.15, 0.32],
        [0.40, 0.62],
        swatch::NAVY_GREY,
    ));
    for z in [[0.41, 0.49], [0.53, 0.61]] {
        pieces.push(tapered_piece(
            cx,
            [0.37, 0.63],
            [0.30, 0.43],
            z,
            [0.2, 0.2, 0.1, 0.1],
            swatch::CHROME,
        ));
    }
    for x in [0.30, 0.70] {
        pieces.push(tube(
            [x, 0.24, 0.60],
            [x, 0.17, 0.44],
            0.045,
            swatch::CHROME,
        ));
        pieces.push(tube(
            [x, 0.17, 0.44],
            [x, 0.21, 0.03],
            0.060,
            swatch::CHROME,
        ));
        pieces.push(tube(
            [0.5, 0.20, 0.63],
            [x, 0.20, 0.70],
            0.025,
            swatch::CHROME,
        ));
    }
    // Forks, handlebar, grips and headlight.
    for x in [0.39, 0.61] {
        pieces.push(tube(
            [x, 0.22, 0.85],
            [x, 0.66, 0.68],
            0.035,
            swatch::CHROME,
        ));
        pieces.push(tube(
            [x, 0.66, 0.68],
            [x, 0.70, 0.66],
            0.025,
            swatch::CHROME,
        ));
    }
    pieces.push(tube(
        [0.20, 0.70, 0.66],
        [0.80, 0.70, 0.66],
        0.025,
        swatch::CHROME,
    ));
    for x in [[0.14, 0.26], [0.74, 0.86]] {
        pieces.push(box_piece(
            cx,
            x,
            [0.68, 0.72],
            [0.645, 0.675],
            swatch::BLACK,
        ));
    }
    pieces.push(ball_piece(
        cx,
        [0.39, 0.61],
        [0.54, 0.65],
        [0.70, 0.80],
        swatch::CHROME,
    ));
    let headlight = pieces.len();
    pieces.push(night_box_piece(
        cx,
        [0.45, 0.55],
        [0.57, 0.62],
        [0.795, 0.808],
        swatch::WHITE,
    ));
    // Tank, seat and the two mudguards.
    let ring = |at: f32, y0: f32, y1: f32, half: f32| Section {
        at,
        y0,
        belt: f32::midpoint(y0, y1),
        y1,
        bottom: half * 0.6,
        shoulder: half,
        top: half * 0.5,
    };
    pieces.push(body(
        cx.at([0.32, 0.68], [0.38, 0.60], [0.46, 0.70]),
        &[
            ring(0.0, 0.05, 0.45, 0.4),
            ring(0.6, 0.0, 1.0, 1.0),
            ring(1.0, 0.35, 0.85, 0.5),
        ],
        cx.paint,
    ));
    pieces.push(body(
        cx.at([0.36, 0.64], [0.36, 0.48], [0.22, 0.48]),
        &[
            ring(0.0, 0.55, 1.0, 0.6),
            ring(0.35, 0.20, 0.65, 1.0),
            ring(1.0, 0.10, 0.60, 0.5),
        ],
        swatch::BLACK,
    ));
    pieces.push(body(
        cx.at([0.34, 0.66], [0.32, 0.52], [0.01, 0.30]),
        &[
            ring(0.0, 0.0, 0.35, 0.7),
            ring(0.45, 0.70, 1.0, 1.0),
            ring(1.0, 0.40, 0.70, 0.8),
        ],
        cx.paint,
    ));
    pieces.push(body(
        cx.at([0.40, 0.60], [0.34, 0.52], [0.73, 0.97]),
        &[
            ring(0.0, 0.35, 0.65, 0.8),
            ring(0.5, 0.75, 1.0, 1.0),
            ring(1.0, 0.0, 0.25, 0.7),
        ],
        cx.paint,
    ));
    // Before the tail lamp and the rider, and around the headlight, which may share a white paint.
    for (i, piece) in pieces.iter_mut().enumerate() {
        if i != headlight {
            cx.shine(std::slice::from_mut(piece), &[cx.paint], swatch::GLASS);
        }
    }
    pieces.push(box_piece(
        cx,
        [0.44, 0.56],
        [0.36, 0.41],
        [0.0, 0.02],
        swatch::RED,
    ));
    if cx.has(Feature::Rider) {
        let jacket = Paint::Brown.colour();
        let jeans = Paint::Navy.colour();
        // Navy level faces would draw as water, so the jeans' tops take slate.
        let dry = |m: Model| m.recolour_level(jeans, Paint::Slate.colour());
        // A block from the `[x0, x1, z0, z1]` shares at the foot to those at the head.
        let block = |y: [f32; 2], foot: [f32; 4], head: [f32; 4], colour: Colour| {
            let ring = |level: f32, [x0, x1, z0, z1]: [f32; 4]| {
                [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
                    .map(|[x, z]| cx.pt(x, level, z))
                    .to_vec()
            };
            let mut model = Model::new();
            if let Ok(solid) = Solid::loft(
                &[ring(y[0], foot), ring(y[1], head)],
                Caps::Both,
                SideShading::Faceted,
            ) {
                model.add(solid, colour, Look::Flat);
            }
            model
        };
        // Hips, then a torso widening to the shoulders.
        pieces.push(block(
            [0.44, 0.53],
            [0.30, 0.70, 0.31, 0.45],
            [0.30, 0.70, 0.32, 0.45],
            jeans,
        ));
        if let Some(hips) = pieces.pop() {
            pieces.push(dry(hips));
        }
        pieces.push(block(
            [0.52, 0.77],
            [0.28, 0.72, 0.32, 0.45],
            [0.19, 0.81, 0.39, 0.50],
            jacket,
        ));
        for (hip, knee, foot) in [(0.36, 0.23, 0.22), (0.64, 0.77, 0.78)] {
            pieces.push(dry(tube(
                [hip, 0.49, 0.39],
                [knee, 0.47, 0.58],
                0.085,
                jeans,
            )));
            pieces.push(dry(tube(
                [knee, 0.47, 0.58],
                [foot, 0.23, 0.69],
                0.070,
                jeans,
            )));
            pieces.push(box_piece(
                cx,
                [foot - 0.07, foot + 0.07],
                [0.18, 0.24],
                [0.66, 0.75],
                swatch::BLACK,
            ));
        }
        for (shoulder, elbow, grip) in [(0.24, 0.16, 0.20), (0.76, 0.84, 0.80)] {
            pieces.push(tube(
                [shoulder, 0.73, 0.44],
                [elbow, 0.63, 0.54],
                0.075,
                jacket,
            ));
            pieces.push(tube(
                [elbow, 0.63, 0.54],
                [grip, 0.70, 0.645],
                0.060,
                jacket,
            ));
            pieces.push(ball_piece(
                cx,
                [grip - 0.06, grip + 0.06],
                [0.675, 0.73],
                [0.635, 0.69],
                swatch::BLACK,
            ));
        }
        // Face, then a helmet in the bike's paint with a dark visor.
        pieces.push(ball_piece(
            cx,
            [0.37, 0.63],
            [0.77, 0.91],
            [0.42, 0.54],
            Paint::Tan.colour(),
        ));
        pieces.push(block(
            [0.86, 0.93],
            [0.33, 0.67, 0.39, 0.555],
            [0.33, 0.67, 0.39, 0.555],
            cx.paint,
        ));
        pieces.push(block(
            [0.93, 1.0],
            [0.33, 0.67, 0.39, 0.555],
            [0.41, 0.59, 0.43, 0.52],
            cx.paint,
        ));
        pieces.push(box_piece(
            cx,
            [0.37, 0.63],
            [0.84, 0.875],
            [0.54, 0.562],
            swatch::BLACK,
        ));
    }
    pieces
}

/// A platform cart: a thin deck on four small wheels, with a push handle at its tail.
pub(super) fn cart(cx: &Cx) -> Vec<Model> {
    let steel = Paint::Grey.colour();
    let mut deck = box_piece(cx, [0.12, 0.88], [0.16, 0.20], [0.05, 0.96], cx.paint);
    for x in [0.31, 0.50, 0.69] {
        let seam = rect([x - 0.008, x + 0.008], [0.06, 0.95]);
        painted(
            &mut deck,
            cx,
            On::Top(0.20),
            0.05,
            &seam,
            shade(cx.paint, 0.20),
        );
    }
    let mut pieces = vec![deck];
    // A steel rim round the plank deck, and the seams between its planks.
    for x in [[0.08, 0.13], [0.87, 0.92]] {
        pieces.push(box_piece(cx, x, [0.13, 0.22], [0.03, 0.98], steel));
    }
    for z in [[0.03, 0.06], [0.95, 0.98]] {
        pieces.push(box_piece(cx, [0.13, 0.87], [0.13, 0.22], z, steel));
    }
    let wheel_spec = cx.wheel(0.065, 0.07, 0.45);
    for z in [0.14, 0.86] {
        pieces.push(axle(cx.b, z, wheel_spec, swatch::TYRE, swatch::CHROME));
        for x in [[0.02, 0.05], [0.95, 0.98]] {
            pieces.push(box_piece(
                cx,
                x,
                [0.06, 0.13],
                [z - 0.015, z + 0.015],
                steel,
            ));
        }
    }
    // The upright hoop handle at the tail, with a middle brace and a black grip.
    let radius = 0.022 * cx.b.width();
    for x in [0.16, 0.84] {
        pieces.push(rod_piece(
            cx,
            [x, 0.20, 0.07],
            [x, 0.95, 0.07],
            radius,
            6,
            steel,
        ));
    }
    for y in [0.60, 0.95] {
        pieces.push(rod_piece(
            cx,
            [0.16, y, 0.07],
            [0.84, y, 0.07],
            radius,
            6,
            steel,
        ));
    }
    pieces.push(rod_piece(
        cx,
        [0.28, 0.95, 0.07],
        [0.72, 0.95, 0.07],
        1.8 * radius,
        6,
        swatch::BLACK,
    ));
    pieces
}

/// A carved circus wagon: a see-through cage barred on all four sides, figures at its corners,
/// scrollwork and flags on the roof, and spoked wheels, small in front and large behind.
pub(super) fn cage_wagon(cx: &Cx) -> Vec<Model> {
    let silver = Paint::Silver.colour();
    let mut pieces = vec![
        box_piece(cx, [0.10, 0.90], [0.36, 0.44], [0.05, 0.95], cx.paint),
        box_piece(cx, [0.10, 0.90], [0.83, 0.88], [0.05, 0.95], cx.paint),
    ];
    // Corner posts, then thin bars along both sides and across both ends.
    for x in [[0.10, 0.15], [0.85, 0.90]] {
        for z in [[0.05, 0.08], [0.92, 0.95]] {
            pieces.push(box_piece(cx, x, [0.44, 0.83], z, cx.paint));
        }
    }
    for i in 0..13u8 {
        let z = 0.12 + f32::from(i) * (0.76 / 12.0);
        for x in [[0.11, 0.13], [0.87, 0.89]] {
            pieces.push(box_piece(
                cx,
                x,
                [0.44, 0.83],
                [z - 0.006, z + 0.006],
                swatch::BLACK,
            ));
        }
    }
    for x in [0.26, 0.38, 0.50, 0.62, 0.74] {
        for z in [[0.06, 0.07], [0.93, 0.94]] {
            pieces.push(box_piece(
                cx,
                [x - 0.012, x + 0.012],
                [0.44, 0.83],
                z,
                swatch::BLACK,
            ));
        }
    }
    for x in [[0.11, 0.13], [0.87, 0.89]] {
        pieces.push(box_piece(cx, x, [0.60, 0.615], [0.08, 0.92], swatch::BLACK));
    }
    for (z, radius) in [(0.19, 0.21), (0.80, 0.155)] {
        pieces.extend(spoked_wheels(cx, z, radius));
    }
    // A figure standing at each corner: plinth, robe, shoulders and head.
    for x in [[0.0, 0.11], [0.89, 1.0]] {
        for z in [[0.0, 0.09], [0.91, 1.0]] {
            pieces.push(box_piece(cx, x, [0.37, 0.43], z, silver));
            let inner = [x[0] + 0.015, x[1] - 0.015];
            pieces.push(tapered_piece(
                cx,
                inner,
                [0.43, 0.72],
                [z[0] + 0.01, z[1] - 0.01],
                [0.2, 0.2, 0.15, 0.15],
                silver,
            ));
            pieces.push(ball_piece(
                cx,
                [x[0] + 0.025, x[1] - 0.025],
                [0.71, 0.82],
                [z[0] + 0.022, z[1] - 0.022],
                silver,
            ));
        }
    }
    // Scrollwork along each roof edge with a lying beast in the middle.
    for x in [[0.09, 0.15], [0.85, 0.91]] {
        pieces.push(box_piece(cx, x, [0.88, 0.91], [0.06, 0.94], silver));
        for z in [0.13, 0.27, 0.73, 0.87] {
            pieces.push(tapered_piece(
                cx,
                x,
                [0.91, 0.945],
                [z - 0.06, z + 0.06],
                [0.0, 0.0, 0.35, 0.35],
                silver,
            ));
        }
        pieces.push(tapered_piece(
            cx,
            x,
            [0.91, 0.935],
            [0.34, 0.66],
            [0.0, 0.0, 0.2, 0.2],
            silver,
        ));
        pieces.push(ball_piece(cx, x, [0.925, 0.975], [0.41, 0.57], silver));
        pieces.push(ball_piece(cx, x, [0.945, 0.995], [0.54, 0.61], silver));
    }
    for (x, z) in [(0.12, 0.03), (0.88, 0.03), (0.12, 0.97), (0.88, 0.97)] {
        pieces.push(rod_piece(
            cx,
            [x, 0.88, z],
            [x, 1.0, z],
            0.006 * cx.b.height(),
            4,
            silver,
        ));
        let flag = if (z < 0.5) == (x < 0.5) {
            swatch::RED
        } else {
            Paint::Navy.colour()
        };
        let fly = if z < 0.5 {
            [z, z + 0.07]
        } else {
            [z - 0.07, z]
        };
        let cloth = box_piece(cx, [x - 0.008, x + 0.008], [0.94, 0.995], fly, flag);
        pieces.push(cloth.recolour_level(flag, shade(flag, 0.0)));
    }
    // Front bolster, draw pole and the carved drop under the floor.
    pieces.push(box_piece(
        cx,
        [0.20, 0.80],
        [0.22, 0.36],
        [0.74, 0.86],
        cx.trim,
    ));
    pieces.push(rod_piece(
        cx,
        [0.50, 0.20, 0.84],
        [0.50, 0.08, 1.0],
        0.012 * cx.b.height(),
        4,
        cx.trim,
    ));
    for x in [[0.10, 0.12], [0.88, 0.90]] {
        pieces.push(tapered_piece(
            cx,
            x,
            [0.33, 0.36],
            [0.40, 0.58],
            [0.0, 0.0, 0.0, 0.0],
            silver,
        ));
    }
    pieces
}

/// A pair of spoked wagon wheels at length share `z`, `radius` a share of the box height: a pale
/// rim round a yellow face with red spokes and hub, shod in black.
fn spoked_wheels(cx: &Cx, z: f32, radius: f32) -> Vec<Model> {
    let [width, height, _] = cx.b.size();
    let r = radius * height;
    let mut pieces = Vec::new();
    for (x, outer, out) in [(0.07, Side::W, -1.0), (0.93, Side::E, 1.0)] {
        let spec = Wheel {
            radius: r,
            width: 0.08 * width,
            sides: 12,
            hub: 0.90,
        };
        let centre = cx.pt(x, radius, z);
        pieces.push(wheel(centre, spec, outer, swatch::TYRE, cx.trim));
        // Each layer stands a little further out than the one under it.
        let rim = centre[0] + out * (0.04 * width + 0.03 * r);
        let disc = |from: f32, depth: f32, reach: f32, sides: usize, colour: Colour| {
            let mut model = Model::new();
            model.add(
                rod(
                    [from, centre[1], centre[2]],
                    [from + out * depth * r, centre[1], centre[2]],
                    reach * r,
                    sides,
                ),
                colour,
                Look::Flat,
            );
            model
        };
        pieces.push(disc(rim, 0.03, 0.74, 12, Paint::Yellow.colour()));
        let face = rim + out * 0.06 * r;
        for k in 0..6u8 {
            let a = f32::from(k) * std::f32::consts::FRAC_PI_6;
            let (dy, dz) = (0.82 * r * a.sin(), 0.82 * r * a.cos());
            let mut spoke = Model::new();
            spoke.add(
                rod(
                    [face, centre[1] - dy, centre[2] - dz],
                    [face, centre[1] + dy, centre[2] + dz],
                    0.035 * r,
                    4,
                ),
                swatch::RED,
                Look::Flat,
            );
            pieces.push(spoke);
        }
        pieces.push(disc(face, 0.08, 0.18, 8, swatch::DARK_RED));
    }
    pieces
}

/// A saucer disc standing on its lower disc; no wheels.
///
/// The hull is twelve-sided.
/// With `fins` it is sixteen-sided with a chrome rim, and narrows so the tip fins and guns reach
/// the box edges.
pub(super) fn saucer(cx: &Cx) -> Vec<Model> {
    let finned = cx.has(Feature::Fins);
    let hull_prism = |top_radius: f32| PrismSpec {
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
        prism(hull_prism(0.85)).fit_box(cx.at(hx, [0.0, 0.14], hz)),
        shade(cx.paint, 0.25),
        Look::Flat,
    );
    let mut pieces = vec![disc];
    if finned {
        let mut rim = Model::new();
        rim.add(
            prism(hull_prism(1.0)).fit_box(cx.at(hx, [0.13, 0.16], hz)),
            swatch::CHROME,
            Look::Flat,
        );
        pieces.push(rim);
    }
    let mut hull = Model::new();
    hull.add(
        prism(hull_prism(0.70)).fit_box(cx.at(
            [sx(0.10), sx(0.90)],
            [if finned { 0.15 } else { 0.13 }, 0.30],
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
        // Dark portholes round the hull, between the rim lights.
        for k in 0..8u8 {
            let a = (f32::from(k) + 0.5) * std::f32::consts::FRAC_PI_4;
            let (x, z) = (0.5 + 0.34 * a.cos(), 0.5 + 0.34 * a.sin());
            pieces.push(ball_piece(
                cx,
                [x - 0.035, x + 0.035],
                [0.18, 0.28],
                [z - 0.035, z + 0.035],
                swatch::GLASS,
            ));
        }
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
        // Tip faces inset from the wing end faces (x 0 and 1.0), sharing no plane with them.
        for (wing, tip) in [
            ([0.0, sx(0.10)], [0.008, 0.05]),
            ([sx(0.90), 1.0], [0.95, 0.992]),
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
                [0.10, 0.56],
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
