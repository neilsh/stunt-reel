---
summary: "`.RES` archive ([FMT-RES-HEADER]): RS magic, `res_index` and `item_count` bytes, u32 offset table; prop archives carry a name table, scenery archives do not; compound keys and the index catalog."
sidebar_label: ".RES container format"
---
# Technical Reference Specification: Stunt Island `.RES` Container Format

## 1. Overview & File Identification

The `.RES` file format is the foundational static resource container for *Stunt Island*.
The game engine relies on `.RES` packages located in the `res\` directory (`DS:05DB` in `PLAYONE.EXE`) to store all primary game assets: 3D geometry display lists (`.SOD`), 2D software bitmaps and sprites (`.SPR`), frame animations (`.ANM`), sound stage dialogue recordings (`DIALOG.RES`), UI definitions (`GAME.RES`), and world scenery models (`SCENERY1.RES`–`SCENERY6.RES`).

### Key File Attributes

| Attribute | Specification | Evidentiary Tier | Authoritative Citation |
| :--- | :--- | :---: | :--- |
| **File Extension** | `.RES` (DOS 8.3 uppercase, e.g., `ACTORS.RES`, `PLANES.RES`, `SCENERY1.RES`) | `[Established]` | `research/playone-exe/startup.md` |
| **Magic Signature** | 2-byte ASCII: `b"RS"` (`0x52, 0x53`) at byte offset `0x0000` | `[Established]` | `RIPRES.C:74`, `SIResFile.cpp:44`, `crates/stunt-core/src/vfs/res.rs:28` |
| **Byte Endianness** | Little-Endian (all 16-bit word and 32-bit dword integers) | `[Established]` | `RIPRES.C:78-82`, `sires.cpp:52` |
| **Engine Role** | Static archive container providing $O(1)$ direct indexed access to geometry, sprites, and dialogue assets without runtime disk seeks or string hashing | `[Established]` | `research/playone-exe/startup.md`, `indices.txt` |
| **Paired Contract** | `Seam 1: VfsArchive` (`crates/stunt-core/src/contracts/vfs.rs`) | `[Established]` | `# [FMT-RES-HEADER]`, `docs/ARCHITECTURE.md` |

**Governing invariants:** [`[I7]`](../../docs/SPEC.md#i7-asset-isolation--small-pure-rust-core-dependencies), [`[I8]`](../../docs/SPEC.md#i8-dos-83-uppercase-path-normalization).
**Contract and code:** [`contracts/vfs.rs`](../../crates/stunt-core/src/contracts/vfs.rs), [`vfs/res.rs`](../../crates/stunt-core/src/vfs/res.rs), tests in [`crates/stunt-core/tests/`](../../crates/stunt-core/tests/).
**Fixtures:** `synthetic_minimal.res` (77 bytes), laid out in [`tests/fixtures/README.md`](../../tests/fixtures/README.md).

---

## 2. Header & Memory Layout

Cross-corpus analysis of all 20 authentic retail `.RES` archives in `corpus/siarchive/` demonstrates that the physical on-disk file begins with an **8-byte binary header**, immediately followed by a contiguous array of 32-bit little-endian file offsets.

### 2.1 On-Disk Physical Header & Offset Table Layout (`# [FMT-RES-HEADER]`)

The executable byte layout for this section is [`res.ksy`](res.ksy).
It declares the `b"RS"` (`0x52, 0x53`) magic, the archive slot index `res_index` at byte `0x0002`, the directory entry count `item_count` at byte `0x0003`, the little-endian `ofs[0]` at `0x0004`, the remaining offset table entries, and one raw `segments` region per directory entry.
The schema is the single source for field widths, offsets, byte order, and the offset-count calculation; the profile, evidence, and parser-policy discussion remains below.

Byte `0x0002` is `res_index` and byte `0x0003` is `item_count`; the 20 corpus archives satisfy `item_count == (ofs_data / 4) - 2`, and every retail archive's `res_index` matches its slot in §3.3.
Bytes `0x0002`–`0x0003` are still read by `parse_res` as a single little-endian 16-bit word and ignored, because the Rust parser derives its counts from the offset table.

#### Payload Slicing Rules
1. In archives with an ASCII Name Table (Prop archives):
   - The Name Table is located between $\text{offsets}[0]$ and $\text{offsets}[1]$ (`data[ofs[0]..ofs[1]]`).
   - The total number of resource payloads is $N_{\text{payloads}} = N - 2 = (\text{ofs}[0]/4) - 3$.
   - Payload $i$ (for $i \in [0, N_{\text{payloads}}-1]$) begins at $\text{offsets}[i+1]$ and ends at $\text{offsets}[i+2]$.
2. In archives without an ASCII Name Table (Scenery archives):
   - $\text{offsets}[0]$ points directly to the first raw payload (`.SOD` bytecode).
   - Payload $i$ begins at $\text{offsets}[i]$ and ends at $\text{offsets}[i+1]$.
3. Strict Monotonicity: The offset sequence must be strictly non-decreasing:
   $$\text{offsets}[i+1] \ge \text{offsets}[i] \quad \forall i \in [0, N-2]$$
   An offset satisfying $\text{offsets}[i+1] < \text{offsets}[i]$ indicates corruption or negative entry sizes, causing the parser to abort with `VfsError::InvalidOffsetTable`.

### 2.2 On-Disk 8-Byte Header vs. Real-Mode 16-Byte Memory Descriptor

A long-standing debate in the Stunt Island developer community concerned whether `.RES` containers feature an 8-byte or a 16-byte header:

- **On-Disk Reality (`[Established]`):** Every physical file on the retail floppy and CD-ROM distributions begins with the 8-byte structure (`b"RS"`, `res_index: u8` at byte `0x0002` and `item_count: u8` at byte `0x0003`, `ofs[0]: u32` at byte 4).
  Corpus measurement confirms the historical reading on both bytes; `parse_res` still ignores them because the parser derives its counts from the offset table.
  There is no 16-byte file header on disk.
- **In-Memory DOS Descriptor (`[Hypothesis]` / `[Supported Inference]`):** In MS-DOS 16-bit real-mode conventional memory (`DGROUP`), `PLAYONE.EXE` maintains an internal table of loaded resource containers.
  Each active `.RES` handle is managed by a 16-byte Memory Control Block (MCB) descriptor structure:
  ```c
  struct DosResDescriptor {
      uint16_t dos_file_handle;     // +0x00: Active DOS file handle (INT 21h)
      uint8_t  res_index;           // +0x02: Resource Category ID (0..255)
      uint8_t  flags;               // +0x03: Bitflags (0x01=Locked, 0x02=Purgeable)
      uint16_t ofs_table_seg;       // +0x04: Segment address of cached offset array
      uint16_t ofs_table_off;       // +0x06: Offset address of cached offset array
      uint32_t linear_cache_base;   // +0x08: 32-bit linear address of EMS/XMS buffer
      uint16_t entry_count;         // +0x0C: Total items in archive
      uint16_t lru_counter;         // +0x0E: LRU cache eviction tick counter
  };
  ```
  This 16-byte descriptor was preserved in early community analysis notes by researchers who inspected runtime memory dumps rather than the static files on disk.

---

## 3. Data Structures & Opcode Table

### 3.1 Name Table Layout: Prop Archives vs. Scenery Archives

The engine distinguishes two primary `.RES` operational profiles based on the Resource Category Index `res_index`:

```
                    +-----------------------------+
                    | Check res_index (Byte 0x02) |
                    +--------------+--------------+
                                   |
                  +----------------+----------------+
                  |                                 |
         res_index > 0x0F                  res_index <= 0x0F
         (idBase > 0x0F00)                 (idBase <= 0x0F00)
                  |                                 |
                  v                                 v
        [ PROP RESOURCE ARCHIVE ]         [ SCENERY RESOURCE ARCHIVE ]
        ofs[0]..ofs[1] = ASCII Strings    ofs[0] points directly to SOD
        String 0 = Category Menu Title    No ASCII string table on disk
        String N = name of region N          Synthetic names: 0000.BIN..
```

#### 1. Prop Resource Archives (`res_index > 0x0F` / `idBase > 0x0F00`)

`SCENES.RES` (`0x90`) is an exception: it carries no name table (§ 3.7), nor do `FASTSPR.RES`, `SPRITES.RES` and `ANIMS.RES` (§ 3.3).
- **Containers:** `ACTORS.RES` (`0x3B`), `LETTERS.RES` (`0x3C`), `MARKERS.RES` (`0x3D`), `MILITARY.RES` (`0x3E`), `MISCELLA.RES` (`0x3F`), `STRUCTUR.RES` (`0x40`), `VEHICLES.RES` (`0x41`), `PLANES.RES` (`0x7F`).
- **Name Slice (`data[ofs[0]..ofs[1]]`):** Contains a packed list of null-terminated (`0x00`) ASCII strings.
- **String 0 (Category Title):** The human-readable group name displayed at the top of the Set Designer menu (e.g., `"Mammals and Plants"`, `"Military Equipment"`, `"Vehicles"`, `"Planes"`; every title is in [`shape-groups.md` § 2.1](shape-groups.md#21-the-archive-in-the-ids-high-byte)).
- **Strings $1 \dots N_{\text{items}}$:** The human-readable catalog names for each individual 3D prop (e.g., `"Bad Guy"`, `"Boom Mike"`, `"Fokker Dr.I"`, `"Control Tower"`, `"Cactus #1"`).
- **Which string names which region:** string $N$ names region $N$, where the regions are the slices between consecutive offsets and the name table is region 0, so shape id `(res_index << 8) | item` is region `item - 1` and is named by string `item - 1`.
  On the unpatched retail `RES` files each named prop archive has one more string than payloads (the regions after the table), which is what string $N$ naming region $N$ predicts: `ACTORS.RES` has 68 regions, 67 payloads and 68 strings, `STRUCTUR.RES` 153, 152 and 153, `LETTERS.RES` 180, 179 and 180, `MARKERS.RES` 98, 97 and 98, `MILITARY.RES` 87, 86 and 87, `MISCELLA.RES` 83, 82 and 83, `PRODTOOL.RES` 164, 163 and 164, `VEHICLES.RES` 116, 115 and 116.
  `PLANES.RES` is the exception, with 111 regions, 110 payloads and 56 strings, so regions 56 and up have no string.
  Those 55 unnamed items, `0x7F39`..`0x7F6F`, are cockpit scripts, item `m + 0x37` for model `m` ([`cockpit-scripts.md`](../stunt-exe/cockpit-scripts.md)).
  String 3 of `PLANES.RES` is `Fokker DR.1`, and `INTRO.FLM`'s shape `0x7F04` (item 4, region 3) draws as a triplane.
  `parse_res` names payload $i$ (region $i + 1$) with string $i + 1$, skipping the category title at string 0; a label reads the table through `res_names` (`crates/stunt-core/src/vfs/res.rs`).
  `[Bounded Observation]`: the counts of nine archives and one shape on one retail build.
  _Source: [Diagnostic labels](../../work/2026-11/1193_diagnostic-labels/journal.md#2026-11-28-which-string-names-which-prop-region)._

  `[Bounded Observation]` In the retail `PLANES.RES` (`0x7F`), compared by eye in top and side `stuntreel shape-views` renders (#1914), each named real aircraft from `0x7F02` ("F86 Sabre") to `0x7F35` ("Shuttle on 747") matches its string's type: wing count, engine count and layout, tail.
  `0x7F2D` ("Sopwith Triplane") reads as a biplane from the side; its front view shows three wings (#3199).
  Red Hawk `0x7F0C` has the outlines of the BAe Hawk `0x7F16` in the front and top views, in red (#3199).
  Fictional or generic names (Red Hawk `0x7F0C`, Duck `0x7F0E`, Pterodactyl `0x7F31`, Silver Falcon `0x7F32`, Jenny 1 to 3 `0x7F36`..`0x7F38`) cannot be checked this way.
  `data/open/packs/stunt-gen/plane.toml` labels its open models by these names.
  _Source: [Red Hawk and Sopwith Triplane, by eye](../../work/2026-12/3199_open-plane-shapes/journal.md#2026-12-23-red-hawk-and-sopwith-triplane-by-eye)._
- **String Table Termination:** The string table ends with an extra null byte (`0x00\0x00`) or is bounded by `ofs[1]`.

#### 2. Scenery Resource Archives (`res_index <= 0x0F` / `idBase <= 0x0F00`)
- **Containers:** `SCENERY1.RES` (`0x02`) through `SCENERY6.RES` (`0x07`), and `GAME.RES` (`0x01`), whose region 0 is also a shape (§ 3.3).
- **Absence of Names:** Scenery models are never selected through the interactive Set Designer GUI.
  They are placed automatically across the island landscape by `MAP.BIN` using global scenery object IDs.
  `[Supported Inference]` The community SODParse headers (`Developer/SODParse/Fragment/scenery1.h` to `scenery6.h`) name every item by its full id (`res_index << 8 | item`), one name per id up to `item_count` ([`stock-shapes.md` § 3](stock-shapes.md#3-the-top-40)).
- **Data Layout:** The ASCII string table is omitted.
  The first offset $\text{ofs}[0]$ points directly to the first raw `.SOD` geometry model (starting with the 2-byte magic word `0x000C`).
- **Parser Fallback:** When a parser encounters a scenery file, it detects that `data[ofs[0]..ofs[1]]` starts with `0x000C` (or contains non-ASCII graphics bytes) and automatically generates synthetic 8.3 entry names: `0000.BIN`, `0001.BIN`, etc.

### 3.2 Direct 16-Bit Compound Key Resource Addressing

*Stunt Island* does not use string hashing, linear filename scans, or B-trees at runtime to resolve assets.
Instead, it employs **direct 16-bit compound keys**:

$$\text{Resource ID} = (\text{res\_index} \ll 8) \mid \text{item\_index}$$

```
 15                  8   7                   0
+-----------------------+---------------------+
|   res_index (8-bit)   |  item_index (8-bit) |
+-----------------------+---------------------+
    Archive Slot (0..255)   Payload Index (0..N)
```

When `PLAYONE.EXE`, a `.FLM` choreography stream, or a `.SET` scenery file references an entity:
1. **High Byte (`Resource ID >> 8`):** Indexes directly into the engine's global loaded `.RES` package table (slots $0 \dots 255$).
2. **Low Byte (`Resource ID & 0xFF`):** Indexes directly into that container's cached 32-bit offset array.
3. **Execution Cost:** Memory lookup is $O(1)$ arithmetic without hash collisions or string comparisons.

### 3.3 Master Resource Index Enumeration Table

The catalog of `.RES` indices, recovered from `SITools/ResMaker/indices.txt` and checked against the retail CD-ROM file set.
The last column follows the § 3.1 rule; for `GAME.RES` it is `[Bounded Observation]`: region 0 of the retail and Patch #3 copies begins with the SOD magic `0x000C`, not a name.
`SCENES.RES` is the exception to that rule: its region 0 is 4 bytes (`1a 00 de 00`), not a name table (§ 3.7).
_Source: [GAME.RES has no name table](../../work/2026-11/472_research-contradictions/journal.md#2026-11-13-gameres-has-no-name-table)._
The last column's titles for the nine shape archives, and the absence of a name table in `FASTSPR.RES`, `SPRITES.RES` and `ANIMS.RES`, are `[Bounded Observation]` on the retail `RES\` (all three have an index above `0x0F`, so they break § 3.1's rule); `indices.txt` itself gives file names only, so the *Contents* column has no source in it.
_Source: [archive title strings](../../work/2026-12/2902_shape-groups/journal.md#2026-12-21-archive-title-strings-and-where-each-scenery-archive-is-placed)._

| Index (Dec) | Index (Hex) | Archive Filename | Contents & Engine Role | String Table Present? |
| :---: | :---: | :--- | :--- | :---: |
| **1** | `0x01` | `GAME.RES` | Core UI dialog strings, fonts, menus, and system bitmaps (per `indices.txt`, unchecked; its item `0x0D` is a shape) | No (`ofs[0]` direct to SOD) |
| **2** | `0x02` | `SCENERY1.RES` | Island scenery models; the sector reading once here has no source ([`shape-groups.md`](shape-groups.md#ruled-out)) | No (`ofs[0]` direct to SOD) |
| **3** | `0x03` | `SCENERY2.RES` | Island scenery models; the sector reading once here has no source ([`shape-groups.md`](shape-groups.md#ruled-out)) | No (`ofs[0]` direct to SOD) |
| **4** | `0x04` | `SCENERY3.RES` | Island scenery models; the sector reading once here has no source ([`shape-groups.md`](shape-groups.md#ruled-out)) | No (`ofs[0]` direct to SOD) |
| **5** | `0x05` | `SCENERY4.RES` | Island scenery models; the sector reading once here has no source ([`shape-groups.md`](shape-groups.md#ruled-out)) | No (`ofs[0]` direct to SOD) |
| **6** | `0x06` | `SCENERY5.RES` | Island scenery models; the sector reading once here has no source ([`shape-groups.md`](shape-groups.md#ruled-out)) | No (`ofs[0]` direct to SOD) |
| **7** | `0x07` | `SCENERY6.RES` | Island scenery models; the sector reading once here has no source ([`shape-groups.md`](shape-groups.md#ruled-out)) | No (`ofs[0]` direct to SOD) |
| **31** | `0x1F` | `FASTSPR.RES` | Software rasterizer fast 2D sprites and blit masks | No |
| **58** | `0x3A` | `PRODTOOL.RES` | Production tools: film slates, camera tripods, light stands | Yes (`"Production Tools"`) |
| **59** | `0x3B` | `ACTORS.RES` | Animated character props: humans, animals, trees, plants | Yes (`"Mammals and Plants"`) |
| **60** | `0x3C` | `LETTERS.RES` | 3D alphabet characters, digits, and roadside signage | Yes (`"Letters and Numbers"`) |
| **61** | `0x3D` | `MARKERS.RES` | Runway pylons, target markers, navigation buoys, cones | Yes (`"Markers and Signs"`) |
| **62** | `0x3E` | `MILITARY.RES` | Military equipment: tanks, artillery, missiles, radar | Yes (`"Military Equipment"`) |
| **63** | `0x3F` | `MISCELLA.RES` | Clutter props: barrels, furniture, crates, ladders, tools | Yes (`"Miscellaneous"`) |
| **64** | `0x40` | `STRUCTUR.RES` | Architecture: hangars, bridges, skyscrapers, warehouses | Yes (`"Structures"`) |
| **65** | `0x41` | `VEHICLES.RES` | Vehicles: cars, trucks, trains, speedboats, ground tugs | Yes (`"Vehicles"`) |
| **127** | `0x7F` | `PLANES.RES` | Primary flyable aircraft models (Curtiss Jenny, F-86, etc.) | Yes (`"Planes"`) |
| **128** | `0x80` | `SPRITES.RES` | Particle effects: explosions, bullet hits, fire, smoke | No |
| **129** | `0x81` | `ANIMS.RES` | Pre-rendered cinematics and UI transition animations | No |
| **144** | `0x90` | `SCENES.RES` | The 32 contest scenes: briefing text and a `.SET` each (§ 3.7) | No |
| **191** | `0xBF` | `DIALOG.RES` | Sound stage dialogue audio clips (8-bit PCM) | Yes |

### 3.4 Compression Flags & Payload Encodings

- **Container-Level Compression (`[Established]`):** All 20 authentic `.RES` archives in the reference corpus store **raw uncompressed entries** (`was_compressed = false`).
  Dave Palmowski documented in `RESMaker 1.0`:
  > *"‘compressed’ is quoted because technically, in a RES file, nothing is compressed any further than it already is. Everything is just kinda clumped."*
- **Payload-Specific Encodings:** While `.RES` acts as an uncompressed packfile, payloads embedded within it utilize internal compression or bytecode schemes:
  - `.SOD`: Procedural bytecode display lists (self-contained VM execution streams).
  - `.SPR`: Run-Length Encoded (RLE) 8-bit paletted scanlines with transparency keying (`0x00`).
  - Sound items: a type byte, then raw or 4-bit delta-coded PCM, XMIDI music or PC-speaker data ([`sound-chunk.md`](audio/sound-chunk.md)); the files that hold them are listed in [`sound-files.md`](audio/sound-files.md).

### 3.5 Name Normalization Policy (`[I8]`)

System invariant `[I8]` mandates that all virtual filesystem keys are normalized to uppercase ASCII 8.3 filenames:
- When extracting names from the internal Name Table, leading and trailing whitespace is stripped.
- All ASCII characters are converted via `.to_ascii_uppercase()`.
- If an entry name is empty or contains non-ASCII characters, the parser deterministically generates an uppercase 4-digit hexadecimal identifier: `format!("{:04X}.BIN", entry_index)`.
- Lookups in `VfsArchive` are strictly case-insensitive: querying `"fokker.sod"`, `"FOKKER.SOD"`, or `"Fokker.Sod"` accesses the exact same underlying byte payload.

---

### 3.6 Developer File Names of Byte-Identical Regions

`[Established]` for each match below: the region's bytes and the `.BIN` file's bytes have the same SHA-256, over the retail archives in `corpus/stuntisl/RES/` and every `.BIN` under `SITools/OBJECTS/Planes/`, subfolders included.
_Source: [Retail shapes match SITools developer files byte for byte](../../work/2026-12/1667_retail-shape-names/journal.md#2026-12-02-retail-shapes-match-sitools-developer-files-byte-for-byte)._

- **Developer file name**: the name the SITools archive gives the developer's compiled `.BIN` file.
  It is not the game's name, which `PLANES.RES` holds in its name table (§ 3.1); `GAME.RES` has no name table, so its rows carry no game name.
- **Shape id**: `(res_index << 8) | (region + 1)` (§ 3.2), with the region numbered as in § 3.1.
- **Coverage**: 67 regions in all, 51 in `PLANES.RES` (regions 1 to 55, except 14, 28, 34 and 47) and 16 of the 17 `GAME.RES` regions; region #16 (74 bytes) matches no `.BIN`.
  Eight of the `PLANES.RES` files sit in `ANDYPLN/`.
  Three `GAME.RES` regions also appear in another archive, listed under *Also in*.

| Shape id | Archive | Region | Game name | Developer file name | Bytes | Also in |
|---|---|---:|---|---|---:|---|
| `0x0101` | GAME.RES | #0 | — | `BULLET.BIN` | 48 | — |
| `0x0102` | GAME.RES | #1 | — | `BOMB1.BIN` | 2,054 | — |
| `0x0103` | GAME.RES | #2 | — | `AIM-7.BIN` | 2,426 | MILITARY.RES #1 |
| `0x0104` | GAME.RES | #3 | — | `CAMERA1.BIN` | 3,408 | PRODTOOL.RES #37 |
| `0x0105` | GAME.RES | #4 | — | `EXP1.BIN` | 58 | — |
| `0x0106` | GAME.RES | #5 | — | `EXP2.BIN` | 58 | — |
| `0x0107` | GAME.RES | #6 | — | `EXP3.BIN` | 58 | — |
| `0x0108` | GAME.RES | #7 | — | `EXP4.BIN` | 58 | — |
| `0x0109` | GAME.RES | #8 | — | `EXP5.BIN` | 58 | — |
| `0x010A` | GAME.RES | #9 | — | `EXP6.BIN` | 58 | — |
| `0x010B` | GAME.RES | #10 | — | `EXP7.BIN` | 58 | — |
| `0x010C` | GAME.RES | #11 | — | `EXP8.BIN` | 58 | — |
| `0x010D` | GAME.RES | #12 | — | `SMOKE.BIN` | 288 | PRODTOOL.RES #127 |
| `0x010E` | GAME.RES | #13 | — | `EGG.BIN` | 3,122 | — |
| `0x010F` | GAME.RES | #14 | — | `EGGSPLT1.BIN` | 964 | — |
| `0x0110` | GAME.RES | #15 | — | `EGGSPLT2.BIN` | 964 | — |
| `0x7F02` | PLANES.RES | #1 | F86 Sabre | `ANDYPLN/SABRE7.BIN` | 6,688 | — |
| `0x7F03` | PLANES.RES | #2 | Hang Glider | `ANDYPLN/HANGLIDE.BIN` | 6,656 | — |
| `0x7F04` | PLANES.RES | #3 | Fokker DR.1 | `ANDYPLN/FOKKERM.BIN` | 12,566 | — |
| `0x7F05` | PLANES.RES | #4 | Pitts Special | `ANDYPLN/PITTSC.BIN` | 9,328 | — |
| `0x7F06` | PLANES.RES | #5 | P51D Mustang | `ANDYPLN/P51W.BIN` | 9,390 | — |
| `0x7F07` | PLANES.RES | #6 | Curtis June Bug | `ANDYPLN/CURTISSH.BIN` | 14,356 | — |
| `0x7F08` | PLANES.RES | #7 | Paraglider | `ANDYPLN/PARAFOIL.BIN` | 8,358 | — |
| `0x7F09` | PLANES.RES | #8 | F16C Falcon | `F16X.BIN` | 7,710 | — |
| `0x7F0A` | PLANES.RES | #9 | F/A18 Hornet | `F18WGEAR.BIN` | 8,474 | — |
| `0x7F0B` | PLANES.RES | #10 | Mirage 2000 | `MIRAGEG.BIN` | 9,478 | — |
| `0x7F0C` | PLANES.RES | #11 | Red Hawk | `RDARROW.BIN` | 8,136 | — |
| `0x7F0D` | PLANES.RES | #12 | MiG 25 Foxbat | `MIG25WGE.BIN` | 7,610 | — |
| `0x7F0E` | PLANES.RES | #13 | Duck | `FLYDUCK.BIN` | 2,770 | — |
| `0x7F10` | PLANES.RES | #15 | A6E Intruder | `A6WGEAR.BIN` | 10,252 | — |
| `0x7F11` | PLANES.RES | #16 | Cessna 172 | `CSNA172G.BIN` | 10,412 | — |
| `0x7F12` | PLANES.RES | #17 | Learjet 60 | `LRJETG.BIN` | 10,582 | — |
| `0x7F13` | PLANES.RES | #18 | Mitsubishi Zero | `ZEROG.BIN` | 12,724 | — |
| `0x7F14` | PLANES.RES | #19 | Messer. BF109G | `BF109X.BIN` | 14,122 | — |
| `0x7F15` | PLANES.RES | #20 | P38 Lightning | `P38STAR.BIN` | 22,126 | — |
| `0x7F16` | PLANES.RES | #21 | Hawk | `HAWKG.BIN` | 8,164 | — |
| `0x7F17` | PLANES.RES | #22 | F15C Eagle | `F15WGEAR.BIN` | 7,198 | — |
| `0x7F18` | PLANES.RES | #23 | Bristol Bulldog | `BRISTOL.BIN` | 11,868 | — |
| `0x7F19` | PLANES.RES | #24 | Sopwith Camel | `SOPWITH.BIN` | 8,428 | — |
| `0x7F1A` | PLANES.RES | #25 | F4U Corsair | `CRSRGX.BIN` | 16,588 | — |
| `0x7F1B` | PLANES.RES | #26 | Spitfire | `SFIRE.BIN` | 14,362 | — |
| `0x7F1C` | PLANES.RES | #27 | B2 Stealth Bomber | `B2WGEAR.BIN` | 6,216 | — |
| `0x7F1E` | PLANES.RES | #29 | MiG 29 Fulcrum | `MIG29WGE.BIN` | 7,718 | — |
| `0x7F1F` | PLANES.RES | #30 | SR71 Blackbird | `SR71GX.BIN` | 10,532 | — |
| `0x7F20` | PLANES.RES | #31 | Douglas DC10 | `DC10WGEA.BIN` | 15,054 | — |
| `0x7F21` | PLANES.RES | #32 | Boeing 727 | `727XGEAR.BIN` | 12,504 | — |
| `0x7F22` | PLANES.RES | #33 | Boeing 737 | `737WGEAR.BIN` | 13,888 | — |
| `0x7F24` | PLANES.RES | #35 | Piper Cherokee | `PIPER3.BIN` | 8,594 | — |
| `0x7F25` | PLANES.RES | #36 | Messer. BF110 | `BF110FIN.BIN` | 18,534 | — |
| `0x7F26` | PLANES.RES | #37 | Junkers 87D Stuka | `STUKAG.BIN` | 12,378 | — |
| `0x7F27` | PLANES.RES | #38 | V-35 Bonanza | `BONANZ2.BIN` | 10,532 | — |
| `0x7F28` | PLANES.RES | #39 | Lockheed Tr1 | `U2X.BIN` | 10,470 | — |
| `0x7F29` | PLANES.RES | #40 | Lockheed U2 | `TR1X.BIN` | 7,918 | — |
| `0x7F2A` | PLANES.RES | #41 | Curtis Jenny | `JENNY.BIN` | 7,666 | — |
| `0x7F2B` | PLANES.RES | #42 | F4E Phantom | `F4_WGEAR.BIN` | 8,542 | — |
| `0x7F2C` | PLANES.RES | #43 | Tupolev 142 Bear | `BEAR.BIN` | 21,448 | — |
| `0x7F2D` | PLANES.RES | #44 | Sopwith Triplane | `SOPTRI.BIN` | 10,136 | — |
| `0x7F2E` | PLANES.RES | #45 | MiG 15 Midget | `MIG15GX.BIN` | 8,168 | — |
| `0x7F2F` | PLANES.RES | #46 | Junkers JU88A | `JU88G2.BIN` | 19,358 | — |
| `0x7F31` | PLANES.RES | #48 | Pterodactyl | `PTDCTYL3.BIN` | 3,908 | — |
| `0x7F32` | PLANES.RES | #49 | Silver Falcon | `F16X2.BIN` | 7,710 | — |
| `0x7F33` | PLANES.RES | #50 | Military P51 | `ANDYPLN/P51K.BIN` | 9,382 | — |
| `0x7F34` | PLANES.RES | #51 | Space Shuttle | `SHUTTLE2.BIN` | 6,412 | — |
| `0x7F35` | PLANES.RES | #52 | Shuttle on 747 | `747WSHUT.BIN` | 23,074 | — |
| `0x7F36` | PLANES.RES | #53 | Jenny 1 | `JEN_1.BIN` | 8,110 | — |
| `0x7F37` | PLANES.RES | #54 | Jenny 2 | `JEN_2.BIN` | 7,604 | — |
| `0x7F38` | PLANES.RES | #55 | Jenny 3 | `JEN_3.BIN` | 7,528 | — |

### 3.7 The Contest Scenes in `SCENES.RES`

The 32 contest sets of the printed handbook (p.82, quoted in [#1799](https://github.com/neilsh/stunt-reel/issues/1799)) are the 32 entries of `RES/SCENES.RES` (`res_index` `0x90`), and each one's `.SET` is byte-identical to its `SETS\` replica; `CTRY`, `LAND`, `PLANES` and `TOD` are the replicas with no scene.
The byte identity is measured; that these entries are the contest sets rests on their count, their `Scene N` titles and the handbook, since no `STUNT.EXE` reader of `SCENES.RES` was traced. `[Supported Inference]`
An entry is a byte 0–3 whose meaning is open, the NUL-separated text `Scene N: <title>` and its briefing ended by `00 00`, the `.SET`, and a trailing `0xFF`; the archive's region 0 is 4 bytes, not a name table.
`test_corpus_contest_scenes_are_the_replicas` in [`set_codec_test.rs`](../../crates/stunt-core/tests/it/set_codec_test.rs) checks every entry against the replicas.
_Source: [2026-12-05: the contest scenes in SCENES.RES](../../work/2026-12/1799_contest-sets/journal.md#2026-12-05-the-contest-scenes-in-scenesres)._

---

## 4. Open Questions & Analysis Backlog

The following backlog documents unresolved questions and their empirical status:

| ID | Topic / Investigation Area | Current Evidence & Finding | Evidentiary Tier | Recommended Handling in Engine |
| :--- | :--- | :--- | :---: | :--- |
| **Q-RES-01** | 16-byte header vs. 8-byte header discrepancy | All 20 corpus archives have 8-byte headers on disk. A 16-byte descriptor existed in real-mode `DGROUP` memory. | `[Established]` (disk) / `[Hypothesis]` (memory) | On-disk parsers mandate 8-byte header; memory descriptor documented in `research/playone-exe/memory-map.md`. |
| **Q-RES-02** | Scenery `.RES` name table omission | Scenery packages (`res_index <= 0x0F`) omit the string table; `ofs[0]` points directly to `.SOD` bytecode. | `[Established]` | Implement automatic heuristic: if string slice begins with `0x000C`, synthesize names `0000.BIN..`. |
| **Q-RES-03** | Third-party compression flags | Retail floppy/CD-ROM archives contain zero compressed entries. Community tools occasionally hinted at LZSS compression flags. | `[Bounded Observation]` | Flag `was_compressed` remains `false`. Hook LZSS decoder if modded compressed archives are encountered. |
| **Q-RES-04** | Dynamic memory caching & LRU eviction | Real-mode `PLAYONE.EXE` cached `.RES` offset tables in conventional RAM while streaming payloads on demand. | `[Supported Inference]` | Modern engine loads archive tables fully into memory; zero disk thrashing. |
| **Q-RES-05** | European CD-ROM multilingual string tables | French/German releases may include localized prop display strings in `GAME.RES` or `ACTORS.RES`. | `[Bounded Observation]` | Ensure UTF-8 / CP437 decoding handles extended Latin characters gracefully without panic. |
| **Q-RES-06** | Kaitai `_index` in `pos:`/`size:` | Slicing regions with `repeat: expr` and `offsets[_index + 1]` compiles under KSC 0.11, but the generated Python raises `UnboundLocalError` for the loop variable on every corpus `.RES`. | `[Bounded Observation]` | [`res.ksy`](res.ksy) passes `_index` into a parameterised `segment(i)` type; do not rewrite it into the failed form. |
| **Q-RES-07** | Dynamic scenery swapping | Whether `SCENERY1.RES`-`SCENERY6.RES` load during flight by player position or are staged from the `.SET` scene configuration. | `[Hypothesis]` | Load the set's scenery archives up front. |
| **Q-RES-08** | `SCENES.RES` leading byte | Each contest scene (§ 3.7) starts with a byte 0–3 (7, 7, 7 and 11 scenes); no `STUNT.EXE` reader was traced. | `[Bounded Observation]` | Keep the byte; a difficulty or prize tier would fit. |

---

## 5. Attribution & Provenance

Documentation of the `.RES` container format draws on decades of dedicated community research:

### 5.1 Community Researchers & Tool Authors

- **Adrian Stephens**: Original Assembly Line Engine Developer; designed the memory clump layout and 16-bit resource ID addressing architecture for the 8086/80286 DOS engine.
- **Chris Phillips**: Author of `SODParse` (`ripres.c`, `DECODE.C`, `SOD.H`), `SIRes` (`SIResFile.cpp`, `Sod.h`), and `FreeFlight` (`sires.cpp`).
  Decoded the 8-byte header, offset table slicing, and string table extraction logic.
- **Dave Palmowski**: Author of `RESMaker 1.0` (August 15, 2000).
  Compiled `indices.txt`, documented index categories 0–255, and proved that `.RES` files store uncompressed asset clumps.
- **Doug Armknecht**: Curator of the Stunt Island Community Developer Archive (`corpus/siarchive/`, February 2026).
  Preserved original source files, utilities, and documentation.
- **Neil Halelamien**: Author of `.SET` scenery format research (2004); documented 16-bit compound keys `(res_index << 8) | item_index` in `Stunt_Island_SET_fileformat_notes.txt`.
- **Ángel Eduardo**: Author of Stunt Island Extractor (2004–2005); analyzed binary models, prop clumps, and subobject hierarchies.
- **Alberto Marnetto**: Author of the `SI-8x` patch (2024), which raises the renderer's level-of-detail distance threshold eightfold by replacing the `mul` by the detail word with `mov dx, ax; shl dx, 3`, described in [*Tweaking Stunt Island*](https://marnetto.net/2024/11/20/tweaking-stunt-island).
  It doesn't involve `.RES` resources; the same check in `PLAYONE.EXE` is traced in [`lod.md`](../playone-exe/lod.md).

### 5.2 Primary Reference Paths in `corpus/siarchive/`

- `Developer/SODParse/ripres.c` (Chris Phillips' original C extraction tool)
- `Developer/SIRes/SIResFile.cpp` (C++ resource archive reader)
- `Developer/FreeFlight/src/sires.cpp` (OpenGL flight simulator `.RES` ingest)
- `SITools/ResMaker/indices.txt` (Authoritative master resource index table)
- `SITools/ResMaker/readme.txt` (Dave Palmowski's technical notes on clump storage)
- `Developer/Notes_SETFile/Stunt_Island_SET_fileformat_notes.txt` (Neil Halelamien's 16-bit key analysis)

---
