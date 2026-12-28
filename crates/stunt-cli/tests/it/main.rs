//! One integration-test binary for stunt-cli: each sibling file is a module here, so the crate links once.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::indexing_slicing,
    reason = "integration tests assert by panicking, and their helpers sit outside #[test] fns"
)]

mod script_test;
mod set_cmd_test;
mod set_roundtrip_test;
mod timing_test;
mod workers_test;
