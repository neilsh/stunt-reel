//! Lossless `.SET` reader and writer.
//!
//! Each record keeps its original bytes, and accessors read and write the documented fields at
//! their offsets, so a file read and written unedited is byte-identical and the reserved and
//! unknown bytes pass through untouched.
//! The byte layout is `research/formats/auxiliary/set.ksy` (`[FMT-SET-HEADER]`); the prop
//! fields are `set-props.md` § 1 and the event operands `set-events.md` § 1.
#![expect(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::missing_asserts_for_indexing,
    reason = "fields sit at constant offsets inside fixed-size record arrays; lengths are checked once in from_bytes"
)]

/// Header size: the 84 bytes before the event table.
pub const HEADER_LEN: usize = 0x54;
/// Size of one event record.
pub const EVENT_LEN: usize = 67;
/// Size of one prop record.
pub const PROP_LEN: usize = 64;
/// THEN slots per event record; the only count `set.ksy` accepts.
pub const THEN_SLOTS: usize = 8;
/// Prop slots the authoring tools offer (`0..=39`).
pub const PROP_SLOTS: u16 = 40;
/// Maximum stunt-name length in bytes.
pub const NAME_LEN: usize = 30;

const THEN_SLOT_COUNT_AT: usize = 0x52;
const NUM_EVENTS_AT: usize = 0x53;

/// Why bytes are not a `.SET`, or an edit would break one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SetError {
    /// Shorter than the header.
    #[error("{len} bytes is shorter than the 84-byte header")]
    Truncated {
        /// File length.
        len: usize,
    },
    /// The header's THEN-slot count is not 8.
    #[error("THEN-slot count {0} is not 8")]
    ThenSlotCount(u8),
    /// The size is not `0x54 + 67 × num_events + 64 × props`.
    #[error("{len} bytes does not fit 0x54 + 67 x {num_events} events + 64 x props")]
    BadSize {
        /// File length.
        len: usize,
        /// The header's event count.
        num_events: u8,
    },
    /// Prop slots are not strictly increasing in `0..=39` starting at 0.
    #[error("prop slots must ascend from 0 within 0..=39, found {found:?}")]
    BadSlots {
        /// The stored slot words, in file order.
        found: Vec<u16>,
    },
    /// A prop is already stored for the slot.
    #[error("prop slot {0} is already stored")]
    SlotTaken(u16),
    /// Slot 0 (the handbook's prop 1) is always stored.
    #[error("prop slot 0 cannot be removed")]
    SlotZero,
    /// More than 255 events.
    #[error("{0} events do not fit the one-byte count")]
    TooManyEvents(usize),
    /// A stunt name longer than 30 bytes.
    #[error("stunt name is {0} bytes; at most 30 fit")]
    NameTooLong(usize),
    /// A THEN slot or AND clause index out of range.
    #[error("clause index {0} out of range")]
    ClauseIndex(usize),
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn put_u16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn i32_at(bytes: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn put_i32(bytes: &mut [u8], at: usize, value: i32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

#[expect(clippy::cast_possible_wrap, reason = "the field is a signed byte")]
const fn s8(byte: u8) -> i8 {
    byte as i8
}

#[expect(clippy::cast_sign_loss, reason = "the field is a signed byte")]
const fn u8_of(value: i8) -> u8 {
    value as u8
}

macro_rules! word_field {
    ($(#[$doc:meta])* $get:ident, $set:ident, $at:expr, u16) => {
        $(#[$doc])*
        #[must_use]
        pub fn $get(&self) -> u16 {
            u16_at(&self.0, $at)
        }
        #[doc = concat!("Writes [`Self::", stringify!($get), "`].")]
        pub fn $set(&mut self, value: u16) {
            put_u16(&mut self.0, $at, value);
        }
    };
    ($(#[$doc:meta])* $get:ident, $set:ident, $at:expr, i16) => {
        $(#[$doc])*
        #[must_use]
        pub fn $get(&self) -> i16 {
            i16::from_le_bytes([self.0[$at], self.0[$at + 1]])
        }
        #[doc = concat!("Writes [`Self::", stringify!($get), "`].")]
        pub fn $set(&mut self, value: i16) {
            self.0[$at..$at + 2].copy_from_slice(&value.to_le_bytes());
        }
    };
    ($(#[$doc:meta])* $get:ident, $set:ident, $at:expr, u8) => {
        $(#[$doc])*
        #[must_use]
        pub fn $get(&self) -> u8 {
            self.0[$at]
        }
        #[doc = concat!("Writes [`Self::", stringify!($get), "`].")]
        pub fn $set(&mut self, value: u8) {
            self.0[$at] = value;
        }
    };
    ($(#[$doc:meta])* $get:ident, $set:ident, $at:expr, i8) => {
        $(#[$doc])*
        #[must_use]
        pub fn $get(&self) -> i8 {
            s8(self.0[$at])
        }
        #[doc = concat!("Writes [`Self::", stringify!($get), "`].")]
        pub fn $set(&mut self, value: i8) {
            self.0[$at] = u8_of(value);
        }
    };
}

/// The 84-byte environment header. `then_slot_count` and `num_events` have no setter: the
/// writer owns them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetHeader([u8; HEADER_LEN]);

impl SetHeader {
    /// The stunt name, without its space or NUL padding.
    #[must_use]
    pub fn stunt_name(&self) -> &[u8] {
        let raw = &self.0[..NAME_LEN];
        let end = raw.iter().position(|&b| b == 0).unwrap_or(NAME_LEN);
        raw[..end].trim_ascii_end()
    }

    /// Writes the stunt name, NUL-padding its 30 bytes.
    ///
    /// # Errors
    /// [`SetError::NameTooLong`] past 30 bytes.
    pub fn set_stunt_name(&mut self, name: &[u8]) -> Result<(), SetError> {
        if name.len() > NAME_LEN {
            return Err(SetError::NameTooLong(name.len()));
        }
        self.0[..NAME_LEN].fill(0);
        self.0[..name.len()].copy_from_slice(name);
        Ok(())
    }

    word_field!(
        /// Recording mode.
        recording_mode,
        set_recording_mode,
        0x27,
        u8
    );
    word_field!(
        /// First-take bonus.
        first_take_bonus,
        set_first_take_bonus,
        0x28,
        u16
    );
    word_field!(
        /// Crash penalty.
        crash_penalty,
        set_crash_penalty,
        0x2A,
        u16
    );
    word_field!(
        /// Time of day, the raw word; [`Self::time_of_day_minutes`] decodes it.
        time_of_day,
        set_time_of_day,
        0x2E,
        u16
    );
    word_field!(
        /// Default camera.
        default_camera,
        set_default_camera,
        0x31,
        u8
    );
    word_field!(
        /// Weapon type.
        weapon_type,
        set_weapon_type,
        0x32,
        u8
    );
    word_field!(
        /// Maximum takes.
        max_takes,
        set_max_takes,
        0x33,
        u8
    );
    word_field!(
        /// Take penalty.
        take_penalty,
        set_take_penalty,
        0x34,
        u16
    );
    word_field!(
        /// Initial view: 0 Pilot CP, 1 Pilot no CP, 2 Left side, 3 Right side, 4 Rear, 5 Bomb, 6 Spotter.
        initial_view_mode,
        set_initial_view_mode,
        0x30,
        u8
    );

    /// Time of day in minutes after midnight, 0..1440, as `STUNT.EXE` reads [`Self::time_of_day`].
    #[must_use]
    pub fn time_of_day_minutes(&self) -> u16 {
        let word = u32::from(self.time_of_day().wrapping_add(0x8000));
        u16::try_from((word * 1440) >> 16).unwrap_or(u16::MAX)
    }

    /// Writes the time of day as `STUNT.EXE`'s editor does, from minutes after midnight.
    ///
    /// # Panics
    /// When `minutes` is 1440 or more.
    pub fn set_time_of_day_minutes(&mut self, minutes: u16) {
        assert!(
            minutes < 1440,
            "time of day {minutes} is not below 1440 minutes"
        );
        let word = ((u32::from(minutes) << 16) | 0xFFFF) / 1440;
        self.set_time_of_day(u16::try_from(word).unwrap_or(u16::MAX).wrapping_sub(0x8000));
    }

    /// Vehicle flags; read-only, since not every bit is documented.
    #[must_use]
    pub fn vehicle_flags(&self) -> u8 {
        self.0[0x2C]
    }

    /// The raw header bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; HEADER_LEN] {
        &self.0
    }
}

/// One 67-byte trigger rule (`set-events.md` § 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetEvent([u8; EVENT_LEN]);

impl SetEvent {
    /// A record with every byte zero: no condition, every THEN slot unused.
    #[must_use]
    pub const fn empty() -> Self {
        Self([0; EVENT_LEN])
    }

    /// Wraps raw record bytes.
    #[must_use]
    pub const fn from_raw(bytes: [u8; EVENT_LEN]) -> Self {
        Self(bytes)
    }

    /// The raw record bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; EVENT_LEN] {
        &self.0
    }

    word_field!(
        /// IF condition type.
        if_type,
        set_if_type,
        0,
        u8
    );
    word_field!(
        /// IF first object: −1 any object, −2 any weapon, else a 0-based prop slot.
        if_object_1,
        set_if_object_1,
        1,
        i8
    );
    word_field!(
        /// IF second object (hits only).
        if_object_2,
        set_if_object_2,
        2,
        i8
    );
    word_field!(
        /// IF `+1`–`+2` as a word: time in ticks or the weapon count; overlaps both objects.
        if_operand,
        set_if_operand,
        1,
        u16
    );
    word_field!(
        /// IF flags: bit 7 clears One Shot; bits 0–3 are the game's run state.
        if_flags,
        set_if_flags,
        3,
        u8
    );

    fn and_at(index: usize) -> Result<usize, SetError> {
        if index < 2 {
            Ok(5 + 3 * index)
        } else {
            Err(SetError::ClauseIndex(index))
        }
    }

    fn then_at(index: usize) -> Result<usize, SetError> {
        if index < THEN_SLOTS {
            Ok(0x0B + 7 * index)
        } else {
            Err(SetError::ClauseIndex(index))
        }
    }

    /// AND clause `index` (0 or 1) as `(type, operand word)`.
    ///
    /// # Errors
    /// [`SetError::ClauseIndex`] past 1.
    pub fn and_clause(&self, index: usize) -> Result<(u8, u16), SetError> {
        let at = Self::and_at(index)?;
        Ok((self.0[at], u16_at(&self.0, at + 1)))
    }

    /// Writes AND clause `index`.
    ///
    /// # Errors
    /// [`SetError::ClauseIndex`] past 1.
    pub fn set_and_clause(&mut self, index: usize, kind: u8, operand: u16) -> Result<(), SetError> {
        let at = Self::and_at(index)?;
        self.0[at] = kind;
        put_u16(&mut self.0, at + 1, operand);
        Ok(())
    }

    /// THEN slot `index` (0–7).
    ///
    /// # Errors
    /// [`SetError::ClauseIndex`] past 7.
    pub fn then_slot(&self, index: usize) -> Result<ThenSlot, SetError> {
        let at = Self::then_at(index)?;
        let b = &self.0[at..at + 7];
        Ok(ThenSlot {
            action_type: b[0],
            target: s8(b[1]),
            secondary_operand: b[2],
            operand: u16_at(b, 3),
            sound_flags: b[5],
            sound_output: b[6],
        })
    }

    /// Writes THEN slot `index` (0–7).
    ///
    /// # Errors
    /// [`SetError::ClauseIndex`] past 7.
    pub fn set_then_slot(&mut self, index: usize, slot: ThenSlot) -> Result<(), SetError> {
        let at = Self::then_at(index)?;
        let b = &mut self.0[at..at + 7];
        b[0] = slot.action_type;
        b[1] = u8_of(slot.target);
        b[2] = slot.secondary_operand;
        put_u16(b, 3, slot.operand);
        b[5] = slot.sound_flags;
        b[6] = slot.sound_output;
        Ok(())
    }
}

/// One 7-byte THEN slot; an unused slot has `action_type` 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ThenSlot {
    /// Action type.
    pub action_type: u8,
    /// −1 the IF's first object, −2 its second, else a 0-based prop slot.
    pub target: i8,
    /// The `change` property, or a flag action's flag number.
    pub secondary_operand: u8,
    /// Operand word.
    pub operand: u16,
    /// `play`: bit 7 loop, bit 4 channel 2, bits 2–3 volume.
    pub sound_flags: u8,
    /// `play`: bit 1 pilot only, else bit 0 tape only.
    pub sound_output: u8,
}

/// One 64-byte prop record (`set-props.md` § 1).
///
/// The slot word and the trailing next-slot copy have no setter: [`SetFile`] owns them, and its
/// writer refuses slot words a whole-record replacement put out of order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetProp([u8; PROP_LEN]);

impl SetProp {
    /// A zeroed record for `slot`, with zoom 1.0 (`0x2000`).
    #[must_use]
    pub fn new(slot: u16) -> Self {
        let mut bytes = [0; PROP_LEN];
        put_u16(&mut bytes, 0, slot);
        put_u16(&mut bytes, 0x20, 0x2000);
        Self(bytes)
    }

    /// Wraps raw record bytes.
    #[must_use]
    pub const fn from_raw(bytes: [u8; PROP_LEN]) -> Self {
        Self(bytes)
    }

    /// The raw record bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; PROP_LEN] {
        &self.0
    }

    /// Prop slot, 0-based (handbook slot − 1).
    #[must_use]
    pub fn slot(&self) -> u16 {
        u16_at(&self.0, 0)
    }

    /// The trailing copy of the next slot's `+0x02`–`+0x03`.
    #[must_use]
    pub fn next_slot_flags(&self) -> [u8; 2] {
        [self.0[0x3E], self.0[0x3F]]
    }

    /// Position `[x, y, z]` in 16.16 fixed point (`y` is negated altitude).
    #[must_use]
    pub fn position(&self) -> [i32; 3] {
        [
            i32_at(&self.0, 0x06),
            i32_at(&self.0, 0x0A),
            i32_at(&self.0, 0x0E),
        ]
    }

    /// Writes [`Self::position`].
    pub fn set_position(&mut self, position: [i32; 3]) {
        for (i, value) in position.into_iter().enumerate() {
            put_i32(&mut self.0, 0x06 + 4 * i, value);
        }
    }

    /// Position in `[I1]` meters: the record is in DOS axes like a film slot (`set.md` § 3.8),
    /// so its 16.16 meters map as `(-x, -y, z)`.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the record's 16.16 meters are exported as glTF f32"
    )]
    pub fn world_translation(&self) -> [f32; 3] {
        let dos = self.position().map(|v| (f64::from(v) / 65536.0) as f32);
        crate::flm::dos_to_i1_position(dos)
    }

    /// Orientation in `[I1]`, `[x, y, z, w]`: roll, pitch and yaw composed as a film actor's slot
    /// angle words `[rz, rx, ry]` are.
    #[must_use]
    pub fn world_rotation(&self) -> [f32; 4] {
        let slot = crate::flm::SlotState {
            rot_bam: [
                self.roll().cast_unsigned(),
                self.pitch().cast_unsigned(),
                self.yaw().cast_unsigned(),
            ],
            ..crate::flm::SlotState::default()
        };
        crate::flm::dos_to_i1_actor_quat(slot.rotation_quat_dos())
    }

    word_field!(
        /// The whole `display_flags` byte (`set-props.md` § 4).
        display_flags,
        set_display_flags,
        0x34,
        u8
    );

    /// True when display bit 6 hides the prop (`set-props.md` § 4).
    #[must_use]
    pub fn hidden(&self) -> bool {
        self.display_flags() & 0x40 != 0
    }

    /// Sets or clears [`Self::hidden`], leaving the other bits.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.set_display_bit(0x40, hidden);
    }

    /// True when display bit 7 locks the prop (`set-props.md` § 4).
    #[must_use]
    pub fn locked(&self) -> bool {
        self.display_flags() & 0x80 != 0
    }

    /// Sets or clears [`Self::locked`], leaving the other bits.
    pub fn set_locked(&mut self, locked: bool) {
        self.set_display_bit(0x80, locked);
    }

    fn set_display_bit(&mut self, mask: u8, on: bool) {
        let flags = self.display_flags();
        self.set_display_flags(if on { flags | mask } else { flags & !mask });
    }

    word_field!(
        /// Behavior flags (`set-props.md` § 2).
        behavior_flags,
        set_behavior_flags,
        0x02,
        u8
    );
    word_field!(
        /// Placement flags (`set-props.md` § 3).
        placement_flags,
        set_placement_flags,
        0x03,
        u8
    );
    word_field!(
        /// Shape id, `(res_index << 8) | item_index`.
        object_model_id,
        set_object_model_id,
        0x04,
        u16
    );
    word_field!(
        /// Roll in BAM.
        roll,
        set_roll,
        0x12,
        i16
    );
    word_field!(
        /// Pitch in BAM.
        pitch,
        set_pitch,
        0x14,
        i16
    );
    word_field!(
        /// Yaw in BAM.
        yaw,
        set_yaw,
        0x16,
        i16
    );
    word_field!(
        /// Watched slot, −1 for none.
        watch_object,
        set_watch_object,
        0x1A,
        i16
    );
    word_field!(
        /// Method object slot, −1 for none.
        method_object,
        set_method_object,
        0x1C,
        i16
    );
    word_field!(
        /// Speed, or for Spot, Follow and Attach the distance.
        speed,
        set_speed,
        0x1E,
        u16
    );
    word_field!(
        /// Zoom × 8192.
        zoom,
        set_zoom,
        0x20,
        u16
    );
    word_field!(
        /// Method: 0 Face, 1 Free, 2 Seek, 3 Spot, 4 Follow, 5 Attach.
        method,
        set_method,
        0x30,
        u8
    );
    word_field!(
        /// Acceleration, or for Spot the distance anim.
        acceleration,
        set_acceleration,
        0x32,
        i16
    );
}

/// A whole `.SET`: header, events in file order, props in slot order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetFile {
    header: SetHeader,
    events: Vec<SetEvent>,
    props: Vec<SetProp>,
}

fn check_slots(props: &[SetProp]) -> Result<(), SetError> {
    let slots: Vec<u16> = props.iter().map(SetProp::slot).collect();
    let ok = slots.first() == Some(&0)
        && slots.windows(2).all(|w| w[0] < w[1])
        && slots.iter().all(|&s| s < PROP_SLOTS);
    if ok {
        Ok(())
    } else {
        Err(SetError::BadSlots { found: slots })
    }
}

impl SetFile {
    /// Parses a `.SET`.
    ///
    /// # Errors
    /// A short file, a THEN-slot count other than 8, a size that does not fit the counts, or
    /// prop slots that do not ascend from 0 within `0..=39`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SetError> {
        let header: [u8; HEADER_LEN] = bytes
            .get(..HEADER_LEN)
            .and_then(|h| h.try_into().ok())
            .ok_or(SetError::Truncated { len: bytes.len() })?;
        if header[THEN_SLOT_COUNT_AT] != 8 {
            return Err(SetError::ThenSlotCount(header[THEN_SLOT_COUNT_AT]));
        }
        let num_events = header[NUM_EVENTS_AT];
        let props_at = HEADER_LEN + EVENT_LEN * usize::from(num_events);
        let bad_size = SetError::BadSize {
            len: bytes.len(),
            num_events,
        };
        let rest = bytes.get(props_at..).ok_or_else(|| bad_size.clone())?;
        if rest.len() % PROP_LEN != 0 {
            return Err(bad_size);
        }
        let events = bytes[HEADER_LEN..props_at]
            .as_chunks::<EVENT_LEN>()
            .0
            .iter()
            .map(|c| SetEvent(*c))
            .collect();
        let props: Vec<SetProp> = rest
            .as_chunks::<PROP_LEN>()
            .0
            .iter()
            .map(|c| SetProp(*c))
            .collect();
        check_slots(&props)?;
        Ok(Self {
            header: SetHeader(header),
            events,
            props,
        })
    }

    /// The environment header.
    #[must_use]
    pub const fn header(&self) -> &SetHeader {
        &self.header
    }

    /// The environment header, to edit its fields.
    pub const fn header_mut(&mut self) -> &mut SetHeader {
        &mut self.header
    }

    /// Trigger rules in file order.
    #[must_use]
    pub fn events(&self) -> &[SetEvent] {
        &self.events
    }

    /// Trigger rules, to edit, add or remove; the writer derives `num_events` from their count.
    pub const fn events_mut(&mut self) -> &mut Vec<SetEvent> {
        &mut self.events
    }

    /// Props in slot order.
    #[must_use]
    pub fn props(&self) -> &[SetProp] {
        &self.props
    }

    /// The prop stored for `slot`.
    #[must_use]
    pub fn prop(&self, slot: u16) -> Option<&SetProp> {
        self.props.iter().find(|p| p.slot() == slot)
    }

    /// The prop stored for `slot`, to edit its fields.
    pub fn prop_mut(&mut self, slot: u16) -> Option<&mut SetProp> {
        self.props.iter_mut().find(|p| p.slot() == slot)
    }

    /// Stores `prop` at its slot, keeping slot order.
    ///
    /// # Errors
    /// [`SetError::SlotTaken`] when the slot is stored; [`SetError::BadSlots`] past slot 39.
    pub fn insert_prop(&mut self, prop: SetProp) -> Result<(), SetError> {
        let slot = prop.slot();
        if slot >= PROP_SLOTS {
            return Err(SetError::BadSlots { found: vec![slot] });
        }
        match self.props.binary_search_by_key(&slot, SetProp::slot) {
            Ok(_) => Err(SetError::SlotTaken(slot)),
            Err(at) => {
                self.props.insert(at, prop);
                Ok(())
            }
        }
    }

    /// Removes and returns the prop at `slot`, if stored.
    ///
    /// # Errors
    /// [`SetError::SlotZero`] for slot 0, which every set stores.
    pub fn remove_prop(&mut self, slot: u16) -> Result<Option<SetProp>, SetError> {
        if slot == 0 {
            return Err(SetError::SlotZero);
        }
        Ok(self
            .props
            .iter()
            .position(|p| p.slot() == slot)
            .map(|at| self.props.remove(at)))
    }

    /// Encodes the file. Each prop whose next slot is stored gets that slot's `+0x02`–`+0x03`
    /// copied into its `+0x3E`–`+0x3F`; other bytes are written as held.
    ///
    /// # Errors
    /// [`SetError::TooManyEvents`] past 255 events; [`SetError::BadSlots`] when an edit through
    /// [`Self::prop_mut`] left the slot words out of order, repeated, past 39 or without slot 0.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SetError> {
        check_slots(&self.props)?;
        let num_events = u8::try_from(self.events.len())
            .map_err(|_| SetError::TooManyEvents(self.events.len()))?;
        let mut out = Vec::with_capacity(
            HEADER_LEN + EVENT_LEN * self.events.len() + PROP_LEN * self.props.len(),
        );
        out.extend_from_slice(&self.header.0);
        out[NUM_EVENTS_AT] = num_events;
        for event in &self.events {
            out.extend_from_slice(&event.0);
        }
        for (i, prop) in self.props.iter().enumerate() {
            let mut bytes = prop.0;
            if let Some(next) = self
                .props
                .get(i + 1)
                .filter(|n| n.slot() == prop.slot() + 1)
            {
                bytes[0x3E..0x40].copy_from_slice(&next.0[0x02..0x04]);
            }
            out.extend_from_slice(&bytes);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zero_prop_is_the_origin_and_the_identity() {
        let prop = SetProp::new(0);
        assert_eq!(prop.world_translation(), [0.0, 0.0, 0.0]);
        assert_eq!(prop.world_rotation(), [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn each_display_accessor_leaves_the_other_bits_alone() {
        let mut bytes = [0xA5; PROP_LEN];
        bytes[0x34] = 0x0C;
        let mut prop = SetProp::from_raw(bytes);
        prop.set_locked(true);
        assert_eq!(prop.display_flags(), 0x8C);
        assert!(prop.locked() && !prop.hidden());
        prop.set_hidden(true);
        assert_eq!(prop.display_flags(), 0xCC);
        prop.set_locked(false);
        assert_eq!(prop.display_flags(), 0x4C);
        assert!(prop.hidden() && !prop.locked());
        prop.set_hidden(false);
        assert_eq!(*prop.as_bytes(), bytes);
        prop.set_display_flags(0xF3);
        bytes[0x34] = 0xF3;
        assert_eq!(*prop.as_bytes(), bytes);
    }

    #[test]
    fn the_position_is_in_meters_in_dos_axes() {
        let mut prop = SetProp::new(0);
        prop.set_position([65536 * 10, -65536 * 5, -65536 * 3]);
        assert_eq!(prop.world_translation(), [-10.0, 5.0, -3.0]);
    }

    #[test]
    fn the_rotation_is_the_film_actors_slot_rotation() {
        let mut prop = SetProp::new(0);
        prop.set_roll(0x1234);
        prop.set_pitch(-0x2345);
        prop.set_yaw(0x3456);
        let slot = crate::flm::SlotState {
            rot_bam: [
                prop.roll().cast_unsigned(),
                prop.pitch().cast_unsigned(),
                prop.yaw().cast_unsigned(),
            ],
            ..crate::flm::SlotState::default()
        };
        assert_eq!(prop.world_rotation(), slot.actor_rotation_quat());
    }

    #[test]
    fn the_position_and_the_rotation_share_one_frame() {
        let mut prop = SetProp::new(0);
        prop.set_roll(0x1234);
        prop.set_pitch(-0x2345);
        prop.set_yaw(0x3456);
        let slot = crate::flm::SlotState {
            rot_bam: [
                prop.roll().cast_unsigned(),
                prop.pitch().cast_unsigned(),
                prop.yaw().cast_unsigned(),
            ],
            ..crate::flm::SlotState::default()
        };
        prop.set_position([65536 * 7, -65536 * 2, 65536 * 4]);
        let dos_position = [7.0, -2.0, 4.0];
        assert_eq!(
            prop.world_translation(),
            crate::flm::dos_to_i1_position(dos_position)
        );
        let v = [0.3, -0.5, 0.8];
        let turned_dos = crate::flm::rotate_quat(slot.rotation_quat_dos(), v);
        let want = crate::flm::dos_to_i1_position(turned_dos);
        let got = crate::flm::rotate_quat(prop.world_rotation(), crate::flm::dos_to_i1_position(v));
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 1e-5, "{got:?} != {want:?}");
        }
    }
}
