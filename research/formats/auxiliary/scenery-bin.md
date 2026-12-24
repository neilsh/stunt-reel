---
summary: "`SCENERY.BIN`, `SD.EXE`'s paged store of the prop graph (64-byte blocks of object and link records), and `SQUISHED.BIN`, its compacted copy; the source of the scenery tree's prop half."
sidebar_label: "SCENERY.BIN prop graph"
---
# Specification: `SCENERY.BIN` and `SQUISHED.BIN`, the `SD.EXE` Prop Graph

## 1. Overview & File Identification

`SCENERY.BIN` is the working database of `SITools/SD.EXE`, the developers' scenery compiler ([`sd-exe/image.md`](../../sd-exe/image.md)).
It holds the island's props as a graph: **objects**, which are a named shape or a group, and **links**, each joining an object to a child object at an `(x, y, z)` offset.
`SD.EXE` keeps the file open for its whole run and pages records in and out of two caches, so the file is its memory saved block by block.
`SQUISHED.BIN` is the same graph compacted by a squish command: only the records reachable from the root, renumbered.

`[Established]` from `SD.EXE`'s code at load image `0xE984`–`0xEE46`, read 2026-12-02:

- `SD.EXE` opens `SCENERY.BIN` for reading and writing at startup (`0xE984`, called from `0x08C4`), creating it when missing, and closes it at exit (`0xEA37`, from `0x09EC`).
- It creates and writes `SQUISHED.BIN` in one routine (`0xECA8`) and never opens it to read.

The compiler reads the graph to emit the **prop half** of the scenery tree, while the ground half comes from [`MAP.BIN`](map.md) under `REGIONS.BIN` (map.md section 3.2): `[Supported Inference]`, since the compiler's reads are code (section 3) and the match with the tree is by value.

```mermaid
flowchart LR
    SB["SCENERY.BIN"] <-->|"page in / write back"| SD["SD.EXE"]
    SD -->|"squish"| SQ["SQUISHED.BIN"]
    M["MAP.BIN + REGIONS.BIN"] --> SD
    SD --> LA["landscape.asm"]
    LA --> G["PLAYONE.EXE / STUNT.EXE images"]
```

- **File names:** `SCENERY.BIN`, `SQUISHED.BIN`, in `SD.EXE`'s working directory.
- **Magic bytes:** none.
  Each file is a whole number of 64-byte blocks.
- **Byte order:** little-endian words.
- **Copies:** two each, in `corpus/siarchive/SITools/` (342,848 and 342,272 bytes) and `SITools/OBJECTS/Dean/`, a different `SCENERY.BIN` (MD5 `459e598e…`) and `SQUISHED.BIN`; `mise run verify-corpus` parses both `SCENERY.BIN` copies, and the same schema parses both `SQUISHED.BIN` copies to their end.
- **Not in the game** (`[Established]` for the search, 2026-12-02): no unpacked `PLAYONE.EXE`, `STUNT.EXE` or `MAKEONE.EXE` image names either file, so the game reads them only through the tree compiled into it ([`scenery.md`](scenery.md)).
  A name built at run time is not excluded.

**Governing invariants:** [`[I1]`](../../../docs/SPEC.md#i1-metric-right-handed-coordinates-attribute-preserving-vertex-welding--anglefov-normalization) (the link offsets are DOS axes, as the tree's) and [`[I7]`](../../../docs/SPEC.md#i7-asset-isolation--small-pure-rust-core-dependencies) (the files are read from the corpus, never committed).
**Code:** none reads the files; the synthetic fixture is `synthetic_scenery.bin` ([`tests/fixtures/README.md`](../../../tests/fixtures/README.md)).

_Source: [2026-12-02: reading SD.EXE's SCENERY.BIN and SQUISHED.BIN code](../../../work/2026-12/1619_sd-scenery-bin/journal.md#2026-12-02-reading-sdexes-scenerybin-and-squishedbin-code)._

---

## 2. Header & Memory Layout

The byte layout is [`scenery.bin.ksy`](scenery.bin.ksy).

### 2.1 Blocks

`[Established]`, `SD.EXE` code:

- The file is an array of 64-byte blocks addressed by number; block *n* starts at `64 × n`.
  No count is stored: `SD.EXE` takes it as the file size / 64 (`0xE9C0`).
- **Block 0** is a header.
  Creating the file writes `0x30` bytes with byte 0 = `0xFF` (`0xE9E9`); the shipped `SCENERY.BIN` holds other values there, and what writes them is `[Unknown]` (section 4.2).
- **Block 1** is the root object (`DS:0xCE0A` = 1, `0xE9AD`).
- Every other block holds one object (`0x30` bytes) or one link (`0x16` bytes), followed by zeros to 64.
  A new block is appended as 64 zero bytes (`0xEA83`).
- Nothing in a block says which kind it is: the graph does, since an object's `+0x06` and a link's `+0x08` name links, and a link's `+0x06` names an object.

### 2.2 Fields Saved from the Cache

A record is written straight from its cache slot (`0xEB88`, `0xEC75`), so the first six bytes of both kinds are cache state as well as file fields:

| Offset | Size | Meaning |
| :--- | :--- | :--- |
| `+0x00` | u8 | In use: `0xFF`, or 0 for a freed record |
| `+0x01` | u8 | Object: flags, 1 on the 343 named objects of `SCENERY.BIN`; link: not written by `SD.EXE`'s link routines |
| `+0x02` | u16 | The block's own number |
| `+0x04` | u8 | Cache lock: a locked slot is not evicted |
| `+0x05` | u8 | Cache dirty flag |

The loaders (`0xEB3D`, `0xEC2A`) overwrite `+0x02`, `+0x04` and `+0x05` after reading, so their file values carry no meaning on load.

---

## 3. Data Structures & Opcode Table

The counts in this section are for the `SITools/` copies; the Dean copies were only parsed.

### 3.1 Object Record (`0x30` bytes)

| Offset | Size | Meaning | Tier |
| :--- | :--- | :--- | :--- |
| `+0x06` | u16 | First link of this object's list, 0 for none | `[Established]` |
| `+0x08`, `+0x0A`, `+0x0C` | u16 × 3 | Zeroed on creation; role unknown | `[Unknown]` |
| `+0x0E` | u16 | When non-zero, the object compiles to an `SP_1NODE` (`0xCA9B`); 64 of its 133 distinct values occur as an `SP_1NODE` split distance in `SCENERY.scn` | `[Supported Inference]` |
| `+0x10` | u16 | Compile pass stamp, set by the reset pass (`0xEE17`) | `[Established]` |
| `+0x12` | u16 | Output offset of the node already emitted, so an object shared by several links compiles once (`0xCA4B`–`0xCA8E`); 0 before the pass | `[Supported Inference]` |
| `+0x14` | u8 | Zeroed on creation | `[Unknown]` |
| `+0x15` | 8 bytes | Role unknown | `[Unknown]` |
| `+0x1D` | 9 bytes | Shape name, up to 8 characters and a NUL; looked up in `SD.EXE`'s `shapes\--------.bin` table to give shape id `0x0201 + (slot << 8)` (`0xCE87`) | `[Supported Inference]` |
| `+0x26`, `+0x28`, `+0x2A` | i16 × 3 | Zeroed on creation; position-like | `[Hypothesis]` |
| `+0x2C` | u16 | Role unknown | `[Unknown]` |
| `+0x2E` | u16 | Value cached from the shape file's 8-byte header, `0xFFFF` until read (`0xC8D4`); `0xFFFF` is set by the reset pass (`0xEE17`) | `[Supported Inference]` |

No record holds a shape id.
The id comes from the slot the name takes in the table: the lookup scans 254 slots, the shipped image's table holds only the placeholder `shapes\--------.bin` ([`image.md`](../../sd-exe/image.md) section 3 counts 255), and a name missing from the table takes a free slot.
So the ids depend on the order the compiler meets the names, and the file checks a shape-id mapping (such as `SODParse`'s header names) only if that order is replayed (`[Supported Inference]`).

### 3.2 Link Record (`0x16` bytes)

| Offset | Size | Meaning | Tier |
| :--- | :--- | :--- | :--- |
| `+0x06` | u16 | Child object; a link with 0 here is dropped by the squish | `[Established]` |
| `+0x08` | u16 | Next link in the owner's list, 0 at the end | `[Established]` |
| `+0x0A`, `+0x0C`, `+0x0E` | i16 × 3 | The child's `(x, y, z)` offset, emitted as a position node when any is non-zero (`0xCA3A` → `0xD515`) | `[Supported Inference]` |
| `+0x10` | u16 | Compiler scratch (`0xCAD9`) | `[Supported Inference]` |
| `+0x12` | u16 | `[Unknown]` | `[Unknown]` |
| `+0x14` | u16 | A block reference (the squish renumbers it); names the object whose list holds the link for 3,636 of the 3,637 list entries | `[Bounded Observation]` |

The offsets match the tree: 1,703 of `SCENERY.BIN`'s 1,738 distinct non-zero link `(x, z)` pairs are `SP_POSXZ` nodes of `SCENERY.scn`, and all 43 distinct link `(x, y, z)` with `y ≠ 0` are `SP_POS` nodes.

### 3.3 The Graph

Walking `SCENERY.BIN` from block 1 reaches 1,713 objects and 3,636 links; 7 blocks are unreachable (`[Established]`, the walk).
445 objects have more than one incoming link, up to 120, so a group such as a building block is placed many times: the graph is one of instanced groups, and the compiler emits each shared object once (section 3.1, `+0x12`).

### 3.4 `SQUISHED.BIN`

The squish (`0xECA8`, `[Established]`):

1. Flushes and empties both caches.
2. Marks every object and link reachable from the root, skipping links whose child is 0.
3. Numbers the marked blocks 1, 2, … in file order.
4. Writes block 0 unchanged, then each marked block with its block references renumbered (object `+0x02`, `+0x06`; link `+0x02`, `+0x06`, `+0x08`, `+0x14`), and drops the rest.

`SCENERY.BIN` is left as it was, so `SQUISHED.BIN` has the same layout with no free or unreachable blocks.
The shipped `SQUISHED.BIN` was squished from an earlier `SCENERY.BIN`, about five compile passes before the shipped one (`[Supported Inference]`: its root stamp is 2,524 against 2,529, and 5,302 of its 5,347 blocks match a re-squish of `SCENERY.BIN` outside the bytes the cache and the reset pass rewrite).

_Source: [2026-12-02: reading SD.EXE's SCENERY.BIN and SQUISHED.BIN code](../../../work/2026-12/1619_sd-scenery-bin/journal.md#2026-12-02-reading-sdexes-scenerybin-and-squishedbin-code)._

---

## 4. Open Questions & Analysis Backlog

### 4.1 Ruled out

- **Either file as the compiled scenery tree** (2026-11-06): no 32-byte probe of the tree occurs in either file ([`scenery.md`](scenery.md) section 4.1); they hold the source graph the tree's props are compiled from (`[Supported Inference]`, section 1).
- **`SQUISHED.BIN` as a packed form of `SCENERY.BIN`**, or as a file `SD.EXE` reads back (2026-12-02): it is a renumbered subset of the same blocks, and nothing opens it to read (`[Established]`, [journal](../../../work/2026-12/1619_sd-scenery-bin/journal.md#2026-12-02-reading-sdexes-scenerybin-and-squishedbin-code)).
- **Bytes shared with `MAP.BIN`, `REGIONS.BIN` or `ANCHORPT.DAT`** (2026-12-02): none of 1,275 probes of 8 bytes occurs in them (`[Established]` for the probes, [journal](../../../work/2026-12/1619_sd-scenery-bin/journal.md#2026-12-02-reading-sdexes-scenerybin-and-squishedbin-code)).

### 4.2 Open questions

1. **The roles of object `+0x08`–`+0x0C`, `+0x14` and `+0x26`–`+0x2A`, and link `+0x12`.**
   Reading the rest of the compiler (`0xC8D4`–`0xCFC9`, and `0xD515`) should settle them.
2. **What writes the shipped header block.**
   Its values match no write in segment 0; segment `0x0F7F` is unsearched.
3. **Which shape id each name received.**
   Replaying the compiler's slot assignment over the graph would give it, and with it a check of `SODParse`'s id-keyed header names.
4. **Whether the prop half of `SCENERY.scn` rebuilds from `SCENERY.BIN`**, alongside map.md section 4.2 question 1 for the ground half.

---

## 5. Attribution & Provenance

- **Dave Palmowski (1999–2004):** the `SITools` collection that carries `SD.EXE`, `SCENERY.BIN` and `SQUISHED.BIN` (`corpus/siarchive/SITools/`).
- **Stunt Reel contributors (2026):** the record layouts and the squish from `SD.EXE`'s code, the graph walk, and the match with `SCENERY.scn`.
