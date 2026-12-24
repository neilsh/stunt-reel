//! Space: checked boxes, rigid frames, layouts and detail tiers shared by recipes.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use serde::Deserialize;

use crate::solid::{BallTier, cross, dot, unit};

/// One of the principal axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    /// The `+x` axis.
    X,
    /// The `+y` axis, up.
    Y,
    /// The `+z` axis.
    Z,
}

impl Axis {
    /// The axis's index into a point.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }
}

/// A side of the box, by the way it faces: `n` is `+z`, `s` `-z`, `e` `+x`, `w` `-x`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// `+z`.
    N,
    /// `-z`.
    #[default]
    S,
    /// `+x`.
    E,
    /// `-x`.
    W,
}

impl Side {
    /// The way it faces.
    #[must_use]
    pub const fn dir(self) -> [f32; 3] {
        match self {
            Self::N => [0.0, 0.0, 1.0],
            Self::S => [0.0, 0.0, -1.0],
            Self::E => [1.0, 0.0, 0.0],
            Self::W => [-1.0, 0.0, 0.0],
        }
    }
}

/// A face of a [`Box3`], including its top and bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxFace {
    /// The `+z` face.
    N,
    /// The `-z` face.
    S,
    /// The `+x` face.
    E,
    /// The `-x` face.
    W,
    /// The `+y` face.
    Top,
    /// The `-y` face.
    Bottom,
}

impl From<Side> for BoxFace {
    fn from(side: Side) -> Self {
        match side {
            Side::N => Self::N,
            Side::S => Self::S,
            Side::E => Self::E,
            Side::W => Self::W,
        }
    }
}

/// A flat face frame: the points `o + s * u + t * v` for `s` and `t` in `0..=1`, with `u x v`
/// pointing out of the solid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceFrame {
    /// The corner at `s = t = 0`.
    pub o: [f32; 3],
    /// The edge along `s`.
    pub u: [f32; 3],
    /// The edge along `t`.
    pub v: [f32; 3],
}

impl FaceFrame {
    /// The point at `(s, t)`.
    #[must_use]
    pub fn point_at(&self, s: f32, t: f32) -> [f32; 3] {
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
            o: self.point_at(s0, t0),
            u: self.u.map(|c| c * (s1 - s0)),
            v: self.v.map(|c| c * (t1 - t0)),
        }
    }
}

/// Why a [`Box3`] cannot be built from its bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoxError {
    /// A coordinate is NaN or infinite.
    NonFinite,
    /// One axis has its least bound above its greatest.
    Inverted {
        /// The inverted axis.
        axis: Axis,
        /// Its least bound.
        min: f32,
        /// Its greatest bound.
        max: f32,
    },
}

impl std::fmt::Display for BoxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NonFinite => write!(f, "box coordinates must be finite"),
            Self::Inverted { axis, min, max } => {
                let axis = match axis {
                    Axis::X => "x",
                    Axis::Y => "y",
                    Axis::Z => "z",
                };
                write!(
                    f,
                    "box {axis} axis is inverted: min {min} exceeds max {max}"
                )
            }
        }
    }
}

impl std::error::Error for BoxError {}

/// A checked axis-aligned box in metres, `y` up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box3 {
    min: [f32; 3],
    max: [f32; 3],
}

impl Box3 {
    /// The box of no size at the origin.
    pub const ZERO: Self = Self {
        min: [0.0; 3],
        max: [0.0; 3],
    };

    /// The box from `min` to `max`, finite and ordered.
    ///
    /// # Errors
    /// Non-finite coordinates, or an axis with `min > max`.
    pub fn try_new(min: [f32; 3], max: [f32; 3]) -> Result<Self, BoxError> {
        if min.iter().chain(max.iter()).any(|v| !v.is_finite()) {
            return Err(BoxError::NonFinite);
        }
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            let i = axis.index();
            if min[i] > max[i] {
                return Err(BoxError::Inverted {
                    axis,
                    min: min[i],
                    max: max[i],
                });
            }
        }
        Ok(Self { min, max })
    }

    /// The box of `size` (`x`, `y`, `z`), `x` and `z` centred about zero and `y` from zero.
    ///
    /// # Errors
    /// Non-finite or negative sizes.
    pub fn from_size(size: [f32; 3]) -> Result<Self, BoxError> {
        Self::try_new(
            [-size[0] / 2.0, 0.0, -size[2] / 2.0],
            [size[0] / 2.0, size[1], size[2] / 2.0],
        )
    }

    /// The box from `min` to `max`.
    ///
    /// # Errors
    /// As [`Self::try_new`].
    pub fn from_min_max(min: [f32; 3], max: [f32; 3]) -> Result<Self, BoxError> {
        Self::try_new(min, max)
    }

    /// The unit box `[-0.5, 0.0, -0.5]..[0.5, 1.0, 0.5]`.
    #[must_use]
    pub const fn unit() -> Self {
        Self {
            min: [-0.5, 0.0, -0.5],
            max: [0.5, 1.0, 0.5],
        }
    }

    /// The least corner.
    #[must_use]
    pub const fn min(self) -> [f32; 3] {
        self.min
    }

    /// The greatest corner.
    #[must_use]
    pub const fn max(self) -> [f32; 3] {
        self.max
    }

    /// The extent along each axis.
    #[must_use]
    pub fn size(self) -> [f32; 3] {
        [0, 1, 2].map(|a| self.max[a] - self.min[a])
    }

    /// The extent along `x`.
    #[must_use]
    pub fn width(self) -> f32 {
        self.max[0] - self.min[0]
    }

    /// The extent along `y`.
    #[must_use]
    pub fn height(self) -> f32 {
        self.max[1] - self.min[1]
    }

    /// The extent along `z`.
    #[must_use]
    pub fn length(self) -> f32 {
        self.max[2] - self.min[2]
    }

    /// Whether every extent is above zero.
    #[must_use]
    pub fn has_volume(self) -> bool {
        self.size().iter().all(|&extent| extent > 0.0)
    }

    /// The middle of the box.
    #[must_use]
    pub fn center(self) -> [f32; 3] {
        [0, 1, 2].map(|a| f32::midpoint(self.min[a], self.max[a]))
    }

    /// The middle of the floor.
    #[must_use]
    pub fn bottom_center(self) -> [f32; 3] {
        let c = self.center();
        [c[0], self.min[1], c[2]]
    }

    /// The point at normalized `[0..1]` fractions `(across, up, along)` of the box.
    #[must_use]
    pub fn point_at(self, uvw: [f32; 3]) -> [f32; 3] {
        [0, 1, 2].map(|a| self.min[a] + uvw[a] * (self.max[a] - self.min[a]))
    }

    /// The box between the shares `lo` and `hi` of this one, which may be flat.
    ///
    /// `None` where [`Self::try_new`] fails.
    #[must_use]
    pub fn part(self, lo: [f32; 3], hi: [f32; 3]) -> Option<Self> {
        Self::try_new(self.point_at(lo), self.point_at(hi)).ok()
    }

    /// The box's `x` and `z` rectangle `[x0, z0, x1, z1]`.
    #[must_use]
    pub const fn rect_xz(self) -> [f32; 4] {
        [self.min[0], self.min[2], self.max[0], self.max[2]]
    }

    /// The frame of `face`, its normal pointing out of the box.
    #[must_use]
    pub fn face_frame(self, face: BoxFace) -> FaceFrame {
        let [x0, y0, z0] = self.min;
        let [x1, y1, z1] = self.max;
        let [w, h, l] = [x1 - x0, y1 - y0, z1 - z0];
        match face {
            BoxFace::N => FaceFrame {
                o: [x0, y0, z1],
                u: [w, 0.0, 0.0],
                v: [0.0, h, 0.0],
            },
            BoxFace::S => FaceFrame {
                o: [x1, y0, z0],
                u: [-w, 0.0, 0.0],
                v: [0.0, h, 0.0],
            },
            BoxFace::E => FaceFrame {
                o: [x1, y0, z1],
                u: [0.0, 0.0, -l],
                v: [0.0, h, 0.0],
            },
            BoxFace::W => FaceFrame {
                o: [x0, y0, z0],
                u: [0.0, 0.0, l],
                v: [0.0, h, 0.0],
            },
            BoxFace::Top => FaceFrame {
                o: [x0, y1, z0],
                u: [0.0, 0.0, l],
                v: [w, 0.0, 0.0],
            },
            BoxFace::Bottom => FaceFrame {
                o: [x0, y0, z0],
                u: [w, 0.0, 0.0],
                v: [0.0, 0.0, l],
            },
        }
    }

    /// The part of the box between normalized fractions `range` along `axis`, clamped safely.
    #[must_use]
    pub fn slice_fraction(self, axis: Axis, range: core::ops::Range<f32>) -> Self {
        let i = axis.index();
        let clamp = |v: f32| if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
        let a = clamp(range.start);
        let b = clamp(range.end);
        let (a, b) = if b < a {
            let mid = f32::midpoint(a, b);
            (mid, mid)
        } else {
            (a, b)
        };
        let span = self.max[i] - self.min[i];
        let lo = self.min[i] + span * a;
        let hi = self.min[i] + span * b;
        let mut out = self;
        out.min[i] = lo;
        out.max[i] = hi;
        out
    }

    /// The box cut along `axis` into pieces taking `weights` in order, normalised to fill it.
    ///
    /// Non-finite and non-positive weights contribute nothing; when no weight is positive each
    /// piece collapses to the midpoint of the axis.
    #[must_use]
    pub fn split(self, axis: Axis, weights: &[f32]) -> Vec<Self> {
        let clean = |w: f32| if w.is_finite() && w > 0.0 { w } else { 0.0 };
        let total: f32 = weights.iter().map(|&w| clean(w)).sum();
        let i = axis.index();
        if total <= 0.0 {
            let mid = f32::midpoint(self.min[i], self.max[i]);
            return weights
                .iter()
                .map(|_| {
                    let mut out = self;
                    out.min[i] = mid;
                    out.max[i] = mid;
                    out
                })
                .collect();
        }
        let mut out = Vec::with_capacity(weights.len());
        let mut cut = 0.0;
        let mut from = 0.0;
        for &weight in weights {
            cut += clean(weight);
            let to = cut / total;
            out.push(self.slice_fraction(axis, from..to));
            from = to;
        }
        out
    }

    /// The box cut along `axis` at normalized fraction `frac` into two pieces.
    #[must_use]
    pub fn split2(self, axis: Axis, frac: f32) -> [Self; 2] {
        let f = if frac.is_nan() {
            0.0
        } else {
            frac.clamp(0.0, 1.0)
        };
        [
            self.slice_fraction(axis, 0.0..f),
            self.slice_fraction(axis, f..1.0),
        ]
    }

    /// The box shrunk by metres: `dx` off each `x` side, `dz` off each `z` side and `dy` off the
    /// top, keeping `min[1]` on the floor.
    #[must_use]
    pub fn inset(self, dx: f32, dy: f32, dz: f32) -> Self {
        let inward = |d: f32| if d.is_nan() || d < 0.0 { 0.0 } else { d };
        let (dx, dy, dz) = (inward(dx), inward(dy), inward(dz));
        let mut out = self;
        for (axis, d) in [(0, dx), (2, dz)] {
            let centre = f32::midpoint(self.min[axis], self.max[axis]);
            let half = ((self.max[axis] - self.min[axis]) / 2.0 - d).max(0.0);
            out.min[axis] = centre - half;
            out.max[axis] = centre + half;
        }
        out.max[1] = (self.max[1] - dy).max(self.min[1]);
        out
    }

    /// The box shrunk by `d` metres on both horizontal sides and off the top.
    #[must_use]
    pub fn inset_all(self, d: f32) -> Self {
        self.inset(d, d, d)
    }

    /// The box of `height` metres standing on this box's top.
    #[must_use]
    pub fn on_top(self, height: f32) -> Self {
        let h = if height.is_finite() {
            height.max(0.0)
        } else {
            0.0
        };
        let mut out = self;
        out.min[1] = self.max[1];
        out.max[1] = self.max[1] + h;
        out
    }

    /// The box of `depth` metres adjacent to `side`, touching this box's face.
    #[must_use]
    pub fn beside(self, side: Side, depth: f32) -> Self {
        let d = if depth.is_finite() {
            depth.max(0.0)
        } else {
            0.0
        };
        let mut out = self;
        match side {
            Side::N => {
                out.min[2] = self.max[2];
                out.max[2] = self.max[2] + d;
            }
            Side::S => {
                out.max[2] = self.min[2];
                out.min[2] = self.min[2] - d;
            }
            Side::E => {
                out.min[0] = self.max[0];
                out.max[0] = self.max[0] + d;
            }
            Side::W => {
                out.max[0] = self.min[0];
                out.min[0] = self.min[0] - d;
            }
        }
        out
    }
}

/// A rigid or reflected frame in metres, `y` up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Where the frame's local origin sits.
    pub origin: [f32; 3],
    /// Orthonormal basis columns: the images of local `x`, `y` and `z`.
    pub basis: [[f32; 3]; 3],
}

impl Frame {
    /// The frame at the origin, unrotated.
    pub const IDENTITY: Self = Self {
        origin: [0.0; 3],
        basis: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };

    /// The unrotated frame moved by `delta`.
    #[must_use]
    pub const fn translate(delta: [f32; 3]) -> Self {
        Self {
            origin: delta,
            basis: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    /// The frame turned `deg` degrees about `+y`, counter-clockwise seen from above.
    #[must_use]
    pub fn yaw_deg(deg: f32) -> Self {
        Self::rotate_deg(Axis::Y, deg)
    }

    /// The frame turned `deg` degrees about `axis` by the right hand.
    #[must_use]
    pub fn rotate_deg(axis: Axis, deg: f32) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        let basis = match axis {
            Axis::X => [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]],
            Axis::Y => [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]],
            Axis::Z => [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]],
        };
        Self {
            origin: [0.0; 3],
            basis,
        }
    }

    /// The frame reflected across the plane through the origin normal to `axis`.
    #[must_use]
    pub const fn mirror(axis: Axis) -> Self {
        let basis = match axis {
            Axis::X => [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            Axis::Y => [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]],
            Axis::Z => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]],
        };
        Self {
            origin: [0.0; 3],
            basis,
        }
    }

    /// The frame that applies `self`, then `after`.
    #[must_use]
    pub fn then(self, after: Self) -> Self {
        Self {
            origin: after.apply_point(self.origin),
            basis: self.basis.map(|column| after.apply_vec(column)),
        }
    }

    /// `p` moved from local coordinates into the frame.
    #[must_use]
    pub fn apply_point(self, p: [f32; 3]) -> [f32; 3] {
        let v = self.apply_vec(p);
        [0, 1, 2].map(|a| self.origin[a] + v[a])
    }

    /// `v` turned by the frame's basis.
    #[must_use]
    pub fn apply_vec(self, v: [f32; 3]) -> [f32; 3] {
        let [c0, c1, c2] = self.basis;
        [0, 1, 2].map(|a| v[0] * c0[a] + v[1] * c1[a] + v[2] * c2[a])
    }

    /// `n` as a unit normal in the frame.
    #[must_use]
    pub fn apply_normal(self, n: [f32; 3]) -> [f32; 3] {
        unit(self.apply_vec(n))
    }

    /// Whether the basis reflects (`det < 0`).
    #[must_use]
    pub fn is_reflected(self) -> bool {
        let [c0, c1, c2] = self.basis;
        dot(c0, cross(c1, c2)) < 0.0
    }
}

/// Standard layouts of [`Frame`]s on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Layout;

impl Layout {
    /// An `nx` by `nz` grid at `pitch_x` and `pitch_z`, centred about `x = 0, z = 0` at `y = 0`.
    #[must_use]
    pub fn grid(nx: usize, nz: usize, pitch_x: f32, pitch_z: f32) -> Vec<Frame> {
        let cx = (nx as f32 - 1.0) / 2.0;
        let cz = (nz as f32 - 1.0) / 2.0;
        let mut out = Vec::new();
        for i in 0..nx {
            for k in 0..nz {
                out.push(Frame::translate([
                    (i as f32 - cx) * pitch_x,
                    0.0,
                    (k as f32 - cz) * pitch_z,
                ]));
            }
        }
        out
    }

    /// `count` frames evenly spaced on the XZ circle of `radius`, each yawed radially outward
    /// along its local `+z`.
    #[must_use]
    pub fn ring(count: usize, radius: f32) -> Vec<Frame> {
        let mut out = Vec::new();
        if count == 0 {
            return out;
        }
        for k in 0..count {
            let a = std::f32::consts::TAU * k as f32 / count as f32;
            let yaw = Frame::yaw_deg(a.to_degrees());
            out.push(Frame {
                origin: [radius * a.sin(), 0.0, radius * a.cos()],
                basis: yaw.basis,
            });
        }
        out
    }

    /// `count` frames evenly spaced from `start` to `end` inclusive, each aligned so its local
    /// `+z` points along `end - start` when non-zero.
    #[must_use]
    pub fn line(count: usize, start: [f32; 3], end: [f32; 3]) -> Vec<Frame> {
        let dir = [0, 1, 2].map(|a| end[a] - start[a]);
        let basis = forward_basis(dir);
        let denom = count.saturating_sub(1) as f32;
        let mut out = Vec::new();
        for k in 0..count {
            let t = if denom > 0.0 { k as f32 / denom } else { 0.0 };
            let origin = [0, 1, 2].map(|a| start[a] + dir[a] * t);
            out.push(Frame { origin, basis });
        }
        out
    }
}

/// A right-handed basis whose local `+z` points along `dir`, or the identity when `dir` is zero
/// or non-finite.
fn forward_basis(dir: [f32; 3]) -> [[f32; 3]; 3] {
    let len = dot(dir, dir).sqrt();
    if !len.is_finite() || len <= 0.0 {
        return Frame::IDENTITY.basis;
    }
    let forward = dir.map(|c| c / len);
    let up = if forward[1].abs() < 0.99 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let right = unit(cross(up, forward));
    let up = unit(cross(forward, right));
    [right, up, forward]
}

/// A point on a [`Path`] and the unit tangent of the nonzero segment it lies on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathSample<const N: usize> {
    /// The point at the requested distance.
    pub position: [f32; N],
    /// The unit direction of the nonzero segment at that point.
    pub tangent: [f32; N],
}

/// A borrowed polyline read by arc length, ignoring zero-length segments.
#[derive(Clone, Copy, Debug)]
pub struct Path<'a, const N: usize> {
    points: &'a [[f32; N]],
}

/// The distance between two corners of a polyline in `N` dimensions.
fn segment_length<const N: usize>(a: [f32; N], b: [f32; N]) -> f32 {
    // `hypot` keeps the two-dimensional flat-plan lengths bit-identical.
    if N == 2 {
        let mut pairs = a.iter().zip(b.iter());
        let (Some((&a0, &b0)), Some((&a1, &b1))) = (pairs.next(), pairs.next()) else {
            return 0.0;
        };
        return (b0 - a0).hypot(b1 - a1);
    }
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| {
            let d = y - x;
            d * d
        })
        .sum::<f32>()
        .sqrt()
}

/// Linearly interpolate `a` to `b` at `t`.
fn lerp<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    let mut out = [0.0f32; N];
    for (slot, (&x, &y)) in out.iter_mut().zip(a.iter().zip(b.iter())) {
        *slot = x + (y - x) * t;
    }
    out
}

/// The fraction along a nonzero segment of length `length` starting at `start`, clamped to
/// `0..=1`.
fn fraction(start: f32, length: f32, distance: f32) -> f32 {
    ((distance - start) / length).clamp(0.0, 1.0)
}

/// Where a distance falls on a [`Path`].
#[derive(Clone, Copy, Debug)]
enum Location {
    /// Inside a nonzero segment, at its index and fraction.
    Inside(usize, f32),
    /// At or past the final endpoint, on the last nonzero segment.
    End(usize),
}

impl<'a, const N: usize> Path<'a, N> {
    /// The arc-length reader over `points`.
    #[must_use]
    pub const fn new(points: &'a [[f32; N]]) -> Self {
        Self { points }
    }

    /// The polyline's corners.
    #[must_use]
    pub const fn points(&self) -> &'a [[f32; N]] {
        self.points
    }

    /// The polyline's length, without its zero-length segments.
    #[must_use]
    pub fn total_length(&self) -> f32 {
        self.points
            .windows(2)
            .map(|pair| {
                let [a, b] = pair else { return 0.0 };
                segment_length(*a, *b)
            })
            .sum()
    }

    /// Whether every segment has zero length.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.segments().next().is_none()
    }

    /// Each nonzero segment as its start corner index, the distance at that corner, and its
    /// length.
    fn segments(&self) -> impl Iterator<Item = (usize, f32, f32)> + '_ {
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

    /// The point and tangent `dist` along the polyline, or `None` when it has no nonzero
    /// segment.
    ///
    /// A distance before the start is the first point; one past the end is the last. At an
    /// interior vertex the outgoing segment's tangent is used, and at the final endpoint the
    /// incoming one's.
    #[must_use]
    pub fn at(&self, dist: f32) -> Option<PathSample<N>> {
        let location = self.locate(dist)?;
        let (i, t) = match location {
            Location::Inside(i, t) => (i, t),
            Location::End(i) => (i, 1.0),
        };
        let a = *self.points.get(i)?;
        let b = *self.points.get(i.checked_add(1)?)?;
        let length = segment_length(a, b);
        let mut tangent = [0.0f32; N];
        for (slot, (&x, &y)) in tangent.iter_mut().zip(a.iter().zip(b.iter())) {
            *slot = (y - x) / length;
        }
        let position = match location {
            Location::Inside(_, _) => lerp(a, b, t),
            Location::End(_) => b,
        };
        Some(PathSample { position, tangent })
    }

    /// Samples every `step` metres along the polyline, including its first and last points.
    ///
    /// A non-positive or non-finite step, or an empty path, samples nothing.
    #[must_use]
    pub fn samples(&self, step: f32) -> Vec<PathSample<N>> {
        let total = self.total_length();
        if !step.is_finite() || step <= 0.0 || !total.is_finite() || total <= 0.0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut distance = 0.0;
        loop {
            let Some(sample) = self.at(distance) else {
                return Vec::new();
            };
            out.push(sample);
            let next = distance + step;
            if next <= distance || next >= total {
                break;
            }
            distance = next;
        }
        if distance < total
            && let Some(end) = self.at(total)
        {
            out.push(end);
        }
        out
    }

    /// `n` samples spaced evenly from the start to the end of the polyline, both included.
    ///
    /// `n == 0` or an empty path returns nothing; `n == 1` returns the start point.
    #[must_use]
    pub fn sample_count(&self, n: usize) -> Vec<PathSample<N>> {
        if n == 0 {
            return Vec::new();
        }
        let total = self.total_length();
        if !total.is_finite() || total <= 0.0 {
            return Vec::new();
        }
        if n == 1 {
            return self.at(0.0).into_iter().collect();
        }
        let denom = (n - 1) as f32;
        let mut out = Vec::with_capacity(n);
        for k in 0..n {
            let t = k as f32 / denom;
            let Some(sample) = self.at(total * t) else {
                return Vec::new();
            };
            out.push(sample);
        }
        out
    }

    /// Visit each nonzero segment clipped to `range` as the four corners on the parallel vertex
    /// lines `first` and `second`, in order `[first from, first to, second to, second from]`.
    pub(crate) fn visit_strip(
        &self,
        (s0, s1): (f32, f32),
        first: &[[f32; N]],
        second: &[[f32; N]],
        mut visit: impl FnMut([[f32; N]; 4]),
    ) {
        for (index, start, length) in self.segments() {
            let end = start + length;
            let (from, to) = (s0.max(start), s1.min(end));
            if to > from && length > 0.0 {
                let (t0, t1) = ((from - start) / length, (to - start) / length);
                let at = |line: &[[f32; N]], t: f32| {
                    let p = line.get(index).copied().unwrap_or([0.0; N]);
                    let q = line.get(index.wrapping_add(1)).copied().unwrap_or([0.0; N]);
                    lerp(p, q, t)
                };
                visit([at(first, t0), at(first, t1), at(second, t1), at(second, t0)]);
            }
        }
    }
}

/// A right-handed basis whose local `+z` points along `forward` and whose local `+y` leans
/// towards `up_hint`, falling back to the principal axes when `up_hint` is zero, non-finite or
/// parallel to `forward`.
pub(crate) fn station_basis(forward: [f32; 3], up_hint: [f32; 3]) -> [[f32; 3]; 3] {
    let len = dot(forward, forward).sqrt();
    if !len.is_finite() || len <= 0.0 {
        return Frame::IDENTITY.basis;
    }
    let forward = forward.map(|c| c / len);
    let hint = if up_hint.iter().all(|v| v.is_finite()) {
        unit(up_hint)
    } else {
        [0.0; 3]
    };
    let mut up = hint;
    if dot(up, up) <= 0.0 || dot(up, forward).abs() > 0.99 {
        up = [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]]
            .into_iter()
            .find(|candidate| dot(*candidate, forward).abs() < 0.99)
            .unwrap_or([0.0, 1.0, 0.0]);
    }
    let right = unit(cross(up, forward));
    if dot(right, right) <= 0.0 {
        return Frame::IDENTITY.basis;
    }
    let up = unit(cross(forward, right));
    [right, up, forward]
}

impl Path<'_, 3> {
    /// Placement frames every `step` metres along a 3D polyline: each origin is the sampled
    /// point, local `+z` points along the tangent and local `+y` leans towards `up`.
    #[must_use]
    pub fn station_frames(&self, step: f32, up: [f32; 3]) -> Vec<Frame> {
        self.samples(step)
            .into_iter()
            .map(|sample| Frame {
                origin: sample.position,
                basis: station_basis(sample.tangent, up),
            })
            .collect()
    }
}

/// How finely a model is drawn, from its triangle budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DetailTier {
    /// Below 300 triangles.
    Low,
    /// Below 1000 triangles.
    Medium,
    /// 1000 triangles or more.
    High,
}

/// The detail a model of a given triangle budget takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Detail {
    /// Facets per turn of a round part.
    pub facets: usize,
    /// The ball tier.
    pub ball_tier: BallTier,
    /// The coarse, medium or fine tier.
    pub tier: DetailTier,
}

impl Detail {
    /// `facets` is 4 below 300 triangles, 8 below 1000, or 12 otherwise, matching sand3d
    /// `style.py`.
    #[must_use]
    pub const fn from_budget(budget: u32) -> Self {
        if budget < 300 {
            Self {
                facets: 4,
                ball_tier: BallTier::Ring,
                tier: DetailTier::Low,
            }
        } else if budget < 1000 {
            Self {
                facets: 8,
                ball_tier: BallTier::Ico,
                tier: DetailTier::Medium,
            }
        } else {
            Self {
                facets: 12,
                ball_tier: BallTier::Fine,
                tier: DetailTier::High,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_near(got: [f32; 3], want: [f32; 3]) {
        for a in 0..3 {
            assert!(
                (got[a] - want[a]).abs() < 1e-5,
                "{got:?} != {want:?} on axis {a}"
            );
        }
    }

    #[test]
    fn a_part_is_the_box_between_two_shares_flat_or_not() {
        let b = Box3::try_new([-1.0, 2.0, 3.0], [1.0, 6.0, 13.0]).unwrap();
        assert_eq!(
            b.part([0.25, 0.5, 0.1], [0.75, 1.0, 0.2]),
            Box3::try_new([-0.5, 4.0, 4.0], [0.5, 6.0, 5.0]).ok()
        );
        assert_eq!(
            b.part([0.5, 0.0, 0.0], [0.5, 1.0, 1.0]),
            Box3::try_new([0.0, 2.0, 3.0], [0.0, 6.0, 13.0]).ok()
        );
    }

    #[test]
    fn an_inverted_part_is_none() {
        assert_eq!(Box3::unit().part([0.0, 0.8, 0.0], [1.0, 0.2, 1.0]), None);
    }

    #[test]
    fn checked_boxes_reject_non_finite_and_inverted_bounds() {
        assert_eq!(
            Box3::try_new([f32::NAN, 0.0, 0.0], [1.0, 1.0, 1.0]),
            Err(BoxError::NonFinite)
        );
        assert_eq!(
            Box3::try_new([0.0; 3], [f32::INFINITY, 1.0, 1.0]),
            Err(BoxError::NonFinite)
        );
        assert_eq!(
            Box3::try_new([2.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
            Err(BoxError::Inverted {
                axis: Axis::X,
                min: 2.0,
                max: 1.0
            })
        );
        assert_eq!(
            Box3::try_new([0.0, 3.0, 0.0], [1.0, 2.0, 1.0]),
            Err(BoxError::Inverted {
                axis: Axis::Y,
                min: 3.0,
                max: 2.0
            })
        );
        assert_eq!(
            Box3::from_min_max([0.0, 0.0, 4.0], [1.0, 1.0, 3.0]),
            Err(BoxError::Inverted {
                axis: Axis::Z,
                min: 4.0,
                max: 3.0
            })
        );
        assert_eq!(
            Box3::from_size([-1.0, 1.0, 1.0]),
            Err(BoxError::Inverted {
                axis: Axis::X,
                min: 0.5,
                max: -0.5
            })
        );
        assert_eq!(
            Box3::from_size([f32::NAN, 1.0, 1.0]),
            Err(BoxError::NonFinite)
        );
    }

    #[test]
    fn box_queries_describe_the_unit_box() {
        let b = Box3::unit();
        assert!(b.has_volume());
        assert!(!b.slice_fraction(Axis::Y, 0.5..0.5).has_volume());
        assert_eq!(b.min(), [-0.5, 0.0, -0.5]);
        assert_eq!(b.max(), [0.5, 1.0, 0.5]);
        assert_eq!(b.size(), [1.0, 1.0, 1.0]);
        assert_eq!(b.width(), 1.0);
        assert_eq!(b.height(), 1.0);
        assert_eq!(b.length(), 1.0);
        assert_eq!(b.center(), [0.0, 0.5, 0.0]);
        assert_eq!(b.bottom_center(), [0.0, 0.0, 0.0]);
        assert_eq!(b.rect_xz(), [-0.5, -0.5, 0.5, 0.5]);
        assert_eq!(b.point_at([0.0, 0.0, 0.0]), b.min());
        assert_eq!(b.point_at([1.0, 1.0, 1.0]), b.max());
        assert_eq!(b.point_at([0.5, 0.5, 0.5]), b.center());
        let c = Box3::from_size([2.0, 4.0, 6.0]).unwrap();
        assert_eq!(c.min(), [-1.0, 0.0, -3.0]);
        assert_eq!(c.max(), [1.0, 4.0, 3.0]);
    }

    #[test]
    fn face_frames_face_out_with_the_right_sizes() {
        let b = Box3::from_min_max([0.0, 1.0, 2.0], [4.0, 3.0, 7.0]).unwrap();
        let cases = [
            (BoxFace::N, [0.0, 0.0, 1.0], [4.0, 2.0]),
            (BoxFace::S, [0.0, 0.0, -1.0], [4.0, 2.0]),
            (BoxFace::E, [1.0, 0.0, 0.0], [5.0, 2.0]),
            (BoxFace::W, [-1.0, 0.0, 0.0], [5.0, 2.0]),
            (BoxFace::Top, [0.0, 1.0, 0.0], [5.0, 4.0]),
            (BoxFace::Bottom, [0.0, -1.0, 0.0], [4.0, 5.0]),
        ];
        for (face, want_normal, want_size) in cases {
            let f = b.face_frame(face);
            let n = unit(f.normal());
            assert_near(n, want_normal);
            let s = f.size();
            assert!((s[0] - want_size[0]).abs() < 1e-5, "{face:?} size");
            assert!((s[1] - want_size[1]).abs() < 1e-5, "{face:?} size");
            for p in [
                f.point_at(0.0, 0.0),
                f.point_at(1.0, 0.0),
                f.point_at(0.0, 1.0),
                f.point_at(1.0, 1.0),
            ] {
                let inside = (0..3).all(|a| p[a] >= b.min()[a] - 1e-4 && p[a] <= b.max()[a] + 1e-4);
                assert!(inside, "{face:?} corner {p:?} inside");
            }
            let sub = f.sub([0.0, 0.0, 0.5, 0.5]);
            assert_near(sub.point_at(1.0, 1.0), f.point_at(0.5, 0.5));
        }
        assert_eq!(BoxFace::from(Side::E), BoxFace::E);
    }

    #[test]
    fn slices_splits_and_clamps_keep_boxes_ordered() {
        let b = Box3::from_min_max([0.0, 0.0, 0.0], [2.0, 4.0, 6.0]).unwrap();
        let mid = b.slice_fraction(Axis::Y, 0.25..0.75);
        assert_eq!(mid.min(), [0.0, 1.0, 0.0]);
        assert_eq!(mid.max(), [2.0, 3.0, 6.0]);

        let inverted = b.slice_fraction(Axis::X, 0.8..0.2);
        assert!(inverted.min()[0] <= inverted.max()[0]);
        assert!((inverted.min()[0] - 1.0).abs() < 1e-5);
        let clamped = b.slice_fraction(Axis::X, -1.0..2.0);
        assert_eq!(clamped, b);

        let pieces = b.split(Axis::X, &[1.0, 3.0]);
        assert_eq!(pieces.len(), 2);
        assert!((pieces[0].width() - 0.5).abs() < 1e-5);
        assert!((pieces[1].width() - 1.5).abs() < 1e-5);
        assert_eq!(pieces[0].max()[0], pieces[1].min()[0]);
        let size_sum: f32 = pieces.iter().map(|p| p.width()).sum();
        assert!((size_sum - b.width()).abs() < 1e-5);

        let odd = b.split(Axis::Z, &[]);
        assert!(odd.is_empty());
        let invalid = b.split(Axis::Y, &[-1.0, 0.0, f32::NAN]);
        assert_eq!(invalid.len(), 3);
        assert!(invalid.iter().all(|p| p.min()[1] <= p.max()[1]));
        assert!(
            invalid
                .iter()
                .all(|p| (p.min()[1] - p.max()[1]).abs() < 1e-6)
        );

        let pair = b.split2(Axis::Z, 0.25);
        assert!((pair[0].length() - 1.5).abs() < 1e-5);
        assert!((pair[1].length() - 4.5).abs() < 1e-5);
        assert_eq!(pair[0].max()[2], pair[1].min()[2]);
        for frac in [-1.0, 2.0, f32::NAN] {
            let parts = b.split2(Axis::X, frac);
            assert!(parts.iter().all(|p| p.min()[0] <= p.max()[0]));
        }
    }

    #[test]
    fn inset_keeps_the_floor_and_collapses_safely() {
        let b = Box3::from_min_max([0.0, 0.0, 0.0], [4.0, 2.0, 6.0]).unwrap();
        let i = b.inset(0.5, 0.8, 1.0);
        assert_near(i.min(), [0.5, 0.0, 1.0]);
        assert_near(i.max(), [3.5, 1.2, 5.0]);
        assert_eq!(i.min()[1], b.min()[1]);

        let all = b.inset_all(0.25);
        assert_near(all.min(), [0.25, 0.0, 0.25]);
        assert_near(all.max(), [3.75, 1.75, 5.75]);

        let collapsed = b.inset(100.0, 100.0, 100.0);
        assert_near(collapsed.min(), [2.0, 0.0, 3.0]);
        assert_near(collapsed.max(), [2.0, 0.0, 3.0]);

        let bad_d = b.inset(f32::NAN, f32::INFINITY, -1.0);
        assert_eq!(bad_d.min(), [0.0, 0.0, 0.0]);
        assert_eq!(bad_d.max(), [4.0, 0.0, 6.0]);
    }

    #[test]
    fn on_top_and_beside_place_adjacent_boxes() {
        let b = Box3::from_min_max([0.0, 0.0, 0.0], [2.0, 3.0, 4.0]).unwrap();
        let top = b.on_top(1.5);
        assert_eq!(top.min(), [0.0, 3.0, 0.0]);
        assert_eq!(top.max(), [2.0, 4.5, 4.0]);
        assert_eq!(b.on_top(-1.0).height(), 0.0);

        let north = b.beside(Side::N, 2.0);
        assert_eq!(north.min(), [0.0, 0.0, 4.0]);
        assert_eq!(north.max(), [2.0, 3.0, 6.0]);
        let south = b.beside(Side::S, 1.0);
        assert_eq!(south.max()[2], 0.0);
        assert_eq!(south.min()[2], -1.0);
        let east = b.beside(Side::E, 1.5);
        assert_eq!(east.min()[0], 2.0);
        assert_eq!(east.max()[0], 3.5);
        let west = b.beside(Side::W, 0.5);
        assert_eq!(west.max()[0], 0.0);
        assert_eq!(west.min()[0], -0.5);
        assert_eq!(b.beside(Side::N, -2.0).length(), 0.0);
    }

    #[test]
    fn frames_compose_rotate_and_reflect() {
        let id = Frame::IDENTITY;
        assert_eq!(id.apply_point([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        assert!(!id.is_reflected());

        let t = Frame::translate([1.0, 2.0, 3.0]);
        assert_eq!(t.apply_point([0.0, 0.0, 0.0]), [1.0, 2.0, 3.0]);
        assert_eq!(t.apply_point([1.0, 1.0, 1.0]), [2.0, 3.0, 4.0]);
        assert_eq!(t.apply_vec([1.0, 0.0, 0.0]), [1.0, 0.0, 0.0]);

        let yaw = Frame::yaw_deg(90.0);
        assert_near(yaw.apply_vec([0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]);
        assert_near(yaw.apply_vec([1.0, 0.0, 0.0]), [0.0, 0.0, -1.0]);
        assert!(!yaw.is_reflected());
        let rx = Frame::rotate_deg(Axis::X, 90.0);
        assert_near(rx.apply_vec([0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
        assert_near(rx.apply_vec([0.0, 0.0, 1.0]), [0.0, -1.0, 0.0]);
        let rz = Frame::rotate_deg(Axis::Z, 90.0);
        assert_near(rz.apply_vec([1.0, 0.0, 0.0]), [0.0, 1.0, 0.0]);

        let mx = Frame::mirror(Axis::X);
        assert_eq!(mx.apply_point([1.0, 2.0, 3.0]), [-1.0, 2.0, 3.0]);
        assert!(mx.is_reflected());
        assert!(!mx.then(mx).is_reflected());
        assert_eq!(mx.then(mx), id);
        assert!(mx.then(yaw).is_reflected());
        assert!(!mx.then(yaw).then(mx).is_reflected());

        let composed = Frame::translate([1.0, 0.0, 0.0]).then(yaw);
        assert_near(composed.apply_point([0.0, 0.0, 0.0]), [0.0, 0.0, -1.0]);
        assert_near(composed.apply_point([0.0, 0.0, 1.0]), [1.0, 0.0, -1.0]);

        let n = yaw.apply_normal([0.0, 0.0, 1.0]);
        assert_near(n, [1.0, 0.0, 0.0]);
        assert!((dot(n, n) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn layouts_place_frames_evenly() {
        let grid = Layout::grid(2, 3, 2.0, 4.0);
        assert_eq!(grid.len(), 6);
        for (i, f) in grid.iter().enumerate() {
            assert_eq!(f.basis, Frame::IDENTITY.basis);
            assert_eq!(f.origin[1], 0.0);
            let x = [-1.0, 1.0][i / 3];
            let z = [-4.0, 0.0, 4.0][i % 3];
            assert_near(f.origin, [x, 0.0, z]);
        }
        assert!(Layout::grid(0, 3, 1.0, 1.0).is_empty());

        let ring = Layout::ring(4, 10.0);
        assert_eq!(ring.len(), 4);
        for f in &ring {
            let r = (f.origin[0] * f.origin[0] + f.origin[2] * f.origin[2]).sqrt();
            assert!((r - 10.0).abs() < 1e-4);
            assert_eq!(f.origin[1], 0.0);
            let out = f.apply_vec([0.0, 0.0, 1.0]);
            assert!(dot(out, f.origin) > 0.0, "faces outward");
        }
        assert!(Layout::ring(0, 10.0).is_empty());

        let line = Layout::line(3, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
        assert_eq!(line.len(), 3);
        for (k, f) in line.iter().enumerate() {
            assert_near(f.origin, [k as f32 * 5.0, 0.0, 0.0]);
            assert_near(f.apply_vec([0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]);
        }
        let one = Layout::line(1, [1.0, 2.0, 3.0], [4.0, 2.0, 3.0]);
        assert_eq!(one.len(), 1);
        assert_near(one[0].origin, [1.0, 2.0, 3.0]);
        assert!(Layout::line(0, [0.0; 3], [1.0, 0.0, 0.0]).is_empty());
        let same = Layout::line(2, [1.0, 1.0, 1.0], [1.0, 1.0, 1.0]);
        assert_eq!(same[0].basis, Frame::IDENTITY.basis);
    }

    #[test]
    fn detail_tiers_follow_the_budget() {
        for (budget, facets, tier, ball) in [
            (0, 4, DetailTier::Low, BallTier::Ring),
            (299, 4, DetailTier::Low, BallTier::Ring),
            (300, 8, DetailTier::Medium, BallTier::Ico),
            (999, 8, DetailTier::Medium, BallTier::Ico),
            (1000, 12, DetailTier::High, BallTier::Fine),
            (2000, 12, DetailTier::High, BallTier::Fine),
        ] {
            let d = Detail::from_budget(budget);
            assert_eq!(d.facets, facets, "{budget}");
            assert_eq!(d.tier, tier, "{budget}");
            assert_eq!(d.ball_tier, ball, "{budget}");
        }
    }

    #[test]
    fn paths_measure_clamp_and_skip_zero_length_segments() {
        let line = [[0.0, 0.0], [1.0, 0.0], [1.0, 3.0]];
        let path = Path::new(&line);
        assert!((path.total_length() - 4.0).abs() < 1e-6, "path length");
        assert!(!path.is_empty(), "the path has nonzero segments");
        let at = |d| path.at(d).expect("a nonzero path");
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

        let repeated = [[0.0, 0.0], [0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [1.0, 2.0]];
        let path = Path::new(&repeated);
        assert!((path.total_length() - 3.0).abs() < 1e-6, "repeated points");
        let at = |d| path.at(d).expect("two nonzero segments");
        assert_eq!(at(0.0).position, [0.0, 0.0]);
        assert_eq!(at(0.0).tangent, [1.0, 0.0], "the first nonzero segment");
        assert_eq!(at(1.0).position, [1.0, 0.0]);
        assert_eq!(at(1.0).tangent, [0.0, 1.0], "past the repeated point");
        assert_eq!(at(3.0).position, [1.0, 2.0]);

        for line in [vec![[1.0, 1.0], [1.0, 1.0]], Vec::new(), vec![[1.0, 2.0]]] {
            let path = Path::new(&line);
            assert!(path.is_empty(), "{line:?}");
            assert_eq!(path.total_length(), 0.0, "{line:?}");
            assert_eq!(path.at(0.0), None, "{line:?}");
            assert!(path.samples(1.0).is_empty(), "{line:?}");
            assert!(path.sample_count(3).is_empty(), "{line:?}");
        }
    }

    #[test]
    fn paths_sample_evenly_and_align_station_frames() {
        let line = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [3.0, 4.0, 0.0],
            [3.0, 4.0, 12.0],
        ];
        let path = Path::new(&line);
        assert!((path.total_length() - 17.0).abs() < 1e-6, "3D path length");
        let start = path.at(0.0).expect("a nonzero path");
        assert_eq!(start.position, [0.0, 0.0, 0.0]);
        assert!((start.tangent[0] - 0.6).abs() < 1e-6, "rising x tangent");
        assert!((start.tangent[1] - 0.8).abs() < 1e-6, "rising y tangent");
        assert!(start.tangent[2].abs() < 1e-6, "flat z tangent");
        let corner = path.at(5.0).expect("at the corner");
        assert_eq!(corner.position, [3.0, 4.0, 0.0]);
        assert_eq!(
            corner.tangent,
            [0.0, 0.0, 1.0],
            "the outgoing segment at a vertex"
        );
        let end = path.at(17.0).expect("at the end");
        assert_eq!(end.position, [3.0, 4.0, 12.0]);
        assert_eq!(end.tangent, [0.0, 0.0, 1.0], "the incoming end tangent");

        let samples = path.samples(5.0);
        let positions: Vec<[f32; 3]> = samples.iter().map(|s| s.position).collect();
        assert_eq!(samples.len(), 5, "0, 5, 10, 15 and the 17 m end");
        assert_eq!(positions[0], [0.0, 0.0, 0.0]);
        assert_eq!(positions[1], [3.0, 4.0, 0.0]);
        assert_eq!(positions[4], [3.0, 4.0, 12.0]);
        assert!(path.samples(0.0).is_empty(), "zero step samples nothing");
        assert!(
            path.samples(-1.0).is_empty(),
            "negative step samples nothing"
        );
        assert!(
            path.samples(f32::NAN).is_empty(),
            "NaN step samples nothing"
        );

        let even = path.sample_count(3);
        assert_eq!(even.len(), 3, "three evenly spaced samples");
        assert_eq!(even[0].position, [0.0, 0.0, 0.0]);
        assert_near(even[1].position, [3.0, 4.0, 3.5]);
        assert_eq!(even[2].position, [3.0, 4.0, 12.0]);
        assert!(
            path.sample_count(0).is_empty(),
            "zero count samples nothing"
        );
        let one = path.sample_count(1);
        assert_eq!(one.len(), 1, "one sample is the start");
        assert_eq!(one[0].position, [0.0, 0.0, 0.0]);

        let frames = path.station_frames(5.0, [0.0, 1.0, 0.0]);
        assert_eq!(frames.len(), samples.len(), "one frame per sample");
        for (frame, sample) in frames.iter().zip(&samples) {
            assert_near(frame.origin, sample.position);
            let forward = frame.apply_vec([0.0, 0.0, 1.0]);
            assert_near(forward, sample.tangent);
            let up = frame.apply_vec([0.0, 1.0, 0.0]);
            assert!(
                (dot(up, up) - 1.0).abs() < 1e-5,
                "station up is a unit vector"
            );
            assert!(dot(up, [0.0, 1.0, 0.0]) >= 0.0, "station up leans upward");
            let [c0, c1, c2] = frame.basis;
            assert!(
                dot(c0, cross(c1, c2)) > 0.99,
                "station basis stays right-handed"
            );
        }

        let vertical = [[0.0, 0.0, 0.0], [0.0, 5.0, 0.0]];
        let vpath = Path::new(&vertical);
        let vframes = vpath.station_frames(2.5, [0.0, 1.0, 0.0]);
        assert_eq!(vframes.len(), 3, "vertical path frames at 0, 2.5 and 5");
        for frame in &vframes {
            assert_near(frame.apply_vec([0.0, 0.0, 1.0]), [0.0, 1.0, 0.0]);
            let [c0, c1, c2] = frame.basis;
            assert!(
                (dot(c0, cross(c1, c2)) - 1.0).abs() < 1e-4,
                "vertical fallback stays right-handed"
            );
        }
        assert!(
            vpath.station_frames(2.5, [0.0, 0.0, 0.0]).len() == 3,
            "zero up falls back cleanly"
        );
    }
}
