# Executable structural layout of the AdLib timbre library, VDATA.BIN.
# Meaning, evidence and how the driver uses each byte are in timbre-bank.md.
meta:
  id: vdata
  title: Stunt Island AdLib timbre library (`VDATA.BIN`)
  file-extension: bin
  ks-version: 0.11
  endian: le
doc: |
  A directory of (patch, bank, offset) entries ended by the two bytes FF FF, and the
  14-byte two-operator timbres the offsets point at.
  Meaning is in `timbre-bank.md`.
seq:
  - id: entries
    type: entry
    repeat: until
    repeat-until: _.is_end
    doc: The directory, its last element the two-byte terminator.
types:
  entry:
    seq:
      - id: patch
        type: u1
      - id: bank
        type: u1
      - id: ofs_timbre
        type: u4
        if: not is_end
        doc: Offset of the timbre record from the file's start.
    instances:
      is_end:
        value: patch == 0xff and bank == 0xff
      timbre:
        pos: ofs_timbre
        type: timbre
        if: not is_end
  timbre:
    seq:
      - id: len_timbre
        type: u2
        valid: 14
        doc: Record length, itself included.
      - id: note
        type: u1
        doc: The rhythm bank's fixed note; a signed transpose elsewhere.
      - id: modulator
        type: operator
      - id: feedback_connection
        type: u1
        doc: The OPL2 register 0xC0 value.
      - id: carrier
        type: operator
  operator:
    seq:
      - id: flags_multiple
        type: u1
        doc: Register 0x20.
      - id: level
        type: u1
        doc: Register 0x40.
      - id: attack_decay
        type: u1
        doc: Register 0x60.
      - id: sustain_release
        type: u1
        doc: Register 0x80.
      - id: waveform
        type: u1
        doc: Register 0xE0.
