//! `.SET` reader and writer: unedited files round-trip byte for byte, and each setter changes
//! only its own bytes (plus the derived next-slot copy and event count).

use std::fs;
use std::path::{Path, PathBuf};

use proptest::prelude::*;
use stunt_core::set::{SetError, SetEvent, SetFile, SetProp, ThenSlot};

fn fixture(name: &str) -> Vec<u8> {
    let path = crate::test_support::workspace_root()
        .join("tests/fixtures")
        .join(name);
    fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn minimal() -> (Vec<u8>, SetFile) {
    let bytes = fixture("synthetic_minimal.set");
    let set = SetFile::from_bytes(&bytes).expect("synthetic_minimal.set parses");
    (bytes, set)
}

/// Offsets where two equal-length byte strings differ.
fn diff(a: &[u8], b: &[u8]) -> Vec<usize> {
    assert_eq!(a.len(), b.len(), "lengths differ");
    a.iter()
        .zip(b)
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(i, _)| i)
        .collect()
}

const PROPS_AT: usize = 0x54 + 2 * 67;

#[test]
fn test_minimal_round_trips() {
    let (bytes, set) = minimal();
    assert_eq!(set.events().len(), 2);
    assert_eq!(set.props().len(), 1);
    assert_eq!(set.header().stunt_name(), b"SYNTHETIC SET");
    assert_eq!(set.to_bytes().unwrap(), bytes);
}

#[test]
fn test_gap_fixture_round_trips() {
    let bytes = fixture("synthetic_prop_gap.set");
    let set = SetFile::from_bytes(&bytes).expect("parses");
    let slots: Vec<u16> = set.props().iter().map(SetProp::slot).collect();
    assert_eq!(slots, [0, 1, 3]);
    assert_eq!(set.to_bytes().unwrap(), bytes);
}

/// The committed gap fixture is the encoder's output for these edits of the minimal set, so
/// the Python schema test that parses it checks the encoder against `set.ksy`.
#[test]
fn test_encoder_writes_gap_fixture() {
    let (_, mut set) = minimal();
    set.header_mut().set_stunt_name(b"PROP GAP").unwrap();
    set.events_mut().pop();
    let mut one = SetProp::new(1);
    one.set_behavior_flags(0x07);
    one.set_placement_flags(0x01);
    one.set_object_model_id(0x0203);
    one.set_position([10 << 16, -(5 << 16), -(20 << 16)]);
    set.insert_prop(one).unwrap();
    let mut three = SetProp::new(3);
    three.set_behavior_flags(0x01);
    three.set_object_model_id(0x0105);
    three.set_hidden(true);
    set.insert_prop(three).unwrap();
    let out = set.to_bytes().unwrap();

    let path = crate::test_support::workspace_root().join("tests/fixtures/synthetic_prop_gap.set");
    if std::env::var_os("STUNT_BLESS").is_some() {
        fs::write(&path, &out).unwrap();
    }
    assert_eq!(out, fixture("synthetic_prop_gap.set"));
    // Slot 0's trailing word copies slot 1's flags; slot 1 has no slot 2, so it keeps zeros.
    let parsed = SetFile::from_bytes(&out).unwrap();
    assert_eq!(parsed.props()[0].next_slot_flags(), [0x07, 0x01]);
    assert_eq!(parsed.props()[1].next_slot_flags(), [0, 0]);
}

#[test]
fn test_header_setters_touch_only_their_bytes() {
    let (bytes, mut set) = minimal();
    set.header_mut().set_first_take_bonus(0xBEEF);
    assert_eq!(diff(&bytes, &set.to_bytes().unwrap()), [0x28, 0x29]);
    let (_, mut set) = minimal();
    set.header_mut().set_take_penalty(0x0102);
    assert_eq!(diff(&bytes, &set.to_bytes().unwrap()), [0x34, 0x35]);
    let (_, mut set) = minimal();
    set.header_mut().set_initial_view_mode(7);
    assert_eq!(diff(&bytes, &set.to_bytes().unwrap()), [0x30]);
    let (_, mut set) = minimal();
    assert_eq!(
        set.header_mut().set_stunt_name(&[b'A'; 31]),
        Err(SetError::NameTooLong(31))
    );
}

#[test]
fn test_time_of_day_minutes_match_the_editor() {
    let (_, mut set) = minimal();
    for (minutes, word) in [(720, 0x002D), (900, 0x202D), (540, 0xE02D), (0, 0x802D)] {
        set.header_mut().set_time_of_day_minutes(minutes);
        assert_eq!(set.header().time_of_day(), word);
        assert_eq!(set.header().time_of_day_minutes(), minutes);
    }
    for minutes in 0..1440 {
        set.header_mut().set_time_of_day_minutes(minutes);
        assert_eq!(set.header().time_of_day_minutes(), minutes);
    }
}

#[test]
fn test_event_setters_touch_only_their_bytes() {
    let (bytes, mut set) = minimal();
    set.events_mut()[1].set_if_operand(0x1234);
    assert_eq!(
        diff(&bytes, &set.to_bytes().unwrap()),
        [0x54 + 67 + 1, 0x54 + 67 + 2]
    );

    let (_, mut set) = minimal();
    let slot = ThenSlot {
        action_type: 9,
        target: -1,
        ..set.events_mut()[0].then_slot(7).unwrap()
    };
    set.events_mut()[0].set_then_slot(7, slot).unwrap();
    let at = 0x54 + 0x0B + 7 * 7;
    let changed = diff(&bytes, &set.to_bytes().unwrap());
    assert!(
        changed.iter().all(|&i| (at..at + 2).contains(&i)),
        "{changed:?}"
    );
    assert_eq!(set.events()[0].then_slot(7).unwrap(), slot);
    set.events()[0].then_slot(8).unwrap_err();
    set.events()[0].and_clause(2).unwrap_err();
}

#[test]
fn test_event_count_follows_list() {
    let (_, mut set) = minimal();
    set.events_mut().push(SetEvent::empty());
    let out = set.to_bytes().unwrap();
    assert_eq!(out[0x53], 3);
    assert_eq!(SetFile::from_bytes(&out).unwrap().events(), set.events());
}

#[test]
fn test_prop_slot_rules() {
    let (_, mut set) = minimal();
    assert_eq!(
        set.insert_prop(SetProp::new(0)),
        Err(SetError::SlotTaken(0))
    );
    assert!(set.insert_prop(SetProp::new(40)).is_err());
    assert_eq!(set.remove_prop(0), Err(SetError::SlotZero));
    set.insert_prop(SetProp::new(5)).unwrap();
    set.insert_prop(SetProp::new(2)).unwrap();
    let slots: Vec<u16> = set.props().iter().map(SetProp::slot).collect();
    assert_eq!(slots, [0, 2, 5]);
    assert!(set.remove_prop(2).unwrap().is_some());
    assert!(set.remove_prop(2).unwrap().is_none());
}

#[test]
fn test_writer_refuses_replaced_slot_word() {
    let (_, mut set) = minimal();
    set.insert_prop(SetProp::new(3)).unwrap();
    *set.prop_mut(3).unwrap() = SetProp::new(0);
    assert!(matches!(set.to_bytes(), Err(SetError::BadSlots { .. })));
}

#[test]
fn test_flag_edit_updates_previous_slot_copy() {
    let bytes = fixture("synthetic_prop_gap.set");
    let mut set = SetFile::from_bytes(&bytes).unwrap();
    set.prop_mut(1).unwrap().set_placement_flags(0x09);
    let changed = diff(&bytes, &set.to_bytes().unwrap());
    let base = 0x54 + 67;
    assert_eq!(changed, [base + 0x3F, base + 64 + 0x03]);
}

#[test]
fn test_rejects_malformed() {
    let (bytes, _) = minimal();
    assert!(matches!(
        SetFile::from_bytes(&bytes[..50]),
        Err(SetError::Truncated { .. })
    ));
    assert!(matches!(
        SetFile::from_bytes(&bytes[..bytes.len() - 1]),
        Err(SetError::BadSize { .. })
    ));
    let mut bad = bytes.clone();
    bad[0x52] = 4;
    assert_eq!(SetFile::from_bytes(&bad), Err(SetError::ThenSlotCount(4)));
    let mut bad = bytes;
    bad[PROPS_AT] = 1;
    assert!(matches!(
        SetFile::from_bytes(&bad),
        Err(SetError::BadSlots { .. })
    ));
}

proptest! {
    #![proptest_config(crate::common::props::config())]

    /// Any field edits re-parse to the same document.
    #[test]
    fn prop_edits_reparse(
        bonus in any::<u16>(), operand in any::<u16>(), slot in 1u16..40,
        pos in any::<[i32; 3]>(), flags in any::<[u8; 2]>(), hidden in any::<bool>(),
    ) {
        let (_, mut set) = minimal();
        set.header_mut().set_first_take_bonus(bonus);
        set.events_mut()[0].set_and_clause(1, 2, operand).unwrap();
        let mut prop = SetProp::new(slot);
        prop.set_position(pos);
        prop.set_behavior_flags(flags[0]);
        prop.set_placement_flags(flags[1]);
        prop.set_hidden(hidden);
        set.insert_prop(prop).unwrap();
        let out = set.to_bytes().unwrap();
        let back = SetFile::from_bytes(&out).unwrap();
        prop_assert_eq!(back.to_bytes().unwrap(), out);
        prop_assert_eq!(back.prop(slot).unwrap().position(), pos);
    }
}

fn collect_sets(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_sets(&path, out);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("set"))
        {
            out.push(path);
        }
    }
}

#[test]
#[ignore = "requires the game files in corpus/"]
fn test_corpus_sets_round_trip() {
    let root = std::env::var_os("STUNT_CORPUS").map_or_else(
        || crate::test_support::workspace_root().join("corpus"),
        PathBuf::from,
    );
    let mut paths = Vec::new();
    collect_sets(&root, &mut paths);
    assert!(!paths.is_empty(), "no .SET under {}", root.display());
    for path in &paths {
        let bytes = fs::read(path).unwrap();
        let set = SetFile::from_bytes(&bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(set.to_bytes().unwrap(), bytes, "{}", path.display());
    }
    eprintln!("{} sets round-trip", paths.len());
}

/// The 32 contest scenes in `SCENES.RES` (`research/formats/res.md` § 3.7): each is a leading byte 0-3, a briefing ended by two NULs, a `.SET` byte-identical to a `SETS\` replica, and `0xFF`.
#[test]
#[ignore = "requires the game files in corpus/"]
fn test_corpus_contest_scenes_are_the_replicas() {
    let root = std::env::var_os("STUNT_CORPUS")
        .map_or_else(
            || crate::test_support::workspace_root().join("corpus"),
            PathBuf::from,
        )
        .join("stuntisl");
    let res = fs::read(root.join("RES/SCENES.RES")).unwrap();
    let regions = stunt_core::vfs::res_regions(&res).unwrap();
    assert_eq!(regions.index, 0x90);
    let mut replicas = Vec::new();
    collect_sets(&root.join("SETS"), &mut replicas);
    let replicas: Vec<Vec<u8>> = replicas.iter().map(|p| fs::read(p).unwrap()).collect();
    let scenes: Vec<&[u8]> = regions.regions[1..]
        .iter()
        .copied()
        .filter(|r| !r.is_empty())
        .collect();
    assert_eq!(scenes.len(), 32);
    for (n, scene) in scenes.iter().enumerate() {
        assert!(scene[0] <= 3, "scene {}: leading byte {}", n + 1, scene[0]);
        assert_eq!(scene.last(), Some(&0xFF), "scene {}", n + 1);
        let body = scene[1..]
            .windows(2)
            .position(|w| w == [0, 0])
            .map(|p| &scene[p + 3..scene.len() - 1])
            .unwrap();
        let set = SetFile::from_bytes(body).unwrap_or_else(|e| panic!("scene {}: {e}", n + 1));
        assert_eq!(set.to_bytes().unwrap(), body, "scene {}", n + 1);
        assert!(
            replicas.iter().any(|r| r == body),
            "scene {}: no replica",
            n + 1
        );
    }
}
