# Journal

## 2026-12-26: snap untinted smoke below entry 200

- **Question**: does the fix remove the white blobs and yellow rim from the Mode 13h open-model smoke?
- **Method**: `mise run open-model-stills -- --films INTRUD2 -- --software-only` on `main` at `b13da0f` and on `4a90229`.
- **Result**: before, the puffs are pure white with a yellow rim; after, they are shaded grey with no rim.
  [Game shapes beside our open models before and after](images/intrud2-9700-smoke.png).
- **Verdict**: adopted by eye.
- **Lives in**: the code and its test in [`open_model_cels.rs`](../../../crates/stunt-scene/src/open_model_cels.rs).
