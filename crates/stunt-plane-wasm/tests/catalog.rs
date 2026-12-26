//! The committed-plane catalogue and the plane recipe row writer.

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
    let row = "gear = \"none\"\n[markings]\ncode = \"QX-07\"\ncode_paint = \"black\"\npanel_lines = \"prop\"\nanti_glare = \"olive\"\n";
    let mut spec = parse_row(row).unwrap();
    spec.aircraft = "test".to_owned();
    assert_eq!(
        spec.markings
            .code
            .as_ref()
            .map(stunt_gen::recipes::plane::Code::as_str),
        Some("QX-07")
    );
    assert_eq!(
        spec.markings.panel_lines,
        Some(stunt_gen::recipes::plane::PanelLines::Prop)
    );
    let text = plane_row_toml(0x7F00, "test", &spec).unwrap();
    assert_eq!(parse_row(&text).unwrap(), spec, "{text}");
}

#[test]
fn a_lowercase_or_long_code_is_refused() {
    for code in ["ab12", "ABCDEFGHI", "A B", ""] {
        let row = format!("gear = \"none\"\n[markings]\ncode = \"{code}\"\n");
        assert!(parse_row(&row).is_err(), "{code:?} was accepted");
    }
}

#[test]
fn every_committed_code_carries_the_fictional_prefix() {
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(&committed_planes_json().unwrap()).unwrap();
    for row in rows {
        let spec = parse_row(&row["spec"].to_string()).unwrap();
        if let Some(code) = &spec.markings.code {
            assert!(
                code.as_str()
                    .starts_with(stunt_gen::recipes::plane::Code::FICTIONAL_PREFIX),
                "{} carries {}",
                row["aircraft"],
                code.as_str()
            );
        }
    }
}

#[test]
fn the_writer_leaves_out_empty_markings_the_default_code_paint_and_no_rider() {
    let bare = parse_row("gear = \"none\"\n").unwrap();
    let text = plane_row_toml(0x7F00, "test", &bare).unwrap();
    assert!(
        !text.contains("markings") && !text.contains("rider"),
        "{text}"
    );
    let mut coded = parse_row("gear = \"none\"\n[markings]\ncode = \"QX-07\"\n").unwrap();
    coded.aircraft = "test".to_owned();
    let text = plane_row_toml(0x7F00, "test", &coded).unwrap();
    assert!(
        text.contains("code = ") && !text.contains("code_paint"),
        "{text}"
    );
    assert_eq!(parse_row(&text).unwrap(), coded, "{text}");
}

#[test]
fn the_writer_leaves_out_a_rider_planes_empty_markings() {
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(&committed_planes_json().unwrap()).unwrap();
    let row = rows
        .iter()
        .find(|r| !r["spec"]["rider"].is_null())
        .expect("a committed plane with a rider");
    let mut spec = parse_row(&row["spec"].to_string()).unwrap();
    spec.aircraft = "test".to_owned();
    let rider = spec.rider.as_ref().unwrap();
    assert!(
        rider.plane.markings.is_empty(),
        "the committed rider has markings now"
    );
    let text = plane_row_toml(0x7F00, "test", &spec).unwrap();
    assert!(!text.contains("rider.plane.markings"), "{text}");
    assert_eq!(parse_row(&text).unwrap(), spec, "{text}");
}

#[test]
fn the_writer_leaves_out_an_empty_aircraft_and_its_riders() {
    let bare = parse_row("gear = \"none\"\n").unwrap();
    assert!(bare.aircraft.is_empty());
    let text = plane_row_toml(0x7F00, "", &bare).unwrap();
    assert!(!text.contains("aircraft"), "{text}");
    assert_eq!(parse_row(&text).unwrap(), bare, "{text}");
    // A named row keeps its name in its params.
    let named = parse_row("aircraft = \"test plane\"\ngear = \"none\"\n").unwrap();
    let text = plane_row_toml(0x7F00, "", &named).unwrap();
    assert!(text.contains("aircraft = \"test plane\""), "{text}");
    assert_eq!(parse_row(&text).unwrap(), named, "{text}");
    // The committed rider's plane has no name to write, so only the host's appears.
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(&committed_planes_json().unwrap()).unwrap();
    let row = rows
        .iter()
        .find(|r| !r["spec"]["rider"].is_null())
        .expect("a committed plane with a rider");
    let mut spec = parse_row(&row["spec"].to_string()).unwrap();
    spec.aircraft = "test".to_owned();
    assert!(spec.rider.as_ref().unwrap().plane.aircraft.is_empty());
    let text = plane_row_toml(0x7F00, "test", &spec).unwrap();
    assert_eq!(
        text.matches("aircraft").count(),
        1,
        "the rider's empty aircraft was written:\n{text}"
    );
    assert_eq!(parse_row(&text).unwrap(), spec, "{text}");
}
