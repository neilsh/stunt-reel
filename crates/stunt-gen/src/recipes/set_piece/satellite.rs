//! A satellite hanging upright facing `+z`: a gold-foil octagonal bus with a round instrument
//! front, a dish and antenna, solar panels above and below, instrument pods out to the sides
//! on truss rods, and thruster bells at the back. No panel reaches outside the box.

use crate::prelude::*;
use crate::solid::SideShading;

/// Gold foil on the bus: `GOLD` darker by 0.15.
const FOIL: Colour = Colour::rgb(201, 170, 105);
/// Paler foil on the bus's front plate: `GOLD` darker by 0.04.
const FOIL_LIGHT: Colour = Colour::rgb(227, 192, 119);
/// Darker foil strips on the bus's flanks: `GOLD` darker by 0.32.
const FOIL_DARK: Colour = Colour::rgb(160, 136, 84);
/// A solar cell: `DARK_BLUE` darker by 0.45.
const CELL: Colour = Colour::rgb(33, 61, 99);
/// Silver panel frames, rims and pod bodies: `CHROME` darker by 0.12.
const SILVER: Colour = Colour::rgb(150, 150, 150);
/// Dark metal for bells, housings and tanks.
const DARK_METAL: Colour = swatch::NAVY_GREY;
/// Dark glass on the instrument face and pod windows.
const GLASS_DARK: Colour = swatch::GLASS;

/// A box between two share corners, empty when they cannot be built.
fn slab(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// A closed loft through `rings`, shaded smooth.
fn smooth(rings: &[Vec<[f32; 3]>]) -> Solid {
    Solid::loft(rings, Caps::Both, SideShading::Smooth).unwrap_or_default()
}

/// A ring about `z` at depth share `z`, `r` metres round the share centre.
fn ring_z(b: Box3, cx: f32, cy: f32, r: f32, z: f32, sides: usize) -> Vec<[f32; 3]> {
    (0..sides)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / sides as f32;
            b.point_at([
                cx + r * a.cos() / b.width(),
                cy + r * a.sin() / b.height(),
                z,
            ])
        })
        .collect()
}

/// A smooth tube of radius `r` metres between two share points, capped at both ends.
fn tube(b: Box3, a: [f32; 3], c: [f32; 3], r: f32, sides: usize) -> Solid {
    let (p, q) = (b.point_at(a), b.point_at(c));
    let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2])
        .sqrt()
        .max(f32::EPSILON);
    let w = d.map(|v| v / len);
    let up = if w[1].abs() > 0.98 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = [
        w[1] * up[2] - w[2] * up[1],
        w[2] * up[0] - w[0] * up[2],
        w[0] * up[1] - w[1] * up[0],
    ];
    let ul = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2])
        .sqrt()
        .max(f32::EPSILON);
    let u = u.map(|v| v / ul);
    let v = [
        w[1] * u[2] - w[2] * u[1],
        w[2] * u[0] - w[0] * u[2],
        w[0] * u[1] - w[1] * u[0],
    ];
    let ring = |centre: [f32; 3]| {
        (0..sides)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / sides as f32;
                let (s, co) = a.sin_cos();
                [
                    centre[0] + r * (co * u[0] + s * v[0]),
                    centre[1] + r * (co * u[1] + s * v[1]),
                    centre[2] + r * (co * u[2] + s * v[2]),
                ]
            })
            .collect::<Vec<_>>()
    };
    smooth(&[ring(p), ring(q)])
}

/// Builds the satellite into `m`, in budget order: the pieces that fill the box come first.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = b.height();
    let rod_r = 0.016 * h;
    // The gold-foil octagonal bus, its back face toward `z` share 0.22.
    let outline = [
        [0.405, 0.270],
        [0.595, 0.270],
        [0.640, 0.360],
        [0.640, 0.640],
        [0.595, 0.730],
        [0.405, 0.730],
        [0.360, 0.640],
        [0.360, 0.360],
    ];
    if let Some(bus) = Solid::plate(b, Axis::Z, &outline, [0.22, 0.72]) {
        m.try_add_solid(budget, bus, FOIL, Look::Flat);
    }
    // The solar panel frames, reaching the top and bottom of the box.
    m.try_add_solid(
        budget,
        slab(b, [0.29, 0.835, 0.38], [0.71, 1.00, 0.62]),
        SILVER,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.29, 0.00, 0.38], [0.71, 0.165, 0.62]),
        SILVER,
        Look::Flat,
    );
    // Pod end caps, reaching the left and right of the box.
    let pod_r = 0.15 * h;
    let ey = pod_r * 0.35 / h;
    let ez = pod_r * 0.35 / b.length();
    m.try_add_solid(
        budget,
        slab(b, [0.0, 0.5 - ey, 0.47 - ez], [0.045, 0.5 + ey, 0.47 + ez]),
        SILVER,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        slab(b, [0.955, 0.5 - ey, 0.47 - ez], [1.0, 0.5 + ey, 0.47 + ez]),
        SILVER,
        Look::Flat,
    );
    // The central thruster cone at the back, its tip on the back face of the box.
    let bell = 0.08 * h;
    m.try_add_solid(
        budget,
        smooth(&[
            ring_z(b, 0.5, 0.5, bell, 0.24, 8),
            ring_z(b, 0.5, 0.5, bell * 0.38, 0.0, 8),
        ]),
        DARK_METAL,
        Look::Gouraud,
    );
    // The round instrument housing on the front, then the dish feed rod reaching `z` share 1.
    // Together with the pieces above these fill the box within the floor budget.
    let disc_r = 0.160 * h;
    m.try_add_solid(
        budget,
        smooth(&[
            ring_z(b, 0.5, 0.47, disc_r, 0.64, 10),
            ring_z(b, 0.5, 0.47, disc_r, 0.88, 10),
        ]),
        SILVER,
        Look::Gouraud,
    );
    m.try_add_solid(
        budget,
        tube(b, [0.5, 0.72, 0.68], [0.5, 0.72, 1.0], rod_r * 0.8, 6),
        FOIL_DARK,
        Look::Gouraud,
    );
    // Panel booms, cells, the foil dress, pods and truss, the dish, bells and small detail.
    booms(b, budget, m, rod_r);
    panels(b, budget, m);
    foil(b, budget, m);
    pods(b, budget, m, pod_r, rod_r);
    front(b, budget, m, disc_r);
    thrusters(b, budget, m, bell);
    m.ground(GroundKind::Plain, |c| c == CELL.0);
}

/// Adds the paired square booms joining the bus to each panel.
fn booms(b: Box3, budget: &mut Budget, m: &mut Model, rod_r: f32) {
    let half_x = rod_r / b.width();
    let half_z = rod_r / b.length();
    for cx in [0.42f32, 0.58] {
        for (y0, y1) in [(0.70, 0.86), (0.14, 0.30)] {
            m.try_add_solid(
                budget,
                slab(
                    b,
                    [cx - half_x, y0, 0.5 - half_z],
                    [cx + half_x, y1, 0.5 + half_z],
                ),
                SILVER.darker(0.15),
                Look::Flat,
            );
        }
    }
}

/// Adds the dark cells gridded on the front and back of each panel frame.
fn panels(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut cells = Model::new();
    for (y0, y1) in [(0.845f32, 0.990f32), (0.010, 0.155)] {
        for row in 0..2u8 {
            let ry0 = y0 + f32::from(row) * (y1 - y0) / 2.0 + 0.006;
            let ry1 = y0 + f32::from(row + 1) * (y1 - y0) / 2.0 - 0.006;
            for col in 0..4u8 {
                let cx0 = 0.305 + f32::from(col) * 0.09875;
                let cx1 = cx0 + 0.0875;
                cells.add(
                    slab(b, [cx0, ry0, 0.610], [cx1, ry1, 0.655]),
                    CELL,
                    Look::Flat,
                );
                cells.add(
                    slab(b, [cx0, ry0, 0.345], [cx1, ry1, 0.390]),
                    CELL,
                    Look::Flat,
                );
            }
        }
    }
    m.try_add(budget, cells);
}

/// Adds the paler foil plate on the front and darker strips on the bus flanks.
fn foil(b: Box3, budget: &mut Budget, m: &mut Model) {
    let front = [
        [0.415, 0.290],
        [0.585, 0.290],
        [0.620, 0.375],
        [0.620, 0.625],
        [0.585, 0.710],
        [0.415, 0.710],
        [0.380, 0.625],
        [0.380, 0.375],
    ];
    if let Some(plate) = Solid::plate(b, Axis::Z, &front, [0.70, 0.755]) {
        m.try_add_solid(budget, plate, FOIL_LIGHT, Look::Flat);
    }
    for (x0, x1) in [(0.353f32, 0.365f32), (0.635, 0.647)] {
        m.try_add_solid(
            budget,
            slab(b, [x0, 0.38, 0.30], [x1, 0.62, 0.64]),
            FOIL_DARK,
            Look::Flat,
        );
    }
}

/// Adds the two cone pods, apex back, on their truss rods, each with a dark front lens
/// painted on the cone's front cap.
fn pods(b: Box3, budget: &mut Budget, m: &mut Model, pod_r: f32, rod_r: f32) {
    let cx = pod_r / b.width();
    for centre in [cx, 1.0 - cx] {
        let rings: Vec<_> = [(0.16f32, 0.30f32), (0.34, 0.78), (0.56, 1.0), (0.68, 0.84)]
            .iter()
            .map(|&(z, s)| ring_z(b, centre, 0.5, pod_r * s, z, 14))
            .collect();
        let mut pod = Model::new();
        pod.add(smooth(&rings), SILVER, Look::Gouraud);
        let c = b.point_at([centre, 0.5, 0.68]);
        let frame = FaceFrame {
            o: [c[0] - pod_r, c[1] - pod_r, c[2]],
            u: [2.0 * pod_r, 0.0, 0.0],
            v: [0.0, 2.0 * pod_r, 0.0],
        };
        let ring: Vec<[f32; 2]> = (0..12)
            .map(|k| {
                let angle = std::f32::consts::TAU * k as f32 / 12.0;
                let (sin, cos) = angle.sin_cos();
                [0.5 + 0.19 * cos, 0.5 + 0.19 * sin]
            })
            .collect();
        pod.try_decal(&mut Budget(u32::MAX), &frame, 0.002, &ring, GLASS_DARK);
        m.try_add(budget, pod);
    }
    for (bx, px) in [(0.36f32, cx + 0.02), (0.64, 1.0 - cx - 0.02)] {
        m.try_add_solid(
            budget,
            tube(b, [bx, 0.5, 0.42], [px, 0.5, 0.42], rod_r, 6),
            DARK_METAL,
            Look::Gouraud,
        );
        m.try_add_solid(
            budget,
            tube(b, [bx, 0.63, 0.42], [px, 0.55, 0.42], rod_r * 0.85, 6),
            SILVER.darker(0.15),
            Look::Gouraud,
        );
        m.try_add_solid(
            budget,
            tube(b, [bx, 0.37, 0.42], [px, 0.45, 0.42], rod_r * 0.85, 6),
            SILVER.darker(0.15),
            Look::Gouraud,
        );
    }
}

/// Adds the instrument face, its sensors and the dish above the bus on its feed rod.
fn front(b: Box3, budget: &mut Budget, m: &mut Model, disc_r: f32) {
    let h = b.height();
    // The dark instrument face proud of the silver housing, ringed by a silver band.
    m.try_add_solid(
        budget,
        smooth(&[
            ring_z(b, 0.5, 0.47, disc_r * 0.80, 0.84, 12),
            ring_z(b, 0.5, 0.47, disc_r * 0.80, 0.935, 12),
        ]),
        GLASS_DARK,
        Look::Gouraud,
    );
    m.try_add_solid(
        budget,
        smooth(&[
            ring_z(b, 0.5, 0.47, disc_r * 1.07, 0.84, 12),
            ring_z(b, 0.5, 0.47, disc_r * 1.07, 0.90, 12),
        ]),
        SILVER.darker(0.05),
        Look::Gouraud,
    );
    // Two small round sensors on the face and its gold hub, clear of the dish above.
    for (sx, sy) in [(0.44f32, 0.40f32), (0.56, 0.40)] {
        m.try_add_solid(
            budget,
            smooth(&[
                ring_z(b, sx, sy, 0.028 * h, 0.92, 12),
                ring_z(b, sx, sy, 0.028 * h, 0.985, 12),
            ]),
            CELL,
            Look::Gouraud,
        );
    }
    m.try_add_solid(
        budget,
        smooth(&[
            ring_z(b, 0.5, 0.47, 0.032 * h, 0.93, 12),
            ring_z(b, 0.5, 0.47, 0.032 * h, 0.99, 12),
        ]),
        FOIL,
        Look::Gouraud,
    );
    // The dish: a shallow pale cone above the bus, its feed rod already reaching `z` share 1.
    let dish_r = 0.070 * h;
    m.try_add_solid(
        budget,
        smooth(&[
            ring_z(b, 0.5, 0.72, dish_r * 0.18, 0.68, 12),
            ring_z(b, 0.5, 0.72, dish_r * 0.55, 0.82, 12),
            ring_z(b, 0.5, 0.72, dish_r, 0.94, 12),
        ]),
        swatch::WHITE.darker(0.08),
        Look::Gouraud,
    );
}

/// Adds the four corner thruster cones round the central one, tapering back.
fn thrusters(b: Box3, budget: &mut Budget, m: &mut Model, bell: f32) {
    for (cx, cy) in [(0.44f32, 0.41f32), (0.56, 0.41), (0.44, 0.59), (0.56, 0.59)] {
        let r = bell * 0.55;
        m.try_add_solid(
            budget,
            smooth(&[
                ring_z(b, cx, cy, r, 0.24, 10),
                ring_z(b, cx, cy, r * 0.42, 0.02, 10),
            ]),
            DARK_METAL,
            Look::Gouraud,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use crate::recipe::Recipe as _;
    use crate::testing::row_mesh;

    const ROW: &str = r#"{ kind = "satellite" }"#;
    /// The satellite row's own box.
    const SIZE: [f32; 3] = [3.0, 2.0, 0.62];

    #[test]
    fn nothing_is_dropped_at_the_rows_own_budget() {
        let full = row_mesh::<SetPiece>(ROW, SIZE, 0, 100_000).triangles.len();
        assert_eq!(
            row_mesh::<SetPiece>(ROW, SIZE, 0, 2000).triangles.len(),
            full
        );
    }

    #[test]
    fn the_floor_budget_already_fills_the_box() {
        let mesh = row_mesh::<SetPiece>(ROW, SIZE, 0, SetPiece::FLOOR);
        for axis in 0..3 {
            let mut lo = f32::INFINITY;
            let mut hi = f32::NEG_INFINITY;
            for (corners, _) in &mesh.triangles {
                for corner in corners {
                    lo = lo.min(corner[axis]);
                    hi = hi.max(corner[axis]);
                }
            }
            assert!(
                ((hi - lo) - SIZE[axis]).abs() <= SIZE[axis] * 0.01,
                "axis {axis} fills {} of {}",
                hi - lo,
                SIZE[axis]
            );
        }
    }
}
