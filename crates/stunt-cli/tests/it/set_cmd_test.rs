//! `stuntreel set` reads and writes a `.SET` as JSON, or as text for a person.
//!
//! `dump` and `show` read one without changing it; `apply` writes the document back and `edit`
//! changes named fields or raw prop bytes. A refused command writes no output file.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

use super::workers_test::{stuntreel, workspace_root};

/// Runs `stuntreel set <args> <input>`.
fn set_output(args: &[&str], input: &Path) -> Output {
    Command::new(stuntreel())
        // No data root, so a film with no .ALL never finds the kit island.
        .env("STUNT_DATA_ROOT", "")
        .arg("set")
        .args(args)
        .arg(input)
        .output()
        .expect("run stuntreel set")
}

/// Runs `stuntreel set <args>`.
fn run_set(args: &[&str]) -> Output {
    Command::new(stuntreel())
        // No data root, so a film with no .ALL never finds the kit island.
        .env("STUNT_DATA_ROOT", "")
        .arg("set")
        .args(args)
        .output()
        .expect("run stuntreel set")
}

fn fixture(name: &str) -> PathBuf {
    workspace_root().join("tests/fixtures").join(name)
}

fn stdout_json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).expect("stdout is JSON")
}

/// The JSON chunk of a `.glb`.
fn glb_json(bytes: &[u8]) -> Value {
    assert!(
        bytes.len() >= 20,
        "GLB holds a header and a JSON chunk header"
    );
    assert_eq!(&bytes[..4], b"glTF", "GLB magic");
    let len = u32::from_le_bytes(bytes[12..16].try_into().expect("four length bytes")) as usize;
    serde_json::from_slice(&bytes[20..20 + len]).expect("GLB JSON chunk")
}

/// A path as the command line spells it.
fn text(path: &Path) -> &str {
    path.to_str().expect("UTF-8 path")
}

/// An empty directory for one test's inputs and outputs.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("stunt-reel-set-{}-{name}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("clear scratch dir");
    }
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

/// `path` as the JSON `dump` prints.
fn dump_json(path: &Path) -> Value {
    let output = run_set(&["dump", text(path)]);
    assert!(
        output.status.success(),
        "dump {} failed: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    stdout_json(&output)
}

/// Writes `value` as the JSON file `apply` reads.
fn write_json(path: &Path, value: &Value) {
    let bytes = serde_json::to_vec_pretty(value).expect("serialize JSON");
    fs::write(path, bytes).expect("write JSON");
}

/// The offsets at which two byte strings differ.
fn differing_offsets(left: &[u8], right: &[u8]) -> Vec<usize> {
    assert_eq!(left.len(), right.len(), "byte lengths differ");
    (0..left.len())
        .filter(|&offset| left[offset] != right[offset])
        .collect()
}

/// Asserts the command was refused and left no `out` file behind.
fn assert_refused(output: &Output, out: &Path) {
    assert!(
        !output.status.success(),
        "command unexpectedly succeeded: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!out.exists(), "refused command wrote {}", out.display());
}

#[test]
fn dump_minimal_has_the_format_and_one_prop_per_record() {
    let path = fixture("synthetic_minimal.set");
    let output = set_output(&["dump"], &path);
    assert!(
        output.status.success(),
        "dump failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = stdout_json(&output);
    assert_eq!(value["format"], "stuntreel-set/1");
    let events = value["events"].as_array().expect("events array").len();
    let props = value["props"].as_array().expect("props array").len();
    let file_len = usize::try_from(fs::metadata(&path).expect("fixture metadata").len())
        .expect("file length fits usize");
    assert_eq!(props, (file_len - 0x54 - 67 * events) / 64);
}

#[test]
fn dump_prop_gap_lists_slots_in_order() {
    let path = fixture("synthetic_prop_gap.set");
    let output = set_output(&["dump"], &path);
    assert!(
        output.status.success(),
        "dump failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = stdout_json(&output);
    let slots: Vec<u64> = value["props"]
        .as_array()
        .expect("props array")
        .iter()
        .map(|prop| prop["slot"].as_u64().expect("slot"))
        .collect();
    assert_eq!(slots.first(), Some(&0));
    assert!(
        slots
            .windows(2)
            .all(|pair| matches!(pair, [left, right] if left < right)),
        "slots do not strictly ascend: {slots:?}"
    );
}

#[test]
fn show_json_equals_dump() {
    for name in ["synthetic_minimal.set", "synthetic_prop_gap.set"] {
        let path = fixture(name);
        let dump = set_output(&["dump"], &path);
        assert!(
            dump.status.success(),
            "{name}: dump failed: {}",
            String::from_utf8_lossy(&dump.stderr)
        );
        let show = set_output(&["show", "--json"], &path);
        assert!(
            show.status.success(),
            "{name}: show --json failed: {}",
            String::from_utf8_lossy(&show.stderr)
        );
        assert_eq!(
            show.stdout, dump.stdout,
            "{name}: show --json differs from dump"
        );
    }
}

#[test]
fn show_text_names_every_header_field() {
    let path = fixture("synthetic_minimal.set");
    let output = set_output(&["show"], &path);
    assert!(
        output.status.success(),
        "show failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).expect("UTF-8 output");
    for field in [
        "first_take_bonus = ",
        "crash_penalty = ",
        "time_of_day = ",
        "take_penalty = ",
        "[prop 0]",
    ] {
        assert!(
            text.lines().any(|line| line.starts_with(field)),
            "missing a line starting with {field:?}:\n{text}"
        );
    }
}

#[test]
fn dump_refuses_a_short_file() {
    let path =
        std::env::temp_dir().join(format!("stunt-reel-set-short-{}.set", std::process::id()));
    fs::write(&path, [0u8; 10]).expect("write short file");
    let output = set_output(&["dump"], &path);
    drop(fs::remove_file(&path));
    assert!(!output.status.success(), "short file was accepted");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("parse"),
        "stderr does not name a parse error: {stderr}"
    );
}

#[test]
fn apply_of_own_dump_is_byte_identical() {
    for name in ["synthetic_minimal.set", "synthetic_prop_gap.set"] {
        let base = fixture(name);
        let dir = scratch(&format!("apply-roundtrip-{name}"));
        let edits = dir.join("dump.json");
        let out = dir.join("out.set");
        let dump = run_set(&["dump", text(&base), "--out", text(&edits)]);
        assert!(
            dump.status.success(),
            "{name}: dump failed: {}",
            String::from_utf8_lossy(&dump.stderr)
        );
        let apply = run_set(&["apply", text(&base), text(&edits), text(&out)]);
        assert!(
            apply.status.success(),
            "{name}: apply failed: {}",
            String::from_utf8_lossy(&apply.stderr)
        );
        assert_eq!(
            fs::read(&out).expect("read output"),
            fs::read(&base).expect("read base"),
            "{name}: apply of its own dump changed bytes"
        );
    }
}

#[test]
fn edit_first_take_bonus_changes_only_bytes_0x28_0x29() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("edit-first-take-bonus");
    let out = dir.join("out.set");
    let edit = run_set(&[
        "edit",
        text(&base),
        text(&out),
        "--header",
        "first_take_bonus=1234",
    ]);
    assert!(
        edit.status.success(),
        "edit failed: {}",
        String::from_utf8_lossy(&edit.stderr)
    );
    let before = fs::read(&base).expect("read base");
    let after = fs::read(&out).expect("read output");
    assert_eq!(
        differing_offsets(&before, &after),
        vec![0x28, 0x29],
        "first_take_bonus touched other bytes"
    );
    assert_eq!(
        u16::from_le_bytes([after[0x28], after[0x29]]),
        1234,
        "first_take_bonus is not 1234"
    );
}

#[test]
fn edit_relative_prop_yaw() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("edit-relative-yaw");
    let out = dir.join("out.set");
    let before = dump_json(&base);
    let old = before["props"][0]["yaw"].as_i64().expect("yaw");
    let edit = run_set(&["edit", text(&base), text(&out), "--prop", "0.yaw=+10"]);
    assert!(
        edit.status.success(),
        "edit failed: {}",
        String::from_utf8_lossy(&edit.stderr)
    );
    let after = dump_json(&out);
    assert_eq!(
        after["props"][0]["yaw"].as_i64().expect("yaw"),
        old + 10,
        "relative yaw is not the old value plus ten"
    );
}

#[test]
fn edit_hidden_sets_bit_6_of_0x34() {
    let base = fixture("synthetic_minimal.set");
    let bytes = fs::read(&base).expect("read base");
    let prop_at = 0x54 + 67 * usize::from(bytes[0x53]);
    assert_eq!(
        bytes[prop_at + 0x34] & 0x40,
        0x40,
        "fixture prop is not hidden"
    );
    let dir = scratch("edit-hidden");
    let out = dir.join("out.set");
    let edit = run_set(&["edit", text(&base), text(&out), "--prop", "0.hidden=false"]);
    assert!(
        edit.status.success(),
        "edit failed: {}",
        String::from_utf8_lossy(&edit.stderr)
    );
    let after = fs::read(&out).expect("read output");
    assert_eq!(
        differing_offsets(&bytes, &after),
        vec![prop_at + 0x34],
        "hidden touched other bytes"
    );
    assert_eq!(after[prop_at + 0x34] & 0x40, 0, "hidden bit 6 is still set");
}

#[test]
fn edit_locked_and_display_flags_change_only_byte_0x34() {
    let base = fixture("synthetic_minimal.set");
    let bytes = fs::read(&base).expect("read base");
    let at = 0x54 + 67 * usize::from(bytes[0x53]) + 0x34;
    let original = bytes[at];
    assert_eq!(
        original & 0x8C,
        0,
        "fixture prop already sets bit 2, 3 or 7"
    );
    let dir = scratch("edit-locked");
    let edit = |input: &Path, name: &str, spec: &str| {
        let out = dir.join(name);
        let output = run_set(&["edit", text(input), text(&out), "--prop", spec]);
        assert!(
            output.status.success(),
            "edit {spec} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        out
    };
    let assert_byte = |path: &Path, want: u8| {
        let after = fs::read(path).expect("read output");
        assert_eq!(differing_offsets(&bytes, &after), vec![at]);
        assert_eq!(after[at], want);
    };

    let spec = format!("0.display_flags={}", original | 0x0C);
    let flagged = edit(&base, "flagged.set", &spec);
    assert_byte(&flagged, original | 0x0C);

    let locked = edit(&flagged, "locked.set", "0.locked=true");
    assert_byte(&locked, original | 0x8C);

    let unlocked = edit(&locked, "unlocked.set", "0.locked=false");
    assert_byte(&unlocked, original | 0x0C);

    let spec = format!("0.display_flags={original}");
    let cleared = edit(&unlocked, "cleared.set", &spec);
    assert_eq!(fs::read(cleared).expect("read output"), bytes);
}

#[test]
fn apply_inserts_and_removes_props() {
    let base = fixture("synthetic_prop_gap.set");
    let dir = scratch("apply-insert-remove");
    let mut doc = dump_json(&base);
    let slots: Vec<u64> = doc["props"]
        .as_array()
        .expect("props array")
        .iter()
        .map(|prop| prop["slot"].as_u64().expect("slot"))
        .collect();
    let inserted = (0u64..40)
        .find(|slot| !slots.contains(slot))
        .expect("a free slot below 40");
    let last = slots
        .iter()
        .copied()
        .filter(|&slot| slot != 0)
        .max()
        .expect("a non-zero slot");
    let mut copy = doc["props"][0].clone();
    copy["slot"] = json!(inserted);
    doc["props"]
        .as_array_mut()
        .expect("props array")
        .retain(|prop| prop["slot"].as_u64() != Some(last));
    doc["props"].as_array_mut().expect("props array").push(copy);
    let mut expected: Vec<u64> = slots.iter().copied().filter(|&slot| slot != last).collect();
    expected.push(inserted);
    expected.sort_unstable();
    let edits = dir.join("edits.json");
    write_json(&edits, &doc);
    let out = dir.join("out.set");
    let apply = run_set(&["apply", text(&base), text(&edits), text(&out)]);
    assert!(
        apply.status.success(),
        "apply failed: {}",
        String::from_utf8_lossy(&apply.stderr)
    );
    let after = dump_json(&out);
    let after_slots: Vec<u64> = after["props"]
        .as_array()
        .expect("props array")
        .iter()
        .map(|prop| prop["slot"].as_u64().expect("slot"))
        .collect();
    assert_eq!(
        after_slots, expected,
        "props after applying the inserted and removed slots"
    );
}

#[test]
fn refuses_unknown_field() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("refuse-unknown-field");
    let out = dir.join("out.set");
    let output = run_set(&["edit", text(&base), text(&out), "--header", "nope=1"]);
    assert_refused(&output, &out);
}

#[test]
fn refuses_out_of_range() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("refuse-out-of-range");
    let out = dir.join("out.set");
    let output = run_set(&["edit", text(&base), text(&out), "--header", "max_takes=256"]);
    assert_refused(&output, &out);
}

#[test]
fn refuses_missing_slot() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("refuse-missing-slot");
    let out = dir.join("out.set");
    let output = run_set(&["edit", text(&base), text(&out), "--prop", "39.yaw=1"]);
    assert_refused(&output, &out);
}

#[test]
fn refuses_removing_slot_0() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("refuse-remove-slot-0");
    let mut doc = dump_json(&base);
    doc["props"]
        .as_array_mut()
        .expect("props array")
        .retain(|prop| prop["slot"].as_u64() != Some(0));
    let edits = dir.join("edits.json");
    write_json(&edits, &doc);
    let out = dir.join("out.set");
    let output = run_set(&["apply", text(&base), text(&edits), text(&out)]);
    assert_refused(&output, &out);
}

#[test]
fn refuses_wrong_format() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("refuse-wrong-format");
    let mut doc = dump_json(&base);
    doc["format"] = json!("x");
    let edits = dir.join("edits.json");
    write_json(&edits, &doc);
    let out = dir.join("out.set");
    let output = run_set(&["apply", text(&base), text(&edits), text(&out)]);
    assert_refused(&output, &out);
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("unsupported format"),
        "stderr does not name the format: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn refuses_read_only_vehicle_flags() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("refuse-vehicle-flags");
    let mut doc = dump_json(&base);
    let flags = doc["header"]["vehicle_flags"]
        .as_u64()
        .expect("vehicle_flags");
    doc["header"]["vehicle_flags"] = json!(flags ^ 1);
    let edits = dir.join("edits.json");
    write_json(&edits, &doc);
    let out = dir.join("out.set");
    let output = run_set(&["apply", text(&base), text(&edits), text(&out)]);
    assert_refused(&output, &out);
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("vehicle_flags is read-only"),
        "stderr does not name the read-only field: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn refuses_conflicting_fields() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("refuse-conflicting-fields");
    let mut doc = dump_json(&base);
    let events = doc["events"].as_array_mut().expect("events array");
    if events.is_empty() {
        return;
    }
    events[0]["if_operand"] = json!(0x0102u64);
    events[0]["if_object_1"] = json!(5i64);
    let edits = dir.join("edits.json");
    write_json(&edits, &doc);
    let out = dir.join("out.set");
    let output = run_set(&["apply", text(&base), text(&edits), text(&out)]);
    assert_refused(&output, &out);
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("fields conflict"),
        "stderr does not name the conflict: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn refuses_out_equal_to_in() {
    let base = fixture("synthetic_minimal.set");
    let before = fs::read(&base).expect("read base");
    let output = run_set(&[
        "edit",
        text(&base),
        text(&base),
        "--header",
        "first_take_bonus=1234",
    ]);
    assert!(
        !output.status.success(),
        "edit out of its own input succeeded"
    );
    assert_eq!(
        fs::read(&base).expect("read base"),
        before,
        "refused edit changed its input"
    );
}

#[test]
fn raw_byte_edit_touches_one_byte() {
    let base = fixture("synthetic_minimal.set");
    let bytes = fs::read(&base).expect("read base");
    let prop_at = 0x54 + 67 * usize::from(bytes[0x53]);
    let dir = scratch("raw-byte-edit");
    let out = dir.join("out.set");
    let edit = run_set(&[
        "edit",
        text(&base),
        text(&out),
        "--prop",
        "0.byte[0x18]=0xAB",
    ]);
    assert!(
        edit.status.success(),
        "edit failed: {}",
        String::from_utf8_lossy(&edit.stderr)
    );
    let after = fs::read(&out).expect("read output");
    assert_eq!(
        differing_offsets(&bytes, &after),
        vec![prop_at + 0x18],
        "raw byte edit touched other bytes"
    );
    assert_eq!(
        after[prop_at + 0x18],
        0xAB,
        "raw byte edit did not write 0xAB"
    );
}

#[test]
fn raw_bit_edit_flips_one_bit() {
    let base = fixture("synthetic_minimal.set");
    let bytes = fs::read(&base).expect("read base");
    let prop_at = 0x54 + 67 * usize::from(bytes[0x53]);
    let at = prop_at + 0x35;
    assert_eq!(bytes[at] & 0x08, 0, "fixture bit 3 is already set");
    let dir = scratch("raw-bit-edit");
    let out = dir.join("out.set");
    let edit = run_set(&["edit", text(&base), text(&out), "--prop", "0.bit[0x35:3]=1"]);
    assert!(
        edit.status.success(),
        "edit failed: {}",
        String::from_utf8_lossy(&edit.stderr)
    );
    let after = fs::read(&out).expect("read output");
    assert_eq!(
        differing_offsets(&bytes, &after),
        vec![at],
        "raw bit edit touched other bytes"
    );
    assert_eq!(after[at], 0x08, "raw bit edit did not set bit 3 alone");
}

#[test]
fn raw_edit_refuses_writer_bytes() {
    let base = fixture("synthetic_minimal.set");
    let dir = scratch("raw-refuse-writer");
    for (index, spec) in ["0.byte[0x3E]=0", "0.byte[0x00]=0", "0.byte[0x40]=0"]
        .into_iter()
        .enumerate()
    {
        let out = dir.join(format!("out-{index}.set"));
        let output = run_set(&["edit", text(&base), text(&out), "--prop", spec]);
        assert_refused(&output, &out);
        if spec != "0.byte[0x40]=0" {
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("owned by the writer"),
                "{spec}: stderr does not name the writer: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

/// Runs `set edit --event <spec>` on the minimal fixture; returns (base, output) bytes, or `None`
/// when the fixture has no event.
fn edit_event(name: &str, spec: &str) -> Option<(Vec<u8>, Vec<u8>)> {
    let base = fixture("synthetic_minimal.set");
    if dump_json(&base)["events"]
        .as_array()
        .is_none_or(Vec::is_empty)
    {
        return None;
    }
    let out = scratch(name).join("out.set");
    let edit = run_set(&["edit", text(&base), text(&out), "--event", spec]);
    assert!(
        edit.status.success(),
        "edit --event {spec} failed: {}",
        String::from_utf8_lossy(&edit.stderr)
    );
    Some((
        fs::read(&base).expect("read base"),
        fs::read(&out).expect("read output"),
    ))
}

/// Event 0's first byte in the file: events follow the 0x54-byte header.
const EVENT_0: usize = 0x54;

#[test]
fn edit_event_if_type_changes_only_its_byte() {
    let Some((before, after)) = edit_event("edit-event-if-type", "0.if_type=+1") else {
        return;
    };
    assert_eq!(differing_offsets(&before, &after), vec![EVENT_0]);
    assert_eq!(after[EVENT_0], before[EVENT_0].wrapping_add(1));
}

#[test]
fn edit_event_if_operand_writes_both_object_bytes() {
    let Some((before, after)) = edit_event("edit-event-if-operand", "0.if_operand=0x8102") else {
        return;
    };
    assert!(
        differing_offsets(&before, &after)
            .iter()
            .all(|at| (EVENT_0 + 1..=EVENT_0 + 2).contains(at)),
        "if_operand touched bytes outside event +1..+2"
    );
    assert_eq!(&after[EVENT_0 + 1..=EVENT_0 + 2], &[0x02, 0x81]);
}

#[test]
fn edit_event_if_object_1_writes_the_operand_low_byte() {
    let Some((before, after)) = edit_event("edit-event-if-object-1", "0.if_object_1=5") else {
        return;
    };
    assert!(
        differing_offsets(&before, &after)
            .iter()
            .all(|&at| at == EVENT_0 + 1),
        "if_object_1 touched bytes other than event +1"
    );
    assert_eq!(after[EVENT_0 + 1], 5);
    assert_eq!(after[EVENT_0 + 2], before[EVENT_0 + 2]);
}

#[test]
fn export_glb_writes_a_node_per_prop_with_its_dump_extras() {
    let dir = scratch("export-glb");
    fs::copy(fixture("synthetic_minimal.res"), dir.join("X.RES")).expect("copy RES fixture");
    let input = fixture("synthetic_minimal.set");
    let out = dir.join("out.glb");
    let output = run_set(&[
        "export-glb",
        text(&input),
        "--res",
        text(&dir),
        "--out",
        text(&out),
    ]);
    assert!(
        output.status.success(),
        "export-glb failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let glb = glb_json(&fs::read(&out).expect("read GLB"));
    let dump = dump_json(&input);
    let props = dump["props"].as_array().expect("props array");
    let nodes = glb["nodes"].as_array().expect("nodes array");
    assert_eq!(nodes.len(), props.len(), "one node per prop");
    for prop in props {
        let slot = prop["slot"].as_u64().expect("slot");
        let name = format!("slot_{slot:02}");
        let node = nodes
            .iter()
            .find(|node| node["name"] == name.as_str())
            .unwrap_or_else(|| panic!("{name}"));
        let mut expected = prop.clone();
        expected
            .as_object_mut()
            .expect("prop object")
            .insert("stuntreel_slot".to_string(), json!(slot));
        assert_eq!(node["extras"], expected, "{name} extras");
    }

    let set = &glb["scenes"][0]["extras"]["stuntreel_set"];
    assert_eq!(set["header"], dump["header"]);
    assert_eq!(set["events"], dump["events"]);
    let sha = set["sha256"].as_str().expect("sha256 string");
    assert_eq!(sha.len(), 64, "sha256 is 64 hex digits");
    assert!(
        sha.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "sha256 is hex: {sha}"
    );

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("does not resolve"),
        "stderr has the unresolved-shape warning: {stderr}"
    );
}

#[test]
fn export_glb_refuses_a_missing_res_directory() {
    let dir = scratch("export-glb-missing-res");
    let missing = dir.join("NO_RES");
    let input = fixture("synthetic_minimal.set");
    let out = dir.join("out.glb");
    let output = run_set(&[
        "export-glb",
        text(&input),
        "--res",
        text(&missing),
        "--out",
        text(&out),
    ]);
    assert!(
        !output.status.success(),
        "missing --res directory was accepted"
    );
    assert!(!out.exists(), "refused command wrote {}", out.display());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(text(&missing)),
        "stderr names the missing directory: {stderr}"
    );
}
