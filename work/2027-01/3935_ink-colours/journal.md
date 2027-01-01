# Journal: #3935, no ink between surfaces of one colour

## 2027-01-01: the colour test on lavapipe

- **Question**: does fading an ink line where the pixel and its two neighbours are one colour remove the lines of #3935 and the ground-tile borders of #3802, and what else does it remove?
- **Method**: the modern look rendered at 320x185 on lavapipe (`film_audit.render`, `software_only`) before (`852d9bd`) and after the shader change, with the limits of `INK_COLOURS` at 0.02 and 0.05 and at 0.03 and 0.08, and the pixels that differ from before counted.
  Community frames are not committed.
- **Result**: at 0.02 and 0.05 a faint dotted line stayed on the hull at `twars2-s` 9296; at 0.03 and 0.08 it is gone but for single dots, so the higher limits were taken.
  The line at `egalloc-egalloc6` 3137 is gone under both.
  The long borders round the ground tiles at `twars2-a` 8307 and 8746 and `twars2-e` 6788 and 12674 are gone.
  Short dashes remain on some tile edges at `twars2-a` 8307 and 8746 and `twars2-e` 6788 and 12674, and at `twars2-a` 9176 lines still cross the ground where the colours on the two sides differ.
  Pixels changed at 0.03 and 0.08: `egalloc-egalloc6` 3137 0.405%, `twars2-s` 9296 0.459%, `twars2-a` 8307 1.385%, 8746 1.520%, 9176 2.615%, `twars2-e` 6788 2.924%, 12674 0.949%, `intro` 1200 0.090%, `bomb` 3466 0.270%, `land` 617 0.132%, `ctry` 1102 0.395%, `balloon` 408 0.003%, `britain-bob2` 12597 0.402%.
  Two frames partly faded to black, `ctry` 1246 (1.014%) and `land` 1071 (0.562%), look the same before and after by eye.
  In these frames aircraft, building and hill outlines against a clearly different colour stay.
  `ctry` 1102, original, before, after: ![ctry 1102](images/ctry-1102-ink-colours.png)
- **Verdict**: adopted, on the pictures.
- **Lives in**: [Cel shading](../../../docs/modern-look-finishes.md#cel-shading).
