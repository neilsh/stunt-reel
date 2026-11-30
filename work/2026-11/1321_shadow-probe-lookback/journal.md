# Journal

## 2026-11-30: A one-tick shadow-probe lookback, against 0 and 2, over the reference films

**Question**: the shadow probe took the actor's previous position from `PREVIOUS_FRAME_TICKS` (0 ticks, tuned for the angle bank), so its `previous` equalled `current`; does giving it its own lookback of 0, 1 or 2 film ticks move any reference film?

**Method**: on commit `2663aa59` plus this branch's `crates/stunt-core/src/scene/film.rs`, the probe's lookback behind a temporary `DBG_PROBE_TICKS` switch (not committed), then `mise run sweep -- --var DBG_PROBE_TICKS=0,1,2 --data-root E:/git/stunt-reel.data --no-build --track evidence --record work/2026-11/1321_shadow-probe-lookback --topic shadow-probe-lookback` on the default adapter (not `--software-only`).
Variant 0 is `main`'s behaviour.
The switch was checked to be read: `cargo test -p stunt-core --lib crossing_a_code_8` fails with `DBG_PROBE_TICKS=0` (shadow `y` 0.001 on the crossing frame) and passes with `DBG_PROBE_TICKS=1`.
The lookback of 1 tick is the commonest spacing of a frame that draws a new tick under the capture harness, where drawn frames are mostly 0 or 1 tick apart, 2-tick frames are up to 18.9% of a window and larger gaps are not ruled out ([`angle-bank.md` § 2](../../../research/playone-exe/angle-bank.md#2-consequences-for-a-tick-sampled-renderer)); a frame redrawing the same tick has no motion to sweep.

**Result**: every variant scores the same on all seven films, SSIM and IoU to four decimals: ctry 0.9478 / 0.9954, intro 0.9250 / 0.9890, land 0.9425 / 0.9872, balloon 0.9094 / 0.9510, traintnl 0.9221 / 0.9720, bomb 0.9224 / 0.9708, location 0.9208 / 0.9835, mean SSIM 0.9271.
At 1 tick, 0 frames fell by more than 0.005 and 0 frames moved by more than 0.005 on any film; the winner line is `none adopts (best DBG_PROBE_TICKS=1: no film rises)`.
Figures: [`sweeps/shadow-probe-lookback.toml`](sweeps/shadow-probe-lookback.toml).
The sweep scores a frame about every 11 ticks, so it does not show that no frame between them crosses a code-8 box.
#727's stopped run logged no slot overlapping a code-8 box, but at a 0-tick lookback, so it says nothing of 1 or 2 ticks ([the box-top rule](../727_placement-record/journal.md#2026-11-20-the-box-top-rule-read-statically-and-the-probe-over-the-reference-films)).

**Verdict**: adopted at 1 tick on the issue's acceptance, a synthetic film whose actor crosses a code-8 box between two drawn frames gets the box top on the crossing frame (`a_shadow_crossing_a_code_8_box_between_frames_lies_at_its_top`), not on score: no scored frame of any reference film moves at 0, 1 or 2 ticks, so the sweep cannot choose between them.

**Lives in**: [`research/formats/sod.md`](../../../research/formats/sod.md), the paragraph on the Rust probe.
