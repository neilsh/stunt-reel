# Phased delivery

The phases of [`SPEC.md`](SPEC.md) § 1.2, with the status of each.

Delivery is sequential; open work is in [GitHub issues][issues].
_Source: the Milestone 1 and 2 sign-offs (Phases 0–2) in the frozen [`TEAM_SHEET.md`](../work/2026-10/team-sheet/TEAM_SHEET.md)._

1. **Phase 0: Foundation & Static Analysis *(Status: Complete)***
   * Cargo workspace and Python package (`stunt_reel`), managed reproducibly via `mise`.
   * The four Seam contracts ([`SPEC.md` § 4](SPEC.md#4-seam-contracts)), the 100% offline synthetic fixture suite, and the unified quality gate (`mise run check`).
   * `PLAYONE.EXE` unpacked and disassembled for startup, memory, navigation and the display-list VM ([`research/playone-exe/`](../research/playone-exe/)).

2. **Phase 1: Capture Harness & AOT glTF 2.0 Exporter *(Status: Complete; Milestone 1 gate passed)***
   * Treats `PLAYONE.EXE` as a reference black-box kinematics compiler inside dosbox-automation, driven as a Lua plan over its REST API, with snapshots gated on the film clock ([`capture-dosbox-automation.md`](../research/playone-exe/capture-dosbox-automation.md), [`MEMORY_MAP.md`](../research/playone-exe/memory-map.md)).
   * Emits a synthetic trajectory oracle (hand-written kinematics under `build/oracle/`, not captured from `PLAYONE.EXE`; [ADR 0022](adr/0022-captures-are-add-only-beside-a-read-only-corpus.md)) and self-contained animated glTF 2.0 files (capture in `python/stunt_reel/tac/`; glTF export in `crates/stunt-gltf/`).

3. **Phase 2: Native Rust Engine *(Status: Complete; Milestone 2 gate passed)***
   * A zero-emulator Rust runtime (`stunt-core`, `stunt-render`, `stunt-cli`) on `wgpu`: native `.ALL`/`.RES` parsing, `.SOD` display-list transpilation into a flat arena IR, `.FLM` evaluation through `FilmTimeline`, and authentic Mode 13h flat-shaded rendering.
   * Asserts position error ($\text{RMSE} \le 0.01\text{ m}$) against the synthetic Phase 1 oracle trajectory and visual parity against captured frames (gates `G04` and `G07`, [`SPEC.md` § 5](SPEC.md#5-master-verification-matrix)).

4. **Ongoing: Fidelity Backlog *(Status: Open; Milestone 3)***
   * Decode and timing gaps found by the `CTRY.FLM` export audit, such as `OP_ANIMATE` semantics.
     Findings: [`research/parity/`](../research/parity/).

[issues]: https://github.com/neilsh/stunt-reel/issues
