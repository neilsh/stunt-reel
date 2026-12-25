//! The moved legacy footprints (#3453), redrawn in the `pool_steps` style: each legacy
//! outline kept in its place, then warm paving, ridged two-tone roofs, lawns with tree
//! squares, pools with a thin white rim, a dock basin, a plant's yards and a marked field.
//!
//! Coordinates below are box shares `(u, v)`: `u` along `+x` from the box's `-x` end, `v`
//! along `+z` from its `-z` end. The legacy outlines were taken through their own turns
//! (`:z` quarter, `:t` half, the dock's mirror, the scenery turns) into these shares, and
//! where the legacy mesh's square extent met a box longer in `z` than in `x`, through the
//! fitting's quarter turn `(u, v) -> (v, 1 - u)` as well, so each drawing sits where the
//! legacy one sat in its box.

use super::plans::{Outline, PAVING_JOINT, PAVING_WARM};
use crate::prelude::*;

/// A rectangle in box shares, `(u0, v0, u1, v1)`.
type Rect = (f32, f32, f32, f32);

/// The rectangle `u0..u1` by `v0..v1`.
const fn rect(u0: f32, v0: f32, u1: f32, v1: f32) -> Rect {
    (u0, v0, u1, v1)
}

/// Paints one footprint tile, turning its shares when `turn` (see the module note).
struct Painter<'a> {
    c: &'a mut Canvas,
    bounds: Box3,
    turn: bool,
}

impl Painter<'_> {
    /// The metre point of box share `(u, v)`, turned when `turn`.
    fn at(&self, u: f32, v: f32) -> [f32; 2] {
        let (u, v) = if self.turn { (v, 1.0 - u) } else { (u, v) };
        super::at(self.bounds, u, v)
    }

    /// Paints the rectangle `r`.
    fn rect(&mut self, r: Rect, colour: Colour) {
        let (u0, v0, u1, v1) = r;
        self.c.paint_rect(self.at(u0, v0), self.at(u1, v1), colour);
    }

    /// Paints the polygon of box-share points `outline`.
    fn poly(&mut self, outline: &[[f32; 2]], colour: Colour) {
        let metres: Vec<[f32; 2]> = outline.iter().map(|&[u, v]| self.at(u, v)).collect();
        if let Ok(profile) = Profile::poly(&metres) {
            self.c.paint_profile(&profile, colour);
        }
    }

    /// A metre square of `side` metres centred on box share `(u, v)`.
    fn square(&mut self, u: f32, v: f32, side: f32, colour: Colour) {
        let [sx, _, sz] = self.bounds.size();
        self.rect(
            rect(
                u - side * 0.5 / sx,
                v - side * 0.5 / sz,
                u + side * 0.5 / sx,
                v + side * 0.5 / sz,
            ),
            colour,
        );
    }

    /// A thin line between box shares `a` and `b`, `width_m` metres wide.
    fn line(&mut self, a: (f32, f32), b: (f32, f32), width_m: f32, colour: Colour) {
        let (p, q) = (self.at(a.0, a.1), self.at(b.0, b.1));
        let d = [q[0] - p[0], q[1] - p[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        let n = [-d[1] / len * width_m * 0.5, d[0] / len * width_m * 0.5];
        let corners = [
            [p[0] - n[0], p[1] - n[1]],
            [q[0] - n[0], q[1] - n[1]],
            [q[0] + n[0], q[1] + n[1]],
            [p[0] + n[0], p[1] + n[1]],
        ];
        if let Ok(profile) = Profile::poly(&corners) {
            self.c.paint_profile(&profile, colour);
        }
    }

    /// A pool: a thin white rim frame around water, the rim `1.8` m out.
    fn pool(&mut self, water: Rect) {
        let rim = inset(self.bounds, water, -1.8);
        let (a0, b0, a1, b1) = rim;
        let (wa0, wb0, wa1, wb1) = water;
        self.rect(rect(a0, b0, a1, wb0), swatch::WHITE);
        self.rect(rect(a0, wb1, a1, b1), swatch::WHITE);
        self.rect(rect(a0, wb0, wa0, wb1), swatch::WHITE);
        self.rect(rect(wa1, wb0, a1, wb1), swatch::WHITE);
        self.rect(water, swatch::WATER);
    }

    /// An inset ridged roof: two tones split along the rectangle's long direction.
    fn roof(&mut self, r: Rect) {
        let (u0, v0, u1, v1) = inset(self.bounds, r, 1.5);
        if u1 - u0 >= v1 - v0 {
            let mid = f32::midpoint(v0, v1);
            self.rect(rect(u0, v0, u1, mid), swatch::BRICK);
            self.rect(rect(u0, mid, u1, v1), swatch::ROOF_BROWN);
        } else {
            let mid = f32::midpoint(u0, u1);
            self.rect(rect(u0, v0, mid, v1), swatch::BRICK);
            self.rect(rect(mid, v0, u1, v1), swatch::ROOF_BROWN);
        }
    }

    /// Warm paving over `blocks`, a joint across the first band, then a ridged roof on each.
    fn layered(&mut self, blocks: &[Rect]) {
        for &r in blocks {
            self.rect(r, PAVING_WARM);
        }
        if let Some(&(u0, v0, u1, v1)) = blocks.first() {
            let mid_v = f32::midpoint(v0, v1);
            let half = 0.6 / self.bounds.size()[2];
            self.rect(rect(u0, mid_v - half, u1, mid_v + half), PAVING_JOINT);
        }
        for &r in blocks {
            self.roof(r);
        }
    }
}

/// `r` shrunk by `m` metres on every side, in shares.
fn inset(bounds: Box3, r: Rect, m: f32) -> Rect {
    let [sx, _, sz] = bounds.size();
    let (u0, v0, u1, v1) = r;
    (u0 + m / sx, v0 + m / sz, u1 - m / sx, v1 - m / sz)
}

/// Paints the `outline` tile named.
pub(super) fn paint(bounds: Box3, outline: Outline) -> Model {
    let mut c = Canvas::blank(bounds);
    c.min_width(0.002);
    // The outlines whose legacy square met a box longer in `z`: the fitting turned them.
    let turn = matches!(
        outline,
        Outline::SlantRoofLawn
            | Outline::NotchPoolLawn
            | Outline::StepDownRoofs
            | Outline::ParkPond
            | Outline::StadiumField
    );
    let mut p = Painter {
        c: &mut c,
        bounds,
        turn,
    };
    {
        match outline {
            Outline::LShapedRoofs => {
                p.layered(&[rect(0.53, 0.5, 1.0, 1.0), rect(0.0, 0.0, 1.0, 0.5)]);
            }
            Outline::LWideRoofs => {
                p.layered(&[rect(0.67, 0.5, 1.0, 1.0), rect(0.0, 0.0, 1.0, 0.5)]);
            }
            Outline::SteppedRoofs => p.layered(&[
                rect(0.67, 0.66, 1.0, 1.0),
                rect(0.34, 0.33, 1.0, 0.66),
                rect(0.0, 0.0, 1.0, 0.33),
            ]),
            Outline::StepDownRoofs => p.layered(&[
                rect(0.0, 0.25, 0.33, 0.9),
                rect(0.33, 0.25, 0.66, 0.63),
                rect(0.66, 0.25, 1.0, 0.45),
            ]),
            Outline::SlantRoofLawn => slant(&mut p),
            Outline::NotchPoolLawn => notch(&mut p),
            Outline::ParkPond => park(&mut p),
            Outline::PlantYards => plant(&mut p),
            Outline::DockBasin => dock(&mut p),
            Outline::StadiumField => stadium(&mut p),
            Outline::PoolSteps => {}
        }
    }
    c.into_model()
}

/// The slant plan: a slanted roof block over warm paving beside its triangular lawn.
fn slant(p: &mut Painter<'_>) {
    // The legacy roof polygon, turned: [(0,0),(1,.17),(1,.8),(0,.8)] -> [(0,1),(.17,0),(.8,0),(.8,1)].
    let roof_poly: [[f32; 2]; 4] = [[0.0, 1.0], [0.17, 0.0], [0.8, 0.0], [0.8, 1.0]];
    p.poly(&roof_poly, PAVING_WARM);
    p.rect(rect(0.3, 0.47, 0.8, 0.48), PAVING_JOINT);
    // The ridged roof, inset, split two-tone at its middle in `v`.
    let upper: [[f32; 2]; 4] = [[0.02, 0.98], [0.1025, 0.5], [0.78, 0.5], [0.78, 0.98]];
    let lower: [[f32; 2]; 4] = [[0.1025, 0.5], [0.185, 0.02], [0.78, 0.02], [0.78, 0.5]];
    p.poly(&upper, swatch::BRICK);
    p.poly(&lower, swatch::ROOF_BROWN);
    // The lawn triangle to the right, with two tree squares on it.
    let lawn: [[f32; 2]; 3] = [[0.8, 1.0], [1.0, 0.0], [1.0, 1.0]];
    p.poly(&lawn, swatch::GRASS);
    for (u, v) in [(0.94, 0.82), (0.96, 0.45)] {
        p.square(u, v, 7.0, swatch::FOLIAGE_DARK);
    }
}

/// The notch plan: a paved block and its strip, a lawn to the right and a rimmed pool
/// in the block's left edge.
fn notch(p: &mut Painter<'_>) {
    p.rect(rect(0.03, 0.0, 0.8, 1.0), PAVING_WARM);
    p.rect(rect(0.8, 0.0, 0.97, 0.25), PAVING_WARM);
    p.rect(rect(0.03, 0.3, 0.8, 0.31), PAVING_JOINT);
    p.roof(rect(0.03, 0.0, 0.8, 1.0));
    p.roof(rect(0.8, 0.0, 0.97, 0.25));
    // The lawn quad along the right edge, with a tree square.
    let lawn: [[f32; 2]; 4] = [[0.8, 1.0], [0.8, 0.25], [1.0, 0.0], [1.0, 1.0]];
    p.poly(&lawn, swatch::GRASS);
    p.square(0.92, 0.85, 7.0, swatch::FOLIAGE_DARK);
    // The pool in its white rim, over the roof's left edge (drawn last).
    p.pool(rect(0.03, 0.45, 0.1, 0.8));
}

/// The park pond: a triangular lawn with its dark pond in a pale rim, and the grey
/// roads at its foot and corner.
fn park(p: &mut Painter<'_>) {
    let lawn: [[f32; 2]; 3] = [[0.0, 1.0], [0.68, 0.3], [0.68, 1.0]];
    p.poly(&lawn, swatch::GRASS);
    p.rect(rect(0.68, 0.3, 1.0, 1.0), swatch::ROAD);
    p.rect(rect(0.85, 0.02, 1.0, 0.2), swatch::ROAD);
    // The pond: a pale rim quad scaled about its centre, then the dark water inside.
    let pond: [[f32; 2]; 4] = [[0.3, 0.88], [0.22, 0.75], [0.32, 0.65], [0.42, 0.8]];
    let centre = [0.315, 0.77];
    let rim: Vec<[f32; 2]> = pond
        .iter()
        .map(|&[u, v]| {
            [
                centre[0] + (u - centre[0]) * 1.3,
                centre[1] + (v - centre[1]) * 1.3,
            ]
        })
        .collect();
    p.poly(&rim, swatch::SAND);
    p.poly(&pond, swatch::SEA);
    for (u, v) in [(0.15, 0.9), (0.5, 0.85)] {
        p.square(u, v, 7.0, swatch::FOLIAGE_DARK);
    }
}

/// The plant, seen from far off: grey yards either side, an angular dark water basin
/// between them at the low edge, a white annex, and thin lines leading off the basin.
fn plant(p: &mut Painter<'_>) {
    // The yards: warm paving left and right of the basin's ground.
    p.rect(rect(0.0, 0.0, 0.4, 0.5), PAVING_WARM);
    p.rect(rect(0.75, 0.0, 1.0, 0.4), PAVING_WARM);
    p.rect(rect(0.4, 0.0, 0.75, 0.4), PAVING_WARM);
    // The white annex block on the left yard and the small block at the far corner.
    p.roof(rect(0.0, 0.0, 0.25, 0.25));
    p.rect(rect(0.05, 0.85, 0.15, 0.95), swatch::WHITE);
    // Thin lines leading off toward the basin, drawn before it.
    p.line((1.0, 0.45), (0.62, 0.24), 1.5, swatch::CHROME);
    p.line((0.65, 0.93), (0.4, 0.79), 1.5, swatch::CHROME);
    p.line((0.95, 0.17), (0.66, 0.06), 1.5, swatch::GRASS);
    // The angular dark basin where the blue block stood, cut into a pentagon.
    let basin: [[f32; 2]; 5] = [
        [0.42, 0.4],
        [0.56, 0.08],
        [0.7, 0.02],
        [0.75, 0.2],
        [0.73, 0.4],
    ];
    p.poly(&basin, swatch::SEA);
}

/// The dock basin: warm quay strips round dark water, with paving joints on the quay
/// and bollard squares along its edges.
fn dock(p: &mut Painter<'_>) {
    // Quay strips (the legacy L and stub, mirrored).
    p.rect(rect(0.0, 0.0, 0.12, 1.0), PAVING_WARM);
    p.rect(rect(0.12, 0.72, 0.5, 1.0), PAVING_WARM);
    p.rect(rect(0.75, 0.0, 1.0, 0.25), PAVING_WARM);
    // The water.
    p.rect(rect(0.5, 0.72, 1.0, 1.0), swatch::SEA);
    p.rect(rect(0.12, 0.0, 0.75, 0.72), swatch::SEA);
    p.rect(rect(0.75, 0.25, 1.0, 0.72), swatch::SEA);
    // Joints across the quay strips.
    p.rect(rect(0.0, 0.35, 0.12, 0.365), PAVING_JOINT);
    p.rect(rect(0.3, 0.72, 0.315, 1.0), PAVING_JOINT);
    p.rect(rect(0.75, 0.1, 1.0, 0.125), PAVING_JOINT);
    // Bollards along the water edges.
    for (u, v) in [(0.06, 0.2), (0.06, 0.55), (0.3, 0.78), (0.87, 0.12)] {
        p.square(u, v, 2.0, swatch::DARK_WOOD);
    }
}

/// The stadium field: an olive surround, a striped pitch, white boundary and centre
/// lines, and a goal box at each end.
fn stadium(p: &mut Painter<'_>) {
    let pitch = rect(0.12, 0.2, 0.88, 0.8);
    p.rect(rect(0.0, 0.0, 1.0, 1.0), swatch::OLIVE_DRAB);
    // Six mowing stripes along `u`.
    let (u0, v0, u1, v1) = pitch;
    for k in 0..6u8 {
        let a = u0 + (u1 - u0) * f32::from(k) / 6.0;
        let b = u0 + (u1 - u0) * f32::from(k + 1) / 6.0;
        let colour = if k % 2 == 0 {
            swatch::GRASS
        } else {
            swatch::FOLIAGE_OLIVE
        };
        p.rect(rect(a, v0, b, v1), colour);
    }
    // White lines: the boundary frame, the halfway line and the centre spot.
    let line_u = 0.4 / p.bounds.size()[0];
    let line_v = 0.4 / p.bounds.size()[2];
    let white = swatch::WHITE;
    p.rect(rect(u0, v0, u1, v0 + line_v), white);
    p.rect(rect(u0, v1 - line_v, u1, v1), white);
    p.rect(rect(u0, v0, u0 + line_u, v1), white);
    p.rect(rect(u1 - line_u, v0, u1, v1), white);
    let mid_u = f32::midpoint(u0, u1);
    p.rect(rect(mid_u - line_u, v0, mid_u + line_u, v1), white);
    p.square(0.5, 0.5, 0.8, white);
    // A goal box framed at each end: two side ticks and a bar inside the pitch.
    for (from, to) in [
        (u0 + 0.08, u0 + 0.08 + line_u),
        (u1 - 0.08 - line_u, u1 - 0.08),
    ] {
        p.rect(rect(from, 0.38, to, 0.62), white);
    }
    p.rect(
        rect(u0 + 0.08, 0.38, u0 + 0.08 + line_u, 0.38 + line_v),
        white,
    );
    p.rect(
        rect(u1 - 0.08 - line_u, 0.38, u1 - 0.08, 0.38 + line_v),
        white,
    );
    p.rect(
        rect(u0 + 0.08, 0.62 - line_v, u0 + 0.08 + line_u, 0.62),
        white,
    );
    p.rect(
        rect(u1 - 0.08 - line_u, 0.62 - line_v, u1 - 0.08, 0.62),
        white,
    );
}
