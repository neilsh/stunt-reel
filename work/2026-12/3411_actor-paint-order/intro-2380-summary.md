### lavapipe-2380-2440

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `main`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| main | 225.7, 219.8, 217.2, 218.3 | 219.1 | 217.2 | 217.2..225.7 | baseline | - | 803.3 | 0% | same |
| walk-order | 214.6, 207.7, 210.7, 212.5 | 211.6 | 207.7 | 207.7..214.6 | -3.4% | 4 of 4 | 796.2 | 0% | same |
