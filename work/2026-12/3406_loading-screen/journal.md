## 2026-12-24: what the loading screen costs a load

- **Question**: does painting the screen before the load call make the first moving frame later by more than the plan's 50 ms?
- **Method**: [`first-frame.cjs`](first-frame.cjs), the built player of `main` at `59bca3f` against this branch, interleaved, headless Chromium on a software renderer in a cloud container.
  Nine loads each of `747` and `ACCIDENT` through `?film=`, with the models and the film already kept.
- **Result**: rows in [`first-frame.csv`](first-frame.csv).
  The first moving frame came later at the median by 38 ms for `747` (651 to 689 ms) and 62 ms for `ACCIDENT` (6244 to 6306 ms).
  The load call itself did not move in the same direction (`747` 320 to 326 ms, `ACCIDENT` 5911 to 5882 ms).
  The extra time is before the call: it starts later by about 30 ms for `747` and 50 ms for `ACCIDENT`, the wait for one painted frame.
- **Verdict**: kept.
  The wait is one frame and its paint, which the software renderer draws on the CPU; the screen cannot show without it.
  Not measured on a real GPU.
- **Lives in**: `painted` in [`loading.ts`](../../../site/src/player/loading.ts).
