//! One integration-test binary for stunt-core: each sibling file is a module here, so the crate links once.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::default_trait_access,
    clippy::items_after_statements,
    reason = "integration tests assert by panicking, and their helpers sit outside #[test] fns"
)]

mod common;
mod contracts_shape_test;
mod contracts_trajectory_test;
mod contracts_vfs_test;
mod fixtures_test;
mod flm_axes_test;
mod flm_budget_corpus_test;
mod flm_camera_test;
mod flm_codec_test;
mod flm_fuzz;
mod flm_spec;
mod flm_timeline_props;
mod flm_timeline_test;
mod font_spec;
mod ground_split_test;
mod gtl_spec;
mod link_spec;
mod parsers_fuzz;
mod scene_detail_test;
mod scene_flown_test;
mod scene_test;
mod set_codec_test;
mod sod_budget_corpus_test;
mod sod_census_test;
mod sod_fuzz;
mod sod_spec;
mod sod_tap_test;
mod test_support;
mod vfs_fuzz;
mod vfs_props;
mod vfs_spec;
mod world_test;
mod xmidi_corpus_test;
mod xmidi_spec;
