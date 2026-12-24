### lavapipe-3680-3979

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `before`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| before | 3344.5, 3149.4, 3367.3, 3604 | 3355.9 | 3149.4 | 3149.4..3604 | baseline | - | 4458.1 | 1% | same |
| after | 3101.2, 3352.2, 3091.5, 3729.8 | 3226.7 | 3091.5 | 3091.5..3729.8 | -3.8% | 2 of 4 | 4370 | 0% | same |
