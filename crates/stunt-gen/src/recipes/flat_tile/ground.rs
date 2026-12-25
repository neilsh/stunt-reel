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
                [0.00, 0.60],
                [0.05, 0.42],
                [0.14, 0.30],
                [0.27, 0.28],
                [0.31, 0.39],
                [0.45, 0.53],
                [0.53, 0.33],
                [0.56, 0.15],
                [0.60, 0.00],
                [0.72, 0.00],
                [0.78, 0.05],
                [0.86, 0.18],
                [0.81, 0.30],
                [0.88, 0.42],
                [1.00, 0.52],
                [0.90, 0.63],
                [0.78, 0.61],
                [0.62, 0.78],
                [0.48, 0.92],
                [0.36, 1.00],
                [0.22, 0.89],
                [0.09, 0.77],
            ],
            Self::Reach => &[
                [0.00, 0.46],
                [0.03, 0.20],
                [0.11, 0.05],
                [0.20, 0.00],
                [0.30, 0.07],
                [0.41, 0.13],
                [0.52, 0.20],
                [0.60, 0.26],
                [0.67, 0.35],
                [0.78, 0.31],
                [0.89, 0.35],
                [0.97, 0.43],
                [1.00, 0.53],
                [0.95, 0.64],
                [0.86, 0.68],
                [0.76, 0.64],
                [0.67, 0.65],
                [0.56, 0.76],
                [0.44, 0.85],
                [0.33, 0.93],
                [0.22, 1.00],
                [0.12, 0.93],
                [0.04, 0.76],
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
        piece(&outer, ground);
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

/// Paints a beach mat: its `ground`, a cream hem stripe, a centred panel in `trim` and a fringe
/// of cream tassels at both short ends.
pub(super) fn mat(bounds: Box3, ground: Colour, trim: Option<Colour>) -> Model {
    let mut c = Canvas::blank(bounds);
    let mut rect = |u0: f32, v0: f32, u1: f32, v1: f32, colour| {
        c.paint_rect(at(bounds, u0, v0), at(bounds, u1, v1), colour);
    };
    rect(0.0, 0.05, 1.0, 0.95, ground);
    rect(0.07, 0.09, 0.93, 0.91, swatch::WALL);
    rect(0.115, 0.126, 0.885, 0.874, ground);
    if let Some(trim) = trim {
        rect(0.25, 0.28, 0.75, 0.72, trim);
    }
    for k in 0..TASSELS {
        let pitch = 1.0 / f32::from(TASSELS);
        let u = f32::from(k) * pitch + 0.2 * pitch;
        for (v0, v1) in [(0.0, 0.05), (0.95, 1.0)] {
            rect(u, v0, u + 0.6 * pitch, v1, swatch::WALL);
        }
    }
    c.into_model()
}
