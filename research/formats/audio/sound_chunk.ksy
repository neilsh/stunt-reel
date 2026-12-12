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
    doc: |
      Type 0: unsigned 8-bit PCM, one byte per sample. Type 2: 4-bit delta codes, two per
      byte, high nibble first. Type 3: an XMIDI file (`xmidi.ksy`). Types 1 and 4: not
      decoded. Empty in a 1-byte stub.
enums:
  kind:
    0: raw_pcm
    1: banked
    2: delta_pcm
    3: xmidi_music
    4: pc_speaker
