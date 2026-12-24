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
/// Type 0 is raw PCM, type 1 the banked codes (sound 0), type 2 the 4-bit delta code and
/// type 4 the PC speaker, rendered as a 1-bit wave. `None` for music (type 3), an unknown
/// type, or a chunk with no samples, as a 1-byte stub.
#[must_use]
pub fn decode_sample(payload: &[u8]) -> Option<PcmSample> {
    let (&kind, data) = payload.split_first()?;
    let samples = match kind {
        0 => data.to_vec(),
        1 => banked::decode(data),
        2 => decode_deltas(data),
        4 => speaker::render(data),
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

/// The type-1 (banked) sound: block lists that play runs of companded codes
/// ([`sound-chunk.md`](../../../research/formats/audio/sound-chunk.md) § 3.3).
mod banked {
    /// The most samples decoded from one chunk, about 5 minutes: blocks can replay a run, so a
    /// bad chunk could otherwise ask for gigabytes. The longest in the corpus is 241,715.
    pub(super) const MAX_SAMPLES: usize = 1 << 22;

    /// Decodes sound 0 of `data`, the chunk after its type byte.
    ///
    /// Stops at the last block, and early at an offset or field past the end or at
    /// [`MAX_SAMPLES`], keeping what was decoded.
    pub(super) fn decode(data: &[u8]) -> Vec<u8> {
        let mut decoder = Decoder {
            data,
            out: Vec::new(),
            gap: Gap::default(),
        };
        if u16_at(data, 0).is_some_and(|sounds| sounds > 0)
            && let Some(first) = u32_at(data, 4).and_then(|at| usize::try_from(at).ok())
        {
            // `None` is an early stop; what was decoded stays.
            let _: Option<()> = decoder.blocks(first);
        }
        decoder.out
    }

    fn u16_at(data: &[u8], at: usize) -> Option<u16> {
        let bytes = data.get(at..at.checked_add(2)?)?;
        Some(u16::from_le_bytes(bytes.try_into().ok()?))
    }

    fn u32_at(data: &[u8], at: usize) -> Option<u32> {
        let bytes = data.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?))
    }

    /// The bytes of one frame of a run, which is also how far a stretch steps between frames.
    fn frame_bytes(coding: u8) -> usize {
        match coding {
            0 => 20,
            3 => 8,
            4 => 10,
            _ => 13,
        }
    }

    /// The codes in one frame of codings 3 to 5.
    #[derive(Clone, Copy)]
    struct Codes {
        /// Bits a code.
        width: u32,
        /// Codes a frame.
        count: u32,
        /// The largest code, all ones.
        mask: u8,
    }

    fn codes(coding: u8) -> Option<Codes> {
        let (width, count, mask) = match coding {
            3 => (3, 20, 0x07),
            4 => (4, 19, 0x0F),
            5 => (5, 20, 0x1F),
            _ => return None,
        };
        Some(Codes { width, count, mask })
    }

    /// The level of `code` (nonzero) in row `row`, for codes up to `mask`.
    fn level(mask: u8, row: u8, code: u8) -> u8 {
        let top = f64::from(mask / 2);
        let scale = (127.0 / top).powf(f64::from(row) / 15.0);
        let value = 128.0 + (f64::from(code) - top - 1.0) * scale + 0.5;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "1 to 255 by the formula"
        )]
        let level = value.floor() as u8;
        level
    }

    /// Op 5's silences: a 2-byte descriptor covers several plays, carrying on across blocks.
    #[derive(Default)]
    struct Gap {
        /// The plays the current descriptor still covers.
        plays: u8,
        /// The silence in half samples, wrapping at 8 bits.
        halves: u8,
        /// What each later play adds to `halves`.
        step: i8,
    }

    /// One frame-run block: where its runs are and how often each plays.
    struct Repeats {
        base: usize,
        runs: u8,
        /// Plays per step, in quarters.
        quarters: u8,
        /// A stretch cycles its plays over frames 0 to this one.
        last_frame: u8,
    }

    struct Decoder<'a> {
        data: &'a [u8],
        out: Vec<u8>,
        gap: Gap,
    }

    impl Decoder<'_> {
        /// Plays the block list at `at`. `None` when it stops early.
        fn blocks(&mut self, mut at: usize) -> Option<()> {
            loop {
                let first = *self.data.get(at)?;
                let (op, last, coding) = (first & 7, first & 8 != 0, (first >> 4) & 7);
                let size = match op {
                    1 | 6 => 2,
                    2 => 4,
                    3..=5 => 5,
                    _ => 1,
                };
                let block = self.data.get(at..at.checked_add(size)?)?;
                at = at.checked_add(size)?;
                match (op, block) {
                    (1, &[b0, b1]) => {
                        let short = usize::from(u16::from_be_bytes([b0 >> 4, b1]));
                        self.silence(4096usize.saturating_sub(short))?;
                    }
                    (2, &[_, b1, b2, b3]) => {
                        self.run(coding, offset(b1, b2, b3))?;
                    }
                    (3..=5, &[_, b1, b2, b3, b4]) => {
                        let repeats = Repeats {
                            base: offset(b1, b2, b3),
                            runs: 32u8.saturating_sub(b3 >> 3),
                            quarters: 8u8
                                .saturating_sub((b4 >> 2) & 7)
                                .saturating_mul(4)
                                .saturating_add(b4 & 3),
                            last_frame: b4 >> 5,
                        };
                        match op {
                            3 => self.stretch(coding, &repeats)?,
                            4 => self.repeat(coding, &repeats, None)?,
                            _ => self.repeat(coding, &repeats, Some(&mut at))?,
                        }
                    }
                    _ => {}
                }
                if last {
                    return Some(());
                }
            }
        }

        /// Op 3: each step plays its frames in turn, cycling, and the next step goes on from
        /// the last one played.
        fn stretch(&mut self, coding: u8, repeats: &Repeats) -> Option<()> {
            let mut base = repeats.base;
            let mut quarters = 0u8;
            for _ in 0..repeats.runs {
                quarters = quarters.saturating_add(repeats.quarters);
                let mut end = base;
                for play in 0..quarters / 4 {
                    let frames = repeats.last_frame.saturating_add(1);
                    let frame = usize::from(play.checked_rem(frames)?);
                    let start = base.checked_add(frame.checked_mul(frame_bytes(coding))?)?;
                    end = self.run(coding, start)?;
                }
                base = end;
                quarters %= 4;
            }
            Some(())
        }

        /// Ops 4 and 5: the runs follow one another, each played a step's plays; `gaps` is op
        /// 5's place in the block stream, where its silences' descriptors are.
        fn repeat(
            &mut self,
            coding: u8,
            repeats: &Repeats,
            mut gaps: Option<&mut usize>,
        ) -> Option<()> {
            let mut base = repeats.base;
            let mut quarters = 0u8;
            for _ in 0..repeats.runs {
                quarters = quarters.saturating_add(repeats.quarters);
                let mut end = base;
                for _ in 0..quarters / 4 {
                    end = self.run(coding, base)?;
                    if let Some(at) = gaps.as_deref_mut() {
                        self.gap_after_play(at)?;
                    }
                }
                base = end;
                quarters %= 4;
            }
            Some(())
        }

        /// The silence after one play of op 5, reading the next descriptor at `at` when due.
        fn gap_after_play(&mut self, at: &mut usize) -> Option<()> {
            if self.gap.plays == 0 {
                let word = u16_at(self.data, *at)?;
                *at = at.checked_add(2)?;
                let [low, _] = word.to_le_bytes();
                let [half_gap, _] = ((word >> 5) & 0x7F).saturating_mul(2).to_le_bytes();
                let [count, _] = (word >> 12).to_le_bytes();
                self.gap = Gap {
                    plays: 16u8.saturating_sub(count),
                    halves: half_gap,
                    // Bits 0-4, signed.
                    step: (low << 3).cast_signed() >> 3,
                };
            } else {
                self.gap.halves = self.gap.halves.wrapping_add_signed(self.gap.step);
            }
            self.gap.plays = self.gap.plays.saturating_sub(1);
            self.silence(usize::from(self.gap.halves / 2))
        }

        fn silence(&mut self, samples: usize) -> Option<()> {
            let room = MAX_SAMPLES.saturating_sub(self.out.len());
            self.out
                .resize(self.out.len().saturating_add(samples.min(room)), 0x80);
            (samples <= room).then_some(())
        }

        fn push(&mut self, sample: u8) -> Option<()> {
            (self.out.len() < MAX_SAMPLES).then(|| self.out.push(sample))
        }

        /// Plays the run at `at`; returns the offset after it. A coding with no layout is an
        /// empty run.
        fn run(&mut self, coding: u8, mut at: usize) -> Option<usize> {
            if coding == 0 {
                return self.raw_run(at);
            }
            let Some(codes) = codes(coding) else {
                return Some(at);
            };
            let size = frame_bytes(coding);
            loop {
                let present = self.data.get(at..).filter(|rest| !rest.is_empty())?;
                let mut frame = [0u8; 16];
                for (to, from) in frame.iter_mut().zip(present.iter().take(size)) {
                    *to = *from;
                }
                let bits = u128::from_le_bytes(frame);
                let [first, second, ..] = frame;
                let row = if coding == 5 {
                    ((first & 7) << 1) | (second & 1)
                } else {
                    first & 0x0F
                };
                for k in 0..codes.count {
                    let pos = if coding == 5 && k == 0 {
                        3
                    } else {
                        k.saturating_mul(codes.width).saturating_add(4)
                    };
                    // The byte after the one holding the code's last bit.
                    let after = pos.saturating_add(codes.width).saturating_add(7) / 8;
                    let end = at.checked_add(usize::try_from(after).ok()?)?;
                    if end > self.data.len() {
                        return None;
                    }
                    let [byte, ..] = bits.checked_shr(pos)?.to_le_bytes();
                    let code = byte & codes.mask;
                    if code == 0 {
                        return Some(end);
                    }
                    self.push(level(codes.mask, row, code))?;
                }
                at = at.checked_add(size)?;
            }
        }

        /// Coding 0: bytes, each a sample, up to a `00`.
        fn raw_run(&mut self, mut at: usize) -> Option<usize> {
            loop {
                let byte = *self.data.get(at)?;
                at = at.checked_add(1)?;
                if byte == 0 {
                    return Some(at);
                }
                self.push(byte)?;
            }
        }
    }

    /// A run's offset from a block's bytes 1-3.
    fn offset(b1: u8, b2: u8, b3: u8) -> usize {
        u32::from_le_bytes([b1, b2, b3 & 7, 0]) as usize
    }
}

/// The type-4 (PC speaker) sound: the intervals between the speaker's flips
/// ([`sound-chunk.md`](../../../research/formats/audio/sound-chunk.md) § 3.4).
mod speaker {
    use super::SAMPLE_RATE_HZ;

    /// The PIT's input clock, which the intervals are counted in.
    const PIT_HZ: u32 = 1_193_182;

    /// How far the speaker's two levels sit from silence: a quarter of full scale each way,
    /// since a full-scale square wave is much louder than the other effects.
    const SWING: u8 = 0x20;

    /// Renders `intervals` at [`SAMPLE_RATE_HZ`], each sample the average level over its time
    /// (an interval can be shorter than a sample). The speaker starts low.
    ///
    /// A nonzero byte flips it and holds for 16 times as many PIT ticks; zero holds 4,096
    /// ticks without a flip.
    pub(super) fn render(intervals: &[u8]) -> Vec<u8> {
        // Time is in units of 1 / (PIT_HZ * SAMPLE_RATE_HZ) s: a tick is SAMPLE_RATE_HZ units
        // and a sample PIT_HZ.
        let mut out = Vec::new();
        let (mut high, mut filled, mut up) = (0u32, 0u32, false);
        for &byte in intervals {
            let ticks = if byte == 0 {
                4096
            } else {
                up = !up;
                u32::from(byte).saturating_mul(16)
            };
            let mut units = ticks.saturating_mul(SAMPLE_RATE_HZ);
            while units > 0 {
                let take = units.min(PIT_HZ.saturating_sub(filled));
                filled = filled.saturating_add(take);
                if up {
                    high = high.saturating_add(take);
                }
                units = units.saturating_sub(take);
                if filled == PIT_HZ {
                    out.push(average(high, filled));
                    (high, filled) = (0, 0);
                }
            }
        }
        if filled > 0 {
            out.push(average(high, filled));
        }
        out
    }

    /// The level of a span `filled` long that was high for `high` of it, to the nearest step.
    fn average(high: u32, filled: u32) -> u8 {
        let above = high
            .saturating_mul(u32::from(SWING) * 2)
            .saturating_add(filled / 2)
            .checked_div(filled)
            .unwrap_or(0);
        let [above, ..] = above.to_le_bytes();
        (0x80 - SWING).saturating_add(above)
    }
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
        assert_eq!(decode_sample(&[0x01]), None);
        assert_eq!(decode_sample(&[0x05, 0x01]), None);
        assert_eq!(decode_sample(&[]), None);
        assert_eq!(decode_sample(&[0x00]), None);
        assert_eq!(decode_sample(&[0x02, 0x00, 0x00]), None);
    }

    /// A type-1 chunk: `runs` from offset 9, then the block list `blocks`.
    fn banked(runs: &[u8], blocks: &[u8]) -> Vec<u8> {
        let first = u32::try_from(runs.len().saturating_add(9)).expect("short");
        let mut chunk = vec![0x01, 1, 0, 0, 0];
        chunk.extend(first.to_le_bytes());
        chunk.push(0x0F);
        chunk.extend(runs);
        chunk.extend(blocks);
        chunk
    }

    fn samples(chunk: &[u8]) -> Vec<u8> {
        decode_sample(chunk).map_or_else(Vec::new, |sample| sample.samples)
    }

    /// Row 15, then the 3-bit codes 7 and 1 (255 and 1), then the end code.
    const RUN3: [u8; 2] = [0xFF, 0x00];

    #[test]
    fn banked_runs_play_each_coding() {
        // Coding 3 in a final op 2 block at offset 9.
        assert_eq!(samples(&banked(&RUN3, &[0x3A, 9, 0, 0])), [255, 1]);
        // Coding 4: row 0 steps one level per code (15 -> 135, 1 -> 121).
        assert_eq!(
            samples(&banked(&[0xF0, 0x01], &[0x4A, 9, 0, 0])),
            [135, 121]
        );
        // Coding 5: row from bits 0-2 and 8; first code at bit 3 (31), second at bit 9 (1).
        let run = [0xF8, 0x02, 0x00];
        assert_eq!(samples(&banked(&run, &[0x5A, 9, 0, 0])), [143, 113]);
        // Coding 0: the bytes up to `00`.
        assert_eq!(
            samples(&banked(&[0x90, 0x70, 0], &[0x0A, 9, 0, 0])),
            [0x90, 0x70]
        );
        // Any other coding is an empty run, and the sound goes on.
        assert_eq!(
            samples(&banked(&RUN3, &[0x12, 9, 0, 0, 0x3A, 9, 0, 0])),
            [255, 1]
        );
    }

    #[test]
    fn banked_runs_go_on_into_the_next_frame() {
        // Twenty codes of 4 fill an 8-byte frame (row 15: 4 -> 128); the next holds the end.
        let mut run = vec![0x4F, 0x92, 0x24, 0x49, 0x92, 0x24, 0x49, 0x92];
        run.extend(RUN3);
        let out = samples(&banked(&run, &[0x3A, 9, 0, 0]));
        assert_eq!(out.len(), 22);
        assert!(out[..20].iter().all(|&level| level == 128));
        assert_eq!(out[20..], [255, 1]);
    }

    #[test]
    fn banked_silence_skip_and_no_op_blocks() {
        // Op 1: 4096 - 0xFFD = 3 samples. Op 6 and ops 0 and 7 add nothing.
        let blocks = [0xF1, 0xFD, 0x06, 0xAA, 0x00, 0x07, 0x0F];
        assert_eq!(samples(&banked(&[], &blocks)), [0x80; 3]);
    }

    #[test]
    fn banked_stretch_cycles_frames_and_goes_on_from_the_last() {
        // Two 8-byte frames, each one code (255 then 1) and the end code; offset 9.
        let mut runs = vec![0x7F, 0, 0, 0, 0, 0, 0, 0];
        runs.extend([0x1F, 0]);
        // One step (b3 = 31 << 3) of 3 plays (b4 bits 2-4 = 5) over frames 0 and 1.
        let block = [0x3B, 9, 0, 31 << 3, (1 << 5) | (5 << 2)];
        assert_eq!(samples(&banked(&runs, &block)), [255, 1, 255]);
        // Two steps of one play: the second starts where the first run ended, at offset 11.
        let block = [0x3B, 9, 0, 30 << 3, 7 << 2];
        assert_eq!(samples(&banked(&[0x7F, 0, 0x1F, 0], &block)), [255, 1]);
    }

    #[test]
    fn banked_repeat_plays_each_run_and_carries_quarter_plays() {
        // Two runs back to back: 255 then 1, each 2 bytes (one code and the end code).
        let runs = [0x7F, 0x00, 0x1F, 0x00];
        // Two runs (b3 = 30 << 3) of 1.5 plays (whole 1, frac 2): 1 play, then 2.
        let block = [0x3C, 9, 0, 30 << 3, (7 << 2) | 2];
        assert_eq!(samples(&banked(&runs, &block)), [255, 1, 1]);
    }

    #[test]
    fn banked_gapped_repeat_steps_its_silence_across_blocks() {
        // One run of 3 plays (b4 bits 2-4 = 5), then a descriptor: gap 2 samples, step +2
        // half samples, covering 16 - 12 = 4 plays; a second block takes the fourth.
        let descriptor = ((12u16 << 12) | (2 << 5) | 2).to_le_bytes();
        let mut blocks = vec![0x35, 9, 0, 31 << 3, 5 << 2];
        blocks.extend(descriptor);
        blocks.extend([0x3D, 9, 0, 31 << 3, 7 << 2]);
        let q = 0x80;
        assert_eq!(
            samples(&banked(&[0x7F, 0x00], &blocks)),
            [255, q, q, 255, q, q, q, 255, q, q, q, q, 255, q, q, q, q, q]
        );
        // A negative step: gap 2, then 1 (2 + 2 half samples less 2).
        let descriptor = ((14u16 << 12) | (2 << 5) | 0x1E).to_le_bytes();
        let mut blocks = vec![0x3D, 9, 0, 31 << 3, 6 << 2];
        blocks.extend(descriptor);
        assert_eq!(
            samples(&banked(&[0x7F, 0x00], &blocks)),
            [255, q, q, 255, q]
        );
    }

    #[test]
    fn banked_bad_offsets_and_truncation_end_the_sound() {
        // A run past the end keeps the samples before it.
        assert_eq!(
            samples(&banked(&RUN3, &[0x32, 9, 0, 0, 0x3A, 0xFF, 0xFF, 0x07])),
            [255, 1]
        );
        // A block list with no last block, or cut inside a block.
        assert_eq!(samples(&banked(&RUN3, &[0x32, 9, 0, 0])), [255, 1]);
        assert_eq!(samples(&banked(&RUN3, &[0x32, 9, 0, 0, 0x3A, 9])), [255, 1]);
        // Nothing decoded: a run at the end of the chunk, a block list past the end, no
        // sounds, a short header.
        assert_eq!(decode_sample(&banked(&[], &[0x3A, 13, 0, 0])), None);
        assert_eq!(decode_sample(&[0x01, 1, 0, 0, 0, 0xFF, 0xFF, 0, 0]), None);
        assert_eq!(decode_sample(&[0x01, 0, 0, 0, 0, 8, 0, 0, 0, 0x32]), None);
        assert_eq!(decode_sample(&[0x01, 1, 0, 0, 0]), None);
    }

    #[test]
    fn banked_output_is_capped() {
        // Each op 1 block asks for 4096 samples.
        let mut blocks = [0x01, 0x00].repeat(banked::MAX_SAMPLES / 4096 + 1);
        blocks.push(0x0F);
        assert_eq!(samples(&banked(&[], &blocks)).len(), banked::MAX_SAMPLES);
    }

    #[test]
    fn speaker_intervals_render_a_one_bit_wave() {
        // 4,080 ticks high, then low: 47.5 samples each, the one they share half and half.
        let out = samples(&[0x04, 0xFF, 0xFF]);
        assert_eq!(out.len(), 95);
        assert!(out[..47].iter().all(|&level| level == 0xA0));
        assert!(out[48..].iter().all(|&level| level == 0x60));
        assert!((0x61..0xA0).contains(&out[47]));
    }

    #[test]
    fn speaker_zero_holds_without_a_flip() {
        // Flip high for 4,080 ticks, then 4,096 more still high: 8,176 ticks, 95.2 samples.
        let out = samples(&[0x04, 0xFF, 0x00]);
        assert_eq!(out, [0xA0; 96]);
    }

    #[test]
    fn speaker_averages_intervals_shorter_than_a_sample() {
        // 16-tick flips, ~5 to a sample: every sample is near the middle.
        let out = samples(&[[0x04].as_slice(), &[1; 860]].concat());
        assert!(out.len() > 100);
        assert!(
            out[..out.len() - 1]
                .iter()
                .all(|&level| (0x78..=0x88).contains(&level)),
            "{out:?}"
        );
    }

    #[test]
    fn cue_gain_reads_bits_two_and_three() {
        assert!((cue_gain(0x0C) - 1.0).abs() < f32::EPSILON);
        assert!((cue_gain(0x8F) - 1.0).abs() < f32::EPSILON);
        assert!((cue_gain(0x80) - 0.22).abs() < f32::EPSILON);
        assert!((cue_gain(0x08) - 0.6).abs() < f32::EPSILON);
    }
}
