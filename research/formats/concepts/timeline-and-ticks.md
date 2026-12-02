---
summary: "[I4] playback timing: the 50 Hz PIT divisor, slice ticks as cumulative `tick_duration`, sub-tick interpolation, shorter-arc roll, cut suppression on a `view_obj` switch, and 0x9C audio cues."
sidebar_label: "Timeline, ticks & interpolation"
---
# Stunt Island Technical Reference: Timeline Mechanics, Simulation Ticks & Kinematic Interpolation

**Document Identifier:** `research/formats/concepts/timeline-and-ticks.md`  
**Author:** Stunt Reel contributors  
**Governing Invariant:** `[I4]` (Discrete Simulation Ticks & Cut-Aware Sub-Tick Interpolation), `[I1]` (Metric Right-Handed Coordinates)  
**Status:** Asset-Isolated Technical Reference Specification  

---

## 1. Overview & Mathematical / Hardware Principles

*Stunt Island*'s cinematic replay engine (`PLAYONE.EXE`, `MAKEONE.EXE`) executes deterministic choreography streams recorded in `.FLM` files.
Unlike interactive game engines that integrate physics dynamically per frame with variable time deltas ($\Delta t$), Stunt Island films operate as discrete, pre-recorded animation timelines running at a fixed simulation clock frequency.
**`PLAYONE.EXE` programs the 8254 PIT at 50 Hz for playback (`[Established]`); the earlier 20/30 Hz figures in this document were inferred from render-loop timing and are superseded by the disassembly evidence in § 1.1.**

```
+-------------------------------------------------------------------------------+
| Discrete Simulation Clock (50 Hz) [I4]                                        |
| - Fixed step: delta_t = 20.0 ms                                               |
| - Keyframe state: CameraTransform, ActorTransform[], AudioCue[]               |
+-------------------------------------------------------------------------------+
                                      │
                                      ▼
+-------------------------------------------------------------------------------+
| Presentation Loop (Unlocked Framerate >= 60 FPS)                              |
| - Fractional sub-tick parameter: alpha = (t_render - t_slice) / (20 ms * tick_duration)|
| - Continuity evaluation: cut_from_previous flag (a view_obj switch)          |
+-------------------------------------------------------------------------------+
                  │                                           │
       (Continuous Motion)                            (Director Cut)
                  ▼                                           ▼
+-----------------------------------+       +-----------------------------------+
| Sub-Tick Kinematic Interpolation  |       | Instantaneous Cut Suppression     |
| - Position: Linear Lerp           |       | - alpha_eff = 0.0                 |
| - Orientation: Spherical Slerp    |       | - Hold frame until t+1 arrives    |
| - Antipodal quaternion handling   |       | - Zero camera swooping            |
+-----------------------------------+       +-----------------------------------+
```

### 1.1 Hardware Timer Principles in MS-DOS
In 1992 IBM PC-compatibles, fixed simulation timing was governed by the Intel 8253/8254 Programmable Interval Timer (PIT) driving hardware Interrupt Request 0 (`IRQ0` / `INT 08h`):
- **Base Oscillator Frequency:** $1.193182\text{ MHz}$ ($1{,}193{,}182\text{ ticks/second}$).
- **Standard DOS Tick:** Pit divisor `0x0000` (65,536) yields the default $\approx 18.2065\text{ Hz}$ timer tick.
  `PLAYONE.EXE` restores this divisor on exit (`0x0EB6`, `0x0EC5`).
- **Stunt Island Playback Divisor:** The installed INT 8 handler is programmed with divisor `0x5D38` = $23{,}864$ (`0x5189`, `0x51CC` load `cx = 0x5D38` and jump to the PIT setter at `0x36F7`):
  $$\frac{1{,}193{,}182}{23{,}864} = 49.9992\text{ Hz} \approx 50\text{ Hz} \qquad \Delta t = 20.0\text{ ms}$$
  No `0xE90B` (20 Hz) or `0x9B5D` (30 Hz) divisor exists in the unpacked image.
  The earlier 20/30 Hz figures were inferred from the render loop's observed frame cadence, not from the programmed timer.
- **Interrupt Path and Film Clock:** the 50 Hz handler, the global tick `DGROUP:0x22B8`, and the active film clock `DGROUP:0x4896` are specified in [`memory-map-runtime.md` `# [MEM-FLM-TICK]`](../../playone-exe/memory-map-runtime.md#-mem-flm-tick); the disassembly and live-sampling evidence is in [`memory.md` § 3.2](../../playone-exe/memory.md#32-tick-counter-evidence).
- **Film Advancement (`[Supported Inference]`):** when the film clock passes the current slice's interval, the next slice's `tick_duration` byte is read and added to the start tick; elapsed ticks divided by `tick_duration` give the sub-tick interpolation factor.
  Addresses: [`memory.md` § 3.2](../../playone-exe/memory.md#32-tick-counter-evidence).
- **Display Retrace Decoupling:** The VGA cathode-ray tube raster beam refreshed at $70\text{ Hz}$ (vertical retrace every $14.28\text{ ms}$, monitored on I/O port `0x03DA`).
  Presentation and simulation are decoupled: the rendering loop polls `0x03DA` for vertical blanking, while simulation time advances in the 50 Hz PIT interrupt (`[MEM-VSYNC-03DA]`).
  When rendering cannot keep up, a frame advances several simulation ticks at once; this is why capture timing alone overestimates the tick interval.

**Governing invariants:** [`[I1]`](../../../docs/SPEC.md#i1-metric-right-handed-coordinates-attribute-preserving-vertex-welding--anglefov-normalization), [`[I4]`](../../../docs/SPEC.md#i4-discrete-simulation-ticks--cut-aware-sub-tick-interpolation), [`[I7]`](../../../docs/SPEC.md#i7-asset-isolation--small-pure-rust-core-dependencies).
**Contract and code:** [`contracts/`](../../../crates/stunt-core/src/contracts/mod.rs).
Fixtures: [`tests/fixtures/README.md`](../../../tests/fixtures/README.md).

---

## 2. Memory Layout & Bitfield Representations

The `.FLM` byte-level structures are specified once, in [`flm.md`](../flm.md) and [`flm_slice.ksy`](../flm_slice.ksy); this concept document covers only how their fields drive playback timing (§ 3).
It does not re-tabulate them:

* **3-byte slice header** (`prev_slice_len: u16`, `tick_duration: u8`): [`flm.md` § 2.1](../flm.md#21-the-solved-3-byte-slice-header-format-breakthrough).
  `tick_duration` counts 50 Hz ticks since the previous slice, so slice $i$'s timestamp is the cumulative sum $\sum_{k \le i} \text{tick\_duration}_k$ (slice 0 at tick 0).
  Its semantics and corpus distribution: [`flm.md` § 2.1.1](../flm.md#211-tick_duration-semantics--corpus-distribution).
* **Object `type_flags` bitfield** (`SIF_*`): [`flm.md` § 3.2](../flm.md#32-object-type-flags-type_flags-u8).
* **Opcode classes and dispatch** (`opcode >> 6`): [`flm.md` § 3.3](../flm.md#33-master-opcode-dispatch-table--fmt-flm-opcodes).

---

## 3. Data Structures, Tables & Conversion Algorithms

### 3.1 Sub-Tick Kinematic Interpolation Algorithm (`[I4]`)

To render smooth 60+ FPS motion without stepping or jitter, the presentation engine computes continuous actor and camera transforms between discrete simulation ticks $t$ and $t+1$.

Given continuous wall-clock presentation time $T_{\text{render}}$:
$$\alpha = \frac{T_{\text{render}} - T_{\text{slice}}}{20\text{ ms} \times \text{tick\_duration}} \in [0.0, 1.0)$$

`tick_duration` varies per slice, so the interval $T_{t+1} - T_t$ is not a constant; it is the slice's authored duration in 50 Hz ticks.
A zero-duration slice has no interval to interpolate and must be applied at the same timestamp as its successor.

#### 1. Position Linear Interpolation (Lerp)
$$\mathbf{P}_{\text{render}}(\alpha) = (1.0 - \alpha)\mathbf{P}_t + \alpha \mathbf{P}_{t+1}$$

#### 2. Spherical Linear Rotation Interpolation (Slerp)
Unit quaternions $\mathbf{q}_t$ and $\mathbf{q}_{t+1}$ are interpolated across the 4D hypersphere $S^3$:

$$\mathbf{q}_{\text{render}}(\alpha) = \text{slerp}(\mathbf{q}_t, \mathbf{q}_{t+1}, \alpha) = \frac{\sin((1 - \alpha)\Omega)}{\sin\Omega}\mathbf{q}_t + \frac{\sin(\alpha\Omega)}{\sin\Omega}\mathbf{q}_{t+1}$$
where $\cos\Omega = \mathbf{q}_t \cdot \mathbf{q}_{t+1}$.

#### Antipodal Quaternion Handling
Because quaternions represent rotations double-covered ($\mathbf{q} \equiv -\mathbf{q}$), if $\mathbf{q}_t \cdot \mathbf{q}_{t+1} < 0.0$, the target quaternion must be negated prior to slerping:
$$\mathbf{q}'_{t+1} = -\mathbf{q}_{t+1}$$
This guarantees interpolation takes the shortest geodesic path on $S^3$, preventing unnatural $360^\circ$ spins across tick boundaries.

#### Sampling Interface & Record Tick Semantics
`FilmTimeline` (`crates/stunt-core/src/flm/timeline.rs`) is the single public interface for turning a `.FLM` film into `TrajectoryRecord`s: `from_bytes`, `sample(tick)`, `cues_between`, `total_ticks`, `duration_seconds`, `slices()`, `warnings`, and `stop_reason`.
It places slice $i$ at the cumulative tick $\sum_{k \le i}\text{tick\_duration}_k$ and applies the lerp/slerp and cut suppression described here.
The earlier ordinal-based path (`FlmPlayer::step_tick`, `evaluate_all`, `evaluate_film`, `evaluate_sub_tick`) is removed, and `FlmPlayer` and the interpolation helpers are crate-private.

`TrajectoryRecord.tick` (and `AudioCue.tick`) is always the cumulative 50 Hz authored tick, never a slice ordinal; a slice's ordinal is only its index in the timeline.
Zero-duration slices share a tick with their predecessor, so ordinals and ticks diverge for real films.

#### Camera Roll Crosses the 0 / 2π Wrap
`[Established]` as a fact about the data: a view slot's `roll_radians` is an angle, and films move it across the wrap.
`CTRY.FLM` goes from about 0 degrees at tick 20 to about 359.5 degrees at tick 43, with a near-level horizon in the capture throughout.
Interpolating the roll as a plain scalar sweeps up to 294.5 degrees (tick 32) the long way; roll must interpolate along the shorter arc (`lerp_angle` in `crates/stunt-core/src/flm/interpolate/mod.rs`), which reads 0, then 360, then 359 degrees across ticks 20 to 44.
Capture ordinal 3 (tick 32) went from SSIM 0.66 to 0.78 (`mean_ssim_scored` 0.769 to 0.770).
_Found 2026-10-22; see the [parity log](../../../work/2026-10/parity-log/log.md)._

#### Partial Films
A slice that fails to decode does not discard the film.
The slices decoded before the failure are kept, and `stop_reason()` reports why decoding stopped, mirroring the Partial SOD convention (`GLOSSARY.md`).
Only an invalid header is an error.
Sampling operates over the decoded slices only.

### 3.2 Director Cut Suppression

In cinematic replays, instantaneous cuts between cameras must never be smoothly interpolated; doing so would produce a disorienting swoop across the island terrain.

#### Cut Trigger Conditions
The camera cut flag `cut_from_previous` is set to `true` at tick $t+1$ if ANY of the following occur:
1. **Camera Switch Opcode (`view_obj` `0x90`–`0x97`):** The film script switches active viewpoints.
2. **Explicit Director Cut:** Set in the timeline metadata.

#### A Slot Moving Far Within One Slice Is Not a Cut
`[Established]`, static read of the per-frame slot interpolation `0x3E6C` (`mise run re-tool -- disasm 0x3E63 0x3F20`).
With `BX` the slot's start record, `SI` its end record and `BP` the fraction `DS:0x22E0`, it lerps each 16.16 position coordinate as `start + (end − start) · frac` through `0x131B` (`0x3E7A..0x3ECA`, while `SIF_MOVES` is set), with no distance test anywhere in the routine.
Each angle word (`0x3ED4..0x3EF5`, while `SIF_ROTATES` is set) is `start + ((end − start) · (frac >> 1)) >> 15` on the signed 16-bit difference, so each of the three words turns the short way on its own; our camera blends the view slot's words so (`lerp_angle_word`, from the words `CameraTransform::view_bam` carries), and our player slerps each actor's composed rotation instead.
So `PLAYONE` moves a view slot smoothly across a slice however far it goes, and our player, which used to flag a cut when the eye moved more than 50 m between slices and hold the old pose for the whole slice, cuts only on a `view_obj` switch.
`[Bounded Observation]`, GPU sweep of every reference film: dropping the 50 m test raised `intro` from 0.8833 to 0.8937 and `location` from 0.8727 to 0.8863 and left the others unchanged; `location`'s canyon run, whose eye moves about 59 m per 10-tick slice, no longer steps every 10 ticks (ticks 6700 to 7400: 0.8312 to 0.9421).
_Source: [PLAYONE interpolates a slot across any distance](../../../work/2026-11/1031_bomb-world-offset/journal.md#2026-11-24-playone-interpolates-a-slot-across-any-distance)._

`[Bounded Observation]`, a census of the seven reference films' slice pairs (3 degrees per word, `view_obj` never switching): per-word angles instead of our slerp and lerped look-at point move the view direction by at most 0.38 degrees on five films, and, in three slice pairs each, by at most 2.69 degrees (balloon, ticks 223 to 255) and 2.13 degrees (traintnl, ticks 221 to 257); drawn actors move by at most 0.78 degrees (`location`, two slot-slice pairs) and by 0.06 or less elsewhere.
The gate count of #1072 (slices turning two or more words by more than 3 degrees) is not zero: intro 1, balloon 4, traintnl 8, bomb 1, location 5 (view) and 13 (actors).
`[Bounded Observation]`, 2026-12-02, canonical lavapipe ([#1547](https://github.com/neilsh/stunt-reel/issues/1547)): a switch that lerps the view's heading and elevation, read back from the look-at point, raises those captured ticks (TRAINTNL 243 from SSIM 0.7356 to 0.9075, BALLOON 232 from 0.6014 to 0.9359) but fails the per-frame guard on TRAINTNL 221, the first tick of those pairs ([#1556](https://github.com/neilsh/stunt-reel/issues/1556), [`framing-and-actors.md` § 5](../../parity/drawing/framing-and-actors.md#5-a-fast-camera-turn-our-look-at-point-against-playones-per-word-angles)).
_Source: [The slot-angle census for per-word interpolation](../../../work/2026-11/1072_slot-angle-interpolation/journal.md#2026-11-26-the-slot-angle-census-for-per-word-interpolation); [the offset is the camera's turn, interpolated per word](../../../work/2026-12/1547_traintnl-camera-offset/journal.md#2026-12-02-the-offset-is-the-cameras-turn-interpolated-per-word)._
`[Bounded Observation]`, 2026-12-02, canonical lavapipe ([#1553](https://github.com/neilsh/stunt-reel/issues/1553)): that guard fall is gone once the switch also applies the builder's 12-bit lookup to each blended word ([`coordinates-and-units.md` § 3.4](coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2)).
A switch that blends the view's words per word, rebuilt from each keyframe's look-at direction and roll, and then masks them raises the seven-film mean SSIM from 0.9314 to 0.9514 and moves TRAINTNL 221 by +0.0183, BOMB 2983 by +0.0463 and TRAINTNL 243 by +0.2124; without the mask the same switch moves them by -0.0235, -0.0367 and +0.1723.
_Source: [most falls are the mask applied to keyframes, not to the per-word blend](../../../work/2026-12/1553_angle12-lookup/journal.md#2026-12-02-most-falls-are-the-mask-applied-to-keyframes-not-to-the-per-word-blend)._
`[Bounded Observation]`, 2026-12-02, canonical lavapipe ([#1556](https://github.com/neilsh/stunt-reel/issues/1556)): blending the view's raw words so, then building the view through the 12-bit lookup, raises every reference film (seven-film mean SSIM 0.9449, the pinned scores after #1553, to 0.9534) and all 7 scored target frames, TRAINTNL 221 by +0.0485 and TRAINTNL 243 by +0.2141; it is built.
_Source: [the view's words blended per word, then through the 12-bit lookup](../../../work/2026-12/1556_camera-per-word/journal.md#2026-12-02-the-views-words-blended-per-word-then-through-the-12-bit-lookup)._

#### Suppression Enforcement
When `cut_from_previous == true`:
$$\alpha_{\text{eff}} = 0.0$$
The presentation engine holds the camera transform at $\mathbf{P}_t, \mathbf{q}_t$ for the entire duration of interval $[T_t, T_{t+1})$, cutting instantaneously to $\mathbf{P}_{t+1}, \mathbf{q}_{t+1}$ only when tick $t+1$ arrives.
Our player holds every actor with it (`eff_alpha` in `interpolate_trajectory`), which `PLAYONE` does not (below).

#### A Cut Holds No Slot in PLAYONE
`[Established]`, static read: no instruction of the per-frame slot pass `0x136F`, its slot update `0x1423`, the interpolation `0x3E63..0x3F16` or the film step that sets its fraction `DS:0x22E0` (`0x3A72..0x3BED`) reads `view_obj` (`DS:0x4764`, its snapshot `DS:0x48A2`) or the view slot pointer `DS:0x22DE`, whose one reader is the scene walk's compare at `0x1E26`.
The film step's call to the snapshot copy `0x39AE` (at `0x3B71`) reads `view_obj` (`0x39DB`), but each of the fraction's five writers (`0x3AE0`, `0x3AF7`, `0x3B66`, `0x3BA5`, `0x3BE7`) stores a constant or the slice-state quotient DX:AX = (`[bx+0Eh]`-`[bx+16h]`):`[bx+10h]` over the slice length `[bx+18h]`, so the fraction depends on no view.
So a cut holds no slot in `PLAYONE`: each slot that `0x1423` passes to `0x3E63` (byte `+0` bit 7) interpolates across the slice by that one fraction, on the channels its flag byte `+1` names (`0x08`, `0x10`, `0x20`; `CS:0x3E6C` in [`memory-map-main.md`](../../playone-exe/memory-map-main.md)), whether or not the view switches.
A change that moves our actors through a cut slice, keeping the camera, the `view` flag and a slot that one record alone holds until the cut tick, waits on [#1317](https://github.com/neilsh/stunt-reel/issues/1317).
Which view `PLAYONE` draws through a cut is below, under The View Switches at Its Slice's Tick.
_Source: [the slot interpolation reads no view](../../../work/2026-11/1317_cut-actor-motion/journal.md#2026-11-29-the-slot-interpolation-reads-no-view)._

`[Bounded Observation]`, a census of the 529 distinct corpus films: all 14,274 cuts our player flags (`cut_from_previous`, a `view_obj` change between decoded slices), in 478 films, sit on a zero-duration slice, which shares its tick with the slice before it, so neither our camera hold nor our actor hold acts on any tick of a corpus film.
Each flagged corpus cut lands on its tick because the film puts the switch in a zero-duration slice; whether the original switches views where our player flags none is `[BK-TIME-07]`.
_Source: [every cut our player flags is on a zero-duration slice](../../../work/2026-11/1317_cut-actor-motion/journal.md#2026-11-29-every-cut-our-player-flags-is-on-a-zero-duration-slice)._

#### The View Switches at Its Slice's Tick
`[Established]` for the path read statically, with two gated copies unread; `[Bounded Observation]` for the pages, seven pages on three reference films, Linux lavapipe, 2026-12-02 ([#1624](https://github.com/neilsh/stunt-reel/issues/1624)).
The per-frame call `0x49F9` runs the film step `0x3A72` on the record `0x4888` itself (`BX` set at `0x49FE`), then the slot pass `0x13EA` on it, then hands the render step `0x0EE9` the view `[0x4888 + 0x1A]` (`0x4A32`).
The film step's record decode `0x3C94` writes a `0x90..0x97` opcode's view to `[bx + 0x1A]` at `0x3D7F` when the word `[bx + 0x1C]` is nonzero, and the step decodes every record whose tick the clock has reached, a zero-duration slice's included (`0x3B29` back to `0x3A88`).
Two calls on that path can overwrite the view with `0x474A`'s through the snapshot copy `0x39AE`: the slot pass's at `0x1401` while byte `DS:0x2276` is set, and the film step's at `0x3B71` while byte `DS:0x2281` is set; neither byte's value in playback was read.
Where neither copy runs, a cut switches the view in the film step that reaches its tick, with the slots placed by that step's fraction, which is our sampler's rule: the new shot from the cut slice's tick.
The seven captured pages whose ADR 0057 state is a cut's tick or the tick before it each match our render of that state at index agreement 0.960 to 0.999, against 0.000 to 0.426 a tick across the cut: INTRO 760, 2630 and 3081, LAND 419, BOMB 221, 2751 and 3302.
What `[bx + 0x1C]` holds was not read.
_Source: [the view switches in the film step that decodes it](../../../work/2026-12/1624_camera-cut-tick/journal.md#2026-12-02-the-view-switches-in-the-film-step-that-decodes-it-and-the-two-cut-mismatches-were-the-tag-pairing)._

### 3.3 Audio Cue Event Synchronization

Audio cue events (`AudioCue`) are dispatched synchronously with simulation ticks:

```rust
pub struct AudioCue {
    pub tick: u32,             // Cumulative 50 Hz authored tick (never a slice ordinal)
    pub sample_name: String,   // E.g. "SND_C52C.VOC"
    pub volume: f32,           // Factor in [0.0, 1.0]
    pub pan: f32,              // Stereo pan in [-1.0, 1.0]
}
```

#### Opcode `0x9C` Bytecode Decoding
Opcode `0x9C` payload consists of 3 bytes: `[arg1: u8, arg2_lo: u8, arg2_hi: u8]`:
1. **Sample Resource ID:** `resource_id = arg2_lo | (arg2_hi << 8)`.
   - Falls in range `0xC000`–`0xCFFF`.
   - Resolves to audio asset in `.ALL` (e.g. `0xC52C` $\implies$ `"SND_C52C.VOC"`).
2. **Volume Factor:** `volume = (arg1 & 0x7F) / 127.0`.
3. **Stereo Panning:** No rule is known: bit 7 appears to be the loop flag, and which other bits of `arg1`, if any, carry pan is open ([`flm.md` § 4](../flm.md#4-open-questions--analysis-backlog), Q-FLM-02), so `pan = 0.0` (centre).

### 3.4 Fast-Cut Montages (`INTRO.FLM`)

`[Bounded Observation]` The `INTRO.FLM` segment at ticks 2600 to 2900 changes `view_obj` almost every slice (11, 10, 0, 2, 7, 0, 4, 0, 5, 0, 10, 12, 12, 11, 10, 11, 10, 1, 0, 10), and the variable table resets at tick 2786 (var 1 `44236 -> 8192`, var 4 `20480 -> 8192`, var 12 `0 -> 16384`, with vars 10 and 11 ramping from 0).
With a camera change nearly every slice, a one-tick timing error shows a different camera.
`[Hypothesis]`: the poor match at ticks 2690 to 2850 is page timing on a fast-cut segment, not a wrong view slot.

The earlier montage at ticks 1261 to 1485 alternates `view_obj` between a numbered slot and 0 every 3 to 8 ticks (`dur` 0 to 10) and ramps variable 10 about 50 per tick (11102 to 16437) with the other variables constant.
Searching each capture against our renders over offsets 0 to -180 gives a best match that grows with the capture tick: -72 at 1297, -84 at 1352, -124 at 1407, -168 at 1440, -180 at 1462 (about 0.9 extra ticks of lag per clock tick), while all 22 captures are distinct (no frozen page).
`[Hypothesis]`: the player's scene clock falls behind its film clock here (frame skipping under load, or a different montage rate), which no fixed page offset can match.
The fixed one-tick page lag is a separate effect ([`page-timing.md` § 1](../../playone-exe/page-timing.md#1-the-one-tick-page-lag)).
_Found 2026-10-22; see the [parity log](../../../work/2026-10/parity-log/log.md)._

**Refuted 2026-11-05** (`[Bounded Observation]`): redone over -200..+10 on the current capture, the best-matching render tick follows the capture tick at slope 0.99 over the 18 determined frames, with a largest deviation of 7 ticks (frame 1495 is flat and determines no offset); the -72..-180 matches above were a search saturating at its limit.
The film clock follows the global counter.
See [`film-segments.md` § 2.3](../../parity/film-scenes/film-segments.md#23-montage-frames).

---

## 4. Open Questions & Analysis Backlog

1. **`[BK-TIME-01]` Opcode Class `0xF0` in Film File Tails** (`[Bounded Observation]`): Resolved for the corpus: no corpus film uses it inside a slice.
   `CORSAIR.FLM`'s `0xF0` lies in filler after the film's `0xFF` epilogue, which `flm_walk` and `FlmPlayer` do not read; `PLAYONE.EXE`'s class-3 dispatch is not read ([`flm.md` § 2.3](../flm.md#23-padded-and-truncated-corpus-films)).
2. **`[BK-TIME-02]` Variable Table Register Depth** (`[Supported Inference]`): Slices update `nextvar[0..15]` registers via opcodes `0x80`–`0x8F`.
   Whether more than 16 registers exist in `PLAYONE.EXE`'s runtime state table remains under investigation.
3. **`[BK-TIME-03]` Propeller Subobject Blur Transition Threshold** (`[Established]`): Confirmed from Adrian Stephens' 1997 notes that parameter `9` controls propeller angular velocity, triggering visual substitution of 3D blades with a semi-transparent disc when speed exceeds threshold.
   The two stock propeller streams read since (`0x7F04`, `0x7F1A`) switch on bank word `0x12`, var 10's change since the previous frame, and their fast arm draws spin flecks, not a disc ([`angle-bank.md`](../../playone-exe/angle-bank.md) § 4); how the notes' parameter 9 and disc map onto that is not read.
4. **`[BK-TIME-04]` Render Frame Drops Do Not Slow Simulation** (`[Supported Inference]`): The 50 Hz PIT interrupt continues to advance the tick counters while the VGA-synchronized render loop draws; a slow renderer therefore advances several simulation ticks between frames rather than reducing the tick rate.
   Direct measurement of ticks-per-rendered-frame under emulated load remains open.

5. **`[BK-TIME-05]` Montage Scene Clock** (`[Bounded Observation]`): `[Superseded]` 2026-11-05: no tick-skipping rule is needed to explain this montage; single-tick skipping is not excluded by these captures.
   The montage's scene clock does not run behind the film clock (§ 3.4, refuted; [`film-segments.md` § 2.3](../../parity/film-scenes/film-segments.md#23-montage-frames)).

6. **`[BK-TIME-06]` Actors Through a Cut Slice** (`[Established]` for `PLAYONE`, § 3.2): our player holds every actor with the camera through a cut slice and `PLAYONE` does not; every cut our player flags in a corpus film is on a zero-duration slice, so the sweep could not adopt the change, and adopting it waits on [#1317](https://github.com/neilsh/stunt-reel/issues/1317); `[BK-TIME-07]` can reopen it.
7. **`[BK-TIME-07]` INTRO's Montage Cuts** (`[Bounded Observation]`): our player flags one `view_obj` switch in ticks 1261 to 1485 (tick 1290) and 10 in the whole film, where § 3.4 and [`film-segments.md` § 2.3](../../parity/film-scenes/film-segments.md#23-montage-frames) say the montage switches almost every slice; why they disagree was not read.
   _Source: [every cut our player flags is on a zero-duration slice](../../../work/2026-11/1317_cut-actor-motion/journal.md#2026-11-29-every-cut-our-player-flags-is-on-a-zero-duration-slice)._

---

## 5. Attribution & Provenance

- **Doug Armknecht (2002):** Analysis of `.FLM` timeline structure, opcode classifications, and extraction scripts in `corpus/siarchive/Developer/SI_FLM_Format/` (`FLM_FORMAT_DOUG_NOTES.txt`, `FLM_NOTES.md`, `flm_extract.py`).
- **FreeFlight Development Team:** Analysis of `.FLM` playback state machines in `corpus/siarchive/Developer/FreeFlight/src/sifilm.cpp` and `sifilm.h`.
- **Adrian Stephens (1997):** Analysis of subobject animation timing, propeller rotation parameters, and landing gear state transitions (`corpus/siarchive/SITools/Docs/Adrian_Subobjects.txt`).
- **Neil Halelamien (2004):** Analysis of stage event trigger timing, prop script clocks, and tick counters in `corpus/siarchive/Developer/Notes_SETFile/Stunt_Island_SET_fileformat_notes.txt`.
- **Dave Palmowski & Dean Newbury:** Documentation of timeline mechanics, subobject hierarchies, and flight playback tools in `corpus/siarchive/SITools/Docs/`.
- **Stunt Reel contributors (2026):** Discovery of the 3-byte slice header back-pointer resolution, director cut suppression rules, and Seam 2 contracts (`crates/stunt-core/src/contracts/trajectory.rs`).

---

## Ruled out

- **A view switch a tick after, or before, the slots of the slice that carries it.**
  The four witness pages at a cut's tick show the new shot and the three a tick before it the old one, and on the path the per-frame call takes when neither gated copy runs, it reads the view the same film step decoded (§ 3.2).
  _Source: [the view switches in the film step that decodes it](../../../work/2026-12/1624_camera-cut-tick/journal.md#2026-12-02-the-view-switches-in-the-film-step-that-decodes-it-and-the-two-cut-mismatches-were-the-tag-pairing)._
- **That the cut hold #1317 reports costs the reference films' parity.**
  Every corpus cut our player flags is on a zero-duration slice, and a sweep that moved the actors through cut slices changed no reference film's score.
  _Source: [actors interpolate through a cut slice](../../../work/2026-11/1317_cut-actor-motion/journal.md#2026-11-29-actors-interpolate-through-a-cut-slice)._

## Open questions

The backlog is § 4; `[BK-TIME-06]` and `[BK-TIME-07]` are open.
