//! The committed plane rows with their prop boxes, and a row written back as a `[[recipe]]` entry.

use stunt_gen::recipes::plane::{PlaneSpec, Ramp};

/// `data/open/packs/stunt-gen/plane.toml`, compiled in so the page needs no second fetch.
const PLANES_TOML: &str = include_str!("../../../data/open/packs/stunt-gen/plane.toml");
/// `data/open/props/planes.toml`, the group file holding each plane row's box.
const PROPS_TOML: &str = include_str!("../../../data/open/props/planes.toml");

/// Every committed plane row as a JSON array of `{id, aircraft, min, max, spec}`, in file order;
/// `spec` is the row's `params`, aircraft name included.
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
        .get("recipe")
        .and_then(toml::Value::as_array)
        .ok_or("plane.toml has no [[recipe]]")?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut row = row
            .as_table()
            .cloned()
            .ok_or("a [[recipe]] entry is not a table")?;
        let id = row
            .remove("id")
            .and_then(|v| v.as_integer())
            .ok_or("a plane row has no integer id")?;
        row.remove("recipe");
        let params = row
            .remove("params")
            .and_then(|v| v.as_table().cloned())
            .ok_or("a plane row has no params")?;
        let spec: PlaneSpec = params
            .try_into()
            .map_err(|e: toml::de::Error| format!("plane {id:#06x}: {e}"))?;
        let aircraft = spec.aircraft.clone();
        let prop = props
            .iter()
            .filter_map(toml::Value::as_table)
            .find(|p| p.get("id").and_then(toml::Value::as_integer) == Some(id))
            .ok_or_else(|| format!("plane {id:#06x} has no prop box"))?;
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

/// Leaves out of `row`, which `spec` wrote, its empty markings and default code paint, its empty
/// aircraft name, and its rider plane's: the spec writes every field (a binary format needs them
/// all, ADR 0068), and a plane recipe row leaves those out.
fn prune_markings(row: &mut toml::Table, spec: &PlaneSpec) {
    if spec.aircraft.is_empty() {
        row.remove("aircraft");
    }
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

/// `spec` as one `[[recipe]]` entry in `plane.toml`'s layout, with `id` in hex and `aircraft`
/// naming it when the argument gives one.
///
/// # Errors
/// Returns an error when the spec does not serialise to TOML.
pub fn plane_row_toml(id: u16, aircraft: &str, spec: &PlaneSpec) -> Result<String, String> {
    let mut params = toml::Table::try_from(spec).map_err(|e| e.to_string())?;
    prune_markings(&mut params, spec);
    if !aircraft.is_empty() {
        params.insert(
            "aircraft".to_owned(),
            toml::Value::String(aircraft.to_owned()),
        );
    }
    let mut row = toml::Table::new();
    row.insert("id".to_owned(), toml::Value::Integer(i64::from(id)));
    row.insert("recipe".to_owned(), toml::Value::String("plane".to_owned()));
    row.insert("params".to_owned(), toml::Value::Table(params));
    let mut file = toml::Table::new();
    file.insert(
        "recipe".to_owned(),
        toml::Value::Array(vec![toml::Value::Table(row)]),
    );
    let text = toml::to_string(&file).map_err(|e| e.to_string())?;
    // toml writes integers in decimal; plane.toml writes shape ids in hex.
    Ok(text.replacen(
        &format!("id = {id}\n"),
        &format!("id = {id:#06X}\n").replacen("0X", "0x", 1),
        1,
    ))
}
