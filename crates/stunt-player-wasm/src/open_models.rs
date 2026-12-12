//! The open-model fit the page's worker runs (ADR 0068): the open-assets zips in, the fitted
//! models out as bytes for [`stunt_scene::handoff::decode_open_models`] on the page.
//!
//! The base zip holds every pack but the lazy ones; a lazy pack's zip (the posed `people`,
//! #2491) holds its table and models, so a fit without it leaves that pack out of the order.

use stunt_scene::island_features::{OpenModels, load_open_models};
use stunt_scene::{MemSource, OpenAssets};

/// The open-assets zip's folder of open-model tables.
pub const OPEN_PREFIX: &str = "data/open/";

/// The open-assets zip's folder of asset packs.
pub const PACKS_PREFIX: &str = "assets/packs/";

/// Fits the open models in the zips `zips`, the base zip first, each laid out as the repository
/// lays out `data/open/` and `assets/packs/`; [`stunt_scene::handoff::encode_open_models`]
/// encodes them for the page.
///
/// # Errors
/// A message naming the file when a zip or a table in it cannot be read.
pub fn fit_open_models(zips: &[&[u8]]) -> Result<OpenModels, String> {
    let mut source = MemSource::new();
    for zip in zips {
        source.add_zip(zip).map_err(|e| e.to_string())?;
    }
    load_open_models(
        &OpenAssets {
            source: &source,
            open: OPEN_PREFIX.to_owned(),
            packs: PACKS_PREFIX.to_owned(),
        },
        &stunt_scene::PackOrder::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zip_without_the_tables_is_an_error_naming_them() {
        let error = fit_open_models(&[b"not a zip"]).unwrap_err();
        assert!(error.contains("zip"), "{error}");
    }
}
