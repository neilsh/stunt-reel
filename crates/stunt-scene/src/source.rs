//! The asset-source seam: whole assets by '/'-separated key.

use std::borrow::Cow;

/// Why an [`AssetSource`] could not answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AssetError {
    /// The backing store failed to read `key`, for example a disk error.
    #[error("cannot read asset {key}: {message}")]
    Read {
        /// The key asked for.
        key: String,
        /// The store's own description of the failure.
        message: String,
    },
    /// An asset exists but is not UTF-8 text.
    #[error("asset {key} is not UTF-8 text")]
    NotText {
        /// The key asked for.
        key: String,
    },
    /// A zip archive could not be read.
    #[error("cannot read zip archive: {0}")]
    Zip(String),
    /// An asset `key` was required but there is no such asset.
    #[error("{key}: not found")]
    NotFound {
        /// The key asked for.
        key: String,
    },
}

/// Why loading the open models, a pack, or a part of either failed.
///
/// An [`AssetError`](AssetError), a [`stunt_gen::RecipeError`] and the concrete
/// parser and decoder errors below keep their own types inside, as this error's
/// source; [`LoadError::At`] names the file or row a failure came from, over the
/// error that failed, and [`LoadError::Message`] carries the remaining validation
/// failures that are a sentence already.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// An asset could not be read or was absent.
    #[error("{0}")]
    Asset(
        #[from]
        #[source]
        AssetError,
    ),
    /// A recipe row could not be checked or built.
    #[error("{0}")]
    Recipe(
        #[from]
        #[source]
        stunt_gen::RecipeError,
    ),
    /// A pack order could not be parsed.
    #[error("{0}")]
    PackOrder(
        #[from]
        #[source]
        crate::packs::PackOrderError,
    ),
    /// A TOML document could not be parsed.
    #[error("{0}")]
    Toml(
        #[from]
        #[source]
        toml::de::Error,
    ),
    /// Reading or writing failed.
    #[error("{0}")]
    Io(
        #[from]
        #[source]
        std::io::Error,
    ),
    /// An integer could not be parsed.
    #[error("{0}")]
    ParseInt(
        #[from]
        #[source]
        std::num::ParseIntError,
    ),
    /// A number could not be parsed as a float.
    #[error("{0}")]
    ParseFloat(
        #[from]
        #[source]
        std::num::ParseFloatError,
    ),
    /// An image could not be decoded.
    #[error("{0}")]
    Image(
        #[from]
        #[source]
        image::ImageError,
    ),
    /// A glTF document could not be parsed.
    #[error("{0}")]
    Gltf(
        #[from]
        #[source]
        gltf::Error,
    ),
    /// `source` failed while reading or checking `context` (a file, pack or row).
    #[error("{context}: {source}")]
    At {
        /// The file, pack or row being read or checked.
        context: String,
        /// The failure inside it.
        #[source]
        source: Box<Self>,
    },
    /// A `data:` URI's base64 payload does not decode.
    #[error("bad base64 in a data: URI")]
    BadBase64,
    /// A URI names a scheme the loader does not take.
    #[error("unsupported URI scheme in {uri:?}")]
    UnsupportedUriScheme {
        /// The URI as given.
        uri: String,
    },
    /// A buffer names the `BIN` chunk, but the file has none.
    #[error("missing BIN chunk")]
    MissingBinChunk,
    /// A buffer's bytes are shorter than the buffer declares.
    #[error("buffer {index} too short")]
    BufferTooShort {
        /// The index of the buffer that is too short.
        index: usize,
    },
    /// An image view names a buffer the file does not have.
    #[error("image view names no buffer")]
    ImageViewNoBuffer,
    /// An image view runs past the end of its buffer.
    #[error("image view out of range")]
    ImageViewOutOfRange,
    /// A validation failure stated as a message.
    #[error("{message}")]
    Message {
        /// What is wrong.
        message: String,
    },
}

impl LoadError {
    /// A validation failure stated as `message`.
    pub(crate) fn message(message: impl Into<String>) -> Self {
        Self::Message {
            message: message.into(),
        }
    }

    /// `source` reframed as a failure while reading or checking `context`.
    pub(crate) fn at(context: impl Into<String>, source: impl Into<Self>) -> Self {
        Self::At {
            context: context.into(),
            source: Box::new(source.into()),
        }
    }
}

/// A read-only store of whole assets, keyed by '/'-separated paths such as
/// `props/house.glb`.
///
/// Lookup ignores ASCII case, as DOS does; unlike a `VfsArchive` (`[I8]`), a source keeps each
/// key's own spelling rather than uppercasing it. The trait is
/// synchronous: a browser fetches (and unzips) everything before it calls in.
pub trait AssetSource {
    /// The whole bytes of `key`, or `Ok(None)` when there is no such asset.
    ///
    /// # Errors
    /// [`AssetError::Read`] when the asset exists but cannot be read.
    fn read(&self, key: &str) -> Result<Option<Cow<'_, [u8]>>, AssetError>;

    /// The keys directly under `prefix` (which ends in '/', or is empty for the root), sorted
    /// by byte order, not recursing into sub-folders, each spelled as the store spells it.
    ///
    /// # Errors
    /// [`AssetError::Read`] when the store cannot be listed.
    fn list(&self, prefix: &str) -> Result<Vec<String>, AssetError>;

    /// `key` as UTF-8 text, or `Ok(None)` when absent.
    ///
    /// # Errors
    /// As [`AssetSource::read`], and [`AssetError::NotText`] when the bytes are not UTF-8.
    fn read_text(&self, key: &str) -> Result<Option<String>, AssetError> {
        let Some(bytes) = self.read(key)? else {
            return Ok(None);
        };
        String::from_utf8(bytes.into_owned())
            .map(Some)
            .map_err(|_| AssetError::NotText {
                key: key.to_owned(),
            })
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;

    use super::*;

    /// A converted `load`: its wording is `wording`, and its source is the
    /// concrete error that was converted.
    fn keeps_its_source(load: &LoadError, wording: &str) {
        assert_eq!(load.to_string(), wording, "the wording is unchanged");
        let source = load
            .source()
            .unwrap_or_else(|| panic!("the concrete error is the source of {wording:?}"));
        assert_eq!(source.to_string(), wording, "the source keeps its wording");
    }

    #[test]
    fn parser_and_decoder_errors_keep_their_concrete_sources() {
        let toml = toml::from_str::<toml::Value>("x = ").expect_err("bad TOML");
        let wording = toml.to_string();
        let load = LoadError::from(toml);
        assert!(matches!(&load, LoadError::Toml(_)), "a TOML failure");
        keeps_its_source(&load, &wording);

        let integer = "x".parse::<u32>().expect_err("bad integer");
        let wording = integer.to_string();
        let load = LoadError::from(integer);
        assert!(
            matches!(&load, LoadError::ParseInt(_)),
            "an integer failure"
        );
        keeps_its_source(&load, &wording);

        let float = "x".parse::<f32>().expect_err("bad float");
        let wording = float.to_string();
        let load = LoadError::from(float);
        assert!(matches!(&load, LoadError::ParseFloat(_)), "a float failure");
        keeps_its_source(&load, &wording);

        let image = image::load_from_memory_with_format(b"not a png", image::ImageFormat::Png)
            .expect_err("bad image");
        let wording = image.to_string();
        let load = LoadError::from(image);
        assert!(matches!(&load, LoadError::Image(_)), "an image failure");
        keeps_its_source(&load, &wording);

        let gltf = gltf::Gltf::from_slice(b"not a glb").expect_err("bad glTF");
        let wording = gltf.to_string();
        let load = LoadError::from(gltf);
        assert!(matches!(&load, LoadError::Gltf(_)), "a glTF failure");
        keeps_its_source(&load, &wording);
    }

    #[test]
    fn seam_and_context_errors_keep_their_concrete_sources() {
        let asset = AssetError::NotFound {
            key: "props.toml".to_owned(),
        };
        let wording = asset.to_string();
        let load = LoadError::from(asset);
        assert!(matches!(
            &load,
            LoadError::Asset(AssetError::NotFound { .. })
        ));
        keeps_its_source(&load, &wording);

        let pack_order = "bad name".parse::<crate::packs::PackOrder>().unwrap_err();
        let wording = pack_order.to_string();
        let load = LoadError::from(pack_order);
        assert!(matches!(&load, LoadError::PackOrder(_)));
        keeps_its_source(&load, &wording);

        let io = std::io::Error::other("disk offline");
        let wording = io.to_string();
        let load = LoadError::from(io);
        assert!(matches!(&load, LoadError::Io(_)));
        keeps_its_source(&load, &wording);

        let recipe =
            stunt_gen::RecipeError::from(stunt_gen::building::MassesError::Reach).named("wall");
        let wording = recipe.to_string();
        let load = LoadError::at("packs/demo.toml", recipe);
        assert_eq!(load.to_string(), format!("packs/demo.toml: {wording}"));
        let inner = load.source().expect("At exposes its wrapped LoadError");
        let recipe_err = inner
            .source()
            .expect("LoadError::Recipe exposes RecipeError");
        let masses_err = recipe_err
            .source()
            .expect("RecipeError::Masses exposes MassesError");
        assert!(masses_err.to_string().contains("reach every side"));
    }

    #[test]
    fn glb_validation_failures_are_matchable_variants_with_the_same_wording() {
        let cases = [
            (LoadError::BadBase64, "bad base64 in a data: URI"),
            (
                LoadError::UnsupportedUriScheme {
                    uri: "https://x/y".to_owned(),
                },
                "unsupported URI scheme in \"https://x/y\"",
            ),
            (LoadError::MissingBinChunk, "missing BIN chunk"),
            (LoadError::BufferTooShort { index: 2 }, "buffer 2 too short"),
            (LoadError::ImageViewNoBuffer, "image view names no buffer"),
            (LoadError::ImageViewOutOfRange, "image view out of range"),
        ];
        for (error, wording) in cases {
            assert_eq!(error.to_string(), wording, "the wording is unchanged");
            let at = LoadError::at("model.glb", error);
            assert_eq!(
                at.to_string(),
                format!("model.glb: {wording}"),
                "the file is still named"
            );
        }
    }
}
