//! Forest edges and the palm strip. Their swept tubes, hash and jittered icosahedron crowns
//! are ported from the low-poly tree generator by Rand Monster contributors
//! (<https://github.com/pajama-studio/lowpoly-tree-generator>), without its boolean welding. `plants` builds on the swept tubes too.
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

use std::f32::consts::TAU;
use std::ops::Range;

use super::{OpenModelMesh, Paint, tri};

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

/// The crown paint of leaf band `leaf` (`light`, `mid`, `middark`, `dark`).
fn leaf_band(leaf: &str) -> Option<Paint> {
    let (dim, bright) = match leaf {
        "light" => (9, 16),
        "mid" => (6, 13),
        "middark" => (4, 10),
        "dark" => (1, 7),
        _ => return None,
    };
    Some(Paint {
        base: 168,
        dim,
        bright,
    })
}

/// The hash seed of a forest edge's crowns.
const CROWN_SEED: f32 = 43.0;

/// A crown corner's largest radius jitter, as a share of the radius.
const IRREGULARITY: f32 = 0.12;

/// Crown `index`: a jittered rounded icosahedron of radius `rho` at `centre`, in one of
/// `shades`; returns where it lies.
fn round_crown(tris: &mut Tris, index: f32, centre: V, rho: f32, shades: &[Paint; 3]) -> Clump {
    let (corners, faces) = rounded_icosahedron();
    let cluster_seed = CROWN_SEED + index * 101.0;
    let placed: Vec<V> = corners
        .iter()
        .map(|v| {
            let key = ((v[0] * 31.0 + v[1] * 47.0 + v[2] * 61.0) * 1000.0).round();
            let d = 1.0 + (hash01(cluster_seed, key, 11.0) * 2.0 - 1.0) * IRREGULARITY;
            add(centre, [v[0] * rho * d, v[1] * rho * d, v[2] * rho * d])
        })
        .collect();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "0..3"
    )]
    let shade = shades[(hash01(CROWN_SEED, index, 13.0) * 3.0) as usize % 3];
    let start = tris.len();
    for &[a, b, c] in &faces {
        tris.push(([placed[a], placed[b], placed[c]], shade));
    }
    Clump {
        tris: start..tris.len(),
        centre,
        radii: [rho; 3],
    }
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
    let shades = leaf_shades(leaf_band(leaf)?);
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
        clumps.push(round_crown(&mut tris, index, [x, y, z], rho, &shades));
    }
    drop_hidden(&mut tris, &clumps, IRREGULARITY);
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

/// The `tree:lowpoly:edge` layout or `strip:palms`, or `None` for another name. A layout's
/// mesh keeps the box proportions its name gives; the strip fills the unit box.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    if name == "strip:palms" {
        return Some(fit(palm_strip(), [1.0; 3]));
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
    // The fit turns a mesh to match the box's long side, so a mesh in the unit box would be
    // turned for a z-long box.
    let aspect = parse_aspect(&parts)?;
    Some(fit(edge(leaf, diag, thin, aspect)?, aspect))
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
    fn every_layout_variant_has_a_mesh_and_a_bad_one_none() {
        let aspect = "1.00:0.40:0.50";
        for leaf in ["light", "mid", "middark", "dark"] {
            for flags in ["", "thin:", "diag:", "anti:thin:"] {
                let name = format!("tree:lowpoly:edge:{leaf}:{flags}{aspect}");
                assert!(mesh(&name).is_some(), "{name}");
            }
        }
        for bad in [
            "tree:lowpoly:edge:mid:0.50:0.20:0.70",
            "tree:lowpoly:edge:pink:1.00:0.40:0.50",
            "tree:lowpoly:edge:mid",
            "tree:lowpoly:edge:mid:diag",
            "tree:lowpoly:edge:mid:1.00:0.40",
        ] {
            assert!(mesh(bad).is_none(), "{bad}");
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
