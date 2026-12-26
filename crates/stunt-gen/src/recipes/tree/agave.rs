//! An agave: a rosette of stiff pointed leaves, with a flower stalk when it blooms.

use core::f32::consts::{PI, TAU};

use super::Tones;
use crate::prelude::*;
use crate::solid::{rod, strip};

/// The percentage of the leaves that form the wide-flung outer ring (the rest stand upright).
const OUTER_PERCENT: usize = 62;
/// How high an inner leaf reaches without a bloom, as a share of the box height.
const INNER_TOP: f32 = 1.0;
/// How high any leaf reaches with a bloom, as a share of the box height.
const BLOOM_LEAF_TOP: f32 = 0.55;
/// Stations along a leaf, base to tip.
const ALONG: [f32; 5] = [0.0, 0.3, 0.58, 0.82, 1.0];
/// Half-width shares along a leaf, pointed at both ends.
const WIDE: [f32; 5] = [0.28, 0.78, 1.0, 0.62, 0.0];

/// Draws `leaves` leaves in `bounds`, and a flower stalk in the `bloom` colour when given.
pub(super) fn build(
    m: &mut Model,
    b: &mut Budget,
    bounds: Box3,
    t: &Tones,
    leaves: u8,
    bloom: Option<Colour>,
) {
    let [width, height, length] = bounds.size();
    if width <= 0.0 || height <= 0.0 || length <= 0.0 {
        return;
    }
    let floor = bounds.min()[1];
    let narrow = width.min(length);
    let mut shape = Rng::new(t.seed, "agave-shape");
    // A branch's end, a leaf's width and its spine can pass a face; the box holds them.
    let held = |[x, y, z]: [f32; 3]| {
        [
            x.clamp(-width / 2.0, width / 2.0),
            y.clamp(floor, floor + height),
            z.clamp(-length / 2.0, length / 2.0),
        ]
    };

    // 1. A blooming agave's stalk, branches and heads come first, so a short budget
    //    keeps the flower; the leaves then stay below about three fifths of the height.
    if let Some(colour) = bloom {
        let stalk_r = 0.028 * narrow;
        // From the floor, so a budget too short for the heart still stands the plant on it.
        let base = [0.0, floor, 0.0];
        let top = [0.0, floor + height, 0.0];
        m.try_add_solid(
            b,
            rod(base, top, stalk_r, 5),
            colour.darker(0.22),
            Look::Flat,
        );
        let spin = shape.range(0.0, TAU);
        let mut ends: Vec<[f32; 3]> = Vec::with_capacity(9);
        ends.push([0.0, floor + 0.94 * height, 0.0]);
        for k in 0..8u32 {
            let f = 0.62 + 0.38 * (k as f32 / 7.0);
            let start = [0.0, floor + f * height, 0.0];
            let angle = spin + TAU * k as f32 / 8.0 + shape.range(-0.25, 0.25);
            let (dz, dx) = angle.sin_cos();
            let out = narrow * shape.range(0.16, 0.24) * (1.05 - 0.45 * f);
            let end = [
                dx * out,
                floor + (f + shape.range(0.04, 0.09)).min(0.97) * height,
                dz * out,
            ];
            m.try_add_solid(
                b,
                rod(start, end, stalk_r * 0.45, 3).map(held),
                colour.darker(0.22),
                Look::Flat,
            );
            ends.push(end);
        }
        for (k, end) in ends.into_iter().enumerate() {
            let half_w = 0.075 * narrow;
            let half_h = 0.09 * narrow;
            let cy = end[1].min(floor + height - half_h);
            let lo = [end[0] - half_w, cy - half_h, end[2] - half_w];
            let hi = [end[0] + half_w, cy + half_h, end[2] + half_w];
            let tone = if k % 2 == 0 {
                colour
            } else {
                colour.lighter(0.15)
            };
            m.try_add_solid(
                b,
                crate::solid::ball(BallTier::Ring).fit(lo, hi),
                tone,
                Look::Flat,
            );
        }
    }

    // 2. The squat heart the leaves spring from, sitting on the floor.
    let heart = 0.1 * narrow;
    m.try_add_solid(
        b,
        crate::solid::ball(BallTier::Ring).fit(
            [-heart, floor, -heart],
            [heart, floor + 0.14 * height, heart],
        ),
        t.leaf(90),
        Look::Flat,
    );

    // 3. The rosette: an outer ring leaning wide and low, an inner ring standing upright.
    let n = usize::from(leaves.clamp(1, 24));
    let outer = ((n * OUTER_PERCENT + 50) / 100).clamp(1, n);
    let inner_top = if bloom.is_some() {
        BLOOM_LEAF_TOP
    } else {
        INNER_TOP
    };
    let spin_out = shape.range(-0.12, 0.12);
    let spin_in = spin_out + PI / usize::max(1, n - outer) as f32;
    for k in 0..n {
        let is_outer = k < outer;
        let (layer, count, spin) = if is_outer {
            (k, outer, spin_out)
        } else {
            (k - outer, n - outer, spin_in)
        };
        let angle = spin + TAU * layer as f32 / count as f32 + shape.range(-0.07, 0.07);
        let (dz, dx) = angle.sin_cos();
        let to_face = (width / 2.0 / dx.abs().max(1e-6)).min(length / 2.0 / dz.abs().max(1e-6));
        // Outer tips lie on the box faces; inner tips stand near the middle, at the top.
        let (tip_y, reach) = if is_outer {
            (floor + shape.range(0.08, 0.2) * height, to_face)
        } else {
            (floor + inner_top * height, narrow * shape.range(0.16, 0.26))
        };
        let tip = [dx * reach, tip_y, dz * reach];
        let base_r = 0.03 * narrow;
        let base = [dx * base_r, floor + 0.015 * height, dz * base_r];
        let half_max = 0.15 * narrow * if is_outer { 1.0 } else { 0.8 };
        let arch = if is_outer { 0.05 } else { 0.015 } * height;
        let mut rib: Vec<[f32; 3]> = Vec::with_capacity(5);
        let mut left: Vec<[f32; 3]> = Vec::with_capacity(5);
        let mut right: Vec<[f32; 3]> = Vec::with_capacity(5);
        for i in 0..5 {
            let s = ALONG[i];
            let bow = if is_outer {
                (PI * s).sin() * 0.03 * narrow
            } else {
                (PI * s).sin() * 0.05 * narrow
            };
            let p = [
                base[0] + (tip[0] - base[0]) * s + dx * bow,
                base[1] + (tip_y - base[1]) * s + (PI * s).sin() * arch,
                base[2] + (tip[2] - base[2]) * s + dz * bow,
            ];
            rib.push(p);
            let off = half_max * WIDE[i];
            let drop = 0.38 * half_max * WIDE[i];
            left.push([p[0] - dz * off, p[1] - drop, p[2] + dx * off]);
            right.push([p[0] + dz * off, p[1] - drop, p[2] - dx * off]);
        }
        let tone = t.leaf(u32::try_from(k).unwrap_or(0));
        m.try_add_solid(
            b,
            strip(&rib, &right).map(held),
            tone.darker(0.14),
            Look::Flat,
        );
        // Every third leaf has a paler edge; the next a dark tip spine.
        if k % 3 == 0 {
            let inset: Vec<[f32; 3]> = left
                .iter()
                .zip(&rib)
                .map(|(e, r)| {
                    [
                        0.72 * e[0] + 0.28 * r[0],
                        0.72 * e[1] + 0.28 * r[1],
                        0.72 * e[2] + 0.28 * r[2],
                    ]
                })
                .collect();
            m.try_add_solid(
                b,
                strip(&left, &inset).map(held),
                tone.lighter(0.35),
                Look::Flat,
            );
            m.try_add_solid(b, strip(&inset, &rib).map(held), tone, Look::Flat);
            continue;
        }
        m.try_add_solid(b, strip(&left, &rib).map(held), tone, Look::Flat);
        if k % 3 == 1
            && let (Some(&near), Some(&tip_pt)) = (rib.get(3), rib.last())
        {
            let from = [
                near[0] + dz * 0.012 * narrow,
                near[1] + 0.012 * narrow,
                near[2] + dx * 0.012 * narrow,
            ];
            m.try_add_solid(
                b,
                rod(from, tip_pt, 0.013 * narrow, 3).map(held),
                tone.darker(0.5),
                Look::Flat,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::build_row;
    use crate::testing::toml_row;

    const PLAIN: &str = r##"{ species = "agave", leaf = "#5f7d5a" }"##;
    const BLOOM: &str = r##"{ species = "agave", leaf = "#5f7d5a", bloom = "#c98a3a" }"##;
    const SIZE: [f32; 3] = [0.54, 0.81, 0.54];
    const BLOOM_SIZE: [f32; 3] = [0.14, 0.2, 0.14];

    fn mesh(row: &str, size: [f32; 3], budget: u32) -> stunt_core::world::OpenModelMesh {
        build_row(
            "tree",
            toml_row(row),
            &Site {
                size,
                seed: 7,
                budget,
            },
        )
        .unwrap()
    }

    #[test]
    fn the_row_budgets_draw_the_same_as_a_huge_budget() {
        assert_eq!(
            mesh(PLAIN, SIZE, 1220).triangles.len(),
            mesh(PLAIN, SIZE, 100_000).triangles.len(),
            "agave at its row budget"
        );
        assert_eq!(
            mesh(BLOOM, BLOOM_SIZE, 1380).triangles.len(),
            mesh(BLOOM, BLOOM_SIZE, 100_000).triangles.len(),
            "blooming agave at its row budget"
        );
    }

    #[test]
    fn the_rosette_spans_the_box_and_reaches_the_top() {
        let built = mesh(PLAIN, SIZE, 1220);
        let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for tri in built.triangles.iter().map(|(tri, _)| tri) {
            for p in tri {
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
        assert!((lo[0] + SIZE[0] / 2.0).abs() < 1e-4, "-x face at {}", lo[0]);
        assert!((hi[0] - SIZE[0] / 2.0).abs() < 1e-4, "+x face at {}", hi[0]);
        assert!((lo[2] + SIZE[2] / 2.0).abs() < 1e-4, "-z face at {}", lo[2]);
        assert!((hi[2] - SIZE[2] / 2.0).abs() < 1e-4, "+z face at {}", hi[2]);
        assert!(lo[1].abs() < 1e-4, "the floor at {}", lo[1]);
        assert!((hi[1] - SIZE[1]).abs() < 1e-4, "the top at {}", hi[1]);
    }

    #[test]
    fn a_bloom_reaches_the_top_and_its_leaves_stay_low() {
        let plain = mesh(PLAIN, SIZE, 100_000);
        let mut leaf_colours: Vec<[u8; 3]> = Vec::new();
        for colours in &plain.corner_colours {
            for c in colours {
                if !leaf_colours.contains(c) {
                    leaf_colours.push(*c);
                }
            }
        }
        let built = mesh(BLOOM, SIZE, 100_000);
        let bloom = Colour::rgb(0xc9, 0x8a, 0x3a).0;
        let (mut top, mut bloom_top) = (0.0f32, false);
        for ((tri, _), colours) in built.triangles.iter().zip(&built.corner_colours) {
            for (p, c) in tri.iter().zip(colours.iter()) {
                top = top.max(p[1]);
                if *c == bloom && p[1] > 0.9 * SIZE[1] {
                    bloom_top = true;
                }
                if leaf_colours.contains(c) {
                    assert!(
                        p[1] <= 0.62 * SIZE[1],
                        "a leaf vertex at {} with a bloom",
                        p[1]
                    );
                }
            }
        }
        assert!((top - SIZE[1]).abs() < 1e-4, "top at {top}");
        assert!(bloom_top, "a bloom-coloured head near the top");
    }
}
