---
summary: "Historical DOSBox-X debugger capture harness: link framing, crash constraints, BDA key injection, the `film_tick` tagging protocol, the one-tick page lag, the slot words that date a page (one read after its own pass's copy shows the slot clock) and an inferred 185-row 3D viewport."
sidebar_label: "Debugger capture harness"
---
# `PLAYONE.EXE`: Debugger Capture Harness (DOSBox-X)

> [!NOTE]
> **Historical.**
> Capture, probing and `make-all` now run as plans on dosbox-automation ([ADR 0025](../../docs/adr/0025-capture-runs-are-plans-not-sessions.md); mechanics in [`capture-dosbox-automation.md`](capture-dosbox-automation.md) and `python/stunt_reel/tac/plan.py`).
> The DOSBox-X debugger harness described below is retired with its code; the facts it established are kept in [`dosbox-x-legacy.md`](dosbox-x-legacy.md).

This document describes how the parity reference set is captured from the original player: the control topology, the emulator behaviours that constrain the harness, the protocol that survives them, and the observed results.
It is the runtime companion to [`startup.md`](startup.md), [`navigation.md`](navigation.md), and [`memory.md`](memory.md).

Reference rasters are evidence only and land under `<data root>/captures/<film>/frames` (outside every checkout); `mise run capture-ref` drives the capture.
A film without an `.ALL` gets one from `MAKEONE.EXE` under the same harness (`mise run make-all`), which also reads the video mode with `VGA MODE`; those findings are in [`../makeone-exe/driving.md`](../makeone-exe/driving.md).

---

## 1. Control Topology

* **Direction (`[Established]`):** DOSBox-X configured with `[dosbox] mcp_server = <port>` is a TCP **client** — it dials the controller, which listens (`ListenTransport` in the retired `transport.py`).
  The port is not a constant: a capture session binds port 0 and passes the port it was given with `-set` ([ADR 0021](../../docs/adr/0021-capture-chooses-its-control-port.md)).
* **Which section carries the port (`[Bounded Observation]`, `dosbox-x-v2026.10.01`, 2026-10-29):** with a controller listening, `dosbox-x -conf tools/dosbox/dosbox-mcp.conf -set "dosbox mcp_server=<port>"` dialled it and answered `REQ 1 PING` with `BEGIN 1 OK` / `PONG`; the same launch carrying only `-set "debugger mcp_server=<port>"` did not dial within 60 s.
  `[dosbox]` carries the setting, and the `[debugger]` duplicate the profiles used to hold did nothing.
* **Framing (`[Established]`):** requests are `REQ <id> <command>`; responses are `BEGIN <id> OK|ERR`, body lines, `END <id>`.
  Only `PING` and `BREAK` are bare verbs; every other command is sent as `EXEC <command>` and must be a **debugger** command.
* **No key command (`[Established]`):** `EXEC AUTOTYPE ENTER` is rejected with `*** Debugger command not recognized`.
  The handler table exposes memory/breakpoint/VGA/register verbs (`SM`, `SR`, `BP`, `BPINT`, `BPDEL`, `FM`, `RUN`, `RUNWATCH`, `VRT`, `MEMDUMPBIN`, `VGA MODE|CRTC|DAC|DACPAL|SEQ|GC|DRAW`, `LOG`, …) and nothing that queues a guest keystroke.
  Keystrokes therefore come from the BIOS Data Area, not from the debugger.
* **`D` translation (`[Established]`):** the live `D <seg>:<off> <len>` only moves the debugger's data view; the transport rewrites it as `MEMDUMPBIN <target> <len hex> <host path>` and reads the host file back.

---

## 2. Emulator Constraints

| Probe | Observed result |
|---|---|
| `[cpu] core = dynamic` + repeated `VRT` | emulator aborts with `run out of cacheblocks` |
| `[sdl] output = opengl` + debugger command with a Mode 13h guest | emulator exits `0xC0000409` (`STATUS_STACK_BUFFER_OVERRUN`) |
| `VRT` after `CTRY.FLM` playback starts (`core = normal`, `output = surface`) | emulator exits `0xC0000409` on the next `VRT` |
| `MEMDUMPBIN` of `DGROUP` or low memory while LZEXE unpacks (≈ first 2 s) | guest spins on `Illegal Unhandled Interrupt Called 6`; a later read can kill the emulator |
| `autotype` queueing several keys at boot | only the earliest key survives; the dialog discards keys queued before it opens |
| BIOS Data Area writes (`0040:001E` + tail `0040:001C`) while the emulator free-runs | works: the guest's `INT 16h` consumes them, advancing the head pointer at `0040:001A` |
| `EXEC PING` | rejected; `PING` is a bare verb only (§ 1) |
| `BPIO 3DA` | error; the port must be written as four hex digits, `BPIO 03DA` |
| `MEMDUMPBIN A000:0000 64000` | dumps 409,600 bytes: lengths are hex, so `64000` is `0x64000`; use `FA00` for one Mode 13h page |
| `R`, `REGS`, or `SR` to read a register | `R`/`REGS` are not recognized and `SR` only sets one; there is no register read (`DS` comes from `--dgroup-segment`, § 3 step 6) |
| An address with an expression, e.g. `0C10+00` | rejected; pass a literal `seg:off` |
| `MEMDUMPBIN` to a quoted, backslashed, or not-yet-existing path | fails; use an unquoted forward-slash path whose parent directory already exists |

Response matching compares the id token exactly (`transport.py`): a prefix test would take `BEGIN 10 OK` as the reply to request 1.

**Code addresses are seg:off views of one linear address.**
The unpacked image has `CS = 0`, the captured session loads it at paragraph `0x0824` ([`palette-fade.md`](palette-fade.md)), and the saved memory dumps use other segment bases, so the same instruction can appear as different `seg:off` pairs.
For example the SOD dispatch table is image offset `0x8246` and `0F17:1316` in [`sod-vm.md`](sod-vm.md); with the image at `0x0824` both are linear `0x10486`, which a debugger whose `CS` is `0x1048` shows as `1048:0006`.
A breakpoint copied from a dump without this conversion lands on the wrong bytes.
Convert to linear before comparing a dump address with a live one (`[Supported Inference]`, arithmetic from the load segment).

Consequences for the parity profile (`dosbox-parity.conf`):

* `core = normal` — the dynamic recompiler cannot survive the stepping the harness needs.
* `output = surface` — the OpenGL renderer dies when the debugger touches a Mode 13h guest.
* no `autotype` line — the dialog is driven by the controller instead.
* `MEMDUMPBIN A000:0000 FA00` is the only access used before the load finishes; it is safe from boot and is what lets the harness wait for the dialog without touching `DGROUP`.

The load lockout itself is recorded in [`memory.md` § 3.4](memory.md#34-lzexe-unpack-lockout--mem-unpack-lockout).

---

## 3. Working Protocol

The retired DOSBox-X harness implemented the steps below in its capture session, `session.py` (settle, keys, trap, callback lifetime, teardown), over the operations seam in `transport.py`; both are gone, and what the harness established is in [`dosbox-x-legacy.md`](dosbox-x-legacy.md).
Current captures run as plans ([`plan.py`](../../python/stunt_reel/tac/plan.py), [ADR 0025](../../docs/adr/0025-capture-runs-are-plans-not-sessions.md), [`capture-dosbox-automation.md`](capture-dosbox-automation.md)) with [`emulator.py`](../../python/stunt_reel/tac/emulator.py) (launch, stop, port) and [`staging.py`](../../python/stunt_reel/tac/staging.py) (mount and conf); [`framebuffer.py`](../../python/stunt_reel/tac/framebuffer.py) is the capture sampler and artifact writer, and [`python/scripts/capture_playone_reference.py`](../../python/scripts/capture_playone_reference.py) only formats progress.

1. **Wait for the dialog with framebuffer dumps only.**
   The page sequence at boot is DOSBox-X splash (41 indices) → blank (1) → two graphics pages (5, 6) → the `LOAD FILM` dialog (6 indices, static).
   Return once at least three distinct pages have been seen and the page has been identical for five consecutive dumps; up to 600 dumps.
   No debugger command that touches guest memory is issued before this point.
2. **Drive the dialog through the BIOS ring buffer** ([`navigation.md` § 4](navigation.md#4-keyboard-architecture--input-injection)): `c` (prefix jump to `CTRY.ALL`), `Down` (`CTRY.FLM`), `Enter` (confirm).
   The keys are written to `0040:001E`/`0040:001C` while the emulator free-runs; stepping would stop the modal loop from reaching `INT 16h`.
3. **Arm the frame trap:** `BP 0D51:0C5E`, the post-retrace loop boundary (`# [MEM-VSYNC-03DA]`; the address's static meaning is an open conflict, see [`memory-map-runtime.md`](memory-map-runtime.md#-mem-vsync-03da)).
   Every `RUN` then stops at the next rendered frame.
4. **Sample one frame per trap hit:** `RUN`, then `MEMDUMPBIN A000:0000 FA00 <scratch>` (`[Established]`: playback scans out the Mode 13h page at `A000:0000`, and `VGA MODE` reports `disp-start=0h`; the 64000-byte page is written under an upper-case DOS 8.3 name).
   A page is recorded when it differs from the previous page and carries at least 20 distinct palette indices — the dialog and load screens use six.
   Frames are named `tick_NNNN.idx` by capture order (a file name only, not a tick).
5. **Record the live DAC palette** per frame with `VGA DACPAL` (`[Established]`: 8 entries per line as 6-hex-digit RGB triples in 6-bit DAC units, scaled to `0..=255` before the luminance comparison; the scaling and its difference from the renderer's authored palette are in [`palette-and-shading.md` § 1.1](../formats/concepts/palette-and-shading.md#11-vga-hardware-dac-principles)), writing `palettes_NNNN.json` alongside.
6. **Tag each recorded frame with the film clock:** while the guest is still halted at the trap, read the two words `DS:0x4896` (`film_tick`, `# [MEM-FLM-TICK]`) and `DS:0x22B8` (`global_tick`; evidence for both: [`memory.md` § 3.2](memory.md#32-tick-counter-evidence)) and store them in the frame's `meta.json` entry.
   The debugger has no register read, so `DS` is the T11-observed `0x1575` (`--dgroup-segment` overrides it).
   `stuntreel parity` compares each capture against the render at its `film_tick` (a capture with `slot_clock` and `slot_ticks`: at its `render_tick`, § 4).
   The two words are not a constant offset apart, so `global_tick` cannot stand in for `film_tick`.

The camera rig and actor table are deliberately **not** read during the loop: they are not needed for the reference rasters, and each extra guest-memory access is another chance to trip the emulator.
The two tick words are the exception, read once per recorded frame because parity cannot align a capture without them.

---

## 4. Observed Results

* `mise run capture-ref` records **140 consecutive `CTRY.FLM` frames**, each `A000:0000` page being 64,000 bytes; wall time ≈ 26 s including emulator launch.
* The dialog page carries 6 distinct palette indices; film frames carry 33–84.
* `stuntreel parity` over those 140 frames reports finite per-frame scores and `unmatched: 0`; the first contact sheet's reference panel shows the film's opening shot (airfield, hero aircraft, player HUD), not the dialog.
* **First-frame offset (`[Bounded Observation]`):** the first recorded frame carries the player's HUD timecode `00:00.08`, i.e. one render-loop iteration into the film, so reference ordinal 1 sits ≈ 65 ms after film time zero.
* **Another film (`[Established]`, `INTRO.FLM` captured 2026-10-22):** `mise run capture-ref -- --film <path to X.FLM>` (default `CTRY.FLM`).
  `PLAYONE.EXE` takes no film argument and its listbox only jumps by first letter, so the script stages the demo's engine files (`DRIVER*.BIN`, `GAME.CFG`, `INSTALL.CFG`, `PFONT.BIN`, `PLAYONE.EXE`, `VDATA.BIN`) and a `VAULT` holding only that film's `.FLM` and `.ALL` under `build/parity/stage/<name>-<label>/` (`label` is the capture pid plus a per-run counter), writes a conf that mounts it (`build/parity/stage/stage-<name>-<label>.conf`), and removes both when the run ends, and always sends `<first letter>`, Down, Enter.
  `meta.json` records `film`, `flm_bytes` and `flm_sha256`; renders record `film`, `flm_bytes` and `flm_sha256` in `render.json`, and `all_sha256` when the scene read an archive (not a `--game` tree or a single model), and `parity` refuses to score when the two film identities conflict ([`report-fields.md`](../parity/report-fields.md), `archive_conflict_waived`).
  The output defaults to a new `build/parity/captures/<film name, lower case>/<date>-<checkout>-<film hash>`, and an existing non-empty `--out` is refused (ADR 0022).
  Capture stops by itself: after 3 consecutive frames at one film clock (a held last picture), or after 300 trap hits with no new film frame once frames exist (the film faded to black or returned to the dialog); `--max-frames` (default 2000) is only a cap.
  A crashed or interrupted run still writes no `meta.json`.
  Since [ADR 0036](../../docs/adr/0036-worktrees-reach-shared-state-by-configuration.md) the stage is `<data root>/stage/<name>-<label>/` with its `dosbox.conf` inside, and a capture lands in `<data root>/captures/<film>/frames` (ADR 0028).
* **`INTRO.FLM` capture (`[Bounded Observation]`):** 213 frames in about 2 minutes 10 seconds, film ticks 769 to 3,640 (one frame per 11 ticks).
  Nothing was captured for ticks 0 to 768 (`[Hypothesis]`: those pictures have fewer than 20 distinct colours, the harness's film-content threshold, or the page did not change between trap hits), and the film's last 180 ticks (to 3,822) were not captured (the fade to black).
  The sky index measured from the first frame is 229, not CTRY's 233.
* **Capture runs are not repeatable to the tick (`[Bounded Observation]`, four runs, 2026-10-22):** the first frame's `film_tick` was 10, 10, 9, 9 and later frames differ by 0 to 2 ticks between runs, so `film_tick` tagging is what makes runs comparable (see `../parity/evidence-limits.md` § 3).
* **The rewritten capture session verified live (`[Bounded Observation]`, 2026-10-25):** `mise run capture-ref -- --out build/tmp/live-capture-ctry` wrote 124 frames (249 files) and held the clock at 1342; a second run wrote 122 frames.
  The two runs shared 11 tags and the page at a nominally equal tag can differ, consistent with the repeatability bullet above: byte identity across captures is not an invariant, only the writer format and the `film_tick` tags are.
  Both captures score in the stored reference's band against the same render directory (mean SSIM 0.798 and 0.794 vs 0.793; IoU 0.978 for all three).
  The light probe sampled ticks 21 and 51, printed its `[shot]` lines and wrote 61,440-byte segment dumps.
* **Which tick a page shows can change with the capture's settings (`[Bounded Observation]`, LOCATION, 2026-11-23).**
  Some captured frames match our render best one or two ticks off the `t - 1` lag below: 157 of LOCATION's 732 scored frames gain 0.02 SSIM or more at an offset in -2..+2.
  Repeat captures of one configuration replayed them in the recaptures compared on 2026-11-23: a stubbed Patch 3 recapture was index-identical to the reference on 745 of 745 frames, `emu_frame` included (a later recapture, 2026-11-28, took 59 pages 1 to 4 emulated frames later from page 549; [`metric-bench.md` § 2.2.1](../parity/metric-bench.md#221-recapture-noise-of-the-reference-films)).
  A capture with other settings (sound kept, or the unpatched build) holds a different page at many shared tags, and there the reference's offset rarely recurs: of the reference's gainers with a decidable offset whose page at that tag differs from the other capture's by over 100 pixels (rows 0..184), outside the canyon run, the offset recurs on 4 of 32 (Patch 3 with sound), 4 of 61 (unpatched with sound) and 4 of 53 (unpatched, stubbed), the other capture preferring offset 0 on nearly all the rest.
  Where the pages match, the offset recurs, so for those frames this test cannot tell the capture's timing from the film.
  The canyon run, ticks 6700 to 7400, is the exception: its offset recurs on 7 of 9 such differing frames across the three captures, and no pair prefers a different one there ([#1029](https://github.com/neilsh/stunt-reel/issues/1029)).
  The offset's sign follows where the frame falls in its tick, by a local fit of `film_tick` to `emu_frame` (ten frames either side, the frame left out): a frame early in its tick (the tag over 0.3 ticks ahead of the fit) gives 19 negative and 3 positive offsets of 69 frames, one late in its tick 2 negative and 12 positive of 83, in the same direction in every capture tested; most frames keep offset 0 at any phase.
  Neither relabelling each frame to its emulator-time tick nor rendering it at its emulator-time phase raises the seven-film mean.
  That the scene is drawn at a clock that varies around the tag with the frame step's timing is `[Bounded Observation]` on CTRY ([`film-load.md`](film-load.md) § 5) and `[Hypothesis]` elsewhere; the slot words below date it ([#1163](https://github.com/neilsh/stunt-reel/issues/1163)).
  The code allows it: the film step sets the slots' fraction from the clock it reads before the render, and the HUD reads the clock again after it; under DOSBox-X's debugger the two differ by 2 to 4 ticks on most of CTRY's drawn frames, and on all 23 of CTRY's padded-archive viewpoint pages the own and padded captures' slot words put their scenes a tick apart at one tag, the slot clock being the film step's own reading in DOSBox-X's runs ([`film-load.md`](film-load.md) § 5).
  LOCATION's frames were not dated this way.
  _Source: [a frame's off-model tick changes with the capture's settings](../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-a-frames-off-model-tick-changes-with-the-captures-settings), [the offset's sign follows the frame's phase within its tick](../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-the-offsets-sign-follows-the-frames-phase-within-its-tick) and [rendering each frame at its emulator-time phase](../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-rendering-each-frame-at-its-emulator-time-phase)._
* **End-hold crash (`[Bounded Observation]`):** 3 of 4 later full-length runs (`--max-frames 140`) lost the connection (`WinError 10054`, emulator still running) around capture 131 to 133 of 140, after the film had reached its final tick 1342 and was holding; no `meta.json` was written, so the run left frames but no usable set.
  One run also timed out waiting for the emulator to dial in (a stale `dosbox-x.exe` from an earlier killed run held the control port; kill it first).
  Capturing only to the end of the film (`--max-frames 124` reached tick 1342 once) completed both times.
  Frames are only written to `meta.json` at the end of a run, so a crashed run is unrecoverable by design.
* **3D viewport is 185 rows (`[Supported Inference]`):** with `CTRY.FLM` playing, the VM work segment (`0x1DF8`) holds `0x41C8 = 160` and `0x41CA = 92` (one session, frame 6): a projection centre at column 160, row 92 of 200, not row 100.
  Row 92 is the middle of a 185-row viewport above the 15-row button bar.
  Rendering the scene into the top 185 target rows with the vertical focal scale kept raised `CTRY` `mean_ssim_scored` from 0.662 to 0.689 (183 rows: 0.689, 187: 0.686, 180: 0.662, 190: 0.681), so the optimum sits at the memory-read value.
  Not found in the disassembly; the setter is unidentified.

* **The page shows the state one slot pass back (`[Bounded Observation]`, all seven reference films, 2026-11-27).**
  The window pass reads the slot pass's clock (`DS:0x4220` on Patch 3, `0x489A` unpatched) and the ticks word (`DS:0x1C62`, `0x22DC`) in the step that reads the page, and `meta.json` records them per frame as `slot_clock` and `slot_ticks`.
  Since #1360 it also records the words it read at the emulated frame before, as `prev_slot_clock` and `prev_slot_ticks`; a capture made before then lacks them; `mise run video-derive -- prev-words <film> --out DIR` derives them from the film's video log into a copy of the pinned capture, and `--replace` swaps that copy into the capture store; LOCATION's reference carries them since #1353, and the scorer reads them for the bank span a page's render tick is drawn at ([`angle-bank.md` § 4.1](angle-bank.md#41-the-arm-the-reference-recording-draws)).
  Pages score best, on each film's mean, against the state at `slot_clock - slot_ticks`, the clock of the slot pass before the one the words name ([`film-load.md` § 5](film-load.md#5-what-a-drawn-frame-steps)), and the scorer pairs it with render tick `slot_clock - slot_ticks + 1`, the store keying state `T - 1` at `T`.
  `slot_clock` is the tag or one below it and `slot_ticks` is 0, 1, 2 or 3 (on LOCATION: 0 on 280 of 745 pages, 1 on 446, 2 on 19), so the state differs from the tag's `t - 1` by -2 to +1 on 236 of LOCATION's 745 pages (161 of INTRO's 347).
  Scored this way the seven films gain 0.0013 to 0.0189 SSIM against the tag pairing (+0.0132 over their 1,687 scored frames), and the variants dated by the HUD tick, or by the last slot clock at or below it, score lower on four of the five films that have them and the same on the fifth (TRAINTNL, equal to four places).
  The cause of the ticks word's values is `[Hypothesis]`: passes run per emulated frame, 70 of which fall in 50 ticks, so two passes in one tick give 0 and a tick no pass fell in gives 2 or more.
  A capture without the words (any made before 2026-11-27) is scored at its tag, which is the `t - 1` bullet below.
  _Source: [pair a page by the slot clock minus the ticks word](../../work/2026-11/1163_pair-by-slot-clock/journal.md#2026-11-27-pair-a-page-by-the-slot-clock-minus-the-ticks-word)._
* **A page read after its own pass's copy shows the slot clock (`[Established]` for the two paths of `0x49F9`, read statically; `[Bounded Observation]` for the pages, one full-rate recording each of LOCATION and INTRO, one Windows lavapipe render, 2026-11-29, [#1232](https://github.com/neilsh/stunt-reel/issues/1232)).**
  When `DS:0x488A` is nonzero, the per-frame call `0x49F9` runs the film step `0x3A72`, the slot pass `0x13EA`, which writes the words, the render step `0x0EE9`, then `0x31C0`, which calls `[0x2242]`, the driver entry `0x738C` that swaps the composed buffers and copies one to `A000` ([`capture-dosbox-automation.md` § 4.3](capture-dosbox-automation.md#43-the-render-path-and-segments)).
  When it is zero, `cmp word [bx+2],0` / `je 4A4Fh` (`0x4A01`, `0x4A05`, `BX = 0x4888`) jumps straight to `call 31C0h`: the swap and copy with no film step, slot pass or render.
  `0x488A` is a segment word (`mov es,[488Ah]` at `0x38FC`, `mov ds,[488Ah]` at `0x391F`) that `0x3950` and `0x3964` clear beside a call of `0x81A3`; that it stays nonzero through playback is `[Supported Inference]`, not read on these recordings, so this branch is not excluded on any frame.
  So, on the first path, the words name a pass before its picture is on screen, and a read between the copy and the next call's slot pass sees the words over the picture they name, `[Supported Inference]` from that order.
  Such a read repeats the previous frame's words while the picture has changed (a stale row); the `0x4A05` branch could also give one, copying the other buffer with no new words, though the stale rows below match a newer state (`slot_clock`), not an older one.
  On the recordings' new pictures (rows 0..178 changed, held and palette-lag frames left out), stale rows with `slot_ticks` 1 match the render best at `slot_clock` on 10 of LOCATION's 11 and 4 of INTRO's 5, against `slot_clock - slot_ticks` on most other rows (LOCATION 4,708 of 5,136 where one pass ran between the reads).
  LOCATION's pages 2003 and 2080, which score 0.6911 and 0.6954 as paired and 0.8890 and 0.8902 a tick later, are two of the 11; LOCATION's 1321, 2003 and 2080 are the three of the seven films' 1,875 pinned pages that are stale with a nonzero ticks word, which the frame's own words cannot show.
  INTRO's 1343, 1508 and 2696 are not stale.
  1343 and 2696 lie in ticks 1300..1349 and 2650..2799, where most new pictures with a peaked score curve match our render a tick or more later at either ticks word (0 or 1), so the offset there lies between the slot clock and our scene ([`film-segments.md` § 2.3](../parity/film-segments.md#23-montage-frames)), not in which pass the words name.
  1508 does not: in ticks 1500..1549 7 of 12 such pictures match best at ADR 0057's tick; the words' dating is ruled out for it on one ground, that its best state, tick 1509, is one no slot pass had reached when it was read, so it is late against our render at that frame, cause open.
  A pairing that uses the previous frame's words is proposed against ADR 0057 in [#1232](https://github.com/neilsh/stunt-reel/issues/1232), not adopted.
  _Source: [a page read after its own pass's copy shows the slot clock](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)._
* **The captured page lags the film clock by one tick (`[Bounded Observation]`).**
  The page captured for clock `t` matches the scene at `t - 1` on most pages; the bullet above dates the others.
  The cause is open; two readings stand, neither read in code nor isolated by a run: `[Hypothesis]` the frame step reads the film clock for its draw before the 50 Hz interrupt increments it once more ([`memory.md` § 3.2](memory.md#32-tick-counter-evidence)), so the trap reads a clock one tick ahead of the page it shows; `[Hypothesis]` the debugger's late, wall-paced tags ([`dosbox-x-legacy.md` § 5](dosbox-x-legacy.md#5-measured-behaviour)), though the late tags measured there were 7 to 10 ticks, not one.
  _Source: [the cause of the one-tick page lag is open](../../work/2026-11/472_research-contradictions/journal.md#2026-11-13-the-cause-of-the-one-tick-page-lag-is-open)._ Copying every rendered file one tick back (`tick_t` to `tick_{t-1}`, official scorer) raised `mean_ssim_scored` CTRY 0.7713 to **0.7732** and INTRO 0.6775 to **0.6793**; a two-tick shift gives 0.7723 and 0.6773, so one tick is the match, not a monotone blur. The gain concentrates on the fast-cut montage: +0.0126 over the 19 frames at ticks 1290 to 1500, +0.0027 over the 28 at 2600 to 2900, +0.0009 over the other 161. `headless.rs` now samples the scene at `tick - 1` while keeping the requested file name, so parity frames and the palette sidecar describe the page the original displays. Fresh release renders: CTRY **0.7732** (IoU 0.978 to 0.9783), INTRO **0.6799** (IoU 0.9194 to 0.9205, index agreement 0.503 to 0.535).
* **The page phase is a whole tick (`[Bounded Observation]`).**
  Shifting the sampled scene by fractions of a tick around that offset (`mean_ssim_scored`, CTRY / INTRO): -0.5 0.7718 / 0.6774, -0.25 0.7731 / 0.6776, 0 0.7732 / **0.6799**, +0.25 0.7723 / 0.6762, +0.5 0.7711 / 0.6778.
  Zero peaks on both films, so the page corresponds to the state at an integer `t - 1`.

_Found 2026-10-22; see the [parity log](../../work/2026-10/parity-log/log.md)._

---

## 5. Failure Signatures

| Message | Meaning |
|---|---|
| `LOAD FILM dialog never settled after 600 dumps` | the dialog never painted, or the page kept animating; the emulator is not where the harness expects |
| `no new frame after N trap hits (… dominant index M)` | the film never started (wrong list selection) or ended; `M` distinguishes a static UI page from a blank one |
| `emulator exit status 3221226505` | `0xC0000409` crash — a debugger command was issued while the guest was in a state this build cannot step (see § 2) |
| `DOSBox-X command error … *** Debugger command not recognized` | a shell command (`AUTOTYPE`, `MOUNT`, …) was sent through `EXEC`; only debugger verbs are valid |

---

## 6. Speed and Configuration Experiments

See [`capture-speed.md`](capture-speed.md): the per-frame cost is wall-paced (0.25 s per frame, 4 s of boot), no DOSBox-X setting, `turbo` or frame sampling cut it, eight captures at once keep the tick spread within 0 to 2 ticks on an idle machine, and `nosound` freezes the film clock.
A different emulator, dosbox-automation, was evaluated for deterministic video capture: [`capture-dosbox-automation.md`](capture-dosbox-automation.md).

## Ruled out

- **A second slot pass after the words are read, as the cause of LOCATION 2003's and 2080's later state.**
  Their rows repeat the previous frame's words, so no slot pass ran between the two reads; they match the named pass's own state, as a copy after its words were written gives, and not an older one, as the `0x4A05` branch's copy alone would (that branch is not excluded on these frames; section 4; [journal](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)).
- **The slot words' dating as the cause of INTRO 1343's and 2696's later state.**
  Their neighbours in the same runs match a later render tick at either ticks word (section 4; [journal](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)).
- **The slot words' dating as the cause of INTRO 1508's later state.**
  Its best state, tick 1509, is one no slot pass had reached when it was read; its neighbours mostly match at ADR 0057's tick (section 4; [journal](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)).
- **Pairing every page by the previous frame's slot clock.**
  It scores below ADR 0057's rule on both recordings, losing where two passes ran between the reads (section 4; [journal](../../work/2026-11/1232_slot-page-offset/journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late)).

## Open questions

1. Whether the stale-page pairing proposed on [#1232](https://github.com/neilsh/stunt-reel/issues/1232) amends ADR 0057 (the owner's call).
2. What puts INTRO's scene a tick or more ahead of our render at ticks 1300..1349 and 2650..2799 ([`film-segments.md`](../parity/film-segments.md) § 2.3 and § 2.1), and at INTRO 1508, where its neighbours do not share the offset.
3. Whether `DS:0x488A` is ever zero during playback, sending a frame down the `0x4A05` branch.
4. Whether a read after the copy can follow another such read, which the words cannot tell from ADR 0057's case.
5. The cause of the one-tick page lag before the slot words (section 4).
