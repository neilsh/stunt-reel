# Executable structural layout of one Stunt Island sound item: a segment of a RES\ sound
# file or a .ALL chunk in 0xC000-0xCFFF. Meaning and evidence are in sound-chunk.md.
#
# The item is never a file of its own; the extension below only names it for tools.
meta:
  id: sound_chunk
  title: Stunt Island sound item (type byte, then data)
  file-extension: sndchunk
  ks-version: 0.11
  endian: le
  bit-endian: le
doc: |
  A type byte, then `length - 1` bytes of data whose meaning the type gives.
  Meaning, the type-2 delta code and open questions are in `sound-chunk.md`.
seq:
  - id: kind
    type: u1
    enum: kind
    doc: How the data is coded, and which player path takes it.
  - id: data
    size-eos: true
    type:
      switch-on: kind
      cases:
        'kind::banked': banked
        'kind::pc_speaker': pc_speaker
    doc: |
      Type 0: unsigned 8-bit PCM, one byte per sample. Type 1: `banked`. Type 2: 4-bit delta
      codes, two per byte, high nibble first. Type 3: an XMIDI file (`xmidi.ksy`). Type 4:
      `pc_speaker`. Empty in a 1-byte stub of types 0, 2 and 3.
types:
  banked:
    doc: An index of sounds, then each sound's code runs and block list.
    seq:
      - id: num_sounds
        type: u2
        doc: The player asks for sound 0.
      - id: reserved
        type: u2
        doc: Not read by the player.
      - id: ofs_sounds
        type: u4
        repeat: expr
        repeat-expr: num_sounds
        doc: Each sound's block list, from the start of the data.
    instances:
      sounds:
        type: sound(_index)
        repeat: expr
        repeat-expr: num_sounds
  sound:
    doc: One sound's block list; the code runs its blocks point to are not parsed.
    params:
      - id: i
        type: s4
    instances:
      blocks:
        pos: _parent.ofs_sounds[i]
        type: block
        repeat: until
        repeat-until: _.is_last
  block:
    doc: One step of a sound.
    seq:
      - id: op
        type: b3
        enum: op
      - id: is_last
        type: b1
        doc: The sound ends after this block.
      - id: arg
        type: b4
        doc: Low 3 bits, the runs' coding (0, 3, 4 or 5); for `silence`, all 4 are the high bits of its length.
      - id: body
        type:
          switch-on: op
          cases:
            'op::silence': silence
            'op::play': run
            'op::stretch': repeated_run
            'op::repeat': repeated_run
            'op::repeat_gapped': repeated_run
            'op::skip': skip
  silence:
    doc: Samples of 0x80.
    seq:
      - id: low
        type: u1
    instances:
      num_samples:
        value: 4096 - ((_parent.arg << 8) | low)
  run:
    doc: Plays one code run once.
    seq:
      - id: ofs_codes
        type: b19
        doc: The run, from the start of the data.
      - id: unused
        type: b5
  repeated_run:
    doc: |
      Plays a series of runs, each step a whole or fractional number of times. A
      `repeat_gapped` block's gap descriptors follow it in the block stream and are not parsed.
    seq:
      - id: ofs_codes
        type: b19
        doc: The first run, from the start of the data.
      - id: runs_complement
        type: b5
      - id: plays_frac
        type: b2
      - id: plays_complement
        type: b3
      - id: last_frame
        type: b3
        doc: A stretch cycles its plays over frames 0 to this one.
    instances:
      num_runs:
        value: 32 - runs_complement
      plays_quarters:
        value: 4 * (8 - plays_complement) + plays_frac
        doc: Plays per step, in quarters.
  skip:
    doc: The player passes over this block.
    seq:
      - id: ignored
        type: u1
  pc_speaker:
    doc: Speaker edge times; empty in a 1-byte stub.
    seq:
      - id: intervals
        type: u1
        repeat: eos
        doc: |
          Nonzero: flip the speaker, then wait 16 times this many PIT ticks. Zero: wait
          4,096 ticks without a flip.
enums:
  kind:
    0: raw_pcm
    1: banked
    2: delta_pcm
    3: xmidi_music
    4: pc_speaker
  op:
    0: nop
    1: silence
    2: play
    3: stretch
    4: repeat
    5: repeat_gapped
    6: skip
    7: end
