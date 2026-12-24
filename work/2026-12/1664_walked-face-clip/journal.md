# Journal: walked faces' over pixels (#1664)

Every run below is on `main` `761241c` plus uncommitted switches, lavapipe (`llvmpipe`), the cloud `captures` archive.
The switches: #1552's `DBG_CORNER.diff` (its `tessellate.rs` hunk by `normals` resolved by hand, keeping both), #1628's `DBG_NOOUTLINE.diff`, and this folder's [`switches/DBG_WALK.diff`](switches/DBG_WALK.diff) (the whole shader and `pipeline.rs` diff, the other two's shader parts included), which adds `DBG_WALK_SPAN` and `DBG_WALK_CLIP`, read from the environment by `pipeline.rs`.

## 2026-12-02: the walked faces' over pixels are their outline quads past the walk's span

- **Question**: of the over pixels #1628 counted (245 on walked faces, 49 outline quads only and 5 fill on seven frames at `c1e0ff4`), which lie past the span `PLAYONE`'s Gouraud filler writes, and which does each of our primitives draw ([`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) open question 3)?
- **Method**: `DBG_WALK_SPAN=1` draws each walked fragment's membership as its index: 1 fill inside its polygon's walk span (rows `top..bottom`, columns `left..right` of the column walk `walk_shade` runs, both inclusive, [`sod-vm-spans.md`](../../../research/playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends)), 2 fill past it, 3 and 4 the same for an outline quad's fragment (the vertex stage marks a `FLAG_LINE` corner), 5 a polygon the walk does not run on.
  An outline quad carries its edge ends' shape word (`outline.rs` `outlined_with_words`), so a walked face's outline is walked too.
  `DBG_WALK_CLIP` discards a walked fragment past its span: 1 fill and outlines, 2 fill only, 3 outlines only.
  [`render.sh`](render.sh) `main` renders the eight frames' stores (base, face, `c0h`, `nol`, `span`, `clip0..3`), and [`split.py`](split.py) splits #1552's over set ([`classes.py`](../1552_aircraft-face-corners/classes.py)) by the fragment our render leaves on each pixel and scores each clip variant against `clip0` over the page; output [`raw/split-main.txt`](raw/split-main.txt).
  BOMB 958, 1277, 1904, 2850, 3158, LOCATION 1233 and LAND 12 are summed; LOCATION 134 (paired at only 94.1% by #1628) is printed apart.
- **Result**: at `761241c` the seven frames have 302 over pixels (299 at `c1e0ff4`).
  229 are a walked face's outline quad past the walk's span, 15 a walked face's outline inside it, 2 a walked face's fill inside it, 50 an outline quad of a face not walked, and 6 the fill of a face not walked; no over pixel is a walked face's fill past its span.
  So of #1628's 245 walked-fragment pixels nearly all are outline quads, not the rasteriser's fill: on these frames the fill of a walked face never leaves the walk's span.
  The clip, over the whole page against `clip0`: variants 1 (fill and outlines) and 3 (outlines only) are identical, fixing 376 pixels (228 of them over pixels; the rest are not split, and that they are where an outline crossed a neighbouring face is `[Hypothesis]`) and breaking 10, gaining on all seven frames; variant 2 (fill only) changes no pixel.
  At LOCATION 134, left out, variant 1 fixes 67 and breaks 10.
  [`pictures.py`](pictures.py) draws the capture, `clip0` and `clip1` side by side on four of the frames, the actors' box six pixels wider, four times: [BOMB 1277](images/bomb-1277-walked-face-clip.png), [BOMB 2850](images/bomb-2850-walked-face-clip.png), [LOCATION 1233](images/location-1233-walked-face-clip.png), [LAND 12](images/land-12-walked-face-clip.png).
- **Verdict**: the walked faces' over pixels are their outline quads past `PLAYONE`'s span; clipping a walked polygon's fragments to its span, the rule as read, fixes them at a cost of 10 pixels on seven frames.
  `[Bounded Observation]`: seven frames on three films, lavapipe at `761241c`.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1.

## 2026-12-02: the clip over every reference film

- **Question**: does clipping each walked polygon's fragments to its walk span (`DBG_WALK_CLIP=1`) adopt by the adoption rule?
- **Method**: evidence track (the filler `0x75DB` writes only the span-table builder `0xCA5D`'s rows and inclusive spans, [`terrain-shade.md` § 6](../../../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp)).
  Target frames, #1465's: `--target bomb:950-1300 --target bomb:1580-1910 --target bomb:2840-3160 --target location:130-1240 --target land:0-20 --target intro:1000-1005`.
  Variant 3 is left out of the sweep: on the seven frames it draws what variant 1 does, and variant 1 needs no line mark.
  `mise run sweep -- --var DBG_WALK_CLIP=0,1 --track evidence --record work/2026-12/1664_walked-face-clip --topic walked-face-clip <targets> --jobs 2`.
- **Result**: `winner: DBG_WALK_CLIP=1 adopts (evidence, film means; target idx +0.0008 attribution; worst target frame -0.0006 bomb:1299)`, and `mise run judge -- --recheck` on [`sweeps/walked-face-clip.toml`](sweeps/walked-face-clip.toml) gives the same line.
  Mean SSIM over the seven films rises from 0.9599 to 0.9610, and every film rises: `balloon` 0.9470 to 0.9502, `land` 0.9638 to 0.9656, `bomb` 0.9662 to 0.9674, `intro` 0.9590 to 0.9599, `ctry` 0.9729 to 0.9732, `location` 0.9492 to 0.9495, `traintnl` 0.9613 to 0.9615.
  No frame falls by more than 0.005; the target frames gain 0.0024 SSIM on average and the worst falls 0.0006 (BOMB 1299).
- **Verdict**: adopted.
  The clip is unconditional since `6c558df`: once the walk runs, `gouraud_index` returns `OFF_SPAN` for a fragment `walk_covers` leaves out, and `drawn_index` discards it; a polygon that falls back to the fan is not clipped.
  A later commit on the branch runs the shade walk before the coverage test, so a failed shade walk falls back to the fan instead of clipping; the repin after it moved no score.
  `[Bounded Observation]`: seven reference films, lavapipe at `761241c`.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1 and [`render-model.md` § 2](../../../research/parity/drawing/render-model.md).

## 2026-12-02: pictures of the clip on the other four films

- **Question**: on the films the sweep moved without a paired frame (CTRY, INTRO, BALLOON, TRAINTNL), what does the clip change?
- **Method**: `mise run parity -- --software-only` with `crates/` at `761241c` (before) beside the branch's run (after, `crates/` tree `324db2a`), each film's two renders linked as `clip0` and `clip1`; [`films.py`](films.py) picks the matched frame with the most changed pixels and draws capture, before and after, cropped to the change twelve pixels wider, four times.
- **Result**: CTRY 353 (61 pixels changed), INTRO 2410 (98), BALLOON 749 (122), TRAINTNL 1189 (78): [CTRY](images/ctry-353-walked-face-clip.png), [INTRO](images/intro-2410-walked-face-clip.png), [BALLOON](images/balloon-749-walked-face-clip.png), [TRAINTNL](images/traintnl-1189-walked-face-clip.png).
  On BALLOON 749 the clip removes a column of outline pixels along the flag's right side that the capture does not show.
- **Verdict**: control (pictures for the pull request); no figure here is a finding.
- **Lives in**: this journal.
