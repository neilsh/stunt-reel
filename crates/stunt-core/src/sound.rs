//! A film's sound samples: decoding a `.ALL` sound chunk to PCM, and a `sound` cue's gain.
//!
//! The chunk layout, the delta code and the mixer's rate and volumes are read from
//! `PLAYONE.EXE` ([`research/formats/audio/sound-chunk.md`](../../../research/formats/audio/sound-chunk.md)).

/// The rate `PLAYONE`'s mixer plays every sample at: the Sound Blaster time constant `0xB8`,
/// `1_000_000 / (256 - 0xB8)` Hz, one sample out per sample in.
pub const SAMPLE_RATE_HZ: u32 = 13_889;

/// A decoded sample: unsigned 8-bit mono PCM, `0x80` silence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmSample {
    /// Samples a second.
    pub rate_hz: u32,
    /// The samples.
    pub samples: Vec<u8>,
}

/// The step each 4-bit code adds, one row per scale; code 0 is the escape, never a step.
const DELTAS: [[i8; 16]; 16] = [
    [0, -7, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7],
    [0, -10, -8, -6, -5, -3, -2, -1, 0, 1, 2, 3, 5, 6, 8, 10],
    [0, -16, -13, -10, -8, -6, -4, -2, 0, 2, 4, 6, 8, 10, 13, 16],
    [
        0, -22, -18, -14, -11, -8, -5, -2, 0, 2, 5, 8, 11, 14, 18, 22,
    ],
    [
        0, -29, -24, -19, -14, -10, -6, -3, 0, 3, 6, 10, 14, 19, 24, 29,
    ],
    [
        0, -36, -29, -23, -17, -12, -8, -4, 0, 4, 8, 12, 17, 23, 29, 36,
    ],
    [
        0, -43, -35, -28, -21, -15, -9, -4, 0, 4, 9, 15, 21, 28, 35, 43,
    ],
    [
        0, -51, -41, -33, -25, -18, -11, -5, 0, 5, 11, 17, 24, 32, 41, 50,
    ],
    [
        0, -59, -48, -38, -29, -20, -13, -6, 0, 6, 13, 20, 28, 37, 47, 58,
    ],
    [
        0, -67, -54, -43, -33, -23, -15, -7, 0, 7, 15, 23, 33, 43, 54, 67,
    ],
    [
        0, -76, -62, -49, -37, -26, -17, -8, 0, 8, 17, 26, 37, 49, 62, 76,
    ],
    [
        0, -86, -70, -55, -42, -30, -19, -9, 0, 9, 19, 29, 41, 54, 69, 85,
    ],
    [
        0, -95, -77, -61, -46, -33, -21, -10, 0, 10, 21, 33, 46, 61, 77, 95,
    ],
    [
        0, -106, -86, -68, -52, -37, -23, -11, 0, 11, 23, 36, 51, 67, 85, 105,
    ],
    [
        0, -117, -95, -75, -57, -40, -26, -12, 0, 12, 25, 40, 56, 74, 94, 116,
    ],
    [
        0, -128, -104, -82, -62, -44, -28, -13, 0, 13, 28, 44, 62, 81, 103, 127,
    ],
];

/// The mixer's four volume tables as gains, by `arg1` bits `0x0C`.
const GAINS: [f32; 4] = [0.22, 0.36, 0.6, 1.0];

/// The gain of a `sound` cue whose flag byte is `arg1`: bits `0x0C` pick one of four volumes.
#[must_use]
pub fn cue_gain(arg1: u8) -> f32 {
    let [quietest, quiet, loud, loudest] = GAINS;
    match (arg1 >> 2) & 3 {
        0 => quietest,
        1 => quiet,
        2 => loud,
        _ => loudest,
    }
}

/// The step code `code` (a nibble) adds in row `row` (a nibble).
fn delta(row: u8, code: u8) -> i8 {
    DELTAS
        .get(usize::from(row))
        .and_then(|steps| steps.get(usize::from(code)))
        .copied()
        .unwrap_or(0)
}

/// Decodes a sound chunk `payload`, its type byte first.
///
/// Type 0 is raw PCM, type 2 the 4-bit delta code. `None` for anything else: music (type 3),
/// a PC-speaker sound or stub (type 4), the banked type 1, or an empty chunk.
#[must_use]
pub fn decode_sample(payload: &[u8]) -> Option<PcmSample> {
    let (&kind, data) = payload.split_first()?;
    let samples = match kind {
        0 => data.to_vec(),
        2 => decode_deltas(data),
        _ => return None,
    };
    (!samples.is_empty()).then_some(PcmSample {
        rate_hz: SAMPLE_RATE_HZ,
        samples,
    })
}

/// The mixer's 4-bit delta decoder (`0x1DEA:0x1283`): each nonzero code, high nibble
/// first, adds its row's step to the sample, wrapping at 8 bits. A zero high nibble sets the
/// row to the low nibble, or with the low nibble zero too goes back to row 0, unless the next
/// byte's high nibble is also zero, which ends the sample. A zero low nibble sets the row to
/// the next byte's high nibble and decodes its low nibble the same way; a zero next byte ends.
fn decode_deltas(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len().saturating_mul(2));
    let mut sample = 0x80u8;
    let mut row = 0;
    let mut step = |row: u8, code: u8, out: &mut Vec<u8>| {
        sample = sample.wrapping_add_signed(delta(row, code));
        out.push(sample);
    };
    let mut bytes = data.iter().copied().peekable();
    while let Some(byte) = bytes.next() {
        let (high, mut low) = (byte >> 4, byte & 0x0F);
        if high == 0 {
            if low != 0 {
                row = low;
            } else if bytes.peek().is_none_or(|next| next >> 4 == 0) {
                break;
            } else {
                row = 0;
            }
            continue;
        }
        step(row, high, &mut out);
        while low == 0 {
            match bytes.next() {
                None | Some(0) => return out,
                Some(next) => {
                    row = next >> 4;
                    low = next & 0x0F;
                }
            }
        }
        step(row, low, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_pcm_is_the_bytes_after_the_type() {
        let sample = decode_sample(&[0x00, 0x80, 0x90, 0x70]).expect("type 0 decodes");
        assert_eq!(sample.rate_hz, SAMPLE_RATE_HZ);
        assert_eq!(sample.samples, [0x80, 0x90, 0x70]);
    }

    #[test]
    fn deltas_step_from_silence_by_row() {
        // Row 5 (`05`), then +36 (`F`) and -36 (`1`); code 8 holds.
        let sample = decode_sample(&[0x02, 0x05, 0xF1, 0x88]).expect("type 2 decodes");
        assert_eq!(sample.samples, [0x80 + 36, 0x80, 0x80, 0x80]);
    }

    #[test]
    fn a_zero_low_nibble_takes_the_row_from_the_next_byte() {
        // +7 in row 0, then `F9`'s high nibble picks row 15 for its low code 9 (+13).
        let sample = decode_sample(&[0x02, 0xF0, 0xF9]).expect("type 2 decodes");
        assert_eq!(sample.samples, [0x87, 0x87 + 13]);
    }

    #[test]
    fn a_zero_byte_resets_the_row_or_ends() {
        // Row 15, `00` then a nonzero high nibble: back to row 0 (+7); `00 0x` ends.
        let sample =
            decode_sample(&[0x02, 0x0F, 0x00, 0xF8, 0x00, 0x01, 0xFF]).expect("type 2 decodes");
        assert_eq!(sample.samples, [0x87, 0x87]);
        // After a code, a zero low nibble then a zero byte ends.
        let sample = decode_sample(&[0x02, 0x90, 0x00, 0xFF]).expect("type 2 decodes");
        assert_eq!(sample.samples, [0x81]);
    }

    #[test]
    fn steps_wrap_at_eight_bits() {
        // Row 15, +127 twice from 0x80: 0xFF, then 0x7E.
        let sample = decode_sample(&[0x02, 0x0F, 0xFF]).expect("type 2 decodes");
        assert_eq!(sample.samples, [0xFF, 0x7E]);
    }

    #[test]
    fn music_stubs_and_empty_chunks_have_no_sample() {
        assert_eq!(decode_sample(b"\x03FORM"), None);
        assert_eq!(decode_sample(&[0x04]), None);
        assert_eq!(decode_sample(&[0x04, 0x01, 0x00]), None);
        assert_eq!(decode_sample(&[0x01, 0x01, 0x00, 0x00, 0x00]), None);
        assert_eq!(decode_sample(&[]), None);
        assert_eq!(decode_sample(&[0x00]), None);
        assert_eq!(decode_sample(&[0x02, 0x00, 0x00]), None);
    }

    #[test]
    fn cue_gain_reads_bits_two_and_three() {
        assert!((cue_gain(0x0C) - 1.0).abs() < f32::EPSILON);
        assert!((cue_gain(0x8F) - 1.0).abs() < f32::EPSILON);
        assert!((cue_gain(0x80) - 0.22).abs() < f32::EPSILON);
        assert!((cue_gain(0x08) - 0.6).abs() < f32::EPSILON);
    }
}
