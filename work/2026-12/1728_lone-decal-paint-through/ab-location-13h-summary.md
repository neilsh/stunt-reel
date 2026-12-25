### lavapipe-3500-3620

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `base`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| base | 970.8, 934.2, 822.6, 784.2 | 878.4 | 784.2 | 784.2..970.8 | baseline | - | 1599.7 | 1% | same |
| fix | 1040.6, 936.5, 1000.4, 856.8 | 968.5 | 856.8 | 856.8..1040.6 | +10.2% | 0 of 4 | 1747.8 | 1% | differ: frames, shapes |
