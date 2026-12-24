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

pub(super) type V = [f32; 3];

pub(super) fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub(super) fn sub(a: V, b: V) -> V {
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
pub(super) type Tris = Vec<([V; 3], Paint)>;

/// The source's `buildSweepTubeGeometry`: rings of `sides` around `points`, capped both ends.
pub(super) fn sweep_tube(tris: &mut Tris, points: &[V], radii: &[f32], sides: usize, paint: Paint) {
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

/// Where one clump lies: its triangles in the tri list, its centre and `[x, y, z]` radii.
struct Clump {
    tris: Range<usize>,
    centre: V,
    radii: [f32; 3],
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
            let [rx, ry, rz] = clump.radii.map(|radius| radius * shrink);
            !clump.tris.contains(&at)
                && corners.iter().all(|&corner| {
                    let d = sub(corner, clump.centre);
                    (d[0] / rx).powi(2) + (d[1] / ry).powi(2) + (d[2] / rz).powi(2) < 1.0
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
    clump_xyz(tris, r, index, centre, [w, h, w], shades)
}

/// [`clump`] with its own radius on each axis.
fn clump_xyz(
    tris: &mut Tris,
    r: &Recipe,
    index: f32,
    centre: V,
    [rx, ry, rz]: [f32; 3],
    shades: &[Paint; 3],
) -> Clump {
    let (corners, faces) = rounded_icosahedron();
    let cluster_seed = r.seed + index * 101.0;
    let placed: Vec<V> = corners
        .iter()
        .map(|v| {
            let key = ((v[0] * 31.0 + v[1] * 47.0 + v[2] * 61.0) * 1000.0).round();
            let d = 1.0 + (hash01(cluster_seed, key, 11.0) * 2.0 - 1.0) * r.irregularity;
            add(centre, [v[0] * rx * d, v[1] * ry * d, v[2] * rz * d])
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
        radii: [rx, ry, rz],
    }
}

/// The plain pine's needles: 0x3B35's sampled leaf 171-176.
const NEEDLES: Paint = Paint {
    base: 168,
    dim: 3,
    bright: 8,
};

/// `tree:lowpoly:pine:<leaf>`'s needles: the round tree's leaf band `leaf`.
fn pine_needles(name: &str) -> Option<Paint> {
    let leaf = name.strip_prefix("tree:lowpoly:pine:")?;
    Some(round_variant(&format!("tree:lowpoly:round:olive:{leaf}"))?.leaf)
}

/// The game's pine (0x3B35): a trunk (bark 71) under three stacked cones in `needles`.
fn pine(needles: Paint) -> Tris {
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
            needles
        } else {
            Paint {
                dim: needles.dim + 1,
                ..needles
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

/// A box's `[width, height, depth]` over its longest side, as the generator names give them, so
/// a crown drawn round in these units is still round once the mesh is fitted to the box.
type Aspect = [f32; 3];

/// Parses the `<w>:<h>:<d>` tail of a layout name: three ratios in `0..=1`, the longest side
/// one (to two decimals).
fn parse_aspect(parts: &[&str]) -> Option<Aspect> {
    let [w, h, d] = parts else { return None };
    let aspect = [w, h, d].map(|part| part.parse::<f32>().ok());
    let [Some(w), Some(h), Some(d)] = aspect else {
        return None;
    };
    let longest = w.max(h).max(d);
    (w > 0.0 && h > 0.0 && d > 0.0 && (longest - 1.0).abs() < 0.011 && longest <= 1.011)
        .then_some([w, h, d])
}

/// The four leaf bands, lightest first.
const BANDS: [&str; 4] = ["light", "mid", "middark", "dark"];

/// One round crown of radius `rho` at `at`, both in the box's proportions: no stretch is left
/// for the fit to apply, so it stays round.
fn round_crown(
    tris: &mut Tris,
    r: &Recipe,
    index: f32,
    at: V,
    rho: f32,
    shades: &[Paint; 3],
) -> Clump {
    clump_xyz(tris, r, index, at, [rho; 3], shades)
}

/// `tree:lowpoly:scatter:<count>:<seed>:<w>:<h>:<d>`: `count` separate trunkless round crowns
/// scattered over the box (`aspect`), each in a hashed one of the four leaf bands, as the
/// game's patches of lone trees (0x03B5 and kin) mix shades.
fn scatter(count: u32, seed: u32, aspect: Aspect) -> Option<Tris> {
    if !(1..=32).contains(&count) || seed > 999 {
        return None;
    }
    let [w, h, d] = aspect;
    let base = round_variant("tree:lowpoly:round:olive:mid")?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a seed under 1000, a count under 33"
    )]
    let (seed_f, n) = (seed as f32 + 61.0, count as f32);
    let r = Recipe {
        seed: seed_f,
        irregularity: 0.06,
        ..base
    };
    let mut tris = Tris::new();
    // Radius and (x, z) of each crown placed so far.
    let mut placed: Vec<(f32, f32, f32)> = Vec::new();
    for k in 0..count {
        #[expect(clippy::cast_precision_loss, reason = "under 33")]
        let index = k as f32 + 1.0;
        let size = 0.35 / n.sqrt() * (0.7 + 0.6 * hash01(seed_f, index, 1.0));
        let rho = size.min(0.48 * h).min(0.45 * w.min(d));
        let mut spot = (rho, rho);
        // Dart throwing: the first of 40 darts clear of every crown, else the last.
        for attempt in 0..40u8 {
            let salt = 2.0 + f32::from(attempt) * 2.0;
            spot = (
                rho + (w - 2.0 * rho) * hash01(seed_f, index, salt),
                rho + (d - 2.0 * rho) * hash01(seed_f, index, salt + 1.0),
            );
            let clear = placed
                .iter()
                .all(|&(x, z, other)| (spot.0 - x).hypot(spot.1 - z) >= 1.3 * (rho + other));
            if clear {
                break;
            }
        }
        placed.push((spot.0, spot.1, rho));
    }
    // Spread the centres so the outermost crowns' edges meet the box's sides, which keeps the
    // fit from stretching them: only the centres move, never the sizes.
    let spread = |at: fn(&(f32, f32, f32)) -> f32, side: f32| -> Box<dyn Fn(f32) -> f32> {
        let first = placed.iter().min_by(|a, b| at(a).total_cmp(&at(b)));
        let last = placed.iter().max_by(|a, b| at(a).total_cmp(&at(b)));
        match (first, last) {
            (Some(first), Some(last)) if at(last) - at(first) > 1e-4 => {
                let (from, to) = (at(first), at(last));
                let (low, high) = (first.2, side - last.2);
                Box::new(move |v| low + (v - from) * (high - low) / (to - from))
            }
            _ => Box::new(move |_| side * 0.5),
        }
    };
    let x_at = spread(|c| c.0, w);
    let z_at = spread(|c| c.1, d);
    for (k, &(x, z, rho)) in placed.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "under 33")]
        let index = k as f32 + 1.0;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "0..4"
        )]
        let band = (hash01(seed_f, index, 5.0) * 4.0) as usize % 4;
        let shades =
            leaf_shades(round_variant(&format!("tree:lowpoly:round:olive:{}", BANDS[band]))?.leaf);
        let at = [x_at(x), h * 0.5, z_at(z)];
        round_crown(&mut tris, &r, index, at, rho, &shades);
    }
    Some(tris)
}

/// A closed block over the rectangle `corners` (world x, z, counter-clockwise from above) from
/// `y0` to `y1`, its faces turned outward.
fn block(tris: &mut Tris, corners: [[f32; 2]; 4], [y0, y1]: [f32; 2], paint: Paint) {
    let low = corners.map(|[x, z]| [x, y0, z]);
    let high = corners.map(|[x, z]| [x, y1, z]);
    let centre = mul(
        low.iter()
            .chain(&high)
            .fold([0.0; 3], |sum, &p| add(sum, p)),
        1.0 / 8.0,
    );
    let mut faces: Vec<[V; 3]> = vec![
        [low[0], low[1], low[2]],
        [low[0], low[2], low[3]],
        [high[0], high[1], high[2]],
        [high[0], high[2], high[3]],
    ];
    for k in 0..4 {
        let next = (k + 1) % 4;
        faces.push([low[k], low[next], high[next]]);
        faces.push([low[k], high[next], high[k]]);
    }
    for [a, b, c] in faces {
        let normal = cross(sub(b, a), sub(c, a));
        let outward = dot(normal, sub(mul(add(add(a, b), c), 1.0 / 3.0), centre)) >= 0.0;
        tris.push((if outward { [a, b, c] } else { [a, c, b] }, paint));
    }
}

/// `tree:lowpoly:edge:<leaf>[:diag|:anti][:thin]:<w>:<h>:<d>`: a forest edge, a canopy block
/// filling the box with round crowns studding its outer faces and its top, no trunks. Plain
/// runs along the box's longer side; `diag` runs corner to corner as `/` seen from above
/// (`x` falling as `z` rises), `anti` as `\`; `thin` is a single line of crowns. Crowns are
/// round in world units by `aspect`.
fn edge(leaf: &str, diag: Option<bool>, thin: bool, aspect: Aspect) -> Option<Tris> {
    let base = round_variant(&format!("tree:lowpoly:round:olive:{leaf}"))?;
    let r = Recipe {
        seed: 43.0,
        irregularity: 0.12,
        ..base
    };
    let shades = leaf_shades(r.leaf);
    let [w, h, d] = aspect;
    // Crown centres by level: `true` for the high row, which stands on the block's top.
    let mut spots: Vec<(f32, f32, bool)> = Vec::new();
    // The core block as a rectangle on the ground, [centre, along, across] half-extents.
    let (rho, core) = if let Some(mirror) = diag {
        let side = f32::midpoint(w, d);
        let rho = if thin { 0.08 * side } else { 0.13 * side }.min(0.45 * h);
        // End centres of the line, a crown radius in from the corners.
        let (start, end) = if mirror {
            ([w - rho, rho], [rho, d - rho])
        } else {
            ([rho, rho], [w - rho, d - rho])
        };
        let length = (end[0] - start[0]).hypot(end[1] - start[1]);
        let along = [(end[0] - start[0]) / length, (end[1] - start[1]) / length];
        let across = [-along[1], along[0]];
        let offsets: &[f32] = if thin {
            &[0.0]
        } else {
            &[-0.5 * rho, 0.5 * rho]
        };
        let step = if thin { 1.7 * rho } else { 1.5 * rho };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a few crowns"
        )]
        let steps = ((length / step).round() as usize).max(1);
        for (line, &offset) in offsets.iter().enumerate() {
            for k in 0..=steps {
                #[expect(clippy::cast_precision_loss, reason = "a few crowns")]
                let t = k as f32 / steps as f32 * length + if line == 1 { 0.5 * step } else { 0.0 };
                if t > length {
                    continue;
                }
                let x = start[0] + along[0] * t + across[0] * offset;
                let z = start[1] + along[1] * t + across[1] * offset;
                spots.push((x.clamp(rho, w - rho), z.clamp(rho, d - rho), true));
                if !thin {
                    spots.push((x.clamp(rho, w - rho), z.clamp(rho, d - rho), false));
                }
            }
        }
        let half = if thin { 0.7 * rho } else { 1.0 * rho };
        let (a, b) = (length * 0.5 + 0.5 * rho, half);
        let mid = [
            f32::midpoint(start[0], end[0]),
            f32::midpoint(start[1], end[1]),
        ];
        let corner = |sa: f32, sb: f32| {
            [
                (mid[0] + along[0] * a * sa + across[0] * b * sb).clamp(0.0, w),
                (mid[1] + along[1] * a * sa + across[1] * b * sb).clamp(0.0, d),
            ]
        };
        (
            rho,
            [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ],
        )
    } else {
        // Along x when the box is longer in x, else along z; `(u, v)` are along and across.
        let along_x = w >= d;
        let (long, short) = if along_x { (w, d) } else { (d, w) };
        let rho = if thin {
            (0.5 * short).min(0.45 * h)
        } else {
            (0.2 * long).min(0.35 * short).min(0.45 * h)
        };
        let to_world = |u: f32, v: f32| if along_x { (u, v) } else { (v, u) };
        let step = 1.5 * rho;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a few crowns"
        )]
        let columns = (((long - 2.0 * rho) / step).round().max(0.0) as usize) + 1;
        let rows = if thin || short - 2.0 * rho < 0.3 * rho {
            1
        } else {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a few rows"
            )]
            let rows = (((short - 2.0 * rho) / step).round().max(0.0) as usize) + 1;
            rows
        };
        for row in 0..rows {
            for column in 0..columns {
                #[expect(clippy::cast_precision_loss, reason = "a few crowns")]
                let (fu, fv) = (
                    if columns == 1 {
                        0.5
                    } else {
                        column as f32 / (columns - 1) as f32
                    },
                    if rows == 1 {
                        0.5
                    } else {
                        row as f32 / (rows - 1) as f32
                    },
                );
                let u = rho + (long - 2.0 * rho) * fu;
                let v = rho + (short - 2.0 * rho) * fv;
                let (x, z) = to_world(u, v);
                spots.push((x, z, true));
                let rim = row == 0 || row + 1 == rows || column == 0 || column + 1 == columns;
                if rim && !thin {
                    spots.push((x, z, false));
                }
            }
        }
        let inset = if thin { 0.3 * rho } else { 0.5 * rho };
        (
            rho,
            [
                [inset, inset],
                [w - inset, inset],
                [w - inset, d - inset],
                [inset, d - inset],
            ],
        )
    };
    let top = (h - 0.5 * rho).max(0.2 * h);
    let mut tris = Tris::new();
    block(&mut tris, core, [0.0, top], shades[1]);
    let low = rho.max(0.0);
    let mut clumps = Vec::new();
    for (k, &(x, z, high)) in spots.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a few dozen crowns")]
        let index = k as f32 + 1.0;
        let y = if high { h - rho } else { low.min(h - rho) };
        clumps.push(round_crown(&mut tris, &r, index, [x, y, z], rho, &shades));
    }
    drop_hidden(&mut tris, &clumps, r.irregularity);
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

/// Whether `name` is a scatter or edge layout.
fn is_layout(name: &str) -> bool {
    name.starts_with("tree:lowpoly:scatter:") || name.starts_with("tree:lowpoly:edge:")
}

/// The scatter or edge layout `name`'s tri list and box proportions, `None` for a bad part.
fn layout(name: &str) -> Option<(Tris, Aspect)> {
    if let Some(rest) = name.strip_prefix("tree:lowpoly:scatter:") {
        let parts: Vec<&str> = rest.split(':').collect();
        let [count, seed, aspect @ ..] = parts.as_slice() else {
            return None;
        };
        let aspect = parse_aspect(aspect)?;
        return Some((
            scatter(count.parse().ok()?, seed.parse().ok()?, aspect)?,
            aspect,
        ));
    }
    let rest = name.strip_prefix("tree:lowpoly:edge:")?;
    let mut parts: Vec<&str> = rest.split(':').collect();
    let leaf = parts.remove(0);
    let mut diag = None;
    let mut thin = false;
    while let Some(&flag) = parts.first() {
        match flag {
            "diag" => diag = Some(true),
            "anti" => diag = Some(false),
            "thin" => thin = true,
            _ => break,
        }
        parts.remove(0);
    }
    let aspect = parse_aspect(&parts)?;
    Some((edge(leaf, diag, thin, aspect)?, aspect))
}

/// The `name` tree in the unit box, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    // The box proportions a layout is drawn in, which its mesh keeps: the fit turns a mesh to
    // match the box's long side, so a mesh in the unit box would be turned for a z-long box.
    let mut proportions = [1.0; 3];
    let tris = match name {
        "tree:lowpoly:pine" => pine(NEEDLES),
        "strip:palms" => palm_strip(),
        _ => match (
            name.strip_prefix("tree:lowpoly:clump:"),
            name.strip_prefix("tree:lowpoly:poplar:"),
        ) {
            _ if name.starts_with("tree:lowpoly:pine:") => pine(pine_needles(name)?),
            (Some(leaf), _) => clump_trio(leaf)?,
            (None, Some(leaf)) => poplar(leaf)?,
            (None, None) if is_layout(name) => {
                let (tris, aspect) = layout(name)?;
                proportions = aspect;
                tris
            }
            (None, None) => build(&recipe(name)?),
        },
    };
    Some(fit(tris, proportions))
}

/// `tris` scaled into the box of `proportions`, grounded at y = 0, less any zero-area face.
pub(super) fn fit(tris: Tris, proportions: [f32; 3]) -> OpenModelMesh {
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
        let fitted = corners.map(|p| {
            [0, 1, 2].map(|k| ((p[k] - lo[k]) / (hi[k] - lo[k])).clamp(0.0, 1.0) * proportions[k])
        });
        let [a, b, c] = fitted;
        if super::area_squared(fitted) > 0.0 {
            tri(&mut mesh, a, b, c, paint);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::{Clump, Paint, Tris, drop_hidden, mesh, rounded_icosahedron};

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
                radii: [1.0, 1.0, 1.0],
            },
            Clump {
                tris: 4..5,
                centre: [1.6, 0.0, 0.0],
                radii: [1.0, 1.0, 1.0],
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
                mesh(&format!("tree:lowpoly:pine:{leaf}")).is_some(),
                "{leaf}"
            );
        }
        assert!(mesh("tree:lowpoly:pine:pink").is_none());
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
    fn every_layout_variant_has_a_mesh_and_a_bad_one_none() {
        let aspect = "1.00:0.40:0.50";
        for leaf in ["light", "mid", "middark", "dark"] {
            for flags in ["", "thin:", "diag:", "anti:thin:"] {
                let name = format!("tree:lowpoly:edge:{leaf}:{flags}{aspect}");
                assert!(mesh(&name).is_some(), "{name}");
            }
        }
        for bad in [
            "tree:lowpoly:scatter:0:1:1.00:0.20:1.00",
            "tree:lowpoly:scatter:33:1:1.00:0.20:1.00",
            "tree:lowpoly:scatter:8:1000:1.00:0.20:1.00",
            "tree:lowpoly:scatter:8:1",
            "tree:lowpoly:scatter:8:1:0.50:0.20:0.70",
            "tree:lowpoly:edge:pink:1.00:0.40:0.50",
            "tree:lowpoly:edge:mid",
            "tree:lowpoly:edge:mid:diag",
            "tree:lowpoly:edge:mid:1.00:0.40",
        ] {
            assert!(mesh(bad).is_none(), "{bad}");
        }
    }

    /// `scatter` places exactly `count` crowns, each one whole clump of faces.
    #[test]
    fn scatter_places_count_crowns() {
        let faces = rounded_icosahedron().1.len();
        for count in [1, 3, 8, 32] {
            let tree =
                mesh(&format!("tree:lowpoly:scatter:{count}:3:1.00:0.20:1.00")).expect("a scatter");
            assert_eq!(tree.triangles.len(), count * faces, "{count} crowns");
        }
    }

    /// In the box it names, every crown of a scatter is round: its height is within
    /// 0.8-1.25 of its width and of its depth, whatever the box's proportions.
    #[test]
    fn scattered_crowns_stay_round_in_the_box() {
        let faces = rounded_icosahedron().1.len();
        for aspect in [[1.0, 0.2, 1.0], [1.0, 0.18, 0.44], [0.71, 0.2, 1.0]] {
            let name = format!(
                "tree:lowpoly:scatter:8:1:{:.2}:{:.2}:{:.2}",
                aspect[0], aspect[1], aspect[2]
            );
            let tree = mesh(&name).expect("a scatter");
            for crown in tree.triangles.chunks(faces) {
                let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
                for (corners, _) in crown {
                    for corner in corners {
                        for k in 0..3 {
                            let at = corner[k];
                            lo[k] = lo[k].min(at);
                            hi[k] = hi[k].max(at);
                        }
                    }
                }
                let size = [0, 1, 2].map(|k| hi[k] - lo[k]);
                for (axis, side) in [(0, "width"), (2, "depth")] {
                    let ratio = size[1] / size[axis];
                    assert!(
                        (0.8..=1.25).contains(&ratio),
                        "{name}: a crown's height over its {side} is {ratio:.2}"
                    );
                }
            }
        }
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
