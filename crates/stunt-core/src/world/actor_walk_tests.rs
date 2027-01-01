use super::*;
use crate::contracts::DEFAULT_CAMERA_LENS;
use crate::world::Buckets;
use crate::world::scenery::ScnNode;

/// An eye at the origin with zero view words, which looks toward `[I1]` `+z`, `DOS` `+z`.
fn camera() -> CameraTransform {
    CameraTransform {
        eye: [0.0; 3],
        lens: DEFAULT_CAMERA_LENS,
        view_bam: Some([0; 3]),
        ..CameraTransform::default()
    }
}

/// The walk over a tree whose root is node 1, with shape 7 a 10 m object on the ground.
fn walk(words: &[i32]) -> ActorWalk {
    let object = LeafShape {
        bounding_size: 10,
        scale_index: 0,
        ground_y_offset: 0,
    };
    ActorWalk {
        words: std::iter::once(0).chain(words.iter().copied()).collect(),
        link_bias: 0,
        shapes: BTreeMap::from([(7, object)]),
    }
}

/// The link naming the node at word `index`.
const fn at(index: i32) -> i32 {
    index.saturating_mul(2)
}

/// Actor `actor` at `DOS` `x`, `z` with depth word `depth` at exponent 0, 1 m either side.
fn entry(actor: u32, x: f32, z: f32, depth: i16) -> WalkEntry {
    let queued = QueuedActor { depth, exponent: 0 };
    WalkEntry::new(actor, [-x, 0.0, z], 1, queued)
}

fn order(tree: &ActorWalk, entries: &[WalkEntry]) -> Vec<u32> {
    let camera = camera();
    let cull = ActorCull::new(&camera).expect("a slot's camera");
    tree.paint_order(&camera, &cull, entries)
}

#[test]
fn one_list_is_painted_from_far_to_near() {
    let tree = ActorWalk::default();
    let entries = [
        entry(0, 0.0, 0.0, 10),
        entry(1, 0.0, 0.0, 30),
        entry(2, 0.0, 0.0, 20),
    ];
    assert_eq!(order(&tree, &entries), [1, 2, 0]);
}

#[test]
fn a_tie_paints_the_lower_slot_later() {
    // The list starts at the highest slot, so the lower one is met later.
    let entries = [entry(0, 0.0, 0.0, 10), entry(1, 0.0, 0.0, 10)];
    assert_eq!(order(&ActorWalk::default(), &entries), [1, 0]);
}

#[test]
fn depths_compare_at_the_coarser_exponent() {
    let near = QueuedActor {
        depth: 100,
        exponent: 2,
    };
    let far = QueuedActor {
        depth: 30,
        exponent: 0,
    };
    assert!(farther(far, near), "100 at exponent 2 is 25 at exponent 0");
    assert!(!farther(near, far));
}

#[test]
fn a_plane_paints_the_far_side_first_whatever_the_depths() {
    // SP_XPLANE at x = 100 with no children, seen from x = 0.
    let tree = walk(&[6, 0, 0, 100]);
    let entries = [entry(0, 50.0, 0.0, 500), entry(1, 150.0, 0.0, 10)];
    assert_eq!(order(&tree, &entries), [1, 0]);
}

#[test]
fn a_plane_reverses_each_side_s_list() {
    let tree = walk(&[6, 0, 0, 100]);
    let entries = [entry(0, 50.0, 0.0, 10), entry(1, 50.0, 0.0, 10)];
    assert_eq!(order(&tree, &entries), [0, 1]);
}

#[test]
fn a_cut_entry_goes_to_the_eye_s_side() {
    let tree = walk(&[6, 0, 0, 100]);
    let cut = WalkEntry::new(
        0,
        [-101.0, 0.0, 0.0],
        5,
        QueuedActor {
            depth: 500,
            exponent: 0,
        },
    );
    assert_eq!(order(&tree, &[cut, entry(1, 150.0, 0.0, 10)]), [1, 0]);
}

#[test]
fn a_slope_splits_by_the_line() {
    // SP_VSLOPE: line x = z / 2 + 10, seen from the origin, which is on its greater side.
    let tree = walk(&[18, 0, 0, 0x4000, 10]);
    let entries = [entry(0, 5.0, 100.0, 500), entry(1, 100.0, 100.0, 10)];
    // Actor 1 is past the line, on the far side.
    assert_eq!(order(&tree, &entries), [1, 0]);
}

/// `SP_POSXZ` to `z`, then an `SP_LEAF` placing shape 7.
fn leaf(z: i32) -> ActorWalk {
    walk(&[22, 0, z, at(5), 10, 7])
}

#[test]
fn a_leaf_s_object_splits_the_list_and_reverses_each_part() {
    // The object's depth word is 49 at exponent 0.
    let entries = [
        entry(0, 0.0, 0.0, 40),
        entry(1, 0.0, 0.0, 60),
        entry(2, 0.0, 0.0, 40),
        entry(3, 0.0, 0.0, 60),
    ];
    assert_eq!(order(&leaf(100), &entries), [1, 3, 0, 2]);
}

#[test]
fn a_culled_leaf_does_not_split() {
    let entries = [
        entry(0, 0.0, 0.0, 40),
        entry(1, 0.0, 0.0, 60),
        entry(2, 0.0, 0.0, 40),
        entry(3, 0.0, 0.0, 60),
    ];
    // Behind the eye.
    assert_eq!(order(&leaf(-100), &entries), [3, 1, 2, 0]);
}

#[test]
fn a_pair_hands_the_list_to_its_second_child() {
    // SP_2NODE whose first child is an SP_GROUND, which would drop the list.
    let tree = walk(&[4, at(4), 0, 12]);
    assert_eq!(order(&tree, &[entry(0, 0.0, 0.0, 1)]), [0]);
}

#[test]
fn a_ground_node_drops_the_list() {
    assert!(order(&walk(&[12]), &[entry(0, 0.0, 0.0, 1)]).is_empty());
}

/// `SP_POSXZ` to `z`, then an `SP_1NODE` of extent 10 and split distance 100 whose `next` is an
/// `SP_GROUND`: the list is painted only where the node ends the walk.
fn one_node(z: i32) -> ActorWalk {
    walk(&[22, 0, z, at(5), 2, 0, 10, 100, at(10), 12])
}

#[test]
fn a_far_or_culled_one_node_draws_its_list_and_a_near_one_walks_on() {
    let entries = [entry(0, 0.0, 0.0, 1)];
    assert_eq!(order(&one_node(1000), &entries), [0], "far");
    assert_eq!(order(&one_node(-100), &entries), [0], "culled");
    assert!(order(&one_node(20), &entries).is_empty(), "near");
}

/// `entry` with collision buckets at the nodes of word indices `nodes`.
fn bucketed(entry: WalkEntry, nodes: &[u32]) -> WalkEntry {
    let mut buckets = Buckets::default();
    for &node in nodes {
        buckets.record(ScnNode(node));
    }
    entry.with_buckets(buckets)
}

#[test]
fn a_bucketed_entry_is_painted_between_the_far_and_near_lists_of_its_leaf() {
    // The object's depth word is 49; the leaf is word 5.
    let entries = [
        bucketed(entry(0, 0.0, 0.0, 20), &[5]),
        entry(1, 0.0, 0.0, 60),
        entry(2, 0.0, 0.0, 40),
    ];
    assert_eq!(order(&leaf(100), &entries), [1, 0, 2]);
}

#[test]
fn a_second_bucket_at_the_leaf_counts_and_a_bucket_elsewhere_does_not() {
    let entries = [
        bucketed(entry(0, 0.0, 0.0, 20), &[1, 5]),
        bucketed(entry(1, 0.0, 0.0, 60), &[1]),
        entry(2, 0.0, 0.0, 40),
    ];
    assert_eq!(order(&leaf(100), &entries), [1, 0, 2]);
}

#[test]
fn entries_in_one_bucket_are_sorted_farther_first() {
    let entries = [
        bucketed(entry(0, 0.0, 0.0, 10), &[5]),
        bucketed(entry(1, 0.0, 0.0, 40), &[5]),
    ];
    assert_eq!(order(&leaf(100), &entries), [1, 0]);
}

#[test]
fn a_cut_entry_with_one_bucket_goes_to_its_centre_s_side() {
    let tree = walk(&[6, 0, 0, 100]);
    let cut = WalkEntry::new(
        0,
        [-101.0, 0.0, 0.0],
        5,
        QueuedActor {
            depth: 500,
            exponent: 0,
        },
    );
    let far = entry(1, 150.0, 0.0, 10);
    assert_eq!(order(&tree, &[bucketed(cut, &[3]), far]), [0, 1]);
    assert_eq!(order(&tree, &[bucketed(cut, &[3, 4]), far]), [1, 0]);
    // A centre on the plane goes to the greater side.
    let level = WalkEntry::new(
        0,
        [-100.0, 0.0, 0.0],
        5,
        QueuedActor {
            depth: 500,
            exponent: 0,
        },
    );
    assert_eq!(order(&tree, &[bucketed(level, &[3]), far]), [0, 1]);
}
