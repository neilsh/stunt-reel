//! The open-model fit the page's worker runs (ADR 0068): the open-assets zip in, the fitted
//! models out as bytes for [`stunt_scene::handoff::decode_open_models`] on the page.

use stunt_scene::handoff::encode_open_models;
use stunt_scene::island_features::load_open_models;
use stunt_scene::{MemSource, OpenAssets};

/// The open-assets zip's folder of open-model tables.
pub const OPEN_PREFIX: &str = "data/open/";

/// The open-assets zip's folder of asset packs.
pub const PACKS_PREFIX: &str = "assets/packs/";

/// Fits the open models in the zip `bytes`, laid out as the repository lays out `data/open/` and
/// `assets/packs/`, and encodes them.
///
/// # Errors
/// A message naming the file when the zip or a table in it cannot be read, or the models
/// cannot be encoded.
pub fn fit_open_models(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let source = MemSource::from_zip(bytes).map_err(|e| e.to_string())?;
    let models = load_open_models(
        &OpenAssets {
            source: &source,
            open: OPEN_PREFIX.to_owned(),
            packs: PACKS_PREFIX.to_owned(),
        },
        &stunt_scene::PackOrder::default(),
    )?;
    encode_open_models(&models).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zip_without_the_tables_is_an_error_naming_them() {
        let error = fit_open_models(b"not a zip").unwrap_err();
        assert!(error.contains("zip"), "{error}");
    }
}
