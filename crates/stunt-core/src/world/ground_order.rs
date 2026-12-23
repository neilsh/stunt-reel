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
use super::scenery::{GroundLeaf, PartitionStep};
use super::slot_order::{far_child, high};

/// The walk's Ground polygons matched to the world's `MAP.BIN` areas, and the partition
/// steps their paths are made of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GroundOrder {
    /// The scenery walk's partition steps, which the paths index.
    steps: Vec<PartitionStep>,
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
    path: Vec<u32>,
    /// The area it draws.
    area: usize,
    /// Its plane ([`GroundLeaf::plane`]).
    plane: ([i32; 3], i32),
}

impl GroundOrder {
    /// The order of `leaves` (the walk's, in walk order, whose paths index `steps`), each
    /// matched to the area of `areas` with its anchors and colour, else to one with its
    /// anchors alone; a polygon no area matches, and a second polygon matching an area,
    /// are left out.
    pub(super) fn new(steps: Vec<PartitionStep>, leaves: &[GroundLeaf], areas: &[MapArea]) -> Self {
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
                path: root_path(&steps, leaf.path),
                area,
                plane: leaf.plane,
            });
        }
        Self {
            steps,
            leaves: matched,
            areas: areas.len(),
        }
    }

    /// Each area's place in the walk from an eye at `eye` (DOS axes, metres), one entry per
    /// area: 1 for the first polygon painted, counting up, and 0 for an area no polygon of the
    /// walk matched or whose polygon faces away from the eye.
    #[must_use]
    pub fn ranks(&self, eye: [f32; 3]) -> Vec<u16> {
        let far: Vec<Option<u16>> = self
            .steps
            .iter()
            .map(|step| far_child(step.split, eye))
            .collect();
        let mut order: Vec<usize> = (0..self.leaves.len()).collect();
        order.sort_by(|&a, &b| self.compare(&far, a, b));
        let floor = eye.map(high);
        let mut ranks = vec![0u16; self.areas];
        for (place, &leaf) in order.iter().enumerate() {
            if let Some(OrderedLeaf {
                area,
                plane: (normal, distance),
                ..
            }) = self.leaves.get(leaf)
                && faces(*normal, *distance, floor)
                && let Some(rank) = ranks.get_mut(*area)
            {
                *rank = u16::try_from(place.saturating_add(1)).unwrap_or(u16::MAX);
            }
        }
        ranks
    }

    /// The walk order of leaves `a` and `b`, given each step's far child (`far`): at the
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
                let (sx, sy) = (self.steps.get(x as usize)?, self.steps.get(y as usize)?);
                let first = far.get(x as usize).copied().flatten()?;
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

/// The steps from the root to the step at `last`, root first, following each step's parent.
fn root_path(steps: &[PartitionStep], last: Option<u32>) -> Vec<u32> {
    let mut path = Vec::new();
    let mut at = last;
    while let Some(index) = at {
        if path.len() > steps.len() {
            // A parent chain longer than the steps holds a cycle, which interning never makes.
            break;
        }
        path.push(index);
        at = steps.get(index as usize).and_then(|s| s.parent);
    }
    path.reverse();
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::scenery::{ScnNode, Split};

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
        GroundOrder::new(steps, &leaves, &areas)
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

    #[test]
    fn a_pair_paints_its_pointer_first_from_any_eye() {
        let steps = vec![step(7, Split::Pair, 0, None), step(7, Split::Pair, 1, None)];
        let areas = [area(&[0, 1, 2], 1), area(&[1, 2, 3], 2)];
        let leaves = [leaf(Some(0), &[0, 1, 2], 1), leaf(Some(1), &[1, 2, 3], 2)];
        let order = GroundOrder::new(steps, &leaves, &areas);
        for eye in [[-1.0e4, 0.0, 0.0], [1.0e4, 0.0, 1.0e4]] {
            assert_eq!(order.ranks(eye), vec![1, 2]);
        }
    }

    #[test]
    fn a_leaf_facing_away_from_the_eye_has_no_place() {
        let areas = [area(&[0, 1, 2], 1)];
        let order = GroundOrder::new(Vec::new(), &[leaf(None, &[0, 1, 2], 1)], &areas);
        // -y . floor(eye) - 1 is negative above the plane and not below it.
        assert_eq!(order.ranks([0.0, 5.0, 0.0]), vec![1]);
        assert_eq!(order.ranks([0.0, -5.0, 0.0]), vec![0]);
    }

    #[test]
    fn a_leaf_matches_its_area_by_anchors_when_its_colour_differs() {
        let areas = [area(&[0, 1, 2], 9), area(&[4, 5, 6], 1)];
        let leaves = [leaf(None, &[2, 0, 1], 1), leaf(None, &[7, 8, 9], 1)];
        let order = GroundOrder::new(Vec::new(), &leaves, &areas);
        assert_eq!(order.ranks([0.0; 3]), vec![1, 0]);
    }
}
