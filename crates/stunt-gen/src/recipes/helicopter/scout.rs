//! The light scout: an egg pod with a bubble nose, a thin boom, a four-blade rotor, skids and a
//! finned tail carrying the tail rotor, then the engine hump and door windows.
//!
//! Both rotors turn on the propeller word.

use super::parts::{self, BLADE, CROSS, GLASS, OVAL, Rotor, block, hull, lofted, ring, scale};
use crate::prelude::*;
use crate::solid::{SideShading, rod};

/// The airframe's colour.
const BODY: Colour = swatch::NAVY_GREY;
/// The box the metre lengths below are drawn for.
const DRAWN: [f32; 3] = [8.68, 2.28, 11.9];
/// The boom's six-sided section, `[across, up]`.
const HEX: [[f32; 2]; 6] = [
    [0.5, 0.0],
    [1.0, 0.5],
    [0.5, 1.0],
    [-0.5, 1.0],
    [-1.0, 0.5],
    [-0.5, 0.0],
];
/// A skid runner's section.
const SQUARE: [[f32; 2]; 4] = [[1.0, 0.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, 0.0]];

/// Builds the scout into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let k = scale(b, DRAWN);
    let pod = hull(
        b,
        &OVAL,
        0.5,
        &[
            [0.465, 0.36, 0.56, 0.030],
            [0.545, 0.23, 0.65, 0.076],
            [0.640, 0.17, 0.66, 0.098],
            [0.740, 0.16, 0.64, 0.100],
            [0.820, 0.18, 0.56, 0.086],
            [0.878, 0.25, 0.43, 0.042],
        ],
    );
    m.try_add_solid(budget, pod, BODY, Look::Gouraud);

    let radius = (b.width() / 2.0).min(0.35 * b.length());
    let rotor = Rotor {
        hub: [0.5, 0.86, 1.0 - radius / b.length()],
        radius,
        coning: 0.02,
        arms: &CROSS,
        chord: 0.30 * k,
        thickness: 0.055 * k,
        sweep: 0.0,
        hub_radius: 0.30 * k,
        tip: None,
    };
    parts::main_rotor(b, budget, m, rotor);
    parts::mast(b, budget, m, rotor, 0.60, 0.11 * k);
    let boom = hull(
        b,
        &HEX,
        0.5,
        &[
            [0.050, 0.485, 0.545, 0.007],
            [0.270, 0.445, 0.555, 0.015],
            [0.520, 0.350, 0.580, 0.032],
        ],
    );
    m.try_add_solid(budget, boom, BODY, Look::Gouraud);

    let glass = hull(
        b,
        &OVAL,
        0.5,
        &[
            [0.738, 0.385, 0.655, 0.103],
            [0.795, 0.310, 0.635, 0.101],
            [0.850, 0.285, 0.550, 0.079],
            [0.892, 0.290, 0.430, 0.036],
        ],
    );
    // Smooth, so the canopy shows a streak and not hard triangles.
    m.try_add_solid(budget, glass, GLASS, Look::Smooth);

    skids(b, budget, m, k);
    tail(b, budget, m, k);
    engine(b, budget, m, k);
    doors(b, budget, m, k);
    m.ground(GroundKind::Plain, |c| c == GLASS.0)
        .sheen(Sheen::Glass, |c| c == GLASS.0);
}

/// Adds the two runners with upturned toes and their splayed struts.
fn skids(b: Box3, budget: &mut Budget, m: &mut Model, k: f32) {
    let mut skids = Model::new();
    for (x, inner) in [(0.368f32, 0.445f32), (0.632, 0.555)] {
        let rings: Vec<_> = [
            [0.485f32, 0.018, 0.052],
            [0.530, 0.000, 0.042],
            [0.855, 0.000, 0.042],
            [0.900, 0.025, 0.066],
            [0.918, 0.082, 0.112],
        ]
        .iter()
        .map(|&[z, bottom, top]| ring(b, &SQUARE, [x, z], [bottom, top], 0.0065))
        .collect();
        skids.add(lofted(&rings, SideShading::Faceted), BLADE, Look::Flat);
        for (z, top_z) in [(0.585f32, 0.600f32), (0.795, 0.780)] {
            skids.add(
                rod(
                    b.point_at([x, 0.021, z]),
                    b.point_at([inner, 0.235, top_z]),
                    0.055 * k,
                    4,
                ),
                BLADE,
                Look::Flat,
            );
        }
    }
    m.try_add(budget, skids);
}

/// Adds the swept fin, the ventral fin and the tailplane, then the tail rotor on `-x`.
fn tail(b: Box3, budget: &mut Budget, m: &mut Model, k: f32) {
    let slab = |half: f32, y: f32, z0: f32, z1: f32| {
        [
            [0.5 + half, z0],
            [0.5 + half, z1],
            [0.5 - half, z1],
            [0.5 - half, z0],
        ]
        .iter()
        .map(|&[x, z]| b.point_at([x, y, z]))
        .collect::<Vec<_>>()
    };
    let fin = lofted(
        &[
            slab(0.007, 0.50, 0.045, 0.125),
            slab(0.006, 0.68, 0.022, 0.088),
            slab(0.004, 0.86, 0.008, 0.050),
        ],
        SideShading::Faceted,
    );
    m.try_add_solid(budget, fin, BODY, Look::Flat);
    let ventral = lofted(
        &[
            slab(0.004, 0.27, 0.024, 0.050),
            slab(0.0055, 0.50, 0.048, 0.100),
        ],
        SideShading::Faceted,
    );
    m.try_add_solid(budget, ventral, BODY, Look::Flat);
    let plan = Profile::poly(
        &[
            [0.385, 0.092],
            [0.500, 0.082],
            [0.615, 0.092],
            [0.610, 0.112],
            [0.500, 0.135],
            [0.390, 0.112],
        ]
        .map(|[x, z]| {
            let p = b.point_at([x, 0.0, z]);
            [p[0], p[2]]
        }),
    );
    let span = b.point_at([0.0, 0.49, 0.0])[1]..b.point_at([0.0, 0.512, 0.0])[1];
    if let Some(plate) = plan
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::Y, span, Caps::Both).ok())
    {
        m.try_add_solid(budget, plate, BODY, Look::Flat);
    }

    let reach = (0.055 * b.length()).min(0.33 * b.height());
    let hub = b.point_at([0.481, 0.60, 0.060]);
    let mut rotor = Model::new();
    let half = [0.014 * k, reach, 0.065 * k];
    if let Ok(blades) = Box3::try_new(
        [hub[0] - half[0], hub[1] - half[1], hub[2] - half[2]],
        [hub[0] + half[0], hub[1] + half[1], hub[2] + half[2]],
    ) {
        rotor.add(block(blades, [0.0; 3], [1.0; 3]), BLADE, Look::Flat);
    }
    let axle = b.point_at([0.497, 0.60, 0.060]);
    rotor.add(
        rod(axle, [hub[0] - 0.05 * k, hub[1], hub[2]], 0.09 * k, 6),
        BLADE,
        Look::Flat,
    );
    parts::spinner(m, budget, hub, [1.0, 0.0, 0.0], rotor);
}

/// Adds the engine hump over the cabin and its exhaust pipe.
fn engine(b: Box3, budget: &mut Budget, m: &mut Model, k: f32) {
    let hump = hull(
        b,
        &OVAL,
        0.5,
        &[
            [0.475, 0.50, 0.63, 0.030],
            [0.525, 0.56, 0.74, 0.054],
            [0.630, 0.60, 0.76, 0.056],
            [0.700, 0.56, 0.65, 0.034],
        ],
    );
    m.try_add_solid(budget, hump, BODY.darker(0.25), Look::Gouraud);
    let exhaust = rod(
        b.point_at([0.5, 0.665, 0.430]),
        b.point_at([0.5, 0.665, 0.500]),
        0.11 * k,
        8,
    );
    m.try_add_solid(budget, exhaust, BLADE, Look::Flat);
}

/// Adds the two door windows a side and the windscreen post.
fn doors(b: Box3, budget: &mut Budget, m: &mut Model, k: f32) {
    for side in [-1.0f32, 1.0] {
        for ([z0, z1], [inner, outer]) in [
            ([0.565f32, 0.632f32], [0.072f32, 0.101f32]),
            ([0.652, 0.722], [0.090, 0.1035]),
        ] {
            let outline = [
                [0.355, z0 + 0.010],
                [0.380, z0],
                [0.500, z0],
                [0.525, z0 + 0.010],
                [0.525, z1 - 0.010],
                [0.500, z1],
                [0.380, z1],
                [0.355, z1 - 0.010],
            ]
            .map(|[y, z]| {
                let p = b.point_at([0.0, y, z]);
                [p[1], p[2]]
            });
            let a = b.point_at([0.5 + side * inner, 0.0, 0.0])[0];
            let c = b.point_at([0.5 + side * outer, 0.0, 0.0])[0];
            if let Some(window) = Profile::poly(&outline)
                .ok()
                .and_then(|p| Solid::extrude(&p, Axis::X, a.min(c)..a.max(c), Caps::Both).ok())
            {
                m.try_add_solid(budget, window, GLASS, Look::Flat);
            }
        }
    }
    let mut post = Model::new();
    let line = [
        [0.655f32, 0.750],
        [0.645, 0.795],
        [0.560, 0.852],
        [0.440, 0.893],
    ];
    // Each segment is a little thinner than the last, so the joints share no edge.
    for (pair, half) in line.windows(2).zip([0.034f32, 0.032, 0.030]) {
        let &[[y0, z0], [y1, z1]] = pair else {
            continue;
        };
        post.add(
            rod(
                b.point_at([0.5, y0, z0]),
                b.point_at([0.5, y1, z1]),
                half * k,
                4,
            ),
            BODY,
            Look::Flat,
        );
    }
    m.try_add(budget, post);
}
