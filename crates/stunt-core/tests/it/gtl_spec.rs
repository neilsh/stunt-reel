//! Behaviour tests for `stunt_core::gtl::TimbreBank` on synthetic libraries.

use stunt_core::gtl::{BANK_BYTES_LIMIT, GtlError, OperatorRegs, TimbreBank};

/// A library of `entries` (patch, bank, timbre bytes after the size word), in directory order.
fn library(entries: &[(u8, u8, [u8; 12])]) -> Vec<u8> {
    let directory = entries.len() * 6 + 2;
    let mut out = Vec::new();
    for (i, &(patch, bank, _)) in entries.iter().enumerate() {
        out.extend_from_slice(&[patch, bank]);
        out.extend_from_slice(&u32::try_from(directory + i * 14).unwrap().to_le_bytes());
    }
    out.extend_from_slice(&[0xFF, 0xFF]);
    for (_, _, body) in entries {
        out.extend_from_slice(&14u16.to_le_bytes());
        out.extend_from_slice(body);
    }
    out
}

const BODY: [u8; 12] = [0xF4, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

#[test]
fn reads_each_timbre_by_bank_and_patch() {
    let bank = TimbreBank::parse(&library(&[(68, 0, BODY), (36, 127, BODY)])).unwrap();
    assert_eq!(bank.len(), 2);
    assert!(!bank.is_empty());
    let timbre = bank.get(127, 36).unwrap();
    assert_eq!(timbre.note, 0xF4);
    assert_eq!(
        timbre.modulator,
        OperatorRegs {
            flags_multiple: 1,
            level: 2,
            attack_decay: 3,
            sustain_release: 4,
            waveform: 5,
        }
    );
    assert_eq!(timbre.feedback_connection, 6);
    assert_eq!(
        timbre.carrier,
        OperatorRegs {
            flags_multiple: 7,
            level: 8,
            attack_decay: 9,
            sustain_release: 10,
            waveform: 11,
        }
    );
    assert_eq!(bank.get(0, 36), None);
}

#[test]
fn a_repeated_entry_keeps_the_first() {
    let mut other = BODY;
    other[0] = 1;
    let bank = TimbreBank::parse(&library(&[(1, 0, BODY), (1, 0, other)])).unwrap();
    assert_eq!(bank.len(), 1);
    assert_eq!(bank.get(0, 1).unwrap().note, 0xF4);
}

#[test]
fn a_directory_without_its_terminator_is_refused() {
    let data = library(&[(1, 0, BODY)]);
    assert_eq!(
        TimbreBank::parse(&data[..5]),
        Err(GtlError::TruncatedDirectory { offset: 0 })
    );
    assert_eq!(
        TimbreBank::parse(&[]),
        Err(GtlError::TruncatedDirectory { offset: 0 })
    );
}

#[test]
fn an_offset_past_the_end_is_refused() {
    let data = library(&[(1, 0, BODY)]);
    let short = &data[..data.len() - 1];
    assert_eq!(
        TimbreBank::parse(short),
        Err(GtlError::OffsetPastEnd { offset: 8 })
    );
    let mut far = data.clone();
    far[2..6].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(
        TimbreBank::parse(&far),
        Err(GtlError::OffsetPastEnd { offset: u32::MAX })
    );
}

#[test]
fn another_timbre_size_is_refused() {
    let mut data = library(&[(1, 0, BODY)]);
    data[8] = 25;
    assert_eq!(
        TimbreBank::parse(&data),
        Err(GtlError::BadSize {
            offset: 8,
            size: 25
        })
    );
}

#[test]
fn an_oversized_library_is_refused() {
    let data = vec![0; BANK_BYTES_LIMIT + 1];
    assert_eq!(
        TimbreBank::parse(&data),
        Err(GtlError::TooLarge {
            len: BANK_BYTES_LIMIT + 1,
            limit: BANK_BYTES_LIMIT
        })
    );
}
