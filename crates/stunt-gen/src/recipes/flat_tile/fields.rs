//! Plain fields and paved slabs (#3451).

use serde::Deserialize;

use super::ground::sheet;
use crate::prelude::*;

/// The part of its box a `field` covers, as the prop sheet draws the top view.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// The half below the diagonal from the north west.
    SouthWest,
    /// The half below the diagonal from the south west.
    SouthEast,
    /// The half above the diagonal from the south west.
    NorthWest,
    /// A thin wedge narrowing to the north west.
    Wedge,
}

impl Shape {
    fn corners(self) -> &'static [[f32; 2]] {
        match self {
            Self::SouthWest => &[[0.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            Self::SouthEast => &[[0.0, 1.0], [1.0, 0.0], [1.0, 1.0]],
            Self::NorthWest => &[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            Self::Wedge => &[[0.0, 0.0], [1.0, 0.66], [1.0, 1.0], [0.75, 1.0]],
        }
    }
}

/// The narrowest field, in metres, that shows furrows.
const FURROWED_M: f32 = 6.0;
/// How many strips a furrowed field is laid in.
const STRIPS: u8 = 7;

/// A field of `ground`: its `shape`, or else the whole box, in strips along its longer side if
/// `furrowed` and wide enough.
pub(super) fn field(bounds: Box3, ground: Colour, shape: Option<Shape>, furrowed: bool) -> Model {
    let [sx, _, sz] = bounds.size();
    let mut m = Model::new();
    let mut piece = |points: &[[f32; 2]], colour| {
        let points: Vec<[f32; 2]> = points.iter().map(|&[x, y]| sheet(bounds, x, y)).collect();
        let mut c = Canvas::blank(bounds);
        if let Ok(profile) = Profile::poly(&points) {
            c.paint_profile(&profile, colour);
        }
        m.push(c.into_model());
    };
    if let Some(shape) = shape {
        piece(shape.corners(), ground);
    } else if furrowed && sx.min(sz) >= FURROWED_M {
        for k in 0..STRIPS {
            let [a, b] = [k, k + 1].map(|k| f32::from(k) / f32::from(STRIPS));
            let colour = if k % 2 == 0 {
                ground
            } else {
                ground.darker(0.1)
            };
            if sz >= sx {
                piece(&[[a, 0.0], [b, 0.0], [b, 1.0], [a, 1.0]], colour);
            } else {
                piece(&[[0.0, a], [1.0, a], [1.0, b], [0.0, b]], colour);
            }
        }
    } else {
        piece(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], ground);
    }
    m
}

/// A paved slab: a checker of panels, about two or three a side.
pub(super) fn slab(bounds: Box3, ground: Colour) -> Model {
    let [sx, _, sz] = bounds.size();
    let panels = |span: f32| if span < 30.0 { 2 } else { 3u8 };
    let (nx, nz) = (panels(sx), panels(sz));
    let mut m = Model::new();
    for i in 0..nx {
        for j in 0..nz {
            let [x0, x1] = [i, i + 1].map(|i| f32::from(i) / f32::from(nx));
            let [y0, y1] = [j, j + 1].map(|j| f32::from(j) / f32::from(nz));
            let colour = if (i + j) % 2 == 0 {
                ground
            } else {
                ground.darker(0.1)
            };
            let mut c = Canvas::blank(bounds);
            c.paint_rect(sheet(bounds, x1, y1), sheet(bounds, x0, y0), colour);
            m.push(c.into_model());
        }
    }
    m
}
