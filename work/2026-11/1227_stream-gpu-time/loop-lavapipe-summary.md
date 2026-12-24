### lavapipe-12-8262

Adapter: llvmpipe (LLVM 21.1.7, 256 bits). Rounds: 4. Baseline: `main`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| main | 24390.9, 24951.6, 24117.6, 24396.6 | 24393.7 | 24117.6 | 24117.6..24951.6 | baseline | - | 25474.8 | 6% | same |
| diff | 24067.2, 24084.6, 24856, 23812.6 | 24075.9 | 23812.6 | 23812.6..24856 | -1.3% | 3 of 4 | 25142 | 4% | same |
