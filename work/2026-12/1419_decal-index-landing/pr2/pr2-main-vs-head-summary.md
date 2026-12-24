### lavapipe-3680-3979

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 3. Baseline: `main`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| main | 2279.9, 2605.1, 2463.2 | 2463.2 | 2279.9 | 2279.9..2605.1 | baseline | - | 3833.6 | 3% | same |
| head | 2311.9, 2468.6, 2427.5 | 2427.5 | 2311.9 | 2311.9..2468.6 | -1.4% | 2 of 3 | 3714.3 | 2% | same |
