//! Our version of the `AdLib` driver's synth: MIDI messages in, OPL2 register writes out, in
//! the order the original makes them
//! ([`music-driver.md` § 3.3](../../../research/formats/audio/music-driver.md#33-voicing-a-note-driver3)).

#![expect(
    clippy::indexing_slicing,
    reason = "channels are masked to 0..16, slots and voices come from ranges over their arrays"
)]

use stunt_core::gtl::{OperatorRegs, Timbre, TimbreBank};

/// Notes the driver tracks; more than the chip's voices, so one can wait for a voice.
const SLOTS: usize = 16;

/// The chip's two-operator voices.
const VOICES: usize = 9;

/// Channel index (MIDI channel 10) that plays rhythm timbres.
const DRUMS: u8 = 9;

/// The rhythm bank's number.
const DRUM_BANK: u8 = 127;

/// The rhythm patches the player installs for the driver.
const DRUM_PATCHES: std::ops::RangeInclusive<u8> = 35..=75;

/// The programs channel indices 1-8 play before a song sends a program change.
const DEFAULT_PROGRAMS: [u8; 8] = [68, 48, 95, 78, 41, 3, 110, 122];

/// Register offsets of each voice's modulator and carrier operators.
const MODULATOR: [u8; VOICES] = [0x00, 0x01, 0x02, 0x08, 0x09, 0x0A, 0x10, 0x11, 0x12];
const CARRIER: [u8; VOICES] = [0x03, 0x04, 0x05, 0x0B, 0x0C, 0x0D, 0x13, 0x14, 0x15];

/// Dirty bits of a slot, one per group of registers to rewrite.
const FLAGS: u8 = 0x80;
const LEVELS: u8 = 0x40;
const ENVELOPE: u8 = 0x20;
const WAVEFORM: u8 = 0x10;
const CONNECTION: u8 = 0x08;
const PITCH: u8 = 0x01;
const ALL: u8 = FLAGS | LEVELS | ENVELOPE | WAVEFORM | CONNECTION | PITCH;

/// The value of `0xB0` that keys a voice on.
const KEY_ON: u8 = 0x20;

/// What a channel has been told so far.
#[derive(Debug, Clone, Copy)]
struct Channel {
    volume: u8,
    expression: u8,
    modulation: u8,
    sustain: u8,
    voice_protect: u8,
    /// Pitch wheel, `0..=16383`.
    bend: u16,
    bank: u8,
    timbre: Option<Timbre>,
}

/// A note the driver tracks.
#[derive(Debug, Clone, Copy)]
struct Slot {
    channel: u8,
    key: u8,
    /// The note to sound: the key, or a rhythm timbre's fixed note.
    note: u8,
    transpose: i8,
    /// The velocity after the driver's table.
    velocity: u8,
    /// Its note-off arrived while the sustain pedal held it.
    sustained: bool,
    voice: Option<usize>,
    /// Keyed on: cleared by the release.
    keyed: bool,
    /// The last value written to `0xB0`.
    b0: u8,
    dirty: u8,
    timbre: Timbre,
}

/// The synth and the chip writes it has not yet handed out.
#[derive(Debug)]
pub(crate) struct Driver<'a> {
    bank: &'a TimbreBank,
    channels: [Channel; 16],
    slots: [Option<Slot>; SLOTS],
    /// The voice last given out; the search for a free one starts after it.
    last_voice: usize,
    writes: Vec<(u8, u8)>,
}

impl<'a> Driver<'a> {
    /// A driver just initialised: the chip's start-up writes are pending.
    pub(crate) fn new(bank: &'a TimbreBank) -> Self {
        let mut driver = Self {
            bank,
            channels: [Channel {
                volume: 127,
                expression: 127,
                modulation: 0,
                sustain: 0,
                voice_protect: 0,
                bend: 8192,
                bank: 0,
                timbre: None,
            }; 16],
            slots: [None; SLOTS],
            last_voice: VOICES - 1,
            writes: (1..=0xF5).map(|reg| (reg, initial_value(reg))).collect(),
        };
        for (channel, &program) in (1u8..).zip(DEFAULT_PROGRAMS.iter()) {
            driver.program(channel, program);
        }
        driver
    }

    /// The writes made since the last call.
    pub(crate) fn take_writes(&mut self) -> Vec<(u8, u8)> {
        std::mem::take(&mut self.writes)
    }

    /// The timbre the player installed as (`bank`, `patch`).
    fn installed(&self, bank: u8, patch: u8) -> Option<Timbre> {
        if bank == 0 || (bank == DRUM_BANK && DRUM_PATCHES.contains(&patch)) {
            self.bank.get(bank, patch).copied()
        } else {
            None
        }
    }

    pub(crate) fn program(&mut self, channel: u8, program: u8) {
        let channel = usize::from(channel & 0x0F);
        let bank = self.channels[channel].bank;
        self.channels[channel].timbre = self.installed(bank, program);
    }

    pub(crate) fn pitch_bend(&mut self, channel: u8, value: u16) {
        let channel = channel & 0x0F;
        self.channels[usize::from(channel)].bend = value & 0x3FFF;
        self.refresh(channel, PITCH);
    }

    pub(crate) fn controller(&mut self, channel: u8, controller: u8, value: u8) {
        let channel = channel & 0x0F;
        let state = &mut self.channels[usize::from(channel)];
        match controller {
            1 => {
                state.modulation = value;
                self.refresh(channel, FLAGS);
            }
            7 => {
                state.volume = value;
                self.refresh(channel, LEVELS);
            }
            // Pan rewrites the levels, though the mono chip ignores it.
            10 => self.refresh(channel, LEVELS),
            11 => {
                state.expression = value;
                self.refresh(channel, LEVELS);
            }
            64 => {
                state.sustain = value;
                if value < 64 {
                    self.release_sustained(channel);
                }
            }
            112 => state.voice_protect = value,
            114 => state.bank = value,
            121 => {
                state.sustain = 0;
                self.release_sustained(channel);
                let state = &mut self.channels[usize::from(channel)];
                state.modulation = 0;
                state.expression = 127;
                state.bend = 8192;
                self.refresh(channel, FLAGS | LEVELS | PITCH);
            }
            123 => {
                for index in 0..SLOTS {
                    if let Some(slot) = self.slots[index].filter(|s| s.channel == channel) {
                        self.note_off(channel, slot.note);
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn note_on(&mut self, channel: u8, key: u8, velocity: u8) {
        let channel = channel & 0x0F;
        if !(1..=DRUMS).contains(&channel) {
            return;
        }
        if velocity == 0 {
            self.note_off(channel, key);
            return;
        }
        let timbre = if channel == DRUMS {
            self.installed(DRUM_BANK, key)
        } else {
            self.channels[usize::from(channel)].timbre
        };
        let Some(timbre) = timbre else {
            return;
        };
        let Some(index) = self.slots.iter().position(Option::is_none) else {
            return;
        };
        let (note, transpose) = if channel == DRUMS {
            (timbre.note, 0)
        } else {
            (key, timbre.note.cast_signed())
        };
        self.slots[index] = Some(Slot {
            channel,
            key,
            note,
            transpose,
            // 16 steps from 82 to 127.
            velocity: 82 + 3 * (velocity >> 3).min(15),
            sustained: false,
            voice: None,
            keyed: true,
            b0: 0,
            dirty: ALL,
            timbre,
        });
        self.give_voice(index);
    }

    pub(crate) fn note_off(&mut self, channel: u8, key: u8) {
        let channel = channel & 0x0F;
        for index in 0..SLOTS {
            let Some(slot) = self.slots[index] else {
                continue;
            };
            if slot.channel != channel || slot.key != key {
                continue;
            }
            if self.channels[usize::from(channel)].sustain < 64 {
                self.release(index);
                self.slots[index] = None;
            } else if let Some(slot) = &mut self.slots[index] {
                slot.sustained = true;
            }
        }
    }

    /// Ends the notes of `channel` whose note-off the pedal held back. A rhythm note is
    /// looked up by its fixed note, as the original does.
    fn release_sustained(&mut self, channel: u8) {
        for index in 0..SLOTS {
            if let Some(slot) = self.slots[index].filter(|s| s.channel == channel && s.sustained) {
                self.note_off(channel, slot.note);
            }
        }
    }

    /// Marks `channel`'s notes dirty and writes them.
    fn refresh(&mut self, channel: u8, dirty: u8) {
        for index in 0..SLOTS {
            if let Some(slot) = &mut self.slots[index]
                && slot.channel == channel
            {
                slot.dirty |= dirty;
                self.update(index);
            }
        }
    }

    /// Whether a voice is in use.
    fn voice_busy(&self, voice: usize) -> bool {
        self.slots.iter().flatten().any(|s| s.voice == Some(voice))
    }

    /// Voices `channel` holds.
    fn voices_of(&self, channel: u8) -> u16 {
        let count = self
            .slots
            .iter()
            .flatten()
            .filter(|s| s.channel == channel && s.voice.is_some())
            .count();
        u16::try_from(count).unwrap_or(u16::MAX)
    }

    /// Gives slot `index` the next free voice after the last one, or steals one.
    fn give_voice(&mut self, index: usize) {
        for _ in 0..VOICES {
            self.last_voice = (self.last_voice + 1) % VOICES;
            if !self.voice_busy(self.last_voice) {
                if let Some(slot) = &mut self.slots[index] {
                    slot.voice = Some(self.last_voice);
                    slot.dirty = ALL;
                }
                self.update(index);
                return;
            }
        }
        self.steal_voices();
    }

    /// Moves voices from the notes of low priority to the notes waiting for one. A note's
    /// priority falls with the voices its channel holds; a note whose channel protects its
    /// voices starts higher.
    fn steal_voices(&mut self) {
        let mut priority = [0u16; SLOTS];
        let mut waiting = 0usize;
        for (index, slot) in self.slots.iter().enumerate() {
            let Some(slot) = slot else {
                continue;
            };
            waiting += 1;
            let base = if self.channels[usize::from(slot.channel)].voice_protect < 64 {
                0x7FFF
            } else {
                u16::MAX
            };
            priority[index] = base.saturating_sub(self.voices_of(slot.channel));
        }
        while waiting > 0 {
            // The best waiting note (the last of the highest) and the worst sounding one
            // (the last of the lowest).
            let mut best: Option<usize> = None;
            let mut worst: Option<usize> = None;
            for (index, slot) in self.slots.iter().enumerate() {
                let Some(slot) = slot else {
                    continue;
                };
                if slot.voice.is_none() {
                    if best.is_none_or(|b| priority[index] >= priority[b]) {
                        best = Some(index);
                    }
                } else if worst.is_none_or(|w| priority[index] <= priority[w]) {
                    worst = Some(index);
                }
            }
            let (Some(best), Some(worst)) = (best, worst) else {
                return;
            };
            if priority[best] < priority[worst] || priority[best] == 0 {
                return;
            }
            let voice = self.slots[worst].and_then(|s| s.voice);
            self.release(worst);
            self.slots[worst] = None;
            if let Some(slot) = &mut self.slots[best] {
                slot.voice = voice;
                slot.dirty = ALL;
            }
            self.update(best);
            waiting -= 1;
        }
    }

    /// Keys slot `index` off and frees its voice.
    fn release(&mut self, index: usize) {
        let Some(slot) = &mut self.slots[index] else {
            return;
        };
        if slot.voice.is_none() {
            return;
        }
        slot.keyed = false;
        slot.dirty |= PITCH;
        self.update(index);
        if let Some(slot) = &mut self.slots[index] {
            slot.voice = None;
        }
    }

    /// Writes slot `index`'s dirty registers, in the original's order.
    fn update(&mut self, index: usize) {
        let Some(mut slot) = self.slots[index] else {
            return;
        };
        let Some(voice) = slot.voice else {
            return;
        };
        let channel = self.channels[usize::from(slot.channel)];
        let (modulator, carrier) = (MODULATOR[voice], CARRIER[voice]);
        let timbre = slot.timbre;
        let additive = timbre.feedback_connection & 1 != 0;
        let dirty = std::mem::take(&mut slot.dirty);
        let both = |f: fn(&OperatorRegs) -> u8| [f(&timbre.modulator), f(&timbre.carrier)];
        if dirty & FLAGS != 0 {
            let vibrato = if channel.modulation >= 64 { 0x40 } else { 0 };
            for (offset, value) in [modulator, carrier]
                .into_iter()
                .zip(both(|op| op.flags_multiple))
            {
                self.writes.push((0x20 + offset, value | vibrato));
            }
        }
        if dirty & LEVELS != 0 {
            let loudness = scaled_volume(channel.volume, channel.expression, slot.velocity);
            self.writes.push((
                0x40 + modulator,
                level(timbre.modulator.level, additive.then_some(loudness)),
            ));
            self.writes
                .push((0x40 + carrier, level(timbre.carrier.level, Some(loudness))));
        }
        if dirty & ENVELOPE != 0 {
            for (base, values) in [
                (0x60, both(|op| op.attack_decay)),
                (0x80, both(|op| op.sustain_release)),
            ] {
                for (offset, value) in [modulator, carrier].into_iter().zip(values) {
                    self.writes.push((base + offset, value));
                }
            }
        }
        if dirty & WAVEFORM != 0 {
            self.writes.push((0xE0 + carrier, timbre.carrier.waveform));
            self.writes
                .push((0xE0 + modulator, timbre.modulator.waveform));
        }
        let voice_register = u8::try_from(voice).unwrap_or(0);
        if dirty & CONNECTION != 0 {
            self.writes
                .push((0xC0 + voice_register, timbre.feedback_connection & 0x0F));
        }
        if dirty & PITCH != 0 {
            if slot.keyed {
                let (low, high) = pitch(slot.note, slot.transpose, channel.bend);
                slot.b0 = high | KEY_ON;
                self.writes.push((0xA0 + voice_register, low));
                self.writes.push((0xB0 + voice_register, slot.b0));
            } else {
                self.writes.push((0xB0 + voice_register, slot.b0 & !KEY_ON));
            }
        }
        self.slots[index] = Some(slot);
    }
}

/// The value the driver's start-up writes to `register`.
fn initial_value(register: u8) -> u8 {
    match register {
        // Waveform selection on; the two timers masked.
        0x01 => 0x20,
        0x04 => 0x60,
        0x20..=0x35 => 0x01,
        0x40..=0x55 => 0x3F,
        0x60..=0x75 => 0xFF,
        0x80..=0x95 => 0x0F,
        // Deep tremolo and vibrato; rhythm mode off.
        0xBD => 0xC0,
        _ => 0,
    }
}

/// How loud a note is, `0..=127`: channel volume by expression by velocity, each product
/// kept non-zero once non-zero.
fn scaled_volume(volume: u8, expression: u8, velocity: u8) -> u8 {
    let channel = scale(volume, expression);
    scale(channel, velocity)
}

/// `2ab >> 8`, plus one unless that is zero, in the original's 16-bit arithmetic.
fn scale(a: u8, b: u8) -> u8 {
    let [_, high] = (u16::from(a) * u16::from(b)).wrapping_shl(1).to_le_bytes();
    if high == 0 { 0 } else { high.wrapping_add(1) }
}

/// A `0x40` value: the timbre's key scale level and its attenuation, the latter turned into
/// loudness, scaled by `loudness` of 127 when the operator is heard.
fn level(register: u8, loudness: Option<u8>) -> u8 {
    let mut volume = !register & 0x3F;
    if let Some(loudness) = loudness {
        let scaled = u16::from(volume) * u16::from(loudness) / 127;
        volume = u8::try_from(scaled).unwrap_or(0x3F);
    }
    (!volume & 0x3F) | (register & 0xC0)
}

/// Brings `value - start` into `0..=top` by steps of `step`, rising at least once and
/// falling at least once, as the original's loops do.
fn fold(value: i32, start: i32, step: i32, top: i32) -> i32 {
    let mut v = value - start;
    loop {
        v += step;
        if v >= 0 {
            break;
        }
    }
    v += step;
    loop {
        v -= step;
        if v <= top {
            return v;
        }
    }
}

/// The `0xA0` and `0xB0` values, without key-on, that sound `note` moved by `transpose`
/// semitones and the wheel `bend` (12 semitones either way).
fn pitch(note: u8, transpose: i8, bend: u16) -> (u8, u8) {
    let semitone = fold(i32::from(note) + i32::from(transpose), 24, 12, 95);
    // 256 steps a semitone, then rounded to 16.
    let wheel = ((i32::from(bend) - 8192) >> 5) * 12;
    let sixteenths = (wheel + semitone * 256 + 8) >> 4;
    let sixteenths = fold(sixteenths, 192, 192, 1535);
    let semitone = sixteenths >> 4;
    let (f_number, above) = f_number(((semitone % 12) * 16 + (sixteenths & 0x0F)).unsigned_abs());
    // The table's block is one below the octave; high F-numbers count one block up.
    let mut block = semitone / 12 - 1 + i32::from(above);
    let mut f_number = f_number;
    if block < 0 {
        block = 0;
        f_number >>= 1;
    }
    let [low, high] = f_number.to_le_bytes();
    let block = u8::try_from(block).unwrap_or(7);
    (low, (high & 0x03) | (block << 2))
}

/// The F-number of the `index`th sixteenth of a semitone above C (192 to an octave), and
/// whether it is stored halved for the next block up. It reproduces the driver's table of
/// 192 words.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is 690 to 1,377"
)]
fn f_number(index: u32) -> (u16, bool) {
    let exact = 689.765 * (f64::from(index) / 192.0).exp2();
    if exact.round() < 1024.0 {
        (exact.round() as u16, false)
    } else {
        ((exact / 2.0).round() as u16, true)
    }
}
