//! The `letter:<token>` generator names (#2048).
//! `data/open/prop_assets.toml`'s `[letters]` folder draws each letter's extruded glyph (#2110); without a model a letter
//! draws the wireframe floor.

use super::super::open_model::OpenModelMesh;

/// Every `letter:<token>` generator name; symbols use word tokens such as `letter:hash`.
pub const LETTER_NAMES: &[&str] = &[
    "letter:A",
    "letter:B",
    "letter:C",
    "letter:D",
    "letter:E",
    "letter:F",
    "letter:G",
    "letter:H",
    "letter:I",
    "letter:J",
    "letter:K",
    "letter:L",
    "letter:M",
    "letter:N",
    "letter:O",
    "letter:P",
    "letter:Q",
    "letter:R",
    "letter:S",
    "letter:T",
    "letter:U",
    "letter:V",
    "letter:W",
    "letter:X",
    "letter:Y",
    "letter:Z",
    "letter:a",
    "letter:b",
    "letter:c",
    "letter:d",
    "letter:e",
    "letter:f",
    "letter:g",
    "letter:h",
    "letter:i",
    "letter:j",
    "letter:k",
    "letter:l",
    "letter:m",
    "letter:n",
    "letter:o",
    "letter:p",
    "letter:q",
    "letter:r",
    "letter:s",
    "letter:t",
    "letter:u",
    "letter:v",
    "letter:w",
    "letter:x",
    "letter:y",
    "letter:z",
    "letter:0",
    "letter:1",
    "letter:2",
    "letter:3",
    "letter:4",
    "letter:5",
    "letter:6",
    "letter:7",
    "letter:8",
    "letter:9",
    "letter:excl",
    "letter:hash",
    "letter:dollar",
    "letter:percent",
    "letter:amp",
    "letter:lparen",
    "letter:rparen",
    "letter:star",
    "letter:plus",
    "letter:comma",
    "letter:minus",
    "letter:period",
    "letter:slash",
    "letter:colon",
    "letter:semicolon",
    "letter:less",
    "letter:equals",
    "letter:greater",
    "letter:question",
    "letter:at",
    "letter:backslash",
    "letter:underscore",
    "letter:lbrace",
    "letter:rbrace",
    "letter:arrow_up",
    "letter:arrow_down",
    "letter:arrow_left",
    "letter:arrow_right",
];

/// The wireframe floor for a `letter:<token>` generator name, or `None` for an unknown token.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    LETTER_NAMES.contains(&name).then(super::wireframe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_letter_has_no_mesh() {
        assert!(mesh("letter:nope").is_none());
    }
}
