//! `stuntreel set`: print a `.SET` as JSON or text, write edited copies, or export its scene
//! as binary glTF.
//!
//! `dump` writes the whole file as JSON: every header field, each event's IF, AND and THEN words,
//! and each prop's documented fields plus its switch bits. `show` prints the same document for a
//! person, or exactly `dump`'s JSON with `--json`. `apply` writes a base `.SET` with an edited
//! document's differing fields; `edit` does the same from `--header`/`--event`/`--prop` flags,
//! plus raw prop bytes. `export-glb` writes the island and the props as a `.glb`. The bytes are
//! read and written by [`stunt_core::set`], so a field this command does not name passes through
//! untouched.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use clap::{CommandFactory as _, Parser, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};
use stunt_core::anchor::AnchorPoint;
use stunt_core::scene::{ArchiveShapes, decode_res_shapes};
use stunt_core::set::{SetEvent, SetFile, SetProp, ThenSlot};
use stunt_core::set_vocab::{
    AND_TYPES, CHANGE_PROPERTIES, Clause, FINISH_RESULTS, IF_TYPES, METHODS, THEN_TYPES,
};
use stunt_core::sod::ShadeLight;
use stunt_core::vfs::res_regions;
use stunt_gltf::{SetPropNode, export_set_scene};

use crate::scene::{SceneSources, build_scene, read_anchor_table};

/// The JSON document's format tag.
const FORMAT: &str = "stuntreel-set/1";

/// A whole `.SET` as the JSON document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SetDoc {
    format: String,
    header: HeaderDoc,
    events: Vec<EventDoc>,
    props: Vec<PropDoc>,
}

/// The environment header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HeaderDoc {
    stunt_name: String,
    recording_mode: u8,
    first_take_bonus: u16,
    crash_penalty: u16,
    vehicle_flags: u8,
    time_of_day: u16,
    initial_view_mode: u8,
    default_camera: u8,
    weapon_type: u8,
    max_takes: u8,
    take_penalty: u16,
}

/// One trigger rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EventDoc {
    if_type: u8,
    if_object_1: i8,
    if_object_2: i8,
    if_operand: u16,
    if_flags: u8,
    and: [AndDoc; 2],
    then: [ThenDoc; 8],
}

/// One AND clause.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AndDoc {
    kind: u8,
    operand: u16,
}

/// One THEN slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThenDoc {
    action_type: u8,
    target: i8,
    secondary_operand: u8,
    operand: u16,
    sound_flags: u8,
    sound_output: u8,
}

/// One prop's documented fields and switch bits.
#[expect(
    clippy::struct_excessive_bools,
    reason = "the JSON mirrors the .SET's independent switch bits one for one"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PropDoc {
    slot: u16,
    position_x: i32,
    position_y: i32,
    position_z: i32,
    behavior_flags: u8,
    placement_flags: u8,
    display_flags: u8,
    object_model_id: u16,
    roll: i16,
    pitch: i16,
    yaw: i16,
    watch_object: i16,
    method_object: i16,
    speed: u16,
    zoom: u16,
    method: u8,
    acceleration: i16,
    hidden: bool,
    watch: bool,
    autozoom: bool,
    collision: bool,
    explode: bool,
    shadow: bool,
    placed: bool,
    locked: bool,
}

/// `set` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel set",
    about = "Dump, show, apply, edit or export a .SET, or print its rule vocabulary"
)]
struct Args {
    #[command(subcommand)]
    action: Cmd,
}

/// The `set` subcommands.
#[derive(Debug, Subcommand)]
enum Cmd {
    /// Print the whole .SET as JSON
    Dump {
        /// The .SET file to read
        #[arg(value_name = "IN.SET")]
        input: PathBuf,
        /// Write the JSON to this file instead of stdout
        #[arg(long, value_name = "F.JSON")]
        out: Option<PathBuf>,
    },
    /// Print the .SET's fields as text, or exactly `dump`'s JSON with `--json`
    Show {
        /// The .SET file to read
        #[arg(value_name = "IN.SET")]
        input: PathBuf,
        /// Print exactly what `dump` prints
        #[arg(long)]
        json: bool,
    },
    /// Write a .SET from a base file and a JSON document
    Apply {
        /// The .SET the document's unedited fields come from
        #[arg(value_name = "BASE.SET")]
        base: PathBuf,
        /// The JSON document to apply
        #[arg(value_name = "EDITS.JSON")]
        edits: PathBuf,
        /// The .SET file to write
        #[arg(value_name = "OUT.SET")]
        out: PathBuf,
    },
    /// Edit a .SET's fields on the command line
    Edit {
        /// The .SET file to read
        #[arg(value_name = "IN.SET")]
        input: PathBuf,
        /// The .SET file to write
        #[arg(value_name = "OUT.SET")]
        out: PathBuf,
        /// A header field, `FIELD=VALUE`
        #[arg(long = "header", value_name = "FIELD=VALUE")]
        header: Vec<String>,
        /// An event field, `INDEX.FIELD=VALUE`
        #[arg(long = "event", value_name = "INDEX.FIELD=VALUE")]
        event: Vec<String>,
        /// A prop field, `SLOT.FIELD=VALUE`, or a raw byte or bit edit
        #[arg(long = "prop", value_name = "SLOT.FIELD=VALUE")]
        prop: Vec<String>,
    },
    /// Write the island and the .SET's props as binary glTF (.glb)
    ExportGlb {
        /// The .SET file to read
        #[arg(value_name = "IN.SET")]
        input: PathBuf,
        /// The RES directory holding the game's shape files
        #[arg(long, value_name = "DIR")]
        res: PathBuf,
        /// Directory holding the island's scenery data, ANCHORPT.DAT included
        #[arg(long, value_name = "DIR")]
        sidata: Option<PathBuf>,
        /// Output file
        #[arg(long, value_name = "F.GLB")]
        out: PathBuf,
    },
    /// Print the rule vocabulary: each IF, AND and THEN type and its operands
    Vocab {
        /// Print JSON instead of text
        #[arg(long)]
        json: bool,
    },
}

/// Help text for `stuntreel set`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// Runs `stuntreel set` with `args` (without the subcommand name).
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel set".to_string()).chain(args);
    let args = Args::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    match args.action {
        Cmd::Dump { input, out } => dump_cmd(&input, out.as_deref()),
        Cmd::Show { input, json } => show_cmd(&input, json),
        Cmd::Apply { base, edits, out } => apply_cmd(&base, &edits, &out),
        Cmd::Edit {
            input,
            out,
            header,
            event,
            prop,
        } => edit_cmd(&input, &out, &header, &event, &prop),
        Cmd::Vocab { json } => vocab_cmd(json),
        Cmd::ExportGlb {
            input,
            res,
            sidata,
            out,
        } => export_glb_cmd(&input, &res, sidata.as_deref(), &out),
    }
}

/// Reads and parses `path`.
fn read_set(path: &Path) -> Result<SetFile, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    SetFile::from_bytes(&bytes).map_err(|e| format!("parse {}: {e}", path.display()))
}

/// Writes `input`'s island and props as a `.glb` to `out`.
///
/// The island is built only with `sidata`; without it the props are exported alone.
fn export_glb_cmd(
    input: &Path,
    res: &Path,
    sidata: Option<&Path>,
    out: &Path,
) -> Result<(), String> {
    let bytes = fs::read(input).map_err(|e| format!("read {}: {e}", input.display()))?;
    let set = SetFile::from_bytes(&bytes).map_err(|e| format!("parse {}: {e}", input.display()))?;
    let anchors = match sidata {
        Some(dir) => read_anchor_table(Some(dir), res)?,
        None => Vec::new(),
    };
    let shapes = read_res_shapes(res, &anchors)?;
    let world = if let Some(dir) = sidata {
        let parent = res
            .parent()
            .ok_or_else(|| format!("{} has no parent directory", res.display()))?;
        let scene = build_scene(&SceneSources {
            flm: None,
            all: None,
            game: Some(parent),
            sod: None,
            sidata: Some(dir),
            font: None,
            player: None,
            max_ticks: None,
            scenery_detail: 1,
            paint_actors: false,
            open_models: None,
            kit_layout: false,
        })?;
        scene.world().map(|world| world.baked().0)
    } else {
        eprintln!("[stuntreel warning] no --sidata: exporting the props without the island");
        None
    };

    let doc = dump(&set);
    let scene_extras = json!({
        "stuntreel_set": {
            "header": &doc.header,
            "events": &doc.events,
            "sha256": sha256_hex(&bytes),
        }
    });
    let mut props = Vec::with_capacity(set.props().len());
    for prop in set.props() {
        let slot = prop.slot();
        let shape_id = prop.object_model_id();
        let shape = shapes.shapes.get(&shape_id);
        if shape.is_none() {
            eprintln!(
                "[stuntreel warning] slot {slot}: shape 0x{shape_id:04X} does not resolve; empty node"
            );
        }
        let mut extras = serde_json::to_value(prop_doc(prop))
            .map_err(|e| format!("serialize prop {slot}: {e}"))?;
        if let Value::Object(map) = &mut extras {
            map.insert("stuntreel_slot".to_string(), json!(slot));
        }
        props.push(SetPropNode {
            slot,
            shape_id,
            shape,
            translation: prop.world_translation(),
            rotation: prop.world_rotation(),
            extras,
        });
    }
    let glb = export_set_scene(world.as_ref(), &props, scene_extras).map_err(|e| e.to_string())?;
    fs::write(out, glb).map_err(|e| format!("write {}: {e}", out.display()))?;
    println!("[stuntreel] wrote {}", out.display());
    Ok(())
}

/// The shapes of every `.RES` file in `dir`, read in path order.
fn read_res_shapes(dir: &Path, anchors: &[AnchorPoint]) -> Result<ArchiveShapes, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))?;
    let mut paths = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|e| format!("read {}: {e}", dir.display()))?
            .path();
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("RES"))
            && path.is_file()
        {
            paths.push(path);
        }
    }
    paths.sort();
    let mut files = Vec::with_capacity(paths.len());
    for path in &paths {
        let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        files.push(bytes);
    }
    let regions = paths
        .iter()
        .zip(&files)
        .map(|(path, bytes)| {
            res_regions(bytes).map_err(|e| format!("parse {}: {e}", path.display()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    decode_res_shapes(&regions, anchors, ShadeLight::default()).map_err(|e| e.to_string())
}

/// Lowercase hex SHA-256 of `bytes`.
fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// Writes `input`'s JSON document to `out`, or to stdout.
fn dump_cmd(input: &Path, out: Option<&Path>) -> Result<(), String> {
    let set = read_set(input)?;
    let json = serde_json::to_string_pretty(&dump(&set))
        .map_err(|e| format!("serialize {}: {e}", input.display()))?;
    if let Some(path) = out {
        fs::write(path, format!("{json}\n")).map_err(|e| format!("write {}: {e}", path.display()))
    } else {
        println!("{json}");
        Ok(())
    }
}

/// Writes `input`'s text document, or exactly [`dump_cmd`]'s JSON with `json`.
fn show_cmd(input: &Path, json: bool) -> Result<(), String> {
    let set = read_set(input)?;
    let doc = dump(&set);
    if json {
        let text = serde_json::to_string_pretty(&doc)
            .map_err(|e| format!("serialize {}: {e}", input.display()))?;
        println!("{text}");
    } else {
        print!("{}", show_text(&doc));
    }
    Ok(())
}

/// The whole file as its JSON document.
fn dump(set: &SetFile) -> SetDoc {
    let header = set.header();
    SetDoc {
        format: FORMAT.to_string(),
        header: HeaderDoc {
            stunt_name: header
                .stunt_name()
                .iter()
                .copied()
                .map(char::from)
                .collect(),
            recording_mode: header.recording_mode(),
            first_take_bonus: header.first_take_bonus(),
            crash_penalty: header.crash_penalty(),
            vehicle_flags: header.vehicle_flags(),
            time_of_day: header.time_of_day(),
            initial_view_mode: header.initial_view_mode(),
            default_camera: header.default_camera(),
            weapon_type: header.weapon_type(),
            max_takes: header.max_takes(),
            take_penalty: header.take_penalty(),
        },
        events: set.events().iter().map(event_doc).collect(),
        props: set.props().iter().map(prop_doc).collect(),
    }
}

/// One event record; the clause indices are always in range, so a `Result` cannot fail.
fn event_doc(event: &SetEvent) -> EventDoc {
    EventDoc {
        if_type: event.if_type(),
        if_object_1: event.if_object_1(),
        if_object_2: event.if_object_2(),
        if_operand: event.if_operand(),
        if_flags: event.if_flags(),
        and: std::array::from_fn(|i| {
            let (kind, operand) = event.and_clause(i).unwrap_or((0, 0));
            AndDoc { kind, operand }
        }),
        then: std::array::from_fn(|i| {
            let slot = event.then_slot(i).unwrap_or_default();
            ThenDoc {
                action_type: slot.action_type,
                target: slot.target,
                secondary_operand: slot.secondary_operand,
                operand: slot.operand,
                sound_flags: slot.sound_flags,
                sound_output: slot.sound_output,
            }
        }),
    }
}

/// One prop record and its switch bits.
fn prop_doc(prop: &SetProp) -> PropDoc {
    let position = prop.position();
    let behavior_flags = prop.behavior_flags();
    let placement_flags = prop.placement_flags();
    let display_flags = prop.as_bytes().get(0x34).copied().unwrap_or(0);
    PropDoc {
        slot: prop.slot(),
        position_x: position[0],
        position_y: position[1],
        position_z: position[2],
        behavior_flags,
        placement_flags,
        display_flags,
        object_model_id: prop.object_model_id(),
        roll: prop.roll(),
        pitch: prop.pitch(),
        yaw: prop.yaw(),
        watch_object: prop.watch_object(),
        method_object: prop.method_object(),
        speed: prop.speed(),
        zoom: prop.zoom(),
        method: prop.method(),
        acceleration: prop.acceleration(),
        hidden: prop.hidden(),
        watch: behavior_flags & 0b10 != 0,
        autozoom: behavior_flags & 0b100 != 0,
        collision: behavior_flags & 0b1000 != 0,
        explode: behavior_flags & 0b10_0000 != 0,
        shadow: placement_flags & 0b100 != 0,
        placed: placement_flags & 0b1 != 0,
        locked: display_flags & 0x80 != 0,
    }
}

/// The document as the text `show` prints.
fn show_text(doc: &SetDoc) -> String {
    let mut out = String::new();
    out.push_str("[header]\n");
    let _ = writeln!(out, "stunt_name = \"{}\"", doc.header.stunt_name);
    let _ = writeln!(out, "recording_mode = {}", doc.header.recording_mode);
    let _ = writeln!(out, "first_take_bonus = {}", doc.header.first_take_bonus);
    let _ = writeln!(out, "crash_penalty = {}", doc.header.crash_penalty);
    let _ = writeln!(out, "vehicle_flags = {}", doc.header.vehicle_flags);
    let _ = writeln!(out, "time_of_day = {}", doc.header.time_of_day);
    let _ = writeln!(out, "initial_view_mode = {}", doc.header.initial_view_mode);
    let _ = writeln!(out, "default_camera = {}", doc.header.default_camera);
    let _ = writeln!(out, "weapon_type = {}", doc.header.weapon_type);
    let _ = writeln!(out, "max_takes = {}", doc.header.max_takes);
    let _ = writeln!(out, "take_penalty = {}", doc.header.take_penalty);
    for (i, event) in doc.events.iter().enumerate() {
        let _ = writeln!(out, "[event {i}]");
        let _ = writeln!(out, "if_type = {}", event.if_type);
        let _ = writeln!(out, "if_object_1 = {}", event.if_object_1);
        let _ = writeln!(out, "if_object_2 = {}", event.if_object_2);
        let _ = writeln!(out, "if_operand = {}", event.if_operand);
        let _ = writeln!(out, "if_flags = {}", event.if_flags);
        for (j, and) in event.and.iter().enumerate() {
            let _ = writeln!(out, "and.{j}.kind = {}", and.kind);
            let _ = writeln!(out, "and.{j}.operand = {}", and.operand);
        }
        for (j, then) in event.then.iter().enumerate() {
            let _ = writeln!(out, "then.{j}.action_type = {}", then.action_type);
            let _ = writeln!(out, "then.{j}.target = {}", then.target);
            let _ = writeln!(
                out,
                "then.{j}.secondary_operand = {}",
                then.secondary_operand
            );
            let _ = writeln!(out, "then.{j}.operand = {}", then.operand);
            let _ = writeln!(out, "then.{j}.sound_flags = {}", then.sound_flags);
            let _ = writeln!(out, "then.{j}.sound_output = {}", then.sound_output);
        }
    }
    for prop in &doc.props {
        let _ = writeln!(out, "[prop {}]", prop.slot);
        let _ = writeln!(out, "position_x = {}", prop.position_x);
        let _ = writeln!(out, "position_y = {}", prop.position_y);
        let _ = writeln!(out, "position_z = {}", prop.position_z);
        let _ = writeln!(out, "behavior_flags = {}", prop.behavior_flags);
        let _ = writeln!(out, "placement_flags = {}", prop.placement_flags);
        let _ = writeln!(out, "display_flags = {}", prop.display_flags);
        let _ = writeln!(out, "object_model_id = {}", prop.object_model_id);
        let _ = writeln!(out, "roll = {}", prop.roll);
        let _ = writeln!(out, "pitch = {}", prop.pitch);
        let _ = writeln!(out, "yaw = {}", prop.yaw);
        let _ = writeln!(out, "watch_object = {}", prop.watch_object);
        let _ = writeln!(out, "method_object = {}", prop.method_object);
        let _ = writeln!(out, "speed = {}", prop.speed);
        let _ = writeln!(out, "zoom = {}", prop.zoom);
        let _ = writeln!(out, "method = {}", prop.method);
        let _ = writeln!(out, "acceleration = {}", prop.acceleration);
        let _ = writeln!(out, "hidden = {}", prop.hidden);
        let _ = writeln!(out, "watch = {}", prop.watch);
        let _ = writeln!(out, "autozoom = {}", prop.autozoom);
        let _ = writeln!(out, "collision = {}", prop.collision);
        let _ = writeln!(out, "explode = {}", prop.explode);
        let _ = writeln!(out, "shadow = {}", prop.shadow);
        let _ = writeln!(out, "placed = {}", prop.placed);
        let _ = writeln!(out, "locked = {}", prop.locked);
    }
    out
}

/// Writes or prints the rule vocabulary.
fn vocab_cmd(json: bool) -> Result<(), String> {
    if json {
        let text = serde_json::to_string_pretty(&vocab_json())
            .map_err(|e| format!("serialize vocabulary: {e}"))?;
        println!("{text}");
    } else {
        print!("{}", vocab_text());
    }
    Ok(())
}

/// The rule vocabulary as the JSON document.
fn vocab_json() -> Value {
    json!({
        "format": "stuntreel-set-vocab/1",
        "if": IF_TYPES.iter().map(clause_json).collect::<Vec<_>>(),
        "and": AND_TYPES.iter().map(clause_json).collect::<Vec<_>>(),
        "then": THEN_TYPES.iter().map(clause_json).collect::<Vec<_>>(),
        "finish_results": FINISH_RESULTS,
        "change_properties": CHANGE_PROPERTIES
            .iter()
            .map(|property| json!({
                "code": property.code,
                "name": property.name,
                "scale": property.scale.key(),
            }))
            .collect::<Vec<_>>(),
        "methods": METHODS,
    })
}

/// One clause as the JSON object.
fn clause_json(clause: &Clause) -> Value {
    json!({
        "code": clause.code,
        "name": clause.name,
        "template": clause.template,
        "operands": clause
            .operands
            .iter()
            .map(|operand| json!({
                "name": operand.name,
                "field": operand.field,
                "part": operand.part.key(),
                "kind": operand.kind.key(),
            }))
            .collect::<Vec<_>>(),
    })
}

/// The rule vocabulary as one line per clause and change property.
fn vocab_text() -> String {
    let mut out = String::new();
    for (kind, clauses) in [("if", IF_TYPES), ("and", AND_TYPES), ("then", THEN_TYPES)] {
        for clause in clauses {
            let _ = writeln!(
                out,
                "{kind} {} {}: {}",
                clause.code, clause.name, clause.template
            );
        }
    }
    for property in CHANGE_PROPERTIES {
        let _ = writeln!(
            out,
            "change {} {} ({})",
            property.code,
            property.name,
            property.scale.key()
        );
    }
    out
}

/// Writes the document applied to `base` to `out`.
fn apply_cmd(base_path: &Path, edits_path: &Path, out_path: &Path) -> Result<(), String> {
    refuse_same_out(out_path, &[base_path, edits_path])?;
    let base = read_set(base_path)?;
    let text = fs::read_to_string(edits_path)
        .map_err(|e| format!("read {}: {e}", edits_path.display()))?;
    let want: SetDoc =
        serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", edits_path.display()))?;
    let set = apply(&base, &want)?;
    let bytes = set.to_bytes().map_err(|e| e.to_string())?;
    fs::write(out_path, bytes).map_err(|e| format!("write {}: {e}", out_path.display()))
}

/// Writes `input` with its named fields and raw prop bytes edited to `out`.
fn edit_cmd(
    input: &Path,
    out: &Path,
    headers: &[String],
    events: &[String],
    props: &[String],
) -> Result<(), String> {
    refuse_same_out(out, &[input])?;
    let base = read_set(input)?;
    let mut doc = dump(&base);
    for spec in headers {
        edit_doc(&mut doc, EditKind::Header, spec)?;
    }
    for spec in events {
        edit_doc(&mut doc, EditKind::Event, spec)?;
    }
    let mut raw = Vec::new();
    for spec in props {
        if is_raw_prop_spec(spec) {
            raw.push(spec);
        } else {
            edit_doc(&mut doc, EditKind::Prop, spec)?;
        }
    }
    let mut set = apply(&base, &doc)?;
    for spec in raw {
        raw_edit(&mut set, spec)?;
    }
    let bytes = set.to_bytes().map_err(|e| e.to_string())?;
    fs::write(out, bytes).map_err(|e| format!("write {}: {e}", out.display()))
}

/// Refuses `out` when it names one of `inputs`, by canonical path when it exists.
fn refuse_same_out(out: &Path, inputs: &[&Path]) -> Result<(), String> {
    let target = fs::canonicalize(out).ok();
    for input in inputs {
        let same = match (&target, fs::canonicalize(input)) {
            (Some(target), Ok(input)) => *target == input,
            _ => *input == out,
        };
        if same {
            return Err(format!(
                "output {} is also an input; refusing to overwrite it",
                out.display()
            ));
        }
    }
    Ok(())
}

/// Writes `want` over `base`, touching only the fields that differ.
fn apply(base: &SetFile, want: &SetDoc) -> Result<SetFile, String> {
    if want.format != FORMAT {
        return Err(format!("unsupported format \"{}\"", want.format));
    }
    let old = dump(base);
    let mut set = base.clone();
    let header = &want.header;
    let old_header = &old.header;
    if header.stunt_name != old_header.stunt_name {
        if header.stunt_name.chars().any(|c| u32::from(c) > 0xFF) {
            return Err("stunt_name has a character above U+00FF".to_string());
        }
        let mut name = Vec::with_capacity(header.stunt_name.len());
        for c in header.stunt_name.chars() {
            name.push(u8::try_from(u32::from(c)).unwrap_or(0));
        }
        set.header_mut()
            .set_stunt_name(&name)
            .map_err(|e| e.to_string())?;
    }
    if header.recording_mode != old_header.recording_mode {
        set.header_mut().set_recording_mode(header.recording_mode);
    }
    if header.first_take_bonus != old_header.first_take_bonus {
        set.header_mut()
            .set_first_take_bonus(header.first_take_bonus);
    }
    if header.crash_penalty != old_header.crash_penalty {
        set.header_mut().set_crash_penalty(header.crash_penalty);
    }
    if header.vehicle_flags != old_header.vehicle_flags {
        return Err("vehicle_flags is read-only".to_string());
    }
    if header.time_of_day != old_header.time_of_day {
        set.header_mut().set_time_of_day(header.time_of_day);
    }
    if header.initial_view_mode != old_header.initial_view_mode {
        set.header_mut()
            .set_initial_view_mode(header.initial_view_mode);
    }
    if header.default_camera != old_header.default_camera {
        set.header_mut().set_default_camera(header.default_camera);
    }
    if header.weapon_type != old_header.weapon_type {
        set.header_mut().set_weapon_type(header.weapon_type);
    }
    if header.max_takes != old_header.max_takes {
        set.header_mut().set_max_takes(header.max_takes);
    }
    if header.take_penalty != old_header.take_penalty {
        set.header_mut().set_take_penalty(header.take_penalty);
    }

    set.events_mut().truncate(want.events.len());
    for (index, want_event) in want.events.iter().enumerate() {
        let start = base
            .events()
            .get(index)
            .copied()
            .unwrap_or_else(SetEvent::empty);
        let start_doc = event_doc(&start);
        let events = set.events_mut();
        if events.len() == index {
            events.push(SetEvent::empty());
        }
        let event = events
            .get_mut(index)
            .ok_or_else(|| format!("event {index} is missing"))?;
        apply_event(event, &start_doc, want_event)?;
    }

    let mut want_slots = BTreeSet::new();
    for prop in &want.props {
        if !want_slots.insert(prop.slot) {
            return Err(format!("duplicate prop slot {}", prop.slot));
        }
    }
    for prop in base.props() {
        let slot = prop.slot();
        if !want_slots.contains(&slot) {
            set.remove_prop(slot).map_err(|e| e.to_string())?;
        }
    }
    for want_prop in &want.props {
        let slot = want_prop.slot;
        if let Some(prop) = set.prop_mut(slot) {
            let start = prop_doc(prop);
            apply_prop(prop, &start, want_prop);
        } else {
            let mut prop = SetProp::new(slot);
            let start = prop_doc(&prop);
            apply_prop(&mut prop, &start, want_prop);
            set.insert_prop(prop).map_err(|e| e.to_string())?;
        }
    }

    let out = SetFile::from_bytes(&set.to_bytes().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let got = dump(&out);
    if &got != want {
        let want_value = serde_json::to_value(want).map_err(|e| e.to_string())?;
        let got_value = serde_json::to_value(&got).map_err(|e| e.to_string())?;
        let path = first_diff_path(&want_value, &got_value);
        return Err(format!("fields conflict: {path}"));
    }
    Ok(out)
}

/// Applies `want` to one event, comparing against `start` to leave equal bytes alone.
fn apply_event(event: &mut SetEvent, start: &EventDoc, want: &EventDoc) -> Result<(), String> {
    if want.if_type != start.if_type {
        event.set_if_type(want.if_type);
    }
    if want.if_object_1 != start.if_object_1 {
        event.set_if_object_1(want.if_object_1);
    }
    if want.if_object_2 != start.if_object_2 {
        event.set_if_object_2(want.if_object_2);
    }
    if want.if_operand != start.if_operand {
        event.set_if_operand(want.if_operand);
    }
    if want.if_flags != start.if_flags {
        event.set_if_flags(want.if_flags);
    }
    for (index, (want_clause, start_clause)) in want.and.iter().zip(start.and.iter()).enumerate() {
        if want_clause.kind != start_clause.kind || want_clause.operand != start_clause.operand {
            event
                .set_and_clause(index, want_clause.kind, want_clause.operand)
                .map_err(|e| e.to_string())?;
        }
    }
    for (index, (want_slot, start_slot)) in want.then.iter().zip(start.then.iter()).enumerate() {
        let differs = want_slot.action_type != start_slot.action_type
            || want_slot.target != start_slot.target
            || want_slot.secondary_operand != start_slot.secondary_operand
            || want_slot.operand != start_slot.operand
            || want_slot.sound_flags != start_slot.sound_flags
            || want_slot.sound_output != start_slot.sound_output;
        if differs {
            let slot = ThenSlot {
                action_type: want_slot.action_type,
                target: want_slot.target,
                secondary_operand: want_slot.secondary_operand,
                operand: want_slot.operand,
                sound_flags: want_slot.sound_flags,
                sound_output: want_slot.sound_output,
            };
            event
                .set_then_slot(index, slot)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Applies `want` to one prop, comparing against `start` to leave equal bytes alone.
fn apply_prop(prop: &mut SetProp, start: &PropDoc, want: &PropDoc) {
    if want.position_x != start.position_x
        || want.position_y != start.position_y
        || want.position_z != start.position_z
    {
        prop.set_position([want.position_x, want.position_y, want.position_z]);
    }
    if want.behavior_flags != start.behavior_flags {
        prop.set_behavior_flags(want.behavior_flags);
    }
    if want.placement_flags != start.placement_flags {
        prop.set_placement_flags(want.placement_flags);
    }
    if want.object_model_id != start.object_model_id {
        prop.set_object_model_id(want.object_model_id);
    }
    if want.roll != start.roll {
        prop.set_roll(want.roll);
    }
    if want.pitch != start.pitch {
        prop.set_pitch(want.pitch);
    }
    if want.yaw != start.yaw {
        prop.set_yaw(want.yaw);
    }
    if want.watch_object != start.watch_object {
        prop.set_watch_object(want.watch_object);
    }
    if want.method_object != start.method_object {
        prop.set_method_object(want.method_object);
    }
    if want.speed != start.speed {
        prop.set_speed(want.speed);
    }
    if want.zoom != start.zoom {
        prop.set_zoom(want.zoom);
    }
    if want.method != start.method {
        prop.set_method(want.method);
    }
    if want.acceleration != start.acceleration {
        prop.set_acceleration(want.acceleration);
    }
    if want.display_flags != start.display_flags {
        let mut bytes = *prop.as_bytes();
        if let Some(byte) = bytes.get_mut(0x34) {
            *byte = want.display_flags;
        }
        *prop = SetProp::from_raw(bytes);
    }
    if want.hidden != start.hidden {
        prop.set_hidden(want.hidden);
    }
    if want.watch != start.watch {
        let flags = prop.behavior_flags();
        prop.set_behavior_flags(if want.watch {
            flags | 0b10
        } else {
            flags & !0b10
        });
    }
    if want.autozoom != start.autozoom {
        let flags = prop.behavior_flags();
        prop.set_behavior_flags(if want.autozoom {
            flags | 0b100
        } else {
            flags & !0b100
        });
    }
    if want.collision != start.collision {
        let flags = prop.behavior_flags();
        prop.set_behavior_flags(if want.collision {
            flags | 0b1000
        } else {
            flags & !0b1000
        });
    }
    if want.explode != start.explode {
        let flags = prop.behavior_flags();
        prop.set_behavior_flags(if want.explode {
            flags | 0b10_0000
        } else {
            flags & !0b10_0000
        });
    }
    if want.shadow != start.shadow {
        let flags = prop.placement_flags();
        prop.set_placement_flags(if want.shadow {
            flags | 0b100
        } else {
            flags & !0b100
        });
    }
    if want.placed != start.placed {
        let flags = prop.placement_flags();
        prop.set_placement_flags(if want.placed {
            flags | 0b1
        } else {
            flags & !0b1
        });
    }
    if want.locked != start.locked {
        let mut bytes = *prop.as_bytes();
        if let Some(byte) = bytes.get_mut(0x34) {
            if want.locked {
                *byte |= 0x80;
            } else {
                *byte &= !0x80;
            }
        }
        *prop = SetProp::from_raw(bytes);
    }
}

/// Which document section [`edit_doc`] edits.
#[derive(Debug, Clone, Copy)]
enum EditKind {
    /// A header field.
    Header,
    /// An event field.
    Event,
    /// A prop field.
    Prop,
}

/// Replaces one `FIELD=VALUE` leaf in `doc`.
fn edit_doc(doc: &mut SetDoc, kind: EditKind, spec: &str) -> Result<(), String> {
    let (left, text) = spec
        .split_once('=')
        .ok_or_else(|| format!("{spec}: expected FIELD=VALUE"))?;
    let mut value = serde_json::to_value(&*doc).map_err(|e| format!("{spec}: {e}"))?;
    let leaf = find_leaf(&mut value, kind, left, spec)?;
    set_leaf(leaf, text, spec)?;
    match kind {
        EditKind::Prop => sync_prop_switches(&mut value, left, spec)?,
        EditKind::Event => sync_event_if_word(&mut value, left, spec)?,
        EditKind::Header => {}
    }
    *doc = serde_json::from_value(value).map_err(|e| format!("{spec}: {e}"))?;
    Ok(())
}

/// Keeps an event's `if_operand` and its two bytes, `if_object_1` (low) and `if_object_2`
/// (high), in step after one leaf edit.
fn sync_event_if_word(value: &mut Value, left: &str, spec: &str) -> Result<(), String> {
    let (index, field) = left
        .split_once('.')
        .ok_or_else(|| format!("{spec}: expected INDEX.FIELD"))?;
    let index: usize = index
        .parse()
        .map_err(|_| format!("{spec}: event index {index} is not a number"))?;
    let event = value
        .get_mut("events")
        .and_then(|events| events.get_mut(index))
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("{spec}: no event {index}"))?;
    let int =
        |event: &Map<String, Value>, key: &str| event.get(key).and_then(Value::as_i64).unwrap_or(0);
    match field {
        "if_operand" => {
            let [low, high] = u16::try_from(int(event, "if_operand"))
                .map_err(|e| format!("{spec}: {e}"))?
                .to_le_bytes();
            event.insert("if_object_1".into(), Value::from(i8::from_le_bytes([low])));
            event.insert("if_object_2".into(), Value::from(i8::from_le_bytes([high])));
        }
        "if_object_1" | "if_object_2" => {
            let byte = |key: &str| {
                i8::try_from(int(event, key))
                    .map(|v| v.to_le_bytes()[0])
                    .map_err(|e| format!("{spec}: {e}"))
            };
            let word = u16::from_le_bytes([byte("if_object_1")?, byte("if_object_2")?]);
            event.insert("if_operand".into(), Value::from(word));
        }
        _ => {}
    }
    Ok(())
}

/// Keeps a prop's flag bytes and their named switch bits in step after one leaf edit.
fn sync_prop_switches(value: &mut Value, left: &str, spec: &str) -> Result<(), String> {
    let (slot, field) = left
        .split_once('.')
        .ok_or_else(|| format!("{spec}: expected SLOT.FIELD"))?;
    let slot: u16 = slot
        .parse()
        .map_err(|_| format!("{spec}: prop slot {slot} is not a number"))?;
    let prop = value
        .get_mut("props")
        .and_then(Value::as_array_mut)
        .and_then(|props| {
            props
                .iter_mut()
                .find(|prop| prop.get("slot").and_then(Value::as_u64) == Some(u64::from(slot)))
        })
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("{spec}: no prop in slot {slot}"))?;
    let behavior = prop_byte(prop, "behavior_flags");
    let placement = prop_byte(prop, "placement_flags");
    let display = prop_byte(prop, "display_flags");
    let watch = prop_bool(prop, "watch");
    let autozoom = prop_bool(prop, "autozoom");
    let collision = prop_bool(prop, "collision");
    let explode = prop_bool(prop, "explode");
    let shadow = prop_bool(prop, "shadow");
    let placed = prop_bool(prop, "placed");
    let hidden = prop_bool(prop, "hidden");
    let locked = prop_bool(prop, "locked");
    match field {
        "behavior_flags" => {
            put_bool(prop, "watch", behavior & 0b10 != 0);
            put_bool(prop, "autozoom", behavior & 0b100 != 0);
            put_bool(prop, "collision", behavior & 0b1000 != 0);
            put_bool(prop, "explode", behavior & 0b10_0000 != 0);
        }
        "watch" => put_byte(
            prop,
            "behavior_flags",
            if watch {
                behavior | 0b10
            } else {
                behavior & !0b10
            },
        ),
        "autozoom" => put_byte(
            prop,
            "behavior_flags",
            if autozoom {
                behavior | 0b100
            } else {
                behavior & !0b100
            },
        ),
        "collision" => put_byte(
            prop,
            "behavior_flags",
            if collision {
                behavior | 0b1000
            } else {
                behavior & !0b1000
            },
        ),
        "explode" => put_byte(
            prop,
            "behavior_flags",
            if explode {
                behavior | 0b10_0000
            } else {
                behavior & !0b10_0000
            },
        ),
        "placement_flags" => {
            put_bool(prop, "placed", placement & 0b1 != 0);
            put_bool(prop, "shadow", placement & 0b100 != 0);
        }
        "placed" => put_byte(
            prop,
            "placement_flags",
            if placed {
                placement | 0b1
            } else {
                placement & !0b1
            },
        ),
        "shadow" => put_byte(
            prop,
            "placement_flags",
            if shadow {
                placement | 0b100
            } else {
                placement & !0b100
            },
        ),
        "display_flags" => {
            put_bool(prop, "hidden", display & 0x40 != 0);
            put_bool(prop, "locked", display & 0x80 != 0);
        }
        "hidden" => put_byte(
            prop,
            "display_flags",
            if hidden {
                display | 0x40
            } else {
                display & !0x40
            },
        ),
        "locked" => put_byte(
            prop,
            "display_flags",
            if locked {
                display | 0x80
            } else {
                display & !0x80
            },
        ),
        _ => {}
    }
    Ok(())
}

/// A prop document byte field, or zero when it is not a byte.
fn prop_byte(prop: &Map<String, Value>, field: &str) -> u8 {
    prop.get(field)
        .and_then(Value::as_u64)
        .and_then(|value| u8::try_from(value).ok())
        .unwrap_or(0)
}

/// A prop document bool field.
fn prop_bool(prop: &Map<String, Value>, field: &str) -> bool {
    prop.get(field).and_then(Value::as_bool).unwrap_or(false)
}

/// Writes a prop document byte field.
fn put_byte(prop: &mut Map<String, Value>, field: &str, value: u8) {
    if let Some(leaf) = prop.get_mut(field) {
        *leaf = Value::from(value);
    }
}

/// Writes a prop document bool field.
fn put_bool(prop: &mut Map<String, Value>, field: &str, value: bool) {
    if let Some(leaf) = prop.get_mut(field) {
        *leaf = Value::Bool(value);
    }
}

/// The leaf `left` names in `value`.
fn find_leaf<'a>(
    value: &'a mut Value,
    kind: EditKind,
    left: &str,
    spec: &str,
) -> Result<&'a mut Value, String> {
    match kind {
        EditKind::Header => value
            .get_mut("header")
            .and_then(Value::as_object_mut)
            .ok_or_else(|| format!("{spec}: no header"))?
            .get_mut(left)
            .ok_or_else(|| format!("{spec}: no header field {left}")),
        EditKind::Event => {
            let (index, rest) = left
                .split_once('.')
                .ok_or_else(|| format!("{spec}: expected INDEX.FIELD"))?;
            let index: usize = index
                .parse()
                .map_err(|_| format!("{spec}: event index {index} is not a number"))?;
            let event = value
                .get_mut("events")
                .and_then(Value::as_array_mut)
                .and_then(|events| events.get_mut(index))
                .ok_or_else(|| format!("{spec}: event {index} is out of range"))?;
            event_field(event, rest, spec)
        }
        EditKind::Prop => {
            let (slot, field) = left
                .split_once('.')
                .ok_or_else(|| format!("{spec}: expected SLOT.FIELD"))?;
            let slot: u16 = slot
                .parse()
                .map_err(|_| format!("{spec}: prop slot {slot} is not a number"))?;
            if field == "slot" {
                return Err(format!("{spec}: slot cannot be changed"));
            }
            value
                .get_mut("props")
                .and_then(Value::as_array_mut)
                .and_then(|props| {
                    props.iter_mut().find(|prop| {
                        prop.get("slot").and_then(Value::as_u64) == Some(u64::from(slot))
                    })
                })
                .ok_or_else(|| format!("{spec}: no prop in slot {slot}"))?
                .get_mut(field)
                .ok_or_else(|| format!("{spec}: no prop field {field}"))
        }
    }
}

/// The leaf `rest` names inside one event.
fn event_field<'a>(event: &'a mut Value, rest: &str, spec: &str) -> Result<&'a mut Value, String> {
    let parts: Vec<&str> = rest.split('.').collect();
    match parts.as_slice() {
        [field] => event
            .get_mut(*field)
            .ok_or_else(|| format!("{spec}: no event field {field}")),
        ["and", index, field] => {
            let index: usize = index
                .parse()
                .map_err(|_| format!("{spec}: AND index {index} is not a number"))?;
            let clause = event
                .get_mut("and")
                .and_then(Value::as_array_mut)
                .and_then(|clauses| clauses.get_mut(index))
                .ok_or_else(|| format!("{spec}: AND clause {index} is out of range"))?;
            clause
                .get_mut(*field)
                .ok_or_else(|| format!("{spec}: no AND field {field}"))
        }
        ["then", index, field] => {
            let index: usize = index
                .parse()
                .map_err(|_| format!("{spec}: THEN index {index} is not a number"))?;
            let slot = event
                .get_mut("then")
                .and_then(Value::as_array_mut)
                .and_then(|slots| slots.get_mut(index))
                .ok_or_else(|| format!("{spec}: THEN slot {index} is out of range"))?;
            slot.get_mut(*field)
                .ok_or_else(|| format!("{spec}: no THEN field {field}"))
        }
        _ => Err(format!("{spec}: unknown event field {rest}")),
    }
}

/// Replaces `leaf` with `text`, relative for a signed number, verbatim for a string.
fn set_leaf(leaf: &mut Value, text: &str, spec: &str) -> Result<(), String> {
    match leaf {
        Value::Bool(flag) => {
            *flag = match text {
                "true" => true,
                "false" => false,
                _ => return Err(format!("{spec}: expected true or false")),
            };
        }
        Value::Number(number) => {
            let current = number
                .as_i64()
                .ok_or_else(|| format!("{spec}: field is not an integer"))?;
            let value = parse_number(text, current).map_err(|e| format!("{spec}: {e}"))?;
            *leaf = Value::from(value);
        }
        _ => *leaf = Value::String(text.to_string()),
    }
    Ok(())
}

/// Parses decimal or `0x` hex, relative when prefixed `+` or `-`.
fn parse_number(text: &str, current: i64) -> Result<i64, String> {
    let (relative, sign, digits) = if let Some(rest) = text.strip_prefix('+') {
        (true, 1i64, rest)
    } else if let Some(rest) = text.strip_prefix('-') {
        (true, -1i64, rest)
    } else {
        (false, 1i64, text)
    };
    let magnitude = if let Some(hex) = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        u128::from_str_radix(hex, 16)
    } else {
        digits.parse::<u128>()
    }
    .map_err(|_| format!("{text:?} is not a number"))?;
    let magnitude = i128::try_from(magnitude).map_err(|_| format!("{text} is out of range"))?;
    let delta = i128::from(sign) * magnitude;
    let value = if relative {
        i128::from(current)
            .checked_add(delta)
            .ok_or_else(|| format!("{text} is out of range"))?
    } else {
        delta
    };
    i64::try_from(value).map_err(|_| format!("{text} is out of range"))
}

/// True when `spec` names a raw prop byte or bit rather than a documented field.
fn is_raw_prop_spec(spec: &str) -> bool {
    spec.split_once('=')
        .is_some_and(|(left, _)| left.contains(".byte[") || left.contains(".bit["))
}

/// Writes one raw prop byte or bit through the record's bytes.
fn raw_edit(set: &mut SetFile, spec: &str) -> Result<(), String> {
    let (left, text) = spec
        .split_once('=')
        .ok_or_else(|| format!("{spec}: expected FIELD=VALUE"))?;
    let (slot, field) = left
        .split_once('.')
        .ok_or_else(|| format!("{spec}: expected SLOT.FIELD"))?;
    let slot: u16 = slot
        .parse()
        .map_err(|_| format!("{spec}: prop slot {slot} is not a number"))?;
    let prop = set
        .prop_mut(slot)
        .ok_or_else(|| format!("{spec}: no prop in slot {slot}"))?;
    let mut bytes = *prop.as_bytes();
    if let Some(offset) = field
        .strip_prefix("byte[")
        .and_then(|s| s.strip_suffix(']'))
    {
        let at = parse_byte_offset(offset, spec)?;
        let current = bytes.get(at).copied().unwrap_or(0);
        let value = parse_byte_value(text, current, spec)?;
        if let Some(byte) = bytes.get_mut(at) {
            *byte = value;
        }
    } else if let Some(bit) = field.strip_prefix("bit[").and_then(|s| s.strip_suffix(']')) {
        let (offset, index) = bit
            .split_once(':')
            .ok_or_else(|| format!("{spec}: expected bit[0xNN:B]"))?;
        let at = parse_byte_offset(offset, spec)?;
        let index: u8 = index
            .parse()
            .map_err(|_| format!("{spec}: bit {index} is not a number"))?;
        if index > 7 {
            return Err(format!("{spec}: bit {index} is outside 0..=7"));
        }
        let current = bytes.get(at).copied().unwrap_or(0);
        let mask = 1u8.checked_shl(u32::from(index)).unwrap_or(0);
        let value = match text {
            "0" => current & !mask,
            "1" => current | mask,
            _ => return Err(format!("{spec}: expected 0 or 1")),
        };
        if let Some(byte) = bytes.get_mut(at) {
            *byte = value;
        }
    } else {
        return Err(format!("{spec}: expected byte[0xNN] or bit[0xNN:B]"));
    }
    *prop = SetProp::from_raw(bytes);
    Ok(())
}

/// A raw edit's byte offset, refusing the words the slot and writer own.
fn parse_byte_offset(text: &str, spec: &str) -> Result<usize, String> {
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    let at = usize::from_str_radix(digits, 16)
        .map_err(|_| format!("{spec}: byte offset {text:?} is not hex"))?;
    if (0x02..=0x3D).contains(&at) {
        Ok(at)
    } else if (0x00..=0x01).contains(&at) || (0x3E..=0x3F).contains(&at) {
        Err(format!("byte 0x{at:02X} is owned by the writer"))
    } else {
        Err(format!("{spec}: byte 0x{at:02X} is outside 0x02..=0x3D"))
    }
}

/// A raw edit's byte value, relative when prefixed `+` or `-`, wrapping refused.
fn parse_byte_value(text: &str, current: u8, spec: &str) -> Result<u8, String> {
    let (relative, sign, digits) = if let Some(rest) = text.strip_prefix('+') {
        (true, 1i64, rest)
    } else if let Some(rest) = text.strip_prefix('-') {
        (true, -1i64, rest)
    } else {
        (false, 1i64, text)
    };
    let magnitude = if let Some(hex) = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        u32::from_str_radix(hex, 16)
    } else {
        digits.parse::<u32>()
    }
    .map_err(|_| format!("{spec}: {text:?} is not a number"))?;
    let magnitude = i64::from(magnitude);
    let delta = sign * magnitude;
    let value = if relative {
        i64::from(current) + delta
    } else {
        delta
    };
    u8::try_from(value).map_err(|_| format!("{spec}: {text} is outside 0..=255"))
}

/// The first differing JSON path, objects walked in key order and props named by slot.
fn first_diff_path(want: &Value, got: &Value) -> String {
    diff_path(want, got, "").unwrap_or_default()
}

/// One step of [`first_diff_path`].
fn diff_path(want: &Value, got: &Value, path: &str) -> Option<String> {
    match (want, got) {
        (Value::Object(want_map), Value::Object(got_map)) => {
            for (key, want_value) in want_map {
                let child = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                match got_map.get(key) {
                    Some(got_value) => {
                        if let Some(found) = diff_path(want_value, got_value, &child) {
                            return Some(found);
                        }
                    }
                    None => return Some(child),
                }
            }
            None
        }
        (Value::Array(want_items), Value::Array(got_items)) => {
            for (index, want_item) in want_items.iter().enumerate() {
                let child = if path == "props" {
                    let slot = want_item.get("slot").and_then(Value::as_u64).unwrap_or(0);
                    format!("{path}[slot {slot}]")
                } else {
                    format!("{path}[{index}]")
                };
                match got_items.get(index) {
                    Some(got_item) => {
                        if let Some(found) = diff_path(want_item, got_item, &child) {
                            return Some(found);
                        }
                    }
                    None => return Some(child),
                }
            }
            if want_items.len() != got_items.len() {
                return Some(path.to_string());
            }
            None
        }
        _ => {
            if want == got {
                None
            } else {
                Some(path.to_string())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fixture with one prop and two events.
    const MINIMAL: &[u8] = include_bytes!("../../../tests/fixtures/synthetic_minimal.set");

    /// Sorted keys of a JSON object, as strings borrowed from it.
    fn keys(value: &Value) -> Vec<&str> {
        value
            .as_object()
            .expect("JSON object")
            .keys()
            .map(String::as_str)
            .collect()
    }

    #[test]
    fn dump_keys_are_the_documented_fields() {
        let set = SetFile::from_bytes(MINIMAL).expect("fixture parses");
        let value = serde_json::to_value(dump(&set)).expect("document serializes");

        let mut header_keys = keys(&value["header"]);
        header_keys.sort_unstable();
        let mut expected_header = vec![
            "stunt_name",
            "recording_mode",
            "first_take_bonus",
            "crash_penalty",
            "vehicle_flags",
            "time_of_day",
            "initial_view_mode",
            "default_camera",
            "weapon_type",
            "max_takes",
            "take_penalty",
        ];
        expected_header.sort_unstable();
        assert_eq!(header_keys, expected_header);

        let mut prop_keys = keys(&value["props"][0]);
        prop_keys.sort_unstable();
        let mut expected_prop = vec![
            "slot",
            "position_x",
            "position_y",
            "position_z",
            "behavior_flags",
            "placement_flags",
            "display_flags",
            "object_model_id",
            "roll",
            "pitch",
            "yaw",
            "watch_object",
            "method_object",
            "speed",
            "zoom",
            "method",
            "acceleration",
            "hidden",
            "watch",
            "autozoom",
            "collision",
            "explode",
            "shadow",
            "placed",
            "locked",
        ];
        expected_prop.sort_unstable();
        assert_eq!(prop_keys, expected_prop);
    }

    #[test]
    fn vocab_json_lists_every_clause_and_the_dword_change_operand() {
        let value = vocab_json();
        assert_eq!(value["if"].as_array().map(Vec::len), Some(5));
        assert_eq!(value["and"].as_array().map(Vec::len), Some(9));
        assert_eq!(value["then"].as_array().map(Vec::len), Some(17));
        assert_eq!(value["then"][6]["operands"][2]["part"], "dword");
    }

    #[test]
    fn vocab_json_matches_the_pinned_fixture() {
        let pinned = include_str!("../../../tests/fixtures/set_vocab.json");
        let mut text = serde_json::to_string_pretty(&vocab_json()).unwrap();
        text.push('\n');
        assert_eq!(
            pinned, text,
            "regenerate tests/fixtures/set_vocab.json with `stuntreel set vocab --json`"
        );
    }
}
