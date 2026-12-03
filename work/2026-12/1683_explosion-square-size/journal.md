# Journal

## 2026-12-03: the raster snaps the sprite's run quads like polygon vertices

**Question.**
Why does our explosion square draw about 2 px smaller than its quad ([`sod-animate.md`](../../../research/playone-exe/sod-animate.md) Open questions, "Our square's size against its geometry"): the quad's size (H1), the raster losing edge columns the quad covers (H2), or later draws or the fit (H3)?

**Method.**
On `main` `3d87bd9`, Linux lavapipe in a cloud container, with three switches never committed: `DBG_SPRITE_DUMP=1` prints each sprite's quad in raster pixels from the projection and billboard the draw uses, `DBG_SPRITE_ONLY=1` draws only the sky and the sprites, and `DBG_SPRITE_UNSNAP=1` draws the sprite pipeline through a vertex entry point that projects each corner as it is, without `playone_vertex`.
Each sprite-only render's non-sky pixels (layer plane non-zero) were compared with the pixels whose centres fall on an opaque texel of the cel stretched over the dumped quad ([`extent.txt`](extent.txt)).

**Result.**

*The quad is the right size (H1 ruled out).*
At render tick 1508 the live quad is 217.985 px at (54.816, -7.898), as #1566's dump gave (217.99 px), and at 2739 172.72 px, as #1548's fit quoted.

*The raster loses pixels the quad covers (H2).*

| Frame | Cel | Quad (px) | Pixel-centre coverage | Drawn now | Drawn unsnapped |
|---|---|---|---|---|---|
| `intro` 1508 | `0x1F09` | 217.99 | 26,576 px, columns 58..265 (208) | 26,272, columns 59..264 (206); 335 missing, 31 extra | 26,576, 58..265; none missing or extra |
| `intro` 2729 | `0x1F07` | 163.56 | 15,542, columns 82..226 | 15,266; 298 missing, 22 extra | 15,542; none |
| `intro` 2739 | `0x1F08` | 172.72 | 17,497, columns 68..223 | 17,254; 267 missing, 24 extra | 17,497; none |
| `bomb` 3466 | two `0x1F08` | 68.90 and 103.26 | 6,632, columns 99..192 (94) | 6,437, columns 100..191 (92); 204 missing, 9 extra | 6,630, 99..192; 2 missing |

`bomb` 1915 draws no sprite, so its 1 px gain in the issue is another actor's.

The sprite pipeline runs `vs_main`, whose `playone_vertex` moves each corner of every run quad to the pixel `PLAYONE`'s register projectors truncate it to, toward the projection centre, and draws it at that pixel's centre (`sod-vm-spans.md`, "Projected points are truncated toward the centre").
That is the polygon filler's rule; `OP_ANIMATE`'s blit (`0x7DE6`) fills a square from its corner and has no projected vertices.
On a square that straddles the view centre, as at 1508, it moves the left and top edges inward when their fraction is under a half and the right and bottom edges inward when it is over, so the square loses a column or row on each side about half the time, 2 px across at 1508 (an edge on the far side of the centre moves outward instead); inside, it moves each run boundary by up to a pixel.
Projected as they are, the run quads draw the pixel-centre coverage of the quad on the three `intro` frames and all but 2 pixels at `bomb` 3466, 208 columns at 1508, the capture's opaque width there (#1626).

**Verdict.**
H2, `[Bounded Observation]` (four frames of two films, lavapipe): the size loss is the polygon vertex snap applied to the sprite's run quads, not the quad's size and not a later draw.
The fix is judged on its own in the next entry.

**Lives in.**
[`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 4 and Open questions.

## 2026-12-03: the sprite's run quads projected without the vertex snap

**Question.**
Does drawing the sprite's run quads at their own projection, as the previous entry found closes the 2 px loss, adopt on its own?

**Candidate.**
`DBG_SPRITE_UNSNAP`: `0` the baseline, `1` the sprite pipeline through `vs_sprite`, which projects each corner as it is.

**Track and targets.**
Evidence-backed (`--track evidence`): `OP_ANIMATE`'s blit, `0x7DE6` called from `0x8073` with the corner at `0x807E..0x8086`, fills a square of whole pixels and projects no vertex, so the register projectors' truncation (`0x9CF1`, `0x9D3A`) that `playone_vertex` reproduces does not apply to it (`sod-animate.md` § 3).
Targets, the issue's: `--target intro:2700-2760 --target intro:1490-1520 --target bomb:1900-1930 --target bomb:3450-3480`.

**Result.**
Sweep [`sweeps/sprite-unsnapped.toml`](sweeps/sprite-unsnapped.toml), lavapipe, every reference film: `DBG_SPRITE_UNSNAP=1` adopts on the film-mean branch, `INTRO` 0.9599 to 0.9601 and `BOMB` 0.9674 to 0.9675, the other five unchanged; target index agreement +0.0032 (attribution), worst target frame `intro:2729` -0.0034, and one frame down past 0.005, `intro:1409` -0.0070, outside the targets.

**Verdict.**
Not taken as it stands: `vs_sprite` served only the sprite pipeline, which draws the sprites the scenery walk places; a sprite the walk gives no place is drawn through the base pipeline and kept the snap, as the GPU test of the next entry, a sprite with no world, showed.
The candidate moves to the draw's uniform in the next entry and is judged again there.

## 2026-12-03: every sprite's run quads projected without the vertex snap

**Question.**
Does the previous entry's candidate adopt when it reaches every sprite draw, placed or not?

**Candidate.**
`DBG_SPRITE_UNSNAP`: `0` the baseline, `1` each sprite's `ModelUniform` marks a blitted image (its fourth word, padding until now), and `playone_vertex` leaves a vertex of such a draw where it projects, in whichever pipeline draws it.
A GPU test, `sprite::a_sprite_draws_exactly_the_pixels_its_square_covers` (since renamed `a_sprite_draws_playones_blit_of_whole_pixels` and pinning the next entry's blit; three sprites off the view centre, no world), fails at `0` with 210 pixels off the quad's pixel-centre coverage and passes at `1`.

**Track and targets.**
As the previous entry: evidence-backed, `0x7DE6` from `0x8073`, corner at `0x807E..0x8086`; `--target intro:2700-2760 --target intro:1490-1520 --target bomb:1900-1930 --target bomb:3450-3480`.

**Result.**
Sweep [`sweeps/every-sprite-unsnapped.toml`](sweeps/every-sprite-unsnapped.toml), lavapipe, every reference film: the figures repeat the previous entry's to the last digit, so every sprite the reference films score is one the walk places.
`DBG_SPRITE_UNSNAP=1` adopts on the film-mean branch, `INTRO` 0.9599 to 0.9601 and `BOMB` 0.9674 to 0.9675, the other five unchanged; target index agreement +0.0032 (attribution).

| Frame | SSIM before | after |
|---|---|---|
| `intro:1497` | 0.9425 | 0.9737 |
| `intro:1508` | 0.8932 | 0.9125 |
| `intro:2729` (worst target frame) | 0.8524 | 0.8490 |
| `intro:2740` | 0.8972 | 0.9073 |
| `bomb:3455` | 0.9280 | 0.9339 |
| `bomb:3466` | 0.9029 | 0.9074 |
| `intro:1409` (listed, outside the targets) | 0.9502 | 0.9433 |

At `intro:1409` the fall is on the small explosion, whose actor mismatch rises from 731 to 1,172 pixels in the [guard picture](images/intro-1409-every-sprite-unsnapped-guard.png); why the fuller square scores lower there was not measured, and the next entry's placement leaves that frame at 0.9435.
Pictures: [`intro-1497`](images/intro-1497-every-sprite-unsnapped.png), [`intro-2729`](images/intro-2729-every-sprite-unsnapped.png), [`bomb-3455`](images/bomb-3455-every-sprite-unsnapped.png).

**Verdict.**
Adopted (evidence-backed; one run on lavapipe), committed as the sprite's uniform marking a blitted image.

**Lives in.**
[`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 4.

## 2026-12-03: #1569's integer square and the blit's phase, on the unsnapped sprite

**Question.**
Now that our square draws the pixels its quad covers, 208 columns at `intro:1508` as the capture's, do `PLAYONE`'s integer square or the blit's sampling phase adopt?

**Candidate.**
#1569's [`DBG_SPRITE_SQUARE`](../1569_explosion-integer-square/switches/DBG_SPRITE_SQUARE.diff), applied on top of the fix with its first hunk merged by hand around the blitted uniform, never committed: `0` the baseline, `1` the integer square on our view, `2` that square at the blit's phase, `3` our exact quad at the blit's phase.

**Track and targets.**
Evidence-backed (`--track evidence`), `0x8073`'s corner at `0x807E..0x8086` and `0x7DE6`'s step fraction cleared at `0x7DFB` and `0x7E62` (`sod-animate.md` § 3).
Targets, the issue's: `--target intro:2700-2760 --target intro:1490-1520 --target bomb:1900-1930 --target bomb:3450-3480`.

**Result.**
Sweep [`sweeps/integer-square-unsnapped.toml`](sweeps/integer-square-unsnapped.toml), lavapipe, every reference film; the baseline is the previous entry's adopted render.

| Variant | `CTRY` | `INTRO` | `BOMB` | Target SSIM | Worst target frame |
|---|---|---|---|---|---|
| `0` | 0.9732 | 0.9601 | 0.9675 | - | - |
| `1`, integer square | 0.9733 | 0.9605 | 0.9676 | +0.0074 | `intro:1497` -0.0350 |
| `2`, integer square at the blit's phase | 0.9734 | 0.9610 | 0.9677 | +0.0208 | `intro:1508` -0.0198 |
| `3`, exact quad at the blit's phase | 0.9732 | 0.9596 | 0.9675 | -0.0079 | `intro:1508` -0.0874 |

`LAND`, `BALLOON`, `TRAINTNL` and `LOCATION` do not move under any variant.
The winner line: `DBG_SPRITE_SQUARE=2 adopts (evidence, film means; target idx +0.0203 attribution; worst target frame -0.0198 intro:1508; 1 frames down >0.005, listed)`.
Under `2` the frames that move past 0.005 are `intro:2729` 0.8490 to 0.9705, `bomb:3466` 0.9074 to 0.9613, `intro:2740` 0.9073 to 0.9568, `bomb:3455` 0.9339 to 0.9606, `ctry:871` 0.9606 to 0.9769, `intro:1497` 0.9737 to 0.9898, `bomb:3477`, `intro:2718`, `intro:1398` and `ctry:881` up by 0.006 to 0.012, and `intro:1508` alone down, 0.9125 to 0.8927.
Pictures: [`intro-2729`](images/intro-2729-integer-square-unsnapped.png), [`bomb-3466`](images/bomb-3466-integer-square-unsnapped.png), [`intro-1508`](images/intro-1508-integer-square-unsnapped.png).

At `intro:1508` the integer square is 217 px, the floor of our 217.985 px quad at state 1507, against the capture's 218 px (#1626's fit); `PLAYONE`'s own size at a state is ours less 0.04 to 0.86 px on 18 of 20 draws and 0.05 and 0.08 px more on two (#1566), so at our state 1507 it would most likely draw 217 px, and the capture's 218 px square comes from a slightly later slot clock than our state (`[Hypothesis]`: the page's fractional slot clock was not read).
The unsnapped exact quad drew the capture's 208 opaque columns there because its 217.985 px covers 218 columns.

**Verdict.**
Variant `2` adopted (evidence-backed; one run on lavapipe), committed as `RasterSquare` with `BLIT_PHASE`; the switch is reverted.
`intro:1508`'s fall, inside the 0.025 bound, is most likely the size its state gives rather than the drawing (`[Hypothesis]`, as above).

**Lives in.**
[`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 4, Ruled out and Open questions.

## 2026-12-03: the CTRY picture for the PR

`CTRY` moves under the adopted change but the targeted sweep drew no `CTRY` frame, so `mise run frame -- --film ctry --ticks 871 --crop 100,40,260,160 --scale 3` was run on `main` `a9b2311` and on this branch's head, and the two top rows composed as capture, before, after: [`ctry-871-blit-square.png`](images/ctry-871-blit-square.png) (`ctry:871` 0.9606 to 0.9769 in the sweep).
