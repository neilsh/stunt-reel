# Journal: what sets the SOD `complex1..3` detail flags (#1643)

## 2026-12-02: the SITools sources name the flags but not their encoding

- **Question**: what does `iftrue complex2` in `SITools/OBJECTS/Planes/SABRE.SOD` assemble to, and is there a compiled shape to pair it with?
- **Method**: a read-only search (on the owner's machine, not reproducible in a cloud session) of the owner's full `corpus/siarchive/SITools` (1,406 files, text and binary) for `complex`, `iftrue`, `iffalse`, `ifvis`, `ifend`, the build files and the docs; `SITools` is not in the cloud data root.
- **Result**: `complex` appears only in `SABRE.SOD` (13 lines): `iftrue complex2` gates the wing-detail vertex block before the `rej3d`, the tail lines and the wing panel lines, and `iftrue complex3` gates a `gosub planelogo` (the fuselage roundel); `complex1` appears nowhere.
  The only other `iftrue`/`iffalse` operands in `SITools` are `gouraudflag` and `shadowflag` (`CURTISS`, `FOKKER`, `HANGLIDE`, `MUSTANG`, `PITTS`, `PLANES`, `LANDON2`, `PARAGLID`), in the shape `iffalse shadowflag` … `iftrue gouraudflag` (Gouraud body) `ifnot` (flat body) `ifend` … `ifnot` (shadow body) `ifend`.
  Sections close with `ifend` whether opened by `iftrue`, `iffalse` or `ifvis`.
  No file defines `iftrue` or the flag names: the build template `OBJECTS/Planes/MAKESH.ASM` includes `\stunt\commands.asm`, `\stunt\sodmacs.sod` and `\stunt\strucs.asm`, none of which is in the archive, and `MAKESH.BAT` assembles with `optasm`, links with `tlink`, flattens with `exe2bin` and drops two bytes.
  No compiled copy of `SABRE.SOD` or of any other source that uses `iftrue` exists in `SITools` (the `SABRE*`, `CURTISS.BIN` and like files are the editor's own format); the `.SOD`-built `.BIN` files there (`EXP1`–`8`, `BULLET`, `SMOKE`, `TESTTEXT`) use no conditional.
  The docs (`EDITOR.DOC`, `DougTutorial.txt`, `Adrian_Subobjects.txt`, `subobj.txt`, `deannote.txt`, `shading.doc`) never mention complexity or `iftrue`.
- **Verdict**: control: the issue's first step, pairing a source with its compiled shape, cannot be done from the archive, so the encoding is sought from the binary instead.
- **Lives in**: [`sod.md`](../../../research/formats/sod.md) section 4, Q-SOD-05.

## 2026-12-02: five engine flag bytes follow the facing-flag table

- **Question**: does any `PLAYONE` code keep a detail flag a display list can test?
- **Method**: `mise run re-tool -- disasm 0x0000 0xD510` of the unpatched image and `0x0000 0xD000` of the shorter Patch #3 image (`builds/patch3/PLAYONE.EXE`), searched for memory operands in `work:0x7C68..0x806F` and the bank `work:0x810E..0x812F`; `mise run re-tool -- vm-handler` and the dispatch table for every handler that moves `SI` by a stream word (`add si, [es:si]`); the work-segment bytes of both images at `0x8060..0x806F`, at `fc49d38`.
- **Result**: `0x0DFF`, `0x0E05` and `0x0E0B` (Patch #3 `0x0F13`, `0x0F19`, `0x0F1F`) write `0xFF` to `work:0x8068`, `0x8069` and `0x806A`, in the startup run that loads `game.var` (`0x0DBB`) and before the film dialog; `0x0E14` (`0x0F28`) then ANDs `work:0x806B` with `GAME.VAR` byte 3 (`DS:0x713`, Patch #3 `DS:0x78F`).
  No other instruction in either image names `0x8068`, `0x8069` or `0x806A` (the `call 0:8069h` at `0xBF76` is a code address).
  `0x806B` is the Gouraud byte the `GVPOLY`, `GVPOLY16`, `0x333` and `0x33C` handlers test, and `0x806C` the shadow-draw byte ([`actor-shadow.md`](../../../research/playone-exe/actor-shadow.md#2-shadow-mode-work0x806c)).
  Both images hold 0 at `work:0x8060..0x806C`.
  The facing-flag readers (`SORTON` `0x9198`, the two-flag line handler `0x967F`/`0x9687`, `BVIS` `0x9BB7`, `IFVIS` `0x9BD0`) read `[bx + 0x7C68]` with `BX` the stream's flag operand, so a flag operand of `0x400`, `0x401` or `0x402` reads `work:0x8068`, `0x8069` or `0x806A`, `0x403` the Gouraud byte and `0x404` the shadow byte; only the three `REJ` handlers write through `0x7C68`.
  The handlers that skip stream bytes by a stream word are `GOTO` (`0x9742`), `GOSUB` (`0x974A`), `BVIS`, `IFVIS`, `BZLT`, `BVLT` (`0x9C15`) and `BVGT` (`0x9C2F`), and `0x30F` (`0xAA5D`), which skips unconditionally; `BVLT` and `BVGT` read the bank `work:0x810E + operand`, whose only writers are `0x1D96` (operands `0x10`..`0x14`, `0x18`, `0x1A`) and `0x1D69` (`0x16`), so operands `0x00`..`0x0E` hold the image's 0 for the whole run.
- **Verdict**: control: `work:0x8068..0x806C` are five flag bytes in the order `complex1`, `complex2`, `complex3`, `gouraudflag`, `shadowflag` would take, two of them with the established meaning of their names, and the only way a stream reads the first three is a facing-flag operand `0x400..0x402`.
  That `iftrue complexN` assembles to `IFVIS 0x3FF + N` is `[Hypothesis]`: the macro is lost and no compiled shape that uses it was found.
- **Lives in**: [`sod.md`](../../../research/formats/sod.md) Q-SOD-05, [`memory-map-vm.md`](../../../research/playone-exe/memory-map-vm.md) § 3, [`sod-vm-facing.md`](../../../research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis).

## 2026-12-02: no corpus shape tests a flag at 0x400 or above

- **Question**: does any stock or corpus shape carry a runtime `complex` test?
- **Method**: `mise run sod-census` and `mise run sod-census -- --rot` (both `BVGT` arms walked) on the cloud data root's corpus (31 archives), with a temporary print, not committed, of each `IFVIS`/`BVIS` flag operand and whether the walk's `REJ` had set it, of each `BVGT`'s operands, and of each opcode census mode stepped over; a raw scan of the `SUPERSET.ALL` chunks for `IFVIS`/`BVIS` words followed by an operand `0x3F0..0x410`, and of every file under the corpus for the bytes `7A 01 0n 04` and `83 01 0n 04`, `n` 0 to 4.
- **Result**: on the cloud data root's 31 archives (fewer than the laptop corpus behind the counts in `sod-vm-facing.md` and Q-SOD-08), 2,417 unique models (2,473 in the `--rot` audit), 2,403 clean to `RETURN` and 14 stopping only at `TAP` without anchors.
  The `--rot` walk gates 52,009 sections, every one on a flag its shape's `REJ` had set; the largest flag operand is `0x029C`.
  `BVGT` reads operands `0x12` and `0x18` only, and neither walk steps over an unimplemented opcode, so no walked path reaches `BVLT`.
  Neither raw scan finds a hit.
- **Verdict**: control: on these archives no `IFVIS` or `BVIS` tests a `complex` flag byte at run time (`SORTON`, the two-flag line handler and `REJ` operands not checked), so `vm.rs` has no branch to choose there; the corpus beyond the cloud data root (community films in `siarchive`) is checked in the next entry.
- **Lives in**: [`sod.md`](../../../research/formats/sod.md) Q-SOD-05.

## 2026-12-02: nor does any file in the owner's whole corpus

- **Question**: do the community films and packages outside the cloud data root hold a shape that tests `0x400..0x404`?
- **Method**: a read-only byte scan on the owner's machine of every file under the data root's `corpus/` (4,051 files and 683,967,887 bytes, the 198 members of `.zip` archives included; `.lzh`, `.arj` and `.rar` archives skipped) for `7A 01 0n 04` and `83 01 0n 04`, `n` 0 to 4.
- **Result**: 17 hits, 11 at an even offset, all in `.FLM` films (`CNTRSTRK`, `MAMMOTH2`, `TYLER`, `SOLDIER`), each after an `FF` byte and before `11` or `13`, inside the film's own records; none in a `.ALL`, `.RES`, `.BIN` or executable.
- **Verdict**: control: a `.FLM` holds no shape bytecode, so these are coincidences, and no shape in the corpus tests a `complex`, Gouraud or shadow flag byte through `IFVIS` or `BVIS` (`[Bounded Observation]`: `.lzh`, `.arj` and `.rar` archives not opened).
- **Lives in**: [`sod.md`](../../../research/formats/sod.md) Q-SOD-05.

## 2026-12-02: the three bytes read 0xFF through two reference films

- **Question**: what do `work:0x8068..0x806A` hold while a reference film plays?
- **Method**: plan [`detail-flags.toml`](../../../tools/dosbox-x/plans/detail-flags.toml) on Patch #3 (the references' build) with each reference capture's `.ALL`, `BOMB.FLM` and `CTRY.FLM`, DOSBox-X 2026.10.01 built in the cloud, at `fc49d386`: the bank writer's `ret` (`0x1DD4`, where `ES` is the work segment, `0x1CE3` in both runs) reads `work:0x8060..0x806F` three times from ticks 20, 700 and 1000, and a watch on the three bytes (linear `0x24E98`) runs from the film dialog to tick 1100.
  Raw: [`raw/bomb-detail-flags.jsonl`](raw/bomb-detail-flags.jsonl), [`raw/ctry-detail-flags.jsonl`](raw/ctry-detail-flags.jsonl).
- **Result**: at all 18 stops (`BOMB` ticks 52 to 1015, `CTRY` 52 to 1022) `work:0x8068..0x806B` are `FF FF FF FF` and `0x806C` is 0.
  The watch counts no hit: each run's 11 stops are ones the filter attributes to no write into the bytes, 2 at arming (tick 51) and 9 right after the break probes' hits (Patch #3 image `0x1EEC`..`0x1EF3`), whose cause was not established.
  A watch sees only a changing write ([`debugger-plans.md`](../../../research/playone-exe/debugger-plans.md) § 3), so a rewrite of `0xFF` would not show.
- **Verdict**: control: during playback `complex1..3`, read as these bytes, are set, and so is the Gouraud byte `0x806B`.
  `[Bounded Observation]`: two films, one emulator, ticks up to 1100.
- **Lives in**: [`sod.md`](../../../research/formats/sod.md) Q-SOD-05, [`memory-map-vm.md`](../../../research/playone-exe/memory-map-vm.md) § 3.
