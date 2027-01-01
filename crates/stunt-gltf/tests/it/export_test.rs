#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::default_trait_access,
    clippy::items_after_statements,
    reason = "integration tests assert by panicking, and their helpers sit outside #[test] fns"
)]
//! glTF export of shapes and scene frames, checked by parsing the produced `.glb` bytes.
//!
//! Everything is synthetic: fixture SODs and anchors from `tests/fixtures/` plus hand-built
//! `.FLM` and `.ALL` bytes, so nothing depends on `corpus/`.

use std::collections::HashMap;

use glam::{Mat3, Mat4, Quat, Vec3};
use serde_json::Value;
use stunt_core::anchor::parse_anchor_table;
use stunt_core::contracts::palette::PaletteControls;
use stunt_core::contracts::{
    CameraTransform, NodeKind, SCENERY_PROP, ShapeExtent, SodModelIr, SodVertex, TrajectoryRecord,
    VERTEX_FLAG_BLOCK, VERTEX_FLAG_LINE, VERTEX_FLAG_LINE_END, VERTEX_FLAG_LINE_SIDE,
    VisibilityCondition, get_palette_rgb_float,
};
use stunt_core::flm::{
    FilmTimeline, SIF_DRAW, SIF_EXISTS, SIF_MOVES, SIF_ROTATES, SIF_SHADOW, SliceKeyframe,
};
use stunt_core::scene::{
    FilmScene, PlacedIsland, SceneInputs, ShapeSource, ViewCamera, WorldSource,
};
use stunt_core::sod::{
    DECAL_FLAG_BIT, DecodeMode, EPSILON_DISPLACEMENT, OP_COLOR, OP_DOT, OP_ID, OP_LINECOL,
    OP_MOVETO, OP_PERFDISK, OP_POLYZ, OP_RETURN, OP_VECTORS, OP_ZLINETO, decode_sod,
};
use stunt_core::world::{
    FacingProp, GateNode, OpenModelMesh, PlacementRecords, PropClass, PropOpenModel,
    TerrainSurface, World, open_model_shape,
};
use stunt_gltf::{GltfError, camera_rotation, export_scene_frame, export_shape, summarize};
use stunt_render::CameraController;

pub(crate) fn fixture(name: &str) -> Vec<u8> {
    let dir = crate::test_support::workspace_root()
        .join("tests")
        .join("fixtures");
    std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("read {name}: {e}"))
}

/// A parsed `.glb`: the JSON document, the BIN payload and the raw chunk lengths.
pub(crate) struct Glb {
    pub(crate) json: Value,
    bin: Vec<u8>,
    json_len: usize,
    bin_len: usize,
}

#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
fn u32_at(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap())
}

#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
pub(crate) fn parse_glb(data: &[u8]) -> Glb {
    assert_eq!(&data[..4], b"glTF", "magic");
    assert_eq!(u32_at(data, 4), 2, "version");
    assert_eq!(u32_at(data, 8) as usize, data.len(), "total length");

    let json_len = u32_at(data, 12) as usize;
    assert_eq!(u32_at(data, 16), 0x4E4F_534A, "first chunk is JSON");
    let json_end = 20 + json_len;
    let json: Value = serde_json::from_slice(&data[20..json_end]).expect("JSON chunk");

    let (bin, bin_len) = if json_end < data.len() {
        let bin_len = u32_at(data, json_end) as usize;
        assert_eq!(
            u32_at(data, json_end + 4),
            0x004E_4942,
            "second chunk is BIN"
        );
        assert_eq!(json_end + 8 + bin_len, data.len(), "no trailing bytes");
        (data[json_end + 8..].to_vec(), bin_len)
    } else {
        (Vec::new(), 0)
    };
    Glb {
        json,
        bin,
        json_len,
        bin_len,
    }
}

#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
impl Glb {
    pub(crate) fn array(&self, key: &str) -> &Vec<Value> {
        self.json[key].as_array().unwrap_or_else(|| panic!("{key}"))
    }

    /// Raw bytes of accessor `index`, plus its element count.
    fn accessor_bytes(&self, index: usize) -> (&[u8], usize) {
        let accessor = &self.array("accessors")[index];
        let view =
            &self.array("bufferViews")[accessor["bufferView"].as_u64().map(to_usize).unwrap()];
        let start = view["byteOffset"].as_u64().map(to_usize).unwrap()
            + accessor["byteOffset"].as_u64().map_or(0, to_usize);
        let count = accessor["count"].as_u64().map(to_usize).unwrap();
        let width = match accessor["type"].as_str().unwrap() {
            "SCALAR" => 1,
            "VEC3" => 3,
            "VEC4" => 4,
            other => panic!("unexpected accessor type {other}"),
        };
        (&self.bin[start..start + count * width * 4], count)
    }

    pub(crate) fn floats(&self, accessor: usize) -> Vec<f32> {
        self.accessor_bytes(accessor)
            .0
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect()
    }

    fn indices(&self, accessor: usize) -> Vec<u32> {
        self.accessor_bytes(accessor)
            .0
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes(*b))
            .collect()
    }

    /// Mesh indices referenced by node `index` and its descendants, in tree order.
    fn meshes_under(&self, index: usize) -> Vec<usize> {
        let node = &self.array("nodes")[index];
        let mut out: Vec<usize> = node["mesh"].as_u64().map(to_usize).into_iter().collect();
        for child in node["children"].as_array().into_iter().flatten() {
            out.extend(self.meshes_under(child.as_u64().map(to_usize).unwrap()));
        }
        out
    }

    pub(crate) fn node_named(&self, name: &str) -> Option<&Value> {
        self.array("nodes").iter().find(|n| n["name"] == name)
    }

    fn primitive_accessor(&self, mesh: usize, attribute: &str) -> usize {
        self.array("meshes")[mesh]["primitives"][0]["attributes"][attribute]
            .as_u64()
            .map(to_usize)
            .unwrap()
    }
}

pub(crate) fn model(name: &str) -> SodModelIr {
    decode_sod(&fixture(name), "MODEL", None, DecodeMode::Strict).expect("fixture model")
}

fn tap_model() -> SodModelIr {
    let anchors = parse_anchor_table(&fixture("synthetic_anchors.bin"));
    decode_sod(
        &fixture("synthetic_tap.sod"),
        "TAP",
        Some(&anchors),
        DecodeMode::Strict,
    )
    .expect("tap model")
}

fn mesh_nodes(ir: &SodModelIr) -> Vec<(&str, u32, u32, u32, u32, bool)> {
    ir.nodes
        .iter()
        .filter_map(|n| match n.kind {
            NodeKind::Mesh {
                vertex_offset,
                vertex_count,
                index_offset,
                index_count,
                is_decal,
            } => Some((
                n.name.as_str(),
                vertex_offset,
                vertex_count,
                index_offset,
                index_count,
                is_decal,
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn container_is_well_formed_and_aligned() {
    let glb_bytes = export_shape(&model("synthetic_minimal.sod")).expect("export");
    let glb = parse_glb(&glb_bytes);

    assert_eq!(glb.json_len % 4, 0);
    assert_eq!(glb.bin_len % 4, 0);
    assert_eq!(glb.json["asset"]["version"], "2.0");
    assert_eq!(glb.json["asset"]["generator"], "stunt-reel stunt-gltf");
    assert_eq!(glb.json["extensionsUsed"][0], "KHR_materials_unlit");
    assert_eq!(
        glb.json["buffers"][0]["byteLength"]
            .as_u64()
            .map(to_usize)
            .unwrap(),
        glb.bin_len
    );

    // JSON padding is spaces; BIN padding is zeros.
    let json_chunk = &glb_bytes[20..20 + glb.json_len];
    let trimmed = json_chunk.trim_ascii_end();
    assert!(trimmed.ends_with(b"}"));
    assert!(json_chunk[trimmed.len()..].iter().all(|&b| b == b' '));
    for view in glb.array("bufferViews") {
        assert_eq!(view["byteOffset"].as_u64().unwrap() % 4, 0);
        let target = view["target"].as_u64().unwrap();
        assert!(target == 34962 || target == 34963);
    }

    let material = &glb.array("materials")[0];
    assert_eq!(material["doubleSided"], true);
    assert!(material["extensions"]["KHR_materials_unlit"].is_object());

    let summary = summarize(&glb_bytes).expect("summary");
    assert_eq!(summary.nodes, glb.array("nodes").len());
    assert_eq!(summary.meshes, glb.array("meshes").len());
    assert_eq!(summary.bytes, glb_bytes.len());
}

#[test]
fn accessors_match_the_model_and_bounds_are_exact() {
    let ir = model("synthetic_minimal.sod");
    let glb = parse_glb(&export_shape(&ir).expect("export"));

    assert_eq!(glb.array("nodes").len(), ir.nodes.len());
    assert_eq!(glb.array("meshes").len(), mesh_nodes(&ir).len());

    let mesh0 = 0;
    let position = glb.primitive_accessor(mesh0, "POSITION");
    let normal = glb.primitive_accessor(mesh0, "NORMAL");
    let color = glb.primitive_accessor(mesh0, "COLOR_0");
    assert_eq!(glb.accessor_bytes(position).1, ir.vertices.len());
    assert_eq!(glb.accessor_bytes(normal).1, ir.vertices.len());
    assert_eq!(glb.accessor_bytes(color).1, ir.vertices.len());

    let positions = glb.floats(position);
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in positions.as_chunks::<3>().0 {
        for axis in 0..3 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
        }
    }
    let as_f32 = |v: &Value| -> Vec<f32> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().map(to_f32).unwrap())
            .collect()
    };
    let accessor = &glb.array("accessors")[position];
    assert_eq!(as_f32(&accessor["min"]), min);
    assert_eq!(as_f32(&accessor["max"]), max);

    // Positions and normals are copied unchanged ([I1]); decal positions are lifted
    // ([I5], `decal_slice_is_lifted_toward_its_front_on_export`).
    for (i, v) in ir.vertices.iter().enumerate() {
        if v.flags & DECAL_FLAG_BIT == 0 {
            assert_eq!(positions[i * 3..i * 3 + 3], v.position);
        }
    }
    let normals = glb.floats(normal);
    for (i, v) in ir.vertices.iter().enumerate() {
        assert_eq!(normals[i * 3..i * 3 + 3], v.normal);
    }

    // Each mesh reads exactly its slice of the consolidated index buffer.
    for (mesh_index, (_, _, _, index_offset, index_count, _)) in mesh_nodes(&ir).iter().enumerate()
    {
        let indices = glb.indices(
            glb.array("meshes")[mesh_index]["primitives"][0]["indices"]
                .as_u64()
                .map(to_usize)
                .unwrap(),
        );
        let start = *index_offset as usize;
        assert_eq!(indices, ir.indices[start..start + *index_count as usize]);
        assert!(indices.iter().all(|&i| (i as usize) < ir.vertices.len()));
    }
}

#[test]
fn vertex_colors_are_the_palette_colors() {
    let ir = model("synthetic_minimal.sod");
    let glb = parse_glb(&export_shape(&ir).expect("export"));
    let colors = glb.floats(glb.primitive_accessor(0, "COLOR_0"));
    assert_eq!(colors.len(), ir.vertices.len() * 4);
    for (i, v) in ir.vertices.iter().enumerate() {
        let (r, g, b) = get_palette_rgb_float(v.palette_index);
        assert_eq!(colors[i * 4..i * 4 + 4], [r, g, b, 1.0], "vertex {i}");
    }
}

#[test]
fn decal_slice_is_lifted_toward_its_front_on_export() {
    let ir = model("synthetic_minimal.sod");
    let glb = parse_glb(&export_shape(&ir).expect("export"));
    let positions = glb.floats(glb.primitive_accessor(0, "POSITION"));

    let nodes = mesh_nodes(&ir);
    let base = nodes.iter().find(|n| !n.5).expect("base mesh");
    let decal = nodes.iter().find(|n| n.5).expect("decal mesh");
    // Decal slices own their vertices; they do not overlap the base slice.
    assert!(decal.1 >= base.1 + base.2);

    let base_vertex = &ir.vertices[base.1 as usize];
    // The shading normal is the edge cross product; the front (`FrontFace::Cw`) is opposite.
    let n = base_vertex.normal;
    let plane = |p: [f32; 3]| p[0] * n[0] + p[1] * n[1] + p[2] * n[2];
    let base_d = plane(base_vertex.position);
    for i in decal.1 as usize..(decal.1 + decal.2) as usize {
        let p = [positions[i * 3], positions[i * 3 + 1], positions[i * 3 + 2]];
        assert!(
            (plane(ir.vertices[i].position) - base_d).abs() < 1e-6,
            "decoded decal {i} lies in the base plane"
        );
        assert_eq!(
            ir.vertices[i].normal, n,
            "decal is coplanar with the base facet"
        );
        assert!(
            (plane(p) - base_d + EPSILON_DISPLACEMENT).abs() < 1e-5,
            "exported decal vertex {i} sits 0.001 m in front of the base plane"
        );
    }
    for i in base.1 as usize..(base.1 + base.2) as usize {
        let p = [positions[i * 3], positions[i * 3 + 1], positions[i * 3 + 2]];
        assert!(
            (plane(p) - base_d).abs() < 1e-5,
            "base facet stays on its plane"
        );
    }
}

#[test]
fn tap_model_exports_non_degenerate_triangles() {
    let ir = tap_model();
    let glb = parse_glb(&export_shape(&ir).expect("export"));
    let positions = glb.floats(glb.primitive_accessor(0, "POSITION"));
    let indices = glb.indices(
        glb.array("meshes")[0]["primitives"][0]["indices"]
            .as_u64()
            .map(to_usize)
            .unwrap(),
    );
    assert!(!indices.is_empty());
    assert_eq!(indices.len() % 3, 0);
    for tri in indices.as_chunks::<3>().0 {
        let p = |i: u32| Vec3::from_slice(&positions[i as usize * 3..i as usize * 3 + 3]);
        let area = (p(tri[1]) - p(tri[0]))
            .cross(p(tri[2]) - p(tri[0]))
            .length()
            * 0.5;
        assert!(area > 1e-3, "degenerate triangle {tri:?} (area {area})");
    }
}

#[test]
fn hierarchy_visibility_and_joints_are_preserved() {
    let mut ir = SodModelIr::new("TREE");
    let mut matrix = stunt_core::sod::IDENTITY_MATRIX;
    matrix[12] = 2.0;
    let root = ir.allocate_node(
        "ROOT",
        None,
        matrix,
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    let joint = ir.allocate_node(
        "PROP",
        Some(root),
        stunt_core::sod::IDENTITY_MATRIX,
        VisibilityCondition::LodDistanceSq(9.0),
        NodeKind::ArticulatedJoint {
            joint_tag: "PROPELLER".into(),
            rest_matrix: stunt_core::sod::IDENTITY_MATRIX,
            turn: None,
        },
    );
    ir.allocate_node(
        "TRI",
        Some(joint),
        stunt_core::sod::IDENTITY_MATRIX,
        VisibilityCondition::ActorState {
            mask: 3,
            expected: 1,
        },
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 3,
            index_offset: 0,
            index_count: 3,
            is_decal: false,
        },
    );
    for (i, x) in [0.0f32, 1.0, 0.0].into_iter().enumerate() {
        ir.vertices.push(SodVertex {
            position: [x, i as f32, 0.0],
            normal: [0.0, 0.0, 1.0],
            palette_index: 4,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        });
    }
    ir.indices = vec![0, 1, 2];

    let glb = parse_glb(&export_shape(&ir).expect("export"));
    let nodes = glb.array("nodes");
    assert_eq!(nodes.len(), 3);
    assert_eq!(glb.json["scenes"][0]["nodes"], serde_json::json!([0]));
    assert_eq!(nodes[0]["children"], serde_json::json!([1]));
    assert_eq!(nodes[1]["children"], serde_json::json!([2]));
    assert_eq!(nodes[0]["matrix"][12], 2.0);
    assert_eq!(nodes[1]["extras"]["joint_tag"], "PROPELLER");
    assert_eq!(nodes[1]["extras"]["visibility"], "LodDistanceSq(9.0)");
    assert_eq!(
        nodes[2]["extras"]["visibility"],
        "ActorState { mask: 3, expected: 1 }"
    );
    assert_eq!(nodes[2]["mesh"], 0);
    assert_eq!(nodes[0]["extras"]["visibility"], "Always");
}

#[test]
fn an_empty_model_is_an_error() {
    assert!(matches!(
        export_shape(&SodModelIr::new("EMPTY")),
        Err(GltfError::EmptyModel)
    ));
}

// ---- scene frames -------------------------------------------------------------------------

/// Append a full-form `INTERP` opcode authoring an `[I1]` position (DOS axes negate x and y).
fn push_interp(body: &mut Vec<u8>, opcode: u8, pos_i1: [f32; 3], rz_bam: u16) {
    body.push(opcode);
    for meters in [-pos_i1[0], -pos_i1[1], pos_i1[2]] {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "fixture positions are a few metres; truncating to 16.16 is the encoding"
        )]
        let fixed = (meters * 65536.0) as i32;
        body.extend_from_slice(&fixed.to_le_bytes());
    }
    for bam in [rz_bam, 0, 0] {
        body.extend_from_slice(&bam.to_le_bytes());
    }
}

/// A one-slice film: camera at `eye` in slot 0, then one actor per `(shape_id, position)`.
fn film(eye: [f32; 3], actors: &[(u16, [f32; 3])]) -> Vec<u8> {
    let mut body = vec![0x9B, u8::try_from(actors.len() + 1).unwrap()];
    body.extend_from_slice(&[0x00, SIF_EXISTS | SIF_MOVES | SIF_ROTATES, 0x90]);
    for (i, (shape_id, _)) in actors.iter().enumerate() {
        body.push(1 + u8::try_from(i).unwrap());
        body.push(SIF_EXISTS | SIF_DRAW | SIF_MOVES | SIF_ROTATES);
        body.extend_from_slice(&shape_id.to_le_bytes());
    }
    push_interp(&mut body, 0x40, eye, 0);
    for (i, (_, pos)) in actors.iter().enumerate() {
        push_interp(&mut body, 0x41 + u8::try_from(i).unwrap(), *pos, 0x8000);
    }
    body.push(0xFF);

    let mut bytes = b"FILM".to_vec();
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.push(0);
    bytes.extend_from_slice(&body);
    bytes
}

/// A JSON integer the exporter wrote, as an index.
fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap()
}

/// A JSON number the exporter wrote from an `f32`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "glTF stores these values as f32"
)]
fn to_f32(x: f64) -> f32 {
    x as f32
}

/// An `.ALL` archive of `(resource id, payload)` chunks.
fn archive(chunks: &[(u16, &[u8])]) -> Vec<u8> {
    let n = chunks.len();
    let mut out = u16::try_from(n).unwrap().to_le_bytes().to_vec();
    for (id, _) in chunks {
        out.extend_from_slice(&id.to_le_bytes());
    }
    let mut offset = 2 + n * 6;
    for (_, data) in chunks {
        out.extend_from_slice(&u32::try_from(offset).unwrap().to_le_bytes());
        offset += data.len();
    }
    for (_, data) in chunks {
        out.extend_from_slice(data);
    }
    out
}

pub(crate) fn load(film: &[u8], all: &[u8]) -> FilmScene {
    FilmScene::load(&SceneInputs {
        film,
        shapes: Some(ShapeSource::Archive(all)),
        anchors: None,
        world: WorldSource::default(),
        paint_actors: false,
        close_seams: false,
        stand_ins: None,
    })
    .expect("load")
    .0
}

#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
fn assert_camera_matches(glb: &Glb, camera: &ViewCamera) {
    let cam_node = glb.node_named("Camera").expect("camera node");
    let cam = &glb.array("cameras")[cam_node["camera"].as_u64().map(to_usize).unwrap()];
    assert_eq!(cam["type"], "perspective", "camera type");
    let perspective = &cam["perspective"];
    let expected = camera.fov_degrees.clamp(1.0, 160.0).to_radians();
    assert!(
        (perspective["yfov"].as_f64().map(to_f32).unwrap() - expected).abs() < 1e-6,
        "yfov is the clamped lens angle"
    );
    assert!(
        (perspective["aspectRatio"].as_f64().unwrap() - 320.0 / 200.0).abs() < 1e-6,
        "aspect ratio is 320:200"
    );
    assert!(
        (perspective["znear"].as_f64().unwrap() - 0.1).abs() < 1e-6,
        "znear"
    );
    assert!(
        (perspective["zfar"].as_f64().unwrap() - 20_000.0).abs() < 1e-3,
        "zfar"
    );

    let translation: Vec<f32> = cam_node["translation"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().map(to_f32).unwrap())
        .collect();
    assert_eq!(translation, camera.eye, "camera node sits at the eye");

    let q: Vec<f32> = cam_node["rotation"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().map(to_f32).unwrap())
        .collect();
    let rotation = Quat::from_xyzw(q[0], q[1], q[2], q[3]);
    let view = (Vec3::from(camera.target) - Vec3::from(camera.eye)).normalize();
    assert!(
        (rotation * Vec3::NEG_Z - view).length() < 1e-4,
        "camera node looks at the target"
    );
}

#[expect(
    clippy::indexing_slicing,
    reason = "test helper outside #[test]: an out-of-range index is the assertion failure"
)]
fn assert_actors_match(glb: &Glb, scene: &FilmScene, tick: f32) {
    let frame = scene.frame(tick);
    assert!(!frame.actors.is_empty(), "frame at tick {tick} has actors");
    for (i, actor) in frame.actors.iter().enumerate() {
        let node = glb
            .node_named(&format!("actor_{i}_shape_{}", actor.shape_id))
            .expect("actor node");
        let matrix: Vec<f32> = node["matrix"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().map(to_f32).unwrap())
            .collect();
        assert_eq!(matrix, actor.world_matrix, "actor {i} matrix");
        assert_eq!(
            node["extras"]["state_mask"], actor.state_mask,
            "actor {i} state mask"
        );
        assert_eq!(
            node["extras"]["shape_id"], actor.shape_id,
            "actor {i} shape id"
        );
        assert!(
            (node["extras"]["distance"].as_f64().map(to_f32).unwrap() - actor.distance).abs()
                < 1e-4,
            "actor {i} distance"
        );
        assert!(
            node["children"].as_array().is_some_and(|c| !c.is_empty()),
            "actor {i} has a mesh child"
        );
    }
}

#[test]
fn timeline_frames_export_camera_and_actors() {
    let scene = load(
        &fixture("synthetic_timeline.flm"),
        &fixture("synthetic_minimal.all"),
    );
    for tick in [0.0, 7.0] {
        let glb = parse_glb(&export_scene_frame(&scene, tick).expect("export"));
        assert_camera_matches(&glb, &scene.frame(tick).view);
        assert_actors_match(&glb, &scene, tick);
        assert!(glb.node_named("WORLD").is_none());
    }
    // Tick 7 lies between slices (ticks 2 and 12): the interpolated position is exported.
    let frame = scene.frame(7.0);
    assert_ne!(
        frame.actors[0].world_matrix,
        scene.frame(0.0).actors[0].world_matrix
    );
}

#[test]
fn actors_sharing_a_shape_share_meshes_and_accessors() {
    let film = film(
        [0.0, 0.0, 10.0],
        &[(7, [3.0, 0.0, 0.0]), (7, [0.0, 4.0, 10.0])],
    );
    let sod = fixture("synthetic_minimal.sod");
    let scene = load(&film, &archive(&[(7, &sod)]));
    let glb = parse_glb(&export_scene_frame(&scene, 0.0).expect("export"));

    let ir = model("synthetic_minimal.sod");
    let single = parse_glb(&export_shape(&ir).expect("shape"));
    assert_eq!(glb.array("meshes").len(), mesh_nodes(&ir).len());
    let primitives = |g: &Glb| -> Vec<Value> {
        g.array("meshes")
            .iter()
            .map(|m| m["primitives"].clone())
            .collect()
    };
    assert_eq!(primitives(&glb), primitives(&single));
    assert_eq!(
        glb.array("accessors").len(),
        single.array("accessors").len()
    );
    assert_eq!(
        glb.array("bufferViews").len(),
        single.array("bufferViews").len()
    );

    let roots = glb.json["scenes"][0]["nodes"].as_array().unwrap();
    let first = glb.node_named("actor_0_shape_7").expect("actor 0");
    let second = glb.node_named("actor_1_shape_7").expect("actor 1");
    assert_ne!(
        first["children"], second["children"],
        "subtrees are per instance"
    );
    let find = |name: &str| {
        roots
            .iter()
            .map(|r| r.as_u64().map(to_usize).unwrap())
            .find(|&i| glb.array("nodes")[i]["name"] == name)
            .unwrap()
    };
    let meshes = glb.meshes_under(find("actor_0_shape_7"));
    assert_eq!(meshes.len(), mesh_nodes(&ir).len());
    assert_eq!(meshes, glb.meshes_under(find("actor_1_shape_7")));
    assert_actors_match(&glb, &scene, 0.0);
}

#[test]
fn actors_with_different_shapes_get_separate_meshes() {
    let film = film(
        [0.0, 0.0, 10.0],
        &[(7, [3.0, 0.0, 0.0]), (8, [0.0, 4.0, 10.0])],
    );
    let minimal = fixture("synthetic_minimal.sod");
    let tap = fixture("synthetic_tap.sod");
    let anchors = fixture("synthetic_anchors.bin");
    let all = archive(&[(7, &minimal), (8, &tap)]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        film: &film,
        shapes: Some(ShapeSource::Archive(&all)),
        anchors: Some(&anchors),
        world: WorldSource::default(),
        paint_actors: false,
        close_seams: false,
        stand_ins: None,
    })
    .expect("load");
    let glb = parse_glb(&export_scene_frame(&scene, 0.0).expect("export"));
    let roots = glb.json["scenes"][0]["nodes"].as_array().unwrap();
    let under = |i: usize| glb.meshes_under(roots[i].as_u64().map(to_usize).unwrap());
    let (a, b) = (under(1), under(2));
    assert!(a.iter().all(|m| !b.contains(m)));
}

#[test]
fn camera_rotation_maps_minus_z_to_the_view_direction() {
    let cases = [
        ([0.0, 0.0, 10.0], [0.0, 0.0, 0.0], 0.0),
        ([1.0, 2.0, 3.0], [-4.0, 0.5, -9.0], 0.0),
        ([0.0, 10.0, 0.0], [0.0, 0.0, 0.5], 0.3),
        ([5.0, 1.0, 5.0], [0.0, 1.0, 0.0], -1.2),
        ([0.0, 0.0, 0.0], [0.0, 5.0, 0.0], 0.0),
        ([0.0, 5.0, 0.0], [0.0, 0.0, 0.0], 0.7),
    ];
    for (eye, target, roll) in cases {
        let camera = ViewCamera {
            eye,
            target,
            fov_degrees: 45.0,
            roll_radians: roll,
            view_matrix: None,
        };
        let q = camera_rotation(&camera);
        let rotation = Quat::from_xyzw(q[0], q[1], q[2], q[3]);
        assert!((rotation.length() - 1.0).abs() < 1e-5);
        let view = (Vec3::from(target) - Vec3::from(eye)).normalize();
        assert!(
            (rotation * Vec3::NEG_Z - view).length() < 1e-4,
            "{eye:?} -> {target:?}"
        );
        // The camera's +X stays right-handed with respect to its up and view axes.
        let right = rotation * Vec3::X;
        let up = rotation * Vec3::Y;
        assert!((right.cross(up) - (-view)).length() < 1e-4);
    }
}

#[test]
fn camera_roll_rotates_up_about_the_view_axis() {
    let level = ViewCamera {
        eye: [0.0, 0.0, 0.0],
        target: [0.0, 0.0, -1.0],
        fov_degrees: 45.0,
        roll_radians: 0.0,
        view_matrix: None,
    };
    let q = camera_rotation(&level);
    assert!(Quat::from_xyzw(q[0], q[1], q[2], q[3]).angle_between(Quat::IDENTITY) < 1e-5);

    // Roll rotates +Y about the forward axis (-Z) by +90 degrees, as the renderer does: +X.
    let rolled = ViewCamera {
        roll_radians: std::f32::consts::FRAC_PI_2,
        ..level
    };
    let q = camera_rotation(&rolled);
    let up = Quat::from_xyzw(q[0], q[1], q[2], q[3]) * Vec3::Y;
    assert!((up - Vec3::X).length() < 1e-5, "{up:?}");
}

/// The glTF camera node's rotation is the inverse of the renderer's view rotation, so the
/// two must agree on straight-up and straight-down views with and without roll, and on views
/// either side of the renderer's vertical threshold.
#[test]
fn camera_rotation_matches_the_renderer_on_vertical_views() {
    let cases = [
        ([0.0, 5.0, 0.0], [0.0, 0.0, 0.0], 0.0),
        ([0.0, 5.0, 0.0], [0.0, 0.0, 0.0], 0.7),
        ([0.0, 5.0, 0.0], [0.0, 10.0, 0.0], 0.0),
        ([0.0, 5.0, 0.0], [0.0, 10.0, 0.0], -0.7),
        // 1e-4 off vertical is inside `VERTICAL_SIN2`; 2e-3 is outside it.
        ([0.0, 0.0, 0.0], [1.0e-4, 1.0, 0.0], 0.7),
        ([0.0, 0.0, 0.0], [2.0e-3, 1.0, 0.0], 0.7),
    ];
    // Straight down with a quarter turn of heading, which only the view words hold.
    let turned = stunt_core::sod::view_matrix([0, 0xC000, 0x4000], 0x0100);
    let down = ([0.0, 5.0, 0.0], [0.0, 0.0, 0.0], 0.0);
    let cases = cases
        .map(|case| (case, None))
        .into_iter()
        .chain([(down, Some(turned))]);
    for ((eye, target, roll), view_matrix) in cases {
        let camera = ViewCamera {
            eye,
            target,
            fov_degrees: 45.0,
            roll_radians: roll,
            view_matrix,
        };
        let mut controller = CameraController::default();
        controller.set_authored_transform(camera);
        let expected = Mat3::from_mat4(controller.compute_view_rotation()).transpose();
        let q = camera_rotation(&camera);
        let actual = Mat3::from_quat(Quat::from_xyzw(q[0], q[1], q[2], q[3]));
        let error = (actual - expected)
            .to_cols_array()
            .into_iter()
            .map(f32::abs)
            .fold(0.0f32, f32::max);
        assert!(
            error < 1e-5,
            "eye {eye:?} target {target:?} roll {roll}: {actual} vs {expected}"
        );
    }
}

#[test]
fn world_is_exported_as_an_identity_node() {
    let film = film([0.0, 0.0, 10.0], &[(7, [3.0, 0.0, 0.0])]);
    let anchors = fixture("synthetic_anchors.bin");
    // A MAP.BIN of one patch after the 2-byte list head: in use, color 4, anchors 0, 1, 2.
    let mut patch = vec![0u8; 2 + 30];
    patch[2..4].copy_from_slice(&0x01FFu16.to_le_bytes());
    patch[12] = 4;
    patch[14..16].copy_from_slice(&3i16.to_le_bytes());
    for (j, v) in [0u16, 1, 2].iter().enumerate() {
        patch[16 + j * 2..18 + j * 2].copy_from_slice(&v.to_le_bytes());
    }
    let all = archive(&[(7, &fixture("synthetic_minimal.sod"))]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        film: &film,
        shapes: Some(ShapeSource::Archive(&all)),
        anchors: Some(&anchors),
        world: WorldSource::Placed(PlacedIsland {
            map: Some(&patch),
            ..PlacedIsland::default()
        }),
        paint_actors: false,
        close_seams: false,
        stand_ins: None,
    })
    .expect("load");

    let glb = parse_glb(&export_scene_frame(&scene, 0.0).expect("export"));
    let world = glb.node_named("WORLD").expect("WORLD node");
    assert!(world.get("matrix").is_none(), "identity transform");
    assert!(world.get("translation").is_none());
    let world_index = glb
        .array("nodes")
        .iter()
        .position(|n| n["name"] == "WORLD")
        .unwrap();
    assert!(!glb.meshes_under(world_index).is_empty());
    // Scene order: camera, WORLD, actors.
    assert_eq!(glb.json["scenes"][0]["nodes"][1], world_index);
    assert_actors_match(&glb, &scene, 0.0);
}

/// A world whose gated prop stands behind an `SP_1NODE` gate, kept out of its mesh as a
/// node over a shared, list-ranked mesh, after a baked base triangle.
fn unbaked_prop_world() -> World {
    use stunt_core::world::{SharedMesh, UnbakedNode, UnbakedProps};

    let vertex = |position: [f32; 3], list_rank: u32| SodVertex {
        position,
        normal: [0.0, 0.0, 1.0],
        palette_index: 40,
        flags: 0,
        scenery_class: SCENERY_PROP,
        decal_tie: 0,
        list_rank,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let identity = Mat4::IDENTITY.to_cols_array();
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    ir.vertices = vec![
        vertex([-5.0, 0.0, -5.0], 0),
        vertex([5.0, 0.0, -5.0], 0),
        vertex([0.0, 0.0, 5.0], 0),
    ];
    ir.indices = vec![0, 2, 1];
    let base = ir.allocate_node(
        "WORLD_BASE",
        None,
        identity,
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 3,
            index_offset: 0,
            index_count: 3,
            is_decal: false,
        },
    );
    let gate = ir.allocate_node(
        "WORLD_LOD",
        Some(base),
        identity,
        VisibilityCondition::LodBranch {
            point: [3.0, 0.0, 0.0],
            ext: 10,
            splitdist: 105,
            near: true,
        },
        NodeKind::TransformGroup,
    );
    let node = ir.allocate_node(
        "WORLD_GATED",
        Some(gate),
        identity,
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 3,
            vertex_count: 0,
            index_offset: 3,
            index_count: 0,
            is_decal: false,
        },
    );
    let props = UnbakedProps {
        meshes: vec![SharedMesh {
            shape: 7,
            authored: false,
            vertices: vec![
                vertex([-1.0, 0.0, 0.0], 1),
                vertex([1.0, 0.0, 0.0], 2),
                vertex([0.0, 2.0, 0.0], 3),
            ],
            indices: vec![0, 2, 1],
            rank_sphere: Some(([0.0, 1.0, 0.0], 1.5)),
        }],
        nodes: vec![UnbakedNode {
            node,
            mesh: 0,
            pos: [3.0, 5.1, 0.0],
            base_y: 0.1,
            rank_sphere_at: 0,
        }],
    };
    World {
        face_replays: stunt_core::world::WorldFaceReplays::default(),
        terrain_runs: Vec::new(),
        ground_order: stunt_core::world::GroundOrder::default(),
        bounds: props.baked_extent(&ir).unwrap(),
        unbaked: props,
        ir,
        terrain_patches: 0,
        props_placed: 1,
        scenery_stop: None,
        terrain: TerrainSurface::default(),
        tap_failures: Vec::new(),
        view_facing: Vec::new(),
        gate_nodes: Vec::new(),
        prop_runs: Vec::new(),
        placements: PlacementRecords::default(),
    }
}

/// A scene whose world keeps a gated prop out of its mesh exports the same `.glb`, as a frame
/// and as a film, as the scene whose world holds the mesh expanded (`World::baked`).
/// `stunt_core`'s `expanding_the_unbaked_props_gives_the_baked_world` proves that expansion is
/// the mesh the bake builds, which makes this an oracle for the export of the baked world.
#[test]
fn a_world_with_unbaked_props_exports_as_its_baked_world() {
    let unbaked = unbaked_prop_world();
    let (ir, prop_runs) = unbaked.baked();
    assert!(ir.vertices.len() > unbaked.ir.vertices.len());
    let baked = World {
        face_replays: stunt_core::world::WorldFaceReplays::default(),
        ir,
        prop_runs,
        unbaked: stunt_core::world::UnbakedProps::default(),
        ..unbaked.clone()
    };
    let eye = [0.0, 3.0, 12.0];
    let unbaked = scene_of(unbaked, HashMap::new(), eye);
    let baked = scene_of(baked, HashMap::new(), eye);
    assert_eq!(
        export_scene_frame(&unbaked, 0.0).expect("export"),
        export_scene_frame(&baked, 0.0).expect("export")
    );
    let options = || stunt_gltf::FilmExportOptions {
        first_tick: 0,
        last_tick: 0,
        lens_pointer: true,
    };
    assert_eq!(
        stunt_gltf::export_film(&unbaked, options())
            .expect("export")
            .bytes,
        stunt_gltf::export_film(&baked, options())
            .expect("export")
            .bytes
    );
}

/// A scene whose world holds `props` as its view-facing draws and no baked geometry, with
/// `shapes` as its shape table; the camera looks along `-Z` at the origin from `eye`.
fn view_facing_scene(
    shapes: &[(u16, &SodModelIr)],
    props: &[(u16, [f32; 3])],
    eye: [f32; 3],
) -> FilmScene {
    let shapes: HashMap<u16, SodModelIr> =
        shapes.iter().map(|&(id, ir)| (id, ir.clone())).collect();
    let world = World {
        face_replays: stunt_core::world::WorldFaceReplays::default(),
        terrain_runs: Vec::new(),
        ground_order: stunt_core::world::GroundOrder::default(),
        unbaked: stunt_core::world::UnbakedProps::default(),
        ir: SodModelIr::new("EMPTY"),
        terrain_patches: 0,
        props_placed: props.len(),
        bounds: ShapeExtent {
            min: [0.0; 3],
            max: [0.0; 3],
            radius: 0.0,
        },
        scenery_stop: None,
        terrain: TerrainSurface::default(),
        tap_failures: Vec::new(),
        view_facing: props
            .iter()
            .map(|&(shape, position)| FacingProp {
                shape,
                position,
                node: GateNode::ROOT,
                reach: None,
            })
            .collect(),
        gate_nodes: Vec::new(),
        prop_runs: Vec::new(),
        placements: PlacementRecords::default(),
    };
    scene_of(world, shapes, eye)
}

/// A scene of `world` with `shapes` as its shape table; the camera looks along `-Z` at the
/// origin from `eye`.
fn scene_of(world: World, shapes: HashMap<u16, SodModelIr>, eye: [f32; 3]) -> FilmScene {
    let record = TrajectoryRecord {
        tick: 0,
        camera: CameraTransform {
            eye,
            target: [0.0, 0.0, 0.0],
            fov_degrees: 42.673_717,
            roll_radians: 0.0,
            ..CameraTransform::default()
        },
        actors: Vec::new(),
        audio_cues: Vec::new(),
        palette: PaletteControls::default(),
        bank: Default::default(),
    };
    let timeline = FilmTimeline::new(
        vec![SliceKeyframe {
            record,
            tick: 0,
            tick_duration: 1,
        }],
        Vec::new(),
    );
    FilmScene::new(timeline, shapes, Some(world))
}

/// `G05`: a scene frame's view-facing props are exported one node each under a `VIEW_FACING`
/// root beside `WORLD`, and two props of one shape share that shape's meshes. The second prop
/// stands far outside the view, since a `.glb` has no fixed view to cull against.
#[test]
fn view_facing_props_export_under_a_root_beside_the_world() {
    let ir = model("synthetic_minimal.sod");
    let shape = 7u16;
    let positions = [[2.0, 0.0, 0.0], [900.0, 0.0, 0.0]];
    let scene = view_facing_scene(
        &[(shape, &ir)],
        &[(shape, positions[0]), (shape, positions[1])],
        [0.0, 0.0, 10.0],
    );
    let frame = scene.frame(0.0);
    assert_eq!(frame.view_facing.len(), 2, "both props face the view");
    let glb = parse_glb(&export_scene_frame(&scene, 0.0).expect("export"));

    let roots: Vec<usize> = glb.json["scenes"][0]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_u64().map(to_usize).unwrap())
        .collect();
    let index_of = |name: &str| -> usize {
        glb.array("nodes")
            .iter()
            .position(|n| n["name"] == name)
            .unwrap_or_else(|| panic!("{name}"))
    };
    let world = index_of("WORLD");
    let facing = index_of("VIEW_FACING");
    assert!(
        roots.contains(&world) && roots.contains(&facing),
        "WORLD and VIEW_FACING are scene roots: {roots:?}"
    );

    let children = glb.array("nodes")[facing]["children"].as_array().unwrap();
    assert_eq!(children.len(), 2, "one node per view-facing prop");
    for (i, prop) in frame.view_facing.iter().enumerate() {
        let name = format!("view_facing_{i}_shape_{shape}");
        let node = glb.node_named(&name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(
            children[i].as_u64().map(to_usize),
            Some(index_of(&name)),
            "{name} is under VIEW_FACING"
        );
        let matrix: Vec<f32> = node["matrix"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().map(to_f32).unwrap())
            .collect();
        assert_eq!(
            &matrix[12..15],
            &prop.position[..],
            "{name} translation is its world position"
        );
        assert_eq!(node["extras"]["shape_id"], shape, "{name} shape id");
    }

    // One copy of the shape's mesh assets serves both props.
    let single = parse_glb(&export_shape(&ir).expect("shape"));
    assert_eq!(glb.array("meshes").len(), mesh_nodes(&ir).len());
    assert_eq!(
        glb.array("accessors").len(),
        single.array("accessors").len()
    );
    assert_eq!(
        glb.array("bufferViews").len(),
        single.array("bufferViews").len()
    );
    let first = glb.meshes_under(index_of(&format!("view_facing_0_shape_{shape}")));
    let second = glb.meshes_under(index_of(&format!("view_facing_1_shape_{shape}")));
    assert_eq!(first.len(), mesh_nodes(&ir).len());
    assert_eq!(first, second, "both props reference the shared meshes");
}

/// The view slot draws only its shadow, which the export does not carry: its draw is in the
/// frame but has no node, while the actor beside it keeps its own.
#[test]
fn a_view_slots_shadow_only_draw_is_not_exported() {
    let moving = SIF_EXISTS | SIF_MOVES | SIF_ROTATES;
    let mut body = vec![0x9B, 2];
    // Slot 0 is the camera and carries a shape and a shadow; slot 1 is an ordinary actor.
    body.extend_from_slice(&[0x00, moving | SIF_DRAW | SIF_SHADOW]);
    body.extend_from_slice(&7u16.to_le_bytes());
    body.push(0x90);
    body.extend_from_slice(&[0x01, moving | SIF_DRAW]);
    body.extend_from_slice(&7u16.to_le_bytes());
    push_interp(&mut body, 0x40, [0.0, 0.0, 10.0], 0);
    push_interp(&mut body, 0x41, [3.0, 0.0, 0.0], 0x8000);
    body.push(0xFF);
    let mut film = b"FILM".to_vec();
    film.extend_from_slice(&0u16.to_le_bytes());
    film.push(0);
    film.extend_from_slice(&body);

    let sod = fixture("synthetic_minimal.sod");
    let scene = load(&film, &archive(&[(7, &sod)]));
    let frame = scene.frame(0.0);
    let flags: Vec<bool> = frame.actors.iter().map(|a| a.shadow_only).collect();
    assert_eq!(flags, [true, false], "the view slot's draw is shadow-only");

    let glb = parse_glb(&export_scene_frame(&scene, 0.0).expect("export"));
    assert!(glb.node_named("actor_0_shape_7").is_none());
    assert!(glb.node_named("actor_1_shape_7").is_some());
    // The camera and the one actor are the scene's roots.
    assert_eq!(glb.json["scenes"][0]["nodes"].as_array().unwrap().len(), 2);
}

#[test]
fn frame_without_actors_still_has_a_camera() {
    let film = film([0.0, 0.0, 10.0], &[]);
    let (scene, _) = FilmScene::load(&SceneInputs {
        film: &film,
        shapes: None,
        anchors: None,
        world: WorldSource::default(),
        paint_actors: false,
        close_seams: false,
        stand_ins: None,
    })
    .expect("load");
    let bytes = export_scene_frame(&scene, 0.0).expect("export");
    let glb = parse_glb(&bytes);
    assert_eq!(glb.array("nodes").len(), 1);
    assert!(glb.bin.is_empty());
    assert_eq!(summarize(&bytes).unwrap().meshes, 0);
}

/// A vertex for the decal-line fixtures: `flags` picks decal or line.
fn flagged_vertex(position: [f32; 3], flags: u8) -> SodVertex {
    SodVertex {
        position,
        normal: [0.0, 0.0, 1.0],
        palette_index: 40,
        flags,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    }
}

/// A model of `vertices` indexed in order, one mesh node per `(first, count, is_decal)` run.
fn meshes_ir(vertices: Vec<SodVertex>, meshes: &[(u32, u32, bool)]) -> SodModelIr {
    let mut ir = SodModelIr::new("DECAL_LINES");
    ir.indices = (0..u32::try_from(vertices.len()).unwrap()).collect();
    ir.vertices = vertices;
    for (k, &(first, count, is_decal)) in meshes.iter().enumerate() {
        ir.allocate_node(
            format!("MESH{k}"),
            None,
            Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: first,
                vertex_count: count,
                index_offset: first,
                index_count: count,
                is_decal,
            },
        );
    }
    ir
}

/// The three vertices of a line quad from `a` to `b` (third corner `side`).
fn line_quad(a: [f32; 3], b: [f32; 3], side: [f32; 3]) -> [SodVertex; 3] {
    [
        flagged_vertex(a, VERTEX_FLAG_LINE),
        flagged_vertex(b, VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_END),
        flagged_vertex(side, VERTEX_FLAG_LINE | VERTEX_FLAG_LINE_SIDE),
    ]
}

/// Exported positions of `ir`'s vertices.
fn exported_positions(ir: &SodModelIr) -> Vec<[f32; 3]> {
    let glb = parse_glb(&export_shape(ir).expect("export"));
    glb.floats(glb.primitive_accessor(0, "POSITION"))
        .as_chunks::<3>()
        .0
        .to_vec()
}

/// Asserts each of `indices` exported at `expected` of its decoded position.
fn assert_lifted(
    positions: &[[f32; 3]],
    indices: &[usize],
    expected: impl Fn([f32; 3]) -> [f32; 3],
    vertices: &[SodVertex],
    what: &str,
) {
    for &i in indices {
        let (Some(&got), Some(v)) = (positions.get(i), vertices.get(i)) else {
            panic!("{what} {i} is not exported");
        };
        let want = expected(v.position);
        assert!(
            got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-6),
            "{what} {i}: {got:?}, want {want:?}"
        );
    }
}

/// A screen line on a decal triangle is lifted along that triangle's front, as far as the
/// triangle: both stay in front of the base facet (`[I5]`, #1323).
#[test]
fn a_line_on_a_decal_is_lifted_with_it() {
    // A facet in z = 0 facing +z (vertices 0 to 2), a decal triangle on it (3 to 5), and a
    // line from vertex 6 to vertex 7 on the decal.
    let mut vertices = vec![
        flagged_vertex([0.0, 0.0, 0.0], 0),
        flagged_vertex([0.0, 1.0, 0.0], 0),
        flagged_vertex([1.0, 0.0, 0.0], 0),
        flagged_vertex([0.1, 0.1, 0.0], DECAL_FLAG_BIT),
        flagged_vertex([0.1, 0.9, 0.0], DECAL_FLAG_BIT),
        flagged_vertex([0.9, 0.1, 0.0], DECAL_FLAG_BIT),
    ];
    vertices.extend(line_quad([0.2, 0.2, 0.0], [0.7, 0.2, 0.0], [0.2, 0.3, 0.0]));
    let ir = meshes_ir(vertices.clone(), &[(0, 3, false), (3, 6, true)]);
    let up = |p: [f32; 3]| [p[0], p[1], p[2] + EPSILON_DISPLACEMENT];
    let positions = exported_positions(&ir);
    assert_lifted(&positions, &[3, 4, 5], up, &vertices, "decal vertex");
    assert_lifted(&positions, &[6, 7], up, &vertices, "line endpoint");
}

/// One decal slice can hold decals in two planes (a run of decal polygons of one
/// visibility); a line on the second is lifted along that decal's front, not the first's.
#[test]
fn a_line_is_lifted_along_the_decal_whose_plane_holds_it() {
    // Decal A in z = 0 facing +z (0 to 2), decal B in x = 0 facing +x (3 to 5), and a line
    // on B (6 to 8), all in one decal slice.
    let mut vertices = vec![
        flagged_vertex([0.1, 0.1, 0.0], DECAL_FLAG_BIT),
        flagged_vertex([0.1, 0.9, 0.0], DECAL_FLAG_BIT),
        flagged_vertex([0.9, 0.1, 0.0], DECAL_FLAG_BIT),
        flagged_vertex([0.0, 0.1, 0.1], DECAL_FLAG_BIT),
        flagged_vertex([0.0, 0.1, 0.9], DECAL_FLAG_BIT),
        flagged_vertex([0.0, 0.9, 0.1], DECAL_FLAG_BIT),
    ];
    vertices.extend(line_quad([0.0, 0.2, 0.2], [0.0, 0.2, 0.7], [0.0, 0.3, 0.2]));
    let ir = meshes_ir(vertices.clone(), &[(0, 9, true)]);
    let out = |p: [f32; 3]| [p[0] + EPSILON_DISPLACEMENT, p[1], p[2]];
    let positions = exported_positions(&ir);
    assert_lifted(&positions, &[3, 4, 5], out, &vertices, "decal B vertex");
    assert_lifted(&positions, &[6, 7], out, &vertices, "line endpoint");
}

/// A line decal whose visibility differs from its decal's lands in a slice of its own,
/// with no filled triangle; it is lifted along the front of the decal in the earlier slice.
#[test]
fn a_line_alone_in_its_slice_is_lifted_with_its_decal() {
    let mut vertices = vec![
        flagged_vertex([0.1, 0.1, 0.0], DECAL_FLAG_BIT),
        flagged_vertex([0.1, 0.9, 0.0], DECAL_FLAG_BIT),
        flagged_vertex([0.9, 0.1, 0.0], DECAL_FLAG_BIT),
    ];
    vertices.extend(line_quad([0.2, 0.2, 0.0], [0.7, 0.2, 0.0], [0.2, 0.3, 0.0]));
    let ir = meshes_ir(vertices.clone(), &[(0, 3, true), (3, 3, true)]);
    let up = |p: [f32; 3]| [p[0], p[1], p[2] + EPSILON_DISPLACEMENT];
    assert_lifted(
        &exported_positions(&ir),
        &[3, 4],
        up,
        &vertices,
        "line endpoint",
    );
}

/// A dot on a decal triangle is lifted with it, as a line endpoint is (`[I5]`, #1688). The dot
/// is one line quad whose corners have a zero normal, so it exports as a `POINTS` index.
#[test]
fn a_dot_on_a_decal_is_lifted_with_it() {
    let mut vertices = vec![
        flagged_vertex([0.0, 0.0, 0.0], 0),
        flagged_vertex([0.0, 1.0, 0.0], 0),
        flagged_vertex([1.0, 0.0, 0.0], 0),
        flagged_vertex([0.1, 0.1, 0.0], DECAL_FLAG_BIT),
        flagged_vertex([0.1, 0.9, 0.0], DECAL_FLAG_BIT),
        flagged_vertex([0.9, 0.1, 0.0], DECAL_FLAG_BIT),
    ];
    let mut dot = line_quad([0.3, 0.3, 0.0], [0.3, 0.3, 0.0], [0.3, 0.3, 0.0]);
    for v in &mut dot {
        v.normal = [0.0; 3];
    }
    vertices.extend(dot);
    let ir = meshes_ir(
        vertices.clone(),
        &[(0, 3, false), (3, 3, true), (6, 3, true)],
    );
    let up = |p: [f32; 3]| [p[0], p[1], p[2] + EPSILON_DISPLACEMENT];
    assert_lifted(&exported_positions(&ir), &[6], up, &vertices, "dot point");
}

/// A `ZLINETO` line (raw points 0 to 1) and a triangle (points 0, 1, 2) at scale 1.0.
fn line_and_triangle() -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 3, 0];
    for c in [0i16, 0, 0, -10, 0, 0, 0, -10, 0] {
        words.push(c.cast_unsigned());
    }
    words.extend([OP_LINECOL, 33, OP_MOVETO, 0, OP_ZLINETO, 12]);
    words.extend([OP_COLOR, 9, OP_POLYZ, 3, 0, 12, 24, OP_RETURN]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "LINE", None, DecodeMode::Strict).expect("line shape")
}

#[test]
fn a_screen_line_exports_as_a_lines_primitive() {
    let glb = parse_glb(&export_shape(&line_and_triangle()).expect("export"));
    let primitives = glb.array("meshes")[0]["primitives"]
        .as_array()
        .unwrap()
        .clone();
    let positions = glb.floats(glb.primitive_accessor(0, "POSITION"));
    let p = |i: u32| Vec3::from_slice(&positions[i as usize * 3..i as usize * 3 + 3]);
    let of_mode = |mode: u64| {
        let primitive = primitives.iter().find(|q| q["mode"] == mode).unwrap();
        glb.indices(primitive["indices"].as_u64().map(to_usize).unwrap())
    };
    // One segment from the first point to the second, 10 m long.
    let lines = of_mode(1);
    assert_eq!(lines.len(), 2);
    assert!(
        (p(lines[0]) - Vec3::ZERO).length() < 1e-3,
        "{:?}",
        p(lines[0])
    );
    assert!((p(lines[1]) - Vec3::new(10.0, 0.0, 0.0)).length() < 1e-3);
    // The triangle keeps its area; the line's zero-area quad is not among the triangles.
    let triangles = of_mode(4);
    assert_eq!(triangles.len(), 3);
    let area = (p(triangles[1]) - p(triangles[0]))
        .cross(p(triangles[2]) - p(triangles[0]))
        .length();
    assert!(area > 1.0, "{area}");
}

/// A line vertex keeps the vector to its segment's other end in the IR (10 m here), but
/// exports a unit `NORMAL` along it, since glTF requires unit normals (issue #1130).
#[test]
fn a_screen_line_exports_unit_normals_along_its_segment() {
    let glb = parse_glb(&export_shape(&line_and_triangle()).expect("export"));
    let normals = glb.floats(glb.primitive_accessor(0, "NORMAL"));
    for n in normals.chunks(3) {
        let n = Vec3::from_slice(n);
        assert!((n.length() - 1.0).abs() < 1e-5, "{n:?}");
    }
    let along_x = normals
        .chunks(3)
        .filter(|n| (Vec3::from_slice(n).x.abs() - 1.0).abs() < 1e-5)
        .count();
    assert_eq!(
        along_x, 4,
        "the line quad's four corners point along the segment"
    );
}

/// A dot at raw point 0 in `LINECOL` 218, then the `line_and_triangle` line and triangle, at
/// scale 1.0. The dot's corners carry a zero `normal`, as `OP_DOT`'s quad does.
fn dot_line_and_triangle() -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 3, 0];
    for c in [0i16, 0, 0, -10, 0, 0, 0, -10, 0] {
        words.push(c.cast_unsigned());
    }
    words.extend([OP_LINECOL, 218, OP_DOT, 0, OP_MOVETO, 0, OP_ZLINETO, 12]);
    words.extend([OP_COLOR, 9, OP_POLYZ, 3, 0, 12, 24, OP_RETURN]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "DOTLINE", None, DecodeMode::Strict).expect("dot shape")
}

/// A model whose only drawing is one dot at raw point 0 in `LINECOL` 218, at scale 1.0.
pub(crate) fn dot_only() -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 2, 0];
    for c in [0i16, 0, 0, -10, 0, 0] {
        words.push(c.cast_unsigned());
    }
    words.extend([OP_LINECOL, 218, OP_DOT, 0, OP_RETURN]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "DOT", None, DecodeMode::Strict).expect("dot shape")
}

/// A dot exports as one `POINTS` index at its own vertex, in its palette colour, beside the
/// `LINES` segment and the triangle, which keep their own primitives (#1688).
#[test]
fn a_dot_exports_as_a_points_primitive_in_its_palette_colour() {
    let glb = parse_glb(&export_shape(&dot_line_and_triangle()).expect("export"));
    let primitives = glb.array("meshes")[0]["primitives"]
        .as_array()
        .unwrap()
        .clone();
    let positions = glb.floats(glb.primitive_accessor(0, "POSITION"));
    let colors = glb.floats(glb.primitive_accessor(0, "COLOR_0"));
    let of_mode = |mode: u64| {
        let primitive = primitives.iter().find(|q| q["mode"] == mode).unwrap();
        glb.indices(primitive["indices"].as_u64().map(to_usize).unwrap())
    };
    let points = of_mode(0);
    assert_eq!(points.len(), 1, "one index per dot");
    let at = points[0] as usize;
    assert!(
        Vec3::from_slice(&positions[at * 3..at * 3 + 3]).length() < 1e-3,
        "the dot sits on raw point 0"
    );
    let (r, g, b) = get_palette_rgb_float(218);
    assert_eq!(colors[at * 4..at * 4 + 4], [r, g, b, 1.0]);
    // The real segment (raw points 0 to 1) and the triangle keep their primitives.
    assert_eq!(of_mode(1).len(), 2);
    assert_eq!(of_mode(4).len(), 3);
}

/// A model of only dots exports one `POINTS` primitive and no `LINES` primitive.
#[test]
fn a_model_of_only_dots_exports_no_lines_primitive() {
    let glb = parse_glb(&export_shape(&dot_only()).expect("export"));
    let primitives = glb.array("meshes")[0]["primitives"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(primitives.len(), 1);
    assert_eq!(primitives[0]["mode"], 0);
    let indices = glb.indices(primitives[0]["indices"].as_u64().map(to_usize).unwrap());
    assert_eq!(indices.len(), 1);
}

/// One `OP_PERFDISK` of radius 40 about raw point 0, its normal along +z, at scale 1.0.
fn disc() -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 2, 0];
    for c in [0i16, 0, 0, 0, 0, -20] {
        words.push(c.cast_unsigned());
    }
    words.extend([OP_COLOR, 9, OP_PERFDISK, 0, 40, 12, OP_RETURN]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "DISC", None, DecodeMode::Strict).expect("disc shape")
}

/// A disc's rim vertices keep the vector to its centre in the IR, but export the unit front
/// normal of their face: one face looks along +z, the other along -z.
#[test]
fn a_disc_exports_its_faces_front_normals() {
    let glb = parse_glb(&export_shape(&disc()).expect("export"));
    let positions = glb.floats(glb.primitive_accessor(0, "POSITION"));
    let normals = glb.floats(glb.primitive_accessor(0, "NORMAL"));
    let at = |data: &[f32], i: u32| Vec3::from_slice(&data[i as usize * 3..i as usize * 3 + 3]);
    let primitive = &glb.array("meshes")[0]["primitives"][0];
    let triangles = glb.indices(primitive["indices"].as_u64().map(to_usize).unwrap());
    assert_eq!(triangles.len(), 2 * 62 * 3, "two 64-gons");
    let mut sides = [0usize; 2];
    for tri in triangles.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| at(&positions, i));
        let front = (c - a).cross(b - a).normalize();
        for &i in tri {
            assert!((at(&normals, i) - front).length() < 1e-4, "vertex {i}");
        }
        sides[usize::from(front.z > 0.0)] += 1;
    }
    assert_eq!(sides, [62, 62], "one face for each side");
}

/// A sphere, drawn by the renderer from four corner markers, exports as an icosahedron about
/// its centre: 20 outward faces on 12 vertices at its radius, in its colour.
#[test]
fn a_sphere_exports_as_an_icosahedron() {
    let ir = model("synthetic_sphere.sod");
    let corner = ir.vertices[0];
    let centre = Vec3::from(corner.position) + Vec3::from(corner.normal);
    let radius = Vec3::from(corner.normal).length() / 3f32.sqrt();
    let glb = parse_glb(&export_shape(&ir).expect("export"));
    let positions = glb.floats(glb.primitive_accessor(0, "POSITION"));
    let normals = glb.floats(glb.primitive_accessor(0, "NORMAL"));
    let colors = glb.floats(glb.primitive_accessor(0, "COLOR_0"));
    let at = |data: &[f32], i: u32, n: usize| {
        Vec3::from_slice(&data[i as usize * n..i as usize * n + 3])
    };
    let primitive = &glb.array("meshes")[0]["primitives"][0];
    let triangles = glb.indices(primitive["indices"].as_u64().map(to_usize).unwrap());
    assert_eq!(triangles.len(), 20 * 3, "twenty faces");
    let mut used = triangles.clone();
    used.sort_unstable();
    used.dedup();
    assert_eq!(used.len(), 12, "on twelve vertices");
    let (r, g, b) = get_palette_rgb_float(corner.palette_index);
    for tri in triangles.as_chunks::<3>().0 {
        let [a, b_, c] = tri.map(|i| at(&positions, i, 3));
        let outward = (b_ - a).cross(c - a);
        assert!(outward.dot(a - centre) > 0.0, "{tri:?} winds outward");
        for &i in tri {
            let p = at(&positions, i, 3);
            assert!(((p - centre).length() - radius).abs() < 1e-4, "vertex {i}");
            assert!((at(&normals, i, 3) - (p - centre) / radius).length() < 1e-4);
            assert_eq!(at(&colors, i, 4), Vec3::new(r, g, b));
        }
    }
}

/// An `OP_BLOCK` of half-side 5 about `(2, 3, 4)`, drawn by the renderer as a screen square,
/// exports as an axis-aligned cube about its centre: 12 outward faces on 8 vertices at
/// `centre ± 5` on each axis, in its colour, whose corners are its own tetrahedron's.
#[test]
fn a_block_exports_as_an_axis_aligned_cube() {
    let centre = Vec3::new(2.0, 3.0, 4.0);
    let half = 5.0f32;
    let corners = [
        [1.0f32, 1.0, 1.0],
        [1.0, -1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [-1.0, 1.0, -1.0],
    ];
    let vertices: Vec<SodVertex> = corners
        .iter()
        .map(|c| {
            let offset = Vec3::from(*c) * half;
            SodVertex {
                position: (centre + offset).to_array(),
                normal: (-offset).to_array(),
                palette_index: 45,
                flags: VERTEX_FLAG_BLOCK,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            }
        })
        .collect();
    let mut ir = SodModelIr::new("BLOCK");
    ir.vertices = vertices;
    ir.indices = vec![0, 1, 2, 0, 2, 3];
    ir.allocate_node(
        "BLOCK".to_owned(),
        None,
        Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 4,
            index_offset: 0,
            index_count: 6,
            is_decal: false,
        },
    );
    let glb = parse_glb(&export_shape(&ir).expect("export"));
    let positions = glb.floats(glb.primitive_accessor(0, "POSITION"));
    let normals = glb.floats(glb.primitive_accessor(0, "NORMAL"));
    let at = |data: &[f32], i: u32| Vec3::from_slice(&data[i as usize * 3..i as usize * 3 + 3]);
    let primitive = &glb.array("meshes")[0]["primitives"][0];
    let triangles = glb.indices(primitive["indices"].as_u64().map(to_usize).unwrap());
    assert_eq!(triangles.len(), 12 * 3, "six quads, two faces each");
    let mut used = triangles.clone();
    used.sort_unstable();
    used.dedup();
    assert_eq!(used.len(), 8, "on eight vertices");
    for tri in triangles.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| at(&positions, i));
        let outward = (b - a).cross(c - a);
        assert!(outward.dot(a - centre) > 0.0, "{tri:?} winds outward");
        for &i in tri {
            let p = at(&positions, i) - centre;
            assert!(
                p.to_array().iter().all(|d| (d.abs() - half).abs() < 1e-4),
                "vertex {i}: {p:?}"
            );
            assert!(
                (at(&normals, i) - p.normalize()).length() < 1e-4,
                "vertex {i}"
            );
        }
    }
}

/// An open model's mesh decal exports lifted off the face it lies on (`[I5]`).
#[test]
fn an_open_models_mesh_decal_is_lifted_off_its_face() {
    let shape = open_model_shape(&decalled_prop());
    let glb = parse_glb(&export_shape(&shape).expect("export"));
    let primitives = glb.json["meshes"]
        .as_array()
        .expect("meshes")
        .iter()
        .map(|m| m["primitives"].as_array().expect("primitives").len())
        .sum::<usize>();
    let mut heights: Vec<f32> = (0..primitives)
        .flat_map(|p| {
            glb.floats(glb.primitive_accessor(p, "POSITION"))
                .as_chunks::<3>()
                .0
                .iter()
                .map(|v| v[1])
                .collect::<Vec<_>>()
        })
        .collect();
    heights.sort_by(f32::total_cmp);
    heights.dedup();
    assert_eq!(heights, [0.0, EPSILON_DISPLACEMENT]);
}

/// A floor square with a smaller square decal on it, two metres a side.
fn decalled_prop() -> PropOpenModel {
    let square = |half: f32, colour: u8| {
        let [a, b, c, d] =
            [[-half, -half], [-half, half], [half, half], [half, -half]].map(|[x, z]| [x, 0.0, z]);
        [([a, b, c], colour), ([a, c, d], colour)]
    };
    PropOpenModel {
        id: 1,
        min: [-1.0, 0.0, -1.0],
        max: [1.0, 0.0, 1.0],
        class: PropClass::Other,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        mesh: Some(OpenModelMesh {
            triangles: [square(1.0, 10), square(0.5, 20)].concat(),
            decals: 2,
            under_decals: vec![0, 1],
            ..OpenModelMesh::default()
        }),
        colour: None,
        dressing: None,
        scatter: None,
    }
}
