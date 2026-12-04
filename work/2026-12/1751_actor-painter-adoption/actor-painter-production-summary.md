### lavapipe-2380-2440

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `base`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| base | 430.5, 494, 476.3, 542.9 | 485.2 | 430.5 | 430.5..542.9 | baseline | - | 1546.9 | 1% | same |
| paint | 584.7, 636, 588.4, 763.9 | 612.2 | 584.7 | 584.7..763.9 | +26.2% | 0 of 4 | 1562.1 | 2% | differ: frames |
