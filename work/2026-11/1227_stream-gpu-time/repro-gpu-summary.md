### gpu-12-8262

Adapter: NVIDIA GeForce RTX 4070 Laptop GPU. Rounds: 4. Baseline: `prestream`.

| Variant | Loop ms by round | Median | Min | Range | Change | Faster | Wall median | Other load | Stores |
|---|---|---|---|---|---|---|---|---|---|
| prestream | 9131.5, 9095.8, 9186.1, 8954.8 | 9113.6 | 8954.8 | 8954.8..9186.1 | baseline | - | 10897.2 | 5% | same |
| main | 10355.8, 10344.1, 10281.9, 10432.5 | 10349.9 | 10281.9 | 10281.9..10432.5 | +13.6% | 0 of 4 | 11531.5 | 5% | differ: frames, layers |
