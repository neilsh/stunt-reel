//! Unit tests for the SOD decode stage, relocated from integration tests so the stage can
//! stay crate-private. Everything is asserted through [`crate::sod::decode_sod`] and the
//! shape it returns.

use crate::anchor::AnchorPoint;
use std::fs;
use std::path::PathBuf;

use crate::contracts::shape::{
    NodeId, NodeKind, SodModelIr, VERTEX_FLAG_BLOCK, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE,
    VERTEX_FLAG_LINE_END, VERTEX_FLAG_LINE_SIDE, VERTEX_FLAG_SPHERE, VisibilityCondition,
    is_block_corner, is_sphere_corner,
};
use crate::sod::DECAL_FLAG_BIT;
use crate::sod::bank::AngleBank;
use crate::sod::light::ShadeLight;
use crate::sod::vm::{Policy, compute_polygon_normal, run_vm};
use crate::sod::{
    DecodeMode, OP_ADDV, OP_BLOCK, OP_CLRV, OP_COLOR, OP_DOT, OP_GETV, OP_ID, OP_INTV, OP_IPG,
    OP_LINECOL, OP_MOVETO, OP_NEGV, OP_PERFDISK, OP_POLYZ, OP_PUTV, OP_RETURN, OP_SHLV, OP_SHRV,
    OP_SORT, OP_SPECS, OP_SPHERE, OP_SUBV, OP_TAP, OP_VECTORS, OP_ZLINETO, Operands, SodError,
    SodStop, SodStopReason, decode_sod, faces_view, op_spec,
};

/// Decodes `data` strictly with no anchor table.
fn decode(data: &[u8], name: &str) -> Result<SodModelIr, SodError> {
    decode_sod(data, name, None, DecodeMode::Strict)
}

/// Decodes `data` strictly against `anchors`.
fn decode_with_anchors(
    data: &[u8],
    name: &str,
    anchors: &[AnchorPoint],
) -> Result<SodModelIr, SodError> {
    decode_sod(data, name, Some(anchors), DecodeMode::Strict)
}

fn fixtures_dir() -> PathBuf {
    crate::test_support::workspace_root()
        .join("tests")
        .join("fixtures")
}

fn make_sod_header(
    bounding_size: u16,
    ground_y_offset: i16,
    scale_index: u8,
    header_flags: u8,
) -> Vec<u8> {
    let mut header = Vec::with_capacity(10);
    header.extend_from_slice(&OP_ID.to_le_bytes());
    header.extend_from_slice(&bounding_size.to_le_bytes());
    header.extend_from_slice(&ground_y_offset.to_le_bytes());
    let flags_scale = u16::from(scale_index) | (u16::from(header_flags) << 8);
    header.extend_from_slice(&flags_scale.to_le_bytes());
    header.extend_from_slice(&0u16.to_le_bytes()); // collision_meta
    header
}

fn tap_bytes() -> Vec<u8> {
    fs::read(fixtures_dir().join("synthetic_tap.sod")).expect("read TAP fixture")
}

fn anchors() -> Vec<AnchorPoint> {
    let data = fs::read(fixtures_dir().join("synthetic_anchors.bin")).expect("read anchor fixture");
    data.as_chunks::<28>()
        .0
        .iter()
        .map(|record| AnchorPoint {
            x: i16::from_le_bytes([record[0], record[1]]),
            y: i16::from_le_bytes([record[2], record[3]]),
            z: i16::from_le_bytes([record[4], record[5]]),
        })
        .collect()
}

fn cross(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ]
}

/// `0x000C` header (bounding size, ground offset, flags/scale, collision meta) followed
/// by opcode `0x0FFF`, which is outside the decoded opcode table.
fn stop_after_header() -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0x000Cu16.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 8]);
    bytes.extend_from_slice(&0x0FFFu16.to_le_bytes());
    bytes
}

#[test]
fn test_challenge_synthetic_minimal_fixture_precision() {
    let path = fixtures_dir().join("synthetic_minimal.sod");
    assert!(path.exists(), "fixture exists");

    let data = fs::read(&path).expect("read fixture");
    let ir = decode(&data, "SYNTHETIC_MINIMAL").expect("decode fixture");

    // Header survives on the decode record
    let header = ir.decode().expect("decoded shape keeps its record").header;
    assert_eq!(header.bounding_size, 100);
    assert_eq!(header.ground_y_offset, 0);
    assert_eq!(header.scale_index, 1); // 0.5 factor
    assert_eq!(header.scale_factor, 0.5);

    // Root node
    let root = ir.node(NodeId(0)).unwrap();
    assert_eq!(root.children, vec![NodeId(1), NodeId(2)]);

    // Base mesh
    let base_node = ir.node(NodeId(1)).unwrap();
    match base_node.kind {
        NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            index_offset,
            index_count,
            is_decal,
        } => {
            assert_eq!(vertex_offset, 0);
            assert_eq!(vertex_count, 3);
            assert_eq!(index_offset, 0);
            assert_eq!(index_count, 3);
            assert!(!is_decal);
        }
        _ => panic!("Expected mesh"),
    }

    // Decal mesh
    let decal_node = ir.node(NodeId(2)).unwrap();
    match decal_node.kind {
        NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            index_offset,
            index_count,
            is_decal,
        } => {
            assert_eq!(vertex_offset, 3);
            assert_eq!(vertex_count, 3);
            assert_eq!(index_offset, 3);
            assert_eq!(index_count, 3);
            assert!(is_decal);
        }
        _ => panic!("Expected mesh"),
    }

    // A decal keeps its position; `OP_VECTORS` turns x and y into `[I1]`.
    assert_eq!(ir.vertices[3].position, [-1.0, -1.0, 0.0]);
    assert_eq!(ir.vertices[4].position, [-3.0, -1.0, 0.0]);
    assert_eq!(ir.vertices[5].position, [0.0, -5.0, 0.0]);

    // Palettes
    assert_eq!(ir.vertices[0].palette_index, 40);
    assert_eq!(ir.vertices[3].palette_index, 15);

    // Decal flags
    assert_eq!(ir.vertices[0].flags & DECAL_FLAG_BIT, 0);
    assert_eq!(ir.vertices[3].flags & DECAL_FLAG_BIT, DECAL_FLAG_BIT);
}

/// An `OP_SPHERE` is one polygon of four corners, a regular tetrahedron of `radius` about the
/// register, each flagged `VERTEX_FLAG_SPHERE` and carrying the vector to the centre.
#[test]
fn test_sphere_emits_one_corner_polygon_around_register_center() {
    let mut bytes = make_sod_header(100, 0, 0, 0); // scale 1.0
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // count 1
    bytes.extend_from_slice(&12u16.to_le_bytes()); // register 1
    for coordinate in [-100i16, -200, 300] {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&45u16.to_le_bytes());
    bytes.extend_from_slice(&OP_SPHERE.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes()); // center register offset
    bytes.extend_from_slice(&50u16.to_le_bytes()); // radius
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());

    let ir = decode(&bytes, "SPHERE").expect("decode sphere");
    assert_eq!(ir.vertices.len(), 4);
    assert_eq!(ir.indices.len(), 2 * 3, "one quad, fanned");
    for v in &ir.vertices {
        assert_eq!(v.palette_index, 45);
        assert_eq!(v.flags, VERTEX_FLAG_SPHERE);
        for (k, centre) in [100.0, 200.0, 300.0].into_iter().enumerate() {
            assert!((v.position[k] + v.normal[k] - centre).abs() < 1e-3);
            assert!((v.normal[k].abs() - 50.0).abs() < 1e-3);
        }
    }
}

/// `PLAYONE` stores `OP_VECTORS` (`0x9C51`) and the `OP_IPG` cube (`0xB275`) in one raw
/// frame, so a stream vector equal to raw cube corner 6, `(-dx, -dy, +dz)`, must decode onto
/// that corner; both are turned half a turn about z into `[I1]`.
#[test]
fn test_vectors_share_the_cube_model_frame() {
    let mut bytes = make_sod_header(100, 0, 0, 0); // scale 1.0
    bytes.extend_from_slice(&OP_IPG.to_le_bytes());
    for word in [0u16, 100, 100, 100, 0] {
        bytes.extend_from_slice(&word.to_le_bytes()); // cube, dx, dy, dz, register 0
    }
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // count 1
    bytes.extend_from_slice(&(8u16 * 12).to_le_bytes()); // register 8
    for coordinate in [-100i16, -100, 100] {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&45u16.to_le_bytes());
    bytes.extend_from_slice(&OP_POLYZ.to_le_bytes());
    bytes.extend_from_slice(&3u16.to_le_bytes());
    for reg in [8u16, 6, 0] {
        bytes.extend_from_slice(&(reg * 12).to_le_bytes());
    }
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());

    let ir = decode(&bytes, "FRAME").expect("decode frame");
    let mut positions: Vec<[f32; 3]> = ir.vertices.iter().map(|v| v.position).collect();
    positions.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    // Register 8 welds onto corner 6, leaving two distinct vertices.
    assert_eq!(
        positions,
        vec![[-100.0, -100.0, -100.0], [100.0, 100.0, 100.0]]
    );
}

/// Decodes `OP_IPG` with `ipg` (its type and operands, the start register 0), then raw
/// `OP_VECTORS` stream points into registers 8.., then one `POLYZ` over `poly`, and returns
/// the distinct vertex positions, sorted.
fn ipg_beside_vectors(ipg: &[u16], points: &[[i16; 3]], poly: &[u16]) -> Vec<[f32; 3]> {
    let mut bytes = make_sod_header(100, 0, 0, 0); // scale 1.0
    bytes.extend_from_slice(&OP_IPG.to_le_bytes());
    for word in ipg {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&u16::try_from(points.len()).expect("few").to_le_bytes());
    bytes.extend_from_slice(&(8u16 * 12).to_le_bytes());
    for coordinate in points.iter().flatten() {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&45u16.to_le_bytes());
    bytes.extend_from_slice(&OP_POLYZ.to_le_bytes());
    bytes.extend_from_slice(&u16::try_from(poly.len()).expect("few").to_le_bytes());
    for &reg in poly {
        let offset = reg.checked_mul(12).expect("register in range");
        bytes.extend_from_slice(&offset.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
    let ir = decode(&bytes, "IPG").expect("decode ipg");
    let mut positions: Vec<[f32; 3]> = ir.vertices.iter().map(|v| v.position).collect();
    positions.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    positions.dedup();
    positions
}

/// The ground quad (`0xB41E`) stores raw corners 0 and 1 at `(+dx, 0, -dz)` and
/// `(+dx, 0, +dz)`, so stream vectors equal to them weld onto registers 0 and 1.
#[test]
fn test_ipg_ground_quad_corners_share_the_vectors_frame() {
    let positions = ipg_beside_vectors(
        &[2, 100, 50, 0],
        &[[100, 0, -50], [100, 0, 50]],
        &[8, 0, 9, 1],
    );
    assert_eq!(positions, vec![[-100.0, 0.0, -50.0], [-100.0, 0.0, 50.0]]);
}

/// The vertical quad (`0xB4B5`) stores raw corner 1 at `(-dx, +dy, 0)` and corner 3 at
/// `(+dx, -dy, 0)`, so a stream vector equal to each welds onto that register alone, beside
/// corner 0 at turned `(-dx, -dy, 0)`.
#[test]
fn test_ipg_vertical_quad_corners_share_the_vectors_frame() {
    let corner_1 = ipg_beside_vectors(&[8, 100, 50, 0], &[[-100, 50, 0]], &[8, 1, 0]);
    assert_eq!(corner_1, vec![[-100.0, -50.0, 0.0], [100.0, -50.0, 0.0]]);
    let corner_3 = ipg_beside_vectors(&[8, 100, 50, 0], &[[100, -50, 0]], &[8, 3, 0]);
    assert_eq!(corner_3, vec![[-100.0, -50.0, 0.0], [-100.0, 50.0, 0.0]]);
}

/// A flat tree: `header_flags`, then a vertical quad and one triangle over three corners.
fn flat_tree(header_flags: u8) -> SodModelIr {
    let mut bytes = make_sod_header(100, 0, 0, header_flags);
    for word in [OP_IPG, 8, 100, 50, 0, OP_POLYZ, 3, 0, 12, 24, OP_RETURN] {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    decode(&bytes, "TREE").expect("decode flat tree")
}

/// Header flag bit 0 marks a shape `PLAYONE` turns with the camera's heading (`0x21A8`,
/// `0x1CFB`); the other bits and a shape with no decode record do not.
#[test]
fn test_header_flag_bit_0_marks_a_view_facing_shape() {
    assert!(faces_view(&flat_tree(0x01)));
    assert!(faces_view(&flat_tree(0x03)));
    assert!(!faces_view(&flat_tree(0x00)));
    assert!(!faces_view(&flat_tree(0x02)));
    assert!(!faces_view(&SodModelIr::new("BUILT")));
}

/// `OP_IPG` type 6 (`0xB58D`) reads no stream word after its type, so the `COLOR` after it
/// still runs.
#[test]
fn test_ipg_type_6_reads_no_operand() {
    let mut bytes = make_sod_header(100, 0, 0, 0);
    bytes.extend_from_slice(&OP_IPG.to_le_bytes());
    bytes.extend_from_slice(&6u16.to_le_bytes());
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&45u16.to_le_bytes());
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&3u16.to_le_bytes());
    bytes.extend_from_slice(&(20u16 * 12).to_le_bytes());
    for coordinate in [0i16, 0, 0, 100, 0, 0, 0, 100, 0] {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_POLYZ.to_le_bytes());
    bytes.extend_from_slice(&3u16.to_le_bytes());
    for reg in [20u16, 21, 22] {
        bytes.extend_from_slice(&(reg * 12).to_le_bytes());
    }
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
    let ir = decode(&bytes, "IPG6").expect("decode ipg 6");
    assert_eq!(ir.vertices.len(), 3);
    assert!(ir.vertices.iter().all(|v| v.palette_index == 45));
}

/// `OP_BLOCK` emits one `VERTEX_FLAG_BLOCK` quad at `size · (±1, ±1, ±1)` about its register,
/// in the current colour, which the renderer draws as `PLAYONE`'s screen square.
#[test]
fn test_block_emits_square_corners_around_register_center() {
    let mut bytes = make_sod_header(100, 0, 0, 0); // scale 1.0
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // count 1
    bytes.extend_from_slice(&12u16.to_le_bytes()); // register 1
    for coordinate in [-100i16, -200, 300] {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&45u16.to_le_bytes());
    bytes.extend_from_slice(&OP_BLOCK.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes()); // register offset
    bytes.extend_from_slice(&20u16.to_le_bytes()); // half-side
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());

    let ir = decode(&bytes, "BLOCK").expect("decode block");
    assert_eq!(ir.indices.len(), 6, "one quad, fanned");
    let centre = [100.0f32, 200.0, 300.0];
    for v in &ir.vertices {
        assert_eq!(v.palette_index, 45);
        assert_eq!(v.flags, VERTEX_FLAG_BLOCK);
        for k in 0..3 {
            assert!(((v.position[k] - centre[k]).abs() - 20.0).abs() < 1e-3);
        }
    }
}

/// `block_polygon` is the sphere's tetrahedron over the block's size, flagged
/// `VERTEX_FLAG_BLOCK`: its corners are block and sphere corners, and it is not a sphere, so
/// it takes no list rank and no decal match.
#[test]
fn test_block_polygon_is_one_square_corner_polygon() {
    let centre = [100.0f32, 200.0, 300.0];
    let poly =
        crate::sod::vm::block_polygon(centre, 20.0, 0.0, 1.0, 45, VisibilityCondition::Always);
    assert_eq!(poly.flags, VERTEX_FLAG_BLOCK);
    assert!(!poly.sphere);
    assert_eq!(poly.palette_index, 45);
    assert_eq!(poly.vertices.len(), 4);
    for v in &poly.vertices {
        for k in 0..3 {
            assert!(((v[k] - centre[k]).abs() - 20.0).abs() < 1e-3);
        }
    }
    assert!(is_block_corner(VERTEX_FLAG_BLOCK));
    assert!(is_sphere_corner(VERTEX_FLAG_BLOCK));
    assert!(!is_block_corner(VERTEX_FLAG_SPHERE));
}

/// A sphere's corners, in polygon order, name the screen square's corners clockwise from
/// the top right: the signs of their `x` and `y` from the centre run `(+, +)`, `(+, −)`, `(−, −)`,
/// `(−, +)`, so the fanned quad winds the way the pipeline keeps.
#[test]
fn test_sphere_corners_name_the_screen_square_clockwise() {
    let mut bytes = make_sod_header(100, 0, 0, 0);
    bytes.extend_from_slice(&OP_SPHERE.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes()); // centre register 0, the origin
    bytes.extend_from_slice(&50u16.to_le_bytes());
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
    let ir = decode(&bytes, "SPHERE").expect("decode sphere");
    let signs: Vec<(bool, bool)> = ir
        .vertices
        .iter()
        .map(|v| (v.position[0] > 0.0, v.position[1] > 0.0))
        .collect();
    assert_eq!(
        signs,
        [(true, true), (true, false), (false, false), (false, true)]
    );
    assert_eq!(ir.indices, [0, 1, 2, 0, 2, 3]);
}

#[test]
fn test_sod_vm_register_boundary_0_and_1023() {
    let mut bytes = make_sod_header(100, 0, 0, 0); // scale 1.0
    // Load reg 0 via OP_VECTORS: stream [-10, -20, 30] turns to [10, 20, 30]
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // count 1
    bytes.extend_from_slice(&0u16.to_le_bytes()); // start offset 0
    bytes.extend_from_slice(&(-10i16).to_le_bytes());
    bytes.extend_from_slice(&(-20i16).to_le_bytes());
    bytes.extend_from_slice(&30i16.to_le_bytes());

    // Copy reg 0 -> cur_vert -> reg 1023 (offset 1023 * 12 = 12276)
    bytes.extend_from_slice(&OP_GETV.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&OP_PUTV.to_le_bytes());
    bytes.extend_from_slice(&(1023u16 * 12).to_le_bytes());

    // Clear cur_vert, retrieve from reg 1023, put into reg 1 (offset 12)
    bytes.extend_from_slice(&OP_CLRV.to_le_bytes());
    bytes.extend_from_slice(&OP_GETV.to_le_bytes());
    bytes.extend_from_slice(&(1023u16 * 12).to_le_bytes());
    bytes.extend_from_slice(&OP_PUTV.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes());

    // Emit polygon using reg 0, reg 1, reg 1023
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&45u16.to_le_bytes());
    bytes.extend_from_slice(&OP_POLYZ.to_le_bytes());
    bytes.extend_from_slice(&3u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes());
    bytes.extend_from_slice(&(1023u16 * 12).to_le_bytes());
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());

    let ir = decode(&bytes, "REGISTERS").expect("decode registers");
    assert_eq!(ir.decode().expect("record").header.bounding_size, 100);
    // All three vertices are the same point, so welding collapses them to one.
    assert_eq!(ir.vertices.len(), 1);
    assert_eq!(ir.vertices[0].position, [10.0, 20.0, 30.0]);
    assert_eq!(ir.vertices[0].palette_index, 45);
    assert_eq!(ir.indices.len(), 3);
}

#[test]
fn test_sod_vm_out_of_bounds_and_unaligned_register_masking() {
    let mut bytes = make_sod_header(50, 0, 0, 0);
    // Unaligned offset 13 -> 13 / 12 = 1, masked with 1023 = 1
    bytes.extend_from_slice(&OP_PUTV.to_le_bytes());
    bytes.extend_from_slice(&13u16.to_le_bytes());

    // Out of bounds offset 12288 -> 12288 / 12 = 1024, masked with 1023 = 0
    bytes.extend_from_slice(&OP_PUTV.to_le_bytes());
    bytes.extend_from_slice(&12288u16.to_le_bytes());

    // Max 16-bit offset 65535 -> 65535 / 12 = 5461, masked with 1023 = 341
    bytes.extend_from_slice(&OP_PUTV.to_le_bytes());
    bytes.extend_from_slice(&65535u16.to_le_bytes());
    bytes.extend_from_slice(&OP_GETV.to_le_bytes());
    bytes.extend_from_slice(&65535u16.to_le_bytes());
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());

    decode(&bytes, "MASK").expect("safely masked registers");
}

#[test]
fn test_sod_vm_vector_arithmetic_operations() {
    let mut bytes = make_sod_header(50, 0, 0, 0); // scale 1.0

    // Set reg 0 = [10.0, 20.0, 30.0], reg 1 = [4.0, 6.0, 8.0] (OP_VECTORS negates x and y)
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&(-10i16).to_le_bytes());
    bytes.extend_from_slice(&(-20i16).to_le_bytes());
    bytes.extend_from_slice(&30i16.to_le_bytes());
    bytes.extend_from_slice(&(-4i16).to_le_bytes());
    bytes.extend_from_slice(&(-6i16).to_le_bytes());
    bytes.extend_from_slice(&8i16.to_le_bytes());

    // cur_vert = reg 0
    bytes.extend_from_slice(&OP_GETV.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());

    // ADDV reg 1 -> cur_vert = [14.0, 26.0, 38.0]
    bytes.extend_from_slice(&OP_ADDV.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes());

    // SUBV reg 1 -> cur_vert = [10.0, 20.0, 30.0]
    bytes.extend_from_slice(&OP_SUBV.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes());

    // INTV reg 1 -> cur_vert = ([10, 20, 30] + [4, 6, 8]) * 0.5 = [7.0, 13.0, 19.0]
    bytes.extend_from_slice(&OP_INTV.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes());

    // NEGV -> [-7.0, -13.0, -19.0]
    bytes.extend_from_slice(&OP_NEGV.to_le_bytes());

    // SHLV 1 -> [-14.0, -26.0, -38.0]
    bytes.extend_from_slice(&OP_SHLV.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());

    // SHRV 1 -> [-7.0, -13.0, -19.0]
    bytes.extend_from_slice(&OP_SHRV.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());

    // Put into reg 2
    bytes.extend_from_slice(&OP_PUTV.to_le_bytes());
    bytes.extend_from_slice(&24u16.to_le_bytes());

    // Emit triangle using reg 0, reg 1, reg 2
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&10u16.to_le_bytes());
    bytes.extend_from_slice(&OP_POLYZ.to_le_bytes());
    bytes.extend_from_slice(&3u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes());
    bytes.extend_from_slice(&24u16.to_le_bytes());
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());

    let ir = decode(&bytes, "ARITHMETIC").expect("decode arithmetic");
    assert_eq!(ir.vertices.len(), 3);
    assert_eq!(ir.vertices[0].position, [10.0, 20.0, 30.0]);
    assert_eq!(ir.vertices[1].position, [4.0, 6.0, 8.0]);
    assert_eq!(ir.vertices[2].position, [-7.0, -13.0, -19.0]);
    assert_eq!(ir.indices.len(), 3);
}

/// A vertex's `floor_bias` counts what `PLAYONE`'s integer registers lose to floors: half a
/// unit for each `VECTORS` point, a quarter for each `INTV`, carried through later midpoints,
/// negations and shifts, and half a unit for the object origin.
#[test]
fn test_floor_bias_counts_the_registers_floors() {
    let mut bytes = make_sod_header(50, 0, 0, 0);
    let op = |bytes: &mut Vec<u8>, words: &[u16]| {
        for w in words {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
    };
    op(&mut bytes, &[OP_VECTORS, 2, 0]);
    for w in [-10i16, -20, 30, -4, -6, 8] {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
    // reg 2 = INTV(reg 0, reg 1): their mean, and a quarter unit.
    op(&mut bytes, &[OP_GETV, 0, OP_INTV, 12, OP_PUTV, 24]);
    // reg 3 = INTV(reg 2, reg 0): the mean, and a quarter.
    op(&mut bytes, &[OP_INTV, 0, OP_PUTV, 36]);
    // reg 4 = -reg 3, shifted right 2: a negated deficit, a quarter of it, and 3/8 for the shift.
    op(&mut bytes, &[OP_NEGV, OP_SHRV, 2, OP_PUTV, 48]);
    op(
        &mut bytes,
        &[OP_COLOR, 10, OP_POLYZ, 4, 0, 24, 36, 48, OP_RETURN],
    );

    let ir = decode(&bytes, "FLOORS").expect("decode floors");
    let bias: Vec<f32> = ir.vertices.iter().map(|v| v.floor_bias).collect();
    assert_eq!(bias, [1.0, 1.25, 1.375, 0.5 + (-0.875 / 4.0 + 0.375)]);
}

/// The `OP_IPG` cube's corners 0..3 carry the loader's half-unit floor and corners 4..7, which
/// `PLAYONE` stores as their negations, the negated one; each with the origin's half unit.
#[test]
fn test_floor_bias_of_cube_corners_follows_their_negation() {
    let mut bytes = make_sod_header(50, 0, 0, 0);
    for w in [OP_IPG, 0, 10, 20, 30, 0, OP_COLOR, 10, OP_POLYZ, 8] {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
    for reg in 0..8u16 {
        bytes.extend_from_slice(&(reg * 12).to_le_bytes());
    }
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());

    let ir = decode(&bytes, "CUBE_FLOORS").expect("decode cube");
    let bias: Vec<f32> = ir.vertices.iter().map(|v| v.floor_bias).collect();
    assert_eq!(bias, [1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn test_sod_normal_computation_fallback() {
    // Collinear points
    let collinear = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
    let norm = compute_polygon_normal(&collinear);
    assert_eq!(norm, [0.0, 1.0, 0.0]);

    // Less than 3 points
    let empty: Vec<[f32; 3]> = vec![];
    assert_eq!(compute_polygon_normal(&empty), [0.0, 1.0, 0.0]);
}

#[test]
fn test_tap_resolves_anchor_points_into_non_degenerate_polygon() {
    let table = anchors();
    let ir = decode_with_anchors(&tap_bytes(), "TAP_MODEL", &table).expect("TAP resolves");

    assert_eq!(ir.vertices.len(), 3);
    let vertices: Vec<[f32; 3]> = ir.vertices.iter().map(|v| v.position).collect();
    // Anchors are island metres, whatever the header's scale (index 1 = 0.5 m/unit): a tapped
    // point lands on its anchor, mapped through [-x, -y, z].
    assert_eq!(vertices[0], [-100.0, 0.0, 200.0]);
    assert_eq!(vertices[1], [-300.0, 500.0, 400.0]);
    assert_eq!(vertices[2], [-500.0, 0.0, 600.0]);

    let area = cross(vertices[0], vertices[1], vertices[2]);
    assert!(
        area[0].abs() + area[1].abs() + area[2].abs() > 1.0,
        "TAP polygon must have non-zero area, got {area:?}"
    );
}

#[test]
fn test_tap_variable_operand_width_preserves_following_opcodes() {
    let table = anchors();
    let ir = decode_with_anchors(&tap_bytes(), "TAP_MODEL", &table).expect("decode TAP model");
    assert_eq!(ir.vertices.len(), 3);
    assert_eq!(ir.indices.len(), 3);
    assert_eq!(
        ir.vertices[0].palette_index, 40,
        "OP_COLOR after the three anchor words must be decoded"
    );
}

/// `CTRY.ALL` shape `0x0402`'s stream (scale 6), with a header lift added: two tapped ridge
/// anchors and a third point dropped 2 x 4928 units below the second.
#[test]
fn test_tap_points_land_on_their_anchors_in_island_metres() {
    let table = [
        AnchorPoint {
            x: 1216,
            y: 0,
            z: 3296,
        },
        AnchorPoint {
            x: 1648,
            y: -155,
            z: 3312,
        },
    ];
    let mut bytes = make_sod_header(0x3971, 128, 6, 0);
    for word in [
        OP_TAP, 0, 2, 0, 28, // anchors 0 and 1 into registers 0 and 1
        OP_VECTORS, 1, 0x17F4, 0, 0xECC0, 0, // register 511 = (0, -4928, 0)
        OP_GETV, 0x17F4, OP_SHLV, 1, OP_PUTV, 0x17E8, // register 510 = 2 x register 511
        OP_GETV, 0x0C, OP_SUBV, 0x17E8, OP_PUTV,
        0x18, // register 2 = register 1 - register 510
        OP_COLOR, 0xC2, OP_POLYZ, 3, 0, 0x0C, 0x18, OP_RETURN,
    ] {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    let ir = decode_with_anchors(&bytes, "0402", &table).expect("decode");
    let mut corners: Vec<[f32; 3]> = ir.vertices.iter().map(|v| v.position).collect();
    corners.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    corners.dedup();
    // A vertical face: two corners on the anchors, the third 1 m above sea level below the
    // 155 m ridge anchor.
    assert_eq!(
        corners,
        vec![
            [-1648.0, 1.0, 3312.0],
            [-1648.0, 155.0, 3312.0],
            [-1216.0, 0.0, 3296.0],
        ]
    );
}

/// A scale index with no unit (past 128 the factor is zero) cannot place anchor metres.
#[test]
fn test_tap_in_a_shape_without_a_unit_is_malformed() {
    let table = [AnchorPoint { x: 1, y: 0, z: 1 }];
    let mut bytes = make_sod_header(0, 0, 200, 0);
    for word in [OP_TAP, 0, 1, 0, OP_RETURN] {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    assert!(matches!(
        decode_with_anchors(&bytes, "NOUNIT", &table),
        Err(SodError::MalformedOpcode { opcode: OP_TAP, .. })
    ));
}

#[test]
fn test_tap_without_anchor_table_is_a_distinct_error() {
    let bytes = tap_bytes();
    assert_eq!(
        decode(&bytes, "TAP"),
        Err(SodError::MissingAnchors {
            opcode: OP_TAP,
            offset: 10,
        })
    );

    let ir = decode_sod(&bytes, "TAP", None, DecodeMode::Lenient).expect("lenient stop");
    assert!(ir.vertices.is_empty());
    assert_eq!(
        ir.decode().and_then(|record| record.stop),
        Some(SodStop {
            offset: 10,
            opcode: OP_TAP,
            reason: SodStopReason::MissingAnchors,
        })
    );
}

#[test]
fn test_lenient_decode_reports_stop_and_keeps_geometry() {
    let bytes = stop_after_header();

    assert_eq!(
        decode(&bytes, "STOPPED"),
        Err(SodError::InvalidOpcode {
            opcode: 0x0FFF,
            offset: 10,
        })
    );

    let ir = decode_sod(&bytes, "STOPPED", None, DecodeMode::Lenient).expect("lenient decode");
    let record = ir.decode().expect("lenient decode keeps its record");
    assert_eq!(record.header.bounding_size, 0);
    assert!(ir.vertices.is_empty());
    assert_eq!(
        record.stop,
        Some(SodStop {
            offset: 10,
            opcode: 0x0FFF,
            reason: SodStopReason::UnknownOpcode,
        })
    );
    assert_eq!(ir.name, "STOPPED");
}

fn line_dot_bytes(ops: &[(u16, u16)]) -> Vec<u8> {
    let mut bytes = make_sod_header(100, 0, 0, 0); // scale 1.0
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    for coordinate in [0i16, 0, 0, -100, 0, 0] {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    for (op, operand) in ops {
        bytes.extend_from_slice(&op.to_le_bytes());
        bytes.extend_from_slice(&operand.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
    bytes
}

#[test]
fn test_moveto_zlineto_emits_a_screen_line_quad_in_line_colour() {
    let bytes = line_dot_bytes(&[
        (OP_COLOR, 7),
        (OP_LINECOL, 33),
        (OP_MOVETO, 0),
        (OP_ZLINETO, 12),
    ]);
    let ir = decode(&bytes, "LINES").expect("decode lines");
    // One quad wound both ways: four triangles over four corners, two at each endpoint.
    assert_eq!(ir.indices.len(), 4 * 3);
    assert_eq!(ir.vertices.len(), 4);
    let (a, b) = ([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let mut sides = Vec::new();
    for v in &ir.vertices {
        assert_eq!(v.palette_index, 33);
        assert_ne!(v.flags & VERTEX_FLAG_LINE, 0);
        // No width in the world: each corner is its endpoint, its normal the way to the other.
        let (at, other) = if v.flags & VERTEX_FLAG_LINE_END == 0 {
            (a, b)
        } else {
            (b, a)
        };
        for axis in 0..3 {
            assert!((v.position[axis] - at[axis]).abs() < 1e-3, "{v:?}");
            let to_other = other[axis] - at[axis];
            assert!((v.normal[axis] - to_other).abs() < 1e-3, "{v:?}");
        }
        sides.push(v.flags & (VERTEX_FLAG_LINE_END | VERTEX_FLAG_LINE_SIDE));
    }
    sides.sort_unstable();
    assert_eq!(
        sides,
        [
            0,
            VERTEX_FLAG_LINE_SIDE,
            VERTEX_FLAG_LINE_END,
            VERTEX_FLAG_LINE_END | VERTEX_FLAG_LINE_SIDE
        ]
    );
    // Each winding names every corner, so one of the two survives back-face culling.
    let (forward, backward) = ir.indices.split_at(6);
    let wound = |tris: &[u32]| {
        let mut corners = tris.to_vec();
        corners.sort_unstable();
        corners.dedup();
        corners.len()
    };
    assert_eq!((wound(forward), wound(backward)), (4, 4));
}

#[test]
fn test_zero_length_line_emits_nothing_and_dot_emits_one_point_line() {
    let bytes = line_dot_bytes(&[(OP_MOVETO, 12), (OP_ZLINETO, 12), (OP_DOT, 12)]);
    let ir = decode(&bytes, "DOT").expect("decode dot");
    // One line quad (two windings) for the dot, none for the zero-length line.
    assert_eq!(ir.indices.len(), 12);
    assert_eq!(ir.vertices.len(), 4);
    let at = ir.vertices[0].position;
    assert!(ir.vertices.iter().all(|v| {
        v.flags & VERTEX_FLAG_LINE != 0
            && v.position.iter().zip(at).all(|(a, b)| (a - b).abs() < 1e-9)
            && v.normal.iter().all(|c| c.abs() < 1e-9)
    }));
}

/// A pen line's two ends and a dot take their registers' corners on the tape.
#[test]
fn test_pen_lines_and_dots_keep_their_registers_tape_corners() {
    let bytes = line_dot_bytes(&[(OP_MOVETO, 0), (OP_ZLINETO, 12), (OP_DOT, 12)]);
    let ir = decode(&bytes, "PEN").expect("decode pen");
    let corners = |tape_x: i16| {
        ir.register_tape.corners(&crate::contracts::DrawWords {
            matrix: [[32767, 0, 0], [0, 32767, 0], [0, 0, 32767]],
            shift: 0,
            origin: [tape_x, 0, 0],
        })
    };
    let points = corners(0);
    // Each vertex's tape point is its register's: 0 for the first end, near -50 for the other.
    let xs: Vec<i16> = ir
        .register_corners
        .iter()
        .map(|&corner| points[corner as usize][0])
        .collect();
    assert_eq!(xs.len(), ir.vertices.len(), "{:?}", ir.register_corners);
    for (vertex, x) in ir.vertices.iter().zip(xs) {
        let far = vertex.position[0].abs() > 1.0;
        assert_eq!(x != 0, far, "{vertex:?} {x}");
    }
}

#[test]
fn test_op_specs_list_each_opcode_once_and_handled_exactly_where_dispatch_is() {
    let opcodes: Vec<u16> = OP_SPECS.iter().map(|spec| spec.opcode).collect();
    assert!(
        opcodes.is_sorted_by(|a, b| a < b),
        "OP_SPECS is in strictly ascending opcode order, so each opcode appears once"
    );
    let mut mnemonics: Vec<&str> = OP_SPECS.iter().map(|spec| spec.mnemonic).collect();
    mnemonics.sort_unstable();
    mnemonics.dedup();
    assert_eq!(mnemonics.len(), OP_SPECS.len(), "mnemonics are unique");
    // Dispatch pins the handled entries below; nothing pins the unhandled ones, so the total
    // does. Implementing an opcode keeps it.
    assert_eq!(
        OP_SPECS.len(),
        75,
        "an entry was added or removed; update this count with it"
    );
    for spec in OP_SPECS.iter().filter(|spec| !spec.handled) {
        assert_eq!(
            spec.opcode % 9,
            0,
            "{} is not a dispatched opcode",
            spec.mnemonic
        );
        assert_ne!(
            spec.operands,
            Operands::Handler,
            "OP_{} has no handler to read it",
            spec.mnemonic
        );
    }
    // `dispatch` handles an opcode exactly when a strict decode does not reject it as
    // unknown; every such opcode needs a handled entry, and no other opcode has one.
    for opcode in 0..=0x0FFFu16 {
        let mut bytes = make_sod_header(0, 0, 0, 0);
        bytes.extend_from_slice(&opcode.to_le_bytes());
        bytes.extend_from_slice(&[0u8; 16]);
        bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
        let dispatched = decode(&bytes, "COVERAGE").map(|_| ())
            != Err(SodError::InvalidOpcode { opcode, offset: 10 });
        assert_eq!(
            op_spec(opcode).is_some_and(|spec| spec.handled),
            dispatched,
            "0x{opcode:04X}: dispatch {} it, OP_SPECS disagrees",
            if dispatched { "handles" } else { "rejects" },
        );
    }
}

#[test]
fn test_op_specs_widths_are_what_the_walk_consumes() {
    // Each fixed-width opcode, run (or, unhandled, stepped over by a census walk) before a
    // RETURN: it consumes exactly its table width, and the RETURN follows it.
    for spec in OP_SPECS {
        let (operands, consumed) = match spec.operands {
            Operands::Words(n) => (vec![0u16; usize::from(n)], usize::from(n)),
            Operands::Counted { fixed, count_word } => {
                let mut words = vec![0u16; usize::from(fixed)];
                words[usize::from(count_word)] = 2;
                words.extend([0, 0]);
                let consumed = words.len();
                (words, consumed)
            }
            Operands::Handler => continue,
        };
        let mut bytes = make_sod_header(0, 0, 0, 0);
        bytes.extend_from_slice(&spec.opcode.to_le_bytes());
        for word in &operands {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
        let mut steps = Vec::new();
        run_vm(
            &bytes,
            Policy::Census,
            None,
            ShadeLight::WORLD_0X2D,
            AngleBank::REST,
            Some(&mut steps),
        )
        .unwrap_or_else(|e| panic!("OP_{}: {e}", spec.mnemonic));
        let walked: Vec<(usize, u16, usize)> = steps
            .iter()
            .map(|step| (step.offset, step.opcode, step.operands.len()))
            .collect();
        assert_eq!(
            walked,
            [
                (10, spec.opcode, consumed),
                (12 + 2 * consumed, OP_RETURN, 0)
            ],
            "OP_{} consumes a width other than its OP_SPECS entry",
            spec.mnemonic
        );
    }
}

#[test]
fn test_census_steps_over_patch3_2d_widths_and_stops_at_letter() {
    // `BLOKADD2D` and `CIRCLESL` take three words in the Patch #3 handlers (`patch3.md`
    // § 4.1); `LETTER` dispatches to `int3`, so it has no width and ends the walk.
    let mut bytes = make_sod_header(0, 0, 0, 0);
    for (opcode, words) in [(0x03A8u16, 3), (0x03BA, 3)] {
        bytes.extend_from_slice(&opcode.to_le_bytes());
        for _ in 0..words {
            bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
        }
    }
    let letter_at = bytes.len();
    bytes.extend_from_slice(&0x034Eu16.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 4]);
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
    let ir = decode_sod(&bytes, "CENSUS", None, DecodeMode::Census).expect("census decode");
    let record = ir.decode().expect("a record");
    let stepped: Vec<u16> = record.stepped_over.iter().map(|s| s.opcode).collect();
    assert_eq!(stepped, [0x03A8, 0x03BA], "operand words read as opcodes");
    let stop = record.stop.expect("LETTER has no width");
    assert_eq!((stop.opcode, stop.offset), (0x034E, letter_at));
    assert_eq!(stop.reason, SodStopReason::UnknownOpcode);
}

/// A header and five non-coplanar points in registers 0..=4, for the `OP_SORT` tests.
fn sort_prelude() -> Vec<u8> {
    let mut bytes = make_sod_header(100, 0, 0, 0);
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&5u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    for p in [
        [0i16, 0, 0],
        [10, 0, 0],
        [0, 10, 0],
        [0, 0, 10],
        [10, 10, 10],
    ] {
        for c in p {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    bytes
}

/// `COLOR colour; POLYZ 3 regs; RETURN`: 16 bytes.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "test helper: register offsets are small"
)]
fn sort_branch(bytes: &mut Vec<u8>, colour: u16, regs: [u16; 3]) {
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&colour.to_le_bytes());
    bytes.extend_from_slice(&OP_POLYZ.to_le_bytes());
    bytes.extend_from_slice(&3u16.to_le_bytes());
    for r in regs {
        bytes.extend_from_slice(&(r * 12).to_le_bytes());
    }
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
}

#[test]
fn test_sort_runs_both_branches_and_the_continuation() {
    // `SORT first second _` at `op`: the inline branch runs to its RETURN, then the branch at
    // `op + 4 + second`, then the stream continues at `op + 2 + first` (FreeFlight `siobj.cpp`).
    let mut bytes = sort_prelude();
    let op = bytes.len();
    bytes.extend_from_slice(&OP_SORT.to_le_bytes());
    bytes.extend_from_slice(&38u16.to_le_bytes()); // op + 2 + 38 = op + 40
    bytes.extend_from_slice(&20u16.to_le_bytes()); // op + 4 + 20 = op + 24
    bytes.extend_from_slice(&0u16.to_le_bytes());
    sort_branch(&mut bytes, 5, [0, 1, 2]); // op + 8
    sort_branch(&mut bytes, 9, [0, 1, 3]); // op + 24
    sort_branch(&mut bytes, 7, [0, 2, 4]); // op + 40
    let last_return = bytes.len() - 2;

    let ir = decode(&bytes, "SORT").expect("decode sort");
    let mut colours: Vec<u8> = ir.vertices.iter().map(|v| v.palette_index).collect();
    colours.sort_unstable();
    colours.dedup();
    assert_eq!(colours, vec![5, 7, 9]);
    assert_eq!(ir.indices.len(), 9);
    assert_eq!(ir.decode().expect("record").returned_at, Some(last_return));
    assert_eq!(op + 54, last_return);
}

#[test]
fn test_sort_with_a_backward_target_ends_at_the_first_return() {
    let mut bytes = sort_prelude();
    let op = bytes.len();
    bytes.extend_from_slice(&OP_SORT.to_le_bytes());
    bytes.extend_from_slice(&38u16.to_le_bytes());
    bytes.extend_from_slice(&0xFFF0u16.to_le_bytes()); // second branch far outside the chunk
    bytes.extend_from_slice(&0u16.to_le_bytes());
    sort_branch(&mut bytes, 5, [0, 1, 2]);
    sort_branch(&mut bytes, 9, [0, 1, 3]);
    sort_branch(&mut bytes, 7, [0, 2, 4]);

    let ir = decode(&bytes, "SORT-BAD").expect("decode malformed sort");
    assert_eq!(ir.indices.len(), 3);
    assert_eq!(ir.decode().expect("record").returned_at, Some(op + 22));
}

/// `SHADE16` colours a polygon from its ramp base and the shade of the normal it names.
#[test]
fn test_shade16_picks_the_ramp_entry_from_the_normal() {
    // `SHADES 0 2 (0,32767,0) (0,-32767,0)`, then `SHADE16 norm base; POLYZ` per polygon, under
    // the world light `(99, 32766, -17)`, which lights the second normal.
    // `PLAYONE` 0xA550: colour = base + max(0, (s >> 2) >> 8 [- 2 when base is 0x10]).
    let mut bytes = sort_prelude();
    bytes.extend_from_slice(&0x0156u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    for n in [[0i16, 32767, 0], [0, -32767, 0]] {
        for c in n {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    for (norm, base, regs) in [
        (0u16, 0x30u16, [0u16, 1, 2]),
        (2, 0x10, [0, 1, 3]),
        (2, 0x30, [0, 2, 4]),
    ] {
        bytes.extend_from_slice(&0x02B5u16.to_le_bytes());
        bytes.extend_from_slice(&norm.to_le_bytes());
        bytes.extend_from_slice(&base.to_le_bytes());
        bytes.extend_from_slice(&OP_POLYZ.to_le_bytes());
        bytes.extend_from_slice(&3u16.to_le_bytes());
        for r in regs {
            bytes.extend_from_slice(&(r * 12).to_le_bytes());
        }
    }
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
    let ir = decode(&bytes, "SHADE16").expect("decode shade16");
    let colours: Vec<u8> = ir
        .indices
        .chunks(3)
        .map(|t| ir.vertices[t[0] as usize].palette_index)
        .collect();
    // Unlit face: base. Lit face: 0x10 + 13 = 29 (the -2 adjustment), 0x30 + 15 = 63.
    assert_eq!(colours, vec![0x30, 29, 63]);
}

/// `GVPOLY16` takes its ramp base from the word after its registers, not the running colour.
#[test]
fn test_gvpoly16_takes_its_ramp_from_the_word_after_the_registers() {
    use crate::sod::vm::OP_GVPOLY16;
    // `SHADES 0 2 (0,32767,0) (0,-32767,0)`, `COLOR 7`, then `GVPOLY16 3 regs, 0x3003, 3 shade
    // offsets`. The word after the registers is `(ramp_base << 8) | count`, so the polygon is
    // painted on the grey ramp (0x30 + 15 for a fully lit vertex), not the running colour 7.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[0x0156, 0, 2]);
    for n in [[0i16, 32767, 0], [0, -32767, 0]] {
        for c in n {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    push_words(&mut bytes, &[OP_COLOR, 7, OP_GVPOLY16, 3, 0, 12, 24]);
    push_words(&mut bytes, &[0x3003, 2, 2, 2, OP_RETURN]);
    let ir = decode(&bytes, "GVPOLY16").expect("decode gvpoly16");
    assert_eq!(ir.vertices[0].palette_index, 63);
}

/// `SHADES 0 1 (0,32767,0)`, then `SHADE16 0 0x30; POLYZ`: one upward normal on the grey ramp.
fn shade16_up_normal() -> Vec<u8> {
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[0x0156, 0, 1, 0, 32767, 0]);
    push_words(
        &mut bytes,
        &[0x02B5, 0, 0x30, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
    );
    bytes
}

/// `SHADES` shades against the light passed to the decode, not a constant.
#[test]
fn test_shades_dots_the_normal_with_the_light_it_is_given() {
    use crate::sod::{DecodeMode, ShadeLight, decode_sod_lit};
    let bytes = shade16_up_normal();
    let colour = |light| {
        let ir =
            decode_sod_lit(&bytes, "LIGHT", None, DecodeMode::Strict, light).expect("decode lit");
        ir.vertices[0].palette_index
    };
    // `s = -((N . L) >> 16)`: the world light points along +Y like the normal, so `s` is
    // negative and the face stays at its base; a light along -Y gives `s = 0x3FFF`, and the
    // 16-level ramp step `(s >> 2) >> 8` is 15.
    assert_eq!(colour(ShadeLight::default()), 0x30);
    assert_eq!(colour(ShadeLight::WORLD_0X2D), 0x30);
    assert_eq!(colour(ShadeLight([0, -32767, 0])), 0x30 + 15);
}

/// Film variable 13 = `0x2D` gives the world light observed on both films.
#[test]
fn test_world_light_for_film_variable_13() {
    use crate::sod::ShadeLight;
    // Both films set variable 13 to 0x2D; that value's light is the one observed.
    assert_eq!(ShadeLight::world(0x2D), ShadeLight([99, 32766, -17]));
}

/// `GVPOLY16` gives each vertex its own ramp index for the renderer to interpolate.
#[test]
fn test_gvpoly16_gives_each_vertex_its_own_ramp_index() {
    use crate::sod::vm::OP_GVPOLY16;
    // As above, but the first vertex takes the unlit normal: its index is the ramp base and
    // the other two are fully lit, for the renderer to interpolate between.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[0x0156, 0, 2]);
    for n in [[0i16, 32767, 0], [0, -32767, 0]] {
        for c in n {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    push_words(&mut bytes, &[OP_GVPOLY16, 3, 0, 12, 24]);
    push_words(&mut bytes, &[0x3003, 0, 2, 2, OP_RETURN]);
    let ir = decode(&bytes, "GVPOLY16-VERTEX").expect("decode gvpoly16");
    let corners: Vec<u8> = ir.indices[..3]
        .iter()
        .map(|&i| ir.vertices[i as usize].palette_index)
        .collect();
    assert_eq!(corners, vec![0x30, 63, 63]);
}

/// A Gouraud polygon's flat colour, for when `PLAYONE` clips it, comes from its first corner
/// alone: `base + (max(s, 0) >> 11)` for `GVPOLY16` (half its Gouraud level), the base for
/// `GVPOLY`.
#[test]
fn a_clipped_gouraud_polygons_colour_is_its_first_corners() {
    use crate::sod::vm::{OP_GVPOLY, OP_GVPOLY16};
    let flat_of = |opcode: u16, first_shade_offset: u16| {
        let mut bytes = sort_prelude();
        push_words(&mut bytes, &[0x0156, 0, 2]);
        // Offset 0 names a shade word below zero, offset 2 the word 0x3FFF.
        for n in [[0i16, 32767, 0], [0, -32767, 0]] {
            for c in n {
                bytes.extend_from_slice(&c.to_le_bytes());
            }
        }
        push_words(&mut bytes, &[opcode, 3, 0, 12, 24]);
        push_words(&mut bytes, &[0x3003, first_shade_offset, 2, 2, OP_RETURN]);
        let ir = decode(&bytes, "GVPOLY-FLAT").expect("decode gvpoly");
        let [polygon] = ir.gouraud.as_slice() else {
            panic!("one Gouraud polygon, got {:?}", ir.gouraud);
        };
        polygon.flat
    };
    assert_eq!(flat_of(OP_GVPOLY16, 2), Some(0x30 + 7));
    assert_eq!(flat_of(OP_GVPOLY16, 0), Some(0x30));
    assert_eq!(flat_of(OP_GVPOLY, 2), Some(0x30));
    assert_eq!(flat_of(OP_GVPOLY, 0), Some(0x30));
}

/// A Gouraud polygon keeps each vertex's 8.8 shade in the shape's side table: the index in
/// the high byte, the fraction of the halved shade word in the low one, and no fraction where
/// the level clamps at 0.
#[test]
fn test_gvpoly16_keeps_each_vertex_shade_with_its_fraction() {
    use crate::sod::vm::OP_GVPOLY16;
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[0x0156, 0, 2]);
    for n in [[0i16, 32767, 0], [0, -32767, 0]] {
        for c in n {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    push_words(&mut bytes, &[OP_GVPOLY16, 3, 0, 12, 24]);
    push_words(&mut bytes, &[0x3003, 0, 2, 2, OP_RETURN]);
    let ir = decode(&bytes, "GVPOLY16-SHADE").expect("decode gvpoly16");
    let [polygon] = ir.gouraud.as_slice() else {
        panic!("one Gouraud polygon, got {:?}", ir.gouraud);
    };
    assert_eq!(polygon.corners, ir.indices[..3].to_vec());
    assert_eq!(polygon.indices, 0..3);
    // The lit vertices' shade word, halved for GVPOLY16 and again by `sar ax, 1`, is 0x0FFF:
    // level 15 (index 0x30 + 15) with fraction 0xFF. The unlit vertex's level is negative,
    // clamped to the base with no fraction.
    assert_eq!(polygon.values, vec![0x3000, 0x3FFF, 0x3FFF]);
    for (&corner, &value) in polygon.corners.iter().zip(&polygon.values) {
        assert_eq!(
            ir.vertices[corner as usize].palette_index,
            value.to_be_bytes()[0]
        );
    }
}

/// The polygon of [`test_gvpoly16_keeps_each_vertex_shade_with_its_fraction`] as a `GVPOLY`
/// on ramp `base`: its 8.8 values.
fn gvpoly_values(base: u16) -> Vec<u16> {
    use crate::sod::vm::OP_GVPOLY;
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[0x0156, 0, 2]);
    for n in [[0i16, 32767, 0], [0, -32767, 0]] {
        for c in n {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    push_words(&mut bytes, &[OP_GVPOLY, 3, 0, 12, 24]);
    push_words(&mut bytes, &[(base << 8) | 3, 0, 2, 2, OP_RETURN]);
    let ir = decode(&bytes, "GVPOLY-SHADE").expect("decode gvpoly");
    let [polygon] = ir.gouraud.as_slice() else {
        panic!("one Gouraud polygon, got {:?}", ir.gouraud);
    };
    polygon.values.clone()
}

/// A `GVPOLY` keeps its whole shade word, so its lit vertices reach twice `GVPOLY16`'s
/// level: `s >> 1` is 0x1FFF, level 31 with fraction 0xFF.
#[test]
fn test_gvpoly_keeps_each_vertex_shade_with_its_fraction() {
    assert_eq!(gvpoly_values(0x30), vec![0x3000, 0x4FFF, 0x4FFF]);
}

/// On the red ramp (base 0x10) a vertex takes no two-step adjustment, which only the
/// `SHADE*` colours make (`0x99E5..0x99F3`): the lit level is 31 as on any other ramp.
#[test]
fn test_gvpoly_on_the_red_ramp_takes_no_adjustment() {
    assert_eq!(gvpoly_values(0x10), vec![0x1000, 0x2FFF, 0x2FFF]);
}

/// `SHADES` with `normals` written from slot 0, then a `GVPOLY16` triangle whose corners read
/// the shade words at byte offsets `offsets`, optionally under `PUSHRELMAT; ROTZ 0x14`: the
/// Gouraud polygon's normals as `bank` decodes them.
fn gvpoly_normals(
    normals: &[[i16; 3]],
    offsets: [u16; 3],
    rotz: bool,
    bank: AngleBank,
) -> Vec<[f32; 3]> {
    use crate::sod::vm::OP_GVPOLY16;
    use crate::sod::{OP_PUSHRELMAT, OP_ROTZ};
    let mut bytes = sort_prelude();
    if rotz {
        push_words(&mut bytes, &[OP_PUSHRELMAT, OP_ROTZ, 0x14]);
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a test writes a few normals"
    )]
    push_words(&mut bytes, &[0x0156, 0, normals.len() as u16]);
    for c in normals.iter().flatten() {
        bytes.extend_from_slice(&c.to_le_bytes());
    }
    push_words(&mut bytes, &[OP_GVPOLY16, 3, 0, 12, 24, 0x3003]);
    push_words(&mut bytes, &offsets);
    push_words(&mut bytes, &[OP_RETURN]);
    let ir = decode_posed(&bytes, bank);
    let [polygon] = ir.gouraud.as_slice() else {
        panic!("one Gouraud polygon, got {:?}", ir.gouraud);
    };
    polygon.normals.clone()
}

/// Each Gouraud corner keeps the `SHADES` normal its shade word was lit by, turned into the
/// model frame as a vertex is, `(-x, -y, z)`, and of unit length; a slot no `SHADES` wrote
/// gives zero.
#[test]
fn test_gvpoly_keeps_each_vertex_shades_normal() {
    let normals = gvpoly_normals(
        &[[0, 32767, 0], [16000, 0, 0]],
        [0, 2, 8],
        false,
        AngleBank::REST,
    );
    assert_eq!(normals, vec![[0.0, -1.0, 0.0], [-1.0, 0.0, 0.0], [0.0; 3]]);
}

/// A corner's normal turns with its part: under a quarter turn of `ROTZ` the raw +x normal
/// goes where a raw +x vertex goes (`test_rotz_turns_the_parts_loaded_inside_its_relmat_scope`).
#[test]
fn test_gvpoly_normals_turn_with_their_part() {
    let normals = gvpoly_normals(&[[32767, 0, 0]], [0, 0, 0], true, bank_with(0x14, 0x4000));
    for n in normals {
        let expected = [0.0f32, -1.0, 0.0];
        assert!(
            n.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-4),
            "{n:?}"
        );
    }
}

/// A flat polygon and a two-vertex `GVPOLY` (a line) leave the side table empty.
#[test]
fn test_flat_polygons_and_gouraud_lines_have_no_gouraud_entry() {
    use crate::sod::vm::OP_GVPOLY16;
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_COLOR, 7, OP_POLYZ, 3, 0, 12, 24]);
    push_words(
        &mut bytes,
        &[OP_GVPOLY16, 2, 0, 12, 0x3002, 0, 0, OP_RETURN],
    );
    let ir = decode(&bytes, "FLAT").expect("decode flat");
    assert!(!ir.indices.is_empty());
    assert!(ir.gouraud.is_empty());
}

fn push_words(bytes: &mut Vec<u8>, words: &[u16]) {
    for w in words {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
}

#[test]
fn test_gosub_runs_the_subroutine_then_resumes_after_the_call() {
    use crate::sod::vm::OP_GOSUB;
    // GOSUB's target is the operand word's address plus the byte offset; RETURN resumes after
    // the operand. Main (20 bytes): GOSUB, COLOR 7, POLYZ 3, RETURN. Subroutine at op + 20.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_GOSUB, 18]);
    push_words(
        &mut bytes,
        &[OP_COLOR, 7, OP_POLYZ, 3, 0, 24 * 5, 48, OP_RETURN],
    );
    sort_branch(&mut bytes, 5, [0, 1, 2]);

    let ir = decode(&bytes, "GOSUB").expect("decode gosub");
    let colours: Vec<u8> = ir.vertices.iter().map(|v| v.palette_index).collect();
    assert!(colours.contains(&5), "the subroutine polygon is drawn");
    assert!(colours.contains(&7), "the caller resumes after the call");
    assert_eq!(ir.indices.len(), 6);
}

#[test]
fn test_centre_stack_offsets_vertices_until_popped() {
    use crate::sod::vm::{OP_MOVECENTRE, OP_POPCENTRE, OP_PUSHCENTRE};
    // Register 3 is (0, 0, 10): polygons between MOVECENTRE and POPCENTRE sit 10 units
    // further along Z, the one after POPCENTRE is back at the origin.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_PUSHCENTRE, OP_MOVECENTRE, 36]);
    push_words(&mut bytes, &[OP_COLOR, 5, OP_POLYZ, 3, 0, 12, 24]);
    push_words(&mut bytes, &[OP_POPCENTRE]);
    push_words(
        &mut bytes,
        &[OP_COLOR, 9, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
    );

    let ir = decode(&bytes, "CENTRE").expect("decode centre");
    let z_of = |colour: u8| -> Vec<f32> {
        ir.vertices
            .iter()
            .filter(|v| v.palette_index == colour)
            .map(|v| v.position[2])
            .collect()
    };
    assert!(z_of(5).iter().all(|z| *z >= 10.0), "{:?}", z_of(5));
    assert!(z_of(9).iter().all(|z| *z <= 0.0), "{:?}", z_of(9));
}

#[test]
fn test_sort_in_a_subroutine_called_twice_runs_every_branch_each_time() {
    use crate::sod::vm::OP_GOSUB;
    // Main at p: GOSUB +8 (-> p + 10), GOSUB +4 (-> p + 10), RETURN; the subroutine at p + 10
    // is the three-branch SORT of `test_sort_runs_both_branches_and_the_continuation`.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_GOSUB, 8, OP_GOSUB, 4, OP_RETURN]);
    push_words(&mut bytes, &[OP_SORT, 38, 20, 0]);
    sort_branch(&mut bytes, 5, [0, 1, 2]);
    sort_branch(&mut bytes, 9, [0, 1, 3]);
    sort_branch(&mut bytes, 7, [0, 2, 4]);

    let ir = decode(&bytes, "SORT-TWICE").expect("decode sort twice");
    assert_eq!(ir.indices.len(), 18, "two calls, three branches each");
}

/// Index count of the mesh nodes whose visibility is `vis`.
fn indices_with(ir: &SodModelIr, vis: VisibilityCondition) -> u32 {
    ir.nodes
        .iter()
        .filter(|n| n.visibility == vis)
        .map(|n| match n.kind {
            NodeKind::Mesh { index_count, .. } => index_count,
            _ => 0,
        })
        .sum()
}

/// The first facing gate among `ir`'s nodes, as `(point, normal)`.
fn facing_gate(ir: &SodModelIr) -> Option<([f32; 3], [f32; 3])> {
    ir.nodes.iter().find_map(|n| match n.visibility {
        VisibilityCondition::FacesEye { point, normal, .. } => Some((point, normal)),
        _ => None,
    })
}

/// A `GOSUB` inside an `IFVIS` section leaves the caller's gate in force after `RETURN`.
#[test]
fn test_return_from_a_subroutine_restores_the_callers_ifvis_scope() {
    use crate::sod::vm::{OP_GOSUB, OP_IFVIS, OP_REJ};
    // REJ sets facing flag 1 from registers (1, 0, 2); then p: IFVIS 1 over the 18 bytes
    // { GOSUB +18 (-> p + 24); COLOR 5; POLYZ A }, RETURN at p + 24 - 2; the subroutine
    // (COLOR 9; POLYZ B; RETURN) sits past the section, so B is ungated and A, drawn after
    // the call returns, is still gated.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_REJ, 1, 1, 12, 0, 24]);
    push_words(&mut bytes, &[OP_IFVIS, 1, 20, OP_GOSUB, 18]);
    push_words(
        &mut bytes,
        &[OP_COLOR, 5, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
    );
    sort_branch(&mut bytes, 9, [0, 1, 3]);

    let ir = decode(&bytes, "IFVIS-GOSUB").expect("decode ifvis gosub");
    let (point, normal) = facing_gate(&ir).expect("a facing gate");
    assert_eq!(
        indices_with(
            &ir,
            VisibilityCondition::FacesEye {
                point,
                normal,
                replay: Some(0)
            }
        ),
        3
    );
    assert_eq!(indices_with(&ir, VisibilityCondition::Always), 3);
}

/// An `OP_REJ` face becomes the `FacesEye` gate of the `IFVIS` section that names its flag.
#[test]
fn test_rej_face_gates_ifvis_by_the_cross_product_of_its_registers() {
    use crate::sod::vm::{OP_IFVIS, OP_REJ};
    // PLAYONE `0x9567`: the flag is the sign of ((r1 - r0) x (r2 - r0)) . (r0 - eye) for the
    // triple (r1, r0, r2), and IFVIS (`0x9BCC`) runs its section while the flag is set.
    // Registers 0, 1 and 2 are the origin, +X and +Y, so the normal is +Z through the origin.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_REJ, 4, 1, 12, 0, 24]);
    push_words(&mut bytes, &[OP_IFVIS, 4, 12, OP_POLYZ, 3, 0, 12, 24]);
    push_words(&mut bytes, &[OP_RETURN]);

    let ir = decode(&bytes, "REJ-IFVIS").expect("decode rej ifvis");
    let (point, normal) = facing_gate(&ir).expect("a facing gate");
    assert_eq!(point, [0.0, 0.0, 0.0]);
    assert!(
        normal[0] == 0.0 && normal[1] == 0.0 && normal[2] > 0.0,
        "{normal:?}"
    );
}

/// The bytes a forward `GOTO` at the end of an `IFVIS` section jumps over are its else branch,
/// drawn under the opposite facing gate.
#[test]
fn test_goto_ending_an_ifvis_section_opens_its_else_branch() {
    use crate::sod::vm::{OP_GOTO, OP_IFVIS, OP_REJ};
    // The assembler's `ifvis 1 … ifnot … ifend`: IFVIS 1 over 20 bytes { COLOR 5; POLYZ A;
    // GOTO +16 }, then the 14-byte else { COLOR 9; POLYZ B } the GOTO skips, then RETURN.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_REJ, 1, 1, 12, 0, 24]);
    push_words(&mut bytes, &[OP_IFVIS, 1, 20]);
    push_words(
        &mut bytes,
        &[OP_COLOR, 5, OP_POLYZ, 3, 0, 12, 24, OP_GOTO, 16],
    );
    push_words(
        &mut bytes,
        &[OP_COLOR, 9, OP_POLYZ, 3, 0, 24, 12, OP_RETURN],
    );

    let ir = decode(&bytes, "IFVIS-ELSE").expect("decode ifvis else");
    assert_eq!(indices_with(&ir, PLUS_Z), 3);
    assert_eq!(
        indices_with(
            &ir,
            VisibilityCondition::FacesEye {
                point: [0.0, 0.0, 0.0],
                normal: [0.0, 0.0, -100.0],
                // The else branch's gate is the `REJ` face's register verdict negated.
                replay: Some(1),
            }
        ),
        3
    );
    assert_eq!(indices_with(&ir, VisibilityCondition::Always), 0);
}

/// An `IFVIS` on a flag no `OP_REJ` in the shape set draws its section ungated.
#[test]
fn test_ifvis_on_a_flag_no_rej_set_is_ungated() {
    use crate::sod::vm::OP_IFVIS;
    // PLAYONE's flag table outlives a shape, so a flag this shape never set holds an unknown
    // value; the section is drawn.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_IFVIS, 1, 12, OP_POLYZ, 3, 0, 12, 24]);
    push_words(&mut bytes, &[OP_RETURN]);

    let ir = decode(&bytes, "IFVIS-UNSET").expect("decode unset ifvis");
    assert_eq!(facing_gate(&ir), None);
    assert_eq!(indices_with(&ir, VisibilityCondition::Always), 3);
}

/// The `+Z` facing gate `OP_REJ 1, 1, (1, 0, 2)` sets on the prelude's registers, decided by
/// the register tape's first verdict.
const PLUS_Z: VisibilityCondition = VisibilityCondition::FacesEye {
    point: [0.0, 0.0, 0.0],
    normal: [0.0, 0.0, 100.0],
    replay: Some(0),
};

/// An `IFVIS` section ends `size` bytes from its size word, so the polygon starting there
/// is drawn ungated.
#[test]
fn test_ifvis_section_ends_size_bytes_from_the_size_word() {
    use crate::sod::vm::{OP_IFVIS, OP_REJ};
    // PLAYONE `0x9BD7` skips with `add si, [es:si]`, `si` at the size word: size 12 covers
    // the 10-byte POLYZ A only, and POLYZ B, at the size word + 12, is ungated.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_REJ, 1, 1, 12, 0, 24]);
    push_words(&mut bytes, &[OP_IFVIS, 1, 12, OP_POLYZ, 3, 0, 12, 24]);
    push_words(&mut bytes, &[OP_POLYZ, 3, 0, 12, 36, OP_RETURN]);

    let ir = decode(&bytes, "IFVIS-END").expect("decode ifvis end");
    assert_eq!(indices_with(&ir, PLUS_Z), 3);
    assert_eq!(indices_with(&ir, VisibilityCondition::Always), 3);
}

/// `OP_BVIS` runs its section while the flag is clear: the face's gate turned away.
#[test]
fn test_bvis_gates_its_section_by_the_face_turned_away() {
    use crate::sod::vm::{OP_BVIS, OP_REJ};
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_REJ, 1, 1, 12, 0, 24]);
    push_words(
        &mut bytes,
        &[OP_BVIS, 1, 12, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
    );

    let ir = decode(&bytes, "BVIS").expect("decode bvis");
    assert_eq!(
        facing_gate(&ir),
        Some(([0.0, 0.0, 0.0], [0.0, 0.0, -100.0]))
    );
    assert_eq!(indices_with(&ir, VisibilityCondition::Always), 0);
}

/// `OP_REJVEC` takes its normal from two registers and its point from a third.
#[test]
fn test_rejvec_face_is_the_normal_e_minus_b_through_p() {
    use crate::sod::vm::{OP_IFVIS, OP_REJVEC};
    // PLAYONE `0x94D8`: the flag is the sign of (e - b) . (p - eye) for the triple (p, b, e).
    // Triple (4, 0, 3): p = register 4, normal = register 3 - register 0 = +Z * 10.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_REJVEC, 2, 1, 48, 0, 36]);
    push_words(
        &mut bytes,
        &[OP_IFVIS, 2, 12, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
    );

    let ir = decode(&bytes, "REJVEC").expect("decode rejvec");
    assert_eq!(
        facing_gate(&ir),
        Some(([-10.0, -10.0, 10.0], [0.0, 0.0, 10.0]))
    );
}

/// `OP_REJ2D` sets the same gate `OP_REJ` does for the same triple.
#[test]
fn test_rej2d_face_matches_rej_for_the_same_triple() {
    use crate::sod::vm::{OP_IFVIS, OP_REJ2D};
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_REJ2D, 1, 1, 12, 0, 24]);
    push_words(
        &mut bytes,
        &[OP_IFVIS, 1, 12, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
    );

    let ir = decode(&bytes, "REJ2D").expect("decode rej2d");
    // `REJ2D` keeps the plane: only `REJ`'s gates take a register verdict.
    let plane = VisibilityCondition::FacesEye {
        point: [0.0, 0.0, 0.0],
        normal: [0.0, 0.0, 100.0],
        replay: None,
    };
    assert_eq!(indices_with(&ir, plane), 3);
}

/// `OP_BZLT reg, val, size` gates its section by the register's depth; what follows it is
/// drawn at any depth.
#[test]
fn test_bzlt_gates_its_section_beyond_the_register_depth() {
    use crate::sod::vm::OP_BZLT;
    // PLAYONE `0x9BE5` skips `size` bytes from the size word while the register's depth is
    // at most `val`. Scale index 0 is 1 m per unit, so the threshold is 25 m at register 3.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_BZLT, 36, 25, 12, OP_POLYZ, 3, 0, 12, 24]);
    push_words(&mut bytes, &[OP_POLYZ, 3, 0, 12, 36, OP_RETURN]);

    let ir = decode(&bytes, "BZLT").expect("decode bzlt");
    let far = VisibilityCondition::BeyondDepth {
        point: [0.0, 0.0, 10.0],
        depth: 25.0,
    };
    assert_eq!(indices_with(&ir, far), 3);
    assert_eq!(indices_with(&ir, VisibilityCondition::Always), 3);
}

/// A section nested in another takes the inner gate; past its end the outer gate holds.
#[test]
fn test_leaving_a_nested_section_restores_the_outer_gate() {
    use crate::sod::vm::{OP_BZLT, OP_IFVIS, OP_REJ};
    // IFVIS 1 over { BZLT r3 25 over { POLYZ A }; POLYZ B }; POLYZ C.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_REJ, 1, 1, 12, 0, 24]);
    push_words(&mut bytes, &[OP_IFVIS, 1, 30]);
    push_words(&mut bytes, &[OP_BZLT, 36, 25, 12, OP_POLYZ, 3, 0, 12, 24]);
    push_words(&mut bytes, &[OP_POLYZ, 3, 0, 12, 36]);
    push_words(&mut bytes, &[OP_POLYZ, 3, 0, 24, 36, OP_RETURN]);

    let ir = decode(&bytes, "NESTED").expect("decode nested sections");
    let far = VisibilityCondition::BeyondDepth {
        point: [0.0, 0.0, 10.0],
        depth: 25.0,
    };
    assert_eq!(indices_with(&ir, far), 3, "A takes the inner gate");
    assert_eq!(indices_with(&ir, PLUS_Z), 3, "B takes the outer gate again");
    assert_eq!(
        indices_with(&ir, VisibilityCondition::Always),
        3,
        "C is ungated"
    );
}

#[test]
fn test_lenient_decode_keeps_geometry_before_a_branch_outside_the_stream() {
    use crate::sod::vm::OP_GOSUB;
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_COLOR, 5, OP_POLYZ, 3, 0, 12, 24]);
    let gosub_at = bytes.len();
    push_words(&mut bytes, &[OP_GOSUB, 0x4000, OP_RETURN]);

    let ir = decode_sod(&bytes, "BAD-GOSUB", None, DecodeMode::Lenient).expect("lenient decode");
    assert_eq!(ir.indices.len(), 3, "the polygon before the branch is kept");
    let stop = ir
        .decode()
        .expect("record")
        .stop
        .expect("a stop is reported");
    assert_eq!((stop.offset, stop.opcode), (gosub_at, OP_GOSUB));
    assert!(decode(&bytes, "BAD-GOSUB").is_err(), "strict still fails");
}

#[test]
fn test_lenient_decode_keeps_geometry_before_a_one_vertex_polygon() {
    use crate::sod::vm::OP_GVPOLY;
    // `PLAYONE`'s clipper loops on `CX - 1` vertices, so a count below two reads past the
    // stream; lenient and census decodes stop there and keep what came before.
    for (op, tail) in [
        (OP_POLYZ, vec![1u16, 0, OP_RETURN]),
        (OP_POLYZ, vec![0, OP_RETURN]),
        (OP_GVPOLY, vec![1, 0, 0x3001, 2, OP_RETURN]),
    ] {
        let mut bytes = sort_prelude();
        push_words(&mut bytes, &[OP_COLOR, 5, OP_POLYZ, 3, 0, 12, 24]);
        let bad_at = bytes.len();
        push_words(&mut bytes, &[op]);
        push_words(&mut bytes, &tail);

        let ir =
            decode_sod(&bytes, "ONE-VERTEX", None, DecodeMode::Lenient).expect("lenient decode");
        assert_eq!(ir.indices.len(), 3);
        let stop = ir
            .decode()
            .expect("record")
            .stop
            .expect("a stop is reported");
        assert_eq!(
            (stop.offset, stop.opcode, stop.reason),
            (bad_at, op, SodStopReason::MalformedPolygon)
        );
        assert!(matches!(
            decode(&bytes, "ONE-VERTEX"),
            Err(SodError::MalformedPolygon { .. })
        ));
    }
}

/// A two-vertex `POLYZ` is a line in the running colour, and the walk goes on past it.
#[test]
fn test_two_vertex_polyz_draws_a_line_and_does_not_stop_the_walk() {
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_COLOR, 5, OP_POLYZ, 2, 0, 12]);
    push_words(
        &mut bytes,
        &[OP_COLOR, 9, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
    );

    let ir = decode(&bytes, "TWO-VERTEX").expect("a two-vertex polygon decodes in strict mode");
    assert!(ir.decode().expect("record").stop.is_none());
    // One line quad wound both ways (four triangles), then the triangle after it.
    assert_eq!(ir.indices.len(), 4 * 3 + 3);
    assert_ne!(ir.vertices[0].flags & VERTEX_FLAG_LINE, 0);
    assert_eq!(ir.vertices[0].palette_index, 5);
    assert_eq!(ir.vertices.last().expect("vertex").palette_index, 9);
}

/// A two-vertex `GVPOLY16` is a line too; its operand words (`2 * count + 1`) are skipped.
#[test]
fn test_two_vertex_gvpoly16_draws_a_line_and_does_not_stop_the_walk() {
    use crate::sod::vm::OP_GVPOLY16;
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[0x0156, 0, 1, 0, 32767, 0]);
    push_words(&mut bytes, &[OP_GVPOLY16, 2, 0, 12, 0x3002, 0, 0]);
    push_words(
        &mut bytes,
        &[OP_COLOR, 9, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
    );

    let ir = decode(&bytes, "TWO-VERTEX16").expect("decode");
    assert!(ir.decode().expect("record").stop.is_none());
    assert_eq!(ir.indices.len(), 4 * 3 + 3);
    assert_ne!(ir.vertices[0].flags & VERTEX_FLAG_LINE, 0);
    assert_eq!(ir.vertices.last().expect("vertex").palette_index, 9);
}

#[test]
fn test_trace_records_operands_and_the_branches_taken() {
    use crate::sod::vm::{OP_BVGT, OP_GOSUB, OP_GOTO};
    use crate::sod::{ShadeLight, TraceStep, trace_sod};
    // Main at 46: GOSUB to 60, then GOTO over a COLOR to the final RETURN. The subroutine's
    // BVGT (val 0, so taken) skips a COLOR, draws one triangle and returns to 50.
    let mut bytes = sort_prelude();
    assert_eq!(bytes.len(), 46);
    push_words(
        &mut bytes,
        &[OP_GOSUB, 12, OP_GOTO, 6, OP_COLOR, 99, OP_RETURN],
    );
    push_words(&mut bytes, &[OP_BVGT, 0, 0, 6, OP_COLOR, 1]);
    push_words(
        &mut bytes,
        &[OP_COLOR, 5, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
    );

    let trace = trace_sod(&bytes, None, ShadeLight::default());
    assert_eq!((trace.stop, trace.error.clone()), (None, None));
    let step = |offset, opcode, operands: &[u16], branch| TraceStep {
        offset,
        opcode,
        operands: operands.to_vec(),
        branch,
    };
    let vectors = trace.steps.first().expect("VECTORS step");
    assert_eq!((vectors.offset, vectors.opcode), (10, OP_VECTORS));
    assert_eq!(
        vectors.operands.len(),
        17,
        "count, register and 5 * 3 coordinates"
    );
    assert_eq!(
        trace.steps.get(1..),
        Some(
            &[
                step(46, OP_GOSUB, &[12], Some(60)),
                step(60, OP_BVGT, &[0, 0, 6], Some(72)),
                step(72, OP_COLOR, &[5], None),
                step(76, OP_POLYZ, &[3, 0, 12, 24], None),
                step(86, OP_RETURN, &[], Some(50)),
                step(50, OP_GOTO, &[6], Some(58)),
                step(58, OP_RETURN, &[], None),
            ][..]
        )
    );
}

#[test]
fn test_trace_keeps_the_steps_before_a_decode_error() {
    use crate::sod::{ShadeLight, trace_sod};
    // A POLYZ whose register list runs past the end of the stream.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_COLOR, 5, OP_POLYZ, 3, 0]);

    let trace = trace_sod(&bytes, None, ShadeLight::default());
    assert!(matches!(trace.error, Some(SodError::UnexpectedEof { .. })));
    let opcodes: Vec<u16> = trace.steps.iter().map(|s| s.opcode).collect();
    assert_eq!(opcodes, vec![OP_VECTORS, OP_COLOR]);
}

#[test]
fn test_trace_records_the_instruction_that_stopped_the_walk() {
    use crate::sod::{ShadeLight, trace_sod};
    // An unknown opcode stops lenient/census runs via `flow.stop`.
    let unknown = 0x0002u16;
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_COLOR, 5, unknown]);

    let trace = trace_sod(&bytes, None, ShadeLight::default());
    assert_eq!(
        trace.stop.map(|stop| (stop.opcode, stop.reason)),
        Some((unknown, SodStopReason::UnknownOpcode))
    );
    let opcodes: Vec<u16> = trace.steps.iter().map(|s| s.opcode).collect();
    assert_eq!(opcodes, vec![OP_VECTORS, OP_COLOR, unknown]);
}

#[test]
fn test_every_opcode_the_vm_names_has_a_mnemonic() {
    use crate::sod::opcode_mnemonic;
    assert_eq!(opcode_mnemonic(OP_POLYZ), Some("POLYZ"));
    assert_eq!(
        opcode_mnemonic(0x0360),
        Some("CLR2D"),
        "census names fill the gaps"
    );
    assert_eq!(opcode_mnemonic(0x0002), None);
}

#[test]
fn test_animate_draws_a_sprite_at_its_register() {
    use crate::sod::OP_ANIMATE;
    // Scale index 1 is 0.5 m a unit; the ground offset lifts the anchor like a vertex.
    let mut bytes = make_sod_header(100, 4, 1, 0);
    push_words(&mut bytes, &[OP_VECTORS, 1, 12]);
    for c in [10i16, 20, 30] {
        bytes.extend_from_slice(&c.to_le_bytes());
    }
    push_words(
        &mut bytes,
        &[
            OP_ANIMATE, 12, 8, 0x16, 3, 0x1F01, 0x1F02, 0x1F03, OP_RETURN,
        ],
    );

    let ir = decode(&bytes, "ANIMATED").expect("ANIMATE decodes strictly");
    assert!(ir.vertices.is_empty(), "a sprite is not geometry");
    let [sprite] = ir.sprites.as_slice() else {
        panic!("one sprite, got {:?}", ir.sprites);
    };
    // OP_VECTORS stores (-x, -y, z); metres are (raw + lift on y) * 0.5.
    assert_eq!(sprite.anchor, [-5.0, -8.0, 15.0]);
    assert!((sprite.size - 4.0).abs() < f32::EPSILON);
    assert_eq!(sprite.selector, 0x16);
    assert_eq!(sprite.frames, [0x1F01, 0x1F02, 0x1F03]);
    assert_eq!(sprite.visibility, VisibilityCondition::Always);
}

#[test]
fn test_animate_consumes_its_whole_id_table() {
    use crate::sod::OP_ANIMATE;
    // The id table holds words that read as opcodes; the polygon behind it still decodes.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_ANIMATE, 0, 1, 0x10, 2, OP_POLYZ, OP_POLYZ]);
    push_words(
        &mut bytes,
        &[OP_COLOR, 5, OP_POLYZ, 3, 12, 24, 36, OP_RETURN],
    );
    let ir = decode(&bytes, "TABLE").expect("decodes past the table");
    assert_eq!(ir.sprites.len(), 1);
    assert_eq!(ir.sprites[0].frames, [OP_POLYZ, OP_POLYZ]);
    assert_eq!(ir.indices.len(), 3, "the triangle after the table is drawn");
}

#[test]
fn test_census_decode_keeps_no_sprites() {
    use crate::sod::OP_ANIMATE;
    let mut bytes = make_sod_header(100, 0, 0, 0);
    push_words(&mut bytes, &[OP_ANIMATE, 0, 1, 0x16, 1, 0x1F01, OP_RETURN]);
    let run = run_vm(
        &bytes,
        Policy::Census,
        None,
        ShadeLight::default(),
        AngleBank::REST,
        None,
    )
    .expect("census run");
    assert!(run.sprites.is_empty(), "the census VM keeps no frame table");
    let ir = decode_sod(&bytes, "CENSUS", None, DecodeMode::Census).expect("census decode");
    assert!(ir.sprites.is_empty());
    let record = ir.decode().expect("a record");
    assert!(
        record.stepped_over.is_empty(),
        "ANIMATE runs, so nothing is stepped over"
    );
}

/// Bytes of a model with register 1 at `centre`, register 2 at `axis` (stream signs, turned
/// into the model frame on load) and one `OP_PERFDISK` of `radius` over them.
fn perfdisk_model(centre: [i16; 3], axis: [i16; 3], radius: u16) -> Vec<u8> {
    let mut bytes = make_sod_header(100, 0, 0, 0); // scale 1.0
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes()); // count 2: registers 1 and 2
    bytes.extend_from_slice(&12u16.to_le_bytes());
    for coordinate in centre.into_iter().chain(axis) {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&45u16.to_le_bytes());
    bytes.extend_from_slice(&OP_PERFDISK.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes()); // centre register 1
    bytes.extend_from_slice(&radius.to_le_bytes());
    bytes.extend_from_slice(&24u16.to_le_bytes()); // axis register 2
    bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
    bytes
}

/// A disc lies in the plane perpendicular to `centre - axis`, every vertex `radius` from the
/// centre, and draws from both sides: one face per side. Each vertex is a
/// [`VERTEX_FLAG_DISC`] rim vertex whose `normal` reaches the centre and whose `smooth_normal`
/// holds the plane's normal, which a placed prop keeps.
#[test]
fn test_perfdisk_is_a_two_sided_disc_about_the_normal() {
    // Stream (x, y, z) turns to (-x, -y, z): centre (10, 20, 30), axis (10, 20, 10), so the
    // normal is +z.
    let ir = decode(
        &perfdisk_model([-10, -20, 30], [-10, -20, 10], 40),
        "PERFDISK",
    )
    .expect("decode perfdisk");
    assert_eq!(
        ir.indices.len(),
        2 * 62 * 3,
        "two 64-gons, fan-triangulated"
    );
    for v in &ir.vertices {
        assert_eq!(v.palette_index, 45);
        assert_eq!(
            v.flags & VERTEX_FLAG_DISC,
            VERTEX_FLAG_DISC,
            "not a disc vertex"
        );
        assert!((v.position[2] - 30.0).abs() < 1e-3, "off the disc plane");
        let d = ((v.position[0] - 10.0).powi(2) + (v.position[1] - 20.0).powi(2)).sqrt();
        assert!((d - 40.0).abs() < 1e-3, "vertex {d} from the centre");
        assert!(matches!(v.smooth_normal, [0, 0, -127 | 127, 0]));
        assert_eq!(
            crate::world::as_placed_prop(*v).smooth_normal,
            v.smooth_normal
        );
        let centre: Vec<f32> = v
            .position
            .iter()
            .zip(v.normal)
            .map(|(p, n)| p + n)
            .collect();
        for (got, want) in centre.iter().zip([10.0, 20.0, 30.0]) {
            assert!((got - want).abs() < 1e-3, "centre {centre:?}");
        }
    }
    let mut sides = [0usize; 2];
    for tri in ir.indices.chunks(3) {
        let p: Vec<[f32; 3]> = tri
            .iter()
            .map(|&i| ir.vertices[i as usize].position)
            .collect();
        sides[usize::from(compute_polygon_normal(&p)[2] > 0.0)] += 1;
    }
    assert_eq!(sides[0], sides[1], "one face for each side");
}

/// A disc whose axis register equals its centre has no plane and draws nothing, as does a
/// zero radius.
#[test]
fn test_perfdisk_without_a_plane_or_radius_draws_nothing() {
    let degenerate = perfdisk_model([-10, -20, 30], [-10, -20, 30], 40);
    assert!(
        decode(&degenerate, "PERFDISK")
            .expect("decode")
            .indices
            .is_empty()
    );
    let empty = perfdisk_model([-10, -20, 30], [-10, -20, 10], 0);
    assert!(
        decode(&empty, "PERFDISK")
            .expect("decode")
            .indices
            .is_empty()
    );
}

/// Decodes `data` strictly under the world light with its parts posed by `bank`.
fn decode_posed(data: &[u8], bank: AngleBank) -> SodModelIr {
    use crate::sod::{ShadeLight, decode_sod_posed};
    decode_sod_posed(
        data,
        "POSED",
        None,
        DecodeMode::Strict,
        ShadeLight::default(),
        bank,
    )
    .expect("decode posed")
}

/// A bank with `word` at operand `operand` (one of `0x10..=0x1A`) and every other word 0.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "test operands lie in 0x10..=0x1A"
)]
fn bank_with(operand: u16, word: u16) -> AngleBank {
    let mut words = [0u16; 6];
    words[usize::from((operand - 0x10) / 2)] = word;
    AngleBank::new(words)
}

/// `VECTORS` of `points` into registers from `first`, then `POLYZ` over the three of them.
#[expect(clippy::arithmetic_side_effects, reason = "test registers are small")]
fn vectors_and_triangle(bytes: &mut Vec<u8>, first: u16, points: [[i16; 3]; 3]) {
    push_words(bytes, &[OP_VECTORS, 3, first * 12]);
    for c in points.iter().flatten() {
        bytes.extend_from_slice(&c.to_le_bytes());
    }
    push_words(
        bytes,
        &[
            OP_COLOR,
            45,
            OP_POLYZ,
            3,
            first * 12,
            (first + 1) * 12,
            (first + 2) * 12,
        ],
    );
}

/// The decoded vertex positions, rounded to millimetres, sorted and deduplicated.
fn positions_mm(ir: &SodModelIr) -> Vec<[i32; 3]> {
    #[expect(clippy::cast_possible_truncation, reason = "test positions are small")]
    let mut out: Vec<[i32; 3]> = ir
        .vertices
        .iter()
        .map(|v| v.position.map(|c| (c * 1000.0).round() as i32))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// `PUSHRELMAT; ROT* operand; VECTORS (100,0,0) (0,100,0) (0,0,100); POLYZ; POPRELMAT`, then
/// the same triangle again after the pop.
fn rotated_then_rest(rot: u16, operand: u16) -> Vec<u8> {
    use crate::sod::{OP_POPRELMAT, OP_PUSHRELMAT};
    let points = [[100, 0, 0], [0, 100, 0], [0, 0, 100]];
    let mut bytes = make_sod_header(100, 0, 0, 0); // scale 1.0
    push_words(&mut bytes, &[OP_PUSHRELMAT, rot, operand]);
    vectors_and_triangle(&mut bytes, 0, points);
    push_words(&mut bytes, &[OP_POPRELMAT]);
    vectors_and_triangle(&mut bytes, 3, points);
    push_words(&mut bytes, &[OP_RETURN]);
    bytes
}

/// `ROTZ` turns the parts loaded after it by its bank word, about raw z, until `POPRELMAT`
/// restores the frame (`PLAYONE` `0xA807`, `0xA99A`, `0xA9B8`); a word of 0 is skipped.
#[test]
fn test_rotz_turns_the_parts_loaded_inside_its_relmat_scope() {
    use crate::sod::{AngleBank, OP_ROTZ};
    let bytes = rotated_then_rest(OP_ROTZ, 0x14);
    let rest = decode(&bytes, "POSED").expect("rest");
    assert_eq!(decode_posed(&bytes, AngleBank::REST), rest);
    assert_eq!(rest.decode().expect("record").bank_operands, [0x14]);
    // At rest both triangles are the raw points turned into the model frame, `(-x, -y, z)`.
    assert_eq!(
        positions_mm(&rest),
        [[-100_000, 0, 0], [0, -100_000, 0], [0, 0, 100_000]]
    );
    // A quarter turn about raw z takes raw (100,0,0) to (0,100,0) and (0,100,0) to
    // (-100,0,0), (0,-100,0) and (100,0,0) once turned; the triangle after the pop stays.
    let turned = decode_posed(&bytes, bank_with(0x14, 0x4000));
    assert_eq!(
        positions_mm(&turned),
        [
            [-100_000, 0, 0],
            [0, -100_000, 0],
            [0, 0, 100_000],
            [100_000, 0, 0]
        ]
    );
    // A word the shape does not read leaves it at rest.
    assert_eq!(decode_posed(&bytes, bank_with(0x18, 0x4000)), rest);
}

/// `ROTX` turns by `Rx(a)` and `ROTY` by `Ry(-a)`: the builder `0x8725` with the angle as its
/// pitch and as its yaw (`PLAYONE` `0xA8F3`, `0xA906`).
#[test]
fn test_rotx_and_roty_turn_about_raw_x_and_against_raw_y() {
    use crate::sod::{OP_ROTX, OP_ROTY};
    // Rx(90°): raw (0,0,100) to (0,-100,0), (0,100,0) once turned.
    let rotx = decode_posed(&rotated_then_rest(OP_ROTX, 0x18), bank_with(0x18, 0x4000));
    assert!(
        positions_mm(&rotx).contains(&[0, 100_000, 0]),
        "raw (0,-100,0)"
    );
    // Ry(-90°): raw (0,0,100) to (-100,0,0), (100,0,0) once turned.
    let roty = decode_posed(&rotated_then_rest(OP_ROTY, 0x18), bank_with(0x18, 0x4000));
    assert!(
        positions_mm(&roty).contains(&[100_000, 0, 0]),
        "raw (-100,0,0)"
    );
    assert_eq!(roty.decode().expect("record").bank_operands, [0x18]);
}

/// Nested rotations post-multiply the frame: a part inside `ROTZ` then `ROTX` is turned by
/// `Rz · Rx`, so `Rx` acts on it first.
#[test]
fn test_nested_rotations_post_multiply() {
    use crate::sod::{OP_POPRELMAT, OP_PUSHRELMAT, OP_ROTX, OP_ROTZ};
    let mut bytes = make_sod_header(100, 0, 0, 0);
    push_words(
        &mut bytes,
        &[OP_PUSHRELMAT, OP_ROTZ, 0x14, OP_PUSHRELMAT, OP_ROTX, 0x18],
    );
    vectors_and_triangle(&mut bytes, 0, [[0, 100, 0], [0, 0, 0], [100, 100, 100]]);
    push_words(&mut bytes, &[OP_POPRELMAT, OP_POPRELMAT, OP_RETURN]);
    let mut words = [0u16; 6];
    words[2] = 0x4000; // operand 0x14
    words[4] = 0x4000; // operand 0x18
    let ir = decode_posed(&bytes, AngleBank::new(words));
    // Rx takes raw (0,100,0) to (0,0,100), which Rz leaves; the reverse order would give
    // raw (-100,0,0).
    assert!(positions_mm(&ir).contains(&[0, 0, 100_000]));
    assert_eq!(ir.decode().expect("record").bank_operands, [0x14, 0x18]);
}

/// `ROTZ` also turns the light `OP_SHADES` reads, and `ROTX` does not (`PLAYONE` `0xA8BC`).
#[test]
fn test_rotz_turns_the_shading_light_and_rotx_does_not() {
    use crate::sod::{OP_PUSHRELMAT, OP_ROTX, OP_ROTZ};
    let shaded_under = |rot: u16| {
        let mut bytes = sort_prelude();
        push_words(&mut bytes, &[OP_PUSHRELMAT, rot, 0x14]);
        push_words(&mut bytes, &[0x0156, 0, 1, 0, 32767, 0]);
        push_words(
            &mut bytes,
            &[0x02B5, 0, 0x30, OP_POLYZ, 3, 0, 12, 24, OP_RETURN],
        );
        decode_posed(&bytes, bank_with(0x14, 0x8000)).vertices[0].palette_index
    };
    // A half turn about z points the world light (along raw +y) down, so the upward normal
    // takes the ramp's last step, as a light along -y does in
    // `test_shades_dots_the_normal_with_the_light_it_is_given`.
    assert_eq!(shaded_under(OP_ROTZ), 0x3F);
    assert_eq!(shaded_under(OP_ROTX), 0x30);
}

/// `census_rotations` walks both arms of `OP_BVGT` regardless of the threshold, steps over
/// `OP_TAP` without anchors, and keeps distinct `(opcode, operand)` pairs.
#[test]
fn test_census_rotations_walks_both_bvgt_arms_and_records_unique_pairs() {
    use crate::sod::{OP_BVGT, OP_GOSUB, OP_ROTX, OP_ROTY, OP_ROTZ, RotUse, census_rotations};

    // Header flags bit 0 marks view-facing.
    let mut bytes = make_sod_header(100, 0, 0, 0x01);
    // BVGT 0x12 >= 0x0FA0 -> target (subroutine with ROTY 0x10 and ROTZ 0x14).
    // Fallthrough taps 1 anchor, runs ROTX 0x18 twice and ROTZ 0x14, then RETURN.
    // Offset after header = 10; BVGT op (2) + var (2) + val (2) + rel (2) = 18.
    // Fallthrough block: TAP(reg=0, count=1, anchor=0) [8 bytes]
    //   + ROTX 0x18 [4] + ROTX 0x18 [4] + ROTZ 0x14 [4] + RETURN [2] = 22 bytes.
    // rel from operand_at (byte 16) to target (byte 40) is 24.
    push_words(&mut bytes, &[OP_BVGT, 0x12, 0x0FA0, 24]);
    push_words(&mut bytes, &[OP_TAP, 0, 1, 0]);
    push_words(
        &mut bytes,
        &[OP_ROTX, 0x18, OP_ROTX, 0x18, OP_ROTZ, 0x14, OP_RETURN],
    );
    assert_eq!(bytes.len(), 40);
    // Taken arm at byte 40: GOSUB +8 (operand_at=42 -> target byte 50), ROTZ 0x14, RETURN; subroutine at 50: ROTY 0x10, RETURN.
    push_words(&mut bytes, &[OP_GOSUB, 8, OP_ROTZ, 0x14, OP_RETURN]);
    push_words(&mut bytes, &[OP_ROTY, 0x10, OP_RETURN]);

    let audit = census_rotations(&bytes).expect("census rotations");
    assert!(audit.faces_view());
    assert_eq!(audit.stop, None);
    assert!(audit.returned_at.is_some());
    assert_eq!(
        audit.rot_uses,
        vec![
            RotUse {
                opcode: OP_ROTY,
                operand: 0x10
            },
            RotUse {
                opcode: OP_ROTX,
                operand: 0x18
            },
            RotUse {
                opcode: OP_ROTZ,
                operand: 0x14
            },
        ]
    );
    // Lenient decode still takes only the val == 0 rule (not taken here) and stops on TAP.
    let lenient = decode_sod(&bytes, "BVGT_CHECK", None, DecodeMode::Lenient).expect("lenient");
    assert!(
        lenient
            .decode()
            .expect("record")
            .stop
            .is_some_and(|s| s.reason == SodStopReason::MissingAnchors)
    );

    // Out-of-range OP_BVGT target flags MalformedBranch even when val != 0.
    let mut bad_bvgt = make_sod_header(100, 0, 0, 0);
    push_words(&mut bad_bvgt, &[OP_BVGT, 0x12, 0x0FA0, 0x1000, OP_RETURN]);
    let bad_audit = census_rotations(&bad_bvgt).expect("malformed bvgt");
    assert!(
        bad_audit
            .stop
            .is_some_and(|s| s.reason == SodStopReason::MalformedBranch)
    );
}

/// `OP_BVGT` compares `bank.word(var) >= val` unsigned (`PLAYONE` `0x9C23`) and records `var`
/// in `DecodeRecord::bank_operands` so draw-time `AngleBank::only` keeps it.
#[test]
fn test_bvgt_branches_when_bank_word_is_at_or_above_threshold() {
    use crate::sod::{AngleBank, OP_BVGT};

    let mut stream = make_sod_header(100, 0, 0, 0);
    // OP_VECTORS: count=4, start_reg=0, 4*3=12 i16s -> 2 + 2 + 2 + 24 = 30 bytes (ends at 40).
    push_words(
        &mut stream,
        &[OP_VECTORS, 4, 0, 100, 0, 0, 0, 100, 0, 0, 0, 100, 200, 0, 0],
    );
    assert_eq!(stream.len(), 40);
    // BVGT at 40: op (2) + var (2) + val (2) + rel (2) = 8 bytes. operand_at = 46.
    // Fallthrough at 48: POLYZ(3, 0, 12, 24) [10 bytes] + RETURN [2] = 12 bytes -> ends at 60.
    // rel = 60 - 46 = 14.
    push_words(&mut stream, &[OP_BVGT, 0x12, 0x0FA0, 14]);
    push_words(&mut stream, &[OP_POLYZ, 3, 0, 12, 24, OP_RETURN]);
    assert_eq!(stream.len(), 60);
    // Taken arm at 60: POLYZ(3, 36, 12, 24) + RETURN.
    push_words(&mut stream, &[OP_POLYZ, 3, 36, 12, 24, OP_RETURN]);

    let rest = decode(&stream, "POSED").expect("rest");
    assert_eq!(rest.decode().expect("record").bank_operands, [0x12]);
    assert_eq!(
        positions_mm(&rest),
        [[-100_000, 0, 0], [0, -100_000, 0], [0, 0, 100_000]]
    );
    assert_eq!(decode_posed(&stream, AngleBank::REST), rest);
    assert_eq!(decode_posed(&stream, bank_with(0x12, 0x0F9F)), rest);

    let at_threshold = decode_posed(&stream, bank_with(0x12, 0x0FA0));
    assert_eq!(
        positions_mm(&at_threshold),
        [[-200_000, 0, 0], [0, -100_000, 0], [0, 0, 100_000]]
    );
    // Unsigned comparison: 0xFFFF >= 0x0FA0 is true.
    let high = decode_posed(&stream, bank_with(0x12, 0xFFFF));
    assert_eq!(high, at_threshold);
    // `AngleBank::only` with `bank_operands` preserves word 0x12.
    let kept = bank_with(0x12, 0x0FA0).only(&rest.decode().expect("record").bank_operands);
    assert_eq!(decode_posed(&stream, kept), at_threshold);
}

/// [`RotorArm::word`] takes `BVGT 0x12`'s fall-through for the solid arm and its branch for
/// the line arm at both stock gates' thresholds (`0x0FA0` on `0x3E57` and `0x7F04`, `0x1770`
/// on `0x7F1A`; `research/playone-exe/angle-bank.md` section 4).
///
/// [`RotorArm::word`]: crate::scene::RotorArm::word
#[test]
fn test_a_rotor_arm_word_takes_its_arm_of_bvgt_0x12_at_each_stock_threshold() {
    use crate::scene::RotorArm;
    use crate::sod::OP_BVGT;

    for threshold in [0x0FA0, 0x1770] {
        // The stream of the test above with the gate's threshold `threshold`.
        let mut stream = make_sod_header(100, 0, 0, 0);
        push_words(
            &mut stream,
            &[OP_VECTORS, 4, 0, 100, 0, 0, 0, 100, 0, 0, 0, 100, 200, 0, 0],
        );
        push_words(&mut stream, &[OP_BVGT, 0x12, threshold, 14]);
        push_words(&mut stream, &[OP_POLYZ, 3, 0, 12, 24, OP_RETURN]);
        push_words(&mut stream, &[OP_POLYZ, 3, 36, 12, 24, OP_RETURN]);

        let fall_through = [[-100_000, 0, 0], [0, -100_000, 0], [0, 0, 100_000]];
        let branch = [[-200_000, 0, 0], [0, -100_000, 0], [0, 0, 100_000]];
        let arm = |arm: RotorArm| {
            positions_mm(&decode_posed(
                &stream,
                bank_with(RotorArm::OPERAND, arm.word()),
            ))
        };
        assert_eq!(arm(RotorArm::Solid), fall_through, "{threshold:#06X}");
        assert_eq!(arm(RotorArm::Line), branch, "{threshold:#06X}");
    }
}

/// `SHADES 0 1 (0,32767,0)`, then `body`, then `RETURN`: a stream over three registers.
fn shades_then(body: &[u16]) -> Vec<u8> {
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[0x0156, 0, 1, 0, 32767, 0]);
    push_words(&mut bytes, body);
    push_words(&mut bytes, &[OP_RETURN]);
    bytes
}

/// The flags of every vertex of the decoded shape, in vertex order; the shape has vertices.
fn vertex_flags(bytes: &[u8], name: &str) -> Vec<u8> {
    let ir = decode(bytes, name).expect("decode");
    assert!(!ir.vertices.is_empty(), "{name} decodes to nothing");
    ir.vertices.iter().map(|v| v.flags).collect()
}

/// A polygon coloured by `SHADE16`, and a Gouraud one, are marked as already lit; one in an
/// `OP_COLOR` colour, even after a `SHADE16`, is not.
#[test]
fn test_shaded_polygons_are_marked_preshaded_and_colour_ones_are_not() {
    use crate::contracts::shape::VERTEX_FLAG_PRESHADED;
    use crate::sod::vm::OP_GVPOLY16;
    let shaded = shades_then(&[0x02B5, 0, 0x30, OP_POLYZ, 3, 0, 12, 24]);
    assert!(
        vertex_flags(&shaded, "SHADE16")
            .iter()
            .all(|f| f & VERTEX_FLAG_PRESHADED != 0)
    );
    let gouraud = shades_then(&[OP_GVPOLY16, 3, 0, 12, 24, 0x3003, 0, 0, 0]);
    assert!(
        vertex_flags(&gouraud, "GVPOLY16")
            .iter()
            .all(|f| f & VERTEX_FLAG_PRESHADED != 0)
    );
    let plain = shades_then(&[0x02B5, 0, 0x30, OP_COLOR, 7, OP_POLYZ, 3, 0, 12, 24]);
    assert!(
        vertex_flags(&plain, "COLOR")
            .iter()
            .all(|f| f & VERTEX_FLAG_PRESHADED == 0)
    );
}

/// A pen line takes the `SHADE16` colour, and so the mark, until `OP_LINECOL` names its own.
#[test]
fn test_a_pen_line_is_preshaded_only_in_the_shaded_colour() {
    use crate::contracts::shape::VERTEX_FLAG_PRESHADED;
    use crate::sod::vm::{OP_LINECOL, OP_MOVETO, OP_ZLINETO};
    let line = [OP_MOVETO, 0, OP_ZLINETO, 12];
    let mut shaded = vec![0x02B5, 0, 0x30];
    shaded.extend(line);
    let mut own = vec![0x02B5, 0, 0x30, OP_LINECOL, 9];
    own.extend(line);
    let marked = vertex_flags(&shades_then(&shaded), "LINE");
    assert!(!marked.is_empty());
    assert!(marked.iter().all(|f| f & VERTEX_FLAG_PRESHADED != 0));
    let own_colour = vertex_flags(&shades_then(&own), "LINECOL");
    assert!(!own_colour.is_empty());
    assert!(own_colour.iter().all(|f| f & VERTEX_FLAG_PRESHADED == 0));
}

/// The mark is not part of the weld key: two coplanar polygons of one colour, one marked and one
/// not, weld their shared corners as they would unmarked.
#[test]
fn test_the_preshaded_mark_changes_no_weld() {
    use crate::contracts::shape::VERTEX_FLAG_PRESHADED;
    use crate::sod::tessellate::quantize_weld_key;
    let at = [1.0, 2.0, 3.0];
    let n = [0.0, 1.0, 0.0];
    assert_eq!(
        quantize_weld_key(&at, &n, 7, VERTEX_FLAG_PRESHADED),
        quantize_weld_key(&at, &n, 7, 0)
    );
}

/// A block, a sphere, a disc and a dot in a `SHADE16` colour are marked as already lit; the same
/// shapes in an `OP_COLOR` colour are not.
#[test]
fn test_every_generator_marks_the_shaded_colour_it_draws_in() {
    use crate::contracts::shape::VERTEX_FLAG_PRESHADED;
    let vectors = |count: u16, coordinates: &[i16]| {
        let mut bytes = make_sod_header(100, 0, 0, 0);
        push_words(&mut bytes, &[OP_VECTORS, count, 12]);
        for &c in coordinates {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
        bytes
    };
    let colour_words = |shaded: bool| -> Vec<u16> {
        if shaded {
            vec![0x02B5, 0, 0x30]
        } else {
            vec![OP_COLOR, 45]
        }
    };
    for shaded in [true, false] {
        let streams = [
            ("BLOCK", vec![OP_BLOCK, 12, 20], vec![-100i16, -200, 300]),
            ("SPHERE", vec![OP_SPHERE, 12, 50], vec![-100, -200, 300]),
            (
                "PERFDISK",
                vec![OP_PERFDISK, 12, 50, 24],
                vec![0, 0, 0, 0, 100, 0],
            ),
            ("DOT", vec![OP_DOT, 12], vec![-100, -200, 300]),
        ];
        for (name, op, coordinates) in streams {
            let count = u16::try_from(coordinates.len() / 3).expect("small");
            let mut bytes = vectors(count, &coordinates);
            let mut words = colour_words(shaded);
            words.extend(op);
            words.push(OP_RETURN);
            push_words(&mut bytes, &words);
            let flags = vertex_flags(&bytes, name);
            assert!(
                flags
                    .iter()
                    .all(|f| (f & VERTEX_FLAG_PRESHADED != 0) == shaded),
                "{name} shaded={shaded}: {flags:?}"
            );
        }
    }
}

/// A model of 1 KB: one `OP_VECTORS` placing register 1 at the origin, then `OP_COLOR` and
/// `OP_SPHERE` pairs. `loop_back` ends it in a backward `OP_GOTO` to the first sphere, so the
/// walk never ends; otherwise it ends in `OP_RETURN`.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "test helper: the branch offset is a small stream distance"
)]
fn sphere_stream(loop_back: bool) -> Vec<u8> {
    let mut bytes = make_sod_header(100, 0, 0, 0);
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes());
    for coordinate in [0i16, 0, 0] {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    let body = bytes.len();
    while bytes.len() < 1024 {
        bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
        bytes.extend_from_slice(&45u16.to_le_bytes());
        bytes.extend_from_slice(&OP_SPHERE.to_le_bytes());
        bytes.extend_from_slice(&12u16.to_le_bytes());
        bytes.extend_from_slice(&50u16.to_le_bytes());
    }
    if loop_back {
        bytes.extend_from_slice(&crate::sod::vm::OP_GOTO.to_le_bytes());
        // The branch runs backward: the target lies `operand_at - body` bytes behind the operand.
        let rel = -i16::try_from(bytes.len() - body).expect("a 1 KB stream fits a branch offset");
        bytes.extend_from_slice(&rel.to_le_bytes());
    } else {
        bytes.extend_from_slice(&OP_RETURN.to_le_bytes());
    }
    bytes
}

#[test]
fn test_polygon_budget_stops_a_looping_stream_in_every_mode() {
    use crate::sod::vm::{POLYGONS_PER_BYTE, Policy, run_vm};
    use crate::sod::{AngleBank, ShadeLight};
    let data = sphere_stream(true);
    let budget = data.len() * POLYGONS_PER_BYTE;

    let strict = decode_sod(&data, "LOOP", None, DecodeMode::Strict);
    // `MAX_BRANCHES` would fail on the `OP_GOTO`; the polygon budget fails on a sphere.
    assert!(
        matches!(
            strict,
            Err(SodError::MalformedOpcode {
                opcode: OP_SPHERE,
                ..
            })
        ),
        "strict fails on the polygon budget, got {strict:?}"
    );
    for policy in [Policy::Lenient, Policy::Census] {
        let run = run_vm(
            &data,
            policy,
            None,
            ShadeLight::default(),
            AngleBank::REST,
            None,
        )
        .expect("lenient and census keep the geometry so far");
        assert_eq!(
            run.stop.map(|stop| stop.reason),
            Some(SodStopReason::MalformedBranch),
            "{policy:?} stops on the budget"
        );
        assert!(
            run.polygons.len() <= budget,
            "{policy:?} kept {} polygons, budget {budget}",
            run.polygons.len()
        );
    }
}

#[test]
fn test_loop_free_sphere_stream_decodes_within_the_polygon_budget() {
    let data = sphere_stream(false);
    decode_sod(&data, "FLAT", None, DecodeMode::Strict)
        .expect("a stream that ends in RETURN is not malformed");
}

/// A stream looping around one `OP_PERFDISK` disc (and, with `with_triangle`, one
/// three-vertex `OP_POLYZ`), reached by a backward `OP_GOTO` to `body`.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "test helper: the branch offset is a small stream distance"
)]
fn disc_loop_stream(with_triangle: bool) -> Vec<u8> {
    let mut bytes = make_sod_header(100, 0, 0, 0);
    bytes.extend_from_slice(&OP_VECTORS.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes());
    for coordinate in [-10i16, -20, 30, -10, -20, 10] {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
    bytes.extend_from_slice(&OP_COLOR.to_le_bytes());
    bytes.extend_from_slice(&45u16.to_le_bytes());
    let body = bytes.len();
    bytes.extend_from_slice(&OP_PERFDISK.to_le_bytes());
    bytes.extend_from_slice(&12u16.to_le_bytes()); // centre register 1
    bytes.extend_from_slice(&40u16.to_le_bytes()); // radius
    bytes.extend_from_slice(&24u16.to_le_bytes()); // axis register 2
    if with_triangle {
        bytes.extend_from_slice(&OP_POLYZ.to_le_bytes());
        bytes.extend_from_slice(&3u16.to_le_bytes());
        for register in [0u16, 12, 24] {
            bytes.extend_from_slice(&register.to_le_bytes());
        }
    }
    bytes.extend_from_slice(&crate::sod::vm::OP_GOTO.to_le_bytes());
    let rel = -i16::try_from(bytes.len() - body).expect("a small stream fits a branch offset");
    bytes.extend_from_slice(&rel.to_le_bytes());
    bytes
}

#[test]
fn test_vertex_budget_stops_a_disc_loop_in_every_mode() {
    use crate::sod::vm::{
        DISC_SEGMENTS, POLYGONS_PER_BYTE, Policy, VERTICES_PER_BYTE, run_vm, vertex_units,
    };
    let data = disc_loop_stream(false);
    let budget = data.len() * VERTICES_PER_BYTE;
    let per_disc = 2 * DISC_SEGMENTS;

    let strict = decode_sod(&data, "DISCLOOP", None, DecodeMode::Strict);
    assert!(
        matches!(
            strict,
            Err(SodError::MalformedOpcode {
                opcode: OP_PERFDISK,
                ..
            })
        ),
        "strict fails on the vertex budget, got {strict:?}"
    );
    for policy in [Policy::Lenient, Policy::Census] {
        let run = run_vm(
            &data,
            policy,
            None,
            ShadeLight::default(),
            AngleBank::REST,
            None,
        )
        .expect("lenient and census keep the geometry so far");
        assert_eq!(
            run.stop.map(|stop| stop.reason),
            Some(SodStopReason::MalformedBranch),
            "{policy:?} stops on the budget"
        );
        assert_eq!(
            run.polygons.len(),
            2 * (budget / per_disc),
            "{policy:?} keeps whole discs up to the vertex budget"
        );
        let held: usize = run.polygons.iter().map(vertex_units).sum();
        assert_eq!(
            held,
            (budget / per_disc) * per_disc,
            "{policy:?} charges exactly the kept units, landing on the budget"
        );
        assert!(
            run.polygons.len() < data.len() * POLYGONS_PER_BYTE,
            "{policy:?} stopped on the vertex budget, before the polygon budget"
        );
    }
}

#[test]
fn test_vertex_budget_keeps_the_longest_prefix_that_fits() {
    use crate::sod::vm::{DISC_SEGMENTS, Policy, VERTICES_PER_BYTE, run_vm, vertex_units};
    let data = disc_loop_stream(true);
    let budget = data.len() * VERTICES_PER_BYTE;
    let mut kept = 0usize;
    let mut held = 0usize;
    'simulate: loop {
        for unit in [DISC_SEGMENTS, DISC_SEGMENTS, 3] {
            if held + unit > budget {
                break 'simulate;
            }
            held += unit;
            kept += 1;
        }
    }
    let run = run_vm(
        &data,
        Policy::Lenient,
        None,
        ShadeLight::default(),
        AngleBank::REST,
        None,
    )
    .expect("lenient keeps the geometry so far");
    assert_eq!(
        run.stop.map(|stop| stop.reason),
        Some(SodStopReason::MalformedBranch),
        "lenient stops on the vertex budget"
    );
    assert_eq!(run.polygons.len(), kept, "keeps the longest fitting prefix");
    let charged: usize = run.polygons.iter().map(vertex_units).sum();
    assert_eq!(
        charged, held,
        "the running count equals the recount over the kept prefix"
    );
}

/// A stream looping around one `OP_ANIMATE` of `count` frame ids, reached by a backward
/// `OP_GOTO` to `body`.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "test helper: the branch offset is a small stream distance and the frame ids are small"
)]
fn animate_loop_stream(count: u16) -> Vec<u8> {
    use crate::sod::OP_ANIMATE;
    let mut bytes = make_sod_header(100, 0, 0, 0);
    let body = bytes.len();
    bytes.extend_from_slice(&OP_ANIMATE.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&8u16.to_le_bytes());
    bytes.extend_from_slice(&0x16u16.to_le_bytes());
    bytes.extend_from_slice(&count.to_le_bytes());
    for i in 0..count {
        bytes.extend_from_slice(&(0x1F00 + i).to_le_bytes());
    }
    bytes.extend_from_slice(&crate::sod::vm::OP_GOTO.to_le_bytes());
    let rel = -i16::try_from(bytes.len() - body).expect("a small stream fits a branch offset");
    bytes.extend_from_slice(&rel.to_le_bytes());
    bytes
}

#[test]
fn test_sprite_budget_stops_an_animate_loop() {
    use crate::sod::OP_ANIMATE;
    use crate::sod::vm::{Policy, SPRITE_FRAMES_PER_BYTE, run_vm};
    let count = 48u16;
    let data = animate_loop_stream(count);
    let budget = data.len() * SPRITE_FRAMES_PER_BYTE;

    let strict = decode_sod(&data, "ANIMATELOOP", None, DecodeMode::Strict);
    assert!(
        matches!(
            strict,
            Err(SodError::MalformedOpcode {
                opcode: OP_ANIMATE,
                ..
            })
        ),
        "strict fails on the sprite-frame budget, got {strict:?}"
    );
    let run = run_vm(
        &data,
        Policy::Lenient,
        None,
        ShadeLight::default(),
        AngleBank::REST,
        None,
    )
    .expect("lenient keeps the sprites so far");
    assert_eq!(
        run.stop.map(|stop| stop.reason),
        Some(SodStopReason::MalformedBranch),
        "lenient stops on the sprite-frame budget"
    );
    assert_eq!(
        run.sprites.len(),
        budget / usize::from(count),
        "lenient keeps whole tables up to the frame budget"
    );
    assert!(
        run.sprites
            .iter()
            .all(|sprite| sprite.frames.len() == usize::from(count)),
        "every kept sprite holds its whole table"
    );
    let held: usize = run.sprites.iter().map(|sprite| sprite.frames.len()).sum();
    assert_eq!(held, budget, "the frames kept land exactly on the budget");

    let census = run_vm(
        &data,
        Policy::Census,
        None,
        ShadeLight::default(),
        AngleBank::REST,
        None,
    )
    .expect("census keeps no sprites");
    assert_eq!(
        census.stop.map(|stop| stop.reason),
        Some(SodStopReason::MalformedBranch),
        "census stops on the branch budget"
    );
    assert!(census.sprites.is_empty(), "census keeps no sprites");
}

/// The walk's `OP_SORT` records, `(start, mid, end)` in polygons, of `bytes`.
fn sort_records(bytes: &[u8]) -> Vec<(usize, Option<usize>, Option<usize>)> {
    run_vm(
        bytes,
        Policy::Strict,
        None,
        ShadeLight::default(),
        AngleBank::REST,
        None,
    )
    .expect("run")
    .sorts
    .iter()
    .map(|&(start, mid, end, _)| (start, mid, end))
    .collect()
}

#[test]
fn a_sort_nested_in_a_second_branch_records_its_own_branches() {
    // Outer SORT at op: inline branch at op + 8, second at op + 24 (an inner SORT with the
    // three branches of `test_sort_runs_both_branches_and_the_continuation`, whose
    // continuation's RETURN ends the outer second branch), continuation at op + 80.
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_SORT, 78, 20, 0]);
    sort_branch(&mut bytes, 5, [0, 1, 2]);
    push_words(&mut bytes, &[OP_SORT, 38, 20, 0]);
    sort_branch(&mut bytes, 9, [0, 1, 3]);
    sort_branch(&mut bytes, 7, [0, 2, 4]);
    sort_branch(&mut bytes, 11, [0, 3, 4]);
    sort_branch(&mut bytes, 13, [1, 2, 3]);
    assert_eq!(
        sort_records(&bytes),
        [(0, Some(1), Some(4)), (1, Some(2), Some(3))]
    );
}

#[test]
fn a_sort_in_a_subroutine_called_twice_records_twice() {
    use crate::sod::vm::OP_GOSUB;
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_GOSUB, 8, OP_GOSUB, 4, OP_RETURN]);
    push_words(&mut bytes, &[OP_SORT, 38, 20, 0]);
    sort_branch(&mut bytes, 5, [0, 1, 2]);
    sort_branch(&mut bytes, 9, [0, 1, 3]);
    sort_branch(&mut bytes, 7, [0, 2, 4]);
    assert_eq!(
        sort_records(&bytes),
        [(0, Some(1), Some(2)), (3, Some(4), Some(5))]
    );
}

#[test]
fn a_sort_with_a_second_branch_outside_the_chunk_records_nothing() {
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[OP_SORT, 38, 0xFFF0, 0]);
    sort_branch(&mut bytes, 5, [0, 1, 2]);
    sort_branch(&mut bytes, 9, [0, 1, 3]);
    sort_branch(&mut bytes, 7, [0, 2, 4]);
    assert_eq!(sort_records(&bytes), []);
}

/// A filled pre-shaded polygon keeps the ramp its paint is taken from for the modern look: `base`
/// to the highest level its shade word reaches, two short on base `0x10` for `SHADE*`, ending
/// at the palette's last entry. A plain fill has none.
#[test]
fn a_preshaded_fill_keeps_its_paint_ramp() {
    use crate::sod::vm::{OP_GVPOLY, OP_GVPOLY16, OP_SHADE1, OP_SHADE2, OP_SHADE16, OP_SHADE216};
    let ramp = |words: &[u16]| {
        let mut bytes = sort_prelude();
        push_words(&mut bytes, &[0x0156, 0, 1, 0, 32767, 0]);
        push_words(&mut bytes, words);
        push_words(&mut bytes, &[OP_RETURN]);
        let ir = decode(&bytes, "RAMP").expect("decode");
        ir.vertices[0].ramp()
    };
    let shade = |opcode, base| ramp(&[opcode, 0, base, OP_POLYZ, 3, 0, 12, 24]);
    let gouraud = |opcode, base: u16| ramp(&[opcode, 3, 0, 12, 24, (base << 8) | 3, 0, 0, 0]);
    assert_eq!(shade(OP_SHADE1, 0x30), Some([0x30, 0x4F]));
    assert_eq!(shade(OP_SHADE16, 0x30), Some([0x30, 0x3F]));
    assert_eq!(shade(OP_SHADE2, 0x30), Some([0x30, 0x4F]));
    assert_eq!(shade(OP_SHADE216, 0x30), Some([0x30, 0x3F]));
    assert_eq!(shade(OP_SHADE1, 0x10), Some([0x10, 0x2D]));
    assert_eq!(shade(OP_SHADE1, 0xF0), Some([0xF0, 0xFF]));
    assert_eq!(gouraud(OP_GVPOLY, 0x10), Some([0x10, 0x2F]));
    assert_eq!(gouraud(OP_GVPOLY16, 0x30), Some([0x30, 0x3F]));
    assert_eq!(ramp(&[OP_COLOR, 7, OP_POLYZ, 3, 0, 12, 24]), None);
}

/// A decoded `COLOR` polygon in a shade of the ramp of the `SHADE1` one it shares an edge with
/// takes that ramp.
#[test]
fn a_colour_among_preshaded_faces_decodes_preshaded() {
    use crate::contracts::shape::VERTEX_FLAG_PRESHADED;
    use crate::sod::vm::OP_SHADE1;
    let mut bytes = sort_prelude();
    push_words(&mut bytes, &[0x0156, 0, 1, 0, 32767, 0]);
    push_words(&mut bytes, &[OP_SHADE1, 0, 0x30, OP_POLYZ, 3, 0, 12, 24]);
    push_words(
        &mut bytes,
        &[OP_COLOR, 0x35, OP_POLYZ, 3, 12, 0, 36, OP_RETURN],
    );
    let ir = decode(&bytes, "JOIN").expect("decode");
    let flat: Vec<_> = ir
        .vertices
        .iter()
        .filter(|v| v.palette_index == 0x35)
        .collect();
    assert_eq!(flat.len(), 3);
    for v in flat {
        assert_eq!(v.flags & VERTEX_FLAG_PRESHADED, VERTEX_FLAG_PRESHADED);
        assert_eq!(v.ramp(), Some([0x30, 0x4F]));
    }
}
