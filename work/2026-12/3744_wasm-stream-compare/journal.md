# Journal

## 2026-12-27: comparing the world stream by 16-byte words on wasm

- **Question**: why `dirty_runs` takes 12–24% of the web player's frame callback, and whether comparing words halves that share with the same stills (#3744).
- **Method**: `main` at `6e3e3ec` with and without the change to `stream_buffers.rs`, 4-vCPU cloud container, `mise run site`, cloud Chromium on SwiftShader.
  [`prof.cjs`](../3739_modern-cpu-frame-prep/prof.cjs) `--software --size 96x72 --mode cpu --serial --profile`, one run at a time, the two builds alternating.
  Shares come from builds with `dirty_runs` marked `#[inline(never)]`: POLICE `10:30:1` three runs of three passes; LOCATION `1300:1308:1` and SZ3 `400:408:1`, `5500:5508:1` one run of two passes each, and SZ3 `6180:6188:1` three.
  Builds without the mark: POLICE three runs, SZ3 5500 one.
  The wasm was read with `wasm-tools print` (1.264.0) from the marked builds.
  Stills: the canvas read by `toDataURL` in the frame's own callback at 320x200, from the unmarked builds; [`stills.cjs`](stills.cjs).
- **Result**: [`web-profiles.csv`](web-profiles.csv) and [`stills.txt`](stills.txt).
  On `main`, `dirty_runs` calls `memcmp`, whose loop loads one byte per iteration (`i32.load8_u`).
  `==` on `&[u64]` and on `&[u128]` calls that `memcmp` too (rustc 1.100.1, opt-levels 3 and s), so casting to wider elements was not taken.
  With the change it loads 16 bytes per iteration (`i64.load`, `i64.load offset=8`, `i64.xor`, `i64.or`) and calls `memcmp` only for a tail.
  `dirty_runs` went from 6.22–6.86 to 1.75–1.84 ms on POLICE (23.6–24.0% to 7.4–7.7% of the callback), 4.44 to 0.91 on LOCATION (13.6% to 3.4%), 3.68 to 0.80 on SZ3 400 (16.8% to 4.1%) and 10.68 to 2.05 on SZ3 5500 (24.4% to 7.2%).
  SZ3 6180, three runs each, spent 0.05–0.09 ms in it before and 0.00–0.12 after, in frame callbacks of 11.6–13.6 and 11.4–13.9 ms.
  Bytes written a frame were the same in both builds on every span.
  Eleven stills over the three films were byte-identical between the builds.
  The committed comparison is the measured one: with `dirty_runs` marked, its disassembly matches the measured build's, and only comments differ.
- **Verdict**: adopted: the share fell below half of its baseline on the four spans where it was large, and the stills are unchanged.
- **Lives in**: [`wasm-stream-compare.md`](../../../research/render-perf/wasm-stream-compare.md).
