### lavapipe-2380-2440

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `main`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| main | 221.5, 209.3, 216, 238.2 | 218.8 | 209.3 | 209.3..238.2 | baseline | - | 793 | 2% | same |
| walk-order | 218.2, 222.5, 216.7, 220.7 | 219.4 | 216.7 | 216.7..222.5 | +0.3% | 2 of 4 | 850.7 | 1% | same |

### lavapipe-1380-1440

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `main`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| main | 387, 388.7, 393.7, 391.8 | 390.3 | 387 | 387..393.7 | baseline | - | 967.5 | 2% | same |
| walk-order | 403.3, 405.7, 405.3, 397.9 | 404.3 | 397.9 | 397.9..405.7 | +3.6% | 0 of 4 | 1046.1 | 1% | same |
