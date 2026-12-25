//! A saguaro cactus.

use core::f32::consts::{PI, TAU};

use crate::prelude::*;
use crate::solid::{SideShading, ball, dot, rod, unit};

/// The darker rib green.
const GREEN_DARK: Colour = Colour::hex(0x3f_6b_24);
/// The paler rib green.
const GREEN_LIGHT: Colour = Colour::hex(0x54_83_2f);
/// Ribs round a stem.
const RIBS: usize = 8;
/// A valley's radius, of a crest's.
const VALLEY: f32 = 0.84;

/// One cross-section of a stem: its centre and its radii in the bend plane and across it.
struct Station {
    centre: [f32; 3],
    in_plane: f32,
    across: f32,
}

/// Draws the cactus filling `bounds`.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    if width <= 0.0 || height <= 0.0 || depth <= 0.0 {
        return;
    }
    let floor = bounds.min()[1];
    let trunk_rx = 0.20 * width;
    let trunk_rz = 0.5 * depth;

    // 1. The ribbed trunk, domed at the top.
    let trunk: Vec<Station> = [(0.0, 1.0), (0.78, 1.0), (0.92, 0.72), (1.0, 0.16)]
        .into_iter()
        .map(|(yf, share)| Station {
            centre: bounds.point_at([0.5, yf, 0.5]),
            in_plane: trunk_rx * share,
            across: trunk_rz * share,
        })
        .collect();
    ribbed(&trunk, budget, m);

    // 2. The arms: out of the trunk, round a bent elbow, then up. The higher arm is on -x.
    let arm_r = 0.115 * width;
    let arm_rz = 0.34 * depth;
    for (sign, arm_y, tip_y) in [(-1.0f32, 0.58f32, 0.88f32), (1.0, 0.42, 0.72)] {
        let col_x = 0.5 + sign * 0.385;
        let arc_x = 0.13;
        let arc_y = arc_x * width / height;
        let dome_y = arm_r / height * 1.2;
        let at = |fx: f32, fy: f32, share: f32| Station {
            centre: bounds.point_at([fx, fy, 0.5]),
            in_plane: arm_r * share,
            across: arm_rz * share,
        };
        let stations = vec![
            at(0.5, arm_y, 1.0),
            at(col_x - sign * arc_x, arm_y, 1.0),
            at(
                col_x - sign * arc_x * (1.0 - core::f32::consts::FRAC_1_SQRT_2),
                arm_y + arc_y * (1.0 - core::f32::consts::FRAC_1_SQRT_2),
                1.0,
            ),
            at(col_x, arm_y + arc_y, 1.0),
            at(col_x, tip_y - dome_y, 0.9),
            at(col_x, tip_y, 0.16),
        ];
        ribbed(&stations, budget, m);
    }

    // A young third arm low on -x, short of the higher one's elbow.
    let low = |fx: f32, fy: f32, share: f32| Station {
        centre: bounds.point_at([fx, fy, 0.5]),
        in_plane: 0.8 * arm_r * share,
        across: arm_rz * share,
    };
    let bud = [
        low(0.5, 0.2, 1.0),
        low(0.3, 0.2, 1.0),
        low(0.22, 0.27, 1.0),
        low(0.22, 0.4, 0.3),
    ];
    ribbed(&bud, budget, m);

    // 3. A small white-and-yellow flower on the trunk top.
    let top = floor + height;
    let half_w = 0.11 * width;
    let half_h = 0.035 * height;
    m.try_add_solid(
        budget,
        ball(BallTier::Ring).fit(
            [-half_w, top - 2.0 * half_h, -half_w],
            [half_w, top, half_w],
        ),
        swatch::WHITE,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        rod([0.0, top - half_h, 0.0], [0.0, top, 0.0], 0.035 * width, 3),
        swatch::YELLOW,
        Look::Flat,
    );
}

/// Adds one ribbed stem along `stations`, its ribs in alternating greens.
fn ribbed(stations: &[Station], budget: &mut Budget, m: &mut Model) {
    // Sixteen corners: eight crests with the valleys between them drawn in.
    let points = 2 * RIBS;
    let step = TAU / points as f32;
    let rings: Vec<Vec<[f32; 3]>> = stations
        .iter()
        .enumerate()
        .map(|(s, station)| {
            let prev = stations.get(s.saturating_sub(1)).unwrap_or(station);
            let next = stations
                .get((s + 1).min(stations.len() - 1))
                .unwrap_or(station);
            let tangent = unit([
                next.centre[0] - prev.centre[0],
                next.centre[1] - prev.centre[1],
                0.0,
            ]);
            let normal = if dot(tangent, tangent) < 1e-12 {
                [1.0, 0.0, 0.0]
            } else {
                unit([-tangent[1], tangent[0], 0.0])
            };
            (0..points)
                .map(|k| {
                    let angle = PI / 2.0 + step * k as f32;
                    let share = if k % 2 == 0 { 1.0 } else { VALLEY };
                    let (sin, cos) = angle.sin_cos();
                    [
                        station.centre[0] + normal[0] * station.in_plane * share * cos,
                        station.centre[1] + normal[1] * station.in_plane * share * cos,
                        station.centre[2] + station.across * share * sin,
                    ]
                })
                .collect()
        })
        .collect();
    let solid = Solid::loft(&rings, Caps::Both, SideShading::Faceted).unwrap_or_default();
    // Paint in loft order: two triangles per side segment, then the two cap fans.
    let mut colours: Vec<[u8; 3]> = Vec::new();
    for _ in 0..stations.len().saturating_sub(1) {
        for k in 0..points {
            let colour = if (k / 2) % 2 == 0 {
                GREEN_DARK
            } else {
                GREEN_LIGHT
            };
            colours.push(colour.0);
            colours.push(colour.0);
        }
    }
    colours.resize(colours.len() + 2 * points.saturating_sub(2), GREEN_DARK.0);
    let faces = usize::try_from(solid.tris()).unwrap_or(usize::MAX);
    colours.truncate(faces);
    while colours.len() < faces {
        colours.push(GREEN_DARK.0);
    }
    let mut child = Model::new();
    child.add_painted(solid, colours, Look::Flat);
    m.try_add(budget, child);
}

#[cfg(test)]
mod tests {
    use crate::recipes::set_piece::SetPiece;
    use crate::testing::{assert_authored_fills, row_mesh};

    const ROW: &str = r#"{ kind = "saguaro" }"#;
    const SIZE: [f32; 3] = [0.36, 0.8, 0.08];

    #[test]
    fn the_saguaro_is_drawn_at_the_size_of_its_box() {
        assert_authored_fills::<SetPiece>(ROW, SIZE);
    }

    #[test]
    fn the_row_budget_draws_the_same_as_a_huge_budget() {
        let full = row_mesh::<SetPiece>(ROW, SIZE, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(ROW, SIZE, 0, 700).triangles.len(),
            full
        );
        assert!(full <= 700, "{full} triangles over the row budget");
    }

    #[test]
    fn the_minus_x_arm_stands_higher_than_the_plus_x_arm() {
        let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, 100_000);
        let (mut neg_top, mut pos_top) = (0.0f32, 0.0f32);
        for tri in mesh.triangles.iter().map(|(tri, _)| tri) {
            for p in tri {
                if p[0] < -0.12 {
                    neg_top = neg_top.max(p[1]);
                }
                if p[0] > 0.12 {
                    pos_top = pos_top.max(p[1]);
                }
            }
        }
        assert!(
            neg_top > pos_top + 0.05,
            "-x side reaches {neg_top}, +x side {pos_top}"
        );
    }

    #[test]
    fn both_rib_greens_are_drawn() {
        let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, 100_000);
        let dark = super::GREEN_DARK.0;
        let light = super::GREEN_LIGHT.0;
        let mut seen_dark = false;
        let mut seen_light = false;
        for colours in &mesh.corner_colours {
            for c in colours {
                seen_dark |= *c == dark;
                seen_light |= *c == light;
            }
        }
        assert!(seen_dark && seen_light, "both rib greens drawn");
    }
}
