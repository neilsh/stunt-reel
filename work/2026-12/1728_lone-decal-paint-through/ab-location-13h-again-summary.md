### lavapipe-3500-3620

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 10. Baseline: `base`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| base | 1030.1, 981.3, 972.2, 979.7, 984.9, 1007.9, 1023.5, 1021.7, 1008.3, 997.3 | 1002.6 | 972.2 | 972.2..1030.1 | baseline | - | 1845.6 | 2% | same |
| fix | 1050.3, 947.8, 987.7, 1000.1, 1002.1, 1005.4, 1084.4, 1034.2, 1027.6, 1058.6 | 1016.5 | 947.8 | 947.8..1084.4 | +1.4% | 2 of 10 | 1870 | 2% | differ: frames, shapes |
