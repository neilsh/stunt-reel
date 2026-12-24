# Journal: what SD.EXE's SCENERY.BIN and SQUISHED.BIN encode

## 2026-12-02: reading SD.EXE's SCENERY.BIN and SQUISHED.BIN code

`[Established]` for what the code reads and writes; `[Supported Inference]` where marked.

- **Question**: what do `SITools/SCENERY.BIN` and `SQUISHED.BIN` encode, and does `PLAYONE.EXE` or `STUNT.EXE` read them (#1619)?
- **Method**:
  - On `local-windows`, read only: `SITools/SD.EXE` (210,846 bytes, MD5 `4de4edd7aaf223e9ecfeb42d06c5389b`) disassembled in 16-bit mode from load image `0xE984` to `0xEE68`, with every near caller in segment 0 found by scanning for `call rel16` targets.
    Load image = file offset − `0x600`; `CS` = 0 there, so IP = load-image offset; `DS` is DGROUP `0x163D` (DS offset = load image − `0x163D0`).
  - The two files: `SITools/SCENERY.BIN` 342,848 bytes, MD5 `c13b9122f8cae812802179426b00af43`; `SITools/SQUISHED.BIN` 342,272 bytes, MD5 `355996835b604cf4e6e268291e1b310a`.
    Both were walked from block 1 by the record layout the code gives (object `+6` first link, link `+8` next, link `+6` child).
  - The squish routine was re-implemented in Python and run on `SCENERY.BIN`, and its output compared block by block with `SQUISHED.BIN`.
  - 1,275 probes of 8 bytes each, from both files, were searched for in `MAP.BIN`, `REGIONS.BIN` and `ANCHORPT.DAT`.
    Link offsets and object `+0x0E` values were compared with the nodes of `Developer/FreeFlight/SIDATA/SCENERY.scn` (parsed by [`scenery.scn.ksy`](../../../research/formats/auxiliary/scenery.scn.ksy)).
  - In the cloud, `mise run unlzexe` unpacked `PLAYONE.EXE` (unpatched 200,524 bytes, patch 3 192,028 bytes), `STUNT.EXE` (unpatched 248,460 bytes, patch 3 244,684 bytes) and `MAKEONE.EXE` (201,884 bytes) from `$STUNT_DATA_ROOT/builds/`; each image and, on the laptop, every corpus `PLAYONE.EXE` and `STUNT.EXE` was searched case-insensitively for `scenery.bin`, `squished.bin`, `regions.bin`, `map.bin`, `anchorpt` and `squish`.
- **Result**:
  - **Strings.** DGROUP `0x37A0` `scenery.bin`, `0x37AC` `squished.bin`, `0x37B9` `Can't create scenery.bin`, `0x37D6` `regions.bin`.
    The issue's `0xE9B6`–`0xED28` range is the two file-name references; the module runs from `0xE984` (after a `retf` at `0xE983`) to `0xEE46`, and the `REGIONS.BIN` loader follows at `0xEE49`.
  - **DGROUP variables.** `0xCE04` block count (file size / 64, from `lseek` to the end at `0xE9C0`); `0xCE06` `SCENERY.BIN` handle; `0xCE08` `SQUISHED.BIN` handle; `0xCE0A` root object block, set to 1 at `0xE9AD`; `0x37D4` round-robin eviction index; `0xE964` a 64-byte block buffer; `0xCE0C` cache A, 100 slots of `0x30` bytes; `0xE0CC` cache B, 100 slots of `0x16` bytes.
  - **Routines** (load image, segment 0; callers are every near call found):

    | Offset | Routine | Callers |
    |---|---|---|
    | `0xE984` | Init: clear both caches, root = 1, open `SCENERY.BIN` read/write (`AX=3D02`), count = size / 64; if missing, create it, write a `0x30`-byte header (byte 0 = `0xFF`) as block 0 and make the root object (block 1); on failure print `Can't create scenery.bin` and exit 1 | `0x08C4` (startup, before `0xEE49` `REGIONS.BIN` and `0xB1EF` `MAP.BIN`) |
    | `0xEA37` | Close: flush, close | `0x09EC` (exit) |
    | `0xEA43` | Flush every dirty slot of both caches | `0xEA37`, `0xEA6C`, `0xECA8` |
    | `0xEA6C` | Sync: flush, close, reopen | `0x8F99`, `0x98AF`, `0xA4DE`, `0xA6F7`, `0xEE02` |
    | `0xEA83` | Allocate a block: append 64 zero bytes at `count × 64`, return the old count | `0xEACA`, `0xEBBB` |
    | `0xEACA` | New object: allocate, load into cache A, `+0 = 0xFF`, `+1 = 0`, dirty | `0x9F1C`, `0xA1F0`, `0xAD94` |
    | `0xEADF` | Free object: `+0 = 0`, dirty, unlock | none found |
    | `0xEAEB`, `0xEBD8` | Evict from cache A or B: an empty slot, else the round-robin slot with lock byte 0, written back first | `0xEB3D`, `0xEC2A` |
    | `0xEB3D` | Load object `AX`: cache hit on slot `+2`, else seek `AX × 64`, read `0x30` bytes, `+2 = AX`, clear lock and dirty | about 70 sites |
    | `0xEB88` | Write back an object slot if dirty: `0x30` bytes at `+2 × 64` | `0xEA43`, `0xEAEB` |
    | `0xEBBB` | New link: allocate, load into cache B, `+0 = 0xFF`, dirty | `0x9F2A`, `0xA1AD`, `0xA2A4`, `0xA373`, `0xAD9F`, `0xAFA5` |
    | `0xEBCC` | Free link | `0xA053`, `0xAF8E` |
    | `0xEC2A` | Load link `AX`: as `0xEB3D`, `0x16` bytes | about 75 sites |
    | `0xEC75` | Write back a link slot if dirty: `0x16` bytes at `+2 × 64` | `0xEA43`, `0xEBD8` |
    | `0xECA8` | Squish | `0x9B84` only, a `call 0xECA8; ret` stub beside the command handlers `0x9B88`, `0x9B92`, `0x9BA2` |
    | `0xEDBC`, `0xEDE2` | Mark an object, and a link, reachable | `0xECA8` and each other |
    | `0xEE02`, `0xEE17` | Reset pass: sync, then stamp every object reachable from the root with root `+0x10` + 1 | `0xD3C3` only, in the compile entry before `0xD329`/`0xD399` |

    The load sites sit in the editor (`0x91F7`–`0xB0D2`) and the compiler (`0xC952`–`0xCFC9`, `0xD5ED`, `0xD5F7`).
    `0xCE0A` is also read at `0x8F25`, `0x92AA`, `0x92D0`, `0x9347`, `0x9FD7`, `0xAE80`, `0xCFBA` and `0xD5E7`.
  - **Every DOS write** (`int 21h`, `AH=40h`) in the module: `0xE9E9` (`SCENERY.BIN`, `0x30` bytes from `DS:0xE964`, block 0, only on creation), `0xEAAF` (`SCENERY.BIN`, 64 zero bytes, block allocation), `0xEBA5` (`SCENERY.BIN`, `0x30` bytes from a cache-A slot), `0xEC92` (`SCENERY.BIN`, `0x16` bytes from a cache-B slot) and `0xED9A` (`SQUISHED.BIN`, 64 bytes from `DS:0xE964` per kept block).
    Reads (`AH=3Fh`): `0xEB6A` (`0x30` bytes), `0xEC57` (`0x16` bytes), `0xED37` (64 bytes per block, during the squish) and `0xEE57` (`0xC02` bytes of `REGIONS.BIN` into `DS:0xE9C2`).
    `SQUISHED.BIN` is only created (`AH=3Ch` at `0xED24`) and written; nothing opens it for reading.
  - **The squish** (`0xECA8`–`0xEDBB`): flush and empty both caches; allocate a table of 4 bytes per block (`0xF6C5`, freed by `0xF75D`); from the root, mark reachable objects `+1` and links `−1`, following object `+6` → link list through link `+8`, and link `+6` → child object; a link whose child is 0 stays unmarked.
    Marked blocks get new numbers 1, 2, … in file order.
    It writes block 0 unchanged, then each marked block with its block references renumbered (objects `+2`, `+6`; links `+2`, `+6`, `+8`, `+0x14`), and drops unmarked blocks; `SCENERY.BIN` is left as it was.
  - **Reset pass** (`0xEE17`): every reachable object whose `+0x10` differs from the new stamp gets `+0x10` = stamp, `+0x12` = 0, `+0x2E` = `0xFFFF`, and is marked dirty.
  - **The compiler's reads** (`0xC8D4`–`0xCFC9`, skimmed; the reads are `[Established]`, the roles `[Supported Inference]`):
    `0xCA3A` calls `0xD515`, which emits a position node, when a link's `+0x0A`, `+0x0C` or `+0x0E` is non-zero;
    `0xCA4B`–`0xCA8E` reuse the node already emitted when the object's `+0x12` is non-zero, else store the output offset there, so a shared object compiles to one shared subtree;
    `0xCA9B` emits node type 2 (`SP_1NODE`) when the object's `+0x0E` is non-zero, with `0xC8D4` supplying the extent;
    `0xC8D4` uses `+0x2E` as a cached value unless it is `0xFFFF`, else opens `<name>.bin` from `+0x1D` and reads 8 header bytes;
    `0xCE87` looks the `+0x1D` name up in the 254 slots of the `0x14FE` object table (`shapes\--------.bin`), giving shape id `0x0201 + (slot << 8)`, and adds a name it lacks to a free slot;
    `0xCAD9` and `0xCB31` use link `+0x10` and object `+0x10` as scratch;
    `0xCF5B`–`0xCFA5` adjust a link's `+0x0A`/`+0x0C`/`+0x0E` by the position of the object at its `+0x14`.
  - **`SCENERY.BIN`** walked from block 1: 5,357 blocks of 64 bytes; 1,713 objects (343 with `+1` = 1 and a name at `+0x1D`, 1,370 with `+1` = 0) and 3,636 links reachable; 7 blocks unreachable, of which blocks 5349, 5351 and 5353 have byte 0 = 0.
    Link `+0x14` names the object whose list holds it for 3,636 of the 3,637 list entries.
    445 objects have more than one incoming link (up to 120).
    Bytes `+0x30`–`+0x3F` are zero in every block except block 0.
  - **Block 0** of the shipped `SCENERY.BIN` does not start `0xFF` as creation writes it: it holds the words `0000 000C 0000 0000 FFFF FFFF`, then five pairs of a byte-sized value and a word, `(0x0D, 0x0400)`, `(0x0F, 0x0800)`, `(0x10, 0x0A00)`, `(0x0E, 0x0600)`, `(0x28, 0x0100)`.
    No write to block 0 other than the creation one was found in segment 0; segment `0x0F7F` was not searched.
  - **`SQUISHED.BIN`**: 5,348 blocks (block 0 and 5,347 kept).
    Re-running the squish on the current `SCENERY.BIN` keeps 5,349 blocks besides block 0, two more than `SQUISHED.BIN`'s 5,347; 3,636 of `SQUISHED.BIN`'s blocks are byte-identical with the re-squish's, and 5,302 match once `+5`, `+0x10`–`+0x13` and `+0x2E` are ignored, the bytes the cache and the reset pass rewrite.
    The root's pass stamp is `0x09DC` (2,524) in `SQUISHED.BIN` and `0x09E1` (2,529) in `SCENERY.BIN`.
  - **Matches with other files**: none of the 1,275 probes occurs in `MAP.BIN`, `REGIONS.BIN` or `ANCHORPT.DAT`.
    In `SCENERY.scn`, 1,703 of the 1,738 distinct non-zero link `(x, z)` pairs appear as `SP_POSXZ` `(x, z)` (485 of the 497 with `|x|` or `|z|` over 200), and all 43 link `(x, y, z)` with `y ≠ 0` appear as `SP_POS` nodes; the links cover 1,703 of the tree's 1,768 distinct `SP_POSXZ` pairs.
    64 of the 133 distinct object `+0x0E` values occur as an `SP_1NODE` split distance.
    No object name occurs in `SCENERY.scn`, which names shapes by id.
  - **Game images**: none of the six strings occurs, in any case, in the five unpacked images; the packed files are not a meaningful negative.
    `research/`, `docs/` and `work/` mention neither file outside `map.md`, `scenery.md` and `sd-exe/image.md`.
  - **Corpus sweep** (local-windows, `mise run verify-corpus` at `17093ed`): exit 0, `[scenery_store] 2/2 parsed`, the two being `SITools/SCENERY.BIN` and `SITools/OBJECTS/Dean/SCENERY.BIN` (MD5 `459e598efa57a9d8483b2ce5b5673644`).
    The same compiled schema read `SITools/SQUISHED.BIN` and `SITools/OBJECTS/Dean/SQUISHED.BIN` (MD5 `dc59f339e5af3ff06eb03c0be26efe4b`, 342,272 bytes, root stamp 2,526) to their ends, block 1 naming itself in each.
- **Verdict**: adopted.
  `SCENERY.BIN` is `SD.EXE`'s paged store of the prop graph: 64-byte blocks, block 0 a header, block 1 the root object, each other block a `0x30`-byte object or a `0x16`-byte link record saved straight from its cache slot (`[Established]`).
  `SQUISHED.BIN` is the output of the squish command: the reachable blocks, renumbered, written once and never read back (`[Established]`).
  It was made from an earlier `SCENERY.BIN`, about 5 compile passes before the shipped one (`[Supported Inference]`: the stamps differ by 5 and 5,302 of its 5,347 blocks match outside the rewritten bytes).
  The compiler turns the graph into the prop half of the scenery tree (link offsets → `SP_POS`/`SP_POSXZ`, object `+0x0E` → `SP_1NODE`, names → shape ids), while `MAP.BIN` under `REGIONS.BIN` gives the ground half (`[Supported Inference]`: the reads are `[Established]`, the node match is by value).
  No game executable names either file (`[Established]` for the string search; a name built at run time is not excluded).
- **Lives in**: [`scenery-bin.md`](../../../research/formats/auxiliary/scenery-bin.md), [`scenery.bin.ksy`](../../../research/formats/auxiliary/scenery.bin.ksy), [`map.md`](../../../research/formats/auxiliary/map.md) and [`sd-exe/image.md`](../../../research/sd-exe/image.md).
