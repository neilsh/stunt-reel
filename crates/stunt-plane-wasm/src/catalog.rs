//! The committed plane rows with their prop boxes, and a row written back as `planes.toml` text.

use stunt_core::world::{PlaneSpec, Ramp};

/// `data/open/planes.toml`, compiled in so the page needs no second fetch.
const PLANES_TOML: &str = include_str!("../../../data/open/planes.toml");
/// `data/open/props/planes.toml`, the group file holding each plane row's box.
const PROPS_TOML: &str = include_str!("../../../data/open/props/planes.toml");

/// Every committed plane row as a JSON array of `{id, aircraft, min, max, spec}`, in file order;
/// `spec` is the row without `id` and `aircraft`.
///
/// # Errors
/// Returns an error when either file does not parse or a row has no prop box.
pub fn committed_planes_json() -> Result<String, String> {
    let planes: toml::Table = toml::from_str(PLANES_TOML).map_err(|e| e.to_string())?;
    let props: toml::Table = toml::from_str(PROPS_TOML).map_err(|e| e.to_string())?;
    let props = props
        .get("prop")
        .and_then(toml::Value::as_array)
        .ok_or("props/planes.toml has no [[prop]]")?;
    let rows = planes
        .get("plane")
        .and_then(toml::Value::as_array)
        .ok_or("planes.toml has no [[plane]]")?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut row = row
            .as_table()
            .cloned()
            .ok_or("a [[plane]] entry is not a table")?;
        let id = row
            .remove("id")
            .and_then(|v| v.as_integer())
            .ok_or("a plane row has no integer id")?;
        let aircraft = row
            .remove("aircraft")
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default();
        let prop = props
            .iter()
            .filter_map(toml::Value::as_table)
            .find(|p| p.get("id").and_then(toml::Value::as_integer) == Some(id))
            .ok_or_else(|| format!("plane {id:#06x} has no prop box"))?;
        let spec: PlaneSpec = row
            .try_into()
            .map_err(|e: toml::de::Error| format!("plane {id:#06x}: {e}"))?;
        out.push(serde_json::json!({
            "id": id,
            "aircraft": aircraft,
            "min": prop.get("min"),
            "max": prop.get("max"),
            "spec": spec,
        }));
    }
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

/// Leaves out of `row`, which `spec` wrote, its empty markings and default code paint, and its
/// rider plane's: the spec writes every field (a binary format needs them all, ADR 0068), and
/// `planes.toml` leaves those out.
fn prune_markings(row: &mut toml::Table, spec: &PlaneSpec) {
    if spec.markings.is_empty() {
        row.remove("markings");
    } else if spec.markings.code_paint == Ramp::default()
        && let Some(toml::Value::Table(markings)) = row.get_mut("markings")
    {
        markings.remove("code_paint");
    }
    if let Some(rider) = &spec.rider
        && let Some(toml::Value::Table(rider_row)) = row.get_mut("rider")
        && let Some(toml::Value::Table(plane)) = rider_row.get_mut("plane")
    {
        prune_markings(plane, &rider.plane);
    }
}

/// `spec` as one `[[plane]]` entry in `planes.toml`'s layout, with `id` in hex.
///
/// # Errors
/// Returns an error when the spec does not serialise to TOML.
pub fn plane_row_toml(id: u16, aircraft: &str, spec: &PlaneSpec) -> Result<String, String> {
    let mut row = toml::Table::try_from(spec).map_err(|e| e.to_string())?;
    prune_markings(&mut row, spec);
    row.insert(
        "aircraft".to_owned(),
        toml::Value::String(aircraft.to_owned()),
    );
    row.insert("id".to_owned(), toml::Value::Integer(i64::from(id)));
    let mut file = toml::Table::new();
    file.insert(
        "plane".to_owned(),
        toml::Value::Array(vec![toml::Value::Table(row)]),
    );
    let text = toml::to_string(&file).map_err(|e| e.to_string())?;
    // toml writes integers in decimal; planes.toml writes shape ids in hex.
    Ok(text.replacen(
        &format!("id = {id}\n"),
        &format!("id = {id:#06X}\n").replacen("0X", "0x", 1),
        1,
    ))
}
