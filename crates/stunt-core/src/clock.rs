//! A wall clock for timing reports: `std::time::Instant` natively, compiled out on wasm (D11
//! of `work/2026-12/2129_web-player/plan.md`), where every elapsed time reads zero.

#[cfg(not(target_arch = "wasm32"))]
pub use std::time::Instant;

/// A clock that never advances, as `std::time::Instant` panics on `wasm32-unknown-unknown`.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, Debug)]
pub struct Instant;

#[cfg(target_arch = "wasm32")]
impl Instant {
    /// A reading of the clock.
    #[must_use]
    pub fn now() -> Self {
        Self
    }

    /// Always zero.
    #[must_use]
    pub fn elapsed(&self) -> std::time::Duration {
        std::time::Duration::ZERO
    }
}
