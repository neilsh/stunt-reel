# Journal

## 2026-12-02: retail shapes match SITools developer files byte for byte

`[Established]` for every byte comparison below, measured 2026-12-02 in a cloud session on the fetched `corpus-stuntisl` and `corpus-sitools` archives (`mise run cloud-session-start`, data root `/home/user/stunt-reel.data`).

**Method.**
- Each retail `.RES` in `corpus/stuntisl/RES/` (21 archives) is sliced into regions by its offset table: region `r` is the bytes from `ofs[r]` to `ofs[r+1]`, where `ofs[0]` is the word at byte 4 and the table has `ofs[0] / 4 - 1` entries.
  The last table entry is an end-of-file sentinel, not the start of a region, so `GAME.RES` (`item_count` 17) has regions 0 to 16.
- Each `.BIN` under `corpus/siarchive/SITools/OBJECTS/Planes/`, subfolders included (110 files), is compared by SHA-256 with every region of every retail archive.
- A `PLANES.RES` region's game name is line `r` of its name table (region 0 holds the title `Planes`).
  Each match checked out against the name: `ANDYPLN/SABRE7.BIN` is region 1, `F86 Sabre`; `JENNY.BIN` is region 41, `Curtis Jenny`.
- Shape id is `(res_index << 8) | (region + 1)`.

**Counts.**
- 110 `.BIN` files: 86 top level, 24 in subfolders (`ANDYPLN/` 10, `JOHNPLN/` 10, `TESS/` 4).
- 67 files match a region: 51 `PLANES.RES` (8 in `ANDYPLN/`) and 16 `GAME.RES`.
  Each file matches one region, except `AIM-7.BIN`, `CAMERA1.BIN` and `SMOKE.BIN` (below), and no region matches two files.
- `PLANES.RES` regions matched: 1 to 55 except 14, 28, 34 and 47.
- `GAME.RES` regions matched: 0 to 15. Region 16 (74 bytes) matches no `.BIN`.
- Three `GAME.RES` files also match another archive: `AIM-7.BIN` (`MILITARY.RES` #1), `CAMERA1.BIN` (`PRODTOOL.RES` #37), `SMOKE.BIN` (`PRODTOOL.RES` #127).
- 43 `.BIN` files (27 top level, 16 in subfolders) match no region in any of the 79 `.RES` files under the data root. Among the 27 top-level files are `JEN_AD.BIN` to `JEN_RH.BIN`, `COPTER.BIN`, `CURTISS.BIN` and `FOKKERG.BIN`.
  No retail region equals them byte for byte; the test compares whole regions only, so it does not rule out a sub-region or edited copy.

**Palette files.**
- `SITools/PALETTE.LBM` is an ILBM with a 768-byte `CMAP` (256 entries).
  Its `CMAP` has 729 channel values with the low two bits set, so an 8-bit equality test fails.
- At the 6-bit DAC level, `(value >> 2) << 2`, all 256 entries equal `tests/fixtures/mode13h_palette.json`, the golden that `palette_matches_shared_golden` pins `MODE_13H_PALETTE` to.
- `SITools/NIGHT.LBM` and `SITools/PALETTE.LBM` have the same SHA-256 (`46bd3b8def4b55fbe39a739fd626cbbdbc6a364eaf66300ec5918000129c6696`).

**Where the findings went.** The shape table is [`res.md` § 3.6](../../../research/formats/res.md#36-developer-file-names-of-byte-identical-regions).
The palette finding is in [`palette-and-shading.md` § 2.1](../../../research/formats/concepts/palette-and-shading.md#21-the-master-palette-chunks-all-archive-container).
The night-palette ruling-out is in [`col3-2-studio.md`](../../../research/parity/film-scenes/col3-2-studio.md#ruled-out).
