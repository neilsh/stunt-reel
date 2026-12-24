# Executable structural layout of the XMIDI music in a type-3 sound item (the bytes after
# its 0x03 type byte). Meaning, the event stream and evidence are in xmidi.md.
#
# XMIDI's usual extension is .XMI, but the game's MUSIC1.XMI and MUSIC2.XMI are .RES files
# holding one XMIDI item per song, so this schema names its own extension to stay off them.
meta:
  id: xmidi
  title: Miles XMIDI music, as Stunt Island stores one song
  file-extension: xmid
  ks-version: 0.11
  endian: be
doc: |
  An IFF `FORM XDIR` naming the song count, then a `CAT XMID` of one `FORM XMID` per song.
  IFF lengths are big-endian; the counts inside `INFO` and `TIMB` are little-endian.
seq:
  - id: magic_dir
    contents: FORM
  - id: len_dir
    type: u4
  - id: dir
    type: xdir
    size: len_dir
  - id: pad_dir
    size: len_dir % 2
  - id: magic_cat
    contents: "CAT "
  - id: len_cat
    type: u4
  - id: cat
    type: xmid_cat
    size: len_cat
types:
  xdir:
    seq:
      - id: form_type
        contents: XDIR
      - id: magic_info
        contents: INFO
      - id: len_info
        type: u4
      - id: num_songs
        type: u2le
        doc: Songs in the `CAT`; 1 in every Stunt Island item.
  xmid_cat:
    seq:
      - id: cat_type
        contents: XMID
      - id: songs
        type: song_form
        repeat: eos
  song_form:
    seq:
      - id: magic_form
        contents: FORM
      - id: len_song
        type: u4
      - id: song
        type: song
        size: len_song
      - id: pad
        size: len_song % 2
  song:
    seq:
      - id: form_type
        contents: XMID
      - id: chunks
        type: chunk
        repeat: eos
  chunk:
    seq:
      - id: chunk_id
        type: str
        size: 4
        encoding: ASCII
      - id: len_body
        type: u4
      - id: body
        size: len_body
        type:
          switch-on: chunk_id
          cases:
            '"TIMB"': timb
      - id: pad
        size: len_body % 2
  timb:
    doc: The timbres the song uses, one (patch, bank) pair each.
    seq:
      - id: num_timbres
        type: u2le
      - id: timbres
        type: timbre
        repeat: expr
        repeat-expr: num_timbres
  timbre:
    seq:
      - id: patch
        type: u1
      - id: bank
        type: u1
