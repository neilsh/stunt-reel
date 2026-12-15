# Plan: idiomatic Rust audit follow-up

Tracker [#2664](https://github.com/neilsh/stunt-reel/issues/2664), branched on `neilsh/idiomatic-rust` from `0ca7c46d`.
This plan breaks the December 2026 workspace scan of all 12 Rust crates into one immediate hardening PR and four scoped `status:needs-plan` follow-up issues.

## Audit fact-check on Clippy lints

The December 2026 survey initially surfaced 65 candidate Clippy lints across the crates: 43 are already active in [`Cargo.toml`](../../../Cargo.toml) via `clippy::all` and `clippy::pedantic`; 2 were already settled (`suspicious_operation_groupings` is documented as left off in [`Cargo.toml`](../../../Cargo.toml), and `match_on_vec_items` does not exist in the pinned toolchain, `rust-version = "1.100"`); 17 are added below; and 3 (`non_ascii_literal`, `cognitive_complexity`, `multiple_inherent_impl`) are left off.
The audit also evaluated the seven additional rejections listed below, bringing the total to 72.
Hit counts quoted in `Cargo.toml` and this plan are from that survey scan, not re-measured by this PR.

### Lints added to `[workspace.lints.clippy]` (17)

| Lint | Group | Workspace hits | Action |
|---|---|---|---|
| `string_add` | restriction | 4 (`stunt-scene`, `stunt-cli`) | Warn and rewrite with `push` / `writeln!` / `format!` |
| `deref_by_slicing` | restriction | 4 (`stunt-core`, `stunt-render`, `stunt-scene`) | Warn and rewrite with `&*` |
| `semicolon_inside_block` | restriction | 0 | Warn as preventive guard |
| `mutex_integer` | restriction | 0 | Warn as preventive guard |
| `rc_mutex` | restriction | 0 | Warn as preventive guard |
| `create_dir` | restriction | 0 | Warn as preventive guard |
| `fn_to_numeric_cast_any` | restriction | 0 | Warn as preventive guard |
| `branches_sharing_code` | nursery | 2 (`stunt-core`, `stunt-render`) | Warn and hoist shared tail statement |
| `iter_on_single_items` | nursery | 2 (`stunt-gltf`, `stunt-scene`) | Warn and use `std::iter::once` or `HashMap::from` |
| `trait_duplication_in_bounds` | nursery | 0 | Warn as preventive guard |
| `string_lit_as_bytes` | nursery | 0 | Warn as preventive guard |
| `future_not_send` | nursery | 0 | Warn as preventive guard |
| `non_send_fields_in_send_ty` | nursery | 0 | Warn as preventive guard |
| `large_stack_frames` | nursery | 0 | Warn as preventive guard |
| `iter_on_empty_collections` | nursery | 0 | Warn as preventive guard |
| `equatable_if_let` | nursery | 0 | Warn as preventive guard |
| `empty_enums` | nursery | 0 | Warn as preventive guard |

### Lints evaluated and left off

- `pattern_type_mismatch` (~403+ hits): conflicts with edition-2024 match ergonomics.
- `default_numeric_fallback` (~1,540 hits): conflicts with `separated_literal_suffix`.
- `pub_use` (~100 hits): crate facade re-exports are intentional.
- `single_call_fn` (~258 hits), `absolute_paths` (~496 hits), `rc_buffer` (shared caches), and `float_arithmetic` (thousands): too noisy for this codebase.
- `non_ascii_literal` (10 hits): CLI output uses real Unicode typography such as em-dashes, and a `stunt-gen` test exercises a non-ASCII colour input.
- `cognitive_complexity` (5 hits): overlaps `too_many_lines = "allow"` for decoders and soft-frozen `open_model_gen`.
- `multiple_inherent_impl` (5 hits): conflicts with `#[cfg(test)]` impl splits.

### Crate-scoped `arithmetic_side_effects` and `wasm32` `clippy.toml` guards

- `stunt-parity` (`#![warn(clippy::arithmetic_side_effects)]`): 14 Clippy hits across 5 files plus an unchecked `.sum()` in [`video_derived.rs`](../../../crates/stunt-parity/src/video_derived.rs), including real integer overflow panics on deserialized JSON counts under `[profile.release] overflow-checks = true`.
- `stunt-plane-wasm`: 1 hit in [`mesh.rs`](../../../crates/stunt-plane-wasm/src/mesh.rs); opts in with checked addition.
- `stunt-open-assets`: 2 hits in [`main.rs`](../../../crates/stunt-open-assets/src/main.rs) (`placed * triangles` and `kib * 1024`); opts in with checked multiplication and a fallible placed-triangle total.
- `stunt-scene` (137 hits), `stunt-player` (110 hits), and `stunt-player-wasm` (244 hits) stay off alongside `stunt-cli`, `stunt-render`, `stunt-gen`, `stunt-gltf`, and `stunt-score` per `#162`: their hits are mostly bounded float, mesh, pixel-tiling, scoring, and export math rather than untrusted file-byte offsets. One unguarded `pixels * ticks` multiplication in `stunt-score`'s render-store decoder is outside this PR and filed as `#2670`.
- `stunt-player`, `stunt-player-wasm`, and `stunt-plane-wasm` all compile for `wasm32` in `mise run check-wasm` with zero non-test `std::{fs,time,env,path,process}` usage, so each gets a `clippy.toml` matching [`crates/stunt-scene/clippy.toml`](../../../crates/stunt-scene/clippy.toml) (`#2135`), with `stunt-plane-wasm/tests/mesh.rs` expecting the test-only fs/env/path lints.

## Five-PR slice DAG

1. **PR 1 ([#2665](https://github.com/neilsh/stunt-reel/issues/2665), this branch `neilsh/idiomatic-rust`)**: Vetted workspace Clippy guards, wasm file-free `clippy.toml` files, and checked arithmetic in `stunt-parity`, `stunt-plane-wasm`, and `stunt-open-assets`.
2. **PR 2 ([#2666](https://github.com/neilsh/stunt-reel/issues/2666), follow-up)**: Stringly-typed errors across `stunt-gen` (`Display`/`Error` on `BoxError`, `ProfileError`, `ExtrudeError`, `JointError`), `stunt-scene`/`stunt-player-wasm` (`AssetError` erasure and `Result<_, String>`), `stunt-core::flm`, `stunt-parity` (`ArtifactError`), and `stunt-open-assets`.
3. **PR 3 ([#2667](https://github.com/neilsh/stunt-reel/issues/2667), follow-up)**: `FromStr`/`Display` on types (`CameraChoice`, `Drawn`, `Quality`, `PlayerLook`, `PackOrder`, `Code`), structured JSON instead of `Debug` quoting (`stunt-player/src/inspect.rs`, `stunt-open-assets`), stable `Display` over `Debug` in `stunt-gltf::shape::visibility_text`, and Seam 3 evaluation of whether to change `NodeId`'s existing `Display`.
4. **PR 4 ([#2668](https://github.com/neilsh/stunt-reel/issues/2668), follow-up)**: Needless buffer clones, double-collects, owned prefix strings, and manual `io::copy` loops across `stunt-gltf`, `stunt-core::sod::gouraud`, `stunt-parity::capture`, `stunt-player-wasm::web`, `stunt-scene::assets`, and `stunt-score`.
5. **PR 5 ([#2669](https://github.com/neilsh/stunt-reel/issues/2669), follow-up)**: Duplicated helpers (`SodModelIr::vertex`, `is_sha256`, sky flood-fill, `Kit::scene`), `stunt-cli` `ExitCode` dispatch, removing the three crate-wide doc/attribute `#![allow(...)]` suppressions in [`stunt-scene/src/lib.rs`](../../../crates/stunt-scene/src/lib.rs), `PlayerCamera` encapsulation plus pre-existing `wasm32` clippy warnings in `stunt-player-wasm/src/web.rs`, and loop/API hygiene, while leaving soft-frozen `open_model_gen` ([ADR 0072](../../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md)) untouched and respecting Seam Contracts.

## Parity overflow fix specification (PR 1)

- `crates/stunt-parity/src/render.rs`: `Geometry::validate` rejects `width * height` overflowing `usize` with `ArtifactError::Geometry`; `Geometry::pixel_count` uses saturating multiplication; `validate_chunks` checks `usize::try_from(chunk.ticks)` and `next_tick.checked_add(ticks)` returning `ArtifactError::RenderStore` on overflow; `locate` uses `checked_add` and `saturating_sub`; index diagnostics use `saturating_add`.
- `crates/stunt-parity/src/report.rs`: `Report::validate` checks `frames.checked_add(unmatched) == Some(reference_frames)` and `scored_frames.checked_add(excluded_frames) == Some(frames)` so `usize::MAX` inputs return `ArtifactError::ReportInconsistent`.
- `crates/stunt-parity/src/video_derived.rs`: `VideoDerived::validate` sums `check.offsets.values()` with `try_fold(0u64, |acc, &n| acc.checked_add(n))` and checks `exact_pages + split_pages + band_pages` with `checked_add`, returning `ArtifactError::VideoLog` on overflow.
- `crates/stunt-parity/src/video.rs` and `capture.rs`: use `checked_add` for palette change bounds and `saturating_add` for 1-based ordinal diagnostics.
- `crates/stunt-parity/tests/it/{report_test,video_derived_test,render_test}.rs`: add regression tests covering overflowing `Report`, `ReferenceCheck`, `Geometry`, and `RenderRecord` chunk counts.

## Verification

- `mise run fmt-check-rust`
- `mise run lint-rust`
- `mise run check-wasm` (compiles the wasm crates; it is a `cargo check`, not Clippy, so also run scoped `cargo clippy --target wasm32-unknown-unknown` on `stunt-player`, `stunt-player-wasm`, and `stunt-plane-wasm` to exercise the new `clippy.toml` guards)
- `mise run doc`
- `mise run check-rust-matrix`
- `cargo test` across all modified crates (`mise run test-rust` via `mise run check` runs the full workspace)
- `mise run doc-health`
- `mise run check`
