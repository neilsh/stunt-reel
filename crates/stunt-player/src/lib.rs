//! The film player's shared logic, that needs no browser or GPU device (#2277).
//!
//! `stunt-player-wasm` binds it to the page; a native overlay could reuse it. Everything here
//! builds and is tested natively by the gate.

pub mod camera;
pub mod detail;
pub mod events;
pub mod flight;
pub mod inspect;
pub mod preview;
pub mod takeover;
