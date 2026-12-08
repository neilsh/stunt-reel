//! The committed-plane catalogue and the `planes.toml` writer.

use stunt_plane_wasm::catalog::{committed_planes_json, plane_row_toml};
use stunt_plane_wasm::mesh::parse_row;

#[test]
fn every_committed_row_has_a_box_and_round_trips_through_the_writer() {
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(&committed_planes_json().unwrap()).unwrap();
    assert!(rows.len() >= 45, "{} rows", rows.len());
    for row in rows {
        let id = u16::try_from(row["id"].as_u64().unwrap()).unwrap();
        assert_eq!(row["min"].as_array().unwrap().len(), 3);
        let spec = parse_row(&row["spec"].to_string()).unwrap();
        let text = plane_row_toml(id, row["aircraft"].as_str().unwrap(), &spec).unwrap();
        assert!(text.contains(&format!("id = 0x{id:04X}\n")), "{text}");
        assert_eq!(parse_row(&text).unwrap(), spec, "{text}");
    }
}

#[test]
fn a_code_panel_lines_and_anti_glare_round_trip_through_the_writer() {
    let row = "gear = \"none\"\n[markings]\ncode = \"QX-07\"\ncode_paint = \"black\"\npanel_lines = true\nanti_glare = \"olive\"\n";
    let spec = parse_row(row).unwrap();
    assert_eq!(
        spec.markings
            .code
            .as_ref()
            .map(stunt_core::world::Code::as_str),
        Some("QX-07")
    );
    assert!(spec.markings.panel_lines);
    let text = plane_row_toml(0x7F00, "test", &spec).unwrap();
    assert_eq!(parse_row(&text).unwrap(), spec, "{text}");
}

#[test]
fn a_lowercase_or_long_code_is_refused() {
    for code in ["ab12", "ABCDEFG", "A B", ""] {
        let row = format!("gear = \"none\"\n[markings]\ncode = \"{code}\"\n");
        assert!(parse_row(&row).is_err(), "{code:?} was accepted");
    }
}
