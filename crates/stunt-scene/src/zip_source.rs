//! Filling a [`MemSource`] from a deflate (or stored) zip archive, the form the kit and the
//! open-assets bundle ship in (ADR 0067).

use std::io::{Cursor, Read as _};

use crate::{AssetError, MemSource};

impl MemSource {
    /// Every file of the zip `bytes`, keyed by its path inside the archive; folders are
    /// skipped. Only stored and deflate entries are supported.
    ///
    /// # Errors
    /// [`AssetError::Zip`] when the archive or an entry cannot be read, including an entry
    /// with another compression method or an unsafe path (`..` or absolute).
    pub fn from_zip(bytes: &[u8]) -> Result<Self, AssetError> {
        let zip_error = |error: zip::result::ZipError| AssetError::Zip(error.to_string());
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(zip_error)?;
        let mut source = Self::new();
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).map_err(zip_error)?;
            if entry.is_dir() {
                continue;
            }
            let Some(path) = entry.enclosed_name() else {
                return Err(AssetError::Zip(format!(
                    "unsafe entry path {}",
                    String::from_utf8_lossy(entry.name_raw())
                )));
            };
            let key = path
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            let mut data = Vec::new();
            entry
                .read_to_end(&mut data)
                .map_err(|error| AssetError::Zip(format!("{key}: {error}")))?;
            source.insert(key, data);
        }
        Ok(source)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use zip::CompressionMethod;
    use zip::write::SimpleFileOptions;

    use super::*;
    use crate::AssetSource as _;

    fn zip_of(entries: &[(&str, CompressionMethod, &[u8])], dirs: &[&str]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for dir in dirs {
            writer
                .add_directory(*dir, SimpleFileOptions::default())
                .unwrap();
        }
        for (name, method, data) in entries {
            let options = SimpleFileOptions::default().compression_method(*method);
            writer.start_file(*name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn reads_deflated_and_stored_entries_and_skips_folders() {
        let text = b"hill:peak hill:peak hill:peak hill:peak".repeat(20);
        let bytes = zip_of(
            &[
                ("FEATURES.TOML", CompressionMethod::Deflated, &text),
                ("props/House.glb", CompressionMethod::Stored, b"glTF"),
            ],
            &["props/"],
        );
        let source = MemSource::from_zip(&bytes).unwrap();
        assert_eq!(source.len(), 2);
        assert_eq!(source.read("features.toml").unwrap().unwrap(), &text[..]);
        assert_eq!(
            source.read("PROPS/house.glb").unwrap().unwrap(),
            &b"glTF"[..]
        );
        assert_eq!(source.list("props/").unwrap(), ["props/House.glb"]);
    }

    #[test]
    fn rejects_an_entry_escaping_the_root() {
        let bytes = zip_of(&[("../evil", CompressionMethod::Stored, b"x")], &[]);
        assert!(matches!(
            MemSource::from_zip(&bytes),
            Err(AssetError::Zip(_))
        ));
    }

    #[test]
    fn rejects_bytes_that_are_not_a_zip() {
        assert!(matches!(
            MemSource::from_zip(b"not a zip at all"),
            Err(AssetError::Zip(_))
        ));
    }
}
