//! Set-scene-to-glTF mapping: the island, then one node per stored `.SET` prop.
//!
//! All transforms are `[I1]` and copied unchanged. Each distinct shape's meshes and
//! accessors are written once, keyed by shape id, and shared by every prop using it; a prop
//! whose shape did not resolve becomes an empty node so its slot still appears.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use serde_json::{Value, json};
use stunt_core::contracts::SodModelIr;

use crate::GltfError;
use crate::glb::{GlbBuilder, num_array, object};
use crate::shape::{ShapeAssets, add_shape_assets, instantiate};

/// One prop node of a set scene.
#[derive(Debug)]
pub struct SetPropNode<'a> {
    /// The `.SET` prop slot, which names the node.
    pub slot: u16,
    /// The shape id the prop names.
    pub shape_id: u16,
    /// The decoded shape, or `None` for an empty node.
    pub shape: Option<&'a SodModelIr>,
    /// Translation in `[I1]` meters.
    pub translation: [f32; 3],
    /// Rotation `[x, y, z, w]` in `[I1]`.
    pub rotation: [f32; 4],
    /// The node's `extras`, written unchanged.
    pub extras: Value,
}

/// Exports the island and every prop as a `.glb`.
///
/// The scene holds, in order: a `WORLD` node with the world's instantiated children when
/// `world` is `Some`, then one `slot_{slot:02}` node per prop. Each prop node carries its
/// translation, rotation and extras. A prop whose shape is `None` has no children; every
/// other prop gets its shape's instantiated nodes, with the shape's assets written once per
/// `shape_id`. `scene_extras` becomes the glTF scene's `extras`.
///
/// # Errors
/// - [`GltfError::InvalidNodeReference`] if a model lists a child that is not in its arena.
/// - [`GltfError::TooLarge`] if the output would not fit the 4 GiB GLB container.
pub fn export_set_scene(
    world: Option<&SodModelIr>,
    props: &[SetPropNode<'_>],
    scene_extras: Value,
) -> Result<Vec<u8>, GltfError> {
    let mut builder = GlbBuilder::new();
    let mut roots = Vec::new();

    if let Some(world) = world {
        let assets = add_shape_assets(&mut builder, world)?;
        let children = instantiate(&mut builder, world, &assets)?;
        roots.push(builder.nodes.len());
        builder.nodes.push(object([
            ("name", Some(json!("WORLD"))),
            ("children", Some(json!(children))),
        ]));
    }

    let mut shared: HashMap<u16, ShapeAssets> = HashMap::new();
    for prop in props {
        let children = match prop.shape {
            Some(shape) => {
                let assets = match shared.entry(prop.shape_id) {
                    Entry::Occupied(entry) => entry.into_mut(),
                    Entry::Vacant(entry) => entry.insert(add_shape_assets(&mut builder, shape)?),
                };
                instantiate(&mut builder, shape, assets)?
            }
            None => Vec::new(),
        };
        roots.push(builder.nodes.len());
        builder.nodes.push(object([
            ("name", Some(json!(format!("slot_{:02}", prop.slot)))),
            ("translation", Some(num_array(&prop.translation))),
            ("rotation", Some(num_array(&prop.rotation))),
            ("extras", Some(prop.extras.clone())),
            ("children", (!children.is_empty()).then(|| json!(children))),
        ]));
    }

    builder.set_scene_extras(scene_extras);
    builder.finish(&roots)
}
