# Journal: the rotor's arm per page (#1353)

## 2026-11-29: the recorded previous-frame words give #1167's `W` on every scored page

- **Question**: do the previous-frame words `video-derive prev-words` derives for LOCATION's pinned pages give the arm #1167's `W` column names, and does any render tick need two bank spans?
  #1167's "row before" was the previous non-held stream row, the derivation's is `emu_frame - 1`, so they could disagree (the plan's step 0).
- **Method**: `main` at `82a3dcd5`.
  `mise run video-derive -- prev-words location --out <data root>/bench/location/prev-words` on the data root's full-rate recording `captures-video/vault-location/` and the pinned frame capture (`088ab90c…`): 745 of 745 pages derived, 0 without a log row, 0 whose own words differ from the log; the copy's capture digest is `ab4f7017ab1c147ed10082b4eeeb99c04dff823a55c481283be9d6858864ce09`.
  An uncommitted script computed each page's bank span by the plan's rule (0 when a word is missing, the ticks word exceeds the clock, the words equal the previous frame's, or `slot_clock - slot_ticks == prev_slot_clock`; else 1), predicted the line arm where the span is 1 and #1167's `H2` column says var 10 moved (16 or more over the tick before `slot_clock - slot_ticks`), and compared that with [`arm-gain.csv`](../1167_rotor-arm/arm-gain.csv)'s `W` by `emu_frame`.
  It wrote [`pages.csv`](pages.csv): each page's four words, span, `H2`, `W` and the prediction (with the next entry's two SSIMs).
  A collision is a render tick (`CapturedFrame::render_tick`) that one page needs at span 0 and another at span 1.
- **Result**: 581 pages take span 0 and 164 span 1.
  `arm-gain.csv` sets `H2` and `W` only on the 174 scored pages with a row in #1167's arm table (ticks 0..1430 and 7560..8266); its other 558 scored pages carry solid in both by default, so the prediction and `W` agree there without testing the rule.
  On the 174, 55 span-1 pages are moving, and they are `W`'s 55 line rows.
  Of the 732 scored pages in `arm-gain.csv`, the prediction equals `W` on all 732 (558 of them by that default), and on all 55 of its line rows.
  Collisions: 0.
- **Verdict**: control; the recorded words reproduce `W` exactly, so the measurement below runs on them without a re-measure.
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.1.

## 2026-11-29: LOCATION drawn with the arm its words name rises by +0.0028714

- **Question**: with the bank-span rule built (commit `01c6f8ff`), what does LOCATION score against the capture carrying the previous-frame words, and does any scored target frame fall by more than the 0.025 per-frame guard?
- **Method**: commit `01c6f8ff`, release binary `target/release/stuntreel.exe` sha256 `491a0f61…dc81`, built once and reused (`--no-build`) for the candidate.
  Windows lavapipe: `VK_DRIVER_FILES` naming mesa-dist-win 25.2.8's `lvp_icd.x86_64.json`, `--software-only`, adapter `llvmpipe (LLVM 21.1.7, 256 bits)` in both reports; not the canonical adapter.
  Track: evidence (the rule reproduces the arm `PLAYONE`'s `BVGT 0x12` handler at `0x9C23` picks, [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4, for the pass #1167's table names).
  Targets, quoted before the run, as the plan names them: `--target location:705-903 --target location:1002-1090`.
  - Baseline: `mise run parity -- --films location --software-only` against the pinned capture `088ab90c…`, whose pages carry no previous-frame words, so every page takes span 0 and the render is today's.
  - Promotion: the pinned capture copied to `<data root>/bench/location/pinned-088ab90c` (its digest checked with `mise run capture-digest -- --dir`), then `mise run video-derive -- prev-words location --replace`, which swapped in the derived copy (`ab4f7017…`, the same digest as above), and `research/parity/references.toml`'s `[location]` `sha256` set to it.
  - Candidate: `mise run parity -- --films location --software-only --no-build`, which passes the 164 span-1 render ticks as `--bank-span-ticks`.
  - Judged with `mise run judge -- <baseline> <candidate> --target location:705-903 --target location:1002-1090 --track evidence` on copies of the two `build/parity/report/location_current` trees; per-page deltas from the two `report.json` files by an uncommitted script; the judge's stdout and summary lines are [`judge.txt`](judge.txt), the per-page SSIMs the last two columns of [`pages.csv`](pages.csv).
- **Result**:
  - `mean_ssim_scored`: baseline 0.9178697 (pinned 0.9178698), candidate 0.9207411, +0.0028714 (the report line's delta against the pin, +0.0028713); 732 of 745 scored in both. IoU 0.9826 to 0.9835, index agreement 0.9527 to 0.9541.
  - #1167's estimate for `W` was +0.0028745.
    64 scored pages change, 50 rise and 14 fall; the 52 pages `W` changed account for the estimate, and 12 more, at film ticks 7184..7559, move by 0.0011 or less (largest 7449, -0.00102; together -0.0000031 on the film mean).
    All 12 are span-1 pages with no arm-table row, so `arm-gain.csv` gives them `H2` and `W` solid by default, not by the rule; on each the candidate's SSIM equals `arm-gain.csv`'s forced-line SSIM, so the render draws the line arm there, and #1167's estimate, which kept such pages solid, left them out.
    #1167 found the forced arms differ on few pixels in 7097..7569 ([its journal](../1167_rotor-arm/journal.md#2026-11-29-the-rotors-arm-follows-the-pass-that-composed-the-picture-which-the-film-tick-does-not-name)).
    3 of `W`'s 55 line pages (760, 805, 870) do not change, the blades out of view.
  - Targets: pooled target dSSIM +0.0214, dIdx +0.0125; worst target frame +0.0000, so no scored target frame falls.
  - Largest rise 903 (+0.1477), largest fall 507 (-0.0210); no scored frame falls by more than 0.025.
    Frames falling by more than 0.005, all outside the targets: 507 (-0.0210), 452 (-0.0151), 551 (-0.0116), 496 (-0.0078); each is a page `W` draws line and #1167's table labels solid (its forced-solid SSIM is the higher), the 4 of the 55 line pages the previous-frame rule gets wrong.
  - Loss by class, candidate minus baseline: actors -0.0012, terrain -0.0007, sky -0.0004, props and actors render-only -0.0004, reference-only -0.0001, ocean -0.0001.
  - The judge's winner line reads `no verdict (baseline film ctry failed)`: it judges every reference film, and only LOCATION was rendered.
    No other film's capture carries previous-frame words, so every other page takes span 0 and its render is unchanged; the canonical repin below re-scores every film.
- **Verdict**: adopted under the owner's condition (the 0.025 per-frame guard holds on the recorded words); LOCATION rises by +0.0028714, above the evidence track's film-mean branch (one film rises, none falls).
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.1, [`framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md) § 3.

## 2026-11-29: pictures of LOCATION 903 and 507 before and after

- **Question**: what the rule changes on the page that rises most (903) and the page that falls most (507).
- **Method**: both renders on commit `555782a3`'s tree (its `crates/` is commit `01c6f8ff`'s), Windows lavapipe as above, `mise run frame -- --film location --ticks 903,507 --software-only`.
  Before: the store held the old capture (`088ab90c…`, from `<data root>/bench/location/pinned-088ab90c`) with `references.toml` pinned to it, so every page took span 0, today's render on `main`; after: the promoted capture (`ab4f7017…`), each digest checked with `mise run capture-digest`.
  Each picture's panels run capture, then our render, then the overlay and index-mismatch panels `mise run frame` draws.
- **Result**:
  - 903: before, our render draws the solid arm's black trapezoid over the foreground, which the capture lacks ([before](images/location-903-rotor-arm-before-555782a.png)); after, the line arm, and the trapezoid is gone ([after](images/location-903-rotor-arm-after-555782a.png)).
  - 507: before, the solid arm ([before](images/location-507-rotor-arm-before-555782a.png)); after, the line arm, where #1167's table labels the picture solid ([after](images/location-507-rotor-arm-after-555782a.png)).
- **Verdict**: control (pictures for the PR).
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.1.
