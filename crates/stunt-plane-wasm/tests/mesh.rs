//! Integration tests for the native plane mesh builder.

#![expect(
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests read committed TOML fixtures from disk, and a panic names the malformed fixture"
)]

use std::fs;
use std::path::PathBuf;

use stunt_core::contracts::palette::get_palette_rgb;
use stunt_core::world::{PROPELLER_OPERAND, PlaneKind, PropClass, PropOpenModel, open_model_shape};
use stunt_plane_wasm::mesh::{parse_row, plane_mesh};

/// Reads a committed island data file.
fn read(name: &str) -> String {
    let path = PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo test sets CARGO_MANIFEST_DIR"),
    )
    .join("../../data/open")
    .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The `[[recipe]]` rows of the plane recipe file, as their `params` with the `id` kept.
fn plane_rows(text: &str) -> Vec<toml::Table> {
    rows(text, "recipe")
        .into_iter()
        .map(|mut row| {
            let id = row.remove("id");
            let mut params = row
                .remove("params")
                .and_then(|v| v.as_table().cloned())
                .expect("a plane row has params");
            if let Some(id) = id {
                params.insert("id".to_owned(), id);
            }
            params
        })
        .collect()
}

/// The `[[prop]]` rows of a `props/` group file.
fn prop_rows(text: &str) -> Vec<toml::Table> {
    rows(text, "prop")
}

/// The `[[name]]` tables of a TOML file.
fn rows(text: &str, name: &str) -> Vec<toml::Table> {
    let file: toml::Table = toml::from_str(text).unwrap();
    file.get(name)
        .and_then(toml::Value::as_array)
        .unwrap()
        .iter()
        .map(|value| value.as_table().unwrap().clone())
        .collect()
}

/// The `id` of a row.
fn id_of(row: &toml::Table) -> u16 {
    let id = row.get("id").and_then(toml::Value::as_integer).unwrap();
    u16::try_from(id).unwrap()
}

/// A row's `[f32; 3]` field.
fn array3(value: &toml::Value) -> [f32; 3] {
    let items = value.as_array().unwrap();
    [f32_of(&items[0]), f32_of(&items[1]), f32_of(&items[2])]
}

/// A TOML number as `f32`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the committed prop boxes are small values written as TOML floats"
)]
fn f32_of(value: &toml::Value) -> f32 {
    let number = value
        .as_float()
        .or_else(|| value.as_integer().map(|n| n as f64))
        .unwrap();
    number as f32
}

/// The row wrapped in a one-entry `[[recipe]]` file, as the plane recipe file writes it.
fn wrapped(row: &toml::Table) -> String {
    let mut params = row.clone();
    let id = params.remove("id").unwrap_or(toml::Value::Integer(0));
    let mut entry = toml::Table::new();
    entry.insert("id".to_owned(), id);
    entry.insert("recipe".to_owned(), toml::Value::String("plane".to_owned()));
    entry.insert("params".to_owned(), toml::Value::Table(params));
    let mut file = toml::Table::new();
    file.insert(
        "recipe".to_owned(),
        toml::Value::Array(vec![toml::Value::Table(entry)]),
    );
    toml::to_string(&file).unwrap()
}

/// The row as bare TOML, without its `id` key.
fn bare(row: &toml::Table) -> String {
    let mut row = row.clone();
    row.remove("id");
    toml::to_string(&row).unwrap()
}

#[test]
fn every_plane_row_builds_inside_its_prop_box() {
    let planes = plane_rows(&read("packs/stunt-gen/plane.toml"));
    let props = prop_rows(&read("props/planes.toml"));
    assert!(
        planes.len() >= 46,
        "plane.toml holds at least 46 rows, has {}",
        planes.len()
    );
    for row in &planes {
        let id = id_of(row);
        let prop = props
            .iter()
            .find(|prop| id_of(prop) == id)
            .unwrap_or_else(|| panic!("plane {id:#06x} has no prop"));
        let min = array3(prop.get("min").unwrap());
        let max = array3(prop.get("max").unwrap());
        let spec = parse_row(&wrapped(row)).unwrap_or_else(|e| panic!("plane {id:#06x}: {e}"));
        let mesh =
            plane_mesh(&spec, min, max, false).unwrap_or_else(|e| panic!("plane {id:#06x}: {e}"));
        assert_eq!(
            mesh.positions.len(),
            mesh.colors.len(),
            "plane {id:#06x} has one colour per position"
        );
        assert_eq!(
            mesh.positions.len() % 3,
            0,
            "plane {id:#06x} positions are xyz triples"
        );
        assert_eq!(
            mesh.colors.len() % 3,
            0,
            "plane {id:#06x} colours are rgb triples"
        );
        assert_eq!(
            mesh.joints.len() % 9,
            0,
            "plane {id:#06x} joints are nine floats each"
        );
        let vertices = mesh.positions.len() / 3;
        assert!(vertices > 0, "plane {id:#06x} has geometry");
        assert!(!mesh.indices.is_empty(), "plane {id:#06x} has indices");
        for &index in &mesh.indices {
            assert!(
                usize::try_from(index).unwrap() < vertices,
                "plane {id:#06x} index {index} is inside {vertices} vertices"
            );
        }
        // Markings are lifted off their faces by 1 cm plus a fifth of a percent of the box's
        // diagonal.
        let diagonal = (0..3)
            .map(|a| (max[a] - min[a]).powi(2))
            .sum::<f32>()
            .sqrt();
        let slack = 1e-3 + 0.002 * diagonal;
        for (vertex, position) in mesh.positions.as_chunks::<3>().0.iter().enumerate() {
            for axis in 0..3 {
                let value = position[axis];
                assert!(
                    value >= min[axis] - slack && value <= max[axis] + slack,
                    "plane {id:#06x} vertex {vertex} axis {axis} = {value} is outside \
                     {min:?}..{max:?}"
                );
            }
        }
    }
}

/// 0x7F09's position floats, indices and weighted position sum, which follows the corner order.
/// Repinned when its faces were turned outward (#3168) and when a loft's caps and points stopped
/// storing triangles with no area (#3186), when its gear legs were raised to the airframe
/// (#3277), and when the row's fuselage, wing and fin changed as the rows moved (#3621).
const PINNED_FLOATS: usize = 2772;
const PINNED_INDICES: usize = 1596;
const PINNED_SUM: f64 = 4_538.420_479;

#[test]
fn an_untouched_row_builds_as_before_pilots_and_wing_patterns() {
    // 0x7F09's mesh, pinned on the commit before #2349 added `pilot` and `pattern`: rows
    // without them must build the same.
    let row = plane_rows(&read("packs/stunt-gen/plane.toml"))
        .into_iter()
        .find(|row| id_of(row) == 0x7F09)
        .unwrap();
    let spec = parse_row(&wrapped(&row)).unwrap();
    let mesh = plane_mesh(&spec, [-2.2, -0.1, -2.0], [2.2, 1.5, 3.8], false).unwrap();
    let weighted: f64 = mesh
        .positions
        .iter()
        .zip((1..=7).cycle())
        .map(|(&p, w)| f64::from(p) * f64::from(w))
        .sum();
    assert_eq!(
        (mesh.positions.len(), mesh.indices.len()),
        (PINNED_FLOATS, PINNED_INDICES)
    );
    assert!(
        (weighted - PINNED_SUM).abs() < 1e-3,
        "weighted position sum {weighted}"
    );
}

#[test]
fn toml_and_json_rows_build_the_same_mesh_and_wrapped_form_parses() {
    let planes = plane_rows(&read("packs/stunt-gen/plane.toml"));
    let row = planes.first().unwrap();
    let wrapped = wrapped(row);
    let spec = parse_row(&wrapped).unwrap();
    assert_eq!(
        parse_row(&bare(row)).unwrap(),
        spec,
        "a bare row parses like a one-entry [[recipe]] file"
    );
    let json = serde_json::to_string(&spec).unwrap();
    let json_spec = parse_row(&json).unwrap();
    assert_eq!(json_spec, spec, "the JSON round trip keeps the spec");
    let min = [-4.0, -0.5, -6.0];
    let max = [4.0, 2.5, 7.0];
    assert_eq!(
        plane_mesh(&spec, min, max, true).unwrap(),
        plane_mesh(&json_spec, min, max, true).unwrap(),
        "TOML and JSON rows build the same mesh"
    );
}

#[test]
fn prop_preset_has_one_propeller_joint_and_jet_has_none() {
    let min = [-4.0, -0.5, -6.0];
    let max = [4.0, 2.5, 7.0];
    let prop = plane_mesh(&PlaneKind::Prop.spec(), min, max, false).unwrap();
    let vertices = prop.positions.len() as f32 / 3.0;
    let propellers = |joints: &[f32]| -> Vec<[f32; 9]> {
        joints
            .as_chunks::<9>()
            .0
            .iter()
            .filter(|p| (p[8] - f32::from(PROPELLER_OPERAND)).abs() < 0.5)
            .copied()
            .collect()
    };
    let spinning = propellers(&prop.joints);
    assert_eq!(
        spinning.len(),
        1,
        "the prop preset turns exactly one propeller"
    );
    let joint = spinning[0];
    let offset = joint[6];
    let count = joint[7];
    assert!(
        offset >= 0.0 && count > 0.0,
        "the prop joint holds vertices"
    );
    assert!(
        offset + count <= vertices,
        "the prop joint range {offset}..{} is inside {vertices} vertices",
        offset + count
    );
    let jet = plane_mesh(&PlaneKind::Jet.spec(), min, max, false).unwrap();
    assert!(
        propellers(&jet.joints).is_empty(),
        "the jet preset turns no propeller"
    );
}

#[test]
fn smooth_fills_normals_and_changes_a_colour() {
    let spec = PlaneKind::Prop.spec();
    let min = [-4.0, -0.5, -6.0];
    let max = [4.0, 2.5, 7.0];
    let flat = plane_mesh(&spec, min, max, false).unwrap();
    let smooth = plane_mesh(&spec, min, max, true).unwrap();
    assert!(flat.normals.is_empty(), "a flat mesh has no normals");
    assert_eq!(
        smooth.normals.len(),
        smooth.positions.len(),
        "smooth normals pair with positions"
    );
    assert_ne!(
        smooth.colors, flat.colors,
        "Gouraud corners change at least one colour"
    );
}

#[test]
fn the_first_flat_vertex_takes_its_palette_colour() {
    let min = [-4.0, -0.5, -6.0];
    let max = [4.0, 2.5, 7.0];
    let spec = PlaneKind::Prop.spec();
    let mesh = plane_mesh(&spec, min, max, false).unwrap();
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
        plane: Some(spec),
        mesh: None,
        colour: None,
        dressing: None,
        scatter: None,
    };
    let ir = open_model_shape(&prop);
    let first = ir.vertices.first().expect("the preset has vertices");
    let (r, g, b) = get_palette_rgb(first.palette_index);
    assert_eq!(
        &mesh.colors[..3],
        &[r, g, b],
        "the first vertex is its palette colour"
    );
}

#[test]
fn bad_inputs_return_errors() {
    let spec = PlaneKind::Prop.spec();
    let min = [-1.0, -1.0, -1.0];
    let max = [1.0, 1.0, 1.0];
    assert!(
        parse_row("bogus = 1").is_err(),
        "an unknown TOML field errors"
    );
    assert!(
        parse_row(r#"{"bogus": 1}"#).is_err(),
        "an unknown JSON field errors"
    );
    assert!(
        plane_mesh(&spec, [f32::NAN, -1.0, -1.0], max, false).is_err(),
        "a NaN box axis errors"
    );
    assert!(
        plane_mesh(&spec, [1.0, -1.0, -1.0], max, false).is_err(),
        "an inverted box errors"
    );
    let mut nine = spec;
    nine.wings = vec![nine.wings[0]; 9];
    assert!(
        plane_mesh(&nine, min, max, false).is_err(),
        "nine wings error"
    );
}

#[test]
fn a_smooth_gouraud_corner_takes_its_shade_colour() {
    let spec = PlaneKind::Prop.spec();
    let (min, max) = ([-4.0, -0.5, -6.0], [4.0, 2.5, 7.0]);
    let ir = open_model_shape(&PropOpenModel {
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
    });
    let polygon = ir.gouraud.first().unwrap();
    let corner = usize::try_from(polygon.corners[0]).unwrap();
    let value = polygon.values[0];
    let low = get_palette_rgb(u8::try_from(value >> 8).unwrap());
    let high = get_palette_rgb(u8::try_from(value >> 8).unwrap().saturating_add(1));
    let t = f32::from(value & 0xFF) / 256.0;
    let lerp = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round();
    let smooth = plane_mesh(&spec, min, max, true).unwrap();
    let got = &smooth.colors[corner * 3..corner * 3 + 3];
    assert_eq!(
        got.iter().map(|&c| f32::from(c)).collect::<Vec<_>>(),
        vec![
            lerp(low.0, high.0),
            lerp(low.1, high.1),
            lerp(low.2, high.2)
        ],
        "corner {corner} colour"
    );
}

#[test]
fn every_wing_pod_overlaps_its_wing_chord() {
    for row in plane_rows(&read("packs/stunt-gen/plane.toml")) {
        let id = id_of(&row);
        let wings = row.get("wings").and_then(toml::Value::as_array);
        let engines = row.get("engines").and_then(toml::Value::as_array);
        for engine in engines.into_iter().flatten() {
            let engine = engine.as_table().unwrap();
            let Some(on) = engine.get("on").and_then(toml::Value::as_integer) else {
                continue;
            };
            let wing = wings.unwrap()[usize::try_from(on).unwrap()]
                .as_table()
                .unwrap();
            let [root, tip] = {
                let c = wing["chord"].as_array().unwrap();
                [f32_of(&c[0]), f32_of(&c[1])]
            };
            let [x, _, z] = array3(&engine["at"]);
            let length = f32_of(&engine["length"]);
            let chord = root + (tip - root) * x.abs();
            assert!(
                z - length < 0.0,
                "{id:#06X}: pod at {x} ends ahead of the leading edge"
            );
            assert!(
                z > -chord,
                "{id:#06X}: pod at {x} starts behind the trailing edge"
            );
        }
    }
}
