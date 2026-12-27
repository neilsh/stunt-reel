## 2026-12-27: One grey for connecting roads

- **Question**: does one road grey remove the colour steps where road pieces join?
- **Method**: LOCATION.FLM in the modern look with open models, and straight-down island mosaics, from `da7ce6b` (before) and `fee8e20` (after).
- **Result**: the diagonal highway no longer steps darker where it meets the ramps, and the truss bridge's ramps and deck match the road they join.
  The truss bridge deck turns from brown to grey.
  - [Highway from above](images/island-above-highway.png)
  - [Bridge chain from above](images/island-above-bridge-chain.png)
  - [LOCATION tick 6690, truss deck](images/location-6690-truss-deck.png)
  - [LOCATION tick 1460, red bridge](images/location-1460-red-bridge.png)
  - [LOCATION tick 6480, bridge approach](images/location-6480-approach.png)
  - [LOCATION tick 6535, diagonal highway](images/location-6535-diagonal-highway.png)
- **Verdict**: adopted, on Neil's approval of the pictures on 2026-12-26.
- **Lives in**: the doc comments of `swatch::ROAD` and `swatch::ASPHALT` in `crates/stunt-gen/src/colour.rs`.
