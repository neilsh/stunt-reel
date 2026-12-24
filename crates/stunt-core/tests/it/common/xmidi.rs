//! Synthetic XMIDI items for the `stunt_core::xmidi` tests: a Rust port of `_iff` and `_song` in `tests/test_audio_schemas.py:25-38`, with the `0x03` type byte.

/// Tempo 120 BPM, a note-on lasting 120 ticks, a 60-tick interval, a drum note, the end
/// (`_EVENTS`, `tests/test_audio_schemas.py:42`).
pub(crate) const EVENTS: [u8; 18] = [
    0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20, 0x90, 0x3C, 0x64, 0x78, 0x3C, 0x99, 0x24, 0x7F, 0x01, 0xFF,
    0x2F, 0x00,
];

/// One of each message the reader parses and drops, an interval after each, then a note
/// at tick 6 and the end.
pub(crate) const DROPPED_EVENTS: [u8; 33] = [
    0x80, 0x3C, 0x40, 0x01, 0xA0, 0x3C, 0x10, 0x01, 0xE0, 0x00, 0x40, 0x01, 0xD0, 0x30, 0x01, 0xF0,
    0x03, 0x41, 0x10, 0xF7, 0x01, 0xF7, 0x02, 0x7E, 0x7F, 0x01, 0x90, 0x3C, 0x64, 0x05, 0xFF, 0x2F,
    0x00,
];

/// An IFF chunk: id, big-endian length, body, and a zero pad byte when the length is odd.
pub(crate) fn iff(id: [u8; 4], body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + body.len() + (body.len() % 2));
    out.extend_from_slice(&id);
    out.extend_from_slice(&u32::try_from(body.len()).unwrap().to_be_bytes());
    out.extend_from_slice(body);
    if body.len() % 2 == 1 {
        out.push(0);
    }
    out
}

/// A type-3 item: `FORM XDIR` with `INFO` count `info_count`, then `CAT XMID` holding `forms`
/// copies of `FORM XMID` whose chunks are `chunks` (already IFF-framed).
pub(crate) fn item_from_chunks(chunks: &[u8], info_count: u16, forms: usize) -> Vec<u8> {
    let mut xdir_body = b"XDIR".to_vec();
    xdir_body.extend_from_slice(&iff(*b"INFO", &info_count.to_le_bytes()));
    let mut cat_body = b"XMID".to_vec();
    for _ in 0..forms {
        let mut form_body = b"XMID".to_vec();
        form_body.extend_from_slice(chunks);
        cat_body.extend_from_slice(&iff(*b"FORM", &form_body));
    }
    let mut out = vec![0x03];
    out.extend_from_slice(&iff(*b"FORM", &xdir_body));
    out.extend_from_slice(&iff(*b"CAT ", &cat_body));
    out
}

/// A one-song item: `TIMB` (when `timbres` is `Some`, count then pairs) then `EVNT`.
pub(crate) fn item(events: &[u8], timbres: Option<&[(u8, u8)]>) -> Vec<u8> {
    let mut chunks = Vec::new();
    if let Some(pairs) = timbres {
        let mut body = u16::try_from(pairs.len()).unwrap().to_le_bytes().to_vec();
        for &(patch, bank) in pairs {
            body.push(patch);
            body.push(bank);
        }
        chunks.extend_from_slice(&iff(*b"TIMB", &body));
    }
    chunks.extend_from_slice(&iff(*b"EVNT", events));
    item_from_chunks(&chunks, 1, 1)
}
