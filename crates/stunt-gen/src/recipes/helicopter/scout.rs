//! The light scout: an egg pod with a bubble nose, a thin boom, a four-blade rotor, skids and a
//! finned tail carrying the tail rotor, then the engine hump and door windows; the glass is paint.
//!
//! Both rotors turn on the propeller word.

use super::parts::{self, BLADE, CROSS, GLASS, OVAL, Rotor, glazed, hull, lofted, ring, scale};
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
/// The nose glass's lower edge at each of the pod's stations, as a share of its height there;
/// the first three have no glass.
const SILLS: [f32; 6] = [0.583, 0.583, 0.583, 0.583, 0.5, 0.333];
/// A skid runner's section.
const SQUARE: [[f32; 2]; 4] = [[1.0, 0.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, 0.0]];

/// Builds the scout into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let k = scale(b, DRAWN);
    let painted = pod(b, budget, m);
    if painted {
        parts::nose_glass(b, budget, m, &OVAL, POD[5], SILLS[5]);
    }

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

    skids(b, budget, m, k);
    tail(b, budget, m, k);
    engine(b, budget, m, k);
    doors(b, budget, m, k, painted);
    m.ground(GroundKind::Plain, |c| c == GLASS.0)
        .sheen(Sheen::Glass, |c| c == GLASS.0);
}

/// The pod, with a corner on each flank at its sill.
fn pod_solid(b: Box3) -> Solid {
    let rings: Vec<_> = POD
        .iter()
        .zip(SILLS)
        .map(|(&[z, bottom, top, half], sill)| {
            let mut section = OVAL.to_vec();
            section.insert(2, [1.0, sill]);
            section.insert(7, [-1.0, sill]);
            ring(b, &section, [0.5, z], [bottom, top], half)
        })
        .collect();
    lofted(&rings, SideShading::Smooth)
}

/// Adds the pod, its nose glass painted on the last two bands above the sill.
fn pod(b: Box3, budget: &mut Budget, m: &mut Model) -> bool {
    let solid = pod_solid(b);
    let colours = glazed(&solid, OVAL.len() + 2, 3..5, 2..7, BODY);
    let mut pod = Model::new();
    pod.add_painted(solid, colours, Look::Gouraud);
    m.try_add(budget, pod)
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
    let plan = [
        [0.385, 0.092],
        [0.500, 0.082],
        [0.615, 0.092],
        [0.610, 0.112],
        [0.500, 0.135],
        [0.390, 0.112],
    ];
    if let Some(plate) = Solid::plate(b, Axis::Y, &plan, [0.49, 0.512]) {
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
        rotor.add(Solid::box_(blades), BLADE, Look::Flat);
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

/// Paints the two door windows a side, then adds the windscreen post.
fn doors(b: Box3, budget: &mut Budget, m: &mut Model, k: f32, painted: bool) {
    for side in [-1.0f32, 1.0].into_iter().filter(|_| painted) {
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
            parts::window(b, budget, m, &POD, side, &outline);
        }
    }
    let mut post = Model::new();
    // Along the roof and down the nose, its axis just clear of the skin.
    let clear = 0.015 * k;
    let [lift, reach] = [clear / b.height(), clear / b.length()];
    let line = [
        [0.630 + lift, 0.750],
        [0.560 + lift, 0.820],
        [0.430 + lift, 0.878 + reach],
        [0.320, 0.878 + reach],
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Both windows on both doors are paint, flat on the pod's flank.
    #[test]
    fn the_door_windows_are_decals_on_the_pods_flanks() {
        for size in [DRAWN, [8.68, 2.28, 24.0], [4.0, 2.28, 11.9]] {
            let site = Site {
                size,
                seed: 0,
                budget: 2000,
            };
            let b = site.box3().expect("a box");
            let mut m = Model::new();
            assert!(pod(b, &mut Budget(u32::MAX), &mut m));
            doors(b, &mut Budget(u32::MAX), &mut m, scale(b, DRAWN), true);
            let mesh = m.finish_with(size, FitMode::Exact);
            let decals = &mesh.triangles[mesh.triangles.len() - mesh.decals..];
            // Corners of each window, by side and door.
            let mut windows = [[0u32; 2]; 2];
            for (corners, _) in decals {
                for p in corners {
                    let z = p[2] / size[2] + 0.5;
                    let [aft, fore] = POD
                        .array_windows::<2>()
                        .find(|[aft, fore]| aft[0] <= z && z <= fore[0])
                        .expect("a window between two stations");
                    let t = (z - aft[0]) / (fore[0] - aft[0]);
                    let half = aft[3] + t * (fore[3] - aft[3]);
                    let off = p[0].abs() - half * size[0];
                    assert!(off.abs() < 0.01, "{off} m off the skin at {p:?}");
                    let door = usize::from(z > f32::midpoint(DOORS[0][1], DOORS[1][0]));
                    windows[usize::from(p[0] > 0.0)][door] += 1;
                }
            }
            assert!(windows.iter().flatten().all(|&n| n > 0), "{windows:?}");
        }
    }
}
