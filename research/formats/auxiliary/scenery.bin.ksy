# Executable structural layout of `SCENERY.BIN` (and `SQUISHED.BIN`, the same layout).
# Meaning is in scenery-bin.md.
#
# `SITools/SD.EXE`'s paged prop store: 64-byte blocks, block 0 a header, block 1
# the root object, every other block one object or one link record. Nothing in
# a block names its kind; the graph does (scenery-bin.md section 2.1), so each
# block offers both views.
meta:
  id: scenery_store
  title: Stunt Island scenery designer prop graph (`SCENERY.BIN`)
  file-extension: bin
  ks-version: 0.11
  endian: le
doc: |
  `SD.EXE`'s prop graph, saved block by block from its record caches.
  Meaning is in `scenery-bin.md`.
seq:
  - id: header
    size: 64
    doc: |
      Block 0. Creation writes 0xFF then zeros; what writes the shipped
      values is unknown.
  - id: blocks
    type: block
    size: 64
    repeat: eos
    doc: Blocks 1 onward; `blocks[0]` is block 1, the root object.
types:
  block:
    seq:
      - id: in_use
        type: u1
        doc: 0xFF, or 0 for a freed record.
    instances:
      as_object:
        pos: 0
        type: object_record
      as_link:
        pos: 0
        type: link_record
    doc: One 64-byte block; read the view its place in the graph gives it.
  cache_fields:
    seq:
      - id: in_use
        type: u1
      - id: flags
        type: u1
        doc: Object flags (1 on named objects); not written for a link.
      - id: block_number
        type: u2
        doc: The block's own number.
      - id: locked
        type: u1
        doc: Cache lock byte, saved with the record.
      - id: dirty
        type: u1
        doc: Cache dirty byte, saved with the record.
  object_record:
    seq:
      - id: cache
        type: cache_fields
      - id: first_link
        type: u2
        doc: Block of the first link in this object's list, 0 for none.
      - id: unknown_08
        type: u2
        repeat: expr
        repeat-expr: 3
        doc: Zeroed on creation; role unknown.
      - id: split_distance
        type: u2
        doc: Non-zero makes the object an `SP_1NODE`.
      - id: pass_stamp
        type: u2
      - id: emitted_offset
        type: u2
        doc: Output offset of the node already emitted this pass, 0 before.
      - id: unknown_14
        type: u1
      - id: unknown_15
        size: 8
      - id: name
        type: strz
        size: 9
        encoding: ASCII
        doc: Shape name, empty on a group.
      - id: unknown_26
        type: s2
        repeat: expr
        repeat-expr: 3
        doc: Zeroed on creation; position-like.
      - id: unknown_2c
        type: u2
      - id: shape_header_cache
        type: u2
        doc: Cached from the shape file's header; 0xFFFF until read.
    doc: A named shape or a group (`0x30` bytes).
  link_record:
    seq:
      - id: cache
        type: cache_fields
      - id: child
        type: u2
        doc: Block of the child object.
      - id: next
        type: u2
        doc: Block of the next link in the owner's list, 0 at the end.
      - id: x
        type: s2
      - id: y
        type: s2
      - id: z
        type: s2
        doc: The child's offset in DOS axes, as the tree's position nodes.
      - id: scratch
        type: u2
      - id: unknown_12
        type: u2
      - id: owner
        type: u2
        doc: Block of the object whose list holds this link.
    doc: Places a child object under its owner (`0x16` bytes).
