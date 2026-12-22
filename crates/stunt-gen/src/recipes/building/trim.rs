//! Masses drawn as something other than walls under a roof (#2522): open arched ribs, a hanging
//! cocktail sign and a canvas tent.

use stunt_core::contracts::EmissiveMaterial;

use crate::colour::{Colour, swatch};
use crate::model::{Look, Model};
use crate::parts::wall::{Plan, footprint};
use crate::solid::{Solid, facing, rod, strip, taper_box};
use crate::space::{Box3, Side};

/// What a mass draws in its box in place of walls and a roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trim {
    /// Thin ribs arching from an octagon's corners to one point over its middle, tied by a hoop,
    /// with nothing between them.
    Ribs,
    /// A dark board on two brackets, square to the front, with a neon cocktail glass on both its
    /// faces; the wall it hangs from is behind its box.
    CocktailSign,
    /// A ridge tent: canvas walls and a sagging roof, its front flaps folded back from a dark
    /// opening.
    Tent {
        /// The canvas strips its roof is sewn from.
        strips: u8,
    },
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
    fn at(&self, u: f32, v: f32, t: f32) -> [f32; 3] {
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
    fn toward(&self, from: [f32; 3], to: [f32; 3]) -> [f32; 3] {
        let (a, b) = (
            self.at(from[0], from[1], from[2]),
            self.at(to[0], to[1], to[2]),
        );
        [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
    }

    /// The upright box over `u`, `v` and `t`.
    fn block(&self, u: [f32; 2], v: [f32; 2], t: [f32; 2]) -> Solid {
        let (a, b) = (self.at(u[0], v[0], t[0]), self.at(u[1], v[1], t[1]));
        let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        taper_box([0.0; 4], true).fit(lo, hi)
    }
}

/// The model of `trim` at `p`, in metres; `fine` adds its small pieces.
pub(super) fn draw(trim: Trim, p: &Placed, fine: bool) -> Model {
    match trim {
        Trim::Ribs => ribs(p, fine),
        Trim::CocktailSign => cocktail_sign(p, fine),
        Trim::Tent { strips } => tent(p, strips, fine),
    }
}

fn ribs(p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    let [w, h, l] = p.bounds.size();
    let r = w.min(l) * 0.006;
    let (chords, step) = if fine { (6u8, 1) } else { (3, 2) };
    // The arch's place `a` of the way up a rib whose foot is `[u, v]`, kept inside the box.
    let crown = 1.0 - r / h.max(1e-6);
    let along = |[u, v]: [f32; 2], a: f32| {
        let (sin, cos) = (a * core::f32::consts::FRAC_PI_2).sin_cos();
        p.at(0.5 + (u - 0.5) * cos, 0.5 + (v - 0.5) * cos, sin * crown)
    };
    let feet = footprint(Plan::Octagon, [0.01, 0.01, 0.99, 0.99]);
    let mut frame = Solid::default();
    for foot in feet.iter().step_by(step) {
        for k in 0..chords {
            let share = |k: u8| f32::from(k) / f32::from(chords);
            frame.append(rod(
                along(*foot, share(k)),
                along(*foot, share(k + 1)),
                r,
                3,
            ));
        }
    }
    out.add(frame, p.wall, Look::Flat);
    if fine {
        // The hoop ties the ribs where they turn inward.
        let mut hoop = Solid::default();
        for (foot, next) in feet.iter().zip(feet.iter().cycle().skip(1)) {
            hoop.append(rod(along(*foot, 0.5), along(*next, 0.5), r * 0.8, 3));
        }
        out.add(hoop, p.roof, Look::Flat);
    }
    out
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
                ropes.append(rod(point(hem, v), point([0.01, 0.0], v), r, 3));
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

    fn placed(front: Side) -> Placed {
        Placed {
            bounds: Box3::try_new([0.0; 3], SIZE).unwrap(),
            front,
            wall: Colour([150; 3]),
            roof: Colour([200; 3]),
        }
    }

    const SIDES: [Side; 4] = [Side::S, Side::N, Side::E, Side::W];
    const TRIMS: [Trim; 3] = [Trim::Ribs, Trim::CocktailSign, Trim::Tent { strips: 5 }];

    #[test]
    fn a_trim_stays_in_its_box_and_reaches_its_top() {
        for trim in TRIMS {
            for front in SIDES {
                for fine in [false, true] {
                    let b = draw(trim, &placed(front), fine).bounds().unwrap();
                    let what = format!("{trim:?} {front:?} {fine}: {b:?}");
                    for (a, side) in SIZE.iter().enumerate() {
                        assert!(b.min()[a] >= -0.05 && b.max()[a] <= side + 0.05, "{what}");
                    }
                    assert!((b.max()[1] - SIZE[1]).abs() < 0.05, "{what}");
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
