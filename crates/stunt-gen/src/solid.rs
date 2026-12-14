//! Solids: indexed triangle meshes whose faces know whether they shade smooth, built as unit
//! parts and then placed ([`Solid::fit`]).
//!
//! Every closed solid is wound outward, so the renderer's back-face culling keeps its outside.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use crate::rng::Rng;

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

impl Solid {
    /// The solid's triangles.
    #[must_use]
    pub fn tris(&self) -> u32 {
        ix(self.faces.len())
    }

    /// The corners of `face`.
    #[must_use]
    pub fn corners(&self, face: Face) -> [[f32; 3]; 3] {
        face.v.map(|i| {
            self.verts
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .copied()
                .unwrap_or_default()
        })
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
        for i in 0..self.faces.len() {
            let Some(&face) = self.faces.get(i) else {
                continue;
            };
            let c = self.corners(face);
            let centre = [0, 1, 2].map(|a| (c[0][a] + c[1][a] + c[2][a]) / 3.0);
            if dot(facet(c), sub(centre, mid)) < 0.0
                && let Some(f) = self.faces.get_mut(i)
            {
                f.v.swap(1, 2);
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

/// One of the principal axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    const fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }
}

/// How a prism's sides shade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideShading {
    /// Every side flat, with its own facet normal.
    Faceted,
    /// The sides share averaged normals, as a round column's do.
    Smooth,
}

/// Whether a prism has a floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BottomCap {
    /// No floor: the solid is open underneath.
    Open,
    /// A flat floor.
    Capped,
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
}
