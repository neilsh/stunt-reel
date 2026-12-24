# Journal: LOCATION's recapture

## 2026-11-28: LOCATION's recapture against its pin

- **Question**: Why does the 2026-11-28 LOCATION recapture differ from its pin, and does a second recapture differ too?
- **Method**: Branch base `1a9126c0` (`origin/main`), Windows host, `PLAYONE` Patch 3, archive `4a427bdda8f0…`, sound stubbed (ADR 0043).
  Captures: A is the pin `088ab90c…` (`<data root>/captures/vault-location/frames`, `captured_on` 2026-11-27); B is `<data root>/bench/vault-location/recapture-1128`; C is `<data root>/bench/vault-location/recapture-1128b`, taken with `mise run capture-ref -- --film corpus/stuntisl/VAULT/LOCATION.FLM --out <data root>/bench/vault-location/recapture-1128b` (539 s; `meta.json`'s `captured_on` is the next day, the UTC date of the 18:58 local start).
  Host load at C's start: CPU 80 % (`Win32_Processor.LoadPercentage`) with one `cargo` and two `rustc` processes of another session running; B's host load was not recorded.
  Comparisons: `mise run capture-compare -- <X> <Y> [--pair render] [--shift 3]`, and a read of each capture's `meta.json` per-page `film_tick`, `slot_clock`, `slot_ticks` and `emu_frame` (a Python one-off; the rule is "first ordinal whose four words differ", then the count of `Y.emu_frame - X.emu_frame` per page).
  Bench: `mise run parity -- --films location --jobs 1` (release `stunt-cli` of this checkout, GPU `NVIDIA GeForce RTX 4070 Laptop GPU`, report line `ssim 0.9178  iou 0.9826  idx 0.953  scored 732/745`), then `mise run parity-bench -- run --film location --recapture <B>`.
  Pictures of the four pages are under `build/1238/` and not committed.
- **Result**:
  - **B replays A up to page 548 and differs from page 549.**
    Pages 1 to 548 agree on `film_tick`, `slot_clock`, `slot_ticks`, `emu_frame` and, compared ordinal by ordinal, pixel for pixel; `dropped_frames` are equal (six each).
    Page 549 (tag 6106) is emulated frame 9831 in A and 9832 in B.
    Of the 197 pages from 549 on, B's `emu_frame` minus A's is 0 on 138, +1 on 27, +2 on 24, +3 on 7 and +4 on 1: 59 pages sit later in B.
    Whole-run `meta.json` totals (`torn_frames`, `palette_steps`, `composed_matches`): A 142, 52, 2648; B 124, 49, 2382.
    These count trace entries over the whole run, and a page's torn flag is not kept in the capture, so a torn-frame substitution cannot be read from either capture.
  - **Two pairings, both correct.**
    By tag (`film_tick`, `capture-compare` default): 695 shared ticks, 686 identical, 9 differing (tags 6106, 7085, 7338, 7415, 7492, 7569, 7646, 7800, 7877), 50 ticks only in A and 50 only in B; `--shift 3` finds none of the 59 A pages without an identical B page at their tick within three ticks.
    By render tick (`--pair render`, `slot_clock - slot_ticks + 1`, ADR 0057, the scorer's rule): 690 shared, 686 identical, 4 differing, 55 render ticks only in A and 55 only in B; palettes equal on all 690.
    The seven tag-differing pages that leave the shared set (tags 7085, 7338, 7415, 7492, 7569, 7646, 7800) carry another render tick in B (their `slot_clock` or `slot_ticks` differ), so no B page shares their render tick.
  - **The four pages that differ at an equal render tick**, classified from the crops and the pixel counts (a clock box of rows 176 to 186, columns 0 to 31 holds the on-screen clock):

    | Render tick | Ordinal | Tags A / B | Slot words A / B | Differing pixels | In the clock box | What differs |
    |---|---|---|---|---|---|---|
    | 6106 | 549 | 6106 / 6106 | 6105,0 / 6106,1 | 3 | 3 | the clock's last digit, `02:02.10` against `02:02.12` |
    | 7064 | 636 | 7063 / 7064 | 7063,0 / 7064,1 | 1 | 1 | the clock's last digit, `02:21.26` against `02:21.28` |
    | 7702 | 694 | 7701 / 7702 | 7701,0 / 7702,1 | 1271 | 7 | the clock (`02:34.02` against `02:34.04`) and the helicopter's rotor blades at another angle (1264 pixels) |
    | 7878 | 710 | 7877 / 7877 | 7877,0 / 7877,0 | 1166 | 0 | the rotor blades at another angle; clock (`02:37.54`) and slot words equal |

    So three of the four show B's on-screen clock 0.02 s (one 50 Hz tick) later under equal render ticks, and the two large ones are rotor blades drawn at another angle.
    No page is a torn page in the sense of two composed pages mixed by band: that test needs the trace, which the capture does not keep, so it is neither shown nor ruled out.
    Why 7878's rotor differs with equal slot words and clock is not determined by these captures.
  - **The bench.**
    `parity-bench` reports `noise: paired 684, identical pages 675, sigma 0.005679, |delta| median 0, p90 0, p95 0, max 0.09991` (whole-frame `ssim`, scored ticks both captures hold).
    It pairs the two captures by tag and reads the render at the tag.
    The 675 identical pages contribute a delta of exactly 0 (maximum absolute 0.0); the nine non-identical ones are the nine tag-differing pages, with `ssim` deltas A minus B of -0.00001 (6106), 0.0494 (7085), 0.03346 (7338), 0.03083 (7415), 0.02828 (7492), 0.03441 (7569), 0.05616 (7646), 0.09991 (7800) and -0.05013 (7877).
    So the whole 0.00568 comes from the nine pages, seven of them another game state under the same tag; the plan's expectation of a σ near 0 did not hold under the bench's own pairing.
    The bench was not run with render-tick pairing of the two captures.
  - **The second recapture C matches the pin.**
    C against A: 745 of 745 pages identical by tag and by render tick, palettes equal on 745, `film_tick`, `slot_clock`, `slot_ticks` and `emu_frame` equal on all 745 pages, `dropped_frames` equal, and `meta.json` totals equal to A's (142, 52, 2648).
    C against B repeats B against A: by tag 695 shared and 686 identical, by render tick 690 shared and 686 identical.
  - **The other six films replayed their pins page for page on 2026-11-28.**
    Each pin (`captured_on` 2026-11-27) against `<data root>/bench/vault-<film>/recapture-1128` (`captured_on` 2026-11-28; Patch 3, the pin's archive, sound stubbed on both), by `capture-compare` under both pairings: `vault-ctry` 121 of 121 identical pages, `vault-intro` 347 of 347, `vault-land` 103 of 103, `vault-balloon` 108 of 108, `vault-traintnl` 112 of 112, `vault-bomb` 339 of 339, palettes equal on every shared tick.
- **Verdict**: `[Bounded Observation]`, one divergent recapture (B) and one that matched (C) of the LOCATION captures taken against this pin.
  B's desynchronisation did not recur in C, so no follow-up issue is filed; a cause of B's is not found: the load at B's capture is unknown, and C ran under load and matched.
  No `noise_sigma` is set and the pin is not changed.
- **Lives in**: [`metric-bench.md`](../../../research/parity/measurement/metric-bench.md) § 2.2.1, [`evidence-limits.md`](../../../research/parity/measurement/evidence-limits.md) § 3.1, and the narrowed claims in [`method.md`](../../../research/parity/measurement/method.md), [`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md) and [`reconstruction.md`](../../../site/guides/reconstruction.md).
