# Plan: why the 12-bit angle lookup raises `land` 628-760 and 771-1071

Issue [#1642](https://github.com/neilsh/stunt-reel/issues/1642).
The question is [`terrain-loss.md`](../../../research/parity/drawing/terrain-loss.md) open question 1 (the issue says question 2; the note has been renumbered since): why `PLAYONE`'s 12-bit angle lookup (`angle12`, `word & 0xFFF0`, [#1553](https://github.com/neilsh/stunt-reel/issues/1553)) cut `land`'s terrain loss overall but raised 628-760 by 11% and 771-1071 by 8% at `87f76b8` (§ 3).
This round is diagnostic.
A render change adopts only if a lever turns up and passes the 7-film adoption rule ([`loop-rules.md`](../../../.agents/skills/improving-render-parity/loop-rules.md)).


Run as far as step 1 and a few direct renders of step 2b's variants: step 1 found no rise, so the sweeps, probes and trace below were not run ([journal](journal.md)).

## Constraints and what changed since the § 3 figures

- Cloud container, canonical lavapipe only: every render passes `--software-only`, and the report's `adapter` must read llvmpipe.
  Run `CLAUDE_CODE_REMOTE=true mise run cloud-session-start` and `git fetch origin main` first ([`cloud.md`](../../../.agents/skills/working-in-an-environment/cloud.md)).
- No new `debug-x` trace is taken in this plan; step 3 names the trace that would settle the question.
  `cloud.md` does say a `debug-x` plan can run in a cloud container after `mise run dosbox-x-build` (about 6 minutes), as #1566's did, so that trace could be a follow-up here rather than on local-windows.
- The § 3 figures were taken at `87f76b8` with a keyframe mask (`DBG_BAM12`, which masked every `bam_to_radians` read).
  Since then `main` has: #1553 (`83e580e`, mask in `rotation_quat_dos_from_bam` at keyframes), #1556 (`fad9ca3`, the view's words blended one by one in `lerp_angle_word`, then masked in `view_from_words`), the terrain outlines of #1578, and #1633 (`4bc0a7a`).
  So the rise may have changed or gone.
- The lead is weaker than it reads.
  In [`sod-animate.md` § 4](../../../research/playone-exe/sod-animate.md) "BAM" is the raw 16-bit unit (1/65536 turn), so the unexplained residual is about **1 raw unit**, not one 12-bit step of 16.
  It was measured by #1566 at `de7de12`, before #1553 and #1556, against our then look-at blend's forward vector, on `INTRO`'s zoomed lens; the per-word blend may already have removed it.
  On `land`'s unzoomed lens a raw unit moves a point by a few hundredths of a pixel, so ±1 raw cannot move a terrain border by a row; ±8 and ±16 raw can.
- `PLAYONE`'s builder `0824:04E5` (image `0x8725`) looks each word up as `word >> 4` ([`coordinates-and-units.md` § 3.4](../../../research/formats/concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2), `[Established]`, static).
  So the lookup itself floors; a round-to-nearest winner below would point at the words fed to it (the blend, the slot clock, a negation in `0x1260..0x12A6`), not at the lookup.

## The switch (temporary, never committed)

Every angle word reaches a rotation through `rotation_quat_dos_from_bam` in [`crates/stunt-core/src/flm/player/mod.rs`](../../../crates/stunt-core/src/flm/player/mod.rs), plus the roll `bam_to_radians(angle12(words[0]))` at the end of `view_from_words` in the same file.
Callers:

- **View**: `view_from_words(eye, words)`, called at the keyframe (`player/mod.rs`, `view_from_words(eye, view_slot.rot_bam)`) and for the per-word blend (`interpolate/mod.rs`, `interpolate_trajectory`, after `lerp_angle_word`).
- **Actors**: `SlotState::actor_rotation_quat` → `rotation_quat_dos` → `rotation_quat_dos_from_bam`, at keyframes; `interpolate_trajectory` then slerps the quaternions.

`angle12` is a `const fn`, so the switch goes one level up, as #1553's `DBG_ANGLE12.diff` did with `rotation_quat_dos_mask(mask)` and `dbg_mask(name)` ([`switches/DBG_ANGLE12.diff`](../1553_angle12-lookup/switches/DBG_ANGLE12.diff); that diff targets the code before #1556, so it does not apply as is):

1. Give `rotation_quat_dos_from_bam` a second argument `view: bool` and replace `let words = rot_bam.map(angle12);` with `let words = dbg_words(rot_bam, view);`.
   `rotation_quat_dos` (actors and `rotation_quat`) passes `false`; `view_from_words` passes `true`.
2. In `view_from_words`, take the roll from the same words: `bam_to_radians(dbg_words(words, true)[0])` in place of `bam_to_radians(angle12(words[0]))`.
3. Add, in `player/mod.rs`:

```rust
fn dbg_env(name: &str) -> i32 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// DBG (#1642): DBG_A12_VIEW / DBG_A12_ACTOR = 0 lookup (main), 1 all 16 bits, 2 round to nearest;
/// DBG_VIEW_OFF = "roll:pitch:yaw" raw units added to the view's words after the lookup.
fn dbg_words(rot_bam: [u16; 3], view: bool) -> [u16; 3] {
    let mode = dbg_env(if view { "DBG_A12_VIEW" } else { "DBG_A12_ACTOR" });
    let off: Vec<i32> = if view {
        std::env::var("DBG_VIEW_OFF").ok().map_or(vec![0; 3], |s| {
            s.split(':').map(|v| v.parse().unwrap_or(0)).collect()
        })
    } else {
        vec![0; 3]
    };
    let mut out = [0u16; 3];
    for i in 0..3 {
        let w = match mode {
            1 => rot_bam[i],
            2 => rot_bam[i].wrapping_add(8) & 0xFFF0,
            _ => angle12(rot_bam[i]),
        };
        out[i] = w.wrapping_add(off.get(i).copied().unwrap_or(0) as u16);
    }
    out
}
```

The word order is the slot's `[rz, rx, ry]` = roll, pitch, yaw (`quat_from_euler(ry, -rx, rz)`), so `DBG_VIEW_OFF=0:0:16` turns yaw by +16 raw.
A post-lookup offset of ±16 is one table step, a value `PLAYONE` could produce; ±1 and ±8 are not table values and serve only as sensitivity probes.
The `0` value must read as unset: the `.ok().and_then(parse)` form does that, never `is_ok()` (cost-rules 8).
Build check: `mise run check-rust`, then the sweep's own build.
Before removing it, save it (the file exists, so no `git add -N`): `git diff HEAD -- crates/stunt-core/src/flm/player/mod.rs > work/2026-12/1642_angle-lookup-land-loss/switches/DBG_A12.diff`, then `git restore crates/stunt-core/src/flm/player/mod.rs`.

## Step 1: does the rise remain on `main`? (about 10 minutes)

Measure `land`'s terrain loss with the lookup on and off, on `main` at `4bc0a7a` (or the head this runs on; name it), with #1551's script.

```bash
# baseline, lookup on (main): render, keep the trees
mise run parity -- --software-only --films land
cp -r build/parity/ours/land_current build/parity/ours/land_a12 && cp -r build/parity/report/land_current build/parity/report/land_a12
# lookup off for view and actors, then view only, then actors only
for v in "1 1 a16" "1 0 a16view" "0 1 a16actor"; do set -- $v
  DBG_A12_VIEW=$1 DBG_A12_ACTOR=$2 mise run parity -- --software-only --no-build --films land
  cp -r build/parity/ours/land_current build/parity/ours/land_$3 && cp -r build/parity/report/land_current build/parity/report/land_$3
done
# terrain split per tree (#1551's script; capture dir under the data root)
for t in a12 a16 a16view a16actor; do
  mise exec -- uv run python work/2026-12/1551_terrain-loss-split/terrain_split.py \
    build/parity/report/land_$t/report.json "$STUNT_DATA_ROOT/captures/vault-land/frames" \
    build/parity/ours/land_$t build/scratch/ts-land-$t.csv
done
```

`--no-build` after the first run reuses the binary with the switch compiled in; the switch's default (`0`) is `main`, so the `a12` tree must equal `expected/lavapipe.toml`'s `land` row (check the `no drift` line), which proves the switch is neutral when unset.
[`runs_tab.py`](../1551_terrain-loss-split/runs_tab.py) hard-codes `build/scratch/ts-<film>.csv` and `ts12-<film>.csv`; copy it to `work/2026-12/1642_angle-lookup-land-loss/runs_tab.py` taking `<base.csv> <cand.csv>` and `land`'s runs only, and print for each run (12-155, 166-375, 386-507, 518-617, 628-760, 771-1071) and for the whole film: frames, share, terrain loss base and candidate, the change in percent, and the ten frames whose `terrain_report` rises most under the lookup (the step 2 frames).
Run it three times, `a16` → `a12`, `a16view` → `a12` and `a16actor` → `a12`, into `raw/runs-<variant>.txt`.
Also print the whole-film SSIM of the four reports (`mise run parity-probe -- summary --report build/parity/report/land_<t>/report.json`).

Outcome of step 1:

- **Rise gone** (both runs within ±2% under the lookup): stop; § 3's bullet is out of date (decision table row A).
- **Rise remains**: note which of view or actors carries it.
  If the actor-only switch carries it, the cause is the jet's mask, not the view, and step 2's view offsets do not apply: probe the `actor` class instead and stop at row D.

## Step 2: place it (about 20 minutes, `land` only)

### 2a. Edges and registration on the worst frames

On step 1's top rising frames of each run (about five per run), with the lookup on and off:

```bash
for t in a12 a16; do
  mise run parity-probe -- edges --ours build/parity/ours/land_$t \
    --reference "$STUNT_DATA_ROOT/captures/vault-land/frames" --ticks <ticks> --reach 2 > build/scratch/edges-$t.txt
  mise run parity-probe -- register --ours build/parity/ours/land_$t \
    --reference "$STUNT_DATA_ROOT/captures/vault-land/frames" --ticks <ticks> --time-reach 4 --shift-reach 6 > build/scratch/register-$t.txt
done
```

Read the `terrain` lines ([`probes.md` § 11-12](../../../research/parity/measurement/probes.md#12-edge-offsets-edges)):

- one sign on both sides of the view centre plus a whole-class gain is a view (camera) rotation offset; which axis (`x` for yaw, `y` for pitch) and which sign tell the offset sweep where to look;
- toward the centre on both sides is truncation, not the angle;
- `register`'s `time` best at `k ≠ 0` with the lookup on and `k = 0` with it off points at the blend's clock (the words at another fraction), not the lookup;
- a `page` best that flips sign between `a16` and `a12` means the lookup moves the view across the capture's position: the true angle lies between the floored and the full word.

Also dump the view's words on those ticks: adapt #1566's [`DBG_DUMP`](../1566_explosion-square-trace/switches/DBG_DUMP.diff) (`stunt-cli`, scene ticks) to print `camera.view_bam` and each word's low nibble per tick.
If the rising frames' cleared nibbles sit high (8-15) on the axis the edges name, flooring drops most of a step there, which is what round-to-nearest (`DBG_A12_VIEW=2`) would change.

### 2b. Constant view-angle offsets and rounding, one sweep

One hypothesis class, the view's angle against `PLAYONE`'s, all variants in one command, `land` only (heuristic track, no `PLAYONE` rule behind an offset).
Quote these flags in the journal entry before it runs:

```bash
DBG_A12_ACTOR=0 mise run sweep -- --films land --jobs 4 \
  --var DBG_VIEW_OFF=0:0:0,0:0:-16,0:0:16,0:-16:0,0:16:0,-16:0:0,16:0:0,0:0:-8,0:0:8,0:-8:0,0:8:0,0:0:-1,0:0:1 \
  --record work/2026-12/1642_angle-lookup-land-loss --topic view-offset \
  --track heuristic --target land:628-760 --target land:771-1071
```

and a second, two-value sweep for the rounding mode (its own topic, so each figures file has one baseline):

```bash
mise run sweep -- --films land --jobs 4 --var DBG_A12_VIEW=0,2 --var DBG_A12_ACTOR=0,2 \
  --record work/2026-12/1642_angle-lookup-land-loss --topic angle-round \
  --track heuristic --target land:628-760 --target land:771-1071
```

The rounding sweep is heuristic too: the static read of `0x04E5` says `>> 4`, so a round-to-nearest win contradicts it rather than reproducing it.
Fourteen and four `land` renders; land-only sweeps are a fraction of a 7-film run.
Keep the sweeps' stdout as `raw/sweep-<topic>.txt`.
Pick the best offset per axis from the table, not the product; the ±1 rows say whether a raw unit is visible at all on this lens (expect not).

### 2c. Only if a variant clears the bars on `land`

Rerun it on every film with the same flags minus `--films land` (cost-rules 4: a single-film gain has regressed others), and apply the adoption rule from the winner line.
An offset that is not a table value cannot adopt as a `PLAYONE` rule; a ±16 offset or round-to-nearest that wins on all seven films is still heuristic until step 3's trace names its source.

## Step 3: lookup rounding or view build?

The four places the words can differ from `PLAYONE`'s, and what separates them without a trace:

| Candidate | Predicts | Separated by |
|---|---|---|
| Lookup rounding (floor vs nearest) | rise frames carry high nibbles; `DBG_A12_VIEW=2` recovers them without losing 518-617 | 2a's nibble dump and the `angle-round` sweep; contradicts the static `>> 4`, so any win needs the trace |
| Blend arithmetic or clock (`lerp_angle_word`'s `frac >> 1`, the slot clock `DS:0x489A`, `DS:0x22E0`) | the error tracks the blend fraction, absent at keyframes; `register` prefers `time k ≠ 0` | the rise frames' slice fraction: keyframe frames rising rules it out |
| Words fed to `0x04E5` (a negation or offset in `0x1260..0x12A6`) | a constant-sign offset on one axis on every rising frame, best near ±16 | 2b's per-axis table; a static read of `0x1260..0x12A6` (no trace) |
| View build after the lookup (Q15 tables, transpose `0x0681`, lens rescale `0x12DC`, our `CAMERA_LOOKAHEAD_METERS` look-at) | sub-raw-unit error, no offset helps | 2b's ±1 rows flat and ±8/±16 worse |

First read `0x1260..0x12A6` statically (image offsets; [`lod.md` § 2.2](../../../research/playone-exe/lod.md#22-how-the-lens-scales-the-projection), [`memory-map.md`](../../../research/playone-exe/memory-map.md) `0x2A68`): whether the three words reach `BX`, `BP`, `SI` unchanged from the record's `+0x10..+0x14`.
That needs no render and may close the "words fed" row.

**The trace that settles it** (named, not run here): a `debug-x` plan `tools/dosbox-x/plans/land-view-words.toml`, built from [`view-slot.toml`](../../../tools/dosbox-x/plans/view-slot.toml) and [`intro-explosion-blit.toml`](../../../tools/dosbox-x/plans/intro-explosion-blit.toml), on `LAND.FLM` with its pinned `.ALL` (`references.toml` `[land]`, Patch #3):

- break at the builder call `0x12A7` (Patch #3 `0x13BA`, assuming the `+0x113` shift that maps `0x1251` → `0x1364` and `0x1D66` → `0x1E79` holds there; confirm in [`memory-map-patch3.md`](../../../research/playone-exe/memory-map-patch3.md)), capturing `BX`, `BP`, `SI` (the words fed), `mem:DS:SI:48` (the record), `DS:0x489A` and `DS:0x22E0` (the clock and fraction);
- break at the first actor draw after it, `0x1D66` (Patch #3 `0x1E79`), capturing `work:0x806E..0x80D1` (`0x80C0` after the lens rescale);
- armed on step 1's worst ticks in 628-760 and 771-1071, stopped 20 ticks later.

Pair each hit with our blended words at the same clock (the 2a dump, or #1566's [`trace.py`](../1566_explosion-square-trace/trace.py) adapted).
Words equal to ours and `0x80C0` equal to our matrix within Q15 rounding: the view is right and the rise lies after the view (drawing, as § 4-5's borders).
Words equal but `0x80C0` off: the view build.
Words different: the blend or the words fed, by the pattern of the difference.

## Decision table

| Row | Outcome | What to write in `terrain-loss.md` |
|---|---|---|
| A | Step 1: both runs within ±2% under the lookup | § 3: replace "raises `land` 628-760 (+11%) and 771-1071 (+8%)" with the figures on the new commit and the change that removed it (the per-word blend, if `fad9ca3` is the only view change between); delete open question 1. Source: this folder's journal entry. |
| B | Rise remains; a ±16 offset or round-to-nearest recovers it on `land` but fails the 7-film rule | § 3: the rise and its direction (axis, sign) from 2a/2b; Ruled out: "a constant view offset / round-to-nearest lookup" with its film figures; open question 1 narrowed to "which word `PLAYONE` feeds `0x04E5` on these ticks", naming `land-view-words.toml`. |
| C | Rise remains; a ±16 offset or rounding passes the 7-film rule | Adopt only on the heuristic track and say so; § 3 gains the offset as a heuristic correction with its winner line; open question 1 stays, narrowed to the trace that would make it evidence-backed. |
| D | Rise carried by the actor mask, not the view | § 3: the rise is the jet's (actor) rotation on these runs, with the per-run figures; open question 1 rewritten to the actor builder path `0x1D14`/`0x1D23` and the trace there. |
| E | Rise remains, no offset or rounding helps (±1 flat, ±8/±16 worse), edges show truncation or no common sign | § 3: the rise is not a view-angle error of a raw unit or a step; Ruled out: constant view offsets ±1, ±8, ±16 per axis and round-to-nearest, with figures; open question 1 moves to drawing ("which border the lookup moves onto a worse row"), cross-referencing § 4-5. |
| F | `register` prefers a time offset under the lookup | § 3: the rise is timing (the blend fraction) exposed by the lookup; open question 1 narrowed to the slot clock, naming the trace's `DS:0x489A`/`DS:0x22E0` capture. |

Every row also records the step 1 and 2b results as journal entries in this folder (`journal.md`, the [entry format](../../README.md#journal-entries)), the sweeps' figures files under `sweeps/`, and the switch as `switches/DBG_A12.diff`.
Also update `sod-animate.md`'s "about 1 BAM, nearly always one way" sentence if 2b's ±1 rows or the trace bear on it, and note there that BAM means the 16-bit unit.

## Done when

`terrain-loss.md` open question 1 is answered (rows A, C, D) or narrowed to `land-view-words.toml` or the actor-path trace (rows B, E, F), committed with the journal entries and a fresh review of the research diff (AGENTS.md § Committing 5).
