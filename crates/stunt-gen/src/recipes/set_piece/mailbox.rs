//! The mailbox on a post (#3460).

use super::Style;
use crate::prelude::*;
use crate::solid::SideShading;

/// The tunnel cross-section's half width, floor share, spring share and arch rise share.
const BODY: (f32, f32, f32, f32) = (0.36, 0.70, 0.86, 0.09);

/// A closed tunnel along `z`: flat floor, straight sides, an eight-segment arch.
fn tunnel(
    b: Box3,
    half: f32,
    floor: f32,
    spring: f32,
    rise: f32,
    zspan: [f32; 2],
    shading: SideShading,
) -> Solid {
    let ring = |z: f32| {
        let mut pts = vec![
            b.point_at([0.5 - half, floor, z]),
            b.point_at([0.5 + half, floor, z]),
        ];
        for k in 0..=8u8 {
            let (sin, cos) = (std::f32::consts::PI * f32::from(k) / 8.0).sin_cos();
            pts.push(b.point_at([0.5 + half * cos, spring + rise * sin, z]));
        }
        pts
    };
    Solid::loft(&[ring(zspan[0]), ring(zspan[1])], Caps::Both, shading).unwrap_or_default()
}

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

/// A box solid between two shares, empty when the part is invalid.
fn block(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// The raised pennant: a tapered plate in the `yz` plane, thin along `x`.
fn pennant(b: Box3) -> Solid {
    let outline = [[0.805f32, 0.85], [0.805, 1.0], [0.60, 0.945], [0.60, 0.865]];
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[z, y]| {
            let p = b.point_at([0.0, y, z]);
            [p[1], p[2]]
        })
        .collect();
    let profile = Profile::poly(&points);
    let x0 = b.point_at([0.892, 0.0, 0.0])[0];
    let x1 = b.point_at([0.918, 0.0, 0.0])[0];
    match profile {
        Ok(profile) => Solid::extrude(&profile, Axis::X, x0..x1, Caps::Both).unwrap_or_default(),
        Err(_) => Solid::default(),
    }
}

/// Builds the mailbox into `m`, in budget order.
pub(super) fn build(b: Box3, style: Style, budget: &mut Budget, m: &mut Model) {
    let colour = match style {
        Style::Blue => swatch::DARK_BLUE,
    };
    let (half, floor, spring, rise) = BODY;
    let w = b.width();
    // The post: cut-corner octagon, tapered, from the ground to under the box.
    let post = Solid::loft(
        &[
            octagon(b, 0.0, 0.5, 0.42, 0.16, 0.080),
            octagon(b, 0.35, 0.5, 0.42, 0.145, 0.072),
            octagon(b, 0.695, 0.5, 0.42, 0.130, 0.065),
        ],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, post, swatch::DARK_WOOD, Look::Flat);
    // The tunnel body, full length in `z`.
    m.try_add_solid(
        budget,
        tunnel(
            b,
            half,
            floor,
            spring,
            rise,
            [0.0, 0.94],
            SideShading::Smooth,
        ),
        colour,
        Look::Gouraud,
    );
    // The cross-arm under the box, reaching both `x` sides.
    m.try_add_solid(
        budget,
        block(b, [0.0, 0.652, 0.32], [1.0, 0.704, 0.52]),
        swatch::DARK_WOOD.darker(0.12),
        Look::Flat,
    );
    // The flag staff, reaching the top; the door knob, reaching `z = 1`.
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([0.905, 0.70, 0.80]),
            b.point_at([0.905, 1.0, 0.80]),
            0.028 * w,
            6,
        ),
        swatch::RED.darker(0.15),
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([0.5, 0.76, 0.90]),
            b.point_at([0.5, 0.76, 1.0]),
            0.045 * w,
            8,
        ),
        swatch::CHROME.darker(0.15),
        Look::Flat,
    );
    // The raised rim round the door, then the proud silver door itself.
    m.try_add_solid(
        budget,
        tunnel(
            b,
            half + 0.02,
            floor - 0.01,
            spring + 0.008,
            rise + 0.008,
            [0.92, 0.965],
            SideShading::Smooth,
        ),
        swatch::CHROME.darker(0.25),
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        tunnel(
            b,
            half - 0.03,
            floor + 0.015,
            spring - 0.003,
            rise - 0.01,
            [0.955, 0.985],
            SideShading::Smooth,
        ),
        swatch::CHROME,
        Look::Gouraud,
    );
    // The pennant plate and its pivot boss on the box's `+x` side.
    m.try_add_solid(budget, pennant(b), swatch::RED, Look::Flat);
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([0.82, 0.80, 0.80]),
            b.point_at([0.93, 0.80, 0.80]),
            0.05 * w,
            8,
        ),
        swatch::DARK_RED,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        crate::solid::ball(BallTier::Ring).fit_box(
            b.part([0.875, 0.972, 0.77], [0.935, 1.0, 0.83])
                .unwrap_or_else(Box3::unit),
        ),
        swatch::RED.darker(0.1),
        Look::Flat,
    );
    // Two bands round the arch and a plate closing the back.
    for z in [0.30f32, 0.64] {
        m.try_add_solid(
            budget,
            tunnel(
                b,
                half + 0.015,
                floor - 0.004,
                spring + 0.006,
                rise + 0.006,
                [z - 0.013, z + 0.013],
                SideShading::Smooth,
            ),
            colour.darker(0.22),
            Look::Flat,
        );
    }
    m.try_add_solid(
        budget,
        tunnel(
            b,
            half + 0.02,
            floor - 0.01,
            spring + 0.01,
            rise + 0.01,
            [0.0, 0.05],
            SideShading::Smooth,
        ),
        colour.darker(0.15),
        Look::Flat,
    );
    // One diagonal brace from the post to the cross-arm's `+x` end.
    m.try_add_solid(
        budget,
        Solid::beam(
            b.point_at([0.5, 0.40, 0.42]),
            b.point_at([0.84, 0.66, 0.42]),
            [0.0, 0.0, 1.0],
            0.09 * w,
        ),
        swatch::DARK_WOOD.darker(0.18),
        Look::Flat,
    );
    // The base collar round the post's foot.
    let collar = Solid::loft(
        &[
            octagon(b, 0.0, 0.5, 0.42, 0.21, 0.105),
            octagon(b, 0.045, 0.5, 0.42, 0.20, 0.10),
            octagon(b, 0.075, 0.5, 0.42, 0.17, 0.085),
        ],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, collar, swatch::DARK_WOOD.darker(0.28), Look::Flat);
    // Stones tucked round the foot.
    for (lo, hi, shade) in [
        ([0.28, 0.0, 0.30], [0.44, 0.05, 0.46], 0.10),
        ([0.56, 0.0, 0.30], [0.72, 0.045, 0.46], 0.20),
        ([0.40, 0.0, 0.50], [0.58, 0.04, 0.64], 0.05),
    ] {
        let stone =
            crate::solid::ball(BallTier::Ring).fit_box(b.part(lo, hi).unwrap_or_else(Box3::unit));
        m.try_add_solid(budget, stone, swatch::GREY.darker(shade), Look::Flat);
    }
    // Runners under the box, door hinges, mail slot and hasp plate.
    for x in [0.20f32, 0.73] {
        m.try_add_solid(
            budget,
            block(b, [x, 0.685, 0.08], [x + 0.07, 0.712, 0.88]),
            swatch::DARK_WOOD.darker(0.12),
            Look::Flat,
        );
    }
    for y in [0.74f32, 0.80] {
        m.try_add_solid(
            budget,
            block(b, [0.175, y, 0.96], [0.24, y + 0.04, 0.995]),
            swatch::CHROME.darker(0.35),
            Look::Flat,
        );
    }
    m.try_add_solid(
        budget,
        block(b, [0.36, 0.82, 0.975], [0.64, 0.845, 0.99]),
        swatch::BLACK,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        block(b, [0.44, 0.725, 0.978], [0.56, 0.775, 0.996]),
        swatch::CHROME.darker(0.2),
        Look::Flat,
    );
    // The blue roof is paint, not water.
    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use crate::prelude::*;
    use crate::testing::{corners_in, row_mesh, smooth_corners_in};

    const SIZE: [f32; 3] = [0.08, 0.40, 0.18];

    #[test]
    fn the_red_flag_reaches_the_top_and_the_door_faces_plus_z() {
        let mesh = row_mesh::<SetPiece>(r#"{ kind = "mailbox" }"#, SIZE, 0, 860);
        let flag = corners_in(&mesh, swatch::RED);
        assert!(
            flag.iter().any(|p| p[1] >= SIZE[1] - 1e-4),
            "red flag geometry reaches the top: {flag:?}"
        );
        let door = corners_in(&mesh, swatch::CHROME);
        assert!(
            door.iter().any(|p| p[2] > 0.48 * SIZE[2]),
            "door near z = 1: {door:?}"
        );
    }

    #[test]
    fn the_arched_roof_is_round_shaded() {
        let mesh = row_mesh::<SetPiece>(r#"{ kind = "mailbox" }"#, SIZE, 0, 860);
        assert!(!smooth_corners_in(&mesh, swatch::DARK_BLUE).is_empty());
    }
}
