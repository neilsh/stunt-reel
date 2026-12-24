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
/// The pod's stations.
const POD: [[f32; 4]; 6] = [
    [0.465, 0.36, 0.56, 0.030],
    [0.545, 0.23, 0.65, 0.076],
    [0.640, 0.17, 0.66, 0.098],
    [0.740, 0.16, 0.64, 0.100],
    [0.820, 0.18, 0.56, 0.086],
    [0.878, 0.25, 0.43, 0.042],
];
/// The door windows' `[aft, fore]` ends, each between two pod stations.
const DOORS: [[f32; 2]; 2] = [[0.565, 0.632], [0.652, 0.722]];
/// How far a door window stands off the pod, in metres: one depth step at about 240 m.
const PROUD: f32 = 0.035;
/// A skid runner's section.
const SQUARE: [[f32; 2]; 4] = [[1.0, 0.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, 0.0]];

/// Builds the scout into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let k = scale(b, DRAWN);
    let pod = hull(b, &OVAL, 0.5, &POD);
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
        for [z0, z1] in DOORS {
            let outline = [
                [0.355, z0 + 0.010],
                [0.380, z0],
                [0.472, z0],
                [0.497, z0 + 0.010],
                [0.497, z1 - 0.010],
                [0.472, z1],
                [0.380, z1],
                [0.355, z1 - 0.010],
            ];
            let window = pane(b, side, PROUD * k, &outline);
            // The loft lists its rim before its two sheets; a body-coloured rim hides the step.
            let rim = 2 * outline.len();
            let colours = (0..window.faces.len())
                .map(|i| if i < rim { BODY.0 } else { GLASS.0 })
                .collect();
            let mut pane = Model::new();
            pane.add_painted(window, colours, Look::Flat);
            m.try_add(budget, pane);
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

/// A pane on the pod's `side`, `proud` metres off the skin and as far sunk into it.
///
/// `outline` is `[y, z]` shares on the pod's flat side, all between the same two stations.
fn pane(b: Box3, side: f32, proud: f32, outline: &[[f32; 2]]) -> Solid {
    let sheet = |off: f32| {
        outline
            .iter()
            .map(|&[y, z]| {
                let p = b.point_at([0.5 + side * half_width(z), y, z]);
                [p[0] + side * off, p[1], p[2]]
            })
            .collect::<Vec<_>>()
    };
    lofted(&[sheet(-proud), sheet(proud)], SideShading::Faceted)
}

/// The pod's half width at the share `z`, as a share of the box width.
fn half_width(z: f32) -> f32 {
    POD.windows(2)
        .find_map(|pair| match pair {
            &[[z0, _, _, h0], [z1, _, _, h1]] if (z0..=z1).contains(&z) => {
                Some(h0 + (h1 - h0) * (z - z0) / (z1 - z0))
            }
            _ => None,
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every door window corner is `PROUD` off the pod's flat side or as far inside it.
    #[test]
    fn the_door_windows_lie_on_the_pod() {
        for size in [DRAWN, [8.68, 2.28, 24.0], [4.0, 2.28, 11.9]] {
            let site = Site {
                size,
                seed: 0,
                budget: 2000,
            };
            let b = site.box3().expect("a box");
            let k = scale(b, DRAWN);
            let mut m = Model::new();
            doors(b, &mut Budget(u32::MAX), &mut m, k);
            let mesh = m.finish_with(size, FitMode::Exact);
            let mut corners = 0;
            for ((triangle, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                if colours[0] != GLASS.0 {
                    continue;
                }
                for p in triangle {
                    let [y, z] = [p[1] / size[1], p[2] / size[2] + 0.5];
                    let [aft, fore] = POD
                        .array_windows::<2>()
                        .find(|[aft, fore]| aft[0] <= z && z <= fore[0])
                        .expect("a window between two stations");
                    let t = (z - aft[0]) / (fore[0] - aft[0]);
                    let [bottom, top, half] = [1, 2, 3].map(|i| aft[i] + t * (fore[i] - aft[i]));
                    let up = (y - bottom) / (top - bottom);
                    assert!((0.3..=0.7).contains(&up), "off the flat side: {up}");
                    let off = p[0].abs() - half * size[0];
                    assert!((off.abs() - PROUD * k).abs() < 1e-3, "{off} m off the skin");
                    corners += 1;
                }
            }
            assert_eq!(
                corners,
                4 * 12 * 3,
                "two glass sheets on each of four panes"
            );
        }
    }
}
