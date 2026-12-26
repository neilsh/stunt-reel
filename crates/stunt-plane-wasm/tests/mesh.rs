//! Integration tests for the native plane mesh builder.

#![expect(
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the tests read committed TOML fixtures from disk, and a panic names the malformed fixture"
)]

use std::fs;
use std::path::PathBuf;

use stunt_core::world::PROPELLER_OPERAND;
use stunt_gen::Site;
use stunt_gen::recipes::plane::PlaneSpec;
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
        // Markings are lifted off their faces by 1 cm plus at most two fifths of a percent of
        // the box's diagonal.
        let diagonal = (0..3)
            .map(|a| (max[a] - min[a]).powi(2))
            .sum::<f32>()
            .sqrt();
        let slack = 1e-3 + 0.01 + 0.004 * diagonal;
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

/// The committed row `id` as its spec and prop box.
fn committed(id: u16) -> (PlaneSpec, [f32; 3], [f32; 3]) {
    let row = plane_rows(&read("packs/stunt-gen/plane.toml"))
        .into_iter()
        .find(|row| id_of(row) == id)
        .unwrap();
    let prop = prop_rows(&read("props/planes.toml"))
        .into_iter()
        .find(|prop| id_of(prop) == id)
        .unwrap();
    (
        parse_row(&wrapped(&row)).unwrap(),
        array3(prop.get("min").unwrap()),
        array3(prop.get("max").unwrap()),
    )
}

/// A committed propeller plane.
const PROP_PLANE: u16 = 0x7F06;
/// A committed jet.
const JET_PLANE: u16 = 0x7F02;

/// The corners of `mesh`'s triangle `index`, or their normals, from a three-per-vertex list.
fn corners(list: &[f32], index: usize) -> [[f32; 3]; 3] {
    [0, 1, 2].map(|k| [0, 1, 2].map(|a| list[index * 9 + k * 3 + a]))
}

#[test]
fn a_propeller_turns_about_its_hub() {
    let (spec, min, max) = committed(PROP_PLANE);
    let prop = plane_mesh(&spec, min, max, false).unwrap();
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
    assert_eq!(spinning.len(), 1, "one propeller turns");
    let [px, py, pz, ax, ay, az, offset, count, _] = spinning[0];
    let (offset, count) = (offset as usize, count as usize);
    let blades = &prop.positions[offset * 3..(offset + count) * 3];
    // The hub is the middle of the blades' extent across the axis they turn about.
    for (k, (pivot, axis)) in [(px, ax), (py, ay), (pz, az)].into_iter().enumerate() {
        if axis.abs() > 0.5 {
            continue;
        }
        let values = blades.as_chunks::<3>().0.iter().map(|v| v[k]);
        let lo = values.clone().fold(f32::INFINITY, f32::min);
        let hi = values.fold(f32::NEG_INFINITY, f32::max);
        assert!(
            (f32::midpoint(lo, hi) - pivot).abs() < 0.05,
            "axis {k}: the blades span {lo}..{hi} about a pivot at {pivot}"
        );
    }
    let (spec, min, max) = committed(JET_PLANE);
    let jet = plane_mesh(&spec, min, max, false).unwrap();
    assert!(propellers(&jet.joints).is_empty(), "the jet turns none");
}

#[test]
fn every_committed_row_has_unit_outward_normals_and_whole_triangle_joints() {
    for row in plane_rows(&read("packs/stunt-gen/plane.toml")) {
        let id = id_of(&row);
        let (spec, min, max) = committed(id);
        let smooth = plane_mesh(&spec, min, max, true).unwrap();
        let faceted = plane_mesh(&spec, min, max, false).unwrap();
        assert_eq!(smooth.positions, faceted.positions, "{id:#06X}");
        for mesh in [&smooth, &faceted] {
            assert_eq!(mesh.normals.len(), mesh.positions.len(), "{id:#06X}");
            assert_eq!(mesh.colors.len(), mesh.positions.len(), "{id:#06X}");
        }
        // Three.js takes a counter-clockwise face as its front, and the shader turns a back
        // face's normal round, so each winding must agree with its normals.
        for t in 0..faceted.indices.len() / 3 {
            let [a, b, c] = corners(&faceted.positions, t);
            let u = [0, 1, 2].map(|k| b[k] - a[k]);
            let v = [0, 1, 2].map(|k| c[k] - a[k]);
            let cross = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            for mesh in [&smooth, &faceted] {
                for n in corners(&mesh.normals, t) {
                    let length: f32 = n.iter().map(|x| x * x).sum::<f32>().sqrt();
                    assert!((length - 1.0).abs() < 1e-3, "{id:#06X} triangle {t}: {n:?}");
                    let area: f32 = cross.iter().map(|x| x * x).sum::<f32>().sqrt();
                    let dot: f32 = (0..3).map(|k| cross[k] * n[k]).sum();
                    assert!(
                        area < 1e-6 || dot > 0.0,
                        "{id:#06X} triangle {t} winds against its normal {n:?}"
                    );
                }
            }
        }
        for joint in faceted.joints.as_chunks::<9>().0 {
            let (offset, count) = (joint[6] as usize, joint[7] as usize);
            assert!(count > 0 && offset % 3 == 0 && count % 3 == 0, "{id:#06X}");
            assert!(offset + count <= faceted.positions.len() / 3, "{id:#06X}");
        }
    }
}

#[test]
fn smooth_changes_normals_and_keeps_the_recipes_colours() {
    let (spec, min, max) = committed(PROP_PLANE);
    let faceted = plane_mesh(&spec, min, max, false).unwrap();
    let smooth = plane_mesh(&spec, min, max, true).unwrap();
    assert_ne!(smooth.normals, faceted.normals);
    assert_eq!(smooth.colors, faceted.colors);
    let site = Site {
        size: [max[0] - min[0], max[1] - min[1], max[2] - min[2]],
        seed: 0,
        budget: 8_000,
    };
    let built = stunt_gen::build_row("plane", serde_json::to_value(&spec).unwrap(), &site).unwrap();
    let want: Vec<u8> = built
        .corner_colours
        .iter()
        .flatten()
        .flatten()
        .copied()
        .collect();
    assert_eq!(smooth.colors, want);
}

#[test]
fn bad_inputs_return_errors() {
    let (spec, ..) = committed(PROP_PLANE);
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
