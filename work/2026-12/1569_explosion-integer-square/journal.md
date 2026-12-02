# Journal: placing OP_ANIMATE sprites by PLAYONE's integer square (#1569)

## 2026-12-02: the integer square, with and without the blit's sampling phase

**Question.**
Does drawing each `OP_ANIMATE` sprite as `PLAYONE`'s square of whole pixels raise the reference films ([#1569](https://github.com/neilsh/stunt-reel/issues/1569))?

**Rule.**
[`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 3, image offsets `0xA9FC` (size), `0x807E..0x8086` (corner) and `0x7DE6` (blit).
The side is the truncated projected size; the point is the projected centre truncated toward the view centre, `160 + trunc(dx)`, `92 + trunc(dy)`; the top-left corner is the point less `side >> 1`.
`0x7DE6` steps the source by `width / side` and `height / side` in 16.16 from a fraction of 0 (`[cs:0x7FD0]` and `[cs:0x7FCE]` cleared at `0x7DFB` and `0x7E62` unless the square is clipped), so destination pixel `j` shows source pixel `trunc(j × step)`, where our pixel-centre raster shows `trunc((j + 0.5) × width / side)`.

**Candidate.**
`DBG_SPRITE_SQUARE` in `stunt-render`'s `scene_renderer.rs`, never committed ([`switches/DBG_SPRITE_SQUARE.diff`](switches/DBG_SPRITE_SQUARE.diff); Mode 13h perspective look only): `0` the baseline quad, `size` metres centred on the exact projection; `1` the quad moved and resized to cover `PLAYONE`'s square, computed on our view (rows 0 to 184, centre 92.5, `PLAYONE`'s centre pixel 92); `2` that square moved half a pixel right and down, so each pixel centre samples the source where `0x7DE6`'s step from 0 does (by the top-left fill rule it still covers the same pixels; unchecked on lavapipe).

**Track and targets.**
Evidence-backed (`--track evidence`), the rule above.
Target frames, the explosions #1566 traced and `CTRY`'s: `--target intro:1487-1516 --target intro:2716-2744 --target ctry:851-885`.

**Result.**
Sweep [`sweeps/integer-square.toml`](sweeps/integer-square.toml), lavapipe, every reference film.
Neither variant adopts.
`1` (the square alone) lowers `INTRO` from 0.9501 to 0.9498 and its target frames by 0.0042 SSIM (0.0026 in index agreement), its worst target frame `intro:1508` by 0.0284.
`2` (the square sampled from the blit's phase) raises the target frames by 0.0024 SSIM (0.0018 index agreement), `CTRY` by 0.0002 and `BOMB` by 0.0001, but fails the per-frame guard: `intro:1508` falls by 0.0382, past the 0.025 bound; `intro:1409` (-0.0111), `2718` (-0.0085), `2740` (-0.0069) and `1497` (-0.0067) fall too.
At `intro:1508` ([picture](images/intro-1508-integer-square.png)) the capture's square is 218 px (#1566's fit), drawn at a slot clock between the trace's 1505 and 1508; our paired state is 217.99 px across, so the floor makes it 217, a pixel smaller than the capture's, and truncating our point appears to move it away from the capture's corner, which `PLAYONE` takes through its own view (`[Bounded Observation]`, one frame) ([#1566](../1566_explosion-square-trace/journal.md#2026-12-02-playones-explosion-square-is-its-own-views-at-a-slot-clock-with-no-lag)).
The square's rule is the original's, but on our view at our paired clock it moves the square by up to a pixel in a direction no closer to the capture's than our exact quad; the half-pixel sampling phase is where the gain is (`2` against `1`: +0.0066 target SSIM).

**Verdict.**
Negative for the integer square on our view: not adopted.
The blit's sampling phase alone is the next round.

## 2026-12-02: the blit's sampling phase alone

**Question.**
Does sampling the sprite's image as `0x7DE6` does, destination pixel `j` from source `trunc(j × step)`, raise the films without the integer square that the entry above rejected?

**Candidate.**
`DBG_SPRITE_SQUARE=3`: our exact quad, its size unchanged, moved half a raster pixel right and down, so each pixel centre samples the source where the blit's step from 0 does; against `0`, the baseline.
Evidence-backed, `0x7DE6` (`0x7DFB`, `0x7E62`); the same targets: `--target intro:1487-1516 --target intro:2716-2744 --target ctry:851-885`.

**Result.**
Sweep [`sweeps/sampling-phase.toml`](sweeps/sampling-phase.toml), lavapipe, every reference film.
`3` raises `INTRO` from 0.9501 to 0.9502 and `CTRY` from 0.9666 to 0.9667, moves no other film by 0.0001, and raises the target frames by 0.0042 SSIM (0.0035 index agreement), but `intro:1508` falls by 0.0369, past the 0.025 per-frame bound, so it does not adopt; it is the only frame down by more than 0.005.
At 1508 ([picture](images/intro-1508-sampling-phase.png)) the capture's square, 218 px at (54, -9), lies left of and above our paired quad, 217.99 px at (56.13, -7.06) (#1566's figures), so half a pixel right and down moves our square further from it; on the other target frames the capture's square lies closer to ours and the phase gains.
`intro:1508`'s fall is consistent with the square's place coming from `PLAYONE`'s own view at its own slot clock rather than from the sampling (`[Bounded Observation]`, one frame of one film; #1566's unexplained BAM is still open) ([#1566](../1566_explosion-square-trace/journal.md#2026-12-02-playones-explosion-square-is-its-own-views-at-a-slot-clock-with-no-lag)), not from the sampling.

**Verdict.**
Negative: not adopted, by the per-frame guard alone.
Two rounds without an adoption park this item; the code is reverted.
Either candidate can be swept again once our view and slot clock place the square where `PLAYONE`'s is (the unexplained BAM of #1566, and the capture page's slot clock at 1508); until then the guard frame is decided by the square's place, which these candidates move by half a pixel to a pixel.

**Lives in.**
[`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 3 (the blit's phase), Ruled out and Open questions.
