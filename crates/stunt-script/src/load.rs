//! Reading a script's text.

use crate::model::Script;
use crate::problem::one_line;

/// The format version this crate reads.
pub const FORMAT_VERSION: u32 = 1;

/// Why a text is not a script. Reported alone, since nothing after it can be trusted.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// Broken TOML, an unknown field or a value of the wrong kind.
    #[error("{}{message}", line.map_or_default(|n| format!("line {n}: ")))]
    Toml {
        /// The line, from 1, when known.
        line: Option<usize>,
        /// What is wrong.
        message: String,
    },
    /// No `format_version`.
    #[error("no format_version; add \"format_version = {FORMAT_VERSION}\" at the top")]
    NoVersion,
    /// A `format_version` this crate does not read.
    #[error("this script is format_version {0}, but this stuntreel reads version {FORMAT_VERSION}")]
    Version(String),
}

fn toml_error(text: &str, e: &toml::de::Error) -> LoadError {
    let line = e.span().map(|span| {
        1 + text
            .bytes()
            .take(span.start)
            .filter(|&b| b == b'\n')
            .count()
    });
    LoadError::Toml {
        line,
        message: one_line(&e.message().trim().replace('\n', "; ")),
    }
}

/// Reads a script. The version is checked first, so a later format is refused as such.
///
/// # Errors
/// [`LoadError`] when `text` is not a version [`FORMAT_VERSION`] script.
pub fn load(text: &str) -> Result<Script, LoadError> {
    let table: toml::Table = toml::from_str(text).map_err(|e| toml_error(text, &e))?;
    match table.get("format_version") {
        None => return Err(LoadError::NoVersion),
        Some(v) if v.as_integer() == Some(i64::from(FORMAT_VERSION)) => {}
        Some(v) => return Err(LoadError::Version(one_line(&v.to_string()))),
    }
    toml::from_str(text).map_err(|e| toml_error(text, &e))
}
