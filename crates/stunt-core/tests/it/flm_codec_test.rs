//! `.FLM` document and encoder: unedited films round-trip byte for byte, each edit changes only
//! its own bytes plus the back-pointers it moves, and width-changing `create` edits are validated.

use std::fs;
use std::path::{Path, PathBuf};

use proptest::prelude::*;
use stunt_core::flm::{
    Create, Epilogue, FilmTimeline, FlmDocument, Interp, Op, SIF_DRAW, SIF_EXISTS, SIF_MOVES,
    SIF_ROTATES, Slice,
};

fn fixture(name: &str) -> Vec<u8> {
    let path = crate::test_support::workspace_root()
        .join("tests/fixtures")
        .join(name);
    fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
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

/// Each slice's duration and opcodes, without the stored back-pointers.
fn content(doc: &FlmDocument) -> Vec<(u8, Vec<Op>)> {
    doc.slices()
        .iter()
        .map(|s| (s.tick_duration(), s.ops().to_vec()))
        .collect()
}

const FIXTURES: [&str; 6] = [
    "synthetic_minimal.flm",
    "synthetic_empty.flm",
    "synthetic_timeline.flm",
    "synthetic_view_turn.flm",
    "link_film.flm",
    "synthetic_epilogue_filler.flm",
];

#[test]
fn test_fixtures_round_trip() {
    for name in FIXTURES {
        let bytes = fixture(name);
        let doc = FlmDocument::from_bytes(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(doc.warnings().is_empty(), "{name}: {:?}", doc.warnings());
        let out = doc.to_bytes().unwrap();
        assert_eq!(out, bytes, "{name}");
        assert_eq!(
            FilmTimeline::from_bytes(&out).unwrap(),
            FilmTimeline::from_bytes(&bytes).unwrap(),
            "{name}"
        );
    }
}

/// The filler fixture: a `create` flag flip mid-film, every payload kind, and `0x1A` filler.
fn filler_film() -> FlmDocument {
    let mut doc = FlmDocument::default();
    let mut s0 = Slice::new(0).unwrap();
    s0.ops_mut().push(Op::Create(Create::new(
        0,
        SIF_EXISTS | SIF_MOVES | SIF_ROTATES,
    )));
    let mut plane = Create::new(1, SIF_EXISTS | SIF_DRAW | SIF_MOVES);
    plane.shape_id = Some(0x0105);
    plane.rotation = Some([0x4000, 0, 0]);
    s0.ops_mut().push(Op::Create(plane));
    s0.ops_mut().push(Op::ViewObj(0));
    s0.ops_mut().push(Op::MaxObj(2));
    s0.ops_mut().push(Op::CreditsSet {
        line1: b"EPILOGUE".to_vec(),
        line2: b"FILLER".to_vec(),
    });
    let mut s1 = Slice::new(10).unwrap();
    s1.ops_mut().push(Op::Interp(Interp {
        slot: 0,
        position: Some([0, 10 << 16, -(50 << 16)]),
        rotation: Some([0, 0x0800, 0]),
        animate: None,
    }));
    s1.ops_mut().push(Op::Interp(Interp {
        slot: 1,
        position: Some([5 << 16, 0, 0]),
        rotation: None,
        animate: None,
    }));
    s1.ops_mut().push(Op::Sound {
        arg1: 0x7F,
        arg2: 0xC001,
    });
    s1.ops_mut().push(Op::VarSet {
        var: 14,
        value: 0x8000,
    });
    s1.ops_mut().push(Op::Before {
        var: 14,
        value: 0x4000,
    });
    let mut s2 = Slice::new(10).unwrap();
    let mut parked = Create::new(1, SIF_EXISTS | SIF_DRAW);
    parked.shape_id = Some(0x0105);
    parked.position = Some([6 << 16, 0, 0]);
    s2.ops_mut().push(Op::Create(parked));
    s2.ops_mut().push(Op::CreditsClear);
    s2.ops_mut().push(Op::Interp(Interp {
        slot: 0,
        position: Some([0, 10 << 16, -(40 << 16)]),
        rotation: Some([0, 0x0800, 0]),
        animate: None,
    }));
    *doc.slices_mut() = vec![s0, s1, s2];
    let mut epilogue = Epilogue::new();
    epilogue.set_filler(vec![0x1A; 5]);
    *doc.epilogue_mut() = Some(epilogue);
    doc
}

/// The committed filler fixture is this encoder's output; `tests/test_flm_walk.py` walks it.
#[test]
fn test_encoder_writes_filler_fixture() {
    let out = filler_film().to_bytes().unwrap();
    let path =
        crate::test_support::workspace_root().join("tests/fixtures/synthetic_epilogue_filler.flm");
    if std::env::var_os("STUNT_BLESS").is_some() {
        fs::write(&path, &out).unwrap();
    }
    assert_eq!(out, fixture("synthetic_epilogue_filler.flm"));
    let back = FlmDocument::from_bytes(&out).unwrap();
    assert_eq!(content(&back), content(&filler_film()));
    assert_eq!(back.epilogue().unwrap().filler(), [0x1A; 5]);
    let timeline = FilmTimeline::from_bytes(&out).unwrap();
    assert_eq!(timeline.slices().len(), 3);
    assert!(timeline.stop_reason().is_none());
}

#[test]
fn test_tick_duration_edit_changes_one_byte() {
    let bytes = fixture("synthetic_timeline.flm");
    let mut doc = FlmDocument::from_bytes(&bytes).unwrap();
    doc.slices_mut()[1].set_tick_duration(0x7F).unwrap();
    let out = doc.to_bytes().unwrap();
    let changed = diff(&bytes, &out);
    assert_eq!(changed.len(), 1);
    assert_eq!(out[changed[0]], 0x7F);
    doc.slices_mut()[1].set_tick_duration(0x80).unwrap_err();
    Slice::new(0xFF).unwrap_err();
}

#[test]
fn test_interp_edit_changes_only_its_payload() {
    let bytes = fixture("synthetic_epilogue_filler.flm");
    let mut doc = FlmDocument::from_bytes(&bytes).unwrap();
    let Op::Interp(interp) = &mut doc.slices_mut()[1].ops_mut()[0] else {
        panic!("slice 1 op 0 is the camera interp");
    };
    interp.position = Some([0x0102_0304, 10 << 16, -(50 << 16)]);
    let out = doc.to_bytes().unwrap();
    let changed = diff(&bytes, &out);
    assert_eq!(changed.len(), 4);
    assert_eq!(changed[3] - changed[0], 3);
}

#[test]
fn test_inserted_op_moves_the_next_back_pointer() {
    let bytes = fixture("synthetic_epilogue_filler.flm");
    let mut doc = FlmDocument::from_bytes(&bytes).unwrap();
    doc.slices_mut()[1].ops_mut().push(Op::CreditsClear);
    let out = doc.to_bytes().unwrap();
    assert_eq!(out.len(), bytes.len() + 1);
    let back = FlmDocument::from_bytes(&out).unwrap();
    assert!(back.warnings().is_empty(), "{:?}", back.warnings());
    assert_eq!(back.slices()[1].ops().last(), Some(&Op::CreditsClear));
    // Removing a whole slice re-chains the epilogue too.
    doc.slices_mut().remove(1);
    let out = doc.to_bytes().unwrap();
    assert!(FlmDocument::from_bytes(&out).unwrap().warnings().is_empty());
}

#[test]
fn test_create_flag_change_is_validated() {
    let bytes = fixture("synthetic_epilogue_filler.flm");
    let mut doc = FlmDocument::from_bytes(&bytes).unwrap();
    // Slot 0 stops rotating: its own create now needs a static rotation, and the later interps
    // must drop theirs.
    let alone = doc.edit(|d| {
        let Op::Create(c) = &mut d.slices_mut()[0].ops_mut()[0] else {
            unreachable!()
        };
        c.type_flags = SIF_EXISTS | SIF_MOVES;
        c.rotation = Some([0; 3]);
    });
    alone.unwrap_err();
    assert_eq!(
        doc.to_bytes().unwrap(),
        bytes,
        "a refused edit leaves the document as it was"
    );

    doc.edit(|d| {
        let Op::Create(c) = &mut d.slices_mut()[0].ops_mut()[0] else {
            unreachable!()
        };
        c.type_flags = SIF_EXISTS | SIF_MOVES;
        c.rotation = Some([0; 3]);
        for slice in d.slices_mut().iter_mut() {
            for op in slice.ops_mut().iter_mut() {
                if let Op::Interp(i) = op
                    && i.slot == 0
                {
                    i.rotation = None;
                }
            }
        }
    })
    .unwrap();
    let out = doc.to_bytes().unwrap();
    assert_eq!(
        content(&FlmDocument::from_bytes(&out).unwrap()),
        content(&doc)
    );
    assert!(
        FilmTimeline::from_bytes(&out)
            .unwrap()
            .stop_reason()
            .is_none()
    );
}

#[test]
fn test_raw_width_edit_is_refused() {
    let mut doc = FlmDocument::from_bytes(&fixture("synthetic_epilogue_filler.flm")).unwrap();
    let Op::Interp(i) = &mut doc.slices_mut()[1].ops_mut()[1] else {
        panic!("slice 1 op 1 is the plane interp");
    };
    i.animate = Some(1);
    doc.to_bytes().unwrap_err();
}

#[test]
fn test_zero_marker_and_stored_back_pointers_are_kept() {
    // Slice 0's back-pointer `0x8000` (ROD.FLM), a mismatched one, and MAMMOTH's `0x00` marker.
    let mut bytes = b"FILM".to_vec();
    bytes.extend_from_slice(&[0x00, 0x80, 0x00, 0x98, 0xFF]);
    bytes.extend_from_slice(&[0x09, 0x00, 0x0A, 0x98, 0xFF]);
    bytes.extend_from_slice(&[0x05, 0x00, 0x00]);
    let doc = FlmDocument::from_bytes(&bytes).unwrap();
    assert_eq!(doc.warnings().len(), 1, "{:?}", doc.warnings());
    assert_eq!(doc.epilogue().unwrap().marker(), 0x00);
    assert_eq!(doc.to_bytes().unwrap(), bytes);

    // A `0x00` marker followed by filler would read back as a slice.
    let mut padded = doc;
    padded
        .epilogue_mut()
        .as_mut()
        .unwrap()
        .set_filler(vec![0x1A]);
    padded.to_bytes().unwrap_err();
}

#[test]
fn test_unknown_opcode_is_an_error() {
    let bytes = [b"FILM".as_slice(), &[0, 0, 0, 0x9A, 0xFF]].concat();
    FlmDocument::from_bytes(&bytes).unwrap_err();
    let truncated = [b"FILM".as_slice(), &[0, 0, 0, 0x98]].concat();
    FlmDocument::from_bytes(&truncated).unwrap_err();
}

proptest! {
    #![proptest_config(crate::common::props::config())]

    /// An edited document encodes, re-parses to the same document, and re-encodes identically.
    #[test]
    fn prop_edited_document_reparses(
        ticks in proptest::collection::vec(0u8..=0x7F, 3),
        pos in proptest::array::uniform3(any::<i32>()),
        rot in proptest::array::uniform3(any::<u16>()),
        shape in any::<u16>(),
        line in proptest::collection::vec(1u8..=0xFF, 0..12),
        sound in (any::<u8>(), any::<u16>()),
    ) {
        let mut doc = FlmDocument::from_bytes(&fixture("synthetic_epilogue_filler.flm")).unwrap();
        for (slice, tick) in doc.slices_mut().iter_mut().zip(&ticks) {
            slice.set_tick_duration(*tick).unwrap();
        }
        if let Op::Interp(i) = &mut doc.slices_mut()[1].ops_mut()[0] {
            i.position = Some(pos);
            i.rotation = Some(rot);
        }
        if let Op::Create(c) = &mut doc.slices_mut()[2].ops_mut()[0] {
            c.shape_id = Some(shape);
        }
        doc.slices_mut()[0].ops_mut()[4] = Op::CreditsSet { line1: line.clone(), line2: line };
        doc.slices_mut()[1].ops_mut()[2] = Op::Sound { arg1: sound.0, arg2: sound.1 };
        let out = doc.to_bytes().unwrap();
        let back = FlmDocument::from_bytes(&out).unwrap();
        prop_assert!(back.warnings().is_empty());
        prop_assert_eq!(content(&back), content(&doc));
        prop_assert_eq!(back.to_bytes().unwrap(), out);
    }
}

fn collect_films(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_films(&path, out);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("flm"))
        {
            out.push(path);
        }
    }
}

/// Every corpus film but the truncated `SR71FLM.FLM` (`flm.md` § 2.3) round-trips byte for byte.
#[test]
#[ignore = "requires the game files in corpus/"]
fn test_corpus_films_round_trip() {
    let root = std::env::var_os("STUNT_CORPUS").map_or_else(
        || crate::test_support::workspace_root().join("corpus"),
        PathBuf::from,
    );
    let mut paths = Vec::new();
    collect_films(&root, &mut paths);
    assert!(!paths.is_empty(), "no .FLM under {}", root.display());
    let mut failed = Vec::new();
    for path in &paths {
        let bytes = fs::read(path).unwrap();
        match FlmDocument::from_bytes(&bytes) {
            Ok(doc) => assert_eq!(doc.to_bytes().unwrap(), bytes, "{}", path.display()),
            Err(e) => failed.push(format!("{}: {e}", path.display())),
        }
    }
    assert!(
        failed.len() == 1 && failed[0].contains("SR71FLM"),
        "unexpected parse failures: {failed:?}"
    );
    eprintln!("{} films round-trip", paths.len() - 1);
}
