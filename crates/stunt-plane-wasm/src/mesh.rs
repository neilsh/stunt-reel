//! Builds a plane's triangle data from a `PlaneSpec` row with the `stunt-gen` `plane` recipe, for
//! a web viewer.

use stunt_core::world::OpenModelMesh;
use stunt_gen::Site;
use stunt_gen::recipes::plane::{Plane, PlaneSpec};

/// The most triangles a built plane may hold, fixed so that an edited plane is not cut short.
const BUDGET: u32 = 8_000;

/// A plane mesh ready to upload: triangle vertices, indices and articulated joints.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaneMesh {
    /// Vertex positions, three floats each, three vertices per triangle.
    pub positions: Vec<f32>,
    /// Unit vertex normals, three floats each.
    pub normals: Vec<f32>,
    /// The recipe's sRGB colours, three bytes each, one colour per position.
    pub colors: Vec<u8>,
    /// Triangle indices into `positions`.
    pub indices: Vec<u32>,
    /// Nine floats per articulated joint: pivot `xyz`, axis `xyz`, vertex offset and count, and the
    /// angle-bank operand that turns it (`0x14` a propeller, `0x18`/`0x1A` landing gear).
    pub joints: Vec<f32>,
}

/// The least share of the box's diagonal a marking is lifted further off the face it paints, on top
/// of the lift the recipe gives it, since the web viewer has no ordered decal pass (`[I5]`). Paint
/// laid later is lifted up to twice as far, so that it stays over the paint under it.
const DECAL_LIFT: f32 = 0.002;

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
/// `smooth` lights each corner by the recipe's own normals; otherwise every triangle takes one
/// normal, its face's.
///
/// # Errors
/// Returns an error when an axis of the box is non-finite or its minimum is not below its
/// maximum, or when the recipe refuses the row.
pub fn plane_mesh(
    spec: &PlaneSpec,
    min: [f32; 3],
    max: [f32; 3],
    smooth: bool,
) -> Result<PlaneMesh, String> {
    check_box(min, max)?;
    let site = Site {
        size: [max[0] - min[0], max[1] - min[1], max[2] - min[2]],
        seed: 0,
        budget: BUDGET,
    };
    let built = stunt_gen::build_params::<Plane>(spec, &site).map_err(|e| e.to_string())?;
    // The mesh stands on y = 0, centred on x and z.
    let at = [
        f32::midpoint(min[0], max[0]),
        min[1],
        f32::midpoint(min[2], max[2]),
    ];
    let diagonal = site.size.iter().map(|s| s * s).sum::<f32>().sqrt();
    Ok(upload(&built, at, DECAL_LIFT * diagonal, smooth))
}

/// `mesh` moved by `at` as three vertices per triangle, its decals lifted along their normals by
/// `lift` to twice `lift`, higher with each change of colour in the order they are laid.
fn upload(mesh: &OpenModelMesh, at: [f32; 3], lift: f32, smooth: bool) -> PlaneMesh {
    let first_decal = mesh.triangles.len().saturating_sub(mesh.decals);
    let layers = decal_layers(mesh.corner_colours.get(first_decal..).unwrap_or_default());
    let top = layers.last().copied().unwrap_or(0).max(1) as f32;
    let corners = mesh.triangles.len().saturating_mul(3);
    let floats = corners.saturating_mul(3);
    let mut positions = Vec::with_capacity(floats);
    let mut normals = Vec::with_capacity(floats);
    let mut colors = Vec::with_capacity(floats);
    for (index, (((triangle, _), corner_colours), corner_normals)) in mesh
        .triangles
        .iter()
        .zip(&mesh.corner_colours)
        .zip(&mesh.corner_normals)
        .enumerate()
    {
        let facet = face_normal(triangle[0], triangle[1], triangle[2]);
        let lift = index
            .checked_sub(first_decal)
            .and_then(|decal| layers.get(decal))
            .map_or(0.0, |&layer| lift * (1.0 + layer as f32 / top));
        for ((point, colour), &normal) in triangle.iter().zip(corner_colours).zip(corner_normals) {
            positions.extend(
                point
                    .iter()
                    .zip(at)
                    .zip(normal)
                    .map(|((p, o), n)| p + o + n * lift),
            );
            normals.extend(if smooth { normal } else { facet });
            colors.extend(colour);
        }
    }
    let joints = mesh
        .joints
        .iter()
        .flat_map(|joint| {
            let [x, y, z] = joint.pivot;
            let [ox, oy, oz] = at;
            let [ax, ay, az] = joint.axis;
            let offset = joint.triangles.start.saturating_mul(3);
            let count = joint.triangles.len().saturating_mul(3);
            [
                x + ox,
                y + oy,
                z + oz,
                ax,
                ay,
                az,
                offset as f32,
                count as f32,
                f32::from(joint.operand),
            ]
        })
        .collect();
    PlaneMesh {
        positions,
        normals,
        colors,
        indices: (0..).take(corners).collect(),
        joints,
    }
}

/// The paint layer of each decal, in the order they are laid: one more at each change of colour.
fn decal_layers(colours: &[[[u8; 3]; 3]]) -> Vec<usize> {
    let mut layer = 0usize;
    let mut last = colours.first();
    colours
        .iter()
        .map(|colour| {
            if last != Some(colour) {
                layer = layer.saturating_add(1);
                last = Some(colour);
            }
            layer
        })
        .collect()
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

#[cfg(test)]
mod tests {
    use stunt_core::world::OpenModelMesh;

    use super::{decal_layers, upload};

    #[test]
    fn paint_of_another_colour_takes_the_next_layer() {
        let blue = [[0, 0, 200]; 3];
        let white = [[255; 3]; 3];
        assert_eq!(
            decal_layers(&[blue, blue, white, white, blue]),
            [0, 0, 1, 1, 2]
        );
        assert!(decal_layers(&[]).is_empty());
    }

    #[test]
    fn paint_laid_later_is_lifted_over_the_paint_under_it() {
        let face = [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]];
        let mesh = OpenModelMesh {
            triangles: vec![(face, 0); 3],
            corner_colours: vec![[[0; 3]; 3], [[0, 0, 200]; 3], [[255; 3]; 3]],
            corner_normals: vec![[[0.0, 1.0, 0.0]; 3]; 3],
            decals: 2,
            ..OpenModelMesh::default()
        };
        let built = upload(&mesh, [0.0; 3], 0.01, true);
        let heights: Vec<f32> = built.positions.iter().skip(1).step_by(9).copied().collect();
        assert_eq!(heights, [0.0, 0.01, 0.02]);
    }
}
