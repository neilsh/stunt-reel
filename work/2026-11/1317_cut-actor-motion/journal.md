# Journal: #1317 a camera cut holds every actor still

## 2026-11-29: the slot interpolation reads no view

**Question**: does any part of `PLAYONE.EXE`'s per-frame slot pass, the interpolation `0x3E6C` or the code that sets its fraction `DS:0x22E0` read the view (`view_obj` or the view slot pointer `DS:0x22DE`), so that a camera cut could hold the other slots?

**Method**: at `d79dae34`, static, on `corpus/stuntisl/PLAYONE.EXE`: `mise run re-tool -- xref 0x22DE`, `xref 0x48A2` (the snapshot `view_obj`, `0x4888 + 0x1A`), `xref 0x4764` (the live `view_obj`, `0x474A + 0x1A`) and `xref 0x22E0`; `mise run re-tool -- disasm 0x136F 0x1470`, `disasm 0x3E63 0x3F20`, `disasm 0x3A72 0x3B00` and `disasm 0x3B00 0x3BF0`.

**Result**:

* `0x22DE` has two references: the write at `0x1206` (`mov [22DEh],si`, the slot pointer `[bx+si+2Eh]` of the view) and the scene walk's compare at `0x1E26`, which skips the call `0x1A90` for the view slot.
* `0x48A2` has one, the snapshot copy's write at `0x39DE` (`mov [48A2h],ax` from `[4764h]`), and `0x4764` one, that same read at `0x39DB`.
* `0x22E0` has ten: the read at `0x1381` in `0x136F` (the lerp of the 16 film variables, `+0xBE` and `+0xDE` into `+0x7E`), the four in `0x3E6C` (`0x3E76`, `0x3F03`, `0x3F07`, `0x3F0D`), and five writes: `0x3AE0` (0, after a slice ends at `0x3AD1..0x3AE3`), `0x3AF7` (the slice fraction, DX:AX = (`[bx+0Eh]`-`[bx+16h]`):`[bx+10h]` (`0x3A88`, `0x3AE9`) divided by the slice length `[bx+18h]` (`0x3AF4`), at `0x3AE4..0x3AFB`), `0x3B66` (`0xFFFF`) and `0x3BA5` (0), the two around the zero-length-slice calls of `0x136F` (`0x3B2C..0x3BC0`), and `0x3BE7` (`0xFFFF`, the film's end).
* `0x136F` reads the struct in `SI` at `+0x0E`, `+0x12`, `+0x1E`, `+0x24`, `+0x2E` onwards, `+0x7E`, `+0xBE` and `+0xDE`, never `+0x1A`; `0x1423` reads only the slot; `0x3E63..0x3F16` reads only the slot in `DI`, its start and end records (`+0x32`, `+0x34`) and `0x22E0`.
  The film step `0x3A72..0x3BED` reads the slice state in `BX` at `+0x02`, `+0x06`, `+0x0E`, `+0x10`, `+0x14`, `+0x16` and `+0x18`, never `+0x1A`; its one call that reads `view_obj` is the snapshot copy `0x39AE` (at `0x3B71`, reading `[4764h]` at `0x39DB`), and each of the five writers of `0x22E0` stores a constant or DX:AX = (`[bx+0Eh]`-`[bx+16h]`):`[bx+10h]` over `[bx+18h]`.
* `0x1423` jumps to `0x3E63` only when the slot's byte `+0` has bit 7 set (`0x1438`), and `0x3E63` returns unless `+1 & 0x38` is nonzero; each channel is gated by its own flag (`0x08`, `0x10`, `0x20`).

**Verdict**: adopted as a finding: a cut holds no slot; each slot `0x1423` passes to `0x3E63` interpolates across a slice, on the channels its flags name, by one fraction that depends on no view (`[Established]`, static).
Which slot `PLAYONE` takes as the camera during a cut slice, the snapshot `view_obj` (`0x39DE`) against the slice boundary, stays unread.

**Lives in**: [`timeline-and-ticks.md` § 3.2](../../../research/formats/concepts/timeline-and-ticks.md#32-director-cut-suppression) and the `memory-map-main.md` row for `CS:0x3E6C`.

## 2026-11-29: actors interpolate through a cut slice

**Question**: on the reference films, does interpolating each actor's pose across a cut slice by the raw fraction, as `0x3E6C` does (previous entry), while the camera holds the cut-from pose, score as well as holding every actor?

**Method**: track `evidence`, image offset `0x3E6C` (the fraction `0x22E0` set at `0x3AF7`).
A temporary switch `DBG_CUT_ACTORS` in `interpolate_trajectory`: `0` is today's behaviour (every channel uses the cut-suppressed `eff_alpha`), `1` gives each actor's position, rotation, joints, `shape_id`, `state_mask` and `casts_shadow` the raw `alpha_clamped`, and keeps `eff_alpha` for the camera, the `view` flag and one-sided membership.
Target frames, INTRO's montage, which cuts almost every slice ([`film-segments.md`](../../../research/parity/film-scenes/film-segments.md)): `--target intro:1290-1500`.
On WSL Ubuntu 24.04, whose only usable Vulkan driver is lavapipe (`/usr/share/vulkan/icd.d` has no `dzn`), at `5d9eaa23` with the switch applied, every reference film:

```
mise run sweep -- --var DBG_CUT_ACTORS=0,1 --track evidence --record work/2026-11/1317_cut-actor-motion --topic cut-actor-motion --target intro:1290-1500 --images work/2026-11/1317_cut-actor-motion/images
```

**Result**: both variants score the same on every film to the fourth decimal (ctry 0.9478, intro 0.9250, land 0.9425, balloon 0.9093, traintnl 0.9221, bomb 0.9224, location 0.9208); the target mean moves by +0.0000, no frame falls by more than 0.005, and no frame outside the target moves by more than 0.005 ([`sweeps/cut-actor-motion.toml`](sweeps/cut-actor-motion.toml)).
The winner line reads `none adopts (best DBG_CUT_ACTORS=1: no film rises)`.
The sweep drew five INTRO pictures (ticks 1299, 1355, 1409, 1464, 1497); with nothing moved they show the baseline twice and are not committed.
The next entry finds why nothing moved.

**Verdict**: not adopted: the evidence-backed film-mean branch needs a film to rise, and none can (next entry).
Every guard passes.
The change and its tests stay on `proto/1317-cut-holds-actors` (`5e4881c5`) for the owner's call.

**Lives in**: [`timeline-and-ticks.md` § 3.2](../../../research/formats/concepts/timeline-and-ticks.md#32-director-cut-suppression).

## 2026-11-29: every cut our player flags is on a zero-duration slice

**Question**: why does the sweep move no tick, and does any corpus film have a cut the hold acts on?

**Method**: at `9a95a067`, [`cut_census.rs`](cut_census.rs), copied to `crates/stunt-core/examples/` and run as `mise exec -- cargo run --release -p stunt-core --example cut_census -- <films>`, on the seven reference films (`<data root>/builds/patch3/VAULT/`, each matching its capture's `flm_sha256`) and on the 529 distinct `*.FLM` under `<data root>/corpus` (one path per SHA-256).
It walks each film's `FilmTimeline::slices()` and counts the slices whose record has `cut_from_previous` (our decoder's `view_obj` change between slices) and whose tick exceeds the previous slice's.
The reference films' tick lists are its `ZERO` line's last field, which lists each flagged cut's tick, rerun at `7f0d2a76` on the seven films with the same command.

**Result**:

* Every cut our player flags in all 529 films sits on a zero-duration slice: 478 films have at least one cut, 14,274 cuts in all, and none is on a longer slice.
* The reference films: ctry 1 cut (tick 765), intro 10 (760, 1216, 1290, 1519, 2055, 2511, 2630, 2786, 3078, 3641), land 3 (419, 513, 631), balloon 3 (450, 600, 796), traintnl 6 (622, 722, 822, 945, 1009, 1103), bomb 6 (219, 423, 604, 1909, 2750, 3301), location 7 (710, 907, 1415, 1779, 1780, 7154, 7578).
* A cut slice of zero duration shares its tick with the slice before it, and `FilmTimeline::sample` interpolates from the last slice at a tick, the cut's own record, so the interval it would hold has no length: `eff_alpha` is never 0 below α = 1 on a corpus film.
* Our player flags one cut in INTRO's montage range 1261 to 1485 (tick 1290), where [`film-segments.md` § 2.3](../../../research/parity/film-scenes/film-segments.md#23-montage-frames) says the montage cuts `view_obj` almost every slice; why the two disagree was not read.

**Verdict**: adopted as a finding (`[Bounded Observation]`, the corpus census).
The cut hold #1317 reports, and the fix on `proto/1317-cut-holds-actors`, change no tick of any corpus film; they act on a cut our player flags on a slice of one tick or more, and it flags none in the corpus; whether it misses switches the original makes is `[BK-TIME-07]`.

**Lives in**: [`timeline-and-ticks.md` § 3.2](../../../research/formats/concepts/timeline-and-ticks.md#32-director-cut-suppression) and its Open questions.
