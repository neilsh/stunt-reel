//! One integration-test binary for stunt-script: each sibling file is a module here.

#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "integration tests assert by panicking, and their helpers sit outside #[test] fns"
)]

mod build_props;
mod build_test;
mod check_test;
mod export_corpus_test;
mod export_test;
mod load_test;
mod schema_test;
mod write_test;

use std::collections::BTreeMap;

use stunt_script::{Names, check, load};

/// The committed example script.
pub(crate) const BARN_RUN: &str =
    include_str!("../../../../tests/fixtures/film_script_barn_run.toml");

/// Names holding every id the example uses.
pub(crate) fn names() -> Names {
    let name = |id, name: &str| (id, name.to_owned());
    Names {
        models: BTreeMap::from([
            name(0x7F19, "Sopwith Camel"),
            name(0x4150, "grey tow truck"),
        ]),
        sounds: BTreeMap::from([name(0xC319, "Explosion#7")]),
    }
}

/// The example with each `(from, to)` replaced; `from` must be in it once.
pub(crate) fn edited(edits: &[(&str, &str)]) -> String {
    edits.iter().fold(BARN_RUN.to_owned(), |text, (from, to)| {
        assert_eq!(
            text.matches(from).count(),
            1,
            "{from:?} is in the example once"
        );
        text.replace(from, to)
    })
}

/// What checking `text` prints.
pub(crate) fn lines(text: &str) -> Vec<String> {
    check(&load(text).expect("the script loads"), &names())
        .iter()
        .map(ToString::to_string)
        .collect()
}
