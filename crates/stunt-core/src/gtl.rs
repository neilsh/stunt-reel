//! Reads a Miles Global Timbre Library, the `AdLib` instrument bank `VDATA.BIN`
//! ([`timbre-bank.md`](../../../research/formats/audio/timbre-bank.md)).

use std::collections::BTreeMap;

/// The longest library [`TimbreBank::parse`] accepts, in bytes; `VDATA.BIN` is 6,462.
pub const BANK_BYTES_LIMIT: usize = 64 * 1024;

/// The size word every timbre here declares: itself, one note byte and two operators of
/// five registers each, plus the shared feedback/connection byte.
pub const TIMBRE_BYTES: u16 = 14;

/// The five operator registers of one of a timbre's two operators, as the bank stores them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorRegs {
    /// `0x20`: tremolo, vibrato, sustain, key scale rate and frequency multiple.
    pub flags_multiple: u8,
    /// `0x40`: key scale level and total level.
    pub level: u8,
    /// `0x60`: attack and decay rates.
    pub attack_decay: u8,
    /// `0x80`: sustain level and release rate.
    pub sustain_release: u8,
    /// `0xE0`: waveform.
    pub waveform: u8,
}

/// One two-operator OPL2 instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timbre {
    /// A melodic timbre's transpose in semitones (signed), or a rhythm timbre's fixed note.
    pub note: u8,
    /// The modulating operator.
    pub modulator: OperatorRegs,
    /// The `0xC0` register: feedback and connection.
    pub feedback_connection: u8,
    /// The carrier operator.
    pub carrier: OperatorRegs,
}

/// A structural fault in a timbre library; every `offset` is a byte offset into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum GtlError {
    /// The library is longer than [`BANK_BYTES_LIMIT`].
    #[error("timbre library of {len} bytes exceeds the {limit}-byte limit")]
    TooLarge {
        /// Library length.
        len: usize,
        /// The limit.
        limit: usize,
    },
    /// The directory reaches the end of the data before its terminating entry.
    #[error("timbre directory runs off the end at {offset:#x}")]
    TruncatedDirectory {
        /// Offset of the entry that does not fit.
        offset: usize,
    },
    /// An entry points past the end of the data, or its timbre does.
    #[error("timbre at {offset:#x} runs past the end of the library")]
    OffsetPastEnd {
        /// Offset the entry names.
        offset: u32,
    },
    /// A timbre's size word is not [`TIMBRE_BYTES`].
    #[error("timbre at {offset:#x} has size {size}, not 14")]
    BadSize {
        /// Offset of the timbre.
        offset: u32,
        /// The size word found.
        size: u16,
    },
}

/// The timbres of one library, by (bank, patch).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimbreBank {
    timbres: BTreeMap<(u8, u8), Timbre>,
}

impl TimbreBank {
    /// Reads a library: a directory of 6-byte entries (patch, bank, `u32` offset) ended by the
    /// entry whose patch and bank are `0xFF`, then the timbres. A repeated (bank, patch)
    /// keeps its first entry, as the driver's install does.
    ///
    /// # Errors
    /// A [`GtlError`] naming the first structural fault.
    pub fn parse(data: &[u8]) -> Result<Self, GtlError> {
        if data.len() > BANK_BYTES_LIMIT {
            return Err(GtlError::TooLarge {
                len: data.len(),
                limit: BANK_BYTES_LIMIT,
            });
        }
        let mut timbres = BTreeMap::new();
        let mut at = 0usize;
        loop {
            let entry = data.get(at..).unwrap_or(&[]);
            if entry.starts_with(&[0xFF, 0xFF]) {
                return Ok(Self { timbres });
            }
            let Some(&[patch, bank, o0, o1, o2, o3]) = entry.first_chunk::<6>() else {
                return Err(GtlError::TruncatedDirectory { offset: at });
            };
            let offset = u32::from_le_bytes([o0, o1, o2, o3]);
            timbres
                .entry((bank, patch))
                .or_insert(read_timbre(data, offset)?);
            at = at
                .checked_add(6)
                .ok_or(GtlError::TruncatedDirectory { offset: at })?;
        }
    }

    /// The timbre of `patch` in `bank`.
    #[must_use]
    pub fn get(&self, bank: u8, patch: u8) -> Option<&Timbre> {
        self.timbres.get(&(bank, patch))
    }

    /// Number of timbres.
    #[must_use]
    pub fn len(&self) -> usize {
        self.timbres.len()
    }

    /// Whether the library holds no timbre.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.timbres.is_empty()
    }
}

/// The timbre at `offset`.
fn read_timbre(data: &[u8], offset: u32) -> Result<Timbre, GtlError> {
    let past = GtlError::OffsetPastEnd { offset };
    let start = usize::try_from(offset).map_err(|_| past)?;
    let tail = data.get(start..).ok_or(past)?;
    let size = u16::from_le_bytes(*tail.first_chunk::<2>().ok_or(past)?);
    if size != TIMBRE_BYTES {
        return Err(GtlError::BadSize { offset, size });
    }
    let &[
        _,
        _,
        note,
        m20,
        m40,
        m60,
        m80,
        me0,
        c0,
        c20,
        c40,
        c60,
        c80,
        ce0,
    ] = tail.first_chunk::<14>().ok_or(past)?;
    Ok(Timbre {
        note,
        modulator: OperatorRegs {
            flags_multiple: m20,
            level: m40,
            attack_decay: m60,
            sustain_release: m80,
            waveform: me0,
        },
        feedback_connection: c0,
        carrier: OperatorRegs {
            flags_multiple: c20,
            level: c40,
            attack_decay: c60,
            sustain_release: c80,
            waveform: ce0,
        },
    })
}
