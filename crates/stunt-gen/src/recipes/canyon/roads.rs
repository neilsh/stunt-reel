//! Sand mesas, roads and tunnels: hexahedron blocks, the roads painted on them and pointed peaks.

use super::features::Stone;
use super::{Piece, TOP, WALL, point, rock};
use crate::parts::rock::{Profile, Rock, rock as loft, surface};
use crate::prelude::*;
use crate::solid::{dot, facet, facing};

/// Whether a face's normal shows it has no area.
fn bare(tri: &[[f32; 3]; 3]) -> bool {
    let n = facet(*tri);
    dot(n, n) < 1e-9
}

/// Adds one triangle of `quad`'s face in `ramp` tones, or skips it when it has no area.
fn add_rock(
    tri: [[f32; 3]; 3],
    out: [f32; 3],
    ramp: &[Colour; 4],
    rng: &mut Rng,
    model: &mut Model,
) {
    if !bare(&tri) {
        rock(tri, out, 0.0, ramp, rng, model);
    }
}

/// Adds one flat triangle, or skips it when it has no area.
fn add_flat(tri: [[f32; 3]; 3], out: [f32; 3], colour: Colour, model: &mut Model) {
    if !bare(&tri) {
        model.add(facing(&tri, out), colour, Look::Flat);
    }
}

/// A low concrete hexahedron through `pts`, its corners as [`block_piece`]'s.
pub(super) fn sill(b: Box3, pts: &[[f32; 3]; 8], rng: &mut Rng) -> Model {
    block(b, pts, Some(swatch::CONCRETE), &WALL, rng)
}

/// The mean of the points `of`.
fn mean<const N: usize>(of: &[[f32; 3]; N]) -> [f32; 3] {
    #[expect(clippy::cast_precision_loss, reason = "a face has a few corners")]
    let n = N as f32;
    of.iter().fold([0.0; 3], |[p, q, h], &[a, b, c]| {
        [p + a / n, q + b / n, h + c / n]
    })
}

/// The point `share` of the way from `a` to `b`.
fn toward([ap, aq, ah]: [f32; 3], [bp, bq, bh]: [f32; 3], share: f32) -> [f32; 3] {
    [
        ap + (bp - ap) * share,
        aq + (bq - aq) * share,
        ah + (bh - ah) * share,
    ]
}

/// Whether a face is large enough to break about a centre.
fn big([first, second, third, fourth]: &[[f32; 3]; 4]) -> bool {
    let [ap, aq, ah] = *first;
    let [bp, bq, bh] = *second;
    let edge = (bp - ap).hypot(bq - aq).hypot(bh - ah);
    let heights = [ah, bh, third[2], fourth[2]];
    let low = heights.iter().copied().fold(f32::MAX, f32::min);
    let high = heights.iter().copied().fold(f32::MIN, f32::max);
    edge > 0.25 || high - low > 0.25
}

/// One hexahedron from the shares `pts`: bottom four, then top four, each near-left,
/// far-left, far-right, near-right. Side faces in `ramp` tones (or `flat` throughout), a
/// level top in [`TOP`]; larger side faces fan about a slightly inset centre.
fn block(
    b: Box3,
    pts: &[[f32; 3]; 8],
    flat: Option<Colour>,
    ramp: &[Colour; 4],
    rng: &mut Rng,
) -> Model {
    let mut model = Model::new();
    let corner = |[p, q, h]: [f32; 3]| point(b, p, q, h);
    let middle = mean(pts);
    let centre = corner(middle);
    let [nl, fl, fr, nr, top_nl, top_fl, top_fr, top_nr] = *pts;
    let faces = [
        [nl, fl, fr, nr],
        [top_nl, top_fl, top_fr, top_nr],
        [nl, fl, top_fl, top_nl],
        [fl, fr, top_fr, top_fl],
        [fr, nr, top_nr, top_fr],
        [nr, nl, top_nl, top_nr],
    ];
    let level_top = [top_fl, top_fr, top_nr]
        .iter()
        .all(|s| (s[2] - top_nl[2]).abs() < 1e-6);
    for (fi, face) in faces.iter().enumerate() {
        let quad = face.map(corner);
        let [face_x, face_y, face_z] = corner(mean(face));
        let [x, y, z] = centre;
        let out = match (flat, fi) {
            (_, 0) => [0.0, -1.0, 0.0],
            (Some(_), 1) => [0.0, 1.0, 0.0],
            _ => [face_x - x, face_y - y, face_z - z],
        };
        let [first, second, third, fourth] = quad;
        // Bigger side faces fan about their inset centre; the rest lie plain.
        let tris: Vec<[[f32; 3]; 3]> = if fi >= 2 && big(face) {
            let [p, q, h] = toward(mean(face), middle, 0.18);
            let mid = corner([
                (p + rng.range(-0.012, 0.012)).clamp(0.0, 1.0),
                (q + rng.range(-0.012, 0.012)).clamp(0.0, 1.0),
                (h + rng.range(-0.01, 0.01)).clamp(0.0, 1.0),
            ]);
            quad.iter()
                .zip(quad.iter().cycle().skip(1))
                .map(|(&a, &c)| [mid, a, c])
                .collect()
        } else {
            vec![[first, second, third], [first, third, fourth]]
        };
        for tri in tris {
            if let Some(colour) = flat {
                add_flat(tri, out, colour, &mut model);
            } else if fi == 1 && level_top {
                add_flat(tri, [0.0, 1.0, 0.0], TOP, &mut model);
            } else {
                add_rock(tri, out, ramp, rng, &mut model);
            }
        }
    }
    if flat.is_none() {
        model.ground(GroundKind::Plain, |colour| colour == TOP.0);
    }
    model
}

/// The hexahedron `pts` as a piece's model, shaded with `ramp`.
pub(super) fn block_piece(
    b: Box3,
    pts: &[[f32; 3]; 8],
    ramp: &[Colour; 4],
    rng: &mut Rng,
) -> Model {
    block(b, pts, None, ramp, rng)
}

/// Paints a road on the level faces of `m` over these `p` and `q` ranges at height `h`.
pub(super) fn road(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    pr: [f32; 2],
    qr: [f32; 2],
    h: f32,
) -> bool {
    let [p0, p1] = pr;
    let [q0, q1] = qr;
    let o = point(b, p0, q0, h);
    let to = |end: [f32; 3]| {
        let [x, y, z] = end;
        let [ox, oy, oz] = o;
        [x - ox, y - oy, z - oz]
    };
    let frame = FaceFrame {
        o,
        u: to(point(b, p1, q0, h)),
        v: to(point(b, p0, q1, h)),
    };
    let [_, height, _] = b.size();
    let ring = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    m.try_decal(budget, &frame, 0.002 * height, &ring, swatch::ROAD)
}

/// Whether the plan outline `outline` is convex (collinear corners allowed).
fn convex(outline: &[[f32; 2]]) -> bool {
    let turns = outline
        .iter()
        .zip(outline.iter().cycle().skip(1))
        .zip(outline.iter().cycle().skip(2))
        .map(|((a, c), d)| (c[0] - a[0]) * (d[1] - c[1]) - (c[1] - a[1]) * (d[0] - c[0]))
        .filter(|cross| cross.abs() >= 1e-9);
    let (mut left, mut right) = (false, false);
    for cross in turns {
        left |= cross > 0.0;
        right |= cross < 0.0;
    }
    !(left && right)
}

/// A faceted peak over `outline` to the summit `apex` at full height, in `ramp` tones: the
/// lofted rock where the outline is convex, else a broken surface over a fan from the apex.
pub(super) fn peak(
    b: Box3,
    outline: &[[f32; 2]],
    apex: [f32; 2],
    profile: Profile,
    ramp: &[Colour; 4],
    rng: &mut Rng,
) -> Model {
    let mut model = Model::new();
    if (4..=9).contains(&outline.len()) && convex(outline) {
        let spec = Rock {
            outline,
            peak: apex,
            height: 1.0,
            foot: 0.0,
            crown: 0.0,
            profile,
        };
        let solid = loft(b, &spec, rng);
        for face in &solid.faces {
            let corners = solid.corners(*face);
            if !bare(&corners) {
                rock(corners, facet(corners), 0.0, ramp, rng, &mut model);
            }
        }
    } else {
        // A broken surface over a fan from the apex: the outline corners never move, the
        // seed breaks the faces between them and the apex.
        let n = outline.len();
        let mut points: Vec<[f32; 3]> = outline.iter().map(|&[p, q]| [p, q, 0.0]).collect();
        points.push([apex[0], apex[1], 1.0]);
        let tris: Vec<[usize; 3]> = (0..n).map(|i| [n, i, (i + 1) % n]).collect();
        let fixed: Vec<usize> = (0..n).collect();
        let mut solid = surface(b, &points, &tris, 1, &fixed, rng);
        // A broken corner near a side of the box could step past it.
        let ([x0, y0, z0], [width, height, length]) = (b.min(), b.size());
        for v in &mut solid.verts {
            let [x, y, z] = *v;
            *v = [
                x.clamp(x0, x0 + width),
                y.clamp(y0, y0 + height),
                z.clamp(z0, z0 + length),
            ];
        }
        for face in &solid.faces {
            let corners = solid.corners(*face);
            if !bare(&corners) {
                rock(corners, facet(corners), 0.0, ramp, rng, &mut model);
            }
        }
    }
    model
}

/// The gorge dam: two concrete blocks in a shallow chevron across `p` .28 to .72, and two
/// small concrete piers, all from the ground up.
pub(super) fn dam(b: Box3, rng: &mut Rng) -> Model {
    let mut model = Model::new();
    let blocks: [[[f32; 3]; 8]; 4] = [
        [
            [0.28, 0.245, 0.0],
            [0.50, 0.195, 0.0],
            [0.50, 0.245, 0.0],
            [0.28, 0.295, 0.0],
            [0.28, 0.245, 0.86],
            [0.50, 0.195, 0.86],
            [0.50, 0.245, 0.86],
            [0.28, 0.295, 0.86],
        ],
        [
            [0.50, 0.195, 0.0],
            [0.72, 0.245, 0.0],
            [0.72, 0.295, 0.0],
            [0.50, 0.245, 0.0],
            [0.50, 0.195, 0.86],
            [0.72, 0.245, 0.86],
            [0.72, 0.295, 0.86],
            [0.50, 0.245, 0.86],
        ],
        [
            [0.36, 0.195, 0.0],
            [0.36, 0.295, 0.0],
            [0.42, 0.295, 0.0],
            [0.42, 0.195, 0.0],
            [0.36, 0.195, 0.92],
            [0.36, 0.295, 0.92],
            [0.42, 0.295, 0.92],
            [0.42, 0.195, 0.92],
        ],
        [
            [0.58, 0.195, 0.0],
            [0.58, 0.295, 0.0],
            [0.64, 0.295, 0.0],
            [0.64, 0.195, 0.0],
            [0.58, 0.195, 0.92],
            [0.58, 0.295, 0.92],
            [0.64, 0.295, 0.92],
            [0.64, 0.195, 0.92],
        ],
    ];
    for pts in &blocks {
        let child = block(b, pts, Some(swatch::CONCRETE), &WALL, rng);
        model.push(child);
    }
    model
}

/// Every `[p, q]` of `s` turned to `[1 - p, 1 - q]`, its height kept.
const fn turn_pt(s: [f32; 3]) -> [f32; 3] {
    [1.0 - s[0], 1.0 - s[1], s[2]]
}

/// A block turned.
const fn turn_block(pts: [[f32; 3]; 8]) -> [[f32; 3]; 8] {
    let [a, b, c, d, e, f, g, h] = pts;
    [
        turn_pt(a),
        turn_pt(b),
        turn_pt(c),
        turn_pt(d),
        turn_pt(e),
        turn_pt(f),
        turn_pt(g),
        turn_pt(h),
    ]
}

/// The mesa ramp's blocks.
const MR_RAMP: [[f32; 3]; 8] = [
    [0.00, 0.40, 0.00],
    [0.18, 1.00, 0.00],
    [1.00, 1.00, 0.00],
    [0.82, 0.40, 0.00],
    [0.44, 0.40, 1.00],
    [0.18, 1.00, 0.00],
    [1.00, 1.00, 0.00],
    [0.70, 0.40, 0.84],
];
const MR_STEP: [[f32; 3]; 8] = [
    [0.00, 0.20, 0.00],
    [0.00, 0.40, 0.00],
    [0.82, 0.40, 0.00],
    [0.82, 0.20, 0.00],
    [0.08, 0.20, 0.66],
    [0.08, 0.40, 0.66],
    [0.78, 0.40, 0.66],
    [0.78, 0.20, 0.66],
];
const MR_CAP: [[f32; 3]; 8] = [
    [0.36, 0.20, 0.66],
    [0.36, 0.40, 0.66],
    [0.54, 0.40, 0.66],
    [0.54, 0.20, 0.66],
    [0.43, 0.25, 1.00],
    [0.43, 0.40, 1.00],
    [0.48, 0.40, 0.95],
    [0.48, 0.25, 0.95],
];
const MR_TOOTH: [[f32; 3]; 8] = [
    [0.54, 0.20, 0.66],
    [0.54, 0.40, 0.66],
    [0.76, 0.40, 0.66],
    [0.76, 0.20, 0.66],
    [0.61, 0.27, 0.93],
    [0.61, 0.40, 0.93],
    [0.68, 0.40, 0.84],
    [0.66, 0.27, 0.84],
];
const MR_APRON: [[f32; 3]; 8] = [
    [0.20, 0.00, 0.00],
    [0.20, 0.20, 0.00],
    [0.80, 0.20, 0.00],
    [0.80, 0.00, 0.00],
    [0.25, 0.00, 0.63],
    [0.25, 0.20, 0.63],
    [0.77, 0.20, 0.63],
    [0.77, 0.00, 0.63],
];

/// `mesa_ramp` pieces.
pub(super) const MESA_RAMP: &[Piece] = &[
    Piece::Block(MR_RAMP),
    Piece::Block(MR_STEP),
    Piece::Block(MR_CAP),
    Piece::Block(MR_TOOTH),
    Piece::Block(MR_APRON),
    Piece::Road([0.37, 0.63], [0.0, 0.2], 0.63),
    Piece::Stones(&[
        Stone {
            at: [0.14, 0.60],
            half: [0.085, 0.085],
            foot: 0.00,
            height: 0.66,
            crown: 0.3,
        },
        Stone {
            at: [0.85, 0.66],
            half: [0.075, 0.075],
            foot: 0.00,
            height: 0.52,
            crown: 0.3,
        },
        Stone {
            at: [0.87, 0.11],
            half: [0.090, 0.090],
            foot: 0.00,
            height: 0.13,
            crown: 0.3,
        },
        Stone {
            at: [0.11, 0.10],
            half: [0.080, 0.080],
            foot: 0.00,
            height: 0.11,
            crown: 0.3,
        },
        Stone {
            at: [0.90, 0.88],
            half: [0.060, 0.060],
            foot: 0.00,
            height: 0.09,
            crown: 0.3,
        },
    ]),
];
/// `mesa_ramp` turned.
pub(super) const MESA_RAMP_TURNED: &[Piece] = &[
    Piece::Block(turn_block(MR_RAMP)),
    Piece::Block(turn_block(MR_STEP)),
    Piece::Block(turn_block(MR_CAP)),
    Piece::Block(turn_block(MR_TOOTH)),
    Piece::Block(turn_block(MR_APRON)),
    Piece::Road([0.37, 0.63], [0.8, 1.0], 0.63),
    Piece::Stones(&[
        Stone {
            at: [0.86, 0.40],
            half: [0.075, 0.075],
            foot: 0.00,
            height: 0.66,
            crown: 0.3,
        },
        Stone {
            at: [0.15, 0.34],
            half: [0.075, 0.075],
            foot: 0.00,
            height: 0.52,
            crown: 0.3,
        },
        Stone {
            at: [0.13, 0.89],
            half: [0.090, 0.090],
            foot: 0.00,
            height: 0.13,
            crown: 0.3,
        },
        Stone {
            at: [0.89, 0.90],
            half: [0.080, 0.080],
            foot: 0.00,
            height: 0.11,
            crown: 0.3,
        },
        Stone {
            at: [0.10, 0.12],
            half: [0.060, 0.060],
            foot: 0.00,
            height: 0.09,
            crown: 0.3,
        },
    ]),
];

/// `mesa_step` pieces.
pub(super) const MESA_STEP: &[Piece] = &[
    Piece::Block([
        [0.37, 0.00, 0.00],
        [0.37, 0.19, 0.00],
        [1.00, 0.19, 0.00],
        [1.00, 0.00, 0.00],
        [0.73, 0.00, 1.00],
        [0.73, 0.19, 1.00],
        [0.77, 0.19, 1.00],
        [0.77, 0.00, 1.00],
    ]),
    Piece::Block([
        [0.37, 0.19, 0.00],
        [0.37, 0.38, 0.00],
        [1.00, 0.38, 0.00],
        [1.00, 0.19, 0.00],
        [0.64, 0.19, 0.78],
        [0.64, 0.38, 0.78],
        [0.72, 0.38, 0.78],
        [0.72, 0.19, 0.78],
    ]),
    Piece::Block([
        [0.37, 0.38, 0.00],
        [0.37, 0.60, 0.00],
        [1.00, 0.60, 0.00],
        [1.00, 0.38, 0.00],
        [0.70, 0.38, 0.92],
        [0.70, 0.60, 0.92],
        [0.73, 0.60, 0.92],
        [0.73, 0.38, 0.92],
    ]),
    Piece::Block([
        [0.00, 0.00, 0.00],
        [0.00, 1.00, 0.00],
        [0.74, 1.00, 0.00],
        [0.74, 0.00, 0.00],
        [0.11, 0.00, 0.48],
        [0.11, 1.00, 0.48],
        [0.74, 1.00, 0.48],
        [0.74, 0.00, 0.48],
    ]),
    Piece::Road([0.18, 0.48], [0.0, 1.0], 0.48),
    Piece::Stones(&[
        Stone {
            at: [0.58, 0.85],
            half: [0.070, 0.070],
            foot: 0.48,
            height: 0.57,
            crown: 0.3,
        },
        Stone {
            at: [0.80, 0.80],
            half: [0.095, 0.095],
            foot: 0.00,
            height: 0.15,
            crown: 0.3,
        },
        Stone {
            at: [0.91, 0.70],
            half: [0.065, 0.065],
            foot: 0.00,
            height: 0.09,
            crown: 0.3,
        },
    ]),
];

/// `shelf` pieces.
pub(super) const SHELF: &[Piece] = &[
    Piece::Block([
        [0.36, 0.00, 0.00],
        [0.36, 1.00, 0.00],
        [1.00, 1.00, 0.00],
        [1.00, 0.00, 0.00],
        [0.61, 0.38, 1.00],
        [0.61, 1.00, 1.00],
        [0.80, 1.00, 1.00],
        [0.80, 0.38, 1.00],
    ]),
    Piece::Block([
        [0.0, 0.2, 0.0],
        [0.0, 0.8, 0.0],
        [0.31, 0.95, 0.36],
        [0.31, 0.05, 0.36],
        [0.0, 0.2, 0.12],
        [0.0, 0.8, 0.12],
        [0.31, 0.95, 0.48],
        [0.31, 0.05, 0.48],
    ]),
    // The deck of the bridge to the ramp, and the road on it.
    Piece::Sill([
        [0.30, 0.0, 0.44],
        [0.30, 1.0, 0.44],
        [0.48, 1.0, 0.44],
        [0.48, 0.0, 0.44],
        [0.30, 0.0, 0.48],
        [0.30, 1.0, 0.48],
        [0.48, 1.0, 0.48],
        [0.48, 0.0, 0.48],
    ]),
    Piece::Road([0.32, 0.47], [0.0, 1.0], 0.48),
];

/// `pass` pieces.
pub(super) const PASS: &[Piece] = &[
    Piece::Block([
        [0.00, 0.45, 0.00],
        [0.00, 0.50, 0.00],
        [0.40, 0.50, 0.00],
        [0.40, 0.00, 0.00],
        [0.00, 0.45, 0.00],
        [0.00, 0.50, 0.00],
        [0.40, 0.50, 1.00],
        [0.40, 0.08, 1.00],
    ]),
    Piece::Block([
        [0.00, 0.50, 0.00],
        [0.00, 0.55, 0.00],
        [0.40, 1.00, 0.00],
        [0.40, 0.50, 0.00],
        [0.00, 0.50, 0.00],
        [0.00, 0.55, 0.00],
        [0.40, 0.78, 0.82],
        [0.40, 0.50, 0.82],
    ]),
    Piece::Block([
        [0.40, 0.0, 0.0],
        [0.40, 1.0, 0.0],
        [0.66, 1.0, 0.0],
        [0.66, 0.0, 0.0],
        [0.40, 0.0, 0.73],
        [0.40, 1.0, 0.73],
        [0.66, 1.0, 0.73],
        [0.66, 0.0, 0.73],
    ]),
    Piece::Block([
        [0.66, 0.00, 0.00],
        [0.66, 0.50, 0.00],
        [1.00, 0.50, 0.00],
        [1.00, 0.45, 0.00],
        [0.66, 0.24, 0.86],
        [0.66, 0.50, 0.86],
        [1.00, 0.50, 0.00],
        [1.00, 0.45, 0.00],
    ]),
    Piece::Block([
        [0.66, 0.50, 0.00],
        [0.66, 1.00, 0.00],
        [1.00, 0.55, 0.00],
        [1.00, 0.50, 0.00],
        [0.66, 0.50, 0.98],
        [0.66, 0.93, 0.98],
        [1.00, 0.55, 0.00],
        [1.00, 0.50, 0.00],
    ]),
    Piece::Road([0.40, 0.66], [0.0, 1.0], 0.73),
    Piece::Stones(&[
        Stone {
            at: [0.10, 0.83],
            half: [0.075, 0.075],
            foot: 0.00,
            height: 0.24,
            crown: 0.3,
        },
        Stone {
            at: [0.12, 0.14],
            half: [0.060, 0.060],
            foot: 0.00,
            height: 0.14,
            crown: 0.3,
        },
        Stone {
            at: [0.89, 0.17],
            half: [0.080, 0.080],
            foot: 0.00,
            height: 0.28,
            crown: 0.3,
        },
        Stone {
            at: [0.91, 0.84],
            half: [0.055, 0.055],
            foot: 0.00,
            height: 0.13,
            crown: 0.3,
        },
    ]),
];

/// The bored mountain's blocks along `p`.
const BW_LEFT_NEAR: [[f32; 3]; 8] = [
    [0.0, 0.1, 0.0],
    [0.0, 0.5, 0.0],
    [0.26, 0.5, 0.0],
    [0.26, 0.0, 0.0],
    [0.0, 0.1, 0.0],
    [0.0, 0.5, 0.0],
    [0.26, 0.5, 0.90],
    [0.26, 0.0, 0.90],
];
const BW_LEFT_FAR: [[f32; 3]; 8] = [
    [0.0, 0.5, 0.0],
    [0.0, 0.9, 0.0],
    [0.26, 1.0, 0.0],
    [0.26, 0.5, 0.0],
    [0.0, 0.5, 0.0],
    [0.0, 0.9, 0.0],
    [0.26, 1.0, 0.67],
    [0.26, 0.5, 0.67],
];
const BW_UNDER: [[f32; 3]; 8] = [
    [0.26, 0.0, 0.0],
    [0.26, 1.0, 0.0],
    [0.47, 1.0, 0.0],
    [0.47, 0.0, 0.0],
    [0.26, 0.0, 0.66],
    [0.26, 1.0, 0.66],
    [0.47, 1.0, 0.66],
    [0.47, 0.0, 0.66],
];
const BW_OVER: [[f32; 3]; 8] = [
    [0.26, 0.0, 0.88],
    [0.26, 0.5, 0.88],
    [0.47, 0.5, 0.88],
    [0.47, 0.0, 0.88],
    [0.26, 0.0, 0.90],
    [0.26, 0.5, 0.90],
    [0.47, 0.5, 0.97],
    [0.47, 0.0, 0.97],
];
const BW_SHOULDER: [[f32; 3]; 8] = [
    [0.47, 0.0, 0.0],
    [0.47, 1.0, 0.0],
    [0.60, 1.0, 0.0],
    [0.60, 0.0, 0.0],
    [0.47, 0.0, 0.97],
    [0.47, 1.0, 0.70],
    [0.60, 1.0, 0.70],
    [0.60, 0.0, 1.0],
];
const BW_LONG: [[f32; 3]; 8] = [
    [0.60, 0.0, 0.0],
    [0.60, 1.0, 0.0],
    [1.0, 1.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.60, 0.0, 1.0],
    [0.60, 1.0, 0.70],
    [1.0, 1.0, 0.0],
    [1.0, 0.0, 0.0],
];

/// `bored_west` pieces.
pub(super) const BORED_WEST: &[Piece] = &[
    Piece::Block(BW_LEFT_NEAR),
    Piece::Block(BW_LEFT_FAR),
    Piece::Block(BW_UNDER),
    Piece::Block(BW_OVER),
    Piece::Block(BW_SHOULDER),
    Piece::Block(BW_LONG),
    Piece::Road([0.28, 0.45], [0.5, 1.0], 0.66),
];
/// `bored_west` turned.
pub(super) const BORED_EAST: &[Piece] = &[
    Piece::Block(turn_block(BW_LEFT_NEAR)),
    Piece::Block(turn_block(BW_LEFT_FAR)),
    Piece::Block(turn_block(BW_UNDER)),
    Piece::Block(turn_block(BW_OVER)),
    Piece::Block(turn_block(BW_SHOULDER)),
    Piece::Block(turn_block(BW_LONG)),
    Piece::Road([0.55, 0.72], [0.0, 0.5], 0.66),
];

/// `bored_hill` pieces.
pub(super) const BORED_HILL: &[Piece] = &[
    Piece::Block([
        [0.0, 0.0, 0.0],
        [0.0, 0.3, 0.0],
        [1.0, 0.3, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.05, 0.66],
        [0.0, 0.3, 0.66],
        [1.0, 0.3, 0.66],
        [1.0, 0.05, 0.66],
    ]),
    Piece::Block([
        [0.0, 0.7, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
        [1.0, 0.7, 0.0],
        [0.0, 0.7, 0.66],
        [0.0, 0.95, 0.66],
        [1.0, 0.95, 0.66],
        [1.0, 0.7, 0.66],
    ]),
    Piece::Block([
        [0.0, 0.3, 0.34],
        [0.0, 0.7, 0.34],
        [1.0, 0.7, 0.34],
        [1.0, 0.3, 0.34],
        [0.0, 0.3, 0.66],
        [0.0, 0.7, 0.66],
        [1.0, 0.7, 0.66],
        [1.0, 0.3, 0.66],
    ]),
    Piece::Block([
        [0.0, 0.05, 0.66],
        [0.0, 0.95, 0.66],
        [1.0, 0.95, 0.66],
        [1.0, 0.05, 0.66],
        [0.35, 0.40, 1.0],
        [0.35, 0.50, 1.0],
        [0.65, 0.50, 1.0],
        [0.65, 0.40, 1.0],
    ]),
];

/// `corner` pieces.
pub(super) const CORNER: &[Piece] = &[
    Piece::Peak(
        &[
            [0.0, 0.0],
            [0.30, 0.75],
            [0.45, 1.0],
            [1.0, 1.0],
            [0.75, 0.15],
            [0.50, 0.25],
        ],
        [0.45, 0.97],
        Profile::Pointed,
    ),
    Piece::Stones(&[
        Stone {
            at: [0.13, 0.76],
            half: [0.110, 0.110],
            foot: 0.00,
            height: 0.42,
            crown: 0.3,
        },
        Stone {
            at: [0.87, 0.20],
            half: [0.100, 0.100],
            foot: 0.00,
            height: 0.30,
            crown: 0.3,
        },
        Stone {
            at: [0.10, 0.44],
            half: [0.070, 0.070],
            foot: 0.00,
            height: 0.16,
            crown: 0.3,
        },
    ]),
];
/// `peaks` pieces.
pub(super) const PEAKS: &[Piece] = &[Piece::Peak(
    &[
        [0.25, 1.0],
        [0.75, 1.0],
        [1.0, 0.80],
        [1.0, 0.20],
        [0.75, 0.0],
        [0.25, 0.0],
        [0.0, 0.20],
        [0.0, 0.80],
    ],
    [0.5, 0.5],
    Profile::Pointed,
)];
/// `crest` pieces.
pub(super) const CREST: &[Piece] = &[Piece::Peak(
    // Sides drawn in a little, so the faces break between the corners and the one point.
    &[
        [0.0, 0.0],
        [0.07, 0.55],
        [0.0, 1.0],
        [0.5, 0.93],
        [1.0, 1.0],
        [0.94, 0.48],
        [1.0, 0.0],
    ],
    [0.63, 0.31],
    Profile::Pointed,
)];
