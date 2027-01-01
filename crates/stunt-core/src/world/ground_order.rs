//! The order `PLAYONE`'s scenery walk paints the terrain's Ground polygons in, from an eye.
//!
//! `PLAYONE` has no depth buffer: each Ground polygon is filled when the walk reaches it, so a
//! polygon painted later covers the row its neighbour's inclusive spans share with it
//! (`research/playone-exe/world-scene-ground-pass.md` section 6.11). The walk paints an
//! `SP_GLEAF` and then follows its chain (`0x23F6`, `0x23FC`), an `SP_2NODE`'s `ptr` before
//! its `next` (`0x1EC0`), an `SP_GROUND`'s finer patches before its chain (`0x23A8`, `0x23AD`),
//! and a plane's or slope's far side before the eye's side. So two polygons' order is that of
//! the node where their paths from the root part, or their order along one chain when one path
//! holds the other.

use std::cmp::Ordering;
use std::collections::HashMap;

use super::map_bin::MapArea;
use super::scenery::{GroundLeaf, PartitionStep, ScnNode, Split};
use super::slot_order::{Place, SlotEntry, Walk, far_child, high};

/// The walk's Ground polygons matched to the world's `MAP.BIN` areas, and the partition
/// steps their paths are made of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GroundOrder {
    /// The partition steps the paths index: only those on a matched polygon's path, since the
    /// walk holds far more and [`GroundOrder::ranks`] runs every frame.
    steps: Vec<CompactStep>,
    /// The distinct splits of `steps` whose far child depends on the eye.
    splits: Vec<Split>,
    /// Each matched polygon, in walk order.
    leaves: Vec<OrderedLeaf>,
    /// The number of areas the ranks cover.
    areas: usize,
}

/// One Ground polygon of a [`GroundOrder`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct OrderedLeaf {
    /// Its steps from the root, as indices into [`GroundOrder::steps`].
    path: Vec<usize>,
    /// The area it draws.
    area: usize,
    /// Its plane ([`GroundLeaf::plane`]).
    plane: ([i32; 3], i32),
}

/// One partition step of a [`GroundOrder`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct CompactStep {
    /// The node.
    node: ScnNode,
    /// The child under that node.
    child: u16,
    /// Its split in [`GroundOrder::splits`]; `None` when the order takes no eye.
    split: Option<usize>,
}

/// Collects the steps and splits that paths use, each once. The maps are only looked up,
/// never iterated, so the order stays that of first use.
#[derive(Default)]
struct Interner {
    steps: Vec<CompactStep>,
    splits: Vec<Split>,
    step_ids: HashMap<u32, usize>,
    split_ids: HashMap<Split, usize>,
}

impl Interner {
    /// The id of `step`, which the walk holds at `index`.
    fn step(&mut self, index: u32, step: &PartitionStep) -> usize {
        *self.step_ids.entry(index).or_insert_with(|| {
            let split = match step.split {
                Split::XPlane { .. }
                | Split::ZPlane { .. }
                | Split::HSlope { .. }
                | Split::VSlope { .. } => {
                    Some(*self.split_ids.entry(step.split).or_insert_with(|| {
                        self.splits.push(step.split);
                        self.splits.len().saturating_sub(1)
                    }))
                }
                Split::Pair | Split::Ground | Split::List => None,
            };
            self.steps.push(CompactStep {
                node: step.node,
                child: step.child,
                split,
            });
            self.steps.len().saturating_sub(1)
        })
    }
}

impl GroundOrder {
    /// The order of `leaves` (the walk's, in walk order, whose paths index `steps`), each
    /// matched to the area of `areas` with its anchors and colour, else to one with its
    /// anchors alone; a polygon no area matches, and a second polygon matching an area,
    /// are left out.
    pub(super) fn new(steps: &[PartitionStep], leaves: &[GroundLeaf], areas: &[MapArea]) -> Self {
        let key = |anchors: &[usize]| {
            let mut sorted = anchors.to_vec();
            sorted.sort_unstable();
            sorted
        };
        let mut exact: HashMap<(Vec<usize>, u8), usize> = HashMap::new();
        let mut loose: HashMap<Vec<usize>, Vec<usize>> = HashMap::new();
        for (index, area) in areas.iter().enumerate() {
            exact.entry((key(&area.verts), area.color)).or_insert(index);
            loose.entry(key(&area.verts)).or_default().push(index);
        }
        let mut taken = vec![false; areas.len()];
        let mut matched = Vec::new();
        let mut interner = Interner::default();
        for leaf in leaves {
            let anchors = key(&leaf.anchors);
            let area = exact
                .get(&(anchors.clone(), leaf.colour))
                .copied()
                .filter(|&a| !taken.get(a).copied().unwrap_or(true))
                .or_else(|| {
                    loose
                        .get(&anchors)?
                        .iter()
                        .copied()
                        .find(|&a| !taken.get(a).copied().unwrap_or(true))
                });
            let Some(area) = area else { continue };
            if let Some(t) = taken.get_mut(area) {
                *t = true;
            }
            matched.push(OrderedLeaf {
                path: root_path(steps, leaf.path)
                    .into_iter()
                    .map(|(index, step)| interner.step(index, step))
                    .collect(),
                area,
                plane: leaf.plane,
            });
        }
        Self {
            steps: interner.steps,
            splits: interner.splits,
            leaves: matched,
            areas: areas.len(),
        }
    }

    /// Each area's place in the walk from an eye at `eye` (DOS axes, metres), one entry per
    /// area: 1 for the first polygon painted, counting up, and 0 for an area no polygon of the
    /// walk matched or whose polygon faces away from the eye.
    #[must_use]
    pub fn ranks(&self, eye: [f32; 3]) -> Vec<u16> {
        if self.leaves.is_empty() {
            return vec![0; self.areas];
        }
        let eye_hi = eye.map(high);
        let eye_neg = eye.map(|c| high(-c));
        let far: Vec<Option<u16>> = self
            .splits
            .iter()
            .map(|&split| far_child(split, eye_hi, eye_neg))
            .collect();
        let mut order: Vec<usize> = (0..self.leaves.len()).collect();
        order.sort_by(|&a, &b| self.compare(&far, a, b));
        let mut ranks = vec![0u16; self.areas];
        for (place, &leaf) in order.iter().enumerate() {
            if let Some(OrderedLeaf {
                area,
                plane: (normal, distance),
                ..
            }) = self.leaves.get(leaf)
                && faces(*normal, *distance, eye_hi)
                && let Some(rank) = ranks.get_mut(*area)
            {
                *rank = u16::try_from(place.saturating_add(1)).unwrap_or(u16::MAX);
            }
        }
        ranks
    }

    /// The areas whose polygon the walk taken from `eye` toward `target` paints after `entry`,
    /// ascending; positions are DOS axes, metres. Empty when the eye and the target coincide.
    #[must_use]
    pub fn painted_after(&self, eye: [f32; 3], target: [f32; 3], entry: SlotEntry) -> Vec<u16> {
        let Some(walk) = Walk::new(eye, target, entry) else {
            return Vec::new();
        };
        let places: Vec<Place> = self
            .steps
            .iter()
            .map(|step| match step.split.and_then(|s| self.splits.get(s)) {
                Some(&split) => walk.split(split, step.child),
                // A node that takes no eye walks its first child without the entry.
                None if step.child == 0 => Place::Before,
                None => Place::With,
            })
            .collect();
        let mut after: Vec<u16> = self
            .leaves
            .iter()
            .filter(|leaf| {
                leaf.path
                    .iter()
                    .filter_map(|&step| places.get(step))
                    .find(|&&place| place != Place::With)
                    == Some(&Place::After)
            })
            .filter_map(|leaf| u16::try_from(leaf.area).ok())
            .collect();
        after.sort_unstable();
        after
    }

    /// The walk order of leaves `a` and `b`, given each split's far child (`far`): at the
    /// first step where their paths part, a plane's or slope's far side first; otherwise, and
    /// when one path holds the other, the order they were reached in (each node's children in
    /// index order, and a chain in its order).
    fn compare(&self, far: &[Option<u16>], a: usize, b: usize) -> Ordering {
        let (Some(leaf_a), Some(leaf_b)) = (self.leaves.get(a), self.leaves.get(b)) else {
            return a.cmp(&b);
        };
        let (path_a, path_b) = (&leaf_a.path, &leaf_b.path);
        let parted = path_a
            .iter()
            .zip(path_b)
            .find(|(x, y)| x != y)
            .and_then(|(&x, &y)| {
                let (sx, sy) = (self.steps.get(x)?, self.steps.get(y)?);
                let first = far.get(sx.split?).copied().flatten()?;
                (sx.node == sy.node).then_some((sx.child == first, sy.child == first))
            });
        match parted {
            Some((true, false)) => Ordering::Less,
            Some((false, true)) => Ordering::Greater,
            _ => a.cmp(&b),
        }
    }
}

/// Whether `PLAYONE` draws a Ground polygon with plane `normal`, `distance` from an eye whose
/// floored coordinates are `eye`: the sum of products less the distance is negative, as 32-bit
/// arithmetic keeps it (`0x23C5..0x23EC`, `jns` skipping the draw).
#[expect(
    clippy::cast_possible_truncation,
    reason = "the handler keeps a 32-bit sum: the truncation is the wrap it does"
)]
fn faces(normal: [i32; 3], distance: i32, eye: [i64; 3]) -> bool {
    let sum = normal.iter().zip(eye).fold(0i64, |acc, (&n, e)| {
        acc.wrapping_add(i64::from(n).wrapping_mul(e))
    });
    let wrapped = sum.wrapping_sub(i64::from(distance)) as i32;
    wrapped < 0
}

/// The steps from the root to the step at `last`, root first, each with its index, following
/// each step's parent; the path stops short at a step `steps` does not hold.
fn root_path(steps: &[PartitionStep], last: Option<u32>) -> Vec<(u32, &PartitionStep)> {
    let mut path = Vec::new();
    let mut at = last;
    while let Some((index, step)) = at.and_then(|i| Some((i, steps.get(i as usize)?))) {
        if path.len() > steps.len() {
            // A parent chain longer than the steps holds a cycle, which interning never makes.
            break;
        }
        path.push((index, step));
        at = step.parent;
    }
    path.reverse();
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(verts: &[usize], color: u8) -> MapArea {
        MapArea {
            color,
            verts: verts.to_vec(),
        }
    }

    /// A leaf whose plane `y = 1` (DOS axes, so up) faces every eye above it.
    fn leaf(path: Option<u32>, anchors: &[usize], colour: u8) -> GroundLeaf {
        GroundLeaf {
            leaf: 0,
            path,
            colour,
            anchors: anchors.to_vec(),
            plane: ([0, -1, 0], 1),
        }
    }

    fn step(node: u32, split: Split, child: u16, parent: Option<u32>) -> PartitionStep {
        PartitionStep {
            node: ScnNode(node),
            split,
            child,
            parent,
        }
    }

    /// Three areas: two under an `SP_XPLANE` at `x = 100`, one each side, and one before it
    /// on the chain.
    fn plane_order() -> GroundOrder {
        let plane = Split::XPlane {
            origin: 0,
            sortvalue: 100,
        };
        let steps = vec![step(5, plane, 0, None), step(5, plane, 1, None)];
        let areas = [
            area(&[0, 1, 2], 1),
            area(&[1, 2, 3], 2),
            area(&[2, 3, 4], 3),
        ];
        let leaves = [
            leaf(None, &[2, 3, 4], 3),
            leaf(Some(0), &[0, 1, 2], 1),
            leaf(Some(1), &[1, 2, 3], 2),
        ];
        GroundOrder::new(&steps, &leaves, &areas)
    }

    #[test]
    fn a_plane_paints_its_far_side_first() {
        let order = plane_order();
        // An eye with a negated x of -50 has a sum of 50, so it lies on the lesser side and
        // the greater side (child 0) is far.
        assert_eq!(order.ranks([50.0, 0.0, 0.0]), vec![2, 3, 1]);
        // At x = 150 the sum is -50: the eye is on the greater side, so child 1 comes first.
        assert_eq!(order.ranks([150.0, 0.0, 0.0]), vec![3, 2, 1]);
    }

    /// An entry on the plane's far side comes before the near side's area, and one on the near
    /// side before none.
    #[test]
    fn an_entry_is_painted_before_the_nearer_areas() {
        let order = plane_order();
        let after = |eye: f32, entry: f32| {
            let entry = SlotEntry {
                position: [entry, 0.0, 0.0],
                extent: 1,
            };
            order.painted_after([eye, 0.0, 0.0], [eye, 0.0, 500.0], entry)
        };
        // The areas' ranks from here are 2, 3 and 1.
        assert_eq!(after(50.0, 500.0), [1]);
        assert!(after(50.0, -500.0).is_empty());
        // From here they are 3, 2 and 1.
        assert_eq!(after(150.0, -500.0), [0]);
        assert!(after(150.0, 500.0).is_empty());
    }

    #[test]
    fn a_pair_paints_its_pointer_first_from_any_eye() {
        let steps = vec![step(7, Split::Pair, 0, None), step(7, Split::Pair, 1, None)];
        let areas = [area(&[0, 1, 2], 1), area(&[1, 2, 3], 2)];
        let leaves = [leaf(Some(0), &[0, 1, 2], 1), leaf(Some(1), &[1, 2, 3], 2)];
        let order = GroundOrder::new(&steps, &leaves, &areas);
        for eye in [[-1.0e4, 0.0, 0.0], [1.0e4, 0.0, 1.0e4]] {
            assert_eq!(order.ranks(eye), vec![1, 2]);
        }
    }

    #[test]
    fn a_leaf_facing_away_from_the_eye_has_no_place() {
        let areas = [area(&[0, 1, 2], 1)];
        let order = GroundOrder::new(&[], &[leaf(None, &[0, 1, 2], 1)], &areas);
        // -y . floor(eye) - 1 is negative above the plane and not below it.
        assert_eq!(order.ranks([0.0, 5.0, 0.0]), vec![1]);
        assert_eq!(order.ranks([0.0, -5.0, 0.0]), vec![0]);
    }

    #[test]
    fn a_leaf_matches_its_area_by_anchors_when_its_colour_differs() {
        let areas = [area(&[0, 1, 2], 9), area(&[4, 5, 6], 1)];
        let leaves = [leaf(None, &[2, 0, 1], 1), leaf(None, &[7, 8, 9], 1)];
        let order = GroundOrder::new(&[], &leaves, &areas);
        assert_eq!(order.ranks([0.0; 3]), vec![1, 0]);
    }

    /// One area and one leaf per path, in walk order.
    fn one_leaf_each(paths: &[Option<u32>]) -> (Vec<GroundLeaf>, Vec<MapArea>) {
        paths
            .iter()
            .enumerate()
            .map(|(i, &path)| {
                let anchors = [i, i.saturating_add(1), i.saturating_add(2)];
                (leaf(path, &anchors, 1), area(&anchors, 1))
            })
            .unzip()
    }

    /// The order as it was before compaction: every step's far child, over the walk's steps.
    fn uncompacted_ranks(
        steps: &[PartitionStep],
        paths: &[Option<u32>],
        eye: [f32; 3],
    ) -> Vec<u16> {
        let eye_hi = eye.map(high);
        let eye_neg = eye.map(|c| high(-c));
        let far: Vec<Option<u16>> = steps
            .iter()
            .map(|s| far_child(s.split, eye_hi, eye_neg))
            .collect();
        let full: Vec<Vec<u32>> = paths
            .iter()
            .map(|&last| {
                let mut path: Vec<u32> = std::iter::successors(last, |&i| {
                    let step = steps.get(i as usize)?;
                    step.parent
                })
                .collect();
                path.reverse();
                path
            })
            .collect();
        let mut order: Vec<usize> = (0..paths.len()).collect();
        order.sort_by(|&a, &b| {
            let parted = full
                .get(a)
                .zip(full.get(b))
                .and_then(|(pa, pb)| pa.iter().zip(pb).find(|(x, y)| x != y))
                .and_then(|(&x, &y)| {
                    let (sx, sy) = (steps.get(x as usize)?, steps.get(y as usize)?);
                    let first = far.get(x as usize).copied().flatten()?;
                    (sx.node == sy.node).then_some((sx.child == first, sy.child == first))
                });
            match parted {
                Some((true, false)) => Ordering::Less,
                Some((false, true)) => Ordering::Greater,
                _ => a.cmp(&b),
            }
        });
        let mut ranks = vec![0u16; paths.len()];
        for (place, &i) in order.iter().enumerate() {
            if let Some(rank) = ranks.get_mut(i)
                && faces([0, -1, 0], 1, eye_hi)
            {
                *rank = u16::try_from(place.saturating_add(1)).unwrap_or(u16::MAX);
            }
        }
        ranks
    }

    fn push(steps: &mut Vec<PartitionStep>, step: PartitionStep) -> u32 {
        let index = u32::try_from(steps.len()).unwrap();
        steps.push(step);
        index
    }

    fn decoys(steps: &mut Vec<PartitionStep>) {
        let split = Split::ZPlane {
            origin: 7,
            sortvalue: 7,
        };
        for _ in 0..10_000 {
            push(steps, step(999, split, 0, None));
        }
    }

    #[test]
    fn compaction_drops_unused_steps_and_deduplicates_splits() {
        let plane = Split::XPlane {
            origin: 0,
            sortvalue: 100,
        };
        let mut steps = Vec::new();
        decoys(&mut steps);
        let root0 = push(&mut steps, step(5, plane, 0, None));
        decoys(&mut steps);
        let root1 = push(&mut steps, step(5, plane, 1, None));
        let under0 = push(&mut steps, step(6, plane, 0, Some(root0)));
        let under1 = push(&mut steps, step(6, plane, 1, Some(root0)));
        decoys(&mut steps);
        let paths = [Some(under0), Some(under1), Some(root1)];
        let (leaves, areas) = one_leaf_each(&paths);
        let order = GroundOrder::new(&steps, &leaves, &areas);
        assert_eq!(order.steps.len(), 4);
        assert_eq!(order.splits, vec![plane]);
        assert_eq!(order.ranks([50.0, 0.0, 0.0]), vec![1, 2, 3]);
        assert_eq!(order.ranks([150.0, 0.0, 0.0]), vec![3, 2, 1]);
    }

    #[test]
    fn compacted_ranks_match_uncompacted_across_split_kinds_and_eyes() {
        let x = Split::XPlane {
            origin: 0,
            sortvalue: 100,
        };
        let z = Split::ZPlane {
            origin: -20,
            sortvalue: 20,
        };
        let h = Split::HSlope {
            slope: 16384,
            coord: 30,
        };
        let v = Split::VSlope {
            slope: -16384,
            coord: -10,
        };
        let mut steps = Vec::new();
        decoys(&mut steps);
        let mut paths = Vec::new();
        let list = Split::List;
        let top: Vec<u32> = (0..4)
            .map(|child| push(&mut steps, step(1, list, child, None)))
            .collect();
        // Each subtree nests two splits; nodes under different parents share split values.
        let subtrees = [(x, z), (h, v), (Split::Pair, x), (Split::Ground, h)];
        for ((parent, (outer, inner)), node) in
            top.into_iter().zip(subtrees).zip((10u32..).step_by(10))
        {
            for child in 0..2 {
                let above = push(&mut steps, step(node, outer, child, Some(parent)));
                // A path that another path holds.
                paths.push(Some(above));
                for leaf_child in 0..2 {
                    let id = node.saturating_add(u32::from(child)).saturating_add(1);
                    let below = push(&mut steps, step(id, inner, leaf_child, Some(above)));
                    paths.push(Some(below));
                    paths.push(Some(below));
                }
                decoys(&mut steps);
            }
        }
        paths.push(None);
        let (leaves, areas) = one_leaf_each(&paths);
        let order = GroundOrder::new(&steps, &leaves, &areas);
        assert_eq!(order.splits.len(), 4);

        let values = [
            -200.0f32, -10.5, -10.0, -0.5, -0.0, 0.0, 0.5, 29.5, 30.0, 99.5, 100.0, 100.5, 101.0,
            200.0,
        ];
        for ex in values {
            for ez in values {
                for ey in [5.0, 40.5, -0.5] {
                    let eye = [ex, ey, ez];
                    assert_eq!(
                        order.ranks(eye),
                        uncompacted_ranks(&steps, &paths, eye),
                        "eye {eye:?}"
                    );
                }
            }
        }
    }

    /// Interning never makes such a path; it must not panic.
    #[test]
    fn leaves_naming_unknown_steps_keep_walk_order() {
        let plane = Split::XPlane {
            origin: 0,
            sortvalue: 100,
        };
        let steps = vec![step(5, plane, 0, Some(70)), step(6, plane, 1, Some(80))];
        let paths = [Some(50), Some(50), Some(60), Some(0), Some(1)];
        let (leaves, areas) = one_leaf_each(&paths);
        let order = GroundOrder::new(&steps, &leaves, &areas);
        for eye in [[50.0, 0.0, 0.0], [150.0, 0.0, 0.0]] {
            assert_eq!(order.ranks(eye), vec![1, 2, 3, 4, 5]);
        }
    }

    #[test]
    fn no_leaves_rank_every_area_zero() {
        let areas = [area(&[0, 1, 2], 1), area(&[1, 2, 3], 2)];
        let order = GroundOrder::new(&[], &[], &areas);
        assert_eq!(order.ranks([1.0, 2.0, 3.0]), vec![0, 0]);
    }
}
