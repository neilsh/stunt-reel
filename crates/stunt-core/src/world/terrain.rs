//! Terrain: `MAP.BIN` patch geometry, the terrain surface queries and the ground plane.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::anchor::AnchorPoint;
use crate::contracts::{SCENERY_TERRAIN, SodModelIr, SodVertex, VERTEX_FLAG_LINE, arena_index};

use super::map_bin::MapArea;
use super::mesh::{FLAGS_UNSHADED, UP};

/// The plane `normal . p = offset`, with a unit `normal` that points up (`normal[1] > 0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundPlane {
    /// Unit normal, `+Y` component positive per `[I1]`.
    pub normal: [f32; 3],
    /// `normal . p` for every point `p` of the plane.
    pub offset: f32,
}

impl GroundPlane {
    /// The level plane `y = 0`.
    pub const LEVEL_ZERO: Self = Self {
        normal: [0.0, 1.0, 0.0],
        offset: 0.0,
    };

    /// The plane through three points; `None` when they are collinear or the plane is
    /// vertical.
    #[must_use]
    pub fn through(p: [f32; 3], q: [f32; 3], r: [f32; 3]) -> Option<Self> {
        let u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        let v = [r[0] - p[0], r[1] - p[1], r[2] - p[2]];
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if len < 1e-12 || n[1].abs() < 1e-6 * len {
            return None;
        }
        let s = len.copysign(n[1]);
        let normal = [n[0] / s, n[1] / s, n[2] / s];
        let offset = normal[0] * p[0] + normal[1] * p[1] + normal[2] * p[2];
        Some(Self { normal, offset })
    }

    /// Height of the plane at `(x, z)`.
    #[must_use]
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        let [nx, ny, nz] = self.normal;
        (self.offset - nx * x - nz * z) / ny
    }

    /// Column-major matrix that moves each point straight down (along `-Y`) onto this plane
    /// raised `lift` metres along its normal, keeping its `x` and `z`. PLAYONE's shadow draw
    /// does the same to the object matrix: `0x1C0D` replaces its Y row with
    /// `-(a*row0 + c*row2) / b` (`research/playone-exe/actor-shadow.md`).
    #[must_use]
    pub fn flatten_matrix(&self, lift: f32) -> [f32; 16] {
        let [nx, ny, nz] = self.normal;
        [
            1.0,
            -nx / ny,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            -nz / ny,
            1.0,
            0.0,
            0.0,
            (self.offset + lift) / ny,
            0.0,
            1.0,
        ]
    }
}

/// The corners of a `MAP.BIN` patch in `[I1]` metres, or `None` unless it has three or more
/// corners that are all valid anchor points.
pub(super) fn patch_corners(
    pts: &[[f32; 3]],
    anchors: &[AnchorPoint],
    area: &MapArea,
) -> Option<Vec<[f32; 3]>> {
    if area.verts.len() < 3
        || !area
            .verts
            .iter()
            .all(|&idx| anchors.get(idx).is_some_and(AnchorPoint::is_valid))
    {
        return None;
    }
    area.verts
        .iter()
        .map(|&idx| pts.get(idx).copied())
        .collect()
}

/// A patch whose corners all lie on, and inside, an earlier patch of another colour is an
/// overlay: `PLAYONE` paints each ground leaf over the ones drawn before it, so the later one
/// shows, where our depth test would break the exact tie by rounding.
///
/// Returns one flag per area. The test uses the fans [`push_terrain`] draws, within
/// [`GROUND_LIE_TOLERANCE`] of the earlier patch's plane. Why:
/// `research/playone-exe/world-scene-residuals.md` section 6.5.
pub(super) fn terrain_overlays(anchors: &[AnchorPoint], map_areas: &[MapArea]) -> Vec<bool> {
    let pts: Vec<[f32; 3]> = anchors.iter().map(AnchorPoint::register_position).collect();
    let corners: Vec<Option<Vec<[f32; 3]>>> = map_areas
        .iter()
        .map(|area| patch_corners(&pts, anchors, area))
        .collect();
    let mut overlays = vec![false; map_areas.len()];
    for (j, (area, later)) in map_areas.iter().zip(&corners).enumerate() {
        let Some(later) = later else { continue };
        let Some(flags) = overlays.get_mut(j) else {
            continue;
        };
        *flags = map_areas
            .iter()
            .zip(&corners)
            .take(j)
            .any(|(earlier_area, earlier)| {
                earlier_area.color != area.color
                    && earlier
                        .as_deref()
                        .is_some_and(|earlier| lies_on(later, earlier))
            });
    }
    overlays
}

/// Whether every corner of `poly` is over a triangle of `base`'s fan, within
/// [`GROUND_LIE_TOLERANCE`] of its height there.
fn lies_on(poly: &[[f32; 3]], base: &[[f32; 3]]) -> bool {
    let Some((first, rest)) = base.split_first() else {
        return false;
    };
    poly.iter().all(|p| {
        rest.iter().zip(rest.iter().skip(1)).any(|(b, c)| {
            height_over(&[*first, *b, *c], p[0], p[2])
                .is_some_and(|h| (h - p[1]).abs() <= GROUND_LIE_TOLERANCE)
        })
    })
}

/// A flat prop model's plan bounds, model-local: x and z of its extent's min and max.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ModelFlat {
    pub(super) min: [f32; 2],
    pub(super) max: [f32; 2],
}

/// `model`'s plan bounds when it is flat (its extent's y span within
/// [`GROUND_FLAT_TOLERANCE`]); `None` otherwise or when it has no vertex.
pub(super) fn model_flat(model: &SodModelIr) -> Option<ModelFlat> {
    let extent = model.extent()?;
    if extent.max[1] - extent.min[1] > GROUND_FLAT_TOLERANCE {
        return None;
    }
    Some(ModelFlat {
        min: [extent.min[0], extent.min[2]],
        max: [extent.max[0], extent.max[2]],
    })
}

/// The world vertices of each flat prop whose every vertex lies on, and inside, one earlier
/// flat prop of `props` (in their order), each snapped onto that prop's face; `None` for every
/// other placement. `props` holds each placement's shape and position (`base_y` included), or
/// `None` for one with no shape; `flats[i]` is [`model_flat`] of `props[i]`'s model. Why:
/// `research/playone-exe/world-scene-ground-pass.md` section 6.9.
pub(super) fn prop_overlay_vertices(
    props: &[Option<(&SodModelIr, [f32; 3])>],
    flats: &[Option<ModelFlat>],
) -> Vec<Option<Vec<[f32; 3]>>> {
    struct Flat {
        index: usize,
        vertices: Vec<[f32; 3]>,
        triangles: Vec<[[f32; 3]; 3]>,
        min: [f32; 2],
        max: [f32; 2],
    }
    let flats: Vec<Flat> = props
        .iter()
        .enumerate()
        .filter_map(|(index, prop)| {
            let (model, pos) = (*prop)?;
            let flat = (*flats.get(index)?)?;
            let vertices: Vec<[f32; 3]> = model
                .vertices
                .iter()
                .map(|v| {
                    [
                        v.position[0] + pos[0],
                        v.position[1] + pos[1],
                        v.position[2] + pos[2],
                    ]
                })
                .collect();
            let triangles = model
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .filter_map(|&[a, b, c]| {
                    let corner = |i: u32| vertices.get(usize::try_from(i).ok()?).copied();
                    Some([corner(a)?, corner(b)?, corner(c)?])
                })
                .collect();
            Some(Flat {
                index,
                min: [flat.min[0] + pos[0], flat.min[1] + pos[2]],
                max: [flat.max[0] + pos[0], flat.max[1] + pos[2]],
                vertices,
                triangles,
            })
        })
        .collect();
    // Each flat's plan box, as a triangle spanning it, in a grid: an earlier flat whose box
    // holds a later one's is in the cell of the later's min corner. A box the grid leaves out
    // (not finite) is tried for every later flat.
    let boxes: Vec<[[f32; 3]; 3]> = flats
        .iter()
        .map(|flat| {
            let ([x0, z0], [x1, z1]) = (flat.min, flat.max);
            [[x0, 0.0, z0], [x1, 0.0, z1], [x0, 0.0, z1]]
        })
        .collect();
    let box_grid = TerrainGrid::new(&boxes);
    // A grid too large to build is empty: then every box is tried.
    let unindexed: Vec<u32> = (0..)
        .zip(&boxes)
        .filter_map(|(index, box_)| {
            (box_grid.cells.is_empty() || padded_bounds(box_).is_none()).then_some(index)
        })
        .collect();
    // Each earlier flat's triangles by plan cell, built the first time a later flat lies in it.
    let mut grids: Vec<Option<TerrainGrid>> = vec![None; flats.len()];
    let mut candidates: Vec<u32> = Vec::new();
    let mut out = vec![None; props.len()];
    for (j, later) in flats.iter().enumerate() {
        candidates.clear();
        candidates.extend_from_slice(box_grid.cell(later.min[0], later.min[1]));
        candidates.extend_from_slice(&unindexed);
        candidates.sort_unstable();
        candidates.dedup();
        // Ascending, so the first earlier flat that holds it is the old scan's.
        let earlier_ones = candidates
            .iter()
            .map(|&k| k as usize)
            .take_while(|&k| k < j);
        let snapped = earlier_ones.into_iter().find_map(|k| {
            let earlier = flats.get(k)?;
            let inside = |k: usize| {
                let (lo, hi) = (later.min.get(k), later.max.get(k));
                let (elo, ehi) = (earlier.min.get(k), earlier.max.get(k));
                matches!((lo, hi, elo, ehi), (Some(lo), Some(hi), Some(elo), Some(ehi))
                    if *lo >= *elo - 1e-3 && *hi <= *ehi + 1e-3)
            };
            if !(inside(0) && inside(1)) {
                return None;
            }
            let grid = grids
                .get_mut(k)?
                .get_or_insert_with(|| TerrainGrid::new(&earlier.triangles));
            later
                .vertices
                .iter()
                .map(|p| height_on(&earlier.triangles, grid, *p).map(|h| [p[0], h, p[2]]))
                .collect::<Option<Vec<_>>>()
        });
        if let (Some(snapped), Some(slot)) = (snapped, out.get_mut(later.index)) {
            *slot = Some(snapped);
        }
    }
    out
}

/// The height at `p`'s `x, z` of the triangle of `triangles` over it whose height there is
/// nearest `p`'s, when that is within [`GROUND_LIE_TOLERANCE`] of it; the first such of
/// equals. `grid` indexes `triangles`.
fn height_on(triangles: &[[[f32; 3]; 3]], grid: &TerrainGrid, p: [f32; 3]) -> Option<f32> {
    grid.cell(p[0], p[2])
        .iter()
        .filter_map(|&index| height_over(triangles.get(index as usize)?, p[0], p[2]))
        .filter(|h| (h - p[1]).abs() <= GROUND_LIE_TOLERANCE)
        .min_by(|h, k| (h - p[1]).abs().total_cmp(&(k - p[1]).abs()))
}

/// How far from `base_y`, in metres, a vertex may lie and still be on the ground plane.
const GROUND_PLANE_TOLERANCE: f32 = 1e-4;

/// Whether every height of `ys`, each relative to `base_y`, lies on the ground plane.
pub(super) fn on_ground_plane(mut ys: impl Iterator<Item = f32>) -> bool {
    ys.all(|y| y.abs() <= GROUND_PLANE_TOLERANCE)
}

/// Whether every corner height of a prop face, each relative to `base_y`, lies within
/// [`GROUND_LIE_TOLERANCE`] of the ground plane, so the ground pass paints the face in walk
/// order rather than letting depth rounding settle it against ground painted earlier. Why:
/// `research/playone-exe/world-scene-ground-pass.md` section 6.8.
pub(super) fn lies_on_ground_plane(mut ys: impl Iterator<Item = f32>) -> bool {
    ys.all(|y| y.abs() <= GROUND_LIE_TOLERANCE)
}

/// Which `MAP.BIN` patches [`push_terrain`] appends.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Patches {
    /// Every patch flat on the ground plane, overlay or not.
    Flat,
    /// The patches off the ground plane whose [`terrain_overlays`] flag is `overlay`.
    Raised { overlay: bool },
}

/// Appends one fan-triangulated polygon per `MAP.BIN` patch of `patches` whose corners are
/// all valid anchor points, lifted by `base_y`, in `MAP.BIN` order, leaving out the areas
/// `include` refuses (by index in `map_areas`).
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "the patch build's inputs and the run list it appends to"
)]
pub(super) fn push_terrain(
    ir: &mut SodModelIr,
    anchors: &[AnchorPoint],
    map_areas: &[MapArea],
    overlays: &[bool],
    patches: Patches,
    base_y: f32,
    include: &dyn Fn(usize) -> bool,
    runs: &mut Vec<TerrainRun>,
) {
    let pts: Vec<[f32; 3]> = anchors.iter().map(AnchorPoint::register_position).collect();
    for (index, (area, &is_overlay)) in map_areas.iter().zip(overlays).enumerate() {
        if !include(index) {
            continue;
        }
        let Some(corners) = patch_corners(&pts, anchors, area) else {
            continue;
        };
        let wanted = if on_ground_plane(corners.iter().map(|p| p[1])) {
            Patches::Flat
        } else {
            Patches::Raised {
                overlay: is_overlay,
            }
        };
        if wanted != patches {
            continue;
        }
        let &[p0, p1, p2, ..] = corners.as_slice() else {
            continue;
        };
        let v01 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let v02 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let norm = [
            v01[1] * v02[2] - v01[2] * v02[1],
            v01[2] * v02[0] - v01[0] * v02[2],
            v01[0] * v02[1] - v01[1] * v02[0],
        ];
        let len = (norm[0] * norm[0] + norm[1] * norm[1] + norm[2] * norm[2]).sqrt();
        let normal = if len > 1e-6 {
            [norm[0] / len, norm[1] / len, norm[2] / len]
        } else {
            UP
        };

        let start = arena_index(ir.vertices.len());
        if let Ok(area) = u16::try_from(index) {
            runs.push(TerrainRun {
                first_vertex: start,
                area,
                across: Vec::new(),
            });
        }
        for p in corners {
            ir.vertices.push(SodVertex {
                position: [p[0], p[1] + base_y, p[2]],
                normal,
                palette_index: area.color,
                flags: FLAGS_UNSHADED,
                scenery_class: SCENERY_TERRAIN,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            });
        }
        for k in 1..(arena_index(area.verts.len()) - 1) {
            ir.indices
                .extend_from_slice(&[start, start + k, start + k + 1]);
        }
    }
}

/// One terrain patch's vertices in the world mesh: a run of its corners, in the order of its
/// `MAP.BIN` area's anchors.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TerrainRun {
    /// The patch's first vertex in the world mesh; its corners follow it.
    pub first_vertex: u32,
    /// The patch's area: its index among the world's `MAP.BIN` areas.
    pub area: u16,
    /// For each corner `k`, the area across the patch's edge from corner `k` to corner
    /// `k + 1` (the last to the first): another area with both those anchors, or `None`.
    pub across: Vec<Option<u16>>,
}

/// `area`'s edges as anchor pairs, from each corner to the next and the last to the first.
fn corners(area: &MapArea) -> impl Iterator<Item = (usize, usize)> + '_ {
    let n = area.verts.len();
    (0..n).filter_map(move |k| {
        let next = k.saturating_add(1).checked_rem(n)?;
        Some((*area.verts.get(k)?, *area.verts.get(next)?))
    })
}

/// `runs` with each run's [`TerrainRun::across`] filled in from `map_areas`: the first other
/// area, in area order, whose polygon has both anchors of the edge.
pub(super) fn with_neighbours(mut runs: Vec<TerrainRun>, map_areas: &[MapArea]) -> Vec<TerrainRun> {
    let edge = |a: usize, b: usize| (a.min(b), a.max(b));
    let mut by_edge: HashMap<(usize, usize), Vec<u16>> = HashMap::new();
    for (index, area) in map_areas.iter().enumerate() {
        let Ok(index) = u16::try_from(index) else {
            break;
        };
        for (a, b) in corners(area) {
            by_edge.entry(edge(a, b)).or_default().push(index);
        }
    }
    for run in &mut runs {
        let Some(area) = map_areas.get(usize::from(run.area)) else {
            continue;
        };
        run.across = corners(area)
            .map(|(a, b)| {
                by_edge
                    .get(&edge(a, b))
                    .and_then(|areas| areas.iter().copied().find(|&other| other != run.area))
            })
            .collect();
    }
    runs
}

/// A prop whose vertices all lie in one horizontal plane no more than this far apart (metres)
/// can be a tile laid on the ground. The airfield tiles have none: their extent is 0.
const GROUND_FLAT_TOLERANCE: f32 = 0.05;
/// A flat prop whose every vertex over the terrain is within this many metres of it lies on
/// the ground. The tiles and markings measure at most 3 cm off (`SCENERY2.RES` #144-159 at
/// 8 mm, an apron at 3 cm); the nearest flat prop that hovers is 22 cm off.
const GROUND_LIE_TOLERANCE: f32 = 0.1;

/// The side, in metres, of a [`TerrainGrid`] cell; of 32, 64, 128 and 256 m, 128 and 256 m
/// built the kit island's INTRO and CTRY worlds fastest (#2460's journal entry).
const GRID_CELL: f32 = 128.0;

/// Terrain triangle indices bucketed by plan-space cell, for [`TerrainSurface`]'s point queries.
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct TerrainGrid {
    /// The xz corner of cell (0, 0).
    origin: [f32; 2],
    /// Cells across x; 0 for an empty grid (no triangle indexed).
    cols: usize,
    /// Cells along z; 0 for an empty grid.
    rows: usize,
    /// For each cell, row-major (`row * cols + col`), the indices of the triangles whose
    /// padded xz bounds touch it, ascending.
    cells: Vec<Vec<u32>>,
}

impl TerrainGrid {
    /// A grid over `triangles`, each in every cell its padded xz bounds touch.
    fn new<'a>(triangles: impl IntoIterator<Item = &'a [[f32; 3]; 3]>) -> Self {
        let triangles = triangles.into_iter();
        let mut bounds = Vec::with_capacity(triangles.size_hint().0);
        let mut min = [f32::INFINITY; 2];
        let mut max = [f32::NEG_INFINITY; 2];
        for triangle in triangles {
            let box_ = padded_bounds(triangle);
            if let Some([min_x, min_z, max_x, max_z]) = box_ {
                min = [min[0].min(min_x), min[1].min(min_z)];
                max = [max[0].max(max_x), max[1].max(max_z)];
            }
            bounds.push(box_);
        }
        if bounds.iter().all(Option::is_none) {
            return Self::default();
        }
        let Some(cols) = cell_count(max[0] - min[0]) else {
            return Self::default();
        };
        let Some(rows) = cell_count(max[1] - min[1]) else {
            return Self::default();
        };
        let Some(count) = cols.checked_mul(rows) else {
            return Self::default();
        };
        let mut cells = vec![Vec::new(); count];
        for (index, bounds) in bounds.iter().enumerate() {
            let Some([min_x, min_z, max_x, max_z]) = *bounds else {
                continue;
            };
            let Ok(index) = u32::try_from(index) else {
                break;
            };
            let rows_at = grid_cell(min_z, min[1], rows)..=grid_cell(max_z, min[1], rows);
            for row in rows_at {
                let cols_at = grid_cell(min_x, min[0], cols)..=grid_cell(max_x, min[0], cols);
                for column in cols_at {
                    if let Some(cell) =
                        cells.get_mut(row.saturating_mul(cols).saturating_add(column))
                    {
                        cell.push(index);
                    }
                }
            }
        }
        Self {
            origin: min,
            cols,
            rows,
            cells,
        }
    }

    /// The triangles whose padded xz bounds touch the cell containing `(x, z)`, ascending.
    fn cell(&self, x: f32, z: f32) -> &[u32] {
        if self.cells.is_empty() {
            return &[];
        }
        let Some(column) = cell_position(x, self.origin[0], self.cols) else {
            return &[];
        };
        let Some(row) = cell_position(z, self.origin[1], self.rows) else {
            return &[];
        };
        let Some(index) = row
            .checked_mul(self.cols)
            .and_then(|start| start.checked_add(column))
        else {
            return &[];
        };
        self.cells.get(index).map_or(&[], Vec::as_slice)
    }
}

/// The padded xz bounds `[min_x, min_z, max_x, max_z]` of `triangle`; `None` when an x or z
/// coordinate or the padded box is not finite.
fn padded_bounds(triangle: &[[f32; 3]; 3]) -> Option<[f32; 4]> {
    if triangle
        .iter()
        .any(|point| !point[0].is_finite() || !point[2].is_finite())
    {
        return None;
    }
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for point in triangle {
        min = [min[0].min(point[0]), min[1].min(point[2])];
        max = [max[0].max(point[0]), max[1].max(point[2])];
    }
    let pad = 1e-3 * (max[0] - min[0]).max(max[1] - min[1]) + 0.01;
    let bounds = [min[0] - pad, min[1] - pad, max[0] + pad, max[1] + pad];
    bounds
        .iter()
        .all(|value| value.is_finite())
        .then_some(bounds)
}

/// The number of cells a span of `span` metres covers; `None` when it cannot be indexed.
fn cell_count(span: f32) -> Option<usize> {
    let cells = (span / GRID_CELL).floor();
    if !cells.is_finite() || cells < 0.0 {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked non-negative above; an oversized count saturates and fails checked_add"
    )]
    let cells = cells as usize;
    cells.checked_add(1)
}

/// The cell coordinate of `value` along one axis, clamped into `0..count`.
fn grid_cell(value: f32, origin: f32, count: usize) -> usize {
    let cell = ((value - origin) / GRID_CELL).floor();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the padded bounds are non-negative; an oversized coordinate clamps below"
    )]
    let cell = cell as usize;
    cell.min(count.saturating_sub(1))
}

/// The cell coordinate of `value` along one axis, or `None` outside `count` cells from `origin`.
fn cell_position(value: f32, origin: f32, count: usize) -> Option<usize> {
    let cell = ((value - origin) / GRID_CELL).floor();
    if !cell.is_finite() || cell < 0.0 {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked non-negative above; a cell past the grid fails the range test"
    )]
    let cell = cell as usize;
    (cell < count).then_some(cell)
}

/// The terrain as a set of triangles, answering how high the ground is at a point.
///
/// Each `MAP.BIN` patch is fanned from its first corner, as `push_terrain` draws it. The default
/// has no triangles, so no point is over terrain.
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TerrainSurface {
    triangles: Vec<[[f32; 3]; 3]>,
    /// Each triangle's patch: its `MAP.BIN` area and its colour, a palette index.
    colours: Vec<(u16, u8)>,
    /// The world mesh's filled prop triangles lying on the terrain (fields, sand, roads), each
    /// with its palette index, in mesh order ([`Self::with_cover`]).
    cover: Vec<([[f32; 3]; 3], u8)>,
    /// The plan-space cells of `triangles`, for the point queries.
    grid: TerrainGrid,
    /// The plan-space cells of `cover`, built on first use ([`Self::index_cover`]).
    #[cfg_attr(feature = "serde", serde(skip))]
    cover_grid: OnceLock<TerrainGrid>,
}

impl TerrainSurface {
    /// The triangles of every `MAP.BIN` patch over `anchors`, lifted by `base_y`.
    pub(super) fn new(anchors: &[AnchorPoint], map_areas: &[MapArea], base_y: f32) -> Self {
        let pts: Vec<[f32; 3]> = anchors
            .iter()
            .map(|a| {
                let [x, y, z] = a.register_position();
                [x, y + base_y, z]
            })
            .collect();
        let mut triangles = Vec::new();
        let mut colours = Vec::new();
        for (index, area) in map_areas.iter().enumerate() {
            let Some(corners) = patch_corners(&pts, anchors, area) else {
                continue;
            };
            let [first, rest @ ..] = corners.as_slice() else {
                continue;
            };
            let Ok(index) = u16::try_from(index) else {
                continue;
            };
            for (&b, &c) in rest.iter().zip(rest.iter().skip(1)) {
                triangles.push([*first, b, c]);
                colours.push((index, area.color));
            }
        }
        Self::from_triangles(triangles, colours)
    }

    /// The surface over `triangles`, each with its patch and colour in `colours`.
    fn from_triangles(triangles: Vec<[[f32; 3]; 3]>, colours: Vec<(u16, u8)>) -> Self {
        let grid = TerrainGrid::new(&triangles);
        Self {
            triangles,
            colours,
            cover: Vec::new(),
            grid,
            cover_grid: OnceLock::new(),
        }
    }

    /// Keeps the filled prop triangles of `ir` whose corners all lie within
    /// [`GROUND_LIE_TOLERANCE`] of the terrain under them, for [`Self::cover_near`].
    #[must_use]
    pub(super) fn with_cover(mut self, ir: &SodModelIr) -> Self {
        for tri in ir.indices.as_chunks::<3>().0 {
            let [Some(a), Some(b), Some(c)] = tri.map(|i| ir.vertex(i)) else {
                continue;
            };
            let corners = [a, b, c];
            if corners
                .iter()
                .any(|v| v.scenery_class == SCENERY_TERRAIN || v.flags & VERTEX_FLAG_LINE != 0)
            {
                continue;
            }
            let lies = corners.iter().all(|v| {
                let [x, y, z] = v.position;
                self.height_near(x, z, y)
                    .is_some_and(|h| (h - y).abs() <= GROUND_LIE_TOLERANCE)
            });
            if lies {
                self.cover
                    .push((corners.map(|v| v.position), a.palette_index));
            }
        }
        self.cover_grid = OnceLock::new();
        self
    }

    /// The palette index of the last world-mesh prop triangle lying on the terrain over `(x, z)`
    /// within 0.2 m of height `y`; `None` where none is.
    #[must_use]
    pub fn cover_near(&self, x: f32, z: f32, y: f32) -> Option<u8> {
        let lies = |(t, _): &&([[f32; 3]; 3], u8)| {
            height_over(t, x, z).is_some_and(|h| (h - y).abs() <= 2.0 * GROUND_LIE_TOLERANCE)
        };
        let grid = self.index_cover();
        let found = if grid.cells.is_empty() {
            // Nothing to index, or bounds too wide to size a grid for: look at every one.
            self.cover.iter().rev().find(lies)
        } else {
            (grid.cell(x, z).iter().rev())
                .filter_map(|&index| self.cover.get(index as usize))
                .find(lies)
        };
        found.map(|&(_, colour)| colour)
    }

    /// Builds the grid [`Self::cover_near`] searches now rather than on its first call.
    pub(super) fn prepare_cover(&self) {
        self.index_cover();
    }

    /// The grid over `cover`, built once.
    fn index_cover(&self) -> &TerrainGrid {
        self.cover_grid
            .get_or_init(|| TerrainGrid::new(self.cover.iter().map(|(t, _)| t)))
    }

    /// The height of the terrain triangle over `(x, z)` that is nearest `y`, where several
    /// patches overlap in plan (a hillside over a lower coast patch). `None` off the map.
    fn height_near(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        self.triangle_near(x, z, y).map(|(_, height)| height)
    }

    /// The plane of the terrain triangle over `(x, z)` whose height there is nearest `y`.
    /// `None` off the map.
    #[must_use]
    pub fn plane_near(&self, x: f32, z: f32, y: f32) -> Option<GroundPlane> {
        let (t, _) = self.triangle_near(x, z, y)?;
        GroundPlane::through(t[0], t[1], t[2])
    }

    /// The patches over `(x, z)` level with the one whose height there is nearest `y`, each
    /// its `MAP.BIN` area and its palette index, in area order: overlapping flat patches, of
    /// which the walk paints one last. Empty off the map.
    #[must_use]
    pub fn colours_near(&self, x: f32, z: f32, y: f32) -> Vec<(u16, u8)> {
        const LEVEL: f32 = 0.05;
        let Some((_, height)) = self.index_near(x, z, y) else {
            return Vec::new();
        };
        let mut out: Vec<(u16, u8)> = self
            .grid
            .cell(x, z)
            .iter()
            .map(|&index| index as usize)
            .filter(|&i| {
                self.height_in(i, x, z)
                    .is_some_and(|h| (h - height).abs() <= LEVEL)
            })
            .filter_map(|i| self.colours.get(i).copied())
            .collect();
        out.dedup();
        out
    }

    /// The triangle over `(x, z)` whose height there is nearest `y`, with that height.
    fn triangle_near(&self, x: f32, z: f32, y: f32) -> Option<(&[[f32; 3]; 3], f32)> {
        let (index, height) = self.index_near(x, z, y)?;
        Some((self.triangles.get(index)?, height))
    }

    /// The index of the triangle over `(x, z)` whose height there is nearest `y`, with that
    /// height.
    fn index_near(&self, x: f32, z: f32, y: f32) -> Option<(usize, f32)> {
        self.grid
            .cell(x, z)
            .iter()
            .map(|&index| index as usize)
            .filter_map(|index| Some((index, self.height_in(index, x, z)?)))
            .min_by(|(_, p), (_, q)| (p - y).abs().total_cmp(&(q - y).abs()))
    }

    /// The height of triangle `index` over `(x, z)`; `None` when it is not over it.
    fn height_in(&self, index: usize, x: f32, z: f32) -> Option<f32> {
        height_over(self.triangles.get(index)?, x, z)
    }
}

#[cfg(test)]
impl TerrainSurface {
    /// `test_support::sloped_terrain`'s one triangle, rising along +x from `y = 10`.
    pub(crate) fn sloped() -> Self {
        let (anchors, areas) = super::test_support::sloped_terrain();
        Self::new(&anchors, &areas, 0.0)
    }

    /// No terrain, and one prop of `colour` lying on the level ground round the origin.
    pub(crate) fn covered(colour: u8) -> Self {
        let triangle = [
            [-50.0, 0.0, -50.0],
            [150.0, 0.0, -50.0],
            [-50.0, 0.0, 150.0],
        ];
        Self {
            cover: vec![(triangle, colour)],
            ..Self::default()
        }
    }
}

/// The height of triangle `t` over `(x, z)`; `None` when it is not over it.
fn height_over(t: &[[f32; 3]; 3], x: f32, z: f32) -> Option<f32> {
    // A point on a shared edge counts for both triangles.
    const EDGE_SLACK: f32 = -1e-4;
    let denom =
        (t[1][2] - t[2][2]) * (t[0][0] - t[2][0]) + (t[2][0] - t[1][0]) * (t[0][2] - t[2][2]);
    if denom.abs() < 1e-9 {
        return None;
    }
    let a = ((t[1][2] - t[2][2]) * (x - t[2][0]) + (t[2][0] - t[1][0]) * (z - t[2][2])) / denom;
    let b = ((t[2][2] - t[0][2]) * (x - t[2][0]) + (t[0][0] - t[2][0]) * (z - t[2][2])) / denom;
    let c = 1.0 - a - b;
    (a >= EDGE_SLACK && b >= EDGE_SLACK && c >= EDGE_SLACK)
        .then(|| a * t[0][1] + b * t[1][1] + c * t[2][1])
}

/// The world vertices of a ground-decal prop snapped onto the terrain; `None` for any other prop.
///
/// A ground decal is flat (within [`GROUND_FLAT_TOLERANCE`]), has terrain under at least one
/// vertex, and every such vertex lies within [`GROUND_LIE_TOLERANCE`] of it. Those vertices take
/// the ground height exactly; the rest stay at the placement. `pos` includes `base_y`; `flat` is
/// [`model_flat`] of `model`. Why: `research/playone-exe/world-scene.md` section 3 and
/// `research/playone-exe/world-scene-residuals.md` section 6.
pub(super) fn ground_decal_vertices(
    model: &SodModelIr,
    flat: Option<ModelFlat>,
    pos: [f32; 3],
    surface: &TerrainSurface,
) -> Option<Vec<[f32; 3]>> {
    flat?;
    let mut snapped = Vec::with_capacity(model.vertices.len());
    let mut on_terrain = false;
    for v in &model.vertices {
        let p = [
            v.position[0] + pos[0],
            v.position[1] + pos[1],
            v.position[2] + pos[2],
        ];
        match surface.height_near(p[0], p[2], p[1]) {
            Some(h) if (h - p[1]).abs() <= GROUND_LIE_TOLERANCE => {
                on_terrain = true;
                snapped.push([p[0], h, p[2]]);
            }
            Some(_) => return None,
            // Off the terrain a vertex keeps its height: decals carry no `[I5]` lift.
            None => snapped.push(p),
        }
    }
    on_terrain.then_some(snapped)
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{sloped_terrain, square_prop};
    use super::*;

    /// Triangles and, for each, its patch's area and colour.
    type Squares = (Vec<[[f32; 3]; 3]>, Vec<(u16, u8)>);

    /// A 10 m square at height 0 from `(0, 0)`, as two triangles of area `area` and colour
    /// `colour`.
    fn square(area: u16, colour: u8) -> Squares {
        let (a, b, c, d) = (
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 0.0, 10.0],
            [0.0, 0.0, 10.0],
        );
        (vec![[a, b, c], [a, c, d]], vec![(area, colour); 2])
    }

    /// A patch past the last `u16` area index is left out, as [`push_terrain`] leaves out
    /// its run.
    #[test]
    fn a_patch_past_the_last_area_index_is_skipped() {
        let anchors = [(0, 0), (10, 0), (0, 10)].map(|(x, z)| AnchorPoint { x, y: 0, z });
        // One more area than `u16` indices: the last has index 65536.
        let areas: Vec<MapArea> = std::iter::repeat_with(|| MapArea {
            color: 1,
            verts: vec![0, 1, 2],
        })
        .take(usize::from(u16::MAX) + 2)
        .collect();
        let surface = TerrainSurface::new(&anchors, &areas, 0.0);
        assert_eq!(surface.colours.len(), 1 << 16);
        assert_eq!(surface.colours.last(), Some(&(u16::MAX, 1)));
    }

    /// The old full scan over every triangle, for the grid to match.
    fn full_index(triangles: &[[[f32; 3]; 3]], x: f32, z: f32, y: f32) -> Option<(usize, f32)> {
        (0..triangles.len())
            .filter_map(|index| Some((index, height_over(triangles.get(index)?, x, z)?)))
            .min_by(|(_, p), (_, q)| (p - y).abs().total_cmp(&(q - y).abs()))
    }

    /// [`TerrainSurface::colours_near`]'s old full scan over every triangle.
    fn full_colours(
        triangles: &[[[f32; 3]; 3]],
        colours: &[(u16, u8)],
        x: f32,
        z: f32,
        y: f32,
    ) -> Vec<(u16, u8)> {
        const LEVEL: f32 = 0.05;
        let Some((_, height)) = full_index(triangles, x, z, y) else {
            return Vec::new();
        };
        let mut out: Vec<(u16, u8)> = (0..triangles.len())
            .filter(|&i| {
                triangles
                    .get(i)
                    .and_then(|t| height_over(t, x, z))
                    .is_some_and(|h| (h - height).abs() <= LEVEL)
            })
            .filter_map(|i| colours.get(i).copied())
            .collect();
        out.dedup();
        out
    }

    #[test]
    fn grid_queries_match_a_full_scan() {
        let mut triangles: Vec<[[f32; 3]; 3]> = Vec::new();
        let mut colours: Vec<(u16, u8)> = Vec::new();
        let mut add = |triangle: [[f32; 3]; 3], patch: u16, colour: u8| {
            triangles.push(triangle);
            colours.push((patch, colour));
        };
        // A 32 m square at the origin, then neighbours sharing its edges at x = 32 and z = 32.
        add(
            [[0.0, 0.0, 0.0], [32.0, 0.0, 0.0], [32.0, 0.0, 32.0]],
            0,
            100,
        );
        add(
            [[0.0, 0.0, 0.0], [32.0, 0.0, 32.0], [0.0, 0.0, 32.0]],
            0,
            100,
        );
        add(
            [[32.0, 0.5, 0.0], [64.0, 0.5, 0.0], [64.0, 0.5, 32.0]],
            1,
            101,
        );
        add(
            [[32.0, 0.5, 0.0], [64.0, 0.5, 32.0], [32.0, 0.5, 32.0]],
            1,
            101,
        );
        add(
            [[0.0, 0.75, 32.0], [32.0, 0.75, 32.0], [32.0, 0.75, 64.0]],
            2,
            102,
        );
        add(
            [[0.0, 0.75, 32.0], [32.0, 0.75, 64.0], [0.0, 0.75, 64.0]],
            2,
            102,
        );
        // A 160 m square over the small ones, and a 128 m triangle with edges on multiples of 32.
        add(
            [[0.0, 2.0, 0.0], [160.0, 2.0, 0.0], [160.0, 2.0, 160.0]],
            3,
            103,
        );
        add(
            [[0.0, 2.0, 0.0], [160.0, 2.0, 160.0], [0.0, 2.0, 160.0]],
            3,
            103,
        );
        add(
            [[64.0, 5.0, 64.0], [192.0, 9.0, 64.0], [64.0, 7.0, 192.0]],
            4,
            104,
        );
        // A 0.5 m square inside another patch, 8 m up.
        add(
            [[16.0, 8.0, 16.0], [16.5, 8.0, 16.0], [16.5, 8.0, 16.5]],
            5,
            105,
        );
        add(
            [[16.0, 8.0, 16.0], [16.5, 8.0, 16.5], [16.0, 8.0, 16.5]],
            5,
            105,
        );
        // A steep triangle whose edges lie on x = 96 and z = 96.
        add(
            [[96.0, 1.0, 96.0], [128.0, 3.0, 96.0], [96.0, 2.0, 128.0]],
            6,
            106,
        );
        // A tiny sliver over the shared corner at (32, 32).
        add(
            [[31.9, 0.25, 31.9], [32.1, 0.25, 31.9], [31.9, 0.25, 32.1]],
            7,
            107,
        );
        let surface = TerrainSurface::from_triangles(triangles, colours);
        let origin = surface.grid.origin;

        let mut xs: Vec<f32> = Vec::new();
        let mut zs: Vec<f32> = Vec::new();
        for k in -20i16..=60 {
            xs.push(f32::from(k) * 4.0);
            zs.push(f32::from(k) * 4.0);
        }
        for k in -1i16..=8 {
            let x = origin[0] + f32::from(k) * GRID_CELL;
            let z = origin[1] + f32::from(k) * GRID_CELL;
            xs.extend([x, x - 0.001, x + 0.001]);
            zs.extend([z, z - 0.001, z + 0.001]);
        }
        xs.extend([-1000.0, 1000.0]);
        zs.extend([-1000.0, 1000.0]);

        for &x in &xs {
            for &z in &zs {
                for y in [-10.0f32, -0.25, 0.0, 0.25, 0.5, 1.0, 2.0, 5.0, 8.0, 20.0] {
                    assert_eq!(
                        surface.index_near(x, z, y),
                        full_index(&surface.triangles, x, z, y),
                        "index at ({x}, {z}) for y = {y}"
                    );
                    assert_eq!(
                        surface.colours_near(x, z, y),
                        full_colours(&surface.triangles, &surface.colours, x, z, y),
                        "colours at ({x}, {z}) for y = {y}"
                    );
                }
            }
        }
    }

    #[test]
    fn empty_and_non_finite_queries_find_nothing() {
        let empty = TerrainSurface::default();
        for (x, z) in [
            (0.0, 0.0),
            (f32::NAN, 0.0),
            (0.0, f32::INFINITY),
            (f32::NEG_INFINITY, f32::NAN),
        ] {
            assert_eq!(
                empty.index_near(x, z, 0.0),
                None,
                "empty grid at ({x}, {z})"
            );
            assert!(
                empty.colours_near(x, z, 0.0).is_empty(),
                "empty grid colours at ({x}, {z})"
            );
        }
        let surface = TerrainSurface::from_triangles(
            vec![[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]],
            vec![(0, 1)],
        );
        for (x, z) in [
            (f32::NAN, 0.5),
            (0.5, f32::INFINITY),
            (f32::NEG_INFINITY, f32::NEG_INFINITY),
            (2.0, 0.5),
        ] {
            assert_eq!(
                surface.index_near(x, z, 0.0),
                None,
                "no triangle at ({x}, {z})"
            );
            assert!(
                surface.colours_near(x, z, 0.0).is_empty(),
                "no colours at ({x}, {z})"
            );
        }
    }

    #[test]
    fn overlapping_level_patches_are_all_named_and_a_lower_one_is_not() {
        let (base, base_colours) = square(0, 195);
        let (over, over_colours) = square(3, 91);
        let deep = [[[0.0, -8.0, 0.0], [10.0, -8.0, 0.0], [0.0, -8.0, 10.0]]];
        let surface = TerrainSurface::from_triangles(
            [base.as_slice(), over.as_slice(), deep.as_slice()].concat(),
            [base_colours.as_slice(), over_colours.as_slice(), &[(5, 7)]].concat(),
        );
        assert_eq!(surface.colours_near(2.0, 7.0, 0.5), vec![(0, 195), (3, 91)]);
        assert_eq!(surface.colours_near(2.0, 1.0, -7.0), vec![(5, 7)]);
        assert!(
            surface.colours_near(20.0, 1.0, 0.0).is_empty(),
            "off the map"
        );
    }

    #[test]
    fn a_prop_lying_on_the_terrain_covers_it_and_the_last_one_wins() {
        let (base, colours) = square(0, 195);
        let mut ir = SodModelIr::new("WORLD");
        let flat = |x: f32, z: f32, y: f32, index: u8| SodVertex {
            position: [x, y, z],
            normal: UP,
            palette_index: index,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        // Sand on the ground, a road over its corner, and a roof 4 m up.
        for (corners, index) in [
            ([(0.0, 0.0), (6.0, 0.0), (0.0, 6.0)], 91),
            ([(0.0, 0.0), (3.0, 0.0), (0.0, 3.0)], 20),
        ] {
            let start = arena_index(ir.vertices.len());
            for (x, z) in corners {
                ir.vertices.push(flat(x, z, 0.02, index));
            }
            ir.indices.extend_from_slice(&[start, start + 1, start + 2]);
        }
        let start = arena_index(ir.vertices.len());
        for (x, z) in [(5.0, 5.0), (9.0, 5.0), (5.0, 9.0)] {
            ir.vertices.push(flat(x, z, 4.0, 60));
        }
        ir.indices.extend_from_slice(&[start, start + 1, start + 2]);
        let surface = TerrainSurface::from_triangles(base, colours).with_cover(&ir);
        assert_eq!(surface.cover_near(4.0, 1.0, 0.0), Some(91), "on the sand");
        assert_eq!(
            surface.cover_near(1.0, 1.0, 0.0),
            Some(20),
            "the road drawn over it"
        );
        assert_eq!(
            surface.cover_near(6.0, 6.0, 0.0),
            None,
            "the roof is not on the ground"
        );
    }

    #[test]
    fn the_cover_grid_finds_what_a_scan_of_every_triangle_finds() {
        // Overlapping triangles a third of a cell to three cells wide, many over a cell edge.
        let mut cover = Vec::new();
        for i in 0u8..60 {
            let (x, z) = (f32::from(i % 10) * 61.0, f32::from(i / 10) * 97.0);
            let side = [40.0, 130.0, 400.0][usize::from(i % 3)];
            let y = f32::from(i % 2) * 0.05;
            cover.push(([[x, y, z], [x + side, y, z], [x, y, z + side]], i));
        }
        // Ones the grid leaves out, having no bounds: no point is over them.
        cover.push(([[f32::NAN, 0.0, 0.0], [9.0, 0.0, 0.0], [0.0, 0.0, 9.0]], 90));
        let surface = TerrainSurface {
            cover,
            ..TerrainSurface::default()
        };
        let scan = |x: f32, z: f32, y: f32| {
            (surface.cover.iter().rev())
                .find(|(t, _)| {
                    height_over(t, x, z)
                        .is_some_and(|h| (h - y).abs() <= 2.0 * GROUND_LIE_TOLERANCE)
                })
                .map(|&(_, colour)| colour)
        };
        // Every half cell and a hair to each side, from before the grid to past it.
        let steps: Vec<f32> = (-3i16..18)
            .flat_map(|i| [-1e-3, 0.0, 1e-3].map(|d| f32::from(i) * (GRID_CELL / 2.0) + d))
            .collect();
        for &x in &steps {
            for &z in &steps {
                for y in [0.0, 0.22, 4.0] {
                    assert_eq!(surface.cover_near(x, z, y), scan(x, z, y), "{x} {z} {y}");
                }
            }
        }
        assert!(!surface.index_cover().cells.is_empty(), "the grid answered");
    }

    /// Two patches sharing the edge between anchors 1 and 2 name each other across it, and
    /// nothing across their other edges.
    #[test]
    fn a_patch_names_the_patch_across_each_shared_edge() {
        let areas = [
            MapArea {
                color: 1,
                verts: vec![0, 1, 2],
            },
            MapArea {
                color: 2,
                verts: vec![2, 1, 3],
            },
        ];
        let run = |area: u16| TerrainRun {
            first_vertex: 3 * u32::from(area),
            area,
            across: Vec::new(),
        };
        let runs = with_neighbours(vec![run(0), run(1)], &areas);
        assert_eq!(runs[0].across, [None, Some(1), None]);
        assert_eq!(runs[1].across, [Some(0), None, None]);
    }

    /// [`prop_overlay_vertices`] with each model's [`model_flat`].
    fn overlay(props: &[Option<(&SodModelIr, [f32; 3])>]) -> Vec<Option<Vec<[f32; 3]>>> {
        let flats: Vec<_> = props
            .iter()
            .map(|p| p.and_then(|(m, _)| model_flat(m)))
            .collect();
        prop_overlay_vertices(props, &flats)
    }

    /// [`prop_overlay_vertices`] before #2504: every earlier flat tried in order, every
    /// triangle of it scanned per vertex.
    fn oracle_overlay(props: &[Option<(&SodModelIr, [f32; 3])>]) -> Vec<Option<Vec<[f32; 3]>>> {
        type Flat = (usize, Vec<[f32; 3]>, Vec<[[f32; 3]; 3]>, [f32; 2], [f32; 2]);
        let height_on = |triangles: &[[[f32; 3]; 3]], p: [f32; 3]| {
            triangles
                .iter()
                .filter_map(|t| height_over(t, p[0], p[2]))
                .filter(|h| (h - p[1]).abs() <= GROUND_LIE_TOLERANCE)
                .min_by(|h, k| (h - p[1]).abs().total_cmp(&(k - p[1]).abs()))
        };
        let flats: Vec<Flat> = props
            .iter()
            .enumerate()
            .filter_map(|(index, prop)| {
                let (model, pos) = (*prop)?;
                let extent = model.extent()?;
                if extent.max[1] - extent.min[1] > GROUND_FLAT_TOLERANCE {
                    return None;
                }
                let vertices: Vec<[f32; 3]> = model
                    .vertices
                    .iter()
                    .map(|v| {
                        [
                            v.position[0] + pos[0],
                            v.position[1] + pos[1],
                            v.position[2] + pos[2],
                        ]
                    })
                    .collect();
                let triangles = model
                    .indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .filter_map(|&[a, b, c]| {
                        let corner = |i: u32| vertices.get(usize::try_from(i).ok()?).copied();
                        Some([corner(a)?, corner(b)?, corner(c)?])
                    })
                    .collect();
                Some((
                    index,
                    vertices,
                    triangles,
                    [extent.min[0] + pos[0], extent.min[2] + pos[2]],
                    [extent.max[0] + pos[0], extent.max[2] + pos[2]],
                ))
            })
            .collect();
        let mut out = vec![None; props.len()];
        for (j, (index, vertices, _, lo, hi)) in flats.iter().enumerate() {
            let snapped = flats
                .iter()
                .take(j)
                .find_map(|(_, _, triangles, elo, ehi)| {
                    let inside = |k: usize| lo[k] >= elo[k] - 1e-3 && hi[k] <= ehi[k] + 1e-3;
                    if !(inside(0) && inside(1)) {
                        return None;
                    }
                    vertices
                        .iter()
                        .map(|p| height_on(triangles, *p).map(|h| [p[0], h, p[2]]))
                        .collect::<Option<Vec<_>>>()
                });
            out[*index] = snapped;
        }
        out
    }

    /// The grid-indexed overlay matches the full scan: flats nested two and three deep,
    /// stacked flats whose heights tie or nearly do, vertices on a shared diagonal (two
    /// triangles give the height), flats past the lie tolerance, standing props and holes,
    /// near the island's corner and across grid cells.
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        reason = "small test counters as coordinates"
    )]
    fn the_indexed_overlay_matches_the_full_scan() {
        let models = [
            wide_square(40.0, None),
            wide_square(10.0, None),
            wide_square(3.0, None),
            square_prop(None),
            square_prop(Some(4.0)),
            wide_square(0.5, None),
        ];
        let heights = [0.0, 0.02, 0.05, 0.08, 0.1, 0.2];
        let mut seed: u32 = 2504;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as usize % n
        };
        for origin in [[0.0, 0.0], [-31_900.0, 31_800.0], [120.0, -130.0]] {
            let mut props = Vec::new();
            for _ in 0..300 {
                if next(20) == 0 {
                    props.push(None);
                    continue;
                }
                let model = &models[next(models.len())];
                let at = |n: usize| (n as f32 - 40.0) * 2.0;
                let pos = [
                    origin[0] + at(next(80)),
                    75.0 + heights[next(heights.len())],
                    origin[1] + at(next(80)),
                ];
                props.push(Some((model, pos)));
            }
            let got = overlay(&props);
            assert_eq!(got, oracle_overlay(&props));
            assert!(got.iter().flatten().count() > 20, "few overlays exercised");
        }
    }

    /// `square_prop` scaled by `scale` in plan.
    fn wide_square(scale: f32, peak: Option<f32>) -> SodModelIr {
        let mut ir = square_prop(peak);
        for v in &mut ir.vertices {
            v.position[0] *= scale;
            v.position[2] *= scale;
        }
        ir
    }

    /// A flat prop inside an earlier flat prop's plan, 2 cm above it and 75 m up (the castle's
    /// green strip on its moat), is snapped onto it; the earlier one is not an overlay.
    #[test]
    fn a_flat_prop_lying_on_an_earlier_flat_prop_is_snapped_onto_it() {
        let moat = wide_square(10.0, None);
        let strip = square_prop(None);
        let props = [
            Some((&moat, [0.0, 75.0, 0.0])),
            Some((&strip, [5.0, 75.02, 3.0])),
        ];
        let out = overlay(&props);
        assert_eq!(out.first(), Some(&None));
        let snapped = out
            .get(1)
            .cloned()
            .flatten()
            .expect("the strip is an overlay");
        assert_eq!(snapped.len(), strip.vertices.len());
        for (p, v) in snapped.iter().zip(&strip.vertices) {
            assert_eq!([p[0], p[2]], [v.position[0] + 5.0, v.position[2] + 3.0]);
            assert!((p[1] - 75.0).abs() < 1e-4, "{p:?}");
        }
    }

    /// Only a later prop is an overlay, and only one lying in the earlier one's plane, inside
    /// its plan, and flat itself.
    #[test]
    fn an_earlier_raised_outlying_or_standing_prop_is_not_an_overlay() {
        let moat = wide_square(10.0, None);
        let strip = square_prop(None);
        let tower = square_prop(Some(9.0));
        let none =
            |props: &[Option<(&SodModelIr, [f32; 3])>]| overlay(props).iter().all(Option::is_none);
        assert!(none(&[
            Some((&strip, [0.0, 75.0, 0.0])),
            Some((&moat, [0.0, 75.0, 0.0]))
        ]));
        assert!(none(&[
            Some((&moat, [0.0, 75.0, 0.0])),
            Some((&strip, [0.0, 75.5, 0.0]))
        ]));
        assert!(none(&[
            Some((&moat, [0.0, 75.0, 0.0])),
            Some((&strip, [19.0, 75.0, 0.0]))
        ]));
        assert!(none(&[
            Some((&moat, [0.0, 75.0, 0.0])),
            Some((&tower, [0.0, 75.0, 0.0]))
        ]));
        assert!(none(&[None, Some((&strip, [0.0, 75.0, 0.0]))]));
    }

    /// A prop whose plan box an earlier prop's contains, but whose vertices miss that prop's
    /// triangles, is not its decal, and the search goes on to the next earlier prop.
    #[test]
    fn a_prop_off_an_earlier_props_triangles_inside_its_box_tries_the_next() {
        let mut half = wide_square(10.0, None);
        half.indices.truncate(3); // only the triangle where x >= z
        let moat = wide_square(10.0, None);
        let strip = square_prop(None);
        let at = [-10.0, 75.0, 10.0]; // wholly where x < z
        let alone = overlay(&[Some((&half, [0.0, 75.0, 0.0])), Some((&strip, at))]);
        assert_eq!(alone.get(1), Some(&None));
        let next = overlay(&[
            Some((&half, [0.0, 75.0, 0.0])),
            Some((&moat, [0.0, 75.0, 0.0])),
            Some((&strip, at)),
        ]);
        assert!(next.get(2).is_some_and(Option::is_some));
    }

    /// Each prop of a stack in one plane is a decal of an earlier one.
    #[test]
    fn each_prop_of_a_stack_is_an_overlay() {
        let (a, b, c) = (
            wide_square(10.0, None),
            wide_square(5.0, None),
            square_prop(None),
        );
        let out = overlay(&[
            Some((&a, [0.0, 75.0, 0.0])),
            Some((&b, [1.0, 75.0, 0.0])),
            Some((&c, [2.0, 75.0, 0.0])),
        ]);
        let flags: Vec<bool> = out.iter().map(Option::is_some).collect();
        assert_eq!(flags, [false, true, true]);
    }

    /// A prop exactly [`GROUND_LIE_TOLERANCE`] above an earlier one is its decal; one further up
    /// is not.
    #[test]
    fn the_lie_tolerance_is_inclusive() {
        let (moat, strip) = (wide_square(10.0, None), square_prop(None));
        let later = |y: f32| {
            overlay(&[
                Some((&moat, [0.0, 0.0, 0.0])),
                Some((&strip, [0.0, y, 0.0])),
            ])
            .get(1)
            .is_some_and(Option::is_some)
        };
        assert!(later(GROUND_LIE_TOLERANCE));
        assert!(!later(0.1001));
    }

    /// [`model_flat`] agrees with the inline extent scan it replaced, for flat, standing and
    /// absent placements.
    #[test]
    fn model_flat_matches_the_inline_flat_check() {
        let (tile, moat, tower) = (
            square_prop(None),
            wide_square(10.0, None),
            square_prop(Some(9.0)),
        );
        let props = [
            Some((&tile, [3.0, 75.0, -2.0])),
            Some((&moat, [0.0, 0.0, 0.0])),
            Some((&tower, [1.0, 2.0, 3.0])),
            None,
        ];
        for prop in props {
            let got = prop
                .and_then(|(model, _)| model_flat(model))
                .map(|flat| (flat.min[0], flat.min[1], flat.max[0], flat.max[1]));
            let want = prop
                .and_then(|(model, _)| model.extent())
                .filter(|e| e.max[1] - e.min[1] <= GROUND_FLAT_TOLERANCE)
                .map(|e| (e.min[0], e.min[2], e.max[0], e.max[2]));
            assert_eq!(got, want, "{got:?} vs {want:?}");
        }
    }

    #[test]
    fn test_push_terrain_fans_valid_patches_and_skips_the_rest() {
        let anchors = [
            AnchorPoint { x: 0, y: 0, z: 0 },
            AnchorPoint { x: -10, y: 0, z: 0 },
            AnchorPoint {
                x: -10,
                y: 0,
                z: 10,
            },
            AnchorPoint { x: 0, y: 0, z: 10 },
            AnchorPoint {
                x: 0,
                y: 32000,
                z: 0,
            },
        ];
        let areas = [
            MapArea {
                color: 7,
                verts: vec![0, 1, 2, 3],
            },
            MapArea {
                color: 8,
                verts: vec![0, 1],
            },
            MapArea {
                color: 9,
                verts: vec![0, 1, 4],
            },
            MapArea {
                color: 9,
                verts: vec![0, 1, 99],
            },
        ];
        let mut ir = SodModelIr::new("T");
        push_terrain(
            &mut ir,
            &anchors,
            &areas,
            &[false; 4],
            Patches::Flat,
            2.0,
            &|_| true,
            &mut Vec::new(),
        );
        assert_eq!(ir.vertices.len(), 4);
        assert_eq!(ir.indices, [0, 1, 2, 0, 2, 3]);
        assert!(ir.vertices.iter().all(|v| v.palette_index == 7
            && v.scenery_class == SCENERY_TERRAIN
            && v.flags == FLAGS_UNSHADED
            && (v.position[1] - 2.0).abs() < f32::EPSILON));
        assert_eq!(ir.vertices[1].position, [10.0, 2.0, 0.0]);
    }

    /// A lake patch inside a larger flat patch of another colour is an overlay, and so is a
    /// third patch over the lake; a patch 5 m off the plane or outside the base is not.
    #[test]
    fn a_patch_lying_on_an_earlier_patch_of_another_colour_is_an_overlay() {
        let at = |x: i16, y: i16, z: i16| AnchorPoint { x, y, z };
        let anchors = [
            at(0, 0, 0),
            at(-100, 0, 0),
            at(-100, 0, 100),
            at(0, 0, 100),
            at(-10, 0, 10),
            at(-20, 0, 10),
            at(-20, 0, 20),
            at(-10, 0, 20),
            at(-10, -5, 10),
            at(-20, -5, 10),
            at(-20, -5, 20),
            at(-10, -5, 20),
            at(-200, 0, 10),
            at(-210, 0, 10),
            at(-210, 0, 20),
        ];
        let area = |color: u8, verts: &[usize]| MapArea {
            color,
            verts: verts.to_vec(),
        };
        let areas = [
            area(195, &[0, 1, 2, 3]),
            area(205, &[4, 5, 6, 7]),
            area(195, &[4, 5, 6, 7]),
            area(205, &[8, 9, 10, 11]),
            area(205, &[12, 13, 14]),
        ];
        assert_eq!(
            terrain_overlays(&anchors, &areas),
            [false, true, true, false, false]
        );
    }

    /// The ground plane over the terrain is its triangle's plane; off the map there is none.
    #[test]
    fn the_ground_plane_is_the_terrain_triangle_under_the_point_and_level_off_the_map() {
        let (pts, areas) = sloped_terrain();
        let terrain = TerrainSurface::new(&pts, &areas, 0.0);
        let (x, z) = (60.0, 20.0);
        let plane = terrain.plane_near(x, z, 50.0).expect("over the triangle");
        let height = terrain.height_near(x, z, 50.0).expect("over the triangle");
        assert!((plane.height_at(x, z) - height).abs() < 1e-4);
        assert!(plane.normal[1] > 0.0);
        assert_eq!(terrain.plane_near(500.0, 500.0, 0.0), None);
    }

    /// A flattened point keeps its x and z and lands on the plane raised by the lift.
    #[test]
    fn flatten_matrix_drops_a_point_straight_down_onto_the_lifted_plane() {
        let plane = GroundPlane::through([0.0, 0.0, 0.0], [10.0, 1.0, 0.0], [0.0, 2.0, 10.0])
            .expect("a sloped plane");
        let m = plane.flatten_matrix(0.5);
        let [x, y, z] = [3.0f32, 40.0, 4.0];
        let col = |c: usize| m.get(c * 4..c * 4 + 4).expect("4x4");
        let out: Vec<f32> = (0..3)
            .map(|r| col(0)[r] * x + col(1)[r] * y + col(2)[r] * z + col(3)[r])
            .collect();
        assert_eq!(out[0], x);
        assert_eq!(out[2], z);
        let lifted = plane.height_at(x, z) + 0.5 / plane.normal[1];
        assert!((out[1] - lifted).abs() < 1e-4, "{} vs {lifted}", out[1]);
    }
}
