//! The open-model fit the page's worker runs (ADR 0068): the open-assets zips in, the fitted
//! models out as bytes for [`stunt_scene::handoff::decode_open_models`] on the page.
//!
//! The base zip holds every pack but the lazy ones; a lazy pack's zip (the posed `people`,
//! #2491) holds its table and models, so a fit without it leaves that pack out of the order.

use stunt_scene::island_features::{OpenModels, load_open_models};
use stunt_scene::{AssetError, LoadError, MemSource, OpenAssets};

/// The open-assets zip's folder of open-model tables.
pub const OPEN_PREFIX: &str = "data/open/";

/// The open-assets zip's folder of asset packs.
pub const PACKS_PREFIX: &str = "assets/packs/";

/// The zips `zips`, the base first, as one asset source.
///
/// # Errors
/// [`AssetError::Zip`] when a zip cannot be read.
fn zips_source<Z: AsRef<[u8]>>(zips: impl IntoIterator<Item = Z>) -> Result<MemSource, AssetError> {
    let mut source = MemSource::new();
    for zip in zips {
        source.add_zip(zip.as_ref())?;
    }
    Ok(source)
}

/// `source` as the open-model assets the zips lay out.
fn assets(source: &MemSource) -> OpenAssets<'_> {
    OpenAssets {
        source,
        open: OPEN_PREFIX.into(),
        packs: PACKS_PREFIX.into(),
    }
}

/// Fits the open models in the zips `zips`, the base zip first, drawing props from `order`'s packs.
///
/// Each zip is laid out as the repository lays out `data/open/` and `assets/packs/`, and
/// [`stunt_scene::handoff::encode_open_models`] encodes the models for the page.
///
/// # Errors
/// [`LoadError`] naming the file when a zip or a table in it cannot be read, including
/// [`AssetError::Zip`] when the zip itself is invalid.
pub fn fit_open_models<Z: AsRef<[u8]>>(
    zips: impl IntoIterator<Item = Z>,
    order: &stunt_scene::PackOrder,
) -> Result<OpenModels, LoadError> {
    let source = zips_source(zips)?;
    load_open_models(&assets(&source), order)
}

/// The packs the open-assets zips `zips` offer: `generated`, then each table pack
/// (`data/open/packs/<name>.toml`, or a `<name>/` folder the default order names) in name order.
///
/// # Errors
/// [`LoadError`] naming the file when a zip or a table in it cannot be read, including
/// [`AssetError::Zip`] when the zip itself is invalid.
pub fn pack_names<Z: AsRef<[u8]>>(
    zips: impl IntoIterator<Item = Z>,
) -> Result<Vec<String>, LoadError> {
    let source = zips_source(zips)?;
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
        let error = fit_open_models([b"not a zip"], &PackOrder::default()).unwrap_err();
        assert!(
            matches!(error, LoadError::Asset(AssetError::Zip(_))),
            "{error:?}"
        );
        assert!(error.to_string().contains("zip"), "{error}");
    }

    #[test]
    fn fit_open_models_follows_the_order() {
        let zip = open_zip();
        let error = fit_open_models([&zip], &"picks,nosuch".parse().unwrap()).unwrap_err();
        assert!(error.to_string().contains("nosuch"), "{error}");
        assert!(error.to_string().contains("generated, picks"), "{error}");
        fit_open_models([&zip], &"generated".parse().unwrap())
            .expect("the built-in pack needs no table");
    }

    #[test]
    fn pack_names_lists_generated_and_each_table() {
        assert_eq!(pack_names([&open_zip()]).unwrap(), ["generated", "picks"]);
    }
}
