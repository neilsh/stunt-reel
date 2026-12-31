//! `contracts::shape` contract tests (Seam 3): the flat node arena, meshes, extent and sprites.

use std::mem::{align_of, size_of};
use stunt_core::contracts::shape::*;

/// A `BZLT` gate survives a JSON round trip.
#[cfg(feature = "serde")]
#[test]
fn test_beyond_depth_serde_roundtrip() {
    let gate = VisibilityCondition::BeyondDepth {
        point: [1.0, -2.0, 3.5],
        depth: 12.5,
    };
    let json = serde_json::to_string(&gate).expect("serialize");
    let back: VisibilityCondition = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back, gate);
}

/// A distance-cut gate survives a JSON round trip.
#[cfg(feature = "serde")]
#[test]
fn test_scale_reach_serde_roundtrip() {
    let gate = VisibilityCondition::ScaleReach {
        point: [-120.5, 0.0, 4000.25],
        scale_index: 14,
    };
    let json = serde_json::to_string(&gate).expect("serialize");
    let back: VisibilityCondition = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back, gate);
}

#[test]
fn test_sod_model_ir_allocation_and_hierarchy() {
    let mut ir = SodModelIr::new("TEST_MODEL");
    assert_eq!(ir.name, "TEST_MODEL");
    assert!(ir.nodes.is_empty());
    assert!(ir.root_nodes.is_empty());

    // Allocate root node
    let root_id = ir.allocate_node(
        "ROOT",
        None,
        [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    assert_eq!(root_id, NodeId(0));
    assert_eq!(ir.root_nodes, vec![root_id]);

    // Allocate child node under root
    let child_id = ir.allocate_node(
        "WING_LEFT",
        Some(root_id),
        [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
        VisibilityCondition::LodDistanceSq(1000.0),
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 3,
            index_offset: 0,
            index_count: 3,
            is_decal: false,
        },
    );
    assert_eq!(child_id, NodeId(1));
    assert_eq!(ir.root_nodes, vec![root_id]);

    // Verify parent-child links per Invariant [I2]
    let root_node = ir.node(root_id).expect("root node exists");
    assert_eq!(root_node.children, vec![child_id]);
    assert_eq!(root_node.parent, None);

    let child_node = ir.node(child_id).expect("child node exists");
    assert_eq!(child_node.parent, Some(root_id));
    assert!(child_node.children.is_empty());

    // Non-existent node lookup
    assert!(ir.node(NodeId(999)).is_none());
}

#[test]
fn test_node_id_display() {
    assert_eq!(NodeId(42).to_string(), "NodeId(42)");
}

#[test]
fn authored_shape_has_no_decode_record() {
    // The world IR and the synthetic aircraft are authored, not decoded: they must not
    // claim provenance (or completeness) they do not have.
    let mut ir = SodModelIr::new("AUTHORED");
    ir.allocate_node(
        "ROOT",
        None,
        [0.0; 16],
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    assert!(ir.decode().is_none());
}

fn mesh_ir() -> SodModelIr {
    let mut ir = SodModelIr::new("MESHES");
    let root = ir.allocate_node(
        "ROOT",
        None,
        [0.0; 16],
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    ir.allocate_node(
        "TRI",
        Some(root),
        [0.0; 16],
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 3,
            index_offset: 0,
            index_count: 3,
            is_decal: false,
        },
    );
    ir.vertices = (0..3)
        .map(|i| SodVertex {
            position: [i as f32, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            palette_index: 1,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        })
        .collect();
    ir.indices = vec![0, 1, 2];
    ir
}

#[test]
fn meshes_never_yields_an_unsafe_slice() {
    let mut ir = mesh_ir();
    let root = NodeId(0);
    // A vertex window past the buffer, an index window past the buffer, and an index
    // count that is not whole triangles: `meshes()` must skip all three.
    for (name, window) in [
        ("BAD_VERTEX", (40u32, 3u32, 0u32, 3u32)),
        ("BAD_INDEX", (0, 3, 30, 3)),
        ("BAD_TRIANGLE", (0, 3, 0, 4)),
    ] {
        let (vertex_offset, vertex_count, index_offset, index_count) = window;
        ir.allocate_node(
            name,
            Some(root),
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset,
                vertex_count,
                index_offset,
                index_count,
                is_decal: false,
            },
        );
    }
    let meshes: Vec<_> = ir.meshes().collect();
    assert_eq!(meshes.len(), 1, "only the contained mesh node yields");
    let mesh = meshes[0];
    assert_eq!(mesh.node.name, "TRI");
    assert_eq!(mesh.vertices.len(), 3);
    assert_eq!(mesh.indices, [0, 1, 2]);
    assert_eq!(mesh.vertex_offset, 0);
    assert_eq!(mesh.index_offset, 0);
    assert!(!mesh.is_decal());
    let window = mesh.vertex_offset..mesh.vertex_offset + arena_index(mesh.vertices.len());
    assert!(mesh.indices.iter().all(|index| window.contains(index)));
    assert_eq!(mesh.indices.len() % 3, 0);
}

#[test]
fn extent_of_empty_shape_is_none() {
    let mut ir = SodModelIr::new("EMPTY");
    ir.allocate_node(
        "ROOT",
        None,
        [0.0; 16],
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    assert!(ir.extent().is_none());
}

#[test]
fn extent_bounds_vertices_and_radius_is_a_vertex_distance() {
    let mut ir = mesh_ir();
    ir.vertices = vec![
        SodVertex {
            position: [-1.0, -2.0, -3.0],
            normal: [0.0, 1.0, 0.0],
            palette_index: 1,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        },
        SodVertex {
            position: [2.0, 1.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            palette_index: 1,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        },
    ];
    let extent = ir.extent().expect("two vertices");
    assert_eq!(extent.min, [-1.0, -2.0, -3.0]);
    assert_eq!(extent.max, [2.0, 1.0, 0.0]);
    // Radius is the farthest vertex (14 sqrt), not the AABB-corner distance (30 sqrt).
    assert!((extent.radius - 14.0f32.sqrt()).abs() < 1e-6);
}

#[test]
fn sprite_frame_sweeps_the_table_once_per_turn() {
    let sprite = ShapeSprite {
        anchor: [0.0; 3],
        size: 1.0,
        selector: 0x16,
        frames: (0x1F01..=0x1F0C).collect(),
        visibility: VisibilityCondition::Always,
    };
    // `(12 * phase) >> 16`: 24576 is 4.5 frames in, 47104 is 8.6, 65535 the last.
    assert_eq!(sprite.frame(0), Some(0x1F01));
    assert_eq!(sprite.frame(24_576), Some(0x1F05));
    assert_eq!(sprite.frame(47_104), Some(0x1F09));
    assert_eq!(sprite.frame(u16::MAX), Some(0x1F0C));
    let empty = ShapeSprite {
        frames: Vec::new(),
        ..sprite
    };
    assert_eq!(empty.frame(1000), None);
}

#[test]
fn test_sod_vertex_layout_and_size() {
    // Invariant [I1]: Metric vertex struct alignment
    assert_eq!(size_of::<SodVertex>(), 44);
    assert_eq!(align_of::<SodVertex>(), 4);
}

#[cfg(feature = "bytemuck")]
#[test]
fn test_sod_vertex_bytemuck() {
    let vertex = SodVertex {
        position: [1.0, 2.0, 3.0],
        normal: [0.0, 1.0, 0.0],
        palette_index: 42,
        flags: 1,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.25,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let bytes = bytemuck::bytes_of(&vertex);
    assert_eq!(bytes.len(), 44);
    let recovered: SodVertex = *bytemuck::from_bytes(bytes);
    assert_eq!(recovered, vertex);
}

/// `synthetic_collision.sod` decodes to its three lists: the header's, the cube's nested list
/// and the list a box's code names, each record as the fixture README lists it.
#[test]
fn collision_fixture_decodes_every_record_type() {
    use stunt_core::sod::{DecodeMode, decode_sod};
    let path = crate::test_support::workspace_root()
        .join("tests")
        .join("fixtures")
        .join("synthetic_collision.sod");
    let data = std::fs::read(&path).expect("read synthetic_collision.sod");
    let ir = decode_sod(&data, "COLLISION", None, DecodeMode::Strict).expect("strict decode");
    let collision = ir
        .collision()
        .expect("a decoded shape has a collision record");
    assert_eq!(collision.stop, None);
    let offsets: Vec<u16> = collision.lists.iter().map(|list| list.offset).collect();
    assert_eq!(offsets, [0x0E, 0x48, 0x6A]);
    let top = collision.top().expect("the header's list");
    assert_eq!(
        top.records,
        [
            CollisionRecord::Cube(CollisionCube {
                centre: [0, -8, 0],
                half_size: 16,
                nested: Some(CollisionListId(1)),
            }),
            CollisionRecord::Box(CollisionBox {
                min: [-20, -10, -20],
                max: [20, -2, 20],
                code: BoxCode::Top,
            }),
            CollisionRecord::Box(CollisionBox {
                min: [-4, -8, -4],
                max: [4, 0, 4],
                code: BoxCode::Bucket(3),
            }),
            CollisionRecord::Plane(CollisionPlane {
                normal: [32767, 0, 0],
                distance: 4,
                nested: None,
            }),
        ]
    );
    let codes: Vec<BoxCode> = collision
        .lists
        .iter()
        .skip(1)
        .flat_map(|list| &list.records)
        .filter_map(|record| match record {
            CollisionRecord::Box(collision_box) => Some(collision_box.code),
            _ => None,
        })
        .collect();
    assert_eq!(
        codes,
        [
            BoxCode::Plain,
            BoxCode::Nested(CollisionListId(2)),
            BoxCode::Bucket(1)
        ]
    );
    // The code-8 box's top is its least DOS `y`, 5 m above the origin at 0.5 m a unit.
    let header = ir.decode().expect("record").header;
    let CollisionRecord::Box(top_box) = top.records[1] else {
        panic!("the second record is the code-8 box");
    };
    let (_, max) = top_box.bounds(header.scale_factor);
    assert!((max[1] - 5.0).abs() < 1e-6, "box top at {} m", max[1]);
}

/// `VERTEX_FLAG_SPHERE` is `VERTEX_FLAG_DISC` with `VERTEX_FLAG_LINE_SIDE`, which no
/// `OP_PERFDISK` rim vertex or line corner carries, whatever else is set.
#[test]
fn sphere_corner_flag_is_a_pair_no_other_vertex_carries() {
    assert_eq!(VERTEX_FLAG_SPHERE, 0x50);
    assert!(is_sphere_corner(VERTEX_FLAG_SPHERE));
    assert!(is_sphere_corner(VERTEX_FLAG_SPHERE | VERTEX_FLAG_PRESHADED));
    assert!(!is_sphere_corner(VERTEX_FLAG_DISC));
    assert!(!is_sphere_corner(VERTEX_FLAG_DISC | VERTEX_FLAG_PRESHADED));
    assert!(!is_sphere_corner(
        VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_SIDE | VERTEX_FLAG_LINE_END
    ));
    assert_eq!(size_of::<SodVertex>(), 44);
}

/// `synthetic_sphere.sod`'s one `OP_SPHERE` decodes to one polygon of four sphere corners about
/// its centre, each carrying the vector to the centre, `√3` radii long.
#[test]
fn sphere_fixture_decodes_to_one_corner_polygon() {
    let bytes = std::fs::read(
        crate::test_support::workspace_root()
            .join("tests")
            .join("fixtures")
            .join("synthetic_sphere.sod"),
    )
    .expect("read sphere fixture");
    let ir = stunt_core::sod::decode_sod(&bytes, "SPHERE", None, DecodeMode::Strict)
        .expect("the sphere fixture decodes");
    assert_eq!(ir.vertices.len(), 4);
    assert_eq!(ir.indices.len(), 6, "one quad, fanned");
    for v in &ir.vertices {
        assert!(is_sphere_corner(v.flags), "flags {:#x}", v.flags);
        assert_eq!(v.palette_index, 45);
        let centre: Vec<f32> = (0..3).map(|k| v.position[k] + v.normal[k]).collect();
        for (got, want) in centre.iter().zip([2.0, 3.0, 4.0]) {
            assert!((got - want).abs() < 1e-5, "centre {centre:?}");
        }
        for (k, d) in v.normal.iter().enumerate() {
            assert!((d.abs() - 5.0).abs() < 1e-5, "axis {k}: {d}");
        }
        // An even count of minus signs from the centre: a regular tetrahedron.
        let minus = v.normal.iter().filter(|&&d| d > 0.0).count();
        assert_eq!(minus % 2, 0, "{:?}", v.position);
    }
}

/// `VERTEX_FLAG_BLOCK` is `VERTEX_FLAG_SPHERE` with `VERTEX_FLAG_LINE_END`: a sphere corner
/// is a block corner only under the line-end bit, and no line corner carries it (a line corner
/// has `VERTEX_FLAG_LINE`, which a block corner lacks), so no line mask reads it as a line end.
#[test]
fn block_corner_flag_is_the_sphere_pair_with_line_end() {
    assert_eq!(VERTEX_FLAG_BLOCK, 0x70);
    assert_eq!(VERTEX_FLAG_BLOCK, VERTEX_FLAG_SPHERE | VERTEX_FLAG_LINE_END);
    assert!(is_block_corner(VERTEX_FLAG_BLOCK));
    assert!(is_block_corner(VERTEX_FLAG_BLOCK | VERTEX_FLAG_PRESHADED));
    assert!(!is_block_corner(VERTEX_FLAG_SPHERE));
    assert!(!is_block_corner(VERTEX_FLAG_DISC));
    assert!(!is_block_corner(
        VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_SIDE | VERTEX_FLAG_LINE_END
    ));
    assert!(is_sphere_corner(VERTEX_FLAG_BLOCK));
    assert_eq!(VERTEX_FLAG_BLOCK & VERTEX_FLAG_LINE, 0);
}

/// `synthetic_block.sod`'s one `OP_BLOCK` decodes to one polygon of four `VERTEX_FLAG_BLOCK`
/// corners at `(2, 3, 4) + 5 · (±1, ±1, ±1)`, each `normal` the vector to the centre.
#[test]
fn block_fixture_decodes_to_one_square_corner_polygon() {
    let bytes = std::fs::read(
        crate::test_support::workspace_root()
            .join("tests")
            .join("fixtures")
            .join("synthetic_block.sod"),
    )
    .expect("read block fixture");
    let ir = stunt_core::sod::decode_sod(&bytes, "BLOCK", None, DecodeMode::Strict)
        .expect("the block fixture decodes");
    assert_eq!(ir.vertices.len(), 4);
    assert_eq!(ir.indices.len(), 6, "one quad, fanned");
    for v in &ir.vertices {
        assert!(is_block_corner(v.flags), "flags {:#x}", v.flags);
        assert!(is_sphere_corner(v.flags), "flags {:#x}", v.flags);
        assert_eq!(v.palette_index, 45);
        let centre: Vec<f32> = (0..3).map(|k| v.position[k] + v.normal[k]).collect();
        for (got, want) in centre.iter().zip([2.0, 3.0, 4.0]) {
            assert!((got - want).abs() < 1e-5, "centre {centre:?}");
        }
        for (k, d) in v.normal.iter().enumerate() {
            assert!((d.abs() - 5.0).abs() < 1e-5, "axis {k}: {d}");
        }
    }
}

/// A facing gate keeps its register verdict through a JSON round trip, and JSON written before
/// the field existed loads with none, testing its plane.
#[cfg(feature = "serde")]
#[test]
fn test_faces_eye_replay_serde_roundtrip() {
    let gate = VisibilityCondition::FacesEye {
        point: [1.0, -2.0, 3.5],
        normal: [0.0, 0.0, 4.0],
        replay: Some(7),
    };
    let json = serde_json::to_string(&gate).expect("serialize");
    let back: VisibilityCondition = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back, gate);
    let legacy = r#"{"FacesEye":{"point":[1.0,-2.0,3.5],"normal":[0.0,0.0,4.0]}}"#;
    let old: VisibilityCondition = serde_json::from_str(legacy).expect("legacy gate still loads");
    assert_eq!(
        old,
        VisibilityCondition::FacesEye {
            point: [1.0, -2.0, 3.5],
            normal: [0.0, 0.0, 4.0],
            replay: None,
        }
    );
}

/// `synthetic_rej_tape.sod`'s register tape holds the cube's loads, its negated corners and the
/// `SHRV` program up to the `REJ` face on them; the face on the quad's registers, which the tape
/// does not model, keeps its plane.
#[test]
fn rej_tape_fixture_records_the_cube_program_and_leaves_the_quad_face_to_its_plane() {
    use stunt_core::sod::{DecodeMode, decode_sod};
    let bytes = std::fs::read(
        crate::test_support::workspace_root()
            .join("tests")
            .join("fixtures")
            .join("synthetic_rej_tape.sod"),
    )
    .expect("read rej tape fixture");
    let ir = decode_sod(&bytes, "REJ_TAPE", None, DecodeMode::Strict).expect("strict decode");
    let tape = &ir.register_tape;
    assert_eq!((tape.scale_index, tape.ground_y_offset), (0, 0));
    assert_eq!(
        tape.steps,
        [
            TapeStep::Load {
                reg: 0,
                raw: [4, 4, -4]
            },
            TapeStep::Load {
                reg: 1,
                raw: [4, 4, 4]
            },
            TapeStep::Load {
                reg: 2,
                raw: [-4, 4, 4]
            },
            TapeStep::Load {
                reg: 3,
                raw: [-4, 4, -4]
            },
            TapeStep::Negate { reg: 4, of: 2 },
            TapeStep::Negate { reg: 5, of: 3 },
            TapeStep::Negate { reg: 6, of: 0 },
            TapeStep::Negate { reg: 7, of: 1 },
            TapeStep::Get(0),
            TapeStep::Shr(1),
            TapeStep::Put(8),
            TapeStep::Face { corners: [8, 1, 2] },
            TapeStep::Corner(0),
            TapeStep::Corner(1),
            TapeStep::Corner(2),
        ]
    );
    assert!(
        ir.register_corners
            .iter()
            .any(|&corner| corner != NO_CORNER),
        "{:?}",
        ir.register_corners
    );
    let replays: Vec<Option<u16>> = ir
        .nodes
        .iter()
        .filter_map(|node| match node.visibility {
            VisibilityCondition::FacesEye { replay, .. } => Some(replay),
            _ => None,
        })
        .collect();
    assert!(replays.contains(&Some(0)), "{replays:?}");
    assert!(replays.contains(&None), "{replays:?}");
}

/// A tape's corner is its register plus the origin the centre ops left, and a tape holding
/// corners alone decides no gate.
#[test]
fn register_tape_corners_add_the_moved_origin() {
    let tape = RegisterTape {
        steps: vec![
            TapeStep::Load {
                reg: 0,
                raw: [8, -12, 28],
            },
            TapeStep::Corner(0),
            TapeStep::PushCentre,
            TapeStep::MoveCentre(0),
            TapeStep::Corner(0),
            TapeStep::PopCentre,
            TapeStep::Corner(0),
        ],
        scale_index: 4,
        ground_y_offset: 0,
    };
    let words = DrawWords {
        matrix: [[16384, 0, 0], [0, 16384, 0], [0, 0, 16384]],
        shift: 0,
        origin: [100, 200, 300],
    };
    assert!(tape.is_empty());
    assert!(tape.replay(&words).is_empty());
    assert_eq!(
        tape.corners(&words),
        [[102, 197, 307], [104, 194, 314], [102, 197, 307]]
    );
}

/// The floors of one draw's registers can turn a grazing face toward the eye where the exact
/// points turn it away (#1707). The face is built in code: registers 0 to 2 load exactly
/// through a quarter-scale matrix (`a = (−2, 3, −7)`, `b = (0, 4, −3)`, `c = (−3, −4, −4)`),
/// and `a` is halved by `SHRV 1`, floored to `(−1, 1, −4)` where the exact half is
/// `(−1, 1.5, −3.5)`. With the origin `(−2, 2, 51)`, `REJ`'s dot on the floored registers is
/// negative, so its flag is set, while on the exact points it is `+30`.
#[test]
fn register_floors_turn_a_grazing_face_toward_the_eye() {
    let tape = RegisterTape {
        steps: vec![
            TapeStep::Load {
                reg: 0,
                raw: [-8, 12, -28],
            },
            TapeStep::Load {
                reg: 1,
                raw: [0, 16, -12],
            },
            TapeStep::Load {
                reg: 2,
                raw: [-12, -16, -16],
            },
            TapeStep::Get(0),
            TapeStep::Shr(1),
            TapeStep::Put(3),
            TapeStep::Face { corners: [3, 1, 2] },
            TapeStep::Away { of: 0 },
        ],
        scale_index: 0,
        ground_y_offset: 0,
    };
    let words = DrawWords {
        matrix: [[16384, 0, 0], [0, 16384, 0], [0, 0, 16384]],
        shift: 0,
        origin: [-2, 2, 51],
    };
    assert_eq!(tape.verdicts(), 2);
    assert_eq!(tape.replay(&words), [true, false]);
    // The same face on the exact points, `n = (a − b) × (c − b)`, `n · (b + o)`.
    let (a, b, c, o) = (
        [-1.0f64, 1.5, -3.5],
        [0.0f64, 4.0, -3.0],
        [-3.0f64, -4.0, -4.0],
        [-2.0f64, 2.0, 51.0],
    );
    let u = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let v = [c[0] - b[0], c[1] - b[1], c[2] - b[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let dot: f64 = (0..3).map(|i| n[i] * (b[i] + o[i])).sum();
    assert!((dot - 30.0).abs() < 1e-9, "{dot}");
}

/// A painted decode records each triangle's place and the `OP_SORT`'s branches with its
/// flag's facing gate; an unpainted one records neither and keeps its welds.
#[test]
fn sort_fixture_records_its_branches_when_painted() {
    use stunt_core::sod::{
        AngleBank, DecodeMode, ShadeLight, decode_sod_painted, decode_sod_posed,
    };
    let bytes = std::fs::read(
        crate::test_support::workspace_root()
            .join("tests")
            .join("fixtures")
            .join("synthetic_sort.sod"),
    )
    .expect("read sort fixture");
    let decode = |painted: bool| {
        let f = if painted {
            decode_sod_painted
        } else {
            decode_sod_posed
        };
        f(
            &bytes,
            "SORT",
            None,
            DecodeMode::Strict,
            ShadeLight::default(),
            AngleBank::REST,
        )
        .expect("strict decode")
    };
    let painted = decode(true);
    let paint = painted.paint.as_ref().expect("a painted shape");
    assert_eq!(paint.places, [0, 1, 2]);
    let [sort] = paint.sorts[..] else {
        panic!("one sort, got {:?}", paint.sorts);
    };
    assert_eq!((sort.start, sort.mid, sort.end), (0, 1, 2));
    assert!(matches!(sort.gate, VisibilityCondition::FacesEye { .. }));

    let plain = decode(false);
    assert_eq!(plain.paint, None);
    // Three triangles share the register at offset 0; only colour keeps them apart.
    assert_eq!(plain.vertices.len(), 9);
    assert_eq!(painted.vertices.len(), 9);
}

/// `synthetic_ground_quad_rej.sod`'s register tape holds its ground quad and the face on it.
#[test]
fn ground_quad_rej_fixture_records_the_quad_and_its_face() {
    use stunt_core::sod::{DecodeMode, decode_sod};
    let bytes = std::fs::read(
        crate::test_support::workspace_root()
            .join("tests")
            .join("fixtures")
            .join("synthetic_ground_quad_rej.sod"),
    )
    .expect("read ground quad fixture");
    let ir =
        decode_sod(&bytes, "GROUND_QUAD_REJ", None, DecodeMode::Strict).expect("strict decode");
    let tape = &ir.register_tape;
    assert_eq!(tape.scale_index, 6);
    assert_eq!(
        tape.steps,
        [
            TapeStep::GroundQuad {
                reg: 0,
                dx: 0x2000,
                dz: 0x2000
            },
            TapeStep::Face { corners: [0, 1, 2] },
            TapeStep::Corner(0),
        ]
    );
    assert_eq!(tape.verdicts(), 1);
}

/// `0xB41E` takes each product's high word before combining them, so a corner differs by one
/// from the high word of the 32-bit sum, and `replay_into` reuses one scratch bank.
#[test]
fn ground_quad_takes_high_words_apart() {
    let tape = RegisterTape {
        steps: vec![
            TapeStep::GroundQuad {
                reg: 0,
                dx: i16::MAX,
                dz: i16::MAX,
            },
            TapeStep::Corner(0),
            TapeStep::Corner(2),
            TapeStep::Face { corners: [0, 1, 2] },
        ],
        scale_index: 0,
        ground_y_offset: 0,
    };
    let mut words = DrawWords {
        matrix: [[1, 0, -1], [0, 1, 0], [-1, 0, 1]],
        shift: 0,
        origin: [0; 3],
    };
    // Row x: hi(1 * 32767) = 0 and hi(-1 * 32767) = -1, where the 32-bit sum's high word is 0.
    assert_eq!(tape.corners(&words), [[1, 0, -1], [-1, 0, 1]]);

    let mut scratch = ReplayScratch::default();
    let mut verdicts = vec![true; 5];
    for _ in 0..2 {
        tape.replay_into(&words, &mut scratch, &mut verdicts);
        assert_eq!(verdicts, tape.replay(&words));
    }
    words.shift = 20;
    assert_eq!(tape.replay(&words).len(), 1);
}

/// A tape survives a serde round trip, as the web player's window hands it across.
#[cfg(feature = "serde")]
#[test]
fn test_register_tape_serde_roundtrip() {
    let tape = RegisterTape {
        steps: vec![
            TapeStep::GroundQuad {
                reg: 4,
                dx: -3,
                dz: 9,
            },
            TapeStep::Face { corners: [4, 5, 6] },
        ],
        scale_index: 6,
        ground_y_offset: -2,
    };
    let json = serde_json::to_string(&tape).expect("serialize");
    let back: RegisterTape = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back, tape);
}
