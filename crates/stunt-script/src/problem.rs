//! What a check reports.

use std::fmt;

/// Whether a [`Problem`] stops a build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// No film is written.
    Error,
    /// The film is written, and may not be what was meant.
    Warning,
}

/// One mistake, naming the scene and the item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Whether it stops a build.
    pub severity: Severity,
    /// Where, such as `scene attack, camera wide, watch`.
    pub place: String,
    /// What.
    pub text: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let severity = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(
            f,
            "{severity}: {}: {}",
            one_line(&self.place),
            one_line(&self.text)
        )
    }
}

/// `text` with control characters escaped: a name from the script cannot start a line.
pub(crate) fn one_line(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}
