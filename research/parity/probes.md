---
summary: "Procedures for diagnosing one parity discrepancy: `parity_probe.py` crop, shift, iou, retime, index, register and edges, `DBG_` switch sweeps via `mise run sweep`, capture-side experiments, and environment pitfalls."
sidebar_label: "Parity probes"
---
# Parity Probes: Diagnosing One Discrepancy

Procedures for finding out *what* is wrong once [`method.md`](method.md) says *where* the loss is.
Terms are those of [`GLOSSARY.md`](../../GLOSSARY.md).
Dated outcomes go in journal entries; earlier ones are rows of the [parity log](../../work/2026-10/parity-log/log.md) and the notes it links; the helpers are [`python/scripts/parity_probe.py`](../../python/scripts/parity_probe.py) and [`parity_sweep.py`](../../python/scripts/parity_sweep.py).

All probes read a capture directory (`<data root>/captures/<film>/<id>`, `tick_NNNN.idx` by ordinal) and a render store (index and layer planes by film tick, read through `RenderStore`).
"Object pixels" are capture pixels outside the film's `background` bands and not index 0 or 255; `shift` and `iou` take the backdrop index bands from the `background` field of the `references.toml` row of the film the capture's `meta.json` names, and refuse a film whose row has none (every reference film's row records one; [section 3](#3-actor-window-iou-iou)).

## 1. Side-by-side crop (`crop`)

```bash
python python/scripts/parity_probe.py crop --ours build/parity/ours/ctry 9 97 60 20 260 160 --out build/scratch/crop.png
```

Capture on top, ours below, one frame region, nearest-neighbour scaled.
Use it on any frame before trusting a score change: it is how the orientation sweep's best candidate was seen to be a plan view of the wrong aircraft.

## 2. Silhouette offset (`shift`)

Slides our actor silhouette (layer id 16 and up) over the capture's object pixels and prints, per scored frame, `film_tick`, silhouette size, best `dx`, `dy` and the hit fraction.
A consistent `dy` across frames with a stable silhouette size means a placement error rather than a shape error.
It showed the CTRY hero aircraft 10 to 14 rows low ([`hero-aircraft-placement.md`](hero-aircraft-placement.md)).

Each row also gives the world's own shift in the same frame: the whole-frame `dx`, `dy` (every even offset up to `--world-reach`, default 12, ties going to the smaller shift) that makes the most of our non-actor pixels equal the capture's index, with our actor left out and so is every capture object pixel within 8 px of our silhouette moved by the actor shift (the capture's aircraft, even where it is larger than ours, while scenery away from every actor stays in), and that fraction (`world_agree`).
The closing line gives the medians of the actor shift, the world shift and actor minus world.
Read the actor residual against that difference, not against a world baseline copied from an older note: the world's own shift moves whenever the camera or projection changes (it went from about -4 rows to 0 with the 256 px projection).
`world_agree` compares raw palette indices, not colours, so it is low where the two pick different indices (terrain shading, dithering) and blind to a palette whose colours differ at the same index; the SSIM capture-shift scores in [`attribution.md`](attribution.md#ruled-out) remain the authority for the world's framing.

## 3. Actor-window IoU (`iou`)

IoU of our actor pixels against capture object pixels inside the actor's bounding box padded by 25 px, averaged over every second scored frame.
Whole-film SSIM could not rank 48 model orientations (0.770 to 0.777); this can.

**Trap (`[Bounded Observation]`).**
IoU rewards silhouette coverage.
The best of 48 orientations scored 0.247 against 0.109 for the current one, yet its crop was a monoplane seen from above while the capture is a biplane seen from behind at about 45 degrees.
Treat an IoU gain as a lead, and confirm it with a crop (section 1).

**Backdrop bands** (`background` in each `references.toml` row).
`[Bounded Observation]`, 2026-11-14, #490 and the #501 review, on `crates` tree `d2cd090` (`expected.gpu` was measured on `adbde141`; scores matched it to 1e-6), RTX 4070; rechecked 2026-11-20 (#614) on `crates` tree `5ad0346`, which draws the sky drawer's bands (#617).
The rule, one for all six films: an index is backdrop when

* it has at least 0.05 % of the capture's rows 0..184 over capture frames 0, 4, 8, ... of the scored frames (`[0::4]`, 25 to 183 frames);
* at least 85 % of those capture pixels lie where our layer plane is none (0), ocean (1) or terrain (2); an index our render draws mostly on the props layer (3) is scenery and stays out, however large and however well our index agrees;
* **no actor pixel of ours carries it in any scored frame** (layer 16 and up, every scored frame, not the sample): a missing backdrop index only lowers IoU, one an actor paints hides the actor;
* where the index is not mostly sky, our index equals the capture's on at least 90 % of those pixels; where it is mostly none (sky), it lies in 227-238, the sky of `CAPTURE_SKY_INDICES` (`crates/stunt-score/src/parity/mask.rs`; 224 to 226 and 239 are `[Unknown]` in [`palette-and-shading.md`](../formats/concepts/palette-and-shading.md); why 224 to 226 stay out of the band, and count as sky only by position in `capture_sky_mask`, is [`method.md`](method.md) section 2.0).

Reproduce one film's bands after `mise run parity`, from the repo root:

```bash
mise exec -- uv run python - land < snippet.py   # the script below, saved as snippet.py
```

```python
import sys
from pathlib import Path
import numpy as np
from stunt_reel import dataroot
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report

film, n = sys.argv[1], 320 * 185  # run from the repo root after `mise run parity`
store = RenderStore(Path(f"build/parity/ours/{film}_current"))
ref = Reference(dataroot.data_root() / "captures" / f"vault-{film}" / "frames", store)
frames = list(ref.from_report(read_report(Path(f"build/parity/report/{film}_current/report.json"))))
actor, count, agree = (np.zeros(256) for _ in range(3))
cap, sky = np.zeros(256), np.zeros(256)
for k, m in enumerate(frames):  # every scored frame: what our actors paint
    layers = np.array(m.page.layers[:n])
    ours = np.frombuffer(m.page.indices, np.uint8)[:n]
    actor += np.bincount(ours[layers >= 16], minlength=256)
    if k % 4:  # capture statistics on frames 0, 4, 8, ...
        continue
    c = np.frombuffer(m.capture_indices(), np.uint8)[:n]
    cap += np.bincount(c, minlength=256)
    sky += np.bincount(c[layers == 0], minlength=256)
    ground = (layers == 1) | (layers == 2)
    count += np.bincount(c[ground], minlength=256)
    agree += np.bincount(c[ground & (c == ours)], minlength=256)
keep = [
    i
    for i in range(1, 255)
    if cap[i] >= 0.0005 * cap.sum()
    and actor[i] == 0
    and (sky[i] + count[i]) >= 0.85 * cap[i]
    and (227 <= i <= 238 if sky[i] > 0.5 * cap[i] else agree[i] >= 0.9 * count[i])
]
bands = []
for i in keep:
    if bands and bands[-1][1] == i - 1:
        bands[-1][1] = i
    else:
        bands.append([i, i])
print(film, bands, f"{100 * cap[keep].sum() / cap.sum():.0f}% of capture pixels")
```

The `ctry` row is #485's.
It meets the no-actor-pixel test since #505 dropped 237 (9 actor px in 3 frames) and #614 dropped 236 (6 px in 2 frames on tree `5ad0346`), but not the other tests: rederived whole, the rule keeps `[162,164] [228,235] [238,238]` (24 % covered) and the probe stops working (IoU 0.0892, every shift in the shift test scores above it), because our `ctry` render draws ground 193, 194 and 196 (57 % of the capture) off layers 0 to 2 (at most 1 % of their pixels on them), so they fail the 85 % test.
`ctry` keeps #485's ground ramp and shade greens for that reason.
An earlier, looser rule put actor-painted indices in the bands; the strict one drops them.
On tree `5ad0346` the rule gives the other five rows unchanged and drops 228 from `balloon`'s (4 actor px in 3 frames).
_Source: [per-film derivation and shift test](../../work/2026-11/490_background-bands/journal.md#2026-11-14-backdrop-bands-for-the-six-non-ctry-films), [ctry and tolerances](../../work/2026-11/505_ctry-band-tolerance/journal.md#2026-11-16-strict-rule-on-ctry-and-per-index-tolerances), [recheck after the sky drawer](../../work/2026-11/614_background-bands-drift/journal.md#2026-11-20-strict-rule-on-every-reference-film-after-the-sky-drawer)._

| Film | `background` | Capture pixels covered | `iou` (every 2nd scored frame), tree `5ad0346` |
|---|---|---|---|
| `ctry` | `[192,199] [228,235] [238,238] [161,165]` (#485; 237 dropped by #505, 236 by #614) | 85 % | 0.5391 (38), 0.5417 with 236 |
| `intro` | `[164,164] [195,195]` | 10 % | 0.1503 (89) |
| `land` | `[164,164] [195,195]` | 34 % | 0.1886 (47) |
| `balloon` | `[162,164] [194,195] [197,198] [208,208] [229,238]` (228 dropped by #614) | 57 % | 0.7143 (52), 0.7237 with 228 |
| `traintnl` | `[195,195] [228,228] [232,238]` | 62 % | 0.3424 (44) |
| `bomb` | `[163,164] [208,208] [227,235] [238,238]` | 34 % | 0.2823 (129) |
| `location` | `[164,164] [195,195] [208,208]` | 27 % | 0.0967 (78) |

"Covered" is the share of all rows 0..184 capture pixels, 0 and 255 included in the denominator, over the sampled frames; an index below 0.05 % of them, or absent from the sampled frames, counts as object.
The figures are leads only (`[Bounded Observation]`, [trap above](#3-actor-window-iou-iou)), for these reasons:

* **The strict test costs backdrop.**
  Every index our actors paint anywhere in the film counts as object pixels wherever it is backdrop.
  `land` has no sky band because actor paint covers 227 to 238 (5,621 px at 229 to 238 on tree `5ad0346`); `intro` has none either (1,982 px at 227 to 238, 784 of them at 237); `bomb` lost terrain 195 (24 % of its capture) to 1 px in 1 scored frame on `d2cd090` (145 px in 14 frames on `5ad0346`); `traintnl` 231 went for 1 px in 1 frame while 233 stayed (231 has 4 px in 4 frames on `5ad0346`, 233 none).
  The test follows rasterizer edges.
* **Props-layer scenery.**
  Tarmac, hills, tunnel and track props our render draws on layer 3 are object pixels, inside the actor's box on `traintnl` (crop of tick 628).
* **Weak discrimination on `intro` and `location`.**
  Shifting our actor by (0,-15) or (0,+10) scores as well as or better than (0,0) on `intro`, and (+25,+25) costs `location` 4 % of its IoU, against about half on `land`, `traintnl`, `balloon` and `bomb` (tree `7aeabce`, window around the moved actor; #490's window gave `location` 12 %).
  On tree `5ad0346` (+25,+25) scores above (0,0) on `location` (0.1002 against 0.0967), while `land`, `traintnl`, `balloon` and `bomb` keep 0.44 to 0.55 of theirs.
  Do not use the actor IoU of `intro` or `location` to rank a 15 to 25 px placement change.
  _Source: [ctry and tolerances](../../work/2026-11/505_ctry-band-tolerance/journal.md#2026-11-16-strict-rule-on-ctry-and-per-index-tolerances), [recheck after the sky drawer](../../work/2026-11/614_background-bands-drift/journal.md#2026-11-20-strict-rule-on-every-reference-film-after-the-sky-drawer)._
* **Index 208 sits near the sky test.**
  Since #617 our render draws 208 as sky below the sky drawer's lowest band edge ([`palette-and-shading.md`](../formats/concepts/palette-and-shading.md#sky-bands)), and on tree `5ad0346` 46 % of `bomb`'s capture 208 falls on our sky layer (11 % on `balloon`, 7 % on `location`).
  Past half, the rule's sky test, which admits 227 to 238 alone, would drop 208 from those bands, though `PLAYONE`'s sky drawer paints it.
  _Source: [recheck after the sky drawer](../../work/2026-11/614_background-bands-drift/journal.md#2026-11-20-strict-rule-on-every-reference-film-after-the-sky-drawer)._
* **A render fault inflates `location`.**
  From tick 717 to 903 our render draws a black foreground quadrilateral, mostly growing, that the capture lacks ([#504](https://github.com/neilsh/stunt-reel/issues/504)).
  It overlaps capture index 76, which is no band, so it adds object pixels our actor "finds": per-frame IoU is 0.34 to 0.35 at ticks 805 to 892 against 0.05 to 0.12 at 717 to 760 (different actor content, so an inference).
  It does not lower the figure.

The final bands were not cropped by eye (the first round's were, journal).

**Per-index tolerance (#505): strict rule kept.**
`[Bounded Observation]`, 2026-11-16, `crates` tree `7aeabce`, RTX 4070.
The actor test was relaxed to admit an index our actors paint at most N px over the scored frames (`n<=N`), or at most a share of that index's capture pixels over the same frames (`s<=x`); every other test was kept.
The shift test moves our actor by (dx, dy) and puts the window around the moved silhouette, so its shifted figures differ from #490's by up to 0.015; compare within this table.
"Actor px" is our actor pixels on admitted indices over all scored frames, with the most frames any one admitted index appears in; "ratio" is IoU at (+25,+25) over IoU at (0,0), lower separating better; "beaten" says a shift scored above (0,0).

| Film | Rule | Indices added to strict | Covered | Actor px (frames) | IoU (0,0) | Ratio | Beaten |
|---|---|---|---|---|---|---|---|
| `intro` | strict | | 10 % | 0 | 0.1488 | 0.96 | yes |
| `intro` | `n<=10` | 229-230 | 18 % | 6 (5) | 0.1542 | 0.93 | yes |
| `intro` | `n<=100` | 163, 205, 227-234 | 42 % | 338 (47) | 0.2244 | 0.76 | no |
| `intro` | `s<=0.01%` | 163, 229-231 | 35 % | 93 (34) | 0.1977 | 0.80 | no |
| `intro` | `s<=0.1%` | 163, 205, 208, 227-234 | 48 % | 862 (47) | 0.2604 | 0.68 | no |
| `land` | strict, `n<=10`, `s<=0.01%` | | 34 % | 0 | 0.1879 | 0.52 | no |
| `land` | `n<=100`, `s<=0.1%` | 161-163 | 41 % | 69 (2) | 0.2299 | 0.43 | no |
| `land` | `s<=1%` | 161-163, 229-235 | 49 % | 3,111 (95) | 0.2502 | 0.40 | no |
| `location` | strict, `n<=10` | | 27 % | 0 | 0.1161 | 0.96 | no |
| `location` | `n<=100` | 163 | 28 % | 88 (59) | 0.1163 | 0.96 | no |
| `location` | `s<=0.01%` | 76 | 40 % | 207 (39) | 0.1277 | 0.52 | no |
| `location` | `s<=0.1%` | 76, 163, 230-233 | 48 % | 2,607 (84) | 0.1742 | 0.42 | no |
| `bomb` | strict | | 34 % | 0 | 0.2708 | 0.45 | no |
| `bomb` | `n<=10` | 236 | 35 % | 5 (1) | 0.2726 | 0.45 | no |
| `bomb` | `n<=100` | 236-237 | 36 % | 72 (2) | 0.2744 | 0.44 | no |
| `bomb` | `s<=0.01%` | 195, 236 | 60 % | 145 (14) | 0.4220 | 0.27 | no |
| `bomb` | `s<=0.1%` | 195, 236-237 | 60 % | 212 (14) | 0.4370 | 0.26 | no |
| `traintnl` | strict | | 64 % | 0 | 0.3423 | 0.54 | no |
| `traintnl` | `n<=10`, `n<=100`, `s<=0.1%` | 163, 229-231 | 69 % | 26 (9) | 0.3535 | 0.53 | no |
| `traintnl` | `s<=0.01%` | 229-231 | 68 % | 19 (9) | 0.3504 | 0.53 | no |


Each admitted index as its share of capture pixels (rows 0..184, frames `[0::4]`), then our actor pixels on it over all scored frames and the scored frames they fall in:

| Film | Admitted index: capture share, actor px (frames) |
|---|---|
| `intro` | 163: 13.5 %, 51 (29); 205: 1.2 %, 31 (15); 208: 5.5 %, 524 (25); 227: 0.2 %, 19 (19); 228: 0.9 %, 23 (22); 229: 3.1 %, 1 (1); 230: 4.6 %, 5 (5); 231: 3.4 %, 36 (34); 232: 2.5 %, 56 (47); 233: 1.6 %, 24 (17); 234: 1.0 %, 92 (36) |
| `land` | 161: 2.8 %, 20 (1); 162: 3.5 %, 35 (2); 163: 0.7 %, 14 (1); 229: 0.7 %, 199 (50); 230: 1.6 %, 232 (54); 231: 1.4 %, 335 (69); 232: 1.1 %, 617 (95); 233: 1.0 %, 549 (70); 234: 1.2 %, 580 (93); 235: 1.0 %, 530 (90) |
| `location` | 76: 12.7 %, 207 (39); 163: 1.1 %, 88 (59); 230: 1.4 %, 585 (84); 231: 1.9 %, 580 (68); 232: 2.0 %, 445 (81); 233: 1.6 %, 702 (82) |
| `bomb` | 195: 24.4 %, 140 (14); 236: 1.1 %, 5 (1); 237: 0.8 %, 67 (2) |
| `traintnl` | 163: 0.8 %, 7 (4); 229: 1.5 %, 10 (9); 230: 1.2 %, 8 (8); 231: 1.7 %, 1 (1) |

* **An edge-sized tolerance changes little.**
  `n<=10` admits 5 to 26 px in at most 9 frames per index; `intro`'s ratio goes from 0.96 to 0.93 and a shift still beats (0,0), `land` and `location` gain nothing.
* **The tolerances that fix `intro` and `location` admit actor paint, not edges.**
  `intro`'s `n<=100`, `s<=0.01%` and `s<=0.1%` and `location`'s `s<=0.01%` and `s<=0.1%` admit 93 to 2,607 px, the most-painted admitted index in 34 to 84 frames (`s<=1%`, not listed, admits 1,631 on `intro` and 10,389 on `location`).
  `location`'s `n<=100` admits 88 px (163, in 59 frames) and does not change its discrimination (ratio 0.96).
  `location`'s gain at `s<=0.01%` is index 76 alone, the index under the #504 foreground fault.
* **`land`'s sky comes back only at `s<=1%`**, which admits 3,111 actor px with one index in 95 frames: our actors paint those sky indices through the film.
* **The strict rule's output moves with the render.**
  On this tree `bomb` 195 has 140 actor px in 14 frames (1 px in 1 frame on `d2cd090`), and the strict rule gives `traintnl` 164 (0 actor px), which its committed row lacks.
  On tree `5ad0346` `traintnl` 164 carries 1,376 actor px in 50 frames and the rule leaves it out again, while `balloon` 228 and `ctry` 236 gain 4 and 6 actor px and #614 dropped them.
  _Source: [recheck after the sky drawer](../../work/2026-11/614_background-bands-drift/journal.md#2026-11-20-strict-rule-on-every-reference-film-after-the-sky-drawer)._

Sky indices come back as follows: `n<=10` restores `intro` 229-230 (6 px in 5 frames), `s<=0.01%` `intro` 229-231 (most-painted index in 34 frames), `n<=100` `intro` 227-234 (47 frames), and `s<=1%` `land` 229-235 (95 frames).
_Source: [ctry and tolerances](../../work/2026-11/505_ctry-band-tolerance/journal.md#2026-11-16-strict-rule-on-ctry-and-per-index-tolerances)._

## 4. Candidate sweeps

For a hypothesis with a few dozen variants (axis permutations, Euler order and signs, camera or actor offsets):

1. Add a temporary `DBG_<NAME>` environment switch at the one place the variant applies (read with `std::env::var`).
   The switch itself never lands in the code; step 5 keeps it as a patch.
2. Run [`python/scripts/parity_sweep.py`](../../python/scripts/parity_sweep.py), as one command (in the background if the product is large):

   ```bash
   mise run sweep -- --var DBG_PITCH=0,-2 --var DBG_DY=0,-0.3 [--films ctry,intro] [--probe film|iou] [--keep-best] [--jobs N]
   ```

   It builds `stunt-cli` once, renders every combination of the `--var` values for each film with those variables in the environment (flags from [`method.md`](method.md) section 1; each film's capture and `.FLM` come from its [`references.toml`](references.toml) row and the corpus), scores each with `stuntreel parity`, and prints one line per variant sorted best first, then the winner.
   Every film `references.toml` pins is the default and the ranking is by mean SSIM over them, so a gain on one film that costs another shows up in the table.
   With `--track`, and the round's `--target` ranges, the sweep instead judges every variant against the first value's by the adoption rule, and its `--record` writes the figures behind the verdict into the work folder, for `mise run judge -- --recheck` ([`score-a-render-change.md`](../../docs/howto/score-a-render-change.md) § 8).
   `--jobs N` (default 8, capped by cores and pairs) runs N (variant, film) pairs at once, with the table in the same order as a sequential run ([`evidence-limits.md`](evidence-limits.md) section 3 has the cost per job).
   Render directories go under `build/scratch/sweep/` and are deleted after scoring.
3. `--probe iou` adds the actor-window IoU of section 3 per film, for a hypothesis about an actor (it reads each film's `background` bands from its `references.toml` row; a film whose row has none shows `-` in the actor column and keeps its SSIM).
   `--keep-best` keeps the winner's render directory and writes `crop_<film>.png` there: section 1's crop of the frame with the largest actor.
   Look at it before trusting a score change.
4. Re-run the winner against the other films if `--films` narrowed the sweep.
   Three CTRY-only gains (camera height, terrain base, hero lift) regressed `INTRO.FLM` and were not adopted.
5. For a winner you adopt, keep the switch until its PR pictures and scores are made ([Evidence for a rendering PR](../../.agents/skills/improving-render-parity/pr-evidence.md)), since `mise run frame -- --var` needs it.
   Before removing any switch, adopted or not, save it as a patch from Git Bash: `git diff HEAD -- <paths> > work/<YYYY-MM>/<folder>/switches/DBG_<NAME>.diff` (`git add -N` a new file first), and cite that file in the journal entry.
   A later rule change can then rescore the case: `git apply --check`, then `git apply`, on the commit the entry's **Method** names.
   Then `git restore <paths>` to remove it.
   Record the outcome, including a negative one, as a journal entry in the work item's folder and in the note that owns the residual.

`--data-root <dir>` points the tool at another copy of `corpus/` and the reference captures.
A worktree normally needs neither: `capture-ref`, `parity` and `sweep` read the corpus and captures from the configured data root, with no link in the checkout ([ADR 0036](../../docs/adr/0036-worktrees-reach-shared-state-by-configuration.md)).
The flag is for CI, for a machine that keeps its data elsewhere, and for scoring one checkout's captures from another.
Smoke check: with an eye-height switch, `DBG_EYE_DY=0,-0.3` reproduces the eye-height sweep in [`framing-and-actors.md`](framing-and-actors.md) (CTRY 0.771 and 0.782, INTRO 0.676 and 0.669).

   `--no-build` scores with the existing release binary (useful when another session holds it); `--reuse DIR` scores an existing `DIR/<film>` tree and renders nothing; `--retime N` relabels that tree by N ticks before scoring (section 6).
   Two variants whose per-film SSIM and IoU agree to four decimals print `warning: variants ... scored identically; the switch may not be wired` — that is the `is_ok()` trap of section 5 firing.
   A winner within 0.002 of the runner-up is marked `noise floor +/-0.002; winner is ~within noise`.
   Both entry points preflight before building: a missing capture is named with `mise run capture-ref`, and a held release binary fails with `release binary is in use; rerun with --no-build or wait`.

## 5. Environment pitfalls

* Python on Windows opens text as cp1252: pass `encoding="utf-8"` or read bytes, or a `§` is written as byte `0xA7` and `ruff` rejects the file.
* wgpu's maximum buffer is 256 MiB.
  An 80-face sphere (700 MB on CTRY) and the 20-face INTRO world (312 MB) both exceeded it; spheres are 20-face and sub-pixel props are culled (see [`log.md`](../../work/2026-10/parity-log/log.md)).
* Capture indices are named by ordinal and renders by film tick; match them through `report.json`'s `per_frame` entries, not by number.
* **Depth effects in `mode13h.wgsl`.**
  Use the affine view depth `(rotation_proj * eye_pos).w` (`eye_pos` is the eye-relative position the model matrix gives), never `length(eye_pos)`.
  Euclidean distance is not affine in world space, so perspective-correct interpolation across a kilometre-sized terrain triangle is invalid; the first depth cue built on it read about 4 km for every terrain fragment (`[Bounded Observation]`).
* **Render determinism.**
  Two separate processes rendering ticks 589 and 590 wrote byte-identical `.idx` planes, and in 2026-10 three separately built binaries scored 0.7706, 0.7708 and 0.7718 on `CTRY.FLM`; on 2026-11-07, three builds of `740c608` rendered byte-identically on an RTX 4070 ([`evidence-limits.md`](evidence-limits.md) section 3).
* **The release binary is shared.**
  Another session's build or benchmark holds `target/release/stuntreel.exe`, and `cargo build` then fails with "Access is denied".
  `--no-build` uses the binary as it stands; the preflight names the lock before any render starts.

## 6. Timing hypotheses (post-hoc retime)

The page timing is modelled in the renderer: `--headless` samples the scene at `tick - 1`, so the store keys state `T - 1` at `T`, and a captured page is scored against the render at its `render_tick`: the state at `slot_clock - slot_ticks` for a capture that logged those words, else the state at `film_tick - 1` ([`capture.md` § 4](../playone-exe/capture.md#4-observed-results), [ADR 0057](../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md)).
Timing questions must therefore not need a rebuild.
`retime` relabels an existing render by N ticks and writes it as a new render store; `--reuse` and `--retime` carry that into a score in one command:

```bash
python python/scripts/parity_probe.py retime \
    --ours build/parity/ours/ctry_current --reference <data root>/captures/ctry/<id> \
    --out build/scratch/retime/ctry --by -1 [--allow-missing] [--force]
mise run sweep -- --reuse build/scratch/retime --films ctry,intro --no-build
# or, scoring the existing _current renders in one command:
mise run parity -- --no-render --retime -1 --no-build
```

Target tick `t` gets the planes, palette and `render.json` entry of source `t + N`, relabelled to `t`, where `t` is each captured frame's `render_tick` (its tag for a capture without the slot words), written into a new store.
The sign follows the renderer: offset 0 is the capture's own pairing, and `-1` lands one state earlier.
A non-empty `--out` is refused unless `--force`; a source outside the rendered range is reported, and since ±1 always drops one end tick, pass `--allow-missing` (the `parity_run` wrapper does).
Moving the palette entry with the planes matters: the hand-made shift that discovered the page lag kept the original tick's palette entry and under-reported INTRO (0.6793 against 0.6799 with the entry relabelled).

Measured `mean_ssim_scored` (CTRY / INTRO, 2026-10-23, post-page-timing build):

| `--by` | CTRY | INTRO | scored frames |
|---|---|---|---|
| 0 | 0.7732 | 0.6799 | 114/140, 209/213 |
| -1 | 0.7723 | 0.6773 | 113/139, 208/212 |

Offset 0 is the peak on both films and fractional phases around it are worse (§ 13), so the page phase is a whole tick and the renderer's `tick - 1` stays hardcoded.
Offset 0 is also the film-mean peak over -2..+2 on all seven reference films at `e2981f3d`, where every page was paired by its tag; the measurements in this table and the next are by tag.
A per-frame phase from the capture's emulator time (`t - 1 + φ`, φ the fitted tick minus the tag) lowers the seven-film mean: scaled by 0.5 it moves the mean from 0.9044 to 0.9034, LOCATION from 0.8728 to 0.8691 and INTRO from 0.8833 to 0.8791 while BOMB rises from 0.8949 to 0.8965, scaled by 1 the mean falls to 0.9024, and no variant adopts.
_Source: [a frame's off-model tick changes with the capture's settings](../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-a-frames-off-model-tick-changes-with-the-captures-settings) and [rendering each frame at its emulator-time phase](../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-rendering-each-frame-at-its-emulator-time-phase)._
Use this path for timing hypotheses only: it says nothing about geometry, and it changes no committed render.
The first version of this test copied every render one tick back by hand while another process held `target/release/stuntreel.exe`; the fix was then confirmed by a fresh release render once the binary freed.

## 7. No-rebuild experiments on the capture

Two experiments change the capture instead of the render, so they need neither a rebuild nor a PNG edit, because the capture is scored from its index plane and palette (`[Bounded Observation]`, 2026-10-23, `213cb23`):

* **Shift** the captured scene's rows or columns by a few pixels and re-score.
  This equals shifting the render by the opposite amount and measures how much of the residual is framing.
* **Recolour** the capture's flat-ground pixels to our render's index to measure how much of the loss they own (results in [`attribution.md`](attribution.md)).

Neither has a subcommand; both were one-off scripts under `build/scratch/`.
Prefer them to a render-side switch whenever the question is "how much would this be worth" rather than "what is the right value".

## 8. Tool coverage

Every repeated analysis has a home: baseline render and score is `mise run parity`; candidate products are `mise run sweep`; tick shifts are `parity_probe.py retime` or the `--reuse`/`--retime` flags (which move the palette entry with the planes to the shifted tick; the hand-made shift left it stale); the identical-variant warning catches `std::env::var(...).is_ok()` treating `"0"` as set, which once cost two sweeps.
A decoder change across every stock shape is `stuntreel shape-views --archive X [--shapes IDS|FILE] [--views top,side,front] --out DIR`: orthographic views through the real renderer, back faces culled, and a `manifest.json` of each shape's geometry hash.
`mise run shape-diff -- --var DBG_X=0,1 [--shapes IDS|FILE]` runs it once per value over `SUPERSET.ALL`, lists the shapes whose hash changed and draws a before|after sheet of only those.
Before it, an export loop took over 10 minutes for the stock aircraft and PIL views drawn without culling misread a fix twice (issue #277).
Two captures of one film (recapture noise, or another archive, build or sound setting) compare page by page with `mise run capture-compare -- <A> <B> [--shift N] [--pair render]`, which warns when their settings differ and pairs by `film_tick` unless `--pair render` pairs by the render tick the slot words name.
Where one palette index lies in the capture and in our render is `parity_probe.py index` ([section 10](#10-one-palette-index-index)).
Still hand-rolled, with no subcommand yet: the 11x11 loss-window ranking (`windows`), the per-layer index histogram (`index-diff`) and the sand-coverage count (`coverage`).

## 9. Origin markers (proposed, not built)

Draw a small solid marker at each actor and prop origin in our render.
A marker in the right place under a wrong shape is a decode error; a marker that is itself misplaced is a placement error.
Alberto Marnetto used orange cubes above each scenery asset for this split ([*Vibe-exploring Stunt Island*](https://marnetto.net/2026/04/26/vibe-exploring-si)).
Build it when `shift` and `iou` cannot tell the two apart.

## 10. One palette index (`index`)

```bash
mise run parity-probe -- index --film balloon --ticks 155,200 --index 239
mise run parity-probe -- index --film balloon --ticks 155,200 --index 228-238 --ours build/scratch/frame/balloon/store
```

For each film tick it prints, for the capture and for our render, the pixel count of one palette index (or an inclusive range such as `228-238`), its bounding box `x0,y0,x1,y1` and its centroid `x,y`, then the centroid offset `dx dy`, ours minus the capture's.
It counts index-plane pixels in the viewport rows (the same plane the other probes read), so the answer does not depend on how a PNG or the palette colours it.
An absent index prints a count of 0 with `-` for its box and centroid, and the offset is `-` when either side is empty; a tick the capture lacks prints its nearest captured ticks, as `mise run frame` does, and a captured tick the render holds no page for prints `not in the render`.

With `--film` alone it renders the ticks once (`--no-build` reuses the release binary, `--software-only` forces the software adapter) into `build/scratch/index/<film>`, replacing that folder, and reads the capture through the verified snapshot `mise run frame` uses.
With `--ours <render directory>` it reads that store and renders nothing, so a retimed render or a `DBG_` variant from `mise run frame` is measured as is.

`[Bounded Observation]`, 2026-11-18, `15a615e`, lavapipe: index 239 holds 1,746 capture pixels at both `vault-balloon` ticks 155 and 200, in a 47 x 46 box whose centroid is (221.00, 157.50) at tick 155 and (224.00, 154.50) at tick 200, and our default render holds none at either tick (#755).
Which feature that index is, and why ours lacks it, is #617's question, not this probe's: it reports where, not why.

## 11. Backdrop registration (`register`)

```bash
mise run parity-probe -- register --ours build/parity/ours/land_current --reference captures/vault-land/frames --ticks 177,419 [--time-reach 4] [--shift-reach 6] [--with-props]
```

For each captured film tick it asks whether a render-tick offset or a whole-page shift better lands our backdrop on the capture's.
It compares, by palette index, our backdrop pixels (layers sky, ocean and terrain, more than `--pad` px, default 8, from any prop, actor or credit pixel) that lie within one pixel of an index edge in our page; away from an edge, flat sky and ground agree under any small move, so the probe leaves them out.
`--with-props` compares prop pixels too.
Each row prints the tick, the compared pixel count and the agreement as rendered, then three bests, each as `k dx dy agreement gain`: `time`, the render tick `t + k` in ±`--time-reach` with no shift; `page`, the shift in ±`--shift-reach` at `k = 0` (our pixel at `(x, y)` against the capture's at `(x + dx, y + dy)`, as for `shift`); and `joint`, both, which an offset and a shift compensating each other can overfit.
Ties go to the smaller move.
A page with no backdrop edge prints `0 no backdrop edges`.
What it found on the readout ticks is [`framing-and-actors.md` § 4](framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift).

## 12. Edge offsets (`edges`)

```bash
mise run parity-probe -- edges --ours build/parity/ours/location_current --reference captures/vault-location/frames --ticks 2003,2080 [--reach 2]
```

For each captured film tick it asks which way, and how far, the pixels a layer draws beside an index edge sit from the capture's.
A pixel is mismatched when its palette index differs from the capture's and the readout mask (button bar, cursor, timer) leaves it in.
Each count is per render layer class, grouped as the index map groups them (`uncovered`, `ocean`, `terrain`, `prop`, `actor`); the index map's credits and unknown layers are left out, so a credits pixel counts nowhere.
A pixel our render leaves uncovered where the capture draws an object counts under `uncovered`.
A class line prints the tick, the class, its mismatched pixels, those of them within a pixel of an index change in our page, and those of the latter with a four-neighbour where the capture shows our index; then, per axis, the four-neighbours counted on the low side of the view centre (left, or above) toward it and away from it, and on the high side the same.
The view centre is half the view's width and rows, (160, 92.5) for the 320 × 185 view (our optical axis; `PLAYONE`'s projection centre is the pixel (160, 92)), against pixel centres, so row 92 counts on neither side, while column 160, onto which `PLAYONE` truncates offsets of under a column either way, counts on the high side.
Last comes the best whole-class shift in ±`--reach` at 1 px steps, as `dx dy agreement gain`, over the class's pixels beside an edge (our pixel at `(x, y)` against the capture's at `(x + dx, y + dy)`, as for `register`; ties to the smaller move).
Below it a `region` line gives the class's 4-connected region with the most mismatched pixels: its box, that count, its centroid's offset from the view centre, whether it touches the view's border, and its own best shift.
Touching shapes of one class are one region, since the probe reads no shape plane.
`shift` (section 2) tries even offsets only, so it cannot tell a one-pixel move from none; this probe can.
A move toward the centre on both sides is truncation's signature ([`sod-vm-lines-spans.md` § 8.14](../playone-exe/sod-vm-lines-spans.md#814-projected-points-are-truncated-toward-the-centre)); one sign on both sides with a whole-class gain is a page or camera offset.
`--offset k` reads our page `k` ticks after the one the scorer pairs, to separate a timing error from an edge's placement.
What it found on #1168's frames is [`framing-and-actors.md` § 4](framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift).
