//! A low steel trunk: chamfered body, bevelled lid, straps, latches and end handles (#3460).

use super::lofted;
use crate::prelude::*;
use crate::solid::{Ends, SideShading, circle, taper_box};

/// The chamfered rectangle ring at share height `y`, spans `x0..x1` by `z0..z1` with corner cuts.
#[expect(
    clippy::too_many_arguments,
    reason = "the share spans and corner cuts of one ring"
)]
fn chamfer_ring(
    b: Box3,
    y: f32,
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
    cx: f32,
    cz: f32,
) -> Vec<[f32; 3]> {
    [
        [x0 + cx, z0],
        [x1 - cx, z0],
        [x1, z0 + cz],
        [x1, z1 - cz],
        [x1 - cx, z1],
        [x0 + cx, z1],
        [x0, z1 - cz],
        [x0, z0 + cz],
    ]
    .iter()
    .map(|&[x, z]| b.point_at([x, y, z]))
    .collect()
}

/// A closed box solid between two shares, empty when they cannot be built.
fn slab(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// A reinforcing strap over the lid: a thick band in the `y`–`z` profile, extruded across `x`.
fn strap(b: Box3, xc: f32) -> Solid {
    // `[y, z]` shares: up the front, over both lid bevels and the top, down the back,
    // then back along the inside, buried in the body and lid.
    let outline: [[f32; 2]; 16] = [
        [0.16, 1.00],
        [0.74, 1.00],
        [0.86, 0.93],
        [1.00, 0.72],
        [1.00, 0.28],
        [0.86, 0.07],
        [0.74, 0.00],
        [0.16, 0.00],
        [0.16, 0.08],
        [0.68, 0.08],
        [0.80, 0.16],
        [0.90, 0.28],
        [0.90, 0.72],
        [0.80, 0.84],
        [0.68, 0.92],
        [0.16, 0.92],
    ];
    Solid::plate(b, Axis::X, &outline, [xc - 0.0375, xc + 0.0375]).unwrap_or_default()
}

/// A brass latch on the front face, stepped proud of the seam over two plates and a crossbar.
fn latch(b: Box3, budget: &mut Budget, m: &mut Model, cx: f32, brass: Colour, dark: Colour) {
    m.try_add_solid(
        budget,
        slab(b, [cx - 0.048, 0.50, 0.945], [cx + 0.048, 0.80, 0.985]),
        brass,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [cx - 0.038, 0.63, 0.98], [cx + 0.038, 0.69, 1.00]),
        dark,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [cx - 0.020, 0.43, 0.96], [cx + 0.020, 0.52, 1.00]),
        dark,
        Look::Flat,
    );
}

/// A bar handle on one end (`+x` when `plus`), its ends sunk in two bosses on the end face.
fn end_handle(
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
    plus: bool,
    plate: Colour,
    steel: Colour,
) {
    let (x0, x1) = if plus { (0.955, 1.00) } else { (0.00, 0.045) };
    for (z0, z1) in [(0.27, 0.37), (0.63, 0.73)] {
        m.try_add_solid(
            budget,
            slab(b, [x0, 0.36, z0], [x1, 0.52, z1]),
            plate,
            Look::Flat,
        );
    }
    let r = 0.05 * b.height();
    let end_x = b.point_at([if plus { 1.0 } else { 0.0 }, 0.0, 0.0])[0];
    let outer_x = if plus {
        end_x - r - 0.002
    } else {
        end_x + r + 0.002
    };
    let mirrored = |x: f32| if plus { x } else { 1.0 - x };
    let at = |x: f32, y: f32, z: f32| b.point_at([mirrored(x), y, z]);
    let path = [
        (at(0.945, 0.44, 0.33), 1.0),
        (
            [outer_x, at(0.98, 0.44, 0.40)[1], at(0.98, 0.44, 0.40)[2]],
            1.0,
        ),
        (
            [outer_x, at(0.98, 0.39, 0.50)[1], at(0.98, 0.39, 0.50)[2]],
            1.0,
        ),
        (
            [outer_x, at(0.98, 0.44, 0.60)[1], at(0.98, 0.44, 0.60)[2]],
            1.0,
        ),
        (at(0.945, 0.44, 0.67), 1.0),
    ];
    if let Ok(solid) = Solid::sweep(
        &circle(r, 6, 0.25),
        &path,
        [1.0, 0.0, 0.0],
        Ends::Open,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, solid, steel, Look::Gouraud);
    }
}

/// Builds into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let body = swatch::GREY.darker(0.18);
    let lid = swatch::GREY.darker(0.07);
    let dark = swatch::NAVY_GREY.darker(0.18);
    let brass = swatch::GOLD.darker(0.28);
    let brass_dark = swatch::GOLD.darker(0.48);
    let steel = swatch::CHROME.darker(0.15);
    let metal_dark = swatch::GREY.darker(0.42);

    // The chamfered lower body, inset so the seam, straps and latches step proud of it.
    let body_solid = lofted(&[
        chamfer_ring(b, 0.09, 0.025, 0.975, 0.05, 0.95, 0.04, 0.13),
        chamfer_ring(b, 0.62, 0.025, 0.975, 0.05, 0.95, 0.04, 0.13),
    ]);
    m.try_add_solid(budget, body_solid, body, Look::Flat);
    // The bevelled lid: a straight flange, then two bevels up to the top plateau.
    let lid_solid = lofted(&[
        chamfer_ring(b, 0.58, 0.025, 0.975, 0.05, 0.95, 0.04, 0.13),
        chamfer_ring(b, 0.74, 0.025, 0.975, 0.05, 0.95, 0.04, 0.13),
        chamfer_ring(b, 0.84, 0.06, 0.94, 0.09, 0.91, 0.035, 0.10),
        chamfer_ring(b, 0.92, 0.14, 0.86, 0.20, 0.80, 0.03, 0.08),
    ]);
    m.try_add_solid(budget, lid_solid, lid, Look::Flat);
    // The raised centre panel on the lid, reaching the top of the box.
    if let Some(panel_box) = b.part([0.37, 0.88, 0.36], [0.63, 1.00, 0.64]) {
        let panel = taper_box([0.28, 0.28, 0.34, 0.34], true).fit_box(panel_box);
        m.try_add_solid(budget, panel, lid.darker(0.12), Look::Flat);
    }
    // The dark lid seam, proud of the body and lid all round.
    let seam = lofted(&[
        chamfer_ring(b, 0.57, 0.012, 0.988, 0.025, 0.975, 0.035, 0.12),
        chamfer_ring(b, 0.69, 0.012, 0.988, 0.025, 0.975, 0.035, 0.12),
    ]);
    m.try_add_solid(budget, seam, dark, Look::Flat);
    // Small feet at the corners, the diagonal pair first so the box fills early.
    for (x0, x1, z0, z1) in [
        (0.90, 1.00, 0.80, 1.00),
        (0.00, 0.10, 0.00, 0.20),
        (0.90, 1.00, 0.00, 0.20),
        (0.00, 0.10, 0.80, 1.00),
    ] {
        m.try_add_solid(
            budget,
            slab(b, [x0, 0.00, z0], [x1, 0.13, z1]),
            metal_dark,
            Look::Flat,
        );
    }
    // Two dark reinforcing straps over the lid, down the front and back faces.
    for xc in [0.21f32, 0.79] {
        m.try_add_solid(budget, strap(b, xc), dark, Look::Flat);
    }
    // Corner guards over the chamfered vertical corners, clear of the feet.
    for (x0, x1, z0, z1) in [
        (0.955, 1.00, 0.91, 1.00),
        (0.00, 0.045, 0.91, 1.00),
        (0.955, 1.00, 0.00, 0.09),
        (0.00, 0.045, 0.00, 0.09),
    ] {
        m.try_add_solid(
            budget,
            slab(b, [x0, 0.20, z0], [x1, 0.50, z1]),
            metal_dark,
            Look::Flat,
        );
    }
    // Two brass latches on the front face, between the straps, and the lock hasp at the centre.
    for cx in [0.36f32, 0.64] {
        latch(b, budget, m, cx, brass, brass_dark);
    }
    m.try_add_solid(
        budget,
        slab(b, [0.43, 0.62, 0.955], [0.57, 0.86, 0.99]),
        brass,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.42, 0.28, 0.96], [0.58, 0.48, 1.00]),
        brass_dark,
        Look::Flat,
    );
    // The lock shackle: a round bar arcing from the lock body up behind the hasp.
    let shackle_r = 0.03 * b.height();
    let front_z = b.point_at([0.0, 0.0, 1.0])[2];
    let shackle_z = front_z - shackle_r - 0.002;
    let shackle_path: Vec<([f32; 3], f32)> = (0..=4u8)
        .map(|k| {
            let angle = std::f32::consts::PI * f32::from(k) / 4.0;
            let p = b.point_at([0.5 - 0.055 * angle.cos(), 0.44 + 0.17 * angle.sin(), 0.5]);
            ([p[0], p[1], shackle_z], 1.0)
        })
        .collect();
    if let Ok(shackle) = Solid::sweep(
        &circle(shackle_r, 6, 0.25),
        &shackle_path,
        [0.0, 0.0, 1.0],
        Ends::Open,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, shackle, steel, Look::Gouraud);
    }
    // A bar handle on each end.
    end_handle(b, budget, m, true, brass_dark, steel);
    end_handle(b, budget, m, false, brass_dark, steel);
    // Two hinge plates on the back face, crossing the seam between the straps.
    for cx in [0.38f32, 0.62] {
        m.try_add_solid(
            budget,
            slab(b, [cx - 0.055, 0.54, 0.00], [cx + 0.055, 0.76, 0.045]),
            brass_dark,
            Look::Flat,
        );
    }
    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use super::*;
    use crate::testing::{corners_in, row_mesh, smooth_corners_in};

    const SIZE: [f32; 3] = [0.70, 0.20, 0.33];
    const ROW: &str = r#"{ kind = "chest" }"#;

    #[test]
    fn the_chest_draws_every_piece_at_its_budget() {
        let at_budget = row_mesh::<SetPiece>(ROW, SIZE, 0, 720);
        let full = row_mesh::<SetPiece>(ROW, SIZE, 0, 100_000);
        assert_eq!(at_budget.triangles.len(), full.triangles.len());
        assert!(full.triangles.len() <= 720, "{}", full.triangles.len());
    }

    #[test]
    fn brass_latches_and_lock_sit_on_the_front() {
        let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, 720);
        let brass = corners_in(&mesh, swatch::GOLD.darker(0.28));
        assert!(
            brass.iter().any(|p| p[2] > 0.45 * SIZE[2]),
            "brass on the +z face: {brass:?}"
        );
        let shackle = smooth_corners_in(&mesh, swatch::CHROME.darker(0.15));
        assert!(
            shackle
                .iter()
                .any(|p| p[2] > 0.4 * SIZE[2] && p[0].abs() < 0.1),
            "a smooth shackle at the centre front"
        );
    }

    #[test]
    fn straps_cross_the_top_and_handles_cap_both_ends() {
        let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, 720);
        let dark = corners_in(&mesh, swatch::NAVY_GREY.darker(0.18));
        assert!(
            dark.iter()
                .any(|p| p[1] > 0.95 * SIZE[1] && p[0].abs() > 0.1),
            "a dark strap reaches the top off-centre"
        );
        let steel = smooth_corners_in(&mesh, swatch::CHROME.darker(0.15));
        for side in [-1.0f32, 1.0] {
            assert!(
                steel.iter().any(|p| side * p[0] > 0.42 * SIZE[0]),
                "a smooth handle bar on end {side}"
            );
        }
    }
}
