//! `schema/film-script.schema.json`, which editors read, matches the script types.
//!
//! Regenerate after a deliberate change with
//! `STUNT_UPDATE_SCHEMA=1 mise exec -- cargo test -p stunt-script --test it schema`.

#![expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the crate reads no file or environment; this test of its committed schema does"
)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use schemars::Schema;
use schemars::generate::SchemaSettings;
use stunt_script::Script;

/// The schema in draft 7, which TOML editors read.
fn emitted() -> Schema {
    SchemaSettings::draft07()
        .into_generator()
        .into_root_schema_for::<Script>()
}

#[test]
fn the_schema_matches_the_types() {
    let emitted = format!("{:#}\n", emitted().as_value());
    // Read at run time, so the binary holds no checkout path.
    let dir = std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it");
    let path = PathBuf::from(dir).join("schema/film-script.schema.json");
    if std::env::var_os("STUNT_UPDATE_SCHEMA").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &emitted).unwrap();
        return;
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == emitted,
        "{} is stale: regenerate it with \
         `STUNT_UPDATE_SCHEMA=1 mise exec -- cargo test -p stunt-script --test it schema` \
         and commit it",
        path.display()
    );
}

/// The fields of each table, as `docs/film-script.md` names them.
#[test]
fn each_table_takes_its_fields_and_no_others() {
    const PLACED: &str = "at path on follow right ahead up origin heading pitch bank";
    let schema = emitted();
    let root = schema.as_value();
    let camera = format!("{PLACED} watch zoom inside");
    let actor = format!("{PLACED} enter leave");
    let tables = [
        ("", "format_version title order places cast sounds scenes"),
        ("Sound", "sample gain channel loop"),
        (
            "Scene",
            "length origin marks cuts cameras actors guns explosions sounds captions \
             brightness colour sun gear spin",
        ),
        ("Camera", camera.as_str()),
        ("Actor", actor.as_str()),
        ("Gun", "from start stop per_second"),
        ("Explosion", "t size at on origin"),
    ];
    for (name, fields) in tables {
        let table = if name.is_empty() {
            root
        } else {
            &root["definitions"][name]
        };
        let named: BTreeSet<&str> = table["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("no table {name:?}"))
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(named, fields.split_whitespace().collect(), "table {name:?}");
        assert_eq!(table["additionalProperties"], false, "table {name:?}");
    }
}
