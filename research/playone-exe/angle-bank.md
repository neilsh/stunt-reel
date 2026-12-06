---
summary: "Bank words `0x10`..`0x1A` per frame from the clock and film variables 10 and 12, their readers, the rotor arm by `0x12`, the `ROT*` census; `0x18`/`0x1A` turn landing gear."
sidebar_label: "Angle bank & film variables"
---
# `PLAYONE.EXE`: the Angle Bank and Film Variables 10 and 12

* **Binary**: `PLAYONE.EXE`, the unpatched load image (`build/re/playone.img` in the data root).
* **Method**: Static reading with `mise run re-tool -- disasm` and `mise run re-tool -- xref`; live breakpoints and watches on DOSBox-X ([ADR 0034](../../docs/adr/0034-breakpoints-run-on-dosbox-x.md)) with the plan [`film-vars-10-12.toml`](../../tools/dosbox-x/plans/film-vars-10-12.toml) on `INTRO.FLM`.
* **Scope**: what writes the bank words `ROTX`, `ROTY`, `ROTZ` ([`sod-vm-generators.md`](sod-vm-generators.md#model-frame-cube-corners-and-op_vectors)) and `OP_ANIMATE` ([`sod-animate.md`](sod-animate.md) § 2) read, when, and from what.

Offsets are load-image offsets; `DS:` offsets are `DGROUP`-relative and `work:` offsets are in the VM work segment (`0x15D4` in the image, `ES` at the writer).

---

## 1. The Rule

`[Established]` for the instruction sequences, static, and observed live: all 94 stops at the writer's `ret` across three runs match the table below (section 3).

Once per frame, before the object loop at `0x1E07`, `0x1D96` fills the bank from the film state at `DS:0x4888`; each operand's word is `work:0x810E + operand` ([`memory-map-vm.md`](memory-map-vm.md#3-sod-display-list-vm-work-segment--mem-sod-vm) § 3).
With `v10` and `v12` film variables 10 and 12 as interpolated for this frame, `p10` the `v10` of the previous call (kept at `DS:0x22BC`) and `clock` the film clock `[0x4888 + 0x0E]`:

| Operand | Image offset | Value |
|---|---|---|
| [`0x10`](memory-map-vm.md#3-sod-display-list-vm-work-segment--mem-sod-vm) | `0x1DCA..0x1DD0` | `clock << 12` |
| [`0x12`](memory-map-vm.md#3-sod-display-list-vm-work-segment--mem-sod-vm) | `0x1DA9..0x1DBD` | `d << 8` with `d = (v10 − p10) mod 2^16` when `d < 256`, else `0xFF00`: the change of var 10 since the previous frame, saturated at 255, a fall included |
| [`0x14`](memory-map-vm.md#3-sod-display-list-vm-work-segment--mem-sod-vm) | `0x1DC2..0x1DC6` | `(p10 & 0xFF) << 8`: the low byte of the **previous** frame's var 10 |
| [`0x16`](memory-map-vm.md#3-sod-display-list-vm-work-segment--mem-sod-vm) | `0x1D66..0x1D69` | The drawn slot's animate word, written by the actor draw for each actor, not by `0x1D96` ([`sod-animate.md`](sod-animate.md) § 2) |
| [`0x18`](memory-map-vm.md#3-sod-display-list-vm-work-segment--mem-sod-vm) | `0x1D9B..0x1D9F` | `v12` |
| [`0x1A`](memory-map-vm.md#3-sod-display-list-vm-work-segment--mem-sod-vm) | `0x1DA3..0x1DA5` | `−v12 mod 2^16` |

`0x22BC` is `xchg`ed with the new `v10` (`0x1DAF`), so `p10` is the value the previous call stored.
No other instruction names `0x22BC` (`mise run re-tool -- xref`, one reference), and its image value is 0, so it starts at 0; no film-start fill found covers it (the `rep stos` sites at `0x3747`, `0x37C8`, `0x37EF`, `0x3F5F` and `0x4021` do not), so a film's first frame likely takes `p10` from whatever ran before it (`[Supported Inference]`).

**Per film, not per actor.**
The only call of `0x1D96` is `0x1DD6`, the first thing `0x1DD5` does, and `0x1DD5`'s only call is `0x0F77` in the frame step `0x0F4A`, which `0x4A2F` reaches through `0x0EE9` with `BX = 0x4888` (byte scan for near `call`/`jmp` targets, and `mise run re-tool -- disasm`).
`0x1DD5` then walks the object list at `[bx + 0x2E]` (`0x1E07..0x1E3A`) and queues each object whose flag tests pass (`0x1A90`, `0x19FC`), then walks the scene from `0x1E82` to draw them through `0x1C00` ([`actor-shadow.md`](actor-shadow.md#1-the-scene-walk-queues-a-shadow)), so every actor of a frame reads the same words `0x10`..`0x14`, `0x18` and `0x1A`.

**Film variables 10 and 12 move only as film variables.**
`0x1D9B` (`[bx+0x96]`) and `0x1DA9` (`[bx+0x92]`) are the only instructions that name them by offset (`mise run re-tool -- xref` on `0x92`, `0x96`, `0x47DC`, `0x47E0`, `0x491A`, `0x491E`).
Every other access is generic over all 16 variables: `var_set` keys (`0x3D54`), `before` records (`0x3D2A`), the per-frame interpolation `0x136F` and the film-start reset ([`palette-fade.md`](palette-fade.md) § 2).
So per tick, var 10 and var 12 are their `var_set` keys interpolated linearly by the film clock, as vars 13 to 15 are; no code adds a rate or a per-actor term.
The interpolation is `0x136F`'s `live = start + ((end - start) * (DS:0x22E0 >> 1)) >> 15` ([`palette-fade.md` § 2](palette-fade.md#2-film-variables)), a key applies at its slice's end ([`palette-fade.md` § 5](palette-fade.md#5-corpus-cross-check)), and at speed `0x100` `DS:0x22E0` is the same for the same integer film tick ([`film-load.md` § 4](film-load.md#4-the-film-clocks-start)), so var 10 is a function of the integer tick, as `FilmTimeline::sample` computes it.

_Source: [the bank writer read and broken on](../../work/2026-11/456_film-vars-10-12/journal.md#2026-11-13-the-bank-writer-read-and-broken-on)._

---

## 2. Consequences for a Tick-Sampled Renderer

* `0x18` and `0x1A` depend on var 12 at the frame alone, and `0x10` on the clock alone, so a renderer that samples the film at a tick reproduces them.
  `CTRY.FLM` never keys var 12, so it stays 0 there and every `ROT*` reading `0x18` or `0x1A` is skipped.
  `INTRO.FLM` keys var 12 to 16384 from tick 2786 to 3641 (`mise run flm-events`).
* `0x14` lags by one `PLAYONE` frame, and `0x12` is the change over one frame, so both depend on how many ticks a frame spans.
  Under DOSBox-X at the harness's default cycles, successive frames in `INTRO` ticks 1337–1452 and 2804–2840 were 2 to 5 ticks apart (`[Bounded Observation]`, one film, one emulator setting); real hardware is unmeasured.
  In `INTRO.FLM`'s montage the stops show `0x12` between `0x0600` and `0xD400` (a change of 6 to 212), and `0xFF00` once, at the first stop of the tick-2800 window (tick 2804, var 10 = 363, previous frame not observed), so it is not a constant.
  `CTRY.FLM`'s keys climb about 24 a tick, which at 2 to 5 ticks a frame is 48 to 120.
* **Under the capture harness frames are mostly 0 or 1 tick apart** (`[Bounded Observation]`, two films, the `capture` profile: dosbox-automation 0.85.1, `core = dynamic`, `cpu_cycles = 45000`, Patch #3 `PLAYONE.EXE`, each reference capture's own archive with its sound samples stubbed).
  `PLAYONE` draws more than one frame per film tick there, so var 10 often has not moved since the previous drawn frame.
  Read from bank word `0x12` after every emulated frame.
  A frame counts when the var-10 value it was drawn with shows in the trace at no more than two consecutive film ticks, so var 10 was moving there; one whose word `0x12` is 0 counts as 0 ticks, and any other is placed by mapping both its var-10 value and the previous frame's to the ticks that showed them:

  | Window | Measured | 0 ticks | 1 tick | 2 ticks |
  |---|---|---|---|---|
  | `LOCATION` 836–901 | 91 | 81.3% | 18.7% | 0 |
  | `LOCATION` 1–1000 | 1,189 | 70.3% | 27.0% | 2.7% |
  | `INTRO` 1337–1452 | 96 | 58.3% | 31.2% | 10.4% |
  | `INTRO` 2804–2840 | 44 | 40.9% | 59.1% | 0 |
  | `INTRO` 1–3822 | 1,531 | 37.6% | 43.5% | 18.9% |

  No counted frame was 3 ticks or more, but the table leaves out frames whose change of var 10 maps to no tick (665 in `INTRO` 1–3822, 38 in `LOCATION` 1–1000) or is saturated at `0xFF00` (10 in `INTRO`), so larger gaps, at cuts or elsewhere, are not excluded.
  The spacing varies frame to frame and its mix varies by film and scene, so no constant reproduces every frame.
  A tick is mapped from each var-10 value, which can be one tick off where a sample reads var 10 before the bank call after it.
  The run was headless in a cloud session, while the reference captures were made locally before cloud sessions ran the emulator (2026-11-09); its film clock matched theirs at all 431 kept pages it covered (84 `vault-location`, 347 `vault-intro`), and at a fixed `cpu_cycles` the emulated machine, not the host, paces the guest (`[Supported Inference]`).
  The bank a sample reads may not be the one the page at that frame was drawn with: `vault-location`'s page at tick 881 shows the solid arm (`[Bounded Observation]`, #1167's arm table, its count and forced-render check agreeing; which pass drew it is section 4.1's open part), while the bank at that frame holds a frame drawn at clock 881 with word `0x12` = `0x1C00`, the line arm; the frame before it, drawn at clock 880, had `0x12` = 0.
* The renderer fills the bank this way per actor and tick ([`angle_bank`](../../crates/stunt-core/src/scene/bank.rs)), taking `p10` as var 10 [`PREVIOUS_FRAME_TICKS`](../../crates/stunt-core/src/scene/bank.rs) = 0 ticks earlier, so word `0x12` is 0 at bank span 0 (section 4.1 gives span 1's) and `0x14` takes this frame's var 10.
  Of 0, 1 and 3, 0 gave the best mean over the reference films; 1 scored above 0 on `intro` alone, the film with the larger share of 1-tick frames above.
  A frame the original drew 1 tick after the one before has its propeller phase off by var 10's rate in a tick, and since `BVGT` reads the bank (#624) the constant 0 drew a rotor's solid arm on every tick until #1353 (now on every span-0 page), while the capture draws the line arm on 771 of 2,384 labelled pictures of LOCATION's recording; which arm a picture shows follows the slot pass that composed it, which the film tick does not name (section 4).
* `[Supported Inference]` that var 10's low byte is a propeller phase in 1/256 turns: [`sod-vm-generators.md`](sod-vm-generators.md#model-frame-cube-corners-and-op_vectors) has stock propellers turning by `ROTZ` on operand `0x14`, and `(p10 & 0xFF) << 8` sweeps the 16-bit angle once every 256 units of var 10.

_Source: [drawn frames are mostly 0 or 1 tick apart under the capture profile](../../work/2026-11/693_frame-spacing/journal.md#2026-11-18-drawn-frames-are-mostly-0-or-1-tick-apart-under-the-capture-profile), [`PREVIOUS_FRAME_TICKS` swept at 3, 0 and 1](../../work/2026-11/693_frame-spacing/journal.md#2026-11-18-previous_frame_ticks-swept-at-3-0-and-1)._

---

## 3. Live Check

`[Established]`, three runs of [`film-vars-10-12.toml`](../../tools/dosbox-x/plans/film-vars-10-12.toml) on `INTRO.FLM`, unpatched build, DOSBox-X 2026.10.01:

* **The words.**
  A break at the `ret` `0x1DD4` read the bank (`ES:0x811E`, 12 bytes), the clock, the 16 variables of `DS:0x4888` and `DS:0x22BC` on every stop: 94 stops, none that differs from the table in section 1 (the first stop of each window checks `0x10`, `0x18` and `0x1A` only, having no previous stop for `p10`).
  From tick 2804 var 12 is 16384 and the bank holds `0x4000` and `0xC000`; at ticks 1337–1452 it is 0 and both words are 0.
* **Once a frame.**
  Every stop had `BX = 0x4888`.
  In every run the frame step `0x4A2F` and the bank stops alternated strictly over all 24 frames of the tick-1300 window, and in each complete frame the 60-stop cap on the actor draw `0x1D66` allowed (ticks 1334–1382) it stopped 16 to 18 times between two bank stops.
* **No other writer.**
  A watch on `work:0x811E..0x8129` (ticks 1364–1418, 40 changing writes) named only `0x1DBD` (13), `0x1DC6` (12) and the per-actor `0x1D69` (15).
  A watch on var 10 in the `DS:0x4888` struct (`DS:0x491A`) named only `0x13AC`, the store of `0x136F` (24 of 24); the same variable in `DS:0x474A` (`DS:0x47DC`) did not change in any run after tick 1300.

_Source: [the bank writer read and broken on](../../work/2026-11/456_film-vars-10-12/journal.md#2026-11-13-the-bank-writer-read-and-broken-on)._

---

## 4. A Reader of Word `0x12`: the Rotor of Shape `0x3E57`

`[Established]` for the handler and the shape's stream, static; `[Bounded Observation]` for the live words, one film under DOSBox-X, run with the `.ALL` from `corpus/siarchive/Films/OldPLAY/Vault`, which differs from the reference capture's The `.FLM` is the same, so the film variables and clock the words are made from match; words `0x12` and `0x14` also depend on how many ticks a frame spans (section 2), which the archive and emulator settings can shift ([`superset.md`](../makeone-exe/superset.md) § 3), so this run's spacing need not be the capture's.

* **`BVGT` reads the bank.**
  Its handler `0x9C23` (unpatched dispatch slot `0x853D`) loads the operand word into `BX`, compares `[BX + 0x810E]` with the threshold word, and branches by the rel word unless the bank word is below it (`jb` at `0x9C2D`): taken when `bank[op] >= val`, unsigned, the target being the rel word's address plus the rel word.
  This confirms the si-tools reading in [`sod-opcodes.md`](../formats/sod-opcodes.md) § 3.
* **The rotor.**
  The helicopter shape `0x3E57` (in `LOCATION.ALL`) turns its main rotor by `ROTY` on operand `0x14` inside `PUSHRELMAT`/`POPRELMAT` (stream `0x0D7E..0x0D98`), then runs `BVGT 0x12, 0x0FA0`: below the threshold it calls `0x13E2`, the hub and two solid blades (colours 0 and `0x17`); at or above it, `0x18A0`, the hub with the blades as `ZLINETO` lines.
  The tail rotor (`0x0E76`) repeats the pattern with `ROTX`.
  So the solid blades are drawn when var 10 moved by less than 16 since the previous frame, and the line blades otherwise.
  No stock `ROT*` reads `0x12` (section 5).
* **The propellers of `0x7F04` and `0x7F1A`.**
  `[Established]` for the gate in the two streams read, static; `[Bounded Observation]` that the fall-through is the solid blade and the jump the flecks, by forced-arm renders of the three pages: the aircraft `0x7F04` (`TRAINTNL.ALL`) turns its propeller by `ROTZ 0x14` at `0x1D0E` and then runs `BVGT 0x12, 0x0FA0` at `0x1D12`, falling through below the threshold to `0x1E72`, the solid blade; `0x7F1A` (`INTRO.ALL`) does the same with `BVGT 0x12, 0x1770` at `0x1C9A`.
  So these two propellers, like the rotor, draw their solid blade while var 10 moved by less than the threshold since the previous frame (16 on `0x7F04`, 24 on `0x7F1A`), and their other arm, short spin flecks, otherwise; no `ROT*` reads `0x12`, but `BVGT` does; whether every stock aircraft carries the gate was not censused.
  _Source: [two stock propellers gate their blade on bank word 0x12](../../work/2026-12/1641_propeller-arm/journal.md#2026-12-02-two-stock-propellers-gate-their-blade-on-bank-word-0x12-like-locations-rotor)._
* **Live, `LOCATION.FLM`.**
  On Patch #3 under DOSBox-X at 8000 cycles, 30 stops at the bank writer over ticks 836 to 901 had frames 2 or 3 ticks apart and word `0x12` between `0x1D00` and `0x9000`, so every frame took the line arm.

_Source: [the trapezoid is the rotor's slow arm at rest](../../work/2026-11/504_rotor-trapezoid/journal.md#2026-11-16-the-trapezoid-is-the-rotors-slow-arm-at-rest)._

### 4.1 The Arm the Reference Recording Draws

`[Bounded Observation]`: one film, `LOCATION`, one full-rate recording under the `capture` profile (the one [`page-timing.md` § 3](page-timing.md#3-a-read-after-its-own-passs-copy) reads for #1232), labelled against forced-arm renders on Windows lavapipe, not the canonical adapter ([#1167](https://github.com/neilsh/stunt-reel/issues/1167)).

* **Where the arm shows.**
  Rendered with `BVGT 0x12` forced each way, the arms differ on a pinned page at ticks 12..705, 793..1409 and 7580..8263, and on 1 to 7 pixels elsewhere.
  In 711..906, the near view of #504's trapezoid, 106 of 196 ticks draw no blade under either arm (the blades out of view).
* **The table.**
  Each non-held picture of the recording in ticks 0..1430 and 7560..8266 is labelled by its index-0 and index-23 pixel count where the two forced renders differ, checked against which forced render it matches; a picture where the two disagree, or with no blade pixels the count can tell apart, is unclear.

  | Ticks | Pictures | Solid | Line | Unclear | Unobservable |
  |---|---|---|---|---|---|
  | 0..709 | 958 | 709 | 141 | 108 | 0 |
  | 710..906 | 271 | 69 | 26 | 176 | 0 |
  | 907..1430 | 696 | 276 | 311 | 91 | 18 |
  | 7560..8266 | 978 | 559 | 293 | 122 | 4 |

  The count and the forced-render check decide alike on 2,334 of the 2,377 pictures where both decide (150 of 153 pinned pages), and on 134 of the 141 labelled pinned pages whose whole-frame SSIM differs between the forced arms the labelled arm scores higher.
* **The rule.**
  The arm follows the bank word of section 1 for the slot pass that composed the picture: of 787 labelled pictures where var 10 moved by under 16 over the tick before that pass's clock, 759 are solid, and the other 28, where var 10 moves 14 or 15 a tick, fit ADR 0057's pass falling two ticks after its predecessor.
  Where var 10 moves faster (1,597 labelled, 854 solid), the arm turns on which pass composed the picture and how far it fell from the pass before it, which no word of the film names: [ADR 0057](../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md)'s pass gives the arm on rows where two or more passes ran since the previous read, the last two at one clock (515 line of 569 with both rows' ticks words 0) and on one-pass rows after a 0-ticks row (288 solid of 299), the pass a row's words name gives it on stale rows (183 of 189) and on most one-pass rows with ticks word 0 after one with 1 (234 of 302), and one-pass rows with ticks word 1 after another with 1 split 108 solid to 103 line.
  So a rule on the row's class against the previous emulated frame's words (solid on a one-pass or stale row, line otherwise) agrees on 83.2% of the moving pictures (82.7% of the 110 pinned pages among them), and no rule on the row's class and the two ticks words can pass 84.7% of them; the page's own ticks word alone (solid at 1 or more) agrees on 62.9% (76.4%).
  Candidates that take the film tick alone do worse than that: word `0x12` taken one tick back 46.5% (53.6% on the pinned pages), a 70.086 Hz pass cadence from the film's start frame, which needs the emulated frame, 60.1% (63.6%), against 53.5% (46.4%) for the constant solid arm our render drew before #1353.
  That the read falling before or after a pass's copy to `A000` ([`page-timing.md` § 3](page-timing.md#3-a-read-after-its-own-passs-copy)) decides between the two passes is `[Supported Inference]` (below); the calls between two reads are not logged.
* **One bank write per copy (#1679).**
  Each call writes the bank once, then copies the page it drew ([`page-timing.md` § 3](page-timing.md#3-a-read-after-its-own-passs-copy)), so a read between the two logs that call's word over the previous call's picture; no log says which.
  _Source: [each call writes the bank once and copies its own page](../../work/2026-12/1679_pass-log/journal.md#2026-12-03-each-call-writes-the-bank-once-and-copies-its-own-page)._
* **Per-page labels (#1679).**
  `[Bounded Observation]`, canonical lavapipe: each pinned page's arm is labelled from forced renders: `LOCATION` 88 solid and 76 line of 745, agreeing with #1167 on 140 of 145; `TRAINTNL` 7 and 27 of 112; `INTRO` 64 and 65 of 347.
  Our render drew the other arm on 32 `LOCATION` pages and every line page of the others.
  _Source: [labels](../../work/2026-12/1679_pass-log/journal.md#2026-12-03-forced-arm-labels-name-the-arm-on-most-observable-pages)._
* **Our render draws the labelled arm (#1726).**
  `[Bounded Observation]`, canonical lavapipe: a page [`arm-labels.toml`](../parity/arm-labels.toml) labels (each row pinned to its capture and archive) has its render tick drawn with word `0x12` at 0 (solid) or `0xFF00` (line), whatever its bank span; `LOCATION` 7580 is taken as solid (#1167's label), its capture showing the solid tail blades.
  `LOCATION` rises by +0.0015597, `TRAINTNL` by +0.0008276 and `INTRO` by +0.0016768, no frame falling by more than 0.005; the labels came from forced renders scored on these pages, so the gain is not independent evidence.
  _Source: [drawing the labelled arms](../../work/2026-12/1726_rotor-arm-labels/journal.md#2026-12-03-drawing-the-labelled-arms)._
* **What a per-page arm would score.**
  Each pinned page taking the arm the previous-frame rule names raises `LOCATION`'s `mean_ssim_scored` by +0.0028745 with no page falling by more than 0.025; the page's own ticks word, +0.0022701 with 11 pages falling by more; word `0x12` one tick back, +0.0012414 with 35; each page's labelled arm (#1167), +0.0034669 (Windows lavapipe, forced-arm SSIM).
* **Our render takes the previous-frame rule (#1353)** on a page without a label.
  A page's *bank span* (`CapturedFrame::bank_span`) is 1 when its words and the previous emulated frame's (`prev_slot_clock`, `prev_slot_ticks`, [`page-timing.md` § 2](page-timing.md#2-the-slot-words-date-a-page)) show neither a stale read nor one pass since that frame, and 0 otherwise or without the words; at span 1 its render tick is drawn with word `0x12` from var 10 at `slot_clock - slot_ticks` (the composing pass's clock) minus var 10 at the tick before it, and at span 0 with word `0x12` = 0; word `0x14` is unchanged.
  On LOCATION's promoted capture 164 of 745 pages take span 1 and no render tick is needed at both spans; the recorded words give #1167's rule on the 174 scored pages its arm table covers, its 55 line pages being the moving span-1 pages there.
  Rendered so, `LOCATION` rises by +0.0028714 on Windows lavapipe, no scored frame falling by more than 0.025; the four that fall by more than 0.005 (507, 452, 551, 496) are line pages the table labels solid.
  The propellers of `TRAINTNL` 683 and 1123 and `INTRO` 3301 (#1641) are one-pass rows whose words give span 0 and the solid arm, where the capture draws the flecks; a rule drawing 683's and 1123's class (1 after 1) line was estimated at under +0.001 a film and -0.0001095 on `LOCATION`, so not tried (3301 is 1 after 2); all three are now labelled line (`[Bounded Observation]`, canonical lavapipe).
  _Source: [the recorded words leave all three pages at span 0](../../work/2026-12/1641_propeller-arm/journal.md#2026-12-02-the-recorded-words-leave-all-three-pages-at-span-0)._
  Of the other six reference captures, `TRAINTNL` and `INTRO` carry the words since #1657 (scores unchanged); the other four carry none (checked 2026-11-29).
* **The logged word does not name LOCATION's arm (#1657).**
  `[Bounded Observation]`, canonical lavapipe, the three captures re-recorded with word `0x12` and `p10` in the video log ([`page-timing.md` § 2](page-timing.md#2-the-slot-words-date-a-page)): drawing each page with the word logged on its composing pass's row (the page's own row on a stale read, the previous emulated frame's at span 0) raises `INTRO` by +0.0013675 and `TRAINTNL` by +0.0005985, drawing the flecks at `TRAINTNL` 1123 and `INTRO` 3301, and lowers `LOCATION` by 0.0005864 with 18 pages falling by more than 0.005 (837 by 0.1458).
  On `LOCATION` 1013, 1068 and 1090 both rows log one word above the rotor's `0x0FA0` and the capture draws the solid blades, so even a word the two rows agree on is not always the word the rotor was drawn with; `TRAINTNL` 683 logs `0`, the solid blade, on the frame before and `0x1800` on its own row.
  The log samples the bank once per emulated frame and PLAYONE can write it more than once between two samples (on 1,239 of LOCATION's 4,159 rows where `p10` moved, the word is 0, which takes at least two writes), so a page can be drawn with a word no row holds; against #1167's 2,384 labelled pictures the word *k* rows back agrees on at most 70.8% (k = 3), against 79.5% for var 10's change between the composing passes the slot words name.
  Our render keeps the span rule above.
  _Source: [which logged word draws the arm](../../work/2026-12/1657_bank-word-log/journal.md#2026-12-02-which-logged-word-draws-the-arm), [the per-frame log misses the pass that drew the rotor](../../work/2026-12/1657_bank-word-log/journal.md#2026-12-02-the-per-frame-log-misses-the-pass-that-drew-locations-rotor)._
  _Source: [the recorded previous-frame words give #1167's `W`](../../work/2026-11/1353_rotor-arm-per-page/journal.md#2026-11-29-the-recorded-previous-frame-words-give-1167s-w-on-every-scored-page), [LOCATION drawn with the arm its words name](../../work/2026-11/1353_rotor-arm-per-page/journal.md#2026-11-29-location-drawn-with-the-arm-its-words-name-rises-by-00028714)._

_Source: [the rotor's arm follows the pass that composed the picture](../../work/2026-11/1167_rotor-arm/journal.md#2026-11-29-the-rotors-arm-follows-the-pass-that-composed-the-picture-which-the-film-tick-does-not-name), [what each arm rule would score](../../work/2026-11/1167_rotor-arm/journal.md#2026-11-29-what-each-arm-rule-would-score-on-locations-pinned-pages)._

How our render differs is in [`framing-and-actors.md`](../parity/drawing/framing-and-actors.md) § 3.

---

## 5. Corpus `ROT*` Census: Operands and Scenery

`[Bounded Observation]`, 31 archives (`21` in `stuntisl/RES/`, `6` in `siarchive/Developer/FreeFlight/SIDATA/`, `4` `.ALL` archives) and `0` loose `.BIN` files in `corpus/`, walked with `stuntreel sod-census --rot` (`census_rotations`, which walks `OP_GOTO`, `OP_GOSUB`, `OP_SORT` and both arms of `OP_BVGT`).

* **Roles (`0` scenery, `0` view-facing).**
  Of `2,473` unique models audited across `.ALL` chunks and all `.RES` `0x000C` regions (region 0 included), `54` execute `ROT*`: `46` `actor`, `0` `scenery`, `0` `actor+scenery` and `8` `unplaced` across the 22 corpus `.FLM`/`.TKE` films (`4` paired `.ALL`, `18` unpaired resolved through `.RES`) and FreeFlight's `SCENERY.scn` (`0` `faces_view` shapes in any role; `0` unresolved placements, `0` stops).
  Of the `54`, `52` are `PLANES.RES` aircraft (`0x7F02`..`0x7F38`, `45` placed in those 22 films, `7` unplaced there: `7F0C`, `7F2A`, `7F32`–`7F34`, `7F36`, `7F38`) and `2` are `MILITARY.RES` models (`0x3E57` in `LOCATION.FLM`, `ROTY 0x14` + `ROTX 0x14`; and unplaced `0x3E39`, `ROTX 0x18`).
* **Operands (`0x14`, `0x18` and `0x1A` only).**

  | Opcode | Operand | Unique `ROT*` models |
  | :--- | :--- | :---: |
  | `ROTY` | `0x14` | 1 |
  | `ROTX` | `0x14` | 1 |
  | `ROTX` | `0x18` | 22 |
  | `ROTX` | `0x1A` | 20 |
  | `ROTZ` | `0x14` | 24 |
  | `ROTZ` | `0x18` | 22 |
  | `ROTZ` | `0x1A` | 22 |

  Operand `0x12` (`BVGT`, section 4), `0x16` (`OP_ANIMATE`, [`sod-animate.md`](sod-animate.md) § 2) and `0x10` (`clock << 12`) appear in `0` `ROT*` uses.
* **Walk limit and raw byte check.**
  `OP_BVLT` (`0x02F4`) stays unhandled in `OP_SPECS`, and unreachable code is not walked (plain `sod-census`, with `walk_all_bvgt = false`, steps over `0` unimplemented opcodes across the `2,425` non-region-0 models, so none of its walked paths reaches `OP_BVLT`).
  A raw byte scan finds `0` aligned `0x01DD`/`0x02E2`/`0x02EB` words in all `1,504` `.SOD` regions of `SCENERY1`..`SCENERY6.RES`, `0` at any offset in the `64` `HEADER_FACES_VIEW` shapes in `.RES`, and `0` 4-byte `ROT*` patterns paired with `0x10`, `0x12` or `0x16` across `.RES` or the four `.ALL` archives.
  Community packages outside these 31 archives were not in this run.

_Source: [corpus `ROT*` census finds no scenery or view-facing reader and no `0x12` rotation](../../work/2026-11/681_sod-rot-census/journal.md#2026-11-19-corpus-rot-census-finds-no-scenery-or-view-facing-reader-and-no-0x12-rotation)._

* **The bank readers `xref` and the #826 descents found are display-list handlers** (`[Established]` for the seven instructions, static, unpatched build).
  `mise run re-tool -- xref 0x810E` finds seven reads of `[reg - 0x7EF2]` (`work:0x810E + operand`): `OP_BVLT`, `OP_BVGT`, `OP_ROTZ`, `OP_ROTX`, `OP_ROTY` and `OP_SCALEIT` (handler `0xA93D`; its read at `0xA941` takes the word's value, raised to 2 when below 2) on their first operand, `OP_ANIMATE` on its third.
  A raw scan of CTRY's three archives (the reference's, and #826's own and padded ones) finds no candidate of these opcodes naming word `0x10`: `ROTZ 0x14`, `BVGT 0x12` and `OP_ANIMATE` candidates on `0x12` (4) and `0x16` (1) only (`[Bounded Observation]`).
  The view setup `0x11FC` and the slot pass `0x13EA`, followed through their far calls, reach no bank read, so over the calls resolved the camera does not read the bank, and word `0x10` does not move CTRY's viewpoint (`[Supported Inference]`).
  _Source: [the frame's far, word-table and register calls read no other clock](../../work/2026-11/826_ctry-film-step-clock/journal.md#2026-11-28-the-frames-far-word-table-and-register-calls-read-no-other-clock)._

### 5.1 What Words `0x18` and `0x1A` Turn: the Landing Gear

`[Bounded Observation]`, five `PLANES` shapes (`F16X`, `ZEROG`, `CRSRGX`, `SR71GX`, `FLYDUCK`) decoded at ±45° on each word.
In the five, every part that turns on `0x18` or `0x1A` is a landing-gear leg, hinged at its top: `F16X`'s main legs (`0x18`) and nose leg (`0x1A`), and the main legs of `CRSRGX` and `FLYDUCK` (`0x1A`), swing fore-aft; `ZEROG`'s and `SR71GX`'s main legs swing sideways, the left on `0x18` and the right on `0x1A`, which section 1 makes `−0x18`, so the pair mirrors.
That makes film variable 12 the gear's angle (`[Supported Inference]`; the census's other `ROT*` planes and `MILITARY.RES` `0x3E39` were not decoded).
On `F16X`, `ZEROG`, `CRSRGX` and `SR71GX` a negative `0x18` (−45°) draws no main or nose leg, read as a gear-up branch from the sheets (the branch itself not disassembled).
No wing, tailplane or fin polygon moves on either word in the five.
_Source: [words 0x18 and 0x1A swing landing-gear legs](../../work/2026-12/1873_gear-words/journal.md#2026-12-06-words-0x18-and-0x1a-swing-landing-gear-legs)._

---

## Ruled out

* **Words `0x18` and `0x1A` as control surfaces** ([#1873](https://github.com/neilsh/stunt-reel/issues/1873), section 5.1): in the five shapes decoded they turn landing-gear legs, and no wing, tailplane or fin polygon moves in the five shapes decoded. [Journal](../../work/2026-12/1873_gear-words/journal.md#2026-12-06-words-0x18-and-0x1a-swing-landing-gear-legs).
* **A per-actor value for operands `0x10`..`0x14`, `0x18`, `0x1A`.**
  One caller per frame, before the object loop; `BX = 0x4888` on every stop; no writer but `0x1D96` in the bank watch. [Journal](../../work/2026-11/456_film-vars-10-12/journal.md#2026-11-13-the-bank-writer-read-and-broken-on).
* **`0x8120` as the sign of var 10's change** ([`palette-fade.md`](palette-fade.md) § 3.2 before this note): it is the change itself, saturated at 255; the live stops show `0x7F00`, `0xA000`, `0x4800` and others.
* **`0x8122` as `(var 10 & 0xFF) << 8` of the current frame** ([`sod-vm-generators.md`](sod-vm-generators.md#model-frame-cube-corners-and-op_vectors) before this note): it is the previous call's var 10; at tick 1342 var 10 is 12928 (`0x3280`) and the word is `0x0100`, from 12801 (`0x3201`) one frame earlier.
* **Any `ROT*` reading `0x12`, `0x16` or `0x10`, or any scenery or view-facing shape executing `ROT*`, in the 31 retail, demo and FreeFlight archives** (`[Bounded Observation]`, section 5): all `54` `ROT*` models are aircraft (`0x7Fxx`, `0x3E57`) or military vehicles (`0x3E39`), none has `HEADER_FACES_VIEW`, and none of `SCENERY1`..`SCENERY6.RES` or `SCENERY.scn` runs `ROT*`.
  [Journal](../../work/2026-11/681_sod-rot-census/journal.md#2026-11-19-corpus-rot-census-finds-no-scenery-or-view-facing-reader-and-no-0x12-rotation).
* **Word `0x12` taken from var 10 one tick back, the film-only rule tried for LOCATION's rotor arm** (section 4.1, [#1167](https://github.com/neilsh/stunt-reel/issues/1167)): on LOCATION's pinned pages (Windows lavapipe) it gains +0.0012414, under the one-film bar, and six pages in #1167's target ranges (815, 837, 881, 1013, 1068, 1090) fall by more than the 0.025 per-frame guard, so a sweep could only reject it and it was not run; it beats the constant solid arm on agreement there (53.6% against 46.4% of the moving pinned pages), while on the moving pictures it is the constant line arm by definition. [Journal](../../work/2026-11/1167_rotor-arm/journal.md#2026-11-29-what-each-arm-rule-would-score-on-locations-pinned-pages).
* **The ticks word alone as the change of var 10 the picture's arm reads** (`v10(slot_clock) - v10(slot_clock - slot_ticks)`, section 4.1): 36.9% of moving pictures. [Journal](../../work/2026-11/1167_rotor-arm/journal.md#2026-11-29-the-rotors-arm-follows-the-pass-that-composed-the-picture-which-the-film-tick-does-not-name).
* **ADR 0057's pass alone** (the previous non-held picture's `slot_clock - slot_ticks` as the earlier pass, 72.7%; the ticks word of the latest earlier row at that clock, 64.5%), **or a one-pass-per-emulated-frame cadence** (60.1%), as the arm rule: each falls short of the row-class rule's 83.2% (section 4.1). [Journal](../../work/2026-11/1167_rotor-arm/journal.md#2026-11-29-the-rotors-arm-follows-the-pass-that-composed-the-picture-which-the-film-tick-does-not-name).

* **Word `0x12` logged on the composing pass's row as the arm on every page** (section 4.1, [#1657](https://github.com/neilsh/stunt-reel/issues/1657)): the sweep's best variant raises `INTRO` and `TRAINTNL` but lowers `LOCATION` by 0.0005864 (837 by 0.1458), so the evidence track adopts none. [Journal](../../work/2026-12/1657_bank-word-log/journal.md#2026-12-02-which-logged-word-draws-the-arm).

## Open questions

1. The watch on `work:0x811E..0x8129` never named the `0x811E` store at `0x1DD0`, though the break stops show the word following the clock; why the watch misses it is not known.
2. Why `0x136F` writes var 10 in the `DS:0x4888` struct during playback while the `DS:0x474A` copy stays still, given [`palette-fade.md`](palette-fade.md) § 3.2's copy from `0x47C8` to `0x4906`.
3. Which slot pass composed a page, when the words do not say (section 4.1).
   Within a call the bank write precedes the copy of the page it draws (#1679), but where each read of the recording fell among the calls is not logged, so the arm is labelled per page instead; a log of every bank write and copy on the capture's own timing would answer it.
4. Closed 2026-11-29: a page's render takes its arm from the capture's words (section 4.1), amending ADR 0057's pairing and the render store's key ([#1353](https://github.com/neilsh/stunt-reel/issues/1353)).
