### lavapipe-3680-3979

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 3. Baseline: `main`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| main | 2157.1, 2420.9, 2141.3 | 2157.1 | 2141.3 | 2141.3..2420.9 | baseline | - | 3493.3 | 1% | same |
| head | 2338.2, 2191.2, 2306.8 | 2306.8 | 2191.2 | 2191.2..2338.2 | +6.9% | 1 of 3 | 3562 | 1% | same |
