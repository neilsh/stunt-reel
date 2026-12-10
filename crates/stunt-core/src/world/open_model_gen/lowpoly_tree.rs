//! Faceted trees after the low-poly tree generator by Rand Monster contributors
//! (<https://github.com/pajama-studio/lowpoly-tree-generator>). The broadleaf, oak, birch
//! and willow recipes port its swept trunk, branch tubes and jittered icosahedron canopy,
//! without its boolean welding; the `round` crown of stacked rings is our own. Each part is
//! closed, and the tree is scaled into the unit box.
//!
//! The ported code is used under its licence:
//!
//! MIT License
//!
//! Copyright (c) 2026 Rand Monster contributors
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to deal
//! in the Software without restriction, including without limitation the rights
//! to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
//! copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in all
//! copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//! OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
//! SOFTWARE.

#![expect(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    reason = "ring, face and tip indices come from fixed tables and loops over their own lengths"
)]

use std::f32::consts::{PI, TAU};
use std::ops::Range;

use super::{OpenModelMesh, Paint, tri};

const LEAF: Paint = Paint {
    base: 168,
    dim: 2,
    bright: 14,
};
const BIRCH_LEAF: Paint = Paint {
    base: 168,
    dim: 0,
    bright: 15,
};
const BARK: Paint = Paint {
    base: 128,
    dim: 2,
    bright: 9,
};
const BIRCH_BARK: Paint = Paint {
    base: 0,
    dim: 4,
    bright: 14,
};

/// One tree's shape, in the source's parameter names and units (a tree about 3 high).
struct Recipe {
    height: f32,
    base_radius: f32,
    tip_radius: f32,
    taper_power: f32,
    bend: [f32; 2],
    sides: usize,
    sections: usize,
    branch_count: usize,
    branch_start: f32,
    branch_spacing: f32,
    branch_length: f32,
    branch_lift: f32,
    branch_arc: f32,
    branch_radius_scale: f32,
    secondary_count: usize,
    secondary_length: f32,
    secondary_lift: f32,
    secondary_split: f32,
    canopy_count: usize,
    canopy_radius: f32,
    canopy_height_scale: f32,
    canopy_spread: f32,
    canopy_vertical_spread: f32,
    canopy_lift: f32,
    canopy_shoulder: f32,
    irregularity: f32,
    /// Satellite clusters' height spread, a share of the canopy radius.
    canopy_layers: f32,
    seed: f32,
    leaf: Paint,
    bark: Paint,
}

const BROADLEAF: Recipe = Recipe {
    height: 2.7,
    base_radius: 0.3,
    tip_radius: 0.05,
    taper_power: 1.28,
    bend: [0.1, 0.0],
    sides: 7,
    sections: 7,
    branch_count: 3,
    branch_start: 0.45,
    branch_spacing: 0.1,
    branch_length: 1.1,
    branch_lift: 0.8,
    branch_arc: 0.2,
    branch_radius_scale: 0.7,
    secondary_count: 2,
    secondary_length: 0.55,
    secondary_lift: 0.7,
    secondary_split: 0.72,
    canopy_count: 6,
    canopy_radius: 0.75,
    canopy_height_scale: 0.72,
    canopy_spread: 0.92,
    canopy_vertical_spread: 0.72,
    canopy_lift: 0.1,
    canopy_shoulder: 0.18,
    irregularity: 0.14,
    canopy_layers: 0.35,
    seed: 17.0,
    leaf: LEAF,
    bark: BARK,
};

/// The game's tree trunks: grey-green or olive-brown ramps.
const GREY_BARK: Paint = Paint {
    base: 160,
    dim: 0,
    bright: 3,
};
const OLIVE_BARK: Paint = Paint {
    base: 112,
    dim: 0,
    bright: 4,
};

/// `tree:lowpoly:round:<bark>:<leaf>`: the round tree with the game's trunk ramp (`grey`,
/// `olive`) and leaf band (`light`, `mid`, `middark`, `dark`) of that shape.
fn round_variant(name: &str) -> Option<Recipe> {
    let rest = name.strip_prefix("tree:lowpoly:round:")?;
    let (bark, leaf) = rest.split_once(':')?;
    let bark = match bark {
        "grey" => GREY_BARK,
        "olive" => OLIVE_BARK,
        _ => return None,
    };
    let (dim, bright) = match leaf {
        "light" => (9, 16),
        "mid" => (6, 13),
        "middark" => (4, 10),
        "dark" => (1, 7),
        _ => return None,
    };
    let base = recipe("tree:lowpoly:round")?;
    Some(Recipe {
        bark,
        leaf: Paint {
            base: 168,
            dim,
            bright,
        },
        ..base
    })
}

/// The per-name recipe.
fn recipe(name: &str) -> Option<Recipe> {
    if name.starts_with("tree:lowpoly:round:") {
        return round_variant(name);
    }
    Some(match name {
        "tree:lowpoly:broadleaf" => BROADLEAF,
        "tree:lowpoly:round" => Recipe {
            height: 1.6,
            base_radius: 0.06,
            tip_radius: 0.05,
            taper_power: 1.0,
            bend: [0.0, 0.0],
            sides: 6,
            branch_count: 0,
            branch_start: 0.5,
            branch_spacing: 0.08,
            branch_length: 0.7,
            branch_lift: 1.0,
            branch_arc: 0.1,
            secondary_count: 0,
            canopy_count: 16,
            canopy_radius: 0.42,
            canopy_height_scale: 0.9,
            canopy_spread: 1.0,
            canopy_vertical_spread: 1.0,
            canopy_lift: 0.0,
            canopy_shoulder: 0.0,
            irregularity: 0.08,
            canopy_layers: 3.2,
            seed: 23.0,
            ..BROADLEAF
        },
        "tree:lowpoly:oak" => Recipe {
            height: 2.4,
            base_radius: 0.45,
            branch_count: 5,
            branch_start: 0.32,
            branch_spacing: 0.08,
            branch_length: 1.5,
            branch_lift: 0.45,
            branch_arc: 0.3,
            canopy_count: 9,
            canopy_radius: 0.8,
            canopy_height_scale: 0.6,
            canopy_vertical_spread: 0.5,
            seed: 31.0,
            ..BROADLEAF
        },
        "tree:lowpoly:birch" => Recipe {
            height: 3.4,
            base_radius: 0.16,
            tip_radius: 0.03,
            bend: [0.06, 0.04],
            sides: 6,
            branch_count: 4,
            branch_start: 0.4,
            branch_spacing: 0.12,
            branch_length: 0.6,
            branch_lift: 1.1,
            secondary_count: 1,
            secondary_length: 0.35,
            canopy_count: 7,
            canopy_radius: 0.45,
            canopy_height_scale: 1.0,
            canopy_spread: 0.75,
            canopy_vertical_spread: 0.95,
            canopy_shoulder: 0.05,
            seed: 5.0,
            leaf: BIRCH_LEAF,
            bark: BIRCH_BARK,
            ..BROADLEAF
        },
        "tree:lowpoly:willow" => Recipe {
            height: 2.6,
            base_radius: 0.36,
            bend: [0.2, -0.1],
            branch_count: 5,
            branch_start: 0.55,
            branch_spacing: 0.07,
            branch_length: 1.2,
            branch_lift: 0.35,
            branch_arc: 0.15,
            secondary_count: 3,
            secondary_lift: -0.4,
            canopy_count: 10,
            canopy_radius: 0.6,
            canopy_height_scale: 1.25,
            canopy_spread: 1.1,
            canopy_vertical_spread: 0.3,
            canopy_lift: -0.45,
            canopy_shoulder: -0.25,
            irregularity: 0.18,
            seed: 11.0,
            ..BROADLEAF
        },
        _ => return None,
    })
}

/// The source's `deterministic01`: a hash of `seed`, `index` and `salt` in `0..1`.
fn hash01(seed: f32, index: f32, salt: f32) -> f32 {
    let value =
        (f64::from(seed) * 12.9898 + (f64::from(index) + 1.0) * 78.233 + f64::from(salt) * 37.719)
            .sin()
            * 43_758.545_3;
    #[expect(clippy::cast_possible_truncation, reason = "a fraction in 0..1")]
    let fraction = (value - value.floor()) as f32;
    fraction
}

type V = [f32; 3];

fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V, s: f32) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V) -> V {
    mul(a, 1.0 / dot(a, a).sqrt().max(1e-9))
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// A tri list in tree units, painted, before fitting.
type Tris = Vec<([V; 3], Paint)>;

/// The source's `buildSweepTubeGeometry`: rings of `sides` around `points`, capped both ends.
fn sweep_tube(tris: &mut Tris, points: &[V], radii: &[f32], sides: usize, paint: Paint) {
    let mut rings: Vec<Vec<V>> = Vec::with_capacity(points.len());
    let mut normal: Option<V> = None;
    for (i, &point) in points.iter().enumerate() {
        let tangent = norm(sub(
            points[(i + 1).min(points.len() - 1)],
            points[i.saturating_sub(1)],
        ));
        let projected = normal.map(|n| sub(n, mul(tangent, dot(n, tangent))));
        let n = match projected {
            Some(p) if dot(p, p) > 1e-7 => norm(p),
            _ => {
                let seed = if tangent[1].abs() < 0.82 {
                    [0.0, 1.0, 0.0]
                } else {
                    [1.0, 0.0, 0.0]
                };
                norm(sub(seed, mul(tangent, dot(seed, tangent))))
            }
        };
        normal = Some(n);
        let binormal = norm(cross(tangent, n));
        #[expect(clippy::cast_precision_loss, reason = "a handful of sides")]
        let ring = (0..sides)
            .map(|j| {
                let angle = j as f32 / sides as f32 * TAU;
                add(
                    point,
                    add(
                        mul(n, angle.cos() * radii[i]),
                        mul(binormal, angle.sin() * radii[i]),
                    ),
                )
            })
            .collect();
        rings.push(ring);
    }
    for pair in rings.windows(2) {
        for j in 0..sides {
            let k = (j + 1) % sides;
            let [low, high] = pair else { continue };
            let (a, b, c, d) = (low[j], low[k], high[j], high[k]);
            tris.push(([a, b, c], paint));
            tris.push(([b, d, c], paint));
        }
    }
    let (first, last) = (&rings[0], &rings[rings.len() - 1]);
    for j in 0..sides {
        let k = (j + 1) % sides;
        tris.push(([points[0], first[k], first[j]], paint));
        tris.push(([points[points.len() - 1], last[j], last[k]], paint));
    }
}

/// The 12 corners and 20 faces of a unit icosahedron, faces wound outward.
fn icosahedron() -> ([V; 12], [[usize; 3]; 20]) {
    let t = f32::midpoint(1.0, 5.0f32.sqrt());
    let raw = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ];
    let faces = [
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    (raw.map(norm), faces)
}

/// The icosahedron split once: 42 corners on the unit sphere and 80 outward faces.
fn rounded_icosahedron() -> (Vec<V>, Vec<[usize; 3]>) {
    let (corners, faces) = icosahedron();
    let mut points: Vec<V> = corners.to_vec();
    let mut middle = std::collections::BTreeMap::new();
    let mut split = |a: usize, b: usize, points: &mut Vec<V>| -> usize {
        *middle.entry((a.min(b), a.max(b))).or_insert_with(|| {
            points.push(norm(mul(add(points[a], points[b]), 0.5)));
            points.len() - 1
        })
    };
    let mut out = Vec::with_capacity(80);
    for [a, b, c] in faces {
        let (ab, bc, ca) = (
            split(a, b, &mut points),
            split(b, c, &mut points),
            split(c, a, &mut points),
        );
        out.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
    }
    (points, out)
}

/// The trunk's centre line at `u` in `0..=1`: a peaked bend and a slight wave.
fn trunk_at(r: &Recipe, u: f32) -> V {
    let arc = (PI * u).sin();
    let wave = if r.bend == [0.0, 0.0] {
        0.0
    } else {
        (TAU * 1.25 * u).sin() * arc
    };
    [
        r.bend[0] * arc + 0.04 * wave,
        r.height * u,
        r.bend[1] * arc + 0.03 * wave,
    ]
}

fn trunk_radius(r: &Recipe, u: f32) -> f32 {
    lerp(r.base_radius, r.tip_radius, u.powf(r.taper_power))
}

/// One branch from `start` heading `angle` round `y`, `length` long.
struct Branch {
    points: Vec<V>,
    radii: Vec<f32>,
}

fn branch(start: V, radius: f32, angle: f32, length: f32, lift: f32, arc: f32) -> Branch {
    let segments = 4;
    let mut points = Vec::new();
    let mut radii = Vec::new();
    for j in 0..segments {
        #[expect(clippy::cast_precision_loss, reason = "four segments")]
        let u = j as f32 / (segments - 1) as f32;
        let reach = radius * 0.12 + length * u.powf(0.82);
        let rise = length * (lift * u + arc * (PI * u).sin());
        points.push(add(start, [angle.cos() * reach, rise, angle.sin() * reach]));
        radii.push(lerp(radius, (radius * 0.16).max(0.01), u.powf(1.15)));
    }
    Branch { points, radii }
}

/// The tree in tree units: trunk, branches and crown.
fn build(r: &Recipe) -> Tris {
    let mut tris = Tris::new();
    let trunk: Vec<V> = (0..=r.sections)
        .map(|i| {
            #[expect(clippy::cast_precision_loss, reason = "a few sections")]
            let u = i as f32 / r.sections as f32;
            trunk_at(r, u)
        })
        .collect();
    let trunk_radii: Vec<f32> = (0..=r.sections)
        .map(|i| {
            #[expect(clippy::cast_precision_loss, reason = "a few sections")]
            let u = i as f32 / r.sections as f32;
            trunk_radius(r, u)
        })
        .collect();
    sweep_tube(&mut tris, &trunk, &trunk_radii, r.sides, r.bark);

    let mut tips = vec![trunk[trunk.len() - 1]];
    for i in 0..r.branch_count {
        #[expect(clippy::cast_precision_loss, reason = "a few branches")]
        let (fi, count) = (i as f32, r.branch_count as f32);
        let u = (r.branch_start + fi * r.branch_spacing).clamp(0.16, 0.9);
        let angle = 0.35 + fi * TAU / count + ((fi + 1.0) * 2.731).sin() * 0.18;
        let length = r.branch_length * (1.0 + ((fi + 1.0) * 4.421).sin() * 0.18);
        let primary = branch(
            trunk_at(r, u),
            trunk_radius(r, u) * r.branch_radius_scale,
            angle,
            length,
            r.branch_lift,
            r.branch_arc,
        );
        sweep_tube(&mut tris, &primary.points, &primary.radii, 4, r.bark);
        if r.secondary_count == 0 {
            tips.push(primary.points[primary.points.len() - 1]);
        }
        for s in 0..r.secondary_count {
            #[expect(clippy::cast_precision_loss, reason = "a few branches")]
            let fs = s as f32;
            let at = 1 + s.min(1);
            let side = if s % 2 == 0 { 1.0 } else { -1.0 };
            let secondary = branch(
                primary.points[at],
                primary.radii[at] * 0.6,
                angle + side * r.secondary_split * (1.0 + 0.2 * fs),
                r.secondary_length,
                r.secondary_lift,
                0.12,
            );
            sweep_tube(&mut tris, &secondary.points, &secondary.radii, 3, r.bark);
            tips.push(secondary.points[secondary.points.len() - 1]);
        }
    }
    if r.canopy_layers > 1.0 {
        dome_crown(&mut tris, r);
    } else {
        crown(&mut tris, r, &tips);
    }
    tris
}

/// The source's `buildCanopyRecipe` and cluster geometry: one jittered icosahedron per
/// branch tip, then satellites round the tips' centroid.
fn crown(tris: &mut Tris, r: &Recipe, tips: &[V]) {
    #[expect(clippy::cast_precision_loss, reason = "a few tips")]
    let centroid = mul(
        tips.iter().fold([0.0; 3], |s, &p| add(s, p)),
        1.0 / tips.len() as f32,
    );
    let (corners, faces) = icosahedron();
    let count = r.canopy_count.max(tips.len());
    for i in 0..count {
        #[expect(clippy::cast_precision_loss, reason = "a few clusters")]
        let fi = i as f32;
        let anchor = tips.get(i).copied().unwrap_or_else(|| {
            #[expect(clippy::cast_precision_loss, reason = "a few clusters")]
            let angle = fi * TAU / count as f32;
            let reach = r.canopy_radius * (0.55 + hash01(r.seed, fi, 1.0) * 0.35);
            add(
                centroid,
                [
                    angle.cos() * reach,
                    (hash01(r.seed, fi, 2.0) - 0.3) * r.canopy_radius * r.canopy_layers,
                    angle.sin() * reach,
                ],
            )
        });
        let size = 1.0 + (hash01(r.seed, fi, 3.0) * 2.0 - 1.0) * 0.18;
        let scale = [
            r.canopy_radius * size * (0.9 + hash01(r.seed, fi, 4.0) * 0.22),
            r.canopy_radius * size * r.canopy_height_scale,
            r.canopy_radius * size * 0.9 * (0.9 + hash01(r.seed, fi, 5.0) * 0.22),
        ];
        let center = [
            centroid[0] + (anchor[0] - centroid[0]) * r.canopy_spread,
            centroid[1]
                + (anchor[1] - centroid[1]) * r.canopy_vertical_spread
                + r.canopy_lift
                + (hash01(r.seed, fi, 6.0) - 0.5) * r.canopy_radius * 0.12,
            centroid[2] + (anchor[2] - centroid[2]) * r.canopy_spread,
        ];
        let yaw = hash01(r.seed, fi, 8.0) * TAU;
        let cluster_seed = r.seed + fi * 101.0;
        let placed = corners.map(|v| {
            let key = ((v[0] * 31.0 + v[1] * 47.0 + v[2] * 61.0) * 1000.0).round();
            let distortion = 1.0 + (hash01(cluster_seed, key, 11.0) * 2.0 - 1.0) * r.irregularity;
            let shoulder = 1.0 + r.canopy_shoulder * v[1];
            let local = [
                v[0] * shoulder * scale[0] * distortion,
                v[1] * scale[1] * distortion,
                v[2] * shoulder * scale[2] * distortion,
            ];
            let (s, c) = yaw.sin_cos();
            add(
                center,
                [
                    local[0] * c - local[2] * s,
                    local[1],
                    local[0] * s + local[2] * c,
                ],
            )
        });
        for [a, b, c] in faces {
            tris.push(([placed[a], placed[b], placed[c]], r.leaf));
        }
    }
}

/// A crown like the game's round trees: clumps on stacked rings of an upright ellipsoid
/// centred on the trunk, so the tree stays symmetric and the crown hangs low.
fn dome_crown(tris: &mut Tris, r: &Recipe) {
    let shades = leaf_shades(r.leaf);
    let centre_y = r.height * 0.85;
    let half_h = r.height * 0.68;
    let half_w = r.height * 0.5;
    let blob = half_w * r.canopy_radius;
    let rings: [(f32, usize); 5] = [(-0.7, 3), (-0.3, 6), (0.15, 7), (0.55, 4), (0.88, 1)];
    let mut clumps = Vec::new();
    let mut index = 0.0f32;
    for (k, &(y, count)) in rings.iter().enumerate() {
        let across = (1.0 - y * y).sqrt();
        for j in 0..count {
            index += 1.0;
            #[expect(clippy::cast_precision_loss, reason = "a few clumps")]
            let angle =
                (j as f32 + 0.5 * k as f32 + hash01(r.seed, index, 7.0) * 0.4) * TAU / count as f32;
            let reach = if count == 1 {
                0.0
            } else {
                (half_w - blob * (0.6 + 0.4 * across)) * across
            };
            let centre = [
                angle.cos() * reach,
                centre_y + y * (half_h - blob * r.canopy_height_scale),
                angle.sin() * reach,
            ];
            let size = blob * (0.6 + 0.4 * across) * (0.85 + hash01(r.seed, index, 3.0) * 0.3);
            clumps.push(clump(
                tris,
                r,
                index,
                centre,
                [size, size * r.canopy_height_scale],
                &shades,
            ));
        }
    }
    drop_hidden(tris, &clumps, r.irregularity);
}

/// Where one clump lies: its triangles in the tri list, its centre and `[width, height]`
/// radii.
struct Clump {
    tris: Range<usize>,
    centre: V,
    radii: [f32; 2],
}

/// Drops each triangle whose corners all lie inside one clump other than its own, so it is
/// hidden in the crown from every side. The test shrinks the clump to the ellipsoid inside its
/// faces at the least jitter, `1 - irregularity` of [`clump_inradius`].
fn drop_hidden(tris: &mut Tris, clumps: &[Clump], irregularity: f32) {
    let shrink = (1.0 - irregularity) * clump_inradius();
    let mut index = 0;
    tris.retain(|(corners, _)| {
        let at = index;
        index += 1;
        !clumps.iter().any(|clump| {
            let [w, h] = clump.radii.map(|radius| radius * shrink);
            !clump.tris.contains(&at)
                && corners.iter().all(|&corner| {
                    let d = sub(corner, clump.centre);
                    (d[0] / w).powi(2) + (d[1] / h).powi(2) + (d[2] / w).powi(2) < 1.0
                })
        })
    });
}

/// The distance from the centre of [`rounded_icosahedron`] to its nearest face plane: the
/// radius of the largest sphere inside it.
fn clump_inradius() -> f32 {
    let (corners, faces) = rounded_icosahedron();
    faces
        .iter()
        .map(|&[a, b, c]| {
            let normal = norm(cross(
                sub(corners[b], corners[a]),
                sub(corners[c], corners[a]),
            ));
            dot(normal, corners[a]).abs()
        })
        .fold(1.0, f32::min)
}

/// The game's crowns mix light and dark clumps: three levels of the `leaf` ramp.
fn leaf_shades(leaf: Paint) -> [Paint; 3] {
    [
        leaf,
        Paint {
            bright: leaf.bright.saturating_sub(3),
            ..leaf
        },
        Paint {
            dim: leaf.dim + 2,
            ..leaf
        },
    ]
}

/// Clump `index` of `r`: a jittered rounded icosahedron at `centre`, `[width, height]` in
/// radius, in one of `shades`; returns where it lies.
fn clump(
    tris: &mut Tris,
    r: &Recipe,
    index: f32,
    centre: V,
    [w, h]: [f32; 2],
    shades: &[Paint; 3],
) -> Clump {
    let (corners, faces) = rounded_icosahedron();
    let cluster_seed = r.seed + index * 101.0;
    let placed: Vec<V> = corners
        .iter()
        .map(|v| {
            let key = ((v[0] * 31.0 + v[1] * 47.0 + v[2] * 61.0) * 1000.0).round();
            let d = 1.0 + (hash01(cluster_seed, key, 11.0) * 2.0 - 1.0) * r.irregularity;
            add(centre, [v[0] * w * d, v[1] * h * d, v[2] * w * d])
        })
        .collect();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "0..3"
    )]
    let shade = shades[(hash01(r.seed, index, 13.0) * 3.0) as usize % 3];
    let start = tris.len();
    for &[a, b, c] in &faces {
        tris.push(([placed[a], placed[b], placed[c]], shade));
    }
    Clump {
        tris: start..tris.len(),
        centre,
        radii: [w, h],
    }
}

/// The game's pine (0x3B35): a trunk under three stacked cones, sampled leaf 171-176 and
/// bark 71.
fn pine() -> Tris {
    const NEEDLES: Paint = Paint {
        base: 168,
        dim: 3,
        bright: 8,
    };
    const PINE_BARK: Paint = Paint {
        base: 64,
        dim: 5,
        bright: 9,
    };
    let mut tris = Tris::new();
    sweep_tube(
        &mut tris,
        &[[0.0, 0.0, 0.0], [0.0, 1.2, 0.0]],
        &[0.12, 0.09],
        6,
        PINE_BARK,
    );
    // (bottom, top, radius) of each tier, after the original's side view.
    for (k, (y0, y1, radius)) in [(1.0, 2.6, 1.0), (2.2, 3.7, 0.75), (3.4, 5.0, 0.5)]
        .into_iter()
        .enumerate()
    {
        let shade = if k % 2 == 0 {
            NEEDLES
        } else {
            Paint {
                dim: NEEDLES.dim + 1,
                ..NEEDLES
            }
        };
        sweep_tube(
            &mut tris,
            &[[0.0, y0, 0.0], [0.0, y1, 0.0]],
            &[radius, 0.0],
            8,
            shade,
        );
    }
    tris
}

/// `tree:lowpoly:poplar:<leaf>`: the sparse poplars (0x3B36-0x3B38), separate small clumps
/// on short branches up a visible trunk, in the round tree's leaf bands.
fn poplar(leaf: &str) -> Option<Tris> {
    const POPLAR_BARK: Paint = Paint {
        base: 64,
        dim: 5,
        bright: 10,
    };
    let base = round_variant(&format!("tree:lowpoly:round:olive:{leaf}"))?;
    let r = Recipe {
        seed: 29.0,
        irregularity: 0.1,
        ..base
    };
    let shades = leaf_shades(r.leaf);
    let mut tris = Tris::new();
    let height = 6.0;
    sweep_tube(
        &mut tris,
        &[[0.0, 0.0, 0.0], [0.0, height, 0.0]],
        &[0.09, 0.04],
        6,
        POPLAR_BARK,
    );
    // (height share, clumps, reach, clump radius) from the bottom tier up, a narrow spire.
    let tiers: [(f32, usize, f32, f32); 6] = [
        (0.42, 4, 0.75, 0.32),
        (0.55, 3, 0.6, 0.34),
        (0.66, 4, 0.5, 0.33),
        (0.77, 3, 0.42, 0.3),
        (0.87, 2, 0.3, 0.28),
        (0.96, 1, 0.0, 0.25),
    ];
    let mut index = 0.0f32;
    for (k, &(u, count, reach, radius)) in tiers.iter().enumerate() {
        for j in 0..count {
            index += 1.0;
            #[expect(clippy::cast_precision_loss, reason = "a few clumps")]
            let angle =
                (j as f32 + 0.5 * k as f32 + hash01(r.seed, index, 7.0) * 0.3) * TAU / count as f32;
            let y = height * u;
            let centre = [angle.cos() * reach, y, angle.sin() * reach];
            if reach > 0.0 {
                let start = [0.0, y - 0.35, 0.0];
                sweep_tube(&mut tris, &[start, centre], &[0.03, 0.015], 3, POPLAR_BARK);
            }
            clump(
                &mut tris,
                &r,
                index,
                centre,
                [radius, radius * 1.25],
                &shades,
            );
        }
    }
    Some(tris)
}

/// `tree:lowpoly:clump:<leaf>`: the forest's bush clumps (0x075C-0x076F), three trunkless
/// round crowns on the ground in the round tree's leaf bands.
fn clump_trio(leaf: &str) -> Option<Tris> {
    let base = round_variant(&format!("tree:lowpoly:round:olive:{leaf}"))?;
    let r = Recipe { seed: 37.0, ..base };
    let shades = leaf_shades(r.leaf);
    let mut tris = Tris::new();
    // (x, z, radius, height) of each crown, as the prism clump placed them.
    let crowns: [(f32, f32, f32, f32); 3] = [
        (0.32, 0.38, 0.32, 1.0),
        (0.70, 0.32, 0.30, 0.75),
        (0.62, 0.72, 0.28, 0.60),
    ];
    for (k, &(x, z, radius, height)) in crowns.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "three crowns")]
        let index = (k + 1) as f32;
        clump(
            &mut tris,
            &r,
            index,
            [x, height / 2.0, z],
            [radius, height / 2.0],
            &shades,
        );
    }
    Some(tris)
}

/// Grass crossed corner to corner by a sand strip, with four palms where 0x04F7 has them,
/// sampled grass 192-194, sand 83, trunks 67-75. In unit coordinates.
fn palm_strip() -> Tris {
    const GRASS: Paint = Paint {
        base: 192,
        dim: 0,
        bright: 0,
    };
    const STRIP: Paint = Paint {
        base: 80,
        dim: 3,
        bright: 3,
    };
    const PALM_BARK: Paint = Paint {
        base: 64,
        dim: 3,
        bright: 11,
    };
    const FRONDS: Paint = Paint {
        base: 192,
        dim: 1,
        bright: 4,
    };
    let mut tris = Tris::new();
    let up = |[x, z]: [f32; 2]| [1.0 - x, 0.0, z];
    let ground = |tris: &mut Tris, a: [f32; 2], b: [f32; 2], c: [f32; 2], paint: Paint| {
        tris.push(([up(a), up(b), up(c)], paint));
    };
    // The strip, 0.2 wide, from the (1, 0) corner to the (0, 1) corner; grass either side.
    // Laid out from (0, 0) to (1, 1), then mirrored in x by `up`.
    let w = 0.14;
    let strip = [
        [0.0, 0.0],
        [w, 0.0],
        [1.0, 1.0 - w],
        [1.0, 1.0],
        [1.0 - w, 1.0],
        [0.0, w],
    ];
    ground(&mut tris, strip[0], strip[1], strip[2], STRIP);
    ground(&mut tris, strip[0], strip[2], strip[3], STRIP);
    ground(&mut tris, strip[0], strip[3], strip[4], STRIP);
    ground(&mut tris, strip[0], strip[4], strip[5], STRIP);
    ground(&mut tris, strip[1], [1.0, 0.0], strip[2], GRASS);
    ground(&mut tris, strip[5], strip[4], [0.0, 1.0], GRASS);
    // (x, z, height) of each palm, from the original's top and front views.
    for (i, (x, z, h)) in [
        (0.77, 0.77, 1.0),
        (0.57, 0.77, 1.0),
        (0.77, 0.57, 0.75),
        (0.38, 0.38, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        #[expect(clippy::cast_precision_loss, reason = "four palms")]
        let lean = 0.4 + i as f32 * 1.7;
        let top = [x + lean.cos() * 0.02, h - 0.04, z + lean.sin() * 0.02];
        sweep_tube(
            &mut tris,
            &[[x, 0.0, z], [x, h * 0.5, z], top],
            &[0.025, 0.018, 0.012],
            5,
            PALM_BARK,
        );
        for f in 0..6 {
            #[expect(clippy::cast_precision_loss, reason = "six fronds")]
            let a = lean + f as f32 * TAU / 6.0;
            let (s, c) = a.sin_cos();
            let tip = [top[0] + c * 0.11, top[1] - 0.09, top[2] + s * 0.11];
            let mid = [top[0] + c * 0.06, top[1] + 0.03, top[2] + s * 0.06];
            let side = [-s * 0.025, 0.0, c * 0.025];
            let (l, r) = (add(mid, side), sub(mid, side));
            // Both faces of each frond, so it shows from above and below.
            for (p, q) in [(l, r), (r, l)] {
                tris.push(([top, p, tip], FRONDS));
                tris.push(([top, tip, q], FRONDS));
            }
        }
    }
    tris
}

/// The `name` tree in the unit box, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let tris = match name {
        "tree:lowpoly:pine" => pine(),
        "strip:palms" => palm_strip(),
        _ => match (
            name.strip_prefix("tree:lowpoly:clump:"),
            name.strip_prefix("tree:lowpoly:poplar:"),
        ) {
            (Some(leaf), _) => clump_trio(leaf)?,
            (None, Some(leaf)) => poplar(leaf)?,
            (None, None) => build(&recipe(name)?),
        },
    };
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for (corners, _) in &tris {
        for p in corners {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
    }
    // Ground the trunk: drop anything below y = 0 by starting the box there.
    lo[1] = 0.0;
    let mut mesh = OpenModelMesh::default();
    for (corners, paint) in tris {
        let fitted =
            corners.map(|p| [0, 1, 2].map(|k| ((p[k] - lo[k]) / (hi[k] - lo[k])).clamp(0.0, 1.0)));
        let [a, b, c] = fitted;
        if super::area_squared(fitted) > 0.0 {
            tri(&mut mesh, a, b, c, paint);
        }
    }
    Some(mesh)
}

#[cfg(test)]
mod tests {
    use super::{Clump, Paint, Tris, drop_hidden, mesh};

    /// A face wholly inside a clump not its own goes, a trunk face too; one inside only its own
    /// clump, poking out of the other, or only within its jitter margin, stays.
    #[test]
    fn a_face_inside_another_clump_is_dropped() {
        let paint = Paint {
            base: 0,
            dim: 0,
            bright: 0,
        };
        let face = |at: [f32; 3]| ([at, at, at], paint);
        let mut tris: Tris = vec![
            // A trunk face inside clump 0.
            face([0.0, 0.0, 0.0]),
            // Clump 0's: at its own centre, inside clump 1, then with its centre inside clump 1
            // but a corner out of it.
            face([0.1, 0.0, 0.0]),
            face([1.5, 0.0, 0.0]),
            ([[1.8, 0.0, 0.0], [1.8, 0.1, 0.0], [0.5, 0.0, 0.0]], paint),
            // Clump 1's: inside clump 0 but past its shrunk radius.
            face([0.95, 0.0, 0.0]),
        ];
        let clumps = [
            Clump {
                tris: 1..4,
                centre: [0.0, 0.0, 0.0],
                radii: [1.0, 1.0],
            },
            Clump {
                tris: 4..5,
                centre: [1.6, 0.0, 0.0],
                radii: [1.0, 1.0],
            },
        ];
        drop_hidden(&mut tris, &clumps, 0.1);
        let kept: Vec<f32> = tris.iter().map(|(c, _)| c[0][0]).collect();
        assert_eq!(kept, [0.1, 1.8, 0.95]);
    }

    #[test]
    fn every_round_variant_has_a_mesh_and_a_bad_one_none() {
        for bark in ["grey", "olive"] {
            for leaf in ["light", "mid", "middark", "dark"] {
                let name = format!("tree:lowpoly:round:{bark}:{leaf}");
                let tree = mesh(&name).expect("a known variant has a mesh");
                // 1,776 before the faces hidden inside other clumps were dropped.
                assert!(
                    (1_400..1_600).contains(&tree.triangles.len()),
                    "{name} has its rounded clumps, less the hidden faces"
                );
            }
        }
        assert!(mesh("tree:lowpoly:round:pink:mid").is_none());
        assert!(mesh("tree:lowpoly:round:grey").is_none());
    }

    #[test]
    fn pine_poplars_and_palm_strip_have_meshes() {
        assert!(mesh("tree:lowpoly:pine").is_some());
        for leaf in ["light", "mid", "middark", "dark"] {
            assert!(
                mesh(&format!("tree:lowpoly:poplar:{leaf}")).is_some(),
                "{leaf}"
            );
        }
        assert!(mesh("tree:lowpoly:poplar:pink").is_none());
        assert!(mesh("tree:lowpoly:poplar").is_none());
    }

    #[test]
    fn every_clump_variant_has_a_mesh_and_a_bad_one_none() {
        for leaf in ["light", "mid", "middark", "dark"] {
            let tree = mesh(&format!("tree:lowpoly:clump:{leaf}")).expect("a known band");
            assert!(tree.triangles.len() >= 3 * 80, "{leaf}");
        }
        assert!(mesh("tree:lowpoly:clump:pink").is_none());
        assert!(mesh("tree:lowpoly:clump").is_none());
    }

    #[test]
    fn palm_strip_palms_are_closed() {
        use std::collections::BTreeMap;
        let strip = mesh("strip:palms").expect("a mesh");
        let mut edges = BTreeMap::new();
        #[expect(clippy::cast_possible_truncation, reason = "unit-box corners")]
        let key = |p: [f32; 3]| p.map(|v| (v * 10_000.0).round() as i32);
        // The ground is flat grass (192) and sand (83); everything else is a palm.
        for (corners, paint) in &strip.triangles {
            if matches!(paint, 192 | 83) {
                continue;
            }
            let [a, b, c] = corners.map(key);
            for (s, e) in [(a, b), (b, c), (c, a)] {
                *edges
                    .entry(if s < e { (s, e) } else { (e, s) })
                    .or_insert(0u32) += 1;
            }
        }
        assert!(!edges.is_empty());
        for (edge, count) in edges {
            assert!(
                count % 2 == 0,
                "palm edge {edge:?} borders {count} triangles"
            );
        }
    }
}
