meta:
  id: set
  title: Stunt Island scene definition (`.SET`)
  file-extension: set
  ks-version: 0.11
  endian: le
doc: |
  A `.SET` file is an 84-byte environment header, then `num_events`
  67-byte event records, then 64-byte prop records to end of file:
  `size = 0x54 + 67 * num_events + 64 * prop_count`. Meaning, units and
  evidence are in `set.md` ([FMT-SET-HEADER]).
seq:
  - id: stunt_name
    size: 30
    type: str
    encoding: ASCII
    doc: Space-padded or NUL-terminated stunt title.
  - id: reserved1
    size: 9
  - id: recording_mode
    type: u1
  - id: first_take_bonus
    type: u2
  - id: crash_penalty
    type: u2
  - id: vehicle_flags
    type: u1
  - id: reserved2
    type: u1
  - id: time_of_day
    type: u2
    doc: |
      Time of day as a fraction of 24 hours offset by half a day:
      minutes = ((time_of_day + 0x8000) mod 0x10000) * 1440 >> 16, so
      0x002D is 12:00 (set.md section 2.1).
  - id: initial_view_mode
    type: u1
    doc: Initial view, 0 Pilot CP to 6 Spotter (set.md section 2.3).
  - id: default_camera
    type: u1
  - id: weapon_type
    type: u1
  - id: max_takes
    type: u1
  - id: take_penalty
    type: u2
  - id: reserved_settings
    size: 8
  - id: reserved4
    size: 20
  - id: then_slot_count
    type: u1
    valid: 8
    doc: |
      THEN slots per event record. `STUNT.EXE` reads 0 as 4 and sizes each
      record as `11 + 7 * then_slot_count`; every known set stores 8, and
      this schema reads only 67-byte records, so it rejects any other count.
  - id: num_events
    type: u1
    doc: Count of 67-byte event records that follow the header.
  - id: events
    size: 67
    type: event
    repeat: expr
    repeat-expr: num_events
    doc: Trigger rules, in file order.
  - id: props
    size: 64
    repeat: eos
    doc: Prop records; their fields are not part of this schema.
instances:
  prop_count:
    value: props.size
    doc: Prop records present, derived from the remaining file length.
types:
  event:
    doc: |
      One 67-byte trigger rule: a 5-byte IF clause, two 3-byte AND
      clauses, then eight 7-byte THEN slots. A clause's operands sit at
      fixed offsets from its type byte and overlap by condition, so the
      overlapping readings are instances; `set-events.md` § 1 maps each
      condition and action to its operand bytes.
    seq:
      - id: if_type
        type: u1
      - id: if_object_1
        type: s1
        doc: Hits and crashes; -1 any object, -2 any weapon, else a 0-based prop slot.
      - id: if_object_2
        type: s1
        doc: Hits only, the object hit.
      - id: if_flags
        type: u1
        doc: |
          Bit 7 set clears the editor's One Shot box, so the rule repeats.
          Bits 0-3 are the game's run state (fired, paused on a wait,
          fired this tick, fired last tick), cleared at the flight start.
      - id: if_reserved
        type: u1
        doc: Read by no code found in STUNT.EXE; 0 in every retail record.
      - id: and_clauses
        size: 3
        type: and_clause
        repeat: expr
        repeat-expr: 2
      - id: then_slots
        size: 7
        type: then_slot
        repeat: expr
        repeat-expr: 8
        doc: Eight fixed slots; an unused slot has `action_type` 0.
    instances:
      if_operand:
        pos: 1
        type: u2
        doc: Seconds-elapsed time in 50 Hz ticks, or the weapon count; overlaps both objects.
  and_clause:
    doc: One 3-byte AND qualifier.
    seq:
      - id: and_type
        type: u1
      - id: operand
        type: u2
        doc: Time in 50 Hz ticks, an event number, or a speed; the flag tests use its two bytes apart.
    instances:
      flag_number:
        pos: 1
        type: s1
      flag_value:
        pos: 2
        type: s1
  then_slot:
    doc: One 7-byte THEN slot.
    seq:
      - id: action_type
        type: u1
      - id: target
        type: s1
        doc: -1 the IF's first object, -2 its second, else a 0-based prop slot.
      - id: secondary_operand
        type: u1
        doc: The `change` property, or the flag number of a flag action.
      - id: operand
        type: u2
      - id: sound_flags
        type: u1
        doc: "`play`: bit 7 loop, bit 4 channel 2, bits 2-3 volume 1-4."
      - id: sound_output
        type: u1
        doc: "`play`: bit 1 pilot only, else bit 0 tape only."
    instances:
      change_value:
        pos: 3
        type: s4
        doc: |
          `change`: the new value, 32 bits over `operand` and the sound
          bytes. The game uses all 32 only for WE, altitude and SN, and
          only `operand` for every other property.
