//! The mailbox on a post (#3460).

use super::Style;
use crate::prelude::*;
use crate::solid::SideShading;

/// The tunnel cross-section's half width, floor share, spring share and arch rise share.
const BODY: (f32, f32, f32, f32) = (0.36, 0.75, 0.85, 0.09);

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
    let outline = [[0.805f32, 0.80], [0.805, 1.0], [0.52, 0.96], [0.52, 0.82]];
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

/// A closed tunnel along `z` with `segs` arch segments, shares as `(half, floor, spring, rise)`.
fn tunnel_n(
    b: Box3,
    prof: (f32, f32, f32, f32),
    zspan: [f32; 2],
    segs: u8,
    shading: SideShading,
) -> Solid {
    let (half, floor, spring, rise) = prof;
    let ring = |z: f32| {
        let mut pts = vec![
            b.point_at([0.5 - half, floor, z]),
            b.point_at([0.5 + half, floor, z]),
        ];
        for k in 0..=segs {
            let (sin, cos) = (std::f32::consts::PI * f32::from(k) / f32::from(segs)).sin_cos();
            pts.push(b.point_at([0.5 + half * cos, spring + rise * sin, z]));
        }
        pts
    };
    Solid::loft(&[ring(zspan[0]), ring(zspan[1])], Caps::Both, shading).unwrap_or_default()
}

/// The tall form's raised pennant: a tapered plate in the `yz` plane on one `x` side.
fn tall_pennant(b: Box3, cx: f32) -> Solid {
    let outline = [[0.80f32, 0.88], [0.80, 1.0], [0.64, 0.98], [0.62, 0.89]];
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[z, y]| {
            let p = b.point_at([0.0, y, z]);
            [p[1], p[2]]
        })
        .collect();
    let x0 = b.point_at([cx - 0.02, 0.0, 0.0])[0];
    let x1 = b.point_at([cx + 0.02, 0.0, 0.0])[0];
    match Profile::poly(&points) {
        Ok(profile) => Solid::extrude(&profile, Axis::X, x0..x1, Caps::Both).unwrap_or_default(),
        Err(_) => Solid::default(),
    }
}

/// Builds the tall dark/light mailbox into `m`, in budget order.
fn build_tall(b: Box3, style: Style, budget: &mut Budget, m: &mut Model) {
    let dark = style == Style::Dark;
    let (body, rim, door) = if dark {
        (
            swatch::NAVY_GREY,
            swatch::CHROME.darker(0.25),
            swatch::CHROME,
        )
    } else {
        (
            swatch::CHROME,
            swatch::CHROME.darker(0.35),
            swatch::NAVY_GREY,
        )
    };
    let lean = budget.0 < 500;
    let segs: u8 = if lean { 5 } else { 8 };
    let staff_x = if dark { 0.93 } else { 0.07 };
    let w = b.width();
    let (half, floor, spring, rise) = (0.42f32, 0.775f32, 0.905f32, 0.095f32);
    // The slender tapered post, from the ground to under the box.
    let post = Solid::loft(
        &[
            octagon(b, 0.0, 0.5, 0.42, 0.20, 0.055),
            octagon(b, 0.42, 0.5, 0.42, 0.18, 0.050),
            octagon(b, 0.78, 0.5, 0.42, 0.16, 0.045),
        ],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, post, swatch::DARK_WOOD, Look::Flat);
    // The arched box on top, full length in `z`.
    m.try_add_solid(
        budget,
        tunnel_n(
            b,
            (half, floor, spring, rise),
            [0.0, 0.94],
            segs,
            SideShading::Smooth,
        ),
        body,
        Look::Gouraud,
    );
    // The cross-arm under the box, reaching both `x` sides.
    m.try_add_solid(
        budget,
        block(b, [0.0, 0.735, 0.30], [1.0, 0.78, 0.54]),
        swatch::DARK_WOOD.darker(0.12),
        Look::Flat,
    );
    // The flag staff, reaching the top; the door knob, reaching `z = 1`.
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([staff_x, 0.80, 0.80]),
            b.point_at([staff_x, 1.0, 0.80]),
            0.06 * w,
            6,
        ),
        swatch::RED.darker(0.15),
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([0.5, 0.84, 0.95]),
            b.point_at([0.5, 0.84, 1.0]),
            0.08 * w,
            8,
        ),
        rim,
        Look::Flat,
    );
    // The raised rim round the door, then the proud door itself.
    m.try_add_solid(
        budget,
        tunnel_n(
            b,
            (half + 0.02, floor - 0.01, spring + 0.002, rise - 0.004),
            [0.92, 0.965],
            segs,
            SideShading::Smooth,
        ),
        rim,
        Look::Flat,
    );
    let door_colour = door;
    m.try_add_solid(
        budget,
        tunnel_n(
            b,
            (half - 0.03, floor + 0.015, spring - 0.003, rise - 0.01),
            [0.955, 0.985],
            segs,
            SideShading::Smooth,
        ),
        door_colour,
        Look::Gouraud,
    );
    // The pennant plate, its pivot boss and the ball capping the staff.
    m.try_add_solid(budget, tall_pennant(b, staff_x), swatch::RED, Look::Flat);
    let boss_x = if dark { 0.88 } else { 0.12 };
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([boss_x, 0.90, 0.80]),
            b.point_at([staff_x + if dark { 0.04 } else { -0.04 }, 0.90, 0.80]),
            0.07 * w,
            8,
        ),
        swatch::DARK_RED,
        Look::Flat,
    );
    let ball_box = if dark {
        b.part([0.90, 0.972, 0.77], [0.96, 1.0, 0.83])
    } else {
        b.part([0.04, 0.972, 0.77], [0.10, 1.0, 0.83])
    };
    m.try_add_solid(
        budget,
        crate::solid::ball(BallTier::Ring).fit_box(ball_box.unwrap_or_else(Box3::unit)),
        swatch::RED.darker(0.1),
        Look::Flat,
    );
    // The post collar round the foot, then the rear rim plate.
    let collar = Solid::loft(
        &[
            octagon(b, 0.0, 0.5, 0.42, 0.24, 0.065),
            octagon(b, 0.055, 0.5, 0.42, 0.23, 0.062),
            octagon(b, 0.09, 0.5, 0.42, 0.19, 0.052),
        ],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, collar, swatch::DARK_WOOD.darker(0.28), Look::Flat);
    m.try_add_solid(
        budget,
        tunnel_n(
            b,
            (half + 0.02, floor - 0.01, spring + 0.002, rise - 0.004),
            [0.0, 0.05],
            segs,
            SideShading::Smooth,
        ),
        body.darker(0.15),
        Look::Flat,
    );
    // Mail slot and hasp plate on the door.
    m.try_add_solid(
        budget,
        block(b, [0.36, 0.895, 0.98], [0.64, 0.915, 0.992]),
        swatch::BLACK,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        block(b, [0.44, 0.85, 0.982], [0.56, 0.885, 0.995]),
        rim,
        Look::Flat,
    );
    if !lean {
        // Stones round the foot, runners under the box, a diagonal brace to
        // the flag-side cross-arm end, and the door hinges.
        for (lo, hi, shade) in [
            ([0.28, 0.0, 0.34], [0.46, 0.045, 0.50], 0.10),
            ([0.54, 0.0, 0.34], [0.72, 0.04, 0.50], 0.20),
            ([0.38, 0.0, 0.48], [0.60, 0.035, 0.62], 0.05),
        ] {
            let stone = crate::solid::ball(BallTier::Ring)
                .fit_box(b.part(lo, hi).unwrap_or_else(Box3::unit));
            m.try_add_solid(budget, stone, swatch::GREY.darker(shade), Look::Flat);
        }
        for x in [0.18f32, 0.75] {
            m.try_add_solid(
                budget,
                block(b, [x, 0.755, 0.06], [x + 0.07, 0.78, 0.90]),
                swatch::DARK_WOOD.darker(0.12),
                Look::Flat,
            );
        }
        m.try_add_solid(
            budget,
            Solid::beam(
                b.point_at([0.5, 0.40, 0.42]),
                b.point_at([if dark { 0.86 } else { 0.14 }, 0.74, 0.42]),
                [0.0, 0.0, 1.0],
                0.08 * w,
            ),
            swatch::DARK_WOOD.darker(0.18),
            Look::Flat,
        );
        for y in [0.82f32, 0.88] {
            m.try_add_solid(
                budget,
                block(b, [0.13, y, 0.975], [0.19, y + 0.04, 0.992]),
                rim,
                Look::Flat,
            );
        }
    }
    m.ground(GroundKind::Plain, |_| true);
}

/// Builds the mailbox into `m`, in budget order.
pub(super) fn build(b: Box3, style: Style, budget: &mut Budget, m: &mut Model) {
    if style != Style::Blue {
        build_tall(b, style, budget, m);
        return;
    }
    let colour = match style {
        Style::Blue => swatch::DARK_BLUE,
        Style::Dark => swatch::NAVY_GREY,
        Style::Light => swatch::CHROME,
    };
    let (half, floor, spring, rise) = BODY;
    let w = b.width();
    // The post: cut-corner octagon, tapered, from the ground to under the box.
    let post = Solid::loft(
        &[
            octagon(b, 0.0, 0.5, 0.42, 0.16, 0.080),
            octagon(b, 0.35, 0.5, 0.42, 0.145, 0.072),
            octagon(b, 0.745, 0.5, 0.42, 0.130, 0.065),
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
        block(b, [0.0, 0.702, 0.32], [1.0, 0.754, 0.52]),
        swatch::DARK_WOOD.darker(0.12),
        Look::Flat,
    );
    // The flag staff, reaching the top; the door knob, reaching `z = 1`.
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([0.905, 0.75, 0.80]),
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
            b.point_at([0.5, 0.80, 0.90]),
            b.point_at([0.5, 0.80, 1.0]),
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
    // No bands along the tunnel; only the rear rim plate closing the back.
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
            b.point_at([0.84, 0.71, 0.42]),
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
            block(b, [x, 0.735, 0.08], [x + 0.07, 0.762, 0.88]),
            swatch::DARK_WOOD.darker(0.12),
            Look::Flat,
        );
    }
    for y in [0.78f32, 0.84] {
        m.try_add_solid(
            budget,
            block(b, [0.175, y, 0.96], [0.24, y + 0.04, 0.995]),
            swatch::CHROME.darker(0.35),
            Look::Flat,
        );
    }
    m.try_add_solid(
        budget,
        block(b, [0.36, 0.815, 0.975], [0.64, 0.84, 0.99]),
        swatch::BLACK,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        block(b, [0.44, 0.775, 0.978], [0.56, 0.825, 0.996]),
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

    const TALL: [f32; 3] = [0.07, 0.92, 0.28];

    #[test]
    fn the_tall_rows_draw_every_piece_at_their_budget() {
        for row in [
            r#"{ kind = "mailbox", style = "dark" }"#,
            r#"{ kind = "mailbox", style = "light" }"#,
        ] {
            let lean = row_mesh::<SetPiece>(row, TALL, 0, 340).triangles.len();
            assert_eq!(
                row_mesh::<SetPiece>(row, TALL, 0, 499).triangles.len(),
                lean,
                "{row} lean"
            );
            let full = row_mesh::<SetPiece>(row, TALL, 0, 500).triangles.len();
            assert_eq!(
                row_mesh::<SetPiece>(row, TALL, 0, 100_000).triangles.len(),
                full,
                "{row} full"
            );
            assert!(
                lean <= 340 && full > lean && full <= 500,
                "{row}: lean {lean}, full {full}"
            );
        }
    }

    #[test]
    fn the_tall_flags_mirror_and_the_doors_read() {
        let dark = row_mesh::<SetPiece>(r#"{ kind = "mailbox", style = "dark" }"#, TALL, 0, 340);
        let red = corners_in(&dark, swatch::RED);
        assert!(
            red.iter().any(|p| p[1] >= TALL[1] - 1e-4),
            "dark flag reaches top: {red:?}"
        );
        assert!(red.iter().all(|p| p[0] > 0.0), "dark flag on +x: {red:?}");
        let door = corners_in(&dark, swatch::CHROME);
        assert!(
            door.iter().any(|p| p[2] > 0.45 * TALL[2]),
            "dark metal door at +z: {door:?}"
        );
        let light = row_mesh::<SetPiece>(r#"{ kind = "mailbox", style = "light" }"#, TALL, 0, 340);
        let red = corners_in(&light, swatch::RED);
        assert!(
            red.iter().any(|p| p[1] >= TALL[1] - 1e-4),
            "light flag reaches top: {red:?}"
        );
        assert!(red.iter().all(|p| p[0] < 0.0), "light flag on -x: {red:?}");
        let door = corners_in(&light, swatch::NAVY_GREY);
        assert!(
            door.iter().any(|p| p[2] > 0.45 * TALL[2]),
            "light darker door at +z: {door:?}"
        );
    }

    #[test]
    fn the_tall_box_fills_at_the_floor_budget() {
        for row in [
            r#"{ kind = "mailbox", style = "dark" }"#,
            r#"{ kind = "mailbox", style = "light" }"#,
        ] {
            let mesh = row_mesh::<SetPiece>(row, TALL, 0, 160);
            let (lo, hi) = (
                [-TALL[0] / 2.0, 0.0, -TALL[2] / 2.0],
                [TALL[0] / 2.0, TALL[1], TALL[2] / 2.0],
            );
            for p in &mesh.triangles {
                for c in &p.0 {
                    assert!(
                        c.iter()
                            .zip(lo)
                            .zip(hi)
                            .all(|((&v, l), h)| (l - 1e-6..=h + 1e-6).contains(&v)),
                        "{row}: {c:?}"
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
                "{row} reaches all sides"
            );
        }
    }

    #[test]
    fn the_arched_roof_is_round_shaded() {
        let mesh = row_mesh::<SetPiece>(r#"{ kind = "mailbox" }"#, SIZE, 0, 860);
        assert!(!smooth_corners_in(&mesh, swatch::DARK_BLUE).is_empty());
    }
}
