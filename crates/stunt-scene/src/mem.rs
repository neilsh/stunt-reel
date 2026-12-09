//! An in-memory [`AssetSource`], for fetched bytes and for tests.

use std::borrow::Cow;
use std::collections::BTreeMap;

use crate::{AssetError, AssetSource};

/// An in-memory asset store, for the web player (bytes fetched up front) and for tests.
#[derive(Debug, Clone, Default)]
pub struct MemSource {
    /// Keys ASCII-lowercased, each mapping to the key as inserted and its bytes.
    assets: BTreeMap<String, (String, Vec<u8>)>,
}

impl MemSource {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds or replaces `key`; a later insert differing only in ASCII case wins.
    pub fn insert(&mut self, key: impl Into<String>, bytes: Vec<u8>) {
        let key = key.into();
        self.assets.insert(key.to_ascii_lowercase(), (key, bytes));
    }

    /// The number of distinct assets, counting keys that differ only in case once.
    #[must_use]
    pub fn len(&self) -> usize {
        self.assets.len()
    }

    /// Whether the store holds no assets.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }
}

impl<K: Into<String>> FromIterator<(K, Vec<u8>)> for MemSource {
    fn from_iter<I: IntoIterator<Item = (K, Vec<u8>)>>(iter: I) -> Self {
        let mut source = Self::new();
        for (key, bytes) in iter {
            source.insert(key, bytes);
        }
        source
    }
}

impl AssetSource for MemSource {
    fn read(&self, key: &str) -> Result<Option<Cow<'_, [u8]>>, AssetError> {
        Ok(self
            .assets
            .get(&key.to_ascii_lowercase())
            .map(|(_, bytes)| Cow::Borrowed(bytes.as_slice())))
    }

    fn list(&self, prefix: &str) -> Result<Vec<String>, AssetError> {
        let prefix = prefix.to_ascii_lowercase();
        let mut keys: Vec<String> = self
            .assets
            .range(prefix.clone()..)
            .take_while(|(key, _)| key.starts_with(&prefix))
            .filter(|(key, _)| {
                key.strip_prefix(&prefix)
                    .is_some_and(|rest| !rest.is_empty() && !rest.contains('/'))
            })
            .map(|(_, (key, _))| key.clone())
            .collect();
        keys.sort_unstable();
        Ok(keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(entries: &[(&str, &[u8])]) -> MemSource {
        entries
            .iter()
            .map(|(key, bytes)| (*key, bytes.to_vec()))
            .collect()
    }

    fn read(source: &MemSource, key: &str) -> Vec<u8> {
        source.read(key).unwrap().unwrap().into_owned()
    }

    #[test]
    fn read_ignores_ascii_case() {
        let source = source(&[("Props/House.GLB", b"house")]);
        assert_eq!(read(&source, "props/house.glb"), b"house");
        assert_eq!(read(&source, "PROPS/HOUSE.GLB"), b"house");
    }

    #[test]
    fn absent_key_reads_as_none() {
        let source = source(&[("props/house.glb", b"house")]);
        assert_eq!(source.read("props/missing.glb").unwrap(), None);
    }

    #[test]
    fn case_differing_insert_replaces() {
        let mut source = MemSource::new();
        source.insert("Props/House.GLB", b"first".to_vec());
        source.insert("props/house.glb", b"second".to_vec());
        assert_eq!(source.len(), 1);
        assert_eq!(read(&source, "PROPS/HOUSE.GLB"), b"second");
        assert_eq!(source.list("props/").unwrap(), ["props/house.glb"]);
    }

    #[test]
    fn list_root_returns_files_only_sorted() {
        let source = source(&[
            ("props/Zed.glb", b"z"),
            ("props/alpha.glb", b"a"),
            ("props/sub/beta.glb", b"b"),
            ("props/sub/deeper/gamma.glb", b"g"),
            ("root.txt", b"r"),
            ("Another.txt", b"n"),
        ]);
        assert_eq!(source.list("").unwrap(), ["Another.txt", "root.txt"]);
    }

    #[test]
    fn list_prefix_returns_files_only_sorted() {
        let source = source(&[
            ("props/Zed.glb", b"z"),
            ("props/alpha.glb", b"a"),
            ("props/sub/beta.glb", b"b"),
            ("props/sub/deeper/gamma.glb", b"g"),
            ("root.txt", b"r"),
        ]);
        assert_eq!(
            source.list("props/").unwrap(),
            ["props/Zed.glb", "props/alpha.glb"]
        );
    }

    #[test]
    fn list_prefix_ignores_ascii_case() {
        let source = source(&[("Props/House.GLB", b"house")]);
        assert_eq!(source.list("PROPS/").unwrap(), ["Props/House.GLB"]);
        assert_eq!(source.list("pRoPs/").unwrap(), ["Props/House.GLB"]);
    }

    #[test]
    fn read_text_reads_utf8() {
        let source = source(&[("hello.txt", b"hi")]);
        assert_eq!(
            source.read_text("HELLO.TXT").unwrap().as_deref(),
            Some("hi")
        );
    }

    #[test]
    fn read_text_rejects_non_utf8() {
        let source = source(&[("bad.bin", &[0xff, 0xfe])]);
        assert!(matches!(
            source.read_text("bad.bin"),
            Err(AssetError::NotText { key }) if key == "bad.bin"
        ));
    }

    #[test]
    fn from_iter_inserts_every_entry() {
        let source: MemSource = [("One.TXT", vec![1]), ("two.txt", vec![2])]
            .into_iter()
            .collect();
        assert_eq!(source.len(), 2);
        assert_eq!(source.list("").unwrap(), ["One.TXT", "two.txt"]);
    }

    #[test]
    fn from_iter_replaces_case_differing_duplicate() {
        let source: MemSource = [("A.TXT", vec![1]), ("a.txt", vec![2])]
            .into_iter()
            .collect();
        assert_eq!(source.len(), 1);
        assert_eq!(read(&source, "a.txt"), vec![2]);
    }

    #[test]
    fn empty_store() {
        let source = MemSource::new();
        assert!(source.is_empty(), "a new store must be empty");
        assert_eq!(source.len(), 0);
        assert_eq!(source.list("").unwrap(), Vec::<String>::new());
    }
}
