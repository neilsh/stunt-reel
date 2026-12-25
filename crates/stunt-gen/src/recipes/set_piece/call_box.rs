//! A roadside telephone box on a post under a blue sign (#3460).

use crate::prelude::*;
use crate::solid::SideShading;

/// A cut-corner octagon ring at share height `y`.
fn octagon(b: Box3, y: f32, cx: f32, cz: f32, hx: f32, hz: f32) -> Vec<[f32; 3]> {
    const C: f32 = 0.55;
    [
        [-hx, -hz * C],
        [-hx * C, -hz],
        [hx * C, -hz],
        [hx, -hz * C],
        [hx, hz * C],
        [hx * C, hz],
        [-hx * C, hz],
        [-hx, hz * C],
    ]
    .iter()
    .map(|&[dx, dz]| b.point_at([cx + dx, y, cz + dz]))
    .collect()
}

/// A chamfered-rectangle ring in the `xz` plane at share height `y`.
fn rect_ring(b: Box3, y: f32, cx: f32, cz: f32, hx: f32, hz: f32) -> Vec<[f32; 3]> {
    let (dx, dz) = (hx * 0.22, hz * 0.28);
    [
        [cx - hx + dx, cz - hz],
        [cx + hx - dx, cz - hz],
        [cx + hx, cz - hz + dz],
        [cx + hx, cz + hz - dz],
        [cx + hx - dx, cz + hz],
        [cx - hx + dx, cz + hz],
        [cx - hx, cz + hz - dz],
        [cx - hx, cz - hz + dz],
    ]
    .iter()
    .map(|&[x, z]| b.point_at([x, y, z]))
    .collect()
}

/// A box solid between two shares, empty when the part is invalid.
fn block(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// A chamfered-corner plate in the `xy` plane spanning `z` shares.
fn sign_plate(b: Box3, x0: f32, x1: f32, y0: f32, y1: f32, zspan: [f32; 2]) -> Solid {
    let (cut_x, cut_y) = ((x1 - x0) * 0.11, (y1 - y0) * 0.10);
    let outline = [
        [x0 + cut_x, y0],
        [x1 - cut_x, y0],
        [x1, y0 + cut_y],
        [x1, y1 - cut_y],
        [x1 - cut_x, y1],
        [x0 + cut_x, y1],
        [x0, y1 - cut_y],
        [x0, y0 + cut_y],
    ];
    Solid::plate(b, Axis::Z, &outline, zspan).unwrap_or_default()
}

/// Builds into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let w = b.width();
    // The tapered octagonal post, from the ground to behind the sign.
    let post = Solid::loft(
        &[
            octagon(b, 0.0, 0.5, 0.42, 0.19, 0.30),
            octagon(b, 0.45, 0.5, 0.42, 0.165, 0.27),
            octagon(b, 0.82, 0.5, 0.42, 0.145, 0.23),
        ],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, post, swatch::NAVY_GREY, Look::Flat);
    // The base collar round the post's foot, reaching the back of the box.
    let collar = Solid::loft(
        &[
            octagon(b, 0.0, 0.5, 0.40, 0.26, 0.40),
            octagon(b, 0.06, 0.5, 0.40, 0.245, 0.37),
            octagon(b, 0.115, 0.5, 0.41, 0.18, 0.285),
        ],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, collar, swatch::NAVY_GREY.darker(0.3), Look::Flat);
    // The pale-rimmed sign plate, spanning the full width to the top.
    m.try_add_solid(
        budget,
        sign_plate(b, 0.0, 1.0, 0.80, 1.0, [0.08, 0.30]),
        swatch::WHITE,
        Look::Flat,
    );
    // The ochre call-box body, chamfered and slightly tapered, at mid height.
    let body = Solid::loft(
        &[
            rect_ring(b, 0.38, 0.5, 0.60, 0.38, 0.30),
            rect_ring(b, 0.66, 0.5, 0.58, 0.355, 0.28),
        ],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, body, swatch::OCHRE, Look::Flat);
    // The front door panel, reaching the front of the box.
    m.try_add_solid(
        budget,
        block(b, [0.21, 0.42, 0.88], [0.79, 0.62, 0.97]),
        swatch::OCHRE.lighter(0.12),
        Look::Flat,
    );
    // The blue sign face, inset on the pale rim plate.
    m.try_add_solid(
        budget,
        sign_plate(b, 0.07, 0.93, 0.815, 0.985, [0.28, 0.42]),
        swatch::DARK_BLUE,
        Look::Flat,
    );
    // The sloped rain hood over the box, wider than the body.
    let hood_outline = [
        [0.685f32, 0.24],
        [0.638, 0.98],
        [0.612, 0.98],
        [0.659, 0.24],
    ];
    m.try_add_solid(
        budget,
        Solid::plate(b, Axis::X, &hood_outline, [0.07, 0.93]).unwrap_or_default(),
        swatch::OCHRE.darker(0.18),
        Look::Flat,
    );
    // The white handset pictogram: one banana-shaped plate with thick ends.
    let handset = [
        [0.22f32, 0.892],
        [0.22, 0.925],
        [0.28, 0.95],
        [0.40, 0.96],
        [0.60, 0.96],
        [0.72, 0.95],
        [0.78, 0.925],
        [0.78, 0.892],
        [0.705, 0.892],
        [0.70, 0.912],
        [0.615, 0.93],
        [0.50, 0.937],
        [0.385, 0.93],
        [0.30, 0.912],
        [0.30, 0.892],
    ];
    m.try_add_solid(
        budget,
        Solid::plate(b, Axis::Z, &handset, [0.40, 0.49]).unwrap_or_default(),
        swatch::WHITE,
        Look::Flat,
    );
    // The dark back panel of the sign, inset on the pale rim plate.
    m.try_add_solid(
        budget,
        sign_plate(b, 0.06, 0.94, 0.815, 0.985, [0.02, 0.10]),
        swatch::DARK_BLUE.darker(0.35),
        Look::Flat,
    );
    // The dark speaker grille slot on the door, its front at the box front.
    m.try_add_solid(
        budget,
        block(b, [0.32, 0.562, 0.94], [0.68, 0.592, 1.0]),
        swatch::BLACK,
        Look::Flat,
    );
    // The red call button, a round boss reaching the box front.
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([0.5, 0.495, 0.93]),
            b.point_at([0.5, 0.495, 1.0]),
            0.055 * w,
            8,
        ),
        swatch::RED,
        Look::Gouraud,
    );
    // A dark bezel ring behind the button and two door hinges.
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([0.5, 0.495, 0.945]),
            b.point_at([0.5, 0.495, 0.985]),
            0.085 * w,
            8,
        ),
        swatch::BLACK,
        Look::Gouraud,
    );
    for y0 in [0.445f32, 0.565] {
        m.try_add_solid(
            budget,
            block(b, [0.19, y0, 0.93], [0.28, y0 + 0.032, 0.99]),
            swatch::CHROME.darker(0.35),
            Look::Flat,
        );
    }
    // Dark side vents and a brace under the box to the post.
    for x0 in [0.125f32, 0.83] {
        m.try_add_solid(
            budget,
            block(b, [x0, 0.50, 0.48], [x0 + 0.05, 0.535, 0.72]),
            swatch::BLACK,
            Look::Flat,
        );
    }
    m.try_add_solid(
        budget,
        Solid::beam(
            b.point_at([0.5, 0.30, 0.42]),
            b.point_at([0.5, 0.40, 0.72]),
            [1.0, 0.0, 0.0],
            0.045 * w,
        ),
        swatch::NAVY_GREY.darker(0.2),
        Look::Flat,
    );
    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use crate::prelude::*;
    use crate::testing::{corners_in, row_mesh};

    const SIZE: [f32; 3] = [0.18, 0.90, 0.08];

    #[test]
    fn draws_every_piece_at_its_budget() {
        let row = r#"{ kind = "call_box" }"#;
        assert_eq!(
            row_mesh::<SetPiece>(row, SIZE, 0, 480).triangles.len(),
            row_mesh::<SetPiece>(row, SIZE, 0, 100_000).triangles.len()
        );
    }

    #[test]
    fn sign_and_box_faces_reach_the_box_edges() {
        let mesh = row_mesh::<SetPiece>(r#"{ kind = "call_box" }"#, SIZE, 0, 480);
        let blue = corners_in(&mesh, swatch::DARK_BLUE);
        assert!(
            blue.iter().any(|p| p[1] > 0.8 * SIZE[1]),
            "blue sign high: {blue:?}"
        );
        let white = corners_in(&mesh, swatch::WHITE);
        assert!(
            white.iter().any(|p| p[2] > -0.005 && p[1] > 0.8 * SIZE[1]),
            "handset pictogram on the +z sign face: {white:?}"
        );
        let red = corners_in(&mesh, swatch::RED);
        assert!(
            red.iter().any(|p| p[2] >= SIZE[2] / 2.0 - 1e-4),
            "red button at the front: {red:?}"
        );
    }
}
