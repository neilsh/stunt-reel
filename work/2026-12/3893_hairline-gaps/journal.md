# Journal

## 2026-12-31: corners added where a piece's side ends part-way along an edge

- **Question**: does closing the T-junction in the presenter's head remove the dots at ELBARTO 5373 ([#3893](https://github.com/neilsh/stunt-reel/issues/3893)), and what else moves?
- **Method**: cause traced by the issue's plan on `d45ad3a` ([plan](https://github.com/neilsh/stunt-reel/issues/3893)): in shape 15135 a small hair piece painted over the skin has a corner part-way along the edge the skin shares with the hair.
  Modern and Mode 13h frames at 320x200 on lavapipe, `main` at `14acc17` against this branch, through `film_audit.render`, at the capture ticks of the seven reference films (8 a film) and five of `collage4-elbarto`.
  A strong pixel differs by more than 24 levels in some channel.
- **Result**: [`refs.txt`](refs.txt).
  Mode 13h is identical in every frame.
  The two dots at 5373 are gone.
  The most strong pixels a frame changes is 36 (`ctry` 771).
  The largest clusters of ten changed frames, seen enlarged side by side, showed no new step or bump.
- **Verdict**: adopted: it removes the fault, and nothing seen moved with it.
- **Lives in**: [`render-model.md` section 2](../../../research/parity/drawing/render-model.md#2-stage-by-stage), ADR 0085.
