//! The boombox: a dark-red chamfered body with a chrome face, two round speakers, a cassette
//! window and tuner strip between them, piano keys and knobs on top, an arched carry handle,
//! silver grille bars on both ends, and a grey back panel with vent slots, a battery hatch, a
//! round bass port and a folded antenna along its top edge.

use super::lofted;
use crate::prelude::*;
use crate::solid::{Ends, Round, SideShading, circle, rod};

/// The speaker cones and cassette window.
const CONE: Colour = swatch::BLACK;
/// The chrome rings and trim.
const CHROME: Colour = swatch::CHROME;
/// The body paint.
const BODY: Colour = swatch::DARK_RED;

/// A ring of box shares across `x` and up `y`, at depth `z`.
fn ring(b: Box3, z: f32, outline: &[[f32; 2]]) -> Vec<[f32; 3]> {
    outline
        .iter()
        .map(|&[x, y]| b.point_at([x, y, z]))
        .collect()
}

/// A box between two share corners, empty when they cannot be built.
fn slab(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// The solid of `profile` (`[share along axis, share of radius]`) spun about `axis` through the
/// share `centre`, `radius` metres round.
fn spun(
    b: Box3,
    axis: Axis,
    centre: [f32; 3],
    radius: f32,
    sides: usize,
    profile: &[(f32, f32)],
    shading: SideShading,
) -> Solid {
    let c = b.point_at(centre);
    let stations: Vec<[f32; 2]> = profile
        .iter()
        .map(|&(share, scale)| {
            let mut at = centre;
            let along = match axis {
                Axis::X => {
                    at[0] = share;
                    b.point_at(at)[0] - c[0]
                }
                Axis::Y => {
                    at[1] = share;
                    b.point_at(at)[1] - c[1]
                }
                Axis::Z => {
                    at[2] = share;
                    b.point_at(at)[2] - c[2]
                }
            };
            [along, scale]
        })
        .collect();
    Solid::revolve(
        Round {
            axis,
            centre: c,
            radii: [radius, radius],
            sides,
            turn: 0.0,
        },
        &stations,
        Caps::Both,
        shading,
    )
    .unwrap_or_default()
}

/// Builds the boombox into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    // The chamfered body, across the lower four fifths of the box, its ends inset so the
    // silver grille bars can stand proud of them inside the box.
    let outline = [
        [0.125, 0.00],
        [0.875, 0.00],
        [0.975, 0.14],
        [0.975, 0.66],
        [0.875, 0.80],
        [0.125, 0.80],
        [0.025, 0.66],
        [0.025, 0.14],
    ];
    let body = lofted(&[ring(b, 0.03, &outline), ring(b, 0.92, &outline)]);
    m.try_add_solid(budget, body, BODY, Look::Flat);
    // The chrome face plate, proud of the body's front.
    let face = [
        [0.07, 0.05],
        [0.93, 0.05],
        [0.98, 0.14],
        [0.98, 0.66],
        [0.94, 0.77],
        [0.06, 0.77],
        [0.02, 0.66],
        [0.02, 0.14],
    ];
    if let Some(plate) = Solid::plate(b, Axis::Z, &face, [0.90, 0.96]) {
        m.try_add_solid(budget, plate, swatch::GREY.darker(0.08), Look::Flat);
    }
    handle(b, budget, m);
    // A chrome trim strip along the foot of the face and the back panel: these carry the
    // box's front and back faces, so the box is filled well inside the floor budget.
    m.try_add_solid(
        budget,
        slab(b, [0.02, 0.03, 0.94], [0.98, 0.09, 1.00]),
        CHROME,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.05, 0.05, 0.008], [0.95, 0.75, 0.05]),
        swatch::GREY,
        Look::Flat,
    );
    end_grilles(b, budget, m);
    speakers(b, budget, m);
    cassette(b, budget, m);
    tuner(b, budget, m);
    top_controls(b, budget, m);
    back(b, budget, m);
}

/// Adds the arched carry handle, its feet sunk into the body's top and its crown on the box top.
fn handle(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = b.height();
    let r = (0.05 * h).min(0.04 * b.length());
    let top = b.point_at([0.5, 1.0, 0.5])[1] - r;
    let at = |x: f32, y: f32| (b.point_at([x, y, 0.5]), 1.0);
    let path: Vec<([f32; 3], f32)> = [
        at(0.25, 0.74),
        at(0.28, 0.915),
        (b.point_at([0.5, 0.0, 0.5]), 1.0),
        at(0.72, 0.915),
        at(0.75, 0.74),
    ]
    .iter()
    .enumerate()
    .map(|(k, &(p, s))| {
        if k == 2 {
            ([p[0], top, p[2]], s)
        } else {
            (p, s)
        }
    })
    .collect();
    let section = circle(r, 6, 0.25);
    if let Ok(solid) = Solid::sweep(
        &section,
        &path,
        [0.0, 0.0, 1.0],
        Ends::Open,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, solid, CONE, Look::Gouraud);
    }
}

/// Adds two silver grille bars proud of each end of the body, reaching the box's `x` faces.
fn end_grilles(b: Box3, budget: &mut Budget, m: &mut Model) {
    for (lo, hi) in [
        ([0.000, 0.26, 0.14], [0.040, 0.35, 0.86]),
        ([0.960, 0.26, 0.14], [1.000, 0.35, 0.86]),
        ([0.000, 0.45, 0.14], [0.040, 0.54, 0.86]),
        ([0.960, 0.45, 0.14], [1.000, 0.54, 0.86]),
    ] {
        m.try_add_solid(budget, slab(b, lo, hi), CHROME, Look::Flat);
    }
}

/// Adds the two speakers: a chrome disc proud of the face, a black cone recessed inside its
/// rim, and a grey dome cap at each cone's centre.
fn speakers(b: Box3, budget: &mut Budget, m: &mut Model) {
    let r = (0.32 * b.height()).min(0.155 * b.width());
    for cx in [0.205f32, 0.795] {
        let disc = spun(
            b,
            Axis::Z,
            [cx, 0.40, 0.90],
            r,
            8,
            &[(0.90, 1.0), (0.975, 1.0)],
            SideShading::Smooth,
        );
        m.try_add_solid(budget, disc, CHROME.lighter(0.25), Look::Gouraud);
        let cone = spun(
            b,
            Axis::Z,
            [cx, 0.40, 0.94],
            r,
            8,
            &[(0.94, 0.82), (1.00, 0.80), (0.978, 0.30)],
            SideShading::Smooth,
        );
        m.try_add_solid(budget, cone, CONE, Look::Gouraud);
        let dome = spun(
            b,
            Axis::Z,
            [cx, 0.40, 0.97],
            r,
            8,
            &[(0.97, 0.33), (0.99, 0.24)],
            SideShading::Smooth,
        );
        m.try_add_solid(budget, dome, swatch::GREY.lighter(0.2), Look::Gouraud);
    }
}

/// Adds the dark cassette window between the speakers, with two pale reels.
fn cassette(b: Box3, budget: &mut Budget, m: &mut Model) {
    m.try_add_solid(
        budget,
        slab(b, [0.38, 0.21, 0.93], [0.62, 0.55, 0.97]),
        CONE,
        Look::Flat,
    );
    let r = (0.08 * b.height()).min(0.045 * b.width());
    for cx in [0.44f32, 0.56] {
        let reel = rod(
            b.point_at([cx, 0.38, 0.955]),
            b.point_at([cx, 0.38, 0.985]),
            r,
            6,
        );
        m.try_add_solid(budget, reel, swatch::GREY.lighter(0.25), Look::Flat);
    }
}

/// Adds the tuner strip above the cassette window and its coloured needle.
fn tuner(b: Box3, budget: &mut Budget, m: &mut Model) {
    m.try_add_solid(
        budget,
        slab(b, [0.375, 0.60, 0.935], [0.625, 0.705, 0.965]),
        CONE,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.505, 0.615, 0.96], [0.525, 0.69, 0.978]),
        swatch::SIGNAL_ORANGE,
        Look::Flat,
    );
}

/// Adds four piano keys along the body's top front and a round knob at each end of the top.
fn top_controls(b: Box3, budget: &mut Budget, m: &mut Model) {
    for k in 0..4u8 {
        let x0 = 0.30 + 0.103 * f32::from(k);
        m.try_add_solid(
            budget,
            slab(b, [x0, 0.78, 0.66], [x0 + 0.09, 0.855, 0.90]),
            if k % 2 == 0 {
                swatch::WHITE.darker(0.08)
            } else {
                swatch::GREY.darker(0.15)
            },
            Look::Flat,
        );
    }
    let r = (0.10 * b.height()).min(0.06 * b.width());
    for cx in [0.14f32, 0.86] {
        let knob = rod(
            b.point_at([cx, 0.78, 0.45]),
            b.point_at([cx, 0.875, 0.45]),
            r,
            6,
        );
        m.try_add_solid(budget, knob, CONE, Look::Flat);
    }
}

/// Adds the black battery hatch, vent slots and round bass port on the grey back panel, then
/// the telescopic antenna folded along its top edge.
fn back(b: Box3, budget: &mut Budget, m: &mut Model) {
    m.try_add_solid(
        budget,
        slab(b, [0.36, 0.16, 0.000], [0.64, 0.46, 0.018]),
        CONE,
        Look::Flat,
    );
    for (y0, y1) in [(0.59f32, 0.63f32), (0.68, 0.72)] {
        m.try_add_solid(
            budget,
            slab(b, [0.13, y0, 0.000], [0.87, y1, 0.014]),
            CONE,
            Look::Flat,
        );
    }
    let port_r = (0.13 * b.height()).min(0.07 * b.width());
    let port = rod(
        b.point_at([0.80, 0.32, 0.002]),
        b.point_at([0.80, 0.32, 0.022]),
        port_r,
        6,
    );
    m.try_add_solid(budget, port, CONE, Look::Flat);
    m.try_add_solid(
        budget,
        slab(b, [0.06, 0.71, 0.005], [0.14, 0.79, 0.05]),
        CHROME.darker(0.15),
        Look::Flat,
    );
    let h = b.height().min(b.length());
    let mut antenna = Model::new();
    for (x0, x1, r) in [(0.10f32, 0.56f32, 0.027 * h), (0.54, 0.92, 0.020 * h)] {
        antenna.add(
            rod(
                b.point_at([x0, 0.765, 0.035]),
                b.point_at([x1, 0.765, 0.035]),
                r,
                6,
            ),
            CHROME.lighter(0.2),
            Look::Flat,
        );
    }
    m.try_add(budget, antenna);
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use super::{CHROME, CONE};
    use crate::swatch;
    use crate::testing::{corners_in, row_mesh, smooth_corners_in};

    const SIZE: [f32; 3] = [0.30, 0.14, 0.12];

    #[test]
    fn a_smooth_black_cone_sits_on_each_side_of_the_front() {
        let mesh = row_mesh::<SetPiece>(r#"{ kind = "boombox" }"#, SIZE, 0, 660);
        // Past the cassette window and tuner strip, which are black too.
        let outer = 0.05;
        let smooth = smooth_corners_in(&mesh, CONE);
        for side in [-1.0f32, 1.0] {
            assert!(
                corners_in(&mesh, CONE)
                    .iter()
                    .any(|p| side * p[0] > outer && p[2] > 0.3 * SIZE[2]),
                "a speaker on side {side}"
            );
            assert!(
                smooth
                    .iter()
                    .any(|p| side * p[0] > outer && p[2] > 0.3 * SIZE[2]),
                "its cone is round-shaded on side {side}"
            );
        }
    }

    #[test]
    fn the_back_panel_and_both_ends_carry_detail() {
        let mesh = row_mesh::<SetPiece>(r#"{ kind = "boombox" }"#, SIZE, 0, 660);
        let panel = corners_in(&mesh, swatch::GREY);
        assert!(
            panel.iter().any(|p| p[2] < -0.35 * SIZE[2]),
            "a grey panel near the back face"
        );
        let dark = corners_in(&mesh, CONE);
        assert!(
            dark.iter()
                .any(|p| p[2] < -0.35 * SIZE[2] && p[1] > 0.55 * SIZE[1]),
            "dark ventwork on the back panel"
        );
        let chrome = corners_in(&mesh, CHROME);
        for side in [-1.0f32, 1.0] {
            assert!(
                chrome
                    .iter()
                    .any(|p| side * p[0] > 0.45 * SIZE[0] && p[2].abs() < 0.45 * SIZE[2]),
                "a chrome grille bar on end {side}"
            );
        }
    }
}
