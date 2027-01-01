# Journal: #3935, no ink between surfaces of one colour

## 2027-01-01: the colour test on lavapipe

- **Question**: does fading an ink line where the pixel and its two neighbours are one colour remove the lines of #3935 and the ground-tile borders of #3802, and what else does it remove?
- **Method**: the modern look rendered at 320x185 on lavapipe before (`852d9bd`) and after the shader change, and the pixels that differ counted.
  Community frames are not committed.
- **Result**: the lines at `egalloc-egalloc6` 3137 and `twars2-s` 9296 are gone, and so are the long borders round the ground tiles at `twars2-a` 8307, 8746 and 9176 and `twars2-e` 6788 and 12674.
  Short dashes remain on some tile edges at the foot of a hill, where the two colours differ (seen at `twars2-a` 8307 and 8746).
  Pixels changed: `egalloc-egalloc6` 3137 0.088%, `twars2-s` 9296 0.458%, `twars2-a` 8307 1.169%, 8746 1.311%, 9176 1.840%, `twars2-e` 6788 2.633%, 12674 0.846%, `intro` 1200 0.086%, `bomb` 3466 0.155%, `land` 617 0.002%, `ctry` 1102 0.314%, `balloon` 408 0.003%, `britain-bob2` 12597 0.235%.
  In those frames aircraft, building and hill outlines against another colour stay.
  `ctry` 1102, original, before, after: ![ctry 1102](images/ctry-1102-ink-colours.png)
- **Verdict**: adopted, on the pictures.
- **Lives in**: [Cel shading](../../../docs/modern-look-finishes.md#cel-shading).
