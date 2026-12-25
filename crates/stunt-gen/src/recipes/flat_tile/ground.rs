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
}

impl Outline {
    /// The corners in shares `(u, v)` of the box, touching all four of its sides.
    fn corners(self) -> &'static [[f32; 2]] {
        match self {
            Self::Thicket => &[
                [0.00, 0.58],
                [0.07, 0.38],
                [0.20, 0.27],
                [0.33, 0.33],
                [0.46, 0.42],
                [0.54, 0.28],
                [0.58, 0.10],
                [0.66, 0.00],
                [0.79, 0.06],
                [0.88, 0.20],
                [0.84, 0.33],
                [1.00, 0.50],
                [0.93, 0.66],
                [0.76, 0.67],
                [0.68, 0.83],
                [0.52, 0.89],
                [0.40, 1.00],
                [0.20, 0.95],
                [0.07, 0.80],
            ],
            Self::Reach => &[
                [0.00, 0.30],
                [0.10, 0.08],
                [0.22, 0.14],
                [0.34, 0.00],
                [0.48, 0.10],
                [0.61, 0.18],
                [0.76, 0.05],
                [0.92, 0.12],
                [1.00, 0.38],
                [0.96, 0.72],
                [0.83, 0.86],
                [0.70, 0.77],
                [0.57, 0.84],
                [0.43, 1.00],
                [0.29, 0.88],
                [0.15, 0.92],
                [0.02, 0.70],
            ],
        }
    }

    /// The rim's width as a share of the box's shorter side.
    fn rim(self) -> f32 {
        match self {
            Self::Thicket => 0.045,
            Self::Reach => 0.07,
        }
    }
}

/// Angular clumps of darker growth inside [`Outline::Thicket`].
const CLUMPS: [&[[f32; 2]]; 3] = [
    &[[0.13, 0.55], [0.25, 0.45], [0.34, 0.60], [0.22, 0.68]],
    &[[0.60, 0.20], [0.72, 0.12], [0.76, 0.30]],
    &[[0.44, 0.66], [0.58, 0.55], [0.66, 0.68], [0.50, 0.78]],
];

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
        .map(|&[u, v]| at(bounds, u, v))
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
                let points: Vec<[f32; 2]> = clump.iter().map(|&[u, v]| at(bounds, u, v)).collect();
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
    for k in 0..TASSELS {
        let pitch = 1.0 / f32::from(TASSELS);
        let u = f32::from(k) * pitch + 0.2 * pitch;
        for (v0, v1) in [(0.0, 0.05), (0.95, 1.0)] {
            piece(&rect(u, v0, u + 0.6 * pitch, v1), swatch::WALL);
        }
    }
    m
}
