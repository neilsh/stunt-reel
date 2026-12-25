//! The radio mast (#3464).

use core::f32::consts::TAU;

use super::{ribbon, skin};
use crate::prelude::*;
use crate::solid::{facing, rod, unit};

/// Builds it into `m`, filling `b`, within `budget`.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    /// Height share where the legs end and the spire begins.
    const LEG_TOP: f32 = 0.84;
    /// Height share where the spire ends and the beacon begins.
    const SPIRE_TOP: f32 = 0.975;
    /// A leg's half-width, as a share of the box width (about 0.10 m on the row's box).
    const LEG_HALF: f32 = 0.028;
    /// The top triangle: the feet triangle scaled about the box centre by this.
    const TOP_SCALE: f32 = 0.28;
    /// A brace ribbon's half-width, as a share of the box width.
    const BRACE_HALF: f32 = 0.011;
    /// The spire's radius, as a share of the box width.
    const SPIRE_R: f32 = 0.007;
    /// The beacon's equatorial radius, as a share of the box width.
    const BEACON_R: f32 = 0.038;
    /// A dish's radius, as a share of the box width (about 0.50 m, 1.0 m across, on the row's box).
    const DISH_R: f32 = 0.139;
    /// A dish cone's depth, apex out from its back, as a share of the box width (about 0.25 m).
    const DISH_DEPTH: f32 = 0.069;
    /// The service rim's half-width, as a share of the box width.
    const RIM_HALF: f32 = 0.018;
    /// How far out of a leg centre the service rim stands, as a share of the box width.
    const RIM_OUT: f32 = 0.04;
    /// A sector panel's half-width, as a share of the box width (about 0.25 m on the row's box).
    const PANEL_HALF_W: f32 = 0.035;
    /// A sector panel's half-height, as a share of the box height (about 1.6 m on the row's box).
    const PANEL_HALF_H: f32 = 0.04;
    /// How far out of a leg centre a sector panel stands, as a share of the box width.
    const PANEL_OUT: f32 = 0.036;
    /// Height share of the sector panels' middles, near the top of the upper band.
    const PANEL_Y: f32 = 0.76;

    let width = b.width();
    let length = b.length();
    let half = LEG_HALF * width;
    let bands = [swatch::RED, swatch::WHITE, swatch::RED];

    // The three feet, at box shares (0, 0), (1, 0) and (0.5, 1): together they reach
    // all four sides of the box. `rel` is each foot from the box centre, `dirs` its
    // outward unit direction.
    let feet: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]];
    let rel: [[f32; 2]; 3] = feet.map(|[sx, sz]| [(sx - 0.5) * width, (sz - 0.5) * length]);
    let dirs: [[f32; 2]; 3] = rel.map(|[dx, dz]| {
        let n = dx.hypot(dz);
        [dx / n, dz / n]
    });
    let axis = b.point_at([0.5, 0.0, 0.5]);
    // Foot centres are pulled in by a leg half-width along `dirs`, so each tube's
    // outward corner lands exactly on its box corner or side.
    let bottom: [[f32; 2]; 3] = core::array::from_fn(|k| {
        [
            axis[0] + rel[k][0] - dirs[k][0] * half,
            axis[2] + rel[k][1] - dirs[k][1] * half,
        ]
    });
    let top: [[f32; 2]; 3] =
        rel.map(|[dx, dz]| [axis[0] + dx * TOP_SCALE, axis[2] + dz * TOP_SCALE]);

    // Leg centres at height share `y`, easing from the feet triangle to the top one.
    let legs = |y: f32| -> [[f32; 3]; 3] {
        let t = (y / LEG_TOP).clamp(0.0, 1.0);
        // Ease the taper: near-straight low down, converging faster near the top.
        let t = t * t * (3.0 - 2.0 * t);
        let c = b.point_at([0.5, y, 0.5]);
        core::array::from_fn(|k| {
            [
                bottom[k][0] + (top[k][0] - bottom[k][0]) * t,
                c[1],
                bottom[k][1] + (top[k][1] - bottom[k][1]) * t,
            ]
        })
    };
    // The horizontal direction out of face `k` of the triangle of centres.
    let face_normal = |centres: [[f32; 3]; 3], k: usize| -> [f32; 3] {
        let mid = midpoint(centres[k], centres[(k + 1) % 3]);
        let cent = [0, 1, 2].map(|i| (centres[0][i] + centres[1][i] + centres[2][i]) / 3.0);
        unit([mid[0] - cent[0], 0.0, mid[2] - cent[2]])
    };

    // 1. Three legs in three bands: open triangular tubes, 6 triangles a segment.
    for (band, &colour) in bands.iter().enumerate() {
        let (y0, y1) = (
            band as f32 * LEG_TOP / 3.0,
            (band as f32 + 1.0) * LEG_TOP / 3.0,
        );
        let (low, high) = (legs(y0), legs(y1));
        for k in 0..3 {
            let tube = skin(
                tri_ring(low[k], dirs[k], half),
                tri_ring(high[k], dirs[k], half),
                along3(low[k], high[k], 0.5),
            );
            m.try_add_solid(budget, tube, colour, Look::Flat);
        }
    }

    // 2. The antenna spire from the middle of the leg tops, up to `SPIRE_TOP`.
    let leg_tops = legs(LEG_TOP);
    let top_centre = [0, 1, 2].map(|i| (leg_tops[0][i] + leg_tops[1][i] + leg_tops[2][i]) / 3.0);
    let spire_top = [
        top_centre[0],
        b.point_at([0.5, SPIRE_TOP, 0.5])[1],
        top_centre[2],
    ];
    m.try_add_solid(
        budget,
        rod(
            [top_centre[0], leg_tops[0][1], top_centre[2]],
            spire_top,
            SPIRE_R * width,
            3,
        ),
        swatch::RED,
        Look::Flat,
    );

    // 3. The beacon on the tip, reaching exactly the box top, and its lamp.
    let tip = [top_centre[0], b.point_at([0.5, 1.0, 0.5])[1], top_centre[2]];
    let beacon = octahedron(spire_top, tip, BEACON_R * width);
    if m.try_add_solid(budget, beacon, swatch::SIGNAL_ORANGE, Look::Flat) {
        let centre = midpoint(spire_top, tip);
        m.lamp(centre, 215);
    }

    // 4. An X of bracing on each of the three faces in each band, in the band's colour.
    for (band, &colour) in bands.iter().enumerate() {
        let (y0, y1) = (
            band as f32 * LEG_TOP / 3.0,
            (band as f32 + 1.0) * LEG_TOP / 3.0,
        );
        // The lowest braces start a brace's half-width up, so their corners stay above the floor.
        let (low, high) = (legs(y0.max(0.0011)), legs(y1));
        for k in 0..3 {
            let next = (k + 1) % 3;
            for (a, c) in [(low[k], high[next]), (low[next], high[k])] {
                m.try_add_solid(
                    budget,
                    ribbon(a, c, face_normal(low, k), BRACE_HALF * width),
                    colour,
                    Look::Flat,
                );
            }
        }
    }

    // 5. The triangular service rim: three grey bars just outside the legs, at the
    // top of the middle band, 4 triangles each.
    let rim_y = 2.0 * LEG_TOP / 3.0;
    let rim_out = RIM_OUT * width;
    let rim_centres = legs(rim_y);
    let rim_corners: [[f32; 3]; 3] = core::array::from_fn(|k| {
        let leg = rim_centres[k];
        [
            leg[0] + dirs[k][0] * rim_out,
            leg[1],
            leg[2] + dirs[k][1] * rim_out,
        ]
    });
    for k in 0..3 {
        m.try_add_solid(
            budget,
            ribbon(
                rim_corners[k],
                rim_corners[(k + 1) % 3],
                face_normal(rim_centres, k),
                RIM_HALF * width,
            ),
            swatch::GREY,
            Look::Flat,
        );
    }

    // 6. Three sector antenna panels, one just outside each leg near the top of
    // the upper band: two-sided quads, 4 triangles each.
    let panel_out = PANEL_OUT * width;
    let (panel_hw, panel_hh) = (PANEL_HALF_W * width, PANEL_HALF_H * b.height());
    for (k, &dir) in dirs.iter().enumerate() {
        let leg = legs(PANEL_Y)[k];
        let out = [dir[0], 0.0, dir[1]];
        let tangent = [-dir[1], 0.0, dir[0]];
        let centre = [
            leg[0] + out[0] * panel_out,
            leg[1],
            leg[2] + out[2] * panel_out,
        ];
        let ring: [[f32; 3]; 4] =
            [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[tw, th]| {
                [
                    centre[0] + tangent[0] * tw * panel_hw,
                    centre[1] + th * panel_hh,
                    centre[2] + tangent[2] * tw * panel_hw,
                ]
            });
        m.try_add_solid(
            budget,
            facing(&ring, out).two_sided(),
            swatch::ROAD_DASH,
            Look::Flat,
        );
    }

    // 7. Two dishes, each touching a leg, in the upper and middle bands.
    let r = DISH_R * width;
    let off = BRACE_HALF * width;
    dish(
        m,
        budget,
        legs(0.64)[1],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        r,
        off,
        DISH_DEPTH * width,
    );
    dish(
        m,
        budget,
        legs(0.42)[2],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        r,
        off,
        DISH_DEPTH * width,
    );

    // 8. A horizontal tie triangle across the legs at the top of the bottom band:
    // three grey bars joining the leg centres, 4 triangles each.
    let tie = legs(LEG_TOP / 3.0);
    for k in 0..3 {
        m.try_add_solid(
            budget,
            ribbon(
                tie[k],
                tie[(k + 1) % 3],
                face_normal(tie, k),
                RIM_HALF * width,
            ),
            swatch::GREY,
            Look::Flat,
        );
    }
}

/// `a` moved toward `c` by `k` of the way.
fn along3(a: [f32; 3], c: [f32; 3], k: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (c[i] - a[i]) * k)
}

/// The midpoint of `a` and `c`.
fn midpoint(a: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    along3(a, c, 0.5)
}

/// A level triangular ring of radius `half` about `c`, one corner pointing outward
/// along the unit direction `dir`.
fn tri_ring(c: [f32; 3], dir: [f32; 2], half: f32) -> [[f32; 3]; 3] {
    let base = dir[1].atan2(dir[0]);
    core::array::from_fn(|k| {
        let a = base + TAU * k as f32 / 3.0;
        [c[0] + half * a.cos(), c[1], c[2] + half * a.sin()]
    })
}

/// An octahedron from `bottom` to `top` with equatorial radius `r`: 8 triangles.
fn octahedron(bottom: [f32; 3], top: [f32; 3], r: f32) -> Solid {
    let centre = midpoint(bottom, top);
    let eq = [
        [centre[0] + r, centre[1], centre[2]],
        [centre[0], centre[1], centre[2] + r],
        [centre[0] - r, centre[1], centre[2]],
        [centre[0], centre[1], centre[2] - r],
    ];
    let mut out = Solid::default();
    for k in 0..4 {
        let next = (k + 1) % 4;
        let (p, q) = (eq[k], eq[next]);
        let up_mid = midpoint(midpoint(top, p), q);
        out.append(facing(
            &[top, p, q],
            [0, 1, 2].map(|i| up_mid[i] - centre[i]),
        ));
        let down_mid = midpoint(midpoint(bottom, p), q);
        out.append(facing(
            &[bottom, q, p],
            [0, 1, 2].map(|i| down_mid[i] - centre[i]),
        ));
    }
    out
}

/// A shallow cone dish of radius `r` beside the leg at `leg`, touching it: its
/// flat hexagonal back lies `off` metres out of the leg along the facing
/// direction, one corner pointing at the leg along `to_leg`, and its apex stands
/// `depth` metres out along that direction. A closed solid of 10 triangles: six
/// cone facets alternating white and a shade darker, so the facets read, and the
/// white back. Every face is wound outward, its `facing` out argument a direction
/// from the solid's centre.
#[expect(
    clippy::too_many_arguments,
    reason = "the leg, its two directions, and the dish's radius, offset and depth are independent"
)]
fn dish(
    m: &mut Model,
    budget: &mut Budget,
    leg: [f32; 3],
    to_leg: [f32; 3],
    facing_dir: [f32; 3],
    r: f32,
    off: f32,
    depth: f32,
) {
    let centre = [
        leg[0] - to_leg[0] * r * 0.75 + facing_dir[0] * off,
        leg[1],
        leg[2] - to_leg[2] * r * 0.75 + facing_dir[2] * off,
    ];
    let apex = [0, 1, 2].map(|i| centre[i] + facing_dir[i] * depth);
    let solid_centre = midpoint(centre, apex);
    let ring: Vec<[f32; 3]> = (0..6)
        .map(|k| {
            let a = TAU * k as f32 / 6.0;
            let (s, c) = a.sin_cos();
            [
                centre[0] + r * c * to_leg[0],
                centre[1] + r * s,
                centre[2] + r * c * to_leg[2],
            ]
        })
        .collect();
    let dark = swatch::WHITE.darker(0.15);
    let mut solid = Solid::default();
    let mut colours: Vec<Colour> = Vec::new();
    for k in 0..6 {
        let mid = midpoint(midpoint(apex, ring[k]), ring[(k + 1) % 6]);
        let out = [0, 1, 2].map(|i| mid[i] - solid_centre[i]);
        solid.append(facing(&[apex, ring[k], ring[(k + 1) % 6]], out));
        colours.push(if k % 2 == 0 { swatch::WHITE } else { dark });
    }
    solid.append(facing(&ring, facing_dir.map(|x| -x)));
    colours.extend([swatch::WHITE; 4]);
    let mut child = Model::new();
    child.add_painted(
        solid,
        colours.into_iter().map(Into::into).collect(),
        Look::Flat,
    );
    m.try_add(budget, child);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use stunt_core::world::OpenModelMesh;

    const SIZE: [f32; 3] = [3.6, 20.0, 3.6];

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
    fn verts(mesh: &OpenModelMesh) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .flat_map(|(t, _)| *t)
            .collect::<Vec<_>>()
    }

    #[test]
    fn legs_reach_all_four_sides_at_the_floor() {
        let mesh = mesh(200);
        let floor: Vec<[f32; 3]> = verts(&mesh)
            .into_iter()
            .filter(|p| p[1].abs() < 1e-4)
            .collect();
        assert!(!floor.is_empty(), "nothing at the floor");
        let edge = |axis: usize, pick: fn(f32, f32) -> f32| {
            floor
                .iter()
                .map(|p| p[axis])
                .reduce(pick)
                .expect("a corner")
        };
        let half = SIZE[0] / 2.0;
        assert!((edge(0, f32::min) + half).abs() < 0.01, "-x side");
        assert!((edge(0, f32::max) - half).abs() < 0.01, "+x side");
        assert!((edge(2, f32::min) + half).abs() < 0.01, "-z side");
        assert!((edge(2, f32::max) - half).abs() < 0.01, "+z side");
    }

    #[test]
    fn the_mesh_tops_out_at_the_box_top() {
        for budget in [120, 200] {
            let mesh = mesh(budget);
            let top = verts(&mesh).iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            assert!((top - SIZE[1]).abs() < 1e-3, "budget {budget}: top {top}");
        }
    }

    #[test]
    fn there_is_a_lamp_at_the_tip() {
        let mesh = mesh(200);
        assert!(
            mesh.lamps.iter().any(|&(_, index)| index == 215),
            "no lamp: {:?}",
            mesh.lamps
        );
    }

    #[test]
    fn bands_are_red_at_the_bottom_and_white_in_the_middle() {
        let mesh = mesh(200);
        let has = |colour: Colour, lo: f32, hi: f32| {
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((t, _), c)| {
                    let y = (t[0][1] + t[1][1] + t[2][1]) / 3.0 / SIZE[1];
                    c[0] == colour.0 && (lo..hi).contains(&y)
                })
        };
        assert!(has(swatch::RED, 0.0, 0.28), "no red in the bottom band");
        assert!(
            has(swatch::WHITE, 0.28, 0.56),
            "no white in the middle band"
        );
    }

    #[test]
    fn a_grey_rim_rings_the_mast_at_the_middle_bands_top() {
        let mesh = mesh(200);
        let rim_y = 2.0 * 0.84 / 3.0 * SIZE[1];
        let rim: Vec<_> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|((t, _), c)| {
                c[0] == swatch::GREY.0 && ((t[0][1] + t[1][1] + t[2][1]) / 3.0 - rim_y).abs() < 0.2
            })
            .flat_map(|((t, _), _)| *t)
            .collect::<Vec<_>>();
        assert!(!rim.is_empty(), "no grey rim at the middle band's top");
        let span = |axis: usize| {
            let lo = rim.iter().map(|p| p[axis]).fold(f32::MAX, f32::min);
            let hi = rim.iter().map(|p| p[axis]).fold(f32::MIN, f32::max);
            hi - lo
        };
        assert!(
            span(0) > 1.0 && span(2) > 1.0,
            "the rim does not ring the mast"
        );
    }

    #[test]
    fn sector_panels_stand_at_each_leg_near_the_top() {
        let mesh = mesh(200);
        let panels: Vec<_> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, c)| c[0] == swatch::ROAD_DASH.0)
            .collect();
        assert_eq!(panels.len(), 12, "three panels of four triangles");
        for ((t, _), _) in &panels {
            let y = (t[0][1] + t[1][1] + t[2][1]) / 3.0 / SIZE[1];
            assert!((0.68..0.84).contains(&y), "a panel is off the upper band");
        }
    }

    #[test]
    fn dishes_are_shaded_cones() {
        let mesh = mesh(200);
        let dark = swatch::WHITE.darker(0.15);
        let facets = mesh
            .corner_colours
            .iter()
            .filter(|c| c[0] == dark.0)
            .count();
        assert_eq!(
            facets, 6,
            "three darker cone facets on each of the two dishes"
        );
    }

    #[test]
    fn budget_200_draws_what_a_large_budget_draws() {
        let at_row = mesh(200).triangles.len();
        let whole = mesh(100_000).triangles.len();
        assert_eq!(at_row, whole, "a piece is dropped at budget 200");
        assert_eq!(at_row, 198);
    }
}
