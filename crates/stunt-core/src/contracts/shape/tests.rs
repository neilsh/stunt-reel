use super::*;

#[test]
fn vertex_reads_the_indexed_vertex_and_none_past_them() {
    let at = |x| SodVertex {
        position: [x, 0.0, 0.0],
        normal: [0.0, 1.0, 0.0],
        palette_index: 7,
        flags: 0,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let mut ir = SodModelIr::new("VERTICES");
    ir.vertices = vec![at(1.0), at(2.0)];
    assert_eq!(ir.vertex(0), ir.vertices.first());
    assert_eq!(ir.vertex(1).map(|v| v.position), Some([2.0, 0.0, 0.0]));
    assert_eq!(ir.vertex(2), None);
    assert_eq!(ir.vertex(u32::MAX), None);
}

#[test]
fn decode_record_keeps_stream_provenance() {
    let header = SodHeader {
        bounding_size: 100,
        ground_y_offset: -4,
        scale_index: 1,
        header_flags: 0,
        scale_factor: 0.5,
        collision_meta: 7,
    };
    let stop = SodStop {
        offset: 42,
        opcode: 0x0FFF,
        reason: SodStopReason::UnknownOpcode,
    };
    let record = DecodeRecord {
        header,
        stop: Some(stop),
        stepped_over: vec![stop],
        returned_at: Some(52),
        bank_operands: vec![0x14, 0x18],
        collision: ShapeCollision::default(),
    };
    let mut ir = SodModelIr::new("DECODED");
    ir.set_decode(record);
    let attached = ir.decode().expect("decoded shape keeps its record");
    assert_eq!(attached.header, header);
    assert_eq!(attached.stop, Some(stop));
    assert_eq!(attached.stepped_over, vec![stop]);
    assert_eq!(attached.returned_at, Some(52));
    assert_eq!(attached.bank_operands, [0x14, 0x18]);
    assert_eq!(ir.collision(), Some(&ShapeCollision::default()));
    assert_eq!(SodModelIr::new("AUTHORED").collision(), None);
}

/// An authored shape reads the bank operands of its joint turns, ascending and once each; a
/// decoded shape reads its decode's.
#[test]
fn bank_operands_come_from_joint_turns_for_an_authored_shape() {
    let joint = |operand| NodeKind::ArticulatedJoint {
        joint_tag: String::new(),
        rest_matrix: [0.0; 16],
        turn: Some(JointTurn {
            operand,
            pivot: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            vertex_offset: 0,
            vertex_count: 0,
        }),
    };
    let mut ir = SodModelIr::new("AUTHORED");
    for operand in [0x1A, 0x14, 0x1A] {
        ir.allocate_node(
            "PART",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            joint(operand),
        );
    }
    assert_eq!(ir.joint_turns().count(), 3);
    assert_eq!(ir.bank_operands(), [0x14, 0x1A]);
    assert!(SodModelIr::new("PLAIN").bank_operands().is_empty());
}

/// A joint turn survives a JSON roundtrip, and a joint saved before `turn` existed loads with
/// none.
#[cfg(feature = "serde")]
#[test]
fn articulated_joint_turn_roundtrips_and_defaults_to_none() {
    let kind = NodeKind::ArticulatedJoint {
        joint_tag: "BANK_14".into(),
        rest_matrix: [1.0; 16],
        turn: Some(JointTurn {
            operand: 0x14,
            pivot: [0.5, 2.0, 6.0],
            axis: [0.0, -1.0, 0.0],
            vertex_offset: 12,
            vertex_count: 36,
        }),
    };
    let json = serde_json::to_string(&kind).expect("serialize");
    let back: NodeKind = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back, kind);
    let legacy = r#"{"ArticulatedJoint":{"joint_tag":"PROPELLER","rest_matrix":[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]}}"#;
    let old: NodeKind = serde_json::from_str(legacy).expect("legacy joint loads");
    assert!(matches!(old, NodeKind::ArticulatedJoint { turn: None, .. }));
}

/// The modern-look gate survives a JSON roundtrip (#1965).
#[cfg(feature = "serde")]
#[test]
fn modern_look_visibility_roundtrips() {
    let json = serde_json::to_string(&VisibilityCondition::ModernLook).expect("serializes");
    let back: VisibilityCondition = serde_json::from_str(&json).expect("deserializes");
    assert_eq!(back, VisibilityCondition::ModernLook);
}
