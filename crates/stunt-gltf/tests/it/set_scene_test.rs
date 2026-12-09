#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration tests assert by panicking, and their helpers sit outside #[test] fns"
)]
//! glTF export of a set scene: the island and one node per stored `.SET` prop.
//!
//! Everything is synthetic: the fixture SOD supplies the shapes, so nothing depends on
//! `corpus/`.

use serde_json::{Value, json};
use stunt_core::contracts::SodModelIr;
use stunt_gltf::{SetPropNode, export_set_scene, export_shape};

use crate::export_test::{model, parse_glb};

/// One prop node with its transform and extras.
fn prop(
    slot: u16,
    shape_id: u16,
    shape: Option<&SodModelIr>,
    translation: [f32; 3],
    rotation: [f32; 4],
    extras: Value,
) -> SetPropNode<'_> {
    SetPropNode {
        slot,
        shape_id,
        shape,
        translation,
        rotation,
        extras,
    }
}

#[test]
fn world_and_props_export_with_their_names_transforms_and_extras() {
    let ir = model("synthetic_minimal.sod");
    let scene_extras = json!({
        "stuntreel_set": {"header": {"stunt_name": "TEST"}, "events": [], "sha256": "00"},
    });
    let props = [
        prop(
            0,
            7,
            Some(&ir),
            [1.0, 2.5, -3.0],
            [0.0, 0.0, 0.0, 1.0],
            json!({"stuntreel_slot": 0}),
        ),
        prop(
            2,
            9,
            None,
            [-4.0, 5.0, 6.0],
            [0.5, -0.25, 0.125, 0.75],
            json!({"stuntreel_slot": 2, "unresolved": true}),
        ),
    ];
    let glb =
        parse_glb(&export_set_scene(Some(&ir), &props, scene_extras.clone()).expect("export"));

    let world = glb.node_named("WORLD").expect("WORLD node");
    assert!(
        world["children"]
            .as_array()
            .is_some_and(|children| !children.is_empty()),
        "WORLD has the island's children"
    );

    let slot_0 = glb.node_named("slot_00").expect("slot 0 node");
    assert_eq!(slot_0["translation"], json!([1.0, 2.5, -3.0]));
    assert_eq!(slot_0["rotation"], json!([0.0, 0.0, 0.0, 1.0]));
    assert_eq!(slot_0["extras"], json!({"stuntreel_slot": 0}));
    assert!(
        slot_0["children"]
            .as_array()
            .is_some_and(|children| !children.is_empty()),
        "a resolved shape has its instantiated children"
    );

    let slot_2 = glb.node_named("slot_02").expect("slot 2 node");
    assert_eq!(slot_2["translation"], json!([-4.0, 5.0, 6.0]));
    assert_eq!(slot_2["rotation"], json!([0.5, -0.25, 0.125, 0.75]));
    assert_eq!(
        slot_2["extras"],
        json!({"stuntreel_slot": 2, "unresolved": true})
    );
    assert!(
        slot_2.get("children").is_none(),
        "an unresolved shape has no children"
    );

    assert_eq!(glb.json["scenes"][0]["extras"], scene_extras);
}

#[test]
fn props_sharing_a_shape_write_its_assets_once() {
    let ir = model("synthetic_minimal.sod");
    let single = parse_glb(&export_shape(&ir).expect("shape"));
    let props = [
        prop(
            0,
            7,
            Some(&ir),
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            json!({}),
        ),
        prop(
            1,
            7,
            Some(&ir),
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            json!({}),
        ),
    ];
    let glb = parse_glb(&export_set_scene(None, &props, json!({})).expect("export"));

    assert_eq!(glb.array("meshes").len(), single.array("meshes").len());
    assert_eq!(
        glb.array("accessors").len(),
        single.array("accessors").len()
    );
    assert_eq!(
        glb.array("bufferViews").len(),
        single.array("bufferViews").len()
    );
    assert!(glb.node_named("WORLD").is_none(), "no island was passed");
}
