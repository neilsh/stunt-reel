---
summary: "Procedures for diagnosing one parity discrepancy: `parity_probe.py` modes, `DBG_` switch sweeps via `mise run sweep`, capture-side experiments, and environment pitfalls."
sidebar_label: "Parity probes"
---
# Parity Probes: Diagnosing One Discrepancy

Procedures for finding out *what* is wrong once [`method.md`](method.md) says *where* the loss is.
Terms are those of [`GLOSSARY.md`](../../../GLOSSARY.md).
Dated outcomes go in journal entries; earlier ones are rows of the [parity log](../../../work/2026-10/parity-log/log.md) and the notes it links; the helpers are [`python/scripts/parity_probe.py`](../../../python/scripts/parity_probe.py) and [`parity_sweep.py`](../../../python/scripts/parity_sweep.py).

All probes read a capture directory (`<data root>/captures/<film>/<id>`, `tick_NNNN.idx` by ordinal) and a render store (index and layer planes by film tick, read through `RenderStore`).
"Object pixels" are capture pixels outside the film's `background` bands and not index 0 or 255; `shift` and `iou` take the backdrop index bands from the `background` field of the `references.toml` row of the film the capture's `meta.json` names, and refuse a film whose row has none (every reference film's row records one; [`backdrop-bands.md`](backdrop-bands.md)).

## 1. Side-by-side crop (`crop`)

```bash
python python/scripts/parity_probe.py crop --ours build/parity/ours/ctry 9 97 60 20 260 160 --out build/scratch/crop.png
```

Capture on the left, ours on the right, each named, one frame region, nearest-neighbour scaled.
Use it on any frame before trusting a score change: it is how the orientation sweep's best candidate was seen to be a plan view of the wrong aircraft.

## 2. Silhouette offset (`shift`)

Slides our actor silhouette (layer id 16 and up) over the capture's object pixels and prints, per scored frame, `film_tick`, silhouette size, best `dx`, `dy` and the hit fraction.
A consistent `dy` across frames with a stable silhouette size means a placement error rather than a shape error.
It showed the CTRY hero aircraft 10 to 14 rows low ([`hero-aircraft-placement.md`](../aircraft/hero-aircraft-placement.md)).

Each row also gives the world's own shift in the same frame: the whole-frame `dx`, `dy` (every even offset up to `--world-reach`, default 12, ties going to the smaller shift) that makes the most of our non-actor pixels equal the capture's index, with our actor left out and so is every capture object pixel within 8 px of our silhouette moved by the actor shift (the capture's aircraft, even where it is larger than ours, while scenery away from every actor stays in), and that fraction (`world_agree`).
The closing line gives the medians of the actor shift, the world shift and actor minus world.
Read the actor residual against that difference, not against a world baseline copied from an older note: the world's own shift moves whenever the camera or projection changes (it went from about -4 rows to 0 with the 256 px projection).
`world_agree` compares raw palette indices, not colours, so it is low where the two pick different indices (terrain shading, dithering) and blind to a palette whose colours differ at the same index; the SSIM capture-shift scores in [`attribution.md`](../surveys/attribution.md#ruled-out) remain the authority for the world's framing.

## 3. Actor-window IoU (`iou`)

IoU of our actor pixels against capture object pixels inside the actor's bounding box padded by 25 px, averaged over every second scored frame.
Whole-film SSIM could not rank 48 model orientations (0.770 to 0.777); this can.

**Trap (`[Bounded Observation]`).**
IoU rewards silhouette coverage.
The best of 48 orientations scored 0.247 against 0.109 for the current one, yet its crop was a monoplane seen from above while the capture is a biplane seen from behind at about 45 degrees.
Treat an IoU gain as a lead, and confirm it with a crop (section 1).

**Backdrop bands** (`background` in each `references.toml` row): the rule that sets them, the snippet that re-derives them, the per-film table and the per-index tolerance experiment (#505) are in [`backdrop-bands.md`](backdrop-bands.md).

## 4. Candidate sweeps

For a hypothesis with a few dozen variants (axis permutations, Euler order and signs, camera or actor offsets):

1. Add a temporary `DBG_<NAME>` environment switch at the one place the variant applies (read with `std::env::var`).
   The switch itself never lands in the code; step 5 keeps it as a patch.
2. Run [`python/scripts/parity_sweep.py`](../../../python/scripts/parity_sweep.py), as one command (in the background if the product is large):

   ```bash
   mise run sweep -- --var DBG_PITCH=0,-2 --var DBG_DY=0,-0.3 [--films ctry,intro] [--probe film|iou] [--keep-best] [--jobs N]
   ```

   It builds `stunt-cli` once, renders every combination of the `--var` values for each film with those variables in the environment (flags from [`method.md`](method.md) section 1; each film's capture and `.FLM` come from its [`references.toml`](../references.toml) row and the corpus), scores each with `stuntreel parity`, and prints one line per variant sorted best first, then the winner.
   Every film `references.toml` pins is the default and the ranking is by mean SSIM over them, so a gain on one film that costs another shows up in the table.
   With `--track`, and the round's `--target` ranges, the sweep instead judges every variant against the first value's by the adoption rule, and its `--record` writes the figures behind the verdict into the work folder, for `mise run judge -- --recheck` ([`judge-a-candidate-against-a-baseline.md`](../../../docs/howto/judge-a-candidate-against-a-baseline.md)).
   `--jobs N` (default 8, capped by cores and pairs) runs N (variant, film) pairs at once, with the table in the same order as a sequential run ([`evidence-limits.md`](evidence-limits.md) section 3 has the cost per job).
   Render directories go under `build/scratch/sweep/` and are deleted after scoring.
3. `--probe iou` adds the actor-window IoU of section 3 per film, for a hypothesis about an actor (it reads each film's `background` bands from its `references.toml` row; a film whose row has none shows `-` in the actor column and keeps its SSIM).
   `--keep-best` keeps the winner's render directory and writes `crop_<film>.png` there: section 1's crop of the frame with the largest actor.
   Look at it before trusting a score change.
4. Re-run the winner against the other films if `--films` narrowed the sweep.
   Three CTRY-only gains (camera height, terrain base, hero lift) regressed `INTRO.FLM` and were not adopted.
5. For a winner you adopt, keep the switch until its PR pictures and scores are made ([Evidence for a rendering PR](../../../.agents/skills/improving-render-parity/pr-evidence.md)), since `mise run frame -- --var` needs it.
   Before removing any switch, adopted or not, save it as a patch from Git Bash: `git diff HEAD -- <paths> > work/<YYYY-MM>/<folder>/switches/DBG_<NAME>.diff` (`git add -N` a new file first), and cite that file in the journal entry.
   A later rule change can then rescore the case: `git apply --check`, then `git apply`, on the commit the entry's **Method** names.
   Then `git restore <paths>` to remove it.
   Record the outcome, including a negative one, as a journal entry in the work item's folder and in the note that owns the residual.

`--data-root <dir>` points the tool at another copy of `corpus/` and the reference captures.
A worktree normally needs neither: `capture-ref`, `parity` and `sweep` read the corpus and captures from the configured data root, with no link in the checkout ([ADR 0036](../../../docs/adr/0036-worktrees-reach-shared-state-by-configuration.md)).
The flag is for CI, for a machine that keeps its data elsewhere, and for scoring one checkout's captures from another.
Smoke check: with an eye-height switch, `DBG_EYE_DY=0,-0.3` reproduces the eye-height sweep in [`framing-and-actors.md`](../drawing/framing-and-actors.md) (CTRY 0.771 and 0.782, INTRO 0.676 and 0.669).

   `--no-build` scores with the existing release binary (useful when another session holds it); `--reuse DIR` scores an existing `DIR/<film>` tree and renders nothing; `--retime N` relabels that tree by N ticks before scoring (section 6).
   Two variants whose per-film SSIM and IoU agree to four decimals print `warning: variants ... scored identically; the switch may not be wired` — that is the `is_ok()` trap of section 5 firing.
   A winner within 0.002 of the runner-up is marked `noise floor +/-0.002; winner is ~within noise`.
   Both entry points preflight before building: a missing capture is named with `mise run capture-ref`, and a held release binary fails with `release binary is in use; rerun with --no-build or wait`.

## 5. Environment pitfalls

* Python on Windows opens text as cp1252: pass `encoding="utf-8"` or read bytes, or a `§` is written as byte `0xA7` and `ruff` rejects the file.
* wgpu's maximum buffer is 256 MiB.
  An 80-face sphere (700 MB on CTRY) and the 20-face INTRO world (312 MB) both exceeded it; spheres are 20-face and sub-pixel props are culled (see [`log.md`](../../../work/2026-10/parity-log/log.md)).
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

The page timing is modelled in the renderer: `--headless` samples the scene at `tick - 1`, so the store keys state `T - 1` at `T`, and a captured page is scored against the render at its `render_tick`: the state at `slot_clock - slot_ticks` for a capture that logged those words, or at `slot_clock` on a page whose words repeat the previous frame's ([`page-timing.md` § 3](../../playone-exe/page-timing.md#3-a-read-after-its-own-passs-copy)), else the state at `film_tick - 1` ([`page-timing.md`](../../playone-exe/page-timing.md), [ADR 0057](../../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md)).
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
A page drawn at bank span 1 (ADR 0057's 2026-11-29 amendment) is not scored on a retimed store, which holds no render of the shifted tick at that span: on LOCATION's reference that leaves 575 of its 732 scored pages at ±1 and ±2. _Source: [the pages that pair a tick or two early](../../../work/2026-12/1549_early-pages/journal.md#2026-12-02-the-pages-that-pair-a-tick-or-two-early-and-the-other-gainers-on-the-seven-films)._
Moving the palette entry with the planes matters: the hand-made shift that discovered the page lag kept the original tick's palette entry and under-reported INTRO (0.6793 against 0.6799 with the entry relabelled).

Measured `mean_ssim_scored` (CTRY / INTRO, 2026-10-23, post-page-timing build):

| `--by` | CTRY | INTRO | scored frames |
|---|---|---|---|
| 0 | 0.7732 | 0.6799 | 114/140, 209/213 |
| -1 | 0.7723 | 0.6773 | 113/139, 208/212 |

Offset 0 is the peak on both films and fractional phases around it are worse (§ 13), so the page phase is a whole tick and the renderer's `tick - 1` stays hardcoded.
Offset 0 is also the film-mean peak over -2..+2 on all seven reference films at `e2981f3d`, where every page was paired by its tag; the measurements in this table and the next are by tag.
A per-frame phase from the capture's emulator time (`t - 1 + φ`, φ the fitted tick minus the tag) lowers the seven-film mean: scaled by 0.5 it moves the mean from 0.9044 to 0.9034, LOCATION from 0.8728 to 0.8691 and INTRO from 0.8833 to 0.8791 while BOMB rises from 0.8949 to 0.8965, scaled by 1 the mean falls to 0.9024, and no variant adopts.
_Source: [a frame's off-model tick changes with the capture's settings](../../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-a-frames-off-model-tick-changes-with-the-captures-settings) and [rendering each frame at its emulator-time phase](../../../work/2026-11/1033_per-frame-time-offsets/journal.md#2026-11-23-rendering-each-frame-at-its-emulator-time-phase)._
Use this path for timing hypotheses only: it says nothing about geometry, and it changes no committed render.
The first version of this test copied every render one tick back by hand while another process held `target/release/stuntreel.exe`; the fix was then confirmed by a fresh release render once the binary freed.

## 7. No-rebuild experiments on the capture

Two experiments change the capture instead of the render, so they need neither a rebuild nor a PNG edit, because the capture is scored from its index plane and palette (`[Bounded Observation]`, 2026-10-23, `213cb23`):

* **Shift** the captured scene's rows or columns by a few pixels and re-score.
  This equals shifting the render by the opposite amount and measures how much of the residual is framing.
* **Recolour** the capture's flat-ground pixels to our render's index to measure how much of the loss they own (results in [`attribution.md`](../surveys/attribution.md)).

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
What it found on the readout ticks is [`framing-and-actors.md` § 4](../drawing/framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift).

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
A move toward the centre on both sides is truncation's signature ([`sod-vm-spans.md`](../../playone-exe/sod-vm-spans.md#projected-points-are-truncated-toward-the-centre)); one sign on both sides with a whole-class gain is a page or camera offset.
`--offset k` reads our page `k` ticks after the one the scorer pairs, to separate a timing error from an edge's placement.
What it found on #1168's frames is [`framing-and-actors.md` § 4](../drawing/framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift).
