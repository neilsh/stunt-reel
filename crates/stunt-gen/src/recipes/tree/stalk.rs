//! A tall flowering stalk with long arching leaves.

use core::f32::consts::{PI, TAU};

use super::{GOLDEN, Tones};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, rod, strip, tube};

/// The share of the height the stalk tube reaches.
const STALK_TOP: f32 = 0.8;
/// The stalk foot's radius, of the box's narrower side.
const FOOT_RADIUS: f32 = 0.09;
/// The number of bells in the plume.
const BELLS: usize = 10;

/// A stalk filling the box with `lobes` long leaves, four of them basal whatever `lobes` says.
pub(super) fn build(m: &mut Model, b: &mut Budget, bounds: Box3, t: &Tones, lobes: u8) {
    let [width, height, length] = bounds.size();
    let narrow = width.min(length);
    let [_, floor, _] = bounds.min();
    let mut shape = Rng::new(t.seed, "stalk-shape");
    let lean = [
        shape.range(-0.1, 0.1) * narrow,
        shape.range(-0.1, 0.1) * narrow,
    ];
    let spin = shape.range(0.0, TAU);
    let sides: usize = if b.left() >= 150 { 6 } else { 4 };
    let foot = FOOT_RADIUS * narrow;

    // The stalk: a tapered tube leaning one way, then back to the middle at its top.
    let rings: Vec<([f32; 3], f32)> = (0..=3)
        .map(|i| {
            let f = STALK_TOP * i as f32 / 3.0;
            (centre_at(bounds, f, lean), stalk_radius(f, foot))
        })
        .collect();
    m.try_add_solid(
        b,
        tube(&rings, sides, PI / sides as f32),
        t.leaf.darker(0.15),
        Look::Flat,
    );

    // Four broad basal leaves, tips on the four box faces.
    for (k, [dx, dz]) in [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]]
        .into_iter()
        .enumerate()
    {
        let base_f = shape.range(0.08, 0.14);
        let base = {
            let c = centre_at(bounds, base_f, lean);
            offset_from(c, dx, dz, stalk_radius(base_f, foot) * 0.7)
        };
        let tip_f = shape.range(0.07, 0.13);
        let tip = [dx * width / 2.0, floor + tip_f * height, dz * length / 2.0];
        let mid_f = shape.range(0.3, 0.38);
        let mid = [
            f32::midpoint(base[0], tip[0]),
            floor + mid_f * height,
            f32::midpoint(base[2], tip[2]),
        ];
        let span = distance_xz(base, tip);
        let broad = 0.22 * span * shape.range(0.9, 1.1);
        let leaf = folded(base, mid, tip, [-dz, dx], broad);
        m.try_add_solid(b, leaf, t.leaf(u32::try_from(k).unwrap_or(0)), Look::Flat);
    }

    // A slim cream spike in a five-sided double pyramid, its apex the box's top.
    let top_centre = centre_at(bounds, STALK_TOP, lean);
    let [cx, _, cz] = top_centre;
    let spike_r = 0.15 * narrow;
    let spike = {
        let phase = shape.range(0.0, TAU);
        let middle: Vec<[f32; 3]> = (0..5)
            .map(|k| {
                let a = phase + TAU * k as f32 / 5.0;
                let (s, c) = a.sin_cos();
                [cx + spike_r * c, floor + 0.9 * height, cz + spike_r * s]
            })
            .collect();
        let bottom = vec![[cx, floor + 0.78 * height, cz]; 5];
        let top = vec![[cx, floor + height, cz]; 5];
        Solid::loft(&[bottom, middle, top], Caps::Neither, SideShading::Faceted)
    };
    if let Ok(spike) = spike {
        m.try_add_solid(b, spike, swatch::GOLD, Look::Flat);
    }

    // A plume of small cream bells spiralling round the top by the golden angle.
    for k in 0..BELLS {
        let f = k as f32 / (BELLS - 1) as f32;
        let here = 0.74 + 0.2 * f;
        let angle = spin + GOLDEN * k as f32;
        let (dz, dx) = angle.sin_cos();
        let centre = centre_at(bounds, here, lean);
        let reach = stalk_radius(here.min(STALK_TOP), foot);
        let twig = narrow * shape.range(0.1, 0.16);
        let bell_r = narrow * (0.11 - 0.05 * f);
        let bell_h = height * (0.09 - 0.035 * f);
        let out = reach + twig + bell_r * 0.4;
        let head = [
            centre[0] + dx * out,
            centre[1] + bell_h * 0.25,
            centre[2] + dz * out,
        ];
        let bell = prism(PrismSpec {
            sides: 4,
            top_radius: 0.0,
            phase_radians: angle,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Capped,
        })
        .fit(
            [head[0] - bell_r, head[1] - bell_h, head[2] - bell_r],
            [head[0] + bell_r, head[1], head[2] + bell_r],
        );
        m.try_add_solid(b, bell, swatch::GOLD, Look::Flat);
        let shoulder = offset_from(centre, dx, dz, reach * 0.7);
        m.try_add_solid(
            b,
            rod(shoulder, head, 0.018 * narrow, 3),
            t.leaf.darker(0.15),
            Look::Flat,
        );
    }

    // The remaining leaves: narrower blades spiralling up, each shorter than the one below.
    let upper = usize::from(lobes.saturating_sub(4));
    let mut shorter: Option<f32> = None;
    for k in 0..upper {
        let f = if upper <= 1 {
            0.0
        } else {
            k as f32 / (upper - 1) as f32
        };
        let base_f = 0.2 + 0.4 * (k as f32 + 0.5) / upper.max(1) as f32;
        let angle = spin + GOLDEN * (k as f32 + 4.0) + shape.range(-0.15, 0.15);
        let (dz, dx) = angle.sin_cos();
        let to_face = (width / 2.0 / dx.abs().max(1e-6)).min(length / 2.0 / dz.abs().max(1e-6));
        let from_base = (to_face - stalk_radius(base_f, foot) * 0.7).max(0.0);
        let mut span = from_base * (0.95 - 0.4 * f) * shape.range(0.97, 1.0);
        if let Some(prev) = shorter {
            span = span.min(prev * 0.96);
        }
        shorter = Some(span);
        let centre = centre_at(bounds, base_f, lean);
        let base = offset_from(centre, dx, dz, stalk_radius(base_f, foot) * 0.7);
        let mid = [
            base[0] + dx * span * 0.5,
            floor + (base_f + 0.1 * (1.0 - f)) * height,
            base[2] + dz * span * 0.5,
        ];
        let tip = [
            base[0] + dx * span,
            floor + (base_f + 0.03) * height,
            base[2] + dz * span,
        ];
        let leaf = blade(
            base,
            mid,
            tip,
            [-dz, dx],
            0.018 * span,
            0.1 * span * (1.0 - 0.25 * f),
        );
        m.try_add_solid(
            b,
            leaf,
            t.leaf(u32::try_from(k).unwrap_or(0) + 10),
            Look::Flat,
        );
    }

    // Node collars where the upper leaves join.
    for (k, here) in [0.3, 0.44, 0.58].into_iter().enumerate() {
        let delta = 0.018;
        let rings: Vec<([f32; 3], f32)> = [here - delta, here + delta]
            .into_iter()
            .map(|f| {
                (
                    centre_at(bounds, f, lean),
                    stalk_radius(f, foot) * 1.5 + narrow * 0.005,
                )
            })
            .collect();
        m.try_add_solid(
            b,
            tube(&rings, sides, PI / sides as f32),
            t.leaf(u32::try_from(k).unwrap_or(0) + 30),
            Look::Flat,
        );
    }
}

/// The stalk's centre, in metres, at height fraction `f`: bowed by `lean`, back to the
/// middle at the stalk's top and above it.
fn centre_at(bounds: Box3, f: f32, lean: [f32; 2]) -> [f32; 3] {
    let [_, height, _] = bounds.size();
    let [_, floor, _] = bounds.min();
    let [lx, lz] = lean;
    let bow = if f >= STALK_TOP {
        0.0
    } else {
        (PI * (f / STALK_TOP).clamp(0.0, 1.0)).sin()
    };
    [lx * bow, floor + f * height, lz * bow]
}

/// The stalk's radius at height fraction `f`, tapering from `foot` at the ground.
fn stalk_radius(f: f32, foot: f32) -> f32 {
    foot * (1.0 - 0.55 * (f / STALK_TOP).clamp(0.0, 1.0))
}

/// `p` moved by `d` along the horizontal direction (`dx`, `dz`).
fn offset_from(p: [f32; 3], dx: f32, dz: f32, d: f32) -> [f32; 3] {
    let [x, y, z] = p;
    [x + dx * d, y, z + dz * d]
}

/// The horizontal distance from `a` to `b`.
fn distance_xz(a: [f32; 3], b: [f32; 3]) -> f32 {
    let [ax, _, az] = a;
    let [bx, _, bz] = b;
    (bx - ax).hypot(bz - az)
}

/// An arching blade through `base`, `mid` and pointed `tip`, `half` wide at the base and
/// `broad` at the middle, across `side`.
fn blade(
    base: [f32; 3],
    mid: [f32; 3],
    tip: [f32; 3],
    side: [f32; 2],
    base_half: f32,
    broad: f32,
) -> Solid {
    let [sx, sz] = side;
    let wide = |p: [f32; 3], d: f32| offset_from(p, sx, sz, d);
    strip(
        &[wide(base, -base_half), wide(mid, -broad), tip],
        &[wide(base, base_half), wide(mid, broad), tip],
    )
}

/// A broad arched blade, its edges hanging below the midrib so it shows from the side.
fn folded(base: [f32; 3], mid: [f32; 3], tip: [f32; 3], side: [f32; 2], broad: f32) -> Solid {
    let [sx, sz] = side;
    let rib = [base, mid, tip];
    let edge = |d: f32| {
        let [x, y, z] = offset_from(mid, sx, sz, d);
        // Off the midrib at the foot, so no triangle there is empty.
        [
            offset_from(base, sx, sz, 0.1 * d),
            [x, y - 0.6 * broad, z],
            tip,
        ]
    };
    let mut leaf = strip(&edge(-broad), &rib);
    leaf.append(strip(&rib, &edge(broad)));
    leaf
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::build_row;
    use crate::testing::toml_row;

    const ROW: &str = r##"{ species = "flower_stalk", leaf = "#4c6a1e" }"##;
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
    fn the_highest_vertex_is_cream_at_the_box_height() {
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
        let gold = swatch::GOLD.0;
        let mut seen = false;
        for ((tri, _), colours) in built.triangles.iter().zip(&built.corner_colours) {
            for ([_, y, _], colour) in tri.iter().zip(colours.iter()) {
                if (y - top).abs() < 1e-5 {
                    seen = true;
                    assert_eq!(*colour, gold, "the apex is cream");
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
}
