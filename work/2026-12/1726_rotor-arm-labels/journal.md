# Journal: draw each pinned page's labelled rotor and propeller arm (#1726)

## 2026-12-03: drawing the labelled arms

- **Question**: does drawing each labelled page of `LOCATION`, `TRAINTNL` and `INTRO` with the arm #1679 labelled it with pass the adoption rule?
  Neil approved the plan's three calls on 2026-12-03 ([#1726](https://github.com/neilsh/stunt-reel/issues/1726#issuecomment-7395305850)): a sidecar table the scorer reads and refuses on a hash mismatch, every labelled page of `TRAINTNL` and `INTRO` (not only #1679's 17), and the evidence track.
- **Method**: track evidence: the rule is `BVGT 0x12` (`0x9C23`, [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4), the label supplying the branch a page's composing pass took; the labels were chosen from forced-arm renders scored against these pages, the circularity [`method.md`](../../../research/parity/measurement/method.md) § 4.1 names.
  The table is [`arm-labels.toml`](../../../research/parity/arm-labels.toml), #1679's `labelled` rows by `film_tick`; `render_film` passes each labelled page's render tick to `stuntreel --rotor-arm-ticks`, which sets word `0x12` to 0 (solid) or `0xFF00` (line) for that tick, and `check_film` refuses a render whose recorded arm differs.
  A temporary switch `DBG_ARM_LABELS=0` draws with no arm while recording the labels, so `check_film` passes the baseline, saved as [`switches/DBG_ARM_LABELS.diff`](switches/DBG_ARM_LABELS.diff).
  Sweep, canonical lavapipe, the targets being the labelled ranges (attribution only on this track):
  `mise run sweep -- --var DBG_ARM_LABELS=0,1 --track evidence --record work/2026-12/1726_rotor-arm-labels --images work/2026-12/1726_rotor-arm-labels/images --topic "rotor arm labels" --target location:12-1409 --target location:7580-8263 --target traintnl:628-1233 --target intro:1156-1420 --target intro:2487-2773 --target intro:3081-3631`
- **Result** (#1679's labels as they stand, [`sweeps/rotor-arm-labels.toml`](sweeps/rotor-arm-labels.toml), `llvmpipe` in a cloud session):
  - `mean_ssim_scored`: `INTRO` 0.9639887 to 0.9656655 (+0.0016768; 59 frames up, 3 down, none by 0.001), `TRAINTNL` 0.9633266 to 0.9641542 (+0.0008276; 26 up, 1 down by 0.0005), `LOCATION` 0.9511629 to 0.9527078 (+0.0015449; 31 up, the largest `7932` +0.0787, 1 down); the other four films unchanged on every frame.
    These are #1679's estimates from forced-arm renders within 0.0000001 (`TRAINTNL` +0.0008277 there), so the table draws each page as the forced renders did.
  - Winner line: `DBG_ARM_LABELS=1 adopts (evidence, film means; target idx +0.0021 attribution; worst target frame -0.0108 location:7580; 1 frames down >0.005, listed)`.
  - *`LOCATION` 7580, -0.0108.* The capture draws the tail rotor's solid blades and the main rotor's solid blade edge-on, which the baseline draws at another angle ([picture](images/location-7580-rotor-arm-labels.png): capture, baseline, labelled; [the tail rotor enlarged 3 times](images/location-7580-tail-rotor.png), same order: the capture's blades are wide quads like the baseline's, not the line arm's short strokes); #1679 labelled it line, one of the five pages where its table and #1167's (solid) differ.
    The line arm leaves out our misplaced solid blades, so its index mismatch falls (8.6% to 7.3%) and #1679's per-pixel count chose it, but it also drops the blades the capture shows, and SSIM falls.
    So 7580 is mislabelled, read from the capture's pixels, not from the score: [`arm-labels.toml`](../../../research/parity/arm-labels.toml) takes it as solid and says why.
  - Pictures of the winner: [`images/`](images/), `<film>-<tick>-rotor-arm-labels.png`, renders at this branch's working tree before the first commit.
- **Second sweep**, the table with 7580 solid, same flags and targets but no pictures:
  `mise run sweep -- --var DBG_ARM_LABELS=0,1 --track evidence --record work/2026-12/1726_rotor-arm-labels --topic "rotor arm labels 7580 solid" --target location:12-1409 --target location:7580-8263 --target traintnl:628-1233 --target intro:1156-1420 --target intro:2487-2773 --target intro:3081-3631`
  - Winner line: `DBG_ARM_LABELS=1 adopts (evidence, film means; target idx +0.0020 attribution; worst target frame -0.0005 traintnl:1057)`, [`sweeps/rotor-arm-labels-7580-solid.toml`](sweeps/rotor-arm-labels-7580-solid.toml).
  - `LOCATION` 0.9511629 to 0.9527226 (+0.0015597; 31 frames up, none down, 7580 now drawn as the baseline draws it); `TRAINTNL` and `INTRO` as in the first sweep; no frame of any film down by more than 0.005, and none outside the targets moved by more.
- **Verdict**: adopted on the evidence track (the rule is `BVGT 0x12`; the labels pick its branch per page).
  The switch is removed and `expected/lavapipe.toml` repinned; the gain is circular in the way `method.md` § 4.1 names, since the labels came from forced renders scored against these pages, and Neil accepted that for this change.
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.1, [`framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md) § 3, the table [`arm-labels.toml`](../../../research/parity/arm-labels.toml).
