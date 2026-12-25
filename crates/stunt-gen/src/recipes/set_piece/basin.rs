//! A hand pump over a stone basin (#3460): the basin on the grass (`+z`) half, the pump
//! post on the paving (`-z`) half, its handle reaching back to the top rear corner and its
//! spout over the basin.

use crate::prelude::*;
use crate::solid::{Ends, Round, SideShading, circle};

/// The share height of the pad's top and of the grass laid over the basin half.
const PAD_TOP: f32 = 0.195;
/// The basin's centre in shares and its radii in shares of the width and length.
const BASIN_CENTRE: [f32; 3] = [0.5, 0.0, 0.75];
/// The pump post's centre in shares.
const POST: [f32; 2] = [0.5, 0.28];

/// A box solid between two shares, empty when they cannot be built.
fn slab(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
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

/// A closed loft through `rings`, empty when it cannot be built.
fn lofted(rings: &[Vec<[f32; 3]>], shading: SideShading) -> Solid {
    Solid::loft(rings, Caps::Both, shading).unwrap_or_default()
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

/// A capped round tube of radius `r` metres swept along metre points in the `yz` plane.
fn tube(points: &[[f32; 3]], r: f32, sides: usize) -> Solid {
    let path: Vec<([f32; 3], f32)> = points.iter().map(|&p| (p, 1.0)).collect();
    Solid::sweep(
        &circle(r, sides, 0.25),
        &path,
        [1.0, 0.0, 0.0],
        Ends::Open,
        SideShading::Smooth,
    )
    .unwrap_or_default()
}

/// Builds the pump and basin into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let iron = swatch::NAVY_GREY.darker(0.20);
    let timber = swatch::WOOD.darker(0.15);
    let stone = swatch::GREY.darker(0.02);
    let top = b.point_at([0.0, 1.0, 0.0])[1];
    // The ground pad first: a full-footprint slab 8 cm thick at the row size, its side
    // walls showing where a flush face would vanish into the terrain.
    m.try_add_solid(
        budget,
        slab(b, [0.0, 0.0, 0.0], [1.0, PAD_TOP, 1.0]),
        swatch::GREY.darker(0.28),
        Look::Flat,
    );
    // The tapered timber post, sunk into the pad and capped at its pivot height.
    let post = lofted(
        &[
            octagon(b, 0.06, POST[0], POST[1], 0.115, 0.075),
            octagon(b, 0.20, POST[0], POST[1], 0.088, 0.058),
            octagon(b, 0.55, POST[0], POST[1], 0.072, 0.047),
            octagon(b, 0.86, POST[0], POST[1], 0.078, 0.051),
            octagon(b, 0.925, POST[0], POST[1], 0.062, 0.041),
        ],
        SideShading::Faceted,
    );
    m.try_add_solid(budget, post, timber, Look::Flat);
    // The long iron handle rising from the pivot and reaching back (-z) to the box top;
    // pad, post and handle already fill the box within the floor budget.
    let handle_r = 0.045 * b.height();
    let mut handle_pts: Vec<[f32; 3]> = [
        [0.5, 0.82, 0.33],
        [0.5, 0.915, 0.27],
        [0.5, 0.955, 0.15],
        [0.5, 0.965, 0.06],
        [0.5, 0.96, 0.045],
    ]
    .iter()
    .map(|&s| b.point_at(s))
    .collect();
    if let Some(end) = handle_pts.last_mut() {
        end[1] = top - handle_r;
    }
    m.try_add_solid(budget, tube(&handle_pts, handle_r, 6), iron, Look::Gouraud);
    // Grass over the basin (`+z`) half, inset a touch and sunk into the pad so no two
    // faces share a plane.
    m.try_add_solid(
        budget,
        slab(b, [0.004, 0.185, 0.495], [0.996, 0.215, 0.996]),
        swatch::GRASS,
        Look::Flat,
    );
    // The round stone basin: a thick-walled revolve with a flared foot, a bulged rim and
    // a hollow inside, smooth-shaded.
    let basin_radii = [0.40 * b.width(), 0.235 * b.length()];
    let basin = spun_y(
        b,
        BASIN_CENTRE,
        basin_radii,
        20,
        &[
            (0.170, 0.00),
            (0.170, 0.58),
            (0.210, 0.68),
            (0.280, 0.78),
            (0.420, 0.92),
            (0.500, 0.99),
            (0.550, 1.03),
            (0.580, 1.01),
            (0.580, 0.84),
            (0.500, 0.78),
            (0.380, 0.60),
            (0.330, 0.34),
            (0.325, 0.00),
        ],
    );
    m.try_add_solid(budget, basin, stone, Look::Gouraud);
    // Dark water inside the basin, its edge sunk into the inner wall.
    let water = spun_y(
        b,
        BASIN_CENTRE,
        basin_radii,
        20,
        &[(0.440, 0.00), (0.440, 0.76), (0.550, 0.76), (0.550, 0.00)],
    );
    m.try_add_solid(budget, water, swatch::WATER.darker(0.55), Look::Gouraud);
    // The pump barrel on the post's basin side, and the spout curving from its top over
    // the basin, ending in a downturned nozzle.
    let barrel_r = 0.075 * b.width();
    let barrel = spun_y(
        b,
        [POST[0], 0.0, 0.345],
        [barrel_r, barrel_r],
        12,
        &[(0.40, 0.00), (0.40, 1.00), (0.76, 1.00), (0.76, 0.00)],
    );
    m.try_add_solid(budget, barrel, iron, Look::Gouraud);
    let spout_r = 0.050 * b.height();
    let spout_pts: Vec<[f32; 3]> = [
        [0.5, 0.74, 0.30],
        [0.5, 0.74, 0.48],
        [0.5, 0.72, 0.58],
        [0.5, 0.66, 0.63],
        [0.5, 0.60, 0.63],
    ]
    .iter()
    .map(|&s| b.point_at(s))
    .collect();
    m.try_add_solid(budget, tube(&spout_pts, spout_r, 8), iron, Look::Gouraud);
    let nozzle_pts: Vec<[f32; 3]> = [[0.5, 0.67, 0.63], [0.5, 0.60, 0.63]]
        .iter()
        .map(|&s| b.point_at(s))
        .collect();
    m.try_add_solid(
        budget,
        tube(&nozzle_pts, 0.064 * b.height(), 8),
        iron.darker(0.18),
        Look::Gouraud,
    );
    // The flared stone plinth under the post, sunk into the pad.
    let plinth = lofted(
        &[
            octagon(b, 0.16, POST[0], POST[1], 0.170, 0.110),
            octagon(b, 0.24, POST[0], POST[1], 0.150, 0.097),
            octagon(b, 0.30, POST[0], POST[1], 0.110, 0.072),
        ],
        SideShading::Faceted,
    );
    m.try_add_solid(budget, plinth, swatch::GREY.darker(0.32), Look::Flat);
    // Paving flags on the pump half: two rows of three, gapped, each a shade apart.
    for (row, z0) in [0.03f32, 0.255].iter().copied().enumerate() {
        for (col, x0) in [0.02f32, 0.35, 0.68].iter().copied().enumerate() {
            let shade = 0.05 + 0.04 * ((row * 3 + col) % 4) as f32;
            m.try_add_solid(
                budget,
                slab(
                    b,
                    [x0, 0.190, z0],
                    [
                        x0 + 0.30,
                        0.212 + 0.003 * ((row + col) % 2) as f32,
                        z0 + 0.19,
                    ],
                ),
                swatch::GREY.darker(shade),
                Look::Flat,
            );
        }
    }
    // The wooden grip over the handle's end, running level back so its top lies on the
    // box top; then the pivot boss through the post head and the striking linkage down
    // to the barrel.
    let grip_r = 0.055 * b.height();
    let mut grip_pts: Vec<[f32; 3]> = [[0.5, 0.945, 0.17], [0.5, 0.96, 0.10], [0.5, 0.96, 0.045]]
        .iter()
        .map(|&s| b.point_at(s))
        .collect();
    for end in grip_pts.iter_mut().skip(1) {
        end[1] = top - grip_r;
    }
    m.try_add_solid(
        budget,
        tube(&grip_pts, grip_r, 8),
        timber.darker(0.22),
        Look::Gouraud,
    );
    m.try_add_solid(
        budget,
        crate::solid::rod(
            b.point_at([0.36, 0.915, 0.27]),
            b.point_at([0.64, 0.915, 0.27]),
            0.050 * b.height(),
            8,
        ),
        iron.darker(0.15),
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        tube(
            &[
                b.point_at([0.5, 0.76, 0.345]),
                b.point_at([0.5, 0.92, 0.30]),
            ],
            0.033 * b.height(),
            6,
        ),
        iron,
        Look::Gouraud,
    );
    // Iron bands round the post.
    for (y0, y1, hx, hz) in [(0.42f32, 0.47f32, 0.095, 0.060), (0.69, 0.74, 0.088, 0.057)] {
        let band = lofted(
            &[
                octagon(b, y0, POST[0], POST[1], hx, hz),
                octagon(b, y1, POST[0], POST[1], hx, hz),
            ],
            SideShading::Faceted,
        );
        m.try_add_solid(budget, band, iron.darker(0.10), Look::Flat);
    }
    // A treadle bar at the post foot and loose stones tucked round the basin.
    m.try_add_solid(
        budget,
        slab(b, [0.42, 0.20, 0.36], [0.58, 0.245, 0.50]),
        timber.darker(0.30),
        Look::Flat,
    );
    for (lo, hi, shade) in [
        ([0.16, 0.17, 0.56], [0.34, 0.26, 0.68], 0.30),
        ([0.66, 0.17, 0.58], [0.84, 0.25, 0.70], 0.22),
        ([0.30, 0.18, 0.88], [0.52, 0.27, 0.99], 0.26),
    ] {
        let stone_ball =
            crate::solid::ball(BallTier::Ring).fit_box(b.part(lo, hi).unwrap_or_else(Box3::unit));
        m.try_add_solid(budget, stone_ball, swatch::GREY.darker(shade), Look::Flat);
    }
    // Level green and blue faces here are ground and basin water, not paint: keep them
    // plain so they read clean at film distance.
    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use crate::prelude::*;
    use crate::testing::{corners_in, row_mesh, smooth_corners_in};

    const SIZE: [f32; 3] = [0.36, 0.41, 0.56];
    const ROW: &str = r#"{ kind = "basin" }"#;

    /// The `+z` share of a mesh point.
    fn z_share(p: [f32; 3]) -> f32 {
        (p[2] + SIZE[2] / 2.0) / SIZE[2]
    }

    #[test]
    fn nothing_is_dropped_at_the_rows_budget() {
        let full = row_mesh::<SetPiece>(ROW, SIZE, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(ROW, SIZE, 0, 1460).triangles.len(),
            full
        );
        assert!(full <= 1460, "{full} triangles over the row budget");
    }

    #[test]
    fn the_first_pieces_fill_the_box_at_the_floor_budget() {
        let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, 160);
        assert!(!mesh.triangles.is_empty());
        let (lo, hi) = (
            [-SIZE[0] / 2.0, 0.0, -SIZE[2] / 2.0],
            [SIZE[0] / 2.0, SIZE[1], SIZE[2] / 2.0],
        );
        let reaches = |axis: usize, at_hi: bool| {
            mesh.triangles.iter().flat_map(|p| p.0).any(|c| {
                if at_hi {
                    c[axis] >= hi[axis] - 1e-4
                } else {
                    c[axis] <= lo[axis] + 1e-4
                }
            })
        };
        assert!(
            (0..3).all(|a| reaches(a, true) && reaches(a, false)),
            "the floor-budget mesh reaches every side of the box"
        );
    }

    #[test]
    fn the_basin_water_spout_and_handle_sit_on_their_ends() {
        let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, 1460);
        let water = corners_in(&mesh, swatch::WATER.darker(0.55));
        assert!(!water.is_empty(), "dark water");
        assert!(
            water
                .iter()
                .all(|&p| z_share(p) > 0.55 && p[1] < 0.6 * SIZE[1]),
            "water inside the basin on the +z half: {water:?}"
        );
        assert!(
            !smooth_corners_in(&mesh, swatch::GREY.darker(0.02)).is_empty(),
            "the basin stone is round-shaded"
        );
        let grass = corners_in(&mesh, swatch::GRASS);
        assert!(
            grass.iter().any(|&p| z_share(p) > 0.5),
            "grass under the basin"
        );
        let iron = corners_in(&mesh, swatch::NAVY_GREY.darker(0.20));
        assert!(
            iron.iter()
                .any(|&p| z_share(p) > 0.55 && p[1] > 0.55 * SIZE[1]),
            "the spout reaches over the basin: {iron:?}"
        );
        assert!(
            iron.iter()
                .any(|&p| z_share(p) < 0.15 && p[1] > 0.9 * SIZE[1]),
            "the handle reaches back to the top rear corner"
        );
    }
}
