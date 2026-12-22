//! Which row of which open-model table draws a shape, for the web player's inspector (#2280).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// A row of a table in the open-model folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowRef {
    /// Below the open-model folder, such as `packs/picks.toml`.
    pub file: String,
    /// The 1-based line of the row's header; `None` when it could not be told.
    pub line: Option<u32>,
}

/// What draws a shape's open model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    /// The winning pack, `generated`, or empty for sprite cels, a wireframe, catch-all box or hill.
    pub pack: String,
    /// The winning row; for sprite cels, the row the built-in sprite table overrides.
    pub row: RowRef,
    /// The `[[composite]]` or `planes.toml` row that `row` leads to.
    pub via: Option<RowRef>,
    /// The model path, recipe, generator, box kind, `sprite cels` or `hill`.
    pub draws: String,
}

/// One prop's `[[prop]]` row and the generator it names.
#[derive(Clone, Debug)]
pub(crate) struct PropSource {
    pub(crate) row: RowRef,
    pub(crate) generator: Option<String>,
}

/// Where the rows that are not a pack's sit, for the origins of
/// [`crate::prop_assets::apply_prop_assets`]; empty, its origins of prop and plane rows name no
/// file.
#[derive(Clone, Debug, Default)]
pub struct PropSources {
    pub(crate) props: HashMap<u16, PropSource>,
    pub(crate) planes: HashMap<u16, RowRef>,
}

/// Line numbers of the `[[key]]` headers of `text`, one per row, or `None` for each of `rows`
/// rows when the counts differ (an inline array).
pub(crate) fn row_lines(text: &str, key: &str, rows: usize) -> Vec<Option<u32>> {
    let header = format!("[[{key}]]");
    let lines: Vec<Option<u32>> = (1u32..)
        .zip(text.lines())
        .filter(|(_, line)| line.trim_start().starts_with(&header))
        .map(|(n, _)| Some(n))
        .collect();
    if lines.len() == rows {
        lines
    } else {
        vec![None; rows]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_header_gives_its_line_past_comments_and_blanks() {
        let text = "# [[asset]] in a comment\n\n[[asset]]\nid = 1\n\n  [[asset]] # indented\nid = 2\n[[assets]]\n[[composite]]\n";
        assert_eq!(row_lines(text, "asset", 2), [Some(3), Some(6)]);
        assert_eq!(row_lines(text, "composite", 1), [Some(9)]);
    }

    #[test]
    fn an_inline_array_gives_no_lines() {
        assert_eq!(
            row_lines("asset = [{ id = 1 }, { id = 2 }]\n", "asset", 2),
            [None, None]
        );
        // One row written inline beside a headed one: no line can be trusted.
        assert_eq!(row_lines("[[asset]]\nid = 1\n", "asset", 2), [None, None]);
    }
}
