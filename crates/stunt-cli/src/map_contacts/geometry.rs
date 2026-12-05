//! Pure geometry and the thresholds every figure in `map-contacts` uses.
//!
//! A placement has no rotation ([`PlacementRecord`](stunt_core::world::PlacementRecord) holds
//! a position only), so an axis-aligned box is exact for one. A subject's box is exact too:
//! it is the bounds of the shape's eight extent corners through its world matrix.

use std::collections::{BTreeMap, BTreeSet};

use stunt_core::contracts::ShapeExtent;

/// A subject this close to a target's solid, or inside its extent box, touches it.
pub(crate) const TOUCH_M: f32 = 1.0;
/// A subject this close to a target's extent box passes near it.
pub(crate) const NEAR_M: f32 = 10.0;
/// A subject this close to the ground is on it.
pub(crate) const GROUND_M: f32 = 1.0;
/// A ground run this long is survey evidence for option B.
pub(crate) const GROUND_RUN_MIN_M: f32 = 20.0;
/// A target drawn at least this many pixels across is framed.
pub(crate) const FRAMED_MIN_PX: f32 = 32.0;
/// The largest pixel size a framed target is given.
pub(crate) const FRAMED_MAX_PX: f32 = 320.0;
/// Half the diagonal of the 320x200 page; a target whose centre falls farther out is not framed.
pub(crate) const FRAME_HALF_DIAGONAL_PX: f32 = 189.0;
/// A placement whose vertical size is under this is flat.
pub(crate) const FLAT_M: f32 = 0.05;
/// Side of one cell of the contact candidate grid.
pub(crate) const GRID_CELL_M: f32 = 256.0;

/// An axis-aligned box in `[I1]` metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Aabb {
    /// Least corner.
    pub(crate) min: [f32; 3],
    /// Greatest corner.
    pub(crate) max: [f32; 3],
}

impl Aabb {
    /// The zero-size box at `point`.
    pub(crate) fn point(point: [f32; 3]) -> Self {
        Self {
            min: point,
            max: point,
        }
    }

    /// `extent` moved by `position`.
    pub(crate) fn from_extent(position: [f32; 3], extent: &ShapeExtent) -> Self {
        let [px, py, pz] = position;
        let [min_x, min_y, min_z] = extent.min;
        let [max_x, max_y, max_z] = extent.max;
        Self {
            min: [px + min_x, py + min_y, pz + min_z],
            max: [px + max_x, py + max_y, pz + max_z],
        }
    }

    /// The box moved by `by`.
    pub(crate) fn translated(self, by: [f32; 3]) -> Self {
        let [bx, by, bz] = by;
        let [min_x, min_y, min_z] = self.min;
        let [max_x, max_y, max_z] = self.max;
        Self {
            min: [min_x + bx, min_y + by, min_z + bz],
            max: [max_x + bx, max_y + by, max_z + bz],
        }
    }

    /// The bounds of the eight corners taken through the column-major affine `matrix`.
    pub(crate) fn transformed(self, matrix: &[f32; 16]) -> Self {
        let [min_x, min_y, min_z] = self.min;
        let [max_x, max_y, max_z] = self.max;
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for x in [min_x, max_x] {
            for y in [min_y, max_y] {
                for z in [min_z, max_z] {
                    let [px, py, pz] = transform_point(matrix, [x, y, z]);
                    let [mx, my, mz] = min;
                    let [nx, ny, nz] = max;
                    min = [mx.min(px), my.min(py), mz.min(pz)];
                    max = [nx.max(px), ny.max(py), nz.max(pz)];
                }
            }
        }
        Self { min, max }
    }

    /// The box's centre.
    pub(crate) fn centre(self) -> [f32; 3] {
        let [min_x, min_y, min_z] = self.min;
        let [max_x, max_y, max_z] = self.max;
        [
            min_x.midpoint(max_x),
            min_y.midpoint(max_y),
            min_z.midpoint(max_z),
        ]
    }

    /// The box's size on each axis.
    pub(crate) fn size(self) -> [f32; 3] {
        let [min_x, min_y, min_z] = self.min;
        let [max_x, max_y, max_z] = self.max;
        [max_x - min_x, max_y - min_y, max_z - min_z]
    }

    /// Half the box's diagonal, the radius of its bounding sphere.
    pub(crate) fn half_diagonal(self) -> f32 {
        let [dx, dy, dz] = self.size();
        0.5 * (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// `point` taken through the column-major affine `matrix`.
pub(crate) fn transform_point(matrix: &[f32; 16], point: [f32; 3]) -> [f32; 3] {
    let [x, y, z] = point;
    let [a0, a1, a2, _, b0, b1, b2, _, c0, c1, c2, _, d0, d1, d2, _] = *matrix;
    [
        a0 * x + b0 * y + c0 * z + d0,
        a1 * x + b1 * y + c1 * z + d1,
        a2 * x + b2 * y + c2 * z + d2,
    ]
}

/// The Euclidean distance between `a` and `b`: zero when they overlap, else the root of the
/// squared per-axis gaps.
pub(crate) fn gap(a: Aabb, b: Aabb) -> f32 {
    let [a_min_x, a_min_y, a_min_z] = a.min;
    let [a_max_x, a_max_y, a_max_z] = a.max;
    let [b_min_x, b_min_y, b_min_z] = b.min;
    let [b_max_x, b_max_y, b_max_z] = b.max;
    let dx = (b_min_x - a_max_x).max(a_min_x - b_max_x).max(0.0);
    let dy = (b_min_y - a_max_y).max(a_min_y - b_max_y).max(0.0);
    let dz = (b_min_z - a_max_z).max(a_min_z - b_max_z).max(0.0);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// How a subject touches a target, weakest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    /// Within [`NEAR_M`] of the extent box.
    Near,
    /// Inside the extent box, clear of every solid.
    Box,
    /// Within [`TOUCH_M`] of a solid, or inside the extent box with no solids.
    Solid,
}

/// One subject's contact with one target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Contact {
    /// How it touches.
    pub(crate) kind: Kind,
    /// The gap to the target's extent box.
    pub(crate) gap: f32,
}

/// One island placement, as the contact pass tests it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Target {
    /// Index into [`Targets`](super::Island)'s list and the grid.
    pub(crate) index: u32,
    /// Index into the full world's placement records.
    pub(crate) placement: u32,
    /// Resource id of the shape.
    pub(crate) shape: u16,
    /// `SCENERY.scn` node that places it.
    pub(crate) node: u32,
    /// Where its origin stands.
    pub(crate) position: [f32; 3],
    /// Its extent box.
    pub(crate) extent: Aabb,
    /// The solid boxes of its collision lists, moved by its position.
    pub(crate) solids: Vec<Aabb>,
    /// How many collision records are code-8 top boxes.
    pub(crate) tops: u32,
    /// Its extent box's centre.
    pub(crate) centre: [f32; 3],
    /// Half its extent box's diagonal.
    pub(crate) radius: f32,
}

/// The strongest contact `subject` has with `target`, with its extent-box gap.
pub(crate) fn contact(subject: Aabb, target: &Target) -> Option<Contact> {
    let extent_gap = gap(subject, target.extent);
    if !target.solids.is_empty() {
        let solid_gap = target
            .solids
            .iter()
            .map(|solid| gap(subject, *solid))
            .fold(f32::INFINITY, f32::min);
        if solid_gap <= TOUCH_M {
            return Some(Contact {
                kind: Kind::Solid,
                gap: extent_gap,
            });
        }
    }
    if extent_gap <= TOUCH_M {
        Some(Contact {
            kind: Kind::Box,
            gap: extent_gap,
        })
    } else if extent_gap <= NEAR_M {
        Some(Contact {
            kind: Kind::Near,
            gap: extent_gap,
        })
    } else {
        None
    }
}

/// The strongest contact of one tick across every subject that touched one target.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TickHit {
    /// The strongest kind seen.
    pub(crate) kind: Option<Kind>,
    /// The least extent-box gap seen.
    pub(crate) gap: f32,
    /// The actor slots that touched it.
    pub(crate) slots: BTreeSet<u32>,
    /// Whether the camera touched it.
    pub(crate) camera: bool,
}

impl Default for TickHit {
    fn default() -> Self {
        Self {
            kind: None,
            gap: f32::INFINITY,
            slots: BTreeSet::new(),
            camera: false,
        }
    }
}

impl TickHit {
    /// Adds one subject's contact, keeping the strongest kind and the least gap.
    pub(crate) fn add(&mut self, slot: Option<u32>, contact: Contact) {
        self.kind = Some(
            self.kind
                .map_or(contact.kind, |kind| kind.max(contact.kind)),
        );
        self.gap = self.gap.min(contact.gap);
        match slot {
            None => self.camera = true,
            Some(id) => {
                self.slots.insert(id);
            }
        }
    }
}

/// The cells `bounds` overlaps, each target index once.
pub(crate) fn candidates(grid: &BTreeMap<(i32, i32), Vec<u32>>, bounds: Aabb) -> BTreeSet<u32> {
    let [min_x, _, min_z] = bounds.min;
    let [max_x, _, max_z] = bounds.max;
    let min_cell_x = cell_coordinate(min_x);
    let max_cell_x = cell_coordinate(max_x);
    let min_cell_z = cell_coordinate(min_z);
    let max_cell_z = cell_coordinate(max_z);
    let mut found = BTreeSet::new();
    for cell_x in min_cell_x..=max_cell_x {
        for cell_z in min_cell_z..=max_cell_z {
            if let Some(indices) = grid.get(&(cell_x, cell_z)) {
                found.extend(indices.iter().copied());
            }
        }
    }
    found
}

/// The grid cell a coordinate falls in.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the island fits an i32 cell; Rust's float-to-int cast saturates outside it"
)]
pub(crate) fn cell_coordinate(coordinate: f32) -> i32 {
    (coordinate / GRID_CELL_M).floor() as i32
}

/// The unit forward vector from `eye` to `target`, or `None` when they coincide.
pub(crate) fn forward(eye: [f32; 3], target: [f32; 3]) -> Option<[f32; 3]> {
    let [ex, ey, ez] = eye;
    let [tx, ty, tz] = target;
    let vector = [tx - ex, ty - ey, tz - ez];
    let [x, y, z] = vector;
    let length = (x * x + y * y + z * z).sqrt();
    (length > 0.0).then(|| [x / length, y / length, z / length])
}

/// The focal length in pixels of a vertical field of view.
pub(crate) fn focal_px(fov_degrees: f32) -> f32 {
    100.0 / (fov_degrees.to_radians() / 2.0).tan()
}

/// The target's screen size in pixels, or `None` when it is behind the eye or outside the
/// frame. `forward` must be a unit vector.
#[cfg(test)]
pub(crate) fn framed_px(
    eye: [f32; 3],
    forward: [f32; 3],
    fov_degrees: f32,
    centre: [f32; 3],
    radius: f32,
) -> Option<f32> {
    framed_px_with_focal(eye, forward, focal_px(fov_degrees), centre, radius)
}

/// The framing test with `focal` already computed for the tick.
pub(crate) fn framed_px_with_focal(
    eye: [f32; 3],
    forward: [f32; 3],
    focal: f32,
    centre: [f32; 3],
    radius: f32,
) -> Option<f32> {
    let [ex, ey, ez] = eye;
    let [cx, cy, cz] = centre;
    let vector = [cx - ex, cy - ey, cz - ez];
    let [vx, vy, vz] = vector;
    let distance = (vx * vx + vy * vy + vz * vz).sqrt();
    let [fx, fy, fz] = forward;
    let depth = vx * fx + vy * fy + vz * fz;
    if distance <= radius {
        return Some(FRAMED_MAX_PX);
    }
    if depth < 1.0 {
        return None;
    }
    let lateral = (distance * distance - depth * depth).max(0.0).sqrt();
    if (lateral - radius).max(0.0) * focal / depth > FRAME_HALF_DIAGONAL_PX {
        return None;
    }
    Some((2.0 * radius * focal / depth).min(FRAMED_MAX_PX))
}

/// What one target's framing pass found over a film.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct FrameState {
    /// Ticks it was framed on.
    pub(crate) framed_ticks: u64,
    /// The largest pixel size seen, framed or not.
    pub(crate) peak_px: f32,
    /// The first tick it was framed on.
    pub(crate) first_framed_tick: Option<u32>,
    /// The last tick it was framed on.
    pub(crate) last_framed_tick: Option<u32>,
}

impl FrameState {
    /// Folds one tick's screen size into the state.
    pub(crate) fn observe(&mut self, tick: u32, px: f32) {
        self.peak_px = self.peak_px.max(px);
        if px < FRAMED_MIN_PX {
            return;
        }
        self.framed_ticks = self.framed_ticks.saturating_add(1);
        self.first_framed_tick.get_or_insert(tick);
        self.last_framed_tick = Some(tick);
    }
}

/// One subject's ground sample on one tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GroundSample {
    /// The tick it was taken on.
    pub(crate) tick: u32,
    /// The subject's origin.
    pub(crate) origin: [f32; 3],
    /// The terrain height under it; zero off the map.
    pub(crate) ground_y: f32,
    /// Whether the terrain answered.
    pub(crate) on_map: bool,
    /// The subject box's least `y` less [`Self::ground_y`].
    pub(crate) clearance: f32,
}

/// A maximal run of consecutive ticks on which one subject stayed on the ground.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GroundRun {
    /// The actor slot, or `None` for the camera.
    pub(crate) slot: Option<u32>,
    /// First tick of the run.
    pub(crate) first_tick: u32,
    /// Last tick of the run.
    pub(crate) last_tick: u32,
    /// Horizontal distance travelled over the run.
    pub(crate) path_m: f32,
    /// Origin at the first tick.
    pub(crate) start: [f32; 3],
    /// Origin at the last tick.
    pub(crate) end: [f32; 3],
    /// Least ground height over the run.
    pub(crate) ground_min_m: f32,
    /// Greatest ground height over the run.
    pub(crate) ground_max_m: f32,
    /// Ticks whose origin was over the map.
    pub(crate) on_map_ticks: u64,
}

/// Groups samples per slot into maximal consecutive ground runs.
pub(crate) fn ground_runs(samples: &BTreeMap<Option<u32>, Vec<GroundSample>>) -> Vec<GroundRun> {
    let mut runs = Vec::new();
    for (&slot, list) in samples {
        let mut current: Option<GroundRun> = None;
        for sample in list {
            if sample.clearance > GROUND_M {
                if let Some(run) = current.take() {
                    runs.push(run);
                }
                continue;
            }
            match &mut current {
                Some(run) if run.last_tick.checked_add(1) == Some(sample.tick) => {
                    run.path_m += horizontal(run.end, sample.origin);
                    run.last_tick = sample.tick;
                    run.end = sample.origin;
                    run.ground_min_m = run.ground_min_m.min(sample.ground_y);
                    run.ground_max_m = run.ground_max_m.max(sample.ground_y);
                    run.on_map_ticks = run.on_map_ticks.saturating_add(u64::from(sample.on_map));
                }
                _ => {
                    if let Some(run) = current.take() {
                        runs.push(run);
                    }
                    current = Some(GroundRun {
                        slot,
                        first_tick: sample.tick,
                        last_tick: sample.tick,
                        path_m: 0.0,
                        start: sample.origin,
                        end: sample.origin,
                        ground_min_m: sample.ground_y,
                        ground_max_m: sample.ground_y,
                        on_map_ticks: u64::from(sample.on_map),
                    });
                }
            }
        }
        if let Some(run) = current {
            runs.push(run);
        }
    }
    runs.sort_by_key(|run| (run.slot, run.first_tick));
    runs
}

/// Horizontal distance between two points.
fn horizontal(a: [f32; 3], b: [f32; 3]) -> f32 {
    let [ax, _, az] = a;
    let [bx, _, bz] = b;
    ((bx - ax) * (bx - ax) + (bz - az) * (bz - az)).sqrt()
}

/// `value` rounded to two decimal places.
pub(crate) fn round2(value: f32) -> f32 {
    (value * 100.0).round() / 100.0
}
