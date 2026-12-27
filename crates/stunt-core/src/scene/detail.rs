//! Detail windows: a film cut into runs of whole shots, and the world each can be built into.

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;
use std::sync::Arc;

use crate::anchor::AnchorPoint;
use crate::contracts::{CameraTransform, ShapeExtent, SodModelIr};
use crate::flm::FilmTimeline;
use crate::sod::ShadeLight;
use crate::world::{
    Bake, LodSpan, SceneryTree, ShapeStandIns, World, WorldInputs, build_world_placed,
    place_props_within,
};

use super::projection::{lod_spans, max_magnification};

/// A run of a film's whole shots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailWindow {
    /// The film ticks whose cameras lie among [`Self::slices`].
    pub ticks: Range<u32>,
    /// Indices into [`FilmTimeline::slices`].
    pub slices: Range<usize>,
}

/// The windows of `timeline`, partitioning its slices and the ticks `0..u32::MAX`, every
/// boundary a cut's tick.
///
/// Each takes whole shots until it spans `min_ticks`, so only the last may span less. A
/// timeline with no slices has none.
#[must_use]
pub fn detail_windows(timeline: &FilmTimeline, min_ticks: u32) -> Vec<DetailWindow> {
    let slices = timeline.slices();
    let mut windows = Vec::new();
    let (mut first, mut start) = (0, 0);
    for (index, slice) in slices.iter().enumerate().skip(1) {
        if slice.record.camera.cut_from_previous
            && slice.tick.saturating_sub(start) >= min_ticks.max(1)
        {
            windows.push(DetailWindow {
                ticks: start..slice.tick,
                slices: first..index,
            });
            (first, start) = (index, slice.tick);
        }
    }
    if !slices.is_empty() {
        windows.push(DetailWindow {
            ticks: start..u32::MAX,
            slices: first..slices.len(),
        });
    }
    windows
}

/// The index of the window holding the pose [`FilmTimeline::sample`] gives at `tick`: the
/// first for a tick that is negative or not finite, `None` for no windows.
#[must_use]
pub fn window_at(windows: &[DetailWindow], tick: f32) -> Option<usize> {
    if windows.is_empty() {
        return None;
    }
    let begun = if tick.is_finite() {
        windows.partition_point(|window| window.ticks.start as f32 <= tick)
    } else {
        0
    };
    Some(begun.saturating_sub(1))
}

/// What a world build reads of the slice cameras it is seen along.
pub(super) struct CameraPath {
    pub(super) eyes: Vec<[f32; 3]>,
    pub(super) max_zoom: f32,
    pub(super) lod_spans: Vec<LodSpan>,
}

impl CameraPath {
    pub(super) fn new(cameras: &[CameraTransform]) -> Self {
        Self {
            eyes: cameras.iter().map(|camera| camera.eye).collect(),
            max_zoom: max_magnification(cameras),
            lod_spans: lod_spans(cameras),
        }
    }
}

/// Adds to `extents` those of the shapes `world` draws baked or facing, from `shapes`; an id
/// already there keeps its extent.
pub(super) fn add_placed_extents(
    extents: &mut HashMap<u16, ShapeExtent>,
    world: &World,
    shapes: &HashMap<u16, SodModelIr>,
) {
    for record in world.placements.records.iter().filter(|r| r.drawn) {
        if let Entry::Vacant(slot) = extents.entry(record.shape)
            && let Some(extent) = shapes.get(&record.shape).and_then(SodModelIr::extent)
        {
            slot.insert(extent);
        }
    }
}

/// What a load built its world from, kept to build a world for any [`DetailWindow`]
/// ([`super::FilmScene::load_with_detail_source`]).
#[derive(Debug, Clone)]
pub struct DetailSource {
    pub(super) anchors: Vec<AnchorPoint>,
    pub(super) shapes: HashMap<u16, SodModelIr>,
    pub(super) anchored: HashMap<u16, Vec<u8>>,
    pub(super) stand_ins: Option<Arc<dyn ShapeStandIns>>,
    pub(super) light: ShadeLight,
    /// The slices' cameras; empty when the world is not built from scenery.
    pub(super) cameras: Vec<CameraTransform>,
}

/// One window's or flight's world, with what its scene lacks to draw it.
#[derive(Debug, Clone)]
pub struct DetailWorld {
    /// The world, mesh and all.
    pub world: World,
    /// The shapes of its [`World::view_facing`] props, in id order.
    pub facing_shapes: Vec<(u16, SodModelIr)>,
    /// The extents of the shapes it places.
    pub placed_extents: HashMap<u16, ShapeExtent>,
}

impl DetailSource {
    /// The complete world seen along `window`'s slices alone, at `detail` times `PLAYONE`'s
    /// level of detail; a node those slices reach keeps its finer models where the load's walk
    /// of the whole film keeps them, and a prop is culled as under a pixel only where the whole
    /// film's cameras would cull it. `scenery` and `map` are those of the load.
    ///
    /// A `detail` above the load's source detail may leave out shapes `RES` files hold. `None`
    /// for a window outside the film, on the features island, or with nothing to build.
    #[must_use]
    pub fn build(
        &self,
        scenery: SceneryTree<'_>,
        map: Option<&[u8]>,
        window: &DetailWindow,
        detail: u8,
    ) -> Option<DetailWorld> {
        let cameras = self
            .cameras
            .get(window.slices.clone())
            .filter(|cameras| !cameras.is_empty())?;
        let path = CameraPath::new(cameras);
        let film = CameraPath::new(&self.cameras);
        let models = self.shapes.keys().copied().collect();
        let placements =
            place_props_within(scenery, &models, &path.lod_spans, &film.lod_spans, detail);
        let world = build_world_placed(
            &WorldInputs {
                anchors: &self.anchors,
                map,
                scenery: Some(scenery),
                view_eyes: &film.eyes,
                max_zoom: film.max_zoom,
                lod_spans: &path.lod_spans,
                scenery_detail: detail,
                anchored_shapes: &self.anchored,
                stand_ins: self.stand_ins.as_deref(),
                light: self.light,
            },
            &self.shapes,
            Bake::Shared,
            Some(placements),
        )?;
        Some(self.complete(world))
    }

    /// `world`, which [`Self::build`] of an equal source gave, with what a scene lacks to draw
    /// it: the two halves of a build split between two threads.
    #[must_use]
    pub fn complete(&self, world: World) -> DetailWorld {
        let facing: BTreeSet<u16> = world.view_facing.iter().map(|prop| prop.shape).collect();
        let facing_shapes = facing
            .into_iter()
            .filter_map(|id| self.shapes.get(&id).map(|shape| (id, shape.clone())))
            .collect();
        let mut placed_extents = HashMap::new();
        add_placed_extents(&mut placed_extents, &world, &self.shapes);
        DetailWorld {
            world,
            facing_shapes,
            placed_extents,
        }
    }

    /// The bytes of the tables, streams and shape geometry held, allocator overhead and decode
    /// records aside.
    #[must_use]
    pub fn retained_bytes(&self) -> usize {
        let stand_ins = self
            .stand_ins
            .as_deref()
            .map_or(0, ShapeStandIns::retained_bytes);
        let held = self
            .anchored
            .values()
            .map(Vec::len)
            .chain(self.shapes.values().map(shape_bytes));
        std::iter::once(stand_ins)
            .chain(held)
            .chain([size_of_val(&*self.anchors), size_of_val(&*self.cameras)])
            .fold(0, usize::saturating_add)
    }
}

/// The bytes of `shape`'s geometry.
fn shape_bytes(shape: &SodModelIr) -> usize {
    let gouraud = shape.gouraud.iter().map(|polygon| {
        [
            size_of_val(polygon),
            size_of_val(&*polygon.corners),
            size_of_val(&*polygon.values),
            size_of_val(&*polygon.normals),
        ]
        .into_iter()
        .fold(0, usize::saturating_add)
    });
    let paint = shape
        .paint
        .iter()
        .flat_map(|paint| [size_of_val(&*paint.places), size_of_val(&*paint.sorts)]);
    gouraud
        .chain(paint)
        .chain([
            size_of_val(&*shape.vertices),
            size_of_val(&*shape.indices),
            size_of_val(&*shape.nodes),
            size_of_val(&*shape.sprites),
            size_of_val(&*shape.rank_spheres),
            size_of_val(&*shape.register_tape.steps),
            size_of_val(&*shape.register_corners),
        ])
        .fold(0, usize::saturating_add)
}

#[cfg(test)]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "tick arithmetic on a few synthetic slices"
)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::contracts::palette::PaletteControls;
    use crate::contracts::{BankVariables, CameraTransform, TrajectoryRecord, VisibilityCondition};
    use crate::flm::SliceKeyframe;
    use crate::scene::GateView;
    use crate::scene::projection::lod_spans;
    use crate::scene::projection::tests::{LEAF, STAND_IN, gate_timelines, one_node, scn};
    use crate::world::place_props_among;

    /// One slice every 10 ticks through `cameras`.
    fn timeline(cameras: impl IntoIterator<Item = CameraTransform>) -> FilmTimeline {
        let slices = (0u32..)
            .zip(cameras)
            .map(|(index, camera)| SliceKeyframe {
                record: TrajectoryRecord {
                    tick: index * 10,
                    camera,
                    actors: Vec::new(),
                    audio_cues: Vec::new(),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
                tick: index * 10,
                tick_duration: 10,
            })
            .collect();
        FilmTimeline::new(slices, Vec::new())
    }

    /// A timeline of `count` slices that cuts before each slice of `cuts`.
    fn cut_at(count: usize, cuts: &[usize]) -> FilmTimeline {
        timeline((0..count).map(|i| CameraTransform {
            cut_from_previous: cuts.contains(&i),
            ..CameraTransform::default()
        }))
    }

    fn window(ticks: Range<u32>, slices: Range<usize>) -> DetailWindow {
        DetailWindow { ticks, slices }
    }

    #[test]
    fn windows_take_whole_shots_until_they_span_the_minimum() {
        // Shots start at ticks 0, 10, 20, 60, 70 and 120.
        let film = cut_at(14, &[1, 2, 6, 7, 12]);
        assert_eq!(
            detail_windows(&film, 30),
            [
                window(0..60, 0..6),
                window(60..120, 6..12),
                window(120..u32::MAX, 12..14),
            ]
        );
        // A minimum of one tick, or none, gives a window a shot.
        for min_ticks in [0, 1] {
            let shots = detail_windows(&film, min_ticks);
            assert_eq!(shots.len(), 6, "{shots:?}");
        }
        assert_eq!(detail_windows(&film, 10_000), [window(0..u32::MAX, 0..14)]);
    }

    #[test]
    fn windows_partition_the_film_with_every_boundary_at_a_cut() {
        let film = cut_at(40, &[0, 3, 4, 11, 19, 20, 33, 39]);
        for min_ticks in [1, 25, 75, 150] {
            let windows = detail_windows(&film, min_ticks);
            assert_eq!(windows[0].ticks.start, 0);
            assert_eq!(windows[0].slices.start, 0);
            let last = windows.last().expect("a window");
            assert_eq!((last.ticks.end, last.slices.end), (u32::MAX, 40));
            for pair in windows.windows(2) {
                let [a, b] = pair else { continue };
                assert_eq!(a.ticks.end, b.ticks.start);
                assert_eq!(a.slices.end, b.slices.start);
                let first = &film.slices()[b.slices.start];
                assert!(first.record.camera.cut_from_previous);
                assert_eq!(first.tick, b.ticks.start);
                assert!(a.ticks.end - a.ticks.start >= min_ticks, "{a:?}");
            }
        }
    }

    #[test]
    fn a_film_with_no_cut_is_one_window_and_an_empty_film_none() {
        assert_eq!(
            detail_windows(&cut_at(5, &[]), 1),
            [window(0..u32::MAX, 0..5)]
        );
        assert!(detail_windows(&cut_at(0, &[]), 1).is_empty());
    }

    #[test]
    fn window_at_finds_the_window_of_the_sampled_pose() {
        let windows = detail_windows(&cut_at(6, &[2, 4]), 1);
        let at = |tick| window_at(&windows, tick);
        assert_eq!(at(0.0), Some(0));
        assert_eq!(at(19.999), Some(0));
        assert_eq!(at(20.0), Some(1));
        assert_eq!(at(40.0), Some(2));
        assert_eq!(at(1.0e9), Some(2));
        assert_eq!(at(-5.0), Some(0));
        assert_eq!(at(f32::NAN), Some(0));
        assert_eq!(at(f32::INFINITY), Some(0));
        assert_eq!(window_at(&[], 3.0), None);
    }

    /// `every_gate_a_sampled_camera_opens_has_both_branches_placed`, a window at a time.
    #[test]
    fn every_gate_a_window_camera_opens_has_both_branches_placed_in_that_window() {
        let cameras: Vec<CameraTransform> = gate_timelines()
            .into_iter()
            .flat_map(|shot| {
                shot.into_iter()
                    .enumerate()
                    .map(|(i, camera)| CameraTransform {
                        cut_from_previous: i == 0 || camera.cut_from_previous,
                        ..camera
                    })
            })
            .collect();
        let film = timeline(cameras.iter().copied());
        let words = scn(&one_node());
        let models = HashSet::from([LEAF, STAND_IN]);
        let gate = VisibilityCondition::LodBranch {
            point: [300.0, 0.0, 0.0],
            ext: 10,
            splitdist: 105,
            near: true,
        };
        for (min_ticks, count) in [(1, 5), (50, 2)] {
            let windows = detail_windows(&film, min_ticks);
            assert_eq!(windows.len(), count, "{windows:?}");
            let mut opened = 0u32;
            for (index, window) in windows.iter().enumerate() {
                let spans = lod_spans(&cameras[window.slices.clone()]);
                let placements = place_props_among(words.as_slice().into(), &models, &spans, 1);
                let placed = placements.props.iter().any(|p| p.shape == LEAF);
                let end = window.ticks.end.min(film.total_ticks() + 5);
                let quarters = (window.ticks.start * 4..end * 4).map(|k| k as f32 / 4.0);
                for tick in quarters.chain([end as f32 - 0.001]) {
                    assert_eq!(window_at(&windows, tick), Some(index), "tick {tick}");
                    let camera = film.sample(tick).expect("a record").camera;
                    if GateView::new(&camera).holds(&gate) {
                        opened += 1;
                        assert!(placed, "window {index} tick {tick} opened the gate");
                    }
                }
            }
            assert!(opened > 0, "no window opened the gate");
        }
    }
}
