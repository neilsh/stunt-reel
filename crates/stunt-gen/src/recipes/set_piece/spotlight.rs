//! A film spotlight on a footed stand (#3460): a red drum head with a chrome-ringed lens and barn
//! doors, yoked on a pole over four splayed legs.

use crate::prelude::*;
use crate::solid::{Ends, Round, SideShading, rod};

/// The drum axis height, in box shares.
const CY: f32 = 0.815;
/// The drum's vertical radius, in height shares (its top touches the box top).
const RY: f32 = 0.185;
/// The lens glass.
const LENS: Colour = swatch::BLUE;

/// A ring of `sides` at share `at` about `axis`, radii in metres.
fn ring(b: Box3, axis: Axis, at: [f32; 3], radii: [f32; 2], sides: usize) -> Vec<[f32; 3]> {
    Round {
        axis,
        centre: b.point_at(at),
        radii,
        sides,
        turn: 0.5,
    }
    .ring(0.0, 1.0)
}

/// A closed loft through `rings`, empty when it cannot be built.
fn closed(rings: &[Vec<[f32; 3]>], shading: SideShading) -> Solid {
    Solid::loft(rings, Caps::Both, shading).unwrap_or_default()
}

/// Rings about the head axis at `(z share, radius share of the drum)` stations.
fn head_rings(b: Box3, stations: &[[f32; 2]], sides: usize) -> Vec<Vec<[f32; 3]>> {
    let radii = [0.44 * b.width(), RY * b.height()];
    stations
        .iter()
        .map(|&[z, f]| {
            ring(
                b,
                Axis::Z,
                [0.5, CY, z],
                [radii[0] * f, radii[1] * f],
                sides,
            )
        })
        .collect()
}

/// A box solid between two shares, empty when the part is invalid.
fn block(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// A yoke cheek plate: a tapered outline in the `yz` plane extruded along `x` between shares.
fn cheek(b: Box3, x0: f32, x1: f32) -> Solid {
    let outline = [
        [0.34f32, 0.58],
        [0.66, 0.58],
        [0.60, 0.72],
        [0.56, 0.87],
        [0.44, 0.87],
        [0.40, 0.72],
    ];
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[z, y]| {
            let p = b.point_at([0.0, y, z]);
            [p[1], p[2]]
        })
        .collect();
    let from = b.point_at([x0, 0.0, 0.0])[0];
    let to = b.point_at([x1, 0.0, 0.0])[0];
    match Profile::poly(&points) {
        Ok(profile) => Solid::extrude(&profile, Axis::X, from..to, Caps::Both).unwrap_or_default(),
        Err(_) => Solid::default(),
    }
}

/// One barn door: a plate lofted from its hinge ring to its outer ring.
fn barn_door(
    b: Box3,
    hinge: [f32; 3],
    outer: [f32; 3],
    width_axis: Axis,
    thick_axis: Axis,
    width_m: f32,
    thick_m: f32,
) -> Solid {
    let [sx, sy, sz] = b.size();
    let along = |axis: Axis, metres: f32| match axis {
        Axis::X => [metres / sx, 0.0, 0.0],
        Axis::Y => [0.0, metres / sy, 0.0],
        Axis::Z => [0.0, 0.0, metres / sz],
    };
    let ring_at = |centre: [f32; 3], half_w: f32| {
        let w = along(width_axis, 2.0 * half_w);
        let t = along(thick_axis, thick_m);
        [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(sw, st)| {
                let shares: [f32; 3] = centre
                    .iter()
                    .zip(w)
                    .zip(t)
                    .map(|((&c, wv), tv)| c + sw * wv / 2.0 + st * tv / 2.0)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap_or_default();
                b.point_at(shares)
            })
            .collect::<Vec<_>>()
    };
    let pad = 0.91;
    closed(
        &[
            ring_at(hinge, width_m / 2.0),
            ring_at(outer, width_m * pad / 2.0),
        ],
        SideShading::Faceted,
    )
}

/// Builds the spotlight into `m`, in budget order: feet and drum first, so the box is filled at the
/// floor budget, then the stand, yoke, lens fittings and barn doors.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let stand = swatch::NAVY_GREY;
    // The four feet at the bottom corners.
    for (lo, hi) in [
        ([0.0, 0.0, 0.0], [0.16, 0.045, 0.14]),
        ([0.84, 0.0, 0.0], [1.0, 0.045, 0.14]),
        ([0.0, 0.0, 0.86], [0.16, 0.045, 1.0]),
        ([0.84, 0.0, 0.86], [1.0, 0.045, 1.0]),
    ] {
        m.try_add_solid(budget, block(b, lo, hi), swatch::BLACK, Look::Flat);
    }
    // The red drum housing, its top touching the box top.
    m.try_add_solid(
        budget,
        closed(
            &head_rings(b, &[[0.18, 0.88], [0.34, 1.0], [0.70, 1.0]], 14),
            SideShading::Smooth,
        ),
        swatch::RED,
        Look::Gouraud,
    );
    // The pole, from inside the leg hub up into the yoke crossbar and drum.
    let pr = 0.055 * b.width();
    m.try_add_solid(
        budget,
        closed(
            &[
                ring(b, Axis::Y, [0.5, 0.20, 0.5], [pr, pr], 8),
                ring(b, Axis::Y, [0.5, 0.68, 0.5], [pr * 0.88, pr * 0.88], 8),
            ],
            SideShading::Smooth,
        ),
        stand,
        Look::Gouraud,
    );
    // The four splayed legs, from the hub down into the feet.
    for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let across = [
            -sz * std::f32::consts::FRAC_1_SQRT_2,
            0.0,
            sx * std::f32::consts::FRAC_1_SQRT_2,
        ];
        m.try_add_solid(
            budget,
            Solid::beam(
                b.point_at([0.5, 0.30, 0.5]),
                b.point_at([0.5 + sx * 0.42, 0.035, 0.5 + sz * 0.43]),
                across,
                0.05 * b.width(),
            ),
            stand.darker(0.12),
            Look::Flat,
        );
    }
    // The hub where the legs meet the pole.
    let hr = 0.085 * b.width();
    m.try_add_solid(
        budget,
        closed(
            &[
                ring(b, Axis::Y, [0.5, 0.18, 0.5], [hr * 1.15, hr * 1.15], 8),
                ring(b, Axis::Y, [0.5, 0.30, 0.5], [hr, hr], 8),
                ring(b, Axis::Y, [0.5, 0.40, 0.5], [hr * 0.85, hr * 0.85], 8),
            ],
            SideShading::Faceted,
        ),
        stand.darker(0.25),
        Look::Flat,
    );
    // The yoke crossbar under the drum, joining the cheeks to the pole top.
    m.try_add_solid(
        budget,
        block(b, [0.02, 0.575, 0.42], [0.98, 0.65, 0.58]),
        stand.darker(0.12),
        Look::Flat,
    );
    // The U-yoke cheeks up both sides of the drum.
    for (x0, x1) in [(0.0f32, 0.055f32), (0.945, 1.0)] {
        m.try_add_solid(budget, cheek(b, x0, x1), stand, Look::Flat);
    }
    // The chrome front ring.
    m.try_add_solid(
        budget,
        closed(
            &head_rings(b, &[[0.68, 0.99], [0.80, 1.0], [0.92, 0.95]], 16),
            SideShading::Smooth,
        ),
        swatch::CHROME,
        Look::Gouraud,
    );
    // The pale domed lens inside the ring, facing +z.
    m.try_add_solid(
        budget,
        closed(
            &head_rings(
                b,
                &[[0.84, 0.78], [0.93, 0.72], [0.98, 0.58], [0.995, 0.52]],
                16,
            ),
            SideShading::Smooth,
        ),
        LENS.lighter(0.5),
        Look::Gouraud,
    );
    // The pole collar and the clamp with its screw knob.
    let cr = 0.078 * b.width();
    m.try_add_solid(
        budget,
        closed(
            &[
                ring(b, Axis::Y, [0.5, 0.395, 0.5], [cr, cr], 10),
                ring(b, Axis::Y, [0.5, 0.45, 0.5], [cr * 0.92, cr * 0.92], 10),
            ],
            SideShading::Smooth,
        ),
        swatch::CHROME.darker(0.3),
        Look::Gouraud,
    );
    m.try_add_solid(
        budget,
        block(b, [0.38, 0.465, 0.40], [0.62, 0.535, 0.60]),
        stand.darker(0.3),
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        rod(
            b.point_at([0.60, 0.50, 0.5]),
            b.point_at([0.88, 0.50, 0.5]),
            0.030 * b.width(),
            6,
        ),
        swatch::CHROME.darker(0.3),
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        closed(
            &[
                ring(
                    b,
                    Axis::X,
                    [0.88, 0.50, 0.5],
                    [0.066 * b.width(), 0.066 * b.width()],
                    10,
                ),
                ring(
                    b,
                    Axis::X,
                    [0.97, 0.50, 0.5],
                    [0.055 * b.width(), 0.055 * b.width()],
                    10,
                ),
            ],
            SideShading::Smooth,
        ),
        swatch::BLACK,
        Look::Gouraud,
    );
    // The domed back cap with its cooling rings and rear handle.
    m.try_add_solid(
        budget,
        closed(
            &head_rings(
                b,
                &[
                    [0.015, 0.42],
                    [0.05, 0.72],
                    [0.11, 0.86],
                    [0.18, 0.93],
                    [0.25, 0.97],
                ],
                16,
            ),
            SideShading::Smooth,
        ),
        swatch::RED.darker(0.18),
        Look::Gouraud,
    );
    for (z0, z1, f0, f1) in [
        (0.045f32, 0.085f32, 0.83f32, 0.89f32),
        (0.115, 0.155, 0.96, 0.99),
        (0.185, 0.225, 1.0, 1.0),
    ] {
        m.try_add_solid(
            budget,
            closed(
                &head_rings(b, &[[z0, f0], [z1, f1]], 16),
                SideShading::Smooth,
            ),
            swatch::RED.darker(0.32),
            Look::Gouraud,
        );
    }
    let mut handle = Model::new();
    for x in [0.38f32, 0.62] {
        handle.add(
            rod(
                b.point_at([x, CY, 0.026]),
                b.point_at([x, CY, 0.10]),
                0.028 * b.width(),
                6,
            ),
            swatch::CHROME.darker(0.3),
            Look::Flat,
        );
    }
    handle.add(
        rod(
            b.point_at([0.38, CY, 0.026]),
            b.point_at([0.62, CY, 0.026]),
            0.028 * b.width(),
            6,
        ),
        swatch::CHROME.darker(0.3),
        Look::Flat,
    );
    m.try_add(budget, handle);
    // The pivot knobs on the yoke cheeks.
    for (x0, x1) in [(0.0f32, 0.055f32), (0.945, 1.0)] {
        let kr = 0.10 * b.width();
        m.try_add_solid(
            budget,
            closed(
                &[
                    ring(b, Axis::X, [x0, CY, 0.5], [kr, kr], 10),
                    ring(b, Axis::X, [x1, CY, 0.5], [kr * 0.82, kr * 0.82], 10),
                ],
                SideShading::Smooth,
            ),
            swatch::CHROME.darker(0.25),
            Look::Gouraud,
        );
    }
    // The four barn doors, hinged at the chrome ring and angled forward and out.
    let thick = 0.033 * b.width();
    for (hinge, outer, wa, ta) in [
        ([0.5, 0.945, 0.885], [0.5, 0.99, 1.0], Axis::X, Axis::Y),
        ([0.5, 0.685, 0.885], [0.5, 0.64, 1.0], Axis::X, Axis::Y),
        ([0.145, CY, 0.885], [0.02, CY, 1.0], Axis::Y, Axis::X),
        ([0.855, CY, 0.885], [0.98, CY, 1.0], Axis::Y, Axis::X),
    ] {
        m.try_add_solid(
            budget,
            barn_door(b, hinge, outer, wa, ta, 0.24, thick),
            swatch::BLACK,
            Look::Flat,
        );
        // The hinge barrel the door hangs from.
        let (lo, hi) = if wa == Axis::X {
            let half = 0.12 / b.width();
            (
                [hinge[0] - half, hinge[1], hinge[2]],
                [hinge[0] + half, hinge[1], hinge[2]],
            )
        } else {
            let half = 0.12 / b.height();
            (
                [hinge[0], hinge[1] - half, hinge[2]],
                [hinge[0], hinge[1] + half, hinge[2]],
            )
        };
        m.try_add_solid(
            budget,
            rod(b.point_at(lo), b.point_at(hi), 0.022 * b.width(), 6),
            swatch::CHROME.darker(0.3),
            Look::Flat,
        );
    }
    // The ring bolts round the lens.
    for (cos, sin) in [
        (1.0f32, 0.0f32),
        (0.5, 0.866),
        (-0.5, 0.866),
        (-1.0, 0.0),
        (-0.5, -0.866),
        (0.5, -0.866),
    ] {
        let at = [0.5 + 0.387 * cos, CY + 0.163 * sin];
        m.try_add_solid(
            budget,
            rod(
                b.point_at([at[0], at[1], 0.91]),
                b.point_at([at[0], at[1], 0.95]),
                0.025 * b.width(),
                6,
            ),
            swatch::CHROME.darker(0.35),
            Look::Flat,
        );
    }
    // The power cable draped from the back cap down behind the pole.
    let path: Vec<([f32; 3], f32)> = [
        [0.5, 0.70, 0.12],
        [0.5, 0.55, 0.05],
        [0.53, 0.35, 0.10],
        [0.56, 0.12, 0.18],
        [0.62, 0.02, 0.30],
    ]
    .iter()
    .map(|&s| (b.point_at(s), 1.0))
    .collect();
    if let Ok(cable) = Solid::sweep(
        &crate::solid::circle(0.031 * b.width(), 6, 0.0),
        &path,
        [0.0, 0.0, 1.0],
        Ends::Open,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, cable, swatch::BLACK, Look::Flat);
    }
    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use super::LENS;
    use crate::prelude::*;
    use crate::testing::{corners_in, row_mesh, smooth_corners_in};

    const SIZE: [f32; 3] = [0.36, 0.97, 0.40];
    const ROW: &str = r#"{ kind = "spotlight" }"#;
    const BUDGET: u32 = 2000;

    #[test]
    fn it_draws_the_same_at_its_own_budget_as_at_full() {
        let full = row_mesh::<SetPiece>(ROW, SIZE, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(ROW, SIZE, 0, BUDGET).triangles.len(),
            full
        );
        assert!(full <= usize::try_from(BUDGET).unwrap_or(usize::MAX));
    }

    #[test]
    fn it_fills_its_box_at_the_floor_budget_and_stays_inside_at_its_own() {
        for budget in [SetPiece::FLOOR, BUDGET] {
            let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, budget);
            let lo = [-SIZE[0] / 2.0, 0.0, -SIZE[2] / 2.0];
            let hi = [SIZE[0] / 2.0, SIZE[1], SIZE[2] / 2.0];
            for tri in &mesh.triangles {
                for c in &tri.0 {
                    assert!(
                        c.iter()
                            .zip(lo)
                            .zip(hi)
                            .all(|((&v, l), h)| (l - 1e-6..=h + 1e-6).contains(&v)),
                        "budget {budget}: {c:?} outside"
                    );
                }
            }
            let reaches = |axis: usize, top: bool| {
                mesh.triangles.iter().flat_map(|p| p.0).any(|c| {
                    if top {
                        c[axis] >= hi[axis] - 1e-4
                    } else {
                        c[axis] <= lo[axis] + 1e-4
                    }
                })
            };
            assert!(
                (0..3).all(|a| reaches(a, true) && reaches(a, false)),
                "budget {budget}: reaches all sides"
            );
        }
    }

    #[test]
    fn the_red_drum_is_round_shaded_and_the_lens_faces_plus_z() {
        let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, BUDGET);
        assert!(
            !smooth_corners_in(&mesh, swatch::RED).is_empty(),
            "drum smooth"
        );
        let lens = corners_in(&mesh, LENS.lighter(0.5));
        assert!(!lens.is_empty(), "lens present");
        assert!(
            lens.iter().all(|p| p[2] > 0.3 * SIZE[2]),
            "lens toward +z: {lens:?}"
        );
    }
}
