//! Masses drawn as something other than walls under a roof (#2522): an open dome of ribs, a
//! railing, a hanging cocktail sign, a canvas tent, and an arched porch and windows.

use stunt_core::contracts::EmissiveMaterial;

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::arcade::{Arcade, Head, arcade};
use crate::parts::railing::{Railing, railing};
use crate::parts::wall::{Plan, footprint};
use crate::solid::{Solid, facing, rod, strip, taper_box, tube};
use crate::space::{Axis, Box3, Detail, Path, Side};

use super::marks::{front_decal, front_decal_or_panel};
use super::{blocks, civic, lots, odd, plain, shops, smalls, street, works, yards};

/// What a mass draws in its box in place of walls and a roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trim {
    /// An open ogee dome: thin ribs upright from an octagon's corners, then sweeping in and up to
    /// a finial over its middle, tied by two hoops, with nothing between them.
    Ribs,
    /// A railing round an octagon, open at the front.
    Railing,
    /// A small authored building.
    Small(smalls::Piece),
    /// A porch against a wall behind it: an arcade across its outer side and an arch in each end.
    ArchedPorch {
        /// Its outer side, whichever way the building faces.
        out: Side,
        /// The arches across that side.
        arches: u8,
    },
    /// A row of arched windows in pale surrounds, on the wall behind its box.
    ArchedWindows {
        /// The side the windows face, whichever way the building faces.
        out: Side,
        /// How many there are.
        count: u8,
    },
    /// A dark board on two brackets, square to the front, with a neon cocktail glass on both its
    /// faces; the wall it hangs from is behind its box.
    CocktailSign,
    /// An authored civic or lodging building.
    Civic(civic::Piece),
    /// A ridge tent: canvas walls and a sagging roof, its front flaps folded back from a dark
    /// opening.
    Tent {
        /// The canvas strips its roof is sewn from.
        strips: u8,
    },
    /// A piece of the works.
    Works(works::Piece),
    /// A piece of an authored lot.
    Lot(lots::Piece),
    /// An authored shop.
    Shop(shops::Piece),
    /// A flat sheet of paving just above the box's floor, in the wall colour.
    Paving,
    /// A plain flat-roofed block, with or without a false front at its front end.
    Plain(plain::Piece),
    /// A stand-in block, or a hardware-store front at its front end (#3458 batch D).
    Block(blocks::Piece),
    /// An odd small building or lot (#3458 batch C).
    Odd(odd::Piece),
    /// A street building redrawn (#3458 batch B).
    Street(street::Piece),
    /// A yard or scatter redrawn (#3458 batch A).
    Yards(yards::Piece),
}

/// The glass's tubes, unlit.
const NEON_GLASS: Colour = swatch::WHITE;
/// The sign's border tube, unlit: a neon pink no swatch names.
const NEON_EDGE: Colour = Colour::rgb(240, 90, 130);
/// The light the glass and its border give at night.
const GLASS_GLOW: [u8; 3] = [90, 220, 230];
const EDGE_GLOW: [u8; 3] = [240, 60, 110];

/// A trimmed mass's box, seen from its front.
#[derive(Clone, Copy, Debug)]
pub(super) struct Placed {
    /// The mass's box, in metres.
    pub bounds: Box3,
    /// The side its front faces.
    pub front: Side,
    /// The mass's wall colour.
    pub wall: Colour,
    /// The mass's roof colour.
    pub roof: Colour,
}

impl Placed {
    /// The point `u` along the front, `v` back from it and `t` up, each a share of the box.
    pub(super) fn at(&self, u: f32, v: f32, t: f32) -> [f32; 3] {
        let ([x0, y0, z0], [w, h, l]) = (self.bounds.min(), self.bounds.size());
        let (x, z) = match self.front {
            Side::S => (u, v),
            Side::N => (u, 1.0 - v),
            Side::W => (v, u),
            Side::E => (1.0 - v, u),
        };
        [x0 + x * w, y0 + t * h, z0 + z * l]
    }

    /// The way from one point of the box to another: which way a face looks.
    pub(super) fn toward(&self, from: [f32; 3], to: [f32; 3]) -> [f32; 3] {
        let (a, b) = (
            self.at(from[0], from[1], from[2]),
            self.at(to[0], to[1], to[2]),
        );
        [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
    }

    /// The upright box over `u`, `v` and `t`.
    pub(super) fn block(&self, u: [f32; 2], v: [f32; 2], t: [f32; 2]) -> Solid {
        let (a, b) = (self.at(u[0], v[0], t[0]), self.at(u[1], v[1], t[1]));
        let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        taper_box([0.0; 4], true).fit(lo, hi)
    }
}

/// Adds `trim` at `p` to `out`, painting on the walls already there where it has no solid of
/// its own to paint on.
pub(super) fn lay(out: &mut Model, trim: Trim, p: &Placed, fine: bool) {
    let facing = |front: Side| Placed { front, ..*p };
    match trim {
        Trim::ArchedPorch { out: to, arches } => arched_porch(out, &facing(to), arches, fine),
        Trim::ArchedWindows { out: to, count } => arched_windows(out, &facing(to), count, fine),
        _ => {
            out.push(draw(trim, p, fine));
        }
    }
}

/// The model of `trim` at `p`, in metres; `fine` adds its small pieces.
fn draw(trim: Trim, p: &Placed, fine: bool) -> Model {
    match trim {
        Trim::Ribs => ribs(p, fine),
        Trim::Railing => railing_round(p),
        Trim::ArchedPorch { .. } | Trim::ArchedWindows { .. } => {
            unreachable!("laid into the whole model")
        }
        Trim::CocktailSign => cocktail_sign(p, fine),
        Trim::Civic(piece) => civic::draw(piece, p, fine),
        Trim::Tent { strips } => tent(p, strips, fine),
        Trim::Small(piece) => smalls::draw(piece, p, fine),
        Trim::Works(piece) => works::draw(piece, p, fine),
        Trim::Lot(piece) => lots::draw(piece, p, fine),
        Trim::Shop(piece) => shops::draw(piece, p, fine),
        Trim::Paving => paving(p),
        Trim::Plain(piece) => plain::draw(piece, p, fine),
        Trim::Block(piece) => blocks::draw(piece, p, fine),
        Trim::Odd(piece) => odd::draw(piece, p, fine),
        Trim::Street(piece) => street::draw(piece, p, fine),
        Trim::Yards(piece) => yards::draw(piece, p, fine),
    }
}

/// How far paving stands above the floor, in metres: clear of the ground, under a wheel's foot.
const PAVING_LIFT: f32 = 0.05;

fn paving(p: &Placed) -> Model {
    let t = PAVING_LIFT / p.bounds.size()[1];
    let ring = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|[u, v]| p.at(u, v, t));
    let mut out = Model::new();
    out.add(facing(&ring, [0.0, 1.0, 0.0]), p.wall, Look::Flat);
    out
}

/// A rib's `[out, up]` from its foot: out from the middle as a share of the foot's distance, up
/// as a share of the box's height. It stands upright, turns in, then sweeps up to the finial.
const RIB: [[f32; 2]; 7] = [
    [1.0, 0.0],
    [1.0, 0.36],
    [0.9, 0.54],
    [0.62, 0.67],
    [0.3, 0.75],
    [0.1, 0.84],
    [0.0, RIB_TOP],
];
/// Where the ribs meet, under the finial.
const RIB_TOP: f32 = 0.93;
/// The places on [`RIB`] a coarse rib keeps, and those a hoop ties.
const RIB_COARSE: [usize; 5] = [0, 1, 3, 4, 6];
const RIB_HOOPS: [usize; 2] = [1, 3];

fn ribs(p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    let [w, h, l] = p.bounds.size();
    let r = w.min(l) * 0.007;
    let along = |[u, v]: [f32; 2], [away, t]: [f32; 2]| {
        p.at(0.5 + (u - 0.5) * away, 0.5 + (v - 0.5) * away, t)
    };
    // The feet stand in from the side by a rib's own half-width.
    let feet = footprint(Plan::Octagon, [0.01, 0.01, 0.99, 0.99]);
    let (curve, step): (Vec<[f32; 2]>, usize) = if fine {
        (RIB.to_vec(), 1)
    } else {
        let kept = RIB_COARSE.iter().filter_map(|&k| RIB.get(k).copied());
        (kept.collect(), 2)
    };
    let mut frame = Solid::default();
    for foot in feet.iter().step_by(step) {
        for (a, b) in curve.iter().zip(curve.iter().skip(1)) {
            frame.append(rod(along(*foot, *a), along(*foot, *b), r, 3));
        }
    }
    out.add(frame, p.wall, Look::Flat);
    if fine {
        let mut hoops = Solid::default();
        for ring in RIB_HOOPS.iter().filter_map(|&k| RIB.get(k)) {
            for (foot, next) in feet.iter().zip(feet.iter().cycle().skip(1)) {
                hoops.append(rod(along(*foot, *ring), along(*next, *ring), r * 0.8, 3));
            }
        }
        out.add(hoops, p.wall.darker(0.15), Look::Flat);
    }
    // The finial: a drop with its widest part low, up to the box's top.
    let (foot, top) = (p.at(0.5, 0.5, RIB_TOP - 0.05), p.at(0.5, 0.5, 1.0));
    let (belly, tall) = (h * 0.04, top[1] - foot[1]);
    let sides = if fine { 6 } else { 4 };
    let rings = [
        (foot, r),
        ([foot[0], foot[1] + tall * 0.35, foot[2]], belly),
        (top, r * 0.3),
    ];
    out.add(tube(&rings, sides, 0.0), p.roof, Look::Flat);
    out
}

fn railing_round(p: &Placed) -> Model {
    let [w, h, l] = p.bounds.size();
    // Half a post's side, and how far in from the box's side it stands.
    let half = w.min(l) * 0.005;
    let inset = 0.01;
    let ring = footprint(Plan::Octagon, [inset, inset, 1.0 - inset, 1.0 - inset]);
    // The octagon's first edge lies along `v = inset`: the front, left open.
    let path: Vec<[f32; 3]> = ring
        .iter()
        .skip(1)
        .chain(ring.first())
        .map(|&[u, v]| p.at(u, v, 0.0))
        .collect();
    let spec = Railing {
        height: h,
        // Posts at the corners alone.
        post_spacing: 0.0,
        rails: 2,
        post_half: half,
        rail_half: half * 0.6,
    };
    railing(Path::new(&path), spec, p.wall)
}

/// The outline of an arched opening over `u0..u1`, `[u, t]`: upright to `spring`, then half an
/// ellipse of `chords` up to `top`.
fn arch([u0, u1]: [f32; 2], [foot, spring, top]: [f32; 3], chords: u8) -> Vec<[f32; 2]> {
    let (mid, half) = (f32::midpoint(u0, u1), (u1 - u0) / 2.0);
    let mut ring = vec![[u0, foot]];
    for k in 0..=chords {
        let turn = core::f32::consts::PI * f32::from(k) / f32::from(chords.max(1));
        ring.push([
            mid - half * turn.cos(),
            spring + (top - spring) * turn.sin(),
        ]);
    }
    ring.push([u1, foot]);
    ring
}

/// An arched panel of `ring` at depth `v`, facing the front.
fn panel(p: &Placed, ring: &[[f32; 2]], v: f32) -> Solid {
    let ring: Vec<[f32; 3]> = ring.iter().map(|&[u, t]| p.at(u, v, t)).collect();
    facing(&ring, p.toward([0.5, 1.0, 0.0], [0.5, 0.0, 0.0]))
}

/// The porch's wall, a share of its width.
const PORCH_WALL: f32 = 0.05;

fn arched_porch(out: &mut Model, p: &Placed, arches: u8, fine: bool) {
    let [w, _, l] = p.bounds.size();
    let (across, along, deep) = match p.front {
        Side::S | Side::N => (Axis::X, Axis::Z, w / l.max(1e-6)),
        Side::E | Side::W => (Axis::Z, Axis::X, l / w.max(1e-6)),
    };
    let arches = arches.max(1);
    let thick = (PORCH_WALL * deep).min(0.4);
    if !fine {
        // The walls whole, with the arches painted dark on them.
        out.add(
            p.block([0.0, 1.0], [0.0, 1.0], [0.0, 1.0]),
            p.wall,
            Look::Flat,
        );
        for k in 0..arches {
            let bay = |s: f32| (f32::from(k) + s) / f32::from(arches);
            let ring = arch([bay(0.18), bay(0.82)], [0.0, 0.5, 0.8], 4);
            front_decal(out, p, 0.0, &ring, swatch::GLASS);
        }
        return;
    }
    let detail = Detail::from_budget(500);
    let mut wall = |bounds: Solid, axis: Axis, openings: u8| {
        let spec = Arcade {
            openings,
            opening_share: 0.68,
            spring: 0.5,
            head: Head::Round,
            sill: 0.0,
        };
        out.push(arcade(bounds.bounds_box(), axis, spec, detail, p.wall));
    };
    let full = [0.0, 1.0];
    wall(p.block(full, [0.0, thick], full), across, arches);
    for u in [[0.0, PORCH_WALL], [1.0 - PORCH_WALL, 1.0]] {
        wall(p.block(u, [thick, 1.0], full), along, 1);
    }
    // A paved floor inside the walls, and a timber door in the hall's end behind them.
    let inside = [PORCH_WALL, 1.0 - PORCH_WALL];
    out.add(
        p.block(inside, [thick, 1.0], [0.0, 0.03]),
        swatch::BRICK,
        Look::Flat,
    );
    // The door, painted on the hall's end.
    let door = [[0.38, 0.03], [0.62, 0.03], [0.62, 0.75], [0.38, 0.75]];
    front_decal_or_panel(out, p, 1.0, &door, swatch::DARK_WOOD);
}

fn arched_windows(out: &mut Model, p: &Placed, count: u8, fine: bool) {
    let count = count.max(1);
    let chords = if fine { 6 } else { 4 };
    let bay = |k: u8, s: f32| (f32::from(k) + s) / f32::from(count);
    if fine {
        let mut surrounds = Solid::default();
        for k in 0..count {
            let ring = arch([bay(k, 0.22), bay(k, 0.78)], [0.22, 0.6, 0.86], chords);
            surrounds.append(panel(p, &ring, 0.9));
        }
        out.add(surrounds, p.wall, Look::Flat);
    }
    // The glass, painted on its surround, or without one on the wall behind.
    let wall = if fine { 0.9 } else { 1.0 };
    for k in 0..count {
        let ring = arch([bay(k, 0.3), bay(k, 0.7)], [0.28, 0.6, 0.79], chords);
        front_decal_or_panel(out, p, wall, &ring, swatch::GLASS);
    }
}

/// The cocktail glass, as convex outlines in the board's `[across, up]`: the bowl, stem and foot.
const GLASS: [&[[f32; 2]]; 3] = [
    &[[0.14, 0.88], [0.86, 0.88], [0.5, 0.5]],
    &[[0.46, 0.55], [0.54, 0.55], [0.54, 0.16], [0.46, 0.16]],
    &[[0.26, 0.12], [0.74, 0.12], [0.54, 0.2], [0.46, 0.2]],
];

fn cocktail_sign(p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    // The board stops short of the wall, which the brackets reach.
    let back = 0.8;
    out.add(
        p.block([0.2, 0.8], [0.0, back], [0.0, 1.0]),
        p.wall,
        Look::Flat,
    );
    for t in [0.25, 0.75] {
        out.add(
            p.block([0.4, 0.6], [back, 1.0], [t - 0.03, t + 0.03]),
            p.roof,
            Look::Flat,
        );
    }
    for (u, away) in [(0.0, -1.0), (1.0, 1.0)] {
        let side = p.toward([0.5, 0.5, 0.5], [0.5 + away, 0.5, 0.5]);
        // The tubes stand a little off the board, at the box's side.
        let panel = |ring: &[[f32; 2]]| {
            let ring: Vec<[f32; 3]> = ring.iter().map(|q| p.at(u, q[0] * back, q[1])).collect();
            facing(&ring, side)
        };
        let mut glass = Solid::default();
        for part in GLASS {
            glass.append(panel(part));
        }
        out.add(
            glass,
            NEON_GLASS,
            Look::Emissive(EmissiveMaterial::night(GLASS_GLOW)),
        );
        if fine {
            let mut edge = Solid::default();
            for [s0, t0, s1, t1] in [
                [0.0, 0.0, 1.0, 0.05],
                [0.0, 0.95, 1.0, 1.0],
                [0.0, 0.05, 0.08, 0.95],
                [0.92, 0.05, 1.0, 0.95],
            ] {
                edge.append(panel(&[[s0, t0], [s1, t0], [s1, t1], [s0, t1]]));
            }
            out.add(
                edge,
                NEON_EDGE,
                Look::Emissive(EmissiveMaterial::night(EDGE_GLOW)),
            );
        }
    }
    out
}

/// The tent's wall line in from the box's sides, its eaves' height and the front wall's setback,
/// which the folded flaps fill.
const TENT_WALL: f32 = 0.05;
const TENT_EAVE: f32 = 0.48;
const TENT_FRONT: f32 = 0.08;
/// The tent's ridge, under the tips of its poles.
const TENT_RIDGE: f32 = 0.95;
/// Where the roof sags between eave and ridge, `[u, t]`: under the straight line.
const TENT_SAG: [f32; 2] = [0.27, 0.67];
/// How wide a seam between two roof strips is, a share of the depth.
const TENT_SEAM: f32 = 0.015;
/// The opening's top and the half-width of its foot.
const TENT_DOOR: [f32; 2] = [0.66, 0.2];

fn tent(p: &Placed, strips: u8, fine: bool) -> Model {
    let mut out = Model::new();
    let (front, back) = (TENT_FRONT, 1.0);
    let [door_top, door_half] = TENT_DOOR;
    let (canvas, side_canvas) = (p.roof, p.wall);
    let ahead = p.toward([0.5, 1.0, 0.0], [0.5, 0.0, 0.0]);
    let behind = ahead.map(|c| -c);
    let up = [0.0, 1.0, 0.0];
    let mut inside = Solid::default();
    let mut flaps = Solid::default();
    let mut ends = Solid::default();
    let mut walls = Solid::default();
    let mut skirt = Solid::default();
    // Both halves, mirrored about the ridge.
    for m in [false, true] {
        let u = |u: f32| if m { 1.0 - u } else { u };
        let (foot, eave) = ([TENT_WALL, 0.0], [TENT_WALL, TENT_EAVE]);
        let ridge = [0.5, TENT_RIDGE];
        let point = |[a, t]: [f32; 2], v: f32| p.at(u(a), v, t);
        let ring = |q: &[[f32; 2]], v: f32| q.iter().map(|c| point(*c, v)).collect::<Vec<_>>();
        let hinge = [0.5 - door_half, 0.0];
        let apex = [0.5, door_top];
        ends.append(facing(&ring(&[foot, hinge, apex, eave], front), ahead));
        // The sag point sees the whole upper gable, which is not convex.
        ends.append(facing(&ring(&[TENT_SAG, eave, apex, ridge], front), ahead));
        ends.append(facing(
            &ring(&[TENT_SAG, eave, foot, [0.5, 0.0], ridge], back),
            behind,
        ));
        inside.append(facing(&ring(&[apex, hinge, [0.5, 0.0]], front), ahead));
        // The flap hangs from the opening's edge, folded forward and out.
        flaps.append(strip(
            &[point(hinge, front), point(apex, front)],
            &[point([0.14, 0.0], 0.0), point([0.4, 0.58], front * 0.4)],
        ));
        let out_u = p.toward([u(0.5), 0.5, 0.0], [u(0.0), 0.5, 0.0]);
        walls.append(facing(
            &[
                point(foot, front),
                point(foot, back),
                point(eave, back),
                point(eave, front),
            ],
            out_u,
        ));
        // The roof in strips, with a darker seam where two are sewn together.
        let n = if fine { strips.max(1) } else { 1 };
        let cut = |k: u8| front + (back - front) * f32::from(k) / f32::from(n);
        let mut lay = |v0: f32, v1: f32, colour: Colour| {
            let mut strip = Solid::default();
            for (a, b) in [(eave, TENT_SAG), (TENT_SAG, ridge)] {
                strip.append(facing(
                    &[point(a, v0), point(a, v1), point(b, v1), point(b, v0)],
                    up,
                ));
            }
            out.add(strip, colour, Look::Flat);
        };
        for k in 0..n {
            let from = if k == 0 { front } else { cut(k) + TENT_SEAM };
            lay(from, cut(k + 1), canvas);
            if k > 0 {
                lay(cut(k), from, canvas.darker(0.2));
            }
        }
        // The roof's skirt hangs out over the wall, to the box's side.
        let hem = [0.0, TENT_EAVE - 0.08];
        skirt.append(strip(
            &[point(eave, front), point(eave, back)],
            &[point(hem, front), point(hem, back)],
        ));
        if fine {
            let r = 0.004 * p.bounds.size()[1];
            let mut ropes = Solid::default();
            for v in [0.15, 0.54, 0.93] {
                ropes.append(rod(point(hem, v), point([0.01, 0.004], v), r, 3));
            }
            out.add(ropes, swatch::SAND, Look::Flat);
        }
    }
    out.add(walls, side_canvas, Look::Flat);
    out.add(ends, canvas, Look::Flat);
    out.add(skirt, canvas.darker(0.12), Look::Flat);
    out.add(flaps, canvas.lighter(0.5), Look::Flat);
    out.add(inside, swatch::GLASS, Look::Flat);
    // A pole's tip stands through the ridge at each end.
    for v in [front, back - 0.03] {
        out.add(
            p.block([0.485, 0.515], [v, v + 0.03], [TENT_RIDGE - 0.02, 1.0]),
            swatch::WOOD,
            Look::Flat,
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;

    const SIZE: [f32; 3] = [6.0, 5.0, 8.0];

    /// A wall of its own colour across the back of the box, as a hall stands behind a porch or
    /// a row of windows.
    const BEHIND: Colour = Colour([1, 2, 3]);

    fn alone(trim: Trim, p: &Placed, fine: bool) -> Model {
        let mut m = Model::new();
        if matches!(trim, Trim::ArchedPorch { .. } | Trim::ArchedWindows { .. }) {
            let out = match trim {
                Trim::ArchedPorch { out, .. } | Trim::ArchedWindows { out, .. } => out,
                _ => p.front,
            };
            let back = Placed { front: out, ..*p };
            let ring = [[0.0, 0.0], [1.0, 0.0], [1.0, 0.8], [0.0, 0.8]];
            m.add(panel(&back, &ring, 1.0), BEHIND, Look::Flat);
        }
        lay(&mut m, trim, p, fine);
        m
    }

    fn placed(front: Side) -> Placed {
        Placed {
            bounds: Box3::try_new([0.0; 3], SIZE).unwrap(),
            front,
            wall: Colour([150; 3]),
            roof: Colour([200; 3]),
        }
    }

    const SIDES: [Side; 4] = [Side::S, Side::N, Side::E, Side::W];
    const TRIMS: [Trim; 6] = [
        Trim::Ribs,
        Trim::Railing,
        Trim::ArchedPorch {
            out: Side::E,
            arches: 2,
        },
        Trim::ArchedWindows {
            out: Side::E,
            count: 4,
        },
        Trim::CocktailSign,
        Trim::Tent { strips: 5 },
    ];

    #[test]
    fn a_trim_stays_in_its_box_and_reaches_its_top() {
        for trim in TRIMS {
            for front in SIDES {
                for fine in [false, true] {
                    let b = alone(trim, &placed(front), fine).bounds().unwrap();
                    let what = format!("{trim:?} {front:?} {fine}: {b:?}");
                    for (a, side) in SIZE.iter().enumerate() {
                        assert!(b.min()[a] >= -0.05 && b.max()[a] <= side + 0.05, "{what}");
                    }
                    // Windows stop short of the eave.
                    if !matches!(trim, Trim::ArchedWindows { .. }) {
                        assert!((b.max()[1] - SIZE[1]).abs() < 0.05, "{what}");
                    }
                }
            }
        }
    }

    /// The area `colour` covers looking along `axis` in `m`.
    fn seen(m: &Model, colour: Colour, axis: usize) -> f32 {
        let mesh = m.clone().finish_with(SIZE, FitMode::Exact);
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, c)| c.contains(&colour.0))
            .map(|((corners, _), _)| crate::solid::facet(*corners)[axis].abs() / 2.0)
            .sum()
    }

    /// Nothing but thin ribs between the platform and the crown: from above, the open share of
    /// the box is most of it.
    #[test]
    fn ribs_leave_the_dome_open() {
        for fine in [false, true] {
            let m = draw(Trim::Ribs, &placed(Side::S), fine);
            let cover = seen(&m, Colour([150; 3]), 1) + seen(&m, Colour([200; 3]), 1);
            // Each rod is drawn on its upper and under sides.
            assert!(cover / 2.0 < 0.15 * SIZE[0] * SIZE[2], "{cover}");
        }
    }

    /// The triangles of `trim` whose middle is within `near` of the box's `side`, a share of the
    /// box, over the middle tenth of that side.
    fn mid_side(trim: Trim, front: Side, side: Side, near: f32) -> usize {
        let mesh = alone(trim, &placed(front), true).finish_with(SIZE, FitMode::Exact);
        let placed = placed(side);
        let [w, _, l] = SIZE;
        mesh.triangles
            .iter()
            .filter(|(corners, _)| {
                let mid = |a: usize| corners.iter().map(|c| c[a]).sum::<f32>() / 3.0;
                let (x, z) = (mid(0) / w, mid(2) / l);
                let (u, v) = match placed.front {
                    Side::S => (x, z),
                    Side::N => (x, 1.0 - z),
                    Side::W => (z, x),
                    Side::E => (z, 1.0 - x),
                };
                v < near && (u - 0.5).abs() < 0.2
            })
            .count()
    }

    #[test]
    fn a_railing_is_open_at_the_front_alone() {
        for front in SIDES {
            for side in SIDES {
                let drawn = mid_side(Trim::Railing, front, side, 0.1);
                assert_eq!(drawn == 0, side == front, "{front:?} {side:?}: {drawn}");
            }
        }
    }

    /// An arched porch faces its own `out`, not the building's front, and can be seen through.
    #[test]
    fn an_arched_porch_is_open_through_its_arches() {
        for (out, axis) in [(Side::N, 2), (Side::S, 2), (Side::E, 0), (Side::W, 0)] {
            for arches in [2, 3] {
                let trim = Trim::ArchedPorch { out, arches };
                let across = SIZE[2 - axis] * SIZE[1];
                let near = placed(Side::S).wall;
                let wall = |fine| seen(&alone(trim, &placed(Side::S), fine), near, axis) / across;
                // Both faces of the arcade, and the jambs' ends of the walls beside it.
                assert!(wall(true) < 1.6, "{out:?} {arches}: {}", wall(true));
                let mesh = alone(trim, &placed(Side::S), false);
                assert!(mesh.tris() < 40, "{out:?} {arches}: {}", mesh.tris());
                let dark = seen(&mesh, swatch::GLASS, axis) / across;
                assert!((0.3..0.7).contains(&dark), "{out:?} {arches}: {dark}");
            }
        }
    }

    #[test]
    fn a_cocktail_sign_shows_its_glass_on_both_faces() {
        for (front, axis) in [(Side::N, 0), (Side::S, 0), (Side::E, 2), (Side::W, 2)] {
            let mesh =
                draw(Trim::CocktailSign, &placed(front), true).finish_with(SIZE, FitMode::Exact);
            let (mut near, mut far) = (0, 0);
            for ((corners, _), c) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                if c.contains(&NEON_GLASS.0) {
                    if crate::solid::facet(*corners)[axis] > 0.0 {
                        near += 1;
                    } else {
                        far += 1;
                    }
                }
            }
            assert!(near > 0 && near == far, "{front:?}: {near} and {far}");
        }
    }

    /// The tent's flaps stand apart before a dark opening that is narrower at the top.
    #[test]
    fn a_tents_flaps_part_before_a_dark_opening() {
        for (front, axis) in [(Side::N, 2), (Side::S, 2), (Side::E, 0), (Side::W, 0)] {
            let m = draw(Trim::Tent { strips: 5 }, &placed(front), false);
            let across = SIZE[2 - axis] * SIZE[1];
            let dark = seen(&m, swatch::GLASS, axis) / across;
            assert!((0.08..0.3).contains(&dark), "{front:?}: {dark}");
            // Both sides of both flaps.
            let flaps = seen(&m, Colour([200; 3]).lighter(0.5), axis) / 2.0 / across;
            assert!(flaps > 0.05, "{front:?}: {flaps}");
        }
    }
}
