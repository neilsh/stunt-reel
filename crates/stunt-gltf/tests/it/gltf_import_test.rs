#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::default_trait_access,
    clippy::items_after_statements,
    reason = "integration tests assert by panicking, and their helpers sit outside #[test] fns"
)]
//! Independent validation of exported `.glb` bytes by re-importing them with the `gltf` crate.
//!
//! `export_test.rs` checks the writer against hand-parsed JSON and `summarize`; here the
//! reference importer parses and validates the same bytes (`Gltf::from_slice` runs the
//! validation pass and fails on any error). Inputs are the synthetic fixtures only.

use gltf::Gltf;
use stunt_core::anchor::parse_anchor_table;
use stunt_core::contracts::NodeKind;
use stunt_core::scene::{FilmScene, SceneInputs, ShapeSource};
use stunt_core::sod::{DecodeMode, decode_sod};
use stunt_gltf::{FilmExportOptions, export_film, export_scene_frame, export_shape};

fn fixture(name: &str) -> Vec<u8> {
    let dir = crate::test_support::workspace_root()
        .join("tests")
        .join("fixtures");
    std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("read {name}: {e}"))
}

/// Every triangle-list primitive of the document: positions, normals, colours and indices all
/// readable through the importer's accessor reader and mutually consistent.
fn check_primitives(gltf: &Gltf) -> usize {
    let blob = gltf.blob.as_deref().expect("GLB BIN chunk");
    let mut primitives = 0;
    for mesh in gltf.meshes() {
        for primitive in mesh.primitives() {
            primitives += 1;
            assert_eq!(
                primitive.mode(),
                gltf::mesh::Mode::Triangles,
                "primitive mode"
            );
            let reader = primitive.reader(|_| Some(blob));
            let positions: Vec<[f32; 3]> = reader.read_positions().expect("POSITION").collect();
            let normal_count = reader.read_normals().expect("NORMAL").count();
            let colors = reader.read_colors(0).expect("COLOR_0").into_rgba_f32();
            assert_eq!(normal_count, positions.len(), "one normal per position");
            assert_eq!(colors.count(), positions.len(), "one colour per position");
            let indices: Vec<u32> = reader.read_indices().expect("indices").into_u32().collect();
            assert_eq!(indices.len() % 3, 0, "indices form whole triangles");
            assert!(
                indices.iter().all(|&i| (i as usize) < positions.len()),
                "every index names a position"
            );
        }
    }
    primitives
}

#[test]
fn exported_shape_imports_and_validates() {
    let anchors = parse_anchor_table(&fixture("synthetic_anchors.bin"));
    for (file, anchors) in [
        ("synthetic_minimal.sod", None),
        ("synthetic_tap.sod", Some(anchors.as_slice())),
    ] {
        let ir = decode_sod(&fixture(file), "MODEL", anchors, DecodeMode::Strict)
            .expect("fixture model");
        let bytes = export_shape(&ir).expect("export");
        let gltf = Gltf::from_slice(&bytes).unwrap_or_else(|e| panic!("{file}: {e}"));

        let mesh_nodes = ir
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::Mesh { .. }))
            .count();
        assert_eq!(gltf.nodes().count(), ir.nodes.len(), "{file} nodes");
        assert_eq!(gltf.meshes().count(), mesh_nodes, "{file} meshes");
        assert_eq!(gltf.scenes().count(), 1);
        assert_eq!(gltf.materials().count(), 1);
        // POSITION, NORMAL and COLOR_0 are shared; each mesh has its own index accessor.
        assert_eq!(gltf.accessors().count(), 3 + mesh_nodes, "{file} accessors");
        assert_eq!(check_primitives(&gltf), mesh_nodes);
        assert!(
            gltf.document
                .extensions_used()
                .any(|e| e == "KHR_materials_unlit")
        );
    }
}

#[test]
fn exported_scene_frame_imports_and_validates() {
    let film = fixture("synthetic_timeline.flm");
    let all = fixture("synthetic_minimal.all");
    let (scene, _) = FilmScene::load(&SceneInputs {
        film: &film,
        shapes: Some(ShapeSource::Archive(&all)),
        anchors: None,
        map: None,
        scenery: None,
        scenery_detail: 1,
        paint_actors: false,
        open_models: None,
        open_model_props: None,
        open_model_scenery: &[],
        open_hills: &[],
    })
    .expect("load");

    for tick in [0.0, 7.0] {
        let bytes = export_scene_frame(&scene, tick).expect("export");
        let gltf = Gltf::from_slice(&bytes).unwrap_or_else(|e| panic!("tick {tick}: {e}"));

        let frame = scene.frame(tick);
        assert_eq!(gltf.cameras().count(), 1);
        let camera = gltf
            .nodes()
            .find(|n| n.name() == Some("Camera"))
            .expect("Camera");
        assert!(camera.camera().is_some());
        for (i, actor) in frame.actors.iter().enumerate() {
            let name = format!("actor_{i}_shape_{}", actor.shape_id);
            let node = gltf
                .nodes()
                .find(|n| n.name() == Some(name.as_str()))
                .unwrap_or_else(|| panic!("{name}"));
            // Importer-decoded transform equals the frame's world matrix.
            let m = node.transform().matrix();
            let flat: Vec<f32> = m.iter().flatten().copied().collect();
            assert_eq!(flat, actor.world_matrix, "{name}");
        }
        assert!(gltf.meshes().count() > 0);
        assert!(check_primitives(&gltf) >= gltf.meshes().count());
    }
}

#[test]
fn exported_film_animation_imports_and_validates() {
    let scene = FilmScene::load(&SceneInputs {
        film: &fixture("synthetic_timeline.flm"),
        shapes: Some(ShapeSource::Archive(&fixture("synthetic_minimal.all"))),
        anchors: None,
        map: None,
        scenery: None,
        scenery_detail: 1,
        paint_actors: false,
        open_models: None,
        open_model_props: None,
        open_model_scenery: &[],
        open_hills: &[],
    })
    .expect("load")
    .0;
    let options = FilmExportOptions {
        first_tick: 0,
        last_tick: scene.timeline().total_ticks(),
        // The `gltf` crate 1.4.1 rejects a pointer channel, which has no `node`.
        lens_pointer: false,
    };
    let bytes = export_film(&scene, options).expect("export").bytes;
    let gltf = Gltf::from_slice(&bytes).expect("validates");
    let blob = gltf.blob.as_deref().expect("GLB BIN chunk");
    let animation = gltf.animations().next().expect("one animation");
    let mut channels = 0;
    for channel in animation.channels() {
        channels += 1;
        let reader = channel.reader(|_| Some(blob));
        let times: Vec<f32> = reader.read_inputs().expect("inputs").collect();
        assert!(times.is_sorted_by(|a, b| a < b), "times increase");
        assert!(reader.read_outputs().is_some(), "outputs read");
    }
    assert!(channels >= 1, "the camera moves");
    assert!(check_primitives(&gltf) >= gltf.meshes().count());
}

/// A dot-only model re-imports as one `POINTS` primitive with one index (#1688). It is not
/// checked with `check_primitives`, which asserts triangle lists.
#[test]
fn a_dot_exports_as_a_points_primitive_that_imports() {
    let bytes = export_shape(&crate::export_test::dot_only()).expect("export");
    let gltf = Gltf::from_slice(&bytes).expect("validates");
    let blob = gltf.blob.as_deref().expect("GLB BIN chunk");
    let primitives: Vec<_> = gltf.meshes().flat_map(|m| m.primitives()).collect();
    assert_eq!(primitives.len(), 1);
    assert_eq!(primitives[0].mode(), gltf::mesh::Mode::Points);
    let reader = primitives[0].reader(|_| Some(blob));
    assert_eq!(
        reader.read_indices().expect("indices").into_u32().count(),
        1
    );
    assert!(reader.read_positions().is_some());
}
