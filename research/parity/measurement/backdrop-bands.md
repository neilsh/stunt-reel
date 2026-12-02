---
summary: "The rule that sets each film's backdrop index bands (`background` in `references.toml`) for the `iou` and `shift` probes, how to re-derive them, and what the strict rule and per-index tolerances cost."
sidebar_label: "Backdrop bands"
---
# Parity Probes: Backdrop Bands

The `background` bands of each film's `references.toml` row, which [`shift`](probes.md#2-silhouette-offset-shift) and [`iou`](probes.md#3-actor-window-iou-iou) read to tell object pixels from backdrop.
Terms are those of [`GLOSSARY.md`](../../../GLOSSARY.md); the probes are in [`probes.md`](probes.md).

## The backdrop-band rule

`background` in each `references.toml` row.
`[Bounded Observation]`, 2026-11-14, #490 and the #501 review, on `crates` tree `d2cd090` (`expected.gpu` was measured on `adbde141`; scores matched it to 1e-6), RTX 4070; rechecked 2026-11-20 (#614) on `crates` tree `5ad0346`, which draws the sky drawer's bands (#617).
The rule, one for all six films: an index is backdrop when

* it has at least 0.05 % of the capture's rows 0..184 over capture frames 0, 4, 8, ... of the scored frames (`[0::4]`, 25 to 183 frames);
* at least 85 % of those capture pixels lie where our layer plane is none (0), ocean (1) or terrain (2); an index our render draws mostly on the props layer (3) is scenery and stays out, however large and however well our index agrees;
* **no actor pixel of ours carries it in any scored frame** (layer 16 and up, every scored frame, not the sample): a missing backdrop index only lowers IoU, one an actor paints hides the actor;
* where the index is not mostly sky, our index equals the capture's on at least 90 % of those pixels; where it is mostly none (sky), it lies in 227-238, the sky of `CAPTURE_SKY_INDICES` (`crates/stunt-score/src/parity/mask.rs`; 224 to 226 and 239 are `[Unknown]` in [`palette-and-shading.md`](../../formats/concepts/palette-and-shading.md); why 224 to 226 stay out of the band, and count as sky only by position in `capture_sky_mask`, is [`method.md`](method.md) section 2.0).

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
_Source: [per-film derivation and shift test](../../../work/2026-11/490_background-bands/journal.md#2026-11-14-backdrop-bands-for-the-six-non-ctry-films), [ctry and tolerances](../../../work/2026-11/505_ctry-band-tolerance/journal.md#2026-11-16-strict-rule-on-ctry-and-per-index-tolerances), [recheck after the sky drawer](../../../work/2026-11/614_background-bands-drift/journal.md#2026-11-20-strict-rule-on-every-reference-film-after-the-sky-drawer)._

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
The figures are leads only (`[Bounded Observation]`, [trap](probes.md#3-actor-window-iou-iou)), for these reasons:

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
  _Source: [ctry and tolerances](../../../work/2026-11/505_ctry-band-tolerance/journal.md#2026-11-16-strict-rule-on-ctry-and-per-index-tolerances), [recheck after the sky drawer](../../../work/2026-11/614_background-bands-drift/journal.md#2026-11-20-strict-rule-on-every-reference-film-after-the-sky-drawer)._
* **Index 208 sits near the sky test.**
  Since #617 our render draws 208 as sky below the sky drawer's lowest band edge ([`palette-and-shading.md`](../../formats/concepts/palette-and-shading.md#sky-bands)), and on tree `5ad0346` 46 % of `bomb`'s capture 208 falls on our sky layer (11 % on `balloon`, 7 % on `location`).
  Past half, the rule's sky test, which admits 227 to 238 alone, would drop 208 from those bands, though `PLAYONE`'s sky drawer paints it.
  _Source: [recheck after the sky drawer](../../../work/2026-11/614_background-bands-drift/journal.md#2026-11-20-strict-rule-on-every-reference-film-after-the-sky-drawer)._
* **A render fault inflates `location`.**
  From tick 717 to 903 our render draws a black foreground quadrilateral, mostly growing, that the capture lacks ([#504](https://github.com/neilsh/stunt-reel/issues/504)).
  It overlaps capture index 76, which is no band, so it adds object pixels our actor "finds": per-frame IoU is 0.34 to 0.35 at ticks 805 to 892 against 0.05 to 0.12 at 717 to 760 (different actor content, so an inference).
  It does not lower the figure.

The final bands were not cropped by eye (the first round's were). _Source: [#490 journal](../../../work/2026-11/490_background-bands/journal.md#2026-11-14-backdrop-bands-for-the-six-non-ctry-films)._

## Per-index tolerance (#505): strict rule kept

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
  _Source: [recheck after the sky drawer](../../../work/2026-11/614_background-bands-drift/journal.md#2026-11-20-strict-rule-on-every-reference-film-after-the-sky-drawer)._

Sky indices come back as follows: `n<=10` restores `intro` 229-230 (6 px in 5 frames), `s<=0.01%` `intro` 229-231 (most-painted index in 34 frames), `n<=100` `intro` 227-234 (47 frames), and `s<=1%` `land` 229-235 (95 frames).
_Source: [ctry and tolerances](../../../work/2026-11/505_ctry-band-tolerance/journal.md#2026-11-16-strict-rule-on-ctry-and-per-index-tolerances)._
