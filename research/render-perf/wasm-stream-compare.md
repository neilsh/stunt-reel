---
summary: "In wasm `slice::eq` compares a byte at a time; 16-byte words cut the web player's stream comparison to under a third of its share on four of five spans (#3744)."
sidebar_label: "Wasm stream compare"
---
# Render Perf: Comparing the World Stream in Wasm

* **Scope**: the modern look's comparison of the world stream with the last frame's (`dirty_runs`, [`stream_buffers.rs`](../../crates/stunt-render/src/stream_buffers.rs)) in the web player.
* **Sources**: one cloud session on 2026-12-27 (4 vCPUs), `main` at `6e3e3ec`, Rust 1.100.1, cloud Chromium on SwiftShader at 96x72.
* **Evidence tier**: `[Bounded Observation]`.

## Cause

`slice::eq` on the stream's bytes compiles to a call of `memcmp`, and this build's `memcmp` loads one byte per loop iteration.
Comparing 16-byte words (`u128::from_le_bytes`) compiles to two `i64.load`s a side per iteration, with `memcmp` left for a tail shorter than 16 bytes.
So wasm builds compare by words; native builds keep `slice::eq`.

_Source: [comparing the world stream by 16-byte words](../../work/2026-12/3744_wasm-stream-compare/journal.md#2026-12-27-comparing-the-world-stream-by-16-byte-words-on-wasm)._

## Figures

`dirty_runs`, ms a frame and share of the page's frame callback, from builds that stop it being inlined.
POLICE and SZ3 6180 are three runs (range), the other spans one.

| Span | byte compare | word compare |
|---|--:|--:|
| POLICE 10–29 | 6.22–6.86 (23.6–24.0%) | 1.75–1.84 (7.4–7.7%) |
| LOCATION 1300–1307 | 4.44 (13.6%) | 0.91 (3.4%) |
| SZ3 400–407 | 3.68 (16.8%) | 0.80 (4.1%) |
| SZ3 5500–5507 | 10.68 (24.4%) | 2.05 (7.2%) |
| SZ3 6180–6187 | 0.05–0.09 (0.5–0.7%) | 0.00–0.12 (0.0–1.0%) |

In the builds as shipped, POLICE's frame callback took 26.4–28.4 ms before and 21.6–24.3 ms after, over three runs each.
Stills at 320x200 were byte-identical between the two builds.

_Source: [comparing the world stream by 16-byte words](../../work/2026-12/3744_wasm-stream-compare/journal.md#2026-12-27-comparing-the-world-stream-by-16-byte-words-on-wasm)._

## Ruled out

### Comparing `u64` or `u128` slices with `==`

`==` on `&[u64]` or `&[u128]` calls the same byte-loop `memcmp`, so casting the stream to wider elements is not enough ([journal](../../work/2026-12/3744_wasm-stream-compare/journal.md#2026-12-27-comparing-the-world-stream-by-16-byte-words-on-wasm)).

## Open questions

1. **Writing the whole stream without comparing** was not tried.
   It trades the remaining comparison for more `writeBuffer`, whose cost on a real GPU these SwiftShader runs cannot tell ([#3738](https://github.com/neilsh/stunt-reel/issues/3738)).
