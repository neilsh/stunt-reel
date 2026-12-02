---
summary: "What the retired DOSBox-X capture harness established, for reading old captures: link framing, debugger verbs and crash constraints, the session protocol, late wall-paced tags, speed tests and where a capture ends."
sidebar_label: "Retired DOSBox-X harness"
---
# `PLAYONE.EXE`: The Retired DOSBox-X Capture Harness

Capture, probing and `make-all` run as plans on dosbox-automation ([ADR 0025](../../docs/adr/0025-capture-runs-are-plans-not-sessions.md), [`capture-dosbox-automation.md`](capture-dosbox-automation.md)).
This note keeps what is specific to DOSBox-X `2026.10.01` and `dosbox-x-mcp-server` `0.1.2`, so a reader of an old log row, a `references.toml` pin or a capture made before the switch can interpret it.
The harness code (`transport.py`, `session.py`, `vsync.py`, `client.py`, `ensure_dosbox.py`, the `mcp` and `ensure-dosbox` tasks) exists through commit `81724a6`; `git show 81724a6:python/stunt_reel/tac/transport.py` recovers it.
_Source: the harness note and its speed experiments, which this note merges, kept verbatim in [`work/2026-12/1504_dosbox-x-notes/`](../../work/2026-12/1504_dosbox-x-notes/README.md)._

DOSBox-X is back for one job: breakpoint plans (`mise run debug-x`), whose mechanics and costs are in [`debugger-plans.md`](debugger-plans.md).
Which film state a captured page shows, the one-tick lag included, is in [`page-timing.md`](page-timing.md).

Findings about `PLAYONE.EXE` itself stay in [`memory.md`](memory.md), [`palette-fade.md`](palette-fade.md) and [`capture-dosbox-automation.md`](capture-dosbox-automation.md).
One correction applies: `0F17:0C5E` is the `ret` of `set_palette` (image `0x7B8E`), not a post-retrace loop boundary ([`capture-dosbox-automation.md` § 4.3](capture-dosbox-automation.md)).
Whether the debugger's `0D51:0C5E` breakpoint named the same bytes is unresolved: its linear address `0xE16E` maps to another image offset under each recorded load base.
The trap below stopped at "the next slice" in practice, not at that address (§ 5).

---

## 1. Control Topology

* **Direction (`[Established]`):** `[dosbox] mcp_server = <port>` makes DOSBox-X a TCP **client** that dials the controller.
  The controller listens (`ListenTransport`).
  A capture bound port 0 and passed the port with `-set "dosbox mcp_server=<port>"` ([ADR 0021](../../docs/adr/0021-capture-chooses-its-control-port.md)).
  `[debugger] mcp_server` did nothing: a launch carrying only it did not dial within 60 s (`[Bounded Observation]`, 2026-10-29).
* **Framing:** `REQ <id> <command>` answered by `BEGIN <id> OK|ERR`, body lines, `END <id>`.
  `PING` and `BREAK` are bare verbs; everything else is `EXEC <debugger command>`.
  Response ids were matched exactly (a prefix test takes `BEGIN 10` for request 1).
* **No key command:** `EXEC AUTOTYPE` is rejected with `*** Debugger command not recognized`; no debugger verb queues a guest keystroke.
  Keys came from the BIOS Data Area: bytes at `0040:001E`, tail `0040:001C`, head at `0040:001A`, written while the emulator free-ran, consumed by the guest's `INT 16h` ([`navigation.md` § 4](navigation.md#4-keyboard-architecture--input-injection)).
* **`D` translation:** the live `D` only moves the debugger view, so the transport rewrote it as `MEMDUMPBIN <target> <len hex> <host path>` and read the file back.
* **Windows ports:** port 58991 once failed with `WinError 10013` because it sat in a Hyper-V/WSL excluded range (58949 to 59048).
  The MCP server prefers 58991 and falls back on any bind error, so a conf pin could dial a port nothing held.
* **MCP registration:** `mise run mcp` launched `dosbox-x-mcp-server` over stdio; `mise run ensure-dosbox -- --mcp-port <port>` started DOSBox-X dialling it, registered as the `mcpServers` entry `dosbox-x`.

## 2. Debugger Commands

| Command | Notes |
|---|---|
| `SM seg:off b…` / `SR` | write memory / set a register. `SM` parses tokens as expressions: bytes `AF`, `CF`, `DF`, `AC` read as flag names (zero), so write `0AC`. `SR` only sets. |
| `BP seg:off`, `BPINT`, `BPIO 03DA`, `BPDEL` | breakpoints. Port must be four hex digits. |
| `RUN`, `RUNWATCH`, `VRT` | resume; `VRT` runs to the next vertical retrace. |
| `MEMDUMPBIN <seg:off> <len hex> <path>` | length is hex: `64000` is `0x64000` (409,600 bytes); one Mode 13h page is `FA00`. Unquoted forward-slash path, parent must exist. |
| `VGA MODE\|CRTC\|DAC\|DACPAL\|SEQ\|GC\|DRAW` | `DACPAL`: 8 entries per line, 6-hex-digit RGB in 6-bit units. |
| `INP`, `OUTP`, `OUTW`, `OUTD <port> <data>` | port I/O. `OUTP 21 FF` masks every IRQ and freezes the film clock. |
| `EV cs ip ss sp ax …`, `CPU`, `TIMERIRQ`, `LOG`, `FM` | register read via `EV`; others unprobed. |

Not accepted: `R`/`REGS`, an address expression such as `0C10+00` (pass a literal `seg:off`), a quoted, backslashed or missing-parent dump path, `EXEC PING`.

**Code addresses are seg:off views of one linear address.**
The image loaded at paragraph `0x0824` in DOSBox-X ([`palette-fade.md`](palette-fade.md)), so image `0x8246`, the SOD dispatch table, appeared as `0F17:1316`, linear `0x10486`, shown by a debugger with `CS = 0x1048` as `1048:0006`.
Convert to linear before comparing a dump with a live address; a breakpoint copied without converting lands on the wrong bytes (`[Supported Inference]`, arithmetic from the load segment).

## 3. Emulator Constraints

| Probe | Result |
|---|---|
| `core = dynamic` with repeated `VRT` | aborts, `run out of cacheblocks` |
| `[sdl] output = opengl` and a debugger command in Mode 13h | exit `0xC0000409` (`STATUS_STACK_BUFFER_OVERRUN`) |
| `VRT` after `CTRY.FLM` playback starts (`core = normal`, `output = surface`) | exit `0xC0000409` on the next `VRT` |
| `MEMDUMPBIN` of `DGROUP` or low memory during the LZEXE unpack (first ~2 s) | guest loops on `Illegal Unhandled Interrupt Called 6`; later reads can kill the emulator ([`memory.md` § 3.4](memory.md#34-lzexe-unpack-lockout--mem-unpack-lockout)) |
| `autotype` with several keys at boot | only the earliest key survives; the dialog discards keys queued before it opens |
| BDA writes while the emulator free-runs | work (§ 1) |

The parity profile (`dosbox-parity.conf`) therefore used `core = normal`, `output = surface`, no `autotype`, and read only `MEMDUMPBIN A000:0000 FA00`, safe from boot, until the dialog settled.
A relative `mount` path failed twice in parallel runs: use an absolute path and no `-defaultdir`.
`-time-limit N` is a wall-clock cap (the harness then reported a lost socket and wrote no `meta.json`), not a stuck-clock detector; `-fastlaunch` saves 0.3 to 0.4 s.

## 4. The Session Protocol

1. Wait for the dialog on page dumps only: splash (41 indices), blank, two graphics pages, then the six-index `LOAD FILM` dialog; settle after three distinct pages and five identical dumps (up to 600).
2. Keys: first letter of the film, `Down`, `Enter`, through the BDA.
   `PLAYONE.EXE` takes no film argument and its listbox only jumps by first letter, so `capture-ref --film` staged the demo's engine files with a `VAULT` holding only that film's `.FLM` and `.ALL`.
3. Arm `BP 0D51:0C5E` (`# [MEM-VSYNC-03DA]`, whose static meaning is an open conflict: [`memory-map-runtime.md`](memory-map-runtime.md#-mem-vsync-03da)) and sample once per `RUN`.
4. Dump `A000:0000` (`VGA MODE` reported `disp-start=0h`); record a page when it differs from the last and has at least 20 distinct indices (dialog and load screens have six, film frames 33 to 84), named `tick_NNNN.idx` by capture order.
5. `VGA DACPAL` per frame, scaled from 6-bit to `0..=255` ([`palette-and-shading.md` § 1.1](../formats/concepts/palette-and-shading.md#11-vga-hardware-dac-principles)), as `palettes_NNNN.json`.
6. Read `film_tick` (`DS:0x4896`) and `global_tick` (`DS:0x22B8`) at the trap ([`memory.md` § 3.2](memory.md#32-tick-counter-evidence)); they are not a constant offset apart.
   **`DS = 0x1575`** in DOSBox-X (image at paragraph `0x0824`); dosbox-automation uses `0x0F46` (image at `0x01F5`).
   The debugger had no register read, so `--dgroup-segment` overrode it.

The camera rig and actor table were deliberately never read: the rasters do not need them, and each guest-memory access was another chance to trip the emulator.
Capture ended after 3 frames at one film clock, or 300 trap hits with no new film frame (`END_IDLE_HITS`); `--max-frames` (default 2000) capped it.
`meta.json` was written only at the end, so a crashed run left frames but no usable set.
_Source: [harness protocol](../../work/2026-12/1504_dosbox-x-notes/capture.md#3-working-protocol)._

## 5. Measured Behaviour

Items below are `[Bounded Observation]` unless tagged otherwise.

* **Speed:** 140 `CTRY.FLM` frames in about 26 s; `INTRO.FLM` 213 frames in about 2 min 10 s (ticks 769 to 3,640, one frame per 11 ticks; nothing below tick 769, `[Hypothesis]` fewer than 20 colours, nor the last 180 ticks' fade; sky index 229, not CTRY's 233).
  On `vault-balloon` (112 frames, 16 cores at 70 to 90% load, so seconds are indicative), launch to the first frame took about 4 s, then 0.25 to 0.26 s per frame in every configuration, nearly all of it waiting on DOSBox-X.
  After the last raster the 300 idle hits added 0 to 30 s.
  On a machine at 18 to 31% CPU, eight parallel captures (own port, stage and `--out` each) finished in 64 s with the tick spread within 0 to 2, no stuck clock and no dip over 5 ticks, about 450 films per hour of a 112-frame film against 64 to 95 serial; wall time per film was bimodal (35 to 45 s or 60 to 64 s), cause unknown.
  None of the settings tried changed the per-frame cost: window size, frameskip, `core = dynamic`, `cycles = max` (neither crashed on this short film), `priority`, core pinning.
  _Source: [speed experiments](../../work/2026-12/1504_dosbox-x-notes/capture-speed.md#1-experiments)._
* **`turbo`:** guest time ran 5 to 20 times faster than the wall clock but each frame still cost 0.25 s, so frames fell 57 to 150 ticks apart; pages at equal ticks differed more than baseline pairs (about 18% of pixels against 7%), and `core = dynamic` with turbo never settled the dialog.
* **Frame sampling does not thin frames:** a stride of trap hits between dumps (`--sample-frames`, removed) still captured 112 frames 10 to 11 ticks apart, because guest time follows the host clock through every round trip.
* **Not repeatable:** first-frame `film_tick` 10, 10, 9, 9 in four `CTRY` runs and 6 to 8 in four idle `vault-balloon` runs, later frames 0 to 2 ticks apart, 93 of 112 pages differ between two baseline runs, mid-run dips of about -28 ticks under load.
  Two `CTRY` runs scored in the stored reference's band (mean SSIM 0.798 and 0.794 against 0.793).
  `film_tick` tagging is what made runs comparable.
* **The debugger does not halt the guest** (`vault-balloon`, 18 runs on a mostly idle machine).
  Every verb is answered at a slice boundary about 50 ms apart (20 verbs took 1.01 s and 54 ticks); a RUN is "the next slice", and `0D51:0C5E` was the stop address in none of 30 stops.
  Guest time follows the host wall clock (49.3 ticks per host second paused, and 5 extra ticks at the next RUN whatever the pause), so `cycles`, the core and `turbo` cannot change the cost per frame.
  A 64,000-byte dump costs one slice (5.75 ticks, sd 0.47).
  Tags are therefore late: a baseline page matched a deterministic stepped page 7 to 10 ticks earlier than its tag (5 of 5 sampled frames in each of two runs); the midpoint of the clock reads around a dump bounds the tag within 3 ticks.
  Whether these late tags, 7 to 10 ticks rather than one, cause the one-tick page lag the renderer bakes in (`capture_tick` in `crates/stunt-cli/src/playback.rs`) is open ([`page-timing.md` § 1](page-timing.md#1-the-one-tick-page-lag)).
  _Source: [tick lag](../../work/2026-12/1504_dosbox-x-notes/capture-speed.md#2-tick-lag-cause-and-a-deterministic-stepper)._
* **Stuck clock:** `sbtype = none` with `nosound = true` froze the film clock at 14650 with global tick 0 and a 3-frame capture.
  A validity check on tick advance and frame count rejects it.
* **Deterministic stepper (never built):** `OUTP 21 FF` masks every IRQ (injecting `INT 8` advanced the clock on about 1 of 14 tries); then per frame `SM 1575:4896` with the tick and fraction words, `RUN` and dump until two dumps match (3.2 runs on average; a fixed 3 gave 225 of 418 identical), `VGA DACPAL`, read the clock back.
  Two runs of 211 frames were 211 of 211 identical at 0.58 s per frame, the page for clock T showing HUD timecode T x 0.02 s, with no audio or keyboard; the schedule must ascend.
  Film end, exit, `INTRO.FLM` and `CTRY.FLM` were not tried, and about 100 pixels differed from free-run pages (probably the cursor; unchecked).
* **End-hold crash:** 3 of 4 full-length `CTRY` runs (`--max-frames 140`) lost the connection (`WinError 10054`) around capture 131 to 133, after the clock held at its final tick 1342; capturing to the end only (`--max-frames 124`) completed both times.
  A stale `dosbox-x.exe` could hold the control port.
* **First frame:** the first recorded `CTRY` frame carried HUD timecode `00:00.08`, one render-loop iteration into the film.
* **Built-in video:** `dx-capture /v playone.exe` recorded ZMBV 640x400 at 70.09 Hz (Mode 13h doubled, RGB, no palette), 764 to 784 distinct frames per run; not index-preserving (32 of 111 stepped frames had two indices sharing one RGB), no film tick (about 1.43 video frames per tick), two free runs agreed on 1744 of 2939 frames.
* **DAC:** the video path used `dacexpand`, `(v << 2) | (v >> 4)`, which differs by 1 from dosbox-automation's `round(v * 255 / 63)` on 6-bit levels 11 to 15 and 48 to 52.
  Reference scores move by that amount when a reference changes emulator.
* **Viewport (`[Supported Inference]`):** with `CTRY.FLM` playing (one session, frame 6), the VM work segment held `0x41C8 = 160` and `0x41CA = 92`, a projection centre at row 92 of a 185-row viewport above the 15-row button bar.
  Rendering into the top 185 rows with the vertical focal scale kept raised `CTRY` `mean_ssim_scored` from 0.662 to 0.689 (183 rows 0.689, 187 0.686, 180 0.662, 190 0.681); the setter is unidentified.
  _Source: [observed results](../../work/2026-12/1504_dosbox-x-notes/capture.md#4-observed-results)._

## 6. Where a Capture Ends

`[Supported Inference]`, 2026-11-01.
A capture does not stop early or drop its tail: the listed `vault-ctry` runs end at ticks 1332 to 1342, within 10 ticks of `CTRY.FLM`'s last tick (1,342); `vault-splanes` ends at 1235 to 1240 and `vault-bomb` at 3725 to 3730, inside their fade tails.
The "1001 against 1335" gap in [`batch-vault-films.md`](../parity/surveys/batch-vault-films.md) § 4 and § 5 compares two quantities: § 4's `Ticks` column is the span of the 12 frames the error readout picked (`pick_ticks` in [`errors.py`](../../python/stunt_reel/bench/errors.py): scored, `fade_level >= 0.95`, spread evenly), § 5 the capture's own first and last `film_tick`.
Both surveys score the same fade-excluded span (`vault-ctry` excludes 7 fade frames, ticks 1263 to 1335, `vault-bomb` 23), so their SSIM agreeing within 0.005 is expected; the picked-span ends differ by 5 to 11 ticks, inferred rather than measured because § 4's capture was not preserved.
_Source: [where a capture ends](../../work/2026-12/1504_dosbox-x-notes/capture-speed.md#3-where-a-capture-ends-the-1001-against-1335-gap)._

## 7. Failure Signatures

| Message | Meaning |
|---|---|
| `LOAD FILM dialog never settled after 600 dumps` | the dialog never painted, or the page kept animating |
| `no new frame after N trap hits (… dominant index M)` | the film never started (wrong list selection) or ended; `M` tells a static UI page from a blank one |
| `emulator exit status 3221226505` | `0xC0000409`: a debugger command in a state this build cannot step (§ 3) |
| `DOSBox-X command error … *** Debugger command not recognized` | a shell command (`AUTOTYPE`, `MOUNT`, …) sent through `EXEC` |

## Ruled out

- **The DOSBox-X settings tried for capture speed:** window size, frameskip, scaler, `core = dynamic`, `cycles = max`, `turbo`; none changed the per-frame cost on `vault-balloon` (§ 5).
- **`nosound`/`sbtype = none` for capture:** freezes the clock.
- **Built-in video as the scored reference:** RGB, untagged, unrepeatable.
- **Fixed control port or a lock file:** [ADR 0021](../../docs/adr/0021-capture-chooses-its-control-port.md).
- **A timeout or frame cap ending captures early:** every listed `vault-ctry` run ends within 10 ticks of the film's last tick, whichever script made it (§ 6).

## Open questions

The harness's own questions are moot unless DOSBox-X returns: capture runs on dosbox-automation ([#28](https://github.com/neilsh/stunt-reel/pull/28)), where runs are bit-identical ([#83](https://github.com/neilsh/stunt-reel/issues/83)).
The one-tick page lag it left is open in [`page-timing.md`](page-timing.md#open-questions).

1. Whether `BOMB.FLM`'s last tick is near 3,730, or the clock keeps running after its picture fades to black (its closing 23 frames have fade 0.0; no length is recorded).
