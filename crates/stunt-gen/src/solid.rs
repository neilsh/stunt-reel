//! Solids: indexed triangle meshes whose faces know whether they shade smooth, built as unit
//! parts and then placed with the fluent transforms ([`Solid::fit_box`], [`Solid::at`],
//! [`Solid::mirror`]).
//!
//! Every closed solid is wound outward, so the renderer's back-face culling keeps its outside.
//! A constructor or option documented as closed emits both caps with outward winding; the open
//! surfaces ([`strip`], [`facing`], [`BottomCap::Open`] and [`Caps`] other than [`Caps::Both`])
//! are intentionally single-sided or missing a cap.
//!
//! 3D boolean CSG (`hole`, `pocket`, `fillet`) is an explicit non-goal of this kernel.
//! `Solid::loft` joins caller-given rings, `Solid::revolve` spins stations round a [`Round`] and
//! `Solid::sweep` carries a section along a path.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use crate::profile::Profile;
use crate::rng::Rng;
pub use crate::space::Axis;
use crate::space::{Box3, Frame, station_basis};

/// One face: three vertex indices, wound outward, and whether it shades smooth with the
/// smooth faces it shares a vertex with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    /// The face's corners, as indices into [`Solid::verts`].
    pub v: [u32; 3],
    /// Whether its corners take the vertex's averaged normal, not the facet's.
    pub smooth: bool,
}

/// An indexed triangle mesh.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Solid {
    /// The corners, in metres once placed.
    pub verts: Vec<[f32; 3]>,
    /// The faces.
    pub faces: Vec<Face>,
}

/// How finely a [`ball`] is cut, cheapest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BallTier {
    /// A square ring between two poles: 16 triangles, a hexagon from the side. An 8-triangle
    /// octahedron reads as a diamond (#2406), so this is the cheapest ball.
    Ring,
    /// An icosahedron: 20 triangles.
    Ico,
    /// An icosahedron with each face cut in four: 80 triangles.
    Fine,
}

impl BallTier {
    /// Every tier, cheapest first.
    pub const ALL: [Self; 3] = [Self::Ring, Self::Ico, Self::Fine];

    /// The tier's triangles.
    #[must_use]
    pub const fn tris(self) -> u32 {
        match self {
            Self::Ring => 16,
            Self::Ico => 20,
            Self::Fine => 80,
        }
    }
}

/// The ring height of a [`BallTier::Ring`] ball above and below its middle, before its corners
/// are pushed onto the unit sphere (where it sits at about 0.37 of the radius).
const RING: f32 = 0.4;

/// `v` as a `u32` index.
fn ix(v: usize) -> u32 {
    u32::try_from(v).unwrap_or(u32::MAX)
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// The cross product `a x b`.
#[must_use]
pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The dot product.
#[must_use]
pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `v` scaled to unit length, or zero when it has none.
#[must_use]
pub fn unit(v: [f32; 3]) -> [f32; 3] {
    let n = dot(v, v).sqrt();
    if n > 0.0 { v.map(|c| c / n) } else { [0.0; 3] }
}

/// The (unnormalised) normal of the triangle `a b c`, by the right hand.
#[must_use]
pub fn facet([a, b, c]: [[f32; 3]; 3]) -> [f32; 3] {
    cross(sub(b, a), sub(c, a))
}

/// The corners of `face` in `verts`; an index past the end reads the origin.
fn corners(verts: &[[f32; 3]], face: Face) -> [[f32; 3]; 3] {
    face.v.map(|i| {
        verts
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .copied()
            .unwrap_or_default()
    })
}

impl Solid {
    /// The solid's triangles.
    #[must_use]
    pub fn tris(&self) -> u32 {
        ix(self.faces.len())
    }

    /// The corners of `face`.
    #[must_use]
    pub fn corners(&self, face: Face) -> [[f32; 3]; 3] {
        corners(&self.verts, face)
    }

    /// The least and greatest corner.
    #[must_use]
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        bounds(self.verts.iter().copied())
    }

    /// Each vertex moved by `f`.
    ///
    /// This changes positions only: it keeps every face, its winding and its smooth flag, so `f`
    /// must not reflect the solid; use [`Solid::reflect`] to mirror one.
    #[must_use]
    pub fn map(mut self, f: impl Fn([f32; 3]) -> [f32; 3]) -> Self {
        for v in &mut self.verts {
            *v = f(*v);
        }
        self
    }

    /// The solid mirrored across the plane through the origin normal to `axis`.
    ///
    /// Each face is reversed once, so the mirrored surface still winds outward; its smooth flags
    /// and the order of its faces stay as they were.
    #[must_use]
    pub fn reflect(self, axis: Axis) -> Self {
        let k = axis.index();
        let mut out = self.map(|mut p| {
            p[k] = -p[k];
            p
        });
        for face in &mut out.faces {
            face.v.swap(1, 2);
        }
        out
    }

    /// The solid stretched to fill the box from `lo` to `hi`.
    #[must_use]
    pub fn fit(self, lo: [f32; 3], hi: [f32; 3]) -> Self {
        let (from_lo, from_hi) = self.bounds();
        self.map(|p| {
            let mut out = [0.0; 3];
            for a in 0..3 {
                let span = from_hi[a] - from_lo[a];
                let t = if span > 0.0 {
                    (p[a] - from_lo[a]) / span
                } else {
                    0.5
                };
                out[a] = lo[a] + (hi[a] - lo[a]) * t;
            }
            out
        })
    }

    /// The solid turned `radians` about `+y`, counter-clockwise seen from above.
    #[must_use]
    pub fn yaw(self, radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        self.map(|[x, y, z]| [c * x + s * z, y, c * z - s * x])
    }

    /// Each vertex pushed out from the solid's middle by up to `share` of its distance, by a
    /// draw of `rng`: lumps in a ball's outline.
    #[must_use]
    pub fn lumpy(self, rng: &mut Rng, share: f32) -> Self {
        let (lo, hi) = self.bounds();
        let mid = [0, 1, 2].map(|a| f32::midpoint(lo[a], hi[a]));
        let mut out = self;
        for v in &mut out.verts {
            let k = 1.0 + share * rng.unit();
            *v = [0, 1, 2].map(|a| mid[a] + (v[a] - mid[a]) * k);
        }
        out
    }

    /// Every face turned to face away from the solid's centroid: right for a convex solid.
    fn outward(mut self) -> Self {
        let n = self.verts.len().max(1) as f32;
        let mut mid = [0.0; 3];
        for v in &self.verts {
            for a in 0..3 {
                mid[a] += v[a] / n;
            }
        }
        for face in &mut self.faces {
            let c = corners(&self.verts, *face);
            let centre = [0, 1, 2].map(|a| (c[0][a] + c[1][a] + c[2][a]) / 3.0);
            if dot(facet(c), sub(centre, mid)) < 0.0 {
                face.v.swap(1, 2);
            }
        }
        self
    }

    /// The faces of `other` added to this solid's.
    pub fn append(&mut self, other: Self) {
        let base = ix(self.verts.len());
        self.verts.extend(other.verts);
        self.faces.extend(other.faces.into_iter().map(|f| Face {
            v: f.v.map(|i| i + base),
            smooth: f.smooth,
        }));
    }

    /// The solid with a reversed copy appended, so both sides draw.
    ///
    /// The copy has vertices of its own, so the two sides' smooth normals do not cancel.
    #[must_use]
    pub fn two_sided(mut self) -> Self {
        let mut back = self.clone();
        for face in &mut back.faces {
            face.v.swap(1, 2);
        }
        self.append(back);
        self
    }

    /// The solid moved by `delta`.
    #[must_use]
    pub fn translate(self, delta: [f32; 3]) -> Self {
        self.map(|p| [p[0] + delta[0], p[1] + delta[1], p[2] + delta[2]])
    }

    /// The solid moved so its bottom centre (`x`/`z` middle at the least `y`) sits at
    /// `bottom_center`.
    #[must_use]
    pub fn at(self, bottom_center: [f32; 3]) -> Self {
        let (lo, hi) = self.bounds();
        let current = [
            f32::midpoint(lo[0], hi[0]),
            lo[1],
            f32::midpoint(lo[2], hi[2]),
        ];
        self.translate([
            bottom_center[0] - current[0],
            bottom_center[1] - current[1],
            bottom_center[2] - current[2],
        ])
    }

    /// The solid scaled about the origin by `factors`.
    ///
    /// A reflected scaling (an odd number of negative factors) reverses every face once so the
    /// surface still winds outward.
    #[must_use]
    pub fn scale(self, factors: [f32; 3]) -> Self {
        let reflected = factors[0] * factors[1] * factors[2] < 0.0;
        let mut out = self.map(|p| [p[0] * factors[0], p[1] * factors[1], p[2] * factors[2]]);
        if reflected {
            for face in &mut out.faces {
                face.v.swap(1, 2);
            }
        }
        out
    }

    /// The solid stretched to fill `b`.
    #[must_use]
    pub fn fit_box(self, b: Box3) -> Self {
        self.fit(b.min(), b.max())
    }

    /// The solid turned `deg` degrees about `+y`, counter-clockwise seen from above.
    #[must_use]
    pub fn yaw_deg(self, deg: f32) -> Self {
        self.yaw(deg.to_radians())
    }

    /// The solid turned `deg` degrees about `axis` by the right hand, about the origin.
    #[must_use]
    pub fn rotate_deg(self, axis: Axis, deg: f32) -> Self {
        self.apply(Frame::rotate_deg(axis, deg))
    }

    /// The solid mirrored across the plane through the origin normal to `axis`, keeping its
    /// outward winding.
    #[must_use]
    pub fn mirror(self, axis: Axis) -> Self {
        self.reflect(axis)
    }

    /// The solid transformed by `frame`.
    ///
    /// A reflected frame (`frame.is_reflected()`) reverses every face once so the surface still
    /// winds outward.
    #[must_use]
    pub fn apply(self, frame: Frame) -> Self {
        let reflected = frame.is_reflected();
        let mut out = self.map(|p| frame.apply_point(p));
        if reflected {
            for face in &mut out.faces {
                face.v.swap(1, 2);
            }
        }
        out
    }

    /// The axis-aligned box around the solid; an empty or non-finite solid gives the zero box
    /// at the origin.
    #[must_use]
    pub fn bounds_box(&self) -> Box3 {
        let (lo, hi) = self.bounds();
        Box3::try_new(lo, hi).unwrap_or(Box3::ZERO)
    }

    /// A closed cuboid of width `w`, height `h` and depth `d`, bottom-centred at `[0, 0, 0]`
    /// (its `x` and `z` spans centred at zero and its `y` span `0..h`).
    #[must_use]
    pub fn cuboid(w: f32, h: f32, d: f32) -> Self {
        hexahedron(|x, y, z| {
            [
                if x { w / 2.0 } else { -w / 2.0 },
                if y { h } else { 0.0 },
                if z { d / 2.0 } else { -d / 2.0 },
            ]
        })
        .outward()
    }

    /// A closed cuboid fitted to `b.min()`..`b.max()`.
    #[must_use]
    pub fn box_(b: Box3) -> Self {
        let [x0, y0, z0] = b.min();
        let [x1, y1, z1] = b.max();
        hexahedron(|x, y, z| {
            [
                if x { x1 } else { x0 },
                if y { y1 } else { y0 },
                if z { z1 } else { z0 },
            ]
        })
        .outward()
    }

    /// A closed, smooth-sided cylinder of radius `r` and height `h`, bottom-capped and standing
    /// on `y = 0`, with `facets` sides.
    #[must_use]
    pub fn cylinder(r: f32, h: f32, facets: usize) -> Self {
        conical(r, r, h, facets)
    }

    /// A closed, smooth-sided cone or frustum of bottom radius `r0`, top radius `r1` (zero or
    /// less meets in an apex) and height `h`, bottom-capped and standing on `y = 0`, with
    /// `facets` sides.
    #[must_use]
    pub fn cone(r0: f32, r1: f32, h: f32, facets: usize) -> Self {
        conical(r0, r1, h, facets)
    }

    /// The closed plate cut to `outline` and spanning `span` along `axis`, all in shares of `b`.
    ///
    /// The outline reads as [`Solid::extrude`]'s. `None` when either cannot be built.
    #[must_use]
    pub fn plate(b: Box3, axis: Axis, outline: &[[f32; 2]], span: [f32; 2]) -> Option<Self> {
        let k = axis.index();
        let (i, j) = axis_outline(axis);
        let points: Vec<_> = outline
            .iter()
            .map(|&[u, v]| {
                let mut shares = [0.0; 3];
                (shares[i], shares[j]) = (u, v);
                let p = b.point_at(shares);
                [p[i], p[j]]
            })
            .collect();
        let [from, to] = span.map(|share| b.point_at([share; 3])[k]);
        Self::extrude(&Profile::poly(&points).ok()?, axis, from..to, Caps::Both).ok()
    }

    /// The planar `profile` extruded along `axis` over `span`, with the requested `caps`.
    ///
    /// The outline reads `[y, z]` on [`Axis::X`], `[x, z]` on [`Axis::Y`] and `[x, y]` on
    /// [`Axis::Z`], preserving right-handed outward winding on all three. Concave profiles are
    /// ear-clipped safely. Only [`Caps::Both`] is closed; the other cap choices leave an open
    /// surface.
    ///
    /// # Errors
    /// [`ExtrudeError::BadSpan`] when the span is non-finite, unordered or too short for its
    /// side walls to keep nonzero area in `f32`; [`ExtrudeError::DegenerateProfile`] when the
    /// profile is degenerate or cannot be triangulated.
    pub fn extrude(
        profile: &Profile,
        axis: Axis,
        span: core::ops::Range<f32>,
        caps: Caps,
    ) -> Result<Self, ExtrudeError> {
        if !span.start.is_finite() || !span.end.is_finite() || span.end <= span.start {
            return Err(ExtrudeError::BadSpan);
        }
        let points = profile.points();
        if points.len() < 3 {
            return Err(ExtrudeError::DegenerateProfile);
        }
        let triangles = profile
            .triangles()
            .map_err(|_| ExtrudeError::DegenerateProfile)?;
        let (u, v) = axis_outline(axis);
        let w = axis.index();
        let right_handed = axis_right_handed(axis);
        let at = |[a, b]: [f32; 2], along: f32| {
            let mut p = [0.0f32; 3];
            p[u] = a;
            p[v] = b;
            p[w] = along;
            p
        };
        let end_ring = ix(points.len());
        let mut verts = Vec::with_capacity(points.len().saturating_mul(2));
        for &p in points {
            verts.push(at(p, span.start));
        }
        for &p in points {
            verts.push(at(p, span.end));
        }
        let mut faces = Vec::new();
        for &[ia, ib, ic] in &triangles {
            let (Some(&a), Some(&b), Some(&c)) = (points.get(ia), points.get(ib), points.get(ic))
            else {
                return Err(ExtrudeError::DegenerateProfile);
            };
            let (start_cap, end_cap) = if right_handed {
                (
                    [at(a, span.start), at(c, span.start), at(b, span.start)],
                    [at(a, span.end), at(b, span.end), at(c, span.end)],
                )
            } else {
                (
                    [at(a, span.start), at(b, span.start), at(c, span.start)],
                    [at(a, span.end), at(c, span.end), at(b, span.end)],
                )
            };
            if area_squared(start_cap) <= 0.0 || area_squared(end_cap) <= 0.0 {
                return Err(ExtrudeError::DegenerateProfile);
            }
            if matches!(caps, Caps::Both | Caps::Start) {
                let indices = if right_handed {
                    [ia, ic, ib]
                } else {
                    [ia, ib, ic]
                };
                faces.push(Face {
                    v: indices.map(ix),
                    smooth: false,
                });
            }
            if matches!(caps, Caps::Both | Caps::End) {
                let indices = if right_handed {
                    [ia, ib, ic]
                } else {
                    [ia, ic, ib]
                };
                faces.push(Face {
                    v: indices.map(|index| end_ring + ix(index)),
                    smooth: false,
                });
            }
        }
        for (k, &p) in points.iter().enumerate() {
            let Some(&q) = points.get((k + 1) % points.len()) else {
                return Err(ExtrudeError::DegenerateProfile);
            };
            let p0 = ix(k);
            let q0 = ix((k + 1) % points.len());
            let p1 = end_ring + p0;
            let q1 = end_ring + q0;
            let (p_start, p_end) = (at(p, span.start), at(p, span.end));
            let (q_start, q_end) = (at(q, span.start), at(q, span.end));
            if area_squared([p_start, q_start, q_end]) <= 0.0
                || area_squared([p_start, q_end, p_end]) <= 0.0
            {
                return Err(ExtrudeError::BadSpan);
            }
            let (first, second) = if right_handed {
                ([p0, q0, q1], [p0, q1, p1])
            } else {
                ([p0, p1, q1], [p0, q1, q0])
            };
            faces.push(Face {
                v: first,
                smooth: false,
            });
            faces.push(Face {
                v: second,
                smooth: false,
            });
        }
        Ok(Self { verts, faces })
    }

    /// The loft joining `rings` in order by sides, capped and shaded as asked.
    ///
    /// Every ring must have the same corner count of at least three, corresponding by index.
    /// A ring collapsed to one point (a pole) or to one segment (a stem) joins without
    /// degenerate triangles and is never capped; a pole is one vertex, so a smooth tip shades
    /// as one point. Triangles under about 0.5 square millimetres are dropped. Caps fan from corner 0, whose ring must be
    /// planar and convex. Winding is outward whatever the point order or ring order.
    ///
    /// # Errors
    /// [`LoftError::TooFewRings`] when `rings` has fewer than two rings,
    /// [`LoftError::RingSizesDiffer`] when ring lengths differ, [`LoftError::TooFewPoints`] when
    /// a ring has fewer than three corners, or [`LoftError::NonFinite`] when a corner is not
    /// finite.
    pub fn loft(
        rings: &[Vec<[f32; 3]>],
        caps: Caps,
        shading: SideShading,
    ) -> Result<Self, LoftError> {
        if rings.len() < 2 {
            return Err(LoftError::TooFewRings);
        }
        let Some(first) = rings.first() else {
            return Err(LoftError::TooFewRings);
        };
        let n = first.len();
        if rings.iter().any(|ring| ring.len() != n) {
            return Err(LoftError::RingSizesDiffer);
        }
        if n < 3 {
            return Err(LoftError::TooFewPoints);
        }
        if rings
            .iter()
            .flat_map(|ring| ring.iter())
            .any(|p| p.iter().any(|v| !v.is_finite()))
        {
            return Err(LoftError::NonFinite);
        }
        let mut verts = Vec::with_capacity(rings.len().saturating_mul(n));
        for ring in rings {
            verts.extend(ring.iter().copied());
        }
        let smooth_side = shading == SideShading::Smooth;
        let mut faces = Vec::new();
        for band in 0..rings.len().saturating_sub(1) {
            let a_base = ix(band.saturating_mul(n));
            let b_base = ix(band.saturating_add(1).saturating_mul(n));
            for k in 0..n {
                let k1 = (k + 1) % n;
                let a_k = a_base + ix(k);
                let a_k1 = a_base + ix(k1);
                let b_k = b_base + ix(k);
                let b_k1 = b_base + ix(k1);
                push_loft_face(&verts, &mut faces, [a_k, a_k1, b_k1], smooth_side);
                push_loft_face(&verts, &mut faces, [a_k, b_k1, b_k], smooth_side);
            }
        }
        let cap_start = matches!(caps, Caps::Start | Caps::Both)
            && rings
                .first()
                .is_some_and(|ring| !ring_is_pole(ring) && !ring_is_stem(ring));
        let cap_end = matches!(caps, Caps::End | Caps::Both)
            && rings
                .last()
                .is_some_and(|ring| !ring_is_pole(ring) && !ring_is_stem(ring));
        if cap_start {
            add_loft_cap(&verts, &mut faces, 0, n, true);
        }
        if cap_end {
            add_loft_cap(&verts, &mut faces, rings.len().saturating_sub(1), n, false);
        }
        let flip = if matches!(caps, Caps::Both) {
            signed_volume(&verts, &faces) < 0.0
        } else if let Some(ring) = rings
            .iter()
            .find(|ring| !ring_is_pole(ring) && !ring_is_stem(ring))
        {
            let normal = newell_normal(ring);
            let Some(last) = rings.last() else {
                return Ok(Self { verts, faces });
            };
            let travel = sub(centroid(last), centroid(first));
            dot(normal, travel) < 0.0
        } else {
            false
        };
        if flip {
            for face in &mut faces {
                face.v.swap(1, 2);
            }
        }
        // One vertex a pole, so a smooth tip shades as one point.
        for (k, _) in rings
            .iter()
            .enumerate()
            .filter(|(_, ring)| ring_is_pole(ring))
        {
            let pole = ix(k * n)..ix((k + 1) * n);
            for v in faces.iter_mut().flat_map(|face| &mut face.v) {
                if pole.contains(v) {
                    *v = pole.start;
                }
            }
        }
        Ok(Self { verts, faces })
    }

    /// The solid spun through `stations` of `[metres along the axis, share of the radii]` about
    /// `round`.
    ///
    /// # Errors
    /// As [`Self::loft`].
    pub fn revolve(
        round: Round,
        stations: &[[f32; 2]],
        caps: Caps,
        shading: SideShading,
    ) -> Result<Self, LoftError> {
        let rings: Vec<_> = stations
            .iter()
            .map(|&[along, share]| round.ring(along, share))
            .collect();
        Self::loft(&rings, caps, shading)
    }

    /// The solid of `section` (`[across, up]` in metres) carried along `path`, a list of
    /// `(point, scale)`, each copy square to the bisector of its two segments, or to the only
    /// segment at an open end.
    ///
    /// `up` leans the section's `up`, and must stay more than about 8 degrees from the path
    /// everywhere, or the section jumps.
    /// A bend is not mitred, so the tube thins there by the cosine of half the angle the path bends.
    /// [`Ends::Open`] caps both ends from the first corner, so the section must be convex;
    /// [`Ends::Closed`] joins the last point to the first and shares those corners.
    ///
    /// # Errors
    /// As [`Self::loft`], reading the path's points as rings, or [`LoftError::NoDirection`] where
    /// a point repeats or the path doubles back.
    pub fn sweep(
        section: &[[f32; 2]],
        path: &[([f32; 3], f32)],
        up: [f32; 3],
        ends: Ends,
        shading: SideShading,
    ) -> Result<Self, LoftError> {
        let n = path.len();
        if n < 2 {
            return Err(LoftError::TooFewRings);
        }
        if path.iter().any(|(p, _)| p.iter().any(|v| !v.is_finite())) {
            return Err(LoftError::NonFinite);
        }
        let closed = ends == Ends::Closed;
        // The unit direction of the segment leaving point `k`, wrapping round a closed path.
        let leaving = |k: usize| {
            let next = if closed { (k + 1) % n } else { k + 1 };
            let d = sub(path.get(next)?.0, path.get(k)?.0);
            (dot(d, d) > 1e-12).then(|| unit(d))
        };
        let mut rings = Vec::with_capacity(n + 1);
        for (k, &(at, scale)) in path.iter().enumerate() {
            let before = match k.checked_sub(1) {
                Some(j) => leaving(j),
                None if closed => leaving(n - 1),
                None => leaving(k),
            };
            let after = if closed || k + 1 < n {
                leaving(k)
            } else {
                before
            };
            let (Some(before), Some(after)) = (before, after) else {
                return Err(LoftError::NoDirection);
            };
            let bisector = [0, 1, 2].map(|i| before[i] + after[i]);
            if dot(bisector, bisector) < 1e-6 {
                return Err(LoftError::NoDirection);
            }
            let [right, lean, _] = station_basis(bisector, up);
            rings.push(
                section
                    .iter()
                    .map(|&[a, b]| [0, 1, 2].map(|i| at[i] + scale * (a * right[i] + b * lean[i])))
                    .collect::<Vec<_>>(),
            );
        }
        if !closed {
            return Self::loft(&rings, Caps::Both, shading);
        }
        if let Some(first) = rings.first().cloned() {
            rings.push(first);
        }
        let mut solid = Self::loft(&rings, Caps::Neither, shading)?;
        // The last ring is the first one again: share its corners, so the seam shades smoothly.
        let seam = ix(n * section.len());
        solid.verts.truncate(n * section.len());
        for face in &mut solid.faces {
            face.v = face.v.map(|v| if v >= seam { v - seam } else { v });
        }
        // An uncapped loft winds by its travel, which a loop has none of.
        if signed_volume(&solid.verts, &solid.faces) < 0.0 {
            for face in &mut solid.faces {
                face.v.swap(1, 2);
            }
        }
        Ok(solid)
    }

    /// A closed square beam of half-width `half` from `a` to `b`, its sides square to `across`.
    #[must_use]
    pub fn beam(a: [f32; 3], b: [f32; 3], across: [f32; 3], half: f32) -> Self {
        let d = sub(b, a);
        let side = cross(d, across);
        let length = dot(side, side).sqrt().max(f32::EPSILON);
        let side = side.map(|value| value / length * half);
        let across = across.map(|value| value * half);
        hexahedron(|i, j, k| {
            let end = if i { b } else { a };
            let s = if j { 1.0 } else { -1.0 };
            let t = if k { 1.0 } else { -1.0 };
            [
                end[0] + s * side[0] + t * across[0],
                end[1] + s * side[1] + t * across[1],
                end[2] + s * side[2] + t * across[2],
            ]
        })
        .outward()
    }

    /// A closed sloped slab from `span[0]` to `span[1]` along `axis`, its top `tops[0]` to
    /// `tops[1]` high there, `thickness` deep and `across` wide on the other horizontal axis.
    ///
    /// The span, tops and across extents are ordered ascending, so either reading winds
    /// outward; `thickness` is positive and measured down from the top.
    #[must_use]
    pub fn sloped_slab(
        axis: SlopeAxis,
        span: [f32; 2],
        across: [f32; 2],
        tops: [f32; 2],
        thickness: f32,
    ) -> Self {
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
        hexahedron(at).outward()
    }

    /// A closed concave arched portal wall: outer `width` by `height`, with an upright doorway
    /// opening `opening_w` wide from the floor to `opening_h`, its jambs straight to
    /// `spring_h` and its crown rounded from `spring_h` to `opening_h` over `segs` chords (at
    /// least two), extruded `thickness` along `z` and centred on `x = z = 0`, standing on
    /// `y = 0`.
    ///
    /// # Errors
    /// [`ExtrudeError::BadSpan`] when `thickness` is non-positive or non-finite;
    /// [`ExtrudeError::DegenerateProfile`] when the wall or opening dimensions are invalid or
    /// the outline is degenerate.
    pub fn arch_opening(
        width: f32,
        height: f32,
        opening_w: f32,
        opening_h: f32,
        spring_h: f32,
        thickness: f32,
        segs: usize,
    ) -> Result<Self, ExtrudeError> {
        if ![width, height, opening_w, opening_h, spring_h]
            .iter()
            .all(|value| value.is_finite())
            || width <= 0.0
            || height <= 0.0
            || opening_w <= 0.0
            || opening_h <= 0.0
            || spring_h < 0.0
            || opening_w >= width
            || opening_h >= height
            || spring_h >= opening_h
            || segs < 2
        {
            return Err(ExtrudeError::DegenerateProfile);
        }
        let hw = width / 2.0;
        let ow = opening_w / 2.0;
        let crown = opening_h - spring_h;
        let mut points = vec![
            [-hw, 0.0],
            [-hw, height],
            [hw, height],
            [hw, 0.0],
            [ow, 0.0],
            [ow, spring_h],
        ];
        for k in 1..segs {
            let angle = std::f32::consts::PI * k as f32 / segs as f32;
            points.push([ow * angle.cos(), spring_h + crown * angle.sin()]);
        }
        points.push([-ow, spring_h]);
        points.push([-ow, 0.0]);
        let profile = Profile::poly(&points).map_err(|_| ExtrudeError::DegenerateProfile)?;
        Self::extrude(
            &profile,
            Axis::Z,
            -thickness / 2.0..thickness / 2.0,
            Caps::Both,
        )
    }

    /// A closed channel section extruded from [`Profile::u_channel`] along `z` over
    /// `-length / 2..length / 2`: `outer_w` wide, `outer_h` tall, `wall` thick on each side
    /// and `floor` thick at the bottom.
    ///
    /// # Errors
    /// [`ExtrudeError::DegenerateProfile`] for invalid channel dimensions;
    /// [`ExtrudeError::BadSpan`] for a non-positive or non-finite `length`.
    pub fn channel(
        outer_w: f32,
        outer_h: f32,
        wall: f32,
        floor: f32,
        length: f32,
    ) -> Result<Self, ExtrudeError> {
        let profile = Profile::u_channel(outer_w, outer_h, wall, floor)
            .map_err(|_| ExtrudeError::DegenerateProfile)?;
        Self::extrude(&profile, Axis::Z, -length / 2.0..length / 2.0, Caps::Both)
    }
}

/// The outline pair in a point for an extrusion along `axis`.
fn axis_outline(axis: Axis) -> (usize, usize) {
    match axis {
        Axis::X => (1, 2),
        Axis::Y => (0, 2),
        Axis::Z => (0, 1),
    }
}

/// Whether the outline's `u x v` normal points along the extrusion `axis`.
fn axis_right_handed(axis: Axis) -> bool {
    !matches!(axis, Axis::Y)
}

/// The squared area of a triangle: zero when its corners are collinear.
fn area_squared(triangle: [[f32; 3]; 3]) -> f32 {
    let n = facet(triangle);
    dot(n, n)
}

/// Pushes the triangle `ids` unless it has no area.
fn push_loft_face(verts: &[[f32; 3]], faces: &mut Vec<Face>, ids: [u32; 3], smooth: bool) {
    let at = |i: u32| {
        verts
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .copied()
            .unwrap_or_default()
    };
    let triangle = ids.map(at);
    if area_squared(triangle) < 1e-12 {
        return;
    }
    faces.push(Face { v: ids, smooth });
}

/// Adds the fan cap of ring `ring` (at base index `ring * n`) from its corner 0.
fn add_loft_cap(verts: &[[f32; 3]], faces: &mut Vec<Face>, ring: usize, n: usize, reverse: bool) {
    let base = ix(ring.saturating_mul(n));
    for k in 1..n.saturating_sub(1) {
        let k1 = k + 1;
        let ids = if reverse {
            [base, base + ix(k1), base + ix(k)]
        } else {
            [base, base + ix(k), base + ix(k1)]
        };
        push_loft_face(verts, faces, ids, false);
    }
}

/// The squared distance from `p` to the segment from `a` to `b`.
fn segment_distance_squared(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let ab = sub(b, a);
    let length = dot(ab, ab);
    let t = if length > 0.0 {
        (dot(sub(p, a), ab) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let closest = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
    let d = sub(p, closest);
    dot(d, d)
}

/// Whether every corner of `ring` lies within `1e-6` of its first corner.
fn ring_is_pole(ring: &[[f32; 3]]) -> bool {
    let Some(&p) = ring.first() else {
        return true;
    };
    ring.iter().all(|&q| {
        let d = sub(q, p);
        dot(d, d) <= 1e-12
    })
}

/// Whether every corner of `ring` lies within `1e-6` of one segment; a pole is not a stem.
fn ring_is_stem(ring: &[[f32; 3]]) -> bool {
    if ring_is_pole(ring) {
        return false;
    }
    let mut a = [0.0; 3];
    let mut b = [0.0; 3];
    let mut widest = -1.0;
    for &p in ring {
        for &q in ring {
            let d = sub(p, q);
            let dist2 = dot(d, d);
            if dist2 > widest {
                widest = dist2;
                a = p;
                b = q;
            }
        }
    }
    ring.iter()
        .all(|&p| segment_distance_squared(p, a, b) <= 1e-12)
}

/// The signed volume over `faces` for `verts`.
fn signed_volume(verts: &[[f32; 3]], faces: &[Face]) -> f32 {
    faces
        .iter()
        .map(|face| {
            let at = |i: u32| {
                verts
                    .get(usize::try_from(i).unwrap_or(usize::MAX))
                    .copied()
                    .unwrap_or_default()
            };
            let [a, b, c] = face.v.map(at);
            dot(a, cross(b, c)) / 6.0
        })
        .sum()
}

/// The polygon normal of `ring` by Newell's method.
fn newell_normal(ring: &[[f32; 3]]) -> [f32; 3] {
    let mut normal = [0.0; 3];
    for (i, &a) in ring.iter().enumerate() {
        let Some(&b) = ring.get((i + 1) % ring.len()) else {
            continue;
        };
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normal
}

/// The mean of `ring`'s corners.
fn centroid(ring: &[[f32; 3]]) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for p in ring {
        for (slot, value) in sum.iter_mut().zip(p) {
            *slot += *value;
        }
    }
    let n = ring.len().max(1) as f32;
    sum.map(|c| c / n)
}

/// The closed hexahedron whose corner `corner(x_high, y_high, z_high)` sits where a cuboid's
/// would, its faces wound as a cuboid's.
fn hexahedron(corner: impl Fn(bool, bool, bool) -> [f32; 3]) -> Solid {
    let mut verts = Vec::with_capacity(8);
    for index in 0..8u8 {
        let x = (index & 1) != 0;
        let y = (index & 2) != 0;
        let z = (index & 4) != 0;
        verts.push(corner(x, y, z));
    }
    let p = |x: u8, y: u8, z: u8| u32::from(x) | (u32::from(y) << 1) | (u32::from(z) << 2);
    let mut faces = Vec::with_capacity(12);
    for corners in [
        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
        [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
        [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
        [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
        [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
    ] {
        let [a, b, c, d] = corners;
        faces.push(Face {
            v: [a, b, c],
            smooth: false,
        });
        faces.push(Face {
            v: [a, c, d],
            smooth: false,
        });
    }
    Solid { verts, faces }
}

/// A smooth-sided capped cylinder or cone from `r0` at `y = 0` to `r1` at `y = h`; a
/// non-positive radius becomes an apex.
fn conical(r0: f32, r1: f32, h: f32, facets: usize) -> Solid {
    let n = facets.max(3);
    let un = ix(n);
    let mut verts = Vec::new();
    let mut faces = Vec::new();
    let push_ring = |y: f32, radius: f32, verts: &mut Vec<[f32; 3]>| {
        for k in 0..n {
            let angle = std::f32::consts::TAU * k as f32 / n as f32;
            verts.push([radius * angle.cos(), y, radius * angle.sin()]);
        }
    };
    if r0 > 0.0 && r1 > 0.0 {
        push_ring(0.0, r0, &mut verts);
        push_ring(h, r1, &mut verts);
        for k in 0..un {
            let k1 = (k + 1) % un;
            let (bottom, next_bottom) = (k, k1);
            let (top, next_top) = (un + k, un + k1);
            faces.push(Face {
                v: [bottom, next_bottom, next_top],
                smooth: true,
            });
            faces.push(Face {
                v: [bottom, next_top, top],
                smooth: true,
            });
        }
        for k in 1..un.saturating_sub(1) {
            faces.push(Face {
                v: [un, un + k, un + k + 1],
                smooth: false,
            });
            faces.push(Face {
                v: [0, k + 1, k],
                smooth: false,
            });
        }
    } else if r0 > 0.0 {
        push_ring(0.0, r0, &mut verts);
        let apex = ix(verts.len());
        verts.push([0.0, h, 0.0]);
        for k in 0..un {
            let k1 = (k + 1) % un;
            faces.push(Face {
                v: [k, k1, apex],
                smooth: true,
            });
        }
        for k in 1..un.saturating_sub(1) {
            faces.push(Face {
                v: [0, k + 1, k],
                smooth: false,
            });
        }
    } else if r1 > 0.0 {
        let apex = 0u32;
        verts.push([0.0, 0.0, 0.0]);
        push_ring(h, r1, &mut verts);
        for k in 0..n {
            let k1 = (k + 1) % n;
            let (top, next_top) = (1 + ix(k), 1 + ix(k1));
            faces.push(Face {
                v: [apex, next_top, top],
                smooth: true,
            });
        }
        for k in 1..un.saturating_sub(1) {
            faces.push(Face {
                v: [1, 1 + k, 1 + k + 1],
                smooth: false,
            });
        }
    } else {
        return Solid::default();
    }
    Solid { verts, faces }.outward()
}

/// The least and greatest of `points`.
#[must_use]
pub fn bounds(points: impl Iterator<Item = [f32; 3]>) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for p in points {
        for a in 0..3 {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    }
    (lo, hi)
}

/// A smooth ball of `tier`, about the origin, about 1 in radius.
#[must_use]
pub fn ball(tier: BallTier) -> Solid {
    let (verts, faces) = match tier {
        BallTier::Ring => {
            let mut verts = vec![[0.0, -1.0, 0.0], [0.0, 1.0, 0.0]];
            for y in [-RING, RING] {
                verts.extend([[1.0, y, 0.0], [0.0, y, 1.0], [-1.0, y, 0.0], [0.0, y, -1.0]]);
            }
            let mut faces = Vec::new();
            for k in 0..4u32 {
                let (lo, lo1) = (2 + k, 2 + (k + 1) % 4);
                let (hi, hi1) = (lo + 4, lo1 + 4);
                faces.extend([[0, lo, lo1], [1, hi, hi1], [lo, lo1, hi1], [lo, hi1, hi]]);
            }
            (verts, faces)
        }
        BallTier::Ico | BallTier::Fine => {
            let (mut verts, mut faces) = icosahedron();
            if tier == BallTier::Fine {
                (verts, faces) = subdivide(&verts, &faces);
            }
            (verts, faces)
        }
    };
    Solid {
        verts: verts.into_iter().map(unit).collect(),
        faces: faces
            .into_iter()
            .map(|v| Face { v, smooth: true })
            .collect(),
    }
    .outward()
}

/// An icosahedron's 12 corners and 20 faces (unnormalised, edges of length 2).
fn icosahedron() -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let phi = f32::midpoint(1.0, 5f32.sqrt());
    let mut verts = Vec::new();
    for (a, b) in [(1.0, phi), (-1.0, phi), (1.0, -phi), (-1.0, -phi)] {
        verts.extend([[0.0, a, b], [a, b, 0.0], [b, 0.0, a]]);
    }
    let edge = |p: [f32; 3], q: [f32; 3]| {
        let d = sub(p, q);
        (dot(d, d) - 4.0).abs() < 1e-3
    };
    let mut faces = Vec::new();
    for (i, &p) in verts.iter().enumerate() {
        for (j, &q) in verts.iter().enumerate().skip(i + 1) {
            for (k, &r) in verts.iter().enumerate().skip(j + 1) {
                if edge(p, q) && edge(q, r) && edge(p, r) {
                    faces.push([ix(i), ix(j), ix(k)]);
                }
            }
        }
    }
    (verts, faces)
}

/// Each face of `verts` and `faces` cut in four at its edges' middles, shared between faces.
fn subdivide(verts: &[[f32; 3]], faces: &[[u32; 3]]) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let mut out = verts.iter().copied().map(unit).collect::<Vec<_>>();
    let mut middles: Vec<((u32, u32), u32)> = Vec::new();
    let mut middle = |a: u32, b: u32, out: &mut Vec<[f32; 3]>| {
        let key = (a.min(b), a.max(b));
        if let Some(&(_, m)) = middles.iter().find(|(k, _)| *k == key) {
            return m;
        }
        let p = |i: u32| {
            out.get(usize::try_from(i).unwrap_or(usize::MAX))
                .copied()
                .unwrap_or_default()
        };
        let (pa, pb) = (p(a), p(b));
        out.push(unit([0, 1, 2].map(|k| f32::midpoint(pa[k], pb[k]))));
        let m = ix(out.len() - 1);
        middles.push((key, m));
        m
    };
    let mut cut = Vec::new();
    for &[a, b, c] in faces {
        let ab = middle(a, b, &mut out);
        let bc = middle(b, c, &mut out);
        let ca = middle(c, a, &mut out);
        cut.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
    }
    (out, cut)
}

/// How a prism's sides shade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideShading {
    /// Every side flat, with its own facet normal.
    Faceted,
    /// The sides share averaged normals, as a round column's do.
    Smooth,
}

/// The `[across, up]` corners of a round section of radius `r` for [`Solid::sweep`], the first
/// one `turn` sides round from `across`.
#[must_use]
pub fn circle(r: f32, sides: usize, turn: f32) -> Vec<[f32; 2]> {
    let step = std::f32::consts::TAU / sides as f32;
    (0..sides)
        .map(|k| {
            let (sin, cos) = (step * (k as f32 + turn)).sin_cos();
            [r * cos, r * sin]
        })
        .collect()
}

/// Whether a [`Solid::sweep`] path has two ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    /// Two ends, both capped.
    Open,
    /// The last point joins the first.
    Closed,
}

/// The round section of a [`Solid::revolve`]: `sides` corners about an axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    /// The axis it is spun about.
    pub axis: Axis,
    /// A point on the axis, from which stations are measured.
    pub centre: [f32; 3],
    /// The radii in metres: along `x` then the other axis, or `z` then `y` about `x`.
    pub radii: [f32; 2],
    /// The corners round it.
    pub sides: usize,
    /// How far round the first corner stands from the first radius, in sides.
    pub turn: f32,
}

impl Round {
    /// The corners `along` metres from the centre, at `share` of the radii.
    #[must_use]
    pub fn ring(&self, along: f32, share: f32) -> Vec<[f32; 3]> {
        let step = std::f32::consts::TAU / self.sides as f32;
        let [cx, cy, cz] = self.centre;
        (0..self.sides)
            .map(|k| {
                let (sin, cos) = (step * (k as f32 + self.turn)).sin_cos();
                let (u, v) = (share * self.radii[0] * cos, share * self.radii[1] * sin);
                match self.axis {
                    Axis::X => [cx + along, cy + v, cz + u],
                    Axis::Y => [cx + u, cy + along, cz + v],
                    Axis::Z => [cx + u, cy + v, cz + along],
                }
            })
            .collect()
    }
}

/// Whether a prism has a floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BottomCap {
    /// No floor: the solid is open underneath.
    Open,
    /// A flat floor.
    Capped,
}

/// Which ends of an extrusion receive a flat cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caps {
    /// Neither end: the extrusion is an open tube of side walls.
    Neither,
    /// Both ends: the extrusion is closed and outward-wound.
    Both,
    /// Only the start end (`span.start`): open at the end.
    Start,
    /// Only the end end (`span.end`): open at the start.
    End,
}

/// Why a [`Solid::extrude`] could not be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtrudeError {
    /// The span was not finite and ordered `start < end`, or was too short in `f32` for its
    /// side walls to keep nonzero area.
    BadSpan,
    /// The profile was degenerate or could not be triangulated.
    DegenerateProfile,
}

impl std::fmt::Display for ExtrudeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadSpan => write!(
                f,
                "extrusion span is not finite and ordered, or too short for its side walls"
            ),
            Self::DegenerateProfile => {
                write!(
                    f,
                    "extrusion profile is degenerate or could not be triangulated"
                )
            }
        }
    }
}

impl std::error::Error for ExtrudeError {}

/// Why a [`Solid::loft`] or [`Solid::sweep`] could not be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoftError {
    /// Fewer than two rings were given.
    TooFewRings,
    /// The rings do not all have the same corner count.
    RingSizesDiffer,
    /// A ring has fewer than three corners.
    TooFewPoints,
    /// A corner coordinate is NaN or infinite.
    NonFinite,
    /// A swept path repeats a point or doubles back on itself.
    NoDirection,
}

impl std::fmt::Display for LoftError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooFewRings => write!(f, "a loft needs at least two rings"),
            Self::RingSizesDiffer => write!(f, "loft rings have different corner counts"),
            Self::TooFewPoints => write!(f, "a loft ring needs at least three corners"),
            Self::NonFinite => write!(f, "loft corner coordinates must be finite"),
            Self::NoDirection => write!(f, "a swept path repeats a point or doubles back"),
        }
    }
}

impl std::error::Error for LoftError {}

/// The horizontal axis a [`Solid::sloped_slab`]'s span runs along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlopeAxis {
    /// The span runs along `x`; `across` is `z`.
    X,
    /// The span runs along `z`; `across` is `x`.
    Z,
}

/// A prism or pyramid about `+y`: its side count, taper, phase and shading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrismSpec {
    /// The side count, at least 3.
    pub sides: usize,
    /// The top ring's radius; zero or less meets in an apex.
    pub top_radius: f32,
    /// The first corner's angle from `+x`, in radians.
    pub phase_radians: f32,
    /// How the sides shade.
    pub side_shading: SideShading,
    /// Whether it has a floor.
    pub bottom_cap: BottomCap,
}

/// A prism or pyramid from `spec`.
///
/// It runs from `y = 0` (radius 1) to `y = 1` (radius [`PrismSpec::top_radius`]; zero or less
/// meets in an apex), its first corner [`PrismSpec::phase_radians`] from `+x`. Its caps are
/// flat, and it has a floor only when [`PrismSpec::bottom_cap`] is [`BottomCap::Capped`].
#[must_use]
pub fn prism(spec: PrismSpec) -> Solid {
    let PrismSpec {
        sides,
        top_radius: top,
        phase_radians: phase,
        side_shading,
        bottom_cap,
    } = spec;
    let n = sides.max(3);
    let round = side_shading == SideShading::Smooth;
    let ring = |y: f32, r: f32| {
        (0..n).map(move |k| {
            let a = phase + std::f32::consts::TAU * k as f32 / n as f32;
            [r * a.cos(), y, r * a.sin()]
        })
    };
    let mut verts: Vec<[f32; 3]> = ring(0.0, 1.0).collect();
    let mut faces = Vec::new();
    let un = ix(n);
    if top > 0.0 {
        verts.extend(ring(1.0, top));
        for k in 0..un {
            let k1 = (k + 1) % un;
            faces.push(Face {
                v: [k, k1, un + k1],
                smooth: round,
            });
            faces.push(Face {
                v: [k, un + k1, un + k],
                smooth: round,
            });
        }
        for k in 1..un - 1 {
            faces.push(Face {
                v: [un, un + k, un + k + 1],
                smooth: false,
            });
        }
    } else {
        verts.push([0.0, 1.0, 0.0]);
        for k in 0..un {
            faces.push(Face {
                v: [k, (k + 1) % un, un],
                smooth: round,
            });
        }
    }
    if bottom_cap == BottomCap::Capped {
        for k in 1..un - 1 {
            faces.push(Face {
                v: [0, k, k + 1],
                smooth: false,
            });
        }
    }
    Solid { verts, faces }.outward()
}

/// A tube of `sides` round sides through `rings` (a centre and a radius each, bottom first,
/// each ring level), capped at the top, open at the bottom.
#[must_use]
pub fn tube(rings: &[([f32; 3], f32)], sides: usize, phase: f32) -> Solid {
    let n = sides.max(3);
    let un = ix(n);
    let mut verts = Vec::new();
    for &(c, r) in rings {
        for k in 0..n {
            let a = phase + std::f32::consts::TAU * k as f32 / n as f32;
            verts.push([c[0] + r * a.cos(), c[1], c[2] + r * a.sin()]);
        }
    }
    let mut faces = Vec::new();
    for s in 0..ix(rings.len()).saturating_sub(1) {
        let (lo, hi) = (s * un, (s + 1) * un);
        for k in 0..un {
            let k1 = (k + 1) % un;
            // Wound outward: counter-clockwise seen from outside, as `prism`'s sides.
            faces.push(Face {
                v: [lo + k, hi + k1, lo + k1],
                smooth: true,
            });
            faces.push(Face {
                v: [lo + k, hi + k, hi + k1],
                smooth: true,
            });
        }
    }
    if let Some(top) = ix(rings.len()).checked_sub(1).map(|s| s * un) {
        for k in 1..un - 1 {
            faces.push(Face {
                v: [top, top + k + 1, top + k],
                smooth: false,
            });
        }
    }
    let mut solid = Solid { verts, faces };
    // Rings march up `+y`; wind every side outward from its own ring's axis.
    for f in &mut solid.faces {
        let c = f.v.map(|i| {
            solid
                .verts
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .copied()
                .unwrap_or_default()
        });
        let ring = usize::try_from(f.v[0] / un).unwrap_or(0);
        let axis = rings.get(ring).map_or([0.0; 3], |r| r.0);
        let centre = [0, 1, 2].map(|a| (c[0][a] + c[1][a] + c[2][a]) / 3.0);
        let out = if f.smooth {
            [centre[0] - axis[0], 0.0, centre[2] - axis[2]]
        } else {
            [0.0, 1.0, 0.0]
        };
        if dot(facet(c), out) < 0.0 {
            f.v.swap(1, 2);
        }
    }
    solid
}

/// A flat leaf seen from both sides: the strip between `left` and `right` (each from base to
/// tip; a shared last point makes a pointed tip), each quad two triangles a side.
#[must_use]
pub fn strip(left: &[[f32; 3]], right: &[[f32; 3]]) -> Solid {
    let mut verts = Vec::new();
    let mut faces = Vec::new();
    let mut push = |v: [[f32; 3]; 3]| {
        let base = ix(verts.len());
        verts.extend(v);
        faces.push(Face {
            v: [base, base + 1, base + 2],
            smooth: false,
        });
        faces.push(Face {
            v: [base, base + 2, base + 1],
            smooth: false,
        });
    };
    for (l, r) in left.windows(2).zip(right.windows(2)) {
        let ([l0, l1], [r0, r1]) = (l, r) else {
            continue;
        };
        push([*l0, *r0, *r1]);
        if dot(sub(*l1, *r1), sub(*l1, *r1)) > 1e-12 {
            push([*l0, *r1, *l1]);
        }
    }
    Solid { verts, faces }
}

/// A closed faceted `sides`-gon bar of radius `r` from `a` to `b`, both ends capped.
///
/// `sides` below 3 is read as 3. Ends closer than `1e-6` metres, a non-positive or non-finite
/// radius, or a non-finite end gives an empty solid.
#[must_use]
pub fn rod(a: [f32; 3], b: [f32; 3], r: f32, sides: usize) -> Solid {
    let delta = sub(b, a);
    let finite = a.iter().chain(b.iter()).all(|v| v.is_finite()) && r.is_finite();
    if !finite || dot(delta, delta) < 1e-12 || r <= 0.0 {
        return Solid::default();
    }
    let w = unit(delta);
    let up = if dot(w, [0.0, 1.0, 0.0]).abs() > 1.0f32.to_radians().cos() {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(w, up));
    let v = cross(w, u);
    let n = sides.max(3);
    let ring = |centre: [f32; 3]| -> Vec<[f32; 3]> {
        (0..n)
            .map(|k| {
                let t = std::f32::consts::TAU * k as f32 / n as f32;
                let (sin, cos) = t.sin_cos();
                [
                    centre[0] + r * (cos * u[0] + sin * v[0]),
                    centre[1] + r * (cos * u[1] + sin * v[1]),
                    centre[2] + r * (cos * u[2] + sin * v[2]),
                ]
            })
            .collect()
    };
    Solid::loft(&[ring(a), ring(b)], Caps::Both, SideShading::Faceted).unwrap_or_default()
}

/// The sides of a [`taper_box`], each its own solid so a caller can colour them apart.
///
/// In order `-x`, `+x`, `-z`, `+z`, top and floor. A side whose top edge closes to a point is a triangle; a top
/// that closes to a line or point is empty.
pub type TaperSides = [Solid; 6];

/// The unit box from the origin to `(1, 1, 1)` with its top edges pulled in.
///
/// `insets` are the shares of the width (`-x`, `+x`) and length (`-z`, `+z`) each side's top edge moves inward,
/// each pair summing to at most 1. Zero insets make a cuboid, `[0, 0, 0.5, 0.5]` a gable along
/// `x`, all `0.5` a pyramid, `[0, 0, 1, 0]` a shed rising to `+z`. Every face is flat and wound
/// outward; the floor is drawn only when `floor`.
#[must_use]
pub fn taper_sides(insets: [f32; 4], floor: bool) -> TaperSides {
    let [mut ax, mut bx, mut az, mut bz] = insets.map(|i| i.clamp(0.0, 1.0));
    if ax + bx > 1.0 {
        let k = ax + bx;
        (ax, bx) = (ax / k, bx / k);
    }
    if az + bz > 1.0 {
        let k = az + bz;
        (az, bz) = (az / k, bz / k);
    }
    let (x0, x1, z0, z1) = (ax, 1.0 - bx, az, 1.0 - bz);
    let b = |x: f32, z: f32| [x, 0.0, z];
    let t = |x: f32, z: f32| [x, 1.0, z];
    let sides = [
        (
            [b(0.0, 0.0), b(0.0, 1.0), t(x0, z1), t(x0, z0)],
            [-1.0, 0.0, 0.0],
        ),
        (
            [b(1.0, 0.0), b(1.0, 1.0), t(x1, z1), t(x1, z0)],
            [1.0, 0.0, 0.0],
        ),
        (
            [b(0.0, 0.0), b(1.0, 0.0), t(x1, z0), t(x0, z0)],
            [0.0, 0.0, -1.0],
        ),
        (
            [b(0.0, 1.0), b(1.0, 1.0), t(x1, z1), t(x0, z1)],
            [0.0, 0.0, 1.0],
        ),
        (
            [t(x0, z0), t(x1, z0), t(x1, z1), t(x0, z1)],
            [0.0, 1.0, 0.0],
        ),
        (
            [b(0.0, 0.0), b(1.0, 0.0), b(1.0, 1.0), b(0.0, 1.0)],
            [0.0, -1.0, 0.0],
        ),
    ];
    sides.map(|(q, out)| {
        if out[1] < 0.0 && !floor {
            Solid::default()
        } else {
            facing(&q, out)
        }
    })
}

/// [`taper_sides`] as one solid.
#[must_use]
pub fn taper_box(insets: [f32; 4], floor: bool) -> Solid {
    let mut out = Solid::default();
    for side in taper_sides(insets, floor) {
        out.append(side);
    }
    out
}

/// The flat polygon `ring` (convex, corners in order) as a fan of triangles facing `out`,
/// skipping triangles with no area.
#[must_use]
pub fn facing(ring: &[[f32; 3]], out: [f32; 3]) -> Solid {
    let mut s = Solid::default();
    let Some(&first) = ring.first() else {
        return s;
    };
    for w in ring.get(1..).unwrap_or_default().windows(2) {
        let &[p, q] = w else { continue };
        let mut tri = [first, p, q];
        let n = facet(tri);
        if dot(n, n) < 1e-12 {
            continue;
        }
        if dot(n, out) < 0.0 {
            tri.swap(1, 2);
        }
        let base = ix(s.verts.len());
        s.verts.extend(tri);
        s.faces.push(Face {
            v: [base, base + 1, base + 2],
            smooth: false,
        });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::ProfileError;

    /// Every directed edge appears once and its opposite once: the solid is closed.
    fn closed(s: &Solid) -> bool {
        let mut edges: Vec<(u32, u32)> = s
            .faces
            .iter()
            .flat_map(|f| [(f.v[0], f.v[1]), (f.v[1], f.v[2]), (f.v[2], f.v[0])])
            .collect();
        edges.sort_unstable();
        let unique = edges.windows(2).all(|w| w.first() != w.last());
        unique
            && edges
                .iter()
                .all(|&(a, b)| edges.binary_search(&(b, a)).is_ok())
    }

    /// The solid's signed volume (positive when wound outward).
    fn volume(s: &Solid) -> f32 {
        s.faces
            .iter()
            .map(|&f| {
                let [a, b, c] = s.corners(f);
                dot(a, cross(b, c)) / 6.0
            })
            .sum()
    }

    /// An asymmetric outline, so a swapped pair of axes moves a bound.
    const PLATE: [[f32; 2]; 4] = [[0.1, 0.2], [0.9, 0.3], [0.5, 0.4], [0.3, 0.8]];

    fn assert_plate(axis: Axis, lo: [f32; 3], hi: [f32; 3]) {
        let b = Box3::try_new([-1.0, 2.0, 3.0], [1.0, 6.0, 13.0]).unwrap();
        let s = Solid::plate(b, axis, &PLATE, [0.25, 0.75]).unwrap();
        assert!(closed(&s), "{axis:?} closed");
        assert!(volume(&s) > 0.0, "{axis:?} outward");
        let (got_lo, got_hi) = s.bounds();
        for a in 0..3 {
            assert!((got_lo[a] - lo[a]).abs() < 1e-5, "{axis:?} {got_lo:?}");
            assert!((got_hi[a] - hi[a]).abs() < 1e-5, "{axis:?} {got_hi:?}");
        }
    }

    #[test]
    fn a_plate_about_x_reads_its_outline_as_y_z() {
        assert_plate(Axis::X, [-0.5, 2.4, 5.0], [0.5, 5.6, 11.0]);
    }

    #[test]
    fn a_plate_about_y_reads_its_outline_as_x_z() {
        assert_plate(Axis::Y, [-0.8, 3.0, 5.0], [0.8, 5.0, 11.0]);
    }

    #[test]
    fn a_plate_about_z_reads_its_outline_as_x_y() {
        assert_plate(Axis::Z, [-0.8, 2.8, 5.5], [0.8, 5.2, 10.5]);
    }

    #[test]
    fn a_plate_with_a_bad_outline_or_span_is_none() {
        let b = Box3::unit();
        assert!(Solid::plate(b, Axis::X, &PLATE[..2], [0.25, 0.75]).is_none());
        assert!(Solid::plate(b, Axis::X, &PLATE, [0.75, 0.25]).is_none());
        assert!(Solid::plate(b, Axis::X, &PLATE, [0.5, 0.5]).is_none());
    }

    #[test]
    fn balls_are_closed_outward_and_cost_their_tier() {
        for tier in BallTier::ALL {
            let b = ball(tier);
            assert_eq!(b.tris(), tier.tris(), "{tier:?}");
            assert!(closed(&b), "{tier:?} closed");
            assert!(volume(&b) > 0.0, "{tier:?} outward");
        }
    }

    #[test]
    fn prisms_and_pyramids_are_closed_and_outward() {
        for sides in [3, 4, 6, 8] {
            for top in [0.0, 0.6] {
                let p = prism(PrismSpec {
                    sides,
                    top_radius: top,
                    phase_radians: 0.3,
                    side_shading: SideShading::Smooth,
                    bottom_cap: BottomCap::Capped,
                });
                assert!(closed(&p), "{sides} {top} closed");
                assert!(volume(&p) > 0.0, "{sides} {top} outward");
            }
        }
    }

    /// A reflection mirrors the corners, reverses each face once and keeps its smooth flag, so
    /// the outward winding survives and reflecting twice restores the solid.
    #[test]
    fn reflection_reverses_winding_once_and_keeps_smooth_flags() {
        let solid = prism(PrismSpec {
            sides: 5,
            top_radius: 0.4,
            phase_radians: 0.3,
            side_shading: SideShading::Smooth,
            bottom_cap: BottomCap::Capped,
        });
        assert!(solid.faces.iter().any(|f| f.smooth), "smooth sides");
        assert!(solid.faces.iter().any(|f| !f.smooth), "flat caps");
        let mirrored = solid.clone().reflect(Axis::X);
        assert_eq!(
            mirrored.verts,
            solid
                .verts
                .iter()
                .map(|[x, y, z]| [-x, *y, *z])
                .collect::<Vec<_>>()
        );
        assert_eq!(mirrored.faces.len(), solid.faces.len());
        for (got, want) in mirrored.faces.iter().zip(&solid.faces) {
            assert_eq!(got.v, [want.v[0], want.v[2], want.v[1]]);
            assert_eq!(got.smooth, want.smooth);
        }
        assert!(closed(&mirrored), "still closed");
        assert!(volume(&mirrored) > 0.0, "still wound outward");
        assert_eq!(mirrored.reflect(Axis::X), solid, "twice is the original");
    }

    #[test]
    fn a_capped_tube_is_wound_outward() {
        let t = tube(
            &[
                ([0.0; 3], 1.0),
                ([0.2, 1.0, 0.0], 0.8),
                ([0.4, 2.0, 0.0], 0.6),
            ],
            6,
            0.0,
        );
        assert_eq!(t.tris(), 2 * 6 * 2 + 4, "two bands and a top cap");
        // Open at the floor, the rest wound outward: the volume over the origin stays positive.
        let floor_free = volume(&t);
        assert!(
            floor_free > 0.0,
            "sides and cap wound outward: {floor_free}"
        );
    }

    #[test]
    fn taper_boxes_are_closed_outward_and_drop_closed_edges() {
        for (insets, tris) in [
            ([0.0; 4], 12),
            ([0.0, 0.0, 0.5, 0.5], 8),
            ([0.5; 4], 6),
            ([0.0, 0.0, 1.0, 0.0], 8),
            ([0.3, 0.3, 0.5, 0.5], 8),
        ] {
            let t = taper_box(insets, true);
            assert_eq!(t.tris(), tris, "{insets:?}");
            assert!(volume(&t) > 0.0, "{insets:?} outward");
            let (lo, hi) = t.bounds();
            assert_eq!(
                (lo, hi),
                ([0.0; 3], [1.0; 3]),
                "{insets:?} fills the unit box"
            );
        }
        assert_eq!(taper_box([0.0; 4], false).tris(), 10, "no floor");
    }

    #[test]
    fn fit_fills_the_box() {
        let b = ball(BallTier::Ico).fit([1.0, 2.0, 3.0], [2.0, 5.0, 4.0]);
        let (lo, hi) = b.bounds();
        for a in 0..3 {
            assert!((lo[a] - [1.0, 2.0, 3.0][a]).abs() < 1e-5, "lo {a}");
            assert!((hi[a] - [2.0, 5.0, 4.0][a]).abs() < 1e-5, "hi {a}");
        }
    }

    fn assert_closed_outward(s: &Solid, label: &str) {
        assert!(closed(s), "{label} is closed");
        let signed = volume(s);
        assert!(
            signed.is_finite() && signed > 0.0,
            "{label} is outward: volume {signed}"
        );
    }

    fn assert_transforms_keep_closed_outward(s: &Solid, label: &str) {
        assert_closed_outward(s, label);
        let fit = Box3::from_min_max([-1.0, 0.5, -2.0], [3.0, 4.5, 2.0]).expect("a valid box");
        let cases = [
            ("translate", s.clone().translate([2.0, -3.0, 4.0])),
            ("at", s.clone().at([4.0, 1.0, -5.0])),
            ("scale", s.clone().scale([2.0, 0.5, 1.5])),
            ("fit_box", s.clone().fit_box(fit)),
            ("yaw_deg", s.clone().yaw_deg(37.0)),
            ("rotate_x", s.clone().rotate_deg(Axis::X, 23.0)),
            ("rotate_y", s.clone().rotate_deg(Axis::Y, -41.0)),
            ("rotate_z", s.clone().rotate_deg(Axis::Z, 67.0)),
            ("apply", s.clone().apply(Frame::yaw_deg(31.0))),
            ("apply_reflected", s.clone().apply(Frame::mirror(Axis::X))),
            ("mirror_x", s.clone().mirror(Axis::X)),
            ("mirror_y", s.clone().mirror(Axis::Y)),
            ("mirror_z", s.clone().mirror(Axis::Z)),
        ];
        for (name, transformed) in cases {
            assert_closed_outward(&transformed, &format!("{label} {name}"));
        }
    }

    #[test]
    fn closed_constructors_stay_closed_outward_through_transforms() {
        let rect = Profile::rect(2.0, 1.5).expect("a valid rectangle");
        let u = Profile::u_channel(3.0, 3.0, 0.75, 0.5).expect("a valid channel");
        let arch = Profile::arch(2.5, 3.0, 1.2, 8).expect("a valid arch");
        let solids = [
            ("cuboid", Solid::cuboid(2.0, 3.0, 4.0)),
            (
                "box_",
                Solid::box_(
                    Box3::from_min_max([-1.0, 0.0, -2.0], [1.0, 2.5, 3.0]).expect("a valid box"),
                ),
            ),
            ("cylinder", Solid::cylinder(1.0, 2.0, 12)),
            ("frustum", Solid::cone(1.0, 0.5, 2.0, 12)),
            ("cone", Solid::cone(1.0, 0.0, 2.0, 12)),
            (
                "rect X",
                Solid::extrude(&rect, Axis::X, 0.0..2.0, Caps::Both).expect("extruded"),
            ),
            (
                "rect Y",
                Solid::extrude(&rect, Axis::Y, -1.0..1.0, Caps::Both).expect("extruded"),
            ),
            (
                "rect Z",
                Solid::extrude(&rect, Axis::Z, 0.0..2.0, Caps::Both).expect("extruded"),
            ),
            (
                "u X",
                Solid::extrude(&u, Axis::X, 0.0..2.0, Caps::Both).expect("extruded"),
            ),
            (
                "u Y",
                Solid::extrude(&u, Axis::Y, 0.0..2.0, Caps::Both).expect("extruded"),
            ),
            (
                "u Z",
                Solid::extrude(&u, Axis::Z, 0.0..2.0, Caps::Both).expect("extruded"),
            ),
            (
                "arch Z",
                Solid::extrude(&arch, Axis::Z, 0.0..2.0, Caps::Both).expect("extruded"),
            ),
            (
                "beam",
                Solid::beam([0.0, 0.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0], 0.25),
            ),
            (
                "sloped X",
                Solid::sloped_slab(SlopeAxis::X, [5.0, 1.0], [4.0, 2.0], [1.0, 3.0], 0.5),
            ),
            (
                "sloped Z",
                Solid::sloped_slab(SlopeAxis::Z, [5.0, 1.0], [4.0, 2.0], [1.0, 3.0], 0.5),
            ),
            (
                "arch opening",
                Solid::arch_opening(4.0, 3.0, 2.0, 2.4, 1.4, 0.5, 8).expect("a portal wall"),
            ),
            (
                "channel",
                Solid::channel(3.0, 3.0, 0.5, 0.4, 2.0).expect("a channel solid"),
            ),
        ];
        for (name, solid) in &solids {
            assert_transforms_keep_closed_outward(solid, name);
        }
    }

    #[test]
    fn closed_constructor_volumes_match_their_dimensions() {
        let cuboid = Solid::cuboid(2.0, 3.0, 4.0);
        assert!((volume(&cuboid) - 24.0).abs() < 1e-4, "cuboid volume");
        let (lo, hi) = cuboid.bounds();
        assert_eq!(
            (lo, hi),
            ([-1.0, 0.0, -2.0], [1.0, 3.0, 2.0]),
            "cuboid bounds"
        );

        let box_ =
            Solid::box_(Box3::from_min_max([1.0, 2.0, 3.0], [3.0, 5.0, 7.0]).expect("a valid box"));
        assert!((volume(&box_) - 24.0).abs() < 1e-4, "box volume");
        assert_eq!(
            (box_.bounds_box().min(), box_.bounds_box().max()),
            ([1.0, 2.0, 3.0], [3.0, 5.0, 7.0]),
            "box fits its bounds"
        );

        let cyl = Solid::cylinder(2.0, 3.0, 96);
        let want_cyl = std::f32::consts::PI * 4.0 * 3.0;
        assert!(
            (volume(&cyl) - want_cyl).abs() < 5e-2,
            "cylinder volume {} vs {want_cyl}",
            volume(&cyl)
        );
        let frustum = Solid::cone(2.0, 1.0, 3.0, 96);
        let want_frustum = std::f32::consts::PI * 3.0 / 3.0 * 7.0;
        assert!(
            (volume(&frustum) - want_frustum).abs() < 5e-2,
            "frustum volume {} vs {want_frustum}",
            volume(&frustum)
        );
        let cone = Solid::cone(2.0, 0.0, 3.0, 96);
        let want_cone = std::f32::consts::PI * 4.0;
        assert!(
            (volume(&cone) - want_cone).abs() < 5e-2,
            "cone volume {} vs {want_cone}",
            volume(&cone)
        );

        let rect = Profile::rect(2.0, 1.5).expect("a valid rectangle");
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            let prism = Solid::extrude(&rect, axis, -1.0..2.0, Caps::Both).expect("extruded");
            assert!(
                (volume(&prism) - 9.0).abs() < 1e-4,
                "{axis:?} prism volume {}",
                volume(&prism)
            );
        }
        let u = Profile::u_channel(3.0, 3.0, 1.0, 1.0).expect("a valid channel");
        let u_extrude =
            Solid::extrude(&u, Axis::Z, 0.0..2.0, Caps::Both).expect("extruded channel");
        assert!(
            (volume(&u_extrude) - 14.0).abs() < 1e-4,
            "U extrusion volume {}",
            volume(&u_extrude)
        );
        let arch = Profile::arch(2.0, 3.0, 1.0, 16).expect("a valid arch");
        let arch_extrude =
            Solid::extrude(&arch, Axis::Z, 0.0..2.0, Caps::Both).expect("extruded arch");
        assert!(
            (volume(&arch_extrude) - arch.area() * 2.0).abs() < 1e-4,
            "arch extrusion volume {}",
            volume(&arch_extrude)
        );

        let beam = Solid::beam([0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.5);
        assert!(
            (volume(&beam) - 2.0).abs() < 1e-4,
            "beam volume {}",
            volume(&beam)
        );
        for axis in [SlopeAxis::X, SlopeAxis::Z] {
            let slab = Solid::sloped_slab(axis, [5.0, 1.0], [4.0, 2.0], [1.0, 3.0], 0.5);
            assert!(
                (volume(&slab) - 4.0).abs() < 1e-4,
                "{axis:?} slab volume {}",
                volume(&slab)
            );
        }

        let opening = Solid::arch_opening(4.0, 3.0, 2.0, 2.4, 1.4, 0.5, 16).expect("a portal wall");
        let wall_box = 4.0 * 3.0 * 0.5;
        assert!(
            volume(&opening) > 0.0 && volume(&opening) < wall_box,
            "concave opening volume {} below solid wall {wall_box}",
            volume(&opening)
        );
        let channel = Solid::channel(3.0, 3.0, 1.0, 1.0, 2.0).expect("a channel solid");
        assert!(
            (volume(&channel) - 14.0).abs() < 1e-4,
            "channel volume {}",
            volume(&channel)
        );
    }

    #[test]
    fn extrusion_caps_control_closedness_and_triangle_count() {
        let u = Profile::u_channel(3.0, 3.0, 1.0, 1.0).expect("a valid channel");
        let n = u.points().len();
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            let both = Solid::extrude(&u, axis, 0.0..2.0, Caps::Both).expect("extruded both ends");
            assert_eq!(both.faces.len(), 4 * n - 4, "{axis:?} both cap faces");
            assert_closed_outward(&both, &format!("{axis:?} both"));

            let neither =
                Solid::extrude(&u, axis, 0.0..2.0, Caps::Neither).expect("extruded sides");
            assert_eq!(neither.faces.len(), 2 * n, "{axis:?} side faces");
            assert!(!closed(&neither), "{axis:?} neither cap is open");

            let start = Solid::extrude(&u, axis, 0.0..2.0, Caps::Start).expect("extruded start");
            assert_eq!(start.faces.len(), 3 * n - 2, "{axis:?} start cap faces");
            assert!(!closed(&start), "{axis:?} start cap leaves the end open");

            let end = Solid::extrude(&u, axis, 0.0..2.0, Caps::End).expect("extruded end");
            assert_eq!(end.faces.len(), 3 * n - 2, "{axis:?} end cap faces");
            assert!(!closed(&end), "{axis:?} end cap leaves the start open");
        }
    }

    #[test]
    fn extrusion_rejects_bad_spans_and_degenerate_profiles() {
        let rect = Profile::rect(2.0, 1.0).expect("a valid rectangle");
        for span in [
            0.0..0.0,
            2.0..1.0,
            f32::NAN..1.0,
            0.0..f32::INFINITY,
            0.0..1e-30,
        ] {
            let label = format!("span {span:?}");
            assert_eq!(
                Solid::extrude(&rect, Axis::Z, span, Caps::Both),
                Err(ExtrudeError::BadSpan),
                "{label}"
            );
        }
        let awkward = Profile::poly(&[[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [0.0, 2.0], [0.0, 3.0]])
            .expect("a profile can have signed area yet fail ear-clipping");
        assert_eq!(awkward.triangles(), Err(ProfileError::Untriangulable));
        assert_eq!(
            Solid::extrude(&awkward, Axis::Z, 0.0..1.0, Caps::Both),
            Err(ExtrudeError::DegenerateProfile)
        );
        assert_eq!(
            Solid::arch_opening(4.0, 3.0, 2.0, 2.4, 1.4, 0.0, 8),
            Err(ExtrudeError::BadSpan)
        );
        assert_eq!(
            Solid::arch_opening(4.0, 3.0, 4.0, 2.4, 1.4, 0.5, 8),
            Err(ExtrudeError::DegenerateProfile)
        );
        assert_eq!(
            Solid::channel(3.0, 3.0, 2.0, 1.0, 2.0),
            Err(ExtrudeError::DegenerateProfile)
        );
    }

    #[test]
    fn fluent_transforms_place_and_mirror_solids() {
        let base = Solid::cuboid(2.0, 4.0, 6.0);
        let moved = base.clone().at([10.0, 5.0, 20.0]);
        let b = moved.bounds_box();
        assert!(
            (b.center()[0] - 10.0).abs() < 1e-5
                && (b.min()[1] - 5.0).abs() < 1e-5
                && (b.center()[2] - 20.0).abs() < 1e-5,
            "at places the bottom centre: {:?}..{:?}",
            b.min(),
            b.max()
        );
        let fit = Box3::from_min_max([-3.0, 1.0, -2.0], [5.0, 4.0, 8.0]).expect("a valid box");
        let fitted = base.clone().fit_box(fit);
        let fb = fitted.bounds_box();
        assert_eq!(
            (fb.min(), fb.max()),
            (fit.min(), fit.max()),
            "fit_box fills the box"
        );
        let scaled = base.clone().scale([2.0, 0.5, 3.0]);
        assert!(
            (volume(&scaled) - volume(&base) * 3.0).abs() < 1e-4,
            "positive scaling multiplies volume"
        );
        let rotated = base.clone().rotate_deg(Axis::Y, 90.0);
        let rb = rotated.bounds_box();
        assert!(
            (rb.width() - 6.0).abs() < 1e-4 && (rb.length() - 2.0).abs() < 1e-4,
            "yaw swaps width and length: {:?}",
            rb.size()
        );
        let mirrored = base.clone().mirror(Axis::X);
        assert_eq!(mirrored, base.clone().reflect(Axis::X), "mirror mirrors");
        assert_eq!(mirrored.mirror(Axis::X), base, "mirror twice restores");
        assert_eq!(
            base.clone().apply(Frame::mirror(Axis::Z)),
            base.clone().mirror(Axis::Z),
            "reflected frame mirrors once"
        );
        let reflected_scale = base.scale([-1.0, 1.0, 1.0]);
        assert!(
            closed(&reflected_scale) && volume(&reflected_scale) > 0.0,
            "negative scaling keeps outward winding"
        );
        let empty = Solid::default().bounds_box();
        assert_eq!(empty.min(), [0.0; 3], "empty solid box");
        assert_eq!(empty.max(), [0.0; 3], "empty solid box");
    }

    fn assert_model_closed(solid: &Solid) {
        let mut model = crate::model::Model::new();
        model.add(solid.clone(), [100, 120, 140], crate::model::Look::Flat);
        crate::parts::assert_closed(&model);
    }

    fn square_ring(z: f32) -> Vec<[f32; 3]> {
        vec![[-1.0, 0.0, z], [1.0, 0.0, z], [1.0, 2.0, z], [-1.0, 2.0, z]]
    }

    fn hex_ring(z: f32) -> Vec<[f32; 3]> {
        (0..6)
            .map(|k| {
                let t = std::f32::consts::TAU * k as f32 / 6.0;
                [t.cos(), 1.0 + t.sin(), z]
            })
            .collect()
    }

    fn finite_normals(solid: &Solid) -> bool {
        solid.faces.iter().all(|face| {
            let n = unit(facet(solid.corners(*face)));
            n.iter().all(|v| v.is_finite())
        })
    }

    #[test]
    fn revolved_solids_close_outward_about_each_axis() {
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            let round = Round {
                axis,
                centre: [1.0, 2.0, 3.0],
                radii: [0.5, 0.7],
                sides: 7,
                turn: 0.5,
            };
            for shading in [SideShading::Faceted, SideShading::Smooth] {
                for (label, stations) in [
                    ("capped", [[0.0, 1.0], [0.5, 0.5], [1.0, 1.0]]),
                    ("poled", [[0.0, 0.0], [0.5, 1.0], [1.0, 0.0]]),
                    ("downward", [[1.0, 1.0], [0.5, 0.5], [0.0, 0.0]]),
                ] {
                    let solid = Solid::revolve(round, &stations, Caps::Both, shading)
                        .expect("a revolved solid");
                    let label = format!("{label} {axis:?} {shading:?}");
                    assert!(closed(&solid), "{label} is closed");
                    assert_model_closed(&solid);
                    assert!(volume(&solid) > 0.0, "{label} is outward");
                    assert!(finite_normals(&solid), "{label} normals are finite");
                }
            }
        }
    }

    #[test]
    fn two_sided_doubles_a_smooth_tube_and_negates_the_copys_normals() {
        let tube = Solid::loft(
            &[hex_ring(0.0), hex_ring(2.0)],
            Caps::Neither,
            SideShading::Smooth,
        )
        .expect("a tube");
        let both = tube.clone().two_sided();
        assert_eq!(both.tris(), 2 * tube.tris());
        assert_eq!(both.verts.len(), 2 * tube.verts.len());
        let normals = |solid: Solid| {
            let mut model = crate::model::Model::new();
            model.add(solid, [100, 120, 140], crate::model::Look::Gouraud);
            model
                .finish_with([1.0; 3], crate::model::FitMode::Exact)
                .corner_normals
        };
        let (one, two) = (normals(tube), normals(both));
        let smooth = |[a, b, _]: &[[f32; 3]; 3]| a.map(f32::to_bits) != b.map(f32::to_bits);
        assert!(one.iter().all(smooth), "the tube shades smooth");
        let (front, back) = two.split_at(one.len());
        assert_eq!(front, one, "the first side keeps its normals");
        for (&[a, b, c], &reversed) in front.iter().zip(back) {
            assert_eq!(reversed, [a, c, b].map(|n| n.map(|v| -v)));
        }
    }

    #[test]
    fn a_smooth_pole_has_one_normal() {
        let round = Round {
            axis: Axis::Y,
            centre: [0.0; 3],
            radii: [1.0; 2],
            sides: 8,
            turn: 0.0,
        };
        let solid = Solid::revolve(
            round,
            &[[0.0, 1.0], [1.0, 0.6], [2.0, 0.0]],
            Caps::Both,
            SideShading::Smooth,
        )
        .expect("a domed solid");
        let mut model = crate::model::Model::new();
        model.add(solid, [100, 120, 140], crate::model::Look::Gouraud);
        let mesh = model.finish([2.0, 2.0, 2.0]);
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t)
            .map(|p| p[1])
            .fold(f32::MIN, f32::max);
        let normals: Vec<_> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_normals)
            .flat_map(|((t, _), n)| t.iter().zip(n))
            .filter(|(p, _)| (p[1] - top).abs() < 1e-5)
            .map(|(_, n)| *n)
            .collect();
        assert_eq!(normals.len(), 8, "one corner of each tip triangle");
        assert!(
            normals.iter().all(|n| Some(n) == normals.first()),
            "the tip shades as one point: {normals:?}"
        );
    }

    #[test]
    fn a_half_turn_puts_a_flat_side_on_the_axis() {
        let round = Round {
            axis: Axis::Y,
            centre: [0.0; 3],
            radii: [1.0; 2],
            sides: 4,
            turn: 0.5,
        };
        let ring = round.ring(0.0, 1.0);
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let want = [[half, half], [-half, half], [-half, -half], [half, -half]];
        assert!(
            ring.iter()
                .zip(want)
                .all(|(p, [x, z])| (p[0] - x).abs() < 1e-6 && (p[2] - z).abs() < 1e-6),
            "a square with its sides on the axes: {ring:?}"
        );
    }

    #[test]
    fn a_capped_box_loft_is_closed_outward_in_any_ring_order() {
        let base = vec![square_ring(0.0), square_ring(4.0)];
        let reversed_points: Vec<Vec<[f32; 3]>> = base
            .iter()
            .map(|ring| ring.iter().rev().copied().collect())
            .collect();
        let mut reversed_rings = base.clone();
        reversed_rings.reverse();
        for (label, input) in [
            ("given", base),
            ("reversed points", reversed_points),
            ("reversed rings", reversed_rings),
        ] {
            let solid = Solid::loft(&input, Caps::Both, SideShading::Faceted).expect("a box loft");
            assert!(closed(&solid), "{label} is closed");
            assert_model_closed(&solid);
            let signed = volume(&solid);
            assert!(signed > 0.0, "{label} is outward: {signed}");
            assert!((signed - 16.0).abs() < 1e-4, "{label} volume {signed}");
        }
    }

    /// A 12-point loop that leaves its plane, its scale varying.
    fn bent_loop() -> Vec<([f32; 3], f32)> {
        (0..12)
            .map(|k| {
                let (s, c) = (std::f32::consts::TAU * k as f32 / 12.0).sin_cos();
                ([c, s, 0.6 * s * c], 1.0 - 0.3 * s)
            })
            .collect()
    }

    const SLAT: [[f32; 2]; 4] = [[-0.2, -0.1], [0.2, -0.1], [0.2, 0.1], [-0.2, 0.1]];

    #[test]
    fn swept_loops_and_helices_close_outward() {
        let helix: Vec<_> = (0..20)
            .map(|k| {
                let (s, c) = (0.5 * k as f32).sin_cos();
                ([c, 0.2 * k as f32, s], 1.0)
            })
            .collect();
        for shading in [SideShading::Faceted, SideShading::Smooth] {
            for up in [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]] {
                for (label, path, ends) in [
                    ("loop", bent_loop(), Ends::Closed),
                    ("helix", helix.clone(), Ends::Open),
                ] {
                    let solid = Solid::sweep(&SLAT, &path, up, ends, shading).expect(label);
                    assert_model_closed(&solid);
                    assert!(volume(&solid) > 0.0, "{label} is outward");
                    assert!(finite_normals(&solid), "{label} normals are finite");
                }
            }
        }
    }

    #[test]
    fn a_swept_loop_winds_outward_from_a_clockwise_section() {
        let mut clockwise = SLAT;
        clockwise.reverse();
        let solid = Solid::sweep(
            &clockwise,
            &bent_loop(),
            [0.0, 0.0, 1.0],
            Ends::Closed,
            SideShading::Faceted,
        )
        .expect("a loop");
        assert_model_closed(&solid);
        assert!(volume(&solid) > 0.0, "a clockwise section is outward");
    }

    #[test]
    fn a_smooth_swept_loop_has_one_normal_at_each_seam_corner() {
        let solid = Solid::sweep(
            &circle(0.2, 6, 0.0),
            &bent_loop(),
            [0.0, 0.0, 1.0],
            Ends::Closed,
            SideShading::Smooth,
        )
        .expect("a loop");
        let mut model = crate::model::Model::new();
        model.add(solid, [100, 120, 140], crate::model::Look::Gouraud);
        let mesh = model.finish([2.0, 2.0, 2.0]);
        let corners: Vec<([f32; 3], [f32; 3])> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_normals)
            .flat_map(|((at, _), normals)| at.iter().copied().zip(normals.iter().copied()))
            .collect();
        assert_eq!(corners.len(), 12 * 6 * 2 * 3, "every corner has a normal");
        let bits = |v: [f32; 3]| v.map(f32::to_bits);
        for &(at, normal) in &corners {
            assert!(
                corners
                    .iter()
                    .all(|&(p, n)| bits(p) != bits(at) || bits(n) == bits(normal)),
                "one normal at {at:?}"
            );
        }
    }

    #[test]
    fn a_swept_path_with_no_direction_is_refused() {
        let at = |x: f32| ([x, 0.0, 0.0], 1.0);
        for ends in [Ends::Open, Ends::Closed] {
            let sweep = |path: &[([f32; 3], f32)]| {
                Solid::sweep(&SLAT, path, [0.0, 1.0, 0.0], ends, SideShading::Faceted)
                    .expect_err("no solid")
            };
            assert_eq!(sweep(&[at(0.0), at(0.0), at(1.0)]), LoftError::NoDirection);
            assert_eq!(sweep(&[at(0.0), at(2.0), at(1.0)]), LoftError::NoDirection);
            assert_eq!(sweep(&[]), LoftError::TooFewRings);
            assert_eq!(sweep(&[at(0.0)]), LoftError::TooFewRings);
            assert_eq!(sweep(&[at(f32::NAN), at(1.0)]), LoftError::NonFinite);
        }
    }

    #[test]
    fn pole_and_stem_ended_lofts_are_closed_and_outward() {
        let pole = vec![[0.0, 1.0, 2.0]; 6];
        let pole_loft = Solid::loft(&[hex_ring(0.0), pole], Caps::Start, SideShading::Faceted)
            .expect("a pole-ended loft");
        assert_model_closed(&pole_loft);
        assert!(volume(&pole_loft) > 0.0, "pole end is outward");
        assert!(finite_normals(&pole_loft), "pole normals are finite");

        let q = [-0.5, 1.0, 2.0];
        let p = [0.5, 1.0, 2.0];
        let stem = vec![q, q, q, p, p, p];
        let stem_loft = Solid::loft(&[hex_ring(0.0), stem], Caps::Start, SideShading::Faceted)
            .expect("a stem-ended loft");
        assert_model_closed(&stem_loft);
        assert!(volume(&stem_loft) > 0.0, "stem end is outward");
        assert!(finite_normals(&stem_loft), "stem normals are finite");
    }

    #[test]
    fn an_open_loft_winds_outward_in_any_ring_order() {
        let base = vec![square_ring(0.0), square_ring(4.0)];
        let reversed_points: Vec<Vec<[f32; 3]>> = base
            .iter()
            .map(|ring| ring.iter().rev().copied().collect())
            .collect();
        let mut reversed_rings = base.clone();
        reversed_rings.reverse();
        for (label, input) in [
            ("given", base),
            ("reversed points", reversed_points),
            ("reversed rings", reversed_rings),
        ] {
            for caps in [Caps::Neither, Caps::Start, Caps::End] {
                let solid = Solid::loft(&input, caps, SideShading::Faceted).expect("a tube loft");
                for face in &solid.faces {
                    let c = solid.corners(*face);
                    let at = |a: usize| (c[0][a] + c[1][a] + c[2][a]) / 3.0;
                    let n = facet(c);
                    // The square's axis is x = 0, y = 1; sides must face away from it.
                    let side = n[2].abs() < 1e-6;
                    if side {
                        assert!(
                            n[0] * at(0) + n[1] * (at(1) - 1.0) > 0.0,
                            "{label} {caps:?}: a side faces inward"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn loft_shading_sets_sides_but_never_caps() {
        let rings = vec![square_ring(0.0), square_ring(4.0)];
        let faceted = Solid::loft(&rings, Caps::Both, SideShading::Faceted).expect("faceted loft");
        assert!(
            faceted.faces.iter().all(|face| !face.smooth),
            "faceted sides and caps are flat"
        );
        let smooth = Solid::loft(&rings, Caps::Both, SideShading::Smooth).expect("smooth loft");
        assert_eq!(
            smooth.faces.iter().filter(|face| face.smooth).count(),
            8,
            "two quads per side"
        );
        assert!(
            smooth.faces.iter().rev().take(4).all(|face| !face.smooth),
            "both fan caps stay flat"
        );
    }

    #[test]
    fn loft_rejects_bad_rings() {
        let square = square_ring(0.0);
        assert_eq!(
            Solid::loft(&[], Caps::Both, SideShading::Faceted),
            Err(LoftError::TooFewRings)
        );
        assert_eq!(
            Solid::loft(
                std::slice::from_ref(&square),
                Caps::Both,
                SideShading::Faceted
            ),
            Err(LoftError::TooFewRings)
        );
        let short = vec![[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]];
        assert_eq!(
            Solid::loft(&[square.clone(), short], Caps::Both, SideShading::Faceted),
            Err(LoftError::RingSizesDiffer)
        );
        let two = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        let two1 = vec![[0.0, 0.0, 1.0], [1.0, 0.0, 1.0]];
        assert_eq!(
            Solid::loft(&[two, two1], Caps::Both, SideShading::Faceted),
            Err(LoftError::TooFewPoints)
        );
        let mut bad = square.clone();
        bad[1][0] = f32::NAN;
        let mut bad_ring = square;
        bad_ring[2][1] = f32::INFINITY;
        assert_eq!(
            Solid::loft(&[square_ring(1.0), bad], Caps::Both, SideShading::Faceted),
            Err(LoftError::NonFinite)
        );
        assert_eq!(
            Solid::loft(
                &[square_ring(1.0), bad_ring],
                Caps::Both,
                SideShading::Faceted
            ),
            Err(LoftError::NonFinite)
        );
    }

    #[test]
    fn rods_are_closed_outward_and_stay_within_their_radius() {
        for (a, b, r, sides) in [
            ([0.0, 0.0, 0.0], [3.0, 4.0, 5.0], 0.25, 7),
            ([0.0, 0.0, 0.0], [0.0, 5.0, 0.0], 0.3, 8),
        ] {
            let bar = rod(a, b, r, sides);
            assert!(closed(&bar), "rod is closed");
            assert_model_closed(&bar);
            assert!(volume(&bar) > 0.0, "rod is outward");
            let (lo, hi) = bar.bounds();
            for ((&low, &high), (&start, &end)) in
                lo.iter().zip(hi.iter()).zip(a.iter().zip(b.iter()))
            {
                assert!(low >= start.min(end) - r - 1e-4);
                assert!(high <= start.max(end) + r + 1e-4);
            }
            for point in &bar.verts {
                let distance = segment_distance_squared(*point, a, b).sqrt();
                assert!(distance <= r + 1e-4, "vertex {point:?} is {distance} out");
            }
        }
        assert!(closed(&rod([0.0; 3], [1.0, 2.0, 3.0], 0.2, 1)));
    }

    #[test]
    fn rods_read_short_sides_as_three_and_reject_empty_inputs() {
        let a = [0.0, 0.0, 0.0];
        let b = [2.0, 0.0, 0.0];
        assert_eq!(rod(a, b, 0.3, 2).tris(), rod(a, b, 0.3, 3).tris());
        assert_eq!(rod(a, a, 0.3, 6), Solid::default());
        assert_eq!(rod(a, [5e-7, 0.0, 0.0], 0.3, 6), Solid::default());
        assert_eq!(rod(a, b, 0.0, 6), Solid::default());
        assert_eq!(rod(a, b, -0.1, 6), Solid::default());
        assert_eq!(rod(a, [f32::NAN, 0.0, 0.0], 0.3, 6), Solid::default());
        assert_eq!(rod(a, [f32::INFINITY, 0.0, 0.0], 0.3, 6), Solid::default());
        assert_eq!(rod(a, b, f32::NAN, 6), Solid::default());
    }
}
