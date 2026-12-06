//! The committed-plane catalogue and the `planes.toml` writer.

#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test fixtures"
)]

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
