### lavapipe-12-8262

Adapter: llvmpipe (LLVM 21.1.7, 256 bits). Rounds: 4. Baseline: `base`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| base | 28709.7, 28100.5, 27954.8, 28011.7 | 28056.1 | 27954.8 | 27954.8..28709.7 | baseline | - | 29631.3 | 5% | same |
| unbake | 28030.3, 28248.8, 28309.5, 27829.9 | 28139.6 | 27829.9 | 27829.9..28309.5 | +0.3% | 2 of 4 | 29242.7 | 5% | same |
