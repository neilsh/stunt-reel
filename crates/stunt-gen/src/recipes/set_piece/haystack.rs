//! A domed stack of hay (#3460).

use crate::prelude::*;
use crate::solid::{SideShading, cross, unit};

/// Straw colours, varied per tier.
const STRAW: Colour = swatch::OCHRE;
/// Sides round the stack; cardinal points included so the base reaches the box.
const SIDES: usize = 8;

/// `sides` points round the centre at height share `y`, on the ellipse of half shares `rx` by `rz`.
fn ring(b: Box3, y: f32, rx: f32, rz: f32, sides: usize) -> Vec<[f32; 3]> {
    (0..sides)
        .map(|k| {
            let t = std::f32::consts::TAU * k as f32 / sides as f32;
            let (sin, cos) = t.sin_cos();
            b.point_at([0.5 + rx * cos, y, 0.5 + rz * sin])
        })
        .collect()
}

/// The fringe ring of a tier: pointed teeth dipping down between shorter points.
fn fringe(b: Box3, y: f32, r: f32) -> Vec<[f32; 3]> {
    (0..SIDES)
        .map(|k| {
            let t = std::f32::consts::TAU * k as f32 / SIDES as f32;
            let (sin, cos) = t.sin_cos();
            let (rr, yy) = if k % 2 == 0 {
                (r, y - 0.018)
            } else {
                (r * 0.94, y + 0.008)
            };
            b.point_at([0.5 + rr * cos, yy, 0.5 + rr * sin])
        })
        .collect()
}

/// A smooth-shaded loft through `rings`, capped at both ends.
fn loft(rings: &[Vec<[f32; 3]>]) -> Solid {
    Solid::loft(rings, Caps::Both, SideShading::Smooth).unwrap_or_default()
}

/// A three-sided straw spike from `from` to `to`, its foot `r` round.
fn spike(from: [f32; 3], to: [f32; 3], r: f32) -> Solid {
    let along = unit([to[0] - from[0], to[1] - from[1], to[2] - from[2]]);
    let helper = if along[2].abs() < 0.8 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(along, helper));
    let v = cross(along, u);
    let foot: Vec<_> = (0..3)
        .map(|i| {
            let (sin, cos) = (std::f32::consts::TAU * i as f32 / 3.0).sin_cos();
            [
                from[0] + r * (cos * u[0] + sin * v[0]),
                from[1] + r * (cos * u[1] + sin * v[1]),
                from[2] + r * (cos * u[2] + sin * v[2]),
            ]
        })
        .collect();
    loft(&[foot, vec![to; 3]])
}

/// Builds into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    // The domed core, widest at the foot and tapering up, so each tier's fringe
    // can stand proud of the core above it.
    let core = loft(&[
        ring(b, 0.00, 0.500, 0.500, SIDES),
        ring(b, 0.16, 0.475, 0.475, SIDES),
        ring(b, 0.34, 0.440, 0.440, SIDES),
        ring(b, 0.52, 0.380, 0.380, SIDES),
        ring(b, 0.68, 0.300, 0.300, SIDES),
        ring(b, 0.82, 0.215, 0.215, SIDES),
        ring(b, 0.89, 0.140, 0.140, SIDES),
    ]);
    m.try_add_solid(budget, core, STRAW, Look::Gouraud);

    // The centre pole, from deep in the core out of the top of the box.
    let pole = loft(&[
        ring(b, 0.55, 0.050, 0.055, 6),
        ring(b, 1.00, 0.040, 0.045, 6),
    ]);
    m.try_add_solid(budget, pole, swatch::WOOD.darker(0.30), Look::Gouraud);

    // Overhanging thatch tiers from foot to dome: a jagged fringe lip proud of
    // the core, sloping up into it, alternating dark olive-ochre and tan.
    let dark = STRAW.darker(0.32);
    let light = swatch::GOLD.darker(0.04);
    let tiers: [(f32, f32, f32, f32, Colour); 5] = [
        (0.100, 0.500, 0.200, 0.450, light),
        (0.260, 0.486, 0.360, 0.422, dark),
        (0.500, 0.417, 0.600, 0.317, light),
        (0.660, 0.340, 0.740, 0.250, dark),
        (0.780, 0.269, 0.860, 0.158, light),
    ];
    for (y_lo, r_lo, y_hi, r_hi, colour) in tiers {
        let tier = loft(&[fringe(b, y_lo, r_lo), ring(b, y_hi, r_hi, r_hi, SIDES)]);
        m.try_add_solid(budget, tier, colour, Look::Gouraud);
    }

    // The binding rope band, a ridge round the stack between the second and
    // third tiers.
    let rope = loft(&[
        ring(b, 0.395, 0.390, 0.390, SIDES),
        ring(b, 0.430, 0.445, 0.445, SIDES),
        ring(b, 0.465, 0.365, 0.365, SIDES),
    ]);
    m.try_add_solid(budget, rope, swatch::WOOD.darker(0.42), Look::Gouraud);

    // Straw tufts spilling out at the foot corners: two spikes fanned at each
    // diagonal, where they can reach past the stack's round foot.
    let size = b.size();
    let r = 0.045 * size[0];
    for (k, deg) in [45.0f32, 135.0, 225.0, 315.0]
        .into_iter()
        .flat_map(|d| [d - 12.0, d + 12.0])
        .enumerate()
    {
        let t = deg.to_radians();
        let (sin, cos) = t.sin_cos();
        let from = b.point_at([0.5 + 0.34 * cos, 0.10, 0.5 + 0.34 * sin]);
        let to = b.point_at([0.5 + 0.560 * cos, 0.030, 0.5 + 0.560 * sin]);
        let colour = if k % 2 == 0 {
            swatch::GOLD.darker(0.04)
        } else {
            STRAW.darker(0.32)
        };
        m.try_add_solid(budget, spike(from, to, r), colour, Look::Flat);
    }
}

#[cfg(test)]
mod tests {
    use crate::recipes::set_piece::SetPiece;
    use crate::testing::row_mesh;

    #[test]
    fn draws_nothing_less_at_its_budget_than_at_full() {
        let size = [0.74, 0.87, 0.66];
        let row = r#"{ kind = "haystack" }"#;
        let full = row_mesh::<SetPiece>(row, size, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(row, size, 0, 380).triangles.len(),
            full
        );
        assert!(full <= 380, "{full} triangles over the row budget");
    }
}
