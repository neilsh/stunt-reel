//! The research site's film player (#2136): builds a film's scene from bytes and draws it on a
//! canvas with WebGPU.
//!
//! The island, font and kit films come from the handbook's PLAYONE kit zip (ADR 0067), which
//! the page fetches and hands over whole; a dropped film brings its own `.FLM` and `.ALL`.
//! Everything but the browser binding (`web`, wasm only) builds natively, so the gate tests it.

pub mod alternate;
pub mod film;
pub mod open_models;
#[cfg(target_arch = "wasm32")]
pub mod web;
