//! Builds a plane's open-model triangle data from a `PlaneSpec` row, for a web viewer.

use stunt_core::contracts::palette::get_palette_rgb;
use stunt_core::contracts::shape::{GouraudPolygon, NodeKind, SodModelIr, VERTEX_FLAG_DISC};
use stunt_core::world::{PlaneSpec, PropClass, PropOpenModel, open_model_shape};

/// The most wings a plane row may hold.
const MAX_WINGS: usize = 8;
/// The most engines a plane row may hold.
const MAX_ENGINES: usize = 8;

/// A plane mesh ready to upload: triangle vertices, indices and articulated joints.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaneMesh {
    /// Vertex positions, three floats each.
    pub positions: Vec<f32>,
    /// Unit vertex normals, three floats each; empty unless the mesh was built smooth.
    pub normals: Vec<f32>,
    /// Palette RGB colours, three bytes each, one colour per position.
    pub colors: Vec<u8>,
    /// Triangle indices into `positions`.
    pub indices: Vec<u32>,
    /// Nine floats per articulated joint: pivot `xyz`, axis `xyz`, vertex offset and count, and the
    /// angle-bank operand that turns it (`0x14` a propeller, `0x18`/`0x1A` landing gear).
    pub joints: Vec<f32>,
}

/// The share of the box's diagonal a marking is lifted further off the face it paints, on top of
/// the lift the model gives it.
const DECAL_LIFT: f32 = 0.002;

/// Lifts each decal node's vertices further off the face it paints along their normals, since the
/// web viewer has no ordered decal pass (`[I5]`) to draw markings over their faces.
fn lift_decals(ir: &mut SodModelIr, min: [f32; 3], max: [f32; 3]) {
    let diagonal = min
        .iter()
        .zip(max)
        .map(|(lo, hi)| (hi - lo).powi(2))
        .sum::<f32>()
        .sqrt();
    let lift = DECAL_LIFT * diagonal;
    let ranges: Vec<_> = ir
        .nodes
        .iter()
        .filter_map(|node| match node.kind {
            NodeKind::Mesh {
                vertex_offset,
                vertex_count,
                is_decal: true,
                ..
            } => vertex_offset
                .checked_add(vertex_count)
                .map(|end| vertex_offset as usize..end as usize),
            _ => None,
        })
        .collect();
    for range in ranges {
        for vertex in ir.vertices.get_mut(range).into_iter().flatten() {
            for (p, n) in vertex.position.iter_mut().zip(vertex.normal) {
                *p += n * lift;
            }
        }
    }
}

/// Parses one plane row from JSON or TOML.
///
/// JSON input is a `PlaneSpec` object. TOML input is either a bare row or a file holding exactly
/// one `[[recipe]]` entry (its `params` are the spec); a legacy one-entry `[[plane]]` file still
/// parses. In the wrapped forms `id` is ignored.
///
/// # Errors
/// Returns an error when the text is not a JSON or TOML row, or when the row has a field
/// `PlaneSpec` does not know.
pub fn parse_row(row: &str) -> Result<PlaneSpec, String> {
    let text = row.trim();
    if text.starts_with('{') {
        let mut value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let object = value
            .as_object_mut()
            .ok_or("a plane row must be a JSON object")?;
        object.remove("id");
        return serde_json::from_value(value).map_err(|e| e.to_string());
    }
    let mut table: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
    for key in ["recipe", "plane"] {
        if let Some(entries) = table.remove(key) {
            let mut rows = entries
                .as_array()
                .cloned()
                .ok_or("the row entry must be an array of tables")?;
            if rows.len() != 1 {
                return Err(format!("expected exactly one entry, found {}", rows.len()));
            }
            let Some(row) = rows.pop() else {
                return Err("expected exactly one entry, found none".to_owned());
            };
            let mut entry = row
                .as_table()
                .cloned()
                .ok_or("each entry must be a table")?;
            table = entry
                .remove("params")
                .and_then(|v| v.as_table().cloned())
                .unwrap_or(entry);
            break;
        }
    }
    table.remove("id");
    table
        .try_into::<PlaneSpec>()
        .map_err(|e: toml::de::Error| e.to_string())
}

/// Builds `spec` fitted to the `min`..`max` box.
///
/// `smooth` fills per-vertex normals and interpolates the Gouraud corners' palette colours;
/// otherwise `normals` is empty and each vertex takes its palette index's colour.
///
/// # Errors
/// Returns an error when an axis of the box is non-finite or its minimum is not below its
/// maximum, or when the spec has more than eight wings or more than eight engines.
pub fn plane_mesh(
    spec: &PlaneSpec,
    min: [f32; 3],
    max: [f32; 3],
    smooth: bool,
) -> Result<PlaneMesh, String> {
    check_box(min, max)?;
    if spec.wings.len() > MAX_WINGS {
        return Err(format!(
            "a plane row may hold at most {MAX_WINGS} wings, found {}",
            spec.wings.len()
        ));
    }
    if spec.engines.len() > MAX_ENGINES {
        return Err(format!(
            "a plane row may hold at most {MAX_ENGINES} engines, found {}",
            spec.engines.len()
        ));
    }
    let prop = PropOpenModel {
        id: 0,
        min,
        max,
        class: PropClass::Plane,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        plane: Some(spec.clone()),
        mesh: None,
        colour: None,
        dressing: None,
        scatter: None,
    };
    let mut ir = open_model_shape(&prop);
    lift_decals(&mut ir, min, max);
    let positions: Vec<f32> = ir.vertices.iter().flat_map(|v| v.position).collect();
    let mut colors: Vec<u8> = ir
        .vertices
        .iter()
        .flat_map(|v| {
            let (r, g, b) = get_palette_rgb(v.palette_index);
            [r, g, b]
        })
        .collect();
    let normals: Vec<f32> = if smooth {
        smooth_colors(&ir, &mut colors);
        smooth_normals(&ir).into_iter().flatten().collect()
    } else {
        Vec::new()
    };
    let joints: Vec<f32> = ir
        .joint_turns()
        .flat_map(|turn| {
            [
                turn.pivot[0],
                turn.pivot[1],
                turn.pivot[2],
                turn.axis[0],
                turn.axis[1],
                turn.axis[2],
                turn.vertex_offset as f32,
                turn.vertex_count as f32,
                f32::from(turn.operand),
            ]
        })
        .collect();
    Ok(PlaneMesh {
        positions,
        normals,
        colors,
        indices: ir.indices,
        joints,
    })
}

/// Rejects a box with a non-finite or non-increasing axis.
fn check_box(min: [f32; 3], max: [f32; 3]) -> Result<(), String> {
    for (axis, (&lo, &hi)) in min.iter().zip(&max).enumerate() {
        if !lo.is_finite() || !hi.is_finite() {
            return Err(format!("box axis {axis} must be finite: {lo}..{hi}"));
        }
        if lo >= hi {
            return Err(format!(
                "box minimum must be below its maximum on axis {axis}: {lo}..{hi}"
            ));
        }
    }
    Ok(())
}

/// Replaces each Gouraud corner's colour with its 8.8 shade's interpolated palette RGB.
fn smooth_colors(ir: &SodModelIr, colors: &mut [u8]) {
    for polygon in &ir.gouraud {
        for (k, &corner) in polygon.corners.iter().enumerate() {
            let Some(&value) = polygon.values.get(k) else {
                continue;
            };
            let index = u8::try_from(value >> 8).unwrap_or(u8::MAX);
            let low = get_palette_rgb(index);
            let high = get_palette_rgb(index.saturating_add(1));
            let fraction = f32::from(value & 0xFF) / 256.0;
            let rgb = [
                lerp_channel(low.0, high.0, fraction),
                lerp_channel(low.1, high.1, fraction),
                lerp_channel(low.2, high.2, fraction),
            ];
            let Some(base) = usize::try_from(corner).ok().and_then(|c| c.checked_mul(3)) else {
                continue;
            };
            let Some(end) = base.checked_add(3) else {
                continue;
            };
            if let Some(slot) = colors.get_mut(base..end) {
                slot.copy_from_slice(&rgb);
            }
        }
    }
}

/// One channel of a palette colour interpolated by `fraction`, rounded to the nearest level.
fn lerp_channel(low: u8, high: u8, fraction: f32) -> u8 {
    let value = f32::from(low) + (f32::from(high) - f32::from(low)) * fraction;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value is clamped to the u8 palette range before the cast"
    )]
    let rounded = value.round().clamp(0.0, 255.0) as u8;
    rounded
}

/// The per-vertex normals of `ir` with smooth corners and disc vertices resolved.
fn smooth_normals(ir: &SodModelIr) -> Vec<[f32; 3]> {
    let mut first_triangle = vec![None; ir.vertices.len()];
    for triangle in ir.indices.as_chunks::<3>().0 {
        let [a, b, c] = *triangle;
        let (Some(pa), Some(pb), Some(pc)) = (
            vertex_position(ir, a),
            vertex_position(ir, b),
            vertex_position(ir, c),
        ) else {
            continue;
        };
        let normal = face_normal(pa, pb, pc);
        for corner in [a, b, c] {
            let Ok(slot) = usize::try_from(corner) else {
                continue;
            };
            if let Some(entry) = first_triangle.get_mut(slot)
                && entry.is_none()
            {
                *entry = Some(normal);
            }
        }
    }
    let mut normals: Vec<[f32; 3]> = ir.vertices.iter().map(|v| v.normal).collect();
    for (index, vertex) in ir.vertices.iter().enumerate() {
        if vertex.flags & VERTEX_FLAG_DISC != 0
            && let Some(slot) = normals.get_mut(index)
        {
            *slot = first_triangle
                .get(index)
                .copied()
                .flatten()
                .unwrap_or([0.0, 1.0, 0.0]);
        }
    }
    for polygon in &ir.gouraud {
        let face = polygon_face_normal(ir, polygon);
        for (k, &corner) in polygon.corners.iter().enumerate() {
            let normal = polygon
                .normals
                .get(k)
                .copied()
                .filter(|n| !is_zero(*n))
                .unwrap_or(face);
            let Ok(slot) = usize::try_from(corner) else {
                continue;
            };
            if let Some(dst) = normals.get_mut(slot) {
                *dst = normal;
            }
        }
    }
    normals
}

/// The unit normal of a Gouraud polygon's first three corners, or up when it has none.
fn polygon_face_normal(ir: &SodModelIr, polygon: &GouraudPolygon) -> [f32; 3] {
    let Some(&[a, b, c]) = polygon.corners.get(..3) else {
        return [0.0, 1.0, 0.0];
    };
    let (Some(pa), Some(pb), Some(pc)) = (
        vertex_position(ir, a),
        vertex_position(ir, b),
        vertex_position(ir, c),
    ) else {
        return [0.0, 1.0, 0.0];
    };
    face_normal(pa, pb, pc)
}

/// The position of vertex `index`, when the index is in the model.
fn vertex_position(ir: &SodModelIr, index: u32) -> Option<[f32; 3]> {
    ir.vertices
        .get(usize::try_from(index).ok()?)
        .map(|v| v.position)
}

/// The unit normal of triangle `a`-`b`-`c`, or up when it has no area.
fn face_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if length > 0.0 {
        [n[0] / length, n[1] / length, n[2] / length]
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// Whether `normal` is zero, within the precision an authored normal is written at.
fn is_zero(normal: [f32; 3]) -> bool {
    normal
        .iter()
        .all(|&component| component.abs() <= f32::EPSILON)
}
