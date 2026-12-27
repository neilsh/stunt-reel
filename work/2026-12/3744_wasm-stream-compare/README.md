---
title: "perf(stunt-render): make the world stream's chunk comparison cheap in wasm"
started: 2026-12-27
issue: 3744
outcome: ""
---

# perf(stunt-render): make the world stream's chunk comparison cheap in wasm

## Root cause (verified in disassembly)

On `wasm32-unknown-unknown` (rustc `1.100.1`), `<[u8]>::eq` (and `<[u64]>::eq`) lowers to `compiler_builtins::memcmp`, which is a 1-byte-at-a-time `i32.load8_u` loop (`base-noinline.raw.wasm` func `10828` at `0x9bfed7`).
Replacing it on `wasm32` with `chunks_eq_words` (`as_chunks::<16>()` + `u128::from_le_bytes`) lowers to an inline 16-byte loop (`i64.load 0` / `i64.load 8` / `i64.xor` / `i64.or`), calling `memcmp` only for a `<16`-byte tail when `len & 15 != 0`.
Native builds keep `a == b` (libc vectorized `memcmp`).

## Measurements so far

Raw data: [`web-profiles.csv`](web-profiles.csv) (Chromium 1255 SwiftShader, `prof.cjs --software --size 96x72 --mode cpu --serial --passes 3`, 60 frames).

| Variant | Span | Run | `frame_callback` | `StreamBuffers::write` | `dirty_runs` (share) | `writeBuffer` | Bytes written |
|---|---|--:|--:|--:|--:|--:|--:|
| `base-noinline` | `police 10:30:1` | 1 | 29.939 ms | 8.443 ms | 6.366 ms (21.3%) | 1.121 ms | 2.790 MB |
| `cand-a-noinline` | `police 10:30:1` | 1 | 25.363 ms | 3.991 ms | 1.955 ms (7.7%) | 1.145 ms | 2.790 MB |
| `cand-a-noinline` | `police 10:30:1` | 2 | 25.545 ms | 3.965 ms | 1.948 ms (7.6%) | 1.063 ms | 2.790 MB |

On `POLICE 10:30:1`, `dirty_runs` dropped from 6.366 ms (21.3% of callback) to 1.95 ms (7.6–7.7%, ~3.26× faster and 36% of baseline's share), with identical bytes written.

## Verification done

- `mise exec -- cargo test --locked -p stunt-render --lib stream_buffers`: 11/11 passed (including 2 new tests for `chunks_eq_words` and `dirty_runs` across lengths, alignments, partial tails, and diff positions).
- `wasm32` disassembly verified in built `stunt_player_wasm.wasm`.
- `CARGO_TARGET_DIR=target/check mise exec -- cargo clippy --locked -p stunt-player-wasm --target wasm32-unknown-unknown -- -D warnings`: zero warnings in `stream_buffers.rs` (only pre-existing `clippy::drop_non_drop` at `crates/stunt-render/src/video.rs:260` on wasm32).

## Follow-up remaining before merge

1. Finish `noinline` Chromium profiles (`prof.cjs --software --size 96x72 --mode cpu --serial`) on the remaining #3739 spans:
   - `police 10:30:1` (`base-noinline` r2)
   - `loc 1300:1308:1` (`base-noinline`, `cand-a-noinline`, passes=2)
   - `sz3 400:408:1` (`base-noinline`, `cand-a-noinline`, passes=2)
   - `sz3 5500:5508:1` (`base-noinline`, `cand-a-noinline`, passes=2)
   - `sz3 6180:6188:1` (`base-noinline`, `cand-a-noinline`, passes=2)
2. Run the `write-all` probe (skip `dirty_runs` and `resident`, write whole stream with one `write_buffer`) on `police 10:30:1`, `loc 1300:1308:1`, and `sz3 5500:5508:1` to compare against `cand-a`.
3. Run shipped-code A/B (no `#[inline(never)]`) on `police 10:30:1` and `sz3 5500:5508:1`.
4. Verify browser stills match (SHA-256) between `base-shipped` and `cand-a-shipped` on `police` (10, 20, 29), `loc` (1300, 1304, 1307), and `sz3` (400, 404, 5500, 5504) at `320x200`.
5. Write `journal.md`, `research/render-perf/wasm-stream-compare.md`, link it from `research/render-perf/modern-cpu-frame.md` (Open questions #5) and from `chunks_eq_words`'s doc comment in `crates/stunt-render/src/stream_buffers.rs`, and set `outcome:` in this README.
6. Run `mise run fix`, a fresh reviewer pass over the diff and cited notes, and `mise run check`.
