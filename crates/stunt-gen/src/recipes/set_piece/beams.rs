//! Steel girders lying side by side, stacked when the box is tall (#3460).

use crate::prelude::*;
use crate::solid::SideShading;

/// A closed box between two shares, empty when the part is invalid.
fn block(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// A flange along `z` with chamfered long corners, full length in `z`.
fn flange(b: Box3, x0: f32, x1: f32, y0: f32, y1: f32) -> Solid {
    let cx = 0.055 * (x1 - x0);
    let cy = 0.32 * (y1 - y0);
    let outline = [
        [x0 + cx, y0],
        [x1 - cx, y0],
        [x1, y0 + cy],
        [x1, y1 - cy],
        [x1 - cx, y1],
        [x0 + cx, y1],
        [x0, y1 - cy],
        [x0, y0 + cy],
    ];
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[x, y]| {
            let p = b.point_at([x, y, 0.0]);
            [p[0], p[1]]
        })
        .collect();
    let z0 = b.point_at([0.0, 0.0, 0.0])[2];
    let z1 = b.point_at([0.0, 0.0, 1.0])[2];
    match Profile::poly(&points) {
        Ok(profile) => Solid::extrude(&profile, Axis::Z, z0..z1, Caps::Both).unwrap_or_default(),
        Err(_) => Solid::default(),
    }
}

/// A round bolt head along `x`, smooth sided, from `x_from` to `x_to` (shares).
fn bolt(b: Box3, y: f32, z: f32, x_from: f32, x_to: f32, r: f32) -> Solid {
    let ring = |x: f32| {
        let c = b.point_at([x, y, z]);
        (0..8u8)
            .map(|k| {
                let a = std::f32::consts::TAU * f32::from(k) / 8.0;
                let (sin, cos) = a.sin_cos();
                [c[0], c[1] + r * cos, c[2] + r * sin]
            })
            .collect::<Vec<[f32; 3]>>()
    };
    Solid::loft(&[ring(x_from), ring(x_to)], Caps::Both, SideShading::Smooth).unwrap_or_default()
}

/// One girder layer between shares `gy0..gy1`: two girders, or nothing.
struct Layer {
    gy0: f32,
    gy1: f32,
}

/// Builds into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let steel = swatch::GREY.darker(0.12);
    let rust = swatch::DARK_WOOD.darker(0.12);
    let timber = swatch::WOOD;
    let plate_ink = swatch::GREY.darker(0.38);
    let bolt_ink = swatch::CHROME.darker(0.08);
    let width = b.width();
    let two = b.height() / width.max(f32::MIN_POSITIVE) >= 0.45;
    let layers: &[Layer] = if two {
        &[
            Layer {
                gy0: 0.06,
                gy1: 0.46,
            },
            Layer {
                gy0: 0.59,
                gy1: 1.0,
            },
        ]
    } else {
        &[Layer {
            gy0: 0.14,
            gy1: 1.0,
        }]
    };
    let girders: [(f32, f32, f32); 2] = [(0.0, 0.47, -1.0), (0.53, 1.0, 1.0)]; // x0, x1, outer side
    let web_half = 0.022f32;

    // The girders first, so they stand even at the floor budget.
    for layer in layers {
        let ft = 0.17 * (layer.gy1 - layer.gy0);
        for &(x0, x1, _) in &girders {
            let cx = f32::midpoint(x0, x1);
            m.try_add_solid(
                budget,
                flange(b, x0, x1, layer.gy0, layer.gy0 + ft),
                steel,
                Look::Flat,
            );
            m.try_add_solid(
                budget,
                flange(b, x0, x1, layer.gy1 - ft, layer.gy1),
                steel.lighter(0.06),
                Look::Flat,
            );
            m.try_add_solid(
                budget,
                block(
                    b,
                    [cx - web_half, layer.gy0 + 0.3 * ft, 0.004],
                    [cx + web_half, layer.gy1 - 0.3 * ft, 0.996],
                ),
                rust,
                Look::Flat,
            );
        }
    }
    // Timber spacers under the lowest layer, and between layers when stacked.
    let spacer_rows: &[(f32, f32)] = if two {
        &[(0.0, 0.10), (0.435, 0.615)]
    } else {
        &[(0.0, 0.17)]
    };
    for &(sy0, sy1) in spacer_rows {
        for cz in [0.20f32, 0.80] {
            m.try_add_solid(
                budget,
                block(b, [0.06, sy0, cz - 0.035], [0.94, sy1, cz + 0.035]),
                timber.darker(0.08),
                Look::Flat,
            );
        }
    }
    // Stiffener ribs along both faces of every web, at mid-height.
    for layer in layers {
        let ft = 0.17 * (layer.gy1 - layer.gy0);
        let mid = f32::midpoint(layer.gy0, layer.gy1);
        let ry0 = mid - 0.25 * ft;
        let ry1 = mid + 0.25 * ft;
        for &(x0, x1, _) in &girders {
            let cx = f32::midpoint(x0, x1);
            let reach = 0.48 * (cx - x0);
            for &(rz0, rz1) in &[(0.24f32, 0.44f32), (0.46, 0.66)] {
                m.try_add_solid(
                    budget,
                    block(b, [cx - reach, ry0, rz0], [cx - 0.005, ry1, rz1]),
                    steel.darker(0.28),
                    Look::Flat,
                );
                m.try_add_solid(
                    budget,
                    block(b, [cx + 0.005, ry0, rz0], [cx + reach, ry1, rz1]),
                    steel.darker(0.28),
                    Look::Flat,
                );
            }
        }
    }
    // Bolt plates on the outer face of each web, near both ends, with round heads.
    let bolt_r = 0.017 * width;
    for layer in layers {
        let ft = 0.17 * (layer.gy1 - layer.gy0);
        let web_lo = layer.gy0 + ft;
        let web_hi = layer.gy1 - ft;
        let py0 = web_lo + 0.175 * (web_hi - web_lo);
        let py1 = web_lo + 0.825 * (web_hi - web_lo);
        for &(x0, x1, outer) in &girders {
            let cx = f32::midpoint(x0, x1);
            let (px0, px1, face) = if outer < 0.0 {
                (cx - web_half - 0.020, cx - 0.005, cx - web_half - 0.020)
            } else {
                (cx + 0.005, cx + web_half + 0.020, cx + web_half + 0.020)
            };
            let out = 0.028 * outer.signum();
            for &(pz0, pz1) in &[(0.045f32, 0.185f32), (0.815, 0.955)] {
                m.try_add_solid(
                    budget,
                    block(b, [px0, py0, pz0], [px1, py1, pz1]),
                    plate_ink,
                    Look::Flat,
                );
                for &by in &[py0 + 0.25 * (py1 - py0), py0 + 0.75 * (py1 - py0)] {
                    for &bz in &[pz0 + 0.035, pz1 - 0.035] {
                        m.try_add_solid(
                            budget,
                            bolt(b, by, bz, face - out * 0.35, face + out, bolt_r),
                            bolt_ink,
                            Look::Gouraud,
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use crate::prelude::*;
    use crate::testing::{row_mesh, smooth_corners_in};

    #[test]
    fn each_row_draws_the_same_at_its_budget_as_at_100_000() {
        for (size, budget) in [([1.07, 0.31, 2.44], 880u32), ([1.07, 0.62, 2.44], 1680)] {
            let full = row_mesh::<SetPiece>(r#"{ kind = "beams" }"#, size, 0, 100_000)
                .triangles
                .len();
            assert_eq!(
                row_mesh::<SetPiece>(r#"{ kind = "beams" }"#, size, 0, budget)
                    .triangles
                    .len(),
                full,
                "{size:?} at {budget}"
            );
            assert!(
                full <= usize::try_from(budget).unwrap_or(usize::MAX),
                "{size:?}: {full}"
            );
        }
    }

    #[test]
    fn the_bolt_heads_are_round_shaded_and_both_layers_stack() {
        let one = row_mesh::<SetPiece>(r#"{ kind = "beams" }"#, [1.07, 0.31, 2.44], 0, 880);
        assert!(
            !smooth_corners_in(&one, swatch::CHROME.darker(0.08)).is_empty(),
            "smooth bolt heads"
        );
        let two = row_mesh::<SetPiece>(r#"{ kind = "beams" }"#, [1.07, 0.62, 2.44], 0, 1680);
        assert!(
            two.triangles.len() > one.triangles.len(),
            "stacked row draws more"
        );
    }
}
