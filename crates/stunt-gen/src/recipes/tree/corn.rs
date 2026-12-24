//! A maize plant: a jointed stalk, broad arching leaves, two yellow ears and a tassel.

use core::f32::consts::{PI, TAU};

use super::Tones;
use crate::prelude::*;
use crate::solid::{cross, rod, strip, tube, unit};

/// The share of the height the stalk reaches, where the tassel springs.
const STALK_TOP: f32 = 0.82;
/// The stalk foot's radius, of the box's narrower side.
const FOOT_RADIUS: f32 = 0.07;

/// A maize plant filling its box: stalk, `lobes` broad leaves (about eight or nine, however
/// many are asked for, so each can be big), a tassel, two ears and node rings, in that order
/// of importance.
pub(super) fn build(m: &mut Model, b: &mut Budget, bounds: Box3, t: &Tones, lobes: u8) {
    let [width, height, length] = bounds.size();
    let narrow = width.min(length);
    let floor = bounds.min()[1];
    let mut shape = Rng::new(t.seed, "corn-shape");
    // Barely leaning: a nudge of at most three hundredths of the width.
    let lean = [
        shape.range(-0.03, 0.03) * narrow,
        shape.range(-0.03, 0.03) * narrow,
    ];
    let sides: usize = if b.left() >= 150 { 6 } else { 4 };
    let foot = FOOT_RADIUS * narrow;

    // 1. The stalk: straight, sturdy and tapering, to just past four fifths of the height.
    let rings: Vec<([f32; 3], f32)> = [0.0, 0.28, 0.55, STALK_TOP]
        .into_iter()
        .map(|f| (centre_at(bounds, f, lean), stalk_radius(f, foot)))
        .collect();
    m.try_add_solid(
        b,
        tube(&rings, sides, PI / sides as f32),
        t.leaf.darker(0.15),
        Look::Flat,
    );

    // 2. Broad folded leaves alternating up the stalk, each about 160 degrees from the last.
    //    The four whose rays meet the box faces reach them exactly.
    let n = usize::from(lobes.clamp(4, 9));
    let start = shape.range(-0.06, 0.06);
    for k in 0..n {
        let f = if n <= 1 {
            0.0
        } else {
            k as f32 / (n - 1) as f32
        };
        let base_f = (0.12 + 0.56 * f + shape.range(-0.015, 0.015)).clamp(0.12, 0.68);
        let angle = start + k as f32 * PI * 0.89 + shape.range(-0.08, 0.08);
        let (dz, dx) = angle.sin_cos();
        let centre = centre_at(bounds, base_f, lean);
        let base = [
            centre[0] + dx * stalk_radius(base_f, foot) * 0.6,
            centre[1],
            centre[2] + dz * stalk_radius(base_f, foot) * 0.6,
        ];
        let to_face = (width / 2.0 / dx.abs().max(1e-6)).min(length / 2.0 / dz.abs().max(1e-6));
        let face_leaf = n >= 6 && matches!(k, 0 | 1 | 4 | 5);
        let reach = if face_leaf {
            1.0
        } else {
            (0.95 - 0.3 * f) * shape.range(0.95, 1.0)
        };
        let tip = [
            dx * to_face * reach,
            floor + (base_f - 0.012) * height,
            dz * to_face * reach,
        ];
        let wf = 1.05 - 0.45 * f;
        let half_max = 0.14 * narrow * wf;
        let crest = 0.15 * wf;
        let along = [0.0, 0.28, 0.52, 0.78, 1.0];
        let rise = [0.0, 0.65, 1.0, 0.55, -0.08];
        let wide = [0.22, 0.72, 1.0, 0.62, 0.0];
        let mut rib: Vec<[f32; 3]> = Vec::with_capacity(5);
        let mut left: Vec<[f32; 3]> = Vec::with_capacity(5);
        let mut right: Vec<[f32; 3]> = Vec::with_capacity(5);
        for i in 0..5 {
            let s = along[i];
            let y = floor + (base_f + rise[i] * crest).clamp(0.02, 0.88) * height;
            let p = [
                base[0] + (tip[0] - base[0]) * s,
                y,
                base[2] + (tip[2] - base[2]) * s,
            ];
            rib.push(p);
            let off = half_max * wide[i];
            let droop = 0.55 * half_max * wide[i];
            left.push([p[0] - dz * off, p[1] - droop, p[2] + dx * off]);
            right.push([p[0] + dz * off, p[1] - droop, p[2] - dx * off]);
        }
        let tone = t.leaf(u32::try_from(k).unwrap_or(0));
        m.try_add_solid(b, strip(&left, &rib), tone, Look::Flat);
        m.try_add_solid(b, strip(&rib, &right), tone.darker(0.12), Look::Flat);
    }

    // 3. The tassel: thin spikelets spraying from the stalk tip, the middle one upright to
    //    the box's top exactly.
    let top = centre_at(bounds, STALK_TOP, lean);
    let [tx, _, tz] = top;
    let tassel_base = [tx, floor + 0.8 * height, tz];
    m.try_add_solid(
        b,
        rod(tassel_base, [tx, floor + height, tz], 0.022 * narrow, 3),
        swatch::GOLD,
        Look::Flat,
    );
    let spin = shape.range(0.0, TAU);
    for k in 0..5 {
        let angle = spin + TAU * k as f32 / 5.0 + shape.range(-0.2, 0.2);
        let (dz, dx) = angle.sin_cos();
        let out = narrow * shape.range(0.17, 0.26);
        let tip = [
            tx + dx * out,
            floor + shape.range(0.9, 0.97) * height,
            tz + dz * out,
        ];
        let colour = if k % 2 == 0 {
            swatch::OCHRE
        } else {
            swatch::GOLD
        };
        m.try_add_solid(
            b,
            rod(tassel_base, tip, 0.018 * narrow, 3),
            colour,
            Look::Flat,
        );
    }

    // 4. Two fat ears on opposite sides, angled out about 25 degrees, kernel facets
    //    alternating yellow and gold, husks peeled at the foot and silk at the tip.
    let ear_spin = shape.range(0.0, TAU);
    for (e, node_f) in [0.35, 0.5].into_iter().enumerate() {
        let azimuth = ear_spin + e as f32 * PI + shape.range(-0.12, 0.12);
        let (hz, hx) = azimuth.sin_cos();
        let tilt = 25.0f32.to_radians();
        let (st, ct) = tilt.sin_cos();
        let axis = unit([hx * st, ct, hz * st]);
        let side_v = unit([-hz, 0.0, hx]);
        let up_v = unit(cross(axis, side_v));
        let node = centre_at(bounds, node_f, lean);
        let base = [
            node[0] + hx * stalk_radius(node_f, foot) * 0.55,
            node[1],
            node[2] + hz * stalk_radius(node_f, foot) * 0.55,
        ];
        let ear_len = 0.18 * height;
        let ear_r = 0.135 * narrow;
        let along = [0.0, 0.28, 0.55, 0.82];
        let radii = [0.45, 0.92, 1.0, 0.62];
        let phase = shape.range(0.0, TAU);
        let ring_pt = |along_f: f32, r: f32, theta: f32| {
            let c = [
                base[0] + axis[0] * along_f * ear_len,
                base[1] + axis[1] * along_f * ear_len,
                base[2] + axis[2] * along_f * ear_len,
            ];
            let (s, co) = theta.sin_cos();
            [
                c[0] + r * ear_r * (co * side_v[0] + s * up_v[0]),
                c[1] + r * ear_r * (co * side_v[1] + s * up_v[1]),
                c[2] + r * ear_r * (co * side_v[2] + s * up_v[2]),
            ]
        };
        let tip = ring_pt(1.0, 0.0, phase);
        for k in 0..6 {
            let a0 = phase + TAU * k as f32 / 6.0;
            let a1 = phase + TAU * (k as f32 + 1.0) / 6.0;
            let mut lft: Vec<[f32; 3]> = along
                .iter()
                .zip(radii)
                .map(|(&af, r)| ring_pt(af, r, a0))
                .collect();
            let mut rgt: Vec<[f32; 3]> = along
                .iter()
                .zip(radii)
                .map(|(&af, r)| ring_pt(af, r, a1))
                .collect();
            lft.push(tip);
            rgt.push(tip);
            let colour = if k % 2 == 0 {
                swatch::YELLOW
            } else {
                swatch::GOLD
            };
            m.try_add_solid(b, strip(&lft, &rgt), colour, Look::Flat);
        }
        // Husk blades peeling open round the ear's lower half.
        for j in 0..3 {
            let phi = phase + TAU * j as f32 / 3.0 + shape.range(-0.25, 0.25);
            let (sp, cp) = phi.sin_cos();
            let radial = [
                cp * side_v[0] + sp * up_v[0],
                cp * side_v[1] + sp * up_v[1],
                cp * side_v[2] + sp * up_v[2],
            ];
            let tangent = [
                -sp * side_v[0] + cp * up_v[0],
                -sp * side_v[1] + cp * up_v[1],
                -sp * side_v[2] + cp * up_v[2],
            ];
            let blade_pt = |along_f: f32, out: f32| {
                [
                    base[0] + axis[0] * along_f * ear_len + radial[0] * out * ear_r,
                    base[1] + axis[1] * along_f * ear_len + radial[1] * out * ear_r,
                    base[2] + axis[2] * along_f * ear_len + radial[2] * out * ear_r,
                ]
            };
            let spine = [
                blade_pt(0.02, 0.85),
                blade_pt(0.42, 1.15),
                blade_pt(0.68, 1.9),
                blade_pt(0.88, 2.6),
            ];
            let halves = [0.35, 0.5, 0.4, 0.0];
            let mut hl: Vec<[f32; 3]> = Vec::with_capacity(4);
            let mut hr: Vec<[f32; 3]> = Vec::with_capacity(4);
            for i in 0..4 {
                let off = halves[i] * ear_r;
                hl.push([
                    spine[i][0] + tangent[0] * off,
                    spine[i][1] + tangent[1] * off,
                    spine[i][2] + tangent[2] * off,
                ]);
                hr.push([
                    spine[i][0] - tangent[0] * off,
                    spine[i][1] - tangent[1] * off,
                    spine[i][2] - tangent[2] * off,
                ]);
            }
            m.try_add_solid(
                b,
                strip(&hl, &hr),
                t.leaf(40 + u32::try_from(e).unwrap_or(0) * 3 + j),
                Look::Flat,
            );
        }
        // Silk: a small ochre tuft at the ear's tip.
        for sgn in [-1.0, 1.0] {
            let from = [
                tip[0] - axis[0] * ear_len * 0.04,
                tip[1] - axis[1] * ear_len * 0.04,
                tip[2] - axis[2] * ear_len * 0.04,
            ];
            let to = [
                tip[0] + axis[0] * ear_len * 0.16 + side_v[0] * sgn * ear_r * 0.35,
                tip[1] + axis[1] * ear_len * 0.16 + side_v[1] * sgn * ear_r * 0.35,
                tip[2] + axis[2] * ear_len * 0.16 + side_v[2] * sgn * ear_r * 0.35,
            ];
            m.try_add_solid(
                b,
                rod(from, to, 0.008 * narrow, 3),
                swatch::OCHRE,
                Look::Flat,
            );
        }
    }

    // 5. Short node rings where the leaves join, if the budget has anything left.
    for (k, here) in [0.24, 0.42, 0.6].into_iter().enumerate() {
        let delta = 0.015;
        let node_rings: Vec<([f32; 3], f32)> = [here - delta, here + delta]
            .into_iter()
            .map(|f| {
                (
                    centre_at(bounds, f, lean),
                    stalk_radius(f, foot) * 1.45 + narrow * 0.004,
                )
            })
            .collect();
        m.try_add_solid(
            b,
            tube(&node_rings, sides, PI / sides as f32),
            t.leaf(50 + u32::try_from(k).unwrap_or(0)),
            Look::Flat,
        );
    }
}

/// The stalk's centre, in metres, at height fraction `f`: bowed by the small `lean`.
fn centre_at(bounds: Box3, f: f32, lean: [f32; 2]) -> [f32; 3] {
    let height = bounds.size()[1];
    let floor = bounds.min()[1];
    let bow = if f >= STALK_TOP {
        1.0
    } else {
        (PI * (f / STALK_TOP).clamp(0.0, 1.0) * 0.5).sin()
    };
    [lean[0] * bow, floor + f * height, lean[1] * bow]
}

/// The stalk's radius at height fraction `f`, tapering from `foot` at the ground.
fn stalk_radius(f: f32, foot: f32) -> f32 {
    foot * (1.0 - 0.5 * (f / STALK_TOP).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::build_row;
    use crate::testing::toml_row;

    const ROW: &str = r##"{ species = "corn", leaf = "#4c6a1e" }"##;
    const SIZE: [f32; 3] = [0.24, 0.74, 0.24];

    fn mesh(budget: u32) -> stunt_core::world::OpenModelMesh {
        build_row(
            "tree",
            toml_row(ROW),
            &Site {
                size: SIZE,
                seed: 7,
                budget,
            },
        )
        .unwrap()
    }

    #[test]
    fn the_real_site_spends_the_same_at_800_as_at_10000() {
        assert_eq!(
            mesh(800).triangles.len(),
            mesh(10_000).triangles.len(),
            "no piece grows with the budget past 800"
        );
    }

    #[test]
    fn the_highest_vertex_is_tassel_coloured_at_the_box_height() {
        let built = mesh(800);
        let mut top = f32::NEG_INFINITY;
        for (tri, _) in &built.triangles {
            for [_, y, _] in tri {
                top = top.max(*y);
            }
        }
        assert!(
            (top - SIZE[1]).abs() < 1e-4,
            "top vertex at {top}, box height {}",
            SIZE[1]
        );
        let tassel = [swatch::GOLD.0, swatch::OCHRE.0];
        let mut seen = false;
        for ((tri, _), colours) in built.triangles.iter().zip(&built.corner_colours) {
            for ([_, y, _], colour) in tri.iter().zip(colours.iter()) {
                if (y - top).abs() < 1e-5 {
                    seen = true;
                    assert!(
                        tassel.contains(colour),
                        "the apex is tassel-coloured, got {colour:?}"
                    );
                }
            }
        }
        assert!(seen, "a vertex at the top");
    }

    #[test]
    fn faces_reach_all_four_horizontal_faces() {
        let built = mesh(800);
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for tri in built.triangles.iter().map(|(tri, _)| tri) {
            for p in tri {
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
        let [lx, ly, lz] = lo;
        let [hx, hy, hz] = hi;
        let [w, h, l] = SIZE;
        assert!((lx + w / 2.0).abs() < 1e-4, "-x face at {lx}");
        assert!((hx - w / 2.0).abs() < 1e-4, "+x face at {hx}");
        assert!((lz + l / 2.0).abs() < 1e-4, "-z face at {lz}");
        assert!((hz - l / 2.0).abs() < 1e-4, "+z face at {hz}");
        assert!(ly.abs() < 1e-4, "the floor at {ly}");
        assert!((hy - h).abs() < 1e-4, "the top at {hy}");
    }

    #[test]
    fn there_is_yellow_on_both_sides_of_the_stalk() {
        let built = mesh(800);
        let yellow = swatch::YELLOW.0;
        let (mut pos_x, mut neg_x) = (false, false);
        for ((tri, _), colours) in built.triangles.iter().zip(&built.corner_colours) {
            for ([x, _, _], colour) in tri.iter().zip(colours.iter()) {
                if *colour == yellow {
                    pos_x |= *x > 0.005;
                    neg_x |= *x < -0.005;
                }
            }
        }
        assert!(
            pos_x && neg_x,
            "yellow ears on both sides of the stalk (+x: {pos_x}, -x: {neg_x})"
        );
    }
}
