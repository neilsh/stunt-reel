//! Bodies and limbs lofted through oval sections along a box's length.

use crate::prelude::*;
use crate::solid::{SideShading, unit};

/// One section of a limb or body: the shares along and up of its centre, its half width as a
/// share of the box width, and its half depth in metres, measured square to the run of sections.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// The share along.
    pub z: f32,
    /// The share up.
    pub y: f32,
    /// The half width, as a share of the box width.
    pub half_x: f32,
    /// The half depth in metres.
    pub half: f32,
}

/// A [`Section`] in brief.
#[must_use]
pub const fn s(z: f32, y: f32, half_x: f32, half: f32) -> Section {
    Section { z, y, half_x, half }
}

/// The centre of section `k` at the share `x` across, and the unit normal, up the face, square
/// to the line between its neighbours.
#[must_use]
pub fn frame(b: Box3, x: f32, sections: &[Section], k: usize) -> Option<([f32; 3], [f32; 3])> {
    let centre = |c: &Section| b.point_at([x, c.y, c.z]);
    let last = sections.len().saturating_sub(1);
    let before = centre(sections.get(k.saturating_sub(1))?);
    let after = centre(sections.get((k + 1).min(last))?);
    let run = unit([0.0, after[1] - before[1], after[2] - before[2]]);
    Some((centre(sections.get(k)?), [0.0, run[2], -run[1]]))
}

/// The closed loft of `sides`-cornered ovals through `sections`, centred at the share `x` across,
/// each oval square to the line between its neighbours; empty when it cannot be built.
#[must_use]
pub fn limb(b: Box3, x: f32, sides: usize, sections: &[Section]) -> Solid {
    let rings: Vec<Vec<[f32; 3]>> = sections
        .iter()
        .enumerate()
        .filter_map(|(k, here)| {
            let (c, normal) = frame(b, x, sections, k)?;
            Some(
                (0..sides)
                    .map(|i| {
                        let (sin, cos) =
                            (std::f32::consts::TAU * i as f32 / sides as f32).sin_cos();
                        [
                            c[0] + cos * here.half_x * b.width(),
                            c[1] + sin * here.half * normal[1],
                            c[2] + sin * here.half * normal[2],
                        ]
                    })
                    .collect(),
            )
        })
        .collect();
    Solid::loft(&rings, Caps::Both, SideShading::Smooth).unwrap_or_default()
}
