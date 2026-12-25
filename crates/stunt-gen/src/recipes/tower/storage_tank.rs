//! The round storage tank (#3464).

use core::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_8, TAU};

use super::{add, annulus, bar, ribbon};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism};

/// A capped or open prism drum of radius share `r` over height shares `y` (16 sides, a corner on
/// each box axis).
fn drum(b: Box3, r: f32, y: [f32; 2], capped: BottomCap) -> Solid {
    prism(PrismSpec {
        sides: 16,
        top_radius: 1.0,
        phase_radians: 0.0,
        side_shading: SideShading::Smooth,
        bottom_cap: capped,
    })
    .fit(
        b.point_at([0.5 - r, y[0], 0.5 - r]),
        b.point_at([0.5 + r, y[1], 0.5 + r]),
    )
}

/// Builds it into `m`, filling `b`, within `budget`.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    /// The shell's radius, as a share of the box.
    const SHELL_R: f32 = 0.48;
    /// The shell's foot and eaves, as height shares.
    const SHELL_Y: [f32; 2] = [0.0, 0.82];
    /// The roof cone's apex height share.
    const APEX_Y: f32 = 0.93;
    let width = b.width();
    let at = |x: f32, y: f32, z: f32| b.point_at([x, y, z]);

    // 1. The smooth 16-sided shell, foot to eaves; the wider base ring and roof eave carry
    // its sides out to the box.
    m.try_add_solid(
        budget,
        drum(b, SHELL_R, SHELL_Y, BottomCap::Capped),
        swatch::WHITE.darker(0.12),
        Look::Gouraud,
    );

    // 2. The shallow conical roof to 0.93, with a faceted vent drum at its apex reaching the
    // box top: shell, roof and vent together cost 112 triangles, so the 120 floor already
    // fills the box.
    add(
        m,
        budget,
        prism(PrismSpec {
            sides: 16,
            top_radius: 0.0,
            phase_radians: 0.0,
            side_shading: SideShading::Smooth,
            bottom_cap: BottomCap::Capped,
        })
        .fit(at(0.0, SHELL_Y[1], 0.0), at(1.0, APEX_Y, 1.0)),
        swatch::ROCK.darker(0.18),
    );
    add(
        m,
        budget,
        prism(PrismSpec {
            sides: 8,
            top_radius: 1.0,
            phase_radians: FRAC_PI_8,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Open,
        })
        .fit(at(0.44, 0.86, 0.44), at(0.56, 1.0, 0.56)),
        swatch::ROCK.darker(0.38),
    );

    // 3. The darker concrete base ring the shell stands in.
    add(
        m,
        budget,
        drum(b, 0.50, [0.0, 0.10], BottomCap::Open),
        swatch::CONCRETE.darker(0.30),
    );

    // 4. Two hoop bands round the shell.
    for y in [[0.28, 0.325], [0.52, 0.565]] {
        add(
            m,
            budget,
            drum(b, 0.494, y, BottomCap::Capped),
            swatch::GREY.darker(0.35),
        );
    }

    // 5. A ladder up the +z face onto the roof slope, flanked at the eave by two short rail
    // arcs with a gap at the ladder.
    let lx = [0.44, 0.56];
    let lz = 0.986;
    let slope = |x: f32, t: f32| {
        // The roof-slope rails, from just proud of the eave to a point up the cone.
        let (y0, z0) = (0.845, 0.985);
        let (y1, z1) = (0.885, 0.875);
        at(x, y0 + (y1 - y0) * t, z0 + (z1 - z0) * t)
    };
    let mut ladder = Solid::default();
    for x in lx {
        ladder.append(bar(at(x, 0.10, lz), at(x, 0.845, lz), width * 0.007));
        ladder.append(bar(slope(x, 0.0), slope(x, 1.0), width * 0.007));
    }
    for y in [0.20, 0.31, 0.42, 0.53, 0.64, 0.75] {
        ladder.append(ribbon(
            at(lx[0], y, lz),
            at(lx[1], y, lz),
            [0.0, 0.0, 1.0],
            width * 0.007,
        ));
    }
    ladder.append(ribbon(
        slope(lx[0], 0.5),
        slope(lx[1], 0.5),
        [0.0, 1.0, 0.2],
        width * 0.007,
    ));
    // The eave rail arcs: posts at 56, 78, 102 and 124 degrees, a top rail on each side.
    let eave = |deg: f32, y: f32| {
        let a = deg.to_radians();
        at(0.5 + 0.475 * a.cos(), y, 0.5 + 0.475 * a.sin())
    };
    let posts: [f32; 4] = [56.0, 78.0, 102.0, 124.0];
    for deg in posts {
        let a = deg.to_radians();
        let out = [a.cos(), 0.0, a.sin()];
        ladder.append(ribbon(
            eave(deg, 0.815),
            eave(deg, 0.895),
            out,
            width * 0.006,
        ));
    }
    for (p, q) in [(posts[0], posts[1]), (posts[2], posts[3])] {
        let mid = f32::midpoint(p, q).to_radians();
        ladder.append(ribbon(
            eave(p, 0.895),
            eave(q, 0.895),
            [mid.cos(), 0.0, mid.sin()],
            width * 0.006,
        ));
    }
    add(m, budget, ladder, swatch::GREY.darker(0.45));

    // 6. An outlet pipe out of the shell foot at 45 degrees, down at its end, with a red
    // valve wheel on a stem over the horizontal run.
    let radial = |r: f32, y: f32| {
        let s = r * FRAC_1_SQRT_2;
        at(0.5 + s, y, 0.5 + s)
    };
    let mut pipe = Solid::default();
    pipe.append(bar(radial(0.42, 0.24), radial(0.63, 0.24), width * 0.016));
    pipe.append(bar(radial(0.63, 0.24), radial(0.63, 0.10), width * 0.016));
    pipe.append(bar(radial(0.56, 0.24), radial(0.56, 0.315), width * 0.008));
    add(m, budget, pipe, swatch::CHROME.darker(0.25));
    let centre = radial(0.56, 0.315);
    let wheel_ring = |r: f32| -> [[f32; 3]; 8] {
        core::array::from_fn(|k| {
            let a = TAU * k as f32 / 8.0;
            [centre[0] + r * a.cos(), centre[1], centre[2] + r * a.sin()]
        })
    };
    let mut wheel = annulus(wheel_ring(width * 0.014), wheel_ring(width * 0.034), true);
    for axis in [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]] {
        let rim = width * 0.032;
        wheel.append(bar(
            [
                centre[0] - axis[0] * rim,
                centre[1],
                centre[2] - axis[2] * rim,
            ],
            [
                centre[0] + axis[0] * rim,
                centre[1],
                centre[2] + axis[2] * rim,
            ],
            width * 0.004,
        ));
    }
    add(m, budget, wheel, swatch::RED);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use stunt_core::world::OpenModelMesh;

    /// The row's box: 4 m square by 1.5 m tall.
    const SIZE: [f32; 3] = [4.0, 1.5, 4.0];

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

    #[test]
    fn it_reaches_all_sides_floor_and_top_at_120_200_and_460() {
        for budget in [120, 200, 460] {
            let built = mesh(budget);
            let points: Vec<[f32; 3]> = built.triangles.iter().flat_map(|(t, _)| *t).collect();
            assert!(!points.is_empty(), "nothing at {budget}");
            for axis in 0..3 {
                let (want_lo, want_hi) = match axis {
                    1 => (0.0, SIZE[1]),
                    a => (-SIZE[a] / 2.0, SIZE[a] / 2.0),
                };
                let lo = points.iter().map(|p| p[axis]).fold(f32::MAX, f32::min);
                let hi = points.iter().map(|p| p[axis]).fold(f32::MIN, f32::max);
                assert!(
                    (lo - want_lo).abs() < 0.02,
                    "budget {budget} axis {axis} lo {lo}, want {want_lo}"
                );
                assert!(
                    (hi - want_hi).abs() < 0.02,
                    "budget {budget} axis {axis} hi {hi}, want {want_hi}"
                );
            }
        }
    }

    #[test]
    fn budget_460_draws_what_a_large_budget_draws() {
        let at_row = mesh(460).triangles.len();
        let whole = mesh(100_000).triangles.len();
        assert_eq!(at_row, whole, "a piece is dropped at budget 460");
        assert!(at_row <= 460, "{at_row} triangles over the row budget");
        eprintln!("storage tank: {at_row} tris");
    }
}
