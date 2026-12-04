### lavapipe-2380-2440

Adapter: llvmpipe (LLVM 20.1.2, 256 bits). Rounds: 4. Baseline: `base`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| base | 435.5, 386.9, 403.2, 423.5 | 413.4 | 386.9 | 386.9..435.5 | baseline | - | 1219 | 2% | same |
| paint | 558.2, 589.7, 559.3, 530.6 | 558.8 | 530.6 | 530.6..589.7 | +35.2% | 0 of 4 | 1428.4 | 1% | differ: frames |
