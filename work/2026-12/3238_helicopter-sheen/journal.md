# Journal

## 2026-12-23: Before and after stills of the two canopies

- **Question**: what the glass sheen and smooth shading change on the scout `0x3E3E` and tandem `0x3E12`.
- **Method**: modern stills with `--force-open-models --sun afternoon --software-only` at 1280x960, cropped, on `4ea1114` (before) and `dc7cd86` (after).
- **Result**: left is before, right is after.
Both pictures show the scout.
No film frame found shows the tandem's nose glass close up: in `BATTLE` tick 1700 it is side on and small, and changes by about 10 pixels of a 320x240 still.

![TACPREV tick 2190, the scout](images/tacprev-2190-sheen.png)

![INCOMMIN tick 7400, a scout's nose](images/incommin-7400-sheen.png)

A Mode 13h store of `TACPREV` tick 2190 is byte-identical on both commits (`frames`, `layers`, `palettes` and `shapes`).

- **Verdict**: waits for the owner's go on the pictures, recorded on the pull request.
- **Lives in**: [`modern-look-finishes.md` § Sheen](../../../docs/modern-look-finishes.md#sheen).
