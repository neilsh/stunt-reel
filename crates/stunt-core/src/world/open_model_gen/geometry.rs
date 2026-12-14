//! Shared geometry for the open-model generators: polygon triangulation and closed profile
//! extrusion, typed beams and slabs, and distance along a polyline.
//!
//! Everything here is in the generators' unit-box coordinates, `y` up, and keeps the palette
//! shading of [`tri`] and [`quad`].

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

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the collinear cleanup serves the extrusion, whose #2619 callers are not landed"
    )
)]
fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// Twice the signed area of the triangle `a b c`, positive when counter-clockwise.
fn turn(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    let [ab_x, ab_z] = sub(a, b);
    let [bc_x, bc_z] = sub(b, c);
    ab_x * bc_z - ab_z * bc_x
}

/// An axis a profile is extruded along.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the concave channel and arch profiles that extrude land with #2619"
    )
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    /// Along `+x`; the outline reads `[y, z]`.
    X,
    /// Along `+y`, up; the outline reads `[x, z]`. That pair is left-handed about `+y`, so the
    /// operation reverses the side walls to keep the solid wound outward.
    Y,
    /// Along `+z`; the outline reads `[x, y]`.
    Z,
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the concave channel and arch profiles that extrude land with #2619"
    )
)]
impl Axis {
    /// The outline's two coordinates in a point.
    const fn outline(self) -> (usize, usize) {
        match self {
            Self::X => (1, 2),
            Self::Y => (0, 2),
            Self::Z => (0, 1),
        }
    }

    /// The axis's coordinate in a point.
    const fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }

    /// Whether the outline's `u x v` normal points along the extrusion axis.
    const fn right_handed(self) -> bool {
        !matches!(self, Self::Y)
    }
}

/// Why an extrusion wrote nothing.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the concave channel and arch profiles that extrude land with #2619"
    )
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExtrudeError {
    /// The span was not finite and ordered `start < end`, or too short in `f32` for its side
    /// walls to keep a nonzero area.
    BadSpan,
    /// The outline had fewer than three distinct, non-collinear corners.
    DegenerateOutline,
    /// The outline could not be triangulated: it is self-intersecting, or an ear was missed.
    Untriangulable,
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

/// Append the closed prism of the planar `outline` along `axis` from `start` to `end` on
/// `paint`, or write nothing and return why.
///
/// The caps and side walls are triangulated from the same normalized outline, so the result is
/// closed and wound outward. A failed or incomplete triangulation is rejected before the mesh is
/// touched, as is a span too short to keep the side walls nondegenerate in `f32`.
///
/// The outline reads the two coordinates of `axis`: `[y, z]` for an `x` extrusion, `[x, z]` for
/// a `y` one, and `[x, y]` for a `z` one.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the concave channel and arch profiles that extrude land with #2619; the tests \
                  exercise the operation now"
    )
)]
pub(super) fn extrude(
    mesh: &mut OpenModelMesh,
    outline: &[[f32; 2]],
    axis: Axis,
    start: f32,
    end: f32,
    paint: Paint,
) -> Result<(), ExtrudeError> {
    if !start.is_finite() || !end.is_finite() || end <= start {
        return Err(ExtrudeError::BadSpan);
    }
    let points = cleaned(outline);
    if points.len() < 3 {
        return Err(ExtrudeError::DegenerateOutline);
    }
    let caps = ear_clip(points.clone()).ok_or(ExtrudeError::Untriangulable)?;
    let (u, v) = axis.outline();
    let w = axis.index();
    let at = |[a, b]: [f32; 2], along: f32| {
        let mut p = [0.0; 3];
        p[u] = a;
        p[v] = b;
        p[w] = along;
        p
    };
    let mut part = OpenModelMesh::default();
    for &[a, b, c] in &caps {
        let (a0, b0, c0) = (at(a, start), at(b, start), at(c, start));
        let (a1, b1, c1) = (at(a, end), at(b, end), at(c, end));
        let (start_cap, end_cap) = if axis.right_handed() {
            ([a0, c0, b0], [a1, b1, c1])
        } else {
            ([a0, b0, c0], [a1, c1, b1])
        };
        for corners in [start_cap, end_cap] {
            if area_squared(corners) <= 0.0 {
                return Err(ExtrudeError::DegenerateOutline);
            }
            tri(&mut part, corners[0], corners[1], corners[2], paint);
        }
    }
    for (p, q) in points.iter().zip(points.iter().cycle().skip(1)) {
        let (p0, p1) = (at(*p, start), at(*p, end));
        let (q0, q1) = (at(*q, start), at(*q, end));
        let side = if axis.right_handed() {
            [p0, q0, q1, p1]
        } else {
            [p0, p1, q1, q0]
        };
        let before = part.triangles.len();
        quad(&mut part, side, paint);
        if part.triangles.len() != before.saturating_add(2) {
            return Err(ExtrudeError::BadSpan);
        }
    }
    mesh.triangles.extend(part.triangles);
    Ok(())
}

/// The horizontal axis a [`sloped_slab`]'s span runs along.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the z-sloped slab's bridge callers land with #2619; the hill roads use x"
    )
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SlopeAxis {
    /// The span runs along `x`; `across` is `z`.
    X,
    /// The span runs along `z`; `across` is `x`.
    Z,
}

/// Append a rectangular slab from `span[0]` to `span[1]` along `axis`, its top `tops[0]` to
/// `tops[1]` high there, `thickness` deep, and `across` wide on the other horizontal axis.
///
/// The span, its tops and `across` are put in ascending order, so the outward winding survives
/// either reading. `axis` is explicit: an `x` slab slopes across `z` and a `z` slab across `x`.
/// `thickness` is positive and measured down from the top.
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
    let across = [across[0].min(across[1]), across[0].max(across[1])];
    let at = |i: bool, j: bool, k: bool| {
        let (span_at, top, across_at) = match axis {
            SlopeAxis::X => (
                if i { span[1] } else { span[0] },
                if i { tops[1] } else { tops[0] },
                if k { across[1] } else { across[0] },
            ),
            SlopeAxis::Z => (
                if k { span[1] } else { span[0] },
                if k { tops[1] } else { tops[0] },
                if i { across[1] } else { across[0] },
            ),
        };
        let y = if j { top } else { top - thickness };
        match axis {
            SlopeAxis::X => [span_at, y, across_at],
            SlopeAxis::Z => [across_at, y, span_at],
        }
    };
    hexahedron(mesh, at, paint);
}

/// Append the closed hexahedron whose corner `corner(x_high, y_high, z_high)` sits where a
/// cuboid's would, its faces wound as [`cuboid`]'s.
pub(in crate::world) fn hexahedron(
    mesh: &mut OpenModelMesh,
    corner: impl Fn(bool, bool, bool) -> [f32; 3],
    paint: Paint,
) {
    let p = |x: u8, y: u8, z: u8| corner(x == 1, y == 1, z == 1);
    for corners in [
        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
        [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
        [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
        [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
        [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
    ] {
        quad(mesh, corners, paint);
    }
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

/// A point on a polyline and the unit tangent of the segment it lies on.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the bridge members that place by distance land with #2619"
    )
)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PathSample<const N: usize> {
    /// The point at the requested distance.
    pub position: [f32; N],
    /// The unit direction of the nonzero segment at that point.
    pub tangent: [f32; N],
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

/// The fraction along a nonzero segment of length `length` starting at `start`, clamped to
/// `0..=1`.
fn fraction(start: f32, length: f32, distance: f32) -> f32 {
    ((distance - start) / length).clamp(0.0, 1.0)
}

/// Where [`Path::locate`] found a distance.
#[derive(Clone, Copy, Debug)]
enum Location {
    /// Inside a nonzero segment, at its index and fraction.
    Inside(usize, f32),
    /// At or past the final endpoint, on the last nonzero segment.
    End(usize),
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

    /// Whether every segment has zero length.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the bridge members that place by distance land with #2619"
        )
    )]
    #[must_use]
    pub(super) fn is_empty(&self) -> bool {
        self.segments().next().is_none()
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

    /// The nonzero segment containing `distance` and its fraction `t`, clamping a distance
    /// outside the polyline to its nearest endpoint. At an interior vertex the outgoing
    /// segment's start is chosen, and at the final endpoint the incoming segment's end.
    fn locate(&self, distance: f32) -> Option<Location> {
        let mut last = None;
        for (i, start, length) in self.segments() {
            let end = start + length;
            if distance < end {
                let t = fraction(start, length, distance);
                return Some(Location::Inside(i, t));
            }
            last = Some(i);
        }
        last.map(Location::End)
    }

    /// The point and tangent `distance` along the polyline, or `None` when it has no nonzero
    /// segment.
    ///
    /// A distance before the start is the first point; one past the end is the last. At an
    /// interior vertex the outgoing segment's tangent is used, and at the final endpoint the
    /// incoming one's.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the bridge members that place by distance land with #2619; the tests \
                      exercise the sampler now"
        )
    )]
    #[must_use]
    pub(super) fn sample(&self, distance: f32) -> Option<PathSample<N>> {
        let location = self.locate(distance)?;
        let (i, t) = match location {
            Location::Inside(i, t) => (i, t),
            Location::End(i) => (i, 1.0),
        };
        let a = *self.points.get(i)?;
        let b = *self.points.get(i.checked_add(1)?)?;
        let length = segment_length(a, b);
        let mut tangent = [0.0f32; N];
        for k in 0..N {
            tangent[k] = (b[k] - a[k]) / length;
        }
        let position = match location {
            Location::Inside(_, _) => lerp(a, b, t),
            Location::End(_) => b,
        };
        Some(PathSample { position, tangent })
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

/// `outline` without a corner that doubles back along an edge.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the concave channel and arch profiles that extrude land with #2619"
    )
)]
fn cleaned(outline: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut points = dedup(outline.to_vec());
    loop {
        let before = points.len();
        points = without_collinear(points);
        if points.len() == before || points.len() < 3 {
            break;
        }
    }
    counter_clockwise(&points)
}

/// `points` without a corner that lies straight between its neighbours.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the concave channel and arch profiles that extrude land with #2619"
    )
)]
fn without_collinear(points: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    let n = points.len();
    if n < 3 {
        return points;
    }
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let a = points[i.checked_sub(1).unwrap_or_else(|| n.saturating_sub(1))];
        let b = points[i];
        let c = points[i.checked_add(1).filter(|&next| next < n).unwrap_or(0)];
        let straight = turn(a, b, c).abs() <= STRAIGHT && dot(sub(b, a), sub(c, b)) >= 0.0;
        if !straight {
            out.push(b);
        }
    }
    out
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

    fn triangle_area([a, b, c]: [[f32; 3]; 3]) -> f32 {
        let n = cross(
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
        );
        dot3(n, n).sqrt() * 0.5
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

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-6
    }

    fn cap_area(mesh: &OpenModelMesh, axis: usize, at: f32) -> f32 {
        mesh.triangles
            .iter()
            .filter(|([a, b, c], _)| near(a[axis], at) && near(b[axis], at) && near(c[axis], at))
            .map(|([a, b, c], _)| triangle_area([*a, *b, *c]))
            .sum()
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
        let mut mesh = OpenModelMesh::default();
        extrude(&mut mesh, &clockwise, Axis::Z, 0.0, 1.0, PAINT).expect("a closed prism");
        assert!(closed(&mesh));
        assert!(volume(&mesh) > 0.0);
    }

    #[test]
    fn the_extrusion_is_closed_outward_and_caps_its_outline_on_every_axis() {
        for (axis, outline) in [
            (Axis::Z, U.as_slice()),
            (Axis::X, U.as_slice()),
            (Axis::Y, U.as_slice()),
        ] {
            let mut mesh = OpenModelMesh::default();
            extrude(&mut mesh, outline, axis, 0.0, 2.0, PAINT).expect("a closed prism");
            assert!(closed(&mesh), "{axis:?} is closed");
            assert!(volume(&mesh) > 0.0, "{axis:?} winds outward");
            let axis_index = axis.index();
            assert!(
                (cap_area(&mesh, axis_index, 0.0) - 7.0).abs() < 1e-4,
                "{axis:?} start cap"
            );
            assert!(
                (cap_area(&mesh, axis_index, 2.0) - 7.0).abs() < 1e-4,
                "{axis:?} end cap"
            );
            for (corners, _) in &mesh.triangles {
                let [a, b, c] = *corners;
                let normal = triangle_normal(*corners);
                if near(a[axis_index], 0.0) && near(b[axis_index], 0.0) && near(c[axis_index], 0.0)
                {
                    assert!(normal[axis_index] < 0.0, "{axis:?} start cap faces out");
                }
                if near(a[axis_index], 2.0) && near(b[axis_index], 2.0) && near(c[axis_index], 2.0)
                {
                    assert!(normal[axis_index] > 0.0, "{axis:?} end cap faces out");
                }
            }
        }
    }

    #[test]
    fn an_arched_profile_triangulates_and_extrudes() {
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
        let mut mesh = OpenModelMesh::default();
        extrude(&mut mesh, &ARCH, Axis::Z, 0.0, 1.0, PAINT).expect("a closed arch");
        assert!(closed(&mesh), "the arch is closed");
        assert!(volume(&mesh) > 0.0, "the arch winds outward");
    }

    #[test]
    fn coincident_and_collinear_corners_normalize_before_extruding() {
        let mut mesh = OpenModelMesh::default();
        extrude(
            &mut mesh,
            &[
                [0.0, 0.0],
                [1.0, 0.0],
                [2.0, 0.0],
                [2.0, 2.0],
                [2.0, 2.0],
                [0.0, 2.0],
                [0.0, 0.0],
            ],
            Axis::Z,
            0.0,
            1.0,
            PAINT,
        )
        .expect("a square");
        assert_eq!(mesh.triangles.len(), 12, "4 corners, 2 caps and 4 sides");
        assert!(
            (cap_area(&mesh, 2, 0.0) - 4.0).abs() < 1e-4,
            "the square's area"
        );
        assert!(closed(&mesh));
        assert!(volume(&mesh) > 0.0);
    }

    #[test]
    fn a_failed_extrusion_writes_nothing() {
        let mut mesh = OpenModelMesh::default();
        tri(&mut mesh, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], PAINT);
        let before = mesh.clone();
        assert_eq!(
            extrude(
                &mut mesh,
                &[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]],
                Axis::Z,
                0.0,
                1.0,
                PAINT
            ),
            Err(ExtrudeError::DegenerateOutline)
        );
        assert_eq!(mesh, before, "a degenerate outline writes nothing");
        assert_eq!(
            extrude(&mut mesh, &U, Axis::Z, 1.0, 1.0, PAINT),
            Err(ExtrudeError::BadSpan)
        );
        assert_eq!(mesh, before, "an unordered span writes nothing");
        assert_eq!(
            extrude(
                &mut mesh,
                &[[0.0, 0.0], [1.0, 1.0], [1.0, 0.0], [0.0, 1.0]],
                Axis::Z,
                0.0,
                1.0,
                PAINT
            ),
            Err(ExtrudeError::Untriangulable)
        );
        assert_eq!(mesh, before, "a self-intersecting outline writes nothing");
    }

    #[test]
    fn a_collapsed_span_is_rejected_and_leaves_the_destination_untouched() {
        let mut mesh = OpenModelMesh::default();
        tri(&mut mesh, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], PAINT);
        let before = mesh.clone();
        let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        assert_eq!(
            extrude(&mut mesh, &square, Axis::Z, 0.0, 1e-30, PAINT),
            Err(ExtrudeError::BadSpan)
        );
        assert_eq!(mesh, before, "a collapsed span writes nothing");
        let mut valid = OpenModelMesh::default();
        extrude(&mut valid, &square, Axis::Z, 0.0, 1e-3, PAINT).expect("a nondegenerate span");
        assert!(closed(&valid), "a representable tiny span is closed");
        assert!(
            volume(&valid) > 0.0,
            "a representable tiny span winds outward"
        );
    }

    #[test]
    fn a_sloped_slab_tops_up_and_slopes_on_both_axes() {
        for (axis, span_axis) in [(SlopeAxis::X, 0usize), (SlopeAxis::Z, 2usize)] {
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
                .filter(|([a, b, c], _)| {
                    [a, b, c].iter().all(|p| (p[1] - top_at(**p)).abs() < 1e-5)
                })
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
    }

    #[test]
    fn a_path_samples_its_segments_and_chooses_its_vertex_tangent() {
        let line = [[0.0, 0.0], [1.0, 0.0], [1.0, 3.0]];
        let path = Path::new(&line);
        assert!((path.length() - 4.0).abs() < 1e-6);
        assert!(!path.is_empty());
        let at = |d| path.sample(d).expect("a nonzero path");
        assert_eq!(at(0.0).position, [0.0, 0.0]);
        assert_eq!(at(0.0).tangent, [1.0, 0.0]);
        assert_eq!(at(0.5).position, [0.5, 0.0]);
        assert_eq!(at(2.0).position, [1.0, 1.0]);
        assert_eq!(at(2.0).tangent, [0.0, 1.0]);
        assert_eq!(at(1.0).position, [1.0, 0.0]);
        assert_eq!(
            at(1.0).tangent,
            [0.0, 1.0],
            "the outgoing segment at a vertex"
        );
        assert_eq!(at(4.0).position, [1.0, 3.0]);
        assert_eq!(
            at(4.0).tangent,
            [0.0, 1.0],
            "the incoming segment at the end"
        );
        assert_eq!(at(-1.0).position, [0.0, 0.0]);
        assert_eq!(at(9.0).position, [1.0, 3.0]);
    }

    #[test]
    fn a_path_skips_repeated_points_and_is_empty_without_a_segment() {
        let line = [[0.0, 0.0], [0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [1.0, 2.0]];
        let path = Path::new(&line);
        assert!((path.length() - 3.0).abs() < 1e-6);
        let at = |d| path.sample(d).expect("two nonzero segments");
        assert_eq!(at(0.0).position, [0.0, 0.0]);
        assert_eq!(at(0.0).tangent, [1.0, 0.0], "the first nonzero segment");
        assert_eq!(at(1.0).position, [1.0, 0.0]);
        assert_eq!(at(1.0).tangent, [0.0, 1.0], "past the repeated point");
        assert_eq!(at(2.0).position, [1.0, 1.0]);
        assert_eq!(at(3.0).position, [1.0, 2.0]);
        for line in [vec![[1.0, 1.0], [1.0, 1.0]], Vec::new(), vec![[1.0, 2.0]]] {
            let path = Path::new(&line);
            assert!(path.is_empty(), "{line:?}");
            assert_eq!(path.length(), 0.0, "{line:?}");
            assert_eq!(path.sample(0.0), None, "{line:?}");
        }
    }

    #[test]
    fn a_three_dimensional_path_samples_its_rising_segments() {
        let line = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [3.0, 4.0, 0.0],
            [3.0, 4.0, 12.0],
        ];
        let path = Path::new(&line);
        assert!((path.length() - 17.0).abs() < 1e-6);
        assert!(!path.is_empty());
        let at = |d| path.sample(d).expect("a nonzero path");
        let start = at(0.0);
        assert_eq!(start.position, [0.0, 0.0, 0.0]);
        assert!((start.tangent[0] - 0.6).abs() < 1e-6);
        assert!((start.tangent[1] - 0.8).abs() < 1e-6);
        assert!(start.tangent[2].abs() < 1e-6);
        let rising = at(2.5);
        assert!((rising.position[0] - 1.5).abs() < 1e-6);
        assert!((rising.position[1] - 2.0).abs() < 1e-6);
        assert!(rising.position[2].abs() < 1e-6);
        assert!((rising.tangent[0] - 0.6).abs() < 1e-6);
        assert!((rising.tangent[1] - 0.8).abs() < 1e-6);
        assert!(rising.tangent[2].abs() < 1e-6);
        let corner = at(5.0);
        assert_eq!(corner.position, [3.0, 4.0, 0.0]);
        assert_eq!(
            corner.tangent,
            [0.0, 0.0, 1.0],
            "the outgoing segment at a vertex"
        );
        let high = at(11.0);
        assert!((high.position[2] - 6.0).abs() < 1e-6);
        assert_eq!(high.tangent, [0.0, 0.0, 1.0]);
        let end = at(17.0);
        assert_eq!(end.position, [3.0, 4.0, 12.0]);
        assert_eq!(
            end.tangent,
            [0.0, 0.0, 1.0],
            "the incoming segment at the end"
        );
        let before = at(-1.0);
        assert_eq!(before.position, [0.0, 0.0, 0.0]);
        assert!((before.tangent[0] - 0.6).abs() < 1e-6);
        let after = at(99.0);
        assert_eq!(after.position, [3.0, 4.0, 12.0]);
        assert_eq!(after.tangent, [0.0, 0.0, 1.0]);
        let sides = [[0.0, 1.0], [0.0, 1.0], [3.0, 5.0], [3.0, 17.0]];
        let mut quads = Vec::new();
        path.visit_strip((0.0, 17.0), &sides, &sides, |quad| quads.push(quad));
        assert_eq!(quads.len(), 2, "the two nonzero segments");
        assert_eq!(quads[0], [[0.0, 1.0], [3.0, 5.0], [3.0, 5.0], [0.0, 1.0]]);
        assert_eq!(quads[1], [[3.0, 5.0], [3.0, 17.0], [3.0, 17.0], [3.0, 5.0]]);
    }
}
