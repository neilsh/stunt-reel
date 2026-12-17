//! Trusses: flat panels of square members between two chords, and lattice towers of four.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::parts::post::lerp;
use crate::solid::{Solid, cross, dot, unit};
use crate::space::{Axis, Box3};

/// How the web between the chords is braced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// Diagonals zigzag between the chords, with no inner verticals.
    Warren,
    /// Verticals, and diagonals falling from the outer top towards the middle; the middle bay
    /// of an odd count is crossed.
    Pratt,
    /// Verticals, and both diagonals in every bay.
    Cross,
}

/// A flat truss from chord `lower[0]..lower[1]` to chord `upper[0]..upper[1]`, cut into `bays`
/// bays, of square members `2 * half` thick squared to the panel, as one solid.
///
/// The chords and the two end members (`lower[0]..upper[0]`, `lower[1]..upper[1]`) are always
/// drawn; `bays == 0` draws only those four. Members of zero length are skipped. Corners and
/// chords that do not span a plane, or a non-positive or non-finite `half`, give an empty
/// model. Each member reaches `half` either side of its segment, in the panel and across it,
/// and no further than the segment's ends.
#[must_use]
pub fn truss(
    lower: [[f32; 3]; 2],
    upper: [[f32; 3]; 2],
    bays: usize,
    pattern: Pattern,
    half: f32,
    colour: Colour,
) -> Model {
    let mut model = Model::new();
    let Some(normal) = panel_normal(lower, upper) else {
        return model;
    };
    if !half.is_finite() || half <= 0.0 {
        return model;
    }
    let mut members = chords(lower, upper);
    members.extend(web(lower, upper, bays, pattern));
    add_members(&mut model, &members, normal, half, colour);
    model
}

/// A flat truss in the middle plane of `bounds`, its chords running along `along`, fitted
/// inside `bounds`.
///
/// [`Axis::X`] and [`Axis::Z`] draw a horizontal span (chords top and bottom, the panel facing
/// the other horizontal axis); [`Axis::Y`] draws an upright one, its chords on the two sides of
/// the box's longer horizontal extent (`x` on a tie). `half` is clamped to half the box's
/// smallest side.
#[must_use]
pub fn truss_in(
    bounds: Box3,
    along: Axis,
    bays: usize,
    pattern: Pattern,
    half: f32,
    colour: Colour,
) -> Model {
    let half = clamp_half(bounds, half);
    let [x0, y0, z0] = bounds.min().map(|v| v + half);
    let [x1, y1, z1] = bounds.max().map(|v| v - half);
    let [xc, _, zc] = bounds.center();
    let (lower, upper) = match along {
        Axis::X => ([[x0, y0, zc], [x1, y0, zc]], [[x0, y1, zc], [x1, y1, zc]]),
        Axis::Z => ([[xc, y0, z0], [xc, y0, z1]], [[xc, y1, z0], [xc, y1, z1]]),
        Axis::Y if bounds.width() >= bounds.length() => {
            ([[x0, y0, zc], [x0, y1, zc]], [[x1, y0, zc], [x1, y1, zc]])
        }
        Axis::Y => ([[xc, y0, z0], [xc, y1, z0]], [[xc, y0, z1], [xc, y1, z1]]),
    };
    truss(lower, upper, bays, pattern, half, colour)
}

/// A four-sided lattice tower filling `bounds`: four corner legs, a ring of struts at the foot
/// and the top, and each face braced in `bays` bays as `pattern` says, as one solid.
///
/// `top` is the top's width and length as a share of the foot's (clamped to `0.05..=1`), so a
/// pylon tapers and a mast does not. `half` is clamped to a quarter of the box's smallest side,
/// and every member keeps inside `bounds`.
#[must_use]
pub fn lattice_tower(
    bounds: Box3,
    top: f32,
    bays: usize,
    pattern: Pattern,
    half: f32,
    colour: Colour,
) -> Model {
    let mut model = Model::new();
    let half = clamp_half(bounds, half).min(smallest_side(bounds) / 4.0);
    if !half.is_finite() || half <= 0.0 {
        return model;
    }
    let top = if top.is_finite() {
        top.clamp(0.05, 1.0)
    } else {
        1.0
    };
    // A member's corners sit at most `half * sqrt(2)` from its axis along any one world axis.
    let inset = half * core::f32::consts::SQRT_2;
    let [xc, _, zc] = bounds.center();
    let (y0, y1) = (bounds.min()[1] + inset, bounds.max()[1] - inset);
    let (hx, hz) = (bounds.width() / 2.0 - inset, bounds.length() / 2.0 - inset);
    if hx <= 0.0 || hz <= 0.0 || y1 <= y0 {
        return model;
    }
    let corner =
        |sx: f32, sz: f32, y: f32, share: f32| [xc + sx * hx * share, y, zc + sz * hz * share];
    let signs = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let legs: Vec<[[f32; 3]; 2]> = signs
        .iter()
        .map(|&(sx, sz)| [corner(sx, sz, y0, 1.0), corner(sx, sz, y1, top)])
        .collect();
    let mut solid = Solid::default();
    for (i, leg) in legs.iter().enumerate() {
        let next = legs.get((i + 1) % legs.len()).copied().unwrap_or(*leg);
        let Some(normal) = panel_normal(*leg, next) else {
            continue;
        };
        // Each face draws its starting leg, so every leg is drawn once.
        let mut members = vec![(leg[0], leg[1]), (leg[0], next[0]), (leg[1], next[1])];
        members.extend(web(*leg, next, bays, pattern));
        append_members(&mut solid, &members, normal, half);
    }
    if solid.tris() > 0 {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// The two chords and the two end members.
fn chords(lower: [[f32; 3]; 2], upper: [[f32; 3]; 2]) -> Vec<([f32; 3], [f32; 3])> {
    vec![
        (lower[0], lower[1]),
        (upper[0], upper[1]),
        (lower[0], upper[0]),
        (lower[1], upper[1]),
    ]
}

/// The inner verticals and diagonals of `bays` bays.
fn web(
    lower: [[f32; 3]; 2],
    upper: [[f32; 3]; 2],
    bays: usize,
    pattern: Pattern,
) -> Vec<([f32; 3], [f32; 3])> {
    let mut members = Vec::new();
    if bays == 0 {
        return members;
    }
    let n = bays as f32;
    let l = |k: usize| lerp(lower[0], lower[1], k as f32 / n);
    let u = |k: usize| lerp(upper[0], upper[1], k as f32 / n);
    if pattern != Pattern::Warren {
        members.extend((1..bays).map(|k| (l(k), u(k))));
    }
    for k in 0..bays {
        match pattern {
            Pattern::Warren if k % 2 == 0 => members.push((l(k), u(k + 1))),
            Pattern::Warren => members.push((u(k), l(k + 1))),
            Pattern::Pratt => {
                let twice = 2 * k + 1;
                if twice <= bays {
                    members.push((u(k), l(k + 1)));
                }
                if twice >= bays {
                    members.push((l(k), u(k + 1)));
                }
            }
            Pattern::Cross => {
                members.push((l(k), u(k + 1)));
                members.push((u(k), l(k + 1)));
            }
        }
    }
    members
}

/// The unit normal of the panel spanned by the two chords, or `None` when they span no plane.
fn panel_normal(lower: [[f32; 3]; 2], upper: [[f32; 3]; 2]) -> Option<[f32; 3]> {
    let points = [lower[0], lower[1], upper[1], upper[0]];
    if points.iter().flatten().any(|v| !v.is_finite()) {
        return None;
    }
    // Newell's normal of the quad, robust to either diagonal being degenerate.
    let mut n = [0.0f32; 3];
    for (i, p) in points.iter().enumerate() {
        let q = points.get((i + 1) % 4).copied().unwrap_or(*p);
        n[0] += (p[1] - q[1]) * (p[2] + q[2]);
        n[1] += (p[2] - q[2]) * (p[0] + q[0]);
        n[2] += (p[0] - q[0]) * (p[1] + q[1]);
    }
    (dot(n, n) > f32::EPSILON).then(|| unit(n))
}

/// Adds `members` to `model` as one solid.
fn add_members(
    model: &mut Model,
    members: &[([f32; 3], [f32; 3])],
    normal: [f32; 3],
    half: f32,
    colour: Colour,
) {
    let mut solid = Solid::default();
    append_members(&mut solid, members, normal, half);
    if solid.tris() > 0 {
        model.add(solid, colour, Look::Flat);
    }
}

/// Appends each member of nonzero length that is not along `normal` as a square beam.
fn append_members(
    solid: &mut Solid,
    members: &[([f32; 3], [f32; 3])],
    normal: [f32; 3],
    half: f32,
) {
    for &(a, b) in members {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let side = cross(d, normal);
        if dot(side, side) <= f32::EPSILON * f32::EPSILON {
            continue;
        }
        solid.append(Solid::beam(a, b, normal, half));
    }
}

/// `half` made finite, non-negative and no more than half the box's smallest side.
fn clamp_half(bounds: Box3, half: f32) -> f32 {
    if half.is_finite() {
        half.clamp(0.0, smallest_side(bounds) / 2.0)
    } else {
        0.0
    }
}

/// The box's smallest side.
fn smallest_side(bounds: Box3) -> f32 {
    bounds.size().into_iter().fold(f32::MAX, f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::assert_closed;

    const GREY: Colour = Colour([150, 150, 150]);
    const PATTERNS: [Pattern; 3] = [Pattern::Warren, Pattern::Pratt, Pattern::Cross];

    fn span() -> Box3 {
        Box3::from_min_max([0.0, 0.0, 0.0], [12.0, 2.0, 0.2]).expect("a valid box")
    }

    fn inside(got: Box3, bounds: Box3) {
        for axis in 0..3 {
            assert!(
                got.min()[axis] >= bounds.min()[axis] - 1e-4,
                "{got:?} in {bounds:?}"
            );
            assert!(
                got.max()[axis] <= bounds.max()[axis] + 1e-4,
                "{got:?} in {bounds:?}"
            );
        }
    }

    #[test]
    fn member_counts_follow_the_pattern() {
        // Four chords and end members, then the web of six bays.
        let count = |pattern| truss_in(span(), Axis::X, 6, pattern, 0.05, GREY).tris() / 12;
        assert_eq!(count(Pattern::Warren), 4 + 6);
        assert_eq!(count(Pattern::Pratt), 4 + 5 + 6);
        assert_eq!(count(Pattern::Cross), 4 + 5 + 12);
        // An odd count crosses the middle bay.
        assert_eq!(
            truss_in(span(), Axis::X, 5, Pattern::Pratt, 0.05, GREY).tris() / 12,
            4 + 4 + 6
        );
    }

    #[test]
    fn a_span_truss_fills_its_box_length_and_height() {
        for pattern in PATTERNS {
            for along in [Axis::X, Axis::Z, Axis::Y] {
                let bounds = match along {
                    Axis::Z => Box3::from_min_max([0.0; 3], [0.2, 2.0, 12.0]),
                    _ => Ok(span()),
                }
                .expect("a valid box");
                let model = truss_in(bounds, along, 6, pattern, 0.05, GREY);
                let got = model.bounds().expect("a truss");
                inside(got, bounds);
                let long = if along == Axis::Z { 2 } else { 0 };
                assert!((got.max()[long] - got.min()[long] - 12.0).abs() < 1e-4);
                assert!((got.max()[1] - got.min()[1] - 2.0).abs() < 1e-4);
                assert_closed(&model);
            }
        }
    }

    #[test]
    fn an_upright_truss_climbs_its_box() {
        let bounds = Box3::from_min_max([0.0; 3], [1.0, 10.0, 0.5]).expect("a valid box");
        let model = truss_in(bounds, Axis::Y, 8, Pattern::Cross, 0.03, GREY);
        let got = model.bounds().expect("a truss");
        inside(got, bounds);
        assert!((got.size()[0] - 1.0).abs() < 1e-4 && (got.size()[1] - 10.0).abs() < 1e-4);
    }

    #[test]
    fn a_tapered_tower_keeps_inside_its_box() {
        let bounds = Box3::from_min_max([-2.0, 0.0, -1.5], [2.0, 20.0, 1.5]).expect("a valid box");
        for pattern in PATTERNS {
            for top in [1.0, 0.3] {
                let model = lattice_tower(bounds, top, 6, pattern, 0.08, GREY);
                inside(model.bounds().expect("a tower"), bounds);
                assert_closed(&model);
            }
        }
        let mast = lattice_tower(bounds, 1.0, 6, Pattern::Warren, 0.08, GREY);
        // Four legs, eight foot and top struts, four faces of six diagonals.
        assert_eq!(mast.tris() / 12, 4 + 8 + 4 * 6);
    }

    #[test]
    fn degenerate_trusses_are_empty_or_chords_only() {
        assert_eq!(
            truss_in(span(), Axis::X, 0, Pattern::Cross, 0.05, GREY).tris(),
            4 * 12
        );
        assert_eq!(
            truss_in(span(), Axis::X, 4, Pattern::Cross, 0.0, GREY).tris(),
            0
        );
        assert_eq!(
            truss_in(span(), Axis::X, 4, Pattern::Cross, f32::NAN, GREY).tris(),
            0
        );
        let p = [1.0, 2.0, 3.0];
        assert_eq!(
            truss([p, p], [p, p], 4, Pattern::Pratt, 0.05, GREY).tris(),
            0
        );
        let line = [[0.0; 3], [4.0, 0.0, 0.0]];
        assert_eq!(truss(line, line, 4, Pattern::Pratt, 0.05, GREY).tris(), 0);
        let flat = Box3::from_min_max([0.0; 3], [4.0, 0.0, 4.0]).expect("a flat box");
        assert_eq!(
            lattice_tower(flat, 0.5, 4, Pattern::Cross, 0.1, GREY).tris(),
            0
        );
        let tower = Box3::from_min_max([0.0; 3], [1.0, 5.0, 1.0]).expect("a valid box");
        assert!(lattice_tower(tower, f32::NAN, 0, Pattern::Cross, 0.05, GREY).tris() > 0);
    }
}
