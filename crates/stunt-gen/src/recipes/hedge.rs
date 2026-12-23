//! The hedge recipe: a clipped hedge that reads as leaves rather than as a green block.
//!
//! Each arm is a dark core with foliage standing out of its sides and top.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::Face;

/// The hedge recipe.
#[derive(Clone, Copy, Debug)]
pub struct Hedge;

/// Which hedge a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// An L along the `+x` and `-z` edges of its box.
    Corner,
}

/// How the foliage is drawn (mock-up only).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Leaves,
    Clumps,
}

/// What a hedge row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which hedge it is.
    pub kind: Kind,
    /// How the foliage is drawn.
    pub style: Style,
}

/// An arm's thickness, as a share of the box.
const THICK: f32 = 0.12;

impl Recipe for Hedge {
    const NAME: &'static str = "hedge";
    const FLOOR: u32 = 24;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let size = bounds.size();
        let at = move |f: [f32; 3]| {
            [
                (f[0] - 0.5) * size[0],
                bounds.min()[1] + f[1] * size[1],
                (f[2] - 0.5) * size[2],
            ]
        };
        // Each arm's box in shares, and whether it runs along `z`.
        let arms = [
            ([1.0 - THICK, 0.0, 0.0], [1.0, 1.0, 1.0], true),
            ([0.0, 0.0, 0.0], [1.0 - 0.2 * THICK, 1.0, THICK], false),
        ];
        let mut rng = site.rng("leaves");
        match p.style {
            Style::Leaves => flecks(&arms, at, &mut rng, &mut budget, m),
            Style::Clumps => body(&arms, 1.0, 7, at, &mut rng, &mut budget, m),
        }
    }
}

const TONES: [Colour; 3] = [swatch::FOLIAGE, swatch::FOLIAGE_DARK, swatch::FOLIAGE_OLIVE];

type Arm = ([f32; 3], [f32; 3], bool);

/// A dark core per arm, clad in single leaves: one triangle each, lying on the top or a side
/// with its tip lifted off it.
fn flecks(
    arms: &[Arm; 2],
    at: impl Fn([f32; 3]) -> [f32; 3],
    rng: &mut Rng,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut frames = Vec::new();
    for &(lo, hi, along_z) in arms {
        let (a, b) = (at(lo), at(hi));
        let (long, across) = if along_z { (2, 0) } else { (0, 2) };
        let size = [0, 1, 2].map(|i| b[i] - a[i]);
        let pad = 0.14 * size[across];
        let (mut from, mut to) = (a, b);
        from[across] += pad;
        to[across] -= pad;
        to[1] -= pad;
        let mut core = Model::new();
        if let Ok(inner) = Box3::try_new(from, to) {
            core.add(Solid::box_(inner), swatch::FOLIAGE_DARK, Look::Flat);
        }
        m.try_add(budget, core);
        frames.push((from, to, long, across, pad, size));
    }
    let each = budget.left() / 2;
    for (from, to, long, across, pad, size) in frames {
        let length = to[long] - from[long];
        let thick = to[across] - from[across];
        let tall = to[1] - from[1];
        let round = thick + 2.0 * tall;
        let columns = (each / 4).max(1);
        for k in 0..each {
            // Evenly spaced round the arm's section and along it, then nudged.
            let column = k / 4;
            let step = length / columns as f32;
            let run = from[long] + step * (column as f32 + rng.range(0.0, 1.0));
            let girth = (((k % 4) as f32 + rng.range(0.1, 0.9)) / 4.0) * round;
            // The point on the surface, the way out of it, and the way round it.
            let (mut point, mut out, mut side) = (from, [0.0; 3], [0.0; 3]);
            point[long] = run;
            if girth < tall {
                point[1] = from[1] + girth;
                out[across] = -1.0;
                side[1] = 1.0;
            } else if girth < tall + thick {
                point[1] = to[1];
                point[across] = from[across] + (girth - tall);
                out[1] = 1.0;
                side[across] = 1.0;
            } else {
                point[1] = to[1] - (girth - tall - thick);
                point[across] = to[across];
                out[across] = 1.0;
                side[1] = 1.0;
            }
            let angle = rng.range(0.0, core::f32::consts::TAU);
            let leaf = 0.5 * size[across] * rng.range(0.75, 1.15);
            let lift = pad * rng.range(0.35, 1.0);
            let verts: Vec<[f32; 3]> = [
                (0.0f32, leaf, lift),
                (2.4, 0.62 * leaf, 0.006),
                (-2.4, 0.62 * leaf, 0.006),
            ]
            .iter()
            .map(|&(turn, reach, up)| {
                let (sin, cos) = (angle + turn).sin_cos();
                let mut v = point;
                v[long] += reach * cos;
                for i in 0..3 {
                    v[i] += side[i] * reach * sin + out[i] * up;
                }
                v[long] = v[long].clamp(from[long], to[long]);
                v[1] = v[1].clamp(from[1], from[1] + size[1]);
                v
            })
            .collect();
            let mut face = Face {
                v: [0, 1, 2],
                smooth: false,
            };
            if crate::solid::dot(crate::solid::facet([verts[0], verts[1], verts[2]]), out) < 0.0 {
                face.v = [0, 2, 1];
            }
            let pick = rng.unit();
            let tone = if pick < 0.48 {
                swatch::FOLIAGE
            } else if pick < 0.95 {
                swatch::FOLIAGE_OLIVE
            } else {
                swatch::GREEN
            };
            let mut child = Model::new();
            child.add(
                Solid {
                    verts,
                    faces: vec![face],
                },
                tone,
                Look::Flat,
            );
            m.try_add(budget, child);
        }
    }
}

/// The clipped outline of a leafy arm, as (across, height) shares of its box.
const OUTLINE: [[f32; 2]; 7] = [
    [0.08, 0.0],
    [0.0, 0.42],
    [0.14, 0.84],
    [0.5, 1.0],
    [0.86, 0.84],
    [1.0, 0.42],
    [0.92, 0.0],
];

/// Each arm as one lumpy length of hedge: its outline thrown in and out from ring to ring, each
/// facet its own green.
fn body(
    arms: &[Arm; 2],
    fill: f32,
    segments: u32,
    at: impl Fn([f32; 3]) -> [f32; 3],
    rng: &mut Rng,
    budget: &mut Budget,
    m: &mut Model,
) {
    let strips = u32::try_from(OUTLINE.len() - 1).unwrap_or(6);
    for &(lo, hi, along_z) in arms {
        let (a, b) = (at(lo), at(hi));
        let (long, across) = if along_z { (2, 0) } else { (0, 2) };
        let mut verts = Vec::new();
        for ring in 0..=segments {
            let inner = ring > 0 && ring < segments;
            let shift = if inner { rng.range(-0.08, 0.08) } else { 0.0 };
            let along = (ring as f32 + shift) / segments as f32;
            for [u, v] in OUTLINE {
                // Alternate rings stand out and draw in, by a random share.
                let deep = if ring % 2 == 0 { 0.01 } else { 0.05 };
                let u = 0.5 + (u - 0.5) * fill * (1.0 - rng.range(0.0, deep));
                let v = v * (0.3 + 0.7 * fill) * (1.0 - rng.range(0.0, deep * 0.8));
                let mut p = a;
                p[long] = a[long] + (b[long] - a[long]) * along;
                p[across] = a[across] + (b[across] - a[across]) * u;
                p[1] = a[1] + (b[1] - a[1]) * v;
                verts.push(p);
            }
        }
        let width = strips + 1;
        let mut faces = Vec::new();
        for ring in 0..segments {
            for k in 0..strips {
                let (p, q) = (ring * width + k, (ring + 1) * width + k);
                faces.extend([[p, p + 1, q + 1], [p, q + 1, q]]);
            }
        }
        for k in 1..strips {
            faces.push([0, k + 1, k]);
            let end = segments * width;
            faces.push([end, end + k, end + k + 1]);
        }
        // The outline runs one way round `long`; the arm along `x` is its mirror image.
        if !along_z {
            for f in &mut faces {
                f.swap(1, 2);
            }
        }
        let mut tones = [Vec::new(), Vec::new(), Vec::new()];
        for v in faces {
            let pick = (rng.unit() * 3.0) as usize % 3;
            tones[pick].push(Face { v, smooth: false });
        }
        let mut child = Model::new();
        for (faces, tone) in tones.into_iter().zip(TONES) {
            let solid = Solid {
                verts: verts.clone(),
                faces,
            };
            child.add(solid, tone, Look::Flat);
        }
        m.try_add(budget, child);
    }
}
