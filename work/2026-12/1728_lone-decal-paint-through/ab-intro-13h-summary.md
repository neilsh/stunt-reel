### lavapipe-2380-2440

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `base`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| base | 524.5, 621.7, 608, 657.7 | 614.8 | 524.5 | 524.5..657.7 | baseline | - | 968.1 | 0% | same |
| fix | 580.7, 567.3, 612.9, 628.8 | 596.8 | 567.3 | 567.3..628.8 | -2.9% | 2 of 4 | 936.2 | 1% | same |
