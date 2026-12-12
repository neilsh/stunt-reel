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
    /// with another compression method or an unsafe path (absolute, a drive, or an empty, `.` or `..` part).
    pub fn from_zip(bytes: &[u8]) -> Result<Self, AssetError> {
        let mut source = Self::new();
        source.add_zip(bytes)?;
        Ok(source)
    }

    /// Adds every file of the zip `bytes` as [`Self::from_zip`] reads them; a file this source
    /// already holds is replaced.
    ///
    /// # Errors
    /// As [`Self::from_zip`]; the files read before the error stay added.
    pub fn add_zip(&mut self, bytes: &[u8]) -> Result<(), AssetError> {
        let zip_error = |error: zip::result::ZipError| AssetError::Zip(error.to_string());
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(zip_error)?;
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).map_err(zip_error)?;
            if entry.is_dir() {
                continue;
            }
            let raw = String::from_utf8_lossy(entry.name_raw()).into_owned();
            let Some(key) = entry_key(&raw) else {
                return Err(AssetError::Zip(format!("unsafe entry path {raw}")));
            };
            let mut data = Vec::new();
            entry
                .read_to_end(&mut data)
                .map_err(|error| AssetError::Zip(format!("{key}: {error}")))?;
            self.insert(key, data);
        }
        Ok(())
    }
}

/// `name` as a '/'-separated relative key, its '\\' separators turned to '/', or `None` when it
/// is absolute, names a drive (':'), or has an empty, `.` or `..` component.
fn entry_key(name: &str) -> Option<String> {
    let key = name.replace('\\', "/");
    let safe = !key.contains(':')
        && key
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..");
    safe.then_some(key)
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
    fn a_second_zip_adds_its_files_and_replaces_a_shared_one() {
        let first = zip_of(
            &[
                ("a.toml", CompressionMethod::Stored, b"1"),
                ("p/PACK.toml", CompressionMethod::Stored, b"old"),
            ],
            &[],
        );
        let second = zip_of(
            &[
                ("p/x.glb", CompressionMethod::Deflated, b"glTF"),
                ("p/PACK.toml", CompressionMethod::Stored, b"new"),
            ],
            &[],
        );
        let mut source = MemSource::from_zip(&first).unwrap();
        source.add_zip(&second).unwrap();
        assert_eq!(source.len(), 3);
        assert_eq!(source.read("p/PACK.toml").unwrap().unwrap(), &b"new"[..]);
        assert_eq!(source.read("a.toml").unwrap().unwrap(), &b"1"[..]);
    }

    #[test]
    fn rejects_unsafe_entry_paths() {
        for name in ["../evil", "/etc/passwd", "C:\\x", "a/../b", "a//b", "./a"] {
            let bytes = zip_of(&[(name, CompressionMethod::Stored, b"x")], &[]);
            assert!(
                matches!(MemSource::from_zip(&bytes), Err(AssetError::Zip(_))),
                "{name} was accepted"
            );
        }
    }

    #[test]
    fn entry_key_turns_backslashes_into_slashes() {
        assert_eq!(entry_key("props\\a.glb").as_deref(), Some("props/a.glb"));
        assert_eq!(entry_key("a.toml").as_deref(), Some("a.toml"));
    }

    #[test]
    fn rejects_bytes_that_are_not_a_zip() {
        assert!(matches!(
            MemSource::from_zip(b"not a zip at all"),
            Err(AssetError::Zip(_))
        ));
    }
}
