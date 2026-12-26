//! 2D layered ground canvases in metre-scale XZ [`Box3`] coordinates.
//!
//! A [`Canvas`] paints rectangles, convex polygons, concave [`Profile`]s, strips and dashes as
//! pairwise interior-disjoint convex pieces clipped to its `bounds` footprint, with `y = 0` and
//! `+y` up. Every new paint subtracts the ground it covers from earlier pieces, so no two
//! emitted triangles overlap in XZ (`[I5]` zero coplanar overlap). Concave profiles are
//! ear-clipped with [`Profile::triangles`] rather than fanned, so notches stay clear.
//!
//! Blank and lamp-only tiles are valid: `Canvas::blank` has an empty piece list and emits zero
//! triangles, and lamps are emitted independently of the painted pieces. [`Canvas::overpaint`]
//! recolours only existing painted ground and never fills blank ground; [`Canvas::cut`] bares it.
//!
//! Corners within `VERTEX_EPS_M` may snap to a `Box3` edge without collapsing paint, so adjacent tiles
//! sharing a `Box3` boundary meet flush along the same metre coordinate without gaps or overlap.
//! Painted pieces and emitted triangles smaller than `SLIVER_AREA_M2` are dropped.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::profile::Profile;
use crate::solid::{Face, Solid};
use crate::space::{Box3, Path};

/// How high a ground lamp stands above the canvas plane, in metres.
///
/// This is above `stunt_core`'s terrain ground-lie tolerance, so a flat tile's lamp stays off
/// the ground plane after placement.
pub const LAMP_HEIGHT_M: f32 = 0.3;

/// Painted pieces and emitted triangles smaller than this area in square metres are dropped as
/// slivers.
const SLIVER_AREA_M2: f32 = 1e-6;

/// Corners within this distance of a `Box3` edge snap onto it, in metres.
const VERTEX_EPS_M: f32 = 1e-4;

/// A layered 2D ground painter clipped to a [`Box3`]'s XZ footprint.
///
/// Piece coordinates are metres, with profile `[u, v]` mapped to `[x, z]`. A blank canvas has
/// no pieces and emits zero triangles; lamps stand independently at [`LAMP_HEIGHT_M`].
#[derive(Clone, Debug)]
pub struct Canvas {
    bounds: Box3,
    pieces: Vec<(Profile, Colour)>,
    lamps: Vec<([f32; 2], u8)>,
    min_width: f32,
}

impl Canvas {
    /// Bare ground: no painted pieces and no lamps.
    #[must_use]
    pub fn blank(bounds: Box3) -> Self {
        Self {
            bounds,
            pieces: Vec::new(),
            lamps: Vec::new(),
            min_width: 0.0,
        }
    }

    /// The whole footprint painted in `colour`.
    #[must_use]
    pub fn filled(bounds: Box3, colour: Colour) -> Self {
        let mut canvas = Self::blank(bounds);
        let [min_x, _, min_z] = bounds.min();
        let [max_x, _, max_z] = bounds.max();
        canvas.paint_rect([min_x, min_z], [max_x, max_z], colour);
        canvas
    }

    /// Paints the axis-aligned rectangle between `min_xz` and `max_xz` in `colour`, clipped to
    /// the canvas bounds.
    pub fn paint_rect(&mut self, min_xz: [f32; 2], max_xz: [f32; 2], colour: Colour) -> &mut Self {
        let [ax, az] = min_xz;
        let [bx, bz] = max_xz;
        if ![ax, az, bx, bz].iter().all(|v| v.is_finite()) {
            return self;
        }
        let (x0, x1) = (ax.min(bx), ax.max(bx));
        let (z0, z1) = (az.min(bz), az.max(bz));
        self.paint_convex(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1]], colour)
    }

    /// Paints the concave or convex `profile` in `colour`, clipped to the canvas bounds, with its
    /// corners as metre XZ coordinates.
    pub fn paint_profile(&mut self, profile: &Profile, colour: Colour) -> &mut Self {
        let Ok(triangles) = profile.triangles() else {
            return self;
        };
        let points = profile.points();
        for [a, b, c] in triangles {
            let (Some(&pa), Some(&pb), Some(&pc)) = (points.get(a), points.get(b), points.get(c))
            else {
                continue;
            };
            self.paint_convex(&[pa, pb, pc], colour);
        }
        self
    }

    /// Paints the convex polygon `outline` in `colour`, clipped to the canvas bounds.
    pub fn paint_convex(&mut self, outline: &[[f32; 2]], colour: Colour) -> &mut Self {
        let Some(piece) = self.clipped(outline) else {
            return self;
        };
        self.subtract(&piece);
        self.pieces.push((piece, colour));
        self
    }

    /// Leaves out of [`Self::into_model`] every triangle narrower than `metres` across its
    /// longest side, the hairlines that cuts along nearly the same line leave behind.
    pub fn min_width(&mut self, metres: f32) -> &mut Self {
        self.min_width = metres;
        self
    }

    /// Removes the ground painted under `profile`, clipped to the canvas bounds, leaving it
    /// bare.
    pub fn cut(&mut self, profile: &Profile) -> &mut Self {
        let Ok(triangles) = profile.triangles() else {
            return self;
        };
        let points = profile.points();
        for [a, b, c] in triangles {
            let (Some(&pa), Some(&pb), Some(&pc)) = (points.get(a), points.get(b), points.get(c))
            else {
                continue;
            };
            if let Some(hole) = self.clipped(&[pa, pb, pc]) {
                self.subtract(&hole);
            }
        }
        self
    }

    /// Recolours only the ground already painted under `profile` in `colour`, clipped to the
    /// canvas bounds; blank ground stays blank.
    pub fn overpaint(&mut self, profile: &Profile, colour: Colour) -> &mut Self {
        let Ok(triangles) = profile.triangles() else {
            return self;
        };
        let points = profile.points();
        for [a, b, c] in triangles {
            let (Some(&pa), Some(&pb), Some(&pc)) = (points.get(a), points.get(b), points.get(c))
            else {
                continue;
            };
            self.overpaint_convex(&[pa, pb, pc], colour);
        }
        self
    }

    /// Paints the sideways band between offsets `offset.0..offset.1` along `path`, over the arc
    /// length `range.0..range.1`, clipped to the canvas bounds.
    ///
    /// Positive offsets move to the left of the path, from `+x` toward `+z` seen along it.
    pub fn strip(
        &mut self,
        path: &Path<'_, 2>,
        offset: (f32, f32),
        range: (f32, f32),
        colour: Colour,
    ) -> &mut Self {
        let line = without_repeats(path.points());
        if line.len() < 2 {
            return self;
        }
        let clean = Path::new(&line);
        let first = offset_line(&line, offset.0);
        let second = offset_line(&line, offset.1);
        clean.visit_strip(range, &first, &second, |corners| {
            self.paint_convex(&corners, colour);
        });
        self
    }

    /// Paints repeated `dash_len`-metre dashes with `gap_len`-metre gaps in the band `offset`
    /// along `path`, starting at its beginning.
    ///
    /// A non-positive or non-finite `dash_len`, a non-finite `gap_len`, or an empty path paints
    /// nothing.
    pub fn dashed_strip(
        &mut self,
        path: &Path<'_, 2>,
        offset: (f32, f32),
        dash_len: f32,
        gap_len: f32,
        colour: Colour,
    ) -> &mut Self {
        if !dash_len.is_finite() || dash_len <= 0.0 || !gap_len.is_finite() {
            return self;
        }
        let total = path.total_length();
        if !total.is_finite() || total <= 0.0 {
            return self;
        }
        let step = dash_len + gap_len.max(0.0);
        let mut start = 0.0;
        loop {
            if start >= total {
                break;
            }
            let end = (start + dash_len).min(total);
            self.strip(path, offset, (start, end), colour);
            let next = start + step;
            if !next.is_finite() || next <= start {
                break;
            }
            start = next;
        }
        self
    }

    /// Stands a lamp glowing in palette `palette_index` at `xz`, ignored when `xz` is non-finite
    /// or outside the canvas bounds.
    ///
    /// Lamps emit at `y = LAMP_HEIGHT_M`, independently of any painted pieces.
    pub fn lamp(&mut self, xz: [f32; 2], palette_index: u8) -> &mut Self {
        let [x, z] = xz;
        let [min_x, _, min_z] = self.bounds.min();
        let [max_x, _, max_z] = self.bounds.max();
        if x.is_finite()
            && z.is_finite()
            && (min_x..=max_x).contains(&x)
            && (min_z..=max_z).contains(&z)
        {
            self.lamps.push((xz, palette_index));
        }
        self
    }

    /// The canvas as one model: upward `+y` one-sided horizontal triangles with [`Look::Flat`],
    /// plus its lamps at [`LAMP_HEIGHT_M`].
    ///
    /// A blank or lamp-only canvas emits zero triangles.
    #[must_use]
    pub fn into_model(self) -> Model {
        let mut model = Model::new();
        for (profile, colour) in self.pieces {
            let Ok(triangles) = profile.triangles() else {
                continue;
            };
            let points = profile.points();
            let verts: Vec<[f32; 3]> = points.iter().map(|&[x, z]| [x, 0.0, z]).collect();
            let mut faces = Vec::with_capacity(triangles.len());
            for [a, b, c] in triangles {
                let (Some(&pa), Some(&pb), Some(&pc)) =
                    (points.get(a), points.get(b), points.get(c))
                else {
                    continue;
                };
                let cross = (pb[0] - pa[0]) * (pc[1] - pa[1]) - (pb[1] - pa[1]) * (pc[0] - pa[0]);
                if cross.abs() * 0.5 < SLIVER_AREA_M2 {
                    continue;
                }
                let longest = [(pa, pb), (pb, pc), (pc, pa)]
                    .into_iter()
                    .map(|(p, q)| (q[0] - p[0]).hypot(q[1] - p[1]))
                    .fold(0.0, f32::max);
                if cross.abs() < self.min_width * longest {
                    continue;
                }
                let (Some(a), Some(b), Some(c)) = (
                    u32::try_from(a).ok(),
                    u32::try_from(b).ok(),
                    u32::try_from(c).ok(),
                ) else {
                    continue;
                };
                // Profile triangles wind counter-clockwise in `(x, z)`, which is clockwise from
                // above with `+y` up; swap to wind the 3D triangle outward toward `+y`.
                faces.push(Face {
                    v: [a, c, b],
                    smooth: false,
                });
            }
            if !faces.is_empty() {
                model.add(Solid { verts, faces }, colour, Look::Flat);
            }
        }
        for ([x, z], index) in self.lamps {
            model.lamp([x, LAMP_HEIGHT_M, z], index);
        }
        model
    }

    /// The canvas footprint's four counter-clockwise edges in XZ.
    fn boundary_edges(&self) -> [([f32; 2], [f32; 2]); 4] {
        let [min_x, _, min_z] = self.bounds.min();
        let [max_x, _, max_z] = self.bounds.max();
        [
            ([min_x, min_z], [max_x, min_z]),
            ([max_x, min_z], [max_x, max_z]),
            ([max_x, max_z], [min_x, max_z]),
            ([min_x, max_z], [min_x, min_z]),
        ]
    }

    /// `outline` cleaned, clipped to the bounds and snapped flush to its edges.
    fn clipped(&self, outline: &[[f32; 2]]) -> Option<Profile> {
        let mut piece = Profile::poly(outline).ok()?;
        for (a, b) in self.boundary_edges() {
            piece = split(&piece, a, b).0?;
        }
        self.snap_and_clean(piece.points())
    }

    /// `points` snapped onto the bounds edges, clamped inside them and cleaned as a sliver-free
    /// counter-clockwise profile. Keep the clipped profile when snapping would erase it.
    fn snap_and_clean(&self, points: &[[f32; 2]]) -> Option<Profile> {
        let [min_x, _, min_z] = self.bounds.min();
        let [max_x, _, max_z] = self.bounds.max();
        let snapped: Vec<[f32; 2]> = points
            .iter()
            .map(|&[x, z]| [snap_to_edge(x, min_x, max_x), snap_to_edge(z, min_z, max_z)])
            .collect();
        piece(&snapped).or_else(|| {
            let clamped: Vec<[f32; 2]> = points
                .iter()
                .map(|&[x, z]| [x.clamp(min_x, max_x), z.clamp(min_z, max_z)])
                .collect();
            piece(&clamped)
        })
    }

    /// Removes the convex `hole` from every painted piece.
    fn subtract(&mut self, hole: &Profile) {
        let mut kept = Vec::with_capacity(self.pieces.len());
        for (piece, colour) in self.pieces.drain(..) {
            split_around(piece, colour, hole, &mut kept);
        }
        self.pieces = kept;
    }

    /// Recolours each painted piece's part inside the convex `hole`.
    fn overpaint_convex(&mut self, outline: &[[f32; 2]], colour: Colour) {
        let Some(hole) = self.clipped(outline) else {
            return;
        };
        let mut kept = Vec::with_capacity(self.pieces.len());
        let mut painted = Vec::new();
        for (piece, under) in self.pieces.drain(..) {
            if let Some(inside) = split_around(piece, under, &hole, &mut kept) {
                painted.push((inside, colour));
            }
        }
        kept.extend(painted);
        self.pieces = kept;
    }
}

/// Returns the part of `piece` inside the convex `hole` and appends the parts outside it to
/// `kept`. A piece the hole misses is appended whole, uncut.
fn split_around(
    piece: Profile,
    colour: Colour,
    hole: &Profile,
    kept: &mut Vec<(Profile, Colour)>,
) -> Option<Profile> {
    let points = hole.points();
    let before = kept.len();
    let mut rest = Some(piece.clone());
    for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
        let (inside, outside) = split(&rest?, a, b);
        if let Some(outside) = outside {
            kept.push((outside, colour));
        }
        rest = inside;
        if rest.is_none() {
            kept.truncate(before);
            kept.push((piece, colour));
            return None;
        }
    }
    rest
}

/// `value` snapped to `lo` or `hi` when within [`VERTEX_EPS_M`], else clamped to their range.
fn snap_to_edge(value: f32, lo: f32, hi: f32) -> f32 {
    let clamped = value.clamp(lo, hi);
    let to_lo = clamped - lo;
    let to_hi = hi - clamped;
    if to_lo <= VERTEX_EPS_M && to_hi > VERTEX_EPS_M {
        lo
    } else if to_hi <= VERTEX_EPS_M && to_lo > VERTEX_EPS_M {
        hi
    } else {
        clamped
    }
}

/// `line` without consecutive repeated corners, so zero-length segments do not break the offsets
/// and join topology [`Path`] walks.
#[expect(
    clippy::float_cmp,
    reason = "a zero-length segment has exactly equal endpoints"
)]
fn without_repeats(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(line.len());
    for &point in line {
        if out.last().is_none_or(|&last| last != point) {
            out.push(point);
        }
    }
    out
}

/// `points` cleaned as a counter-clockwise simple polygon, or `None` when degenerate or a sliver.
fn piece(points: &[[f32; 2]]) -> Option<Profile> {
    let profile = Profile::poly(points).ok()?;
    (profile.area() >= SLIVER_AREA_M2).then_some(profile)
}

/// The parts of the convex `polygon` left of the line from `a` to `b` and right of it.
fn split(polygon: &Profile, a: [f32; 2], b: [f32; 2]) -> (Option<Profile>, Option<Profile>) {
    let [ax, az] = a;
    let [bx, bz] = b;
    let side = |[px, pz]: [f32; 2]| (bx - ax) * (pz - az) - (bz - az) * (px - ax);
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let points = polygon.points();
    for (&p, &q) in points.iter().zip(points.iter().cycle().skip(1)) {
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            left.push(p);
        }
        if sp <= 0.0 {
            right.push(p);
        }
        if (sp > 0.0 && sq < 0.0) || (sp < 0.0 && sq > 0.0) {
            let t = sp / (sp - sq);
            // Intersections with axis-aligned edges have an exact coordinate on the edge.
            let x = if bx - ax == 0.0 {
                ax
            } else {
                p[0] + (q[0] - p[0]) * t
            };
            let z = if bz - az == 0.0 {
                az
            } else {
                p[1] + (q[1] - p[1]) * t
            };
            let cross = [x, z];
            left.push(cross);
            right.push(cross);
        }
    }
    (piece(&left), piece(&right))
}

/// `line` moved `d` to its left (from `+x` toward `+z` seen along it), mitred at each joint.
fn offset_line(line: &[[f32; 2]], d: f32) -> Vec<[f32; 2]> {
    let normal = |[ax, az]: [f32; 2], [bx, bz]: [f32; 2]| {
        let (dx, dz) = (bx - ax, bz - az);
        let length = dx.hypot(dz).max(1e-6);
        [-dz / length, dx / length]
    };
    line.iter()
        .enumerate()
        .map(|(i, &p)| {
            let before = i.checked_sub(1).and_then(|j| line.get(j)).copied();
            let after = line.get(i.wrapping_add(1)).copied();
            let n = match (before, after) {
                (Some(a), Some(b)) => {
                    let (n1, n2) = (normal(a, p), normal(p, b));
                    let mitre = [n1[0] + n2[0], n1[1] + n2[1]];
                    let along = (mitre[0] * n1[0] + mitre[1] * n1[1]).max(0.2);
                    [mitre[0] / along, mitre[1] / along]
                }
                (Some(a), None) => normal(a, p),
                (None, Some(b)) => normal(p, b),
                (None, None) => [0.0, 0.0],
            };
            let [px, pz] = p;
            [px + n[0] * d, pz + n[1] * d]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use stunt_core::world::OpenModelMesh;

    const BASE: Colour = Colour::rgb(80, 90, 100);
    const MARK: Colour = Colour::rgb(200, 60, 40);

    fn box_xz(min_x: f32, min_z: f32, max_x: f32, max_z: f32) -> Box3 {
        Box3::from_min_max([min_x, 0.0, min_z], [max_x, 0.0, max_z]).expect("valid box")
    }

    fn mesh_of(canvas: Canvas, bounds: Box3) -> OpenModelMesh {
        canvas
            .into_model()
            .finish_with(bounds.size(), FitMode::Exact)
    }

    fn tri_area([a, b, c]: &[[f32; 3]; 3]) -> f32 {
        let cross = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
        cross.abs() * 0.5
    }

    fn covered_area(mesh: &OpenModelMesh) -> f32 {
        mesh.triangles.iter().map(|(t, _)| tri_area(t)).sum()
    }

    fn xz_cross(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    }

    fn covered_point(mesh: &OpenModelMesh, p: [f32; 2]) -> bool {
        mesh.triangles.iter().any(|(tri, _)| {
            let q = tri.map(|v| [v[0], v[2]]);
            let area = xz_cross(q[0], q[1], q[2]);
            if area.abs() <= 1e-12 {
                return false;
            }
            let sign = if area > 0.0 { 1.0 } else { -1.0 };
            sign * xz_cross(q[0], q[1], p) >= -1e-5
                && sign * xz_cross(q[1], q[2], p) >= -1e-5
                && sign * xz_cross(q[2], q[0], p) >= -1e-5
        })
    }

    fn interiors_overlap(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> bool {
        let pa = a.map(|v| [v[0], v[2]]);
        let pb = b.map(|v| [v[0], v[2]]);
        for tri in [pa, pb] {
            for k in 0..3 {
                let p = tri[k];
                let q = tri[(k + 1) % 3];
                let axis = [-(q[1] - p[1]), q[0] - p[0]];
                let len = axis[0].hypot(axis[1]);
                if len <= 0.0 {
                    continue;
                }
                let project = |t: [[f32; 2]; 3]| {
                    t.iter()
                        .map(|v| v[0] * axis[0] + v[1] * axis[1])
                        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                            (lo.min(x), hi.max(x))
                        })
                };
                let (amin, amax) = project(pa);
                let (bmin, bmax) = project(pb);
                let tol = 1e-6 * len;
                if amax <= bmin + tol || bmax <= amin + tol {
                    return false;
                }
            }
        }
        true
    }

    fn assert_no_overlap(mesh: &OpenModelMesh) {
        for (i, (a, _)) in mesh.triangles.iter().enumerate() {
            for (b, _) in mesh.triangles.iter().skip(i + 1) {
                assert!(
                    !interiors_overlap(a, b),
                    "triangles overlap in XZ: {a:?} and {b:?}"
                );
            }
        }
    }

    fn assert_flat_upward(mesh: &OpenModelMesh) {
        for (tri, _) in &mesh.triangles {
            for corner in tri {
                assert!(
                    corner[1].abs() <= 1e-6,
                    "horizontal triangle corner {corner:?} is off y = 0"
                );
            }
            let cross = (tri[1][0] - tri[0][0]) * (tri[2][2] - tri[0][2])
                - (tri[2][0] - tri[0][0]) * (tri[1][2] - tri[0][2]);
            assert!(cross < 0.0, "triangle winds upward (+Y): {tri:?}");
        }
        for normals in &mesh.corner_normals {
            for normal in normals {
                assert!(
                    (normal[1] - 1.0).abs() <= 1e-6
                        && normal[0].abs() <= 1e-6
                        && normal[2].abs() <= 1e-6,
                    "corner normal is upward: {normal:?}"
                );
            }
        }
    }

    #[test]
    fn concave_profile_paints_non_overlapping_triangles_of_exact_area() {
        let bounds = box_xz(-4.0, -4.0, 4.0, 4.0);
        let l = Profile::poly(&[
            [0.0, 0.0],
            [4.0, 0.0],
            [4.0, 2.0],
            [2.0, 2.0],
            [2.0, 4.0],
            [0.0, 4.0],
        ])
        .expect("a concave L");
        assert!((l.area() - 12.0).abs() <= 1e-4, "L area {}", l.area());
        let mut canvas = Canvas::blank(bounds);
        canvas.paint_profile(&l, BASE);
        let mesh = mesh_of(canvas, bounds);
        assert_eq!(mesh.triangles.len(), 4, "a six-corner L clips to four ears");
        assert!(
            (covered_area(&mesh) - l.area()).abs() <= 1e-3,
            "covered area {} matches L area {}",
            covered_area(&mesh),
            l.area()
        );
        assert!(
            covered_point(&mesh, [1.0, 1.0]),
            "the painted L covers inside"
        );
        assert!(
            !covered_point(&mesh, [3.0, 3.0]),
            "the concave notch stays clear"
        );
        assert_no_overlap(&mesh);
        assert_flat_upward(&mesh);
    }

    #[test]
    fn overlapping_paints_cover_every_ground_point_at_most_once() {
        let bounds = box_xz(-3.0, -2.0, 3.0, 2.0);
        let mut canvas = Canvas::filled(bounds, BASE);
        canvas.paint_rect([-2.0, -1.0], [2.0, 1.0], MARK);
        canvas.paint_convex(
            &[[-1.0, -1.5], [2.5, -1.5], [2.5, 1.5], [-1.0, 1.5]],
            Colour::rgb(30, 40, 50),
        );
        let circle = Profile::circle(1.0, 16)
            .expect("a valid circle")
            .translate([0.5, 0.0]);
        canvas.paint_profile(&circle, Colour::rgb(10, 20, 30));
        let mesh = mesh_of(canvas, bounds);
        assert!(!mesh.triangles.is_empty(), "paints emit triangles");
        assert_no_overlap(&mesh);
        assert_flat_upward(&mesh);
        let full = bounds.size()[0] * bounds.size()[2];
        assert!(
            (covered_area(&mesh) - full).abs() <= 1e-2,
            "covered area {} matches full {full}",
            covered_area(&mesh)
        );
    }

    #[test]
    fn overpaint_recolours_only_ground_already_painted() {
        let bounds = box_xz(-2.0, -2.0, 2.0, 2.0);
        let over = Profile::rect(2.0, 2.0)
            .expect("a valid rect")
            .translate([0.0, 0.0]);
        let mut blank = Canvas::blank(bounds);
        blank.overpaint(&over, MARK);
        assert!(
            mesh_of(blank, bounds).triangles.is_empty(),
            "overpaint never paints blank ground"
        );

        let mut canvas = Canvas::blank(bounds);
        canvas.paint_rect([-2.0, -2.0], [0.0, 2.0], BASE);
        canvas.overpaint(&over, MARK);
        let mesh = mesh_of(canvas, bounds);
        assert!(
            (covered_area(&mesh) - 8.0).abs() <= 1e-3,
            "left half area stays 8, got {}",
            covered_area(&mesh)
        );
        assert!(
            !covered_point(&mesh, [0.5, 0.0]),
            "un-painted right margin stays blank"
        );
        assert!(
            covered_point(&mesh, [-0.5, 0.0]),
            "covered area is recoloured"
        );
        let area_of = |colour: Colour| -> f32 {
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, corners)| Colour(corners[0]) == colour)
                .map(|((tri, _), _)| tri_area(tri))
                .sum()
        };
        assert!(
            (area_of(MARK) - 2.0).abs() <= 1e-3,
            "overpainted intersection area is 2, got {}",
            area_of(MARK)
        );
        assert!(
            (area_of(BASE) - 6.0).abs() <= 1e-3,
            "base area under the margin is 6, got {}",
            area_of(BASE)
        );
        for ((tri, _), corners) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if Colour(corners[0]) == MARK {
                assert!(
                    tri.iter().all(|p| p[0] <= 1e-4),
                    "marking stays on the painted left side: {tri:?}"
                );
            }
        }
        assert_no_overlap(&mesh);
        assert_flat_upward(&mesh);
    }

    #[test]
    fn paint_beside_a_piece_leaves_it_whole() {
        let bounds = box_xz(0.0, 0.0, 8.0, 8.0);
        let mut canvas = Canvas::blank(bounds);
        canvas.paint_rect([1.0, 1.0], [3.0, 3.0], BASE);
        canvas.paint_convex(&[[5.0, 2.0], [7.0, 2.0], [7.0, 4.0], [5.0, 4.0]], MARK);
        assert_eq!(mesh_of(canvas, bounds).triangles.len(), 4);
    }

    #[test]
    fn overpaint_beside_a_piece_leaves_it_whole() {
        let bounds = box_xz(0.0, 0.0, 8.0, 8.0);
        let mut canvas = Canvas::blank(bounds);
        canvas.paint_rect([1.0, 1.0], [3.0, 3.0], BASE);
        let beside = Profile::rect(2.0, 2.0)
            .expect("a valid rect")
            .translate([6.0, 3.0]);
        canvas.overpaint(&beside, MARK);
        assert_eq!(mesh_of(canvas, bounds).triangles.len(), 2);
    }

    #[test]
    fn paint_over_a_corner_keeps_the_area_without_overlap() {
        let bounds = box_xz(0.0, 0.0, 8.0, 8.0);
        let mut canvas = Canvas::blank(bounds);
        canvas.paint_rect([1.0, 1.0], [5.0, 5.0], BASE);
        canvas.paint_rect([4.0, 4.0], [7.0, 7.0], MARK);
        let mesh = mesh_of(canvas, bounds);
        assert!((covered_area(&mesh) - 24.0).abs() <= 1e-3);
        assert_no_overlap(&mesh);
    }

    #[test]
    fn adjacent_tiles_meet_flush_along_their_shared_edge() {
        let left = box_xz(0.0, 0.0, 2.0, 3.0);
        let right = box_xz(2.0, 0.0, 4.0, 3.0);
        let outline = [[0.0, 0.0], [4.0, 0.0], [0.0, 3.0]];
        let mut a = Canvas::blank(left);
        a.paint_convex(&outline, BASE);
        let mut b = Canvas::blank(right);
        b.paint_convex(&outline, MARK);
        let ma = mesh_of(a, left);
        let mb = mesh_of(b, right);
        assert!(
            !ma.triangles.is_empty() && !mb.triangles.is_empty(),
            "both tiles paint the clipping triangle"
        );
        let mut max_x_a = f32::NEG_INFINITY;
        let mut min_x_b = f32::INFINITY;
        for (tri, _) in &ma.triangles {
            for p in tri {
                assert!(
                    p[0] >= 0.0 && p[0] <= 2.0 && p[2] >= 0.0 && p[2] <= 3.0,
                    "left tile vertex {p:?} stays inside its bounds"
                );
                max_x_a = max_x_a.max(p[0]);
            }
        }
        for (tri, _) in &mb.triangles {
            for p in tri {
                assert!(
                    p[0] >= 2.0 && p[0] <= 4.0 && p[2] >= 0.0 && p[2] <= 3.0,
                    "right tile vertex {p:?} stays inside its bounds"
                );
                min_x_b = min_x_b.min(p[0]);
            }
        }
        assert!(
            (max_x_a - 2.0).abs() <= 1e-6,
            "left tile reaches x = 2: {max_x_a}"
        );
        assert!(
            (min_x_b - 2.0).abs() <= 1e-6,
            "right tile starts at x = 2: {min_x_b}"
        );
        for (a, _) in &ma.triangles {
            for (b, _) in &mb.triangles {
                assert!(!interiors_overlap(a, b), "tiles overlap in XZ: {a:?} {b:?}");
            }
        }
        let area = covered_area(&ma) + covered_area(&mb);
        assert!(
            (area - 6.0).abs() <= 1e-3,
            "tiles cover the whole triangle area 6 without a gap, got {area}"
        );
    }

    #[test]
    fn narrow_adjacent_edges_do_not_snap_together() {
        let bounds = box_xz(0.0, 0.0, 0.00005, 64.0);
        let mesh = mesh_of(Canvas::filled(bounds, BASE), bounds);
        assert!(!mesh.triangles.is_empty(), "the narrow footprint paints");
        let expected = 0.00005 * 64.0;
        assert!(
            (covered_area(&mesh) - expected).abs() <= 1e-6,
            "the thin footprint keeps its area {expected}, got {}",
            covered_area(&mesh)
        );
        let mut xs: Vec<f32> = Vec::new();
        for (tri, _) in &mesh.triangles {
            for p in tri {
                assert!(
                    p[0] >= 0.0 && p[0] <= 0.00005 && p[2] >= 0.0 && p[2] <= 64.0,
                    "vertex {p:?} stays inside the narrow bounds"
                );
                if !xs.contains(&p[0]) {
                    xs.push(p[0]);
                }
            }
        }
        xs.sort_by(f32::total_cmp);
        assert_eq!(
            xs,
            [0.0, 0.00005],
            "both exact boundary coordinates survive snapping"
        );
    }

    #[test]
    fn clipping_keeps_thin_paint_along_an_exact_shared_edge() {
        let bounds = box_xz(0.0, 0.0, 100.0, 64.0);
        let mut canvas = Canvas::blank(bounds);
        canvas.paint_rect([-1.0, 0.0], [0.00005, 64.0], BASE);
        let mesh = mesh_of(canvas, bounds);
        let expected = 0.00005 * 64.0;
        assert!((covered_area(&mesh) - expected).abs() <= 1e-6);
        let mut edge = [false; 2];
        for vertex in mesh.triangles.iter().flat_map(|(tri, _)| tri) {
            assert!((0.0..=0.00005).contains(&vertex[0]));
            if vertex[0] == 0.0 {
                edge[0] |= vertex[2] == 0.0;
                edge[1] |= vertex[2].to_bits() == 64.0f32.to_bits();
            }
        }
        assert_eq!(edge, [true, true], "both shared-edge corners are exact");
    }

    #[test]
    fn runway_scale_thin_rectangle_keeps_its_translation_stable_area() {
        let bounds = box_xz(-50.0, -50.0, 50.0, 50.0);
        let mut canvas = Canvas::blank(bounds);
        canvas.paint_rect([30.0, 40.0], [32.0, 40.00001], BASE);
        let mesh = mesh_of(canvas, bounds);
        assert!(!mesh.triangles.is_empty(), "the thin rectangle paints");
        let dz = 40.00001f32 - 40.0f32;
        let expected = 2.0 * dz;
        assert!(
            (covered_area(&mesh) - expected).abs() <= 1e-7,
            "area {} matches {expected}",
            covered_area(&mesh)
        );
        let z_bounds = mesh
            .triangles
            .iter()
            .flat_map(|(tri, _)| tri.iter().map(|p| p[2]))
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), z| {
                (lo.min(z), hi.max(z))
            });
        assert!(
            (z_bounds.0 - 40.0).abs() <= f32::EPSILON && (z_bounds.1 - 40.00001).abs() <= 1e-5,
            "z bounds {z_bounds:?} preserve the thin strip"
        );
    }

    #[test]
    fn sliver_triangles_below_the_threshold_are_dropped() {
        let bounds = box_xz(-10.0, -10.0, 10.0, 10.0);
        let outline = [[0.0, 0.0], [0.5, 0.0], [0.5, 2.0e-6]];
        let profile = Profile::poly(&outline).expect("a genuine thin triangle");
        assert!(
            profile.area() > 0.0 && profile.area() < SLIVER_AREA_M2,
            "the triangle keeps its corners and lies below the sliver cutoff: {}",
            profile.area()
        );
        let mut thin = Canvas::blank(bounds);
        thin.paint_convex(&outline, BASE);
        assert!(
            mesh_of(thin, bounds).triangles.is_empty(),
            "a piece below SLIVER_AREA_M2 is dropped"
        );

        let quad = Profile::poly(&[[0.0, 0.0], [0.5, 0.0], [0.5, 2.0e-6], [0.0, 2.0]])
            .expect("a convex quad with a sliver ear");
        assert_eq!(quad.points().len(), 4, "the sliver ear keeps its corners");
        assert!(quad.area() >= SLIVER_AREA_M2, "quad keeps a real area");
        let mut ear = Canvas::blank(bounds);
        ear.paint_convex(quad.points(), BASE);
        let mesh = mesh_of(ear, bounds);
        assert_eq!(
            mesh.triangles.len(),
            1,
            "the sliver ear triangle is dropped"
        );
        assert!(
            mesh.triangles
                .iter()
                .all(|(t, _)| tri_area(t) >= SLIVER_AREA_M2),
            "every emitted triangle meets the sliver threshold"
        );
    }

    #[test]
    fn strips_and_dashed_strips_join_across_repeated_points() {
        let bounds = box_xz(-1.0, -1.0, 2.0, 2.0);
        let clean = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let repeated = [[0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let clean_path = Path::new(&clean);
        let repeated_path = Path::new(&repeated);
        assert!(
            (clean_path.total_length() - repeated_path.total_length()).abs() <= 1e-6,
            "the repeated corner adds no length"
        );

        let mut clean_strip = Canvas::blank(bounds);
        clean_strip.strip(
            &clean_path,
            (-0.2, 0.0),
            (0.0, clean_path.total_length()),
            BASE,
        );
        let clean_mesh = mesh_of(clean_strip, bounds);
        let mut repeated_strip = Canvas::blank(bounds);
        repeated_strip.strip(
            &repeated_path,
            (-0.2, 0.0),
            (0.0, repeated_path.total_length()),
            BASE,
        );
        let repeated_mesh = mesh_of(repeated_strip, bounds);
        assert!(!repeated_mesh.triangles.is_empty(), "the strip paints");
        assert_eq!(
            repeated_mesh.triangles, clean_mesh.triangles,
            "a repeated corner leaves the solid strip unchanged"
        );
        assert!(
            covered_point(&repeated_mesh, [1.05, -0.15]),
            "the outside turn corner is filled"
        );
        assert!(
            (covered_area(&repeated_mesh) - 0.44).abs() <= 1e-3,
            "mitered strip area is 0.44, got {}",
            covered_area(&repeated_mesh)
        );
        assert_no_overlap(&repeated_mesh);
        assert_flat_upward(&repeated_mesh);

        let mut clean_dashed = Canvas::blank(bounds);
        clean_dashed.dashed_strip(&clean_path, (-0.2, 0.0), 1.25, 0.25, MARK);
        let clean_dashed_mesh = mesh_of(clean_dashed, bounds);
        let mut repeated_dashed = Canvas::blank(bounds);
        repeated_dashed.dashed_strip(&repeated_path, (-0.2, 0.0), 1.25, 0.25, MARK);
        let repeated_dashed_mesh = mesh_of(repeated_dashed, bounds);
        assert!(
            !repeated_dashed_mesh.triangles.is_empty(),
            "the dashed strip paints"
        );
        assert_eq!(
            repeated_dashed_mesh.triangles, clean_dashed_mesh.triangles,
            "a repeated corner leaves the dashed strip unchanged"
        );
        assert!(
            covered_point(&repeated_dashed_mesh, [1.05, -0.15]),
            "the first dash fills the outside turn corner"
        );
        assert_no_overlap(&repeated_dashed_mesh);
        assert_flat_upward(&repeated_dashed_mesh);
    }

    #[test]
    fn lamps_inside_bounds_stand_at_lamp_height_and_outside_are_ignored() {
        let bounds = box_xz(-2.0, -1.0, 2.0, 1.0);
        let mut canvas = Canvas::blank(bounds);
        canvas
            .lamp([0.5, 0.25], 219)
            .lamp([2.0, 1.0], 219)
            .lamp([2.1, 0.0], 219)
            .lamp([0.0, -1.01], 218)
            .lamp([f32::NAN, 0.0], 217);
        let mesh = mesh_of(canvas, bounds);
        assert!(
            mesh.triangles.is_empty(),
            "a lamp-only tile emits zero triangles"
        );
        assert_eq!(mesh.lamps.len(), 2, "only in-bounds lamps are kept");
        assert!(
            mesh.lamps.contains(&([0.5, LAMP_HEIGHT_M, 0.25], 219)),
            "inside lamp stands at LAMP_HEIGHT_M: {:?}",
            mesh.lamps
        );
        assert!(
            mesh.lamps.contains(&([2.0, LAMP_HEIGHT_M, 1.0], 219)),
            "boundary lamp is kept: {:?}",
            mesh.lamps
        );
        assert!(
            (LAMP_HEIGHT_M - 0.3).abs() <= 1e-6,
            "LAMP_HEIGHT_M is 0.3 m"
        );
        const {
            assert!(
                LAMP_HEIGHT_M > 0.1,
                "LAMP_HEIGHT_M exceeds terrain's GROUND_LIE_TOLERANCE of 0.1 m"
            );
        }
    }

    #[test]
    fn blank_canvas_emits_nothing() {
        let bounds = box_xz(-1.0, -1.0, 1.0, 1.0);
        let mesh = mesh_of(Canvas::blank(bounds), bounds);
        assert!(
            mesh.triangles.is_empty(),
            "a blank canvas emits zero triangles"
        );
        assert!(mesh.lamps.is_empty(), "a blank canvas has no lamps");
    }

    #[test]
    fn strips_and_dashed_strips_paint_along_a_path() {
        let bounds = box_xz(-1.0, -5.0, 1.0, 5.0);
        let line = [[0.0, -4.0], [0.0, 4.0]];
        let path = Path::new(&line);
        let mut solid_canvas = Canvas::blank(bounds);
        solid_canvas.strip(&path, (-0.2, 0.2), (0.0, path.total_length()), BASE);
        let mesh = mesh_of(solid_canvas, bounds);
        assert!(
            (covered_area(&mesh) - 0.4 * 8.0).abs() <= 1e-3,
            "strip area is width 0.4 by length 8, got {}",
            covered_area(&mesh)
        );
        assert_no_overlap(&mesh);

        let mut dashed = Canvas::blank(bounds);
        dashed.dashed_strip(&path, (-0.2, 0.2), 1.0, 1.0, MARK);
        let dashed_mesh = mesh_of(dashed, bounds);
        assert!(
            (covered_area(&dashed_mesh) - 1.6).abs() <= 1e-3,
            "four 1 m x 0.4 m dashes cover 1.6 m^2, got {}",
            covered_area(&dashed_mesh)
        );
        assert_no_overlap(&dashed_mesh);
    }
}
