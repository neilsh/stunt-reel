//! The Black Hawk: one fuselage-and-boom loft, a four-blade rotor, a swept fin carrying the tail
//! rotor, wheels, then the engines and glazing detail; the glass is paint.
//!
//! Both rotors turn on the propeller word.

use super::parts::{self, BLADE, CROSS, GLASS, OVAL, Rotor, SECTION, TIP, glazed, hull, lofted};
use crate::prelude::*;
use crate::solid::{SideShading, rod};

/// The airframe's dark grey, a shade under [`swatch::NAVY_GREY`] so the glass stands out.
const BODY: Colour = Colour::hex(0x44_4b_53);
/// The engine nacelles' darker grey.
const NACELLE: Colour = Colour::hex(0x34_39_40);

/// The fuselage-and-boom stations, `[z, bottom, top, half width]` in box shares.
const FUSELAGE: [[f32; 4]; 10] = [
    [0.045, 0.40, 0.50, 0.008],
    [0.12, 0.38, 0.50, 0.012],
    [0.35, 0.31, 0.52, 0.022],
    [0.46, 0.20, 0.58, 0.058],
    [0.54, 0.15, 0.63, 0.088],
    [0.68, 0.15, 0.64, 0.090],
    // Where the windscreen starts, in line with its neighbours.
    [0.735, 0.157, 0.599, 0.0845],
    [0.76, 0.16, 0.58, 0.082],
    [0.83, 0.19, 0.45, 0.055],
    [0.86, 0.23, 0.36, 0.026],
];

/// Builds the Black Hawk into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let fuselage = hull(b, &SECTION, 0.5, &FUSELAGE);
    // The canopy is paint, above the section's shoulder from the windscreen forward.
    let colours = glazed(&fuselage, SECTION.len(), 6..9, 2..7, BODY);
    let mut airframe = Model::new();
    airframe.add_painted(fuselage, colours, Look::Gouraud);
    let painted = m.try_add(budget, airframe);
    if painted {
        parts::nose_glass(b, budget, m, &SECTION, FUSELAGE[9], 0.55);
    }

    // The front blade tip and the side tips meet the box, unless a short box caps the reach.
    let radius = (b.width() / 2.0).min(0.35 * b.length());
    let rotor = Rotor {
        hub: [0.5, 0.83, 1.0 - radius / b.length()],
        radius,
        coning: 0.03,
        arms: &CROSS,
        chord: 0.4,
        thickness: 0.06,
        sweep: 0.16,
        hub_radius: 0.42,
        tip: Some(TIP),
    };
    parts::main_rotor(b, budget, m, rotor);
    parts::mast(b, budget, m, rotor, 0.6, 0.14);
    tail(b, budget, m);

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
            m.try_add_solid(budget, plate, BODY, Look::Flat);
        }
    }

    engines(b, budget, m);
    details(b, budget, m, painted);
    m.ground(GroundKind::Plain, |c| c == GLASS.0)
        .sheen(Sheen::Glass, |c| c == GLASS.0);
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
    m.try_add_solid(budget, fin, BODY, Look::Flat);

    let mut rotor = Model::new();
    // Each blade is three lengths, so its red tips do not lie over the black.
    for (lo, hi, colour) in [
        ([0.468, 0.305, 0.072], [0.478, 0.955, 0.086], BLADE),
        ([0.466, 0.955, 0.070], [0.480, 1.0, 0.088], TIP),
        ([0.466, 0.260, 0.070], [0.480, 0.305, 0.088], TIP),
        ([0.469, 0.61, 0.013], [0.477, 0.65, 0.145], BLADE),
        ([0.467, 0.607, 0.0], [0.479, 0.653, 0.013], TIP),
        ([0.467, 0.607, 0.145], [0.479, 0.653, 0.158], TIP),
    ] {
        rotor.add(
            b.part(lo, hi).map_or_else(Solid::default, Solid::box_),
            colour,
            Look::Flat,
        );
    }
    let hub = b.point_at([0.49, 0.63, 0.079]);
    let out = b.point_at([0.462, 0.63, 0.079]);
    rotor.add(rod(hub, out, 0.12, 6), BLADE, Look::Flat);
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
        m.try_add_solid(budget, nacelle, NACELLE, Look::Gouraud);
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
    m.try_add_solid(budget, fairing, BODY, Look::Gouraud);
}

/// Paints the cabin windows on a `painted` fuselage, then adds the windscreen post and exhausts.
fn details(b: Box3, budget: &mut Budget, m: &mut Model, painted: bool) {
    for side in [-1.0f32, 1.0].into_iter().filter(|_| painted) {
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
            ];
            parts::window(b, budget, m, &FUSELAGE, side, &outline);
        }
    }
    let post = [
        [0.599f32, 0.735],
        [0.580, 0.760],
        [0.450, 0.830],
        [0.360, 0.860],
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
        m.try_add_solid(budget, exhaust, BLADE, Look::Flat);
    }
}
