//! Paint on a flat face, split into coloured rectangles.
//!
//! Window strips, panes, stripes, checks, a door or a sign tile the face with no rectangle laid
//! over another, so nothing fights for depth. Each face is two triangles per run of one colour.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use crate::solid::{Face as Tri, Solid, cross, dot};

/// A flat face: the points `o + s * u + t * v` for `s` and `t` in `0..=1`, seen from the side
/// `u x v` points to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// The corner at `s = t = 0`.
    pub o: [f32; 3],
    /// The edge along `s`.
    pub u: [f32; 3],
    /// The edge along `t`.
    pub v: [f32; 3],
}

impl Face {
    /// The point at `(s, t)`.
    #[must_use]
    pub fn at(&self, s: f32, t: f32) -> [f32; 3] {
        [0, 1, 2].map(|a| self.o[a] + s * self.u[a] + t * self.v[a])
    }

    /// The lengths of `u` and `v`.
    #[must_use]
    pub fn size(&self) -> [f32; 2] {
        [dot(self.u, self.u).sqrt(), dot(self.v, self.v).sqrt()]
    }

    /// The side it faces.
    #[must_use]
    pub fn normal(&self) -> [f32; 3] {
        cross(self.u, self.v)
    }

    /// The part from `s0..s1`, `t0..t1`.
    #[must_use]
    pub fn sub(&self, [s0, t0, s1, t1]: [f32; 4]) -> Self {
        Self {
            o: self.at(s0, t0),
            u: self.u.map(|c| c * (s1 - s0)),
            v: self.v.map(|c| c * (t1 - t0)),
        }
    }
}

/// A rectangle `[s0, t0, s1, t1]` of a face and its colour; `None` leaves it unpainted for
/// another part (an emblem) to fill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    /// The rectangle, in face fractions.
    pub rect: [f32; 4],
    /// Its colour, or `None` for a hole.
    pub ink: Option<[u8; 3]>,
}

impl Patch {
    /// A patch of `ink` over `rect`.
    #[must_use]
    pub const fn new(rect: [f32; 4], ink: [u8; 3]) -> Self {
        Self {
            rect,
            ink: Some(ink),
        }
    }
}

/// A run of a row of paint: from `s0` to `s1` in one ink.
type Span = (f32, f32, Option<[u8; 3]>);

/// A rectangle of a face and its ink (`None` for a hole).
pub type Run = ([f32; 4], Option<[u8; 3]>);

/// The runs a face paints in.
///
/// The face in `base` with `patches` laid on in order (a later one over an earlier), split into
/// rows and merged into the fewest runs a row allows, and equal rows merged.
#[must_use]
pub fn runs(base: [u8; 3], patches: &[Patch]) -> Vec<Run> {
    let clip = |x: f32| x.clamp(0.0, 1.0);
    let mut ss = vec![0.0, 1.0];
    let mut ts = vec![0.0, 1.0];
    for p in patches {
        let [s0, t0, s1, t1] = p.rect.map(clip);
        ss.extend([s0, s1]);
        ts.extend([t0, t1]);
    }
    for v in [&mut ss, &mut ts] {
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
    }
    let ink_at = |s: f32, t: f32| {
        patches
            .iter()
            .rev()
            .find(|p| {
                let [s0, t0, s1, t1] = p.rect.map(clip);
                s > s0 && s < s1 && t > t0 && t < t1
            })
            .map_or(Some(base), |p| p.ink)
    };
    // Each row: its bottom, top and runs as (s0, s1, ink).
    let mut rows: Vec<(f32, f32, Vec<Span>)> = Vec::new();
    for tw in ts.windows(2) {
        let &[t0, t1] = tw else { continue };
        let tm = f32::midpoint(t0, t1);
        let mut row: Vec<Span> = Vec::new();
        for sw in ss.windows(2) {
            let &[s0, s1] = sw else { continue };
            let ink = ink_at(f32::midpoint(s0, s1), tm);
            match row.last_mut() {
                Some(last) if last.2 == ink => last.1 = s1,
                _ => row.push((s0, s1, ink)),
            }
        }
        match rows.last_mut() {
            Some(last) if last.2 == row => last.1 = t1,
            _ => rows.push((t0, t1, row)),
        }
    }
    rows.into_iter()
        .flat_map(|(t0, t1, row)| {
            row.into_iter()
                .map(move |(s0, s1, ink)| ([s0, t0, s1, t1], ink))
        })
        .collect()
}

/// The triangles [`paint`] draws `patches` in: two per run that is not a hole.
#[must_use]
pub fn cost(base: [u8; 3], patches: &[Patch]) -> u32 {
    let n = runs(base, patches).iter().filter(|r| r.1.is_some()).count();
    u32::try_from(2 * n).unwrap_or(u32::MAX)
}

/// `face` painted `base` with `patches` laid on: one solid per colour.
#[must_use]
pub fn paint(face: &Face, base: [u8; 3], patches: &[Patch]) -> Vec<(Solid, [u8; 3])> {
    let mut out: Vec<(Solid, [u8; 3])> = Vec::new();
    for (rect, ink) in runs(base, patches) {
        let Some(ink) = ink else { continue };
        let quad = rect_solid(&face.sub(rect));
        match out.iter_mut().find(|(_, c)| *c == ink) {
            Some((s, _)) => s.append(quad),
            None => out.push((quad, ink)),
        }
    }
    out
}

/// The face as two triangles facing its normal.
#[must_use]
pub fn rect_solid(face: &Face) -> Solid {
    let verts = vec![
        face.at(0.0, 0.0),
        face.at(1.0, 0.0),
        face.at(1.0, 1.0),
        face.at(0.0, 1.0),
    ];
    Solid {
        verts,
        faces: vec![
            Tri {
                v: [0, 1, 2],
                smooth: false,
            },
            Tri {
                v: [0, 2, 3],
                smooth: false,
            },
        ],
    }
}

/// `n` stripes across `s` (or up `t` when `up`) cycling through `colours`, each full width.
#[must_use]
pub fn stripes(colours: &[[u8; 3]], n: u8, up: bool) -> Vec<Patch> {
    let n = n.max(1);
    (0..n)
        .filter_map(|k| {
            let ink = *colours.get(usize::from(k) % colours.len().max(1))?;
            let (a, b) = (f32::from(k) / f32::from(n), f32::from(k + 1) / f32::from(n));
            let rect = if up {
                [0.0, a, 1.0, b]
            } else {
                [a, 0.0, b, 1.0]
            };
            Some(Patch::new(rect, ink))
        })
        .collect()
}

/// An `ns` by `nt` chequer of `colours`, the first colour at the corner.
#[must_use]
pub fn checks(colours: &[[u8; 3]], ns: u8, nt: u8) -> Vec<Patch> {
    let (ns, nt) = (ns.max(1), nt.max(1));
    let mut out = Vec::new();
    for i in 0..ns {
        for j in 0..nt {
            let Some(&ink) = colours.get(usize::from(i + j) % colours.len().max(1)) else {
                continue;
            };
            out.push(Patch::new(
                [
                    f32::from(i) / f32::from(ns),
                    f32::from(j) / f32::from(nt),
                    f32::from(i + 1) / f32::from(ns),
                    f32::from(j + 1) / f32::from(nt),
                ],
                ink,
            ));
        }
    }
    out
}

/// Window strips on a wall of `storeys` storeys.
///
/// In each storey a band from its sill to its head, split into `panes` windows with gaps, or one
/// strip when `panes` is 0; the wall's ends keep `margin` of its width bare.
#[must_use]
pub fn windows(ink: [u8; 3], storeys: u8, panes: u8, margin: f32) -> Vec<Patch> {
    const SILL: f32 = 0.38;
    const HEAD: f32 = 0.78;
    const GAP: f32 = 0.3;
    let mut out = Vec::new();
    let span = 1.0 - 2.0 * margin;
    for k in 0..storeys {
        let base = f32::from(k) / f32::from(storeys);
        let tall = 1.0 / f32::from(storeys);
        let (t0, t1) = (base + SILL * tall, base + HEAD * tall);
        if panes == 0 {
            out.push(Patch::new([margin, t0, 1.0 - margin, t1], ink));
            continue;
        }
        let pitch = span / f32::from(panes);
        for p in 0..panes {
            let s0 = margin + pitch * (f32::from(p) + GAP / 2.0);
            out.push(Patch::new([s0, t0, s0 + pitch * (1.0 - GAP), t1], ink));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: [u8; 3] = [200, 200, 200];
    const K: [u8; 3] = [40, 40, 60];

    #[test]
    fn a_bare_face_is_one_run() {
        assert_eq!(runs(W, &[]), vec![([0.0, 0.0, 1.0, 1.0], Some(W))]);
        assert_eq!(cost(W, &[]), 2);
    }

    #[test]
    fn a_strip_costs_three_runs_and_equal_rows_merge() {
        let strip = [Patch::new([0.0, 0.4, 1.0, 0.6], K)];
        assert_eq!(cost(W, &strip), 6, "below, strip, above");
        let two = [
            Patch::new([0.1, 0.4, 0.3, 0.6], K),
            Patch::new([0.1, 0.6, 0.3, 0.8], K),
        ];
        assert_eq!(runs(W, &two).len(), 5, "the two windows' rows merge");
    }

    #[test]
    fn paint_covers_the_face_once_and_faces_its_normal() {
        let face = Face {
            o: [0.0, 0.0, 0.0],
            u: [2.0, 0.0, 0.0],
            v: [0.0, 3.0, 0.0],
        };
        let parts = paint(&face, W, &windows(K, 2, 3, 0.1));
        let area: f32 = parts
            .iter()
            .flat_map(|(s, _)| s.faces.iter().map(|f| s.corners(*f)))
            .map(|c| {
                let n = crate::solid::facet(c);
                assert!(n[2] > 0.0, "faces +z");
                n[2] / 2.0
            })
            .sum();
        assert!((area - 6.0).abs() < 1e-4, "area {area}");
    }

    #[test]
    fn a_hole_is_left_unpainted() {
        let hole = [Patch {
            rect: [0.25, 0.25, 0.75, 0.75],
            ink: None,
        }];
        assert_eq!(cost(W, &hole), 2 * 4);
    }

    #[test]
    fn stripes_and_checks_cycle_their_colours() {
        assert_eq!(stripes(&[W, K], 4, true).len(), 4);
        assert_eq!(cost(W, &stripes(&[W, K], 4, false)), 8);
        assert_eq!(cost(W, &checks(&[W, K], 3, 3)), 18);
    }
}
