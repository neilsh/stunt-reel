//! The Black Hawk: one fuselage-and-boom loft, a four-blade rotor, a swept fin carrying the tail
//! rotor, wheels, then the engines and glazing detail.
//!
//! Both rotors turn on the propeller word.

use super::parts::{self, BLADE, GLASS, Rotor, TIP, add, block, lofted};
use crate::prelude::*;
use crate::solid::{SideShading, rod};

/// The airframe's dark grey, a shade under [`swatch::NAVY_GREY`] so the glass stands out.
const BODY: Colour = Colour::hex(0x44_4b_53);
/// The engine nacelles' darker grey.
const NACELLE: Colour = Colour::hex(0x34_39_40);

/// The fuselage section, `[across, up]`: across in half widths, up from belly to roof, with a
/// flat belly and chamfered shoulders.
const SECTION: [[f32; 2]; 10] = [
    [0.6, 0.0],
    [1.0, 0.2],
    [1.0, 0.55],
    [0.75, 0.85],
    [0.35, 1.0],
    [-0.35, 1.0],
    [-0.75, 0.85],
    [-1.0, 0.55],
    [-1.0, 0.2],
    [-0.6, 0.0],
];

/// An eight-sided section for glass, engines and fairing.
const OVAL: [[f32; 2]; 8] = [
    [0.45, 0.0],
    [1.0, 0.3],
    [1.0, 0.7],
    [0.45, 1.0],
    [-0.45, 1.0],
    [-1.0, 0.7],
    [-1.0, 0.3],
    [-0.45, 0.0],
];

/// The ring of `section` at the share `z`, from `bottom` to `top`, `half` wide about `x`.
fn ring(
    b: Box3,
    section: &[[f32; 2]],
    [x, z]: [f32; 2],
    [bottom, top]: [f32; 2],
    half: f32,
) -> Vec<[f32; 3]> {
    section
        .iter()
        .map(|&[across, up]| b.point_at([x + across * half, bottom + up * (top - bottom), z]))
        .collect()
}

/// A loft of `section` through `stations` of `[z, bottom, top, half width]` about `x`.
fn hull(b: Box3, section: &[[f32; 2]], x: f32, stations: &[[f32; 4]]) -> Solid {
    let rings: Vec<_> = stations
        .iter()
        .map(|&[z, bottom, top, half]| ring(b, section, [x, z], [bottom, top], half))
        .collect();
    lofted(&rings, SideShading::Smooth)
}

/// Builds the Black Hawk into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let fuselage = hull(
        b,
        &SECTION,
        0.5,
        &[
            [0.045, 0.40, 0.50, 0.008],
            [0.12, 0.38, 0.50, 0.012],
            [0.35, 0.31, 0.52, 0.022],
            [0.46, 0.20, 0.58, 0.058],
            [0.54, 0.15, 0.63, 0.088],
            [0.68, 0.15, 0.64, 0.090],
            [0.76, 0.16, 0.58, 0.082],
            [0.83, 0.19, 0.45, 0.055],
            [0.86, 0.23, 0.36, 0.026],
        ],
    );
    add(m, budget, fuselage, BODY, Look::Gouraud);

    // The front blade tip and the side tips meet the box, unless a short box caps the reach.
    let radius = (b.width() / 2.0).min(0.35 * b.length());
    let rotor = Rotor {
        hub: [0.5, 0.83, 1.0 - radius / b.length()],
        radius,
        coning: 0.03,
    };
    parts::main_rotor(b, budget, m, rotor);
    parts::mast(b, budget, m, rotor, 0.6);
    tail(b, budget, m);

    let glass = hull(
        b,
        &OVAL,
        0.5,
        &[
            [0.735, 0.40, 0.595, 0.076],
            [0.775, 0.38, 0.575, 0.072],
            [0.820, 0.35, 0.495, 0.066],
            [0.850, 0.32, 0.405, 0.040],
        ],
    );
    add(m, budget, glass, GLASS, Look::Flat);

    for x in [0.35f32, 0.65] {
        let root = [0.5 + (x - 0.5) * 0.5, 0.24, 0.71];
        parts::gear(b, budget, m, [x, 0.72], 0.30, root);
    }
    parts::gear(b, budget, m, [0.5, 0.17], 0.18, [0.5, 0.42, 0.19]);
    let stabilator = Profile::poly(
        &[
            [0.33, 0.178],
            [0.50, 0.165],
            [0.67, 0.178],
            [0.66, 0.202],
            [0.50, 0.215],
            [0.34, 0.202],
        ]
        .map(|[x, z]| {
            let p = b.point_at([x, 0.0, z]);
            [p[0], p[2]]
        }),
    );
    if let Ok(profile) = stabilator {
        let y = b.point_at([0.0, 0.43, 0.0])[1];
        if let Ok(plate) = Solid::extrude(&profile, Axis::Y, y..y + 0.07, Caps::Both) {
            add(m, budget, plate, BODY, Look::Flat);
        }
    }

    engines(b, budget, m);
    details(b, budget, m);
    m.ground(GroundKind::Plain, |c| c == GLASS.0);
}

/// Adds the swept tail fin, then the tail rotor on its `-x` side.
fn tail(b: Box3, budget: &mut Budget, m: &mut Model) {
    let slab = |y: f32, z0: f32, z1: f32| {
        [[0.512, z0], [0.512, z1], [0.488, z1], [0.488, z0]]
            .iter()
            .map(|&[x, z]| b.point_at([x, y, z]))
            .collect::<Vec<_>>()
    };
    let fin = lofted(
        &[
            slab(0.42, 0.055, 0.15),
            slab(0.64, 0.038, 0.11),
            slab(0.86, 0.022, 0.07),
        ],
        SideShading::Faceted,
    );
    add(m, budget, fin, BODY, Look::Flat);

    let mut rotor = Model::new();
    rotor.add(
        block(b, [0.468, 0.26, 0.072], [0.478, 1.0, 0.086]),
        BLADE,
        Look::Flat,
    );
    rotor.add(
        block(b, [0.469, 0.61, 0.0], [0.477, 0.65, 0.158]),
        BLADE,
        Look::Flat,
    );
    let hub = b.point_at([0.49, 0.63, 0.079]);
    let out = b.point_at([0.462, 0.63, 0.079]);
    rotor.add(rod(hub, out, 0.12, 6), BLADE, Look::Flat);
    for (lo, hi) in [
        ([0.466, 0.955, 0.070], [0.480, 0.998, 0.088]),
        ([0.466, 0.262, 0.070], [0.480, 0.305, 0.088]),
        ([0.467, 0.607, 0.001], [0.479, 0.653, 0.013]),
        ([0.467, 0.607, 0.145], [0.479, 0.653, 0.157]),
    ] {
        rotor.add(block(b, lo, hi), TIP, Look::Flat);
    }
    parts::spinner(m, budget, hub, [1.0, 0.0, 0.0], rotor);
}

/// Adds the two engine nacelles and the rotor fairing between them.
fn engines(b: Box3, budget: &mut Budget, m: &mut Model) {
    for x in [0.415f32, 0.585] {
        let nacelle = hull(
            b,
            &OVAL,
            x,
            &[
                [0.50, 0.60, 0.70, 0.026],
                [0.55, 0.56, 0.73, 0.042],
                [0.66, 0.56, 0.73, 0.042],
                [0.71, 0.60, 0.69, 0.022],
            ],
        );
        add(m, budget, nacelle, NACELLE, Look::Gouraud);
    }
    let fairing = hull(
        b,
        &OVAL,
        0.5,
        &[
            [0.52, 0.58, 0.67, 0.035],
            [0.62, 0.60, 0.74, 0.050],
            [0.75, 0.55, 0.63, 0.035],
        ],
    );
    add(m, budget, fairing, BODY, Look::Gouraud);
}

/// Adds the cabin windows, windscreen post and exhausts.
fn details(b: Box3, budget: &mut Budget, m: &mut Model) {
    for x in [[0.406f32, 0.414], [0.586, 0.594]] {
        for z in [0.565f32, 0.645] {
            let outline = [
                [0.31, z + 0.008],
                [0.325, z],
                [0.395, z],
                [0.41, z + 0.008],
                [0.41, z + 0.050],
                [0.395, z + 0.058],
                [0.325, z + 0.058],
                [0.31, z + 0.050],
            ]
            .map(|[y, z]| {
                let p = b.point_at([0.0, y, z]);
                [p[1], p[2]]
            });
            let span = b.point_at([x[0], 0.0, 0.0])[0]..b.point_at([x[1], 0.0, 0.0])[0];
            let window = Profile::poly(&outline)
                .ok()
                .and_then(|p| Solid::extrude(&p, Axis::X, span, Caps::Both).ok());
            if let Some(window) = window {
                add(m, budget, window, GLASS, Look::Flat);
            }
        }
    }
    let post = [
        [0.597f32, 0.737],
        [0.580, 0.775],
        [0.500, 0.820],
        [0.412, 0.851],
    ];
    let mut screen = Model::new();
    // Each segment is a little thinner than the last, so the joints share no edge.
    for (pair, half) in post.windows(2).zip([0.036f32, 0.034, 0.032]) {
        let &[[y0, z0], [y1, z1]] = pair else {
            continue;
        };
        screen.add(
            rod(
                b.point_at([0.5, y0, z0]),
                b.point_at([0.5, y1, z1]),
                half,
                4,
            ),
            BODY,
            Look::Flat,
        );
    }
    m.try_add(budget, screen);
    for x in [0.415f32, 0.585] {
        let exhaust = rod(
            b.point_at([x, 0.65, 0.475]),
            b.point_at([x, 0.65, 0.515]),
            0.18,
            8,
        );
        add(m, budget, exhaust, BLADE, Look::Flat);
    }
}
