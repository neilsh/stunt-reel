//! The open-model fit the page's worker runs (ADR 0068): the open-assets zip in, the fitted
//! models out as bytes for [`stunt_scene::handoff::decode_open_models`] on the page.

use stunt_scene::island_features::{OpenModels, load_open_models};
use stunt_scene::{MemSource, OpenAssets};

/// The open-assets zip's folder of open-model tables.
pub const OPEN_PREFIX: &str = "data/open/";

/// The open-assets zip's folder of asset packs.
pub const PACKS_PREFIX: &str = "assets/packs/";

/// The zip `bytes` as an asset source.
fn zip_source(bytes: &[u8]) -> Result<MemSource, String> {
    MemSource::from_zip(bytes).map_err(|e| e.to_string())
}

/// `source` as the open-model assets the zip lays out.
fn assets(source: &MemSource) -> OpenAssets<'_> {
    OpenAssets {
        source,
        open: OPEN_PREFIX.to_owned(),
        packs: PACKS_PREFIX.to_owned(),
    }
}

/// Fits the open models in the zip `bytes`, drawing props from `order`'s packs.
///
/// The zip is laid out as the repository lays out `data/open/` and `assets/packs/`, and
/// [`stunt_scene::handoff::encode_open_models`] encodes the models for the page.
///
/// # Errors
/// A message naming the file when the zip or a table in it cannot be read.
pub fn fit_open_models(bytes: &[u8], order: &stunt_scene::PackOrder) -> Result<OpenModels, String> {
    let source = zip_source(bytes)?;
    load_open_models(&assets(&source), order)
}

/// The packs the open-assets zip `bytes` offers: `generated`, then each
/// `data/open/packs/<name>.toml` table in name order.
///
/// # Errors
/// A message naming the file when the zip or a table in it cannot be read.
pub fn pack_names(bytes: &[u8]) -> Result<Vec<String>, String> {
    let source = zip_source(bytes)?;
    stunt_scene::packs::pack_names(&assets(&source))
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write as _};

    use stunt_scene::PackOrder;
    use zip::write::SimpleFileOptions;

    use super::*;

    /// The zip `entries` as one file each, stored.
    fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in entries {
            writer
                .start_file(*name, SimpleFileOptions::default())
                .unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    /// The smallest open-model folder `load_open_models` reads to its packs: no props, a bare
    /// coast, and the `picks` table's row 1.
    fn open_zip() -> Vec<u8> {
        zip_of(&[
            ("data/open/props.toml", b""),
            (
                "data/open/features.toml",
                b"[coast]\ncentre = [0, 0]\nradius = 10\n",
            ),
            (
                "data/open/packs/picks.toml",
                b"[[asset]]\nid = 1\nmodels = [\"a.glb\"]\n",
            ),
        ])
    }

    #[test]
    fn a_zip_without_the_tables_is_an_error_naming_them() {
        let error = fit_open_models(b"not a zip", &PackOrder::default()).unwrap_err();
        assert!(error.contains("zip"), "{error}");
    }

    #[test]
    fn fit_open_models_follows_the_order() {
        let zip = open_zip();
        let error = fit_open_models(&zip, &PackOrder::parse("picks,nosuch").unwrap()).unwrap_err();
        assert!(error.contains("nosuch"), "{error}");
        assert!(error.contains("generated, picks"), "{error}");
        fit_open_models(&zip, &PackOrder::parse("generated").unwrap())
            .expect("the built-in pack needs no table");
    }

    #[test]
    fn pack_names_lists_generated_and_each_table() {
        assert_eq!(pack_names(&open_zip()).unwrap(), ["generated", "picks"]);
    }
}
