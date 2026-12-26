//! An open shelter with a sloped roof and stores under it (#3460).

use crate::prelude::*;
use crate::solid::SideShading;

/// A closed box solid between two shares, empty when they cannot be built.
fn slab(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// A sloped slab: its top rises from `top0` at `z0` to `top1` at `z1`, `thick` thick
/// (vertical shares), spanning `x0..x1`. The low end's underside is clamped to the floor.
#[expect(
    clippy::too_many_arguments,
    reason = "the span, slope ends and thickness of one slab"
)]
fn slope_slab(
    b: Box3,
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
    top0: f32,
    top1: f32,
    thick: f32,
) -> Solid {
    let outline = [
        [top0, z0],
        [top1, z1],
        [top1 - thick, z1],
        [(top0 - thick).max(0.0), z0],
    ];
    Solid::plate(b, Axis::X, &outline, [x0, x1]).unwrap_or_default()
}

/// Roof top height (share) at `z` for the course lifted by `lift` above the lowest course.
fn roof_top(z: f32, lift: f32) -> f32 {
    0.016 + lift + 0.92 * z
}

/// An elliptical ring at share height `y`, round centre `(cx, cz)` (shares).
fn ellipse(b: Box3, cx: f32, cz: f32, rx: f32, rz: f32, y: f32, sides: usize) -> Vec<[f32; 3]> {
    (0..sides)
        .map(|k| {
            let t = std::f32::consts::TAU * k as f32 / sides as f32;
            let (sin, cos) = t.sin_cos();
            b.point_at([cx + rx * cos, y, cz + rz * sin])
        })
        .collect()
}

/// A smooth closed loft through elliptical stations `(y, radius scale)`.
fn round_loft(
    b: Box3,
    cx: f32,
    cz: f32,
    rx: f32,
    rz: f32,
    stations: &[(f32, f32)],
    sides: usize,
) -> Solid {
    let rings: Vec<_> = stations
        .iter()
        .map(|&(y, s)| ellipse(b, cx, cz, rx * s, rz * s, y, sides))
        .collect();
    Solid::loft(&rings, Caps::Both, SideShading::Smooth).unwrap_or_default()
}

/// Builds into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let post_wood = swatch::ROOF_BROWN;
    let dark = swatch::ROOF_BROWN;

    // The sloped roof: five lapped courses, each split into four planks across the width.
    // The front (high) and back (low) courses go first, so the box fills at the floor budget.
    let browns = [
        swatch::WOOD,
        swatch::DARK_WOOD.lighter(0.15),
        swatch::ROOF_WOOD,
        swatch::WOOD.darker(0.20),
    ];
    let [c0, c1, c2, c3] = browns;
    let courses = [
        (4usize, 0.86f32, 1.00f32),
        (0, 0.00, 0.22),
        (3, 0.66, 0.86),
        (1, 0.22, 0.44),
        (2, 0.44, 0.66),
    ];
    for &(i, lo_bound, z_hi) in &courses {
        let lift = i as f32 * 0.016;
        let z_lo = (lo_bound - 0.07).max(if i == 0 { 0.0 } else { 0.015 });
        // Lapped courses share side planes: every other one is a hair narrower.
        let hair = if i % 2 == 1 { 0.0002 } else { 0.0 };
        for seg in 0..4usize {
            let x0 = seg as f32 * 0.25;
            let base = match seg {
                0 => c0,
                1 => c1,
                2 => c2,
                _ => c3,
            };
            let colour = if i % 2 == 1 { base.darker(0.07) } else { base };
            m.try_add_solid(
                budget,
                slope_slab(
                    b,
                    // A seam's gap: planks that touch would not be closed.
                    x0 + if seg > 0 { 0.003 } else { hair },
                    x0 + 0.25 - hair,
                    z_lo,
                    z_hi,
                    roof_top(z_lo, lift),
                    roof_top(z_hi, lift),
                    0.024,
                ),
                colour,
                Look::Flat,
            );
        }
    }

    // Two sturdy posts at the open (+z) end, their sloped tops meeting the roof underside,
    // with wider feet. Nothing else crosses the opening below the roof.
    for (x0, x1) in [(0.015f32, 0.125f32), (0.875, 0.985)] {
        let outline = [[0.0, 0.875], [0.871, 0.875], [0.977, 0.99], [0.0, 0.99]];
        if let Some(post) = Solid::plate(b, Axis::X, &outline, [x0, x1]) {
            m.try_add_solid(budget, post, post_wood, Look::Flat);
        }
        m.try_add_solid(
            budget,
            slab(b, [x0 - 0.012, 0.0, 0.86], [x1 + 0.012, 0.07, 0.995]),
            dark,
            Look::Flat,
        );
    }

    // Short rafter tails under the roof's front edge, their ends showing at the top of the
    // opening, and the back sill where the roof meets the ground.
    for xc in [0.25f32, 0.50, 0.75] {
        m.try_add_solid(
            budget,
            slope_slab(b, xc - 0.026, xc + 0.026, 0.82, 1.0, 0.824, 0.99, 0.05),
            post_wood,
            Look::Flat,
        );
    }
    m.try_add_solid(
        budget,
        slab(b, [0.03, 0.0, 0.0002], [0.97, 0.05, 0.045]),
        dark,
        Look::Flat,
    );

    // The low boarded side wall on the +x side, with battens and a front upright.
    let board_colours = [
        swatch::WOOD.darker(0.12),
        swatch::WOOD,
        swatch::DARK_WOOD.lighter(0.15),
    ];
    for (k, &colour) in board_colours.iter().enumerate() {
        let y0 = 0.02 + k as f32 * 0.12;
        m.try_add_solid(
            budget,
            // The boards overlap: the middle one stands a hair inside the others.
            slab(
                b,
                [0.945 + if k == 1 { 0.0002 } else { 0.0 }, y0, 0.03],
                [0.975 - if k == 1 { 0.0002 } else { 0.0 }, y0 + 0.135, 0.66],
            ),
            colour,
            Look::Flat,
        );
    }
    for zc in [0.17f32, 0.43, 0.62] {
        m.try_add_solid(
            budget,
            slab(b, [0.96, 0.02, zc - 0.028], [0.9996, 0.42, zc + 0.028]),
            dark,
            Look::Flat,
        );
    }
    m.try_add_solid(
        budget,
        slab(b, [0.93, 0.0, 0.61], [1.0, 0.62, 0.685]),
        post_wood,
        Look::Flat,
    );

    // A battened crate, front-left under the roof.
    let crate_wood = swatch::GOLD.darker(0.08);
    m.try_add_solid(
        budget,
        slab(b, [0.05, 0.0, 0.56], [0.33, 0.38, 0.84]),
        crate_wood,
        Look::Flat,
    );
    let batten = swatch::DARK_WOOD;
    for (y0, y1) in [(0.045f32, 0.105f32), (0.275, 0.335)] {
        m.try_add_solid(
            budget,
            slab(b, [0.052, y0, 0.838], [0.328, y1, 0.868]),
            batten,
            Look::Flat,
        );
        m.try_add_solid(
            budget,
            slab(b, [0.328, y0, 0.562], [0.358, y1, 0.839]),
            batten,
            Look::Flat,
        );
    }
    for (x0, x1) in [(0.0498f32, 0.105f32), (0.275, 0.3302)] {
        m.try_add_solid(
            budget,
            slab(b, [x0, 0.0, 0.837], [x1, 0.382, 0.87]),
            batten,
            Look::Flat,
        );
    }
    for zc in [0.64f32, 0.76] {
        m.try_add_solid(
            budget,
            slab(b, [0.052, 0.378, zc - 0.035], [0.328, 0.402, zc + 0.035]),
            batten,
            Look::Flat,
        );
    }

    // A bulging barrel with three dark hoops, right of centre.
    let barrel = round_loft(
        b,
        0.70,
        0.62,
        0.125,
        0.082,
        &[
            (0.0, 0.90),
            (0.07, 1.0),
            (0.26, 1.08),
            (0.45, 1.0),
            (0.52, 0.94),
        ],
        12,
    );
    m.try_add_solid(budget, barrel, swatch::DARK_RED, Look::Gouraud);
    let hoop = swatch::NAVY_GREY.darker(0.35);
    for (y0, y1, s) in [
        (0.09f32, 0.14f32, 1.03),
        (0.24, 0.29, 1.10),
        (0.40, 0.45, 1.03),
    ] {
        m.try_add_solid(
            budget,
            round_loft(b, 0.70, 0.62, 0.125, 0.082, &[(y0, s), (y1, s)], 12),
            hoop,
            Look::Gouraud,
        );
    }

    // A cinched sack in front of the barrel, with its tie band and knotted neck.
    let sack = round_loft(
        b,
        0.47,
        0.74,
        0.115,
        0.060,
        &[
            (0.0, 0.82),
            (0.07, 1.05),
            (0.18, 1.0),
            (0.28, 0.82),
            (0.345, 0.58),
            (0.39, 0.38),
        ],
        10,
    );
    m.try_add_solid(budget, sack, swatch::SAND.darker(0.08), Look::Gouraud);
    m.try_add_solid(
        budget,
        round_loft(
            b,
            0.47,
            0.74,
            0.115,
            0.060,
            &[(0.32, 0.66), (0.355, 0.52)],
            10,
        ),
        batten,
        Look::Gouraud,
    );
    m.try_add_solid(
        budget,
        round_loft(
            b,
            0.475,
            0.74,
            0.042,
            0.026,
            &[(0.38, 0.9), (0.42, 0.5), (0.44, 0.15)],
            8,
        ),
        swatch::SAND.darker(0.08),
        Look::Gouraud,
    );

    // Two taped cartons stacked at the front-right, the upper one smaller and set back.
    let tape = swatch::DARK_WOOD;
    m.try_add_solid(
        budget,
        slab(b, [0.60, 0.0, 0.80], [0.855, 0.24, 0.975]),
        swatch::OLIVE_DRAB,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.717, 0.0, 0.965], [0.738, 0.24, 0.992]),
        tape,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.63, 0.225, 0.825], [0.825, 0.405, 0.945]),
        swatch::OLIVE_DRAB.lighter(0.22),
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.717, 0.225, 0.94], [0.738, 0.405, 0.962]),
        tape,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.717, 0.405, 0.825], [0.738, 0.422, 0.945]),
        tape,
        Look::Flat,
    );

    m.ground(GroundKind::Plain, |_| true);
}

#[cfg(test)]
mod tests {
    use crate::recipes::set_piece::SetPiece;
    use crate::testing::row_mesh;

    const SIZE: [f32; 3] = [1.22, 0.86, 1.84];
    const ROW: &str = r#"{ kind = "lean_to" }"#;

    #[test]
    fn draws_nothing_less_at_its_budget_than_at_full() {
        let full = row_mesh::<SetPiece>(ROW, SIZE, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(ROW, SIZE, 0, 1130).triangles.len(),
            full
        );
        assert!(full <= 1130, "{full} triangles over the row budget");
    }
}
