//! The footprint tiles of #3453, in the `pool_steps` style: warm paving, flat two-tone roofs
//! with a rooftop unit, lawns, pools with a thin white rim, a dock basin, a plant's yards and a
//! marked field.
//!
//! The L and stepped roofs and the stadiums keep the legacy outlines; the other outlines were
//! placed by eye from each original's top view.
//!
//! Coordinates below are box shares `(u, v)`: `u` along `+x` from the box's `-x` end, `v`
//! along `+z` from its `-z` end. The legacy outlines were taken through their own turns
//! (`:z` quarter, `:t` half, the dock's mirror, the scenery turns) into these shares, and
//! where the legacy mesh's square extent met a box longer in `z` than in `x`, through the
//! fitting's quarter turn `(u, v) -> (v, 1 - u)` as well, so each drawing sits where the
//! legacy one sat in its box.

use super::plans::{Footprint, PAVING_JOINT, PAVING_WARM};
use crate::prelude::*;

/// The two sides of a flat grey roof.
const ROOF_LIT: Colour = Colour::rgb(112, 101, 101);
const ROOF_SHADE: Colour = Colour::rgb(98, 88, 88);
/// A rooftop unit, a shade off the paving joint so it is not marked as paving.
pub(super) const ROOF_UNIT: Colour = Colour::rgb(150, 138, 134);

/// The box share of the top view's `(a, b)`, for an unturned outline.
const fn ab(a: f32, b: f32) -> [f32; 2] {
    [1.0 - a, 1.0 - b]
}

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
        let (u0, v0, u1, v1) = inset(self.bounds, r, 4.0);
        if u1 - u0 >= v1 - v0 {
            let mid = f32::midpoint(v0, v1);
            self.rect(rect(u0, v0, u1, mid), ROOF_LIT);
            self.rect(rect(u0, mid, u1, v1), ROOF_SHADE);
        } else {
            let mid = f32::midpoint(u0, u1);
            self.rect(rect(u0, v0, mid, v1), ROOF_LIT);
            self.rect(rect(mid, v0, u1, v1), ROOF_SHADE);
        }
        // A rooftop unit.
        self.square(u0 + (u1 - u0) * 0.3, v0 + (v1 - v0) * 0.3, 6.0, ROOF_UNIT);
    }

    /// Warm paving over `blocks`, then a ridged roof on each.
    fn layered(&mut self, blocks: &[Rect]) {
        for &r in blocks {
            self.rect(r, PAVING_WARM);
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

/// Paints the `footprint` tile named.
pub(super) fn paint(bounds: Box3, footprint: Footprint) -> Model {
    let mut c = Canvas::blank(bounds);
    c.min_width(0.002);
    // The outlines whose legacy square met a box longer in `z`: the fitting turned them.
    let turn = matches!(
        footprint,
        Footprint::SlantRoofLawn
            | Footprint::NotchPoolLawn
            | Footprint::StepDownRoofs
            | Footprint::ParkPond
            | Footprint::StadiumField
    );
    let mut p = Painter {
        c: &mut c,
        bounds,
        turn,
    };
    {
        match footprint {
            Footprint::LShapedRoofs => {
                p.layered(&[rect(0.53, 0.5, 1.0, 1.0), rect(0.0, 0.0, 1.0, 0.5)]);
            }
            Footprint::LWideRoofs => {
                p.layered(&[rect(0.67, 0.5, 1.0, 1.0), rect(0.0, 0.0, 1.0, 0.5)]);
            }
            Footprint::SteppedRoofs => p.layered(&[
                rect(0.67, 0.66, 1.0, 1.0),
                rect(0.34, 0.33, 1.0, 0.66),
                rect(0.0, 0.0, 1.0, 0.33),
            ]),
            Footprint::StepDownRoofs => p.layered(&[
                rect(0.0, 0.0, 0.5, 1.0),
                rect(0.5, 0.0, 0.75, 0.67),
                rect(0.75, 0.0, 1.0, 0.33),
            ]),
            Footprint::SlantRoofLawn => slant(&mut p),
            Footprint::NotchPoolLawn => notch(&mut p),
            Footprint::ParkPond => park(&mut p),
            Footprint::PlantYards => plant(&mut p),
            Footprint::DockBasin => dock(&mut p),
            Footprint::StadiumField => stadium(&mut p),
            Footprint::PoolSteps => {}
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
    p.poly(&upper, ROOF_LIT);
    p.poly(&lower, ROOF_SHADE);
    // The lawn triangle to the right.
    let lawn: [[f32; 2]; 3] = [[0.8, 1.0], [0.8, 0.0], [1.0, 0.0]];
    p.poly(&lawn, swatch::GRASS);
}

/// The notch plan: a paved block ending on a slant, a band of lawn under it, a rimmed
/// pool near its top and two thin booms off that edge. Drawn in the top view's `(a, b)`
/// through `u = b`, `v = 1 - a`.
fn notch(p: &mut Painter<'_>) {
    let at = |a: f32, b: f32| [b, 1.0 - a];
    p.poly(
        &[at(0.0, 0.15), at(0.5, 0.15), at(0.5, 0.8), at(0.0, 0.7)],
        PAVING_WARM,
    );
    p.poly(
        &[at(0.5, 0.095), at(1.0, 0.095), at(1.0, 0.9), at(0.5, 0.8)],
        PAVING_WARM,
    );
    p.roof(rect(0.15, 0.5, 0.68, 1.0));
    p.roof(rect(0.095, 0.0, 0.78, 0.5));
    p.poly(
        &[at(0.0, 0.7), at(1.0, 0.9), at(1.0, 1.0), at(0.0, 0.8)],
        swatch::GRASS,
    );
    p.square(0.79, 0.8, 5.0, swatch::FOLIAGE_DARK);
    p.pool(rect(0.19, 0.62, 0.24, 0.87));
    p.line((0.0, 0.99), (0.15, 0.87), 1.5, swatch::CHROME);
    p.line((0.01, 0.62), (0.095, 0.5), 1.5, swatch::CHROME);
}

/// The park pond: a triangular lawn with its dark pond, the grey roads at its foot and
/// corner, and a thin line up from the lawn's tip.
fn park(p: &mut Painter<'_>) {
    let lawn: [[f32; 2]; 3] = [[0.25, 1.0], [0.7, 0.27], [0.7, 1.0]];
    p.poly(&lawn, swatch::GRASS);
    p.rect(rect(0.7, 0.27, 1.0, 1.0), swatch::ROAD);
    p.rect(rect(0.85, 0.0, 1.0, 0.2), swatch::ROAD);
    p.line((0.0, 0.99), (0.25, 0.99), 1.5, swatch::CHROME);
    let pond: [[f32; 2]; 6] = [
        [0.56, 0.9],
        [0.53, 0.8],
        [0.58, 0.69],
        [0.65, 0.66],
        [0.67, 0.76],
        [0.65, 0.88],
    ];
    p.poly(&pond, swatch::SEA);
    for (u, v) in [(0.63, 0.95), (0.46, 0.91)] {
        p.square(u, v, 7.0, swatch::FOLIAGE_DARK);
    }
}

/// The plant, seen from far off: a stepped grey shore round an angular dark basin, with
/// three long piers and a stub running off it. Drawn in the top view's `(a, b)`.
fn plant(p: &mut Painter<'_>) {
    p.poly(&[ab(0.0, 1.0), ab(0.25, 0.75), ab(0.25, 1.0)], PAVING_WARM);
    p.poly(
        &[
            ab(0.25, 0.75),
            ab(0.44, 0.62),
            ab(0.69, 0.62),
            ab(0.75, 0.75),
            ab(0.75, 1.0),
            ab(0.25, 1.0),
        ],
        swatch::SEA,
    );
    p.poly(
        &[
            ab(0.69, 0.62),
            ab(0.81, 0.62),
            ab(1.0, 0.49),
            ab(1.0, 0.75),
            ab(0.75, 0.75),
        ],
        PAVING_WARM,
    );
    p.poly(
        &[ab(0.75, 0.75), ab(1.0, 0.75), ab(1.0, 1.0), ab(0.75, 1.0)],
        ROOF_LIT,
    );
    for (from, to) in [
        ((0.06, 0.34), (0.25, 0.75)),
        ((0.51, 0.0), (0.81, 0.62)),
        ((0.81, 0.06), (0.99, 0.49)),
        ((0.13, 0.76), (0.17, 0.85)),
    ] {
        let (a, b) = (ab(from.0, from.1), ab(to.0, to.1));
        p.line((a[0], a[1]), (b[0], b[1]), 2.5, swatch::CHROME);
    }
}

/// The dock basin: warm quays along the top, the right and the lower left of dark water,
/// with an angled jetty and a stepped one. Drawn in the top view's `(a, b)`.
fn dock(p: &mut Painter<'_>) {
    p.rect(rect(0.0, 0.0, 1.0, 1.0), swatch::SEA);
    let mut quay = |a0: f32, b0: f32, a1: f32, b1: f32| {
        p.poly(
            &[ab(a0, b0), ab(a1, b0), ab(a1, b1), ab(a0, b1)],
            PAVING_WARM,
        );
    };
    quay(0.5, 0.0, 1.0, 0.135);
    quay(0.87, 0.135, 1.0, 1.0);
    quay(0.0, 0.74, 0.25, 1.0);
    quay(0.2, 0.45, 0.25, 0.74);
    quay(0.25, 0.24, 0.31, 0.45);
    p.poly(
        &[
            ab(0.02, 0.24),
            ab(0.08, 0.24),
            ab(0.18, 0.74),
            ab(0.11, 0.74),
        ],
        PAVING_WARM,
    );
    for (a, b) in [(0.935, 0.3), (0.935, 0.7), (0.7, 0.07), (0.1, 0.87)] {
        let [u, v] = ab(a, b);
        p.square(u, v, 2.0, swatch::DARK_WOOD);
    }
}

/// The stadium field: a grey-green surround, a mown pitch striped across its length, and
/// white side lines and yard lines.
fn stadium(p: &mut Painter<'_>) {
    p.rect(rect(0.0, 0.0, 1.0, 1.0), Colour::rgb(120, 132, 112));
    let (u0, v0, u1, v1) = (0.12, 0.2, 0.88, 0.8);
    for k in 0..8u8 {
        let a = u0 + (u1 - u0) * f32::from(k) / 8.0;
        let b = u0 + (u1 - u0) * f32::from(k + 1) / 8.0;
        let colour = if k % 2 == 0 {
            swatch::GRASS
        } else {
            swatch::FOLIAGE_OLIVE
        };
        p.rect(rect(a, v0, b, v1), colour);
    }
    let [sx, _, sz] = p.bounds.size();
    // Lines 1 m wide, on whichever side of the box each share runs along.
    let (wu, wv) = (1.0 / sx, 1.0 / sz);
    p.rect(rect(u0, v0, u1, v0 + wv), swatch::WHITE);
    p.rect(rect(u0, v1 - wv, u1, v1), swatch::WHITE);
    for u in [u0, 0.22, 0.31, 0.5, 0.69, 0.78, u1 - wu] {
        p.rect(rect(u, v0, u + wu, v1), swatch::WHITE);
    }
}
