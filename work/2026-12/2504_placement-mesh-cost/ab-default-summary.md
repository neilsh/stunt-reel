### lavapipe-3680-3979

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `before`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| before | 1810.4, 2178.4, 2192.5, 2016.7 | 2097.5 | 1810.4 | 1810.4..2192.5 | baseline | - | 2921.2 | 4% | same |
| after | 1849.7, 2008.8, 2164.5, 2092.4 | 2050.6 | 1849.7 | 1849.7..2164.5 | -2.2% | 2 of 4 | 2845 | 3% | same |
