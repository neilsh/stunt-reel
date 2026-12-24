//! The open-model score (`--score-open-models`): how far a film's contacts and framing on the
//! island survive when every placement and actor draws as its open model
//! (`research/parity/measurement/open-models.md`).
//!
//! Each island target whose shape has an open model gets a twin: the box [`OpenModels::lookup`] gives its shape, at the same
//! position. Each subject-tick is tested against both, so the game's contact kind and ours can
//! be compared placement by placement; framing compares the placements each tick frames.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::geometry::{Aabb, Kind, Target, cell_coordinate, framed_px_with_focal};
use crate::island_features::{OpenModels, Role};

/// The open-model twins of a set of island targets.
#[derive(Debug, Default)]
pub(crate) struct OpenTwins {
    /// Twins of the targets whose shape has an open model; `index` is the game target's.
    pub(crate) targets: Vec<Target>,
    /// [`target_grid`] of `targets`, by position in `targets`.
    pub(crate) grid: BTreeMap<(i32, i32), Vec<u32>>,
}

impl OpenTwins {
    /// The twin of every target in `game` whose shape `models` draws as a scenery box.
    pub(crate) fn new(game: &[Target], models: &OpenModels) -> Self {
        let targets: Vec<Target> = game
            .iter()
            .filter_map(|target| {
                let model = models.lookup(target.shape, Role::Scenery)?;
                Some(twin(
                    target,
                    model.min,
                    model.max,
                    model.solid && !model.pass_through,
                ))
            })
            .collect();
        let grid = target_grid(&targets);
        Self { targets, grid }
    }
}

/// `target` drawn as the box `min`-`max` about its position: solid throughout when `solid`, else
/// a box an actor may pass inside, like a tunnel.
pub(crate) fn twin(target: &Target, min: [f32; 3], max: [f32; 3], solid: bool) -> Target {
    let extent = Aabb { min, max }.translated(target.position);
    Target {
        extent,
        solids: if solid { vec![extent] } else { Vec::new() },
        tops: 0,
        centre: extent.centre(),
        radius: extent.half_diagonal(),
        ..target.clone()
    }
}

/// The grid cells each of `targets` reaches, grown by [`super::geometry::NEAR_M`], to their
/// positions in `targets`.
pub(crate) fn target_grid(targets: &[Target]) -> BTreeMap<(i32, i32), Vec<u32>> {
    let mut grid: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    for (position, target) in targets.iter().enumerate() {
        let Ok(position) = u32::try_from(position) else {
            break;
        };
        let [min_x, _, min_z] = target.extent.min;
        let [max_x, _, max_z] = target.extent.max;
        let near = super::geometry::NEAR_M;
        for cell_x in cell_coordinate(min_x - near)..=cell_coordinate(max_x + near) {
            for cell_z in cell_coordinate(min_z - near)..=cell_coordinate(max_z + near) {
                grid.entry((cell_x, cell_z)).or_default().push(position);
            }
        }
    }
    grid
}

/// Row and column of a kind in [`Score::confusion`]: none, near, box, solid.
fn slot(kind: Option<Kind>) -> usize {
    match kind {
        None => 0,
        Some(Kind::Near) => 1,
        Some(Kind::Box) => 2,
        Some(Kind::Solid) => 3,
    }
}

/// One film's open-model score.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(crate) struct Score {
    /// Subject-ticks touching (box or solid) some placement in the game.
    pub(crate) contact_ticks: u64,
    /// Of those, the ones whose subject also touches one of those placements' twins.
    pub(crate) matched_ticks: u64,
    /// Placements by game kind (row) and our kind (column), each the strongest over the film:
    /// none, near, box, solid.
    pub(crate) confusion: [[u32; 4]; 4],
    /// Sum over framing ticks of the Jaccard index of the placements framed.
    pub(crate) framing_sum: f64,
    /// Ticks on which the game or ours frames at least one placement.
    pub(crate) framing_ticks: u64,
    /// Strongest kind per placement so far, game then ours; folded into `confusion` by
    /// [`Self::finish`].
    #[serde(skip)]
    pub(crate) kinds: BTreeMap<u32, (Option<Kind>, Option<Kind>)>,
}

impl Score {
    /// Records one subject's contacts on one tick: `game` and `ours` map placement indices to
    /// the kind found against the game target and its twin.
    pub(crate) fn add_subject(&mut self, game: &BTreeMap<u32, Kind>, ours: &BTreeMap<u32, Kind>) {
        let touched: Vec<u32> = game
            .iter()
            .filter(|(_, kind)| **kind != Kind::Near)
            .map(|(index, _)| *index)
            .collect();
        if !touched.is_empty() {
            self.contact_ticks = self.contact_ticks.saturating_add(1);
            if touched
                .iter()
                .any(|index| ours.get(index).is_some_and(|kind| *kind != Kind::Near))
            {
                self.matched_ticks = self.matched_ticks.saturating_add(1);
            }
        }
        for (&index, &kind) in game {
            let entry = self.kinds.entry(index).or_default();
            entry.0 = Some(entry.0.map_or(kind, |k| k.max(kind)));
        }
        for (&index, &kind) in ours {
            let entry = self.kinds.entry(index).or_default();
            entry.1 = Some(entry.1.map_or(kind, |k| k.max(kind)));
        }
    }

    /// Records one tick's framed placement sets.
    pub(crate) fn add_framing(&mut self, game: &BTreeSet<u32>, ours: &BTreeSet<u32>) {
        let union = game.union(ours).count();
        if union == 0 {
            return;
        }
        let both = game.intersection(ours).count();
        #[expect(
            clippy::cast_precision_loss,
            reason = "placement counts stay far below 2^52"
        )]
        let jaccard = both as f64 / union as f64;
        self.framing_sum += jaccard;
        self.framing_ticks = self.framing_ticks.saturating_add(1);
    }

    /// Folds the per-placement kinds into [`Self::confusion`].
    pub(crate) fn finish(&mut self) {
        for (game, ours) in std::mem::take(&mut self.kinds).into_values() {
            if let Some(cell) = self
                .confusion
                .get_mut(slot(game))
                .and_then(|row| row.get_mut(slot(ours)))
            {
                *cell = cell.saturating_add(1);
            }
        }
    }

    /// Share of contact subject-ticks ours keeps; `None` with no contact.
    pub(crate) fn recall(&self) -> Option<f64> {
        #[expect(
            clippy::cast_precision_loss,
            reason = "tick counts stay far below 2^52"
        )]
        (self.contact_ticks > 0).then(|| self.matched_ticks as f64 / self.contact_ticks as f64)
    }

    /// Placements whose strongest game kind (over every subject, the camera included) is box,
    /// within 1 m of the extent box but clear of its solids, and ours solid.
    pub(crate) fn actor_in_rock(&self) -> u32 {
        self.cell(Some(Kind::Box), Some(Kind::Solid))
    }

    /// Placements solid-touched in the game whose twin is only near, untouched or missing.
    pub(crate) fn missed_solid(&self) -> u32 {
        self.cell(Some(Kind::Solid), None)
            .saturating_add(self.cell(Some(Kind::Solid), Some(Kind::Near)))
    }

    /// Mean framing Jaccard; `None` with no framing tick.
    pub(crate) fn framing(&self) -> Option<f64> {
        #[expect(
            clippy::cast_precision_loss,
            reason = "tick counts stay far below 2^52"
        )]
        (self.framing_ticks > 0).then(|| self.framing_sum / self.framing_ticks as f64)
    }

    /// The confusion count of game kind `game` against our kind `ours`.
    pub(crate) fn cell(&self, game: Option<Kind>, ours: Option<Kind>) -> u32 {
        self.confusion
            .get(slot(game))
            .and_then(|row| row.get(slot(ours)))
            .copied()
            .unwrap_or(0)
    }
}

/// The indices of `targets` framed from `eye` looking along `direction` with focal length
/// `focal` (pixels), by [`framed_px_with_focal`].
pub(crate) fn framed<'a>(
    eye: [f32; 3],
    direction: [f32; 3],
    focal: f32,
    targets: impl IntoIterator<Item = &'a Target>,
) -> BTreeSet<u32> {
    targets
        .into_iter()
        .filter(|t| framed_px_with_focal(eye, direction, focal, t.centre, t.radius).is_some())
        .map(|t| t.index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map_contacts::geometry::{contact, focal_px};

    fn target(index: u32, min: [f32; 3], max: [f32; 3], solid: bool) -> Target {
        let extent = Aabb { min, max };
        Target {
            index,
            placement: index,
            shape: 1,
            node: 0,
            position: [0.0; 3],
            extent,
            solids: if solid { vec![extent] } else { Vec::new() },
            tops: 0,
            centre: extent.centre(),
            radius: extent.half_diagonal(),
        }
    }

    /// Runs a point actor along `x` at `y = 1`, `z = 0` through `game` and `ours`.
    fn walk(game: &Target, ours: &Target) -> Score {
        let mut score = Score::default();
        for step in -20..=20 {
            #[expect(clippy::cast_precision_loss, reason = "small test steps")]
            let x = step as f32;
            let subject = Aabb::point([x, 1.0, 0.0]);
            let pick = |t: &Target| {
                contact(subject, t).map_or_default(|c| BTreeMap::from([(t.index, c.kind)]))
            };
            score.add_subject(&pick(game), &pick(ours));
        }
        score.finish();
        score
    }

    #[test]
    fn tunnel_crossed_in_game_is_actor_in_rock_against_a_solid_twin() {
        // The game's tunnel: an extent box with no solid inside.
        let game = target(0, [-5.0, 0.0, -3.0], [5.0, 4.0, 3.0], false);
        let solid = twin(&game, [-5.0, 0.0, -3.0], [5.0, 4.0, 3.0], true);
        let score = walk(&game, &solid);
        assert_eq!(score.actor_in_rock(), 1);
        assert_eq!(score.recall(), Some(1.0));

        let tunnel = twin(&game, [-5.0, 0.0, -3.0], [5.0, 4.0, 3.0], false);
        let score = walk(&game, &tunnel);
        assert_eq!(score.actor_in_rock(), 0);
        assert_eq!(score.cell(Some(Kind::Box), Some(Kind::Box)), 1);
    }

    #[test]
    fn a_solid_the_twin_moved_away_is_missed() {
        let game = target(0, [-1.0, 0.0, -1.0], [1.0, 2.0, 1.0], true);
        let away = twin(&game, [50.0, 0.0, 50.0], [52.0, 2.0, 52.0], true);
        let score = walk(&game, &away);
        assert_eq!(score.missed_solid(), 1);
        assert_eq!(score.recall(), Some(0.0));
    }

    #[test]
    fn framing_skips_a_box_behind_the_camera() {
        let ahead = target(0, [-2.0, -2.0, 18.0], [2.0, 2.0, 22.0], true);
        let behind = target(1, [-2.0, -2.0, -22.0], [2.0, 2.0, -18.0], true);
        let set = framed([0.0; 3], [0.0, 0.0, 1.0], focal_px(60.0), [&ahead, &behind]);
        assert_eq!(set, BTreeSet::from([0]));
    }

    #[test]
    fn framing_jaccard_averages_over_ticks_with_a_framed_placement() {
        let mut score = Score::default();
        score.add_framing(&BTreeSet::from([1, 2]), &BTreeSet::from([2, 3]));
        score.add_framing(&BTreeSet::new(), &BTreeSet::new());
        score.add_framing(&BTreeSet::from([4]), &BTreeSet::from([4]));
        assert_eq!(score.framing_ticks, 2);
        let framing = score.framing().unwrap_or_default();
        assert!((framing - f64::midpoint(1.0 / 3.0, 1.0)).abs() < 1e-9);
    }
}
