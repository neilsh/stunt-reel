//! A sluice box (#3460): a sloped old-west gold-mining trough, high head at `z=0` falling to a
//! low tail at `z=1`, on two trestles, with riffles, gold nuggets and a pan below.

use super::lofted;
use crate::prelude::*;
use crate::solid::{BallTier, Round, SideShading, ball};

/// The floor's top height at share `z`: falls linearly from the head to the tail.
fn f(z: f32) -> f32 {
    0.68 - 0.38 * (z - 0.03) / 0.88
}

/// A box solid between two shares, empty when they cannot be built.
fn slab(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// A board lofted between rectangle rings at `z0` and `z1`, `x0..x1` across, its underside and
/// top at `y0` and `y1` at each end.
fn board(b: Box3, x: [f32; 2], z: [f32; 2], y0: [f32; 2], y1: [f32; 2]) -> Solid {
    let ring = |zz: f32, yy: [f32; 2]| {
        [
            [x[0], yy[0], zz],
            [x[1], yy[0], zz],
            [x[1], yy[1], zz],
            [x[0], yy[1], zz],
        ]
        .iter()
        .map(|&s| b.point_at(s))
        .collect::<Vec<_>>()
    };
    lofted(&[ring(z[0], y0), ring(z[1], y1)])
}

/// A sloped board following the floor slope, `lo..hi` about `f` at each end.
fn sloped(b: Box3, x: [f32; 2], z: [f32; 2], lo: f32, hi: f32) -> Solid {
    board(
        b,
        x,
        z,
        [f(z[0]) + lo, f(z[0]) + hi],
        [f(z[1]) + lo, f(z[1]) + hi],
    )
}

/// A square beam between two shares, `half` of the box width thick.
fn beam(b: Box3, from: [f32; 3], to: [f32; 3], across: [f32; 3], half: f32) -> Solid {
    Solid::beam(b.point_at(from), b.point_at(to), across, half * b.width())
}

/// A chamfered rectangle ring about centre `(cx, cz)` at share height `y`.
fn octagon(b: Box3, y: f32, cx: f32, cz: f32, hx: f32, hz: f32) -> Vec<[f32; 3]> {
    const C: f32 = 0.6;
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

/// The solid of a `(y share, radius share)` profile spun about `y` through `centre`, with
/// radii `radii` metres, smooth-shaded.
fn spun_y(
    b: Box3,
    centre: [f32; 3],
    radii: [f32; 2],
    sides: usize,
    profile: &[(f32, f32)],
) -> Solid {
    let stations: Vec<[f32; 2]> = profile.iter().map(|&(y, r)| [y * b.height(), r]).collect();
    Solid::revolve(
        Round {
            axis: Axis::Y,
            centre: b.point_at(centre),
            radii,
            sides,
            turn: 0.25,
        },
        &stations,
        Caps::Neither,
        SideShading::Smooth,
    )
    .unwrap_or_default()
}

/// Builds the sluice box into `m`, in budget order: floor, walls, trestle legs and header
/// first (they survive a far row's 200 triangles), then the fittings.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let floor_c = swatch::DARK_WOOD;
    let side_low = swatch::WOOD.lighter(0.05);
    let side_up = swatch::WOOD.darker(0.15);
    let leg_c = swatch::DARK_WOOD.darker(0.05);
    let header_c = swatch::WOOD.darker(0.05);
    let water_c = swatch::ROCK.darker(0.15);
    let riffle_c = swatch::WOOD.lighter(0.18);
    let iron = swatch::GREY.darker(0.45);
    let iron_light = swatch::GREY.darker(0.20);
    let gravel = swatch::SAND.darker(0.35);

    // The sloped floor board.
    m.try_add_solid(
        budget,
        sloped(b, [0.16, 0.84], [0.03, 0.91], -0.05, 0.0),
        floor_c,
        Look::Flat,
    );
    // Two side walls, each two planks in two shades.
    for x in [[0.10f32, 0.18], [0.82, 0.90]] {
        m.try_add_solid(
            budget,
            sloped(b, x, [0.03, 0.91], -0.08, 0.07),
            side_low,
            Look::Flat,
        );
        m.try_add_solid(
            budget,
            sloped(b, [x[0] + 0.004, x[1] - 0.004], [0.03, 0.91], 0.065, 0.20),
            side_up,
            Look::Flat,
        );
    }
    // The head and tail trestles: splayed square legs from under the floor to the ground.
    let trestles = [(0.08f32, f(0.08)), (0.74, f(0.74))];
    for &(z, top) in &trestles {
        for (foot, hip) in [(0.057f32, 0.32f32), (0.943, 0.68)] {
            m.try_add_solid(
                budget,
                beam(
                    b,
                    [hip, top - 0.02, z],
                    [foot, 0.026, z],
                    [0.0, 0.0, 1.0],
                    0.060,
                ),
                leg_c,
                Look::Flat,
            );
        }
    }
    // The header box at the head: back and side walls up to the box top, a lower front wall,
    // open over its lip toward the tail.
    let head_base = f(0.0) - 0.05;
    let front_base = f(0.22) + 0.14;
    m.try_add_solid(
        budget,
        slab(b, [0.04, head_base, 0.0], [0.96, 1.0, 0.03]),
        header_c,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.04, front_base, 0.19], [0.96, front_base + 0.16, 0.22]),
        header_c,
        Look::Flat,
    );
    for x in [[0.05f32, 0.08], [0.92, 0.95]] {
        m.try_add_solid(
            budget,
            board(
                b,
                x,
                [0.0, 0.22],
                [f(0.0) + 0.14, 1.0],
                [front_base, front_base + 0.14],
            ),
            header_c,
            Look::Flat,
        );
    }
    // Water running on the floor.
    m.try_add_solid(
        budget,
        sloped(b, [0.19, 0.81], [0.03, 0.91], -0.005, 0.02),
        water_c,
        Look::Flat,
    );
    // The tail apron: a ramp board from the floor's tail end down to the ground, ahead of the
    // fittings so a far row keeps its full length.
    m.try_add_solid(
        budget,
        board(
            b,
            [0.17, 0.83],
            [0.91, 1.0],
            [f(0.91) - 0.05, f(0.91)],
            [0.004, 0.05],
        ),
        floor_c,
        Look::Flat,
    );
    // Riffles: cross slats catching gold on the floor.
    let riffle_at = |i: u8| 0.28 + 0.58 * f32::from(i) / 6.0;
    for zc in [0, 3, 6, 1, 4, 2, 5].map(riffle_at) {
        m.try_add_solid(
            budget,
            sloped(b, [0.17, 0.83], [zc - 0.012, zc + 0.012], -0.012, 0.09),
            riffle_c,
            Look::Flat,
        );
    }
    // The grizzly: slanted iron bars over the top of the header box.
    for x in [0.25f32, 0.42, 0.58, 0.75] {
        m.try_add_solid(
            budget,
            crate::solid::rod(
                b.point_at([x, 0.989, 0.004]),
                b.point_at([x, 0.885, 0.218]),
                0.016 * b.width(),
                6,
            ),
            iron,
            Look::Flat,
        );
    }
    // Cross spreader bars on top of the side walls.
    for z in [0.48f32, 0.78] {
        m.try_add_solid(
            budget,
            slab(
                b,
                [0.08, f(z) + 0.18, z - 0.018],
                [0.92, f(z) + 0.22, z + 0.018],
            ),
            leg_c,
            Look::Flat,
        );
    }
    // A crossbar and one diagonal brace on each trestle.
    for &(z, top) in &trestles {
        let bar_y = 0.45 * (top - 0.02);
        m.try_add_solid(
            budget,
            beam(
                b,
                [0.16, bar_y, z],
                [0.84, bar_y, z],
                [0.0, 0.0, 1.0],
                0.040,
            ),
            leg_c,
            Look::Flat,
        );
        m.try_add_solid(
            budget,
            beam(
                b,
                [0.14, 0.05, z],
                [0.80, top - 0.05, z],
                [0.0, 0.0, 1.0],
                0.032,
            ),
            leg_c,
            Look::Flat,
        );
    }
    // The tailings mound under the apron.
    m.try_add_solid(
        budget,
        lofted(&[
            octagon(b, 0.0, 0.5, 0.965, 0.24, 0.035),
            octagon(b, 0.05, 0.5, 0.96, 0.13, 0.02),
        ]),
        gravel,
        Look::Flat,
    );
    // The water spill falling off the tail.
    m.try_add_solid(
        budget,
        board(
            b,
            [0.20, 0.80],
            [0.91, 1.0],
            [f(0.91) - 0.006, 0.044],
            [f(0.91) + 0.02, 0.07],
        ),
        water_c,
        Look::Flat,
    );
    // Gold nuggets caught just uphill of some riffles.
    for (i, cx) in [(1, 0.40), (2, 0.62), (4, 0.34), (5, 0.55)] {
        let z = riffle_at(i) - 0.035;
        let nugget = ball(BallTier::Ring).fit_box(
            b.part(
                [cx - 0.075, f(z), z - 0.016],
                [cx + 0.075, f(z) + 0.075, z + 0.016],
            )
            .unwrap_or_else(Box3::unit),
        );
        m.try_add_solid(budget, nugget, swatch::GOLD, Look::Flat);
    }
    // The gold pan on the ground under the trough: a shallow dark-iron revolve with a
    // lighter rim band, smooth-shaded.
    let pan_radii = [0.36 * b.width(); 2];
    let pan = spun_y(
        b,
        [0.5, 0.0, 0.42],
        pan_radii,
        10,
        &[
            (0.0, 0.0),
            (0.0, 0.55),
            (0.03, 0.82),
            (0.11, 0.97),
            (0.13, 1.0),
            (0.13, 0.88),
            (0.10, 0.72),
            (0.07, 0.0),
        ],
    );
    m.try_add_solid(budget, pan, iron, Look::Gouraud);
    let rim = spun_y(
        b,
        [0.5, 0.0, 0.42],
        pan_radii,
        10,
        &[
            (0.105, 0.90),
            (0.14, 0.90),
            (0.14, 1.04),
            (0.105, 1.04),
            (0.105, 0.90),
        ],
    );
    m.try_add_solid(budget, rim, iron_light, Look::Gouraud);
    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use crate::prelude::*;
    use crate::testing::{corners_in, row_mesh};

    const ROW: &str = r#"{ kind = "sluice_box" }"#;
    const SIZE: [f32; 3] = [0.48, 0.62, 2.28];
    const SMALL: [f32; 3] = [0.24, 0.30, 1.12];

    #[test]
    fn it_draws_every_part_at_its_own_budgets_as_at_full() {
        let full = row_mesh::<SetPiece>(ROW, SIZE, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(ROW, SIZE, 0, 770).triangles.len(),
            full
        );
        let full_small = row_mesh::<SetPiece>(ROW, SMALL, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(ROW, SMALL, 0, 820).triangles.len(),
            full_small
        );
    }

    #[test]
    fn the_floor_sides_legs_and_header_are_there_at_200() {
        let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, 200);
        assert!(
            !corners_in(&mesh, swatch::DARK_WOOD).is_empty(),
            "floor at 200"
        );
        assert!(
            !corners_in(&mesh, swatch::WOOD.lighter(0.05)).is_empty(),
            "lower side planks at 200"
        );
        assert!(
            !corners_in(&mesh, swatch::WOOD.darker(0.15)).is_empty(),
            "upper side planks at 200"
        );
        let legs = corners_in(&mesh, swatch::DARK_WOOD.darker(0.05));
        assert!(!legs.is_empty(), "trestle legs at 200");
        assert!(
            legs.iter().any(|c| c[1] < 0.05 * SIZE[1]),
            "legs reach the ground"
        );
        assert!(
            !corners_in(&mesh, swatch::WOOD.darker(0.05)).is_empty(),
            "header box at 200"
        );
    }
}
