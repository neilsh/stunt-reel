//! The tower crane (#3464): a yellow lattice mast on the `-z` end of its box, a triangular
//! jib reaching `+z`, a counter-jib and counterweight behind the mast head, a kingpost peak
//! with ties, and a hook hanging well above the floor.

use super::{add, add_box, bar, paint, ribbon};
use crate::prelude::*;
use crate::solid::{facing, rod};

/// Builds it into `m`, filling `b`, within `budget`.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    /// Mast head height, as a share of the box height.
    const HEAD: f32 = 0.80;
    /// How far, as a share of the width, the ties, hangers, cable and lower counter-jib bar
    /// sit off the plane of the chords, so two colours never share a face.
    const OFF_PLANE: f32 = 0.008;
    /// The mast's depth along `z` in metres, about 1.1 m in the row box.
    const MAST_Z_M: f32 = 1.1;
    /// A mast leg's radius, as a share of the box width.
    const LEG_R: f32 = 0.045;
    /// Corner signs in ring order: rear-left, rear-right, front-right, front-left.
    const SIGNS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    /// Outward face normals in ring order, as `[x, z]`.
    const NORMALS: [[f32; 2]; 4] = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];

    let width = b.width();
    let length = b.length();
    let radius = LEG_R * width;
    // A three-sided rod standing upright reaches 0.866 of its radius in `x` and its full
    // radius toward `-z`, so these centres put the legs' skins on the box's `x` and `-z`
    // sides; the front legs stand one mast depth forward of the rear ones.
    let x_in = 0.866 * LEG_R;
    let z_in = radius / length;
    let z_front = (MAST_Z_M / length).min(0.9);
    let z_centre = z_front / 2.0 + z_in / 2.0;
    // The four leg centres at height share `y`.
    let legs = |y: f32| -> [[f32; 3]; 4] {
        SIGNS.map(|[sx, sz]| {
            b.point_at([
                if sx < 0.0 { x_in } else { 1.0 - x_in },
                y,
                if sz < 0.0 { z_in } else { z_front },
            ])
        })
    };
    let lerp = |a: [f32; 3], c: [f32; 3], t: f32| [0, 1, 2].map(|k| a[k] + (c[k] - a[k]) * t);

    // 1. The mast: four three-sided legs, a slim kingpost to the box top so even the 120
    // triangle floor reaches the top, and an X in each face of each of the two bays.
    for (foot, head) in legs(0.0).into_iter().zip(legs(HEAD)) {
        add(m, budget, rod(foot, head, radius, 3), swatch::YELLOW);
    }
    add(
        m,
        budget,
        bar(
            b.point_at([0.5, HEAD - 0.02, z_centre]),
            b.point_at([0.5, 1.0, z_centre]),
            width * 0.018,
        ),
        swatch::YELLOW.darker(0.12),
    );
    let mut braces = Solid::default();
    // The lower braces start a brace's half-width up, so their corners stay above the floor.
    for (low_y, high_y) in [(0.0025, HEAD / 2.0), (HEAD / 2.0, HEAD)] {
        let (low, high) = (legs(low_y), legs(high_y));
        for (k, [nx, nz]) in NORMALS.into_iter().enumerate() {
            let next = (k + 1) % 4;
            for (p, q) in [(low[k], high[next]), (low[next], high[k])] {
                braces.append(ribbon(p, q, [nx, 0.0, nz], width * 0.014));
            }
        }
    }
    add(m, budget, braces, swatch::YELLOW.darker(0.12));

    // 2. The jib: a slim triangular truss toward `+z`, its top chord level with the mast
    // head, its lower chords rising from the mast's front legs to a tip at the box end.
    let tip_top = b.point_at([0.5, HEAD + 0.02, 1.0]);
    let jib_root_top = b.point_at([0.5, HEAD + 0.02, z_centre]);
    add(
        m,
        budget,
        ribbon(jib_root_top, tip_top, [1.0, 0.0, 0.0], width * 0.02),
        swatch::YELLOW,
    );
    let tip_low = tip_top;
    let lower_roots = [
        (b.point_at([x_in, 0.58, z_front]), [-1.0, 0.0, 0.0]),
        (b.point_at([1.0 - x_in, 0.58, z_front]), [1.0, 0.0, 0.0]),
    ];
    for &(root, normal) in &lower_roots {
        add(
            m,
            budget,
            ribbon(root, tip_low, normal, width * 0.016),
            swatch::YELLOW.darker(0.05),
        );
    }
    let mut diagonals = Solid::default();
    for &(root, normal) in &lower_roots {
        for (t_low, t_top) in [(0.25, 0.45), (0.55, 0.75)] {
            diagonals.append(ribbon(
                lerp(root, tip_low, t_low),
                lerp(jib_root_top, tip_top, t_top),
                normal,
                width * 0.011,
            ));
        }
    }
    add(m, budget, diagonals, swatch::YELLOW.darker(0.12));

    // 3. The counter-jib back to the `-z` end, its concrete block, and the operator cab
    // hung under the jib root, with a dark window facing the jib.
    add(
        m,
        budget,
        ribbon(
            b.point_at([0.5, HEAD + 0.02, z_centre]),
            b.point_at([0.5, HEAD + 0.02, 0.0]),
            [1.0, 0.0, 0.0],
            width * 0.018,
        ),
        swatch::YELLOW.darker(0.12),
    );
    add(
        m,
        budget,
        ribbon(
            b.point_at([0.5 - OFF_PLANE, 0.60, z_centre]),
            b.point_at([0.5 - OFF_PLANE, HEAD - 0.01, 0.02]),
            [1.0, 0.0, 0.0],
            width * 0.012,
        ),
        swatch::YELLOW.darker(0.2),
    );
    add_box(
        m,
        budget,
        b,
        [0.32, 0.66, 0.0],
        [0.68, 0.79, 0.06],
        swatch::CONCRETE.darker(0.18),
    );
    let has_cab = add_box(
        m,
        budget,
        b,
        [0.30, 0.52, 0.25],
        [0.70, 0.68, 0.38],
        swatch::GREY,
    );
    add(
        m,
        budget,
        ribbon(
            b.point_at([0.5 - OFF_PLANE, 0.68, 0.315]),
            b.point_at([0.5 - OFF_PLANE, HEAD + 0.02, 0.32]),
            [1.0, 0.0, 0.0],
            width * 0.012,
        ),
        swatch::YELLOW.darker(0.12),
    );
    let window_ring = [[0.36, 0.58], [0.64, 0.58], [0.64, 0.65], [0.36, 0.65]]
        .map(|[x, y]| b.point_at([x, y, 0.384]));
    if has_cab {
        paint(
            m,
            budget,
            &window_ring,
            [0.0, 0.0, 1.0],
            0.03,
            swatch::GLASS,
        );
    }

    // 4. The peak: two flat bars flanking the kingpost to near the top, with a tie line
    // from the kingpost head to the jib tip and one to the counter-jib end.
    let peak_top = b.point_at([0.5, 0.97, z_centre]);
    for x in [x_in, 1.0 - x_in] {
        add(
            m,
            budget,
            ribbon(
                b.point_at([x, HEAD, z_centre]),
                peak_top,
                [0.0, 0.0, 1.0],
                width * 0.015,
            ),
            swatch::YELLOW.darker(0.12),
        );
    }
    let tie_top = b.point_at([0.5 + OFF_PLANE, 0.97, z_centre]);
    for end in [
        b.point_at([0.5 + OFF_PLANE, HEAD + 0.02, 0.98]),
        b.point_at([0.5 + OFF_PLANE, HEAD + 0.02, 0.0]),
    ] {
        add(
            m,
            budget,
            ribbon(tie_top, end, [1.0, 0.0, 0.0], width * 0.008),
            swatch::NAVY_GREY,
        );
    }

    // 5. A cable and hook block hanging from the jib well above the floor, and the red
    // pennant at the kingpost head, pointing toward the jib.
    let cable_top = b.point_at([0.5 - OFF_PLANE, HEAD + 0.02, 0.78]);
    let cable_low = b.point_at([0.5 - OFF_PLANE, 0.45, 0.78]);
    add(
        m,
        budget,
        ribbon(cable_top, cable_low, [1.0, 0.0, 0.0], width * 0.007),
        swatch::BLACK,
    );
    add(
        m,
        budget,
        rod(cable_low, b.point_at([0.5, 0.38, 0.78]), width * 0.028, 3),
        swatch::RED,
    );
    let pennant = [
        b.point_at([0.522, 0.99, z_centre]),
        b.point_at([0.522, 0.88, z_centre]),
        b.point_at([0.522, 0.935, z_centre + 0.20]),
    ];
    add(
        m,
        budget,
        facing(&pennant, [1.0, 0.0, 0.0]).two_sided(),
        swatch::RED,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::world::OpenModelMesh;

    /// The row's own box: 1.5 m wide, 5.0 m tall, 4.75 m long.
    const SIZE: [f32; 3] = [1.5, 5.0, 4.75];

    /// The mesh built at `budget`, unstretched in the box's own metres.
    fn mesh(budget: u32) -> OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget,
        };
        let b = site.box3().expect("a box");
        let mut m = Model::new();
        build(b, &mut site.budget(), &mut m);
        m.finish_with(SIZE, FitMode::Exact)
    }

    /// Every corner of every triangle.
    fn corners(built: &OpenModelMesh) -> Vec<[f32; 3]> {
        built.triangles.iter().flat_map(|(t, _)| *t).collect()
    }

    #[test]
    fn it_reaches_all_sides_the_floor_and_the_top() {
        for budget in [200, 120] {
            let points = corners(&mesh(budget));
            assert!(!points.is_empty(), "empty at {budget}");
            for axis in 0..3 {
                let (want_lo, want_hi) = match axis {
                    1 => (0.0, SIZE[1]),
                    a => (-SIZE[a] / 2.0, SIZE[a] / 2.0),
                };
                let lo = points.iter().map(|p| p[axis]).fold(f32::MAX, f32::min);
                let hi = points.iter().map(|p| p[axis]).fold(f32::MIN, f32::max);
                assert!(lo <= want_lo + 0.05, "budget {budget} axis {axis} lo {lo}");
                assert!(hi >= want_hi - 0.05, "budget {budget} axis {axis} hi {hi}");
            }
        }
    }

    #[test]
    fn budget_200_draws_what_a_large_budget_draws() {
        let at_row = mesh(200).triangles.len();
        let whole = mesh(100_000).triangles.len();
        assert_eq!(at_row, whole, "a piece is dropped at budget 200");
        assert!(at_row <= 200, "{at_row} triangles over the row budget");
        eprintln!("tower crane: {at_row} tris");
    }

    #[test]
    fn the_jib_tip_is_at_the_far_z_end_above_06_of_the_height() {
        let points = corners(&mesh(200));
        let tip_z = points.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
        assert!(
            tip_z >= SIZE[2] / 2.0 - 0.05,
            "jib tip at z {tip_z}, box ends at {}",
            SIZE[2] / 2.0
        );
        let at_tip: Vec<_> = points.iter().filter(|p| p[2] > tip_z - 0.05).collect();
        assert!(
            at_tip.iter().any(|p| p[1] > 0.6 * SIZE[1]),
            "no jib tip above 0.6 of the height: {at_tip:?}"
        );
    }
}
