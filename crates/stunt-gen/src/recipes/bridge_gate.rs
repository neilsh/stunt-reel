//! The `bridge` recipe's `gate_arch`: a stone gatehouse with a pointed passage along `z` and battlements.

use crate::prelude::*;
use crate::recipes::bridge::SEAT;

/// Stone of the main walls.
const STONE: Colour = Colour::rgb(128, 128, 132);
/// Lighter stone of the string course, buttress caps and parapet trim.
const STONE_LIGHT: Colour = Colour::rgb(162, 162, 168);
/// Darker stone of the plinth and alternating arch stones.
const STONE_DARK: Colour = Colour::rgb(94, 94, 100);
/// Pale arch-ring stones.
const ARCH_PALE: Colour = Colour::rgb(186, 186, 192);
/// Near-black of the arrow slits.
const SLIT: Colour = Colour::rgb(30, 30, 32);

/// Passage half-width as a share of the box width (5.2 m on the nominal 8 m box).
const PASSAGE_HW_SHARE: f32 = 0.325;
/// Springing height as a share of the box height (3.4 m nominal).
const SPRING_SHARE: f32 = 3.4 / 12.75;
/// Arch apex as a share of the box height (5.4 m nominal).
const APEX_SHARE: f32 = 5.4 / 12.75;
/// Merlon height as a share of the box height; merlon tops sit on the box top.
const MERLON_H_SHARE: f32 = 0.09;
/// Main wall front/back inset from the box faces, as a share of the depth.
const FACE_INSET_SHARE: f32 = 0.06;
/// Merlon depth as a share of the box depth, at the front and back faces.
const MERLON_D_SHARE: f32 = 0.17;
/// How far a decorative piece embeds into the wall behind it, share of the depth.
const EMBED_SHARE: f32 = 0.05;
/// Arch point offsets: `[x share of the half-width, y share of the rise]` per side.
const ARCH_PTS: [[f32; 2]; 3] = [[0.78, 0.38], [0.42, 0.72], [0.0, 1.0]];

/// A solid extruded along `z` from a profile of `[x, y]` points, when it builds.
fn extruded(points: &[[f32; 2]], z_lo: f32, z_hi: f32) -> Option<Solid> {
    let profile = Profile::poly(points).ok()?;
    Solid::extrude(&profile, Axis::Z, z_lo..z_hi, Caps::Both).ok()
}

/// A closed box from `lo` to `hi`, when they make a box.
fn boxed(lo: [f32; 3], hi: [f32; 3]) -> Option<Solid> {
    Box3::try_new(lo, hi).ok().map(Solid::box_)
}

/// Adds `solid` in `colour` to `child` when it exists and has volume.
fn add(child: &mut Model, solid: Option<Solid>, colour: Colour) {
    if let Some(solid) = solid.filter(|s| s.tris() > 0) {
        child.add(solid, colour, Look::Flat);
    }
}

/// One arch-ring stone: the quad shrunk a little toward its middle, extruded along `z`.
fn arch_stone(quad: [[f32; 2]; 4], z_lo: f32, z_hi: f32) -> Option<Solid> {
    let mid = quad
        .iter()
        .fold([0.0, 0.0], |[x, y], p| [x + p[0] / 4.0, y + p[1] / 4.0]);
    let shrunk: Vec<[f32; 2]> = quad
        .iter()
        .map(|p| {
            [
                mid[0] + (p[0] - mid[0]) * 0.96,
                mid[1] + (p[1] - mid[1]) * 0.96,
            ]
        })
        .collect();
    extruded(&shrunk, z_lo, z_hi)
}

/// The pointed arch points from the left springing to the right, for half-widths `hw` and apex `apex_y`.
fn arch_line(cx: f32, hw: f32, spring: f32, apex_y: f32) -> [[f32; 2]; 7] {
    let rise = apex_y - spring;
    [
        [-hw, spring],
        [-hw * ARCH_PTS[0][0], spring + rise * ARCH_PTS[0][1]],
        [-hw * ARCH_PTS[1][0], spring + rise * ARCH_PTS[1][1]],
        [0.0, apex_y],
        [hw * ARCH_PTS[1][0], spring + rise * ARCH_PTS[1][1]],
        [hw * ARCH_PTS[0][0], spring + rise * ARCH_PTS[0][1]],
        [hw, spring],
    ]
    .map(|[dx, y]| [cx + dx, y])
}

/// Adds the gatehouse into `bounds` as far as `budget` allows.
pub(super) fn gate_arch(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    let (w, h, d) = (bounds.width(), bounds.height(), bounds.length());
    let cx = bounds.center()[0];

    let hw = PASSAGE_HW_SHARE * w;
    let (xl, xr) = (cx - hw, cx + hw);
    let spring = y0 + SPRING_SHARE * h;
    let apex_y = y0 + APEX_SHARE * h;
    let wall_top = y1 - MERLON_H_SHARE * h;
    let inset = FACE_INSET_SHARE * d;
    let embed = EMBED_SHARE * d;

    // Essentials first: the wall as one extrusion with the pointed passage, then the
    // tapered merlons on its front and back edges. Together they reach every box face
    // within the 120-triangle floor budget.
    let inner = arch_line(cx, hw, spring, apex_y);
    let mut outline = vec![[x0, y0], [xl, y0]];
    outline.extend(inner);
    outline.extend([[xr, y0], [x1, y0], [x1, wall_top], [x0, wall_top]]);
    let mut wall = Model::new();
    add(&mut wall, extruded(&outline, z0 + inset, z1 - inset), STONE);
    m.try_add(budget, wall);
    let mut merlons = Model::new();
    for centre_share in [0.14f32, 0.5, 0.86] {
        let ccx = x0 + centre_share * w;
        let half_b = 0.08 * w;
        let half_t = 0.062 * w;
        let y_bot = wall_top - 0.3 * MERLON_H_SHARE * h;
        let tooth = [
            [ccx - half_b, y_bot],
            [ccx + half_b, y_bot],
            [ccx + half_t, y1],
            [ccx - half_t, y1],
        ];
        let md = MERLON_D_SHARE * d;
        add(&mut merlons, extruded(&tooth, z0, z0 + md), STONE_DARK);
        add(&mut merlons, extruded(&tooth, z1 - md, z1), STONE_DARK);
    }
    m.try_add(budget, merlons);

    // Trim groups, each whole or not at all.
    // Each face as `(outer, inner)`: the box face and where the wall behind it begins.
    let faces: [(f32, f32); 2] = [(z0, z0 + inset + embed), (z1, z1 - inset - embed)];

    // Buttresses: tapered strips widening to the foot at the front and back corners,
    // with sloped wedge caps.
    let mut buttresses = Model::new();
    let butt_top = y0 + 0.52 * h;
    let cap_top = butt_top + 0.055 * h;
    for &corner_x in &[x0 + 0.115 * w, x1 - 0.115 * w] {
        for &(z_face, z_back) in &faces {
            let (z_lo, z_hi) = if z_face < z_back {
                (z_face, z_face + 0.13 * d)
            } else {
                (z_face - 0.13 * d, z_face)
            };
            let trap = [
                [corner_x - 0.075 * w, y0],
                [corner_x + 0.075 * w, y0],
                [corner_x + 0.044 * w, butt_top],
                [corner_x - 0.044 * w, butt_top],
            ];
            add(&mut buttresses, extruded(&trap, z_lo, z_hi), STONE_DARK);
            let wedge = [
                [corner_x - 0.052 * w, butt_top - 0.02 * h],
                [corner_x + 0.052 * w, butt_top - 0.02 * h],
                [corner_x, cap_top],
            ];
            let (w_lo, w_hi) = if z_face < z_back {
                (z_face + 0.004 * d, z_face + 0.12 * d)
            } else {
                (z_face - 0.12 * d, z_face - 0.004 * d)
            };
            add(&mut buttresses, extruded(&wedge, w_lo, w_hi), STONE_LIGHT);
        }
    }
    m.try_add(budget, buttresses);

    // String course across each face above the arch, and plinth blocks under the pillars.
    let mut courses = Model::new();
    for &(z_face, z_back) in &faces {
        let (z_lo, z_hi) = if z_face < z_back {
            (z_face, z_back)
        } else {
            (z_back, z_face)
        };
        add(
            &mut courses,
            boxed(
                [x0 + 0.02 * w, y0 + 0.60 * h, z_lo],
                [x1 - 0.02 * w, y0 + 0.645 * h, z_hi],
            ),
            STONE_LIGHT,
        );
        for &(px_lo, px_hi) in &[
            (x0 + 0.015 * w, xl - 0.03 * w),
            (xr + 0.03 * w, x1 - 0.015 * w),
        ] {
            let (p_lo, p_hi) = if z_face < z_back {
                (z_face + 0.01 * d, z_back)
            } else {
                (z_back, z_face - 0.01 * d)
            };
            add(
                &mut courses,
                boxed([px_lo, y0, p_lo], [px_hi, y0 + 0.09 * h, p_hi]),
                STONE_DARK,
            );
        }
    }
    m.try_add(budget, courses);

    // Arch ring: stones proud of each face around the pointed arch, with jamb stones.
    let mut rings = Model::new();
    let hw_out = hw + 0.07 * w;
    let apex_out = apex_y + 0.055 * h;
    let outer = arch_line(cx, hw_out, spring, apex_out);
    for &(z_face, z_back) in &faces {
        let proud = 0.11 * d;
        // Behind the buttresses' faces, so a jamb stone never shares one with them.
        let (z_lo, z_hi) = if z_face < z_back {
            (z_face + SEAT, z_face + proud)
        } else {
            (z_face - proud, z_face - SEAT)
        };
        for i in 0..6 {
            let (Some(&a), Some(&b), Some(&c), Some(&dd)) = (
                inner.get(i),
                inner.get(i + 1),
                outer.get(i + 1),
                outer.get(i),
            ) else {
                continue;
            };
            let colour = if i % 2 == 0 { ARCH_PALE } else { STONE_DARK };
            add(&mut rings, arch_stone([a, b, c, dd], z_lo, z_hi), colour);
        }
        for &sign in &[-1.0f32, 1.0] {
            let x_in = cx + sign * hw;
            let x_out = cx + sign * hw_out;
            for k in 0..2 {
                let ya = y0 + (spring - y0) * (k as f32) / 2.0;
                let yb = y0 + (spring - y0) * ((k + 1) as f32) / 2.0;
                let quad = [[x_in, ya], [x_in, yb], [x_out, yb], [x_out, ya]];
                let colour = if k == 0 { STONE_DARK } else { ARCH_PALE };
                add(&mut rings, arch_stone(quad, z_lo, z_hi), colour);
            }
        }
    }
    m.try_add(budget, rings);

    // Dark arrow slits: two on each face's pillars and one over the arch.
    let mut slits = Model::new();
    let slit_centres = [f32::midpoint(x0, xl), cx, f32::midpoint(xr, x1)];
    for &(z_face, z_inner) in &faces {
        let (z_lo, z_hi) = if z_face < z_inner {
            (z0 + 0.03 * d, z0 + inset + embed)
        } else {
            (z1 - inset - embed, z1 - 0.03 * d)
        };
        for (k, &scx) in slit_centres.iter().enumerate() {
            let (y_bot, y_top) = if k == 1 {
                (y0 + 0.69 * h, y0 + 0.79 * h)
            } else {
                (y0 + 0.71 * h, y0 + 0.81 * h)
            };
            let half = 0.018 * w;
            let shoulder = y_top - 0.025 * h;
            let slit = [
                [scx - half, y_bot],
                [scx + half, y_bot],
                [scx + half, shoulder],
                [scx, y_top],
                [scx - half, shoulder],
            ];
            add(&mut slits, extruded(&slit, z_lo, z_hi), SLIT);
        }
    }
    m.try_add(budget, slits);

    // Parapet rails joining the merlons along each face, just behind their front plane.
    let mut rails = Model::new();
    let md = MERLON_D_SHARE * d;
    add(
        &mut rails,
        boxed(
            [x0 + 0.01 * w, wall_top - 0.01 * h, z0 + 0.01 * d],
            [
                x1 - 0.01 * w,
                wall_top + 0.35 * MERLON_H_SHARE * h,
                z0 + md - SEAT,
            ],
        ),
        STONE_LIGHT,
    );
    add(
        &mut rails,
        boxed(
            [x0 + 0.01 * w, wall_top - 0.01 * h, z1 - md + SEAT],
            [
                x1 - 0.01 * w,
                wall_top + 0.35 * MERLON_H_SHARE * h,
                z1 - 0.01 * d,
            ],
        ),
        STONE_LIGHT,
    );
    m.try_add(budget, rails);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{cross, dot};
    use stunt_core::world::OpenModelMesh;

    fn test_box() -> Box3 {
        Box3::try_new([-4.0, 0.0, -2.0], [4.0, 12.75, 2.0]).expect("the gate box")
    }

    fn built(bounds: Box3, tris: u32) -> Model {
        let mut m = Model::new();
        let mut budget = Budget(tris);
        gate_arch(bounds, &mut budget, &mut m);
        m
    }

    fn finished(bounds: Box3, tris: u32) -> OpenModelMesh {
        built(bounds, tris).finish(bounds.size())
    }

    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn segment_hits(mesh: &OpenModelMesh, start: [f32; 3], end: [f32; 3]) -> bool {
        let dir = sub(end, start);
        for (corners, _) in &mesh.triangles {
            let [a, b, c] = *corners;
            let e1 = sub(b, a);
            let e2 = sub(c, a);
            let h = cross(dir, e2);
            let det = dot(e1, h);
            if det.abs() < 1e-9 {
                continue;
            }
            let inv = 1.0 / det;
            let s = sub(start, a);
            let u = inv * dot(s, h);
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = cross(s, e1);
            let v = inv * dot(dir, q);
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let t = inv * dot(e2, q);
            if (0.0..=1.0).contains(&t) {
                return true;
            }
        }
        false
    }

    #[test]
    fn it_fills_its_box_at_the_floor_and_full_budgets() {
        let bounds = test_box();
        for tris in [120u32, 100_000] {
            let m = built(bounds, tris);
            assert!(m.tris() > 0, "budget {tris} draws something");
            assert_eq!(m.bounds(), Some(bounds), "budget {tris} fills the box");
        }
        let small = Box3::try_new([-0.05, 0.0, -0.05], [0.05, 0.1, 0.05]).expect("a tiny box");
        assert_eq!(
            built(small, 120).bounds(),
            Some(small),
            "a tiny box is filled"
        );
    }

    #[test]
    fn the_passage_is_open_end_to_end_and_the_arch_is_pointed() {
        let bounds = test_box();
        let mesh = finished(bounds, 100_000);
        // 2.4 m off centre and up to 3.4 m up: straight through along z.
        for x in [-2.4f32, 0.0, 2.4] {
            for y in [0.2f32, 1.7, 3.4] {
                assert!(
                    !segment_hits(&mesh, [x, y, -4.0], [x, y, 4.0]),
                    "the passage is blocked at ({x}, {y})"
                );
            }
        }
        // Above the apex the wall is solid, and a vertex sits at the apex height.
        assert!(
            segment_hits(&mesh, [0.0, 6.5, -4.0], [0.0, 6.5, 4.0]),
            "solid above the arch"
        );
        assert!(
            mesh.triangles.iter().any(|(tri, _)| tri
                .iter()
                .any(|p| p[0].abs() < 1e-3 && (p[1] - 5.4).abs() < 0.05)),
            "a pointed apex vertex near 5.4 m"
        );
    }

    #[test]
    fn merlons_reach_the_top_at_the_front_and_back() {
        let bounds = test_box();
        let mesh = finished(bounds, 120);
        for z_edge in [-2.0f32, 2.0] {
            assert!(
                mesh.triangles.iter().any(|(tri, _)| tri
                    .iter()
                    .any(|p| (p[1] - 12.75).abs() < 1e-3 && (p[2] - z_edge).abs() < 1e-3)),
                "a merlon top at z = {z_edge}"
            );
        }
    }

    #[test]
    fn row_budgets_draw_whole_groups() {
        let bounds = test_box();
        let full = built(bounds, 100_000).tris();
        assert_eq!(full, 632, "the whole gatehouse");
        assert_eq!(
            built(bounds, 1890).tris(),
            full,
            "the near row draws everything"
        );
        let far = built(bounds, 390).tris();
        assert_eq!(
            far, 368,
            "the far row keeps the essentials and drops whole trim groups"
        );
        // Essentials alone fit the floor budget with the merlons.
        assert!(
            built(bounds, 120).tris() <= 120,
            "the floor budget is respected"
        );
    }

    #[test]
    fn the_solids_are_closed() {
        let bounds = test_box();
        for tris in [120u32, 390, 100_000] {
            let mesh = finished(bounds, tris);
            assert!(crate::testing::is_closed(&mesh), "closed at budget {tris}");
        }
    }
}
