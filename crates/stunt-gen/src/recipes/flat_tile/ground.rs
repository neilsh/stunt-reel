//! Fields, pools and mats (#3451): irregular outlines of our own with a rim of a second colour,
//! and the fringed beach mat.

use serde::Deserialize;

use super::at;
use crate::prelude::*;

/// Which irregular outline a `patch` or a `pool` draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Outline {
    /// A ragged clump of three lobes, with a deep bay between two of them.
    Thicket,
    /// A long reach of water, wide at one end and pinched near the other.
    Reach,
    /// A patch pointed to the south.
    Shield,
    /// A patch with blunt spikes.
    Burr,
    /// A patch with a squared notch in its west side.
    Scallop,
    /// A patch of two lobes with a waist between them.
    Claw,
    /// A patch drawn out to a point in the south east.
    Kite,
    /// A broad patch whose edges wander.
    Field,
    /// A long patch, thick at its east end.
    Lens,
    /// A long ragged strip.
    Strip,
    /// Upland growth with two tongues running south.
    Ridge1,
    /// Upland growth with a deep bay in its south.
    Ridge2,
    /// Upland growth with three short spurs.
    Ridge3,
    /// Upland growth, broad in the north with a long eastern spur.
    Ridge4,
    /// Upland growth split by a long cleft from the east.
    Ridge5,
    /// Water running east to west, wider at its ends.
    Creek,
    /// Water running east to west in two slow bends.
    Brook,
    /// A stream running north to south in three bends.
    Stream,
    /// A stream running north to south with one long bend.
    Rill,
    /// A tarn, square shouldered in the north.
    Tarn,
    /// A mere with a bay in its east side.
    Mere,
    /// A rounded pan of water.
    Pan,
    /// A lopsided pool.
    Pool,
}

impl Outline {
    /// The corners in shares of the box as the prop sheet shows it, touching all four sides.
    fn corners(self) -> &'static [[f32; 2]] {
        match self {
            Self::Thicket => &[
                [1.00, 0.42],
                [0.93, 0.62],
                [0.80, 0.73],
                [0.67, 0.67],
                [0.54, 0.58],
                [0.46, 0.72],
                [0.42, 0.90],
                [0.34, 1.00],
                [0.21, 0.94],
                [0.12, 0.80],
                [0.16, 0.67],
                [0.00, 0.50],
                [0.07, 0.34],
                [0.24, 0.33],
                [0.32, 0.17],
                [0.48, 0.11],
                [0.60, 0.00],
                [0.80, 0.05],
                [0.93, 0.20],
            ],
            Self::Reach => &[
                [1.00, 0.70],
                [0.90, 0.92],
                [0.78, 0.86],
                [0.66, 1.00],
                [0.52, 0.90],
                [0.39, 0.82],
                [0.24, 0.95],
                [0.08, 0.88],
                [0.00, 0.62],
                [0.04, 0.28],
                [0.17, 0.14],
                [0.30, 0.23],
                [0.43, 0.16],
                [0.57, 0.00],
                [0.71, 0.12],
                [0.85, 0.08],
                [0.98, 0.30],
            ],
            Self::Shield => &[
                [0.00, 0.08],
                [0.28, 0.00],
                [0.52, 0.14],
                [0.82, 0.04],
                [1.00, 0.30],
                [0.84, 0.60],
                [0.56, 1.00],
                [0.34, 0.74],
                [0.10, 0.62],
                [0.14, 0.36],
            ],
            Self::Burr => &[
                [0.22, 0.00],
                [0.44, 0.18],
                [0.70, 0.06],
                [0.78, 0.30],
                [1.00, 0.40],
                [0.82, 0.60],
                [0.92, 0.90],
                [0.64, 0.80],
                [0.50, 1.00],
                [0.32, 0.80],
                [0.06, 0.94],
                [0.14, 0.62],
                [0.00, 0.46],
                [0.20, 0.30],
            ],
            Self::Scallop => &[
                [0.30, 0.00],
                [0.72, 0.06],
                [1.00, 0.30],
                [0.90, 0.52],
                [1.00, 0.74],
                [0.76, 1.00],
                [0.40, 0.92],
                [0.14, 1.00],
                [0.00, 0.72],
                [0.20, 0.60],
                [0.20, 0.44],
                [0.02, 0.32],
            ],
            Self::Claw => &[
                [0.18, 0.00],
                [0.52, 0.08],
                [0.56, 0.32],
                [0.80, 0.26],
                [1.00, 0.50],
                [0.92, 0.86],
                [0.66, 1.00],
                [0.46, 0.82],
                [0.22, 0.90],
                [0.00, 0.66],
                [0.10, 0.46],
                [0.00, 0.18],
            ],
            Self::Kite => &[
                [0.00, 0.12],
                [0.34, 0.00],
                [0.62, 0.18],
                [0.78, 0.44],
                [1.00, 0.60],
                [0.86, 0.76],
                [0.94, 1.00],
                [0.62, 0.86],
                [0.40, 0.92],
                [0.28, 0.68],
                [0.04, 0.54],
                [0.14, 0.34],
            ],
            Self::Field => &[
                [0.00, 0.06],
                [0.36, 0.00],
                [0.66, 0.07],
                [1.00, 0.02],
                [0.94, 0.40],
                [1.00, 0.66],
                [0.93, 1.00],
                [0.58, 0.93],
                [0.30, 1.00],
                [0.04, 0.94],
                [0.08, 0.56],
            ],
            Self::Lens => &[
                [0.00, 0.46],
                [0.18, 0.20],
                [0.44, 0.28],
                [0.66, 0.00],
                [0.90, 0.14],
                [1.00, 0.54],
                [0.84, 0.90],
                [0.60, 0.80],
                [0.36, 1.00],
                [0.12, 0.82],
            ],
            Self::Strip => &[
                [0.00, 0.12],
                [0.16, 0.00],
                [0.38, 0.20],
                [0.62, 0.04],
                [0.84, 0.22],
                [1.00, 0.08],
                [0.97, 0.84],
                [0.80, 1.00],
                [0.56, 0.80],
                [0.34, 0.96],
                [0.14, 0.78],
                [0.02, 0.90],
            ],
            Self::Ridge1 => &[
                [0.20, 0.00],
                [0.52, 0.07],
                [0.80, 0.02],
                [0.74, 0.26],
                [1.00, 0.42],
                [0.82, 0.60],
                [0.88, 0.92],
                [0.70, 1.00],
                [0.60, 0.70],
                [0.46, 0.66],
                [0.40, 0.88],
                [0.20, 0.96],
                [0.22, 0.68],
                [0.00, 0.50],
                [0.16, 0.34],
                [0.04, 0.16],
            ],
            Self::Ridge2 => &[
                [0.06, 0.04],
                [0.34, 0.14],
                [0.62, 0.00],
                [0.94, 0.12],
                [0.84, 0.34],
                [1.00, 0.58],
                [0.90, 0.90],
                [0.66, 1.00],
                [0.58, 0.72],
                [0.42, 0.52],
                [0.30, 0.74],
                [0.34, 0.98],
                [0.10, 0.86],
                [0.00, 0.56],
                [0.12, 0.32],
            ],
            Self::Ridge3 => &[
                [0.14, 0.00],
                [0.40, 0.16],
                [0.66, 0.04],
                [0.88, 0.18],
                [0.80, 0.40],
                [1.00, 0.62],
                [0.80, 0.76],
                [0.86, 1.00],
                [0.58, 0.86],
                [0.44, 1.00],
                [0.34, 0.74],
                [0.08, 0.84],
                [0.00, 0.56],
                [0.20, 0.40],
                [0.02, 0.24],
            ],
            Self::Ridge4 => &[
                [0.00, 0.14],
                [0.24, 0.00],
                [0.52, 0.10],
                [0.78, 0.00],
                [1.00, 0.20],
                [0.78, 0.38],
                [0.92, 0.66],
                [1.00, 0.94],
                [0.78, 1.00],
                [0.62, 0.72],
                [0.46, 0.58],
                [0.34, 0.86],
                [0.14, 0.96],
                [0.18, 0.60],
                [0.02, 0.42],
            ],
            Self::Ridge5 => &[
                [0.08, 0.00],
                [0.46, 0.06],
                [0.84, 0.00],
                [1.00, 0.24],
                [0.66, 0.34],
                [0.44, 0.46],
                [0.70, 0.56],
                [1.00, 0.68],
                [0.90, 0.92],
                [0.56, 1.00],
                [0.30, 0.90],
                [0.12, 1.00],
                [0.00, 0.70],
                [0.14, 0.50],
                [0.00, 0.28],
            ],
            Self::Creek => &[
                [0.00, 0.14],
                [0.18, 0.00],
                [0.36, 0.22],
                [0.56, 0.12],
                [0.76, 0.00],
                [1.00, 0.20],
                [0.96, 0.84],
                [0.74, 0.74],
                [0.52, 1.00],
                [0.34, 0.88],
                [0.18, 0.74],
                [0.02, 0.92],
            ],
            Self::Brook => &[
                [0.00, 0.30],
                [0.14, 0.04],
                [0.30, 0.00],
                [0.46, 0.24],
                [0.66, 0.30],
                [0.82, 0.06],
                [1.00, 0.16],
                [0.98, 0.70],
                [0.84, 0.76],
                [0.68, 1.00],
                [0.44, 0.96],
                [0.28, 0.70],
                [0.14, 0.78],
                [0.02, 0.90],
            ],
            Self::Stream => &[
                [0.18, 0.00],
                [0.82, 0.02],
                [0.72, 0.18],
                [1.00, 0.34],
                [0.92, 0.46],
                [0.62, 0.60],
                [0.74, 0.78],
                [0.94, 1.00],
                [0.22, 0.98],
                [0.14, 0.80],
                [0.00, 0.60],
                [0.28, 0.46],
                [0.36, 0.32],
                [0.08, 0.18],
            ],
            Self::Rill => &[
                [0.30, 0.00],
                [0.90, 0.00],
                [0.76, 0.22],
                [0.64, 0.42],
                [0.80, 0.58],
                [1.00, 0.72],
                [0.80, 0.86],
                [0.70, 1.00],
                [0.08, 1.00],
                [0.24, 0.82],
                [0.18, 0.66],
                [0.00, 0.50],
                [0.06, 0.32],
                [0.22, 0.16],
            ],
            Self::Tarn => &[
                [0.08, 0.10],
                [0.46, 0.00],
                [0.90, 0.06],
                [1.00, 0.44],
                [0.86, 0.68],
                [0.90, 0.94],
                [0.56, 0.88],
                [0.28, 1.00],
                [0.00, 0.74],
                [0.10, 0.46],
            ],
            Self::Mere => &[
                [0.24, 0.02],
                [0.58, 0.12],
                [0.86, 0.00],
                [1.00, 0.28],
                [0.72, 0.46],
                [0.94, 0.70],
                [0.76, 1.00],
                [0.38, 0.90],
                [0.10, 0.96],
                [0.00, 0.60],
                [0.14, 0.36],
                [0.04, 0.14],
            ],
            Self::Pan => &[
                [0.30, 0.00],
                [0.64, 0.08],
                [0.92, 0.20],
                [1.00, 0.56],
                [0.82, 0.84],
                [0.52, 1.00],
                [0.20, 0.90],
                [0.06, 0.68],
                [0.00, 0.36],
                [0.14, 0.12],
            ],
            Self::Pool => &[
                [0.00, 0.22],
                [0.28, 0.06],
                [0.54, 0.16],
                [0.80, 0.00],
                [1.00, 0.34],
                [0.88, 0.56],
                [0.96, 0.86],
                [0.62, 1.00],
                [0.34, 0.84],
                [0.08, 0.92],
                [0.12, 0.58],
            ],
        }
    }

    /// The rim's width as a share of the box's shorter side.
    fn rim(self) -> f32 {
        match self {
            Self::Reach => 0.07,
            _ => 0.045,
        }
    }
}

/// Angular clumps of darker growth inside [`Outline::Thicket`].
const CLUMPS: [&[[f32; 2]]; 3] = [
    &[[0.87, 0.45], [0.75, 0.55], [0.66, 0.40], [0.78, 0.32]],
    &[[0.40, 0.80], [0.28, 0.88], [0.24, 0.70]],
    &[[0.56, 0.34], [0.42, 0.45], [0.34, 0.32], [0.50, 0.22]],
];

/// The box point at shares `(x, y)` of the prop sheet's top view, which shows a canvas turned
/// half round.
pub(super) fn sheet(bounds: Box3, x: f32, y: f32) -> [f32; 2] {
    at(bounds, 1.0 - x, 1.0 - y)
}

/// `outline` moved `by` metres inwards, each corner along the bisector of its two sides.
fn inset(outline: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let after = || outline.iter().cycle().skip(1);
    let area: f32 = outline
        .iter()
        .zip(after())
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum();
    // The inward normal is to the left of each side on a counter-clockwise outline.
    let turn = area.signum();
    let normal = |a: [f32; 2], b: [f32; 2]| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        [-turn * d[1] / len, turn * d[0] / len]
    };
    let before = outline.iter().cycle().skip(outline.len().saturating_sub(1));
    before
        .zip(outline)
        .zip(after())
        .map(|((&last, &here), &next)| {
            let first = normal(last, here);
            let second = normal(here, next);
            // A sharp corner would throw its point far off: cap the mitre at twice the width.
            let spread = (1.0 + first[0] * second[0] + first[1] * second[1]).max(0.5);
            [
                here[0] + by * (first[0] + second[0]) / spread,
                here[1] + by * (first[1] + second[1]) / spread,
            ]
        })
        .collect()
}

/// Paints `outline` in `ground`, with a rim of `trim` round it if given.
///
/// The rim is a ring of quads against the inset outline, so that no piece lies on another and
/// nothing is cut into slivers.
pub(super) fn outlined(
    bounds: Box3,
    outline: Outline,
    ground: Colour,
    trim: Option<Colour>,
) -> Model {
    let [sx, _, sz] = bounds.size();
    let outer: Vec<[f32; 2]> = outline
        .corners()
        .iter()
        .map(|&[x, y]| sheet(bounds, x, y))
        .collect();
    let mut m = Model::new();
    let mut piece = |points: &[[f32; 2]], colour| {
        let mut c = Canvas::blank(bounds);
        if let Ok(profile) = Profile::poly(points) {
            c.paint_profile(&profile, colour);
        }
        m.push(c.into_model());
    };
    let Some(trim) = trim else {
        if outline == Outline::Thicket {
            let mut c = Canvas::blank(bounds);
            if let Ok(profile) = Profile::poly(&outer) {
                c.paint_profile(&profile, ground);
            }
            for clump in CLUMPS {
                let points: Vec<[f32; 2]> =
                    clump.iter().map(|&[x, y]| sheet(bounds, x, y)).collect();
                c.paint_convex(&points, swatch::FOLIAGE_DARK.darker(0.2));
            }
            m.push(c.into_model());
        } else {
            piece(&outer, ground);
        }
        return m;
    };
    let inner = inset(&outer, outline.rim() * sx.min(sz));
    piece(&inner, ground);
    let corners: Vec<([f32; 2], [f32; 2])> =
        outer.iter().copied().zip(inner.iter().copied()).collect();
    for (&(a, ai), &(b, bi)) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        piece(&[a, b, bi], trim);
        piece(&[a, bi, ai], trim);
    }
    m
}

/// How many tassels each end of a mat has.
const TASSELS: u8 = 8;

/// The fringe of cream tassels along both short ends of a mat.
pub(super) fn tassels(bounds: Box3) -> Model {
    let mut m = Model::new();
    for k in 0..TASSELS {
        let pitch = 1.0 / f32::from(TASSELS);
        let u = f32::from(k) * pitch + 0.2 * pitch;
        for (v0, v1) in [(0.0, 0.05), (0.95, 1.0)] {
            let mut c = Canvas::blank(bounds);
            c.paint_rect(
                at(bounds, u, v0),
                at(bounds, u + 0.6 * pitch, v1),
                swatch::WALL,
            );
            m.push(c.into_model());
        }
    }
    m
}

/// Paints a beach mat: its `ground`, a cream hem stripe, a diamond and two bars in `trim` and a
/// fringe of cream tassels at both short ends.
///
/// Every piece is laid beside its neighbours, so that nothing lies on anything else.
pub(super) fn mat(bounds: Box3, ground: Colour, trim: Option<Colour>) -> Model {
    let trim = trim.unwrap_or(ground);
    let mut m = Model::new();
    let mut piece = |points: &[[f32; 2]], colour| {
        let points: Vec<[f32; 2]> = points.iter().map(|&[u, v]| at(bounds, u, v)).collect();
        let mut c = Canvas::blank(bounds);
        if let Ok(profile) = Profile::poly(&points) {
            c.paint_profile(&profile, colour);
        }
        m.push(c.into_model());
    };
    let rect = |u0, v0, u1, v1| [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    // The border and the hem inside it, each as four strips.
    for ([u0, v0, u1, v1], [du, dv], colour) in [
        ([0.0, 0.05, 1.0, 0.95], [0.07, 0.04], ground),
        ([0.07, 0.09, 0.93, 0.91], [0.045, 0.036], swatch::WALL),
    ] {
        piece(&rect(u0, v0, u1, v0 + dv), colour);
        piece(&rect(u0, v1 - dv, u1, v1), colour);
        piece(&rect(u0, v0 + dv, u0 + du, v1 - dv), colour);
        piece(&rect(u1 - du, v0 + dv, u1, v1 - dv), colour);
    }
    // The field: a strip, a bar, the middle round the diamond, a bar and a strip.
    let (left, right) = (0.115, 0.885);
    for (v0, v1, colour) in [
        (0.126, 0.20, ground),
        (0.20, 0.24, trim),
        (0.76, 0.80, trim),
        (0.80, 0.874, ground),
    ] {
        piece(&rect(left, v0, right, v1), colour);
    }
    let [top, east, bottom, west] = [[0.50, 0.30], [0.80, 0.50], [0.50, 0.70], [0.20, 0.50]];
    piece(&[top, east, bottom, west], trim);
    for (side, tip) in [(left, west), (right, east)] {
        piece(
            &[
                [side, 0.24],
                [0.50, 0.24],
                top,
                tip,
                bottom,
                [0.50, 0.76],
                [side, 0.76],
            ],
            ground,
        );
    }
    m.push(tassels(bounds));
    m
}
