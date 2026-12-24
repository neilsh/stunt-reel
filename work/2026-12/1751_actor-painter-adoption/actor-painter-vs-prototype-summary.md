### lavapipe-2380-2440

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `proto`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| proto | 657.6, 547.8, 546.9, 616.8 | 582.3 | 546.9 | 546.9..657.6 | baseline | - | 1568.5 | 2% | same |
| equiv | 560.6, 620.4, 565.9, 595.1 | 580.5 | 560.6 | 560.6..620.4 | -0.3% | 2 of 4 | 1439.8 | 1% | same |
| prod | 588.4, 582.4, 646.4, 581.9 | 585.4 | 581.9 | 581.9..646.4 | +0.5% | 2 of 4 | 1628.6 | 2% | same |
