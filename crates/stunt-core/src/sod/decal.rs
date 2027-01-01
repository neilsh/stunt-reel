//! Invariant `[I5]` Coplanar Decal Resolution.
//!
//! A polygon coplanar with an earlier polygon of the stream (insignias, roundels, markings,
//! runway stripes) is a decal: it keeps its position and is flagged with [`DECAL_FLAG_BIT`],
//! and the renderer draws it after the base geometry, in stream order, so a later coplanar
//! polygon covers an earlier one as `PLAYONE`'s painter does
//! (`research/parity/drawing/render-model.md` section 3).
//!
//! Matching compares front normals, the side `PLAYONE` fills (`POLYZ` at `0x9B78`; the
//! filler `0x7571` skips a row whose ends cross, `0x75A1`), derived from the winding, not
//! from [`RawPolygon::normal`], which shades and follows two conventions.

use std::collections::HashMap;

use crate::contracts::shape::{VERTEX_FLAG_LINE, VERTEX_FLAG_PRESHADED, is_sphere_corner};
use crate::hash::FxBuild;
use crate::sod::vm::{RawPolygon, compute_polygon_normal};

/// Bit 0 in [`crate::contracts::shape::SodVertex::flags`] indicates a coplanar decal face.
pub const DECAL_FLAG_BIT: u8 = 0x01;

/// Lift (1.0 mm) toward the front: of decal slices in `stunt-gltf`'s export, which has no
/// decal pass, and of an actor's flattened ground shadow. Decoded decals are not lifted.
pub const EPSILON_DISPLACEMENT: f32 = 0.001;

/// Computes the axis-aligned bounding box `(min_xyz, max_xyz)` for a polygon.
#[must_use]
pub(crate) fn polygon_bounds(poly: &RawPolygon) -> ([f32; 3], [f32; 3]) {
    let Some((&first, rest)) = poly.vertices.split_first() else {
        return ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
    };

    let (mut min, mut max) = (first, first);
    for v in rest {
        for ((lo, hi), &c) in min.iter_mut().zip(&mut max).zip(v) {
            if c < *lo {
                *lo = c;
            }
            if c > *hi {
                *hi = c;
            }
        }
    }

    (min, max)
}

/// Tests whether two 3D bounding boxes overlap within a spatial tolerance.
#[must_use]
pub(crate) fn bounds_overlap(
    min_a: &[f32; 3],
    max_a: &[f32; 3],
    min_b: &[f32; 3],
    max_b: &[f32; 3],
    tol: f32,
) -> bool {
    (min_a[0] <= max_b[0] + tol && max_a[0] >= min_b[0] - tol)
        && (min_a[1] <= max_b[1] + tol && max_a[1] >= min_b[1] - tol)
        && (min_a[2] <= max_b[2] + tol && max_a[2] >= min_b[2] - tol)
}

/// The facts the decal pass reads of one polygon, computed once per polygon rather than once
/// per pair: its [`front_normal`], its plane offset `n · v0`, and its bounds.
#[derive(Clone, Copy)]
struct Facet {
    normal: [f32; 3],
    offset: f32,
    min: [f32; 3],
    max: [f32; 3],
    has_vertex: bool,
    /// Its normal is exactly zero (a line, a sphere or block, fewer than three vertices).
    zero: bool,
    /// Off the grid [`PlaneIndex`] buckets: a normal that is not near unit length (a line, a
    /// degenerate polygon, a non-finite value) or a plane offset beyond 1e9, which
    /// [`coplanar`] may accept against any facet, so every pair with it is tested.
    loose: bool,
}

/// How far a unit normal's squared length may stray from 1 and still be bucketed.
const NORMAL_SQ_WINDOW: f32 = 1e-3;

impl Facet {
    fn of(poly: &RawPolygon) -> Self {
        let normal = front_normal(poly);
        let offset = poly.vertices.first().map_or(0.0, |v0| {
            normal[0] * v0[0] + normal[1] * v0[1] + normal[2] * v0[2]
        });
        let (min, max) = polygon_bounds(poly);
        let norm_sq = normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2];
        let near_unit = (1.0 - NORMAL_SQ_WINDOW..=1.0 + NORMAL_SQ_WINDOW).contains(&norm_sq);
        Self {
            normal,
            offset,
            min,
            max,
            has_vertex: !poly.vertices.is_empty(),
            zero: normal.iter().all(|c| c.abs() <= 0.0),
            loose: !(near_unit && offset.abs() <= 1e9),
        }
    }
}

/// Whether two facets share an identical supporting geometric plane per Invariant `[I5]`:
/// [`is_coplanar_facet`]'s criteria on precomputed [`Facet`]s, in the same order with the
/// same arithmetic.
fn coplanar(a: &Facet, b: &Facet, normal_tol: f32, plane_tol: f32) -> bool {
    if !a.has_vertex || !b.has_vertex {
        return false;
    }

    // 1. Parallel normal test
    let dot_n = a.normal[0] * b.normal[0] + a.normal[1] * b.normal[1] + a.normal[2] * b.normal[2];
    if dot_n < 1.0 - normal_tol {
        return false;
    }

    // 2. Identical plane distance test
    if (a.offset - b.offset).abs() > plane_tol {
        return false;
    }

    // 3. Spatial overlap test
    bounds_overlap(&a.min, &a.max, &b.min, &b.max, plane_tol)
}

/// Facets bucketed by their normal and plane offset on a grid, so the decal pass tests a facet
/// against the earlier facets that can share its plane, not against every earlier polygon.
///
/// A cell is wider than any difference two coplanar facets can have in a normal component
/// (`sqrt(2 * normal_tol + 2 * NORMAL_SQ_WINDOW)`) or in offset (`plane_tol`), so a facet's
/// partners lie in its own cell or one of the 80 adjacent to it. A cell that grows past
/// [`GRID_MIN`] members moves them to a [`BoundsIndex`], so a cell holding many facets of one
/// plane is searched by bounds.
struct PlaneIndex {
    cell: f32,
    plane_tol: f32,
    /// `normal_tol < 1`: a zero normal fails [`coplanar`]'s first test against any finite
    /// normal, so a zero facet is kept out of `loose` and a zero query reads only `loose`.
    zero_rejected: bool,
    /// A NaN `normal_tol`: [`coplanar`]'s first test passes every pair, so every query reads
    /// `all`.
    scan_all: bool,
    cells: HashMap<[i64; 4], PlaneCell, FxBuild>,
    loose: Vec<usize>,
    all: Vec<usize>,
}

impl PlaneIndex {
    fn new(normal_tol: f32, plane_tol: f32) -> Self {
        let reach = (2.0 * normal_tol.max(0.0) + 2.0 * NORMAL_SQ_WINDOW)
            .sqrt()
            .max(plane_tol.max(0.0));
        Self {
            cell: 2.0 * reach.max(1e-6),
            plane_tol,
            zero_rejected: normal_tol < 1.0,
            scan_all: normal_tol.is_nan(),
            cells: HashMap::default(),
            loose: Vec::new(),
            all: Vec::new(),
        }
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "a float-to-int cast saturates, so an out-of-range cell index clamps to the extreme cell"
    )]
    fn key(&self, f: &Facet) -> [i64; 4] {
        let c = self.cell;
        [f.normal[0], f.normal[1], f.normal[2], f.offset].map(|x| (x / c).floor() as i64)
    }

    /// Adds facet `at`, which is `f`; `facets` holds every earlier facet by its `at`.
    fn insert(&mut self, at: usize, f: &Facet, facets: &[Facet]) {
        self.all.push(at);
        if f.zero && self.zero_rejected {
            // Only a non-finite query, which reads `all`, can pair with it.
            return;
        }
        if f.loose {
            self.loose.push(at);
        } else {
            let key = self.key(f);
            let plane_tol = self.plane_tol;
            let cell = self.cells.entry(key).or_insert(PlaneCell::List(Vec::new()));
            match cell {
                PlaneCell::Bounds(bounds) => bounds.insert(at, f.min, f.max),
                PlaneCell::List(members) => {
                    // A tolerance that is not finite and non-negative keeps the list, which
                    // [`BoundsIndex`] would scan whole anyway.
                    if members.len() < GRID_MIN || !(plane_tol >= 0.0 && plane_tol.is_finite()) {
                        members.push(at);
                    } else {
                        let mut bounds = BoundsIndex::new(plane_tol);
                        for &m in members.iter() {
                            let Some(g) = facets.get(m) else {
                                // Unreachable: every member is earlier. Keep the list.
                                members.push(at);
                                return;
                            };
                            bounds.insert(m, g.min, g.max);
                        }
                        bounds.insert(at, f.min, f.max);
                        *cell = PlaneCell::Bounds(Box::new(bounds));
                    }
                }
            }
        }
    }

    /// Fills `out` with each earlier facet that may be coplanar with `f`, once each.
    fn candidates(&self, f: &Facet, out: &mut Vec<usize>) {
        out.clear();
        if self.scan_all {
            out.extend_from_slice(&self.all);
            return;
        }
        if f.zero && self.zero_rejected {
            // A zero query fails the first test against any finite normal, so only a facet
            // with a non-finite normal (which is in `loose`) can pair with it.
            out.extend_from_slice(&self.loose);
            return;
        }
        if f.loose {
            out.extend_from_slice(&self.all);
            return;
        }
        out.extend_from_slice(&self.loose);
        let [kx, ky, kz, kd] = self.key(f);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for dd in -1..=1 {
                        let cell = [
                            kx.saturating_add(dx),
                            ky.saturating_add(dy),
                            kz.saturating_add(dz),
                            kd.saturating_add(dd),
                        ];
                        match self.cells.get(&cell) {
                            Some(PlaneCell::List(members)) => out.extend_from_slice(members),
                            // `coplanar`'s last test is `bounds_overlap` of `f` on the member.
                            Some(PlaneCell::Bounds(bounds)) => {
                                bounds.extend_candidates(&f.min, &f.max, out);
                            }
                            None => {}
                        }
                    }
                }
            }
        }
    }
}

/// The earlier facets of one [`PlaneIndex`] cell: a list, or past [`GRID_MIN`] a
/// [`BoundsIndex`].
enum PlaneCell {
    List(Vec<usize>),
    /// Boxed, so a cell in the map stays the size of a list.
    Bounds(Box<BoundsIndex>),
}

/// Boxes of at most this many members are scanned in turn; a larger set gets a grid.
const GRID_MIN: usize = 64;

/// A box that covers more grid cells than this is kept in the `wide` list, which every query
/// reads, and a query that covers more than this scans every member.
const GRID_MAX_CELLS: i64 = 64;

/// Boxes keyed by bounds, so a query finds the members whose bounds can meet its own without
/// scanning them all. A plain list at first; past [`GRID_MIN`] members it gets a uniform grid
/// whose cell width is the median widest extent of the members, at least `4 * tol`.
pub(super) struct BoundsIndex {
    tol: f32,
    /// Each member's index in the decal pass and its bounds.
    members: Vec<(usize, [f32; 3], [f32; 3])>,
    grid: Option<BoundsGrid>,
}

/// The grid of a [`BoundsIndex`]: by cell, the `at` of each member that covers it and the
/// lowest cell of the member's cover, so a query reports a member from one cell only.
struct BoundsGrid {
    cell: f32,
    cells: HashMap<[i64; 3], Vec<GridEntry>, FxBuild>,
    wide: Vec<usize>,
}

/// A member's `at` and the lowest cell of its cover.
type GridEntry = (usize, [i64; 3]);

/// The number of grid cells the box `lo..=hi` covers.
fn cells_covered(lo: [i64; 3], hi: [i64; 3]) -> i64 {
    lo.iter().zip(hi).fold(1, |n, (&a, b)| {
        n.saturating_mul(b.saturating_sub(a).saturating_add(1))
    })
}

impl BoundsGrid {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a float-to-int cast saturates, so an out-of-range cell index clamps to the extreme cell, and the cover stays monotone"
    )]
    fn index(&self, x: f32) -> i64 {
        (x / self.cell).floor() as i64
    }

    /// Adds member `at`, with bounds `min..=max` widened by `tol`, to every cell it covers.
    fn insert(&mut self, at: usize, min: [f32; 3], max: [f32; 3], tol: f32) {
        // The widened bounds `bounds_overlap` compares a query with, by the same expressions.
        let lo = min.map(|x| x - tol);
        let hi = max.map(|x| x + tol);
        if !lo.iter().chain(&hi).all(|x| x.is_finite()) {
            self.wide.push(at);
            return;
        }
        let (lo, hi) = (lo.map(|x| self.index(x)), hi.map(|x| self.index(x)));
        if cells_covered(lo, hi) > GRID_MAX_CELLS {
            self.wide.push(at);
            return;
        }
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    self.cells.entry([x, y, z]).or_default().push((at, lo));
                }
            }
        }
    }
}

impl BoundsIndex {
    /// An empty index for members tested with `tol`.
    pub(super) fn new(tol: f32) -> Self {
        Self {
            tol,
            members: Vec::new(),
            grid: None,
        }
    }

    pub(super) fn insert(&mut self, at: usize, min: [f32; 3], max: [f32; 3]) {
        self.members.push((at, min, max));
        let tol = self.tol;
        match self.grid.as_mut() {
            Some(grid) => grid.insert(at, min, max, tol),
            // A tolerance that is not finite and non-negative keeps the plain list, which is
            // always exact: the cover below relies on `min - tol` not passing `max + tol`.
            None if self.members.len() > GRID_MIN && tol >= 0.0 && tol.is_finite() => {
                self.grid = Some(self.build_grid());
            }
            None => {}
        }
    }

    fn build_grid(&self) -> BoundsGrid {
        let mut widths: Vec<f32> = self
            .members
            .iter()
            .filter(|(_, min, max)| min.iter().chain(max).all(|x| x.is_finite()))
            .map(|(_, min, max)| {
                max.iter()
                    .zip(min)
                    .map(|(hi, lo)| hi - lo)
                    .fold(0.0, f32::max)
            })
            .collect();
        widths.sort_unstable_by(f32::total_cmp);
        let median = widths.get(widths.len() / 2).copied().unwrap_or(1.0);
        let cell = median.max(4.0 * self.tol);
        let mut grid = BoundsGrid {
            cell: if cell.is_finite() && cell > 0.0 {
                cell
            } else {
                1.0
            },
            cells: HashMap::default(),
            wide: Vec::new(),
        };
        for &(at, min, max) in &self.members {
            grid.insert(at, min, max, self.tol);
        }
        grid
    }

    /// Fills `out` with the `at` of each member whose bounds may meet `min..=max`, each once.
    /// Every member that meets the box within `tol` (`bounds_overlap` of the box on the member)
    /// is among them; a member that does not may be too.
    pub(super) fn candidates(&self, min: &[f32; 3], max: &[f32; 3], out: &mut Vec<usize>) {
        out.clear();
        self.extend_candidates(min, max, out);
    }

    /// [`Self::candidates`], appended to `out`.
    fn extend_candidates(&self, min: &[f32; 3], max: &[f32; 3], out: &mut Vec<usize>) {
        let Some(grid) = &self.grid else {
            out.extend(self.members.iter().map(|m| m.0));
            return;
        };
        if !min.iter().chain(max).all(|x| x.is_finite()) {
            out.extend(self.members.iter().map(|m| m.0));
            return;
        }
        let (lo, hi) = (min.map(|x| grid.index(x)), max.map(|x| grid.index(x)));
        if cells_covered(lo, hi) > GRID_MAX_CELLS {
            out.extend(self.members.iter().map(|m| m.0));
            return;
        }
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    let Some(bucket) = grid.cells.get(&[x, y, z]) else {
                        continue;
                    };
                    // The member's cover and the query's meet in a box whose lowest cell is
                    // the larger of their lowest cells; report the member from that cell.
                    out.extend(bucket.iter().filter_map(|&(at, first)| {
                        let corner = [
                            first[0].max(lo[0]),
                            first[1].max(lo[1]),
                            first[2].max(lo[2]),
                        ];
                        (corner == [x, y, z]).then_some(at)
                    }));
                }
            }
        }
        out.extend_from_slice(&grid.wide);
    }
}

/// Determines whether two polygons share an identical supporting geometric plane per Invariant `[I5]`.
///
/// Criteria, on each polygon's [`front_normal`]:
/// 1. Parallel unit normals: `dot(n_a, n_b) >= 1.0 - normal_tol`
/// 2. Identical plane distance: `|dot(n_a, v_a0) - dot(n_b, v_b0)| <= plane_tol`
/// 3. Spatial bounding box overlap within `plane_tol`.
#[cfg(test)]
#[must_use]
pub(crate) fn is_coplanar_facet(
    poly_a: &RawPolygon,
    poly_b: &RawPolygon,
    normal_tol: f32,
    plane_tol: f32,
) -> bool {
    coplanar(
        &Facet::of(poly_a),
        &Facet::of(poly_b),
        normal_tol,
        plane_tol,
    )
}

/// Unit normal of the side of `poly` that survives back-face culling (`FrontFace::Cw`): the
/// side from which its vertices wind clockwise, opposite their edge cross product. A line, a
/// sphere or block (a screen disc or square facing the eye) or a polygon of fewer than three vertices has no side
/// and yields zero, so it is never a decal nor the facet a decal lies on, and a line is a decal
/// only by lying on one.
#[must_use]
pub(crate) fn front_normal(poly: &RawPolygon) -> [f32; 3] {
    if poly.vertices.len() < 3
        || poly.flags & VERTEX_FLAG_LINE != 0
        || poly.sphere
        || is_sphere_corner(poly.flags)
    {
        return [0.0; 3];
    }
    compute_polygon_normal(&poly.vertices).map(|c| -c)
}

/// `poly` flagged as a decal, its vertices and shading normal unchanged.
#[must_use]
pub(crate) fn mark_decal(poly: &RawPolygon) -> RawPolygon {
    RawPolygon {
        flags: poly.flags | DECAL_FLAG_BIT,
        is_decal: true,
        ..poly.clone()
    }
}

/// Candidate comparisons each decal pass makes before it stops looking. Polygons that all
/// overlap in one plane, as a looping stream emits, would otherwise cost the square of their
/// count. The most counted over the 3,664 distinct models of the cloud data root, in Lenient
/// mode, is 43,488, so this leaves a margin of over 90x.
const DECAL_COMPARISONS: usize = 1 << 22;

/// Scans the polygon stream in draw order, flagging coplanar decals per `[I5]`.
///
/// A polygon is a decal when it is coplanar with an earlier polygon in the stream and their
/// bounds meet. A [`VERTEX_FLAG_LINE`] segment is a decal when it lies on an earlier decal, so
/// it draws after that decal as `PLAYONE` draws it (`research/parity/drawing/render-model.md` section
/// 3). No polygon moves: the renderer's decal pass draws decals in stream order. Polygons past
/// [`DECAL_COMPARISONS`] are left as the input flags them.
#[must_use]
pub(crate) fn identify_coplanar_decals(
    polygons: &[RawPolygon],
    normal_tol: f32,
    plane_tol: f32,
) -> Vec<RawPolygon> {
    let mut out: Vec<RawPolygon> = Vec::with_capacity(polygons.len());
    let mut facets: Vec<Facet> = Vec::with_capacity(polygons.len());
    let mut index = PlaneIndex::new(normal_tol, plane_tol);
    let mut decal_boxes = BoundsIndex::new(plane_tol);
    let mut candidates = Vec::new();
    let mut comparisons = DECAL_COMPARISONS;
    for curr in polygons {
        let facet = Facet::of(curr);
        let is_decal = if comparisons == 0 {
            false
        } else if curr.flags & VERTEX_FLAG_LINE != 0 {
            decal_boxes.candidates(&facet.min, &facet.max, &mut candidates);
            candidates.iter().any(|&prev| {
                facets
                    .get(prev)
                    .is_some_and(|base| line_on_facet(curr, &facet, base, plane_tol))
            })
        } else {
            index.candidates(&facet, &mut candidates);
            candidates.iter().any(|&prev| {
                facets
                    .get(prev)
                    .is_some_and(|base| coplanar(&facet, base, normal_tol, plane_tol))
            })
        };
        comparisons = comparisons.saturating_sub(candidates.len());
        candidates.clear();
        let at = out.len();
        let polygon = if is_decal {
            mark_decal(curr)
        } else {
            curr.clone()
        };
        index.insert(at, &facet, &facets);
        // A line reads an earlier polygon's `is_decal` as output, which an input may already set.
        if polygon.is_decal && is_line_facet(&facet) {
            decal_boxes.insert(at, facet.min, facet.max);
        }
        facets.push(facet);
        out.push(polygon);
    }
    out
}

/// Puts in each `ZLINETO` segment's `normal` the front normal of the face it is drawn on: the
/// latest earlier filled polygon, not pre-shaded, whose plane and bounds both hold both ends,
/// within `plane_tol`. A segment that only reaches off a face, such as a pier's leg, is not on
/// it. A dot, a pre-shaded segment and a segment on no such face keep their zero normal.
/// Segments past [`DECAL_COMPARISONS`] get none.
pub(crate) fn set_line_host_normals(polygons: &mut [RawPolygon], plane_tol: f32) {
    let mut facets: Vec<Facet> = Vec::with_capacity(polygons.len());
    let mut hosts = BoundsIndex::new(plane_tol);
    let mut candidates = Vec::new();
    let mut comparisons = DECAL_COMPARISONS;
    for (at, poly) in polygons.iter_mut().enumerate() {
        let facet = Facet::of(poly);
        let lit = poly.flags & VERTEX_FLAG_PRESHADED == 0;
        if poly.flags & VERTEX_FLAG_LINE == 0 {
            if lit && is_line_facet(&facet) {
                hosts.insert(at, facet.min, facet.max);
            }
        } else if lit
            && comparisons > 0
            && matches!(poly.vertices[..], [a, b] if a.map(f32::to_bits) != b.map(f32::to_bits))
        {
            hosts.candidates(&facet.min, &facet.max, &mut candidates);
            comparisons = comparisons.saturating_sub(candidates.len());
            let host = candidates
                .iter()
                .filter_map(|&prev| Some((prev, facets.get(prev)?)))
                .filter(|&(_, base)| {
                    line_on_facet(poly, &facet, base, plane_tol)
                        && bounds_hold(base, &facet, plane_tol)
                })
                .max_by_key(|&(prev, _)| prev);
            if let Some((_, base)) = host {
                poly.normal = base.normal;
            }
        }
        facets.push(facet);
    }
}

/// Whether the bounds of `inner` lie within those of `outer`, within `tol`.
fn bounds_hold(outer: &Facet, inner: &Facet, tol: f32) -> bool {
    inner.min.iter().zip(outer.min).all(|(&i, o)| i >= o - tol)
        && inner.max.iter().zip(outer.max).all(|(&i, o)| i <= o + tol)
}

/// Which polygons of `polygons` (stream order, decals flagged by
/// [`identify_coplanar_decals`]) are in a decal tie: a filled decal that overlaps an earlier
/// coplanar filled polygon within their plane, and each such earlier polygon. A decal whose
/// bounds only touch its base's is in none. Decals past [`DECAL_COMPARISONS`] tie nothing.
#[must_use]
pub(crate) fn decal_ties(polygons: &[RawPolygon], normal_tol: f32, plane_tol: f32) -> Vec<bool> {
    let filled = |p: &RawPolygon| p.flags & VERTEX_FLAG_LINE == 0;
    let mut ties = vec![false; polygons.len()];
    let mut facets: Vec<Facet> = Vec::with_capacity(polygons.len());
    let mut index = PlaneIndex::new(normal_tol, plane_tol);
    let mut candidates = Vec::new();
    let mut comparisons = DECAL_COMPARISONS;
    for (at, decal) in polygons.iter().enumerate() {
        let facet = Facet::of(decal);
        if decal.is_decal && filled(decal) && comparisons > 0 {
            index.candidates(&facet, &mut candidates);
            comparisons = comparisons.saturating_sub(candidates.len());
            let axis = normal_axis(facet.normal);
            let mut tied = false;
            for &base in &candidates {
                let Some(base_facet) = facets.get(base) else {
                    continue;
                };
                if coplanar(&facet, base_facet, normal_tol, plane_tol)
                    && bounds_overlap_in_plane(axis, &facet, base_facet, plane_tol)
                {
                    if let Some(tie) = ties.get_mut(base) {
                        *tie = true;
                    }
                    tied = true;
                }
            }
            if let Some(tie) = ties.get_mut(at) {
                *tie |= tied;
            }
        }
        if filled(decal) {
            index.insert(at, &facet, &facets);
        }
        facets.push(facet);
    }
    ties
}

/// Whether the bounds of `a` and `b` overlap by more than `tol` along both axes other than
/// the one nearest `a`'s front normal, so they share area in their plane, not just an edge.
///
/// The all-pairs oracle of the tests: the decal pass reads the same test off stored [`Facet`]s
/// in [`bounds_overlap_in_plane`].
#[cfg(test)]
pub(super) fn overlaps_in_plane(a: &RawPolygon, b: &RawPolygon, tol: f32) -> bool {
    let normal_axis = front_normal(a)
        .iter()
        .enumerate()
        .max_by(|(_, p), (_, q)| p.abs().total_cmp(&q.abs()))
        .map_or(0, |(axis, _)| axis);
    let (min_a, max_a) = polygon_bounds(a);
    let (min_b, max_b) = polygon_bounds(b);
    min_a
        .iter()
        .zip(max_a)
        .zip(min_b.iter().zip(max_b))
        .enumerate()
        .filter(|&(axis, _)| axis != normal_axis)
        .all(|(_, ((&lo_a, hi_a), (&lo_b, hi_b)))| lo_a < hi_b - tol && hi_a > lo_b + tol)
}

/// The axis of `normal`'s largest magnitude by `total_cmp`, the last on a tie, as
/// [`overlaps_in_plane`] picks it.
fn normal_axis(normal: [f32; 3]) -> usize {
    normal
        .iter()
        .enumerate()
        .max_by(|(_, p), (_, q)| p.abs().total_cmp(&q.abs()))
        .map_or(0, |(axis, _)| axis)
}

/// Whether the stored bounds of `a` and `b` overlap by more than `tol` along both axes other
/// than `axis`, the [`normal_axis`] of `a`'s front normal.
fn bounds_overlap_in_plane(axis: usize, a: &Facet, b: &Facet, tol: f32) -> bool {
    a.min
        .iter()
        .zip(a.max)
        .zip(b.min.iter().zip(b.max))
        .enumerate()
        .filter(|&(i, _)| i != axis)
        .all(|(_, ((&lo_a, hi_a), (&lo_b, hi_b)))| lo_a < hi_b - tol && hi_a > lo_b + tol)
}

/// Whether every end of `line` lies within `plane_tol` of `facet`'s front plane and their
/// bounds meet. A facet without a front side (a line, or fewer than three vertices) has none.
///
/// The all-pairs oracle of the tests: the decal pass reads the same test off stored [`Facet`]s
/// in [`line_on_facet`].
#[cfg(test)]
pub(super) fn line_lies_on_facet(line: &RawPolygon, facet: &RawPolygon, plane_tol: f32) -> bool {
    let Some(f0) = facet.vertices.first() else {
        return false;
    };
    let n = front_normal(facet);
    if n[0] * n[0] + n[1] * n[1] + n[2] * n[2] < 0.5 {
        return false;
    }
    let d = n[0] * f0[0] + n[1] * f0[1] + n[2] * f0[2];
    if !line
        .vertices
        .iter()
        .all(|v| (n[0] * v[0] + n[1] * v[1] + n[2] * v[2] - d).abs() <= plane_tol)
    {
        return false;
    }
    let (min_a, max_a) = polygon_bounds(line);
    let (min_b, max_b) = polygon_bounds(facet);
    bounds_overlap(&min_a, &max_a, &min_b, &max_b, plane_tol)
}

/// Whether `facet` can carry a line: [`line_lies_on_facet`] rejects a normal whose squared
/// length is below one half, and a facet with no vertex.
fn is_line_facet(facet: &Facet) -> bool {
    let n = facet.normal;
    let norm_sq = n[0] * n[0] + n[1] * n[1] + n[2] * n[2];
    // The negation of `< 0.5` in the test: a NaN squared length is not rejected.
    facet.has_vertex && (norm_sq >= 0.5 || norm_sq.is_nan())
}

/// [`line_lies_on_facet`] of `line` (its stored `line_facet`) on the decal `base`, reading
/// `base`'s stored normal, offset and bounds. `Facet::of` evaluates each with the expression
/// the function uses, so the result is the same.
fn line_on_facet(line: &RawPolygon, line_facet: &Facet, base: &Facet, plane_tol: f32) -> bool {
    if !is_line_facet(base) {
        return false;
    }
    let (n, d) = (base.normal, base.offset);
    if !line
        .vertices
        .iter()
        .all(|v| (n[0] * v[0] + n[1] * v[1] + n[2] * v[2] - d).abs() <= plane_tol)
    {
        return false;
    }
    bounds_overlap(
        &line_facet.min,
        &line_facet.max,
        &base.min,
        &base.max,
        plane_tol,
    )
}
