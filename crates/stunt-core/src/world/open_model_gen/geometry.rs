//! Shared geometry for the open-model generators: polygon triangulation, typed beams and
//! slabs, and distance along a polyline.
//!
//! Everything here is in the generators' unit-box coordinates, `y` up, and keeps the palette
//! shading of [`quad`].

#![expect(
    clippy::indexing_slicing,
    reason = "a vector's x, y and z indexed by an axis in 0..3"
)]

use super::{OpenModelMesh, Paint, area_squared, quad, tri};

/// Corners closer than this are the same corner.
const SAME: f32 = 1e-6;

/// A turn smaller than this is straight.
const STRAIGHT: f32 = 1e-9;

fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

/// Twice the signed area of the triangle `a b c`, positive when counter-clockwise.
fn turn(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    let [ab_x, ab_z] = sub(a, b);
    let [bc_x, bc_z] = sub(b, c);
    ab_x * bc_z - ab_z * bc_x
}

/// The simple planar `outline` as triangles, each counter-clockwise, or `None` when it cannot be
/// triangulated.
///
/// Coincident neighbours and a repeated last corner are removed; the outline is then wound
/// counter-clockwise. An incomplete triangulation returns `None` rather than a partial fan.
#[must_use]
pub(super) fn triangles(outline: &[[f32; 2]]) -> Option<Vec<[[f32; 2]; 3]>> {
    ear_clip(counter_clockwise(&dedup(outline.to_vec())))
}

/// The horizontal axis a [`sloped_slab`]'s span runs along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SlopeAxis {
    /// The span runs along `x`; `across` is `z`.
    X,
}

/// Append a rectangular slab from `span[0]` to `span[1]` along `x`, its top `tops[0]` to
/// `tops[1]` high there, `thickness` deep, and `across` wide on `z`.
///
/// The span, its tops and `across` are put in ascending order, so the outward winding survives
/// either reading. `thickness` is positive and measured down from the top.
pub(super) fn sloped_slab(
    mesh: &mut OpenModelMesh,
    axis: SlopeAxis,
    span: [f32; 2],
    across: [f32; 2],
    tops: [f32; 2],
    thickness: f32,
    paint: Paint,
) {
    let (span, tops) = if span[0] <= span[1] {
        (span, tops)
    } else {
        ([span[1], span[0]], [tops[1], tops[0]])
    };
    let SlopeAxis::X = axis;
    let across = [across[0].min(across[1]), across[0].max(across[1])];
    let at = |i: bool, j: bool, k: bool| {
        let span_at = if i { span[1] } else { span[0] };
        let top = if i { tops[1] } else { tops[0] };
        let across_at = if k { across[1] } else { across[0] };
        let y = if j { top } else { top - thickness };
        [span_at, y, across_at]
    };
    hexahedron(mesh, at, paint);
}

/// Append the closed hexahedron whose corner `corner(x_high, y_high, z_high)` sits where a
/// cuboid's would, its faces wound outward as [`cuboid`]'s even when `corner` mirrors the cuboid.
pub(in crate::world) fn hexahedron(
    mesh: &mut OpenModelMesh,
    corner: impl Fn(bool, bool, bool) -> [f32; 3],
    paint: Paint,
) {
    let p = |x: u8, y: u8, z: u8| corner(x == 1, y == 1, z == 1);
    let faces = [
        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
        [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
        [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
        [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
        [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
    ];
    // A corner map that mirrors the cuboid turns every face inward, so wind them back.
    let mirrored = faces.iter().map(|&f| quad_volume(f)).sum::<f32>() < 0.0;
    for [a, b, c, d] in faces {
        let corners = if mirrored { [a, d, c, b] } else { [a, b, c, d] };
        quad(mesh, corners, paint);
    }
}

/// Six times the signed volume between the origin and the quad `a b c d`, positive when it winds
/// counter-clockwise seen from the far side.
fn quad_volume([a, b, c, d]: [[f32; 3]; 4]) -> f32 {
    let triple = |[ax, ay, az]: [f32; 3], [bx, by, bz]: [f32; 3], [cx, cy, cz]: [f32; 3]| {
        ax * (by * cz - bz * cy) + ay * (bz * cx - bx * cz) + az * (bx * cy - by * cx)
    };
    triple(a, b, c) + triple(a, c, d)
}

/// Appends `a`-`b`-`c` on `paint` when it has area.
fn face(mesh: &mut OpenModelMesh, a: [f32; 3], b: [f32; 3], c: [f32; 3], paint: Paint) {
    if area_squared([a, b, c]) > 0.0 {
        tri(mesh, a, b, c, paint);
    }
}

/// Appends a closed `sides`-sided frustum about `(x, z)` from radius `r0` at `low` to `r1` (zero
/// for a cone) at `high`, its first corner at angle `phase`.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "`sides` is small, far from usize overflow"
)]
pub(super) fn frustum(
    mesh: &mut OpenModelMesh,
    (x, z): (f32, f32),
    (r0, r1): (f32, f32),
    (low, high): (f32, f32),
    sides: usize,
    phase: f32,
    paint: Paint,
) {
    #[expect(clippy::cast_precision_loss, reason = "sides is small")]
    let ring = |segment: usize, radius: f32, y: f32| -> [f32; 3] {
        let angle = phase + core::f32::consts::TAU * segment as f32 / sides as f32;
        let (sin, cos) = angle.sin_cos();
        [x + radius * cos, y, z + radius * sin]
    };
    for segment in 0..sides {
        let next = (segment + 1) % sides;
        let (b0, b1) = (ring(segment, r0, low), ring(next, r0, low));
        let (t0, t1) = (ring(segment, r1, high), ring(next, r1, high));
        face(mesh, b0, t0, t1, paint);
        face(mesh, b0, t1, b1, paint);
        face(mesh, [x, low, z], b0, b1, paint);
        face(mesh, [x, high, z], t1, t0, paint);
    }
}

/// Appends a closed square frustum on `min.y..max.y`, its base `min..max` in plan and its top
/// inset by `inset` of the base on each side (0.5 for a pyramid).
pub(super) fn pyramid_frustum(
    mesh: &mut OpenModelMesh,
    min: [f32; 3],
    max: [f32; 3],
    inset: f32,
    paint: Paint,
) {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    let (dx, dz) = ((x1 - x0) * inset, (z1 - z0) * inset);
    hexahedron(
        mesh,
        |i, j, k| {
            let (grow_x, grow_z) = if j { (dx, dz) } else { (0.0, 0.0) };
            [
                if i { x1 - grow_x } else { x0 + grow_x },
                if j { y1 } else { y0 },
                if k { z1 - grow_z } else { z0 + grow_z },
            ]
        },
        paint,
    );
}

/// Append a square beam of half-width `half` from `a` to `b`, its sides square to `across`.
pub(super) fn beam(
    mesh: &mut OpenModelMesh,
    a: [f32; 3],
    b: [f32; 3],
    across: [f32; 3],
    half: f32,
    paint: Paint,
) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let side = [
        d[1] * across[2] - d[2] * across[1],
        d[2] * across[0] - d[0] * across[2],
        d[0] * across[1] - d[1] * across[0],
    ];
    let length = side
        .iter()
        .map(|v| v * v)
        .sum::<f32>()
        .sqrt()
        .max(f32::EPSILON);
    let side = side.map(|v| v / length * half);
    let across = across.map(|v| v * half);
    hexahedron(
        mesh,
        |i, j, k| {
            let end = if i { b } else { a };
            let s = if j { 1.0 } else { -1.0 };
            let t = if k { 1.0 } else { -1.0 };
            let ([e0, e1, e2], [s0, s1, s2], [a0, a1, a2]) = (end, side, across);
            [
                e0 + s * s0 + t * a0,
                e1 + s * s1 + t * a1,
                e2 + s * s2 + t * a2,
            ]
        },
        paint,
    );
}

/// A polyline read by distance, ignoring zero-length segments.
#[derive(Clone, Copy, Debug)]
pub(super) struct Path<'a, const N: usize> {
    points: &'a [[f32; N]],
}

/// The distance between two corners of a polyline in `N` dimensions.
fn segment_length<const N: usize>(a: [f32; N], b: [f32; N]) -> f32 {
    // `hypot` keeps the two-dimensional flat-plan lengths bit-identical.
    if N == 2 {
        return (b[0] - a[0]).hypot(b[1] - a[1]);
    }
    let mut sum = 0.0f32;
    for k in 0..N {
        let d = b[k] - a[k];
        sum += d * d;
    }
    sum.sqrt()
}

/// Linearly interpolate `a` to `b` at `t`.
fn lerp<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    let mut out = [0.0f32; N];
    for k in 0..N {
        out[k] = a[k] + (b[k] - a[k]) * t;
    }
    out
}

impl<'a, const N: usize> Path<'a, N> {
    /// The distance reader over `points`.
    #[must_use]
    pub(super) const fn new(points: &'a [[f32; N]]) -> Self {
        Self { points }
    }

    /// The polyline's length, without its zero-length segments.
    #[must_use]
    pub(super) fn length(&self) -> f32 {
        self.points
            .windows(2)
            .map(|pair| {
                let [a, b] = pair else { return 0.0 };
                segment_length(*a, *b)
            })
            .sum()
    }

    /// Each nonzero segment as its start corner, the distance at that corner, and its length.
    pub(super) fn segments(&self) -> impl Iterator<Item = (usize, f32, f32)> + '_ {
        self.points
            .windows(2)
            .enumerate()
            .scan(0.0f32, |start, (i, pair)| {
                let [a, b] = pair else { return None };
                let length = segment_length(*a, *b);
                let segment = (i, *start, length);
                *start += length;
                Some(segment)
            })
            .filter(|&(_, _, length)| length > 0.0)
    }

    /// Visit each nonzero segment clipped to `range` as its four corners on the parallel
    /// vertex lines `first` and `second`, in order `[first from, first to, second to,
    /// second from]`.
    ///
    /// The segment lookup, corner splitting and interpolation keep the flat-plan strips'
    /// exact corner joins and dash pitch.
    pub(super) fn visit_strip<const M: usize>(
        &self,
        (s0, s1): (f32, f32),
        first: &[[f32; M]],
        second: &[[f32; M]],
        mut visit: impl FnMut([[f32; M]; 4]),
    ) {
        for (index, start, length) in self.segments() {
            let end = start + length;
            let (from, to) = (s0.max(start), s1.min(end));
            if to > from && length > 0.0 {
                let (t0, t1) = ((from - start) / length, (to - start) / length);
                let at = |line: &[[f32; M]], t: f32| {
                    let p = line.get(index).copied().unwrap_or([0.0; M]);
                    let q = line.get(index.wrapping_add(1)).copied().unwrap_or([0.0; M]);
                    lerp(p, q, t)
                };
                visit([at(first, t0), at(first, t1), at(second, t1), at(second, t0)]);
            }
        }
    }
}

/// The polyline `line` with repeated neighbours and a repeated last corner removed.
pub(super) fn dedup(line: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(line.len());
    for p in line {
        if out
            .last()
            .is_none_or(|q| (q[0] - p[0]).abs() > SAME || (q[1] - p[1]).abs() > SAME)
        {
            out.push(p);
        }
    }
    if out.len() > 1
        && out
            .first()
            .zip(out.last())
            .is_some_and(|(a, b)| (a[0] - b[0]).abs() <= SAME && (a[1] - b[1]).abs() <= SAME)
    {
        out.pop();
    }
    out
}

/// Twice the signed area of `polygon`, positive when it runs counter-clockwise.
pub(super) fn signed_area2(polygon: &[[f32; 2]]) -> f32 {
    polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum()
}

/// The area of `polygon`.
pub(super) fn area(polygon: &[[f32; 2]]) -> f32 {
    if polygon.len() < 3 {
        return 0.0;
    }
    signed_area2(polygon).abs() * 0.5
}

/// `polygon` running counter-clockwise.
pub(super) fn counter_clockwise(polygon: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = polygon.to_vec();
    if signed_area2(polygon) < 0.0 {
        out.reverse();
    }
    out
}

/// Whether `p` lies in the counter-clockwise triangle `t` or on its edges.
fn within_triangle(p: [f32; 2], t: [[f32; 2]; 3]) -> bool {
    let [a, b, c] = t;
    let side =
        |u: [f32; 2], v: [f32; 2]| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
    side(a, b) >= -STRAIGHT && side(b, c) >= -STRAIGHT && side(c, a) >= -STRAIGHT
}

/// The counter-clockwise simple polygon `rest` as triangles by clipping ears, or `None` when the
/// clipping does not finish with every corner used once.
fn ear_clip(mut rest: Vec<[f32; 2]>) -> Option<Vec<[[f32; 2]; 3]>> {
    let count = rest.len();
    if count < 3 || signed_area2(&rest).abs() <= STRAIGHT {
        return None;
    }
    let mut out = Vec::with_capacity(count.saturating_sub(2));
    let mut misses = 0usize;
    while rest.len() > 3 && misses < rest.len() {
        let a = rest[0];
        let b = rest[1];
        let c = rest[2];
        let ear = turn(a, b, c) > STRAIGHT
            && !rest.iter().skip(3).any(|&p| within_triangle(p, [a, b, c]));
        if ear {
            out.push([a, b, c]);
            rest.remove(1);
            misses = 0;
        } else {
            rest.rotate_left(1);
            misses = misses.saturating_add(1);
        }
    }
    if rest.len() == 3 && turn(rest[0], rest[1], rest[2]).abs() > STRAIGHT {
        out.push([rest[0], rest[1], rest[2]]);
    }
    (out.len() == count.saturating_sub(2)).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAINT: Paint = Paint {
        base: 32,
        dim: 0,
        bright: 31,
    };

    /// A "U": the 3 by 3 square less a 1 by 2 notch from the top.
    const U: [[f32; 2]; 8] = [
        [0.0, 0.0],
        [3.0, 0.0],
        [3.0, 3.0],
        [2.0, 3.0],
        [2.0, 1.0],
        [1.0, 1.0],
        [1.0, 3.0],
        [0.0, 3.0],
    ];

    /// An arch: the 3 by 3 square less a semicircular opening from the bottom.
    const ARCH: [[f32; 2]; 8] = [
        [0.0, 0.0],
        [0.0, 3.0],
        [3.0, 3.0],
        [3.0, 0.0],
        [2.7, 0.4],
        [2.0, 0.8],
        [1.0, 0.8],
        [0.3, 0.4],
    ];

    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn triangle_normal([a, b, c]: [[f32; 3]; 3]) -> [f32; 3] {
        cross(
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
        )
    }

    fn area2([a, b, c]: [[f32; 2]; 3]) -> f32 {
        turn(a, b, c).abs() * 0.5
    }

    /// The mesh's signed volume, positive when its faces wind outward.
    fn volume(mesh: &OpenModelMesh) -> f32 {
        mesh.triangles
            .iter()
            .map(|([a, b, c], _)| dot3(*a, cross(*b, *c)) / 6.0)
            .sum()
    }

    /// Whether every directed edge has its opposite, so the mesh is closed.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "test coordinates are small and rounded to a micrometre"
    )]
    fn closed(mesh: &OpenModelMesh) -> bool {
        let key = |p: [f32; 3]| p.map(|v| (v * 1_000_000.0).round() as i64);
        let mut edges: Vec<([i64; 3], [i64; 3])> = Vec::new();
        for (corners, _) in &mesh.triangles {
            let k = corners.map(key);
            edges.extend([(k[0], k[1]), (k[1], k[2]), (k[2], k[0])]);
        }
        edges.sort_unstable();
        edges.windows(2).all(|w| w.first() != w.get(1))
            && edges
                .iter()
                .all(|&(a, b)| edges.binary_search(&(b, a)).is_ok())
    }

    #[test]
    fn a_hexahedron_and_a_beam_face_outward_even_when_mirrored() {
        let volume = |mesh: &OpenModelMesh| {
            let ones = mesh.triangles.iter();
            ones.map(|&([a, b, c], _)| quad_volume([a, b, c, a]))
                .sum::<f32>()
                / 6.0
        };
        let at = |high: bool| if high { 3.0 } else { 2.0 };
        for flip in [false, true] {
            let mut mesh = OpenModelMesh::default();
            hexahedron(&mut mesh, |x, y, z| [at(x != flip), at(y), at(z)], PAINT);
            assert!((volume(&mesh) - 1.0).abs() < 1e-4, "mirrored {flip}");
        }
        for (a, b) in [([0.0; 3], [2.0, 0.0, 0.0]), ([2.0, 0.0, 0.0], [0.0; 3])] {
            let mut mesh = OpenModelMesh::default();
            beam(&mut mesh, a, b, [0.0, 0.0, 1.0], 0.5, PAINT);
            assert!((volume(&mesh) - 2.0).abs() < 1e-4, "{a:?} to {b:?}");
        }
    }

    #[test]
    fn a_u_profile_triangulates_without_filling_its_notch() {
        let tris = triangles(&U).expect("a simple polygon");
        assert_eq!(tris.len(), U.len() - 2, "one triangle per clipped ear");
        let covered: f32 = tris.iter().map(|&[a, b, c]| area2([a, b, c])).sum();
        assert!((covered - 7.0).abs() < 1e-4, "the U's area is 7: {covered}");
        for [a, b, c] in tris {
            assert!(
                !within_triangle([1.5, 2.0], [a, b, c]),
                "the notch stays clear: {a:?} {b:?} {c:?}"
            );
        }
    }

    #[test]
    fn a_clockwise_outline_is_wound_before_it_is_triangulated() {
        let mut clockwise = U.to_vec();
        clockwise.reverse();
        let tris = triangles(&clockwise).expect("a simple polygon, read backwards");
        for [a, b, c] in &tris {
            assert!(
                turn(*a, *b, *c) > 0.0,
                "every triangle runs counter-clockwise"
            );
        }
    }

    #[test]
    fn an_arched_profile_triangulates() {
        let tris = triangles(&ARCH).expect("a simple arch");
        assert_eq!(tris.len(), ARCH.len() - 2, "every corner is used once");
        let region = area(&ARCH);
        let covered: f32 = tris.iter().map(|&[a, b, c]| area2([a, b, c])).sum();
        assert!((covered - region).abs() < 1e-4, "{covered} is {region}");
        for [a, b, c] in tris {
            assert!(
                !within_triangle([1.5, 0.2], [a, b, c]),
                "the opening stays clear: {a:?} {b:?} {c:?}"
            );
        }
    }

    #[test]
    fn a_sloped_slab_tops_up_and_slopes_along_x() {
        let axis = SlopeAxis::X;
        let span_axis = 0usize;
        let mut mesh = OpenModelMesh::default();
        sloped_slab(
            &mut mesh,
            axis,
            [1.0, 5.0],
            [2.0, 4.0],
            [1.0, 3.0],
            0.5,
            PAINT,
        );
        assert!(closed(&mesh), "{axis:?} is closed");
        assert!(volume(&mesh) > 0.0, "{axis:?} winds outward");
        let tops = [1.0, 3.0];
        let top_at = |p: [f32; 3]| {
            let along = p[span_axis];
            tops[0] + (tops[1] - tops[0]) * ((along - 1.0) / 4.0)
        };
        let top_normals: Vec<f32> = mesh
            .triangles
            .iter()
            .filter(|([a, b, c], _)| [a, b, c].iter().all(|p| (p[1] - top_at(**p)).abs() < 1e-5))
            .map(|([a, b, c], _)| triangle_normal([*a, *b, *c])[1])
            .collect();
        assert!(!top_normals.is_empty(), "{axis:?} has a top face");
        assert!(
            top_normals.iter().all(|n| *n > 0.0),
            "{axis:?} top faces up: {top_normals:?}"
        );
        let high = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .map(|p| p[span_axis])
            .fold(f32::NEG_INFINITY, f32::max);
        let low = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter())
            .map(|p| p[span_axis])
            .fold(f32::INFINITY, f32::min);
        assert!(
            (low - 1.0).abs() < 1e-5 && (high - 5.0).abs() < 1e-5,
            "{axis:?} spans"
        );
    }

    #[test]
    fn a_path_length_skips_repeated_points_and_is_zero_without_a_segment() {
        let line = [[0.0, 0.0], [0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [1.0, 2.0]];
        assert!((Path::new(&line).length() - 3.0).abs() < 1e-6);
        let slanted = [[0.0, 0.0], [3.0, 4.0]];
        assert!((Path::new(&slanted).length() - 5.0).abs() < 1e-6);
        for line in [vec![[1.0, 1.0], [1.0, 1.0]], Vec::new(), vec![[1.0, 2.0]]] {
            assert_eq!(Path::new(&line).length(), 0.0, "{line:?}");
        }
    }

    #[test]
    fn a_three_dimensional_path_visits_strips_over_its_nonzero_segments() {
        let line = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [3.0, 4.0, 0.0],
            [3.0, 4.0, 12.0],
        ];
        let path = Path::new(&line);
        assert!((path.length() - 17.0).abs() < 1e-6);
        let sides = [[0.0, 1.0], [0.0, 1.0], [3.0, 5.0], [3.0, 17.0]];
        let mut quads = Vec::new();
        path.visit_strip((0.0, 17.0), &sides, &sides, |quad| quads.push(quad));
        assert_eq!(quads.len(), 2, "the two nonzero segments");
        assert_eq!(quads[0], [[0.0, 1.0], [3.0, 5.0], [3.0, 5.0], [0.0, 1.0]]);
        assert_eq!(quads[1], [[3.0, 5.0], [3.0, 17.0], [3.0, 17.0], [3.0, 5.0]]);
    }
}
