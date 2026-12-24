//! WebAssembly bindings for the plane open model builder.

// Checked vertex range arithmetic only.
#![warn(clippy::arithmetic_side_effects)]

pub mod catalog;
pub mod mesh;

use wasm_bindgen::prelude::*;

use crate::mesh::{PlaneMesh, parse_row, plane_mesh};

/// A built plane mesh, exposed to JavaScript as typed arrays.
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct PlaneGeometry {
    mesh: PlaneMesh,
}

#[wasm_bindgen]
impl PlaneGeometry {
    /// The vertex positions, three floats each.
    #[must_use]
    pub fn positions(&self) -> Vec<f32> {
        self.mesh.positions.clone()
    }

    /// The unit vertex normals, three floats each; empty for a flat mesh.
    #[must_use]
    pub fn normals(&self) -> Vec<f32> {
        self.mesh.normals.clone()
    }

    /// The palette RGB colours, three bytes per vertex.
    #[must_use]
    pub fn colors(&self) -> Vec<u8> {
        self.mesh.colors.clone()
    }

    /// The triangle indices.
    #[must_use]
    pub fn indices(&self) -> Vec<u32> {
        self.mesh.indices.clone()
    }

    /// The articulated joints, nine floats each (see [`PlaneMesh::joints`]).
    #[must_use]
    pub fn joints(&self) -> Vec<f32> {
        self.mesh.joints.clone()
    }
}

/// Parses a plane row and builds its mesh fitted to the `min`..`max` box.
///
/// # Errors
/// Returns an error when `min` or `max` is not three floats, when the row does not parse, or
/// when the box or row is not a valid plane spec.
#[wasm_bindgen]
pub fn build_plane(
    row: &str,
    min: &[f32],
    max: &[f32],
    smooth: bool,
) -> Result<PlaneGeometry, JsError> {
    let Ok(min) = <[f32; 3]>::try_from(min) else {
        return Err(JsError::new("min must hold exactly three floats"));
    };
    let Ok(max) = <[f32; 3]>::try_from(max) else {
        return Err(JsError::new("max must hold exactly three floats"));
    };
    let spec = parse_row(row).map_err(|e| JsError::new(&e))?;
    let mesh = plane_mesh(&spec, min, max, smooth).map_err(|e| JsError::new(&e))?;
    Ok(PlaneGeometry { mesh })
}

/// Every committed `planes.toml` row with its `props/planes.toml` box, as JSON
/// (`[{id, aircraft, min, max, spec}]`).
///
/// # Errors
/// Returns an error when the compiled-in data does not parse.
#[wasm_bindgen]
pub fn committed_planes() -> Result<String, JsError> {
    catalog::committed_planes_json().map_err(|e| JsError::new(&e))
}

/// The plane row `row` (as [`build_plane`] reads it) written as one `planes.toml` entry.
///
/// # Errors
/// Returns an error when the row does not parse.
#[wasm_bindgen]
pub fn plane_row_toml(row: &str, id: u16, aircraft: &str) -> Result<String, JsError> {
    let spec = parse_row(row).map_err(|e| JsError::new(&e))?;
    catalog::plane_row_toml(id, aircraft, &spec).map_err(|e| JsError::new(&e))
}
