//! Contact recall: how many of a film's island contacts the clean-room open-model island
//! reproduces (`--open-models`).
//!
//! The open model's streets, roads, rails, runways, lots and water become flat pieces at `y = 0`; its
//! `[[box]]` entries become solid boxes. A subject-tick that touches a flat placement is matched
//! by a flat piece within [`TOUCH_M`] in `x` and `z`, height ignored, since the open model has no
//! relief; one that touches a placement that is not flat is matched only by an open-model box, by
//! the 3D gap.

use std::collections::BTreeMap;

use serde::Serialize;
use stunt_core::world::{IslandFeatures, grid_streets, strip_quad};

use super::geometry::{Aabb, TOUCH_M, candidates, cell_coordinate, gap};

/// Longest flat piece an open-model strip is cut into, unless the strip is wider.
const PIECE_M: f32 = 16.0;

/// The open-model island as boxes the recall pass tests.
#[derive(Debug, Default)]
pub(crate) struct OpenModelTargets {
    /// Flat pieces of every strip, at `y = 0`.
    pub(crate) flat: Vec<Aabb>,
    /// Solid boxes.
    pub(crate) solid: Vec<Aabb>,
    flat_grid: BTreeMap<(i32, i32), Vec<u32>>,
    solid_grid: BTreeMap<(i32, i32), Vec<u32>>,
}

impl OpenModelTargets {
    /// The flat pieces and solid boxes of `features`.
    pub(crate) fn new(features: &IslandFeatures) -> Self {
        let mut flat = Vec::new();
        for grid in &features.grids {
            for (a, b) in grid_streets(grid) {
                flat.extend(pieces(a, b, grid.road_width));
            }
        }
        for strip in features.runways.iter().chain(&features.lots) {
            let [a, b] = strip.ends;
            flat.extend(pieces(a, b, strip.width));
        }
        for line in features
            .rails
            .iter()
            .chain(&features.roads)
            .chain(&features.water)
        {
            for pair in line.points.windows(2) {
                if let &[a, b] = pair {
                    flat.extend(pieces(a, b, line.width));
                }
            }
        }
        let solid: Vec<Aabb> = features
            .boxes
            .iter()
            .map(|b| {
                let w = if b.open.is_some() { b.wall } else { 0.0 };
                let [min_x, min_y, min_z] = b.min;
                let [max_x, max_y, max_z] = b.max;
                Aabb {
                    min: [min_x - w, min_y, min_z - w],
                    max: [max_x + w, max_y + w, max_z + w],
                }
            })
            .collect();
        let flat_grid = index(&flat);
        let solid_grid = index(&solid);
        Self {
            flat,
            solid,
            flat_grid,
            solid_grid,
        }
    }

    /// Whether `bounds` comes within [`TOUCH_M`] of a flat piece in `x` and `z`.
    pub(crate) fn touches_flat(&self, bounds: Aabb) -> bool {
        let footprint = flatten(bounds);
        candidates(&self.flat_grid, grown(bounds))
            .into_iter()
            .any(|i| {
                usize::try_from(i)
                    .ok()
                    .and_then(|i| self.flat.get(i))
                    .is_some_and(|piece| gap(footprint, flatten(*piece)) <= TOUCH_M)
            })
    }

    /// Whether `bounds` comes within [`TOUCH_M`] of a solid box.
    pub(crate) fn touches_solid(&self, bounds: Aabb) -> bool {
        candidates(&self.solid_grid, grown(bounds))
            .into_iter()
            .any(|i| {
                usize::try_from(i)
                    .ok()
                    .and_then(|i| self.solid.get(i))
                    .is_some_and(|solid| gap(bounds, *solid) <= TOUCH_M)
            })
    }
}

/// Per-film recall counts, in subject-ticks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Recall {
    /// Subject-ticks touching only flat placements.
    pub(crate) flat: u64,
    /// Of those, the ones touching an open-model flat piece.
    pub(crate) flat_matched: u64,
    /// Subject-ticks touching a placement that is not flat.
    pub(crate) solid: u64,
    /// Of those, the ones touching an open-model box.
    pub(crate) solid_matched: u64,
    /// Subject-ticks touching the open model but no placement.
    pub(crate) extra: u64,
}

impl Recall {
    /// Counts one subject-tick: `retail` is `None` with no placement contact, else whether any
    /// touched placement is solid (not flat).
    pub(crate) fn add(
        &mut self,
        retail: Option<bool>,
        open_model: &OpenModelTargets,
        bounds: Aabb,
    ) {
        match retail {
            Some(true) => {
                self.solid = self.solid.saturating_add(1);
                if open_model.touches_solid(bounds) {
                    self.solid_matched = self.solid_matched.saturating_add(1);
                }
            }
            Some(false) => {
                self.flat = self.flat.saturating_add(1);
                if open_model.touches_flat(bounds) {
                    self.flat_matched = self.flat_matched.saturating_add(1);
                }
            }
            None => {
                if open_model.touches_solid(bounds) || touches_ground_piece(open_model, bounds) {
                    self.extra = self.extra.saturating_add(1);
                }
            }
        }
    }
}

/// Whether `bounds` stands on a flat piece: within [`TOUCH_M`] of it in 3D.
fn touches_ground_piece(open_model: &OpenModelTargets, bounds: Aabb) -> bool {
    candidates(&open_model.flat_grid, grown(bounds))
        .into_iter()
        .any(|i| {
            usize::try_from(i)
                .ok()
                .and_then(|i| open_model.flat.get(i))
                .is_some_and(|piece| gap(bounds, *piece) <= TOUCH_M)
        })
}

/// The flat boxes of the strip of `width` on `a`-`b`, cut into pieces no longer than `width`
/// or [`PIECE_M`], whichever is more.
pub(crate) fn pieces(a: [f32; 2], b: [f32; 2], width: f32) -> Vec<Aabb> {
    let [ax, az] = a;
    let [bx, bz] = b;
    let length = (bx - ax).hypot(bz - az);
    let step = width.max(PIECE_M);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "an island strip is a few thousand pieces at most"
    )]
    let count = ((length / step).ceil() as usize).max(1);
    #[expect(
        clippy::cast_precision_loss,
        reason = "piece counts stay far below 2^24"
    )]
    let count_f = count as f32;
    (0..count)
        .map(|k| {
            #[expect(clippy::cast_precision_loss, reason = "as above")]
            let (t0, t1) = (k as f32 / count_f, (k + 1) as f32 / count_f);
            let p = |t: f32| [ax + (bx - ax) * t, az + (bz - az) * t];
            let quad = strip_quad(p(t0), p(t1), width);
            let mut min = [f32::INFINITY, 0.0, f32::INFINITY];
            let mut max = [f32::NEG_INFINITY, 0.0, f32::NEG_INFINITY];
            for [x, z] in quad {
                min[0] = min[0].min(x);
                min[2] = min[2].min(z);
                max[0] = max[0].max(x);
                max[2] = max[2].max(z);
            }
            Aabb { min, max }
        })
        .collect()
}

/// `bounds` with `y` dropped to 0.
fn flatten(bounds: Aabb) -> Aabb {
    let [min_x, _, min_z] = bounds.min;
    let [max_x, _, max_z] = bounds.max;
    Aabb {
        min: [min_x, 0.0, min_z],
        max: [max_x, 0.0, max_z],
    }
}

/// `bounds` grown by [`TOUCH_M`] on every side, for the candidate lookup.
fn grown(bounds: Aabb) -> Aabb {
    let [min_x, min_y, min_z] = bounds.min;
    let [max_x, max_y, max_z] = bounds.max;
    Aabb {
        min: [min_x - TOUCH_M, min_y - TOUCH_M, min_z - TOUCH_M],
        max: [max_x + TOUCH_M, max_y + TOUCH_M, max_z + TOUCH_M],
    }
}

/// The candidate grid of `boxes`, by the contact grid's cell.
fn index(boxes: &[Aabb]) -> BTreeMap<(i32, i32), Vec<u32>> {
    let mut grid: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    for (i, b) in boxes.iter().enumerate() {
        let Ok(i) = u32::try_from(i) else { break };
        let [min_x, _, min_z] = b.min;
        let [max_x, _, max_z] = b.max;
        for cell_x in cell_coordinate(min_x)..=cell_coordinate(max_x) {
            for cell_z in cell_coordinate(min_z)..=cell_coordinate(max_z) {
                grid.entry((cell_x, cell_z)).or_default().push(i);
            }
        }
    }
    grid
}
