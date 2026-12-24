//! Every case goes through [`place_props`] from synthetic `SCENERY.scn` words.

use super::*;
use crate::contracts::trajectory::CameraTransform;
use crate::contracts::{NodeKind, SodVertex, VisibilityCondition};

/// Shape placed by most fixtures.
const LEAF: u16 = 0x0105;
/// Stand-in shape of the `SP_1NODE` fixtures.
const STAND_IN: u16 = 0x0200;

/// `words` as `SCENERY.scn` bytes.
fn scn(words: &[i32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// A byte pointer to word `word`.
fn ptr(word: usize) -> i32 {
    i32::try_from(word * 2).unwrap()
}

/// A one-vertex shape whose bounding radius is `radius` metres.
fn shape(radius: f32) -> SodModelIr {
    let mut ir = SodModelIr::new("PROP");
    ir.vertices.push(SodVertex {
        position: [radius, 0.0, 0.0],
        normal: [0.0, 1.0, 0.0],
        palette_index: 1,
        flags: 0,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    });
    ir.allocate_node(
        "BASE",
        None,
        [0.0; 16],
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 1,
            index_offset: 0,
            index_count: 0,
            is_decal: false,
        },
    );
    ir
}

/// Shapes of radius 1 m under each of `ids`.
fn shapes(ids: &[u16]) -> HashMap<u16, SodModelIr> {
    ids.iter().map(|&id| (id, shape(1.0))).collect()
}

/// `words` placed with shapes `ids` and no camera path.
fn place(words: &[i32], ids: &[u16]) -> Placements {
    place_props(
        scn(words).as_slice(),
        &shapes(ids),
        &LodSpan::path(&[], 1, CORNER_DEPTH_FLOOR),
        1,
    )
}

/// The shapes placed, in order.
fn placed_shapes(placements: &Placements) -> Vec<u16> {
    placements.props.iter().map(|p| p.shape).collect()
}

/// The shape, position and gate chain of each placement, in order.
fn placed(placements: &Placements) -> Vec<(u16, [f32; 3], u32)> {
    placements
        .props
        .iter()
        .map(|p| (p.shape, p.position, p.chain))
        .collect()
}

/// The placement of `shape` at `position`, behind no gate, as [`placed`] lists it.
fn at(shape: u16, position: [f32; 3]) -> (u16, [f32; 3], u32) {
    (shape, position, 0)
}

#[test]
fn empty_scenery_places_nothing_and_does_not_stop() {
    let placements = place(&[], &[LEAF]);
    assert!(placements.props.is_empty(), "no words, no props");
    assert_eq!(placements.stop, None);
}

#[test]
fn a_chain_of_moves_places_its_leaf_at_the_mirrored_position() {
    // SP_POS (10, 20, 30) -> SP_POSXZ (1, 2) -> SP_LEAF. PLAYONE's SP_POSXZ handler
    // (image 0x1EA8) adds x and z only, and its leaf (0x2219) adds just the shape's
    // ground_y_offset (applied by the decoder, not the walk), so the prop keeps the
    // SP_POS height (research/formats/auxiliary/scenery.md section 3.3).
    let words = [
        0,
        0,
        10,
        20,
        30,
        ptr(6),
        22,
        1,
        2,
        ptr(10),
        10,
        i32::from(LEAF),
    ];
    let placements = place(&words, &[LEAF]);
    assert_eq!(placed(&placements), [at(LEAF, [-11.0, -20.0, 32.0])]);
    assert_eq!(placements.stop, None);
}

#[test]
fn a_shape_the_archive_lacks_is_not_placed() {
    let words = [0, 10, i32::from(LEAF)];
    assert!(place(&words, &[]).props.is_empty(), "no shapes, no props");
    assert_eq!(placed_shapes(&place(&words, &[LEAF])), [LEAF]);
}

#[test]
fn every_opcode_cut_off_before_its_last_operand_places_nothing() {
    for (op, operands) in [
        (0, 4),
        (22, 3),
        (2, 4),
        (4, 2),
        (6, 3),
        (8, 3),
        (10, 1),
        (12, 7),
        (14, 1),
        (16, 4),
        (18, 4),
    ] {
        for kept in 0..operands {
            let mut words = vec![0i32, op];
            words.extend(std::iter::repeat_n(i32::from(LEAF), kept));
            let placements = place(&words, &[LEAF]);
            assert!(
                placements.props.is_empty(),
                "op {op} with {kept} operands placed a prop"
            );
        }
    }
}

#[test]
fn a_shared_tree_past_the_visit_budget_halts_the_walk() {
    // A list of the shared tree, then a leaf. Each SP_2NODE sends both its subtree pointer
    // and its continuation to the next node, so 40 levels would make 2^40 visits though no
    // node is its own ancestor.
    let levels = 40;
    let tree = 9;
    let mut words = vec![0i32; tree + levels * 3 + 1];
    words[1..4].copy_from_slice(&[20, ptr(tree), ptr(7)]);
    words[5] = 14;
    words[7..9].copy_from_slice(&[10, i32::from(LEAF)]);
    for level in 0..levels {
        let at = tree + level * 3;
        words[at..at + 3].copy_from_slice(&[4, ptr(at + 3), ptr(at + 3)]);
    }
    let placements = place(&words, &[LEAF]);
    assert_eq!(
        placements.stop.map(|s| s.reason),
        Some(ScnStopReason::Budget)
    );
    assert!(
        placements.props.is_empty(),
        "the halt skips the leaf after the tree"
    );
}

#[test]
fn the_reach_keeps_a_tiny_corner_depth_and_ignores_a_meaningless_one() {
    // A 179.9-degree frame's ratio, about 0.00046, still bounds the reach: no clamp raises it.
    // 4 * (105 + 1) / 0.00046 + 100 = 921,839 m, far past the 42,500 m a 0.01 clamp gave.
    let reach = lod_reach(1, 0.000_46, 200, 105);
    assert!((reach - (424.0 / 0.000_46 + 100.0)).abs() < 1.0, "{reach}");
    for ratio in [0.0, -1.0, f32::NAN] {
        assert_eq!(lod_reach(1, ratio, 200, 105), f32::INFINITY);
    }
}

#[test]
fn a_long_run_of_kept_one_nodes_halts_on_the_budget_not_its_gates() {
    // An SP_POS then 2,000 SP_1NODEs in a row, each with a stand-in and each near the eye,
    // so every node keeps both branches and its stand-in's chain is one gate longer than the
    // last: 2,001,000 gates in all against a budget of 64 visits for each of 10,009 words.
    let nodes = 2000;
    let mut words = vec![0, 0, -300, 0, 0, ptr(6)];
    for k in 0..nodes {
        words.extend_from_slice(&[2, i32::from(STAND_IN), 10, 105, ptr(6 + 5 * (k + 1))]);
    }
    words.extend_from_slice(&[10, i32::from(LEAF)]);
    let placements = place_props(
        scn(&words).as_slice(),
        &shapes(&[LEAF, STAND_IN]),
        &LodSpan::path(&[[300.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
        1,
    );
    assert_eq!(
        placements.stop.map(|s| s.reason),
        Some(ScnStopReason::Budget)
    );
    let gates: usize = placements.chains.iter().map(Vec::len).sum();
    assert!(
        gates <= words.len() * SCN_VISITS_PER_WORD,
        "{gates} gates stored"
    );
}

/// A list whose first child heads a chain nested past `SCN_MAX_DEPTH`, then `tail`:
/// either a leaf or a list that contains itself.
fn deep_chain_then(tail_is_cycle: bool) -> Vec<i32> {
    let chain = 8;
    let len = SCN_MAX_DEPTH + 12;
    let mut words = vec![0i32; chain + len * 3];
    words[1..4].copy_from_slice(&[20, ptr(chain), ptr(5)]);
    if tail_is_cycle {
        words[5..7].copy_from_slice(&[20, ptr(5)]);
    } else {
        words[5..7].copy_from_slice(&[10, i32::from(LEAF)]);
    }
    for k in 0..len {
        let at = chain + k * 3;
        words[at] = if k + 1 == len { 14 } else { 4 };
        words[at + 1] = ptr(at + 3);
    }
    words[chain + (len - 1) * 3 + 1] = 0;
    words
}

#[test]
fn a_too_deep_subtree_is_skipped_and_the_walk_goes_on() {
    let placements = place(&deep_chain_then(false), &[LEAF]);
    // The leaf is reached as a list child and again as the list's continuation, at the same
    // position, so dedup keeps one.
    assert_eq!(placed(&placements), [at(LEAF, [-0.0, -0.0, 0.0])]);
    assert_eq!(
        placements.stop.map(|s| s.reason),
        Some(ScnStopReason::Depth)
    );
}

#[test]
fn a_halting_stop_outranks_an_earlier_depth_stop() {
    let stop = place(&deep_chain_then(true), &[]).stop.expect("a stop");
    assert_eq!((stop.reason, stop.offset), (ScnStopReason::Cycle, 20));
}

/// `SCN_MAX_DEPTH + 1` nested `SP_2NODE`s whose deepest child pointer is `last_child`, so
/// the walk follows it one level past the depth limit.
fn nest_past_the_depth_limit(last_child: i32) -> Vec<i32> {
    let nodes = SCN_MAX_DEPTH + 1;
    let mut words = vec![0i32; 1 + nodes * 3];
    for k in 0..nodes {
        let at = 1 + k * 3;
        let child = if k + 1 == nodes {
            last_child
        } else {
            ptr(at + 3)
        };
        words[at..at + 3].copy_from_slice(&[4, child, 0]);
    }
    words
}

#[test]
fn a_null_pointer_past_the_depth_limit_is_not_a_stop() {
    assert_eq!(place(&nest_past_the_depth_limit(0), &[]).stop, None);
}

#[test]
fn a_pointer_outside_the_file_past_the_depth_limit_is_malformed_not_too_deep() {
    let words = nest_past_the_depth_limit(ptr(99_999));
    let holder = 1 + SCN_MAX_DEPTH * 3;
    let stop = place(&words, &[]).stop.expect("a stop");
    assert_eq!(
        (stop.reason, stop.offset),
        (ScnStopReason::Malformed, holder * 4)
    );
}

/// Word index where [`list_with_bad_child`] puts the bad node.
const MALFORMED_AT: usize = 10;

/// A list whose first child is the node `bad` placed at word `MALFORMED_AT`, and whose
/// second child is a leaf at word 7.
fn list_with_bad_child(bad: &[i32]) -> Vec<i32> {
    let mut words = vec![0i32; MALFORMED_AT];
    words[1..4].copy_from_slice(&[20, ptr(MALFORMED_AT), ptr(7)]);
    // words[4] ends the list. Word 5 is past its end, so the walk never reads it.
    words[5] = 14;
    words[7..9].copy_from_slice(&[10, i32::from(LEAF)]);
    words.extend_from_slice(bad);
    words
}

/// Asserts a malformed node at `MALFORMED_AT` with opcode `opcode`, and that the leaf
/// after it was still placed.
fn assert_malformed(bad: &[i32], opcode: i32) {
    let placements = place(&list_with_bad_child(bad), &[LEAF]);
    let stop = placements.stop.expect("a malformed node is reported");
    assert_eq!(
        (stop.reason, stop.offset, stop.opcode),
        (ScnStopReason::Malformed, MALFORMED_AT * 4, opcode)
    );
    assert_eq!(
        placed_shapes(&placements),
        [LEAF],
        "the later sibling is placed"
    );
}

#[test]
fn a_node_truncated_before_its_operands_is_malformed() {
    // SP_1NODE needs four operands and the file ends after its opcode.
    assert_malformed(&[2], 2);
    // SP_LEAF needs one.
    assert_malformed(&[10], 10);
}

#[test]
fn an_unknown_opcode_is_malformed() {
    assert_malformed(&[99, 0], 99);
}

#[test]
fn a_next_pointer_outside_the_file_is_malformed() {
    // SP_GLEAF whose next lies far past the end.
    assert_malformed(&[14, 20_000], 14);
}

#[test]
fn a_list_cut_off_before_its_terminator_is_malformed() {
    // SP_LIST whose child (the leaf at word 7) is the file's last word, so no 0 ends the
    // list. The leaf is placed before the stop.
    assert_malformed(&[20, 14], 20);
}

#[test]
fn a_leaf_after_a_list_terminator_is_not_placed() {
    // SP_LIST at word 1 whose only child is the leaf OTHER at word 6. The word after its
    // terminator is an SP_LEAF of LEAF that no other pointer reaches: the branch ends at the
    // terminator, so LEAF is not placed.
    const OTHER: u16 = 0x0300;
    let words = [0, 20, ptr(6), 0, 10, i32::from(LEAF), 10, i32::from(OTHER)];
    let placements = place(&words, &[LEAF, OTHER]);
    assert_eq!(placements.stop, None);
    assert_eq!(placed_shapes(&placements), [OTHER]);
}

#[test]
fn a_list_terminator_followed_by_its_own_child_places_it_once() {
    // SP_LIST at word 1 whose only child is the leaf LEAF at word 4, which is also the word
    // after the terminator. The walk ends at the terminator, so the leaf is reached once.
    // Dedup would hide a second walk of it, and the visit count is not in the output, so this
    // checks the placement only.
    let words = [0, 20, ptr(4), 0, 10, i32::from(LEAF)];
    let placements = place(&words, &[LEAF]);
    assert_eq!(placements.stop, None);
    assert_eq!(placed(&placements), [at(LEAF, [-0.0, -0.0, 0.0])]);
}

#[test]
fn a_child_pointer_outside_the_file_is_malformed() {
    // SP_2NODE whose child lies far past the end; its next is null.
    assert_malformed(&[4, 20_000, 0], 4);
}

#[test]
fn a_position_that_overflows_is_malformed() {
    // A chain of SP_POS moves of -32768 in x: 65,536 of them reach `i32::MIN`, so the
    // next one overflows.
    let moves = 65_537;
    let mut chain = Vec::with_capacity(moves * 5);
    for k in 0..moves {
        let next = if k + 1 == moves {
            0
        } else {
            ptr(MALFORMED_AT + (k + 1) * 5)
        };
        chain.extend_from_slice(&[0, 0x8000, 0, 0, next]);
    }
    let placements = place(&list_with_bad_child(&chain), &[LEAF]);
    let stop = placements.stop.expect("the overflow is reported");
    assert_eq!(
        (stop.reason, stop.offset, stop.opcode),
        (
            ScnStopReason::Malformed,
            (MALFORMED_AT + (moves - 1) * 5) * 4,
            0
        )
    );
    assert_eq!(
        placed_shapes(&placements),
        [LEAF],
        "the later sibling is placed"
    );
}

#[test]
fn a_null_next_pointer_is_not_a_stop() {
    let placements = place(&list_with_bad_child(&[14, 0]), &[LEAF]);
    assert_eq!(placements.stop, None, "a null next is the normal end");
    assert_eq!(placed_shapes(&placements), [LEAF]);
}

#[test]
fn a_malformed_stop_does_not_outrank_a_halt() {
    let mut words = list_with_bad_child(&[99, 0]);
    // A third child of the list points back at the list, so a halting cycle follows the
    // malformed node. Word 5 becomes the terminator.
    words[4] = ptr(1);
    words[5] = 0;
    let stop = place(&words, &[LEAF]).stop.expect("a stop");
    assert_eq!(stop.reason, ScnStopReason::Cycle);
}

#[test]
fn a_pointer_chain_that_loops_is_a_cycle() {
    // SP_POS whose next points back at itself: a cycle with a non-zero delta.
    let stop = place(&[0, 0, 1, 0, 0, 2], &[]).stop;
    assert_eq!(
        stop,
        Some(ScnStop {
            offset: 4,
            opcode: 0,
            reason: ScnStopReason::Cycle
        })
    );
}

/// `SP_POS` to raw x = -300, so `[I1]` x = 300, then an `SP_1NODE` with `ext` and
/// `splitdist` standing in `stand_in` for a subtree that is one leaf.
fn one_node(stand_in: u16, ext: i32, splitdist: i32) -> Vec<i32> {
    vec![
        0,
        0,
        -300,
        0,
        0,
        ptr(6),
        2,
        i32::from(stand_in),
        ext,
        splitdist,
        ptr(11),
        10,
        i32::from(LEAF),
    ]
}

/// The shapes `words` places with one camera eye at `[I1]` x = `eye_x`; each is 10 m
/// across, so the sub-pixel cull keeps it within 1.2 km.
fn seen_from(words: &[i32], eye_x: f32) -> Vec<u16> {
    let big = HashMap::from([(LEAF, shape(10.0)), (STAND_IN, shape(10.0))]);
    let placements = place_props(
        scn(words).as_slice(),
        &big,
        &LodSpan::path(&[[eye_x, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
        1,
    );
    placed_shapes(&placements)
}

#[test]
fn a_one_node_keeps_both_branches_within_reach_and_only_its_stand_in_past_it() {
    // At a lens with shift 1 the gate keeps a depth below 2^2 times one more
    // than the larger of splitdist and half ext, 4 * 106 = 424 m; off axis that is up to
    // 424 / 0.804 + 5 = 532.4 m away.
    let words = one_node(STAND_IN, 10, 105);
    assert_eq!(seen_from(&words, 832.0), [STAND_IN, LEAF]);
    assert_eq!(seen_from(&words, 833.0), [STAND_IN]);
    // Half ext is the larger: 4 * 201 / 0.804 + 200 = 1200 m.
    let words = one_node(STAND_IN, 400, 50);
    assert_eq!(seen_from(&words, 1499.0), [STAND_IN, LEAF]);
    assert_eq!(seen_from(&words, 1501.0), [STAND_IN]);
    // A shift of 3 (lens 44236) multiplies it by four, whatever the projection's zoom.
    let big = HashMap::from([(LEAF, shape(10.0)), (STAND_IN, shape(10.0))]);
    let placements = place_props(
        scn(&one_node(STAND_IN, 10, 105)).as_slice(),
        &big,
        &LodSpan::path(&[[2414.0, 0.0, 0.0]], 3, CORNER_DEPTH_FLOOR),
        1,
    );
    assert_eq!(placed_shapes(&placements), [STAND_IN, LEAF]);
}

#[test]
fn a_cut_between_two_shots_keeps_only_the_stand_in_of_a_node_between_them() {
    // The node at x = 300 is past its 532 m shift-1 reach from both eyes, so two point spans
    // far on either side keep only the stand-in; one segment through them passes over it and
    // keeps both branches.
    let big = HashMap::from([(LEAF, shape(10.0)), (STAND_IN, shape(10.0))]);
    let words = scn(&one_node(STAND_IN, 10, 105));
    let cut = [
        LodSpan {
            a: [300.0, 0.0, -2000.0],
            b: [300.0, 0.0, -2000.0],
            shift: 1,
            corner_depth: CORNER_DEPTH_FLOOR,
        },
        LodSpan {
            a: [300.0, 0.0, 2600.0],
            b: [300.0, 0.0, 2600.0],
            shift: 1,
            corner_depth: CORNER_DEPTH_FLOOR,
        },
    ];
    assert_eq!(
        placed_shapes(&place_props(words.as_slice(), &big, &cut, 1)),
        [STAND_IN]
    );
    let eyes = [[300.0, 0.0, -2000.0], [300.0, 0.0, 2600.0]];
    let joined = LodSpan::path(&eyes, 1, CORNER_DEPTH_FLOOR);
    assert_eq!(
        placed_shapes(&place_props(words.as_slice(), &big, &joined, 1)),
        [STAND_IN, LEAF]
    );
}

#[test]
fn a_zoomed_span_reaches_farther_than_a_default_lens_span() {
    let big = HashMap::from([(LEAF, shape(10.0)), (STAND_IN, shape(10.0))]);
    let words = scn(&one_node(STAND_IN, 10, 105));
    let at = |shift| {
        [LodSpan {
            a: [2414.0, 0.0, 0.0],
            b: [2414.0, 0.0, 0.0],
            shift,
            corner_depth: CORNER_DEPTH_FLOOR,
        }]
    };
    assert_eq!(
        placed_shapes(&place_props(words.as_slice(), &big, &at(3), 1)),
        [STAND_IN, LEAF]
    );
    assert_eq!(
        placed_shapes(&place_props(words.as_slice(), &big, &at(0), 1)),
        [STAND_IN]
    );
    let mixed = [
        LodSpan {
            a: [2414.0, 0.0, 0.0],
            b: [2414.0, 0.0, 0.0],
            shift: 0,
            corner_depth: CORNER_DEPTH_FLOOR,
        },
        LodSpan {
            a: [50000.0, 0.0, 0.0],
            b: [50000.0, 0.0, 0.0],
            shift: 3,
            corner_depth: CORNER_DEPTH_FLOOR,
        },
    ];
    assert_eq!(
        placed_shapes(&place_props(words.as_slice(), &big, &mixed, 1)),
        [STAND_IN]
    );
}

#[test]
fn an_off_axis_one_node_in_a_wide_frame_the_gate_would_open_keeps_both_branches() {
    // The node stands at (300, 0, 0). An eye at (-200, 0, 200) looking along -z sees it
    // 539 m away but only 200 m deep: floor(200 / 4) = 50 is under the default lens's
    // threshold of 54. A 120-degree frame holds it (68 degrees across, 70 at its edge);
    // a corner depth ratio of 0.29 still keeps both.
    let camera = CameraTransform {
        eye: [-200.0, 0.0, 200.0],
        target: [-200.0, 0.0, 0.0],
        fov_degrees: 120.0,
        ..CameraTransform::default()
    };
    assert!(camera.lod_keeps_subtree([300.0, 0.0, 0.0], 10, 105));
    let big = HashMap::from([(LEAF, shape(10.0)), (STAND_IN, shape(10.0))]);
    let words = scn(&one_node(STAND_IN, 10, 105));
    let kept = |ratio| {
        placed_shapes(&place_props(
            words.as_slice(),
            &big,
            &LodSpan::path(&[camera.eye], 1, ratio),
            1,
        ))
    };
    assert_eq!(kept(0.29), [STAND_IN, LEAF]);
    // The default frame's bound, 532 m, would have dropped it.
    assert_eq!(kept(CORNER_DEPTH_FLOOR), [STAND_IN]);
}

#[test]
fn each_branch_kept_carries_its_gate_and_a_later_sibling_none() {
    const OTHER: u16 = 0x0300;
    // SP_LIST of: SP_POS (-300, 0, 0) -> SP_1NODE (stand-in, ext 10, split 105) -> leaf;
    // and a leaf at the origin.
    let words = [
        0,
        20,
        ptr(7),
        ptr(19),
        0,
        14,
        0,
        0,
        -300,
        0,
        0,
        ptr(12),
        2,
        i32::from(STAND_IN),
        10,
        105,
        ptr(17),
        10,
        i32::from(LEAF),
        10,
        i32::from(OTHER),
    ];
    let placements = place_props(
        scn(&words).as_slice(),
        &shapes(&[LEAF, STAND_IN, OTHER]),
        &LodSpan::path(&[[600.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
        1,
    );
    let gate = |near| LodGate {
        raw: [-300, 0, 0],
        ext: 10,
        splitdist: 105,
        near,
    };
    let chain_of = |shape: u16| {
        let p = placements
            .props
            .iter()
            .find(|p| p.shape == shape)
            .expect("placed");
        placements.chains[p.chain as usize].clone()
    };
    assert_eq!(placed_shapes(&placements), [STAND_IN, LEAF, OTHER]);
    assert_eq!(chain_of(STAND_IN), [gate(false)]);
    assert_eq!(chain_of(LEAF), [gate(true)]);
    assert!(chain_of(OTHER).is_empty());
}

#[test]
fn the_stand_in_stands_where_the_one_node_is() {
    let placements = place_props(
        scn(&one_node(STAND_IN, 10, 105)).as_slice(),
        &shapes(&[LEAF, STAND_IN]),
        &LodSpan::path(&[[833.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
        1,
    );
    assert_eq!(placed(&placements), [at(STAND_IN, [300.0, -0.0, 0.0])]);
    let stand_in = placements.props[0];
    assert_eq!((stand_in.node, stand_in.stand_in), (ScnNode(6), true));
    assert_eq!(stand_in.raw, [-300, 0, 0]);
}

/// The gate chain of the placement of `shape` in `placements`.
fn chain_of(placements: &Placements, shape: u16) -> Vec<LodGate> {
    let p = placements
        .props
        .iter()
        .find(|p| p.shape == shape)
        .expect("placed");
    placements.chains[p.chain as usize].clone()
}

/// The gate of `one_node(STAND_IN, 10, splitdist)` on its `near` branch.
fn one_node_gate(splitdist: i32, near: bool) -> LodGate {
    LodGate {
        raw: [-300, 0, 0],
        ext: 10,
        splitdist,
        near,
    }
}

#[test]
fn detail_scales_the_split_distance_of_both_branches_and_the_walk_reach() {
    // At 1x an eye 533 m from the node keeps only the stand-in (`the_stand_in_stands_where_
    // the_one_node_is`); at 8x the reach covers it and both gates test 8 times 105.
    let placements = place_props(
        scn(&one_node(STAND_IN, 10, 105)).as_slice(),
        &shapes(&[LEAF, STAND_IN]),
        &LodSpan::path(&[[833.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
        8,
    );
    assert_eq!(placed_shapes(&placements), [STAND_IN, LEAF]);
    assert_eq!(chain_of(&placements, STAND_IN), [one_node_gate(840, false)]);
    assert_eq!(chain_of(&placements, LEAF), [one_node_gate(840, true)]);
}

/// The shapes a one-node with `splitdist` at `[I1]` x = 300 places at `detail`, seen by one
/// eye at x = `eye_x` through a lens with `shift`.
fn detailed_from(splitdist: i32, eye_x: f32, shift: u8, detail: u8) -> Vec<u16> {
    placed_shapes(&place_props(
        scn(&one_node(STAND_IN, 10, splitdist)).as_slice(),
        &shapes(&[LEAF, STAND_IN]),
        &LodSpan::path(&[[eye_x, 0.0, 0.0]], shift, CORNER_DEPTH_FLOOR),
        detail,
    ))
}

#[test]
fn detail_keeps_finer_models_only_up_to_the_fog_end() {
    // At 32x a shift-1 eye reaches 4 * 3361 / 0.804 + 5 = 16,726 m, but past 8,000 m plus
    // half ext the node keeps only its stand-in.
    assert_eq!(detailed_from(105, 300.0 + 8_004.0, 1, 32), [STAND_IN, LEAF]);
    assert_eq!(detailed_from(105, 300.0 + 8_006.0, 1, 32), [STAND_IN]);
    assert_eq!(detailed_from(105, 300.0 + 9_000.0, 1, 32), [STAND_IN]);
}

#[test]
fn the_fog_end_cap_leaves_playone_reach_alone() {
    // A split of 1,000 under shift 3 reaches 16 * 1001 / 0.804 + 5 = 19,925 m at 1x, so an
    // eye 9 km away keeps both branches at 1x and, by `PLAYONE`'s own reach, at 32x.
    assert_eq!(
        detailed_from(1_000, 300.0 + 9_000.0, 3, 1),
        [STAND_IN, LEAF]
    );
    assert_eq!(
        detailed_from(1_000, 300.0 + 9_000.0, 3, 32),
        [STAND_IN, LEAF]
    );
    assert_eq!(detailed_from(1_000, 300.0 + 21_000.0, 3, 1), [STAND_IN]);
}

#[test]
fn a_gate_onto_a_missing_shape_keeps_its_split_distance() {
    let placements = place_props(
        scn(&one_node(STAND_IN, 10, 105)).as_slice(),
        &shapes(&[STAND_IN]),
        &LodSpan::path(&[[600.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
        8,
    );
    assert_eq!(placed_shapes(&placements), [STAND_IN]);
    assert_eq!(chain_of(&placements, STAND_IN), [one_node_gate(105, false)]);
}

#[test]
fn a_missing_subtree_keeps_its_split_distance_at_detail_32() {
    let span = LodSpan::path(&[[600.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR);
    let words = scn(&one_node(STAND_IN, 10, 105));
    let placements = place_props(words.as_slice(), &shapes(&[STAND_IN]), &span, 32);
    assert_eq!(placed_shapes(&placements), [STAND_IN]);
    assert_eq!(chain_of(&placements, STAND_IN), [one_node_gate(105, false)]);
    let placements = place_props(words.as_slice(), &shapes(&[LEAF, STAND_IN]), &span, 32);
    assert_eq!(placed_shapes(&placements), [STAND_IN, LEAF]);
    assert_eq!(chain_of(&placements, LEAF), [one_node_gate(3360, true)]);
}

#[test]
fn a_missing_shape_keeps_only_the_innermost_near_gate_above_it() {
    const FINE: u16 = 0x0300;
    // The outer node stands `FINE` in for an inner node, which stands `FINE` in for `LEAF`,
    // which the archive lacks: the inner gate keeps 50, the outer scales to 840.
    let mut words = one_node(STAND_IN, 10, 105);
    words.truncate(11);
    words.extend([2, i32::from(FINE), 10, 50, ptr(16), 10, i32::from(LEAF)]);
    let placements = place_props(
        scn(&words).as_slice(),
        &shapes(&[STAND_IN, FINE]),
        &LodSpan::path(&[[600.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
        8,
    );
    let inner = |near| LodGate {
        splitdist: 50,
        ..one_node_gate(0, near)
    };
    assert_eq!(placed_shapes(&placements), [STAND_IN, FINE]);
    assert_eq!(chain_of(&placements, STAND_IN), [one_node_gate(840, false)]);
    assert_eq!(
        chain_of(&placements, FINE),
        [one_node_gate(840, true), inner(false)]
    );
}

#[test]
fn a_subtree_missing_no_more_shapes_than_it_places_still_scales() {
    // The node stands in for an SP_2NODE of LEAF, which the archive lacks, and FINE.
    const FINE: u16 = 0x0300;
    let mut words = one_node(STAND_IN, 10, 105);
    words.truncate(11);
    words.extend([
        4,
        ptr(14),
        ptr(16),
        10,
        i32::from(LEAF),
        10,
        i32::from(FINE),
    ]);
    let placements = place_props(
        scn(&words).as_slice(),
        &shapes(&[STAND_IN, FINE]),
        &LodSpan::path(&[[600.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
        8,
    );
    assert_eq!(placed_shapes(&placements), [STAND_IN, FINE]);
    assert_eq!(chain_of(&placements, FINE), [one_node_gate(840, true)]);
}

#[test]
fn a_one_node_with_no_camera_path_keeps_its_subtree() {
    let placements = place(&one_node(STAND_IN, 10, 105), &[LEAF, STAND_IN]);
    assert_eq!(placed_shapes(&placements), [LEAF]);
    let leaf = placements.props[0];
    assert_eq!((leaf.node, leaf.stand_in), (ScnNode(11), false));
}

#[test]
fn a_far_one_node_with_no_stand_in_places_nothing() {
    assert!(
        seen_from(&one_node(0, 10, 105), 1000.0).is_empty(),
        "stand-in 0 is none"
    );
    // Nor does one whose stand-in the archive lacks.
    let placements = place_props(
        scn(&one_node(STAND_IN, 10, 105)).as_slice(),
        &shapes(&[LEAF]),
        &LodSpan::path(&[[1000.0, 0.0, 0.0]], 1, CORNER_DEPTH_FLOOR),
        1,
    );
    assert!(
        placements.props.is_empty(),
        "the stand-in is not in the archive"
    );
}

/// A list of the leaves `(shape, raw x)`, each moved there by its own `SP_POS`.
fn leaves_at(leaves: &[(u16, i32)]) -> Vec<i32> {
    // The list, its terminator, then an `SP_GLEAF` the walk never reaches.
    let first = 2 + leaves.len() + 3;
    let mut words = vec![0i32, 20];
    let mut nodes = Vec::new();
    for (k, &(shape, x)) in leaves.iter().enumerate() {
        let at = first + k * 7;
        words.push(ptr(at));
        nodes.extend_from_slice(&[0, x, 0, 0, ptr(at + 5), 10, i32::from(shape)]);
    }
    words.extend_from_slice(&[0, 14, 0]);
    words.extend(nodes);
    words
}

#[test]
fn a_repeated_placement_is_kept_once() {
    // A zero coordinate always maps to the same signed zero (x and y to -0.0, z to 0.0), so
    // a walk cannot place the same prop at both signs of zero.
    let words = leaves_at(&[(LEAF, -5), (LEAF, -5), (STAND_IN, -5), (LEAF, -6)]);
    let placements = place(&words, &[LEAF, STAND_IN]);
    assert_eq!(
        placed(&placements),
        [
            at(LEAF, [5.0, -0.0, 0.0]),
            at(STAND_IN, [5.0, -0.0, 0.0]),
            at(LEAF, [6.0, -0.0, 0.0]),
        ]
    );
}

#[test]
fn a_prop_that_stays_sub_pixel_along_the_camera_path_does_not_reach_a_pixel() {
    // A 1 cm prop 1,000 m from the path covers 2.56 px against the 402 px the cull asks of
    // it there; the same prop 2 m away reaches one.
    let eyes = [[0.0, 0.0, 0.0]];
    assert!(!EyePath::new(&eyes).reaches_a_pixel(0.01, [1000.0, 0.0, 0.0], 1.0));
    assert!(EyePath::new(&eyes).reaches_a_pixel(0.01, [2.0, 0.0, 0.0], 1.0));
    // Zoomed 200 times, the far prop covers 512 px.
    assert!(EyePath::new(&eyes).reaches_a_pixel(0.01, [1000.0, 0.0, 0.0], 200.0));
    // With no camera path every prop does.
    assert!(EyePath::new(&[]).reaches_a_pixel(0.01, [1000.0, 0.0, 0.0], 1.0));
}

#[test]
fn the_distance_cut_may_drop_a_prop_only_where_an_eye_puts_it_past_its_scale() {
    // `scale_index` 9 is cut at 8192 m at the smallest lens shift; the path's far eye puts
    // the prop there, the near one alone does not.
    let path = [[0.0, 0.0, 0.0], [-9000.0, 0.0, 0.0]];
    assert!(EyePath::new(&path).scale_reach_may_drop(9, [0.0, 0.0, 100.0]));
    assert!(!EyePath::new(&path[..1]).scale_reach_may_drop(9, [0.0, 0.0, 100.0]));
    // `scale_index` 8 is cut at 16,384 m, past every eye here.
    assert!(!EyePath::new(&path).scale_reach_may_drop(8, [0.0, 0.0, 100.0]));
    assert!(!EyePath::new(&[]).scale_reach_may_drop(9, [0.0, 0.0, 100.0]));
}

/// The runs' boxes only skip work: each test answers as a scan of every segment and eye does.
#[test]
fn a_long_camera_path_answers_as_a_scan_of_all_of_it() {
    // A winding path with a jump every 50 eyes, as a cut makes, ending both on and off a run.
    let eye = |i: usize| {
        let t = i as f32;
        [
            t * 7.0 + (i / 50 % 3) as f32 * 4000.0,
            20.0 + (t * 0.3).sin() * 15.0,
            (t * 0.05).cos() * 900.0,
        ]
    };
    let (mut shown, mut dropped, mut tested) = (0, 0, 0);
    for eyes in [1, 2, 32, 33, 34, 400].map(|n| (0..n).map(eye).collect::<Vec<_>>()) {
        let path = EyePath::new(&eyes);
        for i in 0..600 {
            let t = i as f32;
            let at = [t * 23.0 - 2000.0, (t * 0.7).sin() * 60.0, t * 11.0 - 3000.0];
            let radius = 0.05 * (1.0 + (i % 40) as f32);
            let nearest = eyes
                .iter()
                .zip(eyes.iter().skip(1).chain(eyes.last()))
                .map(|(&a, &b)| point_segment_distance(at, a, b))
                .fold(f32::INFINITY, f32::min);
            let shows =
                radius * FOCAL_PIXELS >= MIN_PROP_PIXELS * (CORNER_DEPTH_FLOOR * nearest).max(1.0);
            assert_eq!(path.reaches_a_pixel(radius, at, 1.0), shows, "prop {i}");
            let far = eyes
                .iter()
                .any(|e| at.iter().zip(e).any(|(p, e)| (p - e).abs() >= 4096.0));
            assert_eq!(path.scale_reach_may_drop(10, at), far, "prop {i}");
            shown += usize::from(shows);
            dropped += usize::from(far);
            tested += 1;
        }
    }
    assert!(0 < shown && shown < tested, "{shown} of {tested} shown");
    assert!(
        0 < dropped && dropped < tested,
        "{dropped} of {tested} dropped"
    );
}

#[test]
fn a_prop_beside_only_the_segment_between_two_runs_reaches_a_pixel() {
    // The path jumps between its 32nd and 33rd eyes, and the prop stands under the jump.
    let mut eyes = [[0.0; 3]; 64];
    eyes[32..].fill([10_000.0, 0.0, 0.0]);
    assert!(EyePath::new(&eyes).reaches_a_pixel(0.01, [5000.0, 0.0, 0.0], 1.0));
}

#[test]
fn the_distance_cut_looks_at_both_ends_of_a_run() {
    let eyes = [[0.0; 3], [9000.0, 0.0, 0.0]];
    assert!(EyePath::new(&eyes).scale_reach_may_drop(9, [0.0; 3]));
}

#[test]
fn a_zoom_below_one_counts_as_one() {
    // A 1 m prop 500 m away needs 201 px: it reaches them at 256 px unzoomed, and would
    // not at 128 px were a zoom of 0.5 applied.
    assert!(EyePath::new(&[[0.0; 3]]).reaches_a_pixel(1.0, [500.0, 0.0, 0.0], 0.5));
}

#[test]
fn the_walk_keeps_a_sub_pixel_prop_for_the_caller_to_cull() {
    let words = leaves_at(&[(LEAF, -1000)]);
    let tiny = HashMap::from([(LEAF, shape(0.01))]);
    let placements = place_props(
        scn(&words).as_slice(),
        &tiny,
        &LodSpan::path(&[[0.0; 3]], 1, CORNER_DEPTH_FLOOR),
        1,
    );
    assert_eq!(placed(&placements), [at(LEAF, [1000.0, -0.0, 0.0])]);
}

#[test]
fn scenery_shape_ids_keeps_both_lod_branches_and_skips_zero() {
    let audit = scenery_shape_ids(scn(&one_node(STAND_IN, 10, 105)).as_slice());
    assert_eq!(audit.shapes, BTreeSet::from([LEAF, STAND_IN]));
    assert_eq!(audit.stop, None);

    // Stand-in 0 is skipped while the near leaf is kept, and leaf 0 is skipped.
    let zero_stand_in = scenery_shape_ids(scn(&one_node(0, 10, 105)).as_slice());
    assert_eq!(zero_stand_in.shapes, BTreeSet::from([LEAF]));

    let zero_leaf = scenery_shape_ids(scn(&leaves_at(&[(0, -5), (LEAF, -6)])).as_slice());
    assert_eq!(zero_leaf.shapes, BTreeSet::from([LEAF]));
}

/// Each placement's partition steps, root first, as `(node, split, child)`.
fn path_of(placements: &Placements, placement: &Placement) -> Vec<(u32, Split, u16)> {
    let mut path = Vec::new();
    let mut next = placement.path;
    while let Some(step) = next.and_then(|i| placements.steps.get(i as usize)) {
        path.push((step.node.0, step.split, step.child));
        next = step.parent;
    }
    path.reverse();
    path
}

/// Shapes of the partition fixture's three deeper leaves.
const DEEPER: u16 = 0x0301;
const PAIR_FIRST: u16 = 0x0302;
const PAIR_SECOND: u16 = 0x0303;

#[test]
fn each_placement_keeps_its_leaf_and_the_partition_steps_above_it() {
    // SP_POS (10, 0, 20), then an SP_XPLANE with sortvalue 90: its child +1 is LEAF, its
    // child +2 an SP_HSLOPE (slope 3, coord -7) whose child +1 is DEEPER and whose child +2 is
    // an SP_2NODE of PAIR_FIRST and PAIR_SECOND.
    let words = [
        0,
        0,
        10,
        0,
        20,
        ptr(6),
        6,
        ptr(10),
        ptr(12),
        90,
        10,
        i32::from(LEAF),
        16,
        ptr(17),
        ptr(19),
        3,
        -7,
        10,
        i32::from(DEEPER),
        4,
        ptr(22),
        ptr(24),
        10,
        i32::from(PAIR_FIRST),
        10,
        i32::from(PAIR_SECOND),
    ];
    let placements = place(&words, &[LEAF, DEEPER, PAIR_FIRST, PAIR_SECOND]);
    assert_eq!(placements.stop, None);
    assert_eq!(
        placed_shapes(&placements),
        [LEAF, DEEPER, PAIR_FIRST, PAIR_SECOND]
    );
    let nodes: Vec<u32> = placements.props.iter().map(|p| p.node.0).collect();
    assert_eq!(nodes, [10, 17, 22, 24]);
    assert!(
        placements
            .props
            .iter()
            .all(|p| !p.stand_in && p.raw == [10, 0, 20])
    );
    let plane = Split::XPlane {
        origin: 10,
        sortvalue: 90,
    };
    let slope = Split::HSlope {
        slope: 3,
        coord: -7,
    };
    let paths: Vec<_> = placements
        .props
        .iter()
        .map(|p| path_of(&placements, p))
        .collect();
    assert_eq!(
        paths,
        [
            vec![(6, plane, 0)],
            vec![(6, plane, 1), (12, slope, 0)],
            vec![(6, plane, 1), (12, slope, 1), (19, Split::Pair, 0)],
            vec![(6, plane, 1), (12, slope, 1), (19, Split::Pair, 1)],
        ]
    );
    // The shared prefixes are stored once: two plane steps, two slope steps, two pair steps.
    assert_eq!(placements.steps.len(), 6);
    assert!(
        placements
            .steps
            .iter()
            .enumerate()
            .all(|(i, step)| step.parent.is_none_or(|parent| (parent as usize) < i)),
        "a parent comes before its child"
    );
}

#[test]
fn a_list_child_and_a_ground_subtree_are_steps_of_the_path() {
    // An SP_LIST of LEAF and an SP_GROUND whose finer patches hold DEEPER; the word after the
    // list's terminator is an SP_GLEAF the walk never reaches.
    let words = [
        0,
        20,
        ptr(7),
        ptr(9),
        0,
        14,
        0,
        10,
        i32::from(LEAF),
        12,
        0,
        0,
        0,
        0,
        0,
        ptr(17),
        0,
        10,
        i32::from(DEEPER),
    ];
    let placements = place(&words, &[LEAF, DEEPER]);
    assert_eq!(placements.stop, None);
    let paths: Vec<_> = placements
        .props
        .iter()
        .map(|p| path_of(&placements, p))
        .collect();
    assert_eq!(
        paths,
        [
            vec![(1, Split::List, 0)],
            vec![(1, Split::List, 1), (9, Split::Ground, 0)],
        ]
    );
}

#[test]
fn a_node_names_its_offsets_in_the_file_and_in_playones_tree() {
    assert_eq!(ScnNode(10).scn_offset(), 40);
    assert_eq!(ScnNode(10).tree_offset(), Some(18));
    assert_eq!(ScnNode(0).tree_offset(), None);
}

/// `words` (`SCENERY.scn` form) as `PLAYONE`'s 16-bit tree: without the leading word, each
/// word's low half, and the non-zero links at word indices `links` 2 lower.
fn image_of(words: &[i32], links: &[usize]) -> Vec<u8> {
    words
        .iter()
        .enumerate()
        .skip(1)
        .flat_map(|(i, &w)| {
            let w = if links.contains(&i) && w != 0 {
                w - 2
            } else {
                w
            };
            let [lo, hi, ..] = w.to_le_bytes();
            [lo, hi]
        })
        .collect()
}

/// An `SP_LIST` of an `SP_POS` before an `SP_1NODE` over a leaf, and an `SP_GROUND` whose
/// coarse polygon is anchors 0, 1, 2 (colour 7) and whose one `SP_GLEAF` is 3, 4, 5
/// (colour 8); with the word indices of the links the walk reads.
fn mixed_tree() -> (Vec<i32>, Vec<usize>) {
    let anchor = |n: i32| n * 0x1C;
    let words = vec![
        0,
        // 1: SP_LIST of 5 and 17.
        20,
        ptr(5),
        ptr(17),
        0,
        // 5: SP_POS (-300, 0, 0) -> 10.
        0,
        -300,
        0,
        0,
        ptr(10),
        // 10: SP_1NODE -> 15.
        2,
        i32::from(STAND_IN),
        10,
        105,
        ptr(15),
        // 15: SP_LEAF.
        10,
        i32::from(LEAF),
        // 17: SP_GROUND splitdist 200, centre (5, 0, 5), ptr 35, no next; its coarse leaf
        // starts at the ptr word (23): normal, distance, colour, count, corners.
        12,
        200,
        0,
        5,
        0,
        5,
        ptr(35),
        0,
        0,
        -1,
        0,
        1,
        0,
        7,
        3,
        anchor(0),
        anchor(1),
        anchor(2),
        // 35: SP_GLEAF, no next.
        14,
        0,
        0,
        -1,
        0,
        1,
        0,
        8,
        3,
        anchor(3),
        anchor(4),
        anchor(5),
    ];
    (words, vec![2, 3, 9, 14, 23, 24, 36])
}

#[test]
fn playones_own_tree_walks_as_its_widened_file_does() {
    let (words, links) = mixed_tree();
    let ids = shapes(&[LEAF, STAND_IN]);
    let file = place(&words, &[LEAF, STAND_IN]);
    let image_bytes = image_of(&words, &links);
    let image = place_props(
        SceneryTree::Image(&image_bytes),
        &ids,
        &LodSpan::path(&[], 1, CORNER_DEPTH_FLOOR),
        1,
    );
    assert_eq!(file.stop, None);
    assert_eq!(image.stop, None);
    assert_eq!(placed(&image), placed(&file));
    // With no camera path the 1-node keeps only its near branch.
    assert_eq!(placed_shapes(&file), [LEAF]);
    assert_eq!(image.ground_leaves, file.ground_leaves);
    assert_eq!(image.grounds, file.grounds);
    assert_eq!(
        scenery_shape_ids(SceneryTree::Image(&image_bytes)),
        scenery_shape_ids(scn(&words).as_slice())
    );
}

#[test]
fn playones_own_tree_gives_its_ground_and_split_group() {
    use crate::anchor::AnchorPoint;
    let (words, links) = mixed_tree();
    let image_bytes = image_of(&words, &links);
    let walked = place_props(
        SceneryTree::Image(&image_bytes),
        &shapes(&[]),
        &LodSpan::path(&[], 1, CORNER_DEPTH_FLOOR),
        1,
    );
    let flat = |x: i16, z: i16| AnchorPoint { x, y: 0, z };
    let mut anchors = vec![
        flat(0, 0),
        flat(10, 0),
        flat(0, 10),
        flat(0, 0),
        flat(5, 0),
        flat(0, 5),
    ];
    let (areas, groups) =
        crate::world::ground_split::tree_ground(&anchors, &walked.ground_leaves, &walked.grounds);
    let polygons: Vec<_> = areas.iter().map(|a| (a.color, a.verts.clone())).collect();
    assert_eq!(polygons, [(7, vec![0, 1, 2]), (8, vec![3, 4, 5])]);
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].coarse, groups[0].fine.as_slice()), (0, &[1][..]));
    assert_eq!((groups[0].centre, groups[0].splitdist), ([5, 0, 5], 200));

    // A finer patch with a sentinel corner leaves both sides drawn, ungated.
    anchors[4].y = -32768;
    let (areas, groups) =
        crate::world::ground_split::tree_ground(&anchors, &walked.ground_leaves, &walked.grounds);
    assert_eq!(areas.len(), 2);
    assert!(groups.is_empty());
}

#[test]
fn the_chunk_prune_agrees_with_a_scan_of_every_span() {
    // 100 spans in three runs, scattered over 20 km, with every shift, finite and
    // non-finite corner depths; queried at nodes with positive, zero and malformed extents.
    let mut seed = 0x2447u32;
    let mut next = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f32::from(u16::try_from(seed >> 16).unwrap_or(0)) / 65_535.0
    };
    let mut point = || {
        [
            next() * 20_000.0 - 10_000.0,
            next() * 500.0,
            next() * 20_000.0 - 10_000.0,
        ]
    };
    let depths = [0.504, 0.804, 0.3, 1.0, 0.0, f32::NAN];
    let spans: Vec<LodSpan> = (0..100u8)
        .map(|i| {
            let a = point();
            let b = if i % 3 == 0 { a } else { point() };
            LodSpan {
                a,
                b,
                shift: i % 4,
                corner_depth: depths[usize::from(i % 6)],
            }
        })
        .collect();
    let finite: Vec<LodSpan> = spans
        .iter()
        .filter(|s| s.corner_depth > 0.0)
        .copied()
        .collect();
    for set in [&spans, &finite] {
        let chunks = SpanChunks::new(set);
        for i in 0..2_000 {
            let pos = point();
            let (ext, splitdist) = [(10, 105), (400, 50), (0, 0), (-8, -3)][i % 4];
            let scan = set.iter().any(|span| {
                point_segment_distance(pos, span.a, span.b)
                    <= lod_reach(span.shift, span.corner_depth, ext, splitdist)
            });
            assert_eq!(
                chunks.any_within(pos, ext, splitdist),
                scan,
                "{pos:?} {ext} {splitdist}"
            );
        }
    }
}

#[test]
fn any_near_finds_a_span_within_the_distance_only() {
    let spans: Vec<LodSpan> = (0..40u8)
        .map(|i| LodSpan {
            a: [f32::from(i) * 100.0, 0.0, 0.0],
            b: [f32::from(i) * 100.0 + 100.0, 0.0, 0.0],
            shift: 1,
            corner_depth: CORNER_DEPTH_FLOOR,
        })
        .collect();
    let chunks = SpanChunks::new(&spans);
    // The polyline runs x = 0 to 4,000 along z = 0; chunks cut it at x = 3,200.
    assert!(chunks.any_near([3_500.0, 0.0, 999.0], 1_000.0));
    assert!(!chunks.any_near([3_500.0, 0.0, 1_001.0], 1_000.0));
    assert!(chunks.any_near([4_999.0, 0.0, 0.0], 1_000.0));
    assert!(!chunks.any_near([5_001.0, 0.0, 0.0], 1_000.0));
    assert!(!SpanChunks::new(&[]).any_near([0.0; 3], 1e9));
}
